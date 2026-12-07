//! The native Windows taskbar: hides it while Berth runs, hides it again when Explorer
//! shows it, and gives it back with the auto-hide state it had.
//!
//! The taskbars are the windows of class `Shell_TrayWnd` (primary screen) and
//! `Shell_SecondaryTrayWnd` (other screens) that belong to another process, listed
//! again at every pass because Explorer recreates them. This module decides neither
//! when to hide nor what to write in the guard marker: the app does. It also carries out
//! the guard's taskbar actions, which must be safe to repeat.
//!
//! Technique, not code, from Seelen UI (`taskbar/application`) and ManagedShell
//! (`ExplorerHelper.cs`).

mod watch;

use std::io;
use std::mem::size_of;
use std::time::Duration;

use windows::core::{w, BOOL};
use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::UI::Shell::{
    ABM_GETSTATE, ABM_REMOVE, ABM_SETSTATE, ABS_ALWAYSONTOP, ABS_AUTOHIDE, APPBARDATA,
};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GetClassNameW, GetShellWindow, GetWindowThreadProcessId, IsWindowVisible,
    RegisterWindowMessageW, SendNotifyMessageW, ShowWindowAsync, HWND_BROADCAST, SW_HIDE,
    SW_SHOWNORMAL,
};

use crate::focus::{foreground_window, give_foreground};
use crate::log::log_line;
use crate::WindowHandle;
use watch::Watch;

const PRIMARY_CLASS: &str = "Shell_TrayWnd";
const SECONDARY_CLASS: &str = "Shell_SecondaryTrayWnd";

/// The native taskbar, hidden while this value lives.
///
/// A thread of its own hides the taskbar again whenever Explorer shows it. Dropping the
/// value stops that thread and gives the taskbar back, with its auto-hide state as it
/// was before [`NativeTaskbar::hide`].
pub struct NativeTaskbar {
    watch: Watch,
    autohide: bool,
}

impl NativeTaskbar {
    /// Hides every native taskbar and keeps them hidden; also returns whether the taskbar
    /// already auto-hid, which the caller writes in the guard marker
    /// (`ShowNativeTaskbar { autohide }`).
    ///
    /// Turns auto-hide on first when it is off: the state is shared by all taskbars, and
    /// without it a hidden taskbar may keep its reserved space (not documented; the bench
    /// checks the work area). A taskbar that has the focus hands it to the shell window
    /// first, because Explorer keeps a focused taskbar visible.
    ///
    /// # Errors
    /// Fails when the watching thread or its event hook cannot be started; the taskbar
    /// is then given back before returning.
    pub fn hide() -> io::Result<(NativeTaskbar, bool)> {
        let autohide = auto_hides();
        if !autohide {
            set_autohide(true);
        }
        hide_visible();
        match Watch::spawn() {
            Ok(watch) => Ok((NativeTaskbar { watch, autohide }, autohide)),
            Err(e) => {
                restore_native_taskbar(autohide);
                Err(e)
            }
        }
    }

    /// Whether the native taskbar auto-hides now (`ABM_GETSTATE`). Read before
    /// [`NativeTaskbar::hide`], it is the state the guard marker must restore, so the app
    /// can write the marker before anything is changed.
    pub fn autohide_now() -> bool {
        auto_hides()
    }

    /// Hides the taskbars of a restarted Explorer, turning auto-hide on again if the new
    /// Explorer does not have it. Call it on `ShellEvent::ExplorerRestarted`.
    pub fn hide_again(&self) {
        self.watch.hide_again();
    }

    /// How long ago Explorer last showed a taskbar that was then hidden again; `None`
    /// before the first show. Explorer shows a new taskbar over and over for seconds
    /// after a restart (measured on the integration bench: 6 s), so this tells when it
    /// has settled.
    pub fn since_last_show(&self) -> Option<Duration> {
        watch::last_show().map(|at| at.elapsed())
    }
}

impl Drop for NativeTaskbar {
    fn drop(&mut self) {
        // The watch goes first: it would hide the taskbar again as soon as it shows.
        self.watch.stop();
        restore_native_taskbar(self.autohide);
    }
}

/// Gives the native taskbar back: sets its auto-hide state to `autohide`, then shows
/// every taskbar. Keeps no state, so the guard can call it; safe to repeat, since
/// showing a shown taskbar and setting the state it already has change nothing.
pub fn restore_native_taskbar(autohide: bool) {
    set_autohide(autohide);
    show_native_taskbar();
}

/// Shows every native taskbar, leaving the auto-hide state as it is. Safe to repeat.
pub(crate) fn show_native_taskbar() {
    for bar in taskbars() {
        // SAFETY: takes a window handle by value; a window gone since the listing fails.
        let _ = unsafe { ShowWindowAsync(bar.hwnd(), SW_SHOWNORMAL) };
    }
}

/// Unregisters each window of `windows` as an app bar (`ABM_REMOVE`), so that a bar
/// destroyed without it does not keep its reserved space. Safe to repeat: removing a
/// window the system no longer lists does nothing.
///
/// A handle value may be reused by a new window once the old one is gone; if that new
/// window is another program's app bar, it is removed too.
pub(crate) fn remove_app_bars(windows: &[isize]) {
    for &window in windows {
        let mut data = app_bar_data(Some(HWND(window as *mut _)), 0);
        crate::appbar::app_bar_message(ABM_REMOVE, &mut data);
    }
}

/// Broadcasts `TaskbarCreated`, so that applications add their notification icons to
/// Explorer again. Safe to repeat: applications re-add an icon they already have.
/// Source: <https://learn.microsoft.com/windows/win32/shell/taskbar#taskbar-creation-notification>
pub(crate) fn rebroadcast_taskbar_created() {
    // SAFETY: a static string; posting a broadcast touches no memory of ours.
    unsafe {
        let message = RegisterWindowMessageW(w!("TaskbarCreated"));
        if message != 0 {
            let _ = SendNotifyMessageW(HWND_BROADCAST, message, WPARAM(0), LPARAM(0));
        }
    }
}

/// Whether `class` is the class of a native taskbar window.
fn is_taskbar_class(class: &str) -> bool {
    class == PRIMARY_CLASS || class == SECONDARY_CLASS
}

/// The native taskbar windows now, primary first if it exists; never this process's own
/// windows, whatever their class.
pub(crate) fn taskbars() -> Vec<WindowHandle> {
    let mut found: Vec<WindowHandle> = Vec::new();
    // SAFETY: `collect` matches WNDENUMPROC and only runs during the call, while `found`
    // is alive and borrowed by nothing else.
    let _ = unsafe { EnumWindows(Some(collect), LPARAM(&mut found as *mut _ as isize)) };
    found.sort_by_cached_key(|&bar| class_of(bar) != PRIMARY_CLASS);
    found
}

/// # Safety
/// `data` must point to the `Vec<WindowHandle>` given by [`taskbars`].
unsafe extern "system" fn collect(window: HWND, data: LPARAM) -> BOOL {
    let window = WindowHandle(window.0 as isize);
    if is_foreign_taskbar(window) {
        // SAFETY: the caller guarantees `data` points to a live, unaliased Vec.
        unsafe { &mut *(data.0 as *mut Vec<WindowHandle>) }.push(window);
    }
    BOOL(1)
}

/// Whether `window` is a native taskbar of another process. This process's own windows
/// are excluded: Berth's tray host has the class `Shell_TrayWnd` too.
fn is_foreign_taskbar(window: WindowHandle) -> bool {
    let mut pid = 0u32;
    // SAFETY: `pid` is a valid out-pointer; a stale handle leaves it at 0.
    unsafe { GetWindowThreadProcessId(window.hwnd(), Some(&mut pid)) };
    pid != 0 && pid != std::process::id() && is_taskbar_class(&class_of(window))
}

fn class_of(window: WindowHandle) -> String {
    let mut name = [0u16; 64];
    // SAFETY: `name` is a writable buffer whose length the binding passes.
    let len = unsafe { GetClassNameW(window.hwnd(), &mut name) };
    String::from_utf16_lossy(&name[..len.max(0) as usize])
}

/// Hides every visible taskbar; returns how many it hid.
fn hide_visible() -> usize {
    let bars = taskbars();
    if foreground_window().is_some_and(|w| bars.contains(&w)) {
        // SAFETY: takes no arguments.
        let shell = unsafe { GetShellWindow() };
        if !shell.is_invalid() {
            give_foreground(WindowHandle(shell.0 as isize));
        }
    }
    let mut hidden = 0;
    for bar in bars {
        // SAFETY: both calls take a window handle by value and touch no memory of ours.
        unsafe {
            if IsWindowVisible(bar.hwnd()).as_bool() {
                let _ = ShowWindowAsync(bar.hwnd(), SW_HIDE);
                hidden += 1;
            }
        }
    }
    hidden
}

/// Whether the taskbar auto-hides now (`ABM_GETSTATE`).
fn auto_hides() -> bool {
    let mut data = app_bar_data(None, 0);
    let state = crate::appbar::app_bar_message(ABM_GETSTATE, &mut data);
    state as u32 & ABS_AUTOHIDE != 0
}

/// Turns the taskbar's auto-hide on or off (`ABM_SETSTATE`), sent to the primary taskbar;
/// the state is shared by every taskbar.
fn set_autohide(on: bool) {
    let state = if on { ABS_AUTOHIDE } else { ABS_ALWAYSONTOP };
    let primary = taskbars().into_iter().next().map(WindowHandle::hwnd);
    let mut data = app_bar_data(primary, state);
    crate::appbar::app_bar_message(ABM_SETSTATE, &mut data);
    log_line(&format!(
        "taskbar: auto-hide {}",
        if on { "on" } else { "off" }
    ));
}

fn app_bar_data(window: Option<HWND>, state: u32) -> APPBARDATA {
    APPBARDATA {
        cbSize: size_of::<APPBARDATA>() as u32,
        hWnd: window.unwrap_or_default(),
        lParam: LPARAM(state as isize),
        ..Default::default()
    }
}

#[cfg(test)]
mod tests;
