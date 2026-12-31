//! What Berth and a widget's program say to each other: one JSON object per line.
//!
//! What a program writes is not trusted: every line has a largest size, and one that is not
//! understood is told by its size alone, since it may hold a secret.

use serde::Deserialize;
use serde_json::{json, Value};

use super::Values;

/// Longest line, a reply's, in bytes.
const MAX_LINE: usize = 4 * 1024 * 1024;

/// Longest line of data, which goes to every tile of the widget, in bytes.
const MAX_DATA: usize = 64 * 1024;

/// The mark some programs, such as Windows PowerShell, write before UTF-8 text.
const UTF8_MARK: &[u8] = b"\xEF\xBB\xBF";

/// What a program says.
#[derive(Debug, Clone, PartialEq)]
pub enum FromProgram {
    /// What its views show from now on.
    Data(Value),
    /// The answer to an action.
    Reply {
        /// The action's number.
        id: u64,
        /// Its result, or the program's error.
        result: Result<Value, String>,
    },
}

/// A line of a program's output.
#[derive(Debug, Clone, PartialEq)]
pub enum Line {
    /// One that was understood.
    Message(FromProgram),
    /// One that was not, or was too long.
    Bad {
        /// Its size, without the end of the line.
        bytes: usize,
    },
}

/// Cuts a program's output into lines, in a bounded memory.
#[derive(Debug, Default)]
pub struct LineReader {
    /// The start of the line under way; empty once it is too long.
    line: Vec<u8>,
    /// The size of the line under way.
    bytes: usize,
    /// Whether a line has ended: only the first may start with a mark.
    begun: bool,
}

impl LineReader {
    /// Takes what was just read, and returns the lines it ends. Blank ones are left out.
    pub fn push(&mut self, bytes: &[u8]) -> Vec<Line> {
        let mut lines = Vec::new();
        for part in bytes.split_inclusive(|&byte| byte == b'\n') {
            let text = part.strip_suffix(b"\n");
            self.add(text.unwrap_or(part));
            if text.is_some() {
                lines.extend(self.end());
            }
        }
        lines
    }

    fn add(&mut self, part: &[u8]) {
        self.bytes += part.len();
        // One more for the `\r` of a longest line.
        if self.bytes > MAX_LINE + 1 {
            self.line = Vec::new();
        } else {
            self.line.extend_from_slice(part);
        }
    }

    fn end(&mut self) -> Option<Line> {
        let line = std::mem::take(&mut self.line);
        let bytes = std::mem::take(&mut self.bytes);
        let first = !std::mem::replace(&mut self.begun, true);
        if bytes > line.len() {
            return Some(Line::Bad { bytes });
        }
        let text = line.strip_suffix(b"\r").unwrap_or(&line);
        let text = match text.strip_prefix(UTF8_MARK) {
            Some(rest) if first => rest,
            _ => text,
        };
        if text.trim_ascii().is_empty() {
            return None;
        }
        let bad = Line::Bad { bytes: text.len() };
        Some(parse(text).map_or(bad, Line::Message))
    }
}

/// A line as it is written.
#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
enum Written {
    Data {
        data: Value,
    },
    Reply {
        id: u64,
        #[serde(default)]
        result: Value,
        error: Option<String>,
    },
}

fn parse(text: &[u8]) -> Option<FromProgram> {
    if text.len() > MAX_LINE {
        return None;
    }
    match serde_json::from_slice(text).ok()? {
        Written::Data { .. } if text.len() > MAX_DATA => None,
        Written::Data { data } => Some(FromProgram::Data(data)),
        Written::Reply { id, result, error } => Some(FromProgram::Reply {
            id,
            result: error.map_or(Ok(result), Err),
        }),
    }
}

/// The first line a program reads: its settings, and the folder it may keep files in.
pub fn start(settings: &Values, data_dir: &str) -> String {
    line(&json!({ "type": "start", "settings": settings, "dataDir": data_dir }))
}

/// Tells a program that its settings changed.
pub fn settings(settings: &Values) -> String {
    line(&json!({ "type": "settings", "settings": settings }))
}

/// Asks a program for something, on behalf of a tile. It replies with the same `id`.
pub fn action(id: u64, name: &str, payload: &Value) -> String {
    line(&json!({ "type": "action", "id": id, "name": name, "payload": payload, "from": "tile" }))
}

/// `message` on one line: JSON escapes the line ends of its texts.
fn line(message: &Value) -> String {
    format!("{message}\n")
}

#[cfg(test)]
mod tests;
