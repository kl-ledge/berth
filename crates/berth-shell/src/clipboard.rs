//! Text put on the clipboard, as Unicode text (`CF_UNICODETEXT`).
//!
//! It only writes; it never reads the user's clipboard, and offers no other format.

use std::io;
use std::thread;
use std::time::Duration;

use windows::core::h;
use windows::Win32::Foundation::{GlobalFree, HANDLE, HGLOBAL, HWND};
use windows::Win32::System::DataExchange::{
    CloseClipboard, EmptyClipboard, OpenClipboard, SetClipboardData,
};
use windows::Win32::System::Memory::{GlobalAlloc, GlobalLock, GlobalUnlock, GMEM_MOVEABLE};
use windows::Win32::System::Ole::CF_UNICODETEXT;
use windows::Win32::UI::WindowsAndMessaging::DestroyWindow;

use crate::hidden_window;

/// Attempts in total at opening the clipboard, and the pause between two: another
/// application may hold it open for a moment.
const OPEN_ATTEMPTS: u32 = 5;
const OPEN_PAUSE: Duration = Duration::from_millis(20);

/// Puts `text` on the clipboard as Unicode text, in place of whatever it held.
///
/// Makes 5 attempts in total at opening the clipboard, 20 ms apart, while another
/// application holds it open. The text is ready before the clipboard is emptied, so a
/// failure past that point is the clipboard's own.
///
/// # Errors
/// When the owner window cannot be created, the clipboard stays held, or memory or the
/// clipboard refuses the text.
pub fn set_clipboard_text(text: &str) -> io::Result<()> {
    let memory = text_memory(text)?;
    let owner = OwnerWindow::create().inspect_err(|_| free(memory))?;
    open_clipboard(Some(owner.0)).inspect_err(|_| free(memory))?;
    // SAFETY: the clipboard is open by this thread (just above) and closed below.
    let set = unsafe {
        EmptyClipboard()
            .and_then(|()| SetClipboardData(CF_UNICODETEXT.0.into(), Some(HANDLE(memory.0))))
    };
    // SAFETY: opened above by this thread.
    let _ = unsafe { CloseClipboard() };
    // Once SetClipboardData succeeds the system owns the memory; until then it is ours.
    // Source: <https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-setclipboarddata>
    set.map(|_| ()).inspect_err(|_| free(memory))?;
    Ok(())
}

/// A message-only window that owns the clipboard while the text is set, destroyed when
/// dropped. Opened with no window, EmptyClipboard sets the clipboard owner to NULL,
/// "which causes SetClipboardData to fail".
/// Source: <https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-openclipboard>
///
/// The text stays on the clipboard once its owner is gone: only delayed rendering needs
/// the owner alive, and this module renders nothing late.
/// Source: <https://learn.microsoft.com/windows/win32/dataxchg/clipboard-operations> (Delayed Rendering)
struct OwnerWindow(HWND);

impl OwnerWindow {
    /// Creates the window on this thread, of the system `STATIC` class: it needs no
    /// window procedure of its own, and a message-only window gets no broadcast. Drop
    /// destroys it on this same thread.
    fn create() -> io::Result<OwnerWindow> {
        hidden_window::message_only(h!("STATIC"), h!("Berth clipboard"), None).map(OwnerWindow)
    }
}

impl Drop for OwnerWindow {
    fn drop(&mut self) {
        // SAFETY: created by this thread in `create` and destroyed once, here; HWND is not
        // Send, so the value never left the thread.
        let _ = unsafe { DestroyWindow(self.0) };
    }
}

/// Opens the clipboard for this thread, associated with `owner`, retrying while it is held.
fn open_clipboard(owner: Option<HWND>) -> io::Result<()> {
    let mut attempt = 1;
    loop {
        // SAFETY: no pointers; `owner` is a live window of this thread, or none to read.
        match unsafe { OpenClipboard(owner) } {
            Ok(()) => return Ok(()),
            Err(_) if attempt < OPEN_ATTEMPTS => {
                attempt += 1;
                thread::sleep(OPEN_PAUSE);
            }
            Err(error) => return Err(error.into()),
        }
    }
}

/// `text` as NUL-terminated UTF-16 in movable global memory, the form `CF_UNICODETEXT`
/// requires.
/// Source: <https://learn.microsoft.com/windows/win32/dataxchg/standard-clipboard-formats>
fn text_memory(text: &str) -> io::Result<HGLOBAL> {
    let units: Vec<u16> = text.encode_utf16().chain([0]).collect();
    let bytes = units.len() * size_of::<u16>();
    // SAFETY: no pointers; the memory is freed by `free` or handed to the clipboard.
    let memory = unsafe { GlobalAlloc(GMEM_MOVEABLE, bytes) }?;
    // SAFETY: `memory` was just allocated, movable, and is locked once.
    let target = unsafe { GlobalLock(memory) }.cast::<u16>();
    if target.is_null() {
        free(memory);
        return Err(io::Error::last_os_error());
    }
    // SAFETY: the block holds `bytes` bytes, `units.len()` UTF-16 units, and global memory
    // is aligned for them; the source does not overlap it.
    unsafe { std::ptr::copy_nonoverlapping(units.as_ptr(), target, units.len()) };
    // SAFETY: balances the lock above. It reports an "error" with NO_ERROR when the lock
    // count reaches zero, which is the expected case.
    let _ = unsafe { GlobalUnlock(memory) };
    Ok(memory)
}

fn free(memory: HGLOBAL) {
    // SAFETY: memory this module allocated and still owns, freed once.
    let _ = unsafe { GlobalFree(Some(memory)) };
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::Win32::System::DataExchange::GetClipboardData;

    #[test]
    #[ignore = "overwrites the user's clipboard"]
    fn clipboard_round_trip() {
        set_clipboard_text("berth 84 é").unwrap();
        assert_eq!(read_clipboard_text().as_deref(), Some("berth 84 é"));
    }

    fn read_clipboard_text() -> Option<String> {
        open_clipboard(None).ok()?;
        // SAFETY: the clipboard is open by this thread; the handle stays the system's and
        // is only read while locked, then the clipboard is closed.
        let text = unsafe {
            let text = GetClipboardData(CF_UNICODETEXT.0.into())
                .ok()
                .and_then(|data| {
                    let memory = HGLOBAL(data.0);
                    let units = GlobalLock(memory).cast::<u16>();
                    if units.is_null() {
                        return None;
                    }
                    let len = (0..).take_while(|&i| *units.add(i) != 0).count();
                    let text = String::from_utf16_lossy(std::slice::from_raw_parts(units, len));
                    let _ = GlobalUnlock(memory);
                    Some(text)
                });
            let _ = CloseClipboard();
            text
        };
        text
    }
}
