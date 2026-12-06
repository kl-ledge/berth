//! The cover: read from the session's thumbnail, scaled down, encoded as PNG.
//!
//! Decoding, scaling and encoding go through WinRT's `Windows.Graphics.Imaging` (WIC): it
//! reads every format players hand out (JPEG, PNG, BMP, GIF…), scales with Fant
//! interpolation, needs no extra crate, and runs here on the watcher thread, away from the
//! app. A cover is read again only when [`ArtSlot`] asks for it: a new track or a properties
//! notice, never a playback or timeline event.

use windows::core::{Interface, Result};
use windows::Graphics::Imaging::{
    BitmapAlphaMode, BitmapDecoder, BitmapEncoder, BitmapInterpolationMode, BitmapPixelFormat,
    BitmapTransform, ColorManagementMode, ExifOrientationMode,
};
use windows::Media::Control::GlobalSystemMediaTransportControlsSessionMediaProperties as Properties;
use windows::Storage::Streams::{DataReader, IRandomAccessStream, InMemoryRandomAccessStream};
use windows::Win32::Foundation::E_INVALIDARG;

use super::ART_MAX_PX;

/// Reads a track's cover may take: players publish the thumbnail after the title.
const ART_TRIES: u32 = 5;
/// A thumbnail bigger than this is not a cover; it is left out.
const THUMBNAIL_MAX_BYTES: u64 = 16 * 1024 * 1024;

/// Title, artist and album: the track a cover belongs to.
pub(super) type TrackKey = (String, String, String);

/// The cover of the track read last, and how many more reads may still bring it.
#[derive(Debug, Default)]
pub(super) struct ArtSlot {
    key: Option<TrackKey>,
    png: Option<Vec<u8>>,
    tries: u32,
}

impl ArtSlot {
    /// Whether to read the cover of `key` now. A new track drops the old cover and starts
    /// [`ART_TRIES`] reads; a properties notice starts them again and keeps the cover shown.
    pub(super) fn wants_read(&mut self, key: &TrackKey, properties_changed: bool) -> bool {
        if self.key.as_ref() != Some(key) {
            self.key = Some(key.clone());
            self.png = None;
            self.tries = ART_TRIES;
        } else if properties_changed {
            self.tries = ART_TRIES;
        }
        self.tries > 0
    }

    /// Records a read: a cover ends the reads, nothing uses one try up.
    pub(super) fn settle(&mut self, read: Option<Vec<u8>>) {
        match read {
            Some(png) => {
                self.png = Some(png);
                self.tries = 0;
            }
            None => self.tries = self.tries.saturating_sub(1),
        }
    }

    /// The cover held for the current track.
    pub(super) fn png(&self) -> Option<Vec<u8>> {
        self.png.clone()
    }
}

/// The track's cover as PNG within [`ART_MAX_PX`]; `None` when the player gives none or it
/// cannot be read.
pub(super) fn read_png(props: &Properties) -> Option<Vec<u8>> {
    let stream = props.Thumbnail().ok()?.OpenReadAsync().ok()?.join().ok()?;
    let stream: IRandomAccessStream = stream.cast().ok()?;
    if stream.Size().ok()? > THUMBNAIL_MAX_BYTES {
        return None;
    }
    png_within(&stream, ART_MAX_PX).ok()
}

/// Decodes the image in `stream` and encodes it again as PNG, scaled down so that neither
/// side exceeds `max` pixels.
///
/// # Errors
/// Fails when the stream holds no image Windows can decode, or the image is empty.
pub(super) fn png_within(stream: &IRandomAccessStream, max: u32) -> Result<Vec<u8>> {
    let decoder = BitmapDecoder::CreateAsync(stream)?.join()?;
    let (width, height) = fit(decoder.PixelWidth()?, decoder.PixelHeight()?, max)
        .ok_or_else(|| windows::core::Error::new(E_INVALIDARG, "empty image"))?;
    let transform = BitmapTransform::new()?;
    transform.SetScaledWidth(width)?;
    transform.SetScaledHeight(height)?;
    transform.SetInterpolationMode(BitmapInterpolationMode::Fant)?;
    let pixels = decoder
        .GetPixelDataTransformedAsync(
            BitmapPixelFormat::Bgra8,
            BitmapAlphaMode::Straight,
            &transform,
            ExifOrientationMode::IgnoreExifOrientation,
            ColorManagementMode::ColorManageToSRgb,
        )?
        .join()?
        .DetachPixelData()?;
    encode_png(&pixels, width, height)
}

/// Encodes straight-alpha BGRA pixels as PNG.
fn encode_png(bgra: &[u8], width: u32, height: u32) -> Result<Vec<u8>> {
    let out = InMemoryRandomAccessStream::new()?;
    let encoder = BitmapEncoder::CreateAsync(BitmapEncoder::PngEncoderId()?, &out)?.join()?;
    encoder.SetPixelData(
        BitmapPixelFormat::Bgra8,
        BitmapAlphaMode::Straight,
        width,
        height,
        96.0,
        96.0,
        bgra,
    )?;
    encoder.FlushAsync()?.join()?;
    let size = u32::try_from(out.Size()?).map_err(|_| windows::core::Error::from(E_INVALIDARG))?;
    let reader = DataReader::CreateDataReader(&out.GetInputStreamAt(0)?)?;
    reader.LoadAsync(size)?.join()?;
    let mut png = vec![0; size as usize];
    reader.ReadBytes(&mut png)?;
    Ok(png)
}

/// The size of a `width` × `height` image scaled down to fit `max` × `max`, keeping its
/// proportions; a smaller image keeps its size. `None` for an empty image.
fn fit(width: u32, height: u32, max: u32) -> Option<(u32, u32)> {
    if width == 0 || height == 0 {
        return None;
    }
    let long = width.max(height);
    if long <= max {
        return Some((width, height));
    }
    let scale = |side: u32| {
        let scaled = (f64::from(side) * f64::from(max) / f64::from(long)).round();
        // Within 1..=max by construction: side <= long.
        (scaled as u32).max(1)
    };
    Some((scale(width), scale(height)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(title: &str) -> TrackKey {
        (title.into(), "Artist".into(), "Album".into())
    }

    #[test]
    fn fit_scales_the_longer_side_down_to_max() {
        assert_eq!(fit(1200, 1200, 352), Some((352, 352)));
        assert_eq!(fit(704, 352, 352), Some((352, 176)));
        assert_eq!(fit(300, 900, 352), Some((117, 352)));
    }

    #[test]
    fn fit_keeps_small_images_and_refuses_empty_ones() {
        assert_eq!(fit(300, 200, 352), Some((300, 200)));
        assert_eq!(fit(352, 10, 352), Some((352, 10)));
        assert_eq!(fit(0, 10, 352), None);
        assert_eq!(fit(5000, 1, 352), Some((352, 1)));
    }

    #[test]
    fn a_new_track_drops_the_cover_and_reads_until_one_comes() {
        let mut slot = ArtSlot::default();
        assert!(slot.wants_read(&key("A"), false));
        slot.settle(None);
        assert!(slot.wants_read(&key("A"), false));
        slot.settle(Some(vec![1]));
        assert_eq!(slot.png(), Some(vec![1]));
        assert!(!slot.wants_read(&key("A"), false));
        assert!(slot.wants_read(&key("B"), false));
        assert_eq!(slot.png(), None);
    }

    #[test]
    fn reads_stop_after_the_tries_until_a_properties_notice() {
        let mut slot = ArtSlot::default();
        for _ in 0..ART_TRIES {
            assert!(slot.wants_read(&key("A"), false));
            slot.settle(None);
        }
        assert!(!slot.wants_read(&key("A"), false));
        assert!(slot.wants_read(&key("A"), true));
    }

    #[test]
    fn a_properties_notice_keeps_the_cover_shown_while_reading_again() {
        let mut slot = ArtSlot::default();
        slot.wants_read(&key("A"), false);
        slot.settle(Some(vec![1]));
        assert!(slot.wants_read(&key("A"), true));
        slot.settle(None);
        assert_eq!(slot.png(), Some(vec![1]));
    }

    /// A `width` × `height` PNG in a stream, as a player would hand it out.
    fn png_stream(width: u32, height: u32) -> IRandomAccessStream {
        let pixels = vec![0x80; (width * height * 4) as usize];
        let png = encode_png(&pixels, width, height).unwrap();
        let stream = InMemoryRandomAccessStream::new().unwrap();
        let writer = windows::Storage::Streams::DataWriter::CreateDataWriter(&stream).unwrap();
        writer.WriteBytes(&png).unwrap();
        writer.StoreAsync().unwrap().join().unwrap();
        writer.DetachStream().unwrap();
        stream.Seek(0).unwrap();
        stream.cast().unwrap()
    }

    fn png_size(png: &[u8]) -> (u32, u32) {
        assert_eq!(&png[..8], b"\x89PNG\r\n\x1a\n");
        let be = |at: usize| u32::from_be_bytes(png[at..at + 4].try_into().unwrap());
        (be(16), be(20))
    }

    #[test]
    fn a_large_cover_comes_out_as_a_png_within_max() {
        let png = png_within(&png_stream(800, 400), ART_MAX_PX).unwrap();
        assert_eq!(png_size(&png), (352, 176));
    }

    #[test]
    fn a_small_cover_keeps_its_size() {
        let png = png_within(&png_stream(64, 64), ART_MAX_PX).unwrap();
        assert_eq!(png_size(&png), (64, 64));
    }

    #[test]
    fn a_stream_without_an_image_is_an_error() {
        let stream = InMemoryRandomAccessStream::new().unwrap();
        assert!(png_within(&stream.cast().unwrap(), ART_MAX_PX).is_err());
    }
}
