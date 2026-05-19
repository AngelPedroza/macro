# Implementation Plan — Mac LoL Coaching Tool

Derived from `plan.md`. Concrete, step-by-step. Locked decisions baked in.

## Locked decisions

| Topic | Choice |
|---|---|
| Language (core) | Rust 1.90+ (workspace) |
| Language (UI) | **Swift + SwiftUI** — pivoted from egui (2026-05-18). Native macOS feel required. Hex arch makes app-crate swap cheap. |
| App architecture | **Hybrid: Swift app bundles Rust binary as helper tool.** SwiftUI shell talks to Rust sidecar over Unix-domain socket (newline-delimited JSON of `AppEvent` / `UiCommand`). |
| LCU crate | `irelia` |
| Async runtime | `tokio` (multi-thread) |
| ONNX inference | `ort` w/ CoreML execution provider (hits Apple Neural Engine) |
| LLM inference | llama.cpp **sidecar** over local HTTP (OpenAI-compat). Reason: swap models without recompiling Rust; avoids `llama-cpp-2` build pain on Apple Silicon. ~25 tok/s for Qwen 7B Q4_K_M on M2. |
| Model (LLM) | Qwen 2.5 7B Instruct Q4_K_M (Apache-2.0, fewer license headaches than Llama) |
| Draft model v0 | Logistic regression on champion-presence + side |
| Draft model v1 | LightGBM on richer features (champion presence, role assignment, side, patch one-hot) |
| Model format | ONNX (LightGBM → ONNX via `onnxmltools`) |
| Data scope | Region **LA1**, queues **420 + 440**, rank **Emerald+**, patches **current + last 2** |
| Target arch | Apple Silicon only (M1+). Intel = unsupported. |
| License | Apache-2.0 (matches Qwen, broadest reuse) |
| Packaging | Xcode-built `.app` → notarize → `.dmg`. Rust binary bundled as helper tool under `Contents/MacOS/macro-core`. |

## Risks flagged

- **LA1 Emerald+ volume**: smaller pop than NA/EUW. Riot personal key = 100 req / 2 min. To get 100k matches: ~33 hours min wall-clock. Mitigation: pull Diamond+ tier too as supplemental + cache aggressively.
- **llama.cpp sidecar lifecycle**: must spawn/kill cleanly w/ app; orphaned process risk. Plan adds supervisor + PID file.
- **lockfile race**: lockfile written after LCU boots, deleted on quit. Need watcher, not one-shot read.
- **Self-signed LCU cert**: bundle Riot root cert from `https://static.developer.riotgames.com/docs/lol/riotgames.pem` rather than `danger_accept_invalid_certs`. Document fetch step in build.

---

## Workspace layout

> **Updates (2026-05-18):**
> 1. `core` renamed to `domain` per the hexagonal-architecture plan.
> 2. `riot` crate added (riven-backed RiotApi port) — stub through M0–M4, real impl in v2 personalization.
> 3. **Pivot**: SwiftUI from start (was egui v1 + SwiftUI v2). New `macos/` directory with Xcode project. Rust `app` crate becomes a headless binary that speaks NDJSON over a Unix-domain socket.

```
macro/
├── Cargo.toml                  # workspace
├── crates/                     # Rust core (single binary built by cargo)
│   ├── domain/                 # Pure: types + port traits + Coach orchestrator. NO adapter deps.
│   ├── lcu/                    # Adapter: irelia-backed LcuEventStream (lockfile, auth, WS, REST)
│   ├── riot/                   # Adapter: riven-backed RiotApi (stub in M0; real in v2)
│   ├── draft/                  # Adapter: ort-backed DraftModel (stub in M0; real in M1)
│   ├── llm/                    # Adapter: sidecar-backed LlmCompletion (stub in M0; real in M2)
│   └── app/                    # Headless binary: tokio runtime + IPC server (Unix socket NDJSON)
├── macos/                      # SwiftUI app
│   └── MacroApp/               # Xcode project + Swift sources
│       ├── MacroApp.swift      # @main App entry
│       ├── ContentView.swift   # Root view (sidebar + panels)
│       ├── IPCClient.swift     # Unix-socket client that decodes AppEvent NDJSON
│       ├── Models.swift        # Swift structs mirroring macro-domain AppEvent + types
│       └── README.md           # How to open in Xcode + how the helper tool is bundled
├── pipeline/                   # Python: Riot API pull, train, ONNX export
│   ├── pull_matches.py
│   ├── train.py
│   ├── export_onnx.py
│   └── requirements.txt
├── models/                     # gitignored; ONNX + GGUF live here at runtime
├── docs/                       # Junior-dev documentation (per-crate, architecture, glossary)
├── scripts/
│   ├── fetch-riot-cert.sh
│   ├── build-rust-helper.sh    # cargo build --release -p macro-app + copy into Xcode build phase
│   └── package.sh              # xcodebuild archive + notarize + dmg
├── .github/                    # CI, dependabot, issue templates
└── IMPLEMENTATION_PLAN.md
```

---

## M0 — Foundation (Weekend 1)

**Goal**: live champ-select events streaming to terminal.

### M0.1 — Workspace scaffold ✅ DONE 2026-05-18
- Root `Cargo.toml` w/ `[workspace]` listing all six crates.
- Created `crates/{domain,lcu,riot,draft,llm,app}` w/ Cargo.toml + src skeleton.
- Pinned Rust: `rust-toolchain.toml` `channel = "1.90"` (bumped from 1.75 — `rmp-serde 1.3.1` needs `edition2024`, `time 0.3.47` needs 1.88+).
- Workspace `[workspace.dependencies]`: `tokio`, `serde`, `serde_json`, `tracing`, `tracing-subscriber`, `anyhow`, `thiserror`, `clap` (w/ `env` feature), `async-trait`, `futures-core`, `futures-util`.
- `cargo check --workspace` clean. `cargo test --workspace` passes 5 domain tests.
- Hex invariant verified: `cargo tree -p macro-domain` shows no forbidden adapter deps. CI workflow `hex-invariant` enforces this.

Also landed in M0.1 (beyond the original scope):
- OSS shell: `LICENSE` (Apache-2.0), `NOTICE`, `README.md`, `CONTRIBUTING.md`, `CODE_OF_CONDUCT.md` (Contributor Covenant 2.1 by reference), `SECURITY.md`, `CHANGELOG.md`, `ROADMAP.md`.
- Lint/format: `.editorconfig`, `rustfmt.toml`, `clippy.toml`, `deny.toml`.
- `.github/` tree: `CODEOWNERS`, `dependabot.yml`, `pull_request_template.md`, `ISSUE_TEMPLATE/{config,bug_report,feature_request}.yml`, `workflows/{ci.yml,docs-check.yml}`.
- Junior-dev docs: `docs/{README, architecture/overview, glossary, onboarding, contributing}` + `docs/crates/{domain,lcu,riot,draft,llm,app}.md`.
- `scripts/fetch-riot-cert.sh` (curls Riot root cert PEM to `crates/lcu/assets/`).

### M0.2 — Lockfile parse + watcher ✅ DONE 2026-05-18
- Path const resolved via `lockfile::default_lockfile_path()` (`HOME + Library/Application Support/Riot Games/League of Legends/lockfile`).
- `LcuCreds::parse` handles `name:pid:port:password:protocol` w/ explicit error for wrong field count, non-numeric pid, port >u16. Trailing newline tolerated.
- `watcher::LockfileWatcher` uses `notify::PollWatcher` @ 250 ms poll + 200 ms debouncer thread. Initial state emitted synchronously so consumer never sees a gap.
- **Why PollWatcher over RecommendedWatcher**: macOS fsevents has latency + reliability gaps for files created in directories that just came into existence. Lockfile changes ~twice per game session — polling is the right trade-off.
- Path filter intentionally loose: any event in parent dir → re-check disk state.
- `IreliaLcuStream::subscribe()` now translates `LockfileEvent::Appeared` → `LcuEvent::Connected`, `Vanished` → `LcuEvent::Disconnected`. Credentials kept private in the adapter; domain never sees them.
- Tests: 7 lockfile unit tests + 1 watcher integration test (create→Appeared, delete→Vanished). All 14 workspace tests pass.

### M0.3 — HTTPS auth + Riot cert trust ✅ DONE 2026-05-19
- `scripts/fetch-riot-cert.sh` runs cleanly; PEM written to `crates/lcu/assets/riotgames.pem` (1518 bytes, committed — public cert, not a secret).
- `crates/lcu/src/client.rs`: `LcuRestClient` w/ `reqwest::Client` built from embedded PEM via `include_bytes!`, `https_only(true)`, pre-baked Basic-auth header (`riot:{password}` → base64).
- `current_summoner()` decodes `/lol-summoner/v1/current-summoner` into the `CurrentSummoner` struct (subset of LCU fields: `summoner_id`, `puuid`, `game_name`, `tag_line`, `summoner_level`, `profile_icon_id`).
- `IreliaLcuStream` bridges via a spawned task: on `Appeared(creds)` emits `Connected`, then kicks off `fetch_summoner` in a child task and emits `CurrentSummoner` when it returns. Slow REST won't block the next `Disconnected`.
- Tests: 2 unit tests on client (construct + PEM parse). 1 ignored live-LCU integration test (`LCU_TESTS=1` + open client).

### M0.4 — WebSocket subscription
- `tokio-tungstenite` w/ same cert + basic auth via Authorization header.
- Connect `wss://127.0.0.1:{port}/`.
- Send subscribe frame: `[5, "OnJsonApiEvent_lol-champ-select_v1_session"]`.
- Parse incoming `[8, eventName, data]` frames. Filter to champ-select. Print JSON to stdout.
- Reconnect on disconnect w/ exponential backoff capped at 30s.

### M0.5 — CLI driver
- `crates/app` as bin: `cargo run -p app -- --headless` boots watcher → connects on lockfile-found → streams events.
- Structured logs via `tracing` to stderr; events to stdout.

**Done when**: open LoL on Mac, enter draft queue, see `{ "actions": [...], "myTeam": [...] }` event JSON in terminal in real time.

---

## M1 — Draft brain (Weekends 2–3)

**Goal**: terminal prints top-3 champion recs as champ select progresses.

### M1.1 — Riot API key + match crawler (Python)
- Apply for personal key (instant) at developer.riotgames.com. Store in `pipeline/.env` (gitignored).
- `pipeline/pull_matches.py`:
  - Start from LEAGUE-V4 `/lol/league/v4/entries/RANKED_SOLO_5x5/EMERALD/{division}` for LA1, paginate. Collect ~5k summoner IDs across Emerald + Diamond + Master fold-in for volume.
  - Convert summonerId → puuid via SUMMONER-V4.
  - For each puuid, MATCH-V5 `/lol/match/v5/matches/by-puuid/{puuid}/ids?queue=420` (+ second pass `queue=440`), last 20 matches.
  - Dedup match IDs (set). Pull each match via `/lol/match/v5/matches/{matchId}`.
  - Filter: only patches matching current + previous 2 (`gameVersion` prefix match).
  - Persist to SQLite: `matches(match_id, patch, queue_id, winner_side, picks_json)`.
  - Token-bucket limiter: 20 req/s + 100 req/2min. `tenacity` for backoff on 429.
- Target: 50k–100k matches usable. Wall-clock ~12–24h. Run overnight.

### M1.2 — Feature engineering + training
- `pipeline/train.py`:
  - Load SQLite. Build feature matrix:
    - 170 cols: champion-on-blue-side one-hot (× active champion count).
    - 170 cols: champion-on-red-side one-hot.
    - 5 cols: patch one-hot.
    - Label: blue-win (0/1).
  - Baseline: `sklearn.linear_model.LogisticRegression`. Track AUC, accuracy on 80/20 split.
  - v1: `lightgbm.LGBMClassifier`. Same features. Compare AUC.
  - Sanity: AUC should land 0.55–0.62. If <0.53, data scope wrong. If >0.70, leakage — check feature build.

### M1.3 — ONNX export + Rust load
- `pipeline/export_onnx.py`:
  - Logistic: `skl2onnx.convert_sklearn(model, initial_types=...)`.
  - LightGBM: `onnxmltools.convert_lightgbm`.
  - Output `models/draft_v0.onnx` + `models/draft_v1.onnx` + `models/feature_schema.json` (column order).
- `crates/draft/src/lib.rs`:
  - Load ONNX via `ort::Session`.
  - `fn predict(state: &ChampSelectState) -> DraftScores`:
    - Build feature vector from `feature_schema.json`.
    - Run session.
    - Return `Vec<(ChampId, f32)>` sorted desc.
  - Sanity test: feed same vector in Python and Rust, assert within 1e-5.

### M1.4 — Recommendation logic
- `crates/domain` Coach orchestrator:
  - Subscribe to LCU events from `crates/lcu`.
  - On each champ-select state change, determine local player's slot + role.
  - For each candidate champion in role pool, score "what if I pick X" by running model with hypothetical full team.
  - Print top-3 to stdout w/ probabilities.

**Done when**: terminal shows updating top-3 list each time enemy/ally picks or bans.

---

## M2 — LLM commentary (Weekend 4)

**Goal**: terminal output adds 2–3 sentence "why" paragraph.

### M2.1 — llama.cpp sidecar
- Vendor llama.cpp as submodule at `vendor/llama.cpp`. Pinned commit.
- Build script `scripts/build-llama.sh`: `cmake -B build -DGGML_METAL=1 && cmake --build build --target llama-server -j`.
- Sidecar binary lives at `bin/llama-server` (gitignored, built locally).

### M2.2 — Model download flow
- `crates/llm/src/download.rs`:
  - URL: `https://huggingface.co/Qwen/Qwen2.5-7B-Instruct-GGUF/resolve/main/qwen2.5-7b-instruct-q4_k_m.gguf`
  - Stream download to `~/Library/Application Support/Macro/models/qwen2.5-7b-q4km.gguf`.
  - Verify SHA256 against pinned hash.
  - Progress callback for future UI.

### M2.3 — Sidecar manager
- `crates/llm/src/sidecar.rs`:
  - `Sidecar::spawn(model_path) -> Sidecar`: forks `llama-server -m {path} -c 4096 --port 8721 --host 127.0.0.1 -ngl 99`.
  - PID file at `~/Library/Application Support/Macro/llama.pid`. On startup, kill stale PID if alive.
  - Health check: poll `GET /health` until 200 (max 30s).
  - `Drop` impl: SIGTERM, then SIGKILL after 3s.

### M2.4 — Prompt + completion
- System prompt: cached at `crates/llm/prompts/coach_system.txt`. Establishes role, LoL term gloss, output format.
- User template: structured JSON of (your_role, your_pool, ally_picks, enemy_picks, model_top3, model_probs).
- POST `http://127.0.0.1:8721/v1/chat/completions`. Temperature 0.3. Max tokens 180.
- Stream off for M2 (latency easier to reason). Stream in M3.

### M2.5 — Wire into Coach
- After draft model produces top-3, build prompt, fire request async, emit `CommentaryReady` when done.
- Latency budget log line: time-to-first-token + total.

**Done when**: terminal output is `[recs] ... \n[why] ...`.

---

## M3 — SwiftUI shell + IPC (Weekends 5–6)

**Goal**: shippable `.app` bundle with native SwiftUI UI, talking to the Rust core via Unix-socket NDJSON.

### M3.1 — Rust IPC server
- `crates/app/src/main.rs` becomes the headless core binary:
  - Listens on `~/Library/Application Support/Macro/ipc.sock` (Unix-domain socket).
  - On client connect, drains the Coach's `mpsc::Receiver<AppEvent>` and writes newline-delimited JSON.
  - Reads NDJSON `UiCommand`s from the client (settings toggles, reconnect, shutdown).
  - Single-client (latest connection wins; previous gets EOF).
- IPC schema lives in `macro-domain::events` — `AppEvent` and `UiCommand` are already `Serialize`/`Deserialize`.
- Add `--ipc` flag to start in IPC mode (default keeps `--headless` JSON-to-stdout for dev).
- Tests: spawn the binary as a subprocess, connect over the socket, assert the first emitted line is `{"Starting":null}`.

### M3.2 — SwiftUI app skeleton (`macos/MacroApp/`)
- Xcode project: macOS app, target macOS 13+, Apple Silicon-only, Swift 5.9+.
- `MacroApp.swift`: `@main` entry, owns the `IPCClient` ObservableObject.
- `ContentView.swift`: `NavigationSplitView` with three panels mirroring egui plan:
  - **Sidebar**: champ-select state — pick order, bans, your slot highlighted.
  - **Detail (center)**: top-3 recommendations with `ProgressView` win-prob bars + champion icons (AsyncImage from Data Dragon).
  - **Inspector (right)**: LLM commentary, native fade-in animation.
- `IPCClient.swift`: `NWConnection` over `.local` Unix-domain socket, decodes one `AppEvent` per `\n`-delimited line.
- `Models.swift`: Swift `Codable` structs mirroring `macro_domain::events::AppEvent` and `macro_domain::domain::*` types. Source of truth is Rust — we update Swift when Rust changes.

### M3.3 — Helper-tool bundling
- `scripts/build-rust-helper.sh`: `cargo build --release -p macro-app --target aarch64-apple-darwin` then copy `target/aarch64-apple-darwin/release/macro-app` into `MacroApp.app/Contents/MacOS/macro-core`.
- Xcode "Run Script" build phase invokes the script.
- At app launch, SwiftUI app spawns `macro-core` as a child process via `Process` API, then connects to the socket. SIGTERM on app quit.
- Helper tool runs at user level; no privileged helper (`SMJobBless`) needed for v0.1.

### M3.4 — Settings
- `FileSettingsStore` impl in `macro-app` Rust crate: read/write `~/Library/Application Support/Macro/settings.json`.
- SwiftUI Settings scene (`Settings { ... }` in `MacroApp.swift`) sends `UiCommand::SetLlmEnabled` etc. over IPC. Rust crate is source of truth.

### M3.5 — Onboarding
- First launch detects missing GGUF model → SwiftUI sheet: "Download Qwen 2.5 7B (4.6 GB)? Required for commentary."
- Progress bar driven by `AppEvent::DownloadProgress { bytes_read, total_bytes }` (new variant — add to `macro-domain::events`).
- Show LoL detection state (lockfile found / not found) as a status pill in the toolbar.

### M3.6 — Data Dragon cache
- Owned by Rust crate (`DdragonChampionCatalog` in `macro-app`).
- Swift fetches portraits directly from `https://ddragon.leagueoflegends.com/cdn/.../champion/<key>.png` via `AsyncImage` (network reuse), but the canonical version + champion list comes from Rust over IPC.

### M3.7 — Packaging
- `scripts/package.sh`:
  - Build Rust helper (`scripts/build-rust-helper.sh`).
  - `xcodebuild -project macos/MacroApp/MacroApp.xcodeproj -scheme MacroApp -configuration Release archive -archivePath build/MacroApp.xcarchive`.
  - `xcodebuild -exportArchive ...` with `ExportOptions.plist` set to Developer ID Application signing (or ad-hoc for unsigned dev builds).
  - `xcrun notarytool submit` + `xcrun stapler staple` once Apple Dev account in place.
  - `hdiutil create -volname Macro -srcfolder build/Macro.app -ov -format UDZO build/Macro.dmg`.
- Footer in UI (toolbar caption): "isn't endorsed by Riot Games" — compliance.

**Done when**: `.dmg` runs on a friend's M-series Mac, walks through onboarding, shows live recs + commentary in a native macOS window with dark mode, sidebar collapse, native dropdowns.

---

## M4 — Polish + ship v0.1 (Weekend 7)

### M4.1 — Error UX
- LCU not running → friendly empty state with "Open League Client".
- Sidecar crash → auto-restart once, then surface error w/ logs link.
- Network failure on Data Dragon → fall back to last cached version.

### M4.2 — README + repo hygiene
- README: screenshots, install (DMG link), build-from-source, Apple Silicon-only note, compliance footer text, license (Apache-2.0).
- LICENSE file.
- `.github/ISSUE_TEMPLATE/bug.yml` + `feature.yml`.
- GitHub Discussions enabled.

### M4.3 — Telemetry policy
- Zero telemetry in v0.1. Mention in README. Earn trust now.

### M4.4 — Launch
- Post: r/leagueoflegends, r/macgaming, Mac LoL Discord.
- Title angle: "I built a Mac-native iTero-alternative — open source, local AI, no Overwolf".
- Pin a feedback issue.

**Done when**: tag `v0.1.0`, GitHub release w/ DMG attached, launch posts live.

---

## Cross-cutting

### Testing strategy
- `crates/lcu`: lockfile parse unit tests + fixture event-stream replay.
- `crates/draft`: golden-value test — Python predictions vs Rust within 1e-5.
- `crates/llm`: prompt rendering snapshot tests (`insta`). Sidecar spawn/kill smoke test gated behind `LLM_TESTS=1`.
- `crates/domain`: integration test feeding a recorded LCU event log through Coach, assert top-3 stable.
- `macos/MacroApp`: Swift XCTest of `IPCClient` decoding a fixture of `AppEvent` NDJSON. No live socket.
- No `mocks` of the LCU — replay recorded fixtures instead.

### Observability
- `tracing` everywhere. JSON output to `~/Library/Logs/Macro/app.log` w/ rotation via `tracing-appender`.
- `--verbose` flag in dev.

### Secret management
- Riot API key only in `pipeline/.env`. Never compiled in.
- App ships with **no** secrets — LCU password comes from lockfile at runtime; LLM is local.

### CI (GitHub Actions, light)
- `macos-14` runner (Apple Silicon): `cargo fmt --check`, `cargo clippy --workspace -- -D warnings`, `cargo test --workspace --exclude app`.
- Defer Python pipeline CI until M2 lands.

### Riot ToS posture
- No memory reads. No input injection. No enemy fog-of-war data.
- Only LCU + Live Client Data API + public Match-v5.
- App footer disclaimer. Apply for Riot third-party app approval pre-launch (non-blocking but start the form).

---

## Tracking

Suggest one GitHub Milestone per M0…M4, one issue per leaf section above (M0.1, M0.2, …). 24 leaves total — manageable.

## Decisions still deferred to mid-flight

- **Draft model v1 features beyond presence**: add role-assignment + champion synergy/counter pair features only if v0 AUC < 0.57.
- **Streaming completions in M2**: if first-token latency > 600ms, switch on streaming.
- **SwiftUI rebuild**: only after first user feedback says "needs overlays".
