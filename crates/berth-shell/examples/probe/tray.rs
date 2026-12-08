//! `--tray`: the notification icons, read through the spy window for 10 seconds.
//!
//! Prints each icon (process id, executable, tooltip, PNG size) and writes its image to
//! `%TEMP%\berth-trial\test\tray\`; `--hold <seconds>` listens longer. With
//! `--click <exe> left|right`, then clicks the first icon whose executable name contains
//! `<exe>` and waits 5 seconds, so that the menu or window it opens can be looked at.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use berth_shell::{cursor_position, TrayClick, TrayEvent, TrayHost, TrayIconInfo};
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::WindowsAndMessaging::GetWindowThreadProcessId;

pub fn run() -> std::io::Result<()> {
    let icons: Arc<Mutex<BTreeMap<(isize, u32), TrayIconInfo>>> = Arc::default();
    let seen = Arc::clone(&icons);
    let host = TrayHost::spawn(move |event| {
        let mut icons = seen.lock().unwrap();
        match event {
            TrayEvent::Upsert(info) => {
                icons.insert((info.id.window, info.id.uid), info);
            }
            TrayEvent::Remove(id) => {
                icons.remove(&(id.window, id.uid));
            }
        }
    })?;
    std::thread::sleep(Duration::from_secs(hold_seconds()));
    let icons = icons.lock().unwrap().clone();
    let dir = std::env::temp_dir().join(r"berth-trial\test\tray");
    std::fs::create_dir_all(&dir)?;
    for (n, info) in icons.values().enumerate() {
        let exe = exe_name(info);
        println!(
            "{n:>2} pid {:>6} {exe:<28} visible {:<5} png {:>6} tip {:?}",
            pid_of(info.id.window),
            info.visible,
            info.png.as_ref().map_or(0, Vec::len),
            info.tip,
        );
        if let Some(png) = &info.png {
            std::fs::write(dir.join(format!("{n:02}-{exe}-{}.png", info.id.uid)), png)?;
        }
    }
    println!("{} icons, images in {}", icons.len(), dir.display());
    if let Some((wanted, click)) = click_arg() {
        let target = icons.values().find(|info| {
            exe_name(info)
                .to_lowercase()
                .contains(&wanted.to_lowercase())
        });
        match target {
            Some(info) => {
                println!("clicking {click:?} on {} ({:?})", exe_name(info), info.id);
                host.click(info.id, click, cursor_position());
                std::thread::sleep(Duration::from_secs(5));
            }
            None => println!("no icon of an executable named like {wanted:?}"),
        }
    }
    drop(host);
    Ok(())
}

/// `--hold <seconds>`, how long the spy listens before listing; 10 by default.
fn hold_seconds() -> u64 {
    let args: Vec<String> = std::env::args().collect();
    args.iter()
        .position(|arg| arg == "--hold")
        .and_then(|at| args.get(at + 1)?.parse().ok())
        .unwrap_or(10)
}

/// `--click <exe> left|right`, when given.
fn click_arg() -> Option<(String, TrayClick)> {
    let args: Vec<String> = std::env::args().collect();
    let at = args.iter().position(|arg| arg == "--click")?;
    let click = match args.get(at + 2)?.as_str() {
        "left" => TrayClick::Left,
        "right" => TrayClick::Right,
        _ => return None,
    };
    Some((args.get(at + 1)?.clone(), click))
}

fn exe_name(info: &TrayIconInfo) -> String {
    std::path::Path::new(&info.exe_path)
        .file_stem()
        .map_or("?".into(), |stem| stem.to_string_lossy().into_owned())
}

fn pid_of(window: isize) -> u32 {
    let mut pid = 0u32;
    // SAFETY: `pid` is a valid out-pointer; a stale handle leaves it at 0.
    unsafe { GetWindowThreadProcessId(HWND(window as *mut _), Some(&mut pid)) };
    pid
}
