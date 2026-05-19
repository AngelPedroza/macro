# Glossary

LoL terms first, then architecture/Rust terms. Update this whenever a new term shows up in the codebase.

## League of Legends

**LCU** — *League Client Update API.* The local REST + WebSocket interface exposed by the League client on `127.0.0.1:{port}`. Auth via HTTPS Basic with username `riot` and a password from the lockfile. Self-signed cert; we trust the published Riot root rather than disabling cert verification. Source: [hextechdocs.dev](https://hextechdocs.dev/getting-started-with-the-lcu-api/).

**Lockfile** — Plain-text file at `~/Library/Application Support/Riot Games/League of Legends/lockfile` on macOS. Created when the client starts, deleted when it quits. Format: `name:pid:port:password:protocol`. We watch this file with the `notify` crate to detect the client coming up or down.

**Live Client Data API** — A second local API at `https://127.0.0.1:2999/liveclientdata/*`. Unauthenticated. Only exists while a match is *in progress*. Out of scope for the MVP — relevant for in-game overlays in v2.

**Riot REST API** — The public REST APIs at developer.riotgames.com (MATCH-V5, SUMMONER-V4, LEAGUE-V4, ACCOUNT-V1, CHAMPION-MASTERY-V4). Personal-key rate limits: 20 req/s and 100 req / 2 min, per region. Rust-side wrapper: [`riven`](https://crates.io/crates/riven).

**PUUID** — *Player Universally Unique Identifier.* Riot's stable, globally unique player id (78 characters). Replaces the deprecated `summonerName` lookup path. If you have a Riot ID like `Angel#LAN`, you can resolve it to a PUUID via ACCOUNT-V1.

**Summoner ID** — A *per-platform encrypted* identifier. Needed by LEAGUE-V4 because it has no by-PUUID variant yet. Get it via SUMMONER-V4 `by-puuid`.

**Match ID** — String like `LA1_1234567890`. Returned by MATCH-V5; fully qualifies a match across regions.

**Riot ID** — `gameName#tagLine`, e.g. `Faker#KR1`. Public, human-readable player identifier; replaced summoner names in 2023.

**Champ select** — The drafting phase before a ranked game. Five picks + five bans per side, with role-assigned positions. The LCU exposes the live state via `/lol-champ-select/v1/session` and pushes updates over WebSocket.

**Pick / Ban** — A *pick* is choosing a champion to play. A *ban* removes a champion from the pool for both teams. In LCU terms both are `ChampSelectAction`s with a `type` field.

**Side** — Blue (bottom-left base) or Red (top-right base). Statistically asymmetric (blue side has a slight historical winrate edge).

**Role** — Top, Jungle, Mid, ADC, Support. Riot's `teamPosition` is the cleaner field to use; `role` is noisy.

**Patch** — A game version like `14.10.x.x`. Meta changes patch-to-patch, so the draft model retrains on each. We track current + last 2 patches.

**Queue ID** — Integer that identifies the game mode. `420` = Ranked Solo/Duo, `440` = Ranked Flex.

**Data Dragon** — Riot's static-content CDN. Champion metadata, portraits, spells, items. We cache to `~/Library/Caches/Macro/ddragon/` and refresh weekly.

**Tier / Division** — Rank ladder. Tiers: Iron, Bronze, Silver, Gold, Platinum, Emerald, Diamond, Master, Grandmaster, Challenger. Divisions IV–I within each tier (Master+ have no divisions).

**RSO** — *Riot Sign-On.* OAuth for Riot accounts. Out of scope for the MVP; we use personal API keys + LCU local data instead.

## Architecture & Rust

**Hexagonal architecture (Ports & Adapters)** — Design pattern that separates a pure *domain* core from interchangeable *adapter* implementations behind *port* traits. The domain crate has no I/O. See [`architecture/overview.md`](./architecture/overview.md).

**Port** — A trait defined in `macro-domain::ports`. The contract an adapter must satisfy. Example: `LcuEventStream`, `DraftModel`.

**Adapter** — A concrete implementation of a port, living in its own crate. Adapters depend on `macro-domain` but never on each other.

**Composition root** — The single place where concrete adapters are picked and wired. For Macro that's `crates/app/src/main.rs`.

**`tokio`** — Async runtime. We use the multi-thread variant.

**`mpsc`** — Multi-producer single-consumer channel from `tokio::sync::mpsc`. Used between Coach and UI.

**`spawn_blocking`** — `tokio::task::spawn_blocking` runs a CPU-bound closure on a dedicated thread pool so it doesn't stall the async runtime. We use this for `ort` inference.

**`async_trait`** — Macro that lets traits have `async fn` methods that work with `dyn Trait` / `Box<dyn Trait>`. Rust's native async-fn-in-traits exists but has `Send`/`dyn` rough edges we don't want to fight.

**`thiserror`** — Crate that derives `std::error::Error` for enum error types. Used for each adapter's native error.

**`anyhow`** — Boxed-error type for application code. Used only at the binary edge (`main.rs`), never inside library crates.

**`tracing`** — Structured logging crate. All crates use it; the `app` binary configures the subscriber.

**ONNX** — *Open Neural Network Exchange.* Cross-runtime model format. We train the draft model in Python (sklearn / LightGBM), export to ONNX, and run inference in Rust via `ort`.

**Sidecar** — A separate process spawned and supervised by the main app. The LLM runs as one (llama.cpp's `llama-server` binary) so the app can swap models without recompiling Rust.

**`DomainError`** — The single error type returned by every port trait. Adapter errors map *into* it via `From`. Lets the UI ignore adapter specifics.

**`AppEvent`** — UI-bound event enum produced by the Coach. The UI never sees anything else.

**`Coach`** — The orchestrator inside `macro-domain`. Owns the sequencing logic: LCU event → DraftModel → LlmCompletion → AppEvent.

**IPC** — *Inter-Process Communication.* In Macro, Swift talks to Rust over a Unix-domain socket at `~/Library/Application Support/Macro/ipc.sock`. Frames are newline-delimited JSON.

**Unix-domain socket** — Like a TCP socket but file-system-addressed and kernel-local. Faster than localhost TCP, simpler than shared memory. Path appears in the filesystem; access controlled by file perms.

**NDJSON** — Newline-Delimited JSON. One JSON document per `\n`-terminated line. Cheap to parse incrementally as a stream.

**Helper tool** — The Rust binary (`macro-core`) bundled inside the SwiftUI app's `Contents/MacOS/`. SwiftUI spawns it on launch and terminates it on quit.

**SwiftUI** — Apple's declarative UI framework. Renders native macOS controls (NSWindow, NSToolbar, NSSidebar) without writing AppKit directly.

**`NWConnection`** — Apple's modern network connection API (`Network.framework`). We use it for the Unix-domain socket on the Swift side.

**`@Published`** — SwiftUI property wrapper that triggers a re-render when its value changes. `IPCClient` exposes received `AppEvent`s as `@Published`.

**`@MainActor`** — Swift concurrency annotation that pins code to the main thread. SwiftUI state mutations must run on the main actor.

**MLX** — Apple's machine-learning framework, optimized for Apple Silicon. We considered it for LLM inference but chose llama.cpp Metal sidecar for cross-language ML and runtime swap flexibility.

**Core ML** — Apple's on-device inference runtime. Used by `ort` (ONNX Runtime) as an execution provider so our draft model hits the Apple Neural Engine.

**Apple Neural Engine (ANE)** — Dedicated ML accelerator on Apple Silicon. Available to ONNX Runtime via the CoreML EP and to Core ML directly.
