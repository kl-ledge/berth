use super::*;

#[test]
fn a_listed_window_that_goes_counts_without_asking_windows() {
    for event in [
        EVENT_OBJECT_HIDE,
        EVENT_OBJECT_CLOAKED,
        EVENT_OBJECT_DESTROY,
    ] {
        assert!(changes_list(event, true, true, || panic!("not asked")));
        assert!(!changes_list(event, true, false, || panic!("not asked")));
        assert!(!changes_list(event, false, true, || true));
    }
}

#[test]
fn a_window_shown_counts_when_it_is_a_candidate() {
    for event in [EVENT_OBJECT_SHOW, EVENT_OBJECT_UNCLOAKED] {
        assert!(changes_list(event, true, false, || true));
        assert!(changes_list(event, true, true, || true));
        assert!(!changes_list(event, true, false, || false));
        assert!(!changes_list(event, false, false, || true));
    }
}

#[test]
fn a_rename_counts_only_for_a_window_not_listed_yet() {
    assert!(changes_list(EVENT_OBJECT_NAMECHANGE, true, false, || true));
    assert!(!changes_list(EVENT_OBJECT_NAMECHANGE, true, false, || {
        false
    }));
    assert!(!changes_list(
        EVENT_OBJECT_NAMECHANGE,
        true,
        true,
        || panic!("not asked")
    ));
    assert!(!changes_list(
        EVENT_OBJECT_LOCATIONCHANGE,
        true,
        false,
        || true
    ));
    assert!(!changes_list(EVENT_SYSTEM_FOREGROUND, true, false, || true));
}

#[test]
fn hidden_and_cloaked_windows_release_like_destroyed_ones() {
    for event in [
        EVENT_OBJECT_HIDE,
        EVENT_OBJECT_CLOAKED,
        EVENT_OBJECT_DESTROY,
    ] {
        assert!(releases(event, true));
        assert!(!releases(event, false));
    }
    assert!(releases(EVENT_SYSTEM_MINIMIZESTART, false));
    assert!(!releases(EVENT_OBJECT_SHOW, true));
    assert!(!releases(EVENT_OBJECT_LOCATIONCHANGE, true));
}

#[test]
fn only_redraw_with_the_high_bit_is_a_flash() {
    assert!(is_flash(0x8006));
    assert!(!is_flash(6));
    assert!(!is_flash(0x8004)); // HSHELL_RUDEAPPACTIVATED
    assert!(!is_flash(53));
}

#[test]
fn a_flash_is_credited_to_the_end_of_the_owner_chain() {
    let owners = |w: isize| match w {
        3 => Some(2),
        2 => Some(1),
        _ => None,
    };
    assert_eq!(root_owner(3, owners), 1);
    assert_eq!(root_owner(1, owners), 1);
    // A loop in the chain stops rather than spins.
    assert!([4, 5].contains(&root_owner(4, |w| Some(if w == 4 { 5 } else { 4 }))));
}
