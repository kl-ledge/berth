//! The placement shortcuts: which chord does what.
//!
//! It registers nothing and touches no window: [`super::start`] registers the chords, and
//! a press is carried out by [`super`].

use berth_core::placement::PlaceKey;
use berth_shell::Chord;

/// What a placement shortcut asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyAction {
    /// Put the window in front in this place.
    Place(PlaceKey),
    /// Maximize the window in front (Win+↑).
    Maximize,
    /// Restore the window in front when maximized, else minimize it (Win+↓).
    RestoreOrMinimize,
}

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
    };
    Chord {
        ctrl: true,
        alt: true,
        shift: false,
        win: false,
        key: code,
    }
}

/// Win and an arrow key.
fn win(key: u16) -> Chord {
    Chord {
        ctrl: false,
        alt: false,
        shift: false,
        win: true,
        key,
    }
}

/// The shortcuts to register: the eight Ctrl Alt ones in [`PlaceKey::ALL`]'s order, then,
/// when Windows' snapping is off (`snapping_off`), Win+←, Win+→, Win+↑ and Win+↓, which
/// Berth takes over because turning snapping off also turns them off. While snapping is
/// on, the Win chords stay Windows'.
pub fn bindings(snapping_off: bool) -> Vec<(Chord, KeyAction)> {
    let wins = [
        (win(0x25), KeyAction::Place(PlaceKey::LeftHalf)),
        (win(0x27), KeyAction::Place(PlaceKey::RightHalf)),
        (win(0x26), KeyAction::Maximize),
        (win(0x28), KeyAction::RestoreOrMinimize),
    ];
    PlaceKey::ALL
        .iter()
        .map(|&key| (chord(key), KeyAction::Place(key)))
        .chain(wins.into_iter().filter(|_| snapping_off))
        .collect()
}

/// How the run log names a Win chord, such as « Win+← ».
pub fn win_label(chord: Chord) -> String {
    match chord.key {
        0x25 => "Win+←".into(),
        0x26 => "Win+↑".into(),
        0x27 => "Win+→".into(),
        0x28 => "Win+↓".into(),
        other => format!("Win+{other:#04x}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_place_has_its_own_ctrl_alt_chord() {
        let chords: Vec<_> = PlaceKey::ALL.iter().map(|&k| chord(k)).collect();
        assert!(chords.iter().all(|c| c.ctrl && c.alt && !c.shift && !c.win));
        let keys: Vec<u16> = chords.iter().map(|c| c.key).collect();
        assert_eq!(keys, vec![0x25, 0x27, 0x26, 0x28, 0x55, 0x49, 0x4A, 0x4B]);
    }

    #[test]
    fn the_ctrl_alt_chords_come_first_in_place_order() {
        let first: Vec<_> = bindings(true).into_iter().take(8).collect();
        let expected: Vec<_> = PlaceKey::ALL
            .iter()
            .map(|&k| (chord(k), KeyAction::Place(k)))
            .collect();
        assert_eq!(first, expected);
    }

    #[test]
    fn win_arrows_follow_the_ctrl_alt_ones() {
        let win: Vec<_> = bindings(true).into_iter().filter(|(c, _)| c.win).collect();
        assert!(win.iter().all(|(c, _)| !c.ctrl && !c.alt && !c.shift));
        assert_eq!(
            win.iter().map(|(c, a)| (c.key, *a)).collect::<Vec<_>>(),
            vec![
                (0x25, KeyAction::Place(PlaceKey::LeftHalf)),
                (0x27, KeyAction::Place(PlaceKey::RightHalf)),
                (0x26, KeyAction::Maximize),
                (0x28, KeyAction::RestoreOrMinimize),
            ]
        );
        assert_eq!(bindings(true).len(), 12);
    }

    #[test]
    fn with_windows_snapping_on_only_the_ctrl_alt_chords_are_bound() {
        let bound = bindings(false);
        assert_eq!(bound, bindings(true)[..8].to_vec());
        assert!(bound.iter().all(|(c, _)| !c.win));
    }

    #[test]
    fn a_win_chord_is_named_with_its_arrow() {
        let labels: Vec<String> = bindings(true)
            .into_iter()
            .filter(|(c, _)| c.win)
            .map(|(c, _)| win_label(c))
            .collect();
        assert_eq!(labels, ["Win+←", "Win+→", "Win+↑", "Win+↓"]);
        assert_eq!(win_label(win(0x41)), "Win+0x41");
    }
}
