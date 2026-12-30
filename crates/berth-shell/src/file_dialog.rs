//! Windows' own dialog to choose a file.
//!
//! It gives back a path and opens nothing: reading the file is the caller's.

use std::io;
use std::path::PathBuf;
use std::thread;

use windows::core::{HRESULT, HSTRING, PCWSTR};
use windows::Win32::Foundation::{ERROR_CANCELLED, HWND};
use windows::Win32::System::Com::{CoCreateInstance, CLSCTX_INPROC_SERVER};
use windows::Win32::UI::Shell::Common::COMDLG_FILTERSPEC;
use windows::Win32::UI::Shell::{
    FileOpenDialog, IFileOpenDialog, FOS_FILEMUSTEXIST, FOS_FORCEFILESYSTEM, FOS_NOCHANGEDIR,
    SIGDN_FILESYSPATH,
};

use crate::com::{take_pwstr, Apartment};
use crate::desktop_layer::WindowHandle;

/// Asks the person for one existing file, in a dialog titled `title` that belongs to
/// `owner`, which takes no input meanwhile. Only the files matching `pattern` (`*.zip`) are
/// listed, under the name `kind`. `None` when the person cancels.
///
/// Blocks until the dialog closes; call it off the main thread. Any thread may call it: the
/// dialog runs on a COM single-threaded apartment of its own.
///
/// # Errors
/// When the thread cannot start or Windows cannot open the dialog.
pub fn pick_file(
    owner: WindowHandle,
    title: &str,
    kind: &str,
    pattern: &str,
) -> io::Result<Option<PathBuf>> {
    let [title, kind, pattern] = [title, kind, pattern].map(HSTRING::from);
    // The dialog loads shell extensions, which need a single-threaded apartment, and pumps
    // messages while it is open: neither may be asked of the caller's thread.
    // Source: <https://learn.microsoft.com/windows/win32/shell/common-file-dialog>
    thread::Builder::new()
        .name("berth-file-dialog".into())
        .spawn(move || ask(owner, &title, &kind, &pattern))?
        .join()
        .map_err(|_| io::Error::other("the file dialog ended without an answer"))?
}

fn ask(
    owner: WindowHandle,
    title: &HSTRING,
    kind: &HSTRING,
    pattern: &HSTRING,
) -> io::Result<Option<PathBuf>> {
    // Left last: the interfaces below are released before it.
    let _com = Apartment::sta();
    let filter = [COMDLG_FILTERSPEC {
        pszName: PCWSTR(kind.as_ptr()),
        pszSpec: PCWSTR(pattern.as_ptr()),
    }];
    // SAFETY: COM is ready on this thread, which alone uses the interfaces. The strings are
    // NUL-terminated and outlive the calls. A window gone meanwhile only makes `Show` fail.
    unsafe {
        let dialog: IFileOpenDialog =
            CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER)?;
        let options = dialog.GetOptions()?;
        dialog.SetOptions(options | FOS_FORCEFILESYSTEM | FOS_FILEMUSTEXIST | FOS_NOCHANGEDIR)?;
        dialog.SetFileTypes(&filter)?;
        dialog.SetTitle(title)?;
        if let Err(e) = dialog.Show(Some(HWND(owner.0 as *mut _))) {
            return if is_cancel(e.code()) {
                Ok(None)
            } else {
                Err(e.into())
            };
        }
        let path = dialog.GetResult()?.GetDisplayName(SIGDN_FILESYSPATH)?;
        let path = take_pwstr(path).map_err(io::Error::other)?;
        Ok(Some(path.into()))
    }
}

/// Whether `code` is what `Show` answers when the person closes the dialog.
/// Source: <https://learn.microsoft.com/windows/win32/api/shobjidl_core/nf-shobjidl_core-imodalwindow-show>
fn is_cancel(code: HRESULT) -> bool {
    code == ERROR_CANCELLED.to_hresult()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_person_closing_it_is_a_cancel() {
        assert!(is_cancel(HRESULT(0x8007_04C7_u32 as i32)));
        assert!(!is_cancel(HRESULT(0x8007_0578_u32 as i32)));
        assert!(!is_cancel(HRESULT(0)));
    }
}
