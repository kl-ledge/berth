//! The placement shortcuts: which chord does what.
//!
//! It registers nothing and touches no window: [`super::start`] registers the chords, and
//! a press is carried out by [`super`]. Win+← and Win+→ are not chords: Explorer holds
//! them, so a keyboard hook takes them ([`super::win_hook`]).

use berth_core::placement::PlaceKey;
use berth_shell::Chord;

/// The place a press of chord `index` asks for, from the state of right Alt: `None` with
/// right Alt down, or past the chords. AltGr reaches Windows as Ctrl plus right Alt, so
/// `RegisterHotKey` reports AltGr+D as Ctrl Alt D (bench, Belgian AZERTY, issue #8): with
/// right Alt down the chord places nothing. Ctrl with the left Alt still places, on every
/// layout. `index` is the chord's index in [`bindings`], which is its place's in
/// [`PlaceKey::ALL`].
pub fn place_for(index: usize, right_alt: bool) -> Option<PlaceKey> {
    if right_alt {
        return None;
    }
    PlaceKey::ALL.get(index).copied()
}

/// Ctrl Alt and the key of `key`'s place; `None` for the places only a Ctrl drag gives.
pub fn chord(key: PlaceKey) -> Option<Chord> {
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
        PlaceKey::LastTwoThirds => 0x59,
        PlaceKey::TopHalf | PlaceKey::BottomHalf => return None,
    };
    Some(Chord {
        ctrl: true,
        alt: true,
        shift: false,
        win: false,
        key: code,
    })
}

/// The places that have a chord, in [`PlaceKey::ALL`]'s order.
pub fn chorded() -> Vec<PlaceKey> {
    PlaceKey::ALL
        .iter()
        .copied()
        .filter(|&key| chord(key).is_some())
        .collect()
}

/// The shortcuts to register: every Ctrl Alt one, in [`PlaceKey::ALL`]'s order, so
/// a chord's index is its place's. The places without a chord sit last in that order,
/// so skipping them keeps every index.
pub fn bindings() -> Vec<Chord> {
    PlaceKey::ALL.iter().filter_map(|&key| chord(key)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_place_has_its_own_ctrl_alt_chord() {
        let chords: Vec<_> = chorded().into_iter().filter_map(chord).collect();
        assert!(chords.iter().all(|c| c.ctrl && c.alt && !c.shift && !c.win));
        let keys: Vec<u16> = chords.iter().map(|c| c.key).collect();
        assert_eq!(
            keys,
            vec![0x25, 0x27, 0x26, 0x28, 0x55, 0x49, 0x4A, 0x4B, 0x44, 0x46, 0x47, 0x52, 0x59]
        );
        // Ctrl Alt is AltGr: on Belgian AZERTY, AltGr+E types « € », so E stays free.
        assert!(!keys.contains(&0x45));
        let mut unique = keys.clone();
        unique.sort_unstable();
        unique.dedup();
        assert_eq!(unique.len(), keys.len());
    }

    #[test]
    fn only_the_ctrl_alt_chords_are_bound_in_place_order() {
        let expected: Vec<_> = PlaceKey::ALL.iter().filter_map(|&k| chord(k)).collect();
        assert_eq!(bindings(), expected);
        assert!(bindings().iter().all(|c| !c.win));
    }

    #[test]
    fn two_halves_have_no_chord_and_the_others_keep_their_index() {
        assert_eq!(chord(PlaceKey::TopHalf), None);
        assert_eq!(chord(PlaceKey::BottomHalf), None);
        let keys: Vec<u16> = bindings().iter().map(|c| c.key).collect();
        assert_eq!(
            keys,
            vec![0x25, 0x27, 0x26, 0x28, 0x55, 0x49, 0x4A, 0x4B, 0x44, 0x46, 0x47, 0x52, 0x59]
        );
        assert_eq!(chorded(), PlaceKey::ALL[..13].to_vec());
    }

    #[test]
    fn altgr_places_nothing_and_ctrl_left_alt_places_the_chord_s_place() {
        // Windows reports AltGr+D as Ctrl Alt D: right Alt down means AltGr.
        for (index, &key) in PlaceKey::ALL.iter().enumerate() {
            assert_eq!(place_for(index, true), None);
            assert_eq!(place_for(index, false), Some(key));
        }
    }

    #[test]
    fn an_index_past_the_places_places_nothing() {
        assert_eq!(place_for(PlaceKey::ALL.len(), false), None);
        assert_eq!(place_for(usize::MAX, false), None);
    }
}
