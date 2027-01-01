import XCTest
import Foundation
import Network

final class HostUITests: XCTestCase {
    private var app: XCUIApplication!
    private var requestKey: String?
    private var activePort: String?
    private var networkSession: URLSession!
    private var origin: String { "http://127.0.0.1:" + (activePort ?? testPort) }

    override func setUpWithError() throws {
        continueAfterFailure = false
        requestKey = nil
        activePort = nil
        networkSession = URLSession(configuration: .ephemeral)
        #if os(macOS)
        app = XCUIApplication(url: URL(fileURLWithPath: applicationPath))
        #else
        app = XCUIApplication(bundleIdentifier: applicationIdentifier)
        #endif
        app.launchArguments = ["-AppleLanguages", "(en)", "-AppleLocale", "en_US"]
        app.launch()
    }

    override func tearDownWithError() throws {
        networkSession?.invalidateAndCancel()
        app?.terminate()
    }

    private func control(_ label: String) -> XCUIElement {
        app.descendants(matching: .any).matching(NSPredicate(format: "label == %@", label)).firstMatch
    }

    private func activate(_ label: String) {
        let types = [XCUIElement.ElementType.button.rawValue, XCUIElement.ElementType.switch.rawValue,
                     XCUIElement.ElementType.checkBox.rawValue]
        let element = app.descendants(matching: .any)
            .matching(NSPredicate(format: "label == %@ AND elementType IN %@", label, types)).firstMatch
        XCTAssertTrue(element.waitForExistence(timeout: 20), "Missing control: " + label)
        #if os(macOS)
        element.click()
        #else
        let viewport = app.webViews.firstMatch
        for _ in 0..<8 {
            let frame = element.frame
            let visible = viewport.frame
            if frame.minY >= visible.minY + 24 && frame.maxY <= visible.maxY - 80 { break }
            if frame.maxY > visible.maxY - 80 { viewport.swipeUp() }
            else { viewport.swipeDown() }
        }
        let isPermission = element.elementType == .switch || element.elementType == .checkBox
        element.tap()
        if isPermission {
            let enabled = XCTNSPredicateExpectation(predicate: NSPredicate(format: "value == '1'"), object: element)
            XCTAssertEqual(XCTWaiter.wait(for: [enabled], timeout: 5), .completed,
                           "Permission control must be enabled: " + label)
        }
        #endif
    }

    private func startSharing() {
        networkSession.invalidateAndCancel()
        networkSession = URLSession(configuration: .ephemeral)
        activate("Start sharing")
        XCTAssertTrue(control("Stop sharing").waitForExistence(timeout: 20))
        let qr = app.images.matching(NSPredicate(format: "label BEGINSWITH %@", "QR code for http://")).firstMatch
        XCTAssertTrue(qr.waitForExistence(timeout: 10))
        let address = String(qr.label.dropFirst("QR code for ".count))
        let port = URLComponents(string: address)?.port
        XCTAssertNotNil(port, "The running host must display its actual bound port")
        activePort = port.map(String.init)
    }

    private func request(_ method: String, _ path: String, body: Data? = nil,
                         headers: [String: String] = [:], authenticated: Bool = true) -> (Int, Data) {
        let completed = expectation(description: method + " " + path)
        var status = 0
        var bytes = Data()
        var request = URLRequest(url: URL(string: origin + path)!)
        request.httpMethod = method
        request.httpBody = body
        request.timeoutInterval = 5
        if authenticated, let requestKey { request.setValue("Bearer " + requestKey, forHTTPHeaderField: "Authorization") }
        for (key, value) in headers { request.setValue(value, forHTTPHeaderField: key) }
        networkSession.dataTask(with: request) { data, response, _ in
            status = (response as? HTTPURLResponse)?.statusCode ?? 0
            bytes = data ?? Data()
            completed.fulfill()
        }.resume()
        wait(for: [completed], timeout: 8)
        return (status, bytes)
    }

    private func configureRootAndPort() throws {
        #if os(macOS)
        let root = URL(fileURLWithPath: sharedFixturePath)
        try FileManager.default.createDirectory(at: root, withIntermediateDirectories: true)
        activate("Choose folder")
        let dialog = app.dialogs.firstMatch
        XCTAssertTrue(dialog.waitForExistence(timeout: 10))
        app.typeKey("g", modifierFlags: [.command, .shift])
        let pathField = app.textFields.firstMatch
        XCTAssertTrue(pathField.waitForExistence(timeout: 10))
        pathField.typeText(root.path)
        app.typeKey(.return, modifierFlags: [])
        activate("Open")
        #else
        XCTAssertTrue(control("Share files").waitForExistence(timeout: 20))
        XCTAssertFalse(control("Choose folder").exists)
        XCTAssertFalse(control("Open file manager").exists)
        #endif

        let port = app.textFields.matching(NSPredicate(format: "label == %@", "Port")).firstMatch
        XCTAssertTrue(port.waitForExistence(timeout: 10))
        #if os(macOS)
        port.click()
        port.typeKey("a", modifierFlags: .command)
        port.typeText(testPort)
        XCTAssertEqual(port.value as? String, testPort, app.debugDescription)
        #else
        // Exercise the product default. The running address is discovered after
        // Start, so an occupied port can advance without keyboard configuration.
        XCTAssertEqual(port.value as? String, "7100")
        #endif
    }

    func testNativeSharingAndLifecycle() throws {
        try configureRootAndPort()
        activate("Allow uploads")
        activate("Allow file management")
        startSharing()
        XCTAssertEqual(request("GET", "/api/v1/status").0, 200)
        XCTAssertEqual(request("GET", "/").0, 200)

        let payload = Data((0..<(2 * 1024 * 1024)).map { UInt8($0 % 251) })
        let filename = "apple-" + UUID().uuidString + ".bin"
        let path = "/api/v1/content?path=" + filename
        XCTAssertEqual(request("PUT", path, body: payload).0, 201)
        let download = request("GET", path)
        XCTAssertEqual(download.0, 200)
        XCTAssertEqual(download.1, payload)
        let range = request("GET", path, headers: ["Range": "bytes=-64"])
        XCTAssertEqual(range.0, 206)
        XCTAssertEqual(range.1, Data(payload.suffix(64)))
        XCTAssertEqual(request("PUT", path, body: Data("collision".utf8)).0, 409)
        XCTAssertEqual(request("DELETE", "/api/v1/entries?path=" + filename).0, 403)
        XCTAssertNotEqual(request("GET", "/api/v1/content?path=..%2Foutside").0, 200)

        #if os(macOS)
        activate("Open file manager")
        XCTAssertTrue(app.webViews.count >= 2)
        // Explicit Stop closes the manager and owned listener.
        #endif
        activate("Stop sharing")
        XCTAssertTrue(control("Start sharing").waitForExistence(timeout: 20))
        XCTAssertEqual(request("GET", "/api/v1/status").0, 0)
        startSharing()
        XCTAssertEqual(request("GET", path).1, payload)

        #if os(iOS)
        XCUIDevice.shared.press(.home)
        XCTAssertEqual(request("GET", "/api/v1/status").0, 0)
        app.activate()
        XCTAssertTrue(control("Start sharing").waitForExistence(timeout: 20))
        XCTAssertEqual(request("GET", "/api/v1/status").0, 0)
        startSharing()
        XCTAssertEqual(request("GET", path).1, payload)
        #endif
        activate("Stop sharing")
        XCTAssertTrue(control("Start sharing").waitForExistence(timeout: 20))
    }

    func testKeyedNativeFileManagement() throws {
        try configureRootAndPort()
        activate("Allow uploads")
        activate("Allow file management")
        let key = "apple-ui-test-only-key"
        let field = app.secureTextFields.matching(NSPredicate(format: "label == %@", "Access key")).firstMatch
        XCTAssertTrue(field.waitForExistence(timeout: 10))
        #if os(macOS)
        field.click()
        #else
        field.tap()
        #endif
        field.typeText(key)
        startSharing()
        requestKey = key
        XCTAssertEqual(request("GET", "/api/v1/context", authenticated: false).0, 401)
        let context = request("GET", "/api/v1/context")
        XCTAssertEqual(context.0, 200)
        XCTAssertFalse(String(decoding: context.1, as: UTF8.self).contains(key))
        let folder = "apple-" + UUID().uuidString
        let json = ["Content-Type": "application/json"]
        XCTAssertEqual(request("POST", "/api/v1/directories",
            body: try JSONSerialization.data(withJSONObject: ["path": folder]), headers: json).0, 201)
        let source = folder + "/notes.txt"
        let copied = folder + "/copy.txt"
        let renamed = folder + "/renamed.txt"
        let payload = Data("简体与繁體檔案 — Apple native test".utf8)
        XCTAssertEqual(request("PUT", "/api/v1/content?path=" + source, body: payload).0, 201)
        for (action, from, to) in [("copy", source, copied), ("rename", copied, renamed)] {
            XCTAssertEqual(request("POST", "/api/v1/operations",
                body: try JSONSerialization.data(withJSONObject: ["action": action, "source": from, "destination": to]),
                headers: json).0, 200)
        }
        XCTAssertEqual(request("GET", "/api/v1/content?path=" + renamed).1, payload)
        XCTAssertEqual(request("DELETE", "/api/v1/entries?path=" + source).0, 204)
        XCTAssertEqual(request("DELETE", "/api/v1/entries?path=" + folder + "&recursive=true").0, 204)
        XCTAssertEqual(request("GET", "/api/v1/content?path=" + renamed).0, 404)
        activate("Stop sharing")
        XCTAssertTrue(control("Start sharing").waitForExistence(timeout: 20))
        XCTAssertEqual(request("GET", "/api/v1/status").0, 0)
    }

    func testStopCancelsIncompleteUpload() throws {
        try configureRootAndPort()
        activate("Allow uploads")
        startSharing()
        let filename = "interrupted-" + UUID().uuidString + ".bin"
        let port = activePort!
        let connection = NWConnection(host: "127.0.0.1", port: NWEndpoint.Port(port)!, using: .tcp)
        defer { connection.cancel() }
        let ready = expectation(description: "Partial upload connection")
        connection.stateUpdateHandler = { state in if case .ready = state { ready.fulfill() } }
        connection.start(queue: DispatchQueue(label: "apple.partial-upload"))
        wait(for: [ready], timeout: 8)
        var partial = Data(("PUT /api/v1/content?path=" + filename + " HTTP/1.1\r\nHost: 127.0.0.1:"
            + port + "\r\nContent-Length: 16777216\r\nContent-Type: application/octet-stream\r\n\r\n").utf8)
        partial.append(Data(repeating: 97, count: 65536))
        let sent = expectation(description: "Partial upload sent without finishing its declared body")
        connection.send(content: partial, completion: .contentProcessed { error in
            XCTAssertNil(error)
            sent.fulfill()
        })
        wait(for: [sent], timeout: 8)
        activate("Stop sharing")
        XCTAssertTrue(control("Start sharing").waitForExistence(timeout: 20))
        XCTAssertEqual(request("GET", "/api/v1/status").0, 0)
        connection.cancel()
        startSharing()
        XCTAssertEqual(request("GET", "/api/v1/content?path=" + filename).0, 404)
        activate("Stop sharing")
        XCTAssertTrue(control("Start sharing").waitForExistence(timeout: 20))
    }
}
