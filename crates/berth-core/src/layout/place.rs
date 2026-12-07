//! Placement rules: which cells are free and where a widget may go.
//!
//! Instances on other monitors never block; `ignore` lets a moving instance
//! pass over its own cells.

use serde::{Deserialize, Serialize};

use super::grid::{Cell, Grid, Size};

/// Stable identifier of a monitor.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct MonitorId(pub String);

/// Identifier of a placed widget instance.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct InstanceId(pub u32);

/// The kind of widget an instance shows: a lowercase id the front-end registry knows.
///
/// Rust does not list the kinds; it only checks the shape of a new one.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(transparent)]
pub struct WidgetKind(String);

impl WidgetKind {
    /// Parses `s` as a kind id (`^[a-z][a-z0-9-]{1,31}$`); `None` when it has another shape.
    pub fn parse(s: &str) -> Option<WidgetKind> {
        let mut chars = s.chars();
        let valid = (2..=32).contains(&s.len())
            && chars.next().is_some_and(|c| c.is_ascii_lowercase())
            && chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
        valid.then(|| WidgetKind(s.to_owned()))
    }

    /// Builds a kind from a constant.
    ///
    /// # Panics
    /// When `s` is not a valid kind id; reserved for constants.
    pub fn from_static(s: &'static str) -> WidgetKind {
        WidgetKind::parse(s).unwrap_or_else(|| panic!("invalid widget kind {s:?}"))
    }

    /// The id as a string.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// A widget placed on a monitor's grid.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Instance {
    /// Instance identifier.
    pub id: InstanceId,
    /// Widget kind.
    pub kind: WidgetKind,
    /// Tile size.
    pub size: Size,
    /// Monitor the instance sits on.
    pub monitor: MonitorId,
    /// Top-left cell.
    pub cell: Cell,
}

/// Returns whether a tile of `size` at `cell` lies entirely inside the grid.
pub fn fits(grid: &Grid, cell: Cell, size: Size) -> bool {
    let (c, r) = size.cells();
    u32::from(cell.col) + u32::from(c) <= u32::from(grid.cols)
        && u32::from(cell.row) + u32::from(r) <= u32::from(grid.rows)
}

fn overlaps(a: Cell, asz: Size, b: Cell, bsz: Size) -> bool {
    let ((ac, ar), (bc, br)) = (asz.cells(), bsz.cells());
    a.col < b.col + bc && b.col < a.col + ac && a.row < b.row + br && b.row < a.row + ar
}

/// Returns whether no other instance on `monitor` overlaps the tile.
///
/// The instance named by `ignore` is skipped, so it can be moved onto cells
/// it already covers.
pub fn is_free(
    instances: &[Instance],
    monitor: &MonitorId,
    cell: Cell,
    size: Size,
    ignore: Option<InstanceId>,
) -> bool {
    !instances.iter().any(|i| {
        &i.monitor == monitor && Some(i.id) != ignore && overlaps(cell, size, i.cell, i.size)
    })
}

/// Finds the free cell closest to `wanted` by Manhattan distance.
///
/// Ties go to the topmost cell, then the leftmost. Returns `None` when the
/// tile fits nowhere.
pub fn nearest_free(
    instances: &[Instance],
    monitor: &MonitorId,
    grid: &Grid,
    wanted: Cell,
    size: Size,
    ignore: Option<InstanceId>,
) -> Option<Cell> {
    let mut best: Option<(u32, Cell)> = None;
    for row in 0..grid.rows {
        for col in 0..grid.cols {
            let cell = Cell { col, row };
            if !fits(grid, cell, size) || !is_free(instances, monitor, cell, size, ignore) {
                continue;
            }
            let dist = u32::from(col.abs_diff(wanted.col)) + u32::from(row.abs_diff(wanted.row));
            if best.is_none_or(|(d, _)| dist < d) {
                best = Some((dist, cell));
            }
        }
    }
    best.map(|(_, cell)| cell)
}

/// Returns the first free cell scanning row by row, left to right.
pub fn first_free(
    instances: &[Instance],
    monitor: &MonitorId,
    grid: &Grid,
    size: Size,
) -> Option<Cell> {
    (0..grid.rows)
        .flat_map(|row| (0..grid.cols).map(move |col| Cell { col, row }))
        .find(|&cell| fits(grid, cell, size) && is_free(instances, monitor, cell, size, None))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn grid() -> Grid {
        Grid {
            origin: (0, 0),
            pitch: (10, 10),
            cols: 6,
            rows: 4,
            scale: 1.0,
        }
    }

    fn mon(name: &str) -> MonitorId {
        MonitorId(name.into())
    }

    fn at(id: u32, monitor: &str, col: u16, row: u16, size: Size) -> Instance {
        Instance {
            id: InstanceId(id),
            kind: WidgetKind::from_static("clock"),
            size,
            monitor: mon(monitor),
            cell: Cell { col, row },
        }
    }

    fn c(col: u16, row: u16) -> Cell {
        Cell { col, row }
    }

    #[test]
    fn nearest_free_returns_wanted_when_free() {
        assert_eq!(
            nearest_free(&[], &mon("a"), &grid(), c(3, 2), Size::Small, None),
            Some(c(3, 2))
        );
    }

    #[test]
    fn nearest_free_skips_cells_covered_by_a_wide_tile() {
        let items = [at(1, "a", 0, 2, Size::Wide)];
        let got = nearest_free(&items, &mon("a"), &grid(), c(1, 2), Size::Small, None);
        assert_eq!(got, Some(c(1, 1)));
    }

    #[test]
    fn nearest_free_ignores_the_moving_instance() {
        let items = [at(1, "a", 2, 1, Size::Small)];
        let got = nearest_free(
            &items,
            &mon("a"),
            &grid(),
            c(2, 1),
            Size::Small,
            Some(InstanceId(1)),
        );
        assert_eq!(got, Some(c(2, 1)));
    }

    #[test]
    fn nearest_free_ties_break_top_then_left() {
        let items = [at(1, "a", 2, 1, Size::Small)];
        let got = nearest_free(&items, &mon("a"), &grid(), c(2, 1), Size::Small, None);
        assert_eq!(got, Some(c(2, 0)));
        let items = [at(1, "a", 2, 1, Size::Small), at(2, "a", 2, 0, Size::Small)];
        let got = nearest_free(&items, &mon("a"), &grid(), c(2, 1), Size::Small, None);
        assert_eq!(got, Some(c(1, 1)));
    }

    #[test]
    fn large_tile_needs_two_rows_and_two_columns() {
        let g = grid();
        assert!(fits(&g, c(4, 2), Size::Large));
        assert!(!fits(&g, c(5, 0), Size::Large));
        assert!(!fits(&g, c(0, 3), Size::Large));
        assert!(!fits(&g, c(5, 0), Size::Wide));
        assert_eq!(
            nearest_free(&[], &mon("a"), &g, c(5, 3), Size::Large, None),
            Some(c(4, 2))
        );
    }

    #[test]
    fn nearest_free_is_none_when_grid_is_full() {
        let g = Grid {
            cols: 2,
            rows: 1,
            ..grid()
        };
        let items = [at(1, "a", 0, 0, Size::Small), at(2, "a", 1, 0, Size::Small)];
        assert_eq!(
            nearest_free(&items, &mon("a"), &g, c(0, 0), Size::Small, None),
            None
        );
        assert_eq!(first_free(&items, &mon("a"), &g, Size::Small), None);
    }

    #[test]
    fn first_free_scans_rows_then_columns() {
        let items = [at(1, "a", 0, 0, Size::Wide), at(2, "a", 2, 0, Size::Large)];
        assert_eq!(
            first_free(&items, &mon("a"), &grid(), Size::Small),
            Some(c(4, 0))
        );
        assert_eq!(
            first_free(&items, &mon("a"), &grid(), Size::Large),
            Some(c(4, 0))
        );
        assert_eq!(
            first_free(&items, &mon("a"), &grid(), Size::Wide),
            Some(c(4, 0))
        );
    }

    #[test]
    fn instances_on_other_monitors_do_not_block() {
        let items = [at(1, "b", 0, 0, Size::Large)];
        assert_eq!(
            first_free(&items, &mon("a"), &grid(), Size::Small),
            Some(c(0, 0))
        );
        assert!(is_free(&items, &mon("a"), c(0, 0), Size::Large, None));
        assert!(!is_free(&items, &mon("b"), c(1, 1), Size::Small, None));
    }

    #[test]
    fn kind_accepts_lowercase_ids_and_rejects_the_rest() {
        assert!(WidgetKind::parse("system").is_some());
        assert!(WidgetKind::parse("world-clock2").is_some());
        for bad in ["", "a", "System", "9lives", "-x", "a_b", &"a".repeat(33)] {
            assert!(WidgetKind::parse(bad).is_none(), "{bad}");
        }
    }

    #[test]
    fn kind_json_is_the_bare_string() {
        let k = WidgetKind::from_static("clock");
        assert_eq!(serde_json::to_string(&k).unwrap(), "\"clock\"");
        let read: WidgetKind = serde_json::from_str("\"notes\"").unwrap(); // unknown kinds still load
        assert_eq!(read.as_str(), "notes");
    }
}
