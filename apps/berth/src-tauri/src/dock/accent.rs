//! The dress of the dock's plate: user32's accent blur with no tint, chosen by the owner
//! on 2026-12-08 after the bench of #10 (ADR 0007), instead of DWM's acrylic system
//! backdrop. When Windows refuses the accent, the plate falls back to the acrylic, with a
//! line in the log.
//!
//! The bench overrides it with `BERTH_DOCK_ACCENT`, as it forces a theme with
//! `BERTH_THEME_TRIAL`: `blur`, `acrylic:AA` (the accent's acrylic tinted by the theme's
//! card colour at opacity `AA`, two hex digits, `acrylic:00` to `acrylic:40`), or `dwm`
//! for DWM's acrylic. Unset or unreadable, the plate wears the blur.

use berth_shell::{Accent, Corners, WindowHandle};

use crate::{log, surface};

/// The accent the bench asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Trial {
    /// A blur with no tint.
    Blur,
    /// Acrylic tinted by the card colour at this opacity.
    Acrylic(u8),
}

/// The accent the plate wears: the bench's, else the blur. `None` is DWM's acrylic.
pub fn chosen() -> Option<Trial> {
    choose(std::env::var("BERTH_DOCK_ACCENT").ok().as_deref())
}

/// The accent for the bench's `value`: `dwm` asks for DWM's acrylic (`None`); anything
/// unset or unreadable gives the default blur.
fn choose(value: Option<&str>) -> Option<Trial> {
    if value.map(str::trim) == Some("dwm") {
        return None;
    }
    Some(parse(value).unwrap_or(Trial::Blur))
}

fn parse(value: Option<&str>) -> Option<Trial> {
    match value?.trim() {
        "blur" => Some(Trial::Blur),
        other => {
            let alpha = other.strip_prefix("acrylic:")?;
            (alpha.len() == 2)
                .then(|| u8::from_str_radix(alpha, 16).ok())
                .flatten()
                .map(Trial::Acrylic)
        }
    }
}

/// The accent of `trial`, dark or light (`dark`): the tint is the theme's card colour
/// (`--at-card` in tokens.css), whose tint the shell also wears.
pub fn accent(trial: Trial, dark: bool) -> Accent {
    match trial {
        Trial::Blur => Accent::Blur,
        Trial::Acrylic(alpha) => {
            let [r, g, b] = if dark {
                [0x2c, 0x29, 0x24]
            } else {
                [0xff, 0xfe, 0xfb]
            };
            Accent::Acrylic {
                rgba: [r, g, b, alpha],
            }
        }
    }
}

/// Dresses the plate under `theme` (the bench's forced one, else the system's): the
/// chosen accent ([`chosen`]) when Windows takes it, else DWM's acrylic. Takes
/// the other dress off first, so the two are never on together. Returns the dress worn
/// (`"accent"` or `"acrylic"`), `None` when DWM refused the acrylic too. Main thread only.
pub fn dress(plate: WindowHandle, theme: Option<&str>) -> Option<&'static str> {
    if let Some(trial) = chosen() {
        let _ = berth_shell::set_glass(plate, None);
        let worn = Some(accent(trial, theme != Some("light")));
        match berth_shell::set_accent(plate, worn, Corners::Round) {
            Ok(()) => {
                log::line(&format!("dock plate: accent {trial:?} on"));
                return Some("accent");
            }
            Err(e) => {
                log::line(&format!(
                    "dock plate: accent {trial:?} refused ({e}), acrylic instead"
                ));
                let _ = berth_shell::set_accent(plate, None, Corners::Round);
            }
        }
    }
    surface::wear(plate, Some(Corners::Round), theme).then_some("acrylic")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_bench_names_blur_or_an_acrylic_opacity() {
        assert_eq!(parse(Some("blur")), Some(Trial::Blur));
        assert_eq!(parse(Some("acrylic:00")), Some(Trial::Acrylic(0)));
        assert_eq!(parse(Some("acrylic:40")), Some(Trial::Acrylic(0x40)));
        assert_eq!(parse(Some("acrylic:4")), None);
        assert_eq!(parse(Some("acrylic:zz")), None);
        assert_eq!(parse(Some("mica")), None);
        assert_eq!(parse(None), None);
    }

    #[test]
    fn the_blur_is_the_default_and_dwm_asks_for_the_acrylic() {
        assert_eq!(choose(None), Some(Trial::Blur));
        assert_eq!(choose(Some("")), Some(Trial::Blur));
        assert_eq!(choose(Some("mica")), Some(Trial::Blur));
        assert_eq!(choose(Some("acrylic:20")), Some(Trial::Acrylic(0x20)));
        assert_eq!(choose(Some("dwm")), None);
        assert_eq!(choose(Some(" dwm ")), None);
    }

    #[test]
    fn the_acrylic_takes_the_theme_card() {
        assert_eq!(
            accent(Trial::Acrylic(0x20), true),
            Accent::Acrylic {
                rgba: [0x2c, 0x29, 0x24, 0x20]
            }
        );
        assert_eq!(
            accent(Trial::Acrylic(0), false),
            Accent::Acrylic {
                rgba: [0xff, 0xfe, 0xfb, 0]
            }
        );
        assert_eq!(accent(Trial::Blur, true), Accent::Blur);
    }
}
