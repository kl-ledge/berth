//! A tile or bar window's surface: Windows' glass on or off as the Surface setting asks
//! (ADR 0004), and the bench's forced theme. Which windows wear glass, and when, is the
//! caller's decision.
//!
//! `BERTH_THEME_TRIAL=dark|light` forces the theme of the tiles and bars, inside Berth
//! only: a bench tool for captures in both themes without touching Windows' theme.
//! Unset, they follow the system theme.

use berth_shell::{Corners, WindowHandle};
use tauri::{Theme, WebviewWindow};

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

/// The bench's forced theme, else `window`'s, which follows the system's; `None` without
/// either.
pub fn theme(window: Option<WebviewWindow>) -> Option<&'static str> {
    bench_theme().or_else(|| {
        let theme = window?.theme().ok()?;
        Some(if theme == Theme::Dark {
            "dark"
        } else {
            "light"
        })
    })
}

/// URL parameters of a tile or bar view under `theme`; empty without one.
pub fn theme_query(theme: Option<&str>) -> String {
    theme
        .map(|theme| format!("&theme={theme}"))
        .unwrap_or_default()
}

/// Puts on glass with `corners`, or takes it off (`None`), and the bench's forced theme.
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
    fn a_forced_theme_reaches_the_view() {
        assert_eq!(theme_query(Some("light")), "&theme=light");
        assert_eq!(theme_query(None), "");
    }
}
