//! A tile window's surface: Windows' glass on or off as the Surface setting asks
//! (ADR 0004), and the bench's forced theme.
//!
//! `BERTH_THEME_TRIAL=dark|light` forces the theme of the tiles, inside Berth only:
//! a bench tool for captures in both themes without touching Windows' theme. Unset,
//! tiles follow the system theme.

use berth_core::settings::Surface;
use berth_shell::WindowHandle;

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

/// URL parameters of a tile view under `theme`; empty without one.
pub fn tile_query(theme: Option<&str>) -> String {
    theme
        .map(|theme| format!("&theme={theme}"))
        .unwrap_or_default()
}

/// Puts on or takes off the glass of `surface` on a tile window, and the bench's
/// forced theme. Logs what fails. Main thread only.
pub fn wear(window: WindowHandle, surface: Surface, theme: Option<&str>) {
    if let Some(theme) = theme {
        if let Err(e) = berth_shell::set_dark_frame(window, theme == "dark") {
            crate::log::line(&format!("surface theme: {e}"));
        }
    }
    if let Err(e) = berth_shell::set_glass(window, surface.is_glass()) {
        crate::log::line(&format!("surface {surface:?}: {e}"));
    }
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
    fn a_forced_theme_reaches_the_tile_view() {
        assert_eq!(tile_query(Some("light")), "&theme=light");
        assert_eq!(tile_query(None), "");
    }
}
