//! The spy window itself: made, kept first among the `Shell_TrayWnd` windows, made again.
//!
//! Applications send their icons to the first `Shell_TrayWnd` that `FindWindow` returns.
//! This module only places the window; what it receives is [`super::spy`]'s.

use std::io;

use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::{ERROR_CLASS_ALREADY_EXISTS, HINSTANCE, HWND};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DestroyWindow, FindWindowW, KillTimer, RegisterClassW, SetTimer, SetWindowPos,
    HWND_TOPMOST, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, WNDCLASSW, WNDPROC, WS_EX_TOOLWINDOW,
    WS_EX_TOPMOST, WS_POPUP,
};

/// The spy is put back on top this often, so that it stays the first `Shell_TrayWnd` in
/// the z-order, where `FindWindow` starts. `FindWindow`'s search order is not
/// documented: observed, to be confirmed on the bench of ADR 0006.
const TOPMOST_MS: u32 = 100;
/// The timer that puts the spy back on top.
pub(super) const TOPMOST_TIMER: usize = 1;

/// Registers the class `Shell_TrayWnd` in this process and creates the spy: a tool window
/// (out of Alt+Tab), topmost, never shown, put back on top by [`TOPMOST_TIMER`].
pub(super) fn create(window_proc: WNDPROC) -> io::Result<HWND> {
    let class = w!("Shell_TrayWnd");
    // SAFETY: static strings; `wc` lives across RegisterClassW, and `window_proc` matches
    // WNDPROC for the program's lifetime.
    let window = unsafe {
        let instance = HINSTANCE(GetModuleHandleW(None)?.0);
        let wc = WNDCLASSW {
            lpfnWndProc: window_proc,
            hInstance: instance,
            lpszClassName: class,
            ..Default::default()
        };
        if RegisterClassW(&wc) == 0 {
            let error = io::Error::last_os_error();
            if error.raw_os_error() != Some(ERROR_CLASS_ALREADY_EXISTS.0 as i32) {
                return Err(error);
            }
        }
        CreateWindowExW(
            WS_EX_TOOLWINDOW | WS_EX_TOPMOST,
            class,
            PCWSTR::null(),
            WS_POPUP,
            0,
            0,
            0,
            0,
            None,
            None,
            Some(instance),
            None,
        )?
    };
    // SAFETY: the window is this thread's; no callback, so WM_TIMER is posted.
    unsafe { SetTimer(Some(window), TOPMOST_TIMER, TOPMOST_MS, None) };
    keep_on_top(window);
    Ok(window)
}

/// Destroys the spy `window` and its timer. Call on the thread that created it.
pub(super) fn destroy(window: HWND) {
    // SAFETY: the timer and the window are this thread's and released once.
    unsafe {
        let _ = KillTimer(Some(window), TOPMOST_TIMER);
        let _ = DestroyWindow(window);
    }
}

/// Replaces the spy `window` by a new one, which Windows puts above every other topmost
/// window, Explorer's taskbar included; returns the new one. On failure the old one is
/// kept.
///
/// # Errors
/// Fails when the new window cannot be created.
pub(super) fn recreate(window: HWND, window_proc: WNDPROC) -> io::Result<HWND> {
    let new = create(window_proc)?;
    destroy(window);
    Ok(new)
}

/// Puts the spy `window` above every other topmost window.
pub(super) fn keep_on_top(window: HWND) {
    // SAFETY: the spy is this thread's window; no pointer arguments.
    let _ = unsafe {
        SetWindowPos(
            window,
            Some(HWND_TOPMOST),
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
        )
    };
}

/// Whether `window` is the `Shell_TrayWnd` an application finds now.
pub(super) fn is_first(window: HWND) -> bool {
    // SAFETY: static class name, no window name.
    unsafe { FindWindowW(w!("Shell_TrayWnd"), PCWSTR::null()) }.is_ok_and(|found| found == window)
}
