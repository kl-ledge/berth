//! The Ctrl + left Alt placement chords, decided from the keyboard hook's events.
//!
//! Pure: no Win32, no window. AltGr reaches a low-level hook as a left Ctrl plus the right
//! Alt, so `RegisterHotKey` cannot tell AltGr+D from Ctrl+Alt+D (issue #67, bench, Belgian
//! AZERTY). The hook can: [`berth_shell::Modifiers::left_alt`] and `right_alt` are read
//! from the sided keys. Nothing calls [`chord_verdict`] yet: the hook takes it in the next
//! step, so the module allows dead code until then.
#![allow(dead_code)]

use berth_core::placement::PlaceKey;
use berth_shell::{KeyAnswer, KeyEvent};

use super::keys;

/// The chord key whose press was swallowed and whose release is still due.
#[derive(Debug, Default)]
pub struct ChordState {
    held: Option<u16>,
}

/// The verdict on one key event, and the place to carry out when it is a fresh chord press.
///
/// - A bound key pressed with Ctrl and the left Alt, and with neither the right Alt
///   (AltGr), Shift nor Win: swallowed, and the place once. Its auto-repeats are swallowed
///   and place nothing more.
/// - The release of the key whose press was swallowed: swallowed, whatever the modifiers.
/// - Anything else passes, and so does every injected event. In the `bench` mode,
///   injected events are read as physical ones.
pub fn chord_verdict(
    state: &mut ChordState,
    ev: &KeyEvent,
    bench: bool,
) -> (KeyAnswer, Option<PlaceKey>) {
    if ev.injected && !bench {
        return (KeyAnswer::Pass, None);
    }
    if ev.up {
        if state.held == Some(ev.key) {
            state.held = None;
            return (KeyAnswer::Swallow, None);
        }
        return (KeyAnswer::Pass, None);
    }
    let m = ev.modifiers;
    if !(m.ctrl && m.left_alt && !m.right_alt && !m.shift && !m.win) {
        return (KeyAnswer::Pass, None);
    }
    let Some(place) = place_of(ev.key) else {
        return (KeyAnswer::Pass, None);
    };
    if state.held == Some(ev.key) {
        return (KeyAnswer::Swallow, None);
    }
    state.held = Some(ev.key);
    (KeyAnswer::Swallow, Some(place))
}

/// The place whose chord key is `key`. [`keys::bindings`] follows [`keys::chorded`]'s order.
fn place_of(key: u16) -> Option<PlaceKey> {
    keys::bindings()
        .iter()
        .zip(keys::chorded())
        .find_map(|(chord, place)| (chord.key == key).then_some(place))
}

#[cfg(test)]
mod tests {
    use super::*;
    use berth_shell::Modifiers;

    const D: u16 = 0x44;
    const E: u16 = 0x45;

    const CHORD: Modifiers = Modifiers {
        win: false,
        shift: false,
        ctrl: true,
        alt: true,
        left_alt: true,
        right_alt: false,
    };
    /// AltGr: a left Ctrl plus the right Alt.
    const ALTGR: Modifiers = Modifiers {
        right_alt: true,
        left_alt: false,
        ..CHORD
    };

    fn key(key: u16, up: bool, injected: bool, modifiers: Modifiers) -> KeyEvent {
        KeyEvent {
            key,
            up,
            injected,
            modifiers,
        }
    }
    fn down(k: u16, m: Modifiers) -> KeyEvent {
        key(k, false, false, m)
    }
    fn up(k: u16, m: Modifiers) -> KeyEvent {
        key(k, true, false, m)
    }

    #[test]
    fn ctrl_left_alt_d_places_first_third() {
        let mut state = ChordState::default();
        assert_eq!(
            chord_verdict(&mut state, &down(D, CHORD), false),
            (KeyAnswer::Swallow, Some(PlaceKey::FirstThird))
        );
    }

    #[test]
    fn every_bound_key_places_its_own_place() {
        for (chord, place) in keys::bindings().iter().zip(keys::chorded()) {
            let mut state = ChordState::default();
            assert_eq!(
                chord_verdict(&mut state, &down(chord.key, CHORD), false),
                (KeyAnswer::Swallow, Some(place))
            );
        }
    }

    #[test]
    fn altgr_d_passes() {
        let mut state = ChordState::default();
        assert_eq!(
            chord_verdict(&mut state, &down(D, ALTGR), false),
            (KeyAnswer::Pass, None)
        );
        assert_eq!(
            chord_verdict(&mut state, &up(D, ALTGR), false),
            (KeyAnswer::Pass, None)
        );
    }

    #[test]
    fn both_alts_pass() {
        let mut state = ChordState::default();
        let both = Modifiers {
            right_alt: true,
            ..CHORD
        };
        assert_eq!(
            chord_verdict(&mut state, &down(D, both), false),
            (KeyAnswer::Pass, None)
        );
    }

    #[test]
    fn autorepeat_places_once() {
        let mut state = ChordState::default();
        assert!(chord_verdict(&mut state, &down(D, CHORD), false)
            .1
            .is_some());
        assert_eq!(
            chord_verdict(&mut state, &down(D, CHORD), false),
            (KeyAnswer::Swallow, None)
        );
        assert_eq!(
            chord_verdict(&mut state, &down(D, CHORD), false),
            (KeyAnswer::Swallow, None)
        );
    }

    #[test]
    fn release_is_swallowed_with_its_press() {
        let mut state = ChordState::default();
        chord_verdict(&mut state, &down(D, CHORD), false);
        // The Alt may be released first: the release is still swallowed.
        let ctrl_only = Modifiers {
            alt: false,
            left_alt: false,
            ..CHORD
        };
        assert_eq!(
            chord_verdict(&mut state, &up(D, ctrl_only), false),
            (KeyAnswer::Swallow, None)
        );
        // A second release has no press behind it.
        assert_eq!(
            chord_verdict(&mut state, &up(D, CHORD), false),
            (KeyAnswer::Pass, None)
        );
        // A fresh press places again.
        assert!(chord_verdict(&mut state, &down(D, CHORD), false)
            .1
            .is_some());
    }

    #[test]
    fn injected_passes_outside_the_bench() {
        let mut state = ChordState::default();
        let injected = key(D, false, true, CHORD);
        assert_eq!(
            chord_verdict(&mut state, &injected, false),
            (KeyAnswer::Pass, None)
        );
        assert_eq!(
            chord_verdict(&mut state, &injected, true),
            (KeyAnswer::Swallow, Some(PlaceKey::FirstThird))
        );
        assert_eq!(
            chord_verdict(&mut state, &key(D, true, true, CHORD), true),
            (KeyAnswer::Swallow, None)
        );
    }

    #[test]
    fn shift_or_win_passes() {
        for modifiers in [
            Modifiers {
                shift: true,
                ..CHORD
            },
            Modifiers { win: true, ..CHORD },
        ] {
            let mut state = ChordState::default();
            assert_eq!(
                chord_verdict(&mut state, &down(D, modifiers), false),
                (KeyAnswer::Pass, None)
            );
        }
    }

    #[test]
    fn ctrl_or_left_alt_missing_passes() {
        for modifiers in [
            Modifiers {
                ctrl: false,
                ..CHORD
            },
            Modifiers {
                alt: false,
                left_alt: false,
                ..CHORD
            },
        ] {
            let mut state = ChordState::default();
            assert_eq!(
                chord_verdict(&mut state, &down(D, modifiers), false),
                (KeyAnswer::Pass, None)
            );
        }
    }

    #[test]
    fn e_is_not_bound() {
        // AltGr+E is the euro sign, and Ctrl+Alt+E places nothing.
        let mut state = ChordState::default();
        assert_eq!(
            chord_verdict(&mut state, &down(E, CHORD), false),
            (KeyAnswer::Pass, None)
        );
        assert_eq!(
            chord_verdict(&mut state, &down(E, ALTGR), false),
            (KeyAnswer::Pass, None)
        );
    }
}
