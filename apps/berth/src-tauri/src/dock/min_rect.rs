//! The table the shell hook reads to say where a minimizing window flies: the dock's
//! targets, the motion setting and the taskbar windows' app keys.
//!
//! [`MinRectState`] is managed state. Its writers ([`refresh`], [`set_windows`]) run on
//! Berth's own threads; its reader ([`answer`]) runs on the shell hook thread, which can be
//! waited on by one of Berth's threads, or re-enter inside the event handler. So the read
//! path never takes the core lock and never calls Win32: it clones an `Arc` of an immutable
//! table out of a mutex that is held only for that clone, or for a writer's update: the
//! data-only edit that builds the new table from the current one, then the swap. Never
//! across any other call. The core lock and the Win32 reads happen before an update, with
//! this lock free: [`refresh`] takes the core lock itself, so its callers hold neither.

use std::sync::{Arc, Mutex, PoisonError};

use berth_core::dock::{min_rect, AppKey, DockTarget};
use berth_core::layout::Rect;
use berth_core::settings::Motion;
use berth_shell::{MinRectQuery, WindowHandle};
use tauri::{AppHandle, Manager};

use crate::app::Shared;

/// What a minimize answer is computed from; replaced whole, never edited in place.
#[derive(Debug, Default)]
struct MinRects {
    targets: Vec<DockTarget>,
    motion: Motion,
    windows: Vec<(WindowHandle, AppKey)>,
}

/// The current table, behind a data-only lock (see the module docs): the lock guards an
/// `Arc` that is cloned out or swapped, nothing else.
#[derive(Default)]
pub struct MinRectState(Mutex<Arc<MinRects>>);

impl MinRectState {
    /// A snapshot of the table; holds the lock for the clone only.
    fn snapshot(&self) -> Arc<MinRects> {
        Arc::clone(&self.0.lock().unwrap_or_else(PoisonError::into_inner))
    }

    /// Replaces the table with one built from the current one. The lock is held across
    /// `edit`, so two writers cannot lose each other's field; `edit` only clones data (no
    /// core lock, no Win32), so a reader waits at most one clone.
    fn update(&self, edit: impl FnOnce(&MinRects) -> MinRects) {
        let mut table = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        *table = Arc::new(edit(&table));
    }
}

/// Where the window of `query` minimizes to, from `table` alone.
fn answer_from(table: &MinRects, query: MinRectQuery) -> Option<Rect> {
    let (_, key) = table.windows.iter().find(|(w, _)| *w == query.window)?;
    let (x, y, w, h) = query.monitor;
    min_rect(&table.targets, key, Rect { x, y, w, h }, table.motion)
}

/// Reads the dock targets and the motion setting from the core, then swaps them in.
/// The core lock is released before the table's is taken.
pub fn refresh(app: &AppHandle) {
    let (targets, motion) = {
        let shared = app.state::<Shared>();
        let core = shared.lock();
        (core.dock_targets(), core.settings().motion)
    };
    app.state::<MinRectState>().update(|t| MinRects {
        targets,
        motion,
        windows: t.windows.clone(),
    });
}

/// Swaps the taskbar windows and their app keys.
pub fn set_windows(app: &AppHandle, windows: Vec<(WindowHandle, AppKey)>) {
    app.state::<MinRectState>().update(|t| MinRects {
        targets: t.targets.clone(),
        motion: t.motion,
        windows,
    });
}

/// Whether Berth answers the shell hook's minimize query at all. Off until the B1 spike
/// (lot B plan, Task 1) shows on the bench that Windows takes the rectangle and that the
/// `SHELLHOOKINFO` pointer is readable: an unverified pointer must not crash a bench build.
/// While off, `app.rs` spawns the event listener without a source, so berth-shell answers
/// the query `LRESULT(0)` without reading its lParam, and Windows animates a minimize as it
/// does without Berth. Task 6 flips it after a GO, and ADR 0018 records it.
pub const ANSWER_MIN_RECT: bool = false;

/// The shell hook's answer, `(x, y, w, h)` in physical pixels. Takes the table's lock
/// only, and only to clone the pointer. `None` while [`ANSWER_MIN_RECT`] is off, or when
/// the table is not managed yet: it runs inside the hook window's procedure, where a
/// panic must not happen.
pub fn answer(app: &AppHandle, query: MinRectQuery) -> Option<(i32, i32, i32, i32)> {
    if !ANSWER_MIN_RECT {
        return None;
    }
    let table = app.try_state::<MinRectState>().map(|s| s.snapshot());
    answer_if(ANSWER_MIN_RECT, table.as_deref(), query).map(|r| (r.x, r.y, r.w, r.h))
}

/// [`answer_from`] when `on` and a `table` is there, else nothing.
fn answer_if(on: bool, table: Option<&MinRects>, query: MinRectQuery) -> Option<Rect> {
    if !on {
        return None;
    }
    answer_from(table?, query)
}

#[cfg(test)]
mod tests {
    use super::*;

    const MONITOR: (i32, i32, i32, i32) = (0, 0, 1920, 1080);

    fn rect(t: (i32, i32, i32, i32)) -> Rect {
        Rect {
            x: t.0,
            y: t.1,
            w: t.2,
            h: t.3,
        }
    }

    fn key(name: &str) -> AppKey {
        AppKey::exe(name)
    }

    fn icon() -> Rect {
        Rect {
            x: 900,
            y: 1000,
            w: 48,
            h: 48,
        }
    }

    fn table(motion: Motion) -> MinRects {
        MinRects {
            targets: vec![DockTarget {
                monitor: rect(MONITOR),
                primary: true,
                shown: true,
                icons: vec![(key("c"), icon())],
                hidden: Rect {
                    x: 936,
                    y: 1070,
                    w: 48,
                    h: 10,
                },
            }],
            motion,
            windows: vec![(WindowHandle(0x10), key("c"))],
        }
    }

    fn query(window: isize) -> MinRectQuery {
        MinRectQuery {
            window: WindowHandle(window),
            monitor: MONITOR,
        }
    }

    #[test]
    fn a_listed_window_gets_its_app_s_icon() {
        assert_eq!(
            answer_from(&table(Motion::System), query(0x10)),
            Some(icon())
        );
    }

    #[test]
    fn the_answer_stays_off_until_the_switch_is_flipped() {
        let t = table(Motion::System);
        assert_eq!(answer_if(false, Some(&t), query(0x10)), None);
        assert_eq!(answer_if(true, Some(&t), query(0x10)), Some(icon()));
    }

    #[test]
    fn a_table_not_managed_yet_answers_nothing() {
        assert_eq!(answer_if(true, None, query(0x10)), None);
    }

    #[test]
    fn an_unlisted_window_gets_nothing() {
        assert_eq!(answer_from(&table(Motion::System), query(0x11)), None);
    }

    #[test]
    fn no_motion_answers_nothing() {
        assert_eq!(answer_from(&table(Motion::None), query(0x10)), None);
    }

    #[test]
    fn an_empty_table_answers_nothing() {
        assert_eq!(answer_from(&MinRects::default(), query(0x10)), None);
    }

    #[test]
    fn the_lookup_works_from_the_stored_snapshot_alone() {
        let state = MinRectState::default();
        state.update(|_| table(Motion::System));
        let snapshot = state.snapshot();
        // A writer swapping meanwhile does not touch the snapshot a reader holds, and the
        // lookup takes no lock: it needs the snapshot only.
        let held = state.0.lock().unwrap();
        assert_eq!(answer_from(&snapshot, query(0x10)), Some(icon()));
        drop(held);
        state.update(|_| MinRects::default());
        assert_eq!(answer_from(&snapshot, query(0x10)), Some(icon()));
        assert_eq!(answer_from(&state.snapshot(), query(0x10)), None);
    }

    #[test]
    fn concurrent_writers_keep_each_other_s_fields() {
        let state = Arc::new(MinRectState::default());
        for round in 0..200 {
            let targets = table(Motion::System).targets;
            let a = Arc::clone(&state);
            let b = Arc::clone(&state);
            let first = std::thread::spawn(move || {
                a.update(|t| MinRects {
                    targets,
                    motion: Motion::Reduced,
                    windows: t.windows.clone(),
                })
            });
            let second = std::thread::spawn(move || {
                b.update(|t| MinRects {
                    targets: t.targets.clone(),
                    motion: t.motion,
                    windows: vec![(WindowHandle(0x10), key("c"))],
                })
            });
            first.join().unwrap();
            second.join().unwrap();
            let t = state.snapshot();
            assert_eq!(t.targets.len(), 1, "targets lost in round {round}");
            assert_eq!(t.windows.len(), 1, "windows lost in round {round}");
            state.update(|_| MinRects::default());
        }
    }
}
