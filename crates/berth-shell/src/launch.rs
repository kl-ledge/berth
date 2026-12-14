//! Opening a target as the shell would: an installed application, a URI, a file (an
//! executable or a shortcut too, as the dock opens them), or an executable run with a
//! command line (the file manager, with the parameters the core computed).
//!
//! It waits until the shell has handed the target over, never for the started program. It
//! does not decide which target a search result opens.

use std::io;
use std::time::Duration;

use windows::core::{HSTRING, PCWSTR};
use windows::Win32::UI::Shell::{
    ShellExecuteExW, SEE_MASK_FLAG_NO_UI, SEE_MASK_NOASYNC, SHELLEXECUTEINFOW,
};
use windows::Win32::UI::WindowsAndMessaging::{AllowSetForegroundWindow, ASFW_ANY, SW_SHOWNORMAL};

use crate::com::Apartment;
use crate::worker::with_timeout;

/// How long `launch` waits for the shell; a shell still busy past it finishes alone.
const LAUNCH_TIMEOUT: Duration = Duration::from_secs(10);

/// The Applications folder id of « Explorateur de fichiers », which is also the AUMID that
/// every folder window carries.
pub(crate) const FILE_EXPLORER_ID: &str = "Microsoft.Windows.Explorer";

/// What to open.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Launch {
    /// An entry of the Applications folder, by its id (`InstalledApp::id`).
    App(String),
    /// A URI (`ms-settings:display`, `https://…`), opened by its registered handler.
    Uri(String),
    /// A file, opened by its default application; an executable or a shortcut runs, and a
    /// shell name such as `shell:AppsFolder\<AUMID>` (a dock target) opens as given.
    File(String),
    /// An executable run with its parameters, as given: the caller quotes them.
    Command {
        /// The executable, by path or name.
        exe: String,
        /// The command-line parameters, if any.
        parameters: Option<String>,
    },
}

/// Opens a target as the shell would, allowing the started process to take the foreground.
///
/// Blocks until the shell has started the target (a few hundred milliseconds for a cold
/// application); call it off the main thread. Any thread may call it: the work runs on a
/// COM single-threaded apartment of its own.
///
/// # Errors
/// [`io::ErrorKind::InvalidInput`] for an empty target or an empty executable;
/// [`io::ErrorKind::TimedOut`] when the shell has not handed the target over within 10 s;
/// an error when the thread cannot start; the shell's error when it cannot open the target
/// (no such file, no handler). The shell shows no error dialog of its own.
pub fn launch(target: &Launch) -> io::Result<()> {
    let (file, parameters) = shell_target(target)?;
    // Some shell extensions ShellExecuteEx hands the work to need a single-threaded
    // apartment; the caller's thread may already be in the MTA, so the call gets a thread
    // of its own.
    // Source: <https://learn.microsoft.com/windows/win32/api/shellapi/nf-shellapi-shellexecuteexw#remarks>
    with_timeout("berth-launch", LAUNCH_TIMEOUT, move || {
        execute(&file, parameters.as_deref())
    })
}

fn execute(file: &str, parameters: Option<&str>) -> io::Result<()> {
    let _com = Apartment::sta();
    let file = HSTRING::from(file);
    let parameters = parameters.map(HSTRING::from);
    // Berth holds the foreground while the user picks a result; this lets the process the
    // shell starts take it over, which Windows would refuse otherwise.
    // Source: <https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-allowsetforegroundwindow>
    // SAFETY: no pointers. A refusal (this process may not set the foreground itself) only
    // leaves the new window behind, so it is ignored.
    let _ = unsafe { AllowSetForegroundWindow(ASFW_ANY) };
    let mut info = SHELLEXECUTEINFOW {
        cbSize: size_of::<SHELLEXECUTEINFOW>() as u32,
        // NOASYNC: the call returns once the target is handed over, as a thread that ends
        // right after needs. FLAG_NO_UI: an error comes back to the caller rather than as
        // a dialog.
        // Source: <https://learn.microsoft.com/windows/win32/api/shellapi/ns-shellapi-shellexecuteinfow>
        fMask: SEE_MASK_NOASYNC | SEE_MASK_FLAG_NO_UI,
        lpFile: PCWSTR(file.as_ptr()),
        lpParameters: parameters
            .as_ref()
            .map_or(PCWSTR::null(), |p| PCWSTR(p.as_ptr())),
        nShow: SW_SHOWNORMAL.0,
        ..Default::default()
    };
    // SAFETY: `info` is fully initialised with its size; its strings are NUL-terminated
    // and outlive the call.
    unsafe { ShellExecuteExW(&mut info) }?;
    Ok(())
}

/// What `ShellExecuteExW` is given: the file to open and its parameters.
///
/// # Errors
/// [`io::ErrorKind::InvalidInput`] for an empty target or an empty executable.
fn shell_target(target: &Launch) -> io::Result<(String, Option<String>)> {
    let (Launch::App(text) | Launch::Uri(text) | Launch::File(text)) = target else {
        let Launch::Command { exe, parameters } = target else {
            unreachable!("every other variant holds one text");
        };
        if exe.trim().is_empty() {
            return Err(invalid("an empty command"));
        }
        return Ok((exe.clone(), parameters.clone()));
    };
    if text.trim().is_empty() {
        return Err(invalid("empty target"));
    }
    Ok(match target {
        // Through the Applications folder, File Explorer only brings an open folder window
        // forward (bench of the lot 5 fixes, S14b); `explorer.exe` alone opens a new one,
        // as Win+E does.
        Launch::App(id) if id.eq_ignore_ascii_case(FILE_EXPLORER_ID) => {
            ("explorer.exe".to_owned(), None)
        }
        // The Applications folder opens any of its entries by parsing name, packaged or
        // not, as the Start menu does.
        Launch::App(id) => (format!(r"shell:AppsFolder\{id}"), None),
        Launch::Uri(uri) => (uri.clone(), None),
        Launch::File(path) => (path.clone(), None),
        Launch::Command { .. } => unreachable!("handled above"),
    })
}

fn invalid(what: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, format!("cannot open {what}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_app_opens_through_the_applications_folder() {
        let id = "Microsoft.WindowsCalculator_8wekyb3d8bbwe!App".to_owned();
        assert_eq!(
            shell_target(&Launch::App(id)).unwrap(),
            (
                r"shell:AppsFolder\Microsoft.WindowsCalculator_8wekyb3d8bbwe!App".to_owned(),
                None
            )
        );
    }

    #[test]
    fn file_explorer_starts_explorer_for_a_new_window() {
        // Through the Applications folder, Explorer only brings an open folder forward.
        for id in [FILE_EXPLORER_ID, "microsoft.windows.explorer"] {
            assert_eq!(
                shell_target(&Launch::App(id.to_owned())).unwrap(),
                ("explorer.exe".to_owned(), None)
            );
        }
    }

    #[test]
    fn a_uri_and_a_file_open_as_they_are() {
        let uri = "ms-settings:display".to_owned();
        assert_eq!(
            shell_target(&Launch::Uri(uri.clone())).unwrap(),
            (uri, None)
        );
        let file = r"C:\Users\u\Mes documents\a b.txt".to_owned();
        assert_eq!(
            shell_target(&Launch::File(file.clone())).unwrap(),
            (file, None)
        );
    }

    #[test]
    fn a_command_runs_its_exe_with_its_parameters() {
        let parameters = r#"/O /T /L="C:\d""#.to_owned();
        assert_eq!(
            shell_target(&Launch::Command {
                exe: r"C:\tc\TOTALCMD64.EXE".into(),
                parameters: Some(parameters.clone()),
            })
            .unwrap(),
            (r"C:\tc\TOTALCMD64.EXE".to_owned(), Some(parameters))
        );
    }

    #[test]
    fn an_empty_target_or_command_is_refused() {
        for target in [
            Launch::Command {
                exe: "  ".into(),
                parameters: None,
            },
            Launch::File(String::new()),
            Launch::App(" ".into()),
        ] {
            let error = shell_target(&target).unwrap_err();
            assert_eq!(error.kind(), io::ErrorKind::InvalidInput, "{target:?}");
        }
    }
}
