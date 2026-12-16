//! The drag's preview: a [`Plate`] on the place the dragged window would take.
//!
//! It lives on the main thread, made at the first drag that reaches a zone, then hidden
//! and shown again. While Ctrl is held it goes just below the zone layer
//! ([`super::zones`]), so the outlines show over its glass. It decides no geometry:
//! [`super::drag`] says where it goes and what it stands below.
//!
//! The plate has no view to paint a card on, so it wears the « Transparence » slider
//! itself ([`plate_dress`]): at 0 it is painted solid in the theme's card, with no glass
//! ([`Plate::set_fill`]: an accent acrylic stays see-through even at tint 0xff, bench
//! retest 2026-12-16); above 0 it wears one tinted accent, the tile's own fill over the
//! blur, at the tint the slider gives the tiles (`--translucent-tint` in berth.css). It is
//! dressed each time it comes back into view, so that a change of slider or theme shows at
//! the next drag.

use std::cell::RefCell;

use berth_core::layout::Rect;
use berth_core::settings::Surface;
use berth_shell::{Accent, Corners, Plate, WindowHandle};
use tauri::{AppHandle, Manager};

use crate::surface::{self, dress_of};
use crate::{app, log};

/// The preview's plate, the accent it wears, and whether it is in view.
struct Preview {
    plate: Plate,
    /// What the plate wears; `None` before the first dress or after a refusal.
    worn: Option<PlateDress>,
    shown: bool,
}

thread_local! {
    static PREVIEW: RefCell<Option<Preview>> = const { RefCell::new(None) };
}

/// The theme's `--at-card` (tokens.css): light, then dark.
const CARD: [[u8; 3]; 2] = [[0xff, 0xfe, 0xfb], [0x2c, 0x29, 0x24]];

/// A tint `base` percent dense pushed toward 100 % as the glass intensity `glass_pct`
/// goes down, as berth.css computes each `--…-tint` from its `--…-tint-base` and
/// `--glass-k`; returned as an opacity 0..=255.
fn tint_alpha(base: u16, glass_pct: u16) -> u8 {
    let base = base.min(100);
    let pct = glass_pct.min(100);
    let tint = f64::from(base) + f64::from(100 - base) * f64::from(100 - pct) / 100.0;
    (tint * 255.0 / 100.0).round().clamp(0.0, 255.0) as u8
}

/// The accent the preview's plate wears at the « Transparence » slider `glass_pct`, in
/// the dark theme or not (`dark`): the card at the tiles' `--translucent-tint` (70 % dark,
/// 80 % light at 100), going toward 100 % as the slider goes down.
pub fn plate_accent(glass_pct: u16, dark: bool) -> Accent {
    let card = CARD[usize::from(dark)];
    let alpha = tint_alpha(if dark { 70 } else { 80 }, glass_pct);
    Accent::Acrylic {
        rgba: [card[0], card[1], card[2], alpha],
    }
}

/// What the preview's plate wears.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlateDress {
    /// No glass: the plate painted in this colour ([`Plate::set_fill`]).
    Solid([u8; 3]),
    /// A glass: this accent over a see-through plate.
    Glass(Accent),
}

/// What the preview's plate wears at the « Transparence » slider `glass_pct`, in the dark
/// theme or not (`dark`), after the surface it gives ([`Surface::of_glass_pct`],
/// [`dress_of`]): at 0 no glass, the theme's card painted solid; above, the tinted accent
/// ([`plate_accent`]).
pub fn plate_dress(glass_pct: u16, dark: bool) -> PlateDress {
    match dress_of(Surface::of_glass_pct(glass_pct)) {
        None => PlateDress::Solid(CARD[usize::from(dark)]),
        Some(_) => PlateDress::Glass(plate_accent(glass_pct, dark)),
    }
}

/// Shows the preview on `at`, just under `above`, or hides it (`None`).
pub fn show(app: &AppHandle, at: Option<Rect>, above: WindowHandle) {
    PREVIEW.with_borrow_mut(|preview| match at {
        Some(Rect { x, y, w, h }) => {
            if preview.is_none() {
                *preview = open();
            }
            if let Some(p) = preview {
                if !p.shown {
                    dress(app, p);
                    p.shown = true;
                }
                p.plate.place_below((x, y, w, h), above);
            }
        }
        None => {
            if let Some(p) = preview {
                berth_shell::hide(p.plate.handle());
                p.shown = false;
            }
        }
    });
}

/// Opens the preview's plate, unowned and bare; [`dress`] dresses it before it shows.
fn open() -> Option<Preview> {
    let plate = Plate::open(WindowHandle(0))
        .map_err(|e| log::line(&format!("placement preview: {e}")))
        .ok()?;
    log::line(&format!(
        "placement preview: \"{}\" open (hwnd {:#x})",
        berth_shell::PLATE_TITLE,
        plate.handle().0
    ));
    Some(Preview {
        plate,
        worn: None,
        shown: false,
    })
}

/// Puts on the plate what the settings ask for now ([`plate_dress`]), unless it wears it
/// already. A solid plate wears no glass; a glass one is see-through again before its
/// accent goes on. When Windows refuses the accent, the plate wears DWM's acrylic instead
/// (its fallback tint when that is refused too, Ruling 12), with a line in the log, and
/// the dress is tried again at the next showing.
fn dress(app: &AppHandle, preview: &mut Preview) {
    let glass_pct = app.state::<app::Shared>().lock().settings().glass_pct;
    let theme = surface::theme(app.webview_windows().into_values().next());
    let wanted = plate_dress(glass_pct, theme != Some("light"));
    if preview.worn == Some(wanted) {
        return;
    }
    let plate = &preview.plate;
    let handle = plate.handle();
    // Neither glass stays on: DWM's acrylic, then the accent, come off first.
    let _ = berth_shell::set_glass(handle, None);
    let _ = berth_shell::set_accent(handle, None, Corners::Round);
    preview.worn = match wanted {
        PlateDress::Solid(rgb) => match plate.set_fill(Some(rgb), Corners::Round) {
            Ok(()) => {
                log::line(&format!(
                    "placement preview: glass {glass_pct} solid {rgb:?}"
                ));
                Some(wanted)
            }
            Err(e) => {
                log::line(&format!("placement preview: solid refused ({e})"));
                None
            }
        },
        PlateDress::Glass(accent) => {
            if let Err(e) = plate.set_fill(None, Corners::Round) {
                log::line(&format!("placement preview: see-through refused ({e})"));
            }
            match berth_shell::set_accent(handle, Some(accent), Corners::Round) {
                Ok(()) => {
                    log::line(&format!(
                        "placement preview: glass {glass_pct} accent {accent:?} on"
                    ));
                    Some(wanted)
                }
                Err(e) => {
                    log::line(&format!(
                        "placement preview: accent refused ({e}), DWM's acrylic instead"
                    ));
                    let _ = berth_shell::set_accent(handle, None, Corners::Round);
                    surface::wear(handle, Some(Corners::Round), theme);
                    None
                }
            }
        }
    };
}

/// Closes the preview. Main thread only.
pub fn close() {
    PREVIEW.take();
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The tint of the accent a glass surface's plate wears.
    fn rgba(dress: PlateDress) -> [u8; 4] {
        match dress {
            PlateDress::Glass(Accent::Acrylic { rgba }) => rgba,
            other => panic!("a glass surface wears a tinted accent, not {other:?}"),
        }
    }

    #[test]
    fn glass_0_paints_the_card_solid_and_wears_no_glass() {
        assert_eq!(plate_dress(0, true), PlateDress::Solid([0x2c, 0x29, 0x24]));
        assert_eq!(plate_dress(0, false), PlateDress::Solid([0xff, 0xfe, 0xfb]));
    }

    #[test]
    fn glass_above_0_wears_the_tinted_accent() {
        for pct in [1, 60, 100] {
            for dark in [true, false] {
                assert_eq!(
                    plate_dress(pct, dark),
                    PlateDress::Glass(plate_accent(pct, dark))
                );
            }
        }
    }

    #[test]
    fn translucent_is_the_card_at_the_tiles_tint() {
        // 70 % dark, 80 % light, as `--translucent-tint-base`.
        assert_eq!(rgba(plate_dress(100, true)), [0x2c, 0x29, 0x24, 179]);
        assert_eq!(rgba(plate_dress(100, false)), [0xff, 0xfe, 0xfb, 204]);
    }

    #[test]
    fn a_lower_slider_only_makes_the_glass_denser() {
        for dark in [true, false] {
            let today = rgba(plate_dress(100, dark))[3];
            let half = rgba(plate_dress(50, dark))[3];
            let near = rgba(plate_dress(1, dark))[3];
            assert!(today < half && half < near, "dark={dark}");
            assert!(near >= 0xfd, "dark={dark}");
        }
        // 70 % pushed halfway toward 100 %: 85 %.
        assert_eq!(rgba(plate_dress(50, true))[3], 217);
    }
}
