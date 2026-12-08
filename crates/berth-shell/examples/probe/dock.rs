//! `--dock`: lists the windows the taskbar would show, with their application, and writes
//! the dock icons of Explorer and of the first Store application listed as PNG under
//! `%TEMP%\berth-lot3-test`. It only reads windows; it clicks and types nothing.

use std::io;
use std::path::PathBuf;

use berth_shell::{target_icon_png, task_windows, AppIdentity, WindowHandle, DOCK_ICON_PX};
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::WindowsAndMessaging::GetWindowTextW;

pub fn run() -> io::Result<()> {
    let out =
        PathBuf::from(std::env::var("TEMP").map_err(io::Error::other)?).join("berth-lot3-test");
    std::fs::create_dir_all(&out)?;
    let windows = task_windows();
    println!("{} task windows, topmost first:", windows.len());
    for w in &windows {
        println!(
            "  {:#010x} pid {:>6}  {:?}  \"{}\"",
            w.window.0,
            w.pid,
            w.app,
            title(w.window)
        );
    }
    let explorer = std::env::var("SystemRoot").map_err(io::Error::other)? + r"\explorer.exe";
    let mut targets = vec![("explorer", explorer)];
    if let Some(aumid) = windows.iter().find_map(|w| match &w.app {
        AppIdentity::Aumid(id) => Some(id.clone()),
        AppIdentity::Exe(_) => None,
    }) {
        targets.push(("store", format!(r"shell:AppsFolder\{aumid}")));
    }
    for (name, target) in targets {
        match target_icon_png(&target, DOCK_ICON_PX) {
            Some(png) => {
                let path = out.join(format!("{name}-{DOCK_ICON_PX}.png"));
                std::fs::write(&path, &png)?;
                println!(
                    "icon of {target}: {} bytes -> {}",
                    png.len(),
                    path.display()
                );
            }
            None => println!("icon of {target}: none"),
        }
    }
    Ok(())
}

fn title(window: WindowHandle) -> String {
    let mut buf = [0u16; 256];
    // SAFETY: `buf` is writable for its length; a stale handle reads nothing.
    let len = unsafe { GetWindowTextW(HWND(window.0 as *mut _), &mut buf) };
    String::from_utf16_lossy(&buf[..len.max(0) as usize])
}
