//! The listener's WinEvent hooks and shell hook messages: foreground changes, other
//! processes' popup menus closing, and what makes a window enter or leave fullscreen
//! (moving, being minimised, hidden, cloaked or destroyed, Windows saying so).
//!
//! Also notes top-level windows appearing and disappearing, for
//! [`ShellEvent::WindowsChanged`].
//!
//! Turns them into [`ShellEvent`]s through [`emit`]; which monitor a window covers is
//! [`crate::fullscreen`]'s to say.

use std::cell::RefCell;
use std::io;

use windows::Win32::Foundation::HWND;
use windows::Win32::UI::Accessibility::{SetWinEventHook, UnhookWinEvent, HWINEVENTHOOK};
use windows::Win32::UI::WindowsAndMessaging::{
    GetAncestor, GetDesktopWindow, GetWindow, IsWindowVisible, CHILDID_SELF, EVENT_OBJECT_CLOAKED,
    EVENT_OBJECT_DESTROY, EVENT_OBJECT_HIDE, EVENT_OBJECT_LOCATIONCHANGE, EVENT_OBJECT_NAMECHANGE,
    EVENT_OBJECT_SHOW, EVENT_OBJECT_UNCLOAKED, EVENT_SYSTEM_FOREGROUND, EVENT_SYSTEM_MENUPOPUPEND,
    EVENT_SYSTEM_MINIMIZESTART, GA_PARENT, GW_OWNER, OBJID_WINDOW, WINEVENT_OUTOFCONTEXT,
    WINEVENT_SKIPOWNPROCESS,
};

use super::{emit, windows_changed};
use crate::focus::{foreground_window, is_own_window};
use crate::foreground::foreground_event;
use crate::fullscreen::{covered_monitor, log_cover, Tracker};
use crate::log::log_line;
use crate::{ShellEvent, WindowHandle};

// Shell hook codes for a window entering and leaving fullscreen. Undocumented on Microsoft
// Learn; the values are those ManagedShell's FullScreenHelper relies on.
const HSHELL_FULLSCREENENTER: usize = 53;
const HSHELL_FULLSCREENEXIT: usize = 54;
/// The shell hook code `HSHELL_REDRAW`, sent when a window's title or icon changes; with
/// [`HSHELL_HIGHBIT`] it is `HSHELL_FLASH`, a window asking for attention.
const HSHELL_REDRAW: usize = 6;
/// Shell hook codes may carry this flag, as HSHELL_RUDEAPPACTIVATED does.
/// Source: <https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-registershellhookwindow>
pub(super) const HSHELL_HIGHBIT: usize = 0x8000;

thread_local! {
    static TRACKER: RefCell<Tracker> = RefCell::new(Tracker::default());
}

/// The hooks of the listener thread; unhooked when dropped.
pub(super) struct Hooks(Vec<HWINEVENTHOOK>);

impl Hooks {
    /// Installs the hooks; call it on the listener thread, which must pump messages.
    ///
    /// WINEVENT_OUTOFCONTEXT delivers the events on this thread, through its message loop.
    /// Berth's own windows never cover a monitor and Berth's menus are not Win32 menus, so
    /// the fullscreen and menu hooks skip this process;
    /// the foreground hook does not, since `ForegroundChanged` reports them as `own`.
    /// Source: <https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-setwineventhook>
    ///
    /// The fullscreen hooks are best effort: one Windows refuses is logged and skipped, so
    /// that the listener still reports the session's end, display changes and Explorer
    /// restarts, on which giving the native taskbar back depends.
    ///
    /// # Errors
    /// Fails when Windows refuses the foreground hook.
    pub(super) fn install() -> io::Result<Hooks> {
        let mut hooks = Hooks(vec![hook(EVENT_SYSTEM_FOREGROUND, WINEVENT_OUTOFCONTEXT)?]);
        let skip_own = WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS;
        for event in [
            EVENT_SYSTEM_MINIMIZESTART,
            EVENT_OBJECT_DESTROY,
            EVENT_OBJECT_HIDE,
            EVENT_OBJECT_CLOAKED,
            EVENT_OBJECT_LOCATIONCHANGE,
            EVENT_SYSTEM_MENUPOPUPEND,
            EVENT_OBJECT_SHOW,
            EVENT_OBJECT_UNCLOAKED,
            EVENT_OBJECT_NAMECHANGE,
        ] {
            match hook(event, skip_own) {
                Ok(installed) => hooks.0.push(installed),
                Err(error) => log_line(&format!(
                    "events: WinEvent hook {event:#x} refused: {error}"
                )),
            }
        }
        Ok(hooks)
    }
}

/// Installs one out-of-context hook for `event` alone.
fn hook(event: u32, flags: u32) -> io::Result<HWINEVENTHOOK> {
    // SAFETY: `on_event` matches WINEVENTPROC and lives for the whole program.
    let hook = unsafe { SetWinEventHook(event, event, None, Some(on_event), 0, 0, flags) };
    if hook.is_invalid() {
        return Err(io::Error::last_os_error());
    }
    Ok(hook)
}

impl Drop for Hooks {
    fn drop(&mut self) {
        for &hook in &self.0 {
            // SAFETY: each hook was returned by SetWinEventHook and is unhooked once.
            let _ = unsafe { UnhookWinEvent(hook) };
        }
    }
}

/// A shell hook message: `code` says what happened, `subject` is the window concerned.
pub(super) fn on_shell_hook(code: usize, subject: isize) {
    if is_flash(code) {
        if subject != 0 {
            attention(HWND(subject as *mut _));
        }
        return;
    }
    if !matches!(
        code & !HSHELL_HIGHBIT,
        HSHELL_FULLSCREENENTER | HSHELL_FULLSCREENEXIT
    ) {
        return;
    }
    let window = if subject != 0 {
        Some(HWND(subject as *mut _))
    } else {
        foreground_window().map(|w| w.hwnd())
    };
    if let Some(window) = window {
        observe(window);
    }
}

/// Whether a shell hook code is `HSHELL_FLASH`: a window flashes its taskbar button
/// (`FlashWindow`, `FlashWindowEx`). A plain `HSHELL_REDRAW` is a title or icon change.
/// Source: <https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-registershellhookwindow>
fn is_flash(code: usize) -> bool {
    code == HSHELL_REDRAW | HSHELL_HIGHBIT
}

/// Reports that `window` asks for attention, as the end of its owner chain: a dialog
/// flashing stands for its application's main window. Windows of this process do not count.
fn attention(window: HWND) {
    let root = WindowHandle(root_owner(window.0 as isize, |w| {
        // SAFETY: a window handle by value; GW_OWNER yields an error for no owner.
        unsafe { GetWindow(HWND(w as *mut _), GW_OWNER) }
            .ok()
            .filter(|owner| !owner.is_invalid())
            .map(|owner| owner.0 as isize)
    }));
    if !is_own_window(root) {
        emit(ShellEvent::Attention { window: root });
    }
}

/// The last window of `window`'s owner chain, walked with `owner_of`. Not `GetAncestor`'s
/// `GA_ROOTOWNER`: it follows `GetParent`, which gives the owner of a `WS_POPUP` window
/// only, so an owned overlapped window (a Windows Forms dialog) would stand for itself.
/// Stops after a bound, against a chain that loops.
fn root_owner(window: isize, owner_of: impl Fn(isize) -> Option<isize>) -> isize {
    let mut root = window;
    for _ in 0..32 {
        match owner_of(root) {
            Some(owner) => root = owner,
            None => break,
        }
    }
    root
}

/// Observes `window` again and reports what it covers, if that changed.
pub(super) fn observe(window: HWND) {
    observe_as(window, covered_monitor(window));
}

fn observe_as(window: HWND, covers: Option<String>) {
    let send = TRACKER.with_borrow_mut(|tracker| tracker.record(window.0 as isize, covers.clone()));
    if send {
        if let Some(monitor) = &covers {
            log_cover(window, monitor);
        }
        emit(ShellEvent::WindowObserved {
            window: WindowHandle(window.0 as isize),
            covers,
        });
    }
}

/// A window was destroyed, hidden or cloaked, or is being minimised: if it covered a
/// monitor it covers nothing now, and the other candidates are looked at again (see
/// [`Tracker::release`]).
///
/// Its state is not read: a destroyed window has none, and at `EVENT_SYSTEM_MINIMIZESTART`
/// the window may not be minimised yet.
fn gone(window: HWND) {
    let foreground = foreground_window().map(|w| w.0);
    let Some(recheck) =
        TRACKER.with_borrow_mut(|tracker| tracker.release(window.0 as isize, foreground))
    else {
        return;
    };
    emit(ShellEvent::WindowObserved {
        window: WindowHandle(window.0 as isize),
        covers: None,
    });
    for other in recheck {
        observe(HWND(other as *mut _));
    }
}

/// Whether `event` means a window stopped covering whatever it covered: it is being
/// minimised, or it was destroyed, hidden or cloaked. Many applications "close" to the
/// notification area by hiding their window, and UWP applications by cloaking it.
fn releases(event: u32, whole_window: bool) -> bool {
    match event {
        EVENT_SYSTEM_MINIMIZESTART => true,
        EVENT_OBJECT_DESTROY | EVENT_OBJECT_HIDE | EVENT_OBJECT_CLOAKED => whole_window,
        _ => false,
    }
}

/// Whether `event` on a whole window may change the list of windows the taskbar shows.
///
/// Out-of-context events arrive after the fact: a window hidden, cloaked or destroyed may be
/// gone by then, so those count for a window `listed` at the last report, without asking
/// Windows. A window shown, uncloaked or renamed counts when it is a visible top-level
/// window (`candidate`, asked only then); a rename only for a window not listed yet, one
/// whose title may just have made it listable, so title churn of listed windows costs
/// nothing.
fn changes_list(
    event: u32,
    whole_window: bool,
    listed: bool,
    candidate: impl FnOnce() -> bool,
) -> bool {
    if !whole_window {
        return false;
    }
    match event {
        EVENT_OBJECT_HIDE | EVENT_OBJECT_CLOAKED | EVENT_OBJECT_DESTROY => listed,
        EVENT_OBJECT_SHOW | EVENT_OBJECT_UNCLOAKED => candidate(),
        EVENT_OBJECT_NAMECHANGE => !listed && candidate(),
        _ => false,
    }
}

/// Whether `window` is a visible top-level window; a stale handle answers false.
fn is_candidate(window: HWND) -> bool {
    // SAFETY: window handles by value; a stale one yields a null parent and false.
    unsafe {
        IsWindowVisible(window).as_bool() && GetAncestor(window, GA_PARENT) == GetDesktopWindow()
    }
}

/// # Safety
/// Called by Windows on the listener thread, through its message loop.
unsafe extern "system" fn on_event(
    _: HWINEVENTHOOK,
    event: u32,
    window: HWND,
    object: i32,
    child: i32,
    _: u32,
    _: u32,
) {
    if window.is_invalid() {
        return;
    }
    // The object and location events also fire for carets, cursors and controls; only
    // the window itself matters.
    let whole_window = object == OBJID_WINDOW.0 && child == CHILDID_SELF as i32;
    let listed = whole_window && windows_changed::was_listed(window);
    if changes_list(event, whole_window, listed, || is_candidate(window)) {
        windows_changed::notice();
    }
    match event {
        EVENT_SYSTEM_FOREGROUND => {
            let event = foreground_event(window);
            let covers = match &event {
                ShellEvent::ForegroundChanged { fullscreen_on, .. } => fullscreen_on.clone(),
                _ => None,
            };
            emit(event);
            observe_as(window, covers);
        }
        EVENT_SYSTEM_MENUPOPUPEND => emit(ShellEvent::MenuEnded),
        _ if releases(event, whole_window) => gone(window),
        // Only the foreground window: every window's moves would mean thousands of events.
        EVENT_OBJECT_LOCATIONCHANGE
            if whole_window && foreground_window() == Some(WindowHandle(window.0 as isize)) =>
        {
            observe(window);
            emit(ShellEvent::ForegroundMoved {
                window: WindowHandle(window.0 as isize),
            });
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests;
