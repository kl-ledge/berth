//! `--tile`: a plain desktop tile that rises after Win+D and follows a drag.

use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use berth_shell::{
    follow_cursor, make_desktop_tile, monitor_at, set_layer, EventListener, ShellEvent,
    WindowHandle,
};
use windows::core::w;
use windows::Win32::Foundation::{COLORREF, HINSTANCE, HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::Graphics::Gdi::CreateSolidBrush;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, RegisterClassW, ShowWindow, SW_SHOWNOACTIVATE,
    WINDOW_EX_STYLE, WM_LBUTTONDOWN, WNDCLASSW, WS_POPUP,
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
    let listener = EventListener::spawn(
        move |event| {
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
        },
        |_| None,
    )?;
    crate::pump_for(Duration::from_secs(30));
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
