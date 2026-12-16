//! The keyboard hook's decision on one key event: the Win+arrows first, when Berth has
//! turned Windows' snapping off, then the Ctrl left-Alt chords.
//!
//! Pure: [`super::win_hook`] installs the hook and carries the [`Job`] out.

use berth_core::placement::{Direction, PlaceKey};
use berth_shell::{KeyAnswer, KeyEvent};

use super::chords::{chord_verdict, ChordState};
use super::win_arrows::{Verdict, WinArrows};

/// What the hook asks the placing thread for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Job {
    /// A Win+arrow: [`super::step_press`].
    Step(Direction),
    /// A Ctrl left-Alt chord: [`super::press`].
    Place(PlaceKey),
}

/// The state of every key the hook follows.
#[derive(Debug)]
pub struct PlacementKeys {
    /// `None` while Windows' snapping is on: the Win+arrows are Windows'.
    arrows: Option<WinArrows>,
    chords: ChordState,
    bench: bool,
}

impl PlacementKeys {
    /// A fresh state. The chords are always taken; the Win+arrows only when
    /// `snapping_off`. `bench` reads injected events as physical ones.
    pub fn new(snapping_off: bool, bench: bool) -> PlacementKeys {
        PlacementKeys {
            arrows: snapping_off.then(|| WinArrows::new(bench)),
            chords: ChordState::default(),
            bench,
        }
    }

    /// The answer to `event` and the job to hand to the placing thread, if any.
    /// `placeable` says whether Berth may place the window in front; it is asked only
    /// for a Win+arrow press.
    pub fn decide(
        &mut self,
        event: KeyEvent,
        placeable: impl FnOnce() -> bool,
    ) -> (KeyAnswer, Option<Job>) {
        if let Some(arrows) = &mut self.arrows {
            match arrows.verdict(event, placeable) {
                Verdict::Pass => {}
                Verdict::Swallow => return (KeyAnswer::Swallow, None),
                Verdict::SwallowAndStep(direction) => {
                    return (KeyAnswer::Swallow, Some(Job::Step(direction)))
                }
                Verdict::PassAfterNeutralKey => return (KeyAnswer::PassAfterNeutralKey, None),
            }
        }
        let (answer, place) = chord_verdict(&mut self.chords, &event, self.bench);
        (answer, place.map(Job::Place))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use berth_shell::Modifiers;

    const NONE: Modifiers = Modifiers {
        win: false,
        shift: false,
        ctrl: false,
        alt: false,
        left_alt: false,
        right_alt: false,
    };
    const CHORD: Modifiers = Modifiers {
        ctrl: true,
        alt: true,
        left_alt: true,
        ..NONE
    };
    const WIN: Modifiers = Modifiers { win: true, ..NONE };
    const VK_LEFT: u16 = 0x25;
    const D: u16 = 0x44;

    fn press(key: u16, modifiers: Modifiers) -> KeyEvent {
        KeyEvent {
            key,
            up: false,
            injected: false,
            modifiers,
        }
    }

    #[test]
    fn the_chords_are_taken_with_snapping_on() {
        let mut keys = PlacementKeys::new(false, false);
        assert_eq!(
            keys.decide(press(D, CHORD), || true),
            (KeyAnswer::Swallow, Some(Job::Place(PlaceKey::FirstThird)))
        );
    }

    #[test]
    fn the_win_arrows_stay_windows_with_snapping_on() {
        let mut keys = PlacementKeys::new(false, false);
        assert_eq!(
            keys.decide(press(VK_LEFT, WIN), || true),
            (KeyAnswer::Pass, None)
        );
    }

    #[test]
    fn both_are_taken_with_snapping_off() {
        let mut keys = PlacementKeys::new(true, false);
        assert_eq!(
            keys.decide(press(VK_LEFT, WIN), || true),
            (KeyAnswer::Swallow, Some(Job::Step(Direction::Left)))
        );
        assert_eq!(
            keys.decide(press(D, CHORD), || true),
            (KeyAnswer::Swallow, Some(Job::Place(PlaceKey::FirstThird)))
        );
    }

    #[test]
    fn a_chord_arrow_is_a_chord_not_a_step() {
        // Ctrl Alt ← is the left half, never Win+←'s step.
        let mut keys = PlacementKeys::new(true, false);
        assert_eq!(
            keys.decide(press(VK_LEFT, CHORD), || true),
            (KeyAnswer::Swallow, Some(Job::Place(PlaceKey::LeftHalf)))
        );
    }

    #[test]
    fn altgr_typing_passes_in_both_modes() {
        let altgr = Modifiers {
            ctrl: true,
            alt: true,
            right_alt: true,
            ..NONE
        };
        for snapping_off in [false, true] {
            let mut keys = PlacementKeys::new(snapping_off, false);
            assert_eq!(
                keys.decide(press(D, altgr), || true),
                (KeyAnswer::Pass, None)
            );
        }
    }
}
