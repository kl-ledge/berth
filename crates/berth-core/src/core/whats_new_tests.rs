use super::tests::{mid, monitor};
use super::*;
use crate::bar::{Observation, WindowId};
use crate::whats_new::Release;

fn primary_id() -> MonitorId {
    mid("a")
}

fn core_with_last_seen(last_seen: Option<&str>, installed: &str) -> Core {
    Core::new(
        Settings {
            last_seen_version: last_seen.map(str::to_owned),
            ..Settings::default()
        },
        vec![monitor("a", 1920, 1080, 1.0, true)],
        installed,
    )
}

fn r(version: &str, video: bool) -> Release {
    Release {
        version: version.into(),
        video,
    }
}

fn covering(monitor: MonitorId, window: isize) -> Observation {
    Observation {
        window: WindowId(window),
        covers: Some(monitor),
        maximized_on: None,
    }
}

fn uncovering(window: isize) -> Observation {
    Observation {
        window: WindowId(window),
        covers: None,
        maximized_on: None,
    }
}

#[test]
fn nothing_to_show_marks_the_version_seen_at_once() {
    let mut core = core_with_last_seen(Some("0.18.0"), "0.18.1");
    assert!(core.set_releases(vec![r("0.18.0", true)]));
    assert_eq!(core.settings().last_seen_version.as_deref(), Some("0.18.1"));
    assert_eq!(core.whats_new_due(), None);
}

#[test]
fn a_pending_window_is_due_and_writes_nothing_yet() {
    let mut core = core_with_last_seen(Some("0.17.3"), "0.18.0");
    assert!(!core.set_releases(vec![r("0.18.0", true)]));
    assert_eq!(core.whats_new_due().unwrap().versions, ["0.18.0"]);
    assert_eq!(core.settings().last_seen_version.as_deref(), Some("0.17.3"));
}

#[test]
fn due_waits_while_primary_is_fullscreen() {
    let mut core = core_with_last_seen(Some("0.17.3"), "0.18.0");
    core.set_releases(vec![r("0.18.0", true)]);
    core.observe_window(covering(primary_id(), 7));
    assert_eq!(core.whats_new_due(), None);
    core.observe_window(uncovering(7));
    assert!(core.whats_new_due().is_some());
}

#[test]
fn nothing_is_written_while_waiting() {
    let mut core = core_with_last_seen(Some("0.17.3"), "0.18.0");
    core.set_releases(vec![r("0.18.0", true)]);
    core.observe_window(covering(primary_id(), 7));
    assert_eq!(core.whats_new_due(), None);
    assert_eq!(core.settings().last_seen_version.as_deref(), Some("0.17.3"));
}

#[test]
fn closing_marks_seen_and_clears_pending() {
    let mut core = core_with_last_seen(Some("0.17.3"), "0.18.0");
    core.set_releases(vec![r("0.18.0", true)]);
    assert!(core.whats_new_closed());
    assert_eq!(
        (
            core.whats_new_due(),
            core.settings().last_seen_version.as_deref()
        ),
        (None, Some("0.18.0"))
    );
}

#[test]
fn the_snapshot_names_the_version_voir_opens() {
    let mut core = core_with_last_seen(Some("0.18.0"), "0.18.2");
    core.set_releases(vec![r("0.18.0", true)]);
    assert_eq!(core.snapshot().whats_new.as_deref(), Some("0.18.0"));
    assert_eq!(core.whats_new_on_demand().unwrap().versions, ["0.18.0"]);
}

#[test]
fn an_unreadable_installed_version_is_never_written() {
    let mut core = core_with_last_seen(Some("0.17.3"), "dev");
    assert!(!core.set_releases(vec![r("0.18.0", true)]));
    assert_eq!(core.settings().last_seen_version.as_deref(), Some("0.17.3"));
    assert!(!core.whats_new_closed());
    assert_eq!(core.settings().last_seen_version.as_deref(), Some("0.17.3"));
}
