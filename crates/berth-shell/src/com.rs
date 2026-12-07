//! COM joined for the length of one call, by any thread: the MTA for the shell's property
//! store and image APIs, a single-threaded apartment for `ShellExecuteEx`.
//!
//! It does not run a message loop: a call that needs one in an STA must not wait on it.

use windows::Win32::System::Com::{
    CoInitializeEx, CoUninitialize, COINIT, COINIT_APARTMENTTHREADED, COINIT_DISABLE_OLE1DDE,
    COINIT_MULTITHREADED,
};

/// COM on this thread until dropped, unless the thread had already joined it.
pub(crate) struct Com {
    joined: bool,
}

impl Com {
    /// Joins the MTA, unless this thread already joined COM.
    pub(crate) fn mta() -> Com {
        Com::join(COINIT_MULTITHREADED)
    }

    /// Joins a single-threaded apartment without OLE1 DDE, as `ShellExecuteEx` asks, unless
    /// this thread already joined COM (in the MTA, the call then runs there).
    /// Source: <https://learn.microsoft.com/windows/win32/api/shellapi/nf-shellapi-shellexecuteexw>
    pub(crate) fn sta() -> Com {
        Com::join(COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE)
    }

    fn join(mode: COINIT) -> Com {
        // SAFETY: no pointers. S_OK and S_FALSE both count once and are balanced in `drop`;
        // RPC_E_CHANGED_MODE (the thread is in the other apartment, so COM is ready) is not
        // balanced.
        let joined = unsafe { CoInitializeEx(None, mode) }.is_ok();
        Com { joined }
    }
}

impl Drop for Com {
    fn drop(&mut self) {
        if self.joined {
            // SAFETY: balances the successful CoInitializeEx of `join` on this thread.
            unsafe { CoUninitialize() };
        }
    }
}
