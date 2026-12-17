//! The text properties the shell keeps for a window (its AUMID, its relaunch name and
//! icon), read from the window's property store.
//!
//! Reads the store without sending a message to the window, so a frozen application
//! cannot block it. It decides nothing about what a property means.

use windows::Win32::Foundation::{HWND, PROPERTYKEY};
use windows::Win32::System::Com::CoTaskMemFree;
use windows::Win32::System::Com::StructuredStorage::{PropVariantClear, PropVariantToStringAlloc};
use windows::Win32::UI::Shell::PropertiesSystem::{IPropertyStore, SHGetPropertyStoreForWindow};

/// The text the shell stores under `key` for `hwnd`; `None` when it stores none, or an
/// empty one. Needs COM on the calling thread.
/// Source: <https://learn.microsoft.com/windows/win32/api/shellapi/nf-shellapi-shgetpropertystoreforwindow>
pub(crate) fn window_text_property(hwnd: HWND, key: &PROPERTYKEY) -> Option<String> {
    // SAFETY: a window handle by value; a stale one makes the call fail.
    let store: IPropertyStore = unsafe { SHGetPropertyStoreForWindow(hwnd) }.ok()?;
    // SAFETY: `key` is a valid PROPERTYKEY for the length of the call.
    let mut value = unsafe { store.GetValue(key) }.ok()?;
    // SAFETY: `value` was filled by GetValue; the string it yields is ours to free.
    let text = unsafe { PropVariantToStringAlloc(&value) }.ok().map(|s| {
        // SAFETY: a NUL-terminated string, read before it is freed.
        let text = unsafe { s.to_string() }.unwrap_or_default();
        // SAFETY: allocated by PropVariantToStringAlloc with the COM allocator, freed once.
        unsafe { CoTaskMemFree(Some(s.0 as *const _)) };
        text
    });
    // SAFETY: clears the value GetValue filled; PROPVARIANT has no Drop of its own.
    let _ = unsafe { PropVariantClear(&mut value) };
    text.filter(|t| !t.trim().is_empty())
}
