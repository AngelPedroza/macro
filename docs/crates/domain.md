# `macro-domain`

The pure crate. Defines the language of the application + the port traits adapters must satisfy + the orchestrator (`Coach`) that sequences everything.

> **Audience:** Anyone touching domain types, port traits, or `Coach`. Read [`../architecture/overview.md`](../architecture/overview.md) first if you haven't.

## The one invariant

`crates/domain/Cargo.toml` must have **zero adapter dependencies**: no `reqwest`, no `irelia`, no `riven`, no `ort`, no `rusqlite`, no `eframe`. Allowed deps are the ones already there: `tokio` (sync/rt/macros features only), `futures-core`, `futures-util`, `async-trait`, `serde`, `thiserror`, `tracing`.

CI checks this on every PR via `cargo tree -p macro-domain` grep.

## Layout

```
crates/domain/src/
├── lib.rs          ← Re-exports. The "prelude" submodule is what adapters import.
├── coach.rs        ← The orchestrator. Single tokio task. Only sequencing logic lives here.
├── events.rs       ← AppEvent / UiCommand: the wire between Coach and UI.
├── domain/
│   ├── mod.rs      ← Re-export hub.
│   ├── error.rs    ← DomainError + user_message() mapping.
│   ├── ids.rs      ← Newtype IDs (Puuid, SummonerId, MatchId, ChampId, Patch).
│   └── lol.rs      ← LoL value types (Account, Summoner, ChampSelectState, MatchRecord, ...).
└── ports/
    ├── mod.rs      ← Re-export hub.
    ├── lcu.rs      ← LcuEventStream.
    ├── riot.rs     ← RiotApi.
    ├── draft.rs    ← DraftModel.
    ├── llm.rs      ← LlmCompletion.
    └── storage.rs  ← SettingsStore + ChampionCatalog.
```

## The ports

### `LcuEventStream`

```rust
pub trait LcuEventStream: Send {
    fn subscribe(&mut self) -> LcuEventBoxStream; // Pin<Box<dyn Stream<Item = LcuEvent> + Send>>
}
```

Push-based feed of LCU events. Adapters own reconnection, lockfile watching, and cert handling.

### `RiotApi`

Async trait. Read-only access to public Riot REST APIs (ACCOUNT-V1, SUMMONER-V4, LEAGUE-V4, MATCH-V5, CHAMPION-MASTERY-V4). Adapters are responsible for honoring rate limits.

### `DraftModel`

Synchronous. CPU-bound. Coach dispatches calls via `tokio::task::spawn_blocking`.

### `LlmCompletion`

Async. Must be cancellation-safe — dropping the future cancels the in-flight request without corrupting the connection.

### `SettingsStore` + `ChampionCatalog`

Storage ports. Implementations live in `macro-app` for v1 (small enough not to need their own crate).

## The `DomainError` model

```rust
pub enum DomainError {
    LcuUnavailable(String),
    Riot(String),
    Draft(String),
    Llm(String),
    Storage(String),
    Catalog(String),
    Other(String),
}
```

Adapter errors implement `From<TheirError> for DomainError`. Port traits only ever return `DomainError`. The UI never matches on these variants — Coach maps `DomainError → AppEvent::Error { user_message, debug_detail }` via `DomainError::user_message()`.

## `Coach`

Single tokio task. Owns the LCU stream + (eventually) the DraftModel / LlmCompletion / RiotApi / Settings / Catalog references.

Sequencing logic — and *only* sequencing logic — lives here. The Coach decides:
- When to call the draft model.
- When to ask the LLM (and when to cancel an in-flight request).
- What `AppEvent` to emit and in what order.

It does **not** decide:
- How to talk to the LCU (`lcu` crate's problem).
- How to score a draft (`draft` crate's problem).
- How to render UI (`app` crate's problem).

## How to add a new port

See [`../contributing.md`](../contributing.md) "How to add a new port (the 5-step recipe)".

## Testing

`cargo test -p macro-domain` runs:

- Newtype ID round-trip serde tests (`ids.rs`).
- `Patch::short()` truncation test.
- `DraftScores::top()` sort/truncate test.
- `Coach::run()` against fake adapters (empty stream + selection-forward).

No I/O. Should always pass in <1 second.

## Stability

This crate is the most stable in the workspace by design. Breaking changes here ripple through every adapter. When in doubt:

1. Add a new port or new domain type rather than mutating an existing one.
2. Deprecate before removing (`#[deprecated]` attribute).
3. Bump the workspace minor version when public types change.

## Related docs

- [`../architecture/overview.md`](../architecture/overview.md)
- [`../glossary.md`](../glossary.md) — for term definitions
- [`lcu.md`](./lcu.md), [`riot.md`](./riot.md), [`draft.md`](./draft.md), [`llm.md`](./llm.md), [`app.md`](./app.md) — adapter crate docs
