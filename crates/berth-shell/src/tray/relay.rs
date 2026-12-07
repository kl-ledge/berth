//! Explorer's own notification area, and what the spy passes on to it.
//!
//! Every message the spy does not answer itself goes on to Explorer, so that its taskbar,
//! once given back, has its icons, and `SHAppBarMessage` calls that found the spy still
//! reach the shell. See ADR 0006.

use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::{SendMessageTimeoutW, SMTO_ABORTIFHUNG};

/// Longest wait on Explorer for one message; the application that sent it waits too.
const FORWARD_TIMEOUT_MS: u32 = 1000;

/// Explorer's own `Shell_TrayWnd`, never the spy; see [`crate::explorer::explorer_tray`].
pub(super) fn explorer_tray() -> Option<HWND> {
    crate::explorer::explorer_tray().map(|tray| HWND(tray as *mut _))
}

/// Sends `msg` to `target` and returns its answer; `None` when it did not answer within
/// [`FORWARD_TIMEOUT_MS`] or seems hung (`SMTO_ABORTIFHUNG`), so a hung Explorer never
/// holds the spy, nor the application waiting on it, longer than that.
/// Source: <https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-sendmessagetimeoutw>
pub(super) fn forward(target: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> Option<isize> {
    let mut answer = 0usize;
    // SAFETY: `answer` is a valid out-pointer. For WM_COPYDATA, `lparam` points to a
    // COPYDATASTRUCT the caller keeps valid for the call; the system copies its data to
    // the target's process.
    let sent = unsafe {
        SendMessageTimeoutW(
            target,
            msg,
            wparam,
            lparam,
            SMTO_ABORTIFHUNG,
            FORWARD_TIMEOUT_MS,
            Some(&mut answer),
        )
    };
    (sent.0 != 0).then_some(answer as isize)
}

#[cfg(test)]
mod tests {
    use std::sync::mpsc;
    use std::time::{Duration, Instant};

    use windows::core::w;
    use windows::Win32::Foundation::{HINSTANCE, LRESULT};
    use windows::Win32::System::DataExchange::COPYDATASTRUCT;
    use windows::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows::Win32::UI::WindowsAndMessaging::{
        CreateWindowExW, DefWindowProcW, DestroyWindow, RegisterClassW, HWND_MESSAGE,
        WINDOW_EX_STYLE, WM_COPYDATA, WNDCLASSW, WS_POPUP,
    };

    use super::*;

    /// # Safety
    /// Called by Windows for the test's message-only window; never reads `lp`.
    unsafe extern "system" fn plain_proc(w: HWND, m: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
        // SAFETY: forwards the arguments Windows gave us unchanged.
        unsafe { DefWindowProcW(w, m, wp, lp) }
    }

    /// A message-only window (no desktop effect) on a thread that sleeps 3 s without reading
    /// its messages, standing for a hung Explorer.
    fn hung_window() -> HWND {
        let (sent, got) = mpsc::channel();
        std::thread::spawn(move || {
            // SAFETY: static strings; `plain_proc` matches WNDPROC for the program's lifetime;
            // a second registration of the class fails harmlessly; the window is message-only
            // and is destroyed by this thread.
            let window = unsafe {
                let instance = HINSTANCE(GetModuleHandleW(None).unwrap().0);
                let wc = WNDCLASSW {
                    lpfnWndProc: Some(plain_proc),
                    hInstance: instance,
                    lpszClassName: w!("BerthTestHungTray"),
                    ..Default::default()
                };
                RegisterClassW(&wc);
                CreateWindowExW(
                    WINDOW_EX_STYLE(0),
                    w!("BerthTestHungTray"),
                    w!("Berth test hung tray"),
                    WS_POPUP,
                    0,
                    0,
                    0,
                    0,
                    Some(HWND_MESSAGE),
                    None,
                    Some(instance),
                    None,
                )
                .unwrap()
            };
            sent.send(window.0 as isize).unwrap();
            std::thread::sleep(Duration::from_secs(3));
            // SAFETY: created above on this thread, destroyed once; no message is read, so the
            // test's COPYDATASTRUCT, gone by then, is never looked at.
            let _ = unsafe { DestroyWindow(window) };
        });
        HWND(got.recv().unwrap() as *mut _)
    }

    #[test]
    fn forward_never_waits_more_than_the_timeout() {
        let target = hung_window();
        let mut bytes = [0u8; 16];
        let data = COPYDATASTRUCT {
            dwData: 0,
            cbData: bytes.len() as u32,
            lpData: bytes.as_mut_ptr().cast(),
        };
        let start = Instant::now();
        let answer = forward(
            target,
            WM_COPYDATA,
            WPARAM(0),
            LPARAM(&data as *const _ as isize),
        );
        let waited = start.elapsed();
        assert_eq!(answer, None);
        assert!(waited <= Duration::from_millis(1200), "waited {waited:?}");
    }
}
