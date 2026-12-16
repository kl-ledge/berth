//! A low-level keyboard hook on a thread of its own: every key event of the session, and
//! the caller's verdict on each, to let it through or keep it.
//!
//! The system calls a `WH_KEYBOARD_LL` hook by sending a message to the thread that
//! installed it, so one thread installs it, pumps messages and unhooks.
//! Source: <https://learn.microsoft.com/windows/win32/winmsg/lowlevelkeyboardproc>
//!
//! The hook must answer within `LowLevelHooksTimeout` (milliseconds, under
//! `HKEY_CURRENT_USER\Control Panel\Desktop`; at most 1000 since Windows 10 version 1709).
//! Past it, Windows 7 and later remove the hook silently, and nothing tells the
//! application. Same source. So the caller only gives a verdict here; any work goes to
//! another thread.
//!
//! A crash leaves no hook behind: a low-level hook has thread affinity and disappears with
//! the thread that installed it.
//! Source: <https://devblogs.microsoft.com/oldnewthing/20150514-00/?p=45601>
//!
//! It knows no shortcut: what a key means is the caller's business.

use std::cell::RefCell;
use std::io;
use std::sync::mpsc;
use std::thread::{self, JoinHandle};

use windows::Win32::Foundation::{HINSTANCE, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYBD_EVENT_FLAGS,
    KEYEVENTF_KEYUP, VIRTUAL_KEY, VK_CONTROL, VK_LMENU, VK_LWIN, VK_MENU, VK_RMENU, VK_RWIN,
    VK_SHIFT,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, PeekMessageW, PostThreadMessageW, SetWindowsHookExW, UnhookWindowsHookEx,
    HC_ACTION, HHOOK, KBDLLHOOKSTRUCT, LLKHF_INJECTED, LLKHF_UP, MSG, PM_NOREMOVE, WH_KEYBOARD_LL,
    WM_QUIT,
};

use crate::hidden_window::pump;
use crate::log::log_line;

/// The modifiers held when a key event happens.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Modifiers {
    /// Either Windows key.
    pub win: bool,
    /// Either Shift.
    pub shift: bool,
    /// Either Ctrl.
    pub ctrl: bool,
    /// Either Alt: the left one, AltGr, or both.
    pub alt: bool,
    /// The left Alt (`VK_LMENU`) only.
    pub left_alt: bool,
    /// The right Alt (`VK_RMENU`), which is AltGr on a layout that has one. Windows
    /// reports AltGr as a left Ctrl plus this key, so `ctrl` is also set then.
    pub right_alt: bool,
}

/// One key event, as the hook sees it before any application.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeyEvent {
    /// The virtual-key code, such as `0x25` for the left arrow.
    /// Source: <https://learn.microsoft.com/windows/win32/inputdev/virtual-key-codes>
    pub key: u16,
    /// The key is released (`LLKHF_UP`), else pressed or repeated.
    pub up: bool,
    /// The event was injected by a program, Berth included (`LLKHF_INJECTED`).
    /// Source: <https://learn.microsoft.com/windows/win32/api/winuser/ns-winuser-kbdllhookstruct>
    pub injected: bool,
    /// The modifiers held before this event: for a modifier's own event, its state before
    /// it changes.
    pub modifiers: Modifiers,
}

/// The caller's verdict on a key event.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyAnswer {
    /// Let it through to the next hook and the application.
    Pass,
    /// Keep it from every other hook and application.
    Swallow,
    /// Send [`NEUTRAL_KEY`] down and up, then let the event through. For the release of a
    /// Win key whose combination was swallowed: Windows opens Start on a Win press and
    /// release with no other key between, and the neutral key is that other key.
    PassAfterNeutralKey,
}

/// The neutral key: a virtual-key code Microsoft lists as unassigned, so pressing it has
/// no effect. The design is AutoHotkey's `#MenuMaskKey`, which suggests `vkE8`: Windows
/// opens a menu on a Win press and release with no keypress between, so a mask key is
/// sent as that keypress and the real release still goes through.
/// Sources: <https://learn.microsoft.com/windows/win32/inputdev/virtual-key-codes>,
/// <https://www.autohotkey.com/docs/v1/lib/_MenuMaskKey.htm>
pub const NEUTRAL_KEY: u16 = 0xE8;

type Callback = Box<dyn FnMut(KeyEvent) -> KeyAnswer>;

thread_local! {
    static CALLBACK: RefCell<Option<Callback>> = const { RefCell::new(None) };
}

/// The installed hook; it is removed and its thread ends when dropped.
pub struct KeyboardHook {
    thread_id: u32,
    thread: Option<JoinHandle<()>>,
}

impl KeyboardHook {
    /// Installs the hook on a thread of its own and calls `on_key` on that thread for
    /// every key event of the session, injected ones included, to decide its fate.
    ///
    /// `on_key` must answer fast, well within `LowLevelHooksTimeout`, or Windows removes
    /// the hook without a word (see the module's documentation): it decides, and hands
    /// any work to another thread. Do not drop the value from inside `on_key`: `Drop`
    /// joins the hook thread, which would then wait for itself.
    ///
    /// # Errors
    /// Fails when the thread cannot be created or Windows refuses the hook.
    ///
    /// # Panics
    /// A panic inside `on_key` cannot unwind through Windows' callbacks and aborts the
    /// process.
    pub fn start(
        on_key: impl FnMut(KeyEvent) -> KeyAnswer + Send + 'static,
    ) -> io::Result<KeyboardHook> {
        let (ready, started) = mpsc::channel();
        let thread = thread::Builder::new()
            .name("berth-shell-keyboard".into())
            .spawn(move || listen(Box::new(on_key), ready))?;
        match started.recv() {
            Ok(Ok(thread_id)) => Ok(KeyboardHook {
                thread_id,
                thread: Some(thread),
            }),
            Ok(Err(error)) => {
                let _ = thread.join();
                Err(error)
            }
            Err(_) => {
                let _ = thread.join();
                Err(io::Error::other("keyboard hook thread ended early"))
            }
        }
    }
}

impl Drop for KeyboardHook {
    fn drop(&mut self) {
        // As in `MoveSizeHook`: the thread made its queue before reporting ready, WM_QUIT
        // ends `pump`, and a refused post leaves the thread running, detached, rather
        // than hang on a join.
        // Source: <https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-postthreadmessagew>
        // SAFETY: posting a message carries no pointer.
        let posted = unsafe { PostThreadMessageW(self.thread_id, WM_QUIT, WPARAM(0), LPARAM(0)) };
        match (posted, self.thread.take()) {
            (Ok(()), Some(thread)) => {
                let _ = thread.join();
            }
            (Err(error), _) => log_line(&format!(
                "keyboard hook: cannot stop the hook thread, left running: {error}"
            )),
            (Ok(()), None) => {}
        }
    }
}

/// The hook installed by the hook thread; unhooked when dropped, on that thread.
struct Hook(HHOOK);

impl Drop for Hook {
    fn drop(&mut self) {
        // SAFETY: the hook was returned by SetWindowsHookExW and is unhooked once.
        let _ = unsafe { UnhookWindowsHookEx(self.0) };
    }
}

/// Body of the hook thread: make the queue, hook, report, pump until `WM_QUIT`.
fn listen(on_key: Callback, ready: mpsc::Sender<io::Result<u32>>) {
    CALLBACK.set(Some(on_key));
    // A thread gets its message queue at its first call to a User function; PeekMessageW
    // makes it now, so that PostThreadMessageW from `Drop` cannot fail for want of one.
    // Source: <https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-postthreadmessagew>
    let mut msg = MSG::default();
    // SAFETY: `msg` is a valid MSG owned by this frame; nothing is removed.
    let _ = unsafe { PeekMessageW(&mut msg, None, 0, 0, PM_NOREMOVE) };
    let hook = match install() {
        Ok(hook) => hook,
        Err(error) => {
            let _ = ready.send(Err(error));
            return;
        }
    };
    // SAFETY: GetCurrentThreadId has no preconditions.
    let _ = ready.send(Ok(unsafe { GetCurrentThreadId() }));
    pump();
    drop(hook);
    // Drops the caller's closure, and whatever it holds, as soon as the hook is gone.
    drop(CALLBACK.take());
}

/// Installs the hook for every thread of the desktop. A global hook names the module of
/// its procedure, here this executable's.
/// Source: <https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-setwindowshookexw>
fn install() -> io::Result<Hook> {
    // SAFETY: a null name asks for this executable's module, which lives as long as the
    // process; no pointer is kept.
    let module = unsafe { GetModuleHandleW(None) }.map_err(io::Error::other)?;
    let module = Some(HINSTANCE(module.0));
    // SAFETY: `on_key_event` matches HOOKPROC and lives for the whole program.
    let hook = unsafe { SetWindowsHookExW(WH_KEYBOARD_LL, Some(on_key_event), module, 0) };
    hook.map(Hook).map_err(io::Error::other)
}

/// The modifiers held now. Inside the hook, `GetAsyncKeyState` lags only for the key of
/// the event being decided, which is never one of the others: for the event of a modifier
/// itself (`VK_LMENU`, `VK_RMENU`), the state read is the one before the event, as
/// [`KeyEvent::modifiers`] promises. The hook receives the sided key codes, so the left Alt
/// and AltGr are told apart by `VK_LMENU` and `VK_RMENU`, not by the generic `VK_MENU`.
/// Source: <https://learn.microsoft.com/windows/win32/winmsg/lowlevelkeyboardproc> and
/// <https://learn.microsoft.com/windows/win32/api/winuser/ns-winuser-kbdllhookstruct>
fn modifiers() -> Modifiers {
    // SAFETY: GetAsyncKeyState takes a key code by value; the high bit says it is down.
    let held = |key: VIRTUAL_KEY| unsafe { GetAsyncKeyState(i32::from(key.0)) } < 0;
    Modifiers {
        win: held(VK_LWIN) || held(VK_RWIN),
        shift: held(VK_SHIFT),
        ctrl: held(VK_CONTROL),
        alt: held(VK_MENU),
        left_alt: held(VK_LMENU),
        right_alt: held(VK_RMENU),
    }
}

/// Sends [`NEUTRAL_KEY`] down then up in one `SendInput` call, whose events no other
/// input comes between. It comes back to this hook marked injected.
/// Source: <https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-sendinput>
fn send_neutral_key() {
    let key = |flags: KEYBD_EVENT_FLAGS| INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: VIRTUAL_KEY(NEUTRAL_KEY),
                wScan: 0,
                dwFlags: flags,
                time: 0,
                dwExtraInfo: 0,
            },
        },
    };
    let inputs = [key(KEYBD_EVENT_FLAGS(0)), key(KEYEVENTF_KEYUP)];
    // SAFETY: `inputs` is a valid slice of keyboard INPUTs and the size is INPUT's.
    let sent = unsafe { SendInput(&inputs, std::mem::size_of::<INPUT>() as i32) };
    // A refusal by UIPI (an elevated window in front) is not reported here; Start may then
    // open, and nothing else goes wrong.
    if sent as usize != inputs.len() {
        log_line("keyboard hook: the neutral key was not sent");
    }
}

/// The caller's answer for `event`; [`KeyAnswer::Pass`] when the callback is missing or
/// already running (never re-entered).
fn answer(event: KeyEvent) -> KeyAnswer {
    CALLBACK.with(|cell| match cell.try_borrow_mut() {
        Ok(mut callback) => callback.as_mut().map_or(KeyAnswer::Pass, |f| f(event)),
        Err(_) => KeyAnswer::Pass,
    })
}

/// # Safety
/// Called by Windows on the hook thread, through its message loop, with `lparam` pointing
/// to a `KBDLLHOOKSTRUCT` when `code` is `HC_ACTION`.
unsafe extern "system" fn on_key_event(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code == HC_ACTION as i32 {
        // SAFETY: for HC_ACTION, `lparam` points to a KBDLLHOOKSTRUCT valid for the call.
        let info = unsafe { &*(lparam.0 as *const KBDLLHOOKSTRUCT) };
        let event = KeyEvent {
            key: info.vkCode as u16,
            up: info.flags.contains(LLKHF_UP),
            injected: info.flags.contains(LLKHF_INJECTED),
            modifiers: modifiers(),
        };
        match answer(event) {
            // A nonzero return keeps the event from the rest of the chain and the window.
            // Source: <https://learn.microsoft.com/windows/win32/winmsg/lowlevelkeyboardproc>
            KeyAnswer::Swallow => return LRESULT(1),
            KeyAnswer::PassAfterNeutralKey => send_neutral_key(),
            KeyAnswer::Pass => {}
        }
    }
    // SAFETY: forwards the arguments Windows gave us unchanged.
    unsafe { CallNextHookEx(None, code, wparam, lparam) }
}
