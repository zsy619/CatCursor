import AppKit

/// Reads and writes the size of the real system pointer.
///
/// The size is a multiplier of the standard arrow: 1.0 is the default pointer,
/// 0.5 is half that size, and 10 is ten times it. macOS stores the choice in
/// `mouseDriverCursorSize`, but writing that preference alone does not change
/// the pointer the window server is drawing. The live size is the cursor scale,
/// so a change has to update both the stored preference and that scale.
enum SystemPointerSize {
    /// The domain and key macOS uses for the pointer size.
    private static let domain = "com.apple.universalaccess"
    private static let key = "mouseDriverCursorSize"

    /// The standard arrow. Used when the system has no stored preference.
    static let standard: Float = 1.0
    /// The smallest and largest multipliers this setting accepts.
    static let minimum: Float = 0.5
    static let maximum: Float = 10.0

    /// The sizes macOS offers in the display settings, as multipliers.
    /// These stay available as shortcuts inside the wider range.
    static let steps: [(label: String, value: Float)] = [
        ("标准 · Standard", 1.0),
        ("大 · Large", 1.35),
        ("特大 · Extra Large", 2.0),
        ("超大 · Huge", 2.65)
    ]

    /// Keeps a requested size inside the allowed range.
    static func clamp(_ value: Float) -> Float {
        min(maximum, max(minimum, value))
    }

    /// The stored pointer size, or 1.0 when the system has no preference.
    static var current: Float {
        // UserDefaults(suiteName:) is what sees the system's own value here;
        // CFPreferencesCopyValue on this domain came back empty in testing.
        guard let v = UserDefaults(suiteName: domain)?.object(forKey: key) as? NSNumber else { return standard }
        let f = v.floatValue
        return f > 0 ? clamp(f) : standard
    }

    /// The size the pointer is drawn at. The live cursor scale is what the
    /// window server uses; the stored preference can lag behind it.
    static var size: Float { liveScale }

    private typealias Conn = @convention(c) () -> Int32
    private typealias GetScale = @convention(c) (Int32, UnsafeMutablePointer<Float>) -> Int32
    private typealias SetScale = @convention(c) (Int32, Float) -> Int32

    /// Looked up once. The slider used to resolve these symbols on every tick.
    private static let connection: Conn? = {
        let handle = dlopen(nil, RTLD_NOW)
        guard let sym = dlsym(handle, "CGSMainConnectionID") ?? dlsym(handle, "_CGSDefaultConnection") else { return nil }
        return unsafeBitCast(sym, to: Conn.self)
    }()
    private static let getScale: GetScale? = {
        guard let sym = dlsym(dlopen(nil, RTLD_NOW), "CGSGetCursorScale") else { return nil }
        return unsafeBitCast(sym, to: GetScale.self)
    }()
    private static let setScale: SetScale? = {
        guard let sym = dlsym(dlopen(nil, RTLD_NOW), "CGSSetCursorScale") else { return nil }
        return unsafeBitCast(sym, to: SetScale.self)
    }()

    /// The size the window server is drawing right now, or the stored size
    /// when the live scale cannot be read.
    static var liveScale: Float {
        guard let connection, let getScale else { return current }
        var scale: Float = 0
        let rc = getScale(connection(), &scale)
        return rc == 0 && scale > 0 ? scale : current
    }

    /// Updates the drawn pointer while the slider is moving.
    ///
    /// Only the live scale is touched here, so dragging the slider does not
    /// write to the system preferences on every tick. The preference is
    /// written once when the drag ends, in `apply`.
    static func preview(_ value: Float) {
        setLiveScale(clamp(value))
    }

    /// Applies a new pointer size.
    ///
    /// The preference is the value the system remembers. The cursor scale is
    /// the size actually drawn, and it accepts the full 0.5...10 range.
    static func apply(_ value: Float) {
        let v = clamp(value)
        writePreference(v)
        setLiveScale(v)
        reload()
    }

    /// Writes the size where macOS stores pointer settings.
    /// This domain is host-wide, so a plain app defaults write can leave the
    /// old value in place while the live cursor scale has already changed.
    private static func writePreference(_ value: Float) {
        let number = NSNumber(value: Double(value))
        CFPreferencesSetValue(key as CFString, number, domain as CFString, kCFPreferencesCurrentUser, kCFPreferencesAnyHost)
        CFPreferencesSynchronize(domain as CFString, kCFPreferencesCurrentUser, kCFPreferencesAnyHost)
        UserDefaults(suiteName: domain)?.set(number, forKey: key)
    }

    /// Asks the window server to draw the pointer at `value`.
    private static func setLiveScale(_ value: Float) {
        guard let connection, let setScale else { return }
        _ = setScale(connection(), value)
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
