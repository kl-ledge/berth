//! The tiles' glide: a tile window eases to its new rectangle (a resize, and the tiles the
//! same sync moves elsewhere) under full motion. It moves Berth's own tile windows only,
//! never another application's (spec « Ce que Berth peut et ne peut pas animer »).
//!
//! The glides run in lot A's frame loop ([`frames::animate`], one key for all of them) and
//! live in a main-thread map, one per tile. Each frame moves every gliding tile a step with
//! [`berth_shell::place`]; the last one puts it exactly on its rectangle with
//! [`super::place`] (twice, for `WM_DPICHANGED`), runs its [`End`] and drops it. No borrow
//! of the map is held over a window call: a move delivers messages.

use std::cell::RefCell;
use std::collections::HashMap;
use std::time::Instant;

use berth_core::layout::{InstanceId, Rect};
use berth_core::motion::RectTween;
use berth_shell::WindowHandle;
use tauri::AppHandle;

use super::tween::{self, Move};
use crate::frames;

/// The tiles' key in the frame loop.
const KEY: &str = "tile-glide";

/// What happens once a glide reaches its rectangle.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum End {
    /// Nothing more: the tile stands on its rectangle.
    Nothing,
    /// A born tile landed.
    #[expect(dead_code, reason = "Task C5 glides a born tile with it")]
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
/// same tile; `end` runs once it lands. When the frame loop cannot start, every gliding
/// tile is put on its rectangle at once. Main thread only.
pub fn start(app: &AppHandle, id: InstanceId, handle: WindowHandle, tween: RectTween, end: End) {
    let glide = Gliding {
        handle,
        tween,
        start: Instant::now(),
        end,
        now: tween.at(0.0),
    };
    GLIDES.with_borrow_mut(|g| g.insert(id, glide));
    // The step reads the shared map: a step that replaces this one changes nothing.
    frames::animate(app, KEY, |app, _| step(app));
    if !frames::ticking() {
        let all: Vec<_> = GLIDES.with_borrow_mut(|g| g.drain().collect());
        for (id, glide) in all {
            land(app, id, glide);
        }
    }
}

/// Ends tile `id`'s glide where it stands. Main thread only.
pub fn stop(id: InstanceId) {
    let empty = GLIDES.with_borrow_mut(|g| {
        g.remove(&id);
        g.is_empty()
    });
    if empty {
        frames::stop(KEY);
    }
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
                stop(id);
                super::place(handle, tuple(to));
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
                moves.push((glide.handle, glide.now));
            }
        }
        let landed: Vec<_> = done
            .into_iter()
            .filter_map(|id| g.remove(&id).map(|glide| (id, glide)))
            .collect();
        (moves, landed)
    });
    for (handle, rect) in moves {
        berth_shell::place(handle, tuple(rect));
    }
    for (id, glide) in landed {
        land(app, id, glide);
    }
    GLIDES.with_borrow(|g| !g.is_empty())
}

/// Puts a glide's tile exactly on its rectangle and runs its end.
fn land(_app: &AppHandle, _id: InstanceId, glide: Gliding) {
    super::place(glide.handle, tuple(glide.tween.to()));
    match glide.end {
        End::Nothing | End::Landed => {}
    }
}

/// A [`Rect`] as the window calls take it.
fn tuple(r: Rect) -> (i32, i32, i32, i32) {
    (r.x, r.y, r.w, r.h)
}
