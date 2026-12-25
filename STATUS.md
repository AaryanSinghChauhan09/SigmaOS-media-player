# SigmaOS-media-player — Status

> **Last Inspected:** 2026-12-25 | **Component ID:** `sigmaos-media-player` | **License:** `GPL-3.0-or-later`

## 1. Current Working Status

- **Description:** Playlist/queue engine — M3U/PLS parsing, repeat modes, deterministic seeded shuffle, persistent state
- **Working State:** **Implemented — engine + CLI complete**
- **Declared Maturity:** `Beta`
- **Test Evidence:** 18 unit tests (EXTINF/PLS parse, relative-path resolution, artist-title split, queue advance/retreat/jump bounds, repeat off/all/one, deterministic seeded shuffle permutation + full coverage, state JSON roundtrip); fmt/clippy clean; e2e verified: load→status→next→shuffle→repeat against a fixture M3U
- **Primary Language & Build:** `Rust` (`Cargo.toml`)

## 2. Architecture

- `src/track.rs` — `Track` model + "Artist - Title" filename/EXTINF heuristics.
- `src/playlist.rs` — `detect` (EXTM3U/[playlist]/bare list), `parse_m3u` (EXTINF duration+title, relative resolution vs playlist dir, URI passthrough), `parse_pls` (FileN/TitleN/LengthN), `load`.
- `src/queue.rs` — `Queue` with cursor-based `advance`/`retreat`/`jump`, `Repeat` off/all/one, deterministic Fisher-Yates `shuffled_order` (xorshift64*, seed-stable), JSON state.
- `src/lib.rs` — `PlayerState` + atomic `load_state`/`save_state`.
- `src/main.rs` — `sigmaos-media-player` CLI.

## 3. What's next

- Playback delegation: emit mpv/celluloid argv for the current track (`--player` flag), gapless handoff.
- XSPF + ASX + podcast RSS playlist formats.
- Media-library scanner (ID3/FLAC/Vorbis tag reading via `lofty`).
- GUI player pane + MPRIS2 `org.mpris.MediaPlayer2` D-Bus interface.
