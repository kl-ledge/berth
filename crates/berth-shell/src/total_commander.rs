//! Finding Total Commander: its install folder from the registry, else under Program Files.

use windows::core::{w, PCWSTR};
use windows::Win32::System::Registry::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE};

use crate::registry;

const KEY: PCWSTR = w!("Software\\Ghisler\\Total Commander");
const INSTALL_DIR: PCWSTR = w!("InstallDir");

/// The path of Total Commander's executable: the install folder its setup records (current
/// user, then machine), else `%ProgramFiles%\totalcmd`; `None` when none holds an executable.
pub fn total_commander_exe() -> Option<String> {
    let exists = |path: &str| std::path::Path::new(path).is_file();
    [HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE]
        .into_iter()
        .filter_map(|root| registry::string(root, KEY, INSTALL_DIR))
        .find_map(|dir| exe_in(&dir, &exists))
        .or_else(|| {
            let program_files = std::env::var("ProgramFiles").ok()?;
            exe_in(&format!(r"{program_files}\totalcmd"), &exists)
        })
}

/// The executable in `dir`: `TOTALCMD64.EXE` first, then `TOTALCMD.EXE`.
fn exe_in(dir: &str, exists: &dyn Fn(&str) -> bool) -> Option<String> {
    let dir = dir.trim_end_matches('\\');
    ["TOTALCMD64.EXE", "TOTALCMD.EXE"]
        .into_iter()
        .map(|name| format!(r"{dir}\{name}"))
        .find(|path| exists(path))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prefers_the_64_bit_exe() {
        let both = |p: &str| p == r"C:\tc\TOTALCMD64.EXE" || p == r"C:\tc\TOTALCMD.EXE";
        assert_eq!(
            exe_in(r"C:\tc", &both).as_deref(),
            Some(r"C:\tc\TOTALCMD64.EXE")
        );
        let only_32 = |p: &str| p == r"C:\tc\TOTALCMD.EXE";
        assert_eq!(
            exe_in(r"C:\tc", &only_32).as_deref(),
            Some(r"C:\tc\TOTALCMD.EXE")
        );
    }

    #[test]
    fn trailing_backslash_in_install_dir() {
        let any = |_: &str| true;
        assert_eq!(
            exe_in(r"C:\tc\", &any).as_deref(),
            Some(r"C:\tc\TOTALCMD64.EXE")
        );
    }

    #[test]
    fn none_when_neither_exists() {
        assert_eq!(exe_in(r"C:\tc", &|_| false), None);
    }
}
