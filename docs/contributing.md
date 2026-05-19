# Contributing

Top-level pointer is at [`../CONTRIBUTING.md`](../CONTRIBUTING.md). This document is the long-form guide — read it once, then refer back as needed.

## The five rules in one place

1. **Open an issue before non-trivial work.** Lets us catch architectural mismatches early.
2. **Don't break the hexagonal invariant.** `macro-domain` has zero adapter deps. CI enforces this.
3. **Docs alongside code.** Touching `crates/<X>/src/**`? Update `docs/crates/<X>.md` in the same PR. CI enforces this (`.github/workflows/docs-check.yml`).
4. **Sign your commits.** `git commit -s` — adds the DCO `Signed-off-by:` trailer.
5. **No Riot ToS violations.** LCU + Live Client Data + public Riot REST only. No memory reads, no input automation, no fog-of-war bypass.

## How to add a new port (the 5-step recipe)

Suppose you want to add a `RuneSuggester` port that recommends runes for a champion + role combo.

### Step 1 — Define domain types

In `crates/domain/src/domain/lol.rs`, add the value types the port will deal in:

```rust
pub struct RuneSuggestion {
    pub primary_tree: u32,
    pub keystone: u32,
    pub secondary_tree: u32,
    pub shards: [u32; 3],
}
```

### Step 2 — Add the port trait

Create `crates/domain/src/ports/runes.rs`:

```rust
use async_trait::async_trait;

use crate::domain::{ChampId, DomainError, Role, RuneSuggestion};

#[async_trait]
pub trait RuneSuggester: Send + Sync {
    async fn suggest(
        &self,
        champion: ChampId,
        role: Role,
    ) -> Result<RuneSuggestion, DomainError>;
}
```

Re-export from `crates/domain/src/ports/mod.rs`:

```rust
mod runes;
pub use runes::RuneSuggester;
```

### Step 3 — Map adapter errors

Inside whichever adapter crate implements this port, add a native error type and a `From` impl into `DomainError`:

```rust
#[derive(Debug, thiserror::Error)]
pub enum RuneError {
    #[error("upstream rune service unreachable: {0}")]
    Upstream(String),
}

impl From<RuneError> for DomainError {
    fn from(e: RuneError) -> Self {
        DomainError::Other(e.to_string())
    }
}
```

### Step 4 — Implement in an adapter

Adapter implementations live in their own crate (or, for v1 lightweight ones, in `macro-app`):

```rust
pub struct StaticRuneSuggester;

#[async_trait]
impl RuneSuggester for StaticRuneSuggester {
    async fn suggest(&self, champion: ChampId, role: Role)
        -> Result<RuneSuggestion, DomainError>
    {
        // ... read from a table
    }
}
```

### Step 5 — Wire it into the Coach (or expose to UI)

In `crates/app/src/main.rs`, construct the adapter at startup and hand it to whichever consumer needs it. If `Coach` should call it, extend `Coach::new` to take it.

### Step 6 — Docs

Update or add `docs/crates/<adapter-crate>.md` and update `docs/glossary.md` if you introduced a new term.

## Testing conventions

- **Domain tests** use fake adapters defined inline in the test module. Run via `cargo test -p macro-domain`. Should never touch the network or filesystem.
- **Adapter tests** are narrow — parse a fixture file, replay a recorded stream, or call the real upstream gated behind an env var (`RIOT_TESTS=1`, etc.).
- **No mocks of the LCU.** Replay recorded JSON fixtures (committed under `crates/lcu/tests/fixtures/`).
- **Repository contract tests** (if/when `MatchRepository` lands): a single async-test set parameterized over `Box<dyn MatchRepository>`, run against every impl.

## Commit messages

[Conventional Commits](https://www.conventionalcommits.org/) is encouraged but not strictly enforced:

```
feat(lcu): real WebSocket subscription replaces stub
fix(domain): Coach no longer drops events when channel full
docs(crates/llm): document sidecar PID file location
chore(deps): bump tokio to 1.52
```

Subject ≤ 72 chars. Body explains *why*, not *what*. Co-authors get a `Co-Authored-By:` trailer.

## DCO sign-off

We use the Developer Certificate of Origin instead of a CLA. Sign every commit with `git commit -s`. Set it permanently:

```bash
git config --global format.signOff true
```

If you forget: amend with `git commit --amend -s` before pushing. The DCO trailer looks like:

```
Signed-off-by: Your Name <you@example.com>
```

## PR checklist (lifted from the template)

- [ ] `cargo fmt --all` clean
- [ ] `cargo clippy --workspace --all-targets -- -D warnings` clean
- [ ] `cargo test --workspace` passes
- [ ] Hexagonal invariant intact (`cargo tree -p macro-domain` shows no forbidden deps)
- [ ] Touched a crate? Updated its `docs/crates/<name>.md`
- [ ] New term? Added to `docs/glossary.md`
- [ ] `CHANGELOG.md` `[Unreleased]` updated
- [ ] Commits signed-off (DCO)
- [ ] No Riot ToS violations

## What to read before opening a PR

- [`architecture/overview.md`](./architecture/overview.md)
- The `docs/crates/<name>.md` for whichever crate you're touching
- The relevant section of [`IMPLEMENTATION_PLAN.md`](../IMPLEMENTATION_PLAN.md)

## Getting help

- **Architecture questions** → GitHub Discussions.
- **Bug reports** → GitHub Issues (use the template).
- **Security disclosures** → GitHub Security Advisories or `angel@attention.tech` (see [`SECURITY.md`](../SECURITY.md)).
- **CoC concerns** → `angel@attention.tech` with `[macro CoC]` in the subject.

## A note on AI assistance

This project was scaffolded with Claude Code as a collaborator. We're transparent about that. You're welcome to use AI tooling in your contributions — please disclose it in the PR description. AI-generated code still needs to pass review and meet the rules above; we judge the output, not the process.
