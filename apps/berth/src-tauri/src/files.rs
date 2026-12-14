//! Opening through the chosen file manager: the dock's Files slot and the search's "show in
//! folder". When the manager does not start (moved, uninstalled), File Explorer does the same
//! action, so that the click still opens a window.
//!
//! The command lines are `berth-core`'s ([`FileManager::command`]); this module only runs
//! them, and never under the core lock: a launch blocks up to 10 s.

use std::io;

use berth_core::files::{Command, CommandError, FileAction, FileManager};
use berth_shell::Launch;
use tauri::{AppHandle, Manager};

use crate::app::Shared;
use crate::log;

/// Does `action` with the chosen file manager, or with File Explorer when the manager does
/// not start (logged). Blocks up to the launch's own timeout: call it off the main thread.
///
/// # Errors
///
/// [`io::ErrorKind::InvalidInput`] for a path no command line can carry; the launch's error
/// when Explorer fails too, or when Explorer is the manager and fails.
pub fn open(app: &AppHandle, action: FileAction<'_>) -> io::Result<()> {
    let manager = app.state::<Shared>().lock().file_manager().clone();
    let (primary, fallback) = plan(&manager, action)
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidInput, e.to_string()))?;
    match (run(&primary), fallback) {
        (Err(e), Some(fallback)) => {
            let exe = &primary.exe;
            log::line(&format!("files: {exe} failed ({e}), Explorer instead"));
            run(&fallback)
        }
        (done, _) => done,
    }
}

/// The manager's command for `action`, and File Explorer's for the same action to run if
/// the manager fails; no fallback when the manager is Explorer.
///
/// # Errors
///
/// The manager's [`CommandError`]: a path it refuses, Explorer would refuse too.
fn plan(
    manager: &FileManager,
    action: FileAction<'_>,
) -> Result<(Command, Option<Command>), CommandError> {
    let primary = manager.command(action)?;
    let fallback = if manager.is_explorer() {
        None
    } else {
        FileManager::Explorer.command(action).ok()
    };
    Ok((primary, fallback))
}

/// Runs a command line through the shell.
fn run(command: &Command) -> io::Result<()> {
    berth_shell::launch(&Launch::Command {
        exe: command.exe.clone(),
        parameters: command.parameters.clone(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use berth_core::files::EXPLORER_EXE;

    const FILE: &str = r"C:\d\f.txt";

    fn total_commander() -> FileManager {
        FileManager::TotalCommander {
            exe: r"C:\tc\TOTALCMD64.EXE".into(),
        }
    }

    #[test]
    fn explorer_has_no_fallback() {
        let (primary, fallback) =
            plan(&FileManager::Explorer, FileAction::Reveal(FILE)).expect("a plan");
        assert_eq!(primary.exe, EXPLORER_EXE);
        assert_eq!(fallback, None);
    }

    #[test]
    fn another_manager_falls_back_to_explorer_for_the_same_action() {
        let (primary, fallback) =
            plan(&total_commander(), FileAction::Reveal(FILE)).expect("a plan");
        assert_eq!(
            primary,
            Command {
                exe: r"C:\tc\TOTALCMD64.EXE".into(),
                parameters: Some(r#"/O /T /L="C:\d\f.txt""#.into()),
            }
        );
        assert_eq!(
            fallback,
            Some(Command {
                exe: EXPLORER_EXE.into(),
                parameters: Some(r#"/select,"C:\d\f.txt""#.into()),
            })
        );
    }

    #[test]
    fn a_refused_path_has_no_plan() {
        assert_eq!(
            plan(&total_commander(), FileAction::Reveal(r#"C:\d\"f.txt"#)),
            Err(CommandError::QuotedPath)
        );
    }
}
