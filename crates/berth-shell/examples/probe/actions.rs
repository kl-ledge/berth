//! `--actions <hwnd> [step...]`: window and session actions on a chosen window.
//!
//! Without steps it only prints the window's application and the windows of that
//! application. Steps run in the order given, 2 seconds apart: `minimize`, `activate`,
//! `maximize`, `snap-left`, `snap-right`, `fullscreen`, `help`, `close`, `quit-app`,
//! `recycle-bin`, `restart` (asks first; answer Cancel). Lock, sleep, shut down and
//! emptying the Recycle Bin have no step.

use std::time::Duration;

use berth_shell::{
    act, activate, app_info, app_windows, run_session_action, SessionAction, WindowAction,
    WindowHandle,
};

pub fn run() -> std::io::Result<()> {
    let args: Vec<String> = std::env::args()
        .skip_while(|a| a != "--actions")
        .skip(1)
        .collect();
    let hwnd = args.first().and_then(|a| {
        a.strip_prefix("0x")
            .map_or_else(|| a.parse().ok(), |hex| isize::from_str_radix(hex, 16).ok())
    });
    let Some(hwnd) = hwnd else {
        return Err(std::io::Error::other("usage: --actions <hwnd> [step...]"));
    };
    let window = WindowHandle(hwnd);
    let Some(info) = app_info(window) else {
        return Err(std::io::Error::other("no application for this window"));
    };
    println!(
        "pid {} name {:?} icon {} bytes",
        info.pid,
        info.name,
        info.icon_png.as_ref().map_or(0, Vec::len)
    );
    for w in app_windows(info.pid) {
        println!("  window {:?} {:?}", w.window, w.title);
    }
    for step in &args[1..] {
        println!("step {step}");
        match step.as_str() {
            "minimize" => act(window, WindowAction::Minimize),
            "activate" => println!("  granted {}", activate(window)),
            "maximize" => act(window, WindowAction::ToggleMaximize),
            "snap-left" => act(window, WindowAction::SnapLeft),
            "snap-right" => act(window, WindowAction::SnapRight),
            "fullscreen" => act(window, WindowAction::Fullscreen),
            "help" => act(window, WindowAction::Help),
            "close" => act(window, WindowAction::Close),
            "quit-app" => act(window, WindowAction::QuitApp),
            "recycle-bin" => run_session_action(SessionAction::OpenRecycleBin, None),
            "restart" => run_session_action(SessionAction::Restart, None),
            other => return Err(std::io::Error::other(format!("unknown step {other}"))),
        }
        crate::pump_for(Duration::from_secs(2));
    }
    Ok(())
}
