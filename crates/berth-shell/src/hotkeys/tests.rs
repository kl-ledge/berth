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

#[test]
fn a_chord_is_named_with_its_modifiers_and_key() {
    assert_eq!(label(ctrl_alt(0x54)), "Ctrl+Alt+T");
    assert_eq!(label(ctrl_alt(0x37)), "Ctrl+Alt+7");
    assert_eq!(label(ctrl_alt(0x25)), "Ctrl+Alt+Left");
    let all = Chord {
        ctrl: true,
        alt: true,
        shift: true,
        win: true,
        key: VK_F13,
    };
    assert_eq!(label(all), "Ctrl+Alt+Shift+Win+F13");
    assert_eq!(label(ctrl_alt(0x2E)), "Ctrl+Alt+0x2e");
}

const TAKEN: i32 = 0x8007_0581_u32 as i32;
const DENIED: i32 = 0x8007_0005_u32 as i32;

#[test]
fn a_refusal_is_logged_once_however_often_it_is_registered_again() {
    let mut refusals = Refusals::new();
    assert!(refusals.note(ctrl_alt(0x54), Err(TAKEN)));
    assert!(!refusals.note(ctrl_alt(0x54), Err(TAKEN)));
    assert!(!refusals.note(ctrl_alt(0x54), Err(TAKEN)));
}

#[test]
fn each_refused_chord_gets_its_own_line() {
    let mut refusals = Refusals::new();
    assert!(refusals.note(ctrl_alt(0x54), Err(TAKEN)));
    assert!(refusals.note(ctrl_alt(0x44), Err(TAKEN)));
}

#[test]
fn a_new_error_for_the_same_chord_is_logged() {
    let mut refusals = Refusals::new();
    assert!(refusals.note(ctrl_alt(0x54), Err(TAKEN)));
    assert!(refusals.note(ctrl_alt(0x54), Err(DENIED)));
    assert!(!refusals.note(ctrl_alt(0x54), Err(DENIED)));
}

#[test]
fn a_chord_refused_again_after_registering_is_logged_again() {
    let mut refusals = Refusals::new();
    assert!(!refusals.note(ctrl_alt(0x54), Ok(())));
    assert!(refusals.note(ctrl_alt(0x54), Err(TAKEN)));
    assert!(!refusals.note(ctrl_alt(0x54), Ok(())));
    assert!(refusals.note(ctrl_alt(0x54), Err(TAKEN)));
}

#[test]
fn the_taken_error_code_is_the_one_windows_returns() {
    assert_eq!(ERROR_HOTKEY_ALREADY_REGISTERED.to_hresult().0, TAKEN);
}
