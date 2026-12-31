//! Widgets people install themselves: their manifest, their setting values, the names of
//! their files, and what their views may do to the tile around them.
//!
//! No disk here: the app reads `widget.json` and passes its bytes.

pub mod bar;
pub mod calls;
mod consent;
pub mod frames;
pub mod gesture;
pub mod life;
pub mod live;
mod manifest;
pub mod pace;
mod path;
mod program;
pub mod secret;
mod text;
mod tone;
mod values;
pub mod wire;

use crate::layout::{Allowed, Size, WidgetKind};

pub use consent::{Access, Agreement};
pub use manifest::{
    parse_manifest, parse_packed, BarSpec, Manifest, ManifestError, MANIFEST_MAX_BYTES,
};
pub use path::{is_plain_name, plain_names};
pub use program::{Launcher, Program};
pub use secret::AccountField;
pub use tone::Tone;
pub(crate) use values::given;
pub use values::{
    accept, effective, hidden, ChoiceOption, PlaceDefault, SettingKind, SettingSpec, Values,
};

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

/// The sizes of a widget shipped with Berth; `None` for any other kind.
pub fn built_in_sizes(kind: &str) -> Option<Allowed> {
    if !BUILT_IN_KINDS.contains(&kind) {
        return None;
    }
    let mut sizes = vec![Size::SMALL, Size::WIDE];
    if !matches!(kind, "network" | "system") {
        sizes.push(Size::LARGE);
    }
    Some(Allowed::List(sizes))
}

/// The kind `id` names when it could be an installed widget's, there or not; `None` for
/// another shape and for a widget shipped with Berth.
pub fn installable(id: &str) -> Option<WidgetKind> {
    WidgetKind::parse(id).filter(|kind| !BUILT_IN_KINDS.contains(&kind.as_str()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_widget_of_berth_and_a_malformed_id_are_not_installable() {
        let kind = installable("compte-a-rebours");
        assert_eq!(kind.unwrap().as_str(), "compte-a-rebours");
        for id in ["clock", "", "a&b", "../x", "Mon Jeu"] {
            assert_eq!(installable(id), None, "{id}");
        }
    }
}
