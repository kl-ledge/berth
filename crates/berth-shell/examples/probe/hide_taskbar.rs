//! `--hide-taskbar`: hides the native taskbar for 60 seconds and prints each re-hide.

pub fn run() -> std::io::Result<()> {
    use std::time::{Duration, Instant};

    let log = berth_shell::run_dir().join("berth.log");
    let mut read = std::fs::metadata(&log).map_or(0, |m| m.len());
    let (taskbar, autohide) = berth_shell::NativeTaskbar::hide()?;
    let start = Instant::now();
    println!("taskbar hidden; it auto-hid before: {autohide}");
    while start.elapsed() < Duration::from_secs(60) {
        std::thread::sleep(Duration::from_millis(200));
        let text = std::fs::read(&log).unwrap_or_default();
        // The log may have been rotated: start again from its beginning.
        if (text.len() as u64) < read {
            read = 0;
        }
        for line in String::from_utf8_lossy(&text[read as usize..]).lines() {
            if line.contains("taskbar:") {
                println!("{:>6} ms  {line}", start.elapsed().as_millis());
            }
        }
        read = text.len() as u64;
    }
    drop(taskbar);
    println!("taskbar given back");
    Ok(())
}
