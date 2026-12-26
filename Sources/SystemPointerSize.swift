import AppKit

/// Reads and writes the size of the real system pointer.
///
/// macOS keeps the pointer size in the accessibility display preferences, under
/// the key `mouseDriverCursorSize` in `com.apple.universalaccess`. The value is
/// a multiplier: 1.0 is the standard arrow, and the system remembers the
/// last choice, so this module reads it back rather than assuming a default.
///
/// Writing the value does not take effect until the preferences are flushed and
/// the window server is told to reload, so both are done here.
enum SystemPointerSize {
    /// The domain and key macOS uses for the pointer size.
    private static let domain = "com.apple.universalaccess"
    private static let key = "mouseDriverCursorSize"

    /// The sizes macOS offers in the display settings, as multipliers.
    static let steps: [(label: String, value: Float)] = [
        ("标准 · Standard", 1.0),
        ("大 · Large", 1.35),
        ("特大 · Extra Large", 2.0),
        ("超大 · Huge", 2.65)
    ]

    /// The current pointer size, or 1.0 when the system has no preference.
    static var current: Float {
        guard let v = UserDefaults(suiteName: domain)?.object(forKey: key) as? NSNumber else { return 1.0 }
        let f = v.floatValue
        return f > 0 ? f : 1.0
    }

    /// The pointer size the user last chose, which is what the slider shows.
    /// The system value is the one that matters, so it is read live.
    static var size: Float { current }

    /// Applies a new pointer size.
    ///
    /// The write is followed by a synchronise and a notification, because the
    /// window server caches the pointer and would otherwise keep drawing the
    /// old one until the next login.
    static func apply(_ value: Float) {
        let v = max(0.5, min(4.0, value))
        guard let d = UserDefaults(suiteName: domain) else { return }
        d.set(NSNumber(value: Double(v)), forKey: key)
        d.synchronize()
        reload()
    }

    /// Asks the window server to redraw the pointer at its new size.
    static func reload() {
        // The distributed notification is what the system's own settings pane
        // posts after a change, so the pointer picks the new size up at once.
        DistributedNotificationCenter.default().post(name: .init("com.apple.universalaccess.mouseDriverCursorSizeDidChange"), object: nil)
        NotificationCenter.default.post(name: .init("com.apple.universalaccess.cursorSizeDidChange"), object: nil)
        // The pointer image itself is cached by the window server, so it has to
        // be asked to rebuild it.
        CGDisplayHideCursor(CGMainDisplayID())
        CGDisplayShowCursor(CGMainDisplayID())
    }

    /// The size of the pointer's arrow image in points, which is what the
    /// overlay uses to draw the click dot at the same scale.
    static var arrowPoints: CGFloat { CGFloat(current) * 16 }
}
