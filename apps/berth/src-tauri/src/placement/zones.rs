//! The drop zones drawn while Ctrl is held during a drag: a [`ZoneLayer`] over the free
//! zone of the pointer's screen, outlining each zone and filling the hovered one.
//!
//! It lives on the main thread: opened at the first Ctrl of a session, hidden when Ctrl
//! goes up or the pointer leaves every screen, closed at the session's end. It paints
//! again only when the screen or the hovered zone changed. The cells are
//! `berth-core`'s ([`drop_cells`]); this module only turns them into pixels, and
//! [`super::drag`] says when to show them.

use std::cell::RefCell;

use berth_core::layout::{MonitorInfo, Rect};
use berth_core::placement::{drop_cells, free_zone, margin_px, DropCell, Orientation, PlaceKey};
use berth_shell::{WindowHandle, ZoneLayer};

use crate::log;

/// The outline of every zone: white at 70 %, premultiplied BGRA.
pub const OUTLINE: u32 = 0xB3B3_B3B3;

/// The hovered zone's fill: white at 15 %, premultiplied BGRA.
pub const FILL: u32 = 0x2626_2626;

/// The open layer, and what it shows.
struct Zones {
    layer: ZoneLayer,
    /// The screen index and hovered place last painted, `None` while hidden.
    painted: Option<(usize, Option<PlaceKey>)>,
    /// Whether the last paint reached the screen; a refused one is not tried again
    /// until the screen or the hovered place changes.
    shown: bool,
}

thread_local! {
    static ZONES: RefCell<Option<Zones>> = const { RefCell::new(None) };
}

/// Shows the zones of `monitor`, screen `index` of the session, with `hovered` filled,
/// just under `above`. Opens the layer at its first call and paints again only when
/// `(index, hovered)` changed. Returns the layer's window, for the preview to go below
/// it, or `None` when the layer could not be opened or shown (logged).
pub fn show(
    monitor: &MonitorInfo,
    index: usize,
    dock: Option<Rect>,
    gap: u16,
    hovered: Option<PlaceKey>,
    above: WindowHandle,
) -> Option<WindowHandle> {
    ZONES.with_borrow_mut(|zones| {
        if zones.is_none() {
            *zones = open();
        }
        let z = zones.as_mut()?;
        if z.painted != Some((index, hovered)) {
            let zone = free_zone(monitor, dock);
            let scale = monitor.dpi_scale;
            let margin = margin_px(gap, scale);
            let cells = drop_cells(zone, margin, Orientation::of(monitor.bounds), scale);
            let pixels = paint(&cells, zone, hovered, scale);
            let rect = (zone.x, zone.y, zone.w, zone.h);
            z.painted = Some((index, hovered));
            z.shown = match z.layer.show_below(rect, &pixels, above) {
                Ok(()) => true,
                Err(e) => {
                    log::line(&format!("placement zones: {e}"));
                    berth_shell::hide(z.layer.handle());
                    false
                }
            };
        }
        z.shown.then_some(z.layer.handle())
    })
}

/// Hides the zones, keeping the layer for the session: Ctrl went up, or the pointer left
/// every screen. Main thread only.
pub fn hide() {
    ZONES.with_borrow_mut(|zones| {
        if let Some(z) = zones.as_mut().filter(|z| z.painted.is_some()) {
            berth_shell::hide(z.layer.handle());
            z.painted = None;
            z.shown = false;
        }
    });
}

/// Closes the layer: the session ended, its end was lost, or the app exits. Main
/// thread only.
pub fn close() {
    ZONES.take();
}

/// Opens the layer; a refusal is logged and the drag goes on without zones.
fn open() -> Option<Zones> {
    let layer = ZoneLayer::open()
        .map_err(|e| log::line(&format!("placement zones: {e}")))
        .ok()?;
    log::line(&format!(
        "placement zones: \"{}\" open (hwnd {:#x})",
        berth_shell::ZONES_TITLE,
        layer.handle().0
    ));
    Some(Zones {
        layer,
        painted: None,
        shown: false,
    })
}

/// The pixels of `zone` with `cells` drawn on them, premultiplied BGRA, rows top to
/// bottom: transparent everywhere, each stroked side of a cell drawn `round(2 × scale)`
/// px inside it with [`OUTLINE`], and the cells of `hovered` filled with [`FILL`] under
/// their strokes.
pub fn paint(
    cells: &[DropCell],
    zone: Rect,
    hovered: Option<PlaceKey>,
    dpi_scale: f64,
) -> Vec<u32> {
    let width = usize::try_from(zone.w).unwrap_or(0);
    let height = usize::try_from(zone.h).unwrap_or(0);
    let mut pixels = vec![0; width * height];
    let stroke = (2.0 * dpi_scale).round() as i32;
    for cell in cells {
        let r = cell.rect;
        if Some(cell.key) == hovered {
            fill(&mut pixels, zone, r, FILL);
        }
        let (across, down) = (stroke.min(r.w), stroke.min(r.h));
        let sides = [
            (cell.top, Rect { h: down, ..r }),
            (
                cell.bottom,
                Rect {
                    y: r.y + r.h - down,
                    h: down,
                    ..r
                },
            ),
            (cell.left, Rect { w: across, ..r }),
            (
                cell.right,
                Rect {
                    x: r.x + r.w - across,
                    w: across,
                    ..r
                },
            ),
        ];
        for (stroked, side) in sides {
            if stroked {
                fill(&mut pixels, zone, side, OUTLINE);
            }
        }
    }
    pixels
}

/// Sets every pixel of `rect` that lies in `zone` to `color`.
fn fill(pixels: &mut [u32], zone: Rect, rect: Rect, color: u32) {
    let left = rect.x.max(zone.x);
    let right = (rect.x + rect.w).min(zone.x + zone.w);
    let top = rect.y.max(zone.y);
    let bottom = (rect.y + rect.h).min(zone.y + zone.h);
    if left >= right {
        return;
    }
    for y in top..bottom {
        let row = ((y - zone.y) * zone.w) as usize;
        let start = row + (left - zone.x) as usize;
        let end = row + (right - zone.x) as usize;
        pixels[start..end].fill(color);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const Z: Rect = Rect {
        x: 0,
        y: 40,
        w: 3840,
        h: 2035,
    };

    #[test]
    fn paint_strokes_the_borders_and_fills_the_hovered_place() {
        let cells = drop_cells(Z, 12, Orientation::Landscape, 1.25);
        let px = paint(&cells, Z, Some(PlaceKey::LeftHalf), 1.25);
        let at = |x: i32, y: i32| px[((y - Z.y) * Z.w + (x - Z.x)) as usize];
        assert_eq!(px.len(), 3840 * 2035);
        assert_eq!(at(1919, 1000), OUTLINE); // stroke, 3 px inside the left half
        assert_eq!(at(1916, 1000), FILL); // past the stroke, inside the hovered left half
        assert_eq!(at(1920, 1000), OUTLINE); // stroke, 3 px inside the right half
        assert_eq!(at(1923, 1000), 0); // past the stroke, not hovered
        assert_eq!(at(0, 1000), OUTLINE); // the zone's edge
        assert_eq!(at(1000, 1000), FILL); // inside the hovered left half
    }

    #[test]
    fn paint_without_a_hovered_place_fills_nothing() {
        let p = Rect {
            x: -2160,
            y: 48,
            w: 2160,
            h: 3792,
        };
        let cells = drop_cells(p, 15, Orientation::Portrait, 1.5);
        let px = paint(&cells, p, None, 1.5);
        assert!(px.iter().all(|&c| c == 0 || c == OUTLINE));
        let at = |x: i32, y: i32| px[((y - p.y) * p.w + (x - p.x)) as usize];
        // The line between the top and the bottom half, 3 px on each side at 150 %.
        assert_eq!(at(-1000, 1941), OUTLINE);
        assert_eq!(at(-1000, 1946), OUTLINE);
        assert_eq!(at(-1000, 1940), 0);
        assert_eq!(at(-1000, 1947), 0);
    }
}
