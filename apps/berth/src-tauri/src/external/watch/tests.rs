use berth_core::core::Found;

use super::*;

fn scan(revision: u32, unread: &[(&str, &str)]) -> Scan {
    Scan {
        found: vec![Found {
            folder: "alpha".into(),
            manifest: Err("x".into()),
            revision,
        }],
        unread: unread
            .iter()
            .map(|(folder, error)| (folder.to_string(), error.to_string()))
            .collect(),
    }
}

fn seen(revision: u32) -> BTreeMap<String, u32> {
    BTreeMap::from([("alpha".into(), revision)])
}

#[test]
fn the_folder_is_scanned_again_only_after_a_change() {
    let mut last = Last::new();
    assert!(last.is_stale(&seen(1)));
    last.follow(&scan(1, &[]));
    assert!(!last.is_stale(&seen(1)));
    assert!(last.is_stale(&seen(2)));
    assert!(last.is_stale(&BTreeMap::new()));
}

#[test]
fn a_read_error_is_tried_again_without_a_change() {
    let mut last = Last::new();
    last.follow(&scan(1, &[("alpha", "locked")]));
    assert!(last.is_stale(&seen(1)));
    last.follow(&scan(1, &[]));
    assert!(!last.is_stale(&seen(1)));
}

#[test]
fn a_read_error_is_logged_once_per_change() {
    let mut last = Last::new();
    let locked = scan(1, &[("alpha", "locked")]);
    assert_eq!(last.follow(&locked), ["external widget alpha: locked"]);
    assert!(last.follow(&locked).is_empty());
    assert_eq!(
        last.follow(&scan(1, &[("alpha", "denied")])),
        ["external widget alpha: denied"]
    );
    assert_eq!(
        last.follow(&scan(1, &[])),
        ["external widget alpha: read error over"]
    );
    assert!(last.follow(&scan(1, &[])).is_empty());
}

#[test]
fn a_first_reading_that_blocks_does_not_hold_the_caller() {
    let (release, blocked) = mpsc::channel::<()>();
    let (done, finished) = mpsc::channel();
    let start = Instant::now();
    let in_time = spawn(
        Duration::from_millis(20),
        // Bounded, so that a caller that is held fails the test rather than hang it.
        move || {
            let _ = blocked.recv_timeout(Duration::from_secs(5));
        },
        move || done.send(()).unwrap(),
    );
    assert!(!in_time.unwrap());
    assert!(start.elapsed() < Duration::from_secs(4));
    release.send(()).unwrap();
    finished.recv_timeout(Duration::from_secs(5)).unwrap();
}

#[test]
fn a_quick_first_reading_is_waited_for() {
    assert!(spawn(Duration::from_secs(5), || (), || ()).unwrap());
}

#[test]
fn a_widget_has_left_only_after_two_looks() {
    let kind = |id| WidgetKind::parse(id).unwrap();
    let (jeu, other) = (kind("jeu"), kind("autre"));
    let mut last = Last::new();
    last.follow(&scan(1, &[]));
    let start = Instant::now();
    let at = |ms| start + Duration::from_millis(ms);
    let wait = Duration::from_secs(2);
    let mut left = |gone: &[&WidgetKind], ms| {
        let gone = gone.iter().map(|&kind| kind.clone()).collect();
        let left = last.left(gone, at(ms), wait);
        (left, last.is_stale(&seen(1)))
    };
    assert_eq!(left(&[&jeu], 0), (vec![], true), "it looks again by itself");
    assert_eq!(
        left(&[&jeu], 100),
        (vec![], true),
        "too soon to be another look"
    );
    // Copied back by hand meanwhile.
    assert_eq!(left(&[], 2000), (vec![], false));
    assert_eq!(left(&[&jeu], 4000), (vec![], true));
    assert_eq!(left(&[&jeu, &other], 6000), (vec![jeu.clone()], true));
    assert_eq!(left(&[&other], 8000), (vec![other.clone()], false));
}
