//! `--appbar [bottom <thickness_px>]`: a plain app bar for 30 seconds, at the top of every
//! screen (the default), or at the bottom of the primary screen with a fixed thickness.

use std::time::{Duration, Instant};

use berth_shell::{monitors, AppBar, Edge, WindowHandle};
use windows::core::w;
use windows::Win32::Foundation::{COLORREF, HINSTANCE, HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::Graphics::Gdi::CreateSolidBrush;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, RegisterClassW, ShowWindow, SW_SHOWNOACTIVATE,
    WINDOW_EX_STYLE, WNDCLASSW, WS_POPUP,
};

pub fn run() -> std::io::Result<()> {
    register_class()?;
    // `--with-tray`: the spy runs in this process too, as in the app.
    let _tray = std::env::args()
        .any(|arg| arg == "--with-tray")
        .then(|| berth_shell::TrayHost::spawn(|_| {}))
        .transpose()?;
    std::thread::sleep(Duration::from_millis(500));
    let start = Instant::now();
    let args: Vec<String> = std::env::args().collect();
    let bottom = args
        .iter()
        .position(|arg| arg == "bottom")
        .map(|at| {
            args.get(at + 1)
                .and_then(|px| px.parse::<i32>().ok())
                .ok_or_else(|| std::io::Error::other("usage: --appbar bottom <thickness_px>"))
        })
        .transpose()?;
    let edge = if bottom.is_some() {
        Edge::Bottom
    } else {
        Edge::Top
    };
    let mut bars = Vec::new();
    for (n, monitor) in monitors()
        .into_iter()
        .enumerate()
        .filter(|(_, m)| bottom.is_none() || m.primary)
    {
        let (x, y, width, screen_height) = monitor.bounds;
        // The bar height of `berth-core::bar::bar_height` at 100 %; berth-shell does not
        // depend on berth-core.
        let height = bottom.unwrap_or((32.0 * monitor.dpi_scale).round() as i32);
        let top = if edge == Edge::Bottom {
            y + screen_height - height
        } else {
            y
        };
        let window = create(n)?;
        let bar = AppBar::register(window, edge, move |notice| {
            println!("{:>6} ms  bar {n}: {notice:?}", start.elapsed().as_millis());
        })?;
        // Shown first: Explorer moves an app bar window shown after `set_rect` to just
        // above its own reservation (lot 3 bench), which would skew the measures.
        // SAFETY: `window` was just created on this thread.
        let _ = unsafe { ShowWindow(HWND(window.0 as *mut _), SW_SHOWNOACTIVATE) };
        let granted = bar.set_rect((x, top, width, height));
        println!(
            "bar {n} {window:?} on {}: asked {:?}, granted {granted:?}",
            monitor.device,
            (x, top, width, height)
        );
        bars.push((window, bar));
    }
    crate::pump_for(Duration::from_secs(30));
    for (window, bar) in bars {
        // The bar is removed before its window goes, as the documentation asks.
        drop(bar);
        // SAFETY: created on this thread, destroyed once.
        let _ = unsafe { DestroyWindow(HWND(window.0 as *mut _)) };
    }
    println!("bars removed");
    Ok(())
}

fn register_class() -> std::io::Result<()> {
    // SAFETY: static strings; `window_proc` matches WNDPROC for the program's lifetime;
    // this is the process's only registration of the class.
    unsafe {
        let wc = WNDCLASSW {
            lpfnWndProc: Some(window_proc),
            hInstance: HINSTANCE(GetModuleHandleW(None)?.0),
            lpszClassName: w!("BerthProbeBar"),
            // Coral #f27a63; COLORREF is 0x00BBGGRR.
            hbrBackground: CreateSolidBrush(COLORREF(0x0063_7af2)),
            ..Default::default()
        };
        if RegisterClassW(&wc) == 0 {
            return Err(std::io::Error::last_os_error());
        }
    }
    Ok(())
}

/// # Safety
/// Called by Windows on the main thread for the probe's bar windows.
unsafe extern "system" fn window_proc(
    window: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    // SAFETY: forwards the arguments Windows gave us unchanged.
    unsafe { DefWindowProcW(window, msg, wparam, lparam) }
}

/// A hidden, empty popup of the probe's bar class; `set_rect` gives it its place.
fn create(n: usize) -> std::io::Result<WindowHandle> {
    let title: Vec<u16> = format!("Berth probe bar {n}\0").encode_utf16().collect();
    // SAFETY: `title` is NUL-terminated and outlives the call; the class is registered.
    let hwnd = unsafe {
        CreateWindowExW(
            WINDOW_EX_STYLE(0),
            w!("BerthProbeBar"),
            windows::core::PCWSTR(title.as_ptr()),
            WS_POPUP,
            0,
            0,
            0,
            0,
            None,
            None,
            Some(HINSTANCE(GetModuleHandleW(None)?.0)),
            None,
        )?
    };
    Ok(WindowHandle(hwnd.0 as isize))
}
