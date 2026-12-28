import AppKit
import ApplicationServices

/// The system pointer's own colours.
///
/// macOS lets the pointer be recoloured: the arrow is drawn with a fill
/// colour and an outline colour. The system's own settings pane does this
/// through the accessibility interface, which writes three preferences in
/// the `com.apple.universalaccess` domain — `cursorFill`, `cursorOutline`
/// and `cursorIsCustomized` — and then asks the window server to redraw.
///
/// The colours are read back through the accessibility interface too, so
/// that the application and the system always agree about what colour the
/// pointer is, even if the user changed it in the settings pane.
enum SystemPointerColor {
    /// The domain macOS keeps the pointer's settings in.
    private static let domain = "com.apple.universalaccess"
    /// The preference that holds the arrow's fill colour.
    private static let fillKey = "cursorFill"
    /// The preference that holds the arrow's outline colour.
    private static let outlineKey = "cursorOutline"
    /// The preference that says the pointer has been given a colour of its own.
    private static let customizedKey = "cursorIsCustomized"

    /// The accessibility interface's own functions.
    ///
    /// They are exported by HIServices but are not in the public headers, so
    /// they are looked up at runtime. If the system ever stops providing
    /// them, the colours simply cannot be read, and the application falls
    /// back to the preferences on its own.
    private enum AX {
        typealias Copy = @convention(c) (AXUIElement, CFString) -> Unmanaged<CFTypeRef>?
        static let copyFill: Copy? = resolve("_AXInterfaceCopyCursorColorFill")
        static let copyOutline: Copy? = resolve("_AXInterfaceCopyCursorColorOutline")
        static let isOverridden: (@convention(c) (AXUIElement) -> Bool)? = resolve("_AXInterfaceCursorIsOverridden")

        /// Looks a function up in the accessibility framework.
        private static func resolve<T>(_ name: String) -> T? {
            guard let handle = dlopen("/System/Library/Frameworks/ApplicationServices.framework/Versions/A/Frameworks/HIServices.framework/Versions/A/HIServices", RTLD_LAZY),
                  let sym = dlsym(handle, name) else { return nil }
            return unsafeBitCast(sym, to: T.self)
        }
    }

    /// A pointer colour, in the components the system stores.
    struct Color: Equatable {
        var red: Double
        var green: Double
        var blue: Double
        var alpha: Double

        /// The colour the system uses when nothing has been chosen.
        static let black = Color(red: 0, green: 0, blue: 0, alpha: 1)
        /// The outline the system uses when nothing has been chosen.
        static let white = Color(red: 1, green: 1, blue: 1, alpha: 1)

        /// The colour with the given components.
        init(red: Double, green: Double, blue: Double, alpha: Double) {
            self.red = red; self.green = green; self.blue = blue; self.alpha = alpha
        }

        /// The colour as the system stores it.
        var dictionary: [String: Double] {
            ["red": red, "green": green, "blue": blue, "alpha": alpha]
        }

        /// The colour read back from the system's own storage.
        init?(dictionary: [String: Double]) {
            guard let r = dictionary["red"], let g = dictionary["green"],
                  let b = dictionary["blue"] else { return nil }
            red = r; green = g; blue = b
            alpha = dictionary["alpha"] ?? 1
        }

        /// The colour from a hexadecimal string, as the interface shows it.
        init?(hex: String) {
            var s = hex.uppercased()
            if s.hasPrefix("#") { s.removeFirst() }
            guard s.count == 6, let v = UInt32(s, radix: 16) else { return nil }
            red = Double((v & 0xFF0000) >> 16) / 255.0
            green = Double((v & 0x00FF00) >> 8) / 255.0
            blue = Double(v & 0x0000FF) / 255.0
            alpha = 1
        }

        /// The colour as a hexadecimal string, the way the interface shows it.
        var hex: String {
            func part(_ v: Double) -> Int { Int((max(0, min(1, v)) * 255).rounded()) }
            return String(format: "#%02X%02X%02X", part(red), part(green), part(blue))
        }
    }

    /// The pointer's fill colour, as the system currently has it.
    static var fill: Color {
        if let ax = AX.copyFill, let element = AXUIElementCreateSystemWide() as AXUIElement?,
           let raw = ax(element, fillKey as CFString)?.takeRetainedValue() {
            let colour = raw as! CGColor
            let c = colour.components ?? []
            if c.count >= 3 {
                return Color(red: c[0], green: c[1], blue: c[2], alpha: c.count > 3 ? c[3] : 1)
            }
        }
        return stored(fillKey) ?? .black
    }

    /// The pointer's outline colour, as the system currently has it.
    static var outline: Color {
        if let ax = AX.copyOutline, let element = AXUIElementCreateSystemWide() as AXUIElement?,
           let raw = ax(element, outlineKey as CFString)?.takeRetainedValue() {
            let colour = raw as! CGColor
            let c = colour.components ?? []
            if c.count >= 3 {
                return Color(red: c[0], green: c[1], blue: c[2], alpha: c.count > 3 ? c[3] : 1)
            }
        }
        return stored(outlineKey) ?? .white
    }

    /// Whether the pointer has been given colours of its own.
    static var isCustomized: Bool {
        if let over = AX.isOverridden, let element = AXUIElementCreateSystemWide() as AXUIElement? {
            return over(element)
        }
        return UserDefaults(suiteName: domain)?.bool(forKey: customizedKey) ?? false
    }

    /// Sets the pointer's colours.
    ///
    /// The system's own pane writes three preferences and then asks the
    /// window server to redraw, so that is what happens here too. The
    /// window server caches the pointer's image, so without the redraw the
    /// change would sit in the preferences and never reach the screen.
    static func apply(fill newFill: Color, outline newOutline: Color) {
        let d = domain as CFString
        CFPreferencesSetValue(fillKey as CFString, newFill.dictionary as CFDictionary, d, kCFPreferencesCurrentUser, kCFPreferencesAnyHost)
        CFPreferencesSetValue(outlineKey as CFString, newOutline.dictionary as CFDictionary, d, kCFPreferencesCurrentUser, kCFPreferencesAnyHost)
        CFPreferencesSetValue(customizedKey as CFString, kCFBooleanTrue as CFBoolean, d, kCFPreferencesCurrentUser, kCFPreferencesAnyHost)
        CFPreferencesSynchronize(d, kCFPreferencesCurrentUser, kCFPreferencesAnyHost)
        redraw()
    }

    /// Puts the pointer's own colours back.
    static func restoreSystemColors() {
        let d = domain as CFString
        CFPreferencesSetValue(fillKey as CFString, Color.black.dictionary as CFDictionary, d, kCFPreferencesCurrentUser, kCFPreferencesAnyHost)
        CFPreferencesSetValue(outlineKey as CFString, Color.white.dictionary as CFDictionary, d, kCFPreferencesCurrentUser, kCFPreferencesAnyHost)
        CFPreferencesSetValue(customizedKey as CFString, kCFBooleanFalse as CFBoolean, d, kCFPreferencesCurrentUser, kCFPreferencesAnyHost)
        CFPreferencesSynchronize(d, kCFPreferencesCurrentUser, kCFPreferencesAnyHost)
        redraw()
    }

    /// Asks the window server to redraw the pointer.
    ///
    /// The pointer's image is cached, so a change to its colours does not
    /// reach the screen until the pointer is rebuilt. Hiding and showing it
    /// is the way the system's own settings pane does it.
    private static func redraw() {
        NotificationCenter.default.post(name: Notification.Name("AXInterfaceCursorStatusDidChangeNotification"), object: nil)
        DistributedNotificationCenter.default().post(name: Notification.Name("com.apple.universalaccess.cursorColorDidChange"), object: nil)
        CGDisplayHideCursor(CGMainDisplayID())
        usleep(120_000)
        CGDisplayShowCursor(CGMainDisplayID())
    }

    /// A colour read straight out of the system's own storage.
    private static func stored(_ key: String) -> Color? {
        guard let d = UserDefaults(suiteName: domain)?.dictionary(forKey: key) else { return nil }
        var out: [String: Double] = [:]
        for (k, v) in d {
            if let n = v as? NSNumber { out[k] = n.doubleValue }
        }
        return Color(dictionary: out)
    }
}
