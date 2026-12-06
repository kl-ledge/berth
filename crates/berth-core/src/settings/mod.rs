//! The typed, versioned settings file.
//!
//! `schema` defines the data, its defaults and its migrations; `store` reads
//! and writes the file on disk. Nothing here decides what to do with a
//! recovered or newer file: the caller does.

mod schema;
mod store;

pub use schema::{
    migrate, Place, Settings, SettingsError, Surface, WIDGET_PCT_MAX, WIDGET_PCT_MIN,
};
pub use store::{load, save, LoadOutcome};
