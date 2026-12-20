//! Where a minimized window goes: the rectangle of its app's icon in the dock.
//!
//! Windows asks the shell for it (`HSHELL_GETMINRECT`) and flies the window there. It is
//! pure geometry on the dock at rest, no magnification, from what the core already knows.

use crate::layout::{MonitorInfo, Rect};
use crate::settings::Motion;

use super::geometry::{
    icon_logical, physical, shell_width, DOCK_FLOAT, SEPARATOR_W, SHELL_EXTRA, SHELL_PAD_BOTTOM,
    SHELL_PAD_X,
};
use super::{AppKey, DockItemView};

/// One dock as a minimizing window sees it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DockTarget {
    /// The bounds of the dock's monitor.
    pub monitor: Rect,
    /// Whether it is the primary monitor's dock.
    pub primary: bool,
    /// Whether the dock is shown (`DockPlacement::visible`).
    pub shown: bool,
    /// Each app icon's rectangle on the screen at rest, in physical pixels.
    pub icons: Vec<(AppKey, Rect)>,
    /// The target while the dock is hidden: an icon-sized square standing on the
    /// monitor's bottom edge, centred on the shell's centre.
    pub hidden: Rect,
}

/// For each app of `items`, in order, the logical distance from the shell's left edge to
/// the icon's left edge, padding included. Widths and gaps are those of [`shell_width`].
pub fn icon_offsets(items: &[DockItemView], dock_pct: u16, gap: u16) -> Vec<(AppKey, f64)> {
    let icon = icon_logical(dock_pct);
    let mut x = SHELL_PAD_X;
    let mut out = Vec::new();
    for item in items {
        match item {
            DockItemView::App { key, .. } => {
                out.push((key.clone(), x));
                x += icon;
            }
            DockItemView::Separator { .. } => x += SEPARATOR_W,
        }
        x += f64::from(gap);
    }
    out
}

/// The dock of `monitor` as a target. The shell is `plate` when the view reported one,
/// else the shell at rest: centred, [`DOCK_FLOAT`] above the monitor's bottom edge.
pub fn dock_target(
    monitor: &MonitorInfo,
    plate: Option<Rect>,
    shown: bool,
    items: &[DockItemView],
    dock_pct: u16,
    gap: u16,
) -> DockTarget {
    let b = monitor.bounds;
    let shell = plate.unwrap_or_else(|| {
        let w = physical(shell_width(items, dock_pct, gap), monitor);
        let h = physical(icon_logical(dock_pct) + SHELL_EXTRA, monitor);
        Rect {
            x: b.x + (b.w - w) / 2,
            y: b.y + b.h - physical(DOCK_FLOAT, monitor) - h,
            w,
            h,
        }
    });
    let side = physical(icon_logical(dock_pct), monitor);
    let top = shell.y + shell.h - physical(SHELL_PAD_BOTTOM, monitor) - side;
    let icons = icon_offsets(items, dock_pct, gap)
        .into_iter()
        .map(|(key, offset)| {
            let x = shell.x + physical(offset, monitor);
            (
                key,
                Rect {
                    x,
                    y: top,
                    w: side,
                    h: side,
                },
            )
        })
        .collect();
    let hidden = Rect {
        x: shell.x + (shell.w - side) / 2,
        y: b.y + b.h - side,
        w: side,
        h: side,
    };
    DockTarget {
        monitor: b,
        primary: monitor.primary,
        shown,
        icons,
        hidden,
    }
}

/// Where a minimizing window of `key` goes: `None` under [`Motion::None`]; else, in the
/// dock of the window's own screen (the primary's when that screen has none), the app's
/// icon, or the hidden dock's target while it is not shown. `None` when the dock has no
/// icon for `key`.
pub fn min_rect(
    targets: &[DockTarget],
    key: &AppKey,
    window_monitor: Rect,
    motion: Motion,
) -> Option<Rect> {
    if motion == Motion::None {
        return None;
    }
    let target = targets
        .iter()
        .find(|t| t.monitor == window_monitor)
        .or_else(|| targets.iter().find(|t| t.primary))?;
    let icon = target.icons.iter().find(|(k, _)| k == key)?.1;
    Some(if target.shown { icon } else { target.hidden })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::placement::fixtures::{portrait, primary};

    const PLATE: Rect = Rect {
        x: 1812,
        y: 2075,
        w: 216,
        h: 73,
    };

    fn k(s: &str) -> AppKey {
        AppKey(s.into())
    }

    fn app(key: &str) -> DockItemView {
        DockItemView::App {
            key: k(key),
            name: key.into(),
            icon_id: None,
            pinned: true,
            running: false,
            active: false,
            separator_after: false,
            files: false,
            attention: false,
            prompt: false,
        }
    }

    fn items() -> Vec<DockItemView> {
        vec![
            app("a"),
            app("b"),
            DockItemView::Separator {
                removable: true,
                after: None,
            },
            app("c"),
        ]
    }

    fn target(m: &MonitorInfo, plate: Option<Rect>, shown: bool) -> DockTarget {
        dock_target(m, plate, shown, &items(), 100, 12)
    }

    fn rect(x: i32, y: i32, w: i32, h: i32) -> Rect {
        Rect { x, y, w, h }
    }

    #[test]
    fn icon_offsets_follow_the_shell_width() {
        let offsets = icon_offsets(&items(), 100, 12);
        assert_eq!(offsets, [(k("a"), 16.0), (k("b"), 60.0), (k("c"), 125.0)]);
        assert_eq!(125.0 + 32.0 + SHELL_PAD_X, shell_width(&items(), 100, 12));
    }

    #[test]
    fn an_icon_sits_in_the_reported_plate() {
        let t = target(&primary(), Some(PLATE), true);
        assert_eq!(t.icons[2], (k("c"), rect(1968, 2092, 40, 40)));
        assert_eq!(t.icons[0].1.x, 1832);
    }

    #[test]
    fn without_a_plate_the_shell_rests_centred_above_the_bottom() {
        let t = target(&primary(), None, true);
        assert_eq!(t.icons[0], (k("a"), rect(1832, 2091, 40, 40)));
    }

    #[test]
    fn a_hidden_dock_gives_the_bottom_edge_at_its_centre() {
        let m = primary();
        let t = target(&m, Some(PLATE), false);
        assert_eq!(
            min_rect(&[t], &k("c"), m.bounds, Motion::System),
            Some(rect(1900, 2120, 40, 40))
        );
    }

    #[test]
    fn an_app_without_an_icon_gets_nothing() {
        let m = primary();
        for shown in [true, false] {
            let t = target(&m, Some(PLATE), shown);
            assert_eq!(min_rect(&[t], &k("z"), m.bounds, Motion::System), None);
        }
    }

    #[test]
    fn no_motion_gives_nothing_and_reduced_still_gives_the_icon() {
        let m = primary();
        let t = [target(&m, Some(PLATE), true)];
        let icon = Some(rect(1968, 2092, 40, 40));
        assert_eq!(min_rect(&t, &k("c"), m.bounds, Motion::None), None);
        assert_eq!(min_rect(&t, &k("c"), m.bounds, Motion::Reduced), icon);
        assert_eq!(min_rect(&t, &k("c"), m.bounds, Motion::System), icon);
    }

    #[test]
    fn a_window_takes_the_dock_of_its_own_screen() {
        let (p, q) = (primary(), portrait());
        let targets = [target(&p, Some(PLATE), true), target(&q, None, true)];
        let got = min_rect(&targets, &k("c"), q.bounds, Motion::System);
        assert_eq!(got, Some(targets[1].icons[2].1));
        assert_ne!(got, Some(targets[0].icons[2].1));
    }

    #[test]
    fn a_screen_without_a_dock_uses_the_primary_dock() {
        let (p, q) = (primary(), portrait());
        let targets = [target(&p, Some(PLATE), true)];
        assert_eq!(
            min_rect(&targets, &k("c"), q.bounds, Motion::System),
            Some(targets[0].icons[2].1)
        );
    }
}
