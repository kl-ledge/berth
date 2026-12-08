//! Search: ranking, calculator, Windows settings pages and result assembly.
//!
//! This module holds only pure logic; it never touches the file system, the
//! registry or the network. Applications and files are handed in by the
//! caller, and a result is opened by the caller from a [`Target`].

mod assemble;
#[cfg(test)]
mod assemble_tests;
pub mod calc;
pub mod matching;
pub mod pages;
mod panel;
mod query;
pub mod usage;

use serde::Serialize;

pub use assemble::MAX_FILES;
pub use calc::{evaluate, format_number, web_url};
pub use matching::{best_match, match_normalized, normalize, Match};
pub use pages::{SettingsPageEntry, SETTINGS_PAGES};
pub use panel::{panel_margin, panel_rect, CARD_WIDTH, PANEL_MARGIN};
pub use query::{file_words, MAX_QUERY_CHARS};
pub use usage::{Usage, USAGE_VERSION};

/// The kind of a result; the declaration order is the display order of groups.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Kind {
    /// An installed application.
    App,
    /// A Windows settings page.
    Setting,
    /// A file found on disk.
    File,
    /// The result of a typed calculation.
    Calc,
    /// A web search.
    Web,
}

/// An installed application, as listed by the Applications folder.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppEntry {
    /// Parsing name of the Applications folder entry.
    pub id: String,
    /// Display name.
    pub name: String,
    /// Handle of the icon, when one is available.
    pub icon_id: Option<String>,
}

/// A file found on disk.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FileEntry {
    /// Full path.
    pub path: String,
    /// File name.
    pub name: String,
    /// Containing folder.
    pub folder: String,
}

/// One displayed result.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Hit {
    /// Stable key (`app:<id>`, `setting:<uri>`, `file:<path>`, `calc:<text>`, `web:<text>`).
    pub key: String,
    /// Kind of result.
    pub kind: Kind,
    /// Main line.
    pub title: String,
    /// Secondary line.
    pub subtitle: Option<String>,
    /// Handle of the icon, when one is available.
    pub icon_id: Option<String>,
}

/// Results of one kind, in display order.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Group {
    /// Kind shared by every hit.
    pub kind: Kind,
    /// The hits, best first.
    pub hits: Vec<Hit>,
}

/// The answer to one query.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Results {
    /// Identifier of the query, echoed so the view can drop stale answers.
    pub query_id: u64,
    /// The best result, removed from its group.
    pub top: Option<Hit>,
    /// Non-empty groups in display order.
    pub groups: Vec<Group>,
}

/// What the shell must do to open a result.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Target {
    /// Launch the application with this id.
    App(String),
    /// Open this URI.
    Uri(String),
    /// Open this file.
    File(String),
    /// Show this file in its folder.
    Reveal(String),
    /// Copy this text to the clipboard.
    Copy(String),
}

/// Search state: the application list, opening counters and the last files shown.
#[derive(Debug)]
pub struct Search {
    apps: Vec<AppEntry>,
    /// Normalized name of each application, in the order of `apps`.
    names: Vec<String>,
    usage: Usage,
    last_files: Vec<FileEntry>,
}
