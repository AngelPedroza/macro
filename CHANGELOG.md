# Changelog

All notable changes to this project are documented here.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

> **Pre-1.0 notice.** While the version is `0.y.z`, any `0.y` bump may include breaking changes. Once `1.0.0` is released, the standard SemVer guarantees apply.

## [Unreleased]

### Added
- Cargo workspace scaffold with six crates: `macro-domain`, `macro-lcu`, `macro-riot`, `macro-draft`, `macro-llm`, `macro-app`.
- Hexagonal architecture: port traits in `macro-domain::ports` (`LcuEventStream`, `RiotApi`, `DraftModel`, `LlmCompletion`, `SettingsStore`, `ChampionCatalog`).
- `Coach` orchestrator with two unit tests (empty stream + selection-forward).
- `AppEvent` / `UiCommand` event vocabulary for the UI bridge.
- M0 stub adapters (compile-clean, `unimplemented!`-style bodies) so the architecture seam is locked from day one.
- Composition root in `macro-app` with CLI `--headless` mode that streams `AppEvent`s as JSON to stdout.
- OSS shell: `LICENSE` (Apache-2.0), `NOTICE`, `README.md`, `CONTRIBUTING.md`, `CODE_OF_CONDUCT.md`, `SECURITY.md`, `CHANGELOG.md`, `ROADMAP.md`.
- Toolchain pins: `rust-toolchain.toml` (1.90), `rustfmt.toml`, `clippy.toml`, `.editorconfig`, `deny.toml`.
- **SwiftUI app skeleton** under `macos/MacroApp/`: `Package.swift`, `Sources/MacroApp/{MacroApp,ContentView,IPCClient,Models}.swift`, `Tests/MacroAppTests/IPCClientTests.swift`, README. Mirrors `AppEvent` / `UiCommand` types via `Codable`. Includes `AppEventDecoder` w/ NDJSON line-splitting + 6 unit tests (no live socket required).
- **M0.2 LCU lockfile watcher**: `crates/lcu/src/lockfile.rs` (parser + macOS path resolution + 7 unit tests including disk round-trip) and `crates/lcu/src/watcher.rs` (`PollWatcher`-backed watcher @ 250 ms poll + 200 ms debouncer + integration test for create/delete cycle). `IreliaLcuStream` now emits real `LcuEvent::Connected` / `LcuEvent::Disconnected` based on lockfile presence rather than a hard-coded stub.
- **M0.3 LCU HTTPS REST client**: `crates/lcu/src/client.rs` w/ `LcuRestClient` — Riot root cert PEM embedded via `include_bytes!` (`crates/lcu/assets/riotgames.pem`, fetched by `scripts/fetch-riot-cert.sh`), `https_only(true)`, pre-baked Basic-auth header. `GET /lol-summoner/v1/current-summoner` decoded into `CurrentSummoner` struct. `IreliaLcuStream` now emits `LcuEvent::CurrentSummoner` after `Connected`, mapped from the LCU JSON into `domain::Summoner` (id, puuid, level, icon). Summoner fetch runs in a spawned task so a slow REST call can't block a subsequent `Disconnected`. 11 unit tests + 1 ignored live-LCU integration test.

### Changed
- **Stack pivot (2026-05-18)**: dropped egui v1 plan, going SwiftUI-from-start with Rust sidecar (hybrid). The Rust `macro-app` crate becomes a headless IPC server; native macOS UI lives in the new `macos/MacroApp/` Xcode project (full Xcode project lands in M3). Hex architecture absorbs the change cheaply — `domain`/`lcu`/`riot`/`draft`/`llm` crates are unchanged.
- `IMPLEMENTATION_PLAN.md` M3 milestone rewritten: SwiftUI shell + Unix-socket NDJSON IPC + helper-tool bundling, replacing the previous egui + `cargo-bundle` plan.

### Removed
- N/A.

### Security
- N/A.

---

## Release tagging convention

Tags use `v<major>.<minor>.<patch>`. The release workflow at `.github/workflows/release.yml` (M3) listens for `v*.*.*` and produces a signed DMG.
