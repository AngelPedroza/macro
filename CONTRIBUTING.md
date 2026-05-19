# Contributing to Macro

Thanks for considering a contribution! This file is the top-level pointer. The full guide — including the hexagonal architecture explanation, how to add a new port, and our testing conventions — lives at [docs/contributing.md](./docs/contributing.md). Read that first.

## Quick links

- Architecture overview: [docs/architecture/overview.md](./docs/architecture/overview.md)
- Onboarding (first-day setup): [docs/onboarding.md](./docs/onboarding.md)
- Glossary (LoL + architecture terms): [docs/glossary.md](./docs/glossary.md)
- Per-crate docs: [docs/crates/](./docs/crates/)

## Ground rules in one screen

1. **Open an issue first** for non-trivial changes. Discuss the approach before you write code; saves both of us time.
2. **Sign your commits.** We use the [Developer Certificate of Origin](https://developercertificate.org/) instead of a CLA. Add `-s` to every `git commit` (or set `commit.gpgsign` / a one-line `git config` shortcut).
3. **Tests for changed behavior.** New port → contract test. New adapter → at least one integration or fixture-replay test.
4. **Docs alongside code.** If you change a crate, update its `docs/crates/<name>.md` in the same PR. CI enforces this via `.github/workflows/docs-check.yml`.
5. **Don't break the hexagonal invariant.** The `domain` crate has zero adapter dependencies. CI checks `cargo tree -p macro-domain` for forbidden deps.
6. **No Riot ToS violations.** No memory reads, no input automation, no fog-of-war bypass. Stick to the LCU + Live Client Data + public REST APIs.

## Reporting bugs

Use the bug-report issue template. Include macOS version, LoL region, repro steps, and relevant logs from `~/Library/Logs/Macro/`.

## Reporting security issues

Don't open a public issue. See [SECURITY.md](./SECURITY.md).
