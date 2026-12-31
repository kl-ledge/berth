//! The sizes a widget may take, and the one shown when the stored size cannot be.

use super::grid::Size;

/// The most sizes the pill and the menu offer.
const OFFERED_MAX: usize = 6;

/// What the pill and the menu offer of a range, in this order.
const USUAL: [(u16, u16); OFFERED_MAX] = [(1, 1), (2, 1), (2, 2), (1, 4), (2, 4), (4, 2)];

/// The sizes a widget allows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Allowed {
    /// Exactly these; never empty.
    List(Vec<Size>),
    /// Every size from `min` to `max`, columns and rows separately; `min` is within `max`.
    Range {
        /// The fewest columns and rows.
        min: Size,
        /// The most columns and rows.
        max: Size,
    },
}

impl Allowed {
    /// Whether a tile may take `size`.
    pub fn contains(&self, size: Size) -> bool {
        match self {
            Allowed::List(sizes) => sizes.contains(&size),
            Allowed::Range { min, max } => min.within(size) && size.within(*max),
        }
    }

    /// The size of a new tile: the least area, then the fewest rows.
    ///
    /// # Panics
    ///
    /// On an empty list, which no manifest gives.
    pub fn smallest(&self) -> Size {
        match self {
            Allowed::List(sizes) => *sizes
                .iter()
                .min_by_key(|size| by_area(size))
                .expect("a widget allows a size"),
            Allowed::Range { min, .. } => *min,
        }
    }

    /// Whether there is only one size, so nothing to choose.
    pub fn is_single(&self) -> bool {
        match self {
            Allowed::List(sizes) => sizes.len() == 1,
            Allowed::Range { min, max } => min == max,
        }
    }

    /// What the pill and the menu offer, six at most: the smallest of a list, by area then
    /// rows; the usual sizes a range contains, or its two ends when it contains none.
    pub fn offered(&self) -> Vec<Size> {
        match self {
            Allowed::List(sizes) => {
                let mut sizes = sizes.clone();
                sizes.sort_by_key(by_area);
                sizes.truncate(OFFERED_MAX);
                sizes
            }
            Allowed::Range { min, max } => {
                let usual: Vec<Size> = USUAL
                    .iter()
                    .filter_map(|&(cols, rows)| Size::new(cols, rows))
                    .filter(|&size| self.contains(size))
                    .collect();
                match usual.is_empty() {
                    false => usual,
                    true if min == max => vec![*min],
                    true => vec![*min, *max],
                }
            }
        }
    }

    /// The size a tile stored as `stored` is shown at on a grid of `grid` columns and rows:
    /// the largest allowed (by area, then columns) within both, which is `stored` itself
    /// when it can be; else the smallest allowed, if the grid holds it.
    pub fn shown_as(&self, stored: Size, grid: (u16, u16)) -> Option<Size> {
        let (cols, rows) = stored.cells();
        let smallest = || Some(self.smallest()).filter(|size| held(*size, grid));
        let Some(room) = Size::new(cols.min(grid.0), rows.min(grid.1)) else {
            return smallest();
        };
        let largest = match self {
            Allowed::List(sizes) => sizes
                .iter()
                .copied()
                .filter(|size| size.within(room))
                .max_by_key(|size| (size.area(), size.cells().0)),
            Allowed::Range { min, max } => {
                let ((c, r), (max_c, max_r)) = (room.cells(), max.cells());
                Size::new(c.min(max_c), r.min(max_r)).filter(|size| min.within(*size))
            }
        };
        largest.or_else(smallest)
    }
}

/// Whether a grid of `grid` columns and rows holds a tile of `size`.
pub(super) fn held(size: Size, grid: (u16, u16)) -> bool {
    let (cols, rows) = size.cells();
    cols <= grid.0 && rows <= grid.1
}

fn by_area(size: &Size) -> (u16, u16) {
    (size.area(), size.cells().1)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(text: &str) -> Size {
        text.parse().unwrap()
    }

    fn list(sizes: &[&str]) -> Allowed {
        Allowed::List(sizes.iter().map(|t| s(t)).collect())
    }

    fn range(min: &str, max: &str) -> Allowed {
        Allowed::Range {
            min: s(min),
            max: s(max),
        }
    }

    fn sizes(texts: &[&str]) -> Vec<Size> {
        texts.iter().map(|t| s(t)).collect()
    }

    #[test]
    fn a_list_allows_its_sizes_only() {
        let allowed = list(&["1x1", "2x2"]);
        assert!(allowed.contains(s("2x2")));
        assert!(!allowed.contains(s("2x1")));
    }

    #[test]
    fn a_range_bounds_columns_and_rows_separately() {
        let allowed = range("2x1", "4x3");
        for inside in ["2x1", "4x3", "2x3", "4x1"] {
            assert!(allowed.contains(s(inside)), "{inside}");
        }
        for outside in ["1x1", "5x1", "2x4", "1x3"] {
            assert!(!allowed.contains(s(outside)), "{outside}");
        }
    }

    #[test]
    fn the_smallest_has_the_least_area_then_the_fewest_rows() {
        assert_eq!(list(&["2x2", "1x4", "4x1"]).smallest(), s("4x1"));
        assert_eq!(list(&["1x4", "1x3"]).smallest(), s("1x3"));
        assert_eq!(range("2x1", "4x4").smallest(), s("2x1"));
    }

    #[test]
    fn one_size_is_single() {
        assert!(list(&["2x2"]).is_single());
        assert!(range("2x2", "2x2").is_single());
        assert!(!list(&["1x1", "2x2"]).is_single());
        assert!(!range("1x1", "1x2").is_single());
    }

    #[test]
    fn a_list_offers_its_six_smallest_by_area_then_rows() {
        assert_eq!(
            list(&["2x2", "1x4", "4x1", "1x1"]).offered(),
            sizes(&["1x1", "4x1", "2x2", "1x4"])
        );
        let seven = list(&["8x8", "1x1", "1x2", "2x1", "3x3", "2x2", "5x5"]);
        assert_eq!(
            seven.offered(),
            sizes(&["1x1", "2x1", "1x2", "2x2", "3x3", "5x5"])
        );
    }

    #[test]
    fn a_range_offers_the_usual_sizes_it_contains() {
        assert_eq!(
            range("1x1", "8x8").offered(),
            sizes(&["1x1", "2x1", "2x2", "1x4", "2x4", "4x2"])
        );
        assert_eq!(range("2x1", "4x3").offered(), sizes(&["2x1", "2x2", "4x2"]));
    }

    #[test]
    fn a_range_without_a_usual_size_offers_its_ends() {
        assert_eq!(range("3x3", "5x5").offered(), sizes(&["3x3", "5x5"]));
        assert_eq!(range("3x3", "3x3").offered(), sizes(&["3x3"]));
    }

    #[test]
    fn the_size_shown_is_the_stored_one_when_allowed_and_held_by_the_grid() {
        assert_eq!(
            range("1x1", "8x8").shown_as(s("4x4"), (6, 4)),
            Some(s("4x4"))
        );
        assert_eq!(
            list(&["1x1", "2x2"]).shown_as(s("2x2"), (6, 3)),
            Some(s("2x2"))
        );
    }

    #[test]
    fn a_size_that_cannot_be_shown_gives_way_to_the_largest_inside_it() {
        for (allowed, stored, grid, shown) in [
            (range("1x1", "8x8"), "4x4", (6, 3), "4x3"),
            (range("1x1", "3x8"), "4x4", (20, 9), "3x4"),
            (list(&["1x1", "2x2"]), "2x4", (6, 4), "2x2"),
            // As large: the most columns.
            (list(&["1x2", "2x1"]), "2x2", (6, 4), "2x1"),
        ] {
            assert_eq!(
                allowed.shown_as(s(stored), grid),
                Some(s(shown)),
                "{allowed:?} {stored} {grid:?}"
            );
        }
    }

    #[test]
    fn with_nothing_inside_the_stored_size_the_smallest_is_shown_if_the_grid_holds_it() {
        let large = list(&["2x2"]);
        assert_eq!(large.shown_as(s("1x1"), (6, 4)), Some(s("2x2")));
        assert_eq!(large.shown_as(s("2x2"), (1, 4)), None);
        assert_eq!(large.shown_as(s("1x1"), (0, 0)), None);
        assert_eq!(
            range("2x2", "4x4").shown_as(s("1x4"), (6, 4)),
            Some(s("2x2"))
        );
    }
}
