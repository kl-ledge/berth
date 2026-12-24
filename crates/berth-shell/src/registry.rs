//! Reading a text of the registry.

use windows::core::HSTRING;
use windows::Win32::System::Registry::{RegGetValueW, HKEY, RRF_RT_REG_SZ};

/// The text `value` of `key` under `root`, with environment variables expanded; `None` when
/// missing or blank.
pub(crate) fn string(root: HKEY, key: &str, value: &str) -> Option<String> {
    let (key, value) = (HSTRING::from(key), HSTRING::from(value));
    let mut size = 0u32;
    // First call: the size in bytes, terminator included.
    // Source: <https://learn.microsoft.com/windows/win32/api/winreg/nf-winreg-reggetvaluew#remarks>
    // SAFETY: `size` lives across the call; no data buffer is given, so only the size is
    // written. `key` and `value` are HSTRINGs, NUL-terminated, that outlive it. RRF_RT_REG_SZ
    // also expands REG_EXPAND_SZ.
    unsafe {
        RegGetValueW(
            root,
            &key,
            &value,
            RRF_RT_REG_SZ,
            None,
            None,
            Some(&mut size),
        )
    }
    .ok()
    .ok()?;
    let mut buffer = vec![0u16; (size as usize).div_ceil(2).max(1)];
    let mut size = (buffer.len() * 2) as u32;
    // SAFETY: `buffer` holds `size` bytes and lives across the call; `size` is its capacity
    // in bytes and receives the length written. `key` and `value` as above.
    unsafe {
        RegGetValueW(
            root,
            &key,
            &value,
            RRF_RT_REG_SZ,
            None,
            Some(buffer.as_mut_ptr().cast()),
            Some(&mut size),
        )
    }
    .ok()
    .ok()?;
    // The size counts the terminating NUL.
    let len = buffer.iter().position(|&c| c == 0).unwrap_or(buffer.len());
    let text = String::from_utf16_lossy(&buffer[..len]);
    (!text.trim().is_empty()).then_some(text)
}
