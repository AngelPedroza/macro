# Onboarding

First-day setup for a new contributor. Target: clone → tests green → headless run in under 30 minutes on an Apple Silicon Mac.

## Prerequisites

- Apple Silicon Mac (M1+). Intel Macs are unsupported.
- macOS 13 or newer.
- **Xcode 15+** (full Xcode, not just CLT) for the SwiftUI app. Free on the Mac App Store.
- Xcode Command Line Tools (installed automatically with full Xcode).
- Homebrew ([brew.sh](https://brew.sh)).

## 1. Install Rust

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
. "$HOME/.cargo/env"
cargo --version   # should print 1.90.x or later
```

Project pins the toolchain via `rust-toolchain.toml` — rustup auto-installs the right channel on first `cargo` invocation.

## 2. Clone & verify

```bash
git clone https://github.com/AngelPedroza/macro
cd macro
./scripts/fetch-riot-cert.sh
cargo check --workspace
cargo test --workspace
```

Expected: clean build, 5 passing tests in `macro-domain`, zero in the other crates (placeholders for M0).

## 3. Sanity-check the hexagonal invariant

```bash
cargo tree -p macro-domain --edges no-build,no-dev | grep -E "reqwest|^irelia|^riven|^ort|rusqlite|eframe" \
  && echo "BROKEN: domain has adapter deps" \
  || echo "OK: domain is pure"
```

Should print `OK`. CI fails the PR if not.

## 4. Run the Rust core (headless mode)

```bash
cargo run -p macro-app -- --headless
```

In M0 this connects nothing real — the LCU adapter is a stub that emits a single `Disconnected` event and exits. You'll see one JSON `AppEvent::Starting`, one `AppEvent::Connecting`, one `AppEvent::Disconnected` on stdout. Confirms the Rust composition root works.

The real LCU connection lands in M0.2. Once it does, open the League client and queue up — champ-select state will stream as JSON.

## 4b. Open the SwiftUI app (M3+)

```bash
open macos/MacroApp/MacroApp.xcodeproj
```

In Xcode: hit Run (⌘R). The SwiftUI app will spawn the Rust helper tool, connect over the Unix-domain socket, and render whatever `AppEvent`s flow through.

In M0/M1/M2 this directory is a skeleton — full SwiftUI shell lands in M3.

## 5. Get a Riot personal API key (only needed for M1 work)

1. Sign in at <https://developer.riotgames.com>.
2. Generate a personal key. Valid 24h; regenerate as needed.
3. Save it to `pipeline/.env` (gitignored):
   ```
   RIOT_API_KEY=RGAPI-...
   ```

Personal-key limits: 20 req/s, 100 req / 2 min, per region. The `riven` crate handles backoff automatically; the Python crawler uses `tenacity`.

## 6. Python pipeline (only needed for M1)

```bash
brew install python@3.11
cd pipeline
python3.11 -m venv .venv
source .venv/bin/activate
pip install -r requirements.txt   # added in M1
```

## 7. Build llama.cpp (only needed for M2)

```bash
git submodule update --init --recursive
./scripts/build-llama.sh   # added in M2
```

Produces `bin/llama-server`. First-launch UI will download the Qwen 2.5 7B weights.

## Editor setup

### Zed

Rust-analyzer is bundled. Restart Zed after installing the toolchain so it picks up `cargo` on `PATH`. Optional project config at `.zed/settings.json`:

```json
{
  "lsp": {
    "rust-analyzer": {
      "initialization_options": {
        "check": { "command": "clippy" },
        "cargo": { "features": "all" }
      }
    }
  }
}
```

### VS Code

Install the `rust-lang.rust-analyzer` extension. Workspace settings:

```json
{
  "rust-analyzer.check.command": "clippy",
  "rust-analyzer.cargo.allFeatures": true
}
```

### JetBrains RustRover

Open the repo root; RustRover detects the workspace. Enable clippy under `Settings → Rust → External Linters`.

## Common gotchas

- **`Permission denied` on rustup install** — Almost always caused by running `sudo curl … | sh`. Rustup installs to `$HOME`; never `sudo` it.
- **`error: rustc 1.x is not supported by ...` at `cargo check`** — Update the toolchain (`rustup update`) or bump `rust-toolchain.toml` if a new transitive dep raised its MSRV.
- **`Cert verification failed` against `127.0.0.1:port`** — `./scripts/fetch-riot-cert.sh` wasn't run, or LCU rotated the cert. Re-run the script.
- **`Lockfile missing` from `macro-lcu`** — The League client isn't running. Start it first.

## What to read next

- [`architecture/overview.md`](./architecture/overview.md) — understand the hex pattern before touching code.
- [`crates/domain.md`](./crates/domain.md) — start here when modifying the domain crate.
- [`contributing.md`](./contributing.md) — PR conventions, DCO sign-off, commit style.
