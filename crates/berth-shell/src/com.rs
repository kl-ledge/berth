//! A thread's membership of a COM apartment, joined for as long as a guard lives, and the
//! strings COM hands over to be freed.
//!
//! It does not create threads, nor run a message loop for a single-threaded apartment: a
//! thread that joins an STA here only makes blocking calls on objects it creates itself.

use std::string::FromUtf16Error;

use windows::core::PWSTR;
use windows::Win32::System::Com::{
    CoInitializeEx, CoTaskMemFree, CoUninitialize, COINIT, COINIT_APARTMENTTHREADED,
    COINIT_DISABLE_OLE1DDE, COINIT_MULTITHREADED,
};

/// Reads `text`, then frees it with `CoTaskMemFree`, as the shell functions that return a
/// string the caller owns require (`GetDisplayName`, `SHGetKnownFolderPath`).
///
/// # Errors
/// When `text` is not valid UTF-16; it is freed all the same.
///
/// # Safety
/// `text` must be a NUL-terminated string allocated with `CoTaskMemAlloc`, owned by the
/// caller and not used after this call.
pub(crate) unsafe fn take_pwstr(text: PWSTR) -> Result<String, FromUtf16Error> {
    // SAFETY: the caller guarantees a live NUL-terminated string, read once here then
    // freed once.
    unsafe {
        let read = text.to_string();
        CoTaskMemFree(Some(text.0 as *const _));
        read
    }
}

/// The apartment the calling thread joined; it leaves it when dropped.
pub(crate) struct Apartment {
    joined: bool,
}

impl Apartment {
    /// Joins the multithreaded apartment. A thread already in an STA stays there: COM is
    /// ready for it all the same.
    pub(crate) fn mta() -> Apartment {
        Apartment::join(COINIT_MULTITHREADED)
    }

    /// Makes this thread a single-threaded apartment, the model shell folders and the
    /// extensions they load expect, without OLE1 DDE, as `ShellExecuteEx` asks.
    /// Source: <https://learn.microsoft.com/windows/win32/api/combaseapi/nf-combaseapi-coinitializeex#remarks>
    /// Source: <https://learn.microsoft.com/windows/win32/api/shellapi/nf-shellapi-shellexecuteexw>
    pub(crate) fn sta() -> Apartment {
        Apartment::join(COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE)
    }

    /// Whether COM was ready for this thread before the call (`RPC_E_CHANGED_MODE`) or was
    /// joined by it.
    fn join(model: COINIT) -> Apartment {
        // SAFETY: no pointers. S_OK and S_FALSE both count once and are balanced in `drop`;
        // RPC_E_CHANGED_MODE (the thread is already in the other model, so COM is ready) is
        // not balanced.
        let joined = unsafe { CoInitializeEx(None, model) }.is_ok();
        Apartment { joined }
    }
}

impl Drop for Apartment {
    fn drop(&mut self) {
        if self.joined {
            // SAFETY: balances the successful CoInitializeEx of `join` on this thread.
            unsafe { CoUninitialize() };
        }
    }
}
