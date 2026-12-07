//! The app bar's rectangles, computed without any Win32 call.

use windows::Win32::Foundation::RECT;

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

/// The rectangle `ABM_QUERYPOS` returned, with the bar's `height` put back below its top.
pub(super) fn keep_thickness(queried: RECT, height: i32) -> RECT {
    RECT {
        bottom: queried.top + height,
        ..queried
    }
}

/// Where a coming move of the bar window must land: the origin the system granted, once
/// there is one. Windows moves a top-edge bar out of the space it reserves (on its first
/// show and when its own reservation grows, lot 2 acceptance run), and nothing else may
/// move a bar: its size may change (a panel), never its origin. `None` leaves the change
/// as asked (no move, or nothing granted yet).
pub(super) fn pinned_origin(moves: bool, granted: Option<(i32, i32)>) -> Option<(i32, i32)> {
    granted.filter(|_| moves)
}
