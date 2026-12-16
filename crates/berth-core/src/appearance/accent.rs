//! Accent colour resolution: palette, Windows colour, free colour, WCAG
//! contrast, ink choice and OKLCH fitting. No Windows, Tauri or colour crate.

use serde::{Deserialize, Serialize};

/// An sRGB colour, 8 bits per channel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rgb(pub u8, pub u8, pub u8);

impl Rgb {
    /// Lowercase `#rrggbb`.
    pub fn hex(&self) -> String {
        format!("#{:02x}{:02x}{:02x}", self.0, self.1, self.2)
    }
}

/// The accent the user picked.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AccentChoice {
    /// Berth's own coral (default).
    #[default]
    Coral,
    /// Amber.
    Amber,
    /// Sage.
    Sage,
    /// Lagoon.
    Lagoon,
    /// Blue.
    Blue,
    /// Lavender.
    Lavender,
    /// Rose.
    Rose,
    /// Graphite.
    Graphite,
    /// The Windows accent colour.
    Windows,
    /// A free colour.
    Custom,
}

/// The theme an accent is fitted against.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Theme {
    /// Light theme.
    Light,
    /// Dark theme.
    Dark,
}

/// One theme's accent, as `#rrggbb` strings.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AccentPair {
    /// The accent itself.
    pub accent: String,
    /// Ink to draw on the accent.
    pub ink: String,
    /// Hover variant of the accent.
    pub hover: String,
    /// True when `fit` changed the colour to keep it legible.
    pub adjusted: bool,
}

/// Both themes' accents.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AccentView {
    /// Accent for the light theme.
    pub light: AccentPair,
    /// Accent for the dark theme.
    pub dark: AccentPair,
}

/// Berth's dark ink, used on light accents.
const DARK_INK: Rgb = Rgb(0x1b, 0x17, 0x12);
const WHITE: Rgb = Rgb(255, 255, 255);

/// Light theme `--at-card` and `--at-pane`.
const LIGHT_SURFACES: [Rgb; 2] = [Rgb(0xff, 0xfe, 0xfb), Rgb(0xfb, 0xf7, 0xf1)];
/// Dark theme `--at-card` and `--at-pane`.
const DARK_SURFACES: [Rgb; 2] = [Rgb(0x2c, 0x29, 0x24), Rgb(0x22, 0x1f, 0x1b)];

/// Minimum contrast of an accent against the theme surfaces.
const ACCENT_MIN: f64 = 3.0;
/// Safety bound on `fit`: lightness 0..1 in steps of 0.01.
const FIT_MAX_STEPS: usize = 101;

/// Parse `#rrggbb` (case-insensitive); the `#` is required.
pub fn parse_hex(s: &str) -> Option<Rgb> {
    let digits = s.strip_prefix('#')?;
    if digits.len() != 6 || !digits.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let n = u32::from_str_radix(digits, 16).ok()?;
    Some(Rgb((n >> 16) as u8, (n >> 8) as u8, n as u8))
}

fn to_linear(c: u8) -> f64 {
    let c = f64::from(c) / 255.0;
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

fn from_linear(c: f64) -> u8 {
    let c = c.clamp(0.0, 1.0);
    let v = if c <= 0.003_130_8 {
        c * 12.92
    } else {
        1.055 * c.powf(1.0 / 2.4) - 0.055
    };
    (v * 255.0).round().clamp(0.0, 255.0) as u8
}

/// WCAG 2.x relative luminance.
fn luminance(c: Rgb) -> f64 {
    0.2126 * to_linear(c.0) + 0.7152 * to_linear(c.1) + 0.0722 * to_linear(c.2)
}

/// WCAG 2.x contrast ratio between two colours (1.0 to 21.0).
pub fn contrast(a: Rgb, b: Rgb) -> f64 {
    let (la, lb) = (luminance(a), luminance(b));
    let (hi, lo) = if la >= lb { (la, lb) } else { (lb, la) };
    (hi + 0.05) / (lo + 0.05)
}

/// Whichever of white and Berth's dark ink contrasts more with `accent`.
pub fn ink_on(accent: Rgb) -> Rgb {
    if contrast(accent, WHITE) >= contrast(accent, DARK_INK) {
        WHITE
    } else {
        DARK_INK
    }
}

/// OKLab to-and-from sRGB (Bjorn Ottosson's published matrices).
fn to_oklab(c: Rgb) -> [f64; 3] {
    let (r, g, b) = (to_linear(c.0), to_linear(c.1), to_linear(c.2));
    let l = (0.412_221_470_8 * r + 0.536_332_536_3 * g + 0.051_445_992_9 * b).cbrt();
    let m = (0.211_903_498_2 * r + 0.680_699_545_1 * g + 0.107_396_956_6 * b).cbrt();
    let s = (0.088_302_461_9 * r + 0.281_718_837_6 * g + 0.629_978_700_5 * b).cbrt();
    [
        0.210_454_255_3 * l + 0.793_617_785_0 * m - 0.004_072_046_8 * s,
        1.977_998_495_1 * l - 2.428_592_205_0 * m + 0.450_593_709_9 * s,
        0.025_904_037_1 * l + 0.782_771_766_2 * m - 0.808_675_766_0 * s,
    ]
}

fn from_oklab([lab_l, a, b]: [f64; 3]) -> Rgb {
    let l = (lab_l + 0.396_337_777_4 * a + 0.215_803_757_3 * b).powi(3);
    let m = (lab_l - 0.105_561_345_8 * a - 0.063_854_172_8 * b).powi(3);
    let s = (lab_l - 0.089_484_177_5 * a - 1.291_485_548_0 * b).powi(3);
    Rgb(
        from_linear(4.076_741_662_1 * l - 3.307_711_591_3 * m + 0.230_969_929_2 * s),
        from_linear(-1.268_438_004_6 * l + 2.609_757_401_1 * m - 0.341_319_396_5 * s),
        from_linear(-0.004_196_086_3 * l - 0.703_418_614_7 * m + 1.707_614_701_0 * s),
    )
}

/// `c` with its OKLCH lightness moved by `delta` (clamped to 0..1); chroma
/// and hue are kept, channels that leave the sRGB gamut are clamped.
fn shift_lightness(c: Rgb, delta: f64) -> Rgb {
    let [l, a, b] = to_oklab(c);
    from_oklab([(l + delta).clamp(0.0, 1.0), a, b])
}

fn surfaces(theme: Theme) -> [Rgb; 2] {
    match theme {
        Theme::Light => LIGHT_SURFACES,
        Theme::Dark => DARK_SURFACES,
    }
}

fn legible(c: Rgb, theme: Theme) -> bool {
    surfaces(theme)
        .iter()
        .all(|s| contrast(c, *s) >= ACCENT_MIN)
}

/// Keep `accent` at 3:1 against the theme's card and pane by stepping its
/// OKLCH lightness (darker in light, lighter in dark); chroma and hue stay.
pub fn fit(accent: Rgb, theme: Theme) -> Rgb {
    if legible(accent, theme) {
        return accent;
    }
    let step = match theme {
        Theme::Light => -0.01,
        Theme::Dark => 0.01,
    };
    let mut current = accent;
    for n in 1..=FIT_MAX_STEPS {
        current = shift_lightness(accent, step * n as f64);
        if legible(current, theme) {
            break;
        }
    }
    current
}

fn hover(accent: Rgb, theme: Theme) -> Rgb {
    match theme {
        Theme::Light => shift_lightness(accent, -0.05),
        Theme::Dark => shift_lightness(accent, 0.05),
    }
}

fn pair(base: Rgb, theme: Theme) -> AccentPair {
    let accent = fit(base, theme);
    AccentPair {
        accent: accent.hex(),
        ink: ink_on(accent).hex(),
        hover: hover(accent, theme).hex(),
        adjusted: accent != base,
    }
}

/// Coral, the default and the fallback.
const CORAL: (Rgb, Rgb) = (Rgb(0xd6, 0x54, 0x3d), Rgb(0xf2, 0x7a, 0x63));

/// Palette entries as `(light, dark)` hex values. Contrast against card and
/// pane (>= 3:1) and of the ink on the accent (>= 4.5:1) is checked by the
/// table-driven test below.
fn palette(choice: AccentChoice) -> Option<(Rgb, Rgb)> {
    let (light, dark) = match choice {
        AccentChoice::Coral => (Rgb(0xd6, 0x54, 0x3d), Rgb(0xf2, 0x7a, 0x63)),
        // Spec value #b7650b gave white ink 4.30:1; #b36109 gives 4.54:1
        // (card 4.50:1, pane 4.25:1).
        AccentChoice::Amber => (Rgb(0xb3, 0x61, 0x09), Rgb(0xf0, 0xa4, 0x3a)),
        AccentChoice::Sage => (Rgb(0x4f, 0x7d, 0x4a), Rgb(0x8c, 0xc0, 0x84)),
        AccentChoice::Lagoon => (Rgb(0x1f, 0x7a, 0x80), Rgb(0x5c, 0xc3, 0xc9)),
        AccentChoice::Blue => (Rgb(0x2f, 0x63, 0xc8), Rgb(0x7a, 0xa2, 0xf7)),
        AccentChoice::Lavender => (Rgb(0x73, 0x50, 0xc4), Rgb(0xb4, 0x9c, 0xf2)),
        AccentChoice::Rose => (Rgb(0xc2, 0x41, 0x6f), Rgb(0xf0, 0x8b, 0xb0)),
        AccentChoice::Graphite => (Rgb(0x5b, 0x56, 0x50), Rgb(0xc9, 0xc2, 0xb8)),
        AccentChoice::Windows | AccentChoice::Custom => return None,
    };
    Some((light, dark))
}

/// Resolve a choice into both themes' accents. `system` is the Windows
/// `AccentPalette`: index 4 (Dark1) serves light, index 1 (Light2) serves dark.
pub fn resolve(choice: AccentChoice, custom: Rgb, system: Option<[Rgb; 8]>) -> AccentView {
    let resolved_coral =
        choice == AccentChoice::Coral || (choice == AccentChoice::Windows && system.is_none());
    let (light, dark) = match (choice, system) {
        (AccentChoice::Custom, _) => (custom, custom),
        (AccentChoice::Windows, Some(p)) => (p[4], p[1]),
        (AccentChoice::Windows, None) => CORAL,
        (c, _) => palette(c).unwrap_or(CORAL),
    };
    let mut view = AccentView {
        light: pair(light, Theme::Light),
        dark: pair(dark, Theme::Dark),
    };
    if resolved_coral {
        // Coral keeps today's generated inks on purpose (tokens.css): white on
        // the light accent is only 4.04:1, but the default must not change.
        view.light.ink = WHITE.hex();
        view.dark.ink = Rgb(0x25, 0x0e, 0x0a).hex();
    }
    view
}

#[cfg(test)]
mod tests {
    use super::*;

    const LIGHT_CARD: Rgb = Rgb(0xff, 0xfe, 0xfb);
    const LIGHT_PANE: Rgb = Rgb(0xfb, 0xf7, 0xf1);
    const DARK_CARD: Rgb = Rgb(0x2c, 0x29, 0x24);
    const DARK_PANE: Rgb = Rgb(0x22, 0x1f, 0x1b);

    fn rgb(s: &str) -> Rgb {
        parse_hex(s).unwrap()
    }

    const PALETTE: [(AccentChoice, &str, &str); 8] = [
        (AccentChoice::Coral, "#d6543d", "#f27a63"),
        (AccentChoice::Amber, "#b36109", "#f0a43a"),
        (AccentChoice::Sage, "#4f7d4a", "#8cc084"),
        (AccentChoice::Lagoon, "#1f7a80", "#5cc3c9"),
        (AccentChoice::Blue, "#2f63c8", "#7aa2f7"),
        (AccentChoice::Lavender, "#7350c4", "#b49cf2"),
        (AccentChoice::Rose, "#c2416f", "#f08bb0"),
        (AccentChoice::Graphite, "#5b5650", "#c9c2b8"),
    ];

    #[test]
    fn contrast_black_white_is_21() {
        let c = contrast(Rgb(0, 0, 0), Rgb(255, 255, 255));
        assert!((c - 21.0).abs() < 0.01, "{c}");
        assert!((contrast(Rgb(9, 9, 9), Rgb(9, 9, 9)) - 1.0).abs() < 1e-9);
    }

    #[test]
    fn hex_round_trips_lowercase() {
        assert_eq!(Rgb(0xa1, 0xb2, 0xc3).hex(), "#a1b2c3");
        assert_eq!(Rgb(0, 0, 0).hex(), "#000000");
    }

    #[test]
    fn parse_hex_accepts_and_rejects() {
        assert_eq!(parse_hex("#A1b2C3"), Some(Rgb(0xa1, 0xb2, 0xc3)));
        assert_eq!(parse_hex("a1b2c3"), None);
        assert_eq!(parse_hex("#abc"), None);
        assert_eq!(parse_hex("#gg0000"), None);
        assert_eq!(parse_hex("#a1b2c3d"), None);
        assert_eq!(parse_hex("#é1b2c"), None);
    }

    #[test]
    fn ink_picks_the_higher_contrast() {
        assert_eq!(ink_on(Rgb(0, 0, 0)), Rgb(255, 255, 255));
        assert_eq!(ink_on(Rgb(255, 255, 255)), Rgb(0x1b, 0x17, 0x12));
    }

    #[test]
    fn coral_is_exact() {
        let v = resolve(AccentChoice::Coral, rgb("#000000"), None);
        assert_eq!(v.light.accent, "#d6543d");
        assert_eq!(v.dark.accent, "#f27a63");
        // Coral keeps today's inks on purpose (4.04:1 in light).
        assert_eq!(v.light.ink, "#ffffff");
        assert_eq!(v.dark.ink, "#250e0a");
        assert!(!v.light.adjusted && !v.dark.adjusted);
    }

    #[test]
    fn every_palette_entry_meets_the_thresholds() {
        for (choice, light, dark) in PALETTE {
            let v = resolve(choice, rgb("#000000"), None);
            assert_eq!(v.light.accent, light, "{choice:?}");
            assert_eq!(v.dark.accent, dark, "{choice:?}");
            for (pair, card, pane) in [
                (&v.light, LIGHT_CARD, LIGHT_PANE),
                (&v.dark, DARK_CARD, DARK_PANE),
            ] {
                let a = rgb(&pair.accent);
                assert!(contrast(a, card) >= 3.0, "{choice:?} card {}", pair.accent);
                assert!(contrast(a, pane) >= 3.0, "{choice:?} pane {}", pair.accent);
                // Coral keeps today's inks on purpose, see `coral_is_exact`.
                if choice != AccentChoice::Coral {
                    assert!(
                        contrast(a, rgb(&pair.ink)) >= 4.5,
                        "{choice:?} ink {}",
                        pair.accent
                    );
                }
                assert!(!pair.adjusted);
            }
        }
    }

    #[test]
    fn fit_darkens_pale_yellow_in_light() {
        let pale = rgb("#ffe680");
        let fitted = fit(pale, Theme::Light);
        assert_ne!(fitted, pale);
        assert!(contrast(fitted, LIGHT_CARD) >= 3.0);
        assert!(contrast(fitted, LIGHT_PANE) >= 3.0);
    }

    #[test]
    fn fit_lightens_dark_blue_in_dark() {
        let fitted = fit(rgb("#101040"), Theme::Dark);
        assert!(contrast(fitted, DARK_CARD) >= 3.0);
        assert!(contrast(fitted, DARK_PANE) >= 3.0);
    }

    #[test]
    fn fit_keeps_a_legible_colour_and_always_terminates() {
        let ok = rgb("#d6543d");
        assert_eq!(fit(ok, Theme::Light), ok);
        for c in [Rgb(0, 0, 0), Rgb(255, 255, 255), Rgb(128, 128, 128)] {
            for t in [Theme::Light, Theme::Dark] {
                let f = fit(c, t);
                let (card, pane) = match t {
                    Theme::Light => (LIGHT_CARD, LIGHT_PANE),
                    Theme::Dark => (DARK_CARD, DARK_PANE),
                };
                assert!(contrast(f, card) >= 3.0 && contrast(f, pane) >= 3.0);
            }
        }
    }

    #[test]
    fn fit_keeps_the_hue() {
        // Pale yellow stays yellowish: red and green stay above blue.
        let f = fit(rgb("#ffe680"), Theme::Light);
        assert!(f.0 > f.2 && f.1 > f.2, "{f:?}");
    }

    #[test]
    fn windows_without_system_is_coral() {
        let custom = rgb("#123456");
        assert_eq!(
            resolve(AccentChoice::Windows, custom, None),
            resolve(AccentChoice::Coral, custom, None)
        );
    }

    #[test]
    fn windows_reads_dark1_for_light_and_light2_for_dark() {
        let mut p = [Rgb(0, 0, 0); 8];
        p[4] = rgb("#005a9e");
        p[1] = rgb("#99ebff");
        let v = resolve(AccentChoice::Windows, rgb("#000000"), Some(p));
        assert_eq!(v.light.accent, "#005a9e");
        assert_eq!(v.dark.accent, "#99ebff");
        assert!(!v.light.adjusted && !v.dark.adjusted);
    }

    #[test]
    fn windows_pale_light_slot_is_adjusted() {
        let mut p = [Rgb(0, 0, 0); 8];
        p[4] = rgb("#ffe680");
        p[1] = rgb("#ffe680");
        let v = resolve(AccentChoice::Windows, rgb("#000000"), Some(p));
        assert!(v.light.adjusted);
        assert!(!v.dark.adjusted);
    }

    #[test]
    fn custom_pale_yellow_adjusts_light_only() {
        let v = resolve(AccentChoice::Custom, rgb("#ffe680"), None);
        assert!(v.light.adjusted);
        assert_ne!(v.light.accent, "#ffe680");
        assert!(!v.dark.adjusted);
        assert_eq!(v.dark.accent, "#ffe680");
    }

    #[test]
    fn hover_moves_lightness_by_five_hundredths() {
        let v = resolve(AccentChoice::Coral, rgb("#000000"), None);
        let lum = |h: &str| contrast(rgb(h), Rgb(0, 0, 0));
        assert!(lum(&v.light.hover) < lum(&v.light.accent));
        assert!(lum(&v.dark.hover) > lum(&v.dark.accent));
    }

    #[test]
    fn serde_shapes() {
        assert_eq!(
            serde_json::to_string(&AccentChoice::Lagoon).unwrap(),
            "\"lagoon\""
        );
        let v = resolve(AccentChoice::Coral, rgb("#000000"), None);
        let json = serde_json::to_value(&v).unwrap();
        assert!(json["light"]["adjusted"].is_boolean());
        assert_eq!(json["dark"]["accent"], "#f27a63");
    }
}
