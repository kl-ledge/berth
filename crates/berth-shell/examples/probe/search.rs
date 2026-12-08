//! `--hotkey`: registers Alt+Space and prints `pressed` at each press for 20 seconds,
//! or `taken` when another application holds it.
//!
//! `--apps`: reads the Applications folder, prints the count, the first 10 names and the
//! time taken, and writes the icons to `%TEMP%\berth-trial\test\apps\`.
//!
//! `--files <text>`: asks the Windows Search index 5 times for the files whose name holds
//! every word of `<text>` (5 at most, 2 s timeout), prints the files (with the seconds
//! since each was modified) and each duration, then the median. Only reads.

use std::time::{Duration, Instant};

pub fn hotkey() -> std::io::Result<()> {
    use berth_shell::{Hotkey, HotkeyError};

    match Hotkey::alt_space(|| println!("pressed")) {
        Ok(_hotkey) => std::thread::sleep(Duration::from_secs(20)),
        Err(HotkeyError::Taken) => println!("taken"),
        Err(error) => println!("failed: {error}"),
    }
    Ok(())
}

pub fn apps() -> std::io::Result<()> {
    let start = Instant::now();
    let apps = berth_shell::installed_apps(Default::default())?;
    let took = start.elapsed();
    let with_icon = apps.iter().filter(|a| a.png.is_some()).count();
    println!(
        "{} apps, {with_icon} with an icon, read in {} ms",
        apps.len(),
        took.as_millis()
    );
    for app in apps.iter().take(10) {
        println!("  {:<40} {}", app.name, app.id);
    }
    let dir = std::env::temp_dir().join(r"berth-trial\test\apps");
    std::fs::create_dir_all(&dir)?;
    for (n, app) in apps.iter().enumerate() {
        if let Some(png) = &app.png {
            std::fs::write(
                dir.join(format!("{n:03}-{}.png", file_safe(&app.name))),
                png,
            )?;
        }
    }
    println!("icons in {}", dir.display());
    Ok(())
}

pub fn files() -> std::io::Result<()> {
    let text = std::env::args()
        .skip_while(|arg| arg != "--files")
        .nth(1)
        .unwrap_or_default();
    let words: Vec<String> = text.split_whitespace().map(str::to_lowercase).collect();
    let mut runs = Vec::new();
    for run in 1..=5 {
        let start = Instant::now();
        let result = berth_shell::find_files(&words, 5, Duration::from_secs(2));
        let took = start.elapsed();
        runs.push(took);
        match result {
            Ok(files) => {
                println!(
                    "run {run}: {} files in {} ms",
                    files.len(),
                    took.as_millis()
                );
                if run == 1 {
                    for file in &files {
                        println!(
                            "  {:<40} {:>12} s {}",
                            file.name,
                            age(&file.path),
                            file.folder
                        );
                    }
                }
            }
            Err(error) => println!("run {run}: {error} after {} ms", took.as_millis()),
        }
    }
    runs.sort();
    println!("median {} ms", runs[runs.len() / 2].as_millis());
    Ok(())
}

/// Seconds since the file was last modified, to check the order; `?` when unreadable.
fn age(path: &str) -> String {
    std::fs::metadata(path)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.elapsed().ok())
        .map_or("?".into(), |d| d.as_secs().to_string())
}

/// The name with the characters a file name cannot hold replaced.
fn file_safe(name: &str) -> String {
    name.chars()
        .map(|c| if r#"<>:"/\|?*"#.contains(c) { '_' } else { c })
        .collect()
}
