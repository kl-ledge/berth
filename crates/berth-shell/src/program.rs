//! Starts a program that cannot outlive Berth: it is created inside a job of its own, whose
//! only handle Berth holds. However Berth ends, Windows closes that handle and ends every
//! process of the job.
//!
//! What a program asks another service to start (WMI, the task scheduler) is not in its job.
//!
//! Sources: <https://learn.microsoft.com/windows/win32/procthread/job-objects>,
//! <https://learn.microsoft.com/windows/win32/api/processthreadsapi/nf-processthreadsapi-updateprocthreadattribute>

use std::ffi::{c_void, OsStr, OsString};
use std::fs::File;
use std::io;
use std::os::windows::ffi::{OsStrExt, OsStringExt};
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use std::path::{Path, PathBuf};
use std::time::Duration;

use windows::core::{PCWSTR, PWSTR};
use windows::Win32::Foundation::{
    SetHandleInformation, HANDLE, HANDLE_FLAG_INHERIT, WAIT_FAILED, WAIT_OBJECT_0,
};
use windows::Win32::Security::{
    GetTokenInformation, TokenElevationType, TokenElevationTypeFull, TOKEN_ELEVATION_TYPE,
    TOKEN_QUERY,
};
use windows::Win32::System::JobObjects::{
    CreateJobObjectW, JobObjectExtendedLimitInformation, SetInformationJobObject,
    TerminateJobObject, JOBOBJECT_EXTENDED_LIMIT_INFORMATION,
    JOB_OBJECT_LIMIT_DIE_ON_UNHANDLED_EXCEPTION, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
};
use windows::Win32::System::Pipes::CreatePipe;
use windows::Win32::System::SystemInformation::GetSystemDirectoryW;
use windows::Win32::System::Threading::{
    CreateProcessW, DeleteProcThreadAttributeList, GetCurrentProcess, GetExitCodeProcess,
    InitializeProcThreadAttributeList, OpenProcessToken, UpdateProcThreadAttribute,
    WaitForSingleObject, CREATE_NO_WINDOW, EXTENDED_STARTUPINFO_PRESENT,
    LPPROC_THREAD_ATTRIBUTE_LIST, PROCESS_INFORMATION, PROC_THREAD_ATTRIBUTE_HANDLE_LIST,
    PROC_THREAD_ATTRIBUTE_JOB_LIST, STARTF_USESTDHANDLES, STARTUPINFOEXW,
};

use crate::spawn::launching;

mod command_line;

/// A program under way. Dropping it ends it, with all it started.
#[derive(Debug)]
pub struct Program {
    process: OwnedHandle,
    /// Its only handle, not inheritable: closing it ends the processes of the job.
    job: OwnedHandle,
}

/// Berth's ends of a program's pipes.
#[derive(Debug)]
pub struct Pipes {
    /// What the program reads; dropping it tells the program that nothing more comes.
    pub input: File,
    /// What the program writes.
    pub output: File,
    /// What the program writes on its error output.
    pub errors: File,
}

impl Program {
    /// Starts `exe` with `args`, in `folder` and without a window. It inherits its three
    /// pipes and no other handle.
    ///
    /// # Errors
    /// When Windows refuses any step, and for a path or an argument that holds a NUL. No
    /// process is left then.
    pub fn start(exe: &Path, args: &[OsString], folder: &Path) -> io::Result<(Self, Pipes)> {
        let name = terminated(exe.as_os_str())?;
        let current = terminated(folder.as_os_str())?;
        let mut line = Vec::new();
        for argument in std::iter::once(exe.as_os_str()).chain(args.iter().map(OsString::as_ref)) {
            let units = terminated(argument)?;
            command_line::push(&mut line, &units[..units.len() - 1]);
        }
        line.push(0);

        let job = new_job()?;
        // Until the ends that can be inherited are closed: no other child of Berth gets them.
        let launching = launching();
        let input = pipe(End::Read)?;
        let output = pipe(End::Write)?;
        let errors = pipe(End::Write)?;
        let inherited = [&input, &output, &errors].map(|pipe| handle(&pipe.child));
        let jobs = [handle(&job)];
        let mut attributes = Attributes::new(2)?;
        attributes.set(PROC_THREAD_ATTRIBUTE_HANDLE_LIST, &inherited)?;
        // Before its first instruction, with no moment where it runs outside of the job.
        attributes.set(PROC_THREAD_ATTRIBUTE_JOB_LIST, &jobs)?;

        let mut startup = STARTUPINFOEXW::default();
        startup.StartupInfo.cb = size_u32::<STARTUPINFOEXW>();
        startup.StartupInfo.dwFlags = STARTF_USESTDHANDLES;
        [
            startup.StartupInfo.hStdInput,
            startup.StartupInfo.hStdOutput,
            startup.StartupInfo.hStdError,
        ] = inherited;
        startup.lpAttributeList = attributes.list();
        let mut started = PROCESS_INFORMATION::default();
        // SAFETY: every pointer is to a live value of this frame, the texts end with a NUL and
        // `line` is writable; `cb` and the flag announce the extended structure, whose list
        // and the values it points to outlive the call.
        unsafe {
            CreateProcessW(
                PCWSTR(name.as_ptr()),
                Some(PWSTR(line.as_mut_ptr())),
                None,
                None,
                true,
                CREATE_NO_WINDOW | EXTENDED_STARTUPINFO_PRESENT,
                None,
                PCWSTR(current.as_ptr()),
                (&raw const startup).cast(),
                &raw mut started,
            )?;
        }
        // SAFETY: the call succeeded: both handles are new and this is their only owner.
        let (process, _thread) = unsafe {
            (
                OwnedHandle::from_raw_handle(started.hProcess.0),
                OwnedHandle::from_raw_handle(started.hThread.0),
            )
        };
        let pipes = Pipes {
            input: input.own.into(),
            output: output.own.into(),
            errors: errors.own.into(),
        };
        // The child holds the only others now: its pipes end when it does.
        drop((input.child, output.child, errors.child));
        drop(launching);
        Ok((Self { process, job }, pipes))
    }

    /// Waits for the program itself to end, `limit` at most, then ends what it left behind:
    /// its pipes would stay open with it.
    ///
    /// # Errors
    /// When Windows cannot wait or tell the exit code.
    ///
    /// # Returns
    /// Its exit code, or `None` when it still runs.
    pub fn wait(&self, limit: Duration) -> io::Result<Option<u32>> {
        // Below `INFINITE`, which is `u32::MAX`.
        let limit =
            u32::try_from(limit.as_millis()).map_or(u32::MAX - 1, |ms| ms.min(u32::MAX - 1));
        // SAFETY: a live handle, with the right to wait on it.
        let waited = unsafe { WaitForSingleObject(handle(&self.process), limit) };
        if waited == WAIT_FAILED {
            return Err(io::Error::last_os_error());
        }
        if waited != WAIT_OBJECT_0 {
            return Ok(None);
        }
        let mut code = 0;
        // SAFETY: a live handle and a valid out-pointer.
        unsafe { GetExitCodeProcess(handle(&self.process), &raw mut code)? };
        self.kill()?;
        Ok(Some(code))
    }

    /// Ends the program and all it started, without waiting for them to be gone.
    ///
    /// # Errors
    /// When Windows refuses.
    pub fn kill(&self) -> io::Result<()> {
        // SAFETY: a live job handle, with every right.
        unsafe { TerminateJobObject(handle(&self.job), 1)? };
        Ok(())
    }
}

/// A job that ends its processes with its last handle, lets none leave it, and shows no
/// error box when one of them crashes.
fn new_job() -> io::Result<OwnedHandle> {
    // SAFETY: no attributes and no name; the new handle has no other owner.
    let job = unsafe { OwnedHandle::from_raw_handle(CreateJobObjectW(None, PCWSTR::null())?.0) };
    let mut limits = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
    limits.BasicLimitInformation.LimitFlags =
        JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE | JOB_OBJECT_LIMIT_DIE_ON_UNHANDLED_EXCEPTION;
    // SAFETY: `limits` is the structure of this class and is read for its own length.
    unsafe {
        SetInformationJobObject(
            handle(&job),
            JobObjectExtendedLimitInformation,
            (&raw const limits).cast(),
            size_u32::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>(),
        )?;
    }
    Ok(job)
}

/// The end of a pipe the program gets.
#[derive(Clone, Copy, PartialEq, Eq)]
enum End {
    Read,
    Write,
}

/// Both ends of a pipe; only the program's can be inherited.
struct Pipe {
    child: OwnedHandle,
    own: OwnedHandle,
}

fn pipe(childs: End) -> io::Result<Pipe> {
    let (mut read, mut write) = (HANDLE::default(), HANDLE::default());
    // SAFETY: valid out-pointers; the new handles, not inheritable, have no other owner.
    let (read, write) = unsafe {
        CreatePipe(&raw mut read, &raw mut write, None, 0)?;
        (
            OwnedHandle::from_raw_handle(read.0),
            OwnedHandle::from_raw_handle(write.0),
        )
    };
    let (child, own) = match childs {
        End::Read => (read, write),
        End::Write => (write, read),
    };
    // SAFETY: a live handle.
    unsafe { SetHandleInformation(handle(&child), HANDLE_FLAG_INHERIT.0, HANDLE_FLAG_INHERIT)? };
    Ok(Pipe { child, own })
}

/// The attributes given to `CreateProcessW`. `'a` keeps the values set alive as long as the
/// list, which only points to them.
struct Attributes<'a> {
    /// In words, for the alignment of the pointers Windows keeps there.
    memory: Vec<usize>,
    values: std::marker::PhantomData<&'a [HANDLE]>,
}

impl<'a> Attributes<'a> {
    fn new(count: u32) -> io::Result<Self> {
        let mut size = 0;
        // SAFETY: without a list, it only writes the size needed, and fails as documented.
        let _ = unsafe { InitializeProcThreadAttributeList(None, count, None, &raw mut size) };
        let mut memory = vec![0usize; size.div_ceil(size_of::<usize>())];
        let list = LPPROC_THREAD_ATTRIBUTE_LIST(memory.as_mut_ptr().cast());
        // SAFETY: `memory` is writable for `size` bytes. On failure it is no list to delete.
        unsafe { InitializeProcThreadAttributeList(Some(list), count, None, &raw mut size)? };
        Ok(Self {
            memory,
            values: std::marker::PhantomData,
        })
    }

    fn list(&mut self) -> LPPROC_THREAD_ATTRIBUTE_LIST {
        LPPROC_THREAD_ATTRIBUTE_LIST(self.memory.as_mut_ptr().cast())
    }

    fn set(&mut self, attribute: u32, handles: &'a [HANDLE]) -> io::Result<()> {
        // SAFETY: a list with room left, and a value that outlives it (`'a`).
        unsafe {
            UpdateProcThreadAttribute(
                self.list(),
                0,
                attribute as usize,
                Some(handles.as_ptr().cast::<c_void>()),
                size_of_val(handles),
                None,
                None,
            )?;
        }
        Ok(())
    }
}

impl Drop for Attributes<'_> {
    fn drop(&mut self) {
        // SAFETY: the list was initialized by `new` and is deleted once.
        unsafe { DeleteProcThreadAttributeList(self.list()) };
    }
}

/// The file `name` (`node.exe`) in the first folder of `PATH` that has it. Only whole paths
/// count: Windows would also look in the current folder, where a widget could put its own.
pub fn find_on_path(name: &str) -> Option<PathBuf> {
    find_in(&std::env::var_os("PATH")?, name)
}

fn find_in(path: &OsStr, name: &str) -> Option<PathBuf> {
    // Not followed: the Store's `python.exe` is a link that only Windows can start.
    let is_file = |file: &PathBuf| file.symlink_metadata().is_ok_and(|found| !found.is_dir());
    std::env::split_paths(path)
        .filter(|folder| folder.is_absolute())
        .map(|folder| folder.join(name))
        .find(is_file)
}

/// Windows PowerShell, in the system folder and not through `PATH`.
pub fn powershell() -> PathBuf {
    system_dir().join(r"WindowsPowerShell\v1.0\powershell.exe")
}

/// The system folder.
/// Source: <https://learn.microsoft.com/windows/win32/api/sysinfoapi/nf-sysinfoapi-getsystemdirectoryw>
fn system_dir() -> PathBuf {
    let mut buffer = [0u16; 260];
    // SAFETY: `buffer` is writable for its length, which the binding passes.
    let len = unsafe { GetSystemDirectoryW(Some(&mut buffer)) } as usize;
    match buffer.get(..len) {
        Some(dir) if len > 0 => OsString::from_wide(dir).into(),
        _ => PathBuf::from(r"C:\Windows\System32"),
    }
}

/// Whether Berth was started as administrator on purpose, which every program it starts then
/// would be too. Not so where UAC is off: there is no other way to run then.
/// Source: <https://learn.microsoft.com/windows/win32/api/winnt/ne-winnt-token_elevation_type>
///
/// # Errors
/// When Windows does not say.
pub fn is_elevated() -> io::Result<bool> {
    let mut token = HANDLE::default();
    // SAFETY: the pseudo handle of this process and a valid out-pointer; the new handle has
    // no other owner.
    let token = unsafe {
        OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &raw mut token)?;
        OwnedHandle::from_raw_handle(token.0)
    };
    let mut elevation = TOKEN_ELEVATION_TYPE::default();
    let mut written = 0;
    // SAFETY: `elevation` is the structure of this class, writable for the length given.
    unsafe {
        GetTokenInformation(
            handle(&token),
            TokenElevationType,
            Some((&raw mut elevation).cast()),
            size_u32::<TOKEN_ELEVATION_TYPE>(),
            &raw mut written,
        )?;
    }
    Ok(elevation == TokenElevationTypeFull)
}

fn handle(owned: &OwnedHandle) -> HANDLE {
    HANDLE(owned.as_raw_handle())
}

/// `text` in UTF-16 with its final NUL; an error when it holds one already.
fn terminated(text: &OsStr) -> io::Result<Vec<u16>> {
    let mut units: Vec<u16> = text.encode_wide().collect();
    if units.contains(&0) {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    units.push(0);
    Ok(units)
}

/// The size of `T`, as Windows wants it: these structures hold a few words.
#[allow(clippy::cast_possible_truncation)]
const fn size_u32<T>() -> u32 {
    size_of::<T>() as u32
}

#[cfg(test)]
mod tests;
