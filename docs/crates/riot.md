# `macro-riot`

Riot public REST API adapter. Implements [`macro_domain::ports::RiotApi`] using the [`riven`](https://docs.rs/riven) crate (auto-generated from Riot's official schema; built-in rate limiter).

## Status

- **M0 (current)**: stub. Every method returns `RiotError::NotImplemented`. Crate exists to lock the architecture seam — adding real impls later is wiring, not refactor.
- **v2**: first real use. Personalization features (champion mastery for tie-breaking, ranked tier lookup for tier-aware recs).

Until v2, the Python pipeline under `pipeline/` does the bulk training-data crawl. The runtime app does not touch the public Riot API.

## Why `riven` and not roll-our-own

- **Typed routing**: `PlatformRoute::LA1` vs `RegionalRoute::AMERICAS`. LoL routing mistakes become compile errors instead of silent 404s.
- **Generated from Riot's spec**: new endpoints land quickly without manual upkeep.
- **Rate limiter is built-in**: application + method buckets, respects `Retry-After`, configurable retry count via `RiotApiConfig::set_retries`.

## Routing cheat-sheet

| API | Routing | Example value for our use |
|---|---|---|
| ACCOUNT-V1 | regional | `RegionalRoute::AMERICAS` (LA1 → americas) |
| SUMMONER-V4 | platform | `PlatformRoute::LA1` |
| LEAGUE-V4 | platform | `PlatformRoute::LA1` |
| MATCH-V5 | regional | `RegionalRoute::AMERICAS` |
| CHAMPION-MASTERY-V4 | platform | `PlatformRoute::LA1` |

`PlatformRoute::LA1` and friends have a `.to_regional()` helper.

## Rate limits

Personal key (free tier):

- **20 req/s**
- **100 req / 2 min**

Per region — LA1 and AMERICAS share no bucket. `riven` enforces this automatically.

A 429 carries:
- `Retry-After: <seconds>`
- `X-Rate-Limit-Type: application | method | service`

If you see persistent 429s, check `RiotApiConfig::set_retries(3)` (default).

## Production key

Once Macro has user traction, apply for a production key at [developer.riotgames.com](https://developer.riotgames.com) under "Apps". Production keys come with much higher limits and don't expire every 24h.

## Endpoints we will call (v2)

| Method | Riot endpoint | Purpose |
|---|---|---|
| `account_by_riot_id` | `ACCOUNT-V1 /accounts/by-riot-id/{name}/{tag}` | Onboarding: Riot ID → PUUID |
| `summoner_by_puuid` | `SUMMONER-V4 /summoners/by-puuid/{puuid}` | Get `summonerId` for LEAGUE-V4 |
| `league_entries_by_summoner` | `LEAGUE-V4 /entries/by-summoner/{id}` | Caller's tier for tier-aware recs |
| `champion_mastery_by_puuid` | `CHAMPION-MASTERY-V4 /champion-masteries/by-puuid/{puuid}` | Champion pool prior |
| `match_ids_by_puuid` | `MATCH-V5 /matches/by-puuid/{puuid}/ids` | Recent matches |
| `match_by_id` | `MATCH-V5 /matches/{matchId}` | Match record for post-game review |

## Deprecations — never call

- `SUMMONER-V4 /summoners/by-name/{name}`
- `SUMMONER-V4 /summoners/by-account/{accountId}`

Both gone in favor of Riot ID + ACCOUNT-V1.

## Adapter-native errors

```rust
pub enum RiotError {
    NotImplemented,         // M0 stub variant
    Riven(String),          // wraps riven's RiotApiError when we wire it up
}
```

Maps into `DomainError::Riot(_)` via `From`.

## Tests (target)

- **Unit**: error mapping coverage.
- **Live**: `cargo test -p macro-riot --features live -- --ignored`. Gated; runs only when `RIOT_API_KEY` is in env. Calls `account_by_riot_id` with a known account. Skipped in CI.

## API key management

- Never commit a key. CI scans for `RGAPI-` strings.
- Runtime config (v2): read from `~/Library/Application Support/Macro/settings.json` (encrypted? TBD when we get there). For dev, env var `RIOT_API_KEY`.
- Personal keys expire every 24h. The app should detect 401, show "Riot key expired" in UI, and link to the developer portal.

## How to enable the real impl (when v2 work begins)

1. Uncomment the `riven` dep in `Cargo.toml`.
2. Replace `RivenRiotApi` field-less struct with one holding a `RiotApi` (riven's client).
3. Map each port method to the corresponding `riven` call. Translate the response into the domain type.
4. Map `riven::RiotApiError` into `RiotError::Riven` via `From`.
5. Live-test against `RIOT_API_KEY` in env.
6. Update [`../crates/riot.md`](./riot.md) to reflect that the stub is gone.

## Related docs

- [`domain.md`](./domain.md) — the port trait this adapter implements.
- [`../glossary.md`](../glossary.md) — `PUUID`, `Summoner ID`, `Riot ID`, `Match ID`.
- [`../onboarding.md`](../onboarding.md) — Riot API key setup.
