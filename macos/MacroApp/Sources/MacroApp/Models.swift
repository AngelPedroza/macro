// Swift mirror of the Rust types in `crates/domain/src/events.rs` and
// `crates/domain/src/domain/`.
//
// IMPORTANT: This file is a hand-maintained mirror. When you change a Rust
// type in `macro-domain`, update this file in the same PR. CI will enforce
// this in M3 via `.github/workflows/docs-check.yml`.

import Foundation

// MARK: - IDs

public struct Puuid: Codable, Equatable, Hashable {
    public let value: String

    public init(from decoder: Decoder) throws {
        self.value = try decoder.singleValueContainer().decode(String.self)
    }

    public func encode(to encoder: Encoder) throws {
        var c = encoder.singleValueContainer()
        try c.encode(self.value)
    }
}

public struct ChampId: Codable, Equatable, Hashable {
    public let value: UInt32

    public init(from decoder: Decoder) throws {
        self.value = try decoder.singleValueContainer().decode(UInt32.self)
    }

    public func encode(to encoder: Encoder) throws {
        var c = encoder.singleValueContainer()
        try c.encode(self.value)
    }
}

public struct Patch: Codable, Equatable, Hashable {
    public let value: String

    public init(from decoder: Decoder) throws {
        self.value = try decoder.singleValueContainer().decode(String.self)
    }

    public func encode(to encoder: Encoder) throws {
        var c = encoder.singleValueContainer()
        try c.encode(self.value)
    }
}

// MARK: - Domain enums

public enum Side: String, Codable, Equatable {
    case blue = "Blue"
    case red = "Red"
}

public enum Role: String, Codable, Equatable {
    case top = "Top"
    case jungle = "Jungle"
    case mid = "Mid"
    case adc = "Adc"
    case support = "Support"
}

public enum ChampSelectActionKind: String, Codable, Equatable {
    case pick = "Pick"
    case ban = "Ban"
}

// MARK: - Champ select

public struct ChampSelectPlayer: Codable, Equatable {
    public let cellId: UInt8
    public let champion: ChampId?
    public let assignedRole: Role?

    enum CodingKeys: String, CodingKey {
        case cellId = "cell_id"
        case champion
        case assignedRole = "assigned_role"
    }
}

public struct ChampSelectAction: Codable, Equatable {
    public let actorCellId: UInt8
    public let kind: ChampSelectActionKind
    public let champion: ChampId?
    public let completed: Bool

    enum CodingKeys: String, CodingKey {
        case actorCellId = "actor_cell_id"
        case kind
        case champion
        case completed
    }
}

public struct ChampSelectState: Codable, Equatable {
    public let localCell: UInt8
    public let localRole: Role?
    public let side: Side
    public let myTeam: [ChampSelectPlayer]
    public let theirTeam: [ChampSelectPlayer]
    public let actions: [ChampSelectAction]
    public let patch: Patch

    enum CodingKeys: String, CodingKey {
        case localCell = "local_cell"
        case localRole = "local_role"
        case side
        case myTeam = "my_team"
        case theirTeam = "their_team"
        case actions
        case patch
    }
}

// MARK: - Recommendations + commentary

public struct DraftScores: Codable, Equatable {
    public let scores: [String: Float]
}

public struct Commentary: Codable, Equatable {
    public let text: String
    public let elapsedMs: UInt64

    enum CodingKeys: String, CodingKey {
        case text
        case elapsedMs = "elapsed_ms"
    }
}

// MARK: - AppEvent (Rust → Swift)
//
// Rust's `serde_json` default for `#[derive(Serialize)] enum` produces:
//   "Starting"                    for unit variants
//   { "SelectionChanged": {...} } for variants with a single payload
//   { "Identified": { "riot_id": "..." } } for variants with named fields
//
// We model that using a custom Codable impl that handles both shapes.

public enum AppEvent: Codable, Equatable {
    case starting
    case connecting
    case identified(riotId: String)
    case disconnected
    case selectionChanged(ChampSelectState)
    case recommendationReady(top: [(ChampId, Float)], scores: DraftScores)
    case commentaryReady(Commentary)
    case error(userMessage: String, debugDetail: String)

    enum BareString: String {
        case starting = "Starting"
        case connecting = "Connecting"
        case disconnected = "Disconnected"
    }

    enum PayloadKey: String, CodingKey {
        case identified = "Identified"
        case selectionChanged = "SelectionChanged"
        case recommendationReady = "RecommendationReady"
        case commentaryReady = "CommentaryReady"
        case error = "Error"
    }

    public init(from decoder: Decoder) throws {
        // Try the bare-string form first ("Starting", "Connecting", ...).
        if let single = try? decoder.singleValueContainer(),
           let raw = try? single.decode(String.self),
           let bare = BareString(rawValue: raw)
        {
            switch bare {
            case .starting: self = .starting
            case .connecting: self = .connecting
            case .disconnected: self = .disconnected
            }
            return
        }

        // Otherwise it's a tagged object form: { "VariantName": <payload> }.
        let container = try decoder.container(keyedBy: PayloadKey.self)
        if let key = container.allKeys.first {
            switch key {
            case .identified:
                let payload = try container.decode(IdentifiedPayload.self, forKey: .identified)
                self = .identified(riotId: payload.riotId)
            case .selectionChanged:
                let state = try container.decode(ChampSelectState.self, forKey: .selectionChanged)
                self = .selectionChanged(state)
            case .recommendationReady:
                let payload = try container.decode(RecommendationPayload.self, forKey: .recommendationReady)
                self = .recommendationReady(top: payload.top.map { ($0._0, $0._1) }, scores: payload.scores)
            case .commentaryReady:
                let commentary = try container.decode(Commentary.self, forKey: .commentaryReady)
                self = .commentaryReady(commentary)
            case .error:
                let payload = try container.decode(ErrorPayload.self, forKey: .error)
                self = .error(userMessage: payload.userMessage, debugDetail: payload.debugDetail)
            }
        } else {
            throw DecodingError.dataCorrupted(
                .init(codingPath: decoder.codingPath, debugDescription: "no recognized AppEvent variant")
            )
        }
    }

    public func encode(to encoder: Encoder) throws {
        switch self {
        case .starting:
            var c = encoder.singleValueContainer()
            try c.encode("Starting")
        case .connecting:
            var c = encoder.singleValueContainer()
            try c.encode("Connecting")
        case .disconnected:
            var c = encoder.singleValueContainer()
            try c.encode("Disconnected")
        case let .identified(riotId):
            var c = encoder.container(keyedBy: PayloadKey.self)
            try c.encode(IdentifiedPayload(riotId: riotId), forKey: .identified)
        case let .selectionChanged(state):
            var c = encoder.container(keyedBy: PayloadKey.self)
            try c.encode(state, forKey: .selectionChanged)
        case let .recommendationReady(top, scores):
            var c = encoder.container(keyedBy: PayloadKey.self)
            try c.encode(RecommendationPayload(top: top.map { TopPair($0.0, $0.1) }, scores: scores), forKey: .recommendationReady)
        case let .commentaryReady(commentary):
            var c = encoder.container(keyedBy: PayloadKey.self)
            try c.encode(commentary, forKey: .commentaryReady)
        case let .error(userMessage, debugDetail):
            var c = encoder.container(keyedBy: PayloadKey.self)
            try c.encode(ErrorPayload(userMessage: userMessage, debugDetail: debugDetail), forKey: .error)
        }
    }

    public static func == (lhs: AppEvent, rhs: AppEvent) -> Bool {
        switch (lhs, rhs) {
        case (.starting, .starting),
             (.connecting, .connecting),
             (.disconnected, .disconnected):
            return true
        case let (.identified(a), .identified(b)):
            return a == b
        case let (.selectionChanged(a), .selectionChanged(b)):
            return a == b
        case let (.recommendationReady(at, asc), .recommendationReady(bt, bsc)):
            guard at.count == bt.count, asc == bsc else { return false }
            for (x, y) in zip(at, bt) where x.0 != y.0 || x.1 != y.1 { return false }
            return true
        case let (.commentaryReady(a), .commentaryReady(b)):
            return a == b
        case let (.error(au, ad), .error(bu, bd)):
            return au == bu && ad == bd
        default:
            return false
        }
    }
}

private struct IdentifiedPayload: Codable, Equatable {
    let riotId: String

    enum CodingKeys: String, CodingKey {
        case riotId = "riot_id"
    }
}

private struct ErrorPayload: Codable, Equatable {
    let userMessage: String
    let debugDetail: String

    enum CodingKeys: String, CodingKey {
        case userMessage = "user_message"
        case debugDetail = "debug_detail"
    }
}

// Rust serializes Vec<(ChampId, f32)> as a JSON array of two-element arrays.
// We round-trip through a typed helper.
public struct TopPair: Codable, Equatable {
    public let _0: ChampId
    public let _1: Float

    public init(_ c: ChampId, _ s: Float) {
        self._0 = c
        self._1 = s
    }

    public init(from decoder: Decoder) throws {
        var container = try decoder.unkeyedContainer()
        let c = try container.decode(ChampId.self)
        let s = try container.decode(Float.self)
        self._0 = c
        self._1 = s
    }

    public func encode(to encoder: Encoder) throws {
        var container = encoder.unkeyedContainer()
        try container.encode(_0)
        try container.encode(_1)
    }
}

private struct RecommendationPayload: Codable, Equatable {
    let top: [TopPair]
    let scores: DraftScores
}

// MARK: - UiCommand (Swift → Rust)

public enum UiCommand: Codable, Equatable {
    case setLlmEnabled(Bool)
    case reconnectLcu
    case shutdown

    enum PayloadKey: String, CodingKey {
        case setLlmEnabled = "SetLlmEnabled"
        case reconnectLcu = "ReconnectLcu"
        case shutdown = "Shutdown"
    }

    public init(from decoder: Decoder) throws {
        if let single = try? decoder.singleValueContainer(),
           let raw = try? single.decode(String.self)
        {
            switch raw {
            case "ReconnectLcu": self = .reconnectLcu; return
            case "Shutdown": self = .shutdown; return
            default: break
            }
        }
        let container = try decoder.container(keyedBy: PayloadKey.self)
        if container.contains(.setLlmEnabled) {
            let on = try container.decode(Bool.self, forKey: .setLlmEnabled)
            self = .setLlmEnabled(on)
            return
        }
        throw DecodingError.dataCorrupted(
            .init(codingPath: decoder.codingPath, debugDescription: "no recognized UiCommand variant")
        )
    }

    public func encode(to encoder: Encoder) throws {
        switch self {
        case let .setLlmEnabled(on):
            var c = encoder.container(keyedBy: PayloadKey.self)
            try c.encode(on, forKey: .setLlmEnabled)
        case .reconnectLcu:
            var c = encoder.singleValueContainer()
            try c.encode("ReconnectLcu")
        case .shutdown:
            var c = encoder.singleValueContainer()
            try c.encode("Shutdown")
        }
    }
}
