//! What Berth and a widget's program say to each other: one JSON object per line.
//!
//! What a program writes is not trusted: every line has a largest size, and one that is not
//! understood is told by its size alone, since it may hold a secret.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use super::live::InfoLine;
use super::secret::{BadSecret, Secret, Secrets, Typed};
use super::{ChoiceOption, Values};

/// Longest line, a reply's, in bytes.
const MAX_LINE: usize = 4 * 1024 * 1024;

/// Longest name of an action, in characters.
const MAX_NAME: usize = 64;

/// Longest line of data, which goes to every tile of the widget, and longest payload of an
/// action, in bytes.
const MAX_DATA: usize = 64 * 1024;

/// The mark some programs, such as Windows PowerShell, write before UTF-8 text.
const UTF8_MARK: &[u8] = b"\xEF\xBB\xBF";

/// Something said between Berth and a program. It may hold a secret, so its `Debug` writes
/// its size only.
#[derive(Clone)]
pub struct Unlogged<T> {
    inner: T,
    bytes: usize,
}

impl<T> Unlogged<T> {
    /// What was said, to use and not to log.
    pub fn into_inner(self) -> T {
        self.inner
    }
}

/// By what they hold: the same thing may be written in several ways.
impl<T: PartialEq> PartialEq for Unlogged<T> {
    fn eq(&self, other: &Self) -> bool {
        self.inner == other.inner
    }
}

impl<T> std::fmt::Debug for Unlogged<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "({} bytes)", self.bytes)
    }
}

/// What a program says.
#[derive(Debug, PartialEq)]
pub enum FromProgram {
    /// What its views show from now on.
    Data(Unlogged<Value>),
    /// Lists for the choices of its settings, by name.
    Options(Unlogged<BTreeMap<String, Vec<ChoiceOption>>>),
    /// Lines for its settings page, by name.
    Info(Unlogged<BTreeMap<String, InfoLine>>),
    /// Another secret for an account.
    Secret {
        /// The account's setting.
        setting: String,
        /// The new one; `None` when the service no longer takes the former.
        value: Result<Option<Secret>, BadSecret>,
    },
    /// The answer to an action or a sign-in.
    Reply {
        /// The action's number.
        id: u64,
        /// Its result, or the program's error.
        result: Result<Unlogged<Value>, Unlogged<String>>,
    },
}

/// A line of a program's output.
#[derive(Debug, PartialEq)]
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
    Options {
        values: BTreeMap<String, Vec<ChoiceOption>>,
    },
    Info {
        values: BTreeMap<String, InfoLine>,
    },
    Secret {
        setting: String,
        value: Value,
    },
    Reply {
        id: u64,
        #[serde(default)]
        result: Value,
        error: Option<String>,
    },
}

/// The type of a line, whose other fields are skipped without being kept.
#[derive(Deserialize)]
struct Kind {
    #[serde(rename = "type")]
    kind: String,
}

/// Whether a line over [`MAX_DATA`] is worth reading: a reply is. Said from its type alone,
/// since the values of a long line take many times its size in memory.
fn may_be_long(text: &[u8]) -> bool {
    serde_json::from_slice::<Kind>(text).is_ok_and(|line| line.kind == "reply")
}

fn parse(text: &[u8]) -> Option<FromProgram> {
    if text.len() > MAX_LINE || (text.len() > MAX_DATA && !may_be_long(text)) {
        return None;
    }
    let bytes = text.len();
    match serde_json::from_slice(text).ok()? {
        Written::Data { data } => Some(FromProgram::Data(Unlogged { inner: data, bytes })),
        Written::Options { values } => Some(FromProgram::Options(Unlogged {
            inner: values,
            bytes,
        })),
        Written::Info { values } => Some(FromProgram::Info(Unlogged {
            inner: values,
            bytes,
        })),
        Written::Secret { setting, value } => {
            let value = match value {
                Value::Null => Ok(None),
                Value::String(text) => Secret::new(text).map(Some),
                _ => return None,
            };
            Some(FromProgram::Secret { setting, value })
        }
        Written::Reply { id, result, error } => Some(FromProgram::Reply {
            id,
            result: match error {
                Some(inner) => Err(Unlogged { inner, bytes }),
                None => Ok(Unlogged {
                    inner: result,
                    bytes,
                }),
            },
        }),
    }
}

/// The first line a program reads: its settings, its secrets, and the folder it may keep
/// files in.
pub fn start(settings: &Values, secrets: &Secrets, data_dir: &str) -> Unlogged<String> {
    let secrets = exposed(secrets);
    line(&json!({ "type": "start", "settings": settings, "secrets": secrets, "dataDir": data_dir }))
}

/// Tells a program that its settings or its secrets changed.
pub fn settings(settings: &Values, secrets: &Secrets) -> Unlogged<String> {
    line(&json!({ "type": "settings", "settings": settings, "secrets": exposed(secrets) }))
}

fn exposed(secrets: &Secrets) -> BTreeMap<&str, &str> {
    let secrets = secrets.iter();
    secrets
        .map(|(id, one)| (id.as_str(), one.expose()))
        .collect()
}

/// Asks a program to sign in to the account `setting` with what the person typed. It replies
/// with the same `id`.
pub fn sign_in(id: u64, setting: &str, typed: &Typed) -> Unlogged<String> {
    let fields: BTreeMap<_, _> = typed.expose().map(|(f, text)| (f.name(), text)).collect();
    line(&json!({ "type": "signIn", "id": id, "setting": setting, "fields": fields }))
}

/// Tells a program that the person signed out of the account `setting`.
pub fn sign_out(setting: &str) -> Unlogged<String> {
    line(&json!({ "type": "signOut", "setting": setting }))
}

/// Whether a tile may ask for the action `name` with this `payload`.
pub fn action_fits(name: &str, payload: &Value) -> bool {
    (1..=MAX_NAME).contains(&name.chars().count()) && payload.to_string().len() <= MAX_DATA
}

/// Where the person asked for an action.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Origin {
    /// In a tile's view.
    Tile,
    /// In the menu of the widget's line in the top bar.
    Bar,
}

/// Asks a program for something, on behalf of `from`. It replies with the same `id`.
pub fn action(id: u64, name: &str, payload: &Value, from: Origin) -> Unlogged<String> {
    line(&json!({ "type": "action", "id": id, "name": name, "payload": payload, "from": from }))
}

/// `message` on one line: JSON escapes the line ends of its texts.
fn line(message: &Value) -> Unlogged<String> {
    let inner = format!("{message}\n");
    let bytes = inner.len();
    Unlogged { inner, bytes }
}

#[cfg(test)]
mod tests;
