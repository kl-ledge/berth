//! The current cover of the media session, kept out of the snapshot.
//!
//! The snapshot carries only the cover's id, a fingerprint of its PNG bytes. The cover is
//! encoded as a `data:` URL once per distinct image and handed out by [`Covers::art`] while
//! its id is current, for the `media_art` command.

use std::hash::{DefaultHasher, Hash, Hasher};

use base64::Engine;
use berth_core::media::MediaState;
use berth_shell::NowPlaying;

/// The current cover: its id and its data URL.
struct Art {
    id: String,
    url: String,
}

/// The current cover, if the session has one.
#[derive(Default)]
pub(super) struct Covers {
    art: Option<Art>,
}

impl Covers {
    /// The state the snapshot carries for `now`; its cover becomes the current one.
    pub(super) fn state_of(&mut self, now: NowPlaying) -> MediaState {
        self.set_art(now.art_png.as_deref());
        MediaState {
            art_id: self.art.as_ref().map(|art| art.id.clone()),
            title: now.title,
            artist: now.artist,
            playing: now.playing,
            position_ms: now.position_ms,
            duration_ms: now.duration_ms,
        }
    }

    /// Makes `png` the current cover, encoding it only when its bytes changed.
    fn set_art(&mut self, png: Option<&[u8]>) {
        let Some(png) = png else {
            self.art = None;
            return;
        };
        let mut hasher = DefaultHasher::new();
        png.hash(&mut hasher);
        let id = format!("{:016x}", hasher.finish());
        if self.art.as_ref().is_some_and(|art| art.id == id) {
            return;
        }
        let encoded = base64::engine::general_purpose::STANDARD.encode(png);
        self.art = Some(Art {
            id,
            url: format!("data:image/png;base64,{encoded}"),
        });
    }

    /// The cover's data URL while `id` is the current cover, else `None`.
    pub(super) fn art(&self, id: &str) -> Option<String> {
        self.art
            .as_ref()
            .filter(|art| art.id == id)
            .map(|art| art.url.clone())
    }
}

#[cfg(test)]
mod tests {
    use berth_core::core::Core;
    use berth_core::layout::{MonitorId, MonitorInfo, Rect};
    use berth_core::settings::Settings;

    use super::*;

    fn playing(art_png: Option<&[u8]>) -> NowPlaying {
        NowPlaying {
            title: "Teardrop".into(),
            artist: "Massive Attack".into(),
            playing: true,
            position_ms: 0,
            duration_ms: 300_000,
            art_png: art_png.map(<[u8]>::to_vec),
        }
    }

    #[test]
    fn a_snapshot_never_contains_a_data_url() {
        let mut covers = Covers::default();
        let state = covers.state_of(playing(Some(b"\x89PNG cover bytes")));
        let monitor = MonitorInfo {
            id: MonitorId("m".into()),
            work: Rect {
                x: 0,
                y: 0,
                w: 1920,
                h: 1080,
            },
            dpi_scale: 1.0,
            primary: true,
        };
        let mut core = Core::new(Settings::default(), vec![monitor], "0");
        core.set_media(Some(state));
        let json = serde_json::to_string(&core.snapshot()).unwrap();
        assert!(json.contains(r#""artId":""#));
        assert!(!json.contains("data:"));
    }

    #[test]
    fn media_art_answers_the_current_id_only() {
        let mut covers = Covers::default();
        let first = covers.state_of(playing(Some(b"foobar"))).art_id.unwrap();
        assert_eq!(
            covers.art(&first).as_deref(),
            Some("data:image/png;base64,Zm9vYmFy")
        );
        let second = covers.state_of(playing(Some(b"fo"))).art_id.unwrap();
        assert_ne!(first, second);
        assert_eq!(covers.art(&first), None);
        assert_eq!(
            covers.art(&second).as_deref(),
            Some("data:image/png;base64,Zm8=")
        );
        assert_eq!(covers.state_of(playing(None)).art_id, None);
        assert_eq!(covers.art(&second), None);
        assert_eq!(covers.art("unknown"), None);
    }

    #[test]
    fn the_same_art_keeps_its_id_and_is_not_encoded_again() {
        let mut covers = Covers::default();
        let id = covers.state_of(playing(Some(b"cover"))).art_id.unwrap();
        // Swap the cached URL: getting it back proves no new encoding happened.
        covers.art.as_mut().unwrap().url = "cached".into();
        assert_eq!(
            covers.state_of(playing(Some(b"cover"))).art_id.as_deref(),
            Some(id.as_str())
        );
        assert_eq!(covers.art(&id).as_deref(), Some("cached"));
    }
}
