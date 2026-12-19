---
name: sigmaos-media-player-maintenance
description: " Maintain SigmaOS-media-player (scaffold): media player — currently a minimal Rust scaffold pending real implementation"
---

# SigmaOS-media-player Maintenance & Parity Skill

Use this skill whenever modifying `SigmaOS-media-player` code, manifests, tests, or documentation.

## 1. Current Component Status (Observed)

- **Component:** `SigmaOS-media-player` · **Version:** `0.1.0` · **Language:** `Rust` · **Maturity:** `Scaffold` (placeholder struct + version-printing main; not yet a real implementation)
- **Source Files:** 1 (~16 non-empty LOC) · **Dedicated Test Files:** 0
- **Rust Safety Guard (`#![forbid(unsafe_code)]`):** Yes
- **Contract:** `COMPONENT.toml` has no `[contract]` section yet — add `provides`/`depends_on` when real functionality lands
- **Test Evidence:** `cargo test` (2-3 trivial unit tests)

## 2. Source of Truth

- `COMPONENT.toml`: component contract once implemented.
- `AGENTS.md`: fleet rules (minimal variant — see SigmaOS-meta AGENTS.md for the full baseline).
- Key source files: `src/main.rs` (currently the only source file)

## 3. Domain Rules & Open-Source OS Parity (media player)

- **Competitor Parity Benchmarks (Internal Reference Only):** GStreamer/FFmpeg playback pipeline, MPRIS2 D-Bus interface, playlist formats
- **SigmaOS Core Mandates:**
  - **No Demo & No Stub:** this repo IS currently a scaffold — the first real task is replacing the placeholder with a working implementation; never add more stubs.
  - **SigmaOS Identity Only:** never leak upstream/external project names into shipped code, comments, or UI. Maintain `GPL-3.0-or-later`.
  - **SOLID, GRASP & Systems Discipline:** Single Responsibility, Interface Segregation, Separation of Mechanism & Policy, Fail-Fast, Secure Defaults, DRY/KISS/YAGNI.
  - **Git & Security Hygiene:** single `main` branch (feature branches only for isolated tests, merged after passing), zero hardcoded secrets.
- **Domain-Specific Rules:**
  - GStreamer/FFmpeg playback pipeline conventions
  - Keep library logic decoupled from CLI/GUI entry points; test AAA + FIRST.

## 4. Known Gaps & Competitor Parity Checklist

- [ ] Replace scaffold `S` struct / version-printing `main` with the real media player implementation.
- [ ] Add `[contract] provides`/`depends_on` to `COMPONENT.toml`; declare maturity honestly.
- [ ] Add `tests/` integration coverage; flesh out `README.md` beyond the scaffold stub.
- [ ] Register in `COMPONENTS.toml` (SigmaOS-meta) once implemented.

## 5. Mandatory Verification Gate

Run these checks before committing or marking any change done (never report a check as passing unless run on the final tree):

```sh
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo build
cargo test
```
