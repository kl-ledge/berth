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
