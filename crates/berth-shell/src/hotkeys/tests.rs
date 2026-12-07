use std::sync::Mutex;

use super::*;

// Hotkeys are system-wide and cargo runs tests in parallel. F13 and F14 serve nobody on
// the test machine.
static LOCK: Mutex<()> = Mutex::new(());

const VK_F13: u16 = 0x7C;
const VK_F14: u16 = 0x7D;

fn ctrl_alt(key: u16) -> Chord {
    Chord {
        ctrl: true,
        alt: true,
        shift: false,
        win: false,
        key,
    }
}

#[test]
fn hotkey_set_reports_a_taken_chord_and_frees_all_on_drop() {
    let _guard = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let (first, taken) =
        HotkeySet::register(vec![ctrl_alt(VK_F13), ctrl_alt(VK_F14)], |_| {}).expect("first set");
    assert_eq!(taken, Vec::<usize>::new());
    let (second, taken) = HotkeySet::register(vec![ctrl_alt(VK_F13)], |_| {}).expect("second set");
    assert_eq!(taken, vec![0]);
    drop(second);
    drop(first);
    let (third, taken) =
        HotkeySet::register(vec![ctrl_alt(VK_F13), ctrl_alt(VK_F14)], |_| {}).expect("third set");
    assert_eq!(taken, Vec::<usize>::new());
    drop(third);
}

#[test]
fn an_empty_set_registers_nothing() {
    let _guard = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let (set, taken) = HotkeySet::register(Vec::new(), |_| {}).expect("empty set");
    assert!(taken.is_empty());
    drop(set);
}

#[test]
fn modifiers_follow_the_chord() {
    let chord = Chord {
        ctrl: true,
        alt: false,
        shift: true,
        win: true,
        key: VK_F13,
    };
    assert_eq!(
        modifiers(chord),
        MOD_CONTROL | MOD_SHIFT | MOD_WIN | MOD_NOREPEAT
    );
    assert_eq!(
        modifiers(ctrl_alt(VK_F13)),
        MOD_CONTROL | MOD_ALT | MOD_NOREPEAT
    );
}
