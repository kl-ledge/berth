//! The placement shortcuts: which chord does what.
//!
//! It registers nothing and touches no window: [`super::start`] registers the chords, and
//! a press is carried out by [`super`]. Win+← and Win+→ are not chords: Explorer holds
//! them, so a keyboard hook takes them ([`super::win_hook`]).

use berth_core::placement::PlaceKey;
use berth_shell::Chord;

/// Ctrl Alt and the key of `key`'s place.
pub fn chord(key: PlaceKey) -> Chord {
    // Virtual-key codes.
    // Source: <https://learn.microsoft.com/windows/win32/inputdev/virtual-key-codes>
    let code = match key {
        PlaceKey::LeftHalf => 0x25,
        PlaceKey::Fill => 0x26,
        PlaceKey::RightHalf => 0x27,
        PlaceKey::Center => 0x28,
        PlaceKey::TopLeft => 0x55,
        PlaceKey::TopRight => 0x49,
        PlaceKey::BottomLeft => 0x4A,
        PlaceKey::BottomRight => 0x4B,
        PlaceKey::FirstThird => 0x44,
        PlaceKey::MiddleThird => 0x46,
        PlaceKey::LastThird => 0x47,
        PlaceKey::FirstTwoThirds => 0x52,
        PlaceKey::LastTwoThirds => 0x54,
    };
    Chord {
        ctrl: true,
        alt: true,
        shift: false,
        win: false,
        key: code,
    }
}

/// The shortcuts to register: every Ctrl Alt one, in [`PlaceKey::ALL`]'s order, so
/// a chord's index is its place's.
pub fn bindings() -> Vec<Chord> {
    PlaceKey::ALL.iter().map(|&key| chord(key)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_place_has_its_own_ctrl_alt_chord() {
        let chords: Vec<_> = PlaceKey::ALL.iter().map(|&k| chord(k)).collect();
        assert!(chords.iter().all(|c| c.ctrl && c.alt && !c.shift && !c.win));
        let keys: Vec<u16> = chords.iter().map(|c| c.key).collect();
        assert_eq!(
            keys,
            vec![
                0x25, 0x27, 0x26, 0x28, 0x55, 0x49, 0x4A, 0x4B, 0x44, 0x46, 0x47, 0x52, 0x54
            ]
        );
        let mut unique = keys.clone();
        unique.sort_unstable();
        unique.dedup();
        assert_eq!(unique.len(), keys.len());
    }

    #[test]
    fn only_the_ctrl_alt_chords_are_bound_in_place_order() {
        let expected: Vec<_> = PlaceKey::ALL.iter().map(|&k| chord(k)).collect();
        assert_eq!(bindings(), expected);
        assert!(bindings().iter().all(|c| !c.win));
    }
}
