//! Per-user directories where Berth keeps its settings and its run-time files, named
//! after the build: a debug build (a bench) never shares the installed Berth's files.
//!
//! Only computes the paths; creating them is left to the caller.

use std::path::PathBuf;

/// Name of this build's folders and of its start-with-Windows value: `Berth` for a
/// release build, `Berth-dev` for a debug build.
pub(crate) const APP_NAME: &str = app_name(cfg!(debug_assertions));

/// The name for a debug or a release build. Chosen at compile time, so that a bench build
/// started while the installed Berth runs reads and writes nothing of the installed one.
const fn app_name(debug_build: bool) -> &'static str {
    if debug_build {
        "Berth-dev"
    } else {
        "Berth"
    }
}

/// Directory of the settings file: `%APPDATA%\Berth` (roaming, follows the user);
/// `%APPDATA%\Berth-dev` for a debug build.
pub fn settings_dir() -> PathBuf {
    under("APPDATA").join(APP_NAME)
}

/// Directory of the widgets people install, one folder each: `%APPDATA%\Berth\widgets`;
/// `%APPDATA%\Berth-dev\widgets` for a debug build.
pub fn widgets_dir() -> PathBuf {
    settings_dir().join("widgets")
}

/// Directory of run-time files (log, guard marker): `%LOCALAPPDATA%\Berth\run` (local to
/// this machine); `%LOCALAPPDATA%\Berth-dev\run` for a debug build.
pub fn run_dir() -> PathBuf {
    under("LOCALAPPDATA").join(APP_NAME).join("run")
}

/// Directory for one feature's cached files: `%LOCALAPPDATA%\Berth\<name>` (local to
/// this machine); `%LOCALAPPDATA%\Berth-dev\<name>` for a debug build. Only computes the
/// path; it does not create the folder.
pub fn cache_dir(name: &str) -> PathBuf {
    under("LOCALAPPDATA").join(APP_NAME).join(name)
}

/// What the names of the widgets' secrets start with in the Credential Manager:
/// `Berth/widget/`; `Berth-dev/widget/` for a debug build.
pub fn widget_secrets() -> String {
    secrets_of(APP_NAME)
}

fn secrets_of(app: &str) -> String {
    format!("{app}/widget/")
}

/// Windows sets both variables for every interactive session; the temporary directory
/// only covers a process started with a stripped environment.
fn under(variable: &str) -> PathBuf {
    std::env::var_os(variable)
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_debug_build_never_finds_the_secrets_of_the_installed_berth() {
        let (release, debug) = (secrets_of(app_name(false)), secrets_of(app_name(true)));
        assert_eq!(release, "Berth/widget/");
        assert_eq!(debug, "Berth-dev/widget/");
        assert!(!debug.starts_with(&release) && !release.starts_with(&debug));
    }

    #[test]
    fn a_release_build_is_berth_and_a_debug_build_is_berth_dev() {
        assert_eq!(app_name(false), "Berth");
        assert_eq!(app_name(true), "Berth-dev");
    }

    #[test]
    fn this_build_is_named_by_its_profile() {
        assert_eq!(APP_NAME, app_name(cfg!(debug_assertions)));
    }

    #[test]
    fn settings_dir_is_this_build_under_roaming_app_data() {
        let dir = settings_dir();
        assert!(dir.is_absolute());
        assert!(dir.ends_with(APP_NAME));
        assert!(dir.starts_with(std::env::var_os("APPDATA").unwrap()));
    }

    #[test]
    fn widgets_dir_is_beside_the_settings() {
        assert_eq!(widgets_dir(), settings_dir().join("widgets"));
    }

    #[test]
    fn run_dir_is_this_build_run_under_local_app_data() {
        let dir = run_dir();
        assert!(dir.ends_with(format!("{APP_NAME}\\run")));
        assert!(dir.starts_with(std::env::var_os("LOCALAPPDATA").unwrap()));
    }

    #[test]
    fn cache_dir_is_under_this_builds_local_folder() {
        let dir = cache_dir("lol");
        assert!(dir.ends_with(format!("{APP_NAME}\\lol")));
        assert!(dir.starts_with(std::env::var_os("LOCALAPPDATA").unwrap()));
    }
}
