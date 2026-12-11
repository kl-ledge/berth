//! Win+arrows: the place each arrow gives, and when it hands the window to the next
//! screen in its direction.
//!
//! A Win+arrow first puts the window in its arrow's place on its own screen: ← the left
//! half, → the right half, ↑ the whole zone, ↓ the centre. A window already there goes to
//! the screen beyond that edge: → from the right half lands in the left half of the
//! screen on the right, ← from the left half in the right half of the screen on the left,
//! ↑ from a filled or maximized window fills the screen above, ↓ from the centre centres
//! on the screen below. Without a screen that way, the window stays. This is Windows'
//! own cycle for ← and → (half, next screen), asked by the owner for the four arrows.
//!
//! Pure: it reads the window and the screens and names a screen and a place. The caller
//! moves the window, through the same path as the Ctrl Alt chords.

use serde::{Deserialize, Serialize};

use super::frame::screen_of;
use super::plan::{place_frame, WindowState};
use super::zone::PlaceKey;
use crate::layout::{primary_of, MonitorInfo, Rect};

/// How much of the window and its place must coincide (intersection over union) for the
/// window to count as already there. Some applications round their size to a text cell
/// or a step of their own, so an exact match would never hand them to the next screen;
/// 90 % still tells a half from a quarter (50 %) and from a two-thirds span (75 %).
const IN_PLACE_RATIO: f64 = 0.9;

/// One of the four Win+arrows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Direction {
    /// Win+←.
    Left,
    /// Win+→.
    Right,
    /// Win+↑.
    Up,
    /// Win+↓.
    Down,
}

impl Direction {
    /// The place the arrow gives on the window's own screen.
    pub fn place(self) -> PlaceKey {
        match self {
            Direction::Left => PlaceKey::LeftHalf,
            Direction::Right => PlaceKey::RightHalf,
            Direction::Up => PlaceKey::Fill,
            Direction::Down => PlaceKey::Center,
        }
    }

    /// The place the window takes on the next screen: the half facing the screen it
    /// left, so that repeated presses walk across the screens as Windows does.
    pub fn entry(self) -> PlaceKey {
        match self {
            Direction::Left => PlaceKey::RightHalf,
            Direction::Right => PlaceKey::LeftHalf,
            Direction::Up => PlaceKey::Fill,
            Direction::Down => PlaceKey::Center,
        }
    }
}

/// Where a Win+arrow sends a window.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Step {
    /// Index in the monitors given to [`step`].
    pub monitor: usize,
    /// The place on that screen.
    pub key: PlaceKey,
}

/// Where Win+`direction` sends the window `state` describes: its arrow's place on its own
/// screen, or, when it is already there, the entry place on the next screen that way.
///
/// The window's screen is the one holding most of its visible frame, else the primary.
/// `dock` and `gap` are those of the placement (see [`place_frame`]). Read `state` before
/// a maximized window is restored: a maximized window counts as filled. Returns `None`
/// when `monitors` is empty.
pub fn step(
    direction: Direction,
    state: &WindowState,
    monitors: &[MonitorInfo],
    dock: Option<Rect>,
    gap: u16,
) -> Option<Step> {
    let from = screen_of(state.frame, monitors).or_else(|| {
        let primary = primary_of(monitors)?;
        monitors.iter().position(|m| m.id == primary.id)
    })?;
    let key = direction.place();
    let place = place_frame(
        key,
        &monitors[from],
        dock,
        gap,
        state.frame,
        state.resizable,
    );
    let there = if direction == Direction::Up && state.maximized {
        true
    } else {
        !state.maximized && in_place(state.frame, place)
    };
    if there {
        if let Some(next) = neighbour(from, direction, monitors) {
            return Some(Step {
                monitor: next,
                key: direction.entry(),
            });
        }
    }
    Some(Step { monitor: from, key })
}

/// Whether `frame` covers `place` closely enough to count as already in it.
fn in_place(frame: Rect, place: Rect) -> bool {
    let area = |r: Rect| i64::from(r.w.max(0)) * i64::from(r.h.max(0));
    let w = (frame.x + frame.w).min(place.x + place.w) - frame.x.max(place.x);
    let h = (frame.y + frame.h).min(place.y + place.h) - frame.y.max(place.y);
    if w <= 0 || h <= 0 {
        return false;
    }
    let inter = i64::from(w) * i64::from(h);
    let union = area(frame) + area(place) - inter;
    union > 0 && inter as f64 / union as f64 >= IN_PLACE_RATIO
}

/// The screen beyond `from`'s edge in `direction`: among the screens lying wholly past
/// that edge, the one sharing the most of the edge, then the closest. `None` when no
/// screen lies that way.
fn neighbour(from: usize, direction: Direction, monitors: &[MonitorInfo]) -> Option<usize> {
    let a = monitors[from].bounds;
    let (a_right, a_bottom) = (a.x + a.w, a.y + a.h);
    monitors
        .iter()
        .enumerate()
        .filter(|&(i, _)| i != from)
        .filter_map(|(i, m)| {
            let b = m.bounds;
            let (b_right, b_bottom) = (b.x + b.w, b.y + b.h);
            // How far past the edge it starts, and how much of the edge's span it shares.
            let (beyond, gap, shared) = match direction {
                Direction::Right => (
                    b.x >= a_right,
                    b.x - a_right,
                    span(a.y, a_bottom, b.y, b_bottom),
                ),
                Direction::Left => (
                    b_right <= a.x,
                    a.x - b_right,
                    span(a.y, a_bottom, b.y, b_bottom),
                ),
                Direction::Down => (
                    b.y >= a_bottom,
                    b.y - a_bottom,
                    span(a.x, a_right, b.x, b_right),
                ),
                Direction::Up => (
                    b_bottom <= a.y,
                    a.y - b_bottom,
                    span(a.x, a_right, b.x, b_right),
                ),
            };
            beyond.then_some((i, shared, gap))
        })
        .max_by_key(|&(i, shared, gap)| (shared, std::cmp::Reverse(gap), std::cmp::Reverse(i)))
        .map(|(i, _, _)| i)
}

/// Length shared by the segments `a0..a1` and `b0..b1`, zero when they do not meet.
fn span(a0: i32, a1: i32, b0: i32, b1: i32) -> i64 {
    i64::from((a1.min(b1) - a0.max(b0)).max(0))
}

#[cfg(test)]
mod tests;
