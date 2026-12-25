//! SigmaOS-media-player — playlist engine: M3U/PLS parsing, playback queue
//! with repeat/shuffle, and persistent state.
//!
//! Inspired by `amarok`, `exaile`, and `vlc`'s playlist/queue model.
//! Playback itself is delegated to external players (mpv/celluloid) — this
//! crate owns the queue/playlist logic, not the decoder.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod playlist;
pub mod queue;
pub mod track;

pub use playlist::{load as load_playlist, parse as parse_playlist, PlaylistError, PlaylistFormat};
pub use queue::{Queue, Repeat};
pub use track::{split_artist_title, Track};

use serde::{Deserialize, Serialize};
use std::path::Path;

/// Serializable player state for persistence.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PlayerState {
    /// Active queue.
    pub queue: Queue,
    /// Source playlist path, if loaded from one.
    #[serde(default)]
    pub source: Option<String>,
}

/// Load player state JSON (missing/corrupt → default empty).
pub fn load_state(path: &Path) -> PlayerState {
    match std::fs::read_to_string(path) {
        Ok(t) => serde_json::from_str(&t).unwrap_or_else(|_| PlayerState {
            queue: Queue::new(Vec::new()),
            source: None,
        }),
        Err(_) => PlayerState {
            queue: Queue::new(Vec::new()),
            source: None,
        },
    }
}

/// Save player state atomically.
pub fn save_state(path: &Path, state: &PlayerState) -> std::io::Result<()> {
    if let Some(p) = path.parent() {
        std::fs::create_dir_all(p)?;
    }
    let tmp = path.with_extension("tmp");
    std::fs::write(&tmp, serde_json::to_string_pretty(state)?)?;
    std::fs::rename(&tmp, path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn state_missing_file_defaults() {
        // Arrange
        let p = std::env::temp_dir().join(format!("mp-state-{}", std::process::id()));
        let _ = std::fs::remove_file(&p);
        // Act
        let s = load_state(&p);
        // Assert
        assert!(s.queue.tracks.is_empty());
        assert!(s.source.is_none());
        let _ = std::fs::remove_file(&p);
    }

    #[test]
    fn state_save_load_roundtrip() {
        // Arrange
        let dir = std::env::temp_dir().join(format!("mp-state-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let p = dir.join("state.json");
        let mut q = Queue::new(vec![Track::from_location("/a.mp3")]);
        q.set_repeat(Repeat::All);
        let s = PlayerState {
            queue: q,
            source: Some("/list.m3u".into()),
        };
        // Act
        save_state(&p, &s).unwrap();
        let back = load_state(&p);
        // Assert
        assert_eq!(back, s);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
