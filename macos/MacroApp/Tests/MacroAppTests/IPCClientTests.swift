import XCTest
@testable import MacroApp

final class AppEventDecoderTests: XCTestCase {
    let decoder = AppEventDecoder()

    func testDecodesBareStartingVariant() throws {
        let event = try decoder.decode(line: "\"Starting\"")
        XCTAssertEqual(event, AppEvent.starting)
    }

    func testDecodesBareDisconnectedVariant() throws {
        let event = try decoder.decode(line: "\"Disconnected\"")
        XCTAssertEqual(event, AppEvent.disconnected)
    }

    func testDecodesIdentifiedPayload() throws {
        let event = try decoder.decode(line: "{\"Identified\":{\"riot_id\":\"Faker#KR1\"}}")
        XCTAssertEqual(event, AppEvent.identified(riotId: "Faker#KR1"))
    }

    func testSplitsMultipleNdjsonFrames() throws {
        let chunk =
            "\"Starting\"\n" +
            "\"Connecting\"\n" +
            "{\"Identified\":{\"riot_id\":\"a#b\"}}\n" +
            "\"Disconnected\"\n"
        let (events, rest) = try decoder.decode(buffered: chunk)
        XCTAssertEqual(events.count, 4)
        XCTAssertEqual(events[0], .starting)
        XCTAssertEqual(events[1], .connecting)
        XCTAssertEqual(events[2], .identified(riotId: "a#b"))
        XCTAssertEqual(events[3], .disconnected)
        XCTAssertTrue(rest.isEmpty)
    }

    func testRetainsPartialTrailingLine() throws {
        let chunk =
            "\"Starting\"\n" +
            "{\"Identified\":{\"riot"
        let (events, rest) = try decoder.decode(buffered: chunk)
        XCTAssertEqual(events.count, 1)
        XCTAssertEqual(events[0], .starting)
        XCTAssertEqual(rest, "{\"Identified\":{\"riot")
    }
}

final class UiCommandTests: XCTestCase {
    func testEncodesShutdownAsBareString() throws {
        let data = try JSONEncoder().encode(UiCommand.shutdown)
        let s = String(data: data, encoding: .utf8)
        XCTAssertEqual(s, "\"Shutdown\"")
    }

    func testEncodesSetLlmEnabled() throws {
        let data = try JSONEncoder().encode(UiCommand.setLlmEnabled(false))
        let s = String(data: data, encoding: .utf8)
        XCTAssertEqual(s, "{\"SetLlmEnabled\":false}")
    }
}
