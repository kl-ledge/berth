//! Prints the monitors, then every shell event for 20 seconds.
//!
//! With `--tile`: shows a plain 200 × 200 desktop tile at (600, 600) on the primary screen
//! for 30 seconds. It goes above everything while the desktop is in front (Win+D) and
//! follows the cursor when dragged with the left button.
//!
//! With `--media`: prints what the system media session plays, at start and on every change,
//! for 20 seconds. It only reads; it sends no command to the player.

#[cfg(windows)]
fn main() -> std::io::Result<()> {
    berth_shell::init_dpi_awareness();
    if std::env::args().any(|arg| arg == "--tile") {
        tile::run()
    } else if std::env::args().any(|arg| arg == "--media") {
        media()
    } else {
        events()
    }
}

#[cfg(windows)]
fn events() -> std::io::Result<()> {
    use std::time::{Duration, Instant};

    for monitor in berth_shell::monitors() {
        println!("{monitor:?}");
    }
    let start = Instant::now();
    let _listener = berth_shell::EventListener::spawn(move |event| {
        println!("{:>6} ms  {event:?}", start.elapsed().as_millis());
    })?;
    std::thread::sleep(Duration::from_secs(20));
    Ok(())
}

#[cfg(windows)]
fn media() -> std::io::Result<()> {
    use std::time::{Duration, Instant};

    let start = Instant::now();
    let _watcher = berth_shell::MediaWatcher::spawn(move |now| {
        let ms = start.elapsed().as_millis();
        match now {
            None => println!("{ms:>6} ms  nothing plays"),
            Some(n) => println!(
                "{ms:>6} ms  {:?} by {:?}, playing {}, {} / {} ms, art {}",
                n.title,
                n.artist,
                n.playing,
                n.position_ms,
                n.duration_ms,
                n.art_png
                    .as_ref()
                    .map_or("none".into(), |png| format!("{} bytes of PNG", png.len())),
            ),
        }
    })?;
    std::thread::sleep(Duration::from_secs(20));
    Ok(())
}

#[cfg(windows)]
mod tile {
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::time::{Duration, Instant};

    use berth_shell::{
        follow_cursor, make_desktop_tile, monitor_at, set_layer, EventListener, ShellEvent,
        WindowHandle,
    };
    use windows::core::w;
    use windows::Win32::Foundation::{COLORREF, HINSTANCE, HWND, LPARAM, LRESULT, WPARAM};
    use windows::Win32::Graphics::Gdi::CreateSolidBrush;
    use windows::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows::Win32::UI::WindowsAndMessaging::{
        CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, PeekMessageW,
        RegisterClassW, ShowWindow, MSG, PM_REMOVE, SW_SHOWNOACTIVATE, WINDOW_EX_STYLE,
        WM_LBUTTONDOWN, WNDCLASSW, WS_POPUP,
    };

    /// Whether the desktop is in front, so that a dropped tile returns to the right layer.
    static DESKTOP_IN_FRONT: AtomicBool = AtomicBool::new(false);

    pub fn run() -> std::io::Result<()> {
        let tile = create()?;
        make_desktop_tile(tile);
        // SAFETY: `tile` was just created on this thread.
        let _ = unsafe { ShowWindow(HWND(tile.0 as *mut _), SW_SHOWNOACTIVATE) };
        set_layer(&[tile], false);
        println!("tile {tile:?} at (600, 600)");
        let listener = EventListener::spawn(move |event| {
            // Our own windows are ignored, or the layer would flip back and forth.
            if let ShellEvent::ForegroundChanged {
                desktop,
                own: false,
                ..
            } = event
            {
                DESKTOP_IN_FRONT.store(desktop, Ordering::SeqCst);
                set_layer(&[tile], desktop);
                println!("desktop in front: {desktop}");
            }
        })?;
        pump_for(Duration::from_secs(30));
        // The tile goes first: it must leave the screen even if the listener is slow to stop.
        // SAFETY: created on this thread, destroyed once.
        let _ = unsafe { DestroyWindow(HWND(tile.0 as *mut _)) };
        drop(listener);
        Ok(())
    }

    fn create() -> std::io::Result<WindowHandle> {
        let class = w!("BerthProbeTile");
        // SAFETY: static strings; `window_proc` matches WNDPROC for the program's lifetime;
        // this is the process's only registration of the class.
        unsafe {
            let instance = HINSTANCE(GetModuleHandleW(None)?.0);
            let wc = WNDCLASSW {
                lpfnWndProc: Some(window_proc),
                hInstance: instance,
                lpszClassName: class,
                // Coral #f27a63; COLORREF is 0x00BBGGRR.
                hbrBackground: CreateSolidBrush(COLORREF(0x0063_7af2)),
                ..Default::default()
            };
            if RegisterClassW(&wc) == 0 {
                return Err(std::io::Error::last_os_error());
            }
            let hwnd = CreateWindowExW(
                WINDOW_EX_STYLE(0),
                class,
                w!("Berth probe tile"),
                WS_POPUP,
                600,
                600,
                200,
                200,
                None,
                None,
                Some(instance),
                None,
            )?;
            Ok(WindowHandle(hwnd.0 as isize))
        }
    }

    /// Serves this thread's windows until `duration` has passed; the moves and restacks that
    /// other threads post for the tile are applied here.
    fn pump_for(duration: Duration) {
        let end = Instant::now() + duration;
        while Instant::now() < end {
            let mut msg = MSG::default();
            // SAFETY: `msg` is a valid MSG owned by this frame, filled before dispatch.
            unsafe {
                while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
                    DispatchMessageW(&msg);
                }
            }
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    /// # Safety
    /// Called by Windows on the main thread for the tile window.
    unsafe extern "system" fn window_proc(
        window: HWND,
        msg: u32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> LRESULT {
        if msg == WM_LBUTTONDOWN {
            let tile = WindowHandle(window.0 as isize);
            follow_cursor(tile, move |(x, y)| {
                set_layer(&[tile], DESKTOP_IN_FRONT.load(Ordering::SeqCst));
                println!("dropped at ({x}, {y}) on {:?}", monitor_at((x, y)));
            });
            return LRESULT(0);
        }
        // SAFETY: forwards the arguments Windows gave us unchanged.
        unsafe { DefWindowProcW(window, msg, wparam, lparam) }
    }
}

#[cfg(not(windows))]
fn main() {}
