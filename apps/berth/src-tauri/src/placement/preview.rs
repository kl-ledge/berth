//! The drag's preview: a [`Plate`] on the place the dragged window would take.
//!
//! It lives on the main thread, made at the first drag that reaches a zone, then hidden
//! and shown again. While Ctrl is held it goes just below the zone layer
//! ([`super::zones`]), so the outlines show over its glass. It decides no geometry:
//! [`super::drag`] says where it goes and what it stands below.
//!
//! The plate has no view to paint a card on, so it wears the Surface setting itself
//! ([`plate_dress`]): under Opaque it is painted solid in the theme's card, with no glass
//! ([`Plate::set_fill`]: an accent acrylic stays see-through even at tint 0xff, bench
//! retest 2026-12-16); under the glass surfaces it wears one tinted accent, the tile's own
//! fill over the blur, at the tint the glass intensity gives the tiles
//! (`--translucent-tint`, `--liquid-tint` in berth.css). It is dressed each time it comes
//! back into view, so that a change of surface, theme or intensity shows at the next drag.

use std::cell::RefCell;

use berth_core::layout::Rect;
use berth_core::settings::Surface;
use berth_shell::{Accent, Corners, Plate, WindowHandle};
use tauri::{AppHandle, Manager};

use crate::surface::{self, dress_of, Dress};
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
/// The dark theme's `--at-bench`, the liquid base in the dark theme (`--liquid-base`).
const DARK_BENCH: [u8; 3] = [0x12, 0x10, 0x0c];

/// A tint `base` percent dense pushed toward 100 % as the glass intensity `glass_pct`
/// goes down, as berth.css computes each `--…-tint` from its `--…-tint-base` and
/// `--glass-k`; returned as an opacity 0..=255.
fn tint_alpha(base: u16, glass_pct: u16) -> u8 {
    let base = base.min(100);
    let pct = glass_pct.min(100);
    let tint = f64::from(base) + f64::from(100 - base) * f64::from(100 - pct) / 100.0;
    (tint * 255.0 / 100.0).round().clamp(0.0, 255.0) as u8
}

/// The accent the preview's plate wears for the glass `dress` of a surface, at the glass
/// intensity `glass_pct`, in the dark theme or not (`dark`): for translucent's, the card
/// at the tiles' `--translucent-tint` (70 % dark, 80 % light); for liquid's, the liquid
/// base at the tiles' `--liquid-tint` (the bench colour at 90 % dark, the card at 80 %
/// light). Each tint goes toward 100 % as the intensity goes down.
pub fn plate_accent(dress: Dress, glass_pct: u16, dark: bool) -> Accent {
    let card = CARD[usize::from(dark)];
    let (base, alpha) = match dress {
        Dress::Accent => (card, tint_alpha(if dark { 70 } else { 80 }, glass_pct)),
        Dress::Acrylic if dark => (DARK_BENCH, tint_alpha(90, glass_pct)),
        Dress::Acrylic => (card, tint_alpha(80, glass_pct)),
    };
    Accent::Acrylic {
        rgba: [base[0], base[1], base[2], alpha],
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

/// What the preview's plate wears under `surface` at the glass intensity `glass_pct`, in
/// the dark theme or not (`dark`), after the surface's dress ([`dress_of`]): no glass,
/// the theme's card painted solid; a glass, its tinted accent ([`plate_accent`]).
pub fn plate_dress(surface: Surface, glass_pct: u16, dark: bool) -> PlateDress {
    match dress_of(surface) {
        None => PlateDress::Solid(CARD[usize::from(dark)]),
        Some(dress) => PlateDress::Glass(plate_accent(dress, glass_pct, dark)),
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
    let (surface, glass_pct) = {
        let shared = app.state::<app::Shared>();
        let core = shared.lock();
        (core.settings().surface, core.settings().glass_pct)
    };
    let theme = surface::theme(app.webview_windows().into_values().next());
    let wanted = plate_dress(surface, glass_pct, theme != Some("light"));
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
                log::line(&format!("placement preview: {surface:?} solid {rgb:?}"));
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
                        "placement preview: {surface:?} accent {accent:?} on"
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
    fn opaque_paints_the_card_solid_and_wears_no_glass() {
        assert_eq!(
            plate_dress(Surface::Opaque, 100, true),
            PlateDress::Solid([0x2c, 0x29, 0x24])
        );
        assert_eq!(
            plate_dress(Surface::Opaque, 0, false),
            PlateDress::Solid([0xff, 0xfe, 0xfb])
        );
    }

    #[test]
    fn the_glass_surfaces_wear_their_tinted_accent() {
        for surface in [Surface::Translucent, Surface::Liquid] {
            for dark in [true, false] {
                let dress = dress_of(surface).expect("a glass surface");
                assert_eq!(
                    plate_dress(surface, 60, dark),
                    PlateDress::Glass(plate_accent(dress, 60, dark))
                );
            }
        }
    }

    #[test]
    fn translucent_is_the_card_at_the_tiles_tint() {
        // 70 % dark, 80 % light, as `--translucent-tint-base`.
        assert_eq!(
            rgba(plate_dress(Surface::Translucent, 100, true)),
            [0x2c, 0x29, 0x24, 179]
        );
        assert_eq!(
            rgba(plate_dress(Surface::Translucent, 100, false)),
            [0xff, 0xfe, 0xfb, 204]
        );
    }

    #[test]
    fn liquid_is_the_liquid_base_at_its_tint_and_differs_from_translucent() {
        // The bench colour at 90 % dark, the card at 80 % light, as `--liquid-base`
        // and `--liquid-tint-base`.
        assert_eq!(
            rgba(plate_dress(Surface::Liquid, 100, true)),
            [0x12, 0x10, 0x0c, 230]
        );
        assert_eq!(
            rgba(plate_dress(Surface::Liquid, 100, false)),
            [0xff, 0xfe, 0xfb, 204]
        );
        assert_ne!(
            plate_dress(Surface::Liquid, 100, true),
            plate_dress(Surface::Translucent, 100, true)
        );
    }

    #[test]
    fn a_lower_intensity_only_makes_the_glass_denser() {
        for surface in [Surface::Translucent, Surface::Liquid] {
            for dark in [true, false] {
                let today = rgba(plate_dress(surface, 100, dark))[3];
                let half = rgba(plate_dress(surface, 50, dark))[3];
                let none = rgba(plate_dress(surface, 0, dark))[3];
                assert!(today < half && half < none, "{surface:?} dark={dark}");
                assert_eq!(none, 0xff);
            }
        }
        // 70 % pushed halfway toward 100 %: 85 %.
        assert_eq!(rgba(plate_dress(Surface::Translucent, 50, true))[3], 217);
    }
}
