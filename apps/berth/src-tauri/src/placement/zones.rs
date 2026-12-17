//! The drop zones drawn while Ctrl is held during a drag: a [`ZoneLayer`] over the free
//! zone of the pointer's screen, outlining each zone in Berth's accent with the accent
//! frame's rounded corners. Nothing is filled and nothing is white: the preview's accent
//! frame, just under the layer, marks the zone the drop would use.
//!
//! It lives on the main thread: opened at the first Ctrl of a session, hidden when Ctrl
//! goes up or the pointer leaves every screen, closed at the session's end. It paints
//! again only when the screen changed. The cells are
//! `berth-core`'s ([`drop_cells`]); this module only turns them into pixels, and
//! [`super::drag`] says when to show them.

use std::cell::RefCell;

use berth_core::layout::{MonitorInfo, Rect};
use berth_core::placement::{drop_cells, free_zone, margin_px, DropCell, Orientation};
use berth_shell::{paint_outline, FrameStyle, WindowHandle, ZoneLayer};

use crate::log;

/// Alpha of every zone outline: the accent at 50 %.
pub const OUTLINE_ALPHA: u8 = 128;

/// The open layer, and what it shows.
struct Zones {
    layer: ZoneLayer,
    /// The screen index and accent last painted, `None` while hidden.
    painted: Option<(usize, [u8; 3])>,
    /// Whether the last paint reached the screen; a refused one is not tried again
    /// until the screen or the accent changes.
    shown: bool,
}

thread_local! {
    static ZONES: RefCell<Option<Zones>> = const { RefCell::new(None) };
}

/// Shows the zones of `monitor`, screen `index` of the session, outlined in the accent
/// `rgb` (read by the caller when the layer is shown, so a change applies at the next
/// drag), just under `above`. Opens the layer at its first call and paints again only
/// when `(index, rgb)` changed. Returns the layer's window, for the preview to go below
/// it, or `None` when the layer could not be opened or shown (logged).
pub fn show(
    monitor: &MonitorInfo,
    index: usize,
    docks: &[Rect],
    gap: u16,
    rgb: [u8; 3],
    above: WindowHandle,
) -> Option<WindowHandle> {
    ZONES.with_borrow_mut(|zones| {
        if zones.is_none() {
            *zones = open();
        }
        let z = zones.as_mut()?;
        if z.painted != Some((index, rgb)) {
            let zone = free_zone(monitor, docks);
            let scale = monitor.dpi_scale;
            let margin = margin_px(gap, scale);
            let cells = drop_cells(zone, margin, Orientation::of(monitor.bounds), scale);
            let pixels = paint(&cells, zone, rgb, scale);
            let rect = (zone.x, zone.y, zone.w, zone.h);
            z.painted = Some((index, rgb));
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
/// bottom: transparent everywhere, each stroked side of a cell outlined inside it in the
/// accent `rgb` at [`OUTLINE_ALPHA`], `round(2 × scale)` px wide, with the accent frame's
/// rounded corners (its radius at the same scale). Nothing is filled.
pub fn paint(cells: &[DropCell], zone: Rect, rgb: [u8; 3], dpi_scale: f64) -> Vec<u32> {
    let width = usize::try_from(zone.w).unwrap_or(0);
    let height = usize::try_from(zone.h).unwrap_or(0);
    let mut pixels = vec![0; width * height];
    let style = FrameStyle::at_scale(rgb, dpi_scale);
    for cell in cells {
        let r = cell.rect;
        let outline = paint_outline(
            r.w,
            r.h,
            style,
            [cell.top, cell.right, cell.bottom, cell.left],
            OUTLINE_ALPHA,
        );
        blit(&mut pixels, zone, r, &outline);
    }
    pixels
}

/// Copies the non-clear pixels of `source`, which covers `rect`, onto the part of `rect`
/// that lies in `zone`.
fn blit(pixels: &mut [u32], zone: Rect, rect: Rect, source: &[u32]) {
    for row in 0..rect.h {
        let y = rect.y + row;
        if y < zone.y || y >= zone.y + zone.h {
            continue;
        }
        for col in 0..rect.w {
            let x = rect.x + col;
            let color = source[(row * rect.w + col) as usize];
            if color != 0 && x >= zone.x && x < zone.x + zone.w {
                pixels[((y - zone.y) * zone.w + (x - zone.x)) as usize] = color;
            }
        }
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

    const CORAL: [u8; 3] = [0xd6, 0x54, 0x3d];
    /// CORAL at [`OUTLINE_ALPHA`], premultiplied.
    const STROKE: u32 = 0x806B_2A1F;

    #[test]
    fn paint_outlines_the_cells_in_the_accent_and_fills_nothing() {
        let cells = drop_cells(Z, 12, Orientation::Landscape, 1.25);
        let px = paint(&cells, Z, CORAL, 1.25);
        let at = |x: i32, y: i32| px[((y - Z.y) * Z.w + (x - Z.x)) as usize];
        assert_eq!(px.len(), 3840 * 2035);
        assert_eq!(at(1919, 1000), STROKE); // 3 px inside the left half
        assert_eq!(at(1920, 1000), STROKE); // 3 px inside the right half
        assert_eq!(at(1916, 1000), 0); // past the stroke: not filled
        assert_eq!(at(1000, 1000), 0); // inside a cell
        assert_eq!(at(0, 1000), STROKE); // the zone's edge
    }

    #[test]
    fn paint_rounds_the_corners_at_the_frames_radius() {
        let cells = drop_cells(Z, 12, Orientation::Landscape, 1.25);
        let px = paint(&cells, Z, CORAL, 1.25);
        let at = |x: i32, y: i32| px[((y - Z.y) * Z.w + (x - Z.x)) as usize];
        // The zone's top-left corner pixel lies outside the radius, so it is clear.
        assert_eq!(at(0, Z.y), 0);
        assert_eq!(at(Z.w - 1, Z.y + Z.h - 1), 0);
        // Past the radius (18 px at 125 %), the straight edge is stroked.
        assert_eq!(at(40, Z.y), STROKE);
    }

    #[test]
    fn paint_draws_nothing_white() {
        let p = Rect {
            x: -2160,
            y: 48,
            w: 2160,
            h: 3792,
        };
        let cells = drop_cells(p, 15, Orientation::Portrait, 1.5);
        let px = paint(&cells, p, CORAL, 1.5);
        let at = |x: i32, y: i32| px[((y - p.y) * p.w + (x - p.x)) as usize];
        assert!(px.iter().all(|&c| c == 0 || (c >> 24) <= 128));
        assert!(
            px.iter()
                .filter(|&&c| c != 0)
                .all(|&c| (c >> 16) & 0xFF >= (c & 0xFF)),
            "only coral-ish pixels"
        );
        // The line between the top and the bottom half, 3 px on each side at 150 %.
        assert_eq!(at(-1000, 1941), STROKE);
        assert_eq!(at(-1000, 1946), STROKE);
        assert_eq!(at(-1000, 1940), 0);
        assert_eq!(at(-1000, 1947), 0);
    }

    #[test]
    fn another_accent_gives_other_pixels() {
        let cells = drop_cells(Z, 12, Orientation::Landscape, 1.0);
        let blue = paint(&cells, Z, [0, 0, 255], 1.0);
        assert!(blue.contains(&0x8000_0080));
    }
}
