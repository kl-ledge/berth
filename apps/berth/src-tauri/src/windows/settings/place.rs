//! Where the settings window opens the first time, and how small it may get.

/// Margin kept free around the settings window, each way, on a small work area.
const SETTINGS_MARGIN: f64 = 48.0;

/// The settings window's logical size: the mockup's 1200 × 800, shrunk to the work area
/// (`work_width` × `work_height`, logical) minus [`SETTINGS_MARGIN`] each way.
pub(super) fn settings_size(work_width: f64, work_height: f64) -> (f64, f64) {
    (
        1200f64.min(work_width - SETTINGS_MARGIN),
        800f64.min(work_height - SETTINGS_MARGIN),
    )
}

/// The smallest logical size the user may give the settings window: the left column's 480
/// and a page wide enough for its longest choice (« Masquer le dock »), or the opening size
/// on a work area smaller than that.
pub(super) fn settings_min_size(work_width: f64, work_height: f64) -> (f64, f64) {
    let (width, height) = settings_size(work_width, work_height);
    (940f64.min(width), 560f64.min(height))
}

/// The settings window's place at its first showing.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Placement {
    /// Left edge, in physical pixels.
    pub x: i32,
    /// Top edge, in physical pixels.
    pub y: i32,
    /// Width, in physical pixels.
    pub width: u32,
    /// Height, in physical pixels.
    pub height: u32,
    /// The smallest size, logical: Tauri scales it to the screen the window is on.
    pub min: (f64, f64),
}

/// Centres the window in `work` (x, y, width, height in physical pixels), the work area of
/// a screen at scale `dpi`.
pub(super) fn first_placement(work: (i32, i32, i32, i32), dpi: f64) -> Placement {
    let (work_width, work_height) = (f64::from(work.2) / dpi, f64::from(work.3) / dpi);
    let (width, height) = settings_size(work_width, work_height);
    let (width, height) = ((width * dpi).round() as i32, (height * dpi).round() as i32);
    Placement {
        x: work.0 + (work.2 - width) / 2,
        y: work.1 + (work.3 - height) / 2,
        width: width.max(0) as u32,
        height: height.max(0) as u32,
        min: settings_min_size(work_width, work_height),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_window_is_centred_on_the_work_area() {
        let at = first_placement((0, 32, 1920, 1000), 1.0);
        assert_eq!((at.x, at.y, at.width, at.height), (360, 132, 1200, 800));
        assert_eq!(at.min, (940.0, 560.0));
    }

    #[test]
    fn it_shrinks_with_its_minimum_on_a_screen_900_px_wide() {
        let at = first_placement((0, 0, 900, 1600), 1.0);
        assert_eq!((at.x, at.y, at.width, at.height), (24, 400, 852, 800));
        assert_eq!(at.min, (852.0, 560.0));
    }

    #[test]
    fn at_150_percent_its_physical_size_follows_and_its_minimum_stays_logical() {
        let at = first_placement((0, 0, 2880, 1560), 1.5);
        assert_eq!((at.x, at.y, at.width, at.height), (540, 180, 1800, 1200));
        assert_eq!(at.min, (940.0, 560.0));
    }

    #[test]
    fn it_stays_on_a_screen_left_of_the_origin() {
        let at = first_placement((-1920, -200, 1920, 1040), 1.0);
        assert_eq!((at.x, at.y, at.width, at.height), (-1560, -80, 1200, 800));
    }

    #[test]
    fn the_window_is_the_mockup_size_on_a_large_screen() {
        assert_eq!(settings_size(1920.0, 1032.0), (1200.0, 800.0));
    }

    #[test]
    fn the_window_shrinks_to_a_small_work_area() {
        assert_eq!(settings_size(1093.0, 590.0), (1045.0, 542.0));
    }

    #[test]
    fn the_minimum_is_940_by_560_on_a_large_screen() {
        assert_eq!(settings_min_size(1920.0, 1032.0), (940.0, 560.0));
    }

    #[test]
    fn the_minimum_never_exceeds_the_opening_size() {
        assert_eq!(settings_size(800.0, 500.0), (752.0, 452.0));
        assert_eq!(settings_min_size(800.0, 500.0), (752.0, 452.0));
    }
}
