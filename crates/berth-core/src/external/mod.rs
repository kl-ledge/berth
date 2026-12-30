//! Widgets people install themselves: their manifest and their setting values.
//!
//! No disk here: the app reads `widget.json` and passes its bytes.

mod manifest;
mod values;

pub use manifest::{parse_manifest, Manifest, ManifestError};
pub use values::{accept, effective, ChoiceOption, SettingKind, SettingSpec, Values};

/// The kinds Berth ships with; no external widget may take one of these ids.
pub const BUILT_IN_KINDS: &[&str] = &[
    "aircraft",
    "calendar",
    "clock",
    "ledge",
    "ledge-missions",
    "lol",
    "mercedes",
    "music",
    "network",
    "system",
    "weather",
];
