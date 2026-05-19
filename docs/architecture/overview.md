# Architecture Overview

> **Audience:** A Rust-literate developer who has never seen this codebase, and may not be familiar with hexagonal architecture or with League of Legends internals. We assume you know what `tokio` and `Cargo.toml` are. We do not assume you know what an LCU or a PUUID is.

## The 30-second pitch

Macro is split into:

- **One domain crate** (`macro-domain`) that knows the language of the problem — "champ select", "draft model recommendation", "coaching commentary" — and nothing about HTTP, ONNX, llama.cpp, or GUI frameworks.
- **Several adapter crates** (`macro-lcu`, `macro-riot`, `macro-draft`, `macro-llm`) that each implement one **port trait** defined in the domain. An adapter is the only place that knows about its underlying technology.
- **One Rust composition root** (`macro-app`) that picks concrete adapters at startup, wires them into the `Coach` orchestrator, and exposes events over a Unix-domain socket. **No UI lives in Rust.**
- **A SwiftUI app** (`macos/MacroApp/`) that bundles the Rust binary as a helper tool, spawns it on launch, connects to the socket, and renders native macOS UI from the `AppEvent` stream.

That's hexagonal architecture (a.k.a. ports & adapters) with the UI layer crossing a process boundary. The diagram below makes it concrete.

## The hexagon (with process split)

```
   ╔═══ Swift process (macOS app) ════════════════════════════╗
   ║                                                          ║
   ║   ┌────────────────────────────────────────────────┐     ║
   ║   │            SwiftUI views (ContentView)         │     ║
   ║   │   reads @Published AppEvent, sends UiCommand   │     ║
   ║   └──────────────────────┬─────────────────────────┘     ║
   ║                          │                               ║
   ║   ┌──────────────────────┴─────────────────────────┐     ║
   ║   │            IPCClient (NWConnection)            │     ║
   ║   │  decodes NDJSON AppEvent / encodes UiCommand   │     ║
   ║   └──────────────────────┬─────────────────────────┘     ║
   ╚══════════════════════════│═══════════════════════════════╝
                              │ Unix-domain socket
                              │ ~/Library/Application Support/Macro/ipc.sock
   ╔══════════════════════════│═══════════════════════════════╗
   ║   Rust process (macro-core helper tool)                  ║
   ║   ┌──────────────────────┴─────────────────────────┐     ║
   ║   │           IPC server (in macro-app)            │     ║
   ║   │   forwards AppEvent to socket, parses commands │     ║
   ║   └──────────────────────┬─────────────────────────┘     ║
   ║                          │ mpsc channel                   ║
   ║   ┌──────────────────────┴─────────────────────────┐     ║
   ║   │       Coach orchestrator (macro-domain)        │     ║
   ║   │   only place sequencing logic lives            │     ║
   ║   └──┬──────────────┬──────────────┬───────────────┘     ║
   ║      │              │              │                     ║
   ║  LcuEventStream  DraftModel   LlmCompletion ...          ║
   ║      │              │              │                     ║
   ║  macro-lcu      macro-draft    macro-llm                 ║
   ║  (irelia, WS,   (ort+CoreML)   (llama.cpp Metal          ║
   ║   certs)                        sidecar via HTTP)        ║
   ╚══════════════════════════════════════════════════════════╝
```

Everything inside the Rust hexagon (`macro-domain`) is pure: no `reqwest`, no `irelia`, no ONNX runtime, and **no GUI**. The Swift process is the GUI adapter — it's "just another adapter" that happens to live across a Unix socket instead of a function call.

Everything outside is replaceable:
- Swap `irelia` for a different LCU client → just replace `macro-lcu`.
- Swap `ort` for `candle` → just replace `macro-draft`.
- Swap llama.cpp for MLX → replace `macro-llm`.
- Swap SwiftUI for a web frontend → replace `macos/MacroApp/`. Same Unix-socket protocol.

## Why this shape (and not something simpler)

Four honest reasons:

1. **The dominant signal is push, not pull.** Half the app is event-driven (LCU WebSocket fires whenever someone picks a champion). A classic layered "UI → service → repository" stack assumes synchronous request/response and reads awkwardly when applied to streaming data.
2. **We need to swap pieces.** llama.cpp may be replaced by a faster inference runtime. The Python crawler may move to Rust. Hexagonal makes each of those a localized change.
3. **It's testable.** The `Coach` runs end-to-end with fake adapters (`FakeLcuStream`, `FakeDraftModel`, `FakeLlmCompletion`) in `cargo test -p macro-domain`. Zero real I/O, fast, reliable.
4. **The UI is genuinely a different language.** Rust has no first-class native macOS UI; SwiftUI does. The hex pattern already isolates the UI behind events — putting it across an IPC boundary is "just another adapter," not a special case.

We did **not** pick:

- **Actor framework (Actix/Ractor)**: overkill for a solo-dev MVP. Tokio tasks + `mpsc` is the 80/20.
- **Pure layered architecture**: doesn't fit the push-driven nature of the LCU feed.
- **Modular monolith without ports**: works for ~10kloc, breaks down once you want to test sequencing without standing up real adapters.
- **Pure Rust UI (egui / iced / tauri)**: workable but functional-looking, not native. Considered for v1, dropped after deciding native polish is part of the value prop (Mac users tolerate iTero's Windows-only situation specifically because no one shipped a *good* Mac alternative).
- **Single-language SwiftUI + Swift LCU client**: would mean rebuilding `irelia`, `riven`, `ort` integration, and `llama.cpp` plumbing in Swift. Throws away the mature Rust ecosystem for this domain.

## The ports, in plain English

(Each lives in `crates/domain/src/ports/`; see [`crates/domain.md`](../crates/domain.md) for the trait signatures.)

| Port | Plain English | Adapter |
|---|---|---|
| `LcuEventStream` | "Tell me when champ-select changes." | `macro-lcu::IreliaLcuStream` |
| `RiotApi` | "Look up info from Riot's public REST APIs." | `macro-riot::RivenRiotApi` (stub in M0) |
| `DraftModel` | "Score every champion against this draft state." | `macro-draft::OnnxDraftModel` (stub in M0; real in M1) |
| `LlmCompletion` | "Write me 2-3 sentences explaining why these picks." | `macro-llm::SidecarLlm` (stub in M0; real in M2) |
| `SettingsStore` | "Persist + load user settings." | `macro-app::FileSettingsStore` (lands M3) |
| `ChampionCatalog` | "Give me champion metadata from Data Dragon." | `macro-app::DdragonChampionCatalog` (lands M3) |

## The orchestrator (Coach)

`Coach` is a single tokio task that owns the sequencing logic. It looks like this in pseudocode:

```
loop {
    let lcu_event = lcu.next().await;
    match lcu_event {
        ChampSelectUpdate(state) => {
            emit AppEvent::SelectionChanged(state);

            // M1: ask the draft model
            let scores = draft.predict(&state);
            emit AppEvent::RecommendationReady(scores.top(3));

            // M2: ask the LLM
            let commentary = llm.complete(...).await;
            emit AppEvent::CommentaryReady(commentary);
        }
        Disconnected => emit AppEvent::Disconnected,
        ...
    }
}
```

Coach writes `AppEvent`s into a `mpsc::Sender<AppEvent>`. The IPC server inside `macro-app` drains that channel and writes one JSON line per event to the Unix-domain socket. The Swift side decodes one event per line, mutates its `@Published` state, and SwiftUI re-renders. The UI process never imports `irelia`, `riven`, `ort`, or even `tokio`. That's the whole point.

## Async + concurrency, in one breath

- One **multi-thread tokio runtime** lives in the Rust `macro-app` process.
- `Coach` is **one** tokio task — not one per event.
- **CPU-bound work** (draft inference) goes through `tokio::task::spawn_blocking`.
- Coach → IPC server: `tokio::sync::mpsc::Sender<AppEvent>` (bounded, 64).
- IPC server → Swift: newline-delimited JSON over a Unix-domain socket.
- Swift → IPC server: newline-delimited JSON `UiCommand`.
- IPC server → Coach: `tokio::sync::mpsc::Sender<UiCommand>`.
- SwiftUI side: `IPCClient` owns a `NWConnection`. Receive callbacks publish to `@Published` properties on the `MainActor`. SwiftUI re-renders.

More detail in [`async-model.md`](./async-model.md) once it lands in M3.

## Error model

- Every adapter has its own `thiserror` enum (`LcuError`, `RiotError`, …).
- Adapter errors map into `domain::DomainError` via `From` impls.
- Port traits **only** return `DomainError`.
- The UI never matches on error types — Coach maps `DomainError → AppEvent::Error { user_message, debug_detail }`.

Full details in [`error-model.md`](./error-model.md) (lands M4).

## What changes when you want to add a feature

| Kind of change | Where it lives |
|---|---|
| New domain concept (e.g. "Rune") | `crates/domain/src/domain/` (Rust) **and** `macos/MacroApp/Models.swift` (Swift mirror) |
| New port (e.g. "RuneSuggester") | `crates/domain/src/ports/` |
| New adapter for an existing port | New crate `crates/<name>/`, depending only on `macro-domain` |
| Wiring a new adapter into the core | `crates/app/src/main.rs` (the Rust composition root) |
| New `AppEvent` variant | `crates/domain/src/events.rs` (Rust) **and** `macos/MacroApp/Models.swift` (Swift) **and** a handler in `ContentView` |
| New UI element / panel | `macos/MacroApp/` (SwiftUI views) |
| New training feature | `pipeline/` (Python, offline) |

If you can't decide which bucket your change belongs in, open a Discussion — that uncertainty often means the change needs to be split.

## The IPC contract

The Unix-domain socket at `~/Library/Application Support/Macro/ipc.sock` speaks newline-delimited JSON. One frame = one line = one serialized `AppEvent` (Rust → Swift) or `UiCommand` (Swift → Rust).

Schema source of truth: Rust types in `crates/domain/src/events.rs` and `crates/domain/src/domain/`. Swift `Codable` structs in `macos/MacroApp/Models.swift` are a hand-maintained mirror. When you change a Rust type, update the Swift mirror in the same PR — CI's `docs-check.yml` is extended to enforce this in M3.

Wire format examples:

```
{"SelectionChanged":{"local_cell":0,"local_role":"Mid",...}}
{"RecommendationReady":{"top":[[103,0.62],[157,0.58],...],"scores":{...}}}
{"CommentaryReady":{"text":"...","elapsed_ms":820}}
{"SetLlmEnabled":false}
{"Shutdown":null}
```

## Further reading

- [`event-flow.md`](./event-flow.md) — LCU event lifecycle into the UI (lands M3).
- [`async-model.md`](./async-model.md) — runtime placement + channels (lands M3).
- [`error-model.md`](./error-model.md) — DomainError + adapter error mapping (lands M4).
- [`../crates/domain.md`](../crates/domain.md) — domain crate reference.
- [`../crates/lcu.md`](../crates/lcu.md) — LCU adapter reference.
- Patterns we draw on: Cockburn's [Hexagonal Architecture](https://alistair.cockburn.us/hexagonal-architecture/), Vaughn Vernon's "Implementing Domain-Driven Design" (the application-service / port-adapter portions).
