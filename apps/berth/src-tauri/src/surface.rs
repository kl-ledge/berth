//! A tile or bar window's surface: Windows' glass on or off as the « Transparence »
//! slider asks (glass above 0, [`Settings::surface`](berth_core::settings::Settings::surface),
//! ADR 0004), and the bench's forced theme. Which windows wear glass, and when, is the
//! caller's decision.
//!
//! `BERTH_THEME_TRIAL=dark|light` forces the theme of the tiles and bars, inside Berth
//! only: a bench tool for captures in both themes without touching Windows' theme.
//! Unset, they follow the system theme.

use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::Mutex;

use berth_core::appearance::accent::AccentView;
use berth_core::settings::{Surface, ThemeChoice};
use berth_shell::{Accent, Corners, WindowHandle};
use tauri::{AppHandle, Manager, Theme, WebviewWindow};

mod frame_accent;

pub use frame_accent::accent_rgb;

/// The Theme setting now, as [`encode`] writes it; Berth's native frames follow it.
static SETTING: AtomicU8 = AtomicU8::new(0);

/// The accent now in force as the `accentset` URL value ([`accent_param`]); empty until the
/// first snapshot is known.
static ACCENT: Mutex<String> = Mutex::new(String::new());

/// The URL value that carries an accent to a window's first paint: the light pair's accent,
/// ink and hover, then the dark pair's, as six `rrggbb` values (no `#`) joined by commas.
pub fn accent_param(view: &AccentView) -> String {
    [&view.light, &view.dark]
        .into_iter()
        .flat_map(|p| [&p.accent, &p.ink, &p.hover])
        .map(|hex| hex.trim_start_matches('#'))
        .collect::<Vec<_>>()
        .join(",")
}

/// Records the accent windows created from now on wear from their first paint.
pub fn follow_accent(view: &AccentView) {
    if let Ok(mut now) = ACCENT.lock() {
        *now = accent_param(view);
    }
}

fn encode(choice: ThemeChoice) -> u8 {
    match choice {
        ThemeChoice::Auto => 0,
        ThemeChoice::Light => 1,
        ThemeChoice::Dark => 2,
    }
}

/// The theme a choice forces on Berth's windows; `None` for Auto, which follows Windows.
pub fn forced_of(choice: ThemeChoice) -> Option<&'static str> {
    match choice {
        ThemeChoice::Auto => None,
        ThemeChoice::Light => Some("light"),
        ThemeChoice::Dark => Some("dark"),
    }
}

/// Records the Theme setting and returns whether it changed. The windows still wear the
/// old frame until [`reframe`] runs.
pub fn follow_setting(choice: ThemeChoice) -> bool {
    SETTING.swap(encode(choice), Ordering::Relaxed) != encode(choice)
}

fn setting_theme() -> Option<&'static str> {
    forced_of(match SETTING.load(Ordering::Relaxed) {
        1 => ThemeChoice::Light,
        2 => ThemeChoice::Dark,
        _ => ThemeChoice::Auto,
    })
}

/// The theme forced on the native frames and glass of Berth's windows: the bench's, else
/// the Theme setting's; `None` while Windows' theme is followed.
pub fn forced_theme() -> Option<&'static str> {
    bench_theme().or_else(setting_theme)
}

/// Puts the theme now in force on every window's DWM frame, after the Theme setting
/// changed: a window dressed earlier keeps the frame it was given otherwise. Main thread only.
pub fn reframe(app: &AppHandle) {
    for window in app.webview_windows().into_values() {
        let Some(theme) = theme(Some(window.clone())) else {
            continue;
        };
        let Ok(handle) = crate::windows::native_handle(&window) else {
            continue;
        };
        if let Err(e) = berth_shell::set_dark_frame(handle, theme == "dark") {
            crate::log::line(&format!("surface theme: {e}"));
        }
    }
}

/// The theme the bench forces, if any.
pub fn bench_theme() -> Option<&'static str> {
    parse_theme(std::env::var("BERTH_THEME_TRIAL").ok().as_deref())
}

fn parse_theme(value: Option<&str>) -> Option<&'static str> {
    match value? {
        "dark" => Some("dark"),
        "light" => Some("light"),
        _ => None,
    }
}

/// The forced theme ([`forced_theme`]: the bench's, else the setting's), else `window`'s,
/// which follows the system's; `None` without either.
pub fn theme(window: Option<WebviewWindow>) -> Option<&'static str> {
    forced_theme().or_else(|| {
        let theme = window?.theme().ok()?;
        Some(if theme == Theme::Dark {
            "dark"
        } else {
            "light"
        })
    })
}

/// URL parameters of a window's view: the bench's forced `theme` (which the view keeps
/// whatever the setting says), then the Theme setting's forced theme as `themeset`, so
/// that the first paint is already in it; empty for neither.
pub fn theme_query(theme: Option<&str>) -> String {
    let bench = theme
        .map(|theme| format!("&theme={theme}"))
        .unwrap_or_default();
    let set = setting_theme()
        .map(|theme| format!("&themeset={theme}"))
        .unwrap_or_default();
    let accent = ACCENT
        .lock()
        .ok()
        .filter(|value| !value.is_empty())
        .map(|value| format!("&accentset={value}"))
        .unwrap_or_default();
    format!("{bench}{set}{accent}")
}

/// Whether a change of the forced theme must dress again a window wearing `surface`:
/// the glass is drawn dark or light from the theme it was dressed in, which an opaque
/// window has none of.
pub fn theme_change_redresses(surface: Surface) -> bool {
    dress_of(surface).is_some()
}

/// Dresses again, in the theme now in force, every tile, bar, search and popup window
/// wearing glass, after the Theme setting changed. Main thread only.
pub fn redress_glass(app: &AppHandle) {
    crate::windows::redress(app);
    crate::bar::redress();
    crate::search::window::redress(app);
    crate::popup::redress(app);
}

/// Puts on glass with `corners`, or takes it off (`None`), and the forced theme.
/// Logs what fails and returns whether DWM accepted the glass. Main thread only.
pub fn wear(window: WindowHandle, glass: Option<Corners>, theme: Option<&str>) -> bool {
    if let Some(theme) = theme {
        if let Err(e) = berth_shell::set_dark_frame(window, theme == "dark") {
            crate::log::line(&format!("surface theme: {e}"));
        }
    }
    match berth_shell::set_glass(window, glass) {
        Ok(()) => true,
        Err(e) => {
            crate::log::line(&format!("surface {glass:?}: {e}"));
            false
        }
    }
}

/// What a glass window wears behind its content.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Dress {
    /// user32's accent blur with no tint, as the dock's plate wears it (ADR 0007): a
    /// live blur, whether or not the window is active.
    Accent,
    /// DWM's acrylic system backdrop, kept active (ADR 0004): only the fallback once
    /// Windows refused the accent.
    Acrylic,
}

/// The dress of a tile or bar window under `surface`: the accent under glass (the
/// « Transparence » slider above 0), none under opaque (the slider at 0). The acrylic is
/// only the fallback once Windows refused the accent ([`popup_dress`], [`dress`]).
///
/// DWM draws the acrylic only while it takes the window for active, and the flat
/// fallback colour otherwise. The top bar's acrylic stayed on that fallback whatever
/// `WM_NCACTIVATE` said, and DWM drew the real blur for a frame each time what lay
/// behind changed: over an animated wallpaper the strip blinked without end. The accent
/// does not depend on activation: on the bench it held still (2026-12-08, 0 flat frames
/// out of 300 against 107 to 121 out of 150 with the acrylic). The owner chose it for
/// the glass bar and tiles, like the dock.
pub fn dress_of(surface: Surface) -> Option<Dress> {
    surface.is_glass().then_some(Dress::Accent)
}

/// The dress of a popup window (the context menu, the dock's preview) under `surface`:
/// [`dress_of`], except that the acrylic stands in for the accent once Windows refused it
/// (`accent_refused`), as a bar's does (`bar::panel::dress_wanted`).
pub fn popup_dress(surface: Surface, accent_refused: bool) -> Option<Dress> {
    match dress_of(surface) {
        Some(Dress::Accent) if accent_refused => Some(Dress::Acrylic),
        dress => dress,
    }
}

/// Puts `dress` on `window` with `corners`, or takes both off (`None`), and the bench's
/// forced theme. The other dress goes first, so the two are never on together. When
/// Windows refuses the accent, or the acrylic does not come off for it, the window wears
/// the acrylic instead, with a line in the log; the caller decides whether to try again. Returns what the window wears now, or `None` when Windows refused what was
/// asked (`Some(None)`: bare, as asked). Main thread only.
pub fn dress(
    window: WindowHandle,
    dress: Option<Dress>,
    corners: Corners,
    theme: Option<&str>,
) -> Option<Option<Dress>> {
    if dress == Some(Dress::Accent) {
        // The acrylic must come off first, or the two would be on together.
        if !wear(window, None, theme) {
            crate::log::line("surface accent not tried: the acrylic did not come off");
        } else {
            match berth_shell::set_accent(window, Some(Accent::Blur), corners) {
                Ok(()) => return Some(Some(Dress::Accent)),
                Err(e) => {
                    crate::log::line(&format!("surface accent refused ({e}), acrylic instead"))
                }
            }
        }
    }
    let _ = berth_shell::set_accent(window, None, corners);
    let glass = dress.is_some().then_some(corners);
    wear(window, glass, theme).then_some(dress.map(|_| Dress::Acrylic))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_dark_and_light_force_a_theme() {
        assert_eq!(parse_theme(Some("dark")), Some("dark"));
        assert_eq!(parse_theme(Some("light")), Some("light"));
        assert_eq!(parse_theme(Some("blue")), None);
        assert_eq!(parse_theme(None), None);
    }

    #[test]
    fn a_forced_setting_names_its_theme_and_auto_names_none() {
        assert_eq!(forced_of(ThemeChoice::Light), Some("light"));
        assert_eq!(forced_of(ThemeChoice::Dark), Some("dark"));
        assert_eq!(forced_of(ThemeChoice::Auto), None);
    }

    #[test]
    fn a_theme_change_dresses_glass_again_and_opaque_not() {
        assert!(theme_change_redresses(Surface::Translucent));
        assert!(!theme_change_redresses(Surface::Opaque));
    }

    #[test]
    fn the_dress_follows_the_transparency_slider() {
        use berth_core::settings::Settings;
        let at = |glass_pct| {
            dress_of(
                Settings {
                    glass_pct,
                    ..Settings::default()
                }
                .surface(),
            )
        };
        assert_eq!(at(0), None);
        assert_eq!(at(1), Some(Dress::Accent));
        assert_eq!(at(100), Some(Dress::Accent));
    }

    #[test]
    fn the_acrylic_is_only_the_refusal_fallback() {
        for surface in [Surface::Opaque, Surface::Translucent] {
            assert_ne!(dress_of(surface), Some(Dress::Acrylic), "{surface:?}");
            assert_ne!(
                popup_dress(surface, false),
                Some(Dress::Acrylic),
                "{surface:?}"
            );
        }
        assert_eq!(
            popup_dress(Surface::Translucent, true),
            Some(Dress::Acrylic)
        );
    }

    #[test]
    fn popup_dress_follows_the_surface() {
        assert_eq!(popup_dress(Surface::Opaque, false), None);
        assert_eq!(
            popup_dress(Surface::Translucent, false),
            Some(Dress::Accent)
        );
        assert_eq!(
            popup_dress(Surface::Translucent, true),
            Some(Dress::Acrylic)
        );
        assert_eq!(popup_dress(Surface::Opaque, true), None);
    }

    #[test]
    fn a_forced_theme_reaches_the_view() {
        assert_eq!(theme_query(Some("light")), "&theme=light");
        assert_eq!(theme_query(None), "");
    }

    #[test]
    fn the_accent_reaches_the_url_as_six_hex_values() {
        use berth_core::appearance::accent::{resolve, AccentChoice, Rgb};
        let view = resolve(AccentChoice::Coral, Rgb(0xd6, 0x54, 0x3d), None);
        let param = accent_param(&view);
        let values: Vec<&str> = param.split(',').collect();
        assert_eq!(values.len(), 6);
        assert_eq!(values[0], "d6543d");
        assert!(values.iter().all(|v| v.len() == 6 && !v.contains('#')));
    }
}
