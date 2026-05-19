# Project Context: Mac-native LoL Coaching Tool (working name: TBD)

## What this is

A native macOS application that acts as a real-time League of Legends coaching tool, comparable in spirit to iTero.gg but built for Mac users from the ground up. The market gap is real: iTero, Mobalytics, Porofessor, and Blitz are all Windows-only because they depend on the Overwolf platform, which has no macOS support. League of Legends itself runs natively on Apple Silicon Macs, so Mac players are stuck without companion apps.

Core value proposition: **drafting coach + build/rune suggestions + LLM-generated explanations**, all running locally on the user's Mac with no Overwolf dependency, no Windows emulation, and no cloud round-trip for inference.

## What it is not (scope discipline)

- Not a cheat or automation tool. No memory reading of the LoL process, no input automation, no fog-of-war bypassing. Stays strictly within Riot's published APIs.
- Not a general-purpose LLM chatbot. The model is in service of structured coaching output, not free-form conversation.
- Not, in v1, a Windows port. macOS-first. Cross-platform can come later if there's interest.
- Not a competitor to OP.GG / u.gg as a stats website. The product is the live in-client experience.

## Architecture (high level)

Three layers, loosely coupled, each independently testable:

```
┌─────────────────────────────────────────────────────────┐
│  UI Layer (SwiftUI shell OR egui — decide in week 1)    │
└─────────────────────────────────────────────────────────┘
                          ▲
                          │ local IPC (unix socket or stdin/stdout JSON)
                          ▼
┌─────────────────────────────────────────────────────────┐
│  Rust Core                                              │
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────┐   │
│  │  LCU client  │  │  Draft model │  │  LLM runner  │   │
│  │  (irelia)    │  │  (ONNX via   │  │  (llama.cpp  │   │
│  │              │  │   ort crate) │  │   via FFI)   │   │
│  └──────────────┘  └──────────────┘  └──────────────┘   │
└─────────────────────────────────────────────────────────┘
                          ▲
                          │ HTTPS (localhost) + WebSocket
                          ▼
┌─────────────────────────────────────────────────────────┐
│  League Client (LCU API + Live Client Data API)         │
└─────────────────────────────────────────────────────────┘
```

### LCU integration
- Riot's League Client Update API runs on localhost on every machine where LoL is installed, including Mac.
- Credentials are in a lockfile at `~/Library/Application Support/Riot Games/League of Legends/lockfile` on macOS.
- Format: `LeagueClient:PID:port:password:protocol` — parse on app start.
- Auth is HTTPS Basic with username `riot` and the password from the lockfile. Self-signed cert; we need to trust Riot's root cert (published) or skip cert verification for the localhost loopback.
- Key endpoints for v1:
  - `GET /lol-champ-select/v1/session` — live champ select state
  - WebSocket `wss://127.0.0.1:{port}/` subscribed to `OnJsonApiEvent_lol-champ-select_v1_session` — push updates instead of polling
  - `GET /lol-summoner/v1/current-summoner` — who's logged in
  - `GET /lol-match-history/v1/products/lol/{puuid}/matches` — recent match history for champion pool inference
- Rust crates worth evaluating: `irelia` (LCU-focused), `shaco` (broader, includes Live Client Data API too). Probably pick one and stick with it.

### Live Client Data API (in-game)
- Unauthenticated REST on `https://127.0.0.1:2999/liveclientdata/*`. Only exists while a match is active.
- Use for in-game overlays (gold tracker, item value, jungle timers). Out of scope for MVP; relevant for v2.

### Draft model
- **This is not the LLM.** This is a small specialized model that takes structured input (10 champion IDs by role, side, patch) and outputs a win probability and/or champion suitability ranking.
- v1 strategy: start dumb. Logistic regression or gradient-boosted trees (XGBoost / LightGBM) on champion presence + side as features. A simple model on a few hundred thousand ranked games gets surprisingly close to the fancy stuff.
- Pipeline: pull match data via Riot API in Python → train → export to ONNX → load in Rust via the `ort` crate (ONNX Runtime bindings). Pure Rust alternative: `candle`, but `ort` is more mature for tabular models.
- Data source for v1: Riot Match-v5 API, free tier (100 requests / 2 minutes for personal keys, ~30k matches per day if you're careful). For broader data, consider scraping aggregate winrates from public sites — but check their ToS.
- Retrain cadence: monthly at minimum, every patch ideally. Build the pipeline once, automate retraining.

### LLM layer
- Job: **explain** the draft model's output in natural language. Not to make the recommendation.
- Recommended model for v1: **Llama 3.1 8B Instruct** or **Qwen 2.5 7B Instruct**, Q4_K_M quantization. ~5GB on disk, ~6GB RAM in use.
- Runtime: **llama.cpp** with Metal backend. On Apple Silicon (M1 and up) this gets 20–40 tokens/sec for 8B models, more than fast enough for our prompts.
- Rust integration: `llama-cpp-2` crate (binds to llama.cpp), OR run llama.cpp as a sidecar process and talk to it over its OpenAI-compatible HTTP server. Sidecar is easier to start, lets us swap the model implementation later.
- Prompt structure: a system prompt establishes the coach role + LoL terminology, then a structured user message with the champ select state + the draft model's numerical output, asking for a 2-3 sentence explanation. RAG over patch notes / champion data could come later.
- Do **not** ship the weights bundled. First-launch download from HuggingFace, with a progress UI.

### UI shell
Two viable paths, decide based on what you find more painful:

**Option A: SwiftUI front-end + Rust core sidecar**
- SwiftUI app talks to a Rust binary over a unix socket or stdin/stdout.
- Pros: native macOS look and feel, easiest path to overlays / borderless panels / accessibility APIs, App Store-ready if that ever matters.
- Cons: two languages, more moving parts, IPC layer to maintain.

**Option B: Pure Rust with egui or tauri**
- One language. Tauri gives you a webview + Rust backend; egui is immediate-mode native.
- Pros: single codebase, easier dev loop.
- Cons: overlays and accessibility on macOS are noticeably harder outside of native AppKit. Either path eventually drops to `objc2` for the panel-level tricks.

Recommendation: **start with Option B (egui) for the MVP**, switch to Option A if/when you need real overlays.

## macOS-specific concerns

These are the things that will eat time if you don't plan for them:

- **Code signing & notarization**: Apple Developer Program is $99/year. Without it, users get Gatekeeper warnings on every launch. For an open-source hobby project, ad-hoc signing + a Homebrew tap is a reasonable shipping path; for a polished product, get the developer account.
- **Permissions**: overlay features will eventually require Screen Recording and Accessibility permissions. Plan the UX around this — first-run wizard explaining what each is for.
- **Apple Silicon only, realistically**: M1/M2/M3/M4. Intel Macs are a long-tail audience for LoL and the LLM perf on Intel is bad. Ship Apple Silicon native, mention Intel as "untested, probably works minus the LLM."
- **Fullscreen LoL**: overlays don't compose over true exclusive fullscreen on macOS. The MVP should require borderless windowed mode and document this clearly. (LoL on Mac has had Metal fullscreen issues anyway, so most Mac players already run borderless.)

## Stack (proposed)

| Layer | Choice | Rationale |
|---|---|---|
| Language | Rust 1.75+ | Memory-safe, fast, good ML ecosystem maturing |
| LCU client | `irelia` | Most active LCU crate, good API |
| Async runtime | `tokio` | Standard, plays well with everything below |
| HTTP/WS | `reqwest` + `tokio-tungstenite` | Already what `irelia` uses |
| ONNX inference | `ort` | Stable bindings to ONNX Runtime |
| LLM inference | `llama-cpp-2` OR llama.cpp sidecar | Metal acceleration, mature |
| UI | `egui` (v1) → SwiftUI shell (v2) | Start simple, upgrade when needed |
| Window/overlay (v2) | `objc2` + `objc2-app-kit` | Required for borderless transparent panels |
| Build/dist | `cargo-bundle` + manual notarization | Standard for Rust macOS apps |
| Data pipeline (offline) | Python + Riot API + scikit-learn / XGBoost | Whatever's fastest to iterate in |
| Model format | ONNX | Cross-runtime, Rust-loadable |

## Riot API & ToS guardrails

- Apply for a personal API key at developer.riotgames.com (instant).
- Personal keys: 100 req / 2 min, 20 req / sec. Production keys (after application review): much higher.
- **Do not**: scrape data we don't have a right to, automate gameplay, read enemy info beyond what's in the public LCU, charge for the app without Riot approval.
- **Do**: respect rate limits, attribute Riot, mark the app as "isn't endorsed by Riot Games" in the UI footer.
- iTero markets itself as "Fully Riot Compliant" — aim for the same designation. Riot has a third-party app approval process; it's not strict but it exists.

## Milestones

### M0 — Foundation (Weekend 1)
- Cargo workspace set up.
- Parse the lockfile, authenticate to LCU, print champ select session JSON to stdout when it changes.
- WebSocket subscription working — no polling.
- **Done when**: open LoL, queue up, see champ select events streaming live in the terminal.

### M1 — Draft brain (Weekends 2–3)
- Python script pulling match data via Riot Match-v5 API. Aim for 100k–500k ranked games at your tier band.
- Train a baseline model. Logistic regression on champion-presence features is the v0; XGBoost on richer features is v1.
- Export to ONNX. Load in Rust with `ort`. Sanity check predictions match Python.
- Wire up: when champ select state changes, run the model, print top 3 recommended champions for your role.
- **Done when**: terminal shows live recommendations updating as champions get picked/banned.

### M2 — LLM commentary (Weekend 4)
- Download Llama 3.1 8B or Qwen 2.5 7B (Q4_K_M).
- Integrate llama.cpp via `llama-cpp-2` OR sidecar.
- Prompt template: system message + structured draft state + numerical recommendations → 2-3 sentence explanation.
- **Done when**: terminal shows recommendations + a natural-language "why" paragraph.

### M3 — Minimal UI (Weekends 5–6)
- egui window. Three panels: current champ select state, top recommendations with win probabilities, LLM commentary.
- Settings: pick your region, summoner name, LLM model size.
- Package as a `.app` bundle with `cargo-bundle`. Ad-hoc sign it.
- **Done when**: a friend can download a `.dmg`, drag to Applications, launch, queue up, and see useful output.

### M4 — Polish + ship v0.1 (Weekend 7)
- Onboarding flow. First-launch LLM download with progress bar.
- README, screenshots, Discord/GitHub issues set up.
- Post to r/leagueoflegends, r/macgaming, Mac LoL Discord servers. Gauge interest.

### M5+ — Overlays (post-MVP, only if M0–M4 land well)
- Borderless transparent panel via `objc2-app-kit`.
- Live Client Data API integration for in-game info.
- Jungle timers, gold tracker, item value. One feature per release.

## Open questions to resolve early

1. **Region/tier coverage for training data**: which queue, which ranks, which patches? More data isn't always better — meta shifts make old patches misleading. Probably last 2–3 patches, Emerald+ for signal quality.
2. **How personalized?**: iTero leans hard on champion pool personalization. v1 can be generic ("here's the best pick into this comp"); v2 adds "given your last 50 games, here's the best pick *for you*."
3. **What does "good" look like for the draft model?**: top-3 accuracy vs. high-elo picks is a reasonable proxy. Aim for >50% top-3 hit rate as a starting bar. Pros pick something in your top-3 list a majority of the time.
4. **Latency budget**: champ select is fast. Total pipeline (LCU event → model → LLM → render) should be under 2 seconds, ideally under 1. LLM is the slow part — keep prompts short, cache where possible.
5. **Licensing**: MIT or Apache-2.0 for the code. Model weights have their own licenses (Llama 3.1 has a community license, Qwen 2.5 is Apache-2.0 — prefer Qwen for fewer licensing headaches).

## Resources & references

- Riot Developer Portal: https://developer.riotgames.com
- LCU community docs: https://hextechdocs.dev, https://www.mingweisamuel.com/lcu-schema/tool/
- Riot Match-v5 API reference: https://developer.riotgames.com/apis#match-v5
- `irelia` crate: https://crates.io/crates/irelia
- `ort` (ONNX Runtime Rust): https://github.com/pykeio/ort
- `llama-cpp-2` crate: https://crates.io/crates/llama-cpp-2
- llama.cpp: https://github.com/ggerganov/llama.cpp
- `objc2` ecosystem: https://github.com/madsmtm/objc2
- egui: https://github.com/emilk/egui
- Apple notarization guide: https://developer.apple.com/documentation/security/notarizing-macos-software-before-distribution

## Project values (the boring but important part)

- **Ship the MVP before adding features.** The temptation to build the perfect overlay first will be strong. Resist it.
- **Local-first, privacy-respecting.** No telemetry by default. The LLM runs on-device. Match data analysis happens locally.
- **Be honest about what the model knows.** Don't hallucinate confidence. If the model has low certainty, say so in the UI.
- **Riot-compliant by design.** If a feature requires anything outside the LCU + Live Client Data API + public Riot APIs, it doesn't ship.
- **Open source from day one.** The Mac LoL audience is small and the tool will only get better with community input.
