//! Which windows belong to the same application as a window, for the « Fenêtre » menu.
//!
//! An application may run several processes: File Explorer opens folders in separate
//! explorer.exe processes (integration bench 2), browsers do the same. So the menu groups
//! by executable path, as the bar names the application, and by process only when the
//! path cannot be read. Pure, apart from the path reader passed in.

use std::collections::HashMap;

/// The windows the menu lists: those of one process, or of every process of one executable.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Group {
    /// The process with this id.
    Process(u32),
    /// Every process running the executable at this path.
    Executable(String),
}

/// Whether two executable paths name the same file; an empty path names none. Windows
/// paths ignore case.
pub(super) fn same_executable(a: &str, b: &str) -> bool {
    !a.is_empty() && a.eq_ignore_ascii_case(b)
}

impl Group {
    /// Whether process `pid` belongs to the group; `path_of` reads a process's executable
    /// path, once per process thanks to `seen`.
    pub(super) fn holds(
        &self,
        pid: u32,
        seen: &mut HashMap<u32, bool>,
        path_of: impl FnOnce(u32) -> Option<String>,
    ) -> bool {
        match self {
            Group::Process(own) => pid == *own,
            Group::Executable(path) => *seen
                .entry(pid)
                .or_insert_with(|| path_of(pid).is_some_and(|p| same_executable(&p, path))),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn executable_paths_match_without_case() {
        assert!(same_executable(
            r"C:\Windows\explorer.exe",
            r"c:\windows\EXPLORER.EXE"
        ));
        assert!(!same_executable(
            r"C:\Windows\explorer.exe",
            r"C:\Apps\Code.exe"
        ));
        assert!(!same_executable("", ""));
    }

    #[test]
    fn an_executable_groups_every_process_running_it() {
        let group = Group::Executable(r"C:\Windows\explorer.exe".into());
        let mut seen = HashMap::new();
        assert!(group.holds(10, &mut seen, |_| Some(r"C:\WINDOWS\explorer.exe".into())));
        assert!(!group.holds(11, &mut seen, |_| Some(r"C:\Apps\Code.exe".into())));
        assert!(!group.holds(12, &mut seen, |_| None));
        // Read once per process.
        assert!(group.holds(10, &mut seen, |_| panic!("read again")));
    }

    #[test]
    fn a_process_groups_its_own_windows_only() {
        let group = Group::Process(10);
        let mut seen = HashMap::new();
        assert!(group.holds(10, &mut seen, |_| panic!("no path needed")));
        assert!(!group.holds(11, &mut seen, |_| panic!("no path needed")));
    }
}
