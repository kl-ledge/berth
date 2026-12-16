use super::*;
use berth_shell::{KeyEvent, Modifiers};

const LEFT: u16 = 0x25;
const UP: u16 = 0x26;
const RIGHT: u16 = 0x27;
const DOWN: u16 = 0x28;
const LWIN: u16 = 0x5B;
const RWIN: u16 = 0x5C;

const WIN: Modifiers = Modifiers {
    win: true,
    shift: false,
    ctrl: false,
    alt: false,
    left_alt: false,
    right_alt: false,
};
const NONE: Modifiers = Modifiers {
    win: false,
    shift: false,
    ctrl: false,
    alt: false,
    left_alt: false,
    right_alt: false,
};

fn down(key: u16, modifiers: Modifiers) -> KeyEvent {
    KeyEvent {
        key,
        up: false,
        injected: false,
        modifiers,
    }
}

fn up(key: u16, modifiers: Modifiers) -> KeyEvent {
    KeyEvent {
        up: true,
        ..down(key, modifiers)
    }
}

fn placeable() -> bool {
    true
}

#[test]
fn win_left_and_win_right_place_the_window_in_front() {
    let mut arrows = WinArrows::default();
    assert_eq!(
        arrows.verdict(down(LEFT, WIN), placeable),
        Verdict::SwallowAndStep(Direction::Left)
    );
    let mut arrows = WinArrows::default();
    assert_eq!(
        arrows.verdict(down(RIGHT, WIN), placeable),
        Verdict::SwallowAndStep(Direction::Right)
    );
}

#[test]
fn the_key_up_of_a_swallowed_arrow_is_swallowed_once() {
    let mut arrows = WinArrows::default();
    arrows.verdict(down(LEFT, WIN), placeable);
    assert_eq!(arrows.verdict(up(LEFT, WIN), placeable), Verdict::Swallow);
    assert_eq!(arrows.verdict(up(LEFT, WIN), placeable), Verdict::Pass);
}

#[test]
fn the_arrow_up_is_swallowed_even_after_win_was_released() {
    let mut arrows = WinArrows::default();
    arrows.verdict(down(RIGHT, WIN), placeable);
    arrows.verdict(up(LWIN, NONE), placeable);
    assert_eq!(arrows.verdict(up(RIGHT, NONE), placeable), Verdict::Swallow);
}

#[test]
fn a_held_arrow_repeats_swallowed_without_placing_again() {
    let mut arrows = WinArrows::default();
    arrows.verdict(down(LEFT, WIN), placeable);
    assert_eq!(arrows.verdict(down(LEFT, WIN), placeable), Verdict::Swallow);
    assert_eq!(arrows.verdict(down(LEFT, WIN), placeable), Verdict::Swallow);
    assert_eq!(arrows.verdict(up(LEFT, WIN), placeable), Verdict::Swallow);
    assert_eq!(
        arrows.verdict(down(LEFT, WIN), placeable),
        Verdict::SwallowAndStep(Direction::Left)
    );
}

#[test]
fn the_other_arrow_while_one_is_held_places_too() {
    let mut arrows = WinArrows::default();
    arrows.verdict(down(LEFT, WIN), placeable);
    assert_eq!(
        arrows.verdict(down(RIGHT, WIN), placeable),
        Verdict::SwallowAndStep(Direction::Right)
    );
    assert_eq!(arrows.verdict(up(LEFT, WIN), placeable), Verdict::Swallow);
    assert_eq!(arrows.verdict(up(RIGHT, WIN), placeable), Verdict::Swallow);
}

#[test]
fn win_with_shift_ctrl_or_alt_is_left_to_windows() {
    for modifiers in [
        Modifiers { shift: true, ..WIN },
        Modifiers { ctrl: true, ..WIN },
        Modifiers { alt: true, ..WIN },
    ] {
        let mut arrows = WinArrows::default();
        assert_eq!(
            arrows.verdict(down(LEFT, modifiers), placeable),
            Verdict::Pass
        );
        assert_eq!(
            arrows.verdict(up(LEFT, modifiers), placeable),
            Verdict::Pass
        );
        assert_eq!(arrows.verdict(up(LWIN, NONE), placeable), Verdict::Pass);
    }
}

#[test]
fn win_up_and_win_down_step_too() {
    let mut arrows = WinArrows::default();
    assert_eq!(
        arrows.verdict(down(UP, WIN), placeable),
        Verdict::SwallowAndStep(Direction::Up)
    );
    assert_eq!(
        arrows.verdict(down(DOWN, WIN), placeable),
        Verdict::SwallowAndStep(Direction::Down)
    );
    assert_eq!(arrows.verdict(up(UP, WIN), placeable), Verdict::Swallow);
    assert_eq!(arrows.verdict(up(DOWN, WIN), placeable), Verdict::Swallow);
    assert_eq!(
        arrows.verdict(up(LWIN, NONE), placeable),
        Verdict::PassAfterNeutralKey
    );
}

#[test]
fn win_up_with_shift_is_left_to_windows() {
    // Win+Shift+↑ stretches a window to the screen's height in Windows.
    let mut arrows = WinArrows::default();
    let shifted = Modifiers { shift: true, ..WIN };
    assert_eq!(arrows.verdict(down(UP, shifted), placeable), Verdict::Pass);
    assert_eq!(arrows.verdict(up(UP, shifted), placeable), Verdict::Pass);
}

#[test]
fn an_arrow_without_win_passes_and_asks_nothing() {
    let mut arrows = WinArrows::default();
    let asked = || -> bool { panic!("placeable asked for a plain arrow") };
    assert_eq!(arrows.verdict(down(LEFT, NONE), asked), Verdict::Pass);
    assert_eq!(arrows.verdict(up(LEFT, NONE), asked), Verdict::Pass);
}

#[test]
fn an_injected_event_always_passes() {
    let mut arrows = WinArrows::default();
    let injected = KeyEvent {
        injected: true,
        ..down(LEFT, WIN)
    };
    assert_eq!(arrows.verdict(injected, placeable), Verdict::Pass);
    // The neutral key Berth injects itself, and an injected Win key-up after a swallow.
    arrows.verdict(down(LEFT, WIN), placeable);
    let neutral = KeyEvent {
        injected: true,
        ..down(0xE8, WIN)
    };
    assert_eq!(arrows.verdict(neutral, placeable), Verdict::Pass);
    let win_up = KeyEvent {
        injected: true,
        ..up(LWIN, NONE)
    };
    assert_eq!(arrows.verdict(win_up, placeable), Verdict::Pass);
}

#[test]
fn a_window_berth_may_not_place_keeps_its_keys() {
    let mut arrows = WinArrows::default();
    assert_eq!(arrows.verdict(down(LEFT, WIN), || false), Verdict::Pass);
    assert_eq!(arrows.verdict(up(LEFT, WIN), placeable), Verdict::Pass);
    assert_eq!(arrows.verdict(up(LWIN, NONE), placeable), Verdict::Pass);
}

#[test]
fn win_released_after_a_swallow_gets_the_neutral_key_once() {
    for win in [LWIN, RWIN] {
        let mut arrows = WinArrows::default();
        arrows.verdict(down(LEFT, WIN), placeable);
        arrows.verdict(up(LEFT, WIN), placeable);
        assert_eq!(
            arrows.verdict(up(win, NONE), placeable),
            Verdict::PassAfterNeutralKey
        );
        assert_eq!(arrows.verdict(up(win, NONE), placeable), Verdict::Pass);
    }
}

#[test]
fn win_alone_and_other_keys_pass() {
    let mut arrows = WinArrows::default();
    assert_eq!(arrows.verdict(down(LWIN, NONE), placeable), Verdict::Pass);
    assert_eq!(arrows.verdict(down(0x44, WIN), placeable), Verdict::Pass);
    assert_eq!(arrows.verdict(up(0x44, WIN), placeable), Verdict::Pass);
    assert_eq!(arrows.verdict(up(LWIN, NONE), placeable), Verdict::Pass);
}

#[test]
fn a_plain_arrow_press_and_release_pass_then_win_left_places() {
    let mut arrows = WinArrows::default();
    assert_eq!(arrows.verdict(down(LEFT, NONE), placeable), Verdict::Pass);
    assert_eq!(arrows.verdict(up(LEFT, NONE), placeable), Verdict::Pass);
    assert_eq!(
        arrows.verdict(down(LEFT, WIN), placeable),
        Verdict::SwallowAndStep(Direction::Left)
    );
}

#[test]
fn an_arrow_held_before_win_keeps_passing_with_its_key_up() {
    let mut arrows = WinArrows::default();
    assert_eq!(arrows.verdict(down(LEFT, NONE), placeable), Verdict::Pass);
    // Win goes down while ← repeats: the repeats and the release stay the application's.
    assert_eq!(arrows.verdict(down(LWIN, NONE), placeable), Verdict::Pass);
    assert_eq!(arrows.verdict(down(LEFT, WIN), placeable), Verdict::Pass);
    assert_eq!(arrows.verdict(down(LEFT, WIN), placeable), Verdict::Pass);
    assert_eq!(arrows.verdict(up(LEFT, WIN), placeable), Verdict::Pass);
    assert_eq!(arrows.verdict(up(LWIN, NONE), placeable), Verdict::Pass);
}

#[test]
fn an_arrow_passed_on_an_unplaceable_window_keeps_passing_when_the_front_changes() {
    let mut arrows = WinArrows::default();
    assert_eq!(arrows.verdict(down(LEFT, WIN), || false), Verdict::Pass);
    // A placeable window comes to the front while ← repeats.
    assert_eq!(arrows.verdict(down(LEFT, WIN), placeable), Verdict::Pass);
    assert_eq!(arrows.verdict(up(LEFT, WIN), placeable), Verdict::Pass);
    assert_eq!(arrows.verdict(up(LWIN, NONE), placeable), Verdict::Pass);
}

#[test]
fn a_fresh_win_press_clears_a_missed_release() {
    let mut arrows = WinArrows::default();
    arrows.verdict(down(LEFT, WIN), placeable);
    arrows.verdict(up(LEFT, WIN), placeable);
    // Win's release never reached the hook (secure desktop, say): a new press starts over.
    assert_eq!(arrows.verdict(down(LWIN, NONE), placeable), Verdict::Pass);
    assert_eq!(arrows.verdict(up(LWIN, NONE), placeable), Verdict::Pass);
}

#[test]
fn win_repeats_keep_the_neutral_key_due() {
    let mut arrows = WinArrows::default();
    arrows.verdict(down(LEFT, WIN), placeable);
    assert_eq!(arrows.verdict(down(LWIN, WIN), placeable), Verdict::Pass);
    assert_eq!(
        arrows.verdict(up(LWIN, NONE), placeable),
        Verdict::PassAfterNeutralKey
    );
}

fn injected(event: KeyEvent) -> KeyEvent {
    KeyEvent {
        injected: true,
        ..event
    }
}

#[test]
fn the_bench_mode_is_on_only_in_a_debug_build_with_its_variable_at_1() {
    use std::ffi::OsStr;
    assert!(bench_mode(true, Some(OsStr::new("1"))));
    assert!(!bench_mode(true, None));
    assert!(!bench_mode(true, Some(OsStr::new("0"))));
    assert!(!bench_mode(true, Some(OsStr::new("yes"))));
    // A release build never has it, whatever the environment says.
    assert!(!bench_mode(false, Some(OsStr::new("1"))));
    assert!(!bench_mode(false, None));
    // What that release build gets: an injected Win+← and Win release both pass.
    let mut arrows = WinArrows::new(bench_mode(false, Some(OsStr::new("1"))));
    assert_eq!(
        arrows.verdict(injected(down(LEFT, WIN)), placeable),
        Verdict::Pass
    );
    assert_eq!(
        arrows.verdict(injected(up(LWIN, NONE)), placeable),
        Verdict::Pass
    );
}

#[test]
fn the_bench_mode_reads_injected_keys_as_physical_ones() {
    let mut arrows = WinArrows::new(true);
    assert_eq!(
        arrows.verdict(injected(down(LEFT, WIN)), placeable),
        Verdict::SwallowAndStep(Direction::Left)
    );
    assert_eq!(
        arrows.verdict(injected(up(LEFT, WIN)), placeable),
        Verdict::Swallow
    );
    // Berth's own neutral key, injected too, still passes.
    assert_eq!(
        arrows.verdict(injected(down(0xE8, WIN)), placeable),
        Verdict::Pass
    );
    assert_eq!(
        arrows.verdict(injected(up(LWIN, NONE)), placeable),
        Verdict::PassAfterNeutralKey
    );
}

#[test]
fn the_bench_mode_mixes_physical_and_injected_keys() {
    // Physical Win down, injected ← down and up, physical Win up.
    let mut arrows = WinArrows::new(true);
    assert_eq!(arrows.verdict(down(LWIN, NONE), placeable), Verdict::Pass);
    assert_eq!(
        arrows.verdict(injected(down(LEFT, WIN)), placeable),
        Verdict::SwallowAndStep(Direction::Left)
    );
    assert_eq!(
        arrows.verdict(injected(up(LEFT, WIN)), placeable),
        Verdict::Swallow
    );
    assert_eq!(
        arrows.verdict(up(LWIN, NONE), placeable),
        Verdict::PassAfterNeutralKey
    );
}
