//! `--window <hwnd>`: prints the window's geometry and whether Berth may place it.
//! `--place <hwnd> <x> <y> <w> <h>`: moves the window's outer rectangle there, restoring it
//! first when maximized, then prints its geometry again. Only on a window of the bench.

use std::time::Duration;

use berth_shell::{move_window, placeable, window_geometry, WindowHandle};

pub fn window() -> std::io::Result<()> {
    let args = args_after("--window");
    let window = handle(&args, "usage: --window <hwnd>")?;
    print_geometry(window);
    Ok(())
}

pub fn place() -> std::io::Result<()> {
    const USAGE: &str = "usage: --place <hwnd> <x> <y> <w> <h>";
    let args = args_after("--place");
    let window = handle(&args, USAGE)?;
    let numbers: Vec<i32> = args[1..].iter().filter_map(|a| a.parse().ok()).collect();
    let [x, y, w, h] = numbers[..] else {
        return Err(std::io::Error::other(USAGE));
    };
    let Some(before) = window_geometry(window) else {
        return Err(std::io::Error::other("no such window"));
    };
    print_geometry(window);
    move_window(window, (x, y, w, h), before.maximized);
    // The requests are queued to the window's thread: give it time to apply them.
    std::thread::sleep(Duration::from_millis(500));
    print_geometry(window);
    Ok(())
}

fn print_geometry(window: WindowHandle) {
    match window_geometry(window) {
        Some(g) => println!(
            "window {:?} frame {:?} resizable {} maximized {} placeable {}",
            g.window,
            g.frame,
            g.resizable,
            g.maximized,
            placeable(window, None)
        ),
        None => println!("no such window"),
    }
}

fn args_after(flag: &str) -> Vec<String> {
    std::env::args().skip_while(|a| a != flag).skip(1).collect()
}

/// The window handle in the first argument, in decimal or `0x` hexadecimal.
fn handle(args: &[String], usage: &str) -> std::io::Result<WindowHandle> {
    args.first()
        .and_then(|a| {
            a.strip_prefix("0x")
                .map_or_else(|| a.parse().ok(), |hex| isize::from_str_radix(hex, 16).ok())
        })
        .map(WindowHandle)
        .ok_or_else(|| std::io::Error::other(usage.to_owned()))
}
