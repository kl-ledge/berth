//! The colour the placement preview's frame is drawn in: Berth's accent of the worn theme,
//! read from the value [`super::follow_accent`] recorded for the views.

/// Corail, Berth's default accent (`--accent` in tokens.css), light then dark: the frame's
/// colour before the first snapshot records one.
const CORAL: [[u8; 3]; 2] = [[0xd6, 0x54, 0x3d], [0xf2, 0x7a, 0x63]];

/// The accent recorded now for the dark theme or the light one (`dark`), Corail when none
/// is recorded yet.
pub fn accent_rgb(dark: bool) -> [u8; 3] {
    let recorded = super::ACCENT
        .lock()
        .ok()
        .and_then(|param| accent_of(&param, dark));
    recorded.unwrap_or(CORAL[usize::from(dark)])
}

/// The accent of the dark or light pair (`dark`) in an `accentset` value
/// ([`super::accent_param`]: light accent, ink, hover, then dark accent, ink, hover);
/// `None` when that value is missing or not `rrggbb`.
fn accent_of(param: &str, dark: bool) -> Option<[u8; 3]> {
    let hex = param.split(',').nth(if dark { 3 } else { 0 })?;
    if hex.len() != 6 || !hex.is_ascii() {
        return None;
    }
    let channel = |i: usize| u8::from_str_radix(&hex[i..i + 2], 16).ok();
    Some([channel(0)?, channel(2)?, channel(4)?])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_frame_is_the_accent_of_the_worn_theme() {
        let param = "d6543d,ffffff,c4442e,f27a63,250e0a,e06a54";
        assert_eq!(accent_of(param, false), Some([0xd6, 0x54, 0x3d]));
        assert_eq!(accent_of(param, true), Some([0xf2, 0x7a, 0x63]));
        assert_eq!(accent_of("", false), None);
    }
}
