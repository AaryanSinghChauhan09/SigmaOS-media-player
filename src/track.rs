//! Track model + filename metadata heuristics.

use serde::{Deserialize, Serialize};
use std::path::Path;

/// A playable item.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Track {
    /// Path or URI as stored in the playlist.
    pub location: String,
    /// Display title (EXTINF/title tag or filename stem).
    pub title: String,
    /// Artist when known (tag or "Artist - Title" filename split).
    #[serde(default)]
    pub artist: Option<String>,
    /// Album when known.
    #[serde(default)]
    pub album: Option<String>,
    /// Duration in seconds (-1 = unknown/stream).
    #[serde(default = "unknown_duration")]
    pub duration_secs: i64,
}

fn unknown_duration() -> i64 {
    -1
}

impl Track {
    /// Build a track from a bare location, guessing title/artist from the name.
    pub fn from_location(location: &str) -> Self {
        let title = Path::new(location)
            .file_stem()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_else(|| location.to_string());
        let (artist, title) = split_artist_title(&title);
        Self {
            location: location.to_string(),
            title,
            artist,
            album: None,
            duration_secs: unknown_duration(),
        }
    }
}

/// Split "Artist - Title" / "Artist – Title" / "Artist - Title [feat. X]".
pub fn split_artist_title(stem: &str) -> (Option<String>, String) {
    for sep in [" - ", " – ", " — "] {
        if let Some((a, t)) = stem.split_once(sep) {
            let a = a.trim();
            let t = t.trim();
            if !a.is_empty() && !t.is_empty() {
                return (Some(a.to_string()), t.to_string());
            }
        }
    }
    (None, stem.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn from_location_uses_stem() {
        // Arrange + Act
        let t = Track::from_location("/music/Artist - Song.flac");
        // Assert
        assert_eq!(t.artist.as_deref(), Some("Artist"));
        assert_eq!(t.title, "Song");
    }

    #[test]
    fn split_plain_name() {
        // Arrange + Act
        let (a, t) = split_artist_title("song");
        // Assert
        assert!(a.is_none());
        assert_eq!(t, "song");
    }

    #[test]
    fn split_en_dash() {
        // Arrange + Act
        let (a, t) = split_artist_title("Band – Track");
        // Assert
        assert_eq!(a.as_deref(), Some("Band"));
        assert_eq!(t, "Track");
    }
}
