//! What crosses the wire between the preview panel and the views, and the pure decisions
//! on it: which hover counts, which answer is for the current opening, whether a panel
//! stays open, where a picture goes. It touches no window.

use berth_core::dock::{AppKey, PreviewLayout};
use berth_core::layout::Rect;
use serde::{Deserialize, Serialize};

use crate::dock::cursor_on_shell;

/// The app under the pointer, as a dock's view reports it.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Hover {
    /// The app.
    pub key: AppKey,
    /// The icon's centre, in logical pixels from the view's left.
    pub center: f64,
}

/// Width and height of a window as DWM measures it, in physical pixels. The view keeps
/// their ratio, as DWM stretches a picture to the rectangle it is given (ADR 0016).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SourceSize {
    /// Width.
    pub width: i32,
    /// Height.
    pub height: i32,
}

/// One window of the panel.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PreviewWindow {
    /// Id to pass to `preview_activate`, `preview_close_window` and `preview_peek`, valid
    /// until the next content.
    pub id: u32,
    /// The window's title.
    pub title: String,
    /// Whether it is the window in front.
    pub current: bool,
    /// The window's size; `None` when DWM gives no picture of it.
    pub source: Option<SourceSize>,
}

/// What the panel's view draws.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PreviewContent {
    /// The opening this content is for; the view sends it back once it has drawn it.
    pub opening: u32,
    /// The hover this content is for: the same while the panel stays on one app, so that
    /// a refreshed content (windows opened, closed or retitled) does not enter again.
    pub session: u32,
    /// The application's name.
    pub name: String,
    /// The application's icon, for `dock_icon`.
    pub icon_id: Option<String>,
    /// The tallest the card may be, in logical pixels.
    pub max_height: f64,
    /// Cards or a list.
    pub layout: PreviewLayout,
    /// The windows, in the order Berth first saw them.
    pub windows: Vec<PreviewWindow>,
}

/// The size of the panel's card as the view measured it, in logical pixels.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PanelSize {
    /// Width.
    pub width: f64,
    /// Height.
    pub height: f64,
}

impl PanelSize {
    /// Whether both sides are finite and above 0.
    pub fn is_valid(&self) -> bool {
        [self.width, self.height]
            .iter()
            .all(|v| v.is_finite() && *v > 0.0)
    }
}

/// Where the view wants a window's picture, in logical pixels from the view's top-left.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Shot {
    /// The window's id.
    pub id: u32,
    /// Left edge.
    pub x: f64,
    /// Top edge.
    pub y: f64,
    /// Width.
    pub width: f64,
    /// Height.
    pub height: f64,
}

/// The hover that counts: only with the `cursor` (physical screen pixels) on the dock's
/// reported `shell`. A hover message still on its way when the pointer left would
/// otherwise open a panel nobody points at, and the cursor watch, which checks only a
/// moved cursor, would not take it back.
pub fn accepted(hover: Option<Hover>, cursor: (i32, i32), shell: Option<Rect>) -> Option<Hover> {
    hover.filter(|_| cursor_on_shell(cursor, shell))
}

/// Whether an answer made for `opening` is for the `current` one.
pub fn answers(current: u32, opening: u32) -> bool {
    current == opening
}

/// Whether a panel that would show `windows` windows opens, or stays open.
pub fn keeps_open(windows: usize) -> bool {
    windows >= 1
}

/// The rectangle of `shot` (x, y, width, height) in physical pixels from the window's
/// client origin, at the monitor's `scale`; `None` when it has no area or is not a number.
/// Each edge is rounded on its own, so that the picture fills the frame the view drew.
pub fn shot_to_physical(shot: Shot, scale: f64) -> Option<(i32, i32, i32, i32)> {
    let edge = |logical: f64| (logical * scale).round() as i32;
    let (x, y) = (edge(shot.x), edge(shot.y));
    let width = edge(shot.x + shot.width) - x;
    let height = edge(shot.y + shot.height) - y;
    let finite = [shot.x, shot.y, shot.width, shot.height]
        .iter()
        .all(|v| v.is_finite());
    (finite && width > 0 && height > 0).then_some((x, y, width, height))
}

/// Whether `cursor` counts as on the panel, and what is still held after it: on the `card`,
/// or on `held`, the card it replaced for the same app. Closing a window shrinks the card
/// around the icon and leaves the pointer outside; the old card counts until the pointer
/// enters the new one or leaves the old, so that several windows can be closed in a row.
pub fn on_panel(cursor: (i32, i32), card: Rect, held: Option<Rect>) -> (bool, Option<Rect>) {
    if cursor_on_shell(cursor, Some(card)) {
        return (true, None);
    }
    let held = held.filter(|held| cursor_on_shell(cursor, Some(*held)));
    (held.is_some(), held)
}

/// `card` from the top of the `held` one when that is higher: what keeps the dock revealed
/// before a maximized window.
pub fn reach(card: Rect, held: Option<Rect>) -> Rect {
    let top = held.map_or(card.y, |held| held.y.min(card.y));
    Rect {
        y: top,
        h: card.y + card.h - top,
        ..card
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Three cards above an icon, then the two left once an outer one is closed.
    const OLD: Rect = Rect {
        x: 100,
        y: 800,
        w: 680,
        h: 184,
    };
    const NEW: Rect = Rect {
        x: 212,
        y: 800,
        w: 456,
        h: 184,
    };

    #[test]
    fn the_new_card_takes_over_from_the_old_one() {
        assert_eq!(on_panel((300, 900), NEW, Some(OLD)), (true, None));
        assert_eq!(on_panel((300, 900), NEW, None), (true, None));
    }

    #[test]
    fn the_old_card_still_counts_while_the_pointer_stays_on_it() {
        assert_eq!(on_panel((750, 900), NEW, Some(OLD)), (true, Some(OLD)));
        assert_eq!(on_panel((750, 900), NEW, None), (false, None));
    }

    #[test]
    fn the_old_card_is_forgotten_once_left() {
        let (on, held) = on_panel((900, 900), NEW, Some(OLD));
        assert_eq!((on, held), (false, None));
        // Back where it was: no longer on the panel.
        assert_eq!(on_panel((750, 900), NEW, held), (false, None));
    }

    #[test]
    fn the_old_card_is_forgotten_once_the_new_one_is_entered() {
        let (_, held) = on_panel((300, 900), NEW, Some(OLD));
        assert_eq!(on_panel((750, 900), NEW, held), (false, None));
    }

    #[test]
    fn the_reveal_reaches_the_higher_of_both_cards() {
        // A list loses a row from its top; its bottom stays above the dock.
        let list = |y, h| Rect {
            x: 100,
            y,
            w: 300,
            h,
        };
        assert_eq!(reach(list(840, 144), Some(list(800, 184))), list(800, 184));
        assert_eq!(reach(list(800, 184), Some(list(840, 144))), list(800, 184));
        assert_eq!(reach(list(840, 144), None), list(840, 144));
    }

    fn hover() -> Option<Hover> {
        Some(Hover {
            key: AppKey("a".into()),
            center: 120.0,
        })
    }

    #[test]
    fn hover_counts_only_on_the_shell() {
        let shell = Some(Rect {
            x: 1812,
            y: 2075,
            w: 216,
            h: 73,
        });
        assert_eq!(accepted(hover(), (1900, 2100), shell), hover());
        assert_eq!(accepted(hover(), (1900, 2000), shell), None);
        assert_eq!(accepted(None, (1900, 2100), shell), None);
        // A dock whose view never reported its shell accepts none.
        assert_eq!(accepted(hover(), (1900, 2100), None), None);
    }

    #[test]
    fn an_older_answer_is_ignored() {
        assert!(!answers(5, 4));
        assert!(answers(5, 5));
    }

    #[test]
    fn only_no_window_closes() {
        assert!(!keeps_open(0));
        assert!(keeps_open(1));
        assert!(keeps_open(2));
    }

    fn shot(width: f64) -> Shot {
        Shot {
            id: 1,
            x: 14.0,
            y: 37.0,
            width,
            height: 128.0,
        }
    }

    #[test]
    fn a_shot_maps_to_physical_pixels() {
        assert_eq!(
            shot_to_physical(shot(204.0), 1.25),
            Some((18, 46, 255, 160))
        );
    }

    #[test]
    fn a_shot_without_an_area_draws_nothing() {
        assert_eq!(shot_to_physical(shot(0.0), 1.25), None);
        assert_eq!(shot_to_physical(shot(-5.0), 1.25), None);
        assert_eq!(shot_to_physical(shot(f64::NAN), 1.25), None);
    }

    #[test]
    fn a_panel_size_has_two_finite_sides() {
        let size = |width, height| PanelSize { width, height };
        assert!(size(456.0, 184.0).is_valid());
        assert!(!size(0.0, 184.0).is_valid());
        assert!(!size(456.0, f64::INFINITY).is_valid());
    }

    #[test]
    fn the_content_goes_to_typescript_in_camel_case() {
        let content = PreviewContent {
            opening: 3,
            session: 2,
            name: "Chrome".into(),
            icon_id: None,
            max_height: 1600.0,
            layout: PreviewLayout::Cards { width: 220 },
            windows: vec![PreviewWindow {
                id: 7,
                title: "Page".into(),
                current: true,
                source: Some(SourceSize {
                    width: 1280,
                    height: 720,
                }),
            }],
        };
        assert_eq!(
            serde_json::to_string(&content).unwrap(),
            concat!(
                r#"{"opening":3,"session":2,"name":"Chrome","iconId":null,"maxHeight":1600.0,"#,
                r#""layout":{"kind":"cards","width":220},"windows":[{"id":7,"title":"Page","#,
                r#""current":true,"source":{"width":1280,"height":720}}]}"#
            )
        );
        let hover: Hover = serde_json::from_str(r#"{"key":"a","center":120}"#).unwrap();
        assert_eq!(Some(hover), self::hover());
    }
}
