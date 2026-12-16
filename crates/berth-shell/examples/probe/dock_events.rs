//! `--dock-events <seconds>`: listens for `WindowsChanged`, opens an Explorer window on
//! `%TEMP%\berth-lot3-test`, checks it is listed, then asks the Explorer windows on that
//! test folder (titled after it) to close. It touches no other window.

use std::io;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use berth_shell::{launch, task_windows, AppIdentity, EventListener, Launch, ShellEvent};
use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::{GetWindowTextW, PostMessageW, WM_CLOSE};

pub fn run() -> io::Result<()> {
    let seconds: u64 = std::env::args()
        .skip_while(|a| a != "--dock-events")
        .nth(1)
        .and_then(|s| s.parse().ok())
        .unwrap_or(10);
    let folder =
        PathBuf::from(std::env::var("TEMP").map_err(io::Error::other)?).join("berth-lot3-test");
    std::fs::create_dir_all(&folder)?;
    let start = Instant::now();
    let _listener = EventListener::spawn(
        move |event| {
            if event == ShellEvent::WindowsChanged {
                println!("{:>6} ms  WindowsChanged", start.elapsed().as_millis());
            }
        },
        |_| None,
    )?;
    let before: Vec<isize> = task_windows().iter().map(|w| w.window.0).collect();
    println!(
        "{:>6} ms  launch {}",
        start.elapsed().as_millis(),
        folder.display()
    );
    launch(&Launch::File(folder.to_string_lossy().into_owned()))?;
    std::thread::sleep(Duration::from_secs(2));
    let now = task_windows();
    println!(
        "{:>6} ms  {} task windows:",
        start.elapsed().as_millis(),
        now.len()
    );
    for w in &now {
        println!(
            "          {:#010x} {:?} \"{}\"",
            w.window.0,
            w.app,
            title(w.window.0)
        );
    }
    // Explorer titles its window "<folder> : Explorateur de fichiers" (localised suffix).
    let ours: Vec<_> = now
        .iter()
        .filter(|w| {
            matches!(&w.app, AppIdentity::Exe(p) if p.to_lowercase().ends_with(r"\explorer.exe"))
                && title(w.window.0).starts_with("berth-lot3-test")
        })
        .collect();
    if ours.is_empty() {
        println!("no Explorer window on berth-lot3-test listed; nothing closed");
    }
    for w in ours {
        let new = !before.contains(&w.window.0);
        println!(
            "{:>6} ms  Explorer window {:#010x} on berth-lot3-test listed (new: {new}); closing it",
            start.elapsed().as_millis(),
            w.window.0
        );
        // SAFETY: a message to an Explorer window on the test folder; no pointers.
        let _ = unsafe {
            PostMessageW(
                Some(HWND(w.window.0 as *mut _)),
                WM_CLOSE,
                WPARAM(0),
                LPARAM(0),
            )
        };
    }
    std::thread::sleep(Duration::from_secs(seconds.saturating_sub(2)));
    Ok(())
}

fn title(window: isize) -> String {
    let mut buf = [0u16; 256];
    // SAFETY: `buf` is writable for its length; a stale handle reads nothing.
    let len = unsafe { GetWindowTextW(HWND(window as *mut _), &mut buf) };
    String::from_utf16_lossy(&buf[..len.max(0) as usize])
}
