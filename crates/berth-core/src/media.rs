//! The now-playing state published to the music widget.

use serde::{Deserialize, Serialize};

/// What the system media session is playing.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MediaState {
    /// Track title.
    pub title: String,
    /// Track artist.
    pub artist: String,
    /// Whether playback is running.
    pub playing: bool,
    /// Playback position in milliseconds.
    pub position_ms: u64,
    /// Track length in milliseconds.
    pub duration_ms: u64,
    /// Fingerprint of the cover art, when there is one. The art itself is not
    /// part of the snapshot: views fetch it once per id from the app.
    pub art_id: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn media_state_serializes_in_camel_case_with_an_art_id() {
        let state = MediaState {
            title: "Teardrop".into(),
            artist: "Massive Attack".into(),
            playing: true,
            position_ms: 1,
            duration_ms: 2,
            art_id: Some("9f2c".into()),
        };
        assert_eq!(
            serde_json::to_string(&state).unwrap(),
            r#"{"title":"Teardrop","artist":"Massive Attack","playing":true,"positionMs":1,"durationMs":2,"artId":"9f2c"}"#
        );
    }
}
