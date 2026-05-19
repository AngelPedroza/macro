# `macro-lcu`

LCU adapter. Implements [`macro_domain::ports::LcuEventStream`] using the [`irelia`](https://docs.rs/irelia) crate for the local League client REST + WebSocket protocol.

## Status

- **M0.1 (done)**: stub stream.
- **M0.2 (done, 2026-05-18)**: lockfile parser (`src/lockfile.rs`) + watcher (`src/watcher.rs`, `PollWatcher` @ 250 ms). 9 unit tests.
- **M0.3 (done, 2026-05-19)**: HTTPS REST client (`src/client.rs`) w/ Riot root cert embedded via `include_bytes!`, pre-baked Basic-auth header, `https_only(true)`. `LcuRestClient::current_summoner()` smoke endpoint. `IreliaLcuStream` now emits `LcuEvent::CurrentSummoner` after `Connected`. 11 unit tests + 1 ignored live-LCU integration test.
- **M0.4 (next)**: WebSocket subscribe to `OnJsonApiEvent_lol-champ-select_v1_session`, emit `LcuEvent::ChampSelectUpdate`. Reconnection w/ exponential backoff.

## What this crate is responsible for

1. **Finding the League client**: watch `~/Library/Application Support/Riot Games/League of Legends/lockfile` for create/delete. Parse `name:pid:port:password:protocol`.
2. **Authenticating**: HTTPS Basic auth with username `riot`, password from the lockfile. Trust Riot's published root cert (bundled in `assets/riotgames.pem`); do **not** disable cert verification.
3. **REST calls** we need:
   - `GET /lol-summoner/v1/current-summoner` — identify the caller w/o asking for a Riot ID.
   - `GET /lol-champ-select/v1/session` — initial champ-select state.
   - `GET /lol-match-history/v1/products/lol/{puuid}/matches` — local recent matches.
4. **WebSocket subscription**: `wss://127.0.0.1:{port}/`, subscribe frame `[5, "OnJsonApiEvent_lol-champ-select_v1_session"]`, parse `[8, eventName, data]` events.
5. **Mapping** LCU JSON payloads to `macro_domain::domain::ChampSelectState`.

## What this crate is NOT responsible for

- Drafting logic (`macro-draft` problem).
- LLM commentary (`macro-llm` problem).
- Riot REST (the public APIs are `macro-riot`'s problem, separate adapter).
- Live Client Data API on port 2999 (will get its own port in v2).

## Layout (target by end of M0.4)

```
crates/lcu/
├── Cargo.toml
├── assets/
│   └── riotgames.pem        ← committed; fetched by scripts/fetch-riot-cert.sh (M0.3)
├── src/
│   ├── lib.rs               ← re-exports + IreliaLcuStream impl of LcuEventStream
│   ├── lockfile.rs          ← parser (done M0.2)
│   ├── watcher.rs           ← PollWatcher-backed lockfile watcher (done M0.2)
│   ├── client.rs            ← HTTPS REST client (irelia-backed, M0.3)
│   ├── ws.rs                ← WebSocket subscription (M0.4)
│   └── mapping.rs           ← LCU JSON → domain types (M0.4)
└── tests/
    └── fixtures/
        ├── lockfile.txt     ← done M0.2
        └── champ_select_session.json   ← M0.4
```

## Adapter-native errors

```rust
pub enum LcuError {
    LockfileMissing,
    LockfileParse(String),
    Transport(String),
}
```

Maps into `DomainError::LcuUnavailable(_)` via `From`.

## Tests (target)

- **Lockfile parse**: feed `"LeagueClient:12345:54321:abc:https"` to the parser, assert fields.
- **Fixture replay**: feed a recorded WS event log through the mapping layer, assert the resulting `LcuEvent`s.
- **No live-LCU tests by default**. A future integration test gated by `LCU_TESTS=1` may exercise a real client.

## Common pitfalls

- **Lockfile is deleted on client quit.** Don't read it once; watch it.
- **macOS fsevents has latency + reliability gaps** for files created in dirs that just came into existence. We use `notify::PollWatcher` (250 ms poll) rather than `RecommendedWatcher` for determinism — the lockfile changes maybe twice per game session, so polling is the right trade-off.
- **Cert PEM is committed**, not gitignored — it's a public certificate, not a secret. Re-fetching is idempotent via `scripts/fetch-riot-cert.sh`.
- **Summoner fetch runs in a spawned task** after `Connected` so a slow LCU response can't block a fast `Disconnected` from being surfaced. Worst-case symptom: UI sits at "Connecting" until the REST call completes.
- **The lockfile path's parent dir may not exist** on machines that have never run LoL. The watcher creates it before watching.
- **Self-signed cert.** Trust `assets/riotgames.pem` explicitly. `danger_accept_invalid_certs(true)` is a footgun.
- **WS subscribe frame is `[5, ...]` not `{ "op": "subscribe", ... }`.** It's a positional JSON array (LCU is built on a Java framework with a quirky protocol).
- **`port` in lockfile is an `u16`, not a string.** Parse it as `u16`.

## How to implement an adapter for `LcuEventStream`

If you ever need to swap `irelia` for a different LCU client (e.g. `shaco`):

1. Add the new crate as a dep in `Cargo.toml`.
2. Implement `LcuEventStream` for a new struct (e.g. `ShacoLcuStream`).
3. Don't change `macro-domain`. The port trait stays the same.
4. Update `crates/app/src/main.rs` to construct your impl instead of `IreliaLcuStream`.
5. Update this doc with the new adapter's quirks.

## Related docs

- [`domain.md`](./domain.md) — the port trait this adapter implements.
- [`../glossary.md`](../glossary.md) — `LCU`, `Lockfile`, `PUUID`, `Champ select`, `Riot ID`.
- Riot dev portal: <https://developer.riotgames.com> (LCU isn't documented officially; we cite [hextechdocs.dev](https://hextechdocs.dev)).
