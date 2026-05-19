<!-- Thanks for the contribution! Please skim this checklist before requesting review. -->

## Summary

<!-- 1–3 sentences. What does this PR do and why? -->

## Linked issue(s)

<!-- e.g. Closes #123, Refs #456 -->

## Type

<!-- Tick the one(s) that apply -->

- [ ] `feat` — new feature
- [ ] `fix` — bug fix
- [ ] `docs` — docs only
- [ ] `refactor` — no behavior change
- [ ] `perf` — performance
- [ ] `test` — tests only
- [ ] `chore` — tooling / deps
- [ ] `breaking` — backwards-incompatible (will bump `0.y` or block 1.0 cleanup)

## Test plan

<!-- Concrete steps the reviewer can run. Example:
- `cargo test -p macro-domain`
- `cargo run -p macro-app -- --headless` with LoL open in champ select
-->

## Checklist

- [ ] `cargo fmt --all` clean
- [ ] `cargo clippy --workspace --all-targets -- -D warnings` clean
- [ ] `cargo test --workspace` passes locally
- [ ] Hexagonal invariant intact (`cargo tree -p macro-domain` shows no `reqwest`/`irelia`/`riven`/`ort`/`rusqlite`/`eframe`)
- [ ] Touched crate? Updated its `docs/crates/<name>.md`.
- [ ] New term? Added to `docs/glossary.md`.
- [ ] `CHANGELOG.md` `[Unreleased]` section updated.
- [ ] Commits signed-off (`git commit -s`) per DCO.
- [ ] No Riot ToS violations (no memory reads, no input automation, no fog-of-war bypass).
- [ ] AI assistance disclosed (if any).
