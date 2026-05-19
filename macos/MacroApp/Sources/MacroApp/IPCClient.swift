// IPC client: connects to the Rust core's Unix-domain socket at
// ~/Library/Application Support/Macro/ipc.sock and streams AppEvents.
//
// Wire format: newline-delimited JSON (NDJSON), UTF-8.
//
// This is a M0 skeleton. Full impl (NWConnection + line-splitting receive loop
// + reconnect logic) lands in M3 alongside the SwiftUI shell.

import Foundation

#if canImport(Combine)
import Combine
#endif

#if canImport(Network)
import Network
#endif

/// Errors surfaced from the IPC layer.
public enum IPCError: Error, CustomStringConvertible {
    case socketPathUnavailable
    case notConnected
    case decode(String)

    public var description: String {
        switch self {
        case .socketPathUnavailable:
            return "could not resolve socket path under Application Support"
        case .notConnected:
            return "IPC client is not connected to the Rust core"
        case let .decode(msg):
            return "could not decode AppEvent: \(msg)"
        }
    }
}

/// Stand-alone NDJSON decoder for `AppEvent`s — pure, testable, no I/O.
public struct AppEventDecoder {
    private let decoder: JSONDecoder

    public init() {
        self.decoder = JSONDecoder()
    }

    /// Decode one `\n`-terminated frame.
    public func decode(line: String) throws -> AppEvent {
        guard let data = line.data(using: .utf8) else {
            throw IPCError.decode("frame was not valid UTF-8")
        }
        return try decoder.decode(AppEvent.self, from: data)
    }

    /// Decode a buffered chunk that may contain multiple `\n`-delimited frames.
    /// Returns the decoded events plus any trailing partial line caller should
    /// hold onto for the next chunk.
    public func decode(buffered chunk: String) throws -> (events: [AppEvent], remainder: String) {
        var events: [AppEvent] = []
        var rest = chunk[chunk.startIndex...]
        while let newline = rest.firstIndex(of: "\n") {
            let lineSlice = rest[rest.startIndex..<newline]
            let line = String(lineSlice).trimmingCharacters(in: .whitespaces)
            if !line.isEmpty {
                events.append(try decode(line: line))
            }
            rest = rest[rest.index(after: newline)...]
        }
        return (events, String(rest))
    }
}

#if canImport(Network)

/// Live IPC client backed by `NWConnection`. The SwiftUI app instantiates this
/// once on launch.
///
/// API sketch — wire up `@Published` properties + a `MainActor`-bound update
/// loop in M3.
public final class IPCClient {
    private let queue = DispatchQueue(label: "tech.attention.macro.ipc")
    private var connection: NWConnection?
    private let decoder = AppEventDecoder()
    private var receiveBuffer = ""

    public init() {}

    /// Returns the canonical socket path under `~/Library/Application Support/Macro/`.
    public static func socketPath() throws -> URL {
        guard let appSupport = FileManager.default.urls(for: .applicationSupportDirectory, in: .userDomainMask).first else {
            throw IPCError.socketPathUnavailable
        }
        let dir = appSupport.appendingPathComponent("Macro", isDirectory: true)
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        return dir.appendingPathComponent("ipc.sock")
    }

    /// Begin connecting. The receive loop calls `onEvent` once per decoded AppEvent.
    public func start(onEvent: @escaping (AppEvent) -> Void, onError: @escaping (Error) -> Void) {
        do {
            let path = try Self.socketPath()
            let endpoint = NWEndpoint.unix(path: path.path)
            let conn = NWConnection(to: endpoint, using: .tcp)
            self.connection = conn
            conn.stateUpdateHandler = { state in
                // M3 TODO: surface state changes to UI ("connecting", "connected", "lost").
                _ = state
            }
            conn.start(queue: queue)
            scheduleReceive(onEvent: onEvent, onError: onError)
        } catch {
            onError(error)
        }
    }

    /// Send a `UiCommand` to the Rust core.
    public func send(_ command: UiCommand) throws {
        guard let conn = self.connection else { throw IPCError.notConnected }
        let data = try JSONEncoder().encode(command)
        var frame = Data()
        frame.append(data)
        frame.append(0x0A) // '\n'
        conn.send(content: frame, completion: .contentProcessed { _ in })
    }

    /// Stop the connection. SwiftUI calls this on app termination.
    public func stop() {
        connection?.cancel()
        connection = nil
        receiveBuffer = ""
    }

    private func scheduleReceive(onEvent: @escaping (AppEvent) -> Void, onError: @escaping (Error) -> Void) {
        connection?.receive(minimumIncompleteLength: 1, maximumLength: 64 * 1024) { [weak self] data, _, isComplete, error in
            guard let self else { return }
            if let error {
                onError(error)
                return
            }
            if let data, let chunk = String(data: data, encoding: .utf8) {
                self.receiveBuffer += chunk
                do {
                    let (events, remainder) = try self.decoder.decode(buffered: self.receiveBuffer)
                    self.receiveBuffer = remainder
                    for ev in events { onEvent(ev) }
                } catch {
                    onError(error)
                }
            }
            if isComplete {
                self.stop()
            } else {
                self.scheduleReceive(onEvent: onEvent, onError: onError)
            }
        }
    }
}

#endif
