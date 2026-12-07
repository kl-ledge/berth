//! Win+← and Win+→ through a low-level keyboard hook, while Berth has turned Windows'
//! snapping off.
//!
//! `RegisterHotKey` cannot take them (Explorer holds every Win+arrow), and with snapping
//! off Windows no longer acts on them, while Win+↑ and Win+↓ keep working without Berth
//! (ADR 0010).
//!
//! Two threads. The hook's thread (`berth-shell-keyboard`) asks [`WinArrows`] for a
//! verdict on each key event and, for a place, only sends it over a channel: the hook must
//! answer within `LowLevelHooksTimeout` or Windows removes it. The `placement-win-arrows`
//! thread receives it and places the window in front through [`super::press`], the path
//! of Ctrl Alt ← and →; that may wait up to 300 ms for a maximized window to be restored,
//! which is why it is neither the hook's thread nor the main one.

use std::sync::{mpsc, Mutex, MutexGuard};
use std::thread;

use berth_core::placement::PlaceKey;
use berth_shell::{KeyAnswer, KeyEvent, KeyboardHook};
use tauri::AppHandle;

use super::win_arrows::{Verdict, WinArrows};
use crate::log;

/// The hook, from [`start`] to [`stop`].
static HOOK: Mutex<Option<KeyboardHook>> = Mutex::new(None);

/// Starts the placing thread, then installs the hook. A refusal is logged and leaves
/// Win+← and Win+→ doing nothing, as without Berth while snapping is off.
pub fn start(app: &AppHandle) {
    let (places, received) = mpsc::channel::<PlaceKey>();
    let handle = app.clone();
    let worker = thread::Builder::new()
        .name("placement-win-arrows".into())
        // Ends when the hook's closure, which holds the sender, is dropped.
        .spawn(move || received.iter().for_each(|key| super::press(&handle, key)));
    if let Err(e) = worker {
        log::line(&format!("placement: Win+arrows thread: {e}"));
        return;
    }
    let mut arrows = WinArrows::default();
    let on_key = move |event: KeyEvent| {
        let placeable = || {
            let front = berth_shell::foreground_window();
            front.is_some_and(berth_shell::placeable)
        };
        match arrows.verdict(event, placeable) {
            Verdict::Pass => KeyAnswer::Pass,
            Verdict::Swallow => KeyAnswer::Swallow,
            Verdict::SwallowAndPlace(key) => {
                let _ = places.send(key);
                KeyAnswer::Swallow
            }
            Verdict::PassAfterNeutralKey => KeyAnswer::PassAfterNeutralKey,
        }
    };
    match KeyboardHook::start(on_key) {
        Ok(hook) => *lock() = Some(hook),
        Err(e) => log::line(&format!("placement: Win+arrows hook: {e}")),
    }
}

/// Removes the hook and ends its thread, then the placing thread once it has placed what
/// it holds. Any thread; at the exit. A crash needs nothing: the hook goes with the
/// process (see `berth_shell::KeyboardHook`).
pub fn stop() {
    let hook = lock().take();
    drop(hook);
}

fn lock() -> MutexGuard<'static, Option<KeyboardHook>> {
    HOOK.lock().unwrap_or_else(|e| e.into_inner())
}
