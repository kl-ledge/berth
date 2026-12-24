//! Finding Hold: the folder its installer records for the current user, else its default one.

use windows::core::{w, PCWSTR};
use windows::Win32::System::Registry::HKEY_CURRENT_USER;

use crate::registry;

/// Written by Hold's installer (Tauri's NSIS one, for the current user).
const KEY: PCWSTR = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Hold");
const INSTALL_DIR: PCWSTR = w!("InstallLocation");

/// The path of Hold's executable: in the install folder its setup records, else in
/// `%LOCALAPPDATA%\Hold`; `None` when neither holds it.
pub fn hold_exe() -> Option<String> {
    let exists = |path: &str| std::path::Path::new(path).is_file();
    registry::string(HKEY_CURRENT_USER, KEY, INSTALL_DIR)
        .and_then(|dir| exe_in(&dir, &exists))
        .or_else(|| {
            let local = std::env::var("LOCALAPPDATA").ok()?;
            exe_in(&format!(r"{local}\Hold"), &exists)
        })
}

/// `hold.exe` in `dir`, which the installer writes between quotes.
fn exe_in(dir: &str, exists: &dyn Fn(&str) -> bool) -> Option<String> {
    let dir = dir.trim().trim_matches('"').trim_end_matches('\\');
    let exe = format!(r"{dir}\hold.exe");
    exists(&exe).then_some(exe)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_quotes_and_the_last_backslash_go() {
        let there = |p: &str| p == r"C:\Users\moi\Hold\hold.exe";
        for dir in [
            r"C:\Users\moi\Hold",
            r#""C:\Users\moi\Hold""#,
            r#""C:\Users\moi\Hold\""#,
        ] {
            assert_eq!(
                exe_in(dir, &there).as_deref(),
                Some(r"C:\Users\moi\Hold\hold.exe"),
                "{dir}"
            );
        }
    }

    /// On a PC with Hold: `cargo test -p berth-shell -- --ignored finds_the_installed_hold`.
    #[test]
    #[ignore = "needs Hold installed"]
    fn finds_the_installed_hold() {
        let recorded = registry::string(HKEY_CURRENT_USER, KEY, INSTALL_DIR).expect("recorded");
        assert_eq!(hold_exe(), exe_in(&recorded, &|_| true));
    }

    #[test]
    fn none_when_it_is_not_there() {
        assert_eq!(exe_in(r"C:\h", &|_| false), None);
    }
}
