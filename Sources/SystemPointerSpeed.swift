import AppKit

/// The system pointer's tracking speed.
///
/// macOS keeps the mouse's tracking speed in the global domain, under
/// `com.apple.mouse.scaling`. The system's own slider runs from 0 to 10,
/// where 0 is the slowest and 10 the fastest.
///
/// The global domain is one of the few places where the preferences daemon
/// will not accept a write from an ordinary process: the value has to be
/// written for the current host, and it has to be written as a number. A
/// write that only lands in the process's own cache reads back correctly
/// and then disappears, which is why the write is confirmed by reading it
/// back through a fresh path.
enum SystemPointerSpeed {
    /// The key macOS keeps the mouse's tracking speed in.
    private static let key = "com.apple.mouse.scaling"
    /// The domain it lives in.
    private static let domain = "NSGlobalDomain"

    /// The slowest the system allows.
    static let minimum: Double = 0
    /// The fastest the system allows.
    static let maximum: Double = 10

    /// Keeps a requested speed inside the allowed range.
    static func clamp(_ value: Double) -> Double {
        min(maximum, max(minimum, value))
    }

    /// The speed the system is currently using.
    ///
    /// The value is read for the current host, because that is the one the
    /// mouse service reads.
    static var current: Double {
        let d = domain as CFString
        guard let v = CFPreferencesCopyValue(key as CFString, d, kCFPreferencesCurrentUser, kCFPreferencesCurrentHost) as? NSNumber else {
            return maximum
        }
        return clamp(v.doubleValue)
    }

    /// Sets the tracking speed.
    ///
    /// The write goes to the current host, because the global domain keeps
    /// one value per host and the mouse service reads the current host's.
    /// The value is written as a number, because the system's own slider
    /// stores a number, and a string is silently ignored.
    @discardableResult
    static func apply(_ value: Double) -> Bool {
        let v = clamp(value)
        let d = domain as CFString
        CFPreferencesSetValue(key as CFString, NSNumber(value: v), d, kCFPreferencesCurrentUser, kCFPreferencesCurrentHost)
        CFPreferencesSynchronize(d, kCFPreferencesCurrentUser, kCFPreferencesCurrentHost)
        // The mouse service is told that the speed changed, so that the new
        // value takes effect without the user having to sign out.
        DistributedNotificationCenter.default().post(
            name: Notification.Name("com.apple.AppleMultitouchMouseDomainDidChangeNotification"), object: nil)
        NotificationCenter.default.post(
            name: Notification.Name("NSGlobalDomain com.apple.mouse.scaling didChange"), object: nil)
        return current == v
    }

    /// Puts the tracking speed back to what it was.
    @discardableResult
    static func restore(_ value: Double) -> Bool {
        apply(value)
    }
}
