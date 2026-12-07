//! Which running window belongs to an entry of the Applications folder, decided on values
//! already read from Windows. Pure: it reads nothing itself.
//!
//! When the answer is uncertain it is "no window", so that the caller launches the entry as
//! it would have anyway, rather than bring forward a window of another application.

/// What identifies an entry of the Applications folder among running windows.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub(crate) struct AppIdentity {
    /// Its application user model id, when it has one.
    pub aumid: Option<String>,
    /// The executable its shortcut starts, when the shortcut starts nothing but it.
    pub target: Option<String>,
}

/// What identifies the application of a running window.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub(crate) struct WindowIdentity {
    /// The window's application user model id, else its process's.
    pub aumid: Option<String>,
    /// Full path of the executable of the window's process.
    pub image: Option<String>,
}

/// How a top-level window looks, as far as choosing it goes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct Shape {
    /// Visible (a minimized window still is).
    pub visible: bool,
    /// Owned by another window: a dialog or a palette.
    pub owned: bool,
    /// A tool window (`WS_EX_TOOLWINDOW`), which has no taskbar button.
    pub tool: bool,
    /// Hidden by DWM: on another virtual desktop, or a suspended Store application.
    pub cloaked: bool,
    /// Has a title.
    pub titled: bool,
    /// A window of the shell itself: the desktop or a taskbar ([`is_shell_class`]).
    pub shell: bool,
}

/// AUMID of « Explorateur de fichiers », which every folder window carries too.
const EXPLORER_AUMID: &str = "Microsoft.Windows.Explorer";

/// The identity of the Applications folder entry `id`, from the properties its shell item
/// gives: its AUMID, and the target path and arguments of its shortcut.
///
/// « Explorateur de fichiers » has none: Explorer hosts the desktop and every folder
/// window, none of which is the one it asks for, and launching it opens a new folder
/// window, which is what the user expects.
///
/// Without an AUMID property, an id holding `!` is a packaged application's AUMID
/// (`<family name>!<app id>`). The target counts only when it is an executable started
/// without arguments: a shortcut with arguments (a browser profile, a script run by a
/// host) shares its executable with windows that are not its own.
pub(crate) fn identity(
    id: &str,
    aumid: Option<String>,
    target: Option<String>,
    arguments: Option<String>,
) -> AppIdentity {
    let aumid = non_empty(aumid).or_else(|| id.contains('!').then(|| id.to_owned()));
    let plain = non_empty(arguments).is_none();
    let target = non_empty(target).filter(|t| plain && t.to_ascii_lowercase().ends_with(".exe"));
    let explorer = aumid
        .as_deref()
        .is_some_and(|a| a.eq_ignore_ascii_case(EXPLORER_AUMID))
        || target.as_deref().is_some_and(is_explorer);
    if explorer {
        return AppIdentity::default();
    }
    AppIdentity { aumid, target }
}

/// Whether a window of this shape is one the user would expect to come forward: a
/// visible, unowned, titled top-level window that is not a tool window, that DWM shows
/// and that is not the shell's own. This is the set the taskbar gives a button to.
pub(crate) fn is_candidate(shape: Shape) -> bool {
    shape.visible && !shape.owned && !shape.tool && !shape.cloaked && shape.titled && !shape.shell
}

/// Whether a window class is the shell's own: the desktop (`Progman`, `WorkerW`) or a
/// taskbar (`Shell_TrayWnd`, `Shell_SecondaryTrayWnd`). Explorer hosts them; they pass
/// every other test of [`is_candidate`] but are no application's window.
pub(crate) fn is_shell_class(class: &str) -> bool {
    crate::fullscreen::is_desktop_class(class)
        || matches!(class, "Shell_TrayWnd" | "Shell_SecondaryTrayWnd")
}

/// Whether `window` belongs to `app`. Two AUMIDs must be equal; otherwise the window's
/// executable must be the shortcut's target.
pub(crate) fn matches(app: &AppIdentity, window: &WindowIdentity) -> bool {
    if let (Some(app), Some(window)) = (&app.aumid, &window.aumid) {
        return app.eq_ignore_ascii_case(window);
    }
    match (&app.target, &window.image) {
        (Some(target), Some(image)) => same_path(target, image),
        _ => false,
    }
}

fn is_explorer(path: &str) -> bool {
    let name = path.rsplit(['\\', '/']).next().unwrap_or(path);
    name.eq_ignore_ascii_case("explorer.exe")
}

fn same_path(a: &str, b: &str) -> bool {
    let norm = |p: &str| p.replace('/', "\\").to_lowercase();
    norm(a) == norm(b)
}

fn non_empty(text: Option<String>) -> Option<String> {
    text.filter(|t| !t.trim().is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;

    const CALC: &str = "Microsoft.WindowsCalculator_8wekyb3d8bbwe!App";
    const NOTEPAD: &str = r"C:\Program Files\Notepad++\notepad++.exe";

    fn app(aumid: Option<&str>, target: Option<&str>) -> AppIdentity {
        AppIdentity {
            aumid: aumid.map(str::to_owned),
            target: target.map(str::to_owned),
        }
    }

    fn window(aumid: Option<&str>, image: Option<&str>) -> WindowIdentity {
        WindowIdentity {
            aumid: aumid.map(str::to_owned),
            image: image.map(str::to_owned),
        }
    }

    fn some(text: &str) -> Option<String> {
        Some(text.to_owned())
    }

    #[test]
    fn a_packaged_id_is_its_own_aumid() {
        assert_eq!(identity(CALC, None, None, None), app(Some(CALC), None));
    }

    #[test]
    fn the_aumid_property_wins_over_the_id() {
        let id = r"{6D809377-6AF0-444B-8957-A3773F02200E}\Google\Chrome\Application\chrome.exe";
        assert_eq!(
            identity(id, some("Chrome"), None, None).aumid,
            some("Chrome")
        );
    }

    #[test]
    fn a_shortcut_id_has_no_aumid_but_its_target() {
        let id = r"{6D809377-6AF0-444B-8957-A3773F02200E}\Notepad++\notepad++.exe";
        assert_eq!(
            identity(id, None, some(NOTEPAD), None),
            app(None, Some(NOTEPAD))
        );
    }

    #[test]
    fn a_shortcut_with_arguments_has_no_target() {
        let id = r"{...}\chrome.exe";
        let got = identity(
            id,
            None,
            some(r"C:\chrome.exe"),
            some("--profile-directory=Work"),
        );
        assert_eq!(got, app(None, None));
        // Blank arguments are no arguments.
        assert_eq!(
            identity(id, None, some(NOTEPAD), some("  ")).target,
            some(NOTEPAD)
        );
    }

    #[test]
    fn a_target_that_is_not_an_executable_does_not_count() {
        let got = identity("x", None, some(r"C:\Docs\manual.pdf"), None);
        assert_eq!(got.target, None);
        assert_eq!(identity("x", some(""), some(" "), None), app(None, None));
    }

    #[test]
    fn aumids_match_whatever_their_case() {
        assert!(matches(
            &app(Some(CALC), None),
            &window(Some(&CALC.to_lowercase()), None)
        ));
        assert!(!matches(
            &app(Some(CALC), None),
            &window(Some("Microsoft.WindowsNotepad_8wekyb3d8bbwe!App"), None)
        ));
    }

    #[test]
    fn two_aumids_that_differ_never_match_on_the_path() {
        // A second browser profile: same executable, its own AUMID.
        let chrome = r"C:\Chrome\chrome.exe";
        assert!(!matches(
            &app(Some("Chrome"), Some(chrome)),
            &window(Some("Chrome.Profile2"), Some(chrome))
        ));
    }

    #[test]
    fn a_shortcut_matches_the_process_it_starts() {
        let upper = NOTEPAD.to_uppercase().replace('\\', "/");
        assert!(matches(
            &app(None, Some(NOTEPAD)),
            &window(None, Some(&upper))
        ));
        assert!(matches(
            &app(Some("N++"), Some(NOTEPAD)),
            &window(None, Some(NOTEPAD))
        ));
        assert!(!matches(
            &app(None, Some(NOTEPAD)),
            &window(None, Some(r"C:\other.exe"))
        ));
    }

    #[test]
    fn without_anything_to_compare_nothing_matches() {
        assert!(!matches(
            &app(Some(CALC), None),
            &window(None, Some(NOTEPAD))
        ));
        assert!(!matches(&app(None, Some(NOTEPAD)), &window(None, None)));
        assert!(!matches(&app(None, None), &window(None, Some(NOTEPAD))));
    }

    #[test]
    fn only_a_taskbar_window_is_a_candidate() {
        let plain = Shape {
            visible: true,
            titled: true,
            ..Shape::default()
        };
        assert!(is_candidate(plain));
        assert!(!is_candidate(Shape {
            visible: false,
            ..plain
        }));
        assert!(!is_candidate(Shape {
            owned: true,
            ..plain
        }));
        assert!(!is_candidate(Shape {
            tool: true,
            ..plain
        }));
        assert!(!is_candidate(Shape {
            cloaked: true,
            ..plain
        }));
        assert!(!is_candidate(Shape {
            titled: false,
            ..plain
        }));
    }

    #[test]
    fn a_shell_window_is_never_a_candidate() {
        for class in [
            "Progman",
            "WorkerW",
            "Shell_TrayWnd",
            "Shell_SecondaryTrayWnd",
        ] {
            assert!(is_shell_class(class), "{class}");
        }
        assert!(!is_shell_class("CabinetWClass"));
        assert!(!is_shell_class("Chrome_WidgetWin_1"));
        let desktop = Shape {
            visible: true,
            titled: true,
            shell: true,
            ..Shape::default()
        };
        assert!(!is_candidate(desktop));
    }

    #[test]
    fn file_explorer_has_no_identity() {
        // « Explorateur de fichiers »: every folder window carries its AUMID and runs its
        // executable, yet none is the window it asks for; launching opens a new one.
        let explorer = r"C:\Windows\explorer.exe";
        assert_eq!(
            identity(EXPLORER_AUMID, some(EXPLORER_AUMID), some(explorer), None),
            AppIdentity::default()
        );
        assert_eq!(
            identity("x", some("microsoft.windows.explorer"), None, None),
            AppIdentity::default()
        );
        assert_eq!(
            identity("x", None, some(r"C:\WINDOWS\Explorer.EXE"), None),
            AppIdentity::default()
        );
        // Only that file name: another executable ending in it keeps its target.
        let other = r"C:\Tools\notexplorer.exe";
        assert_eq!(
            identity("x", None, some(other), None),
            app(None, Some(other))
        );
    }
}
