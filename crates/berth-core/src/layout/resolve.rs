//! Turns stored instances into what is actually shown on the current monitors.
//!
//! Stored cells never change here: a tile whose monitor is gone, or that no
//! longer fits after a scale change, is only *shown* elsewhere.

use super::grid::{Cell, Grid, Rect};
use super::place::{fits, is_free, nearest_free, Instance, MonitorId};
use crate::placement::free_zone;
use crate::settings::Surface;

/// A connected monitor as the core sees it.
#[derive(Debug, Clone, PartialEq)]
pub struct MonitorInfo {
    /// Stable identifier.
    pub id: MonitorId,
    /// Whole screen in physical pixels.
    pub bounds: Rect,
    /// Work area in physical pixels.
    pub work: Rect,
    /// Monitor scale (1.25 for 125 %).
    pub dpi_scale: f64,
    /// Whether this is the primary monitor.
    pub primary: bool,
}

/// An instance together with where it is shown.
#[derive(Debug, Clone, PartialEq)]
pub struct Placed {
    /// The stored instance, unchanged.
    pub instance: Instance,
    /// Monitor the tile is shown on.
    pub shown_on: MonitorId,
    /// Cell the tile is shown at.
    pub cell: Cell,
    /// Window rectangle (tile plus shadow margin) in physical pixels.
    pub window: Rect,
    /// Effective scale of that monitor's grid.
    pub scale: f64,
}

/// Returns the primary monitor, or the first one when none is flagged.
pub fn primary_of(monitors: &[MonitorInfo]) -> Option<&MonitorInfo> {
    monitors.iter().find(|m| m.primary).or(monitors.first())
}

/// Builds the grid of a monitor at the given widget scale, on the monitor's free zone:
/// its work area, stopped above `dock` (the dock's strip) when the dock is on it, so no
/// tile sits under the dock.
pub fn grid_of(monitor: &MonitorInfo, widget_pct: u16, dock: Option<Rect>) -> Grid {
    Grid::for_work_area(free_zone(monitor, dock), monitor.dpi_scale, widget_pct)
}

/// Decides where every instance is shown, ordered by instance id.
///
/// Tiles that fit their own monitor at their stored cell stay there. Then the
/// ones that no longer fit move to the nearest free cell of their monitor.
/// Last, orphans (monitor absent) go to the primary monitor at the nearest
/// free cell of their stored cell. A tile with no room anywhere is omitted. Grids stop
/// above `dock`, the dock's strip (see [`grid_of`]).
pub fn resolve(
    instances: &[Instance],
    monitors: &[MonitorInfo],
    widget_pct: u16,
    surface: Surface,
    dock: Option<Rect>,
) -> Vec<Placed> {
    let Some(primary) = primary_of(monitors) else {
        return Vec::new();
    };
    let mut sorted: Vec<&Instance> = instances.iter().collect();
    sorted.sort_by_key(|i| i.id.0);
    let monitor = |id: &MonitorId| monitors.iter().find(|m| &m.id == id);

    let mut taken: Vec<Instance> = Vec::new();
    let mut out: Vec<Placed> = Vec::new();

    for (orphans, exact) in [(false, true), (false, false), (true, false)] {
        for inst in &sorted {
            let own = monitor(&inst.monitor);
            if out.iter().any(|p| p.instance.id == inst.id) || own.is_none() != orphans {
                continue;
            }
            let mon = own.unwrap_or(primary);
            let grid = grid_of(mon, widget_pct, dock);
            let cell = if exact {
                (fits(&grid, inst.cell, inst.size)
                    && is_free(&taken, &mon.id, inst.cell, inst.size, None))
                .then_some(inst.cell)
            } else {
                nearest_free(&taken, &mon.id, &grid, inst.cell, inst.size, None)
            };
            let Some(cell) = cell else { continue };
            taken.push(Instance {
                monitor: mon.id.clone(),
                cell,
                ..(*inst).clone()
            });
            out.push(Placed {
                instance: (*inst).clone(),
                shown_on: mon.id.clone(),
                cell,
                window: grid.window_rect(cell, inst.size, surface),
                scale: grid.scale,
            });
        }
    }
    out.sort_by_key(|p| p.instance.id.0);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::layout::{InstanceId, Size, WidgetKind};

    fn mon(id: &str, scale: f64, primary: bool) -> MonitorInfo {
        MonitorInfo {
            id: MonitorId(id.into()),
            bounds: Rect {
                x: 0,
                y: 0,
                w: 1920,
                h: 1000,
            },
            work: Rect {
                x: 0,
                y: 0,
                w: 1920,
                h: 1000,
            },
            dpi_scale: scale,
            primary,
        }
    }

    fn inst(id: u32, monitor: &str, col: u16, row: u16, size: Size) -> Instance {
        Instance {
            id: InstanceId(id),
            kind: WidgetKind::from_static("clock"),
            size,
            monitor: MonitorId(monitor.into()),
            cell: Cell { col, row },
        }
    }

    #[test]
    fn resolve_gives_window_rects_per_monitor_scale() {
        let monitors = [mon("a", 1.25, true), mon("b", 1.5, false)];
        let list = [
            inst(1, "a", 0, 0, Size::Small),
            inst(2, "b", 0, 0, Size::Small),
        ];
        let placed = resolve(&list, &monitors, 100, Surface::Opaque, None);
        assert_eq!(placed[0].cell, placed[1].cell);
        assert!(placed[1].window.w > placed[0].window.w);
        assert_eq!((placed[0].scale, placed[1].scale), (1.25, 1.5));
    }

    #[test]
    fn resolve_gives_glass_tiles_their_card_as_window_and_keeps_cells() {
        let monitors = [mon("a", 1.5, true)];
        let list = [inst(1, "a", 2, 1, Size::Large)];
        let opaque = resolve(&list, &monitors, 100, Surface::Opaque, None);
        let glass = resolve(&list, &monitors, 100, Surface::Liquid, None);
        assert_eq!(glass[0].cell, opaque[0].cell);
        let grid = grid_of(&monitors[0], 100, None);
        assert_eq!(glass[0].window, grid.tile_rect(opaque[0].cell, Size::Large));
        assert_ne!(glass[0].window, opaque[0].window);
    }

    #[test]
    fn resolve_moves_orphans_to_primary() {
        let monitors = [mon("a", 1.0, true)];
        let list = [
            inst(1, "gone", 0, 0, Size::Small),
            inst(2, "a", 0, 0, Size::Small),
        ];
        let placed = resolve(&list, &monitors, 100, Surface::Opaque, None);
        assert_eq!(placed.len(), 2);
        assert_eq!(placed[1].cell, Cell { col: 0, row: 0 });
        assert_ne!(placed[0].cell, placed[1].cell);
        assert!(placed.iter().all(|p| p.shown_on.0 == "a"));
        assert_eq!(placed[0].instance.monitor.0, "gone");
    }

    #[test]
    fn resolve_restores_when_monitor_returns() {
        let list = [inst(1, "b", 2, 1, Size::Small)];
        let away = resolve(&list, &[mon("a", 1.0, true)], 100, Surface::Opaque, None);
        let back = resolve(
            &list,
            &[mon("a", 1.0, true), mon("b", 1.0, false)],
            100,
            Surface::Opaque,
            None,
        );
        assert_eq!(away[0].shown_on.0, "a");
        assert_eq!(
            (back[0].shown_on.0.as_str(), back[0].cell),
            ("b", list[0].cell)
        );
        assert_eq!(list[0].cell, Cell { col: 2, row: 1 });
    }

    #[test]
    fn resolve_omits_tiles_that_no_longer_fit() {
        let mut small = mon("a", 1.0, true);
        small.work.w = 400;
        small.work.h = 200;
        let list = [
            inst(1, "a", 0, 0, Size::Large),
            inst(2, "a", 1, 0, Size::Small),
        ];
        let placed = resolve(&list, &[small], 100, Surface::Opaque, None);
        assert_eq!(placed.len(), 1);
        assert_eq!(placed[0].instance.id.0, 2);
    }

    #[test]
    fn resolve_moves_overflowing_tile_to_nearest_free_cell_of_same_monitor() {
        // At 150 % the 1920-wide grid has 7 columns; column 11 no longer exists.
        let list = [inst(1, "a", 11, 0, Size::Small)];
        let placed = resolve(&list, &[mon("a", 1.0, true)], 150, Surface::Opaque, None);
        assert_eq!(placed[0].cell, Cell { col: 6, row: 0 });
        assert_eq!(list[0].cell, Cell { col: 11, row: 0 });
    }

    #[test]
    fn resolve_keeps_exactly_fitting_tile_against_lower_id_displaced_one() {
        let list = [
            inst(1, "a", 10, 0, Size::Small),
            inst(2, "a", 6, 0, Size::Small),
        ];
        let placed = resolve(&list, &[mon("a", 1.0, true)], 150, Surface::Opaque, None);
        assert_eq!(placed[1].cell, Cell { col: 6, row: 0 });
        assert_eq!(placed[0].cell, Cell { col: 5, row: 0 });
    }
}
