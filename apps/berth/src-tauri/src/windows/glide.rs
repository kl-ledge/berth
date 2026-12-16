//! The tiles' glide: a tile window eases to its new rectangle (a resize, and the tiles the
//! same sync moves elsewhere) under full motion. It moves Berth's own tile windows only,
//! never another application's (spec « Ce que Berth peut et ne peut pas animer »).
//!
//! The glides run in lot A's frame loop ([`frames::animate`], one key for all of them) and
//! live in a main-thread map, one per tile. Each frame moves every gliding tile a step with
//! [`berth_shell::place`]; the last one puts it exactly on its rectangle with
//! [`super::place`] (twice, for `WM_DPICHANGED`), runs its [`End`] and drops it. A tile's
//! size pill follows it at every step ([`crate::pill::follow`]). No borrow of the map is
//! held over a window call: a move delivers messages.

use std::cell::RefCell;
use std::collections::HashMap;
use std::time::Instant;

use berth_core::layout::{InstanceId, Rect};
use berth_core::motion::RectTween;
use berth_shell::WindowHandle;
use tauri::AppHandle;

use super::birth;
use super::tween::{self, Move};
use crate::frames;

/// The tiles' key in the frame loop.
const KEY: &str = "tile-glide";

/// What happens once a glide reaches its rectangle.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum End {
    /// Nothing more: the tile stands on its rectangle.
    Nothing,
    /// A born tile landed: its view lights the halo ([`birth::landed`]). It is never lost:
    /// a glide that replaces this one keeps it, and a stop runs it at once.
    Landed,
}

/// One tile gliding.
#[derive(Debug, Clone, Copy)]
struct Gliding {
    handle: WindowHandle,
    tween: RectTween,
    start: Instant,
    end: End,
    /// Where the tile was put last (`from` before the first step).
    now: Rect,
}

thread_local! {
    /// The tiles gliding, by instance; main thread only.
    static GLIDES: RefCell<HashMap<InstanceId, Gliding>> = RefCell::default();
}

/// Glides tile `id` (window `handle`) along `tween`, from now, replacing a glide of the
/// same tile; `end` runs once it lands, or [`End::Landed`] when the replaced glide had it
/// (a tile resized while it is born). When the frame loop cannot start, every gliding tile
/// is put on its rectangle at once. Main thread only.
pub fn start(app: &AppHandle, id: InstanceId, handle: WindowHandle, tween: RectTween, end: End) {
    let glide = Gliding {
        handle,
        tween,
        start: Instant::now(),
        end,
        now: tween.at(0.0),
    };
    put(id, glide);
    // The step reads the shared map: a step that replaces this one changes nothing.
    frames::animate(app, KEY, |app, _| step(app));
    if !frames::ticking() {
        let all: Vec<_> = GLIDES.with_borrow_mut(|g| g.drain().collect());
        for (id, glide) in all {
            land(app, id, glide);
        }
    }
}

/// Ends tile `id`'s glide where it stands; a birth's [`End::Landed`] runs at once (a tile
/// grabbed or removed in flight), so that what it reveals never stays hidden. Main thread
/// only.
pub fn stop(app: &AppHandle, id: InstanceId) {
    let (stopped, empty) = take_and_idle(id);
    if empty {
        frames::stop(KEY);
    }
    if stopped.is_some_and(|glide| glide.end == End::Landed) {
        birth::landed(app, id);
    }
}

/// Records tile `id`'s glide, keeping the [`End::Landed`] of the glide it replaces.
fn put(id: InstanceId, mut glide: Gliding) {
    GLIDES.with_borrow_mut(|g| {
        if g.get(&id).is_some_and(|old| old.end == End::Landed) {
            glide.end = End::Landed;
        }
        g.insert(id, glide);
    });
}

/// Removes tile `id`'s glide.
#[cfg(test)]
fn take(id: InstanceId) -> Option<Gliding> {
    take_and_idle(id).0
}

/// Removes tile `id`'s glide; true when no tile glides any more.
fn take_and_idle(id: InstanceId) -> (Option<Gliding>, bool) {
    GLIDES.with_borrow_mut(|g| (g.remove(&id), g.is_empty()))
}

/// Where gliding tile `id` was put last. Main thread only.
pub fn position(id: InstanceId) -> Option<Rect> {
    GLIDES.with_borrow(|g| g.get(&id).map(|glide| glide.now))
}

/// The rectangle gliding tile `id` ends on. Main thread only.
pub fn target(id: InstanceId) -> Option<Rect> {
    GLIDES.with_borrow(|g| g.get(&id).map(|glide| glide.tween.to()))
}

/// Moves the open tiles a sync wants elsewhere: each `(id, handle, from, to)` glides from
/// `from` to `to` when `glide`, else stops gliding and stands on `to` at once (as every sync
/// put its tiles, moved or not). Main thread only.
pub fn sync_moves(app: &AppHandle, tiles: &[(InstanceId, WindowHandle, Rect, Rect)], glide: bool) {
    let open: Vec<_> = tiles.iter().map(|t| (t.0, t.2)).collect();
    let wanted: Vec<_> = tiles.iter().map(|t| (t.0, t.3)).collect();
    let moves = tween::plan_moves(&open, &wanted, glide);
    for &(id, handle, _, to) in tiles {
        match moves.iter().find(|m| m.id() == id) {
            Some(&Move::Glide(_, from, to)) => {
                start(app, id, handle, tween::resize(from, to), End::Nothing);
            }
            _ => {
                stop(app, id);
                super::place(handle, tuple(to));
                crate::pill::follow(app, id);
            }
        }
    }
}

/// One frame of every glide; true while a tile still glides.
fn step(app: &AppHandle) -> bool {
    let now = Instant::now();
    let (moves, landed) = GLIDES.with_borrow_mut(|g| {
        let (mut moves, mut done) = (Vec::new(), Vec::new());
        for (id, glide) in g.iter_mut() {
            let ms = now.saturating_duration_since(glide.start).as_secs_f64() * 1000.0;
            if glide.tween.done(ms) {
                done.push(*id);
            } else {
                glide.now = glide.tween.at(ms);
                moves.push((*id, glide.handle, glide.now));
            }
        }
        let landed: Vec<_> = done
            .into_iter()
            .filter_map(|id| g.remove(&id).map(|glide| (id, glide)))
            .collect();
        (moves, landed)
    });
    for (id, handle, rect) in moves {
        berth_shell::place(handle, tuple(rect));
        crate::pill::follow(app, id);
    }
    for (id, glide) in landed {
        land(app, id, glide);
    }
    GLIDES.with_borrow(|g| !g.is_empty())
}

/// Puts a glide's tile exactly on its rectangle and runs its end.
fn land(app: &AppHandle, id: InstanceId, glide: Gliding) {
    super::place(glide.handle, tuple(glide.tween.to()));
    crate::pill::follow(app, id);
    match glide.end {
        End::Nothing => {}
        End::Landed => birth::landed(app, id),
    }
}

/// A [`Rect`] as the window calls take it.
fn tuple(r: Rect) -> (i32, i32, i32, i32) {
    (r.x, r.y, r.w, r.h)
}

#[cfg(test)]
mod tests {
    use berth_core::motion::{Tween, DUR_BORN_MS, EASE_BORN};

    use super::*;

    const ID: InstanceId = InstanceId(9);

    fn gliding(end: End) -> Gliding {
        let r = Rect {
            x: 0,
            y: 0,
            w: 10,
            h: 10,
        };
        let tween = RectTween::new(r, r, Tween::new(DUR_BORN_MS, EASE_BORN));
        Gliding {
            handle: WindowHandle(0),
            tween,
            start: Instant::now(),
            end,
            now: r,
        }
    }

    #[test]
    fn a_glide_that_replaces_a_birth_keeps_its_landing() {
        put(ID, gliding(End::Landed));
        put(ID, gliding(End::Nothing));
        assert_eq!(take(ID).map(|g| g.end), Some(End::Landed));
        put(ID, gliding(End::Nothing));
        put(ID, gliding(End::Landed));
        assert_eq!(take(ID).map(|g| g.end), Some(End::Landed));
        put(ID, gliding(End::Nothing));
        put(ID, gliding(End::Nothing));
        assert_eq!(take(ID).map(|g| g.end), Some(End::Nothing));
    }

    #[test]
    fn a_stopped_birth_still_hands_its_landing_over() {
        put(ID, gliding(End::Landed));
        let (taken, empty) = take_and_idle(ID);
        assert_eq!(taken.map(|g| g.end), Some(End::Landed));
        assert!(empty);
        assert!(take(ID).is_none());
    }
}
