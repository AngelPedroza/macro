# Macro — Documentation

Welcome. If you're reading this, you've probably just cloned the repo. This `docs/` tree is the navigation hub.

## Suggested reading order

1. [`onboarding.md`](./onboarding.md) — first-day setup. Tools to install, the Riot API key flow, how to run the app from source.
2. [`architecture/overview.md`](./architecture/overview.md) — what's hexagonal architecture and why we use it. Read before opening any crate.
3. [`glossary.md`](./glossary.md) — quick lookup for LoL terms (LCU, PUUID, champ select, …) and architecture terms (port, adapter, mpsc, …).
4. [`crates/`](./crates/) — one doc per workspace crate. Pick whichever you're touching.
5. [`contributing.md`](./contributing.md) — once you're ready to open a PR.

## Repo map

```
macro/
├── crates/             ← Rust core (single helper-tool binary)
│   ├── domain/         ← Pure types + port traits + Coach orchestrator. NO I/O.
│   ├── lcu/            ← LCU adapter (talks to the local League client).
│   ├── riot/           ← Public Riot REST adapter (v2 personalization).
│   ├── draft/          ← ONNX draft model adapter.
│   ├── llm/            ← llama.cpp sidecar adapter.
│   └── app/            ← Headless binary + IPC server (Unix-domain socket NDJSON).
├── macos/              ← SwiftUI app
│   └── MacroApp/       ← Xcode project that bundles the Rust binary as helper tool.
├── pipeline/           ← Python offline training pipeline.
├── docs/               ← You are here.
├── scripts/            ← Build / packaging / cert-fetch helpers.
└── .github/            ← CI, dependabot, issue templates.
```

Top-level project files: [`README.md`](../README.md), [`ROADMAP.md`](../ROADMAP.md), [`IMPLEMENTATION_PLAN.md`](../IMPLEMENTATION_PLAN.md), [`CONTRIBUTING.md`](../CONTRIBUTING.md), [`SECURITY.md`](../SECURITY.md).

## The one architectural invariant you must not break

The `macro-domain` crate has **zero adapter dependencies**. No `reqwest`, no `irelia`, no `riven`, no `ort`, no `rusqlite`, no `eframe` may appear in its `Cargo.toml`. If you find yourself wanting to add one, you're trying to write an adapter, not a domain change. Read [`architecture/overview.md`](./architecture/overview.md) before doing anything else.

CI enforces this on every PR — see `.github/workflows/ci.yml`'s `hex-invariant` job.
