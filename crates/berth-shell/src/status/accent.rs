//! The Windows accent palette, read from the user's registry.
//!
//! Personalization writes `HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Accent\
//! AccentPalette`, a `REG_BINARY` of 32 bytes: eight colours of four bytes each, in the
//! order red, green, blue, alpha (a little-endian `COLORREF` with an alpha byte). The value
//! is not documented by Microsoft. The slot order below is the one the system's own
//! `UISettings.GetColorValue` returns, which Wine's `windows.ui` tests pin down by checking
//! each `UIColorType` against the same slots
//! (<https://github.com/wine-mirror/wine/blob/master/dlls/windows.ui/tests/uisettings.c>);
//! `UIColorType` is documented at
//! <https://learn.microsoft.com/uwp/api/windows.ui.viewmanagement.uicolortype>:
//!
//! | Slot | Colour                  |
//! |------|-------------------------|
//! | 0    | `AccentLight3`          |
//! | 1    | `AccentLight2`          |
//! | 2    | `AccentLight1`          |
//! | 3    | `Accent` (the base)     |
//! | 4    | `AccentDark1`           |
//! | 5    | `AccentDark2`           |
//! | 6    | `AccentDark3`           |
//! | 7    | unused                  |
//!
//! The alpha bytes are dropped. Watching goes with the theme: Windows broadcasts
//! "ImmersiveColorSet" when the accent changes, and the status watcher re-reads then.

use std::io;
use std::sync::atomic::{AtomicBool, Ordering};

use windows::core::{w, PCWSTR};
use windows::Win32::System::Registry::{RegGetValueW, HKEY_CURRENT_USER, RRF_RT_REG_BINARY};

use crate::log::log_line;

const ACCENT_KEY: PCWSTR = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\Accent");
const PALETTE: PCWSTR = w!("AccentPalette");
/// Size of the value: eight colours of four bytes.
const PALETTE_BYTES: usize = 32;

/// The eight accent slots as `[r, g, b]`, in the order of the table in the module docs.
///
/// # Errors
/// Fails when the value is missing, is not a `REG_BINARY`, or is not 32 bytes long.
pub fn accent_palette() -> io::Result<[[u8; 3]; 8]> {
    let mut data = [0u8; PALETTE_BYTES];
    let mut size = PALETTE_BYTES as u32;
    // SAFETY: `data` holds `size` bytes and lives across the call; the strings are static.
    let status = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            ACCENT_KEY,
            PALETTE,
            RRF_RT_REG_BINARY,
            None,
            Some(data.as_mut_ptr().cast()),
            Some(&mut size),
        )
    };
    status.ok().map_err(io::Error::from)?;
    parse_palette(&data[..size as usize])
        .ok_or_else(|| io::Error::other(format!("AccentPalette is {size} bytes, not 32")))
}

/// Splits the registry value into its eight colours; `None` unless it is exactly 32 bytes.
pub(super) fn parse_palette(bytes: &[u8]) -> Option<[[u8; 3]; 8]> {
    if bytes.len() != PALETTE_BYTES {
        return None;
    }
    let mut palette = [[0u8; 3]; 8];
    let (colours, _) = bytes.as_chunks::<4>();
    for (slot, [r, g, b, _]) in palette.iter_mut().zip(colours) {
        *slot = [*r, *g, *b];
    }
    Some(palette)
}

/// The palette for the status reading: `None` when it cannot be read. The cause is logged
/// once, the first time, so that the 5 s poll does not fill the run log.
pub(super) fn read() -> Option<[[u8; 3]; 8]> {
    static LOGGED: AtomicBool = AtomicBool::new(false);
    match accent_palette() {
        Ok(palette) => Some(palette),
        Err(error) => {
            if !LOGGED.swap(true, Ordering::Relaxed) {
                log_line(&format!("status: accent palette not read: {error}"));
            }
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn thirty_two_bytes_are_eight_colours_without_alpha() {
        let bytes: Vec<u8> = (0..8u8).flat_map(|i| [i, i + 10, i + 20, 0xFF]).collect();
        let palette = parse_palette(&bytes).expect("32 bytes parse");
        assert_eq!(palette[0], [0, 10, 20]);
        assert_eq!(palette[3], [3, 13, 23]);
        assert_eq!(palette[7], [7, 17, 27]);
    }

    #[test]
    fn any_other_length_is_refused() {
        assert_eq!(parse_palette(&[0xFF; 31]), None);
        assert_eq!(parse_palette(&[0xFF; 33]), None);
        assert_eq!(parse_palette(&[]), None);
    }
}
