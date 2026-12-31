//! Cell geometry for one monitor: pitch, origin and cell-to-pixel conversion.
//!
//! All pixel values are physical. Rounding is `f64::round` (half away from
//! zero) everywhere so results match the measured trial.

use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};

use crate::settings::Surface;

/// Shadow margin around a tile (left, top, right, bottom), in logical pixels.
///
/// It holds the card's CSS shadow (`.berth-tile` in `berth.css`) and stays within the
/// gutter: left plus right, and top plus bottom, are below the 14 px gutter so that the windows
/// of neighbouring tiles never overlap, with room for rounding at any scale.
pub const SHADOW_MARGIN: (i32, i32, i32, i32) = (6, 2, 6, 10);

/// Margin between a tile's card and its window edge for `surface`, in logical pixels
/// (left, top, right, bottom).
///
/// An opaque card keeps [`SHADOW_MARGIN`] for its CSS shadow. A glass card's window is
/// the card alone: Windows blurs the whole window rectangle, so a margin would show
/// as a blurred frame around the card.
pub fn window_margin(surface: Surface) -> (i32, i32, i32, i32) {
    if surface.is_glass() {
        (0, 0, 0, 0)
    } else {
        SHADOW_MARGIN
    }
}

const MODULE: (f64, f64) = (142.0, 150.0);
const GUTTER: f64 = 14.0;
const PITCH: (f64, f64) = (156.0, 164.0);
const INSET: (f64, f64) = (24.0, 12.0);

/// Size of a widget tile, in grid cells: columns then rows, 1 to [`Size::MAX`] each.
///
/// Written `"2x1"`. The names used before sizes were cells, `"small"`, `"wide"` and
/// `"large"`, are still read.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(into = "String", try_from = "String")]
pub struct Size {
    cols: u16,
    rows: u16,
}

/// The text is not a tile size.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("not a tile size")]
pub struct BadSize;

impl Size {
    /// The most columns, and the most rows, a tile covers.
    pub const MAX: u16 = 8;
    /// One cell.
    pub const SMALL: Size = Size { cols: 1, rows: 1 };
    /// Two cells wide, one tall.
    pub const WIDE: Size = Size { cols: 2, rows: 1 };
    /// Two cells wide, two tall.
    pub const LARGE: Size = Size { cols: 2, rows: 2 };

    /// The size of `cols` by `rows` cells; `None` unless both are in `1..=`[`Size::MAX`].
    pub fn new(cols: u16, rows: u16) -> Option<Size> {
        let valid = 1..=Size::MAX;
        (valid.contains(&cols) && valid.contains(&rows)).then_some(Size { cols, rows })
    }

    /// Returns the `(columns, rows)` the size covers.
    pub fn cells(self) -> (u16, u16) {
        (self.cols, self.rows)
    }

    /// The number of cells covered.
    pub fn area(self) -> u16 {
        self.cols * self.rows
    }

    /// Whether neither dimension exceeds `other`'s.
    pub fn within(self, other: Size) -> bool {
        self.cols <= other.cols && self.rows <= other.rows
    }
}

impl fmt::Display for Size {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}x{}", self.cols, self.rows)
    }
}

impl fmt::Debug for Size {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}

impl FromStr for Size {
    type Err = BadSize;

    fn from_str(text: &str) -> Result<Size, BadSize> {
        match text {
            "small" => return Ok(Size::SMALL),
            "wide" => return Ok(Size::WIDE),
            "large" => return Ok(Size::LARGE),
            _ => {}
        }
        // One digit each way: `MAX` is below 10, and `u16::from_str` would take « +2 » or « 02 ».
        let &[cols @ b'1'..=b'9', b'x', rows @ b'1'..=b'9'] = text.as_bytes() else {
            return Err(BadSize);
        };
        Size::new(u16::from(cols - b'0'), u16::from(rows - b'0')).ok_or(BadSize)
    }
}

impl From<Size> for String {
    fn from(size: Size) -> String {
        size.to_string()
    }
}

impl TryFrom<String> for Size {
    type Error = BadSize;

    fn try_from(text: String) -> Result<Size, BadSize> {
        text.parse()
    }
}

/// A grid position: zero-based column and row.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Cell {
    /// Zero-based column.
    pub col: u16,
    /// Zero-based row.
    pub row: u16,
}

/// A rectangle in physical pixels.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Rect {
    /// Left edge.
    pub x: i32,
    /// Top edge.
    pub y: i32,
    /// Width.
    pub w: i32,
    /// Height.
    pub h: i32,
}

impl Rect {
    /// Whether `self` and `other` share at least one pixel. The right and bottom edges are
    /// outside, as for a window rectangle, so two rectangles edge to edge do not; an empty
    /// rectangle shares none.
    pub fn intersects(&self, other: &Rect) -> bool {
        self.w > 0
            && self.h > 0
            && other.w > 0
            && other.h > 0
            && self.x < other.x.saturating_add(other.w)
            && other.x < self.x.saturating_add(self.w)
            && self.y < other.y.saturating_add(other.h)
            && other.y < self.y.saturating_add(self.h)
    }
}

/// The widget grid of one monitor.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Grid {
    /// Top-left pixel of cell (0, 0).
    pub origin: (i32, i32),
    /// Distance in pixels between the same corner of adjacent cells.
    pub pitch: (i32, i32),
    /// Number of columns.
    pub cols: u16,
    /// Number of rows.
    pub rows: u16,
    /// Effective scale: `dpi_scale * widget_pct / 100`.
    pub scale: f64,
}

fn px(logical: f64, scale: f64) -> i32 {
    (logical * scale).round() as i32
}

impl Grid {
    /// Builds the grid for a monitor work area.
    ///
    /// `dpi_scale` is the monitor scale (1.25 for 125 %); `widget_pct` is the
    /// user's widget size setting (100 means unchanged).
    pub fn for_work_area(work: Rect, dpi_scale: f64, widget_pct: u16) -> Grid {
        let scale = dpi_scale * f64::from(widget_pct) / 100.0;
        let pitch = (px(PITCH.0, scale), px(PITCH.1, scale));
        let inset = (px(INSET.0, scale), px(INSET.1, scale));
        let gutter = px(GUTTER, scale);
        let count = |extent: i32, inset: i32, pitch: i32| {
            (extent - 2 * inset + gutter)
                .div_euclid(pitch)
                .clamp(0, i32::from(u16::MAX)) as u16
        };
        Grid {
            origin: (work.x + inset.0, work.y + inset.1),
            pitch,
            cols: count(work.w, inset.0, pitch.0),
            rows: count(work.h, inset.1, pitch.1),
            scale,
        }
    }

    /// Returns the tile rectangle for a size placed at `cell`.
    pub fn tile_rect(&self, cell: Cell, size: Size) -> Rect {
        let (c, r) = size.cells();
        // One rounding for the first two cells, then whole pitches: rounding the full span
        // would leave the cells by several pixels on a large tile, over its neighbour.
        let span = |module: f64, pitch: i32, n: u16| {
            let near = n.min(2);
            let first = module * f64::from(near) + GUTTER * f64::from(near - 1);
            px(first, self.scale) + i32::from(n - near) * pitch
        };
        Rect {
            x: self.origin.0 + i32::from(cell.col) * self.pitch.0,
            y: self.origin.1 + i32::from(cell.row) * self.pitch.1,
            w: span(MODULE.0, self.pitch.0, c),
            h: span(MODULE.1, self.pitch.1, r),
        }
    }

    /// Returns the tile rectangle grown by the scaled [`window_margin`] of `surface`.
    pub fn window_rect(&self, cell: Cell, size: Size, surface: Surface) -> Rect {
        let tile = self.tile_rect(cell, size);
        let (l, t, r, b) = window_margin(surface);
        let (l, t, r, b) = (
            px(f64::from(l), self.scale),
            px(f64::from(t), self.scale),
            px(f64::from(r), self.scale),
            px(f64::from(b), self.scale),
        );
        Rect {
            x: tile.x - l,
            y: tile.y - t,
            w: tile.w + l + r,
            h: tile.h + t + b,
        }
    }

    /// Returns the cell nearest to a tile's top-left corner, clamped so that
    /// `size` fits inside the grid.
    pub fn cell_at(&self, point: (i32, i32), size: Size) -> Cell {
        let (c, r) = size.cells();
        let axis = |p: i32, origin: i32, pitch: i32, count: u16, span: u16| {
            let max = i32::from(count.saturating_sub(span));
            (f64::from(p - origin) / f64::from(pitch))
                .round()
                .clamp(0.0, f64::from(max)) as u16
        };
        Cell {
            col: axis(point.0, self.origin.0, self.pitch.0, self.cols, c),
            row: axis(point.1, self.origin.1, self.pitch.1, self.rows, r),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rects_intersect_only_when_they_share_a_pixel() {
        let r = |x, y, w, h| Rect { x, y, w, h };
        let plate = r(100, 100, 50, 20);
        assert!(plate.intersects(&r(140, 110, 100, 100)));
        assert!(plate.intersects(&r(0, 0, 400, 400)));
        assert!(r(0, 0, 400, 400).intersects(&plate));
        // Edge to edge: the right and bottom edges are outside.
        assert!(!plate.intersects(&r(150, 100, 10, 10)));
        assert!(!plate.intersects(&r(100, 120, 10, 10)));
        assert!(!plate.intersects(&r(0, 0, 100, 100)));
        assert!(plate.intersects(&r(0, 0, 101, 101)));
        // Empty rectangles touch nothing.
        assert!(!plate.intersects(&r(110, 110, 0, 5)));
    }

    fn trial() -> Grid {
        Grid::for_work_area(
            Rect {
                x: 0,
                y: 40,
                w: 3840,
                h: 2025,
            },
            1.25,
            100,
        )
    }

    #[test]
    fn grid_matches_measured_trial_at_125_percent() {
        let g = trial();
        assert_eq!(g.pitch, (195, 205));
        assert_eq!(g.origin, (30, 55));
        assert_eq!(g.tile_rect(Cell { col: 0, row: 0 }, Size::WIDE).w, 373);
        assert_eq!(g.tile_rect(Cell { col: 1, row: 0 }, Size::SMALL).x, 225);
    }

    #[test]
    fn window_rect_adds_shadow_margins() {
        let g = trial();
        let tile = g.tile_rect(Cell { col: 0, row: 0 }, Size::SMALL);
        assert_eq!(
            tile,
            Rect {
                x: 30,
                y: 55,
                w: 178,
                h: 188
            }
        );
        let win = g.window_rect(Cell { col: 0, row: 0 }, Size::SMALL, Surface::Opaque);
        assert_eq!(
            win,
            Rect {
                x: 22,
                y: 52,
                w: 178 + 8 + 8,
                h: 188 + 3 + 13
            }
        );
    }

    #[test]
    fn neighbouring_opaque_tile_windows_do_not_overlap() {
        // Each window holds its card's shadow: overlapping windows cut a neighbour's shadow.
        use crate::settings::{WIDGET_PCT_MAX, WIDGET_PCT_MIN};
        let work = Rect {
            x: 0,
            y: 40,
            w: 20_000,
            h: 20_000,
        };
        for dpi in 100..=500 {
            let dpi = f64::from(dpi) / 100.0;
            for pct in (WIDGET_PCT_MIN..=WIDGET_PCT_MAX).step_by(5) {
                let g = Grid::for_work_area(work, dpi, pct);
                let largest = Size::new(Size::MAX, Size::MAX).unwrap();
                for size in [Size::SMALL, Size::WIDE, Size::LARGE, largest] {
                    let (c, r) = size.cells();
                    let win = |col, row| g.window_rect(Cell { col, row }, size, Surface::Opaque);
                    let (a, right, below) = (win(0, 0), win(c, 0), win(0, r));
                    assert!(
                        a.x + a.w <= right.x,
                        "{dpi} {pct}% {size:?}: {a:?} overlaps {right:?}"
                    );
                    assert!(
                        a.y + a.h <= below.y,
                        "{dpi} {pct}% {size:?}: {a:?} overlaps {below:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn glass_surfaces_have_no_window_margin() {
        assert_eq!(window_margin(Surface::Opaque), SHADOW_MARGIN);
        assert_eq!(window_margin(Surface::Translucent), (0, 0, 0, 0));
    }

    #[test]
    fn the_window_of_a_glass_tile_is_its_card() {
        let g = trial();
        for size in [Size::SMALL, Size::WIDE, Size::LARGE] {
            let cell = Cell { col: 1, row: 2 };
            assert_eq!(
                g.window_rect(cell, size, Surface::Translucent),
                g.tile_rect(cell, size)
            );
        }
    }

    #[test]
    fn cell_at_clamps_to_grid() {
        let g = trial();
        assert_eq!(
            g.cell_at((-5000, -5000), Size::SMALL),
            Cell { col: 0, row: 0 }
        );
        let far = g.cell_at((90_000, 90_000), Size::LARGE);
        assert_eq!(
            far,
            Cell {
                col: g.cols - 2,
                row: g.rows - 2
            }
        );
        assert_eq!(g.cell_at((225, 55), Size::SMALL), Cell { col: 1, row: 0 });
    }

    #[test]
    fn widget_percent_scales_pitch() {
        let g = Grid::for_work_area(
            Rect {
                x: 0,
                y: 0,
                w: 1920,
                h: 1080,
            },
            1.0,
            150,
        );
        assert_eq!(g.pitch, (234, 246));
    }

    #[test]
    fn a_size_is_one_to_eight_cells_each_way() {
        assert_eq!(Size::new(1, 4).map(Size::cells), Some((1, 4)));
        assert_eq!(Size::new(8, 8).map(Size::area), Some(64));
        for (cols, rows) in [(0, 1), (1, 0), (9, 1), (1, 9)] {
            assert_eq!(Size::new(cols, rows), None, "{cols}x{rows}");
        }
        assert_eq!(Size::SMALL.cells(), (1, 1));
        assert_eq!(Size::WIDE.cells(), (2, 1));
        assert_eq!(Size::LARGE.cells(), (2, 2));
    }

    #[test]
    fn a_size_is_within_another_when_both_dimensions_are() {
        assert!(Size::WIDE.within(Size::LARGE));
        assert!(Size::LARGE.within(Size::LARGE));
        assert!(!Size::LARGE.within(Size::WIDE));
        assert!(!Size::WIDE.within(Size::new(1, 8).unwrap()));
    }

    #[test]
    fn a_size_is_written_in_cells_and_read_with_its_old_name() {
        assert_eq!(serde_json::to_string(&Size::WIDE).unwrap(), "\"2x1\"");
        for (text, cells) in [
            ("small", (1, 1)),
            ("wide", (2, 1)),
            ("large", (2, 2)),
            ("1x4", (1, 4)),
            ("8x8", (8, 8)),
        ] {
            let size: Size = serde_json::from_value(text.into()).unwrap();
            assert_eq!(size.cells(), cells, "{text}");
        }
    }

    #[test]
    fn a_malformed_size_is_an_error() {
        for bad in [
            "", "x", "0x1", "9x1", "2×1", "2x", "x2", "02x1", " 2x1", "2x1 ", "+2x1", "2x1x1",
            "2X1", "medium", "Small",
        ] {
            assert!(bad.parse::<Size>().is_err(), "{bad:?}");
            assert!(
                serde_json::from_value::<Size>(bad.into()).is_err(),
                "{bad:?}"
            );
        }
        assert!(serde_json::from_str::<Size>("2").is_err());
    }

    #[test]
    fn a_tile_spans_its_first_cell_to_its_last_at_any_widget_scale() {
        let work = Rect {
            x: 0,
            y: 40,
            w: 3840,
            h: 2025,
        };
        let first = Cell { col: 1, row: 1 };
        for pct in [75, 100, 150] {
            let g = Grid::for_work_area(work, 1.25, pct);
            for (cols, rows) in [(1, 4), (4, 2), (8, 8)] {
                let tile = g.tile_rect(first, Size::new(cols, rows).unwrap());
                let last = Cell {
                    col: first.col + cols - 1,
                    row: first.row + rows - 1,
                };
                let (a, z) = (
                    g.tile_rect(first, Size::SMALL),
                    g.tile_rect(last, Size::SMALL),
                );
                assert_eq!((tile.x, tile.y), (a.x, a.y));
                let off = |got: i32, want: i32| (got - want).abs();
                let (right, bottom) = (
                    off(tile.x + tile.w, z.x + z.w),
                    off(tile.y + tile.h, z.y + z.h),
                );
                assert!(
                    right <= 1 && bottom <= 1,
                    "{cols}x{rows} at {pct} %: {right} px, {bottom} px"
                );
            }
        }
    }
}
