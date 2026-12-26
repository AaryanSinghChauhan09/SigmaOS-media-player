# SigmaOS-media-player

Playlist and playback-queue engine for SigmaOS — M3U/M3U8/PLS parsing,
repeat/shuffle queue, persistent player state.

Inspired by `amarok`, `exaile`, and `vlc`'s playlist model. This crate
owns queue/playlist logic; actual decode/playback is delegated to
external players (mpv/celluloid) via the emitted track list.

## Commands

```sh
sigmaos-media-player info <playlist.m3u|pls> [--json]
sigmaos-media-player load <playlist>     # into player state
sigmaos-media-player status [--json]
sigmaos-media-player now-playing
sigmaos-media-player next | prev | jump <n>
sigmaos-media-player shuffle on|off [--seed N]   # deterministic order
sigmaos-media-player repeat off|all|one
```

State persists at `~/.local/state/sigmaos-media-player/state.json`
(override with `--state`).

## Build & Test

```sh
cargo build
cargo test            # 18 tests
cargo clippy --all-targets -- -D warnings
cargo fmt --check
```

- **Category:** Multimedia
- **Language:** Rust
- **License:** GPL-3.0-or-later
- **Provides:** `sigmaos-media-player`

Part of the [SigmaOS](https://github.com/AaryanSinghChauhan09/SigmaOS)
multi-repository component ecosystem.

## See Also

- [SigmaOS](https://github.com/AaryanSinghChauhan09/SigmaOS) — fleet connector & registry
- [SigmaOS-meta](https://github.com/AaryanSinghChauhan09/SigmaOS-meta) — fleet status & agent guide
- [SigmaOS-ISO](https://github.com/AaryanSinghChauhan09/SigmaOS-ISO) — bootable images + installers
