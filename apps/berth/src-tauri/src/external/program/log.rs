//! The log of one widget's program: what it writes on its error output, and what Berth did
//! with it. What Berth and the program say to each other is never in it.

use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// Largest log, in bytes. Past it, the older half goes.
const MAX_BYTES: u64 = 256 * 1024;

/// Longest line of an error output that is kept, in bytes; the rest of it is dropped.
const MAX_LINE: usize = 2_000;

/// Most lines written in a second: a program that floods its output does not wear the disk.
const MAX_PER_SECOND: usize = 100;

/// A log file. Writing never fails the caller: a line that cannot be written is dropped.
#[derive(Debug)]
pub struct Log {
    path: PathBuf,
    /// The second under way, and the lines asked for in it.
    second: Option<(Instant, usize)>,
}

impl Log {
    /// The log at `path`, whose folder is made at the first line.
    pub fn new(path: PathBuf) -> Self {
        Self { path, second: None }
    }

    /// Adds `line`, which the program wrote, dated `date`, unless too many came in this second; how many were left out
    /// is written with the next one.
    pub fn write(&mut self, line: &str, date: &str, now: Instant) {
        let (since, asked) = self.second.unwrap_or((now, 0));
        if now.duration_since(since) < Duration::from_secs(1) {
            self.second = Some((since, asked + 1));
            if asked >= MAX_PER_SECOND {
                return;
            }
        } else {
            self.second = Some((now, 1));
            self.tell_left_out(asked, date);
        }
        self.add(line, date);
    }

    /// Adds a line of Berth's own, however many the program wrote, after how many of those
    /// were left out.
    pub fn note(&mut self, line: &str, date: &str) {
        if let Some((since, asked)) = self.second {
            self.tell_left_out(asked, date);
            self.second = Some((since, asked.min(MAX_PER_SECOND)));
        }
        self.add(line, date);
    }

    fn tell_left_out(&self, asked: usize, date: &str) {
        if let Some(over @ 1..) = asked.checked_sub(MAX_PER_SECOND) {
            self.append(&format!("{date} {over} lignes de trop, non écrites\n"));
        }
    }

    fn add(&self, line: &str, date: &str) {
        // A line stays one line, and holds no escape sequence of a terminal.
        let line: String = line
            .chars()
            .map(|c| if c.is_control() { ' ' } else { c })
            .collect();
        self.append(&format!("{date} {line}\n"));
    }

    fn append(&self, text: &str) {
        let _ = append(&self.path, text);
    }
}

fn append(path: &Path, text: &str) -> io::Result<()> {
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?;
    }
    if fs::metadata(path).is_ok_and(|meta| meta.len() + text.len() as u64 > MAX_BYTES) {
        halve(path)?;
    }
    let mut file = OpenOptions::new().create(true).append(true).open(path)?;
    file.write_all(text.as_bytes())
}

/// Drops the older half of a log, up to the end of a line.
fn halve(path: &Path) -> io::Result<()> {
    let bytes = fs::read(path)?;
    let half = &bytes[bytes.len() / 2..];
    let next = half.iter().position(|&byte| byte == b'\n');
    fs::write(path, next.map_or(&[][..], |end| &half[end + 1..]))
}

/// Cuts an error output into lines, in a bounded memory.
#[derive(Debug, Default)]
pub struct TextLines {
    line: Vec<u8>,
    /// Whether the end of the line under way was dropped.
    cut: bool,
}

impl TextLines {
    /// Takes what was just read, and returns the lines it ends. Blank ones are left out.
    pub fn push(&mut self, bytes: &[u8]) -> Vec<String> {
        let mut lines = Vec::new();
        for part in bytes.split_inclusive(|&byte| byte == b'\n') {
            let text = part.strip_suffix(b"\n");
            let new = text.unwrap_or(part);
            let kept = new.len().min(MAX_LINE - self.line.len());
            self.line.extend_from_slice(&new[..kept]);
            self.cut |= kept < new.len();
            if text.is_some() {
                lines.extend(self.rest());
            }
        }
        lines
    }

    /// The line under way, once nothing more comes.
    pub fn rest(&mut self) -> Option<String> {
        let line = std::mem::take(&mut self.line);
        let cut = std::mem::take(&mut self.cut);
        let line = String::from_utf8_lossy(&line);
        let line = line.trim_end();
        let end = if cut { "…" } else { "" };
        (!line.is_empty()).then(|| format!("{line}{end}"))
    }
}

#[cfg(test)]
mod tests;
