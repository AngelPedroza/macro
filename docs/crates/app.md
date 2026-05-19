# `macro-app`

The Rust **composition root + headless IPC server**. Wires concrete adapters into the domain `Coach`, owns the tokio runtime, and exposes events to the SwiftUI app over a Unix-domain socket.

> **Note (2026-05-18 pivot):** This crate used to be planned as an egui UI host. The pivot moves the UI into a separate Swift process (`macos/MacroApp/`); `macro-app` is now a headless helper tool that the Swift app spawns at launch.

## Status

- **M0 (current)**: CLI-only. `--headless` mode streams `AppEvent`s as JSON to stdout (dev mode, no socket).
- **M3**: adds `--ipc` mode — listens on a Unix-domain socket, speaks NDJSON with the Swift app. SwiftUI shell launches and connects.
- **M3**: `FileSettingsStore` and `DdragonChampionCatalog` impls live here.
- **M4**: error UX, onboarding flow, first-launch model download progress.

## What this crate is responsible for

1. **Construct concrete adapters** at startup: `IreliaLcuStream::new()`, `OnnxDraftModel::new(model_path)`, `SidecarLlm::new(...)`, `RivenRiotApi::new(api_key)` (when v2 wiring lands).
2. **Build the `Coach`** with those adapters and a `mpsc::Sender<AppEvent>`.
3. **Spin up the tokio runtime** (multi-thread).
4. **Run the IPC server** in `--ipc` mode:
   - Bind a Unix-domain socket at `~/Library/Application Support/Macro/ipc.sock`.
   - Accept one client at a time (the Swift app). New connection wins; previous gets EOF.
   - Drain the Coach's `mpsc::Receiver<AppEvent>` and write one JSON line per event.
   - Read NDJSON `UiCommand` frames from the client; forward to a `mpsc::Sender<UiCommand>` the Coach owns.
5. **Persist settings** via `FileSettingsStore` impl of the `SettingsStore` port.
6. **Cache champion data** via `DdragonChampionCatalog` impl of the `ChampionCatalog` port.
7. **Configure `tracing`** — JSON logs to `~/Library/Logs/Macro/app.log` with rotation, plus stderr for dev.

## What this crate is NOT responsible for

- Any UI rendering. SwiftUI process owns it.
- Any domain logic. The Coach owns it.
- Any adapter logic. The adapter crates own it.

If you find yourself drawing pixels in `macro-app/`, you're working on the wrong process.

## CLI

```
$ macro-app --help
Usage: macro-app [OPTIONS]

Options:
      --headless               Run headless: JSON events to stdout. Dev mode.
      --ipc                    Run in IPC mode: bind Unix-domain socket.
      --socket-path <PATH>     Override default socket path (default: ~/Library/Application Support/Macro/ipc.sock)
      --log <FILTER>           Tracing filter [env: MACRO_LOG] [default: info]
      --version
  -h, --help
```

In M0 only `--headless` works. M3 adds `--ipc`.

## IPC protocol

- Transport: Unix-domain socket, `AF_UNIX` / `SOCK_STREAM`.
- Path: `~/Library/Application Support/Macro/ipc.sock` (`getenv("HOME") + ...`).
- Frame format: **newline-delimited JSON** (NDJSON). One serialized event per line. UTF-8.
- Direction: bidirectional.
  - Rust → Swift: `macro_domain::events::AppEvent` serialized via `serde_json::to_writer` + `\n`.
  - Swift → Rust: `macro_domain::events::UiCommand` decoded via `serde_json::from_str` line by line.
- Single client. If a second Swift process connects, the previous connection is dropped.
- Drop semantics: when the Swift side disconnects, the Rust core keeps running; the next connection resumes the same Coach.

Schema source-of-truth: `crates/domain/src/events.rs` and `crates/domain/src/domain/`. Swift mirrors live in `macos/MacroApp/Models.swift`.

## Layout (target by end of M4)

```
crates/app/
├── Cargo.toml
└── src/
    ├── main.rs                 ← arg parsing, tokio runtime, mode dispatch
    ├── modes/
    │   ├── headless.rs         ← --headless: JSON to stdout (dev mode)
    │   └── ipc.rs              ← --ipc: Unix socket server + NDJSON codec
    ├── storage/
    │   ├── settings_store.rs   ← FileSettingsStore (JSON, atomic write)
    │   └── champion_catalog.rs ← DdragonChampionCatalog (HTTP + disk cache)
    └── tracing_config.rs       ← log subscriber setup
```

## Bundling into the macOS app

The Swift app under `macos/MacroApp/` ships the Rust binary as a helper tool:

1. `scripts/build-rust-helper.sh` runs `cargo build --release -p macro-app --target aarch64-apple-darwin`.
2. The Xcode "Run Script" build phase copies `target/aarch64-apple-darwin/release/macro-app` to `MacroApp.app/Contents/MacOS/macro-core`.
3. At app launch, `MacroApp.swift` spawns the helper via `Process()` API with `--ipc`.
4. On quit, Swift sends `UiCommand::Shutdown` and then SIGTERMs the child process.

There is **no privileged helper** (`SMJobBless`) for v0.1 — the core runs at user level alongside the GUI process.

## Settings persistence

`FileSettingsStore` writes `~/Library/Application Support/Macro/settings.json` atomically (write-tmp + rename). On first launch, `load()` returns `Settings::default()` and `save()` creates the directory.

SwiftUI Settings scene sends `UiCommand::SetLlmEnabled` (etc.) — Rust is the source of truth.

## Data Dragon caching

`DdragonChampionCatalog` fetches `https://ddragon.leagueoflegends.com/api/versions.json` on startup, takes the latest version, then downloads `championFull.json` to `~/Library/Caches/Macro/ddragon/<version>/`. Cached for one week; refresh on app startup if older.

SwiftUI fetches portrait PNGs directly via `AsyncImage` (no IPC round-trip), but the canonical champion list + version comes from Rust over IPC.

## Logging

- `tracing` everywhere.
- JSON output to `~/Library/Logs/Macro/app.log` via `tracing-appender` (daily rotation, 7-day retention).
- stderr for dev (`MACRO_LOG=debug cargo run -p macro-app -- --ipc`).
- Swift writes its own logs via `os_log` to the Console — separate stream.

## How to add a new IPC event

1. Add the variant to `macro_domain::events::AppEvent` (Rust).
2. Add the matching `Codable` case to `macos/MacroApp/Models.swift` (Swift).
3. Handle it in `ContentView.swift` (or wherever it affects UI state).
4. Update [`../architecture/overview.md`](../architecture/overview.md) IPC contract section if the wire format changes.
5. Add a snapshot test in both `cargo test -p macro-app` and the Swift XCTest target.

## Related docs

- [`../architecture/overview.md`](../architecture/overview.md) — full hex diagram with the process split.
- [`domain.md`](./domain.md) — `AppEvent`, `UiCommand`, Coach.
- [`lcu.md`](./lcu.md), [`riot.md`](./riot.md), [`draft.md`](./draft.md), [`llm.md`](./llm.md) — adapters this crate constructs.
- `macos/MacroApp/README.md` — Swift side of the IPC.
