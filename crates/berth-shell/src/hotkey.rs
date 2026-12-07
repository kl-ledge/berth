//! Global Alt+Space hotkey.
//!
//! One thread owns a message-only window, registers the hotkey for it and calls back at
//! each press. A hotkey belongs to the thread that registered it, and its `WM_HOTKEY`
//! messages reach that thread's queue only, so registration, message loop and
//! unregistration all happen on that one thread.
//! Source: <https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-registerhotkey>
//!
//! It installs no keyboard hook and knows no other shortcut: what a press does is the
//! caller's business.

use std::cell::RefCell;
use std::fmt;
use std::sync::mpsc;
use std::thread::{self, JoinHandle};

use windows::core::h;
use windows::Win32::Foundation::{ERROR_HOTKEY_ALREADY_REGISTERED, HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    RegisterHotKey, UnregisterHotKey, MOD_ALT, MOD_NOREPEAT, VK_SPACE,
};
use windows::Win32::UI::WindowsAndMessaging::{
    DefWindowProcW, DestroyWindow, PostMessageW, PostQuitMessage, WM_CLOSE, WM_DESTROY, WM_HOTKEY,
};

use crate::hidden_window::{self, pump};

/// Identifier of the one hotkey, unique within the thread's window.
const HOTKEY_ID: i32 = 1;

/// Why a hotkey, or a whole [`crate::HotkeySet`], could not be registered.
#[derive(Debug, Clone, PartialEq)]
pub enum HotkeyError {
    /// Another application, or another registration of this process, already holds
    /// Alt+Space (`ERROR_HOTKEY_ALREADY_REGISTERED`).
    Taken,
    /// Any other failure, such as a thread or window that cannot be created, with the
    /// system's message.
    Failed(String),
}

impl fmt::Display for HotkeyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            HotkeyError::Taken => write!(f, "Alt+Space is already taken by another application"),
            HotkeyError::Failed(message) => write!(f, "cannot register a hotkey: {message}"),
        }
    }
}

impl std::error::Error for HotkeyError {}

/// A registered Alt+Space hotkey; it is released and its thread ends when dropped.
pub struct Hotkey {
    window: isize,
    thread: Option<JoinHandle<()>>,
}

type Callback = Box<dyn Fn()>;

thread_local! {
    static CALLBACK: RefCell<Option<Callback>> = const { RefCell::new(None) };
}

impl Hotkey {
    /// Registers Alt+Space (`MOD_ALT | MOD_NOREPEAT`, `VK_SPACE`) on its own thread and
    /// calls `on_press` on that thread at each press.
    ///
    /// Do not drop the value from inside `on_press`: `Drop` joins the hotkey thread, which
    /// would then wait for itself.
    ///
    /// # Errors
    /// [`HotkeyError::Taken`] when the combination is already registered by anyone;
    /// [`HotkeyError::Failed`] when the thread, its window or the registration fails
    /// otherwise.
    ///
    /// # Panics
    /// A panic inside `on_press` cannot unwind through Windows' callbacks and aborts the
    /// process.
    pub fn alt_space(on_press: impl Fn() + Send + 'static) -> Result<Hotkey, HotkeyError> {
        let (ready, started) = mpsc::channel();
        let thread = thread::Builder::new()
            .name("berth-shell-hotkey".into())
            .spawn(move || listen(Box::new(on_press), ready))
            .map_err(|error| HotkeyError::Failed(error.to_string()))?;
        match started.recv() {
            Ok(Ok(window)) => Ok(Hotkey {
                window,
                thread: Some(thread),
            }),
            Ok(Err(error)) => {
                let _ = thread.join();
                Err(error)
            }
            Err(_) => {
                let _ = thread.join();
                Err(HotkeyError::Failed("hotkey thread ended early".into()))
            }
        }
    }
}

impl Drop for Hotkey {
    fn drop(&mut self) {
        // SAFETY: posting to a window handle has no memory effect; if the window is
        // already gone the call fails and the thread has ended anyway.
        let _ = unsafe {
            PostMessageW(
                Some(HWND(self.window as *mut _)),
                WM_CLOSE,
                WPARAM(0),
                LPARAM(0),
            )
        };
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

/// Body of the hotkey thread: create the window, register, report, pump until WM_CLOSE.
fn listen(on_press: Callback, ready: mpsc::Sender<Result<isize, HotkeyError>>) {
    CALLBACK.set(Some(on_press));
    // WM_HOTKEY goes to the window the hotkey is registered for: a message-only window,
    // which needs no broadcast.
    let window = match hidden_window::message_only(
        h!("BerthShellHotkey"),
        h!("Berth hotkey"),
        Some(window_proc),
    ) {
        Ok(window) => window,
        Err(error) => {
            let _ = ready.send(Err(HotkeyError::Failed(error.to_string())));
            return;
        }
    };
    // SAFETY: `window` was created on this thread; the hotkey is bound to this thread and
    // released in WM_DESTROY below.
    let registered = unsafe {
        RegisterHotKey(
            Some(window),
            HOTKEY_ID,
            MOD_ALT | MOD_NOREPEAT,
            u32::from(VK_SPACE.0),
        )
    };
    if let Err(error) = registered {
        let taken = error.code() == ERROR_HOTKEY_ALREADY_REGISTERED.to_hresult();
        // SAFETY: `window` was created on this thread and is not used afterwards.
        let _ = unsafe { DestroyWindow(window) };
        let _ = ready.send(Err(if taken {
            HotkeyError::Taken
        } else {
            HotkeyError::Failed(error.to_string())
        }));
        return;
    }
    let _ = ready.send(Ok(window.0 as isize));
    pump();
}

/// # Safety
/// Called by Windows on the hotkey thread for the window made in [`listen`].
unsafe extern "system" fn window_proc(
    window: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_HOTKEY if wparam.0 == HOTKEY_ID as usize => CALLBACK.with_borrow(|callback| {
            if let Some(callback) = callback {
                callback();
            }
        }),
        WM_DESTROY => {
            // SAFETY: `window` is this thread's, still alive during WM_DESTROY; ending the
            // message loop involves no memory.
            unsafe {
                let _ = UnregisterHotKey(Some(window), HOTKEY_ID);
                PostQuitMessage(0);
            }
        }
        // SAFETY: forwards the arguments Windows gave us unchanged; DefWindowProcW
        // answers WM_CLOSE by destroying the window.
        _ => return unsafe { DefWindowProcW(window, msg, wparam, lparam) },
    }
    LRESULT(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    // The hotkey is system-wide and cargo runs tests in parallel.
    static LOCK: Mutex<()> = Mutex::new(());

    #[test]
    fn taken_hotkey_is_reported() {
        let _guard = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let first = Hotkey::alt_space(|| {});
        // Either Berth's first registration succeeded and a second one is refused as taken,
        // or another application already holds Alt+Space on this machine.
        let second = Hotkey::alt_space(|| {});
        assert!(matches!(second, Err(HotkeyError::Taken)));
        drop(first);
    }

    #[test]
    fn dropping_frees_the_hotkey() {
        let _guard = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        if let Ok(h) = Hotkey::alt_space(|| {}) {
            drop(h);
            assert!(Hotkey::alt_space(|| {}).is_ok());
        }
    }
}
