//! How see-through each part of Berth is: one value for all, or one each.

use serde::{Deserialize, Serialize};

use super::ThemeChoice;

/// The highest transparency, in percent: no background at all.
const PCT_MAX: u16 = 100;
/// The step of the sliders, in percent.
const STEP: u32 = 5;

/// Whether one slider drives every part, or each part has its own.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TransparencyMode {
    /// « Ensemble »: every part wears the common value.
    #[default]
    Together,
    /// « Séparément »: each part wears its own.
    Separate,
}

/// A part of Berth with a transparency of its own.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SurfacePart {
    /// The top bar.
    Topbar,
    /// The desktop widgets.
    Widgets,
    /// The dock.
    Dock,
    /// The menus and Berth's windows.
    Windows,
}

/// One slider of the settings page.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TransparencySlider {
    /// « Tout Berth », the common value.
    All,
    /// The top bar's own value.
    Topbar,
    /// The widgets' own value.
    Widgets,
    /// The dock's own value.
    Dock,
    /// The menus and windows' own value.
    Windows,
}

/// The transparency as stored: the mode, the common value and the four own ones, in percent
/// (0 opaque, 100 no background). Both sets are kept, so that changing mode loses nothing.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Transparency {
    /// Which of the two sets is worn.
    pub mode: TransparencyMode,
    /// The common value.
    pub all: u16,
    /// The top bar's own value.
    pub topbar: u16,
    /// The widgets' own value.
    pub widgets: u16,
    /// The dock's own value.
    pub dock: u16,
    /// The menus and windows' own value.
    pub windows: u16,
}

/// The transparency each part wears, in percent, the mode applied ([`Transparency::worn`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WornTransparency {
    /// The top bar's.
    pub topbar: u16,
    /// The widgets'.
    pub widgets: u16,
    /// The dock's.
    pub dock: u16,
    /// The menus and windows'.
    pub windows: u16,
}

impl Transparency {
    /// The value `part` wears: the common one when the parts go together, else its own.
    pub fn of(&self, part: SurfacePart) -> u16 {
        match (self.mode, part) {
            (TransparencyMode::Together, _) => self.all,
            (TransparencyMode::Separate, SurfacePart::Topbar) => self.topbar,
            (TransparencyMode::Separate, SurfacePart::Widgets) => self.widgets,
            (TransparencyMode::Separate, SurfacePart::Dock) => self.dock,
            (TransparencyMode::Separate, SurfacePart::Windows) => self.windows,
        }
    }

    /// The value every part wears.
    pub fn worn(&self) -> WornTransparency {
        WornTransparency {
            topbar: self.of(SurfacePart::Topbar),
            widgets: self.of(SurfacePart::Widgets),
            dock: self.of(SurfacePart::Dock),
            windows: self.of(SurfacePart::Windows),
        }
    }

    /// Moves `slider` to `pct`, at most 100. The mode stays, whichever set the slider is in.
    pub fn set(&mut self, slider: TransparencySlider, pct: u16) {
        let value = match slider {
            TransparencySlider::All => &mut self.all,
            TransparencySlider::Topbar => &mut self.topbar,
            TransparencySlider::Widgets => &mut self.widgets,
            TransparencySlider::Dock => &mut self.dock,
            TransparencySlider::Windows => &mut self.windows,
        };
        *value = pct.min(PCT_MAX);
    }

    /// The same, every value brought down to 100 at most.
    pub fn clamped(self) -> Transparency {
        Transparency {
            mode: self.mode,
            all: self.all.min(PCT_MAX),
            topbar: self.topbar.min(PCT_MAX),
            widgets: self.widgets.min(PCT_MAX),
            dock: self.dock.min(PCT_MAX),
            windows: self.windows.min(PCT_MAX),
        }
    }

    /// What settings before version 24 become: one slider for the glass (`glass_pct`) and the
    /// parts that were `bare` (top bar, widgets, dock). Each part keeps about the density its
    /// glass had, which the light theme made denser; a bare part gets 100.
    pub fn from_glass(glass_pct: u16, bare: [bool; 3], theme: ThemeChoice) -> Transparency {
        let [bar_factor, dock_factor, windows_factor] = match theme {
            ThemeChoice::Light => [20, 70, 50],
            ThemeChoice::Auto | ThemeChoice::Dark => [30, 70, 75],
        };
        let glass = u32::from(glass_pct.min(PCT_MAX));
        // A share of the old value, to the nearest step, half up.
        let share = |factor: u32| ((glass * factor + 250) / 500 * STEP) as u16;
        let part = |bare, factor| if bare { PCT_MAX } else { share(factor) };
        let topbar = part(bare[0], bar_factor);
        let widgets = part(bare[1], bar_factor);
        let dock = part(bare[2], dock_factor);
        let windows = share(windows_factor);
        let alike = topbar == widgets && widgets == dock && dock == windows;
        Transparency {
            mode: if alike {
                TransparencyMode::Together
            } else {
                TransparencyMode::Separate
            },
            all: widgets,
            topbar,
            widgets,
            dock,
            windows,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PARTS: [SurfacePart; 4] = [
        SurfacePart::Topbar,
        SurfacePart::Widgets,
        SurfacePart::Dock,
        SurfacePart::Windows,
    ];

    fn values(t: Transparency) -> (u16, u16, u16, u16) {
        (t.topbar, t.widgets, t.dock, t.windows)
    }

    #[test]
    fn together_every_part_wears_the_common_value() {
        let t = Transparency {
            all: 60,
            ..Transparency::default()
        };
        assert_eq!(PARTS.map(|part| t.of(part)), [60; 4]);
    }

    #[test]
    fn separate_each_part_wears_its_own() {
        let t = Transparency {
            mode: TransparencyMode::Separate,
            all: 60,
            topbar: 5,
            widgets: 10,
            dock: 15,
            windows: 20,
        };
        assert_eq!(PARTS.map(|part| t.of(part)), [5, 10, 15, 20]);
    }

    #[test]
    fn changing_mode_keeps_both_sets_of_values() {
        let mut t = Transparency::default();
        t.set(TransparencySlider::All, 60);
        t.set(TransparencySlider::Dock, 30);
        t.mode = TransparencyMode::Separate;
        assert_eq!(PARTS.map(|part| t.of(part)), [0, 0, 30, 0]);
        t.mode = TransparencyMode::Together;
        assert_eq!(PARTS.map(|part| t.of(part)), [60; 4]);
    }

    #[test]
    fn each_slider_sets_its_own_value_up_to_100() {
        let mut t = Transparency::default();
        t.set(TransparencySlider::All, 5);
        t.set(TransparencySlider::Topbar, 10);
        t.set(TransparencySlider::Widgets, 15);
        t.set(TransparencySlider::Dock, 20);
        t.set(TransparencySlider::Windows, 500);
        assert_eq!((t.all, values(t)), (5, (10, 15, 20, 100)));
    }

    #[test]
    fn the_old_slider_keeps_its_density() {
        let of = |pct, theme| values(Transparency::from_glass(pct, [false; 3], theme));
        assert_eq!(of(60, ThemeChoice::Dark), (20, 20, 40, 45));
        assert_eq!(of(100, ThemeChoice::Auto), (30, 30, 70, 75));
        assert_eq!(of(100, ThemeChoice::Light), (20, 20, 70, 50));
    }

    #[test]
    fn a_bare_part_becomes_100() {
        let t = Transparency::from_glass(60, [true, false, true], ThemeChoice::Dark);
        assert_eq!(values(t), (100, 20, 100, 45));
        assert_eq!((t.mode, t.all), (TransparencyMode::Separate, 20));
    }

    #[test]
    fn opaque_everywhere_stays_together() {
        for theme in [ThemeChoice::Auto, ThemeChoice::Light, ThemeChoice::Dark] {
            let t = Transparency::from_glass(0, [false; 3], theme);
            assert_eq!(t, Transparency::default());
        }
    }

    #[test]
    fn the_file_and_the_commands_name_things_alike() {
        let json = serde_json::to_value(Transparency::default()).unwrap();
        assert_eq!(
            json,
            serde_json::json!({"mode":"together","all":0,"topbar":0,"widgets":0,"dock":0,"windows":0})
        );
        let slider = serde_json::from_str::<TransparencySlider>("\"windows\"").unwrap();
        assert_eq!(slider, TransparencySlider::Windows);
    }
}
