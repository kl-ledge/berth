//! The Ctrl + left Alt placement chords, decided from the keyboard hook's events.
//!
//! Pure: no Win32, no window. AltGr reaches a low-level hook as a left Ctrl plus the right
//! Alt, so `RegisterHotKey` could not tell AltGr+D from Ctrl+Alt+D (issue #67, bench,
//! Belgian AZERTY). The hook can: [`berth_shell::Modifiers::left_alt`] and `right_alt` are
//! read from the sided keys. [`super::decide`] calls [`chord_verdict`] on each event.

use berth_core::placement::PlaceKey;
use berth_shell::{KeyAnswer, KeyEvent};

use super::keys;

// Virtual-key codes.
// Source: <https://learn.microsoft.com/windows/win32/inputdev/virtual-key-codes>
const VK_CONTROL: u16 = 0x11;
const VK_LCONTROL: u16 = 0xA2;
const VK_RCONTROL: u16 = 0xA3;
const VK_LMENU: u16 = 0xA4;

/// A chord key whose press was swallowed and whose release is still due.
#[derive(Debug, Clone, Copy)]
struct Held {
    key: u16,
    /// The modifiers were seen let go since the press: a press of this key is a fresh one,
    /// not an auto-repeat, whose release was lost.
    stale: bool,
}

/// The chord keys swallowed and not yet released, and whether the left Alt owes the neutral
/// key. Rollover is followed: every swallowed key waits for its own release.
#[derive(Debug, Default)]
pub struct ChordState {
    held: Vec<Held>,
    /// A chord was swallowed since the left Alt went down: its release needs the neutral
    /// key, or the application in front would open its menu bar.
    masked: bool,
}

impl ChordState {
    /// Marks every held key as possibly lost: Ctrl or the left Alt is no longer down.
    fn modifiers_let_go(&mut self) {
        for held in &mut self.held {
            held.stale = true;
        }
    }
}

/// The verdict on one key event, and the place to carry out when it is a fresh chord press.
///
/// - A bound key pressed with Ctrl and the left Alt, and with neither the right Alt
///   (AltGr), Shift nor Win: swallowed, and the place once. Its auto-repeats are swallowed
///   and place nothing more, whatever other chord keys were pressed meanwhile.
/// - The release of a key whose press was swallowed: swallowed, whatever the modifiers.
/// - The left Alt's release after a swallowed chord: [`KeyAnswer::PassAfterNeutralKey`],
///   once.
/// - A press of a swallowed key that passes (modifiers changed, a plain press after a lost
///   release) forgets that key: its release passes too.
/// - A key whose release was lost (Ctrl or the left Alt were let go since, seen on their
///   own release or on a later key press) places again: a stale entry never eats a chord.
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
    let m = ev.modifiers;
    if ev.up {
        if matches!(ev.key, VK_CONTROL | VK_LCONTROL | VK_RCONTROL | VK_LMENU) {
            state.modifiers_let_go();
        }
        if let Some(at) = state.held.iter().position(|h| h.key == ev.key) {
            state.held.remove(at);
            return (KeyAnswer::Swallow, None);
        }
        if ev.key == VK_LMENU && std::mem::take(&mut state.masked) {
            return (KeyAnswer::PassAfterNeutralKey, None);
        }
        return (KeyAnswer::Pass, None);
    }
    if ev.key == VK_LMENU && !m.alt {
        // A fresh Alt press: an older chord's Alt release was lost.
        state.masked = false;
    }
    if !(m.ctrl && m.left_alt) {
        state.modifiers_let_go();
    }
    let chord_held = m.ctrl && m.left_alt && !m.right_alt && !m.shift && !m.win;
    let Some(place) = place_of(ev.key).filter(|_| chord_held) else {
        // A press that passes: its release must pass too, or the key stays down.
        state.held.retain(|h| h.key != ev.key);
        return (KeyAnswer::Pass, None);
    };
    match state.held.iter_mut().find(|h| h.key == ev.key) {
        Some(held) if !held.stale => return (KeyAnswer::Swallow, None),
        Some(held) => held.stale = false,
        None => state.held.push(Held {
            key: ev.key,
            stale: false,
        }),
    }
    state.masked = true;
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

    const LCTRL: u16 = 0xA2;
    const LMENU: u16 = 0xA4;
    const F: u16 = 0x46;

    #[test]
    fn rollover_keeps_every_swallowed_key_until_its_own_release() {
        let mut state = ChordState::default();
        assert_eq!(
            chord_verdict(&mut state, &down(D, CHORD), false),
            (KeyAnswer::Swallow, Some(PlaceKey::FirstThird))
        );
        // F pressed while D is still down.
        assert_eq!(
            chord_verdict(&mut state, &down(F, CHORD), false),
            (KeyAnswer::Swallow, Some(PlaceKey::MiddleThird))
        );
        // D's auto-repeat places nothing.
        assert_eq!(
            chord_verdict(&mut state, &down(D, CHORD), false),
            (KeyAnswer::Swallow, None)
        );
        // Each release is swallowed, in either order.
        assert_eq!(
            chord_verdict(&mut state, &up(D, CHORD), false),
            (KeyAnswer::Swallow, None)
        );
        assert_eq!(
            chord_verdict(&mut state, &up(F, CHORD), false),
            (KeyAnswer::Swallow, None)
        );
        assert_eq!(
            chord_verdict(&mut state, &up(F, CHORD), false),
            (KeyAnswer::Pass, None)
        );
    }

    #[test]
    fn a_lost_release_does_not_eat_the_next_chord_after_the_modifiers_were_let_go() {
        let mut state = ChordState::default();
        chord_verdict(&mut state, &down(D, CHORD), false);
        // D's release is never seen; Ctrl and the left Alt are let go.
        let ctrl_up = key(LCTRL, true, false, CHORD);
        chord_verdict(&mut state, &ctrl_up, false);
        // The next chord press places.
        assert_eq!(
            chord_verdict(&mut state, &down(D, CHORD), false),
            (KeyAnswer::Swallow, Some(PlaceKey::FirstThird))
        );
    }

    #[test]
    fn a_lost_release_is_forgotten_when_a_key_is_pressed_without_the_chord_modifiers() {
        let mut state = ChordState::default();
        chord_verdict(&mut state, &down(D, CHORD), false);
        let bare = Modifiers {
            ctrl: false,
            alt: false,
            left_alt: false,
            ..CHORD
        };
        // Any key typed later without the chord: the modifiers are plainly up.
        assert_eq!(
            chord_verdict(&mut state, &down(0x41, bare), false),
            (KeyAnswer::Pass, None)
        );
        assert_eq!(
            chord_verdict(&mut state, &down(D, CHORD), false),
            (KeyAnswer::Swallow, Some(PlaceKey::FirstThird))
        );
    }

    #[test]
    fn the_release_still_swallowed_after_the_modifiers_are_let_go() {
        let mut state = ChordState::default();
        chord_verdict(&mut state, &down(D, CHORD), false);
        chord_verdict(&mut state, &key(LMENU, true, false, CHORD), false);
        let ctrl_only = Modifiers {
            alt: false,
            left_alt: false,
            ..CHORD
        };
        assert_eq!(
            chord_verdict(&mut state, &up(D, ctrl_only), false),
            (KeyAnswer::Swallow, None)
        );
    }

    #[test]
    fn the_left_alt_release_after_a_swallowed_chord_sends_the_neutral_key_once() {
        let mut state = ChordState::default();
        chord_verdict(&mut state, &down(D, CHORD), false);
        chord_verdict(&mut state, &up(D, CHORD), false);
        assert_eq!(
            chord_verdict(&mut state, &key(LMENU, true, false, CHORD), false),
            (KeyAnswer::PassAfterNeutralKey, None)
        );
        // A later Alt tap alone opens the menu as it should.
        assert_eq!(
            chord_verdict(&mut state, &key(LMENU, true, false, CHORD), false),
            (KeyAnswer::Pass, None)
        );
    }

    #[test]
    fn the_left_alt_release_with_no_swallowed_chord_passes() {
        let mut state = ChordState::default();
        assert_eq!(
            chord_verdict(&mut state, &key(LMENU, true, false, CHORD), false),
            (KeyAnswer::Pass, None)
        );
        // AltGr passed, so its release does too.
        chord_verdict(&mut state, &down(D, ALTGR), false);
        assert_eq!(
            chord_verdict(&mut state, &key(0xA5, true, false, ALTGR), false),
            (KeyAnswer::Pass, None)
        );
    }

    #[test]
    fn a_fresh_alt_press_forgets_a_neutral_key_still_owed() {
        let mut state = ChordState::default();
        chord_verdict(&mut state, &down(D, CHORD), false);
        let none = Modifiers {
            win: false,
            shift: false,
            ctrl: false,
            alt: false,
            left_alt: false,
            right_alt: false,
        };
        // The Alt release was lost; a new Alt press starts from nothing.
        chord_verdict(&mut state, &key(LMENU, false, false, none), false);
        assert_eq!(
            chord_verdict(&mut state, &key(LMENU, true, false, CHORD), false),
            (KeyAnswer::Pass, None)
        );
    }

    #[test]
    fn a_repeat_that_passes_gives_its_release_back() {
        for modifiers in [
            // Ctrl let go while D is held.
            Modifiers {
                ctrl: false,
                ..CHORD
            },
            // Shift added.
            Modifiers {
                shift: true,
                ..CHORD
            },
        ] {
            let mut state = ChordState::default();
            chord_verdict(&mut state, &down(D, CHORD), false);
            assert_eq!(
                chord_verdict(&mut state, &down(D, modifiers), false),
                (KeyAnswer::Pass, None)
            );
            assert_eq!(
                chord_verdict(&mut state, &up(D, modifiers), false),
                (KeyAnswer::Pass, None)
            );
        }
    }

    #[test]
    fn a_plain_press_after_a_lost_release_is_not_swallowed_on_release() {
        let mut state = ChordState::default();
        chord_verdict(&mut state, &down(D, CHORD), false);
        let bare = Modifiers {
            ctrl: false,
            alt: false,
            left_alt: false,
            ..CHORD
        };
        assert_eq!(
            chord_verdict(&mut state, &down(D, bare), false),
            (KeyAnswer::Pass, None)
        );
        assert_eq!(
            chord_verdict(&mut state, &up(D, bare), false),
            (KeyAnswer::Pass, None)
        );
    }

    #[test]
    fn a_passed_press_of_one_key_keeps_the_other_swallowed_keys_release() {
        let mut state = ChordState::default();
        chord_verdict(&mut state, &down(D, CHORD), false);
        chord_verdict(&mut state, &down(F, CHORD), false);
        let shifted = Modifiers {
            shift: true,
            ..CHORD
        };
        chord_verdict(&mut state, &down(D, shifted), false);
        assert_eq!(
            chord_verdict(&mut state, &up(F, shifted), false),
            (KeyAnswer::Swallow, None)
        );
        assert_eq!(
            chord_verdict(&mut state, &up(D, shifted), false),
            (KeyAnswer::Pass, None)
        );
    }
}
