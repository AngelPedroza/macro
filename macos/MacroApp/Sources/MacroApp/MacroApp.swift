// SwiftUI @main entry. M0 stub — the @main App + helper-tool spawn lifecycle
// land alongside the Xcode project in M3. SwiftPM cannot run a SwiftUI app
// directly, so this file is only a library-level placeholder for now.
//
// When you open this in Xcode (M3+), uncomment the @main attribute below and
// add it to the macOS app target.

import Foundation

#if canImport(SwiftUI)
import SwiftUI

// @main
public struct MacroApp: App {
    @StateObject private var coreSupervisor = CoreSupervisor()

    public init() {}

    public var body: some Scene {
        WindowGroup {
            ContentView()
                .environmentObject(coreSupervisor)
                .onAppear {
                    coreSupervisor.start()
                }
                .onDisappear {
                    coreSupervisor.stop()
                }
        }
        .windowStyle(.titleBar)
        .windowToolbarStyle(.unified)

        Settings {
            SettingsView()
                .environmentObject(coreSupervisor)
        }
    }
}

/// Owns the Rust helper-tool process + the IPC client.
public final class CoreSupervisor: ObservableObject {
    @Published public private(set) var lastEvent: AppEvent?
    @Published public private(set) var statusMessage: String = "Idle"

    private var helperProcess: Process?
    private var ipc: IPCClient?

    public init() {}

    public func start() {
        // Spawn the bundled helper tool. M3 fills in the real path resolution
        // via Bundle.main.bundleURL.appendingPathComponent("Contents/MacOS/macro-core").
        // For now, this is a stub.
        statusMessage = "Helper-tool spawn not implemented yet (M3)"
        let client = IPCClient()
        ipc = client
        client.start(
            onEvent: { [weak self] event in
                DispatchQueue.main.async {
                    self?.lastEvent = event
                }
            },
            onError: { [weak self] error in
                DispatchQueue.main.async {
                    self?.statusMessage = "IPC error: \(error)"
                }
            }
        )
    }

    public func stop() {
        try? ipc?.send(.shutdown)
        ipc?.stop()
        helperProcess?.terminate()
        helperProcess = nil
    }
}
#endif
