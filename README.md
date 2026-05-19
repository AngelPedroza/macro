# Macro — Mac-native League of Legends coaching tool

> A real-time drafting coach + build/rune assistant for League of Legends, running natively on Apple Silicon Macs. Local-first, open-source, no Overwolf required.

![status](https://img.shields.io/badge/status-pre--alpha-orange)
![license](https://img.shields.io/badge/license-Apache--2.0-blue)
![rust](https://img.shields.io/badge/rust-1.90%2B-orange)
![platform](https://img.shields.io/badge/platform-macOS%20(Apple%20Silicon)-black)

## What it is

Macro fills the Mac-shaped hole in the LoL companion-app ecosystem. Tools like iTero, Mobalytics, Porofessor, and Blitz are all Windows-only because they depend on Overwolf — which has no macOS port. League of Legends itself runs natively on Apple Silicon, so Mac players are stuck without companion apps.

Macro is:

- **A drafting coach.** It watches your champ-select via the official League Client (LCU) local API and recommends picks with win-probability scores.
- **A coach that talks.** A locally-hosted LLM (Qwen 2.5 7B via llama.cpp + Metal) writes 2-3 sentences explaining each recommendation in plain English.
- **Local-first.** No cloud round-trip, no telemetry, no account required beyond your normal Riot account. Everything runs on your machine.
- **Riot-compliant by design.** Built entirely against published Riot APIs. No memory reads, no input automation, no fog-of-war bypassing.

## Status

Pre-alpha. Currently scaffolding the M0 foundation — see [ROADMAP.md](./ROADMAP.md) and [IMPLEMENTATION_PLAN.md](./IMPLEMENTATION_PLAN.md). The first installable build (`v0.1.0`) is the M4 milestone.

## Requirements

- macOS 13+ on Apple Silicon (M1 / M2 / M3 / M4). Intel Macs are unsupported.
- League of Legends installed and signed in.
- Rust 1.90+ to build the core. [rustup.rs](https://rustup.rs/).
- Xcode 15+ to build the SwiftUI app (M3+).

## Quick start (developer build)

Rust core (headless, M0+):

```bash
git clone https://github.com/AngelPedroza/macro
cd macro
./scripts/fetch-riot-cert.sh      # one-time: pulls Riot's root cert
cargo run -p macro-app -- --headless
```

Open the League client and queue up — champ-select events stream to stdout as JSON. The SwiftUI shell that consumes those events lands in M3:

```bash
open macos/MacroApp/MacroApp.xcodeproj   # M3+
```

## How it works

```
   ┌──────────────────────────────────┐
   │ SwiftUI app (macos/MacroApp/)    │  Native macOS UI
   │   IPCClient over Unix socket     │
   └─────────────┬────────────────────┘
                 │ NDJSON
                 ▼
   ┌──────────────────────────────────┐
   │ macro-core (Rust helper tool)    │
   │   Coach orchestrator             │
   │   ├── irelia LCU adapter         │
   │   ├── ort + CoreML draft model   │
   │   └── llama.cpp Metal sidecar    │
   └─────────────┬────────────────────┘
                 │
                 ▼
   LCU + Riot REST + Live Client Data API
```

Internal architecture is hexagonal (ports & adapters), with the UI living in a separate Swift process. See [docs/architecture/overview.md](./docs/architecture/overview.md).

## Docs

- [docs/onboarding.md](./docs/onboarding.md) — first-day setup, Riot key, build steps.
- [docs/architecture/overview.md](./docs/architecture/overview.md) — why hexagonal, where each crate sits.
- [docs/glossary.md](./docs/glossary.md) — LoL + architecture terms.
- [docs/contributing.md](./docs/contributing.md) — how to open a PR, where to add a new port.

## Contributing

PRs welcome. Read [CONTRIBUTING.md](./CONTRIBUTING.md) and follow our [Code of Conduct](./CODE_OF_CONDUCT.md). Security disclosures: see [SECURITY.md](./SECURITY.md).

## License

[Apache-2.0](./LICENSE). Model weights (Qwen 2.5) carry their own Apache-2.0 license. See [NOTICE](./NOTICE) for third-party attributions.

---

Macro isn't endorsed by Riot Games and doesn't reflect the views or opinions of Riot Games or anyone officially involved in producing or managing League of Legends. League of Legends and Riot Games are trademarks or registered trademarks of Riot Games, Inc.
