//! A set of global hotkeys on one thread, for window placement.
//!
//! One thread owns a message-only window, registers every chord for it and calls back
//! with the chord's index at each press. A hotkey belongs to the thread that registered
//! it, and its `WM_HOTKEY` messages reach that thread's queue only, so registration,
//! message loop and unregistration all happen on that one thread.
//! Source: <https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-registerhotkey>
//!
//! It knows no chord of its own and decides nothing about a press: the caller does.
//! Each chord Windows refuses, another application's included, gets one line in the run
//! log with its error; registering it again and being refused the same way adds none.
//! Alt+Space keeps its own thread in [`crate::Hotkey`].

use std::cell::RefCell;
use std::sync::{mpsc, Mutex};
use std::thread::{self, JoinHandle};

use windows::core::h;
use windows::Win32::Foundation::{ERROR_HOTKEY_ALREADY_REGISTERED, HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    RegisterHotKey, UnregisterHotKey, HOT_KEY_MODIFIERS, MOD_ALT, MOD_CONTROL, MOD_NOREPEAT,
    MOD_SHIFT, MOD_WIN,
};
use windows::Win32::UI::WindowsAndMessaging::{
    DefWindowProcW, PostMessageW, PostQuitMessage, WM_CLOSE, WM_DESTROY, WM_HOTKEY,
};

use crate::hidden_window::{self, pump};
use crate::log::log_line;
use crate::HotkeyError;

/// A key combination: modifiers and a virtual-key code.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Chord {
    /// Ctrl is held (`MOD_CONTROL`).
    pub ctrl: bool,
    /// Alt is held (`MOD_ALT`).
    pub alt: bool,
    /// Shift is held (`MOD_SHIFT`).
    pub shift: bool,
    /// A Windows key is held (`MOD_WIN`). Shortcuts with the Windows key are reserved for
    /// the operating system, which may refuse them.
    /// Source: <https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-registerhotkey>
    pub win: bool,
    /// The virtual-key code, such as `0x25` for the left arrow.
    /// Source: <https://learn.microsoft.com/windows/win32/inputdev/virtual-key-codes>
    pub key: u16,
}

/// Registered hotkeys; all are released and their thread ends when dropped.
pub struct HotkeySet {
    window: isize,
    thread: Option<JoinHandle<()>>,
}

type Callback = Box<dyn Fn(usize)>;

thread_local! {
    static CALLBACK: RefCell<Option<Callback>> = const { RefCell::new(None) };
    static COUNT: RefCell<usize> = const { RefCell::new(0) };
}

/// What the hotkey thread reports once it has registered: its window and the taken
/// chords' indices.
type Started = Result<(isize, Vec<usize>), HotkeyError>;

impl HotkeySet {
    /// Registers each chord (with `MOD_NOREPEAT`) on a thread of its own, and calls
    /// `on_press` on that thread with the chord's index in `chords` at each press.
    ///
    /// Also returns the indices of the chords that could not be registered, mostly because
    /// another application holds them; the others work. Each refusal is written to the run
    /// log once per process, however often it is registered again.
    ///
    /// Do not drop the set from inside `on_press`: `Drop` joins the hotkey thread, which
    /// would then wait for itself.
    ///
    /// # Errors
    /// [`HotkeyError::Failed`] when the thread or its window cannot be created.
    ///
    /// # Panics
    /// A panic inside `on_press` cannot unwind through Windows' callbacks and aborts the
    /// process.
    pub fn register(
        chords: Vec<Chord>,
        on_press: impl Fn(usize) + Send + 'static,
    ) -> Result<(HotkeySet, Vec<usize>), HotkeyError> {
        let (ready, started) = mpsc::channel();
        let thread = thread::Builder::new()
            .name("berth-shell-hotkeys".into())
            .spawn(move || listen(chords, Box::new(on_press), ready))
            .map_err(|error| HotkeyError::Failed(error.to_string()))?;
        match started.recv() {
            Ok(Ok((window, taken))) => Ok((
                HotkeySet {
                    window,
                    thread: Some(thread),
                },
                taken,
            )),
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

impl Drop for HotkeySet {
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

/// The `RegisterHotKey` modifiers of `chord`, always with `MOD_NOREPEAT`: holding the
/// keys down presses once.
fn modifiers(chord: Chord) -> HOT_KEY_MODIFIERS {
    [
        (chord.ctrl, MOD_CONTROL),
        (chord.alt, MOD_ALT),
        (chord.shift, MOD_SHIFT),
        (chord.win, MOD_WIN),
    ]
    .into_iter()
    .filter(|(held, _)| *held)
    .fold(MOD_NOREPEAT, |all, (_, flag)| all | flag)
}

/// Body of the hotkey thread: create the window, register, report, pump until WM_CLOSE.
fn listen(chords: Vec<Chord>, on_press: Callback, ready: mpsc::Sender<Started>) {
    CALLBACK.set(Some(on_press));
    COUNT.set(chords.len());
    // WM_HOTKEY goes to the window the hotkeys are registered for: a message-only window,
    // which needs no broadcast.
    let window = match hidden_window::message_only(
        h!("BerthShellHotkeys"),
        h!("Berth hotkeys"),
        Some(window_proc),
    ) {
        Ok(window) => window,
        Err(error) => {
            let _ = ready.send(Err(HotkeyError::Failed(error.to_string())));
            return;
        }
    };
    let mut taken = Vec::new();
    for (index, chord) in chords.into_iter().enumerate() {
        // SAFETY: `window` was created on this thread; the hotkey is bound to this thread
        // and released in WM_DESTROY below.
        let registered = unsafe {
            RegisterHotKey(
                Some(window),
                hotkey_id(index),
                modifiers(chord),
                u32::from(chord.key),
            )
        };
        let outcome = registered
            .as_ref()
            .map(|_| ())
            .map_err(|error| error.code().0);
        let new = LOGGED
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .note(chord, outcome);
        if let Err(error) = registered {
            if new {
                log_refusal(chord, &error);
            }
            taken.push(index);
        }
    }
    let _ = ready.send(Ok((window.0 as isize, taken)));
    pump();
}

/// The refusals already in the run log, for the process's life: every [`HotkeySet`]
/// shares it, so a set registered again does not repeat them.
static LOGGED: Mutex<Refusals> = Mutex::new(Refusals::new());

/// Which chords were refused, and with which error code, since they last registered.
struct Refusals(Vec<(Chord, i32)>);

impl Refusals {
    const fn new() -> Self {
        Refusals(Vec::new())
    }

    /// Records how registering `chord` went (`Err` holds the error's code) and says
    /// whether it is a refusal not logged yet: a first one, or one with another error.
    /// A chord that registers is forgotten, so a later refusal is logged again.
    fn note(&mut self, chord: Chord, outcome: Result<(), i32>) -> bool {
        match outcome {
            Ok(()) => {
                self.0.retain(|(known, _)| *known != chord);
                false
            }
            Err(code) if self.0.contains(&(chord, code)) => false,
            Err(code) => {
                self.0.retain(|(known, _)| *known != chord);
                self.0.push((chord, code));
                true
            }
        }
    }
}

/// Writes the run-log line of a chord Windows refused.
fn log_refusal(chord: Chord, error: &windows::core::Error) {
    let why = if error.code() == ERROR_HOTKEY_ALREADY_REGISTERED.to_hresult() {
        ", another application holds it"
    } else {
        ""
    };
    log_line(&format!(
        "hotkeys: cannot register {} (key {:#04x}){why}: {error}",
        label(chord),
        chord.key
    ));
}

/// The chord as a person reads it, such as `Ctrl+Alt+T`. Letters, digits, arrows and
/// F1 to F24 are named; any other key is its virtual-key code in hex.
/// Source: <https://learn.microsoft.com/windows/win32/inputdev/virtual-key-codes>
fn label(chord: Chord) -> String {
    let key = match chord.key {
        0x25 => "Left".to_string(),
        0x26 => "Up".to_string(),
        0x27 => "Right".to_string(),
        0x28 => "Down".to_string(),
        code @ (0x30..=0x39 | 0x41..=0x5A) => char::from(code as u8).to_string(),
        code @ 0x70..=0x87 => format!("F{}", code - 0x6F),
        code => format!("{code:#04x}"),
    };
    [
        (chord.ctrl, "Ctrl"),
        (chord.alt, "Alt"),
        (chord.shift, "Shift"),
        (chord.win, "Win"),
    ]
    .into_iter()
    .filter(|(held, _)| *held)
    .map(|(_, name)| name)
    .chain(std::iter::once(key.as_str()))
    .collect::<Vec<_>>()
    .join("+")
}

/// The hotkey identifier of the chord at `index`: ids start at 1 within the window.
fn hotkey_id(index: usize) -> i32 {
    index as i32 + 1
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
        WM_HOTKEY => {
            let count = COUNT.with_borrow(|count| *count);
            if let Some(index) = wparam.0.checked_sub(1).filter(|index| *index < count) {
                CALLBACK.with_borrow(|callback| {
                    if let Some(callback) = callback {
                        callback(index);
                    }
                });
            }
        }
        WM_DESTROY => {
            let count = COUNT.with_borrow(|count| *count);
            // SAFETY: `window` is this thread's, still alive during WM_DESTROY; a chord that
            // was never registered makes its call fail harmlessly. Ending the message loop
            // involves no memory.
            unsafe {
                for index in 0..count {
                    let _ = UnregisterHotKey(Some(window), hotkey_id(index));
                }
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
mod tests;
