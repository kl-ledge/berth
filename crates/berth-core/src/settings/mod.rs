//! The typed, versioned settings file.
//!
//! `schema` defines the data and its defaults, `migrate` upgrades old
//! documents, and `store` reads and writes the file on disk. Nothing here
//! decides what to do with a recovered or newer file: the caller does.

mod migrate;
mod schema;
mod store;
mod transparency;

pub use migrate::migrate;
pub use schema::{
    bar_widgets, DockHide, Motion, Place, Settings, SettingsError, Surface, ThemeChoice,
    BAR_PCT_MAX, BAR_PCT_MIN, BAR_WIDGETS_MAX, DOCK_GAP_MAX, DOCK_GAP_MIN, DOCK_PCT_MAX,
    DOCK_PCT_MIN, WIDGET_PCT_MAX, WIDGET_PCT_MIN, WINDOW_GAP_DEFAULT, WINDOW_GAP_MAX,
    WINDOW_GAP_MIN,
};
pub use store::{load, save, LoadOutcome};
pub use transparency::{
    SurfacePart, Transparency, TransparencyMode, TransparencySlider, WornTransparency,
};
