//! The app bar's rectangles, computed without any Win32 call.

use windows::Win32::Foundation::RECT;

use super::Edge;

/// (x, y, width, height) as a RECT.
pub(super) fn to_rect(rect: (i32, i32, i32, i32)) -> RECT {
    let (x, y, width, height) = rect;
    RECT {
        left: x,
        top: y,
        right: x + width,
        bottom: y + height,
    }
}

/// The rectangle `ABM_QUERYPOS` returned, with the bar's `thickness` put back on the
/// side of `edge`: below the top for [`Edge::Top`], above the bottom for [`Edge::Bottom`].
pub(super) fn keep_thickness(queried: RECT, thickness: i32, edge: Edge) -> RECT {
    match edge {
        Edge::Top => RECT {
            bottom: queried.top + thickness,
            ..queried
        },
        Edge::Bottom => RECT {
            top: queried.bottom - thickness,
            ..queried
        },
    }
}

/// Where a coming move of the bar window must land: the origin it was last placed on,
/// once there is one. Windows moves a bar out of the space it reserves: a top-edge bar on
/// its first show and when its own reservation grows (lot 2 acceptance run), a bottom-edge
/// one on its first show (lot 3 bench); and nothing but `AppBar::place` may move a bar:
/// its size may change (a panel), never its origin. A plate keeps the origin
/// `Plate::place_below` gave it the same way. `None` leaves the change as asked (no
/// move, or nothing placed yet).
pub(crate) fn pinned_origin(moves: bool, placed: Option<(i32, i32)>) -> Option<(i32, i32)> {
    placed.filter(|_| moves)
}
