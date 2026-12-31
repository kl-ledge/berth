//! What to run as (app, guard or restore) and with what, given the command line and
//! what the settings file held.
//!
//! Pure: no file, window or log access. `app::setup` acts on the decisions.

use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use berth_core::layout::MonitorId;
use berth_core::settings::{LoadOutcome, Settings, SettingsError};

use berth_shell::ProcessStamp;

use crate::windows::SettingsPage;

const NEWER_SETTINGS: &str = "Ces réglages viennent d'une version plus récente de Berth.";

/// How Berth starts.
#[derive(Debug, PartialEq)]
pub enum Start {
    /// Run with these settings; write them at once when `save`.
    Run {
        /// Settings to run with. Boxed: they outweigh the exit message.
        settings: Box<Settings>,
        /// Whether to write them before anything else.
        save: bool,
    },
    /// Show `message` to the user, then exit without writing anything.
    Exit {
        /// Text of the native message.
        message: String,
    },
}

/// Decides how to start from the result of `settings::load(path)`, with the
/// line to log, if any.
///
/// A file Berth could not read (sharing violation, antivirus lock, denied
/// access) or that a newer Berth wrote is never replaced: Berth exits.
pub fn decide(
    loaded: Result<LoadOutcome, SettingsError>,
    path: &Path,
    primary: &MonitorId,
    version: &str,
) -> (Start, Option<String>) {
    let run = |settings, save| Start::Run { settings, save };
    // A new install has nothing to catch up on: it starts as having seen this version.
    let fresh = || {
        let mut s = Settings::first_run(primary);
        s.last_seen_version = Some(version.to_owned());
        Box::new(s)
    };
    match loaded {
        Ok(LoadOutcome::Loaded(s)) => (run(s, false), None),
        Ok(LoadOutcome::FirstRun) => (run(fresh(), true), None),
        Ok(LoadOutcome::Recovered { backup }) => (
            run(fresh(), true),
            Some(format!(
                "settings: unreadable, moved to {}",
                backup.display()
            )),
        ),
        Ok(LoadOutcome::Newer { found }) => (
            Start::Exit {
                message: NEWER_SETTINGS.into(),
            },
            Some(format!("settings: version {found} is newer, exiting")),
        ),
        Err(e) => (
            Start::Exit {
                message: format!(
                    "Berth ne peut pas lire ses réglages ({}). Réessayez dans un instant.",
                    path.display()
                ),
            },
            Some(format!("settings: {e}, exiting")),
        ),
    }
}

/// The process to guard when the command line is `--guard <pid> <created>`; any other
/// command line starts the app.
pub fn guard_parent(args: &[String]) -> Option<ProcessStamp> {
    match args {
        [_, flag, pid, created] if flag == berth_shell::GUARD_ARG => Some(ProcessStamp {
            pid: pid.parse().ok()?,
            created: created.parse().ok()?,
        }),
        _ => None,
    }
}

/// The application identifier to run under, from the configured one (`base`).
///
/// It keys the single-instance lock and the WebView2 data folder
/// (`%LOCALAPPDATA%\<identifier>`). A debug build adds `.dev`, so that a bench build
/// runs beside the installed Berth instead of handing it its command line, and never
/// shares its webview data. Its files are apart too: see `berth_shell::settings_dir`.
pub fn identifier(base: &str, debug_build: bool) -> String {
    if debug_build {
        format!("{base}.dev")
    } else {
        base.to_owned()
    }
}

/// Command-line flag that gives the native taskbar back and exits: the bench's stop
/// command and the owner's last resort.
pub const RESTORE_ARG: &str = "--restore";

/// Whether the command line is `--restore` alone.
pub fn restores(args: &[String]) -> bool {
    matches!(args, [_, flag] if flag == RESTORE_ARG)
}

/// Start of the command-line flag that a Berth which starts again after a failure of its
/// windows gives the new one ([`Windows::to_arg`]).
const WINDOWS_ARG: &str = "--windows=";

/// How this start makes its windows (see `share`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Windows {
    /// They share a renderer, which failed `failures` times just before.
    Shared {
        /// The close failures of the Berth before this one.
        failures: usize,
    },
    /// Each has its own.
    Separate {
        /// The same, for the browser.
        failures: usize,
    },
}

impl Windows {
    /// The flag that says it at `now` to a new Berth, read by [`windows`].
    pub fn to_arg(self, now: SystemTime) -> String {
        let at = seconds(now);
        match self {
            Self::Shared { failures } => format!("{WINDOWS_ARG}{failures}@{at}"),
            Self::Separate { failures } => format!("{WINDOWS_ARG}apart-{failures}@{at}"),
        }
    }
}

/// How long the flag holds: an update starts the new version with the same command line, hours
/// later maybe.
const WINDOWS_ARG_HOLDS: u64 = 60;

fn seconds(time: SystemTime) -> u64 {
    time.duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

/// How the command line asks for the windows at `now`; shared when it says nothing it can
/// read, or said it to an earlier Berth.
pub fn windows(args: &[String], now: SystemTime) -> Windows {
    let asked = args.iter().find_map(|arg| {
        let (asked, at) = arg.strip_prefix(WINDOWS_ARG)?.split_once('@')?;
        let age = seconds(now).checked_sub(at.parse().ok()?)?;
        (age < WINDOWS_ARG_HOLDS).then_some(asked)
    });
    // A few at most: more would be a flag written by hand.
    let count = |n: &str| n.parse().unwrap_or(0).min(9);
    match asked.map(|asked| (asked, asked.strip_prefix("apart-"))) {
        Some((_, Some(n))) => Windows::Separate { failures: count(n) },
        Some((n, None)) => Windows::Shared { failures: count(n) },
        None => Windows::Shared { failures: 0 },
    }
}

/// The settings page to open at start with `tiles` tiles placed: with none, the
/// widget gallery, so that a desktop emptied by hand can be filled again.
pub fn settings_at_start(tiles: usize) -> Option<SettingsPage> {
    (tiles == 0).then_some(SettingsPage::Widgets)
}

#[cfg(test)]
mod tests {
    use std::io;
    use std::path::PathBuf;
    use std::time::Duration;

    use berth_core::layout::MonitorId;
    use berth_core::settings::{LoadOutcome, Settings, SettingsError};

    use super::*;

    fn path() -> PathBuf {
        PathBuf::from(r"C:\Users\x\AppData\Roaming\Berth\settings.json")
    }

    fn primary() -> MonitorId {
        MonitorId("main".into())
    }

    fn args(list: &[&str]) -> Vec<String> {
        list.iter().map(|a| (*a).to_string()).collect()
    }

    #[test]
    fn guard_flag_with_a_pid_and_creation_time_runs_the_guard() {
        assert_eq!(
            guard_parent(&args(&[
                "berth.exe",
                "--guard",
                "4242",
                "134000000000000000"
            ])),
            Some(ProcessStamp {
                pid: 4242,
                created: 134_000_000_000_000_000
            })
        );
    }

    #[test]
    fn a_new_berth_reads_how_to_make_its_windows() {
        for asked in [
            Windows::Shared { failures: 2 },
            Windows::Separate { failures: 1 },
        ] {
            let now = SystemTime::now();
            let line = args(&["berth.exe", &asked.to_arg(now)]);
            assert_eq!(windows(&line, now + Duration::from_secs(5)), asked);
            // An update starts the new version with the command line of the old one.
            let later = now + Duration::from_secs(3600);
            assert_eq!(windows(&line, later), Windows::Shared { failures: 0 });
        }
        for line in [
            &["berth.exe"][..],
            &["berth.exe", "--windows=x"],
            &["berth.exe", "--windows=apart-0"],
            &["berth.exe", "--windows=apart-0@x"],
        ] {
            assert_eq!(
                windows(&args(line), SystemTime::now()),
                Windows::Shared { failures: 0 }
            );
        }
    }

    #[test]
    fn other_command_lines_start_the_app() {
        for line in [
            &["berth.exe"][..],
            &["berth.exe", "--guard", "4242"],
            &["berth.exe", "--guard", "x", "1"],
            &["berth.exe", "--guard", "4242", "y"],
            &["berth.exe", "4242", "--guard", "1"],
        ] {
            assert_eq!(guard_parent(&args(line)), None);
        }
    }

    #[test]
    fn a_release_build_keeps_the_configured_identifier() {
        assert_eq!(identifier("dev.berth.app", false), "dev.berth.app");
    }

    #[test]
    fn a_debug_build_gets_an_identifier_of_its_own() {
        assert_eq!(identifier("dev.berth.app", true), "dev.berth.app.dev");
    }

    #[test]
    fn restore_flag_alone_restores_the_native_taskbar() {
        assert!(restores(&args(&["berth.exe", "--restore"])));
    }

    #[test]
    fn other_command_lines_do_not_restore() {
        for line in [
            &["berth.exe"][..],
            &["berth.exe", "--restore", "x"],
            &["berth.exe", "restore"],
            &["berth.exe", "--guard", "4242", "1"],
        ] {
            assert!(!restores(&args(line)));
        }
    }

    #[test]
    fn no_tile_opens_the_settings_on_widgets() {
        assert_eq!(settings_at_start(0), Some(SettingsPage::Widgets));
    }

    #[test]
    fn tiles_open_no_settings() {
        assert_eq!(settings_at_start(3), None);
    }

    #[test]
    fn loaded_settings_run_without_saving() {
        let mut s = Settings::default();
        s.transparency.all = 40;
        let (start, log) = decide(
            Ok(LoadOutcome::Loaded(Box::new(s.clone()))),
            &path(),
            &primary(),
            "0.18.0",
        );
        assert_eq!(
            start,
            Start::Run {
                settings: Box::new(s),
                save: false
            }
        );
        assert_eq!(log, None);
    }

    #[test]
    fn first_run_gets_starter_tiles_and_saves() {
        let (start, _) = decide(Ok(LoadOutcome::FirstRun), &path(), &primary(), "0.18.0");
        assert_eq!(
            start,
            Start::Run {
                settings: Box::new(Settings {
                    last_seen_version: Some("0.18.0".into()),
                    ..Settings::first_run(&primary())
                }),
                save: true
            }
        );
    }

    #[test]
    fn recovered_file_runs_with_defaults_saves_and_logs_the_backup() {
        let backup = PathBuf::from(r"C:\b\settings.json.bad-1");
        let (start, log) = decide(
            Ok(LoadOutcome::Recovered { backup }),
            &path(),
            &primary(),
            "0.18.0",
        );
        assert_eq!(
            start,
            Start::Run {
                settings: Box::new(Settings {
                    last_seen_version: Some("0.18.0".into()),
                    ..Settings::first_run(&primary())
                }),
                save: true
            }
        );
        assert!(log.unwrap().contains(r"C:\b\settings.json.bad-1"));
    }

    #[test]
    fn a_first_run_has_seen_the_installed_version() {
        let (start, _) = decide(Ok(LoadOutcome::FirstRun), &path(), &primary(), "0.19.0");
        assert!(matches!(start, Start::Run { settings, .. }
            if settings.last_seen_version.as_deref() == Some("0.19.0")));
    }

    #[test]
    fn a_recovered_file_has_seen_the_installed_version() {
        let backup = PathBuf::from(r"C:\b\settings.json.bad-1");
        let (start, _) = decide(
            Ok(LoadOutcome::Recovered { backup }),
            &path(),
            &primary(),
            "0.19.0",
        );
        assert!(matches!(start, Start::Run { settings, .. }
            if settings.last_seen_version.as_deref() == Some("0.19.0")));
    }

    #[test]
    fn a_loaded_file_keeps_its_last_seen_version() {
        let (start, _) = decide(
            Ok(LoadOutcome::Loaded(Box::default())),
            &path(),
            &primary(),
            "0.19.0",
        );
        assert!(matches!(start, Start::Run { settings, .. }
            if settings.last_seen_version.is_none()));
    }

    #[test]
    fn newer_file_exits_with_its_message() {
        let (start, log) = decide(
            Ok(LoadOutcome::Newer { found: 9 }),
            &path(),
            &primary(),
            "0.18.0",
        );
        assert_eq!(
            start,
            Start::Exit {
                message: "Ces réglages viennent d'une version plus récente de Berth.".into()
            }
        );
        assert!(log.unwrap().contains('9'));
    }

    #[test]
    fn unreadable_file_exits_without_touching_it() {
        let error = SettingsError::Io(io::Error::from(io::ErrorKind::PermissionDenied));
        let (start, log) = decide(Err(error), &path(), &primary(), "0.18.0");
        assert_eq!(
            start,
            Start::Exit {
                message: format!(
                    "Berth ne peut pas lire ses réglages ({}). Réessayez dans un instant.",
                    path().display()
                )
            }
        );
        assert!(log.is_some());
    }
}
