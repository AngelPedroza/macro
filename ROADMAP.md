# Roadmap

Living document. Mirrors the milestones in [`IMPLEMENTATION_PLAN.md`](./IMPLEMENTATION_PLAN.md). For architecture rationale see [`docs/architecture/overview.md`](./docs/architecture/overview.md).

## Milestone overview

| ID | Theme | Status | ETA |
|---|---|---|---|
| **M0** | Foundation: workspace, LCU adapter, OSS shell | 🟡 In progress | Weekend 1 |
| **M1** | Draft brain: Python pipeline + ONNX model + Rust inference | ⚪ Planned | Weekends 2–3 |
| **M2** | LLM commentary: llama.cpp sidecar + Qwen 2.5 7B | ⚪ Planned | Weekend 4 |
| **M3** | SwiftUI shell + IPC + Data Dragon catalog | ⚪ Planned | Weekends 5–6 |
| **M4** | Polish + v0.1 release: DMG, signed, README, launch | ⚪ Planned | Weekend 7 |
| **M5+** | Overlays + Live Client Data API integration | 🔵 Post-MVP | TBD |

## M0 — Foundation

Locks the architecture seam and ships the OSS shell. By end of M0, a contributor can clone the repo, run `cargo check --workspace`, and read enough docs to understand where a new port/adapter goes.

- [x] Cargo workspace + six crates
- [x] Toolchain + lint configs
- [x] `macro-domain` ports + types + Coach
- [x] Stub adapter crates
- [x] `macro-app` composition root w/ `--headless`
- [x] OSS shell (`LICENSE`, `NOTICE`, `README`, `CoC`, `SECURITY`, `CHANGELOG`, `ROADMAP`, `CONTRIBUTING`)
- [ ] Junior-dev docs (`docs/` tree)
- [ ] `.github/` tree (CI, dependabot, issue templates, docs-check workflow)
- [x] `scripts/fetch-riot-cert.sh`
- [ ] Real `IreliaLcuStream` impl
  - [x] M0.2 — lockfile parser + watcher
  - [x] M0.3 — HTTPS Basic auth + Riot root cert trust + `/lol-summoner/v1/current-summoner`
  - [ ] M0.4 — WebSocket subscribe + champ-select event mapping + reconnect

## M1 — Draft brain

- [ ] Python crawler hits LA1 / Emerald+ / queues 420 + 440 / current + 2 patches
- [ ] Logistic baseline trained on champ-presence + side
- [ ] LightGBM v1 trained if baseline AUC < 0.57
- [ ] ONNX export (`skl2onnx` / `onnxmltools`)
- [ ] `OnnxDraftModel` impl in `macro-draft` via `ort`
- [ ] Python ↔ Rust parity test (1e-5 tolerance)
- [ ] Coach wires `LcuEventStream` → `DraftModel` → stdout

## M2 — LLM commentary

- [ ] `vendor/llama.cpp` submodule pinned + `scripts/build-llama.sh`
- [ ] Qwen 2.5 7B Q4_K_M download flow w/ SHA256 verify
- [ ] Sidecar manager: spawn / health-check / SIGTERM-then-SIGKILL drop
- [ ] PID file w/ stale-process cleanup
- [ ] Prompt template + structured request
- [ ] Coach wires `DraftModel` → `LlmCompletion`

## M3 — SwiftUI shell + IPC

- [ ] Rust `--ipc` mode: Unix-domain socket NDJSON server in `macro-app`
- [ ] SwiftUI app: `NavigationSplitView` w/ three panels (draft state / recs / commentary)
- [ ] `IPCClient` w/ `NWConnection` over Unix socket
- [ ] Swift `Codable` mirrors of Rust `AppEvent` + domain types
- [ ] Helper-tool bundling (Rust binary copied into `Contents/MacOS/macro-core`)
- [ ] `FileSettingsStore` impl in `macro-app`
- [ ] `DdragonChampionCatalog` impl (HTTP + disk cache)
- [ ] First-launch onboarding (LLM model download w/ progress bar in SwiftUI sheet)
- [ ] Xcode archive + ad-hoc codesign + DMG packaging

## M4 — Polish + v0.1 release

- [ ] Error UX (LCU not running → friendly state, sidecar crash → restart)
- [ ] Cosign-signed DMG + `SHA256SUMS`
- [ ] `release.yml` workflow on tag `v*.*.*`
- [ ] README screenshots
- [ ] Riot third-party-app approval submitted
- [ ] Launch posts (r/leagueoflegends, r/macgaming, Mac LoL Discord)

## M5+ — Post-MVP

- Borderless transparent panel via `objc2-app-kit`.
- Live Client Data API integration → in-game overlays.
- Jungle timers / gold tracker / item value.
- Personalization layer (champion mastery, recent matches via `riven`).
- Optional cross-region support.

## Out of scope (not on the roadmap)

- Windows / Linux ports.
- Mobile companion.
- Cloud sync.
- Telemetry of any kind.
- Stats-website features (covered by op.gg / u.gg).

## How to influence the roadmap

Open a [feature request issue](.github/ISSUE_TEMPLATE/feature_request.yml) or start a Discussion. Items get pulled onto a milestone when (a) they fit one of the themes above, and (b) someone is willing to ship them.
