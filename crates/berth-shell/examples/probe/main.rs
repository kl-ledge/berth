//! Prints the monitors, then every shell event for 20 seconds.
//!
//! With `--tile`: shows a plain 200 × 200 desktop tile at (600, 600) on the primary screen
//! for 30 seconds. It goes above everything while the desktop is in front (Win+D) and
//! follows the cursor when dragged with the left button.
//!
//! With `--media`: prints what the system media session plays, at start and on every change,
//! for 20 seconds. It only reads; it sends no command to the player.
//!
//! With `--status`: prints the volume, outputs, network, battery, Bluetooth, dark mode and
//! do-not-disturb status at start and on every change, for 5 seconds. It only reads.
//!
//! With `--control`: what the control center reads, printed once (see `control.rs`).
//!
//! With `--actions <hwnd> [step...]`: lists the application and windows of `hwnd`, then runs
//! the window and session actions named (see `actions.rs`). It acts on a real window.
//!
//! With `--appbar`: reserves a plain bar at the top of every screen, 32 px times the
//! screen's scale (40 px at 125 %, 48 px at 150 %), prints the rectangle granted to each
//! and every notice for 30 seconds, then releases them. It changes the work area of every
//! screen while it runs. `--with-tray` also runs the tray spy in the probe's process, as
//! the app does. `--appbar bottom <px>` reserves `<px>` physical pixels at the bottom of the
//! primary screen only.
//!
//! With `--hide-taskbar`: hides the native taskbar for 60 seconds, prints each time it is
//! hidden again (the `taskbar:` lines of the run log, with the delay since the taskbar
//! showed), then gives it back with its auto-hide state. If the probe is killed, run
//! `berth.exe --restore`.
//!
//! With `--hotkey`: registers Alt+Space and prints `pressed` at each press for 20 seconds,
//! or `taken` when another application holds it.
//!
//! With `--apps`: reads the Applications folder, prints the count, the first 10 names and
//! the time taken, and writes the icons to `%TEMP%\berth-trial\test\apps\`.
//!
//! With `--files <text>`: asks the Windows Search index 5 times for the files whose name
//! holds every word of `<text>`, prints the files, each duration and the median. Only reads.
//!
//! With `--tray`: lists the notification icons read through the spy window for 10 seconds
//! (`--hold <seconds>` for longer)
//! and writes their images to `%TEMP%\berth-trial\test\tray\`; `--click <exe> left|right`
//! then clicks the first icon of that executable. While it runs, every application sends
//! its icons to the probe, which passes them on to Explorer.
//!
//! With `--dock`: lists the windows the taskbar would show and writes dock icons as PNG
//! under `%TEMP%\berth-lot3-test`. It only reads windows.
//!
//! With `--window <hwnd>`: prints the window's rectangle, visible frame, resizable,
//! maximized and placeable. `--place <hwnd> <x> <y> <w> <h>` moves it there (see
//! `place.rs`); it acts on a real window, so only on one the bench created.
//!
//! With `--dock-events <seconds>`: prints each `WindowsChanged` while it opens an Explorer
//! window on `%TEMP%\berth-lot3-test`, checks it is listed, then closes that window only.
//!
//! With `--prompt`: waits up to 60 s for a pending UAC prompt in the taskbar windows, then
//! opens it as a click in the dock does (see `prompt.rs`). Answer the prompt.

#[cfg(windows)]
mod actions;
#[cfg(windows)]
mod appbar;
mod control;
#[cfg(windows)]
mod dock;
#[cfg(windows)]
mod dock_events;
#[cfg(windows)]
mod events;
#[cfg(windows)]
mod hide_taskbar;
#[cfg(windows)]
mod media;
#[cfg(windows)]
mod place;
#[cfg(windows)]
mod prompt;
#[cfg(windows)]
mod search;
#[cfg(windows)]
mod status;
#[cfg(windows)]
mod tile;
#[cfg(windows)]
mod tray;

#[cfg(windows)]
fn main() -> std::io::Result<()> {
    berth_shell::init_dpi_awareness();
    if std::env::args().any(|arg| arg == "--tile") {
        tile::run()
    } else if std::env::args().any(|arg| arg == "--actions") {
        actions::run()
    } else if std::env::args().any(|arg| arg == "--appbar") {
        appbar::run()
    } else if std::env::args().any(|arg| arg == "--hide-taskbar") {
        hide_taskbar::run()
    } else if std::env::args().any(|arg| arg == "--hotkey") {
        search::hotkey()
    } else if std::env::args().any(|arg| arg == "--apps") {
        search::apps()
    } else if std::env::args().any(|arg| arg == "--files") {
        search::files()
    } else if std::env::args().any(|arg| arg == "--tray") {
        tray::run()
    } else if std::env::args().any(|arg| arg == "--control") {
        control::run()
    } else if std::env::args().any(|arg| arg == "--status") {
        status::run()
    } else if std::env::args().any(|arg| arg == "--dock-events") {
        dock_events::run()
    } else if std::env::args().any(|arg| arg == "--dock") {
        dock::run()
    } else if std::env::args().any(|arg| arg == "--window") {
        place::window()
    } else if std::env::args().any(|arg| arg == "--place") {
        place::place()
    } else if std::env::args().any(|arg| arg == "--prompt") {
        prompt::run()
    } else if std::env::args().any(|arg| arg == "--media") {
        media::run()
    } else {
        events::run()
    }
}

/// Serves this thread's windows until `duration` has passed; what other threads post for
/// them (moves, restacks) is applied here.
#[cfg(windows)]
fn pump_for(duration: std::time::Duration) {
    use std::time::{Duration, Instant};
    use windows::Win32::UI::WindowsAndMessaging::{DispatchMessageW, PeekMessageW, MSG, PM_REMOVE};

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

#[cfg(not(windows))]
fn main() {}
