//! State, settings and widget layout for Berth.
//!
//! This crate depends on neither Windows nor Tauri, so everything in it is
//! testable on any platform.

#![warn(missing_docs)]

pub mod aircraft;
pub mod appearance;
pub mod bar;
pub mod core;
pub mod dock;
pub mod external;
pub mod files;
pub mod fs;
pub mod layout;
pub mod lol;
pub mod media;
pub mod mercedes;
pub mod meters;
pub mod motion;
pub mod placement;
pub mod publish_gate;
pub mod renderer;
pub mod search;
pub mod settings;
pub mod snapshot;
pub mod update;
pub mod weather;
pub mod whats_new;

/// Version of the settings file schema written by this build.
pub const SETTINGS_VERSION: u32 = 25;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_version_is_twenty_three() {
        assert_eq!(SETTINGS_VERSION, 25);
    }
}
