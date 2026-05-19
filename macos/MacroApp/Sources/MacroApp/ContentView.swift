// Root view. M0 stub — full three-panel NavigationSplitView lands in M3.

import Foundation

#if canImport(SwiftUI)
import SwiftUI

public struct ContentView: View {
    @EnvironmentObject var coreSupervisor: CoreSupervisor

    public init() {}

    public var body: some View {
        NavigationSplitView {
            // Sidebar: champ-select state (M3 fills in)
            VStack(alignment: .leading) {
                Text("Champ Select").font(.headline)
                Text(coreSupervisor.statusMessage)
                    .foregroundStyle(.secondary)
                Spacer()
            }
            .padding()
            .frame(minWidth: 240)
        } content: {
            // Center: recommendations panel (M3 fills in)
            VStack {
                Text("Recommendations").font(.headline)
                Spacer()
                Text("Waiting for champ-select events...")
                    .foregroundStyle(.secondary)
                Spacer()
            }
            .frame(minWidth: 360)
        } detail: {
            // Detail: LLM commentary (M3 fills in)
            VStack {
                Text("Coaching").font(.headline)
                Spacer()
                if let event = coreSupervisor.lastEvent {
                    Text(String(describing: event))
                        .font(.system(.body, design: .monospaced))
                        .textSelection(.enabled)
                } else {
                    Text("No events yet.")
                        .foregroundStyle(.secondary)
                }
                Spacer()
            }
            .frame(minWidth: 280)
            .padding()
        }
        .navigationTitle("Macro")
        .toolbar {
            ToolbarItem(placement: .status) {
                Text("isn't endorsed by Riot Games")
                    .font(.caption)
                    .foregroundStyle(.tertiary)
            }
        }
    }
}

public struct SettingsView: View {
    @EnvironmentObject var coreSupervisor: CoreSupervisor

    public init() {}

    public var body: some View {
        Form {
            Section("Status") {
                Text(coreSupervisor.statusMessage)
            }
            // M3 fills in: LLM toggle, region selector, log-level dropdown, ...
        }
        .padding()
        .frame(width: 420, height: 240)
    }
}
#endif
