//! `--prompt`: waits up to 60 s for a pending UAC prompt in the taskbar windows, prints
//! it, then shows a message box; once it is clicked, brings the prompt forward with
//! `berth_shell::open_elevation_prompt`, as a click in the dock does, or with
//! `berth_shell::activate` under `--activate` (which leaves it pending: bench of
//! 2026-12-19). The click on the box gives the probe the last input event, as the
//! click on the dock gives it to Berth, which is what lets a process set the foreground.
//! It acts on the prompt only; answer it yourself.

use std::io;
use std::thread::sleep;
use std::time::{Duration, Instant};

use berth_shell::{
    activate, is_elevation_prompt, is_minimized, is_window, open_elevation_prompt, task_windows,
    TaskWindow,
};
use windows::core::w;
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::WindowsAndMessaging::{
    GetWindowTextW, MessageBoxW, MB_OK, MB_SETFOREGROUND, MB_TOPMOST,
};

pub fn run() -> io::Result<()> {
    println!("waiting up to 60 s for a pending UAC prompt…");
    let Some(prompt) = wait_for_prompt(Duration::from_secs(60)) else {
        println!("no pending UAC prompt seen");
        return Ok(());
    };
    println!(
        "prompt {:#010x} pid {} {:?} \"{}\"",
        prompt.window.0,
        prompt.pid,
        prompt.app,
        title(HWND(prompt.window.0 as *mut _))
    );
    println!("click OK in the message box to bring the prompt forward");
    // SAFETY: wide string literals; no owner window.
    unsafe {
        MessageBoxW(
            None,
            w!("Invite UAC en attente trouvée. Clique OK : la sonde l'ouvre comme le dock."),
            w!("Berth probe"),
            MB_OK | MB_TOPMOST | MB_SETFOREGROUND,
        )
    };
    println!("minimized: {}", is_minimized(prompt.window));
    if std::env::args().any(|arg| arg == "--activate") {
        println!("activate: {}", activate(prompt.window));
    } else {
        open_elevation_prompt(prompt.window);
        println!("open_elevation_prompt called");
    }
    sleep(Duration::from_secs(2));
    println!("prompt window still exists: {}", is_window(prompt.window));
    Ok(())
}

/// The first pending UAC prompt among the taskbar windows within `limit`.
fn wait_for_prompt(limit: Duration) -> Option<TaskWindow> {
    let end = Instant::now() + limit;
    while Instant::now() < end {
        if let Some(w) = task_windows()
            .into_iter()
            .find(|w| is_elevation_prompt(w.window))
        {
            return Some(w);
        }
        sleep(Duration::from_millis(250));
    }
    None
}

fn title(window: HWND) -> String {
    let mut buffer = [0u16; 512];
    // SAFETY: `buffer` is writable for its length, which the binding passes.
    let len = unsafe { GetWindowTextW(window, &mut buffer) };
    String::from_utf16_lossy(&buffer[..len.max(0) as usize])
}
