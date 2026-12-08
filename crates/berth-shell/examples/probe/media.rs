//! `--media`: what the system media session plays, at start and on every change.

pub fn run() -> std::io::Result<()> {
    use std::time::{Duration, Instant};

    let start = Instant::now();
    let _watcher = berth_shell::MediaWatcher::spawn(move |now| {
        let ms = start.elapsed().as_millis();
        match now {
            None => println!("{ms:>6} ms  nothing plays"),
            Some(n) => println!(
                "{ms:>6} ms  {:?} by {:?}, playing {}, {} / {} ms, art {}",
                n.title,
                n.artist,
                n.playing,
                n.position_ms,
                n.duration_ms,
                n.art_png
                    .as_ref()
                    .map_or("none".into(), |png| format!("{} bytes of PNG", png.len())),
            ),
        }
    })?;
    std::thread::sleep(Duration::from_secs(20));
    Ok(())
}
