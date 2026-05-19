# Security Policy

## Supported Versions

| Version | Status |
|---|---|
| Pre-`v0.1.0` | Active development. Security fixes land on `main`; no backports. |
| `v0.1.x` (once released) | Security fixes only. |

## Reporting a Vulnerability

**Do not open a public issue.** Public disclosure before a fix is shipped puts users at risk.

Two private channels:

1. **GitHub private advisory** (preferred) — open one at:
   <https://github.com/AngelPedroza/macro/security/advisories/new>
2. **Email** — `angel@attention.tech` with subject `[macro security]`.

Include:

- Affected version (`git rev-parse HEAD` if you built from source).
- macOS version + chip (`uname -mrs`, `sysctl -n machdep.cpu.brand_string`).
- Minimal reproduction steps.
- Impact assessment (what an attacker can achieve).
- Any suggested fix, if you have one.

## Response SLA

- **Acknowledge**: within 72 hours.
- **Triage decision**: within 7 days.
- **Fix or coordinated disclosure plan**: within 30 days for confirmed high-severity issues.

If the issue is in an upstream dependency (`irelia`, `riven`, `tokio`, `llama.cpp`, etc.) we will coordinate disclosure with that project.

## Scope

In scope:

- The `macro-app` binary and all crates in this workspace.
- The Python pipeline in `pipeline/`.
- Build, packaging, and release tooling in `scripts/` and `.github/workflows/`.

Out of scope:

- Issues in the Riot client itself — report to Riot Games directly.
- Issues in unmodified upstream dependencies — report to that project.
- Theoretical issues without a working exploit on macOS Apple Silicon.

## Hall of Fame

Reporters who follow this policy and want public credit will be listed in release notes once the fix ships.
