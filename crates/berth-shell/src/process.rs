//! Process identity: a process id plus its creation time, which, unlike the id alone,
//! Windows never hands to another process.
//!
//! Also reads a process's executable path. Reads only; it never ends or signals a process.

use std::io;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use windows::core::PWSTR;
use windows::Win32::Foundation::{
    CloseHandle, ERROR_INVALID_PARAMETER, FILETIME, HANDLE, HWND, WAIT_FAILED, WAIT_OBJECT_0,
};
use windows::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W, TH32CS_SNAPPROCESS,
};
use windows::Win32::System::Threading::{
    GetCurrentProcess, GetProcessTimes, OpenProcess, QueryFullProcessImageNameW,
    WaitForSingleObject, INFINITE, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION,
    PROCESS_SYNCHRONIZE,
};
use windows::Win32::UI::WindowsAndMessaging::GetWindowThreadProcessId;

/// One process, for as long as the machine runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProcessStamp {
    /// Process id.
    pub pid: u32,
    /// Creation time, in 100 ns units since 1601 (`FILETIME`).
    pub created: u64,
}

/// What Windows says about a process id at one moment.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Seen {
    /// No running process has this id.
    Gone,
    /// A process with this id runs, created at `created`.
    Running {
        /// Its creation time (`FILETIME`).
        created: u64,
    },
    /// Windows would not say (access denied or another error).
    Unknown,
}

/// The stamp of the calling process.
///
/// # Errors
/// Fails when Windows does not report the process times.
pub fn current_process() -> io::Result<ProcessStamp> {
    // SAFETY: the pseudo handle of the current process needs no closing.
    let created = creation_time(unsafe { GetCurrentProcess() })?;
    Ok(ProcessStamp {
        pid: std::process::id(),
        created,
    })
}

/// Looks up `pid` now. A process that has exited but whose handle someone still holds
/// counts as gone.
pub fn seen(pid: u32) -> Seen {
    match Opened::open(pid) {
        Ok(Some(process)) => process.seen(),
        Ok(None) => Seen::Gone,
        Err(_) => Seen::Unknown,
    }
}

/// Full path of the executable of process `pid`; `None` when Windows does not say (the
/// process is gone, or protected).
pub(crate) fn image_path(pid: u32) -> Option<String> {
    // Query rights only: SYNCHRONIZE, which `Opened` asks for, is refused for more processes.
    // SAFETY: plain call; the handle is closed below.
    let process = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) }.ok()?;
    let path = opened_image_path(process);
    // SAFETY: opened above, closed once.
    let _ = unsafe { CloseHandle(process) };
    path
}

/// Full path of the executable of `process`, a live handle opened with the right to query.
pub(crate) fn opened_image_path(process: HANDLE) -> Option<String> {
    let mut path = [0u16; 1024];
    let mut len = path.len() as u32;
    // SAFETY: `path` is writable for `len` units; the call sets `len` to the units written.
    let read = unsafe {
        QueryFullProcessImageNameW(
            process,
            PROCESS_NAME_WIN32,
            PWSTR(path.as_mut_ptr()),
            &mut len,
        )
    };
    read.ok()?;
    Some(String::from_utf16_lossy(&path[..len as usize]))
}

/// Folder of the executable of the first running process whose file name equals
/// `exe_name`, ignoring case; `None` when no such process runs. A process Windows will not
/// describe (access denied, exited meanwhile) is skipped. Read only: it takes a snapshot
/// of the process list and opens processes with the query right only.
pub fn process_dir(exe_name: &str) -> Option<PathBuf> {
    // SAFETY: plain call; the snapshot handle is owned by `Snapshot` and closed once.
    let snapshot = Snapshot(unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) }.ok()?);
    let mut entry = PROCESSENTRY32W {
        dwSize: std::mem::size_of::<PROCESSENTRY32W>() as u32,
        ..Default::default()
    };
    // SAFETY: `snapshot.0` is valid and `entry` has its `dwSize` set.
    let mut more = unsafe { Process32FirstW(snapshot.0, &mut entry) }.is_ok();
    while more {
        let len = entry
            .szExeFile
            .iter()
            .position(|&c| c == 0)
            .unwrap_or(entry.szExeFile.len());
        let name = String::from_utf16_lossy(&entry.szExeFile[..len]);
        if name.eq_ignore_ascii_case(exe_name) {
            let dir = image_path(entry.th32ProcessID)
                .and_then(|path| PathBuf::from(path).parent().map(PathBuf::from));
            if dir.is_some() {
                return dir;
            }
        }
        // SAFETY: as above; the call overwrites `entry` with the next process.
        more = unsafe { Process32NextW(snapshot.0, &mut entry) }.is_ok();
    }
    None
}

/// A Toolhelp snapshot handle closed on drop.
struct Snapshot(HANDLE);

impl Drop for Snapshot {
    fn drop(&mut self) {
        // SAFETY: the handle came from CreateToolhelp32Snapshot and is closed only here.
        let _ = unsafe { CloseHandle(self.0) };
    }
}

/// Process id of the owner of `window` (a raw `HWND`); `None` when the window is gone.
///
/// One `GetWindowThreadProcessId`. It does not open the process.
pub(crate) fn window_pid(window: isize) -> Option<u32> {
    let mut pid = 0u32;
    // SAFETY: `pid` is a valid out-pointer; a stale handle leaves it at 0.
    // https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-getwindowthreadprocessid
    unsafe { GetWindowThreadProcessId(HWND(window as *mut _), Some(&mut pid)) };
    (pid != 0).then_some(pid)
}

/// Full path of the executable of the process that owns `window` (a raw `HWND`); `None`
/// when the window is gone or Windows does not say.
pub(crate) fn window_image_path(window: isize) -> Option<String> {
    window_pid(window).and_then(image_path)
}

/// How waiting on a process ended.
#[derive(Debug)]
pub enum Waited {
    /// The process ran and has now exited.
    Exited,
    /// It was gone before the wait started (its id now names nothing, or another
    /// process).
    AlreadyGone,
    /// Windows would not let the process be watched; whether it still runs is unknown.
    Failed(io::Error),
}

/// Blocks until the process `stamp` ends. Waits on a handle, not on the id: an open
/// handle keeps naming the same process even if its id is reused.
pub fn wait_for_exit(stamp: ProcessStamp) -> Waited {
    let process = match Opened::open(stamp.pid) {
        Ok(Some(process)) => process,
        Ok(None) => return Waited::AlreadyGone,
        Err(e) => return Waited::Failed(e),
    };
    match creation_time(process.0) {
        Ok(created) if created != stamp.created => return Waited::AlreadyGone,
        Ok(_) => {}
        Err(e) => return Waited::Failed(e),
    }
    // SAFETY: `process.0` is a valid handle opened with SYNCHRONIZE.
    match unsafe { WaitForSingleObject(process.0, INFINITE) } {
        WAIT_OBJECT_0 => Waited::Exited,
        WAIT_FAILED => Waited::Failed(io::Error::last_os_error()),
        other => Waited::Failed(io::Error::other(format!("wait returned {}", other.0))),
    }
}

/// A process handle closed on drop.
struct Opened(HANDLE);

impl Opened {
    /// `Ok(None)` when no process has this id: OpenProcess then fails with
    /// ERROR_INVALID_PARAMETER. Any other failure is an error.
    /// Source: <https://learn.microsoft.com/windows/win32/api/processthreadsapi/nf-processthreadsapi-openprocess>
    fn open(pid: u32) -> io::Result<Option<Opened>> {
        // SAFETY: plain call; the returned handle is owned by `Opened` and closed once.
        match unsafe {
            OpenProcess(
                PROCESS_SYNCHRONIZE | PROCESS_QUERY_LIMITED_INFORMATION,
                false,
                pid,
            )
        } {
            Ok(handle) => Ok(Some(Opened(handle))),
            Err(e) if e.code() == ERROR_INVALID_PARAMETER.to_hresult() => Ok(None),
            Err(e) => Err(e.into()),
        }
    }

    fn seen(&self) -> Seen {
        // SAFETY: valid handle opened with SYNCHRONIZE; a zero timeout only polls.
        if unsafe { WaitForSingleObject(self.0, 0) } == WAIT_OBJECT_0 {
            return Seen::Gone;
        }
        match creation_time(self.0) {
            Ok(created) => Seen::Running { created },
            Err(_) => Seen::Unknown,
        }
    }
}

impl Drop for Opened {
    fn drop(&mut self) {
        // SAFETY: the handle came from OpenProcess and is closed only here.
        let _ = unsafe { CloseHandle(self.0) };
    }
}

/// When `process`, a live handle opened with the right to query, was created (`FILETIME`).
pub(crate) fn creation_time(process: HANDLE) -> io::Result<u64> {
    let (mut created, mut exited, mut kernel, mut user) = Default::default();
    // SAFETY: `process` is valid with query rights; the four FILETIMEs live on this frame.
    unsafe { GetProcessTimes(process, &mut created, &mut exited, &mut kernel, &mut user)? };
    let FILETIME {
        dwLowDateTime: low,
        dwHighDateTime: high,
    } = created;
    Ok((u64::from(high) << 32) | u64::from(low))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn this_process_is_seen_running_with_its_own_creation_time() {
        let me = current_process().unwrap();
        assert_eq!(me.pid, std::process::id());
        assert_eq!(
            seen(me.pid),
            Seen::Running {
                created: me.created
            }
        );
    }

    #[test]
    fn the_image_path_of_this_process_is_its_executable() {
        let exe = std::env::current_exe().unwrap();
        let path = image_path(std::process::id()).unwrap();
        assert!(path.eq_ignore_ascii_case(&exe.to_string_lossy()), "{path}");
    }

    #[test]
    fn process_dir_finds_the_running_test_binary() {
        let exe = std::env::current_exe().unwrap();
        let name = exe.file_name().unwrap().to_string_lossy().into_owned();
        let dir = process_dir(&name).unwrap();
        assert!(
            dir.to_string_lossy()
                .eq_ignore_ascii_case(&exe.parent().unwrap().to_string_lossy()),
            "{dir:?}"
        );
    }

    #[test]
    fn process_dir_of_an_unknown_name_is_none() {
        assert_eq!(process_dir("no-such-berth-process.exe"), None);
    }

    #[test]
    fn an_ended_process_is_gone() {
        let mut child = std::process::Command::new("cmd")
            .args(["/C", "exit 0"])
            .spawn()
            .unwrap();
        let pid = child.id();
        child.wait().unwrap();
        // The Child still holds a handle, so the id names an exited process.
        assert_eq!(seen(pid), Seen::Gone);
    }
}
