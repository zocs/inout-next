import AppKit
import CoreGraphics
import Foundation

guard CommandLine.arguments.count == 3, let pid = Int32(CommandLine.arguments[1]) else {
    exit(2)
}
let deadline = Date().addingTimeInterval(15)
var visible: [[String: Any]] = []
repeat {
    let windows = CGWindowListCopyWindowInfo([.optionOnScreenOnly, .excludeDesktopElements], kCGNullWindowID)
        as? [[String: Any]] ?? []
    visible = windows.filter { ($0[kCGWindowOwnerPID as String] as? Int32) == pid }
    if !visible.isEmpty { break }
    RunLoop.current.run(until: Date().addingTimeInterval(0.1))
} while Date() < deadline

let running = NSRunningApplication(processIdentifier: pid)
let accepted = running?.bundleIdentifier == CommandLine.arguments[2] && (running?.terminate() ?? false)
let result: [String: Any] = ["visibleWindows": visible.map { window in
    ["bounds": window[kCGWindowBounds as String] ?? [:], "layer": window[kCGWindowLayer as String] ?? -1]
}, "terminationRequested": accepted]
let data = try JSONSerialization.data(withJSONObject: result, options: [.prettyPrinted, .sortedKeys])
print(String(decoding: data, as: UTF8.self))
exit(visible.isEmpty || !accepted ? 1 : 0)
