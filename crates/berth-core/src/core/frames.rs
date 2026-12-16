//! Where a tile and the widget gallery stand, as plain rectangles.
//!
//! Nothing here places a window: the app reads these to animate a tile and to open the gallery.

use crate::layout::{InstanceId, MonitorId, Rect};

use super::Core;

/// Where a tile stands: its window, its visible card, and the screen scale.
#[derive(Debug, Clone, PartialEq)]
pub struct TileFrame {
    /// The monitor the tile is shown on.
    pub monitor: MonitorId,
    /// The tile's window, shadow margin included, in physical pixels.
    pub window: Rect,
    /// The visible card inside the window, in physical pixels.
    pub tile: Rect,
    /// The scale factor of that monitor.
    pub dpi_scale: f64,
}

/// Where the widget gallery rises from on one screen.
#[derive(Debug, Clone, PartialEq)]
pub struct GalleryAnchor {
    /// The monitor the gallery opens on.
    pub monitor: MonitorId,
    /// Horizontal centre of the dock, or of the work area when there is no dock to rise from.
    pub center_x: i32,
    /// The edge the gallery rests on: the dock's top, or the work area's bottom.
    pub bottom: i32,
    /// The monitor's work area, in physical pixels.
    pub work: Rect,
    /// The scale factor of that monitor.
    pub dpi_scale: f64,
}

impl Core {
    /// Where the tile `id` stands, or `None` when it is not shown. `window` is as placed;
    /// `tile` is its card on that screen's grid, so the two differ by the shadow margin
    /// (none on a glass surface).
    pub fn tile_frame(&self, id: InstanceId) -> Option<TileFrame> {
        let placed = self.placed().into_iter().find(|p| p.instance.id == id)?;
        let monitor = self.monitor_or_primary(&placed.shown_on);
        let tile = self
            .grid(monitor)
            .tile_rect(placed.cell, placed.instance.size);
        Some(TileFrame {
            monitor: monitor.id.clone(),
            window: placed.window,
            tile,
            dpi_scale: monitor.dpi_scale,
        })
    }

    /// Where the gallery rises from on `monitor` (an unknown id means the primary): the
    /// middle and top of that screen's dock when it is shown (its plate as last reported,
    /// else its strip), otherwise the middle and bottom of the work area.
    pub fn gallery_anchor(&self, monitor: &MonitorId) -> GalleryAnchor {
        let m = self.monitor_or_primary(monitor);
        let dock = self
            .dock_layouts()
            .into_iter()
            .find(|d| d.monitor == m.id)
            .filter(|d| d.visible);
        let (center_x, bottom) = match dock {
            Some(d) => {
                let r = self.dock_plate(&m.id).unwrap_or(d.rect);
                (r.x + r.w / 2, r.y)
            }
            None => (m.work.x + m.work.w / 2, m.work.y + m.work.h),
        };
        GalleryAnchor {
            monitor: m.id.clone(),
            center_x,
            bottom,
            work: m.work,
            dpi_scale: m.dpi_scale,
        }
    }
}
