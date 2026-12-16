//! A new tile's birth: how its window opens ([`Born`]) and, for a flight, the wait until its
//! view is drawn. A flying tile opens hidden on its start rectangle; once its view says it
//! listens ([`drawn`]) it is shown and glides to its place in 420 ms along `EASE_BORN`,
//! then its view lights the landing halo ([`TILE_LANDED_EVENT`]). A view that has not said so
//! after [`FLIGHT_WAIT_MS`] is put on its place and shown without a flight: a birth never
//! hides a tile for longer. Waits live in a main-thread map; nothing here holds a lock over
//! a window call.

use std::cell::RefCell;
use std::collections::HashMap;
use std::thread;
use std::time::Duration;

use berth_core::layout::{InstanceId, Rect};
use berth_core::motion::{MotionLevel, RectTween, Tween, DUR_BORN_MS, EASE_BORN};
use berth_shell::WindowHandle;
use tauri::{AppHandle, Emitter, Manager};

use super::glide::{self, End};
use super::{tile_label, tween, Tiles};
use crate::surface;

/// Event a tile's view gets once its flight landed: it lights the accent halo.
pub(crate) const TILE_LANDED_EVENT: &str = "berth://tile-landed";

/// How long a flying tile waits for its view before it is shown at its place without a
/// flight, in milliseconds.
pub const FLIGHT_WAIT_MS: u64 = 400;

/// How a new tile window opens.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Born {
    /// At its place, at once (no birth asked, or motion off).
    Plain,
    /// At its place; its view fades in (reduced motion).
    Fade,
    /// Hidden on this rectangle, then flying to its place (full motion).
    Flight(Rect),
}

/// How tile `id`, opening on `to`, is born: a flight from `center` under full motion, a
/// fade under reduced motion, plain otherwise and when no birth was asked (`center` is
/// `None`).
pub fn born(center: Option<(i32, i32)>, level: MotionLevel, to: Rect) -> Born {
    match (center, level) {
        (Some(c), MotionLevel::Full) => Born::Flight(tween::born_start(c, to)),
        (Some(_), MotionLevel::Reduced) => Born::Fade,
        _ => Born::Plain,
    }
}

/// The URL of tile `id`'s view: its id, how it is born (`&born=fade`, `&born=flight`), and
/// the theme query ([`surface::theme_query`]).
pub fn tile_url(id: InstanceId, born: &Born, theme: Option<&str>) -> String {
    let born = match born {
        Born::Plain => "",
        Born::Fade => "&born=fade",
        Born::Flight(_) => "&born=flight",
    };
    format!(
        "index.html?view=widget&id={}{born}{}",
        id.0,
        surface::theme_query(theme)
    )
}

/// A flying tile waiting for its view.
#[derive(Debug, Clone, Copy)]
struct Wait {
    handle: WindowHandle,
    from: Rect,
    to: Rect,
}

thread_local! {
    /// The flying tiles not yet shown, by instance; main thread only.
    static WAITS: RefCell<HashMap<InstanceId, Wait>> = RefCell::default();
}

/// Records that tile `id` (window `handle`, hidden on `from`) flies to `to` once its view is
/// drawn; after [`FLIGHT_WAIT_MS`] without it, it lands at once. Main thread only.
pub fn wait(app: &AppHandle, id: InstanceId, handle: WindowHandle, from: Rect, to: Rect) {
    WAITS.with_borrow_mut(|w| w.insert(id, Wait { handle, from, to }));
    let posted = app.clone();
    let timer = thread::Builder::new()
        .name("berth-birth".into())
        .spawn(move || {
            thread::sleep(Duration::from_millis(FLIGHT_WAIT_MS));
            super::later(&posted, "tile birth", move |app| land_now(app, id));
        });
    if let Err(e) = timer {
        crate::log::line(&format!("tile birth: {e}"));
        land_now(app, id);
    }
}

/// Tile `id`'s view is drawn and listens: a waiting tile is shown on its start rectangle and
/// glides to its place, then lands ([`End::Landed`]). Nothing for a tile not waiting. Main
/// thread only.
pub fn drawn(app: &AppHandle, id: InstanceId) {
    let Some(wait) = take(id) else { return };
    let to = place_of(app, id).unwrap_or(wait.to);
    // A sync while it waited may have put the hidden window on its place.
    super::place(wait.handle, tuple(wait.from));
    reveal(app, wait.handle);
    let flight = RectTween::new(wait.from, to, Tween::new(DUR_BORN_MS, EASE_BORN));
    glide::start(app, id, wait.handle, flight, End::Landed);
}

/// Drops tile `id`'s wait, if any (the tile is leaving). Main thread only.
pub fn forget(id: InstanceId) {
    take(id);
}

/// The wait ran out: a tile still waiting is put on its place, shown, and has landed.
fn land_now(app: &AppHandle, id: InstanceId) {
    let Some(wait) = take(id) else { return };
    let to = place_of(app, id).unwrap_or(wait.to);
    super::place(wait.handle, tuple(to));
    reveal(app, wait.handle);
    landed(app, id);
}

/// Tells tile `id`'s view that it landed. Main thread or not.
pub(super) fn landed(app: &AppHandle, id: InstanceId) {
    if let Err(e) = app.emit_to(tile_label(id).as_str(), TILE_LANDED_EVENT, ()) {
        crate::log::line(&format!("tile {}: {e}", id.0));
    }
}

fn take(id: InstanceId) -> Option<Wait> {
    WAITS.with_borrow_mut(|w| w.remove(&id))
}

/// Where the sync wants tile `id` now: it may have moved while the tile waited.
fn place_of(app: &AppHandle, id: InstanceId) -> Option<Rect> {
    app.state::<Tiles>().map().get(&id).map(|tile| tile.rect)
}

/// Shows a tile without activating it and puts it in its layer, as a new tile is.
fn reveal(app: &AppHandle, handle: WindowHandle) {
    berth_shell::show(handle);
    let front = app.state::<crate::app::Shared>().desktop_in_front();
    berth_shell::set_layer(&[handle], front);
}

/// A [`Rect`] as the window calls take it.
fn tuple(r: Rect) -> (i32, i32, i32, i32) {
    (r.x, r.y, r.w, r.h)
}

#[cfg(test)]
mod tests {
    use super::*;

    const R: Rect = Rect {
        x: 10,
        y: 20,
        w: 30,
        h: 40,
    };

    #[test]
    fn a_flying_tile_says_so_in_its_url() {
        let id = InstanceId(3);
        assert_eq!(
            tile_url(id, &Born::Flight(R), None),
            "index.html?view=widget&id=3&born=flight"
        );
        assert_eq!(
            tile_url(id, &Born::Fade, None),
            "index.html?view=widget&id=3&born=fade"
        );
        assert_eq!(
            tile_url(id, &Born::Plain, None),
            "index.html?view=widget&id=3"
        );
        assert_eq!(
            tile_url(id, &Born::Plain, Some("dark")),
            "index.html?view=widget&id=3&theme=dark"
        );
    }

    #[test]
    fn only_an_asked_birth_flies_and_only_under_full_motion() {
        let to = Rect {
            x: 100,
            y: 100,
            w: 300,
            h: 200,
        };
        let center = (500, 400);
        assert_eq!(
            born(Some(center), MotionLevel::Full, to),
            Born::Flight(tween::born_start(center, to))
        );
        assert_eq!(born(Some(center), MotionLevel::Reduced, to), Born::Fade);
        assert_eq!(born(Some(center), MotionLevel::None, to), Born::Plain);
        assert_eq!(born(None, MotionLevel::Full, to), Born::Plain);
    }
}
