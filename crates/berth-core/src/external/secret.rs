//! Keys and passwords: what may be kept, what a sign-in answers, and how they stay out of a
//! log. None of these types can be serialized, and their `Debug` never shows a value.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::text::is_shown;

/// Most bytes that Windows keeps for one secret (`CRED_MAX_CREDENTIAL_BLOB_SIZE`).
const MAX_SECRET: usize = 2_560;

/// Longest name of an account, in characters.
const MAX_LABEL: usize = 100;

/// Longest text typed in a field of a sign-in, in characters.
const MAX_TYPED: usize = 500;

/// Shortest text that is hidden in a log, in characters: a shorter one is in many words.
const MIN_HIDDEN: usize = 4;

/// Most texts hidden at once, so that a program that gives secrets without end fills no memory.
const MAX_TEXTS: usize = 512;

const MASK: &str = "•••";

/// Shown when the answer to a sign-in is not `{ secret, label }`.
pub const BAD_ANSWER: &str = "Le programme a mal répondu.";

/// Shown when its secret is too long for Windows.
pub const TOO_LONG: &str = "Le programme a donné un secret trop long pour Windows.";

/// The secrets of one widget, by setting id.
pub type Secrets = BTreeMap<String, Secret>;

/// A key or an account's secret.
#[derive(Clone, PartialEq, Eq)]
pub struct Secret(String);

/// A secret that is empty, or too long for Windows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BadSecret;

impl Secret {
    /// `text` as a secret.
    ///
    /// # Errors
    /// [`BadSecret`] when it is empty or over 2,560 bytes.
    pub fn new(text: String) -> Result<Self, BadSecret> {
        if (1..=MAX_SECRET).contains(&text.len()) {
            Ok(Self(text))
        } else {
            Err(BadSecret)
        }
    }

    /// The secret itself, to give to Windows or to its widget's program and nothing else.
    pub fn expose(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Debug for Secret {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Secret(…)")
    }
}

/// What a sign-in may ask the person to type.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AccountField {
    /// An e-mail address.
    Email,
    /// A user name.
    Username,
    /// A password.
    Password,
    /// A code, such as one received by message.
    Code,
}

impl AccountField {
    /// Its name in `widget.json`.
    pub fn name(self) -> &'static str {
        match self {
            Self::Email => "email",
            Self::Username => "username",
            Self::Password => "password",
            Self::Code => "code",
        }
    }
}

/// What the person typed to sign in.
#[derive(Deserialize)]
#[serde(transparent)]
pub struct Typed(BTreeMap<AccountField, String>);

impl Typed {
    /// Whether these are the `asked` fields, each filled.
    pub fn answers(&self, asked: &[AccountField]) -> bool {
        self.0.len() == asked.len()
            && asked.iter().all(|field| {
                let text = self.0.get(field);
                text.is_some_and(|text| (1..=MAX_TYPED).contains(&text.chars().count()))
            })
    }

    /// The texts themselves, to give to the program and to hide.
    pub fn expose(&self) -> impl Iterator<Item = (AccountField, &str)> {
        self.0.iter().map(|(field, text)| (*field, text.as_str()))
    }
}

impl std::fmt::Debug for Typed {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Typed(…)")
    }
}

/// What a program answers to a sign-in that worked.
#[derive(Debug)]
pub struct SignedIn {
    /// What it will be given from now on.
    pub secret: Secret,
    /// The account's name, shown in the settings.
    pub label: String,
}

impl SignedIn {
    /// Reads a program's answer.
    ///
    /// # Errors
    /// The French line shown: [`BAD_ANSWER`] or [`TOO_LONG`].
    pub fn read(answer: &Value) -> Result<Self, &'static str> {
        let text = |field: &str| answer.get(field).and_then(Value::as_str).ok_or(BAD_ANSWER);
        let (secret, label) = (text("secret")?, text("label")?);
        if secret.is_empty() || !is_shown(label) || label.chars().count() > MAX_LABEL {
            return Err(BAD_ANSWER);
        }
        Ok(Self {
            secret: Secret::new(secret.into()).map_err(|_| TOO_LONG)?,
            label: label.into(),
        })
    }
}

/// The texts that a log must not show.
#[derive(Default)]
pub struct Hidden(Vec<String>);

impl Hidden {
    /// Hides `text` from now on: each of its lines, since a log is masked line by line. One
    /// under 4 characters is not hidden.
    pub fn add(&mut self, text: &str) {
        let lines = text.lines().map(str::trim_end);
        for line in lines.filter(|line| line.chars().count() >= MIN_HIDDEN) {
            if !self.0.iter().any(|known| known == line) {
                if self.0.len() == MAX_TEXTS {
                    self.0.remove(0);
                }
                self.0.push(line.to_owned());
            }
        }
    }

    /// Hides no more.
    pub fn clear(&mut self) {
        self.0.clear();
    }

    /// `line` with `•••` for each hidden text, and for the start of one at the end of a line
    /// that was cut, which then ends with `…`.
    pub fn mask(&self, line: &str) -> String {
        let mut covered = vec![false; line.len()];
        for text in &self.0 {
            // One may start within another.
            for (at, _) in line.char_indices() {
                if line[at..].starts_with(text.as_str()) {
                    covered[at..at + text.len()].fill(true);
                }
            }
        }
        if let Some(body) = line.strip_suffix('…') {
            // Half a character, where it was cut.
            let body = body.trim_end_matches('\u{FFFD}');
            if let Some(from) = self.0.iter().filter_map(|text| started(body, text)).min() {
                covered[from..line.len() - '…'.len_utf8()].fill(true);
            }
        }
        let mut masked = String::with_capacity(line.len());
        let mut before = false;
        for (at, c) in line.char_indices() {
            if !covered[at] {
                masked.push(c);
            } else if !before {
                masked.push_str(MASK);
            }
            before = covered[at];
        }
        masked
    }
}

/// Where the longest start of `text` that ends `line` begins, from 4 characters on.
fn started(line: &str, text: &str) -> Option<usize> {
    let mut starts = line.char_indices().map(|(at, _)| at);
    starts.find(|&at| {
        let end = &line[at..];
        text.starts_with(end) && end.chars().count() >= MIN_HIDDEN
    })
}

impl std::fmt::Debug for Hidden {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Hidden({})", self.0.len())
    }
}

#[cfg(test)]
mod tests;
