// swift-tools-version:5.9
//
// Lightweight SwiftPM manifest for CLI iteration on the Swift sources.
// The actual SwiftUI app is built via the Xcode project (added in M3) — that
// project owns the @main entry, helper-tool bundling, and code signing.
// This manifest exists so `swift build` and `swift test` work for unit tests
// on Models / IPCClient without opening Xcode.

import PackageDescription

let package = Package(
    name: "MacroApp",
    platforms: [
        .macOS(.v13),
    ],
    products: [
        .library(name: "MacroApp", targets: ["MacroApp"]),
    ],
    targets: [
        .target(
            name: "MacroApp",
            path: "Sources/MacroApp"
        ),
        .testTarget(
            name: "MacroAppTests",
            dependencies: ["MacroApp"],
            path: "Tests/MacroAppTests"
        ),
    ]
)
