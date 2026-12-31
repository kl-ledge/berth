//! Turns stored instances into what is actually shown on the current monitors.
//!
//! Stored cells and sizes never change here: a tile whose monitor is gone, or that no
//! longer fits after a scale change, is only *shown* elsewhere or in another size.

use super::allowed::{held, Allowed};
use super::grid::{Cell, Grid, Rect, Size};
use super::place::{fits, is_free, nearest_free, Instance, MonitorId, WidgetKind};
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
    /// Size the tile is shown at.
    pub size: Size,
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
pub fn grid_of(monitor: &MonitorInfo, widget_pct: u16, docks: &[Rect]) -> Grid {
    Grid::for_work_area(free_zone(monitor, docks), monitor.dpi_scale, widget_pct)
}

/// The size a tile stored as `stored` is shown at on `grid`: what its widget allows says
/// it ([`Allowed::shown_as`]); a widget that is not there (`None`) keeps the stored size.
/// `None` when the grid holds no size for it.
pub(crate) fn shown_size(allowed: Option<Allowed>, stored: Size, grid: &Grid) -> Option<Size> {
    let cells = (grid.cols, grid.rows);
    match allowed {
        Some(allowed) => allowed.shown_as(stored, cells),
        None => held(stored, cells).then_some(stored),
    }
}

/// The passes of [`resolve`], in order: an earlier one takes its cells first.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Pass {
    /// Tiles at their stored cell and size.
    Exact,
    /// Tiles at their stored cell, smaller than stored.
    Reduced,
    /// Tiles that find another cell on their monitor.
    Moved,
    /// Tiles whose monitor is absent.
    Orphans,
}

/// Decides where every instance is shown and at which size, ordered by instance id.
///
/// `allowed` says the sizes of a kind, `None` for a widget that is not there. Tiles that
/// fit their own monitor at their stored cell and size stay there. Then the reduced ones
/// that fit at their stored cell stay there too: after, because stored cells may overlap (a
/// tile can be put on those of a tile not shown). Then the ones that no longer fit, or are
/// shown larger than stored, move to the nearest free cell of their monitor.
/// Last, orphans (monitor absent) go to the primary monitor at the nearest
/// free cell of their stored cell. A tile with no room anywhere is omitted. Grids stop
/// above `dock`, the dock's strip (see [`grid_of`]).
pub fn resolve(
    instances: &[Instance],
    monitors: &[MonitorInfo],
    widget_pct: u16,
    surface: Surface,
    docks: &[Rect],
    allowed: &dyn Fn(&WidgetKind) -> Option<Allowed>,
) -> Vec<Placed> {
    let Some(primary) = primary_of(monitors) else {
        return Vec::new();
    };
    let mut sorted: Vec<&Instance> = instances.iter().collect();
    sorted.sort_by_key(|i| i.id.0);
    let monitor = |id: &MonitorId| monitors.iter().find(|m| &m.id == id);

    let mut taken: Vec<Instance> = Vec::new();
    let mut out: Vec<Placed> = Vec::new();

    for pass in [Pass::Exact, Pass::Reduced, Pass::Moved, Pass::Orphans] {
        for inst in &sorted {
            let own = monitor(&inst.monitor);
            if out.iter().any(|p| p.instance.id == inst.id)
                || own.is_none() != (pass == Pass::Orphans)
            {
                continue;
            }
            let mon = own.unwrap_or(primary);
            let grid = grid_of(mon, widget_pct, docks);
            let Some(size) = shown_size(allowed(&inst.kind), inst.size, &grid) else {
                continue;
            };
            let at_its_cell = || {
                (fits(&grid, inst.cell, size) && is_free(&taken, &mon.id, inst.cell, size, None))
                    .then_some(inst.cell)
            };
            let cell = match pass {
                Pass::Exact if size == inst.size => at_its_cell(),
                Pass::Reduced if size.within(inst.size) => at_its_cell(),
                Pass::Exact | Pass::Reduced => None,
                Pass::Moved | Pass::Orphans => {
                    nearest_free(&taken, &mon.id, &grid, inst.cell, size, None)
                }
            };
            let Some(cell) = cell else { continue };
            taken.push(Instance {
                monitor: mon.id.clone(),
                cell,
                size,
                ..(*inst).clone()
            });
            out.push(Placed {
                instance: (*inst).clone(),
                shown_on: mon.id.clone(),
                cell,
                size,
                window: grid.window_rect(cell, size, surface),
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
    use crate::layout::{Allowed, InstanceId, Size, WidgetKind};

    fn any(_: &WidgetKind) -> Option<Allowed> {
        Some(Allowed::Range {
            min: Size::SMALL,
            max: Size::new(8, 8).unwrap(),
        })
    }

    fn size(cols: u16, rows: u16) -> Size {
        Size::new(cols, rows).unwrap()
    }

    /// A screen whose grid is `cols` by `rows` at 100 %.
    fn cells(cols: i32, rows: i32) -> MonitorInfo {
        let mut m = mon("a", 1.0, true);
        (m.work.w, m.work.h) = (48 + 156 * cols, 24 + 164 * rows);
        m.bounds = m.work;
        m
    }

    fn shown(p: &Placed) -> (Cell, Size) {
        (p.cell, p.size)
    }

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
            inst(1, "a", 0, 0, Size::SMALL),
            inst(2, "b", 0, 0, Size::SMALL),
        ];
        let placed = resolve(&list, &monitors, 100, Surface::Opaque, &[], &any);
        assert_eq!(placed[0].cell, placed[1].cell);
        assert!(placed[1].window.w > placed[0].window.w);
        assert_eq!((placed[0].scale, placed[1].scale), (1.25, 1.5));
    }

    #[test]
    fn resolve_gives_glass_tiles_their_card_as_window_and_keeps_cells() {
        let monitors = [mon("a", 1.5, true)];
        let list = [inst(1, "a", 2, 1, Size::LARGE)];
        let opaque = resolve(&list, &monitors, 100, Surface::Opaque, &[], &any);
        let glass = resolve(&list, &monitors, 100, Surface::Translucent, &[], &any);
        assert_eq!(glass[0].cell, opaque[0].cell);
        let grid = grid_of(&monitors[0], 100, &[]);
        assert_eq!(glass[0].window, grid.tile_rect(opaque[0].cell, Size::LARGE));
        assert_ne!(glass[0].window, opaque[0].window);
    }

    #[test]
    fn resolve_moves_orphans_to_primary() {
        let monitors = [mon("a", 1.0, true)];
        let list = [
            inst(1, "gone", 0, 0, Size::SMALL),
            inst(2, "a", 0, 0, Size::SMALL),
        ];
        let placed = resolve(&list, &monitors, 100, Surface::Opaque, &[], &any);
        assert_eq!(placed.len(), 2);
        assert_eq!(placed[1].cell, Cell { col: 0, row: 0 });
        assert_ne!(placed[0].cell, placed[1].cell);
        assert!(placed.iter().all(|p| p.shown_on.0 == "a"));
        assert_eq!(placed[0].instance.monitor.0, "gone");
    }

    #[test]
    fn resolve_restores_when_monitor_returns() {
        let list = [inst(1, "b", 2, 1, Size::SMALL)];
        let away = resolve(
            &list,
            &[mon("a", 1.0, true)],
            100,
            Surface::Opaque,
            &[],
            &any,
        );
        let back = resolve(
            &list,
            &[mon("a", 1.0, true), mon("b", 1.0, false)],
            100,
            Surface::Opaque,
            &[],
            &any,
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
            inst(1, "a", 0, 0, Size::LARGE),
            inst(2, "a", 1, 0, Size::SMALL),
        ];
        let placed = resolve(&list, &[small], 100, Surface::Opaque, &[], &any);
        assert_eq!(placed.len(), 1);
        assert_eq!(placed[0].instance.id.0, 2);
    }

    #[test]
    fn resolve_moves_overflowing_tile_to_nearest_free_cell_of_same_monitor() {
        // At 150 % the 1920-wide grid has 7 columns; column 11 no longer exists.
        let list = [inst(1, "a", 11, 0, Size::SMALL)];
        let placed = resolve(
            &list,
            &[mon("a", 1.0, true)],
            150,
            Surface::Opaque,
            &[],
            &any,
        );
        assert_eq!(placed[0].cell, Cell { col: 6, row: 0 });
        assert_eq!(list[0].cell, Cell { col: 11, row: 0 });
    }

    #[test]
    fn resolve_keeps_exactly_fitting_tile_against_lower_id_displaced_one() {
        let list = [
            inst(1, "a", 10, 0, Size::SMALL),
            inst(2, "a", 6, 0, Size::SMALL),
        ];
        let placed = resolve(
            &list,
            &[mon("a", 1.0, true)],
            150,
            Surface::Opaque,
            &[],
            &any,
        );
        assert_eq!(placed[1].cell, Cell { col: 6, row: 0 });
        assert_eq!(placed[0].cell, Cell { col: 5, row: 0 });
    }

    #[test]
    fn a_tile_larger_than_its_grid_is_shown_reduced_at_its_cell_and_comes_back() {
        let list = [inst(1, "a", 1, 0, size(4, 4))];
        let at = |m: MonitorInfo| resolve(&list, &[m], 100, Surface::Opaque, &[], &any).remove(0);
        let reduced = at(cells(6, 3));
        assert_eq!(shown(&reduced), (Cell { col: 1, row: 0 }, size(4, 3)));
        assert_eq!(reduced.instance, list[0]);
        let grid = grid_of(&cells(6, 3), 100, &[]);
        assert_eq!(
            reduced.window,
            grid.window_rect(reduced.cell, size(4, 3), Surface::Opaque)
        );
        let back = at(cells(6, 4));
        assert_eq!(shown(&back), (Cell { col: 1, row: 0 }, size(4, 4)));
    }

    #[test]
    fn a_reduced_tile_leaves_its_neighbours_in_place() {
        let list = [
            inst(1, "a", 0, 0, size(4, 4)),
            inst(2, "a", 4, 0, Size::LARGE),
        ];
        let placed = resolve(&list, &[cells(6, 3)], 100, Surface::Opaque, &[], &any);
        assert_eq!(shown(&placed[0]), (Cell { col: 0, row: 0 }, size(4, 3)));
        assert_eq!(shown(&placed[1]), (Cell { col: 4, row: 0 }, Size::LARGE));
    }

    #[test]
    fn a_reduced_tile_never_takes_the_cell_of_one_shown_as_stored() {
        // Stored cells overlap: tile 2 was put there while tile 1 was not shown.
        let list = [
            inst(1, "a", 0, 0, size(4, 4)),
            inst(2, "a", 1, 0, Size::SMALL),
        ];
        let placed = resolve(&list, &[cells(8, 3)], 100, Surface::Opaque, &[], &any);
        assert_eq!(shown(&placed[0]), (Cell { col: 2, row: 0 }, size(4, 3)));
        assert_eq!(shown(&placed[1]), (Cell { col: 1, row: 0 }, Size::SMALL));
    }

    #[test]
    fn a_tile_shown_as_stored_keeps_its_cell_even_when_the_reduced_one_has_no_other() {
        // No four free columns are left on the 6 by 3 grid.
        let list = [
            inst(1, "a", 0, 0, size(4, 4)),
            inst(2, "a", 3, 0, Size::SMALL),
        ];
        let placed = resolve(&list, &[cells(6, 3)], 100, Surface::Opaque, &[], &any);
        assert_eq!(placed.len(), 1);
        assert_eq!(placed[0].instance.id, InstanceId(2));
        assert_eq!(shown(&placed[0]), (Cell { col: 3, row: 0 }, Size::SMALL));
    }

    #[test]
    fn a_reduced_tile_keeps_its_cell_before_a_moved_one_takes_it() {
        // Tile 1 is past the last column and wants the nearest cell, one tile 2 covers.
        let list = [
            inst(1, "a", 9, 0, Size::SMALL),
            inst(2, "a", 2, 0, size(4, 4)),
        ];
        let placed = resolve(&list, &[cells(6, 3)], 100, Surface::Opaque, &[], &any);
        assert_eq!(shown(&placed[0]), (Cell { col: 1, row: 0 }, Size::SMALL));
        assert_eq!(shown(&placed[1]), (Cell { col: 2, row: 0 }, size(4, 3)));
    }

    #[test]
    fn a_tile_shown_larger_than_stored_never_displaces_one_that_fits() {
        // Tile 1 now has 2×2 only: the lower id does not give it its neighbour's cell.
        let mut grown = inst(1, "a", 0, 0, Size::SMALL);
        grown.kind = WidgetKind::from_static("grown");
        let list = [grown, inst(2, "a", 1, 0, Size::SMALL)];
        let allowed = |kind: &WidgetKind| match kind.as_str() {
            "grown" => Some(Allowed::List(vec![Size::LARGE])),
            _ => any(kind),
        };
        let placed = resolve(&list, &[cells(4, 3)], 100, Surface::Opaque, &[], &allowed);
        assert_eq!(shown(&placed[0]), (Cell { col: 0, row: 1 }, Size::LARGE));
        assert_eq!(shown(&placed[1]), (Cell { col: 1, row: 0 }, Size::SMALL));
        // Without a free place it is not shown, and the other one stays.
        let placed = resolve(&list, &[cells(2, 2)], 100, Surface::Opaque, &[], &allowed);
        assert_eq!(placed.len(), 1);
        assert_eq!(shown(&placed[0]), (Cell { col: 1, row: 0 }, Size::SMALL));
    }

    #[test]
    fn an_unknown_kind_keeps_its_stored_size() {
        let list = [inst(1, "a", 0, 0, size(3, 2))];
        let at = |m| resolve(&list, &[m], 100, Surface::Opaque, &[], &|_| None);
        assert_eq!(
            shown(&at(cells(6, 3))[0]),
            (Cell { col: 0, row: 0 }, size(3, 2))
        );
        assert!(at(cells(6, 1)).is_empty());
    }
}
