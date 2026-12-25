//! Playlist parsers — M3U/M3U8 (EXTM3U) and PLS.

use crate::track::Track;
use std::path::{Path, PathBuf};

/// Detected playlist format.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlaylistFormat {
    /// M3U/M3U8 extended playlist.
    M3u,
    /// PLS playlist.
    Pls,
}

impl PlaylistFormat {
    /// Canonical name.
    pub fn name(self) -> &'static str {
        match self {
            PlaylistFormat::M3u => "m3u",
            PlaylistFormat::Pls => "pls",
        }
    }
}

/// Detect format from content.
pub fn detect(text: &str) -> Option<PlaylistFormat> {
    let head = text.trim_start();
    if head.starts_with("#EXTM3U") {
        return Some(PlaylistFormat::M3u);
    }
    if head.starts_with("[playlist]") {
        return Some(PlaylistFormat::Pls);
    }
    // Bare list of paths → treat as M3U without header
    if head
        .lines()
        .any(|l| !l.trim().is_empty() && !l.starts_with('#'))
    {
        return Some(PlaylistFormat::M3u);
    }
    None
}

/// Parse playlist text; `base` resolves relative paths to absolute form
/// (kept as given when already absolute/URI).
pub fn parse(text: &str, base: &Path) -> Result<Vec<Track>, PlaylistError> {
    match detect(text) {
        Some(PlaylistFormat::M3u) => Ok(parse_m3u(text, base)),
        Some(PlaylistFormat::Pls) => parse_pls(text),
        None => Err(PlaylistError::UnknownFormat),
    }
}

fn parse_m3u(text: &str, base: &Path) -> Vec<Track> {
    let mut tracks = Vec::new();
    let mut pending_duration: i64 = -1;
    let mut pending_title: Option<String> = None;
    for raw in text.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            if let Some(rest) = line.strip_prefix("#EXTINF:") {
                // #EXTINF:123,Artist - Title
                let (dur, title) = rest.split_once(',').unwrap_or((rest, ""));
                pending_duration = dur.trim().parse().unwrap_or(-1);
                let t = title.trim();
                pending_title = if t.is_empty() {
                    None
                } else {
                    Some(t.to_string())
                };
            }
            continue;
        }
        let location = resolve_location(line, base);
        let mut track = Track::from_location(&location);
        track.location = location;
        if pending_duration >= 0 {
            track.duration_secs = pending_duration;
        }
        if let Some(t) = pending_title.take() {
            // EXTINF title may be "Artist - Title" — reuse the splitter
            let (artist, title) = crate::track::split_artist_title(&t);
            track.title = title;
            if artist.is_some() {
                track.artist = artist;
            }
        }
        pending_duration = -1;
        tracks.push(track);
    }
    tracks
}

fn parse_pls(text: &str) -> Result<Vec<Track>, PlaylistError> {
    let mut files: Vec<(u32, String)> = Vec::new();
    let mut titles: Vec<(u32, String)> = Vec::new();
    let mut lengths: Vec<(u32, i64)> = Vec::new();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('[') || line.starts_with(';') {
            continue;
        }
        if let Some((k, v)) = line.split_once('=') {
            let k = k.trim();
            let v = v.trim();
            if let Some(rest) = k.strip_prefix("File") {
                if let Ok(n) = rest.parse::<u32>() {
                    files.push((n, v.to_string()));
                }
            } else if let Some(rest) = k.strip_prefix("Title") {
                if let Ok(n) = rest.parse::<u32>() {
                    titles.push((n, v.to_string()));
                }
            } else if let Some(rest) = k.strip_prefix("Length") {
                if let Ok(n) = rest.parse::<u32>() {
                    lengths.push((n, v.parse().unwrap_or(-1)));
                }
            }
        }
    }
    if files.is_empty() {
        return Err(PlaylistError::Empty);
    }
    files.sort_by_key(|(n, _)| *n);
    let title_of = |n: u32| -> Option<String> {
        titles
            .iter()
            .find(|(tn, _)| *tn == n)
            .map(|(_, v)| v.clone())
    };
    let len_of = |n: u32| -> i64 {
        lengths
            .iter()
            .find(|(ln, _)| *ln == n)
            .map(|(_, v)| *v)
            .unwrap_or(-1)
    };
    let mut tracks = Vec::new();
    for (n, loc) in files {
        let mut t = Track::from_location(&loc);
        t.location = loc;
        if let Some(title) = title_of(n) {
            if !title.is_empty() {
                let (artist, tt) = crate::track::split_artist_title(&title);
                t.title = tt;
                if artist.is_some() {
                    t.artist = artist;
                }
            }
        }
        t.duration_secs = len_of(n);
        tracks.push(t);
    }
    Ok(tracks)
}

fn resolve_location(loc: &str, base: &Path) -> String {
    if loc.contains("://") || loc.starts_with('/') || loc.starts_with('~') {
        return loc.to_string();
    }
    // relative to playlist dir
    let joined = if base.as_os_str().is_empty() {
        PathBuf::from(loc)
    } else {
        base.join(loc)
    };
    joined.to_string_lossy().to_string()
}

/// Errors.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum PlaylistError {
    /// Could not detect a known format.
    #[error("unrecognized playlist format")]
    UnknownFormat,
    /// Playlist parsed but contains no tracks.
    #[error("playlist is empty")]
    Empty,
    /// I/O failure.
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
}

/// Load + parse a playlist file.
pub fn load(path: &Path) -> Result<Vec<Track>, PlaylistError> {
    let text = std::fs::read_to_string(path)?;
    let base = path.parent().unwrap_or_else(|| Path::new(""));
    parse(&text, base)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_m3u_with_extinf() {
        // Arrange
        let text = "#EXTM3U\n#EXTINF:213,Artist - Song Title\n/music/a.mp3\n#EXTINF:-1,Stream\nhttp://x/radio\n";
        // Act
        let tracks = parse(text, Path::new("/base")).unwrap();
        // Assert
        assert_eq!(tracks.len(), 2);
        assert_eq!(tracks[0].title, "Song Title");
        assert_eq!(tracks[0].artist.as_deref(), Some("Artist"));
        assert_eq!(tracks[0].duration_secs, 213);
        assert_eq!(tracks[1].duration_secs, -1);
        assert_eq!(tracks[1].location, "http://x/radio");
    }

    #[test]
    fn parse_m3u_relative_paths_resolved() {
        // Arrange
        let text = "#EXTM3U\nsong.mp3\nsub/dir/other.flac\n";
        // Act
        let tracks = parse(text, Path::new("/music")).unwrap();
        // Assert
        assert_eq!(tracks[0].location, "/music/song.mp3");
        assert_eq!(tracks[1].location, "/music/sub/dir/other.flac");
    }

    #[test]
    fn parse_pls() {
        // Arrange
        let text = "[playlist]\nNumberOfEntries=2\nFile1=/a.mp3\nTitle1=First\nLength1=100\nFile2=/b.mp3\nTitle2=Second\nLength2=-1\nVersion=2\n";
        // Act
        let tracks = parse(text, Path::new("")).unwrap();
        // Assert
        assert_eq!(tracks.len(), 2);
        assert_eq!(tracks[0].title, "First");
        assert_eq!(tracks[0].duration_secs, 100);
        assert_eq!(tracks[1].title, "Second");
    }

    #[test]
    fn detect_formats() {
        assert_eq!(
            detect("#EXTM3U\n#EXTINF:1,x\na.mp3"),
            Some(PlaylistFormat::M3u)
        );
        assert_eq!(detect("[playlist]\nFile1=x"), Some(PlaylistFormat::Pls));
        assert_eq!(detect(""), None);
    }

    #[test]
    fn empty_playlist_errors() {
        // Arrange
        let text = "[playlist]\nNumberOfEntries=0\n";
        // Act
        let res = parse(text, Path::new(""));
        // Assert
        assert!(matches!(res, Err(PlaylistError::Empty)));
    }
}
