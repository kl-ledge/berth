//! The colours a widget may give a text of Berth's, by what they mean.

use serde::{Deserialize, Serialize};

/// The colour of a text, by what it means.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Tone {
    /// The ink around it.
    #[default]
    Normal,
    /// The secondary ink.
    Soft,
    /// The accent the person chose.
    Accent,
    /// Something went well.
    Success,
    /// Something to look at.
    Warning,
    /// Something went wrong.
    Error,
}
