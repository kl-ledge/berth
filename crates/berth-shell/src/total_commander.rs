//! Finding Total Commander: its install folder from the registry, else under Program Files.

use windows::core::{w, PCWSTR};
use windows::Win32::System::Registry::{
    RegGetValueW, HKEY, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, RRF_RT_REG_SZ,
};

const KEY: PCWSTR = w!("Software\\Ghisler\\Total Commander");
const INSTALL_DIR: PCWSTR = w!("InstallDir");

/// The path of Total Commander's executable: the install folder its setup records (current
/// user, then machine), else `%ProgramFiles%\totalcmd`; `None` when none holds an executable.
pub fn total_commander_exe() -> Option<String> {
    let exists = |path: &str| std::path::Path::new(path).is_file();
    [HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE]
        .into_iter()
        .filter_map(install_dir)
        .find_map(|dir| exe_in(&dir, &exists))
        .or_else(|| {
            let program_files = std::env::var("ProgramFiles").ok()?;
            exe_in(&format!(r"{program_files}\totalcmd"), &exists)
        })
}

/// `InstallDir` under `root`, with environment variables expanded; `None` when missing.
fn install_dir(root: HKEY) -> Option<String> {
    let mut size = 0u32;
    // First call: the size in bytes, terminator included.
    // Source: <https://learn.microsoft.com/windows/win32/api/winreg/nf-winreg-reggetvaluew#remarks>
    // SAFETY: `size` lives across the call; no data buffer is given, so only the size is
    // written. The strings are static. RRF_RT_REG_SZ also expands REG_EXPAND_SZ.
    unsafe {
        RegGetValueW(
            root,
            KEY,
            INSTALL_DIR,
            RRF_RT_REG_SZ,
            None,
            None,
            Some(&mut size),
        )
    }
    .ok()
    .ok()?;
    let mut buffer = vec![0u16; (size as usize).div_ceil(2).max(1)];
    let mut size = (buffer.len() * 2) as u32;
    // SAFETY: `buffer` holds `size` bytes and lives across the call; `size` is its capacity
    // in bytes and receives the length written. The strings are static.
    unsafe {
        RegGetValueW(
            root,
            KEY,
            INSTALL_DIR,
            RRF_RT_REG_SZ,
            None,
            Some(buffer.as_mut_ptr().cast()),
            Some(&mut size),
        )
    }
    .ok()
    .ok()?;
    // The size counts the terminating NUL.
    let len = buffer.iter().position(|&c| c == 0).unwrap_or(buffer.len());
    let dir = String::from_utf16_lossy(&buffer[..len]);
    (!dir.trim().is_empty()).then_some(dir)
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
