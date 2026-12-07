//! Images handed to the views out of the snapshot: an id that fingerprints the PNG bytes,
//! and the `data:` URL a view fetches once per id (media cover, tray icons, active app).
//!
//! It keeps nothing; each caller holds the images it still hands out.

use std::hash::{DefaultHasher, Hash, Hasher};

use base64::Engine;

/// The id of `png`: a fingerprint of its bytes, the same for the same bytes.
pub fn png_id(png: &[u8]) -> String {
    let mut hasher = DefaultHasher::new();
    png.hash(&mut hasher);
    format!("{:016x}", hasher.finish())
}

/// `png` as a `data:` URL.
pub fn png_data_url(png: &[u8]) -> String {
    let encoded = base64::engine::general_purpose::STANDARD.encode(png);
    format!("data:image/png;base64,{encoded}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_bytes_same_id_and_a_base64_url() {
        assert_eq!(png_id(b"foobar"), png_id(b"foobar"));
        assert_ne!(png_id(b"foobar"), png_id(b"fo"));
        assert_eq!(png_data_url(b"foobar"), "data:image/png;base64,Zm9vYmFy");
    }
}
