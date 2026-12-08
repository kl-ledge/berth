//! `--status`: volume, audio outputs, network, battery, Bluetooth, dark mode and do not
//! disturb, at start and on every change. It only reads.

pub fn run() -> std::io::Result<()> {
    use std::time::{Duration, Instant};

    let start = Instant::now();
    let _watcher = berth_shell::StatusWatcher::spawn(move |status| {
        println!("{:>6} ms  {status:?}", start.elapsed().as_millis());
    })?;
    std::thread::sleep(Duration::from_secs(5));
    Ok(())
}
