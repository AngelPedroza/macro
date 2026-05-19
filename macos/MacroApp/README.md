# MacroApp (SwiftUI)

Native macOS UI for Macro. SwiftUI app that bundles the Rust core (`macro-core`) as a helper tool, spawns it at launch, and connects over a Unix-domain socket to receive `AppEvent`s.

> **Status (M0):** This directory holds Swift sources, a `Package.swift` for command-line iteration, and a README. The full Xcode project (`MacroApp.xcodeproj`) lands in M3 along with the SwiftUI shell, helper-tool bundling, and packaging script.

## Why this exists in a separate directory (not as a Rust crate)

The Macro architecture is hexagonal. The SwiftUI app is "just another adapter" — it consumes the `AppEvent` stream from the Rust core via IPC. It happens to be written in Swift because Rust has no first-class native macOS UI. See [`../../docs/architecture/overview.md`](../../docs/architecture/overview.md) for the full process-split diagram.

## Layout (target by end of M3)

```
macos/MacroApp/
├── README.md
├── Package.swift                          ← lightweight SwiftPM manifest (for CLI builds + tests)
├── MacroApp.xcodeproj/                    ← Xcode project (added in M3)
├── ExportOptions.plist                    ← signing config for xcodebuild -exportArchive
├── Sources/
│   └── MacroApp/
│       ├── MacroApp.swift                 ← @main App entry, helper-tool lifecycle
│       ├── ContentView.swift              ← NavigationSplitView w/ three panels
│       ├── IPCClient.swift                ← NWConnection over Unix socket
│       ├── Models.swift                   ← Codable mirrors of macro-domain AppEvent + types
│       ├── Views/
│       │   ├── SelectionPanel.swift
│       │   ├── RecommendationsPanel.swift
│       │   └── CommentaryPanel.swift
│       └── Settings/
│           └── SettingsView.swift
└── Tests/
    └── MacroAppTests/
        └── IPCClientTests.swift           ← XCTest of NDJSON decoding against fixtures
```

## How the helper tool gets bundled

1. Build the Rust binary:
   ```bash
   ../../scripts/build-rust-helper.sh
   ```
   This runs `cargo build --release -p macro-app --target aarch64-apple-darwin` and copies the binary to `Build/macro-core`.
2. Xcode's "Copy Files (Frameworks)" or a "Run Script" build phase copies `Build/macro-core` into `MacroApp.app/Contents/MacOS/macro-core`.
3. At app launch, `MacroApp.swift` resolves `Bundle.main.bundleURL.appendingPathComponent("Contents/MacOS/macro-core")` and spawns it via `Process()` with `--ipc`.
4. On app termination, send `UiCommand::Shutdown` over the socket, then SIGTERM the child if it lingers.

## IPC contract

- **Socket path**: `~/Library/Application Support/Macro/ipc.sock` (`FileManager.default.urls(for: .applicationSupportDirectory, in: .userDomainMask)` + `Macro/ipc.sock`).
- **Frame format**: newline-delimited JSON (NDJSON), UTF-8.
- **Outbound** (Swift → Rust): one `UiCommand` per line.
- **Inbound** (Rust → Swift): one `AppEvent` per line.
- **Decoder**: `JSONDecoder()` with default settings. `AppEvent` Swift enum uses Swift's automatic tagged-enum encoding strategy matching Rust's `serde_json` default for `#[derive(Serialize)]`-derived enums.

Schema source-of-truth lives in Rust at `crates/domain/src/events.rs` and `crates/domain/src/domain/`. The Swift mirror in `Sources/MacroApp/Models.swift` must be updated in the same PR as any Rust change. CI's `docs-check.yml` will be extended in M3 to enforce this.

## Editor / Toolchain

- **Xcode 15+** (full Xcode, not just Command Line Tools).
- **Swift 5.9+** — required for new macro syntax + `Observable` (we use the older `@StateObject` / `@Published` style for compatibility w/ macOS 13).
- **macOS deployment target**: 13.0 (Ventura).
- **Architecture**: `arm64` only.

## Running from Xcode (M3+)

1. Open `MacroApp.xcodeproj`.
2. Hit ⌘R. Build phase runs `build-rust-helper.sh` first.
3. App launches, spawns helper, connects to socket, renders.

## Running from SwiftPM (any milestone, for CLI iteration on Models/IPCClient)

```bash
swift build
swift test
```

SwiftPM target ships the library + tests but no executable. The actual app entry is the Xcode project (Xcode runs the SwiftUI lifecycle).

## Where to start reading

1. [`Sources/MacroApp/Models.swift`](Sources/MacroApp/Models.swift) — the data contract.
2. [`Sources/MacroApp/IPCClient.swift`](Sources/MacroApp/IPCClient.swift) — how the wire talks.
3. [`Sources/MacroApp/MacroApp.swift`](Sources/MacroApp/MacroApp.swift) — app lifecycle + helper-tool spawn.
4. [`Sources/MacroApp/ContentView.swift`](Sources/MacroApp/ContentView.swift) — the three-panel layout.

## Related docs

- [`../../docs/architecture/overview.md`](../../docs/architecture/overview.md) — process-split hex diagram.
- [`../../docs/crates/app.md`](../../docs/crates/app.md) — Rust side of the IPC.
- [`../../docs/glossary.md`](../../docs/glossary.md) — `IPC`, `NDJSON`, `Helper tool`, `SwiftUI`, `NWConnection`.
