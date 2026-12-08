//! Berth's own `SHAppBarMessage` calls, made so that they reach Explorer while Berth's tray
//! spy (a `Shell_TrayWnd` of this process, ADR 0006) is up.
//!
//! `SHAppBarMessage` sends its request to the first `Shell_TrayWnd` it finds, as
//! `WM_COPYDATA` with `dwData` 0. When that window belongs to the calling process, the rect
//! of `ABM_QUERYPOS` and `ABM_SETPOS` is not passed as a shared memory handle that Explorer
//! can open, but as a pointer into the caller: the spy forwards it, Explorer answers 1 and
//! reserves nothing (lot 2 bench, finding B4). So while this process owns a `Shell_TrayWnd`,
//! the request is built here and sent to Explorer's own taskbar, with the rect in shared
//! memory made for Explorer's process, as `SHAppBarMessage` does for another process.
//! Otherwise `SHAppBarMessage` is called. The layouts are undocumented; they are the ones
//! measured on the bench (`bench-notes.md`, B4) and that the spy already forwards.
//! Source: <https://learn.microsoft.com/windows/win32/api/shlwapi/nf-shlwapi-shallocshared>

use windows::Win32::Foundation::{HANDLE, HWND, LPARAM, RECT, WPARAM};
use windows::Win32::System::DataExchange::COPYDATASTRUCT;
use windows::Win32::UI::Shell::{
    SHAllocShared, SHAppBarMessage, SHFreeShared, SHLockShared, SHUnlockShared, ABM_GETTASKBARPOS,
    ABM_QUERYPOS, ABM_SETPOS, APPBARDATA,
};
use windows::Win32::UI::WindowsAndMessaging::{
    GetWindowThreadProcessId, SendMessageTimeoutW, SMTO_ABORTIFHUNG, WM_COPYDATA,
};

use crate::explorer::{explorer_tray, own_tray_exists};
use crate::log::log_line;

/// `APPBARDATA` as the shell copies it: `hWnd` 32 bits wide, `lParam` 64.
const WIRE_DATA_LEN: usize = 40;
/// The data, then `dwMessage`, padding, the shared memory handle (64 bits) and the id of
/// the process that handle belongs to.
const WIRE_MESSAGE_LEN: usize = 64;
const MESSAGE: usize = 40;
const SHARED: usize = 48;
const PROCESS: usize = 56;

/// Longest wait on Explorer, as for the spy's forwards.
const TIMEOUT_MS: u32 = 1000;

/// Sends app bar `message` with `data`, as `SHAppBarMessage` does, and returns its answer.
/// The rect Explorer writes back (`ABM_QUERYPOS`, `ABM_SETPOS`, `ABM_GETTASKBARPOS`) is
/// copied into `data`.
pub(crate) fn app_bar_message(message: u32, data: &mut APPBARDATA) -> usize {
    match explorer_tray().filter(|_| own_tray_exists()) {
        Some(tray) => to_explorer(HWND(tray as *mut _), message, data),
        // SAFETY: `data` is a valid, initialised APPBARDATA owned by the caller.
        None => unsafe { SHAppBarMessage(message, data) },
    }
}

/// Whether Explorer writes a rect back for `message`, through shared memory.
fn returns_rect(message: u32) -> bool {
    matches!(message, ABM_QUERYPOS | ABM_SETPOS | ABM_GETTASKBARPOS)
}

/// `data` in its wire form.
fn wire_data(data: &APPBARDATA) -> [u8; WIRE_DATA_LEN] {
    let mut out = [0u8; WIRE_DATA_LEN];
    let words = [
        WIRE_DATA_LEN as u32,
        // Handles are 32-bit values shared by 32- and 64-bit processes.
        data.hWnd.0 as usize as u32,
        data.uCallbackMessage,
        data.uEdge,
        data.rc.left as u32,
        data.rc.top as u32,
        data.rc.right as u32,
        data.rc.bottom as u32,
    ];
    for (n, word) in words.iter().enumerate() {
        out[n * 4..n * 4 + 4].copy_from_slice(&word.to_le_bytes());
    }
    out[32..40].copy_from_slice(&(data.lParam.0 as i64).to_le_bytes());
    out
}

/// The whole request: the data, `message`, the shared memory handle and its process.
fn wire_message(
    data: &APPBARDATA,
    message: u32,
    shared: u64,
    process: u32,
) -> [u8; WIRE_MESSAGE_LEN] {
    let mut out = [0u8; WIRE_MESSAGE_LEN];
    out[..WIRE_DATA_LEN].copy_from_slice(&wire_data(data));
    out[MESSAGE..MESSAGE + 4].copy_from_slice(&message.to_le_bytes());
    out[SHARED..SHARED + 8].copy_from_slice(&shared.to_le_bytes());
    out[PROCESS..PROCESS + 4].copy_from_slice(&process.to_le_bytes());
    out
}

/// The rect of wire data `bytes`, as Explorer wrote it back.
fn read_rect(bytes: &[u8; WIRE_DATA_LEN]) -> RECT {
    let word = |n: usize| i32::from_le_bytes(bytes[n * 4..n * 4 + 4].try_into().unwrap_or([0; 4]));
    RECT {
        left: word(4),
        top: word(5),
        right: word(6),
        bottom: word(7),
    }
}

/// What to do with the shared rect once the request was sent or not.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SharedAfter {
    /// No shared memory was made: nothing to do.
    None,
    /// Explorer answered: read the rect back, then free the memory.
    ReadAndFree,
    /// The send failed or timed out. It is not cancelled: Explorer may still open the
    /// handle later, and a freed (or reused) handle would let it write 40 bytes into
    /// unrelated memory. So the small section is leaked, never read nor freed.
    Leak,
}

/// [`SharedAfter`] for a request with or without shared memory, `sent` or not.
fn shared_after(has_shared: bool, sent: bool) -> SharedAfter {
    match (has_shared, sent) {
        (false, _) => SharedAfter::None,
        (true, true) => SharedAfter::ReadAndFree,
        (true, false) => SharedAfter::Leak,
    }
}

/// Sends the request to Explorer's taskbar `tray`; see the module documentation.
fn to_explorer(tray: HWND, message: u32, data: &mut APPBARDATA) -> usize {
    let mut process = 0u32;
    // SAFETY: `process` is a valid out-pointer; a stale handle leaves it at 0.
    unsafe { GetWindowThreadProcessId(tray, Some(&mut process)) };
    let wire = wire_data(data);
    let shared = if returns_rect(message) {
        // SAFETY: `wire` is readable for its length; the copy belongs to Explorer's process.
        unsafe { SHAllocShared(Some(wire.as_ptr().cast()), WIRE_DATA_LEN as u32, process) }
    } else {
        HANDLE::default()
    };
    if returns_rect(message) && shared.is_invalid() {
        log_line(&format!(
            "appbar: no shared memory for message {message}, not sent"
        ));
        return 0;
    }
    let bytes = wire_message(data, message, shared.0 as usize as u64, process);
    let copy = COPYDATASTRUCT {
        dwData: 0,
        cbData: WIRE_MESSAGE_LEN as u32,
        lpData: bytes.as_ptr() as *mut _,
    };
    let mut answer = 0usize;
    // SAFETY: `copy` and `bytes` outlive the call, which copies them into Explorer;
    // `answer` is a valid out-pointer.
    let sent = unsafe {
        SendMessageTimeoutW(
            tray,
            WM_COPYDATA,
            WPARAM(data.hWnd.0 as usize),
            LPARAM(&copy as *const _ as isize),
            SMTO_ABORTIFHUNG,
            TIMEOUT_MS,
            Some(&mut answer),
        )
    };
    match shared_after(!shared.is_invalid(), sent.0 != 0) {
        SharedAfter::None => {}
        // SAFETY: `shared` was made above for `process`; the view is read within its
        // `WIRE_DATA_LEN` bytes, unlocked, then the memory freed once.
        SharedAfter::ReadAndFree => unsafe {
            let view = SHLockShared(shared, process);
            if !view.is_null() {
                let mut back = [0u8; WIRE_DATA_LEN];
                std::ptr::copy_nonoverlapping(view.cast::<u8>(), back.as_mut_ptr(), back.len());
                data.rc = read_rect(&back);
                let _ = SHUnlockShared(view);
            }
            let _ = SHFreeShared(shared, process);
        },
        SharedAfter::Leak => log_line(&format!(
            "appbar: Explorer did not answer message {message}; its shared rect is left allocated"
        )),
    }
    if sent.0 == 0 {
        if shared.is_invalid() {
            log_line(&format!(
                "appbar: Explorer did not answer message {message}"
            ));
        }
        // A failure, as SHAppBarMessage would report it: the caller keeps the asked rect.
        return 0;
    }
    answer
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::Win32::UI::Shell::{ABE_TOP, ABM_NEW, ABM_WINDOWPOSCHANGED};

    fn words(bytes: &[u8]) -> Vec<u32> {
        bytes
            .chunks(4)
            .map(|c| u32::from_le_bytes(c.try_into().unwrap()))
            .collect()
    }

    fn bar() -> APPBARDATA {
        APPBARDATA {
            cbSize: size_of::<APPBARDATA>() as u32,
            hWnd: HWND(13_110_996 as *mut _),
            uCallbackMessage: 49901,
            uEdge: ABE_TOP,
            rc: RECT {
                left: -2160,
                top: 0,
                right: 0,
                bottom: 48,
            },
            lParam: LPARAM(0),
        }
    }

    #[test]
    fn request_matches_what_shappbarmessage_sends_another_process() {
        // Captured on the bench (B4) from SHAppBarMessage(ABM_QUERYPOS) to a spy in
        // another process, pid 41512, shared handle 49544.
        #[rustfmt::skip]
        let captured = [
            40, 13_110_996, 49901, 1, 4_294_965_136, 0, 0, 48, 0, 0, 2, 0, 49544, 0, 41512, 0,
        ];
        let bytes = wire_message(&bar(), ABM_QUERYPOS, 49544, 41512);
        assert_eq!(words(&bytes), captured);
    }

    #[test]
    fn rect_is_read_back_from_wire_data() {
        let mut data = bar();
        data.rc.top = 40;
        data.rc.bottom = 88;
        assert_eq!(read_rect(&wire_data(&data)), data.rc);
    }

    #[test]
    fn shared_rect_is_freed_only_after_explorer_answered() {
        assert_eq!(shared_after(true, true), SharedAfter::ReadAndFree);
        assert_eq!(shared_after(true, false), SharedAfter::Leak);
        assert_eq!(shared_after(false, true), SharedAfter::None);
        assert_eq!(shared_after(false, false), SharedAfter::None);
    }

    #[test]
    fn only_rect_messages_use_shared_memory() {
        assert!(returns_rect(ABM_QUERYPOS));
        assert!(returns_rect(ABM_SETPOS));
        assert!(!returns_rect(ABM_NEW));
        assert!(!returns_rect(ABM_WINDOWPOSCHANGED));
    }
}
