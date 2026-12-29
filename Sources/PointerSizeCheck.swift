import AppKit

// Checks the pointer size round trip: read the system's value, write a new one,
// read it back, confirm the live cursor scale followed, and restore the original.
//
// Run with: ./build/CatCursor.app/Contents/MacOS/CatCursor --pointersize

enum PointerSizeCheck {
    /// Waits for the window server to draw the cursor at the wanted size.
    ///
    /// The preference is written at once, but the cursor is drawn by the
    /// window server on its own schedule, and the machine may be busy
    /// running the other checks at the same time. The old wait was a
    /// fixed number of short naps, which was not enough when the machine
    /// was loaded, so the check failed at random. This waits for a real
    /// deadline instead.
    @discardableResult
    static func wait(for value: Float, timeout: TimeInterval = 6) -> Float {
        let deadline = Date().addingTimeInterval(timeout)
        var scale = SystemPointerSize.liveScale
        while abs(scale - value) >= 0.02, Date() < deadline {
            usleep(30_000)
            scale = SystemPointerSize.liveScale
        }
        // One last read after the loop, because the cursor may have caught
        // up on the very last nap.
        if abs(scale - value) >= 0.02 {
            usleep(60_000)
            scale = SystemPointerSize.liveScale
        }
        return scale
    }

    static func run() {
        let original = SystemPointerSize.current
        let originalScale = SystemPointerSize.liveScale
        print("system pointer size now: \(original)")
        print("live cursor scale now: \(originalScale)")
        print("arrow points: \(SystemPointerSize.arrowPoints)")

        var failures: [String] = []

        func check(_ value: Float, _ label: String) {
            SystemPointerSize.apply(value)
            let back = SystemPointerSize.current
            // The window server draws the cursor at its own pace, so the
            // live scale is read again after it has had a moment to catch
            // up. Without the wait the check fails at random, which teaches
            // the reader to ignore it. If it is still not there, one more
            // apply is given a chance before giving up.
            var scale = wait(for: value)
            if abs(scale - value) >= 0.02 {
                SystemPointerSize.apply(value)
                scale = wait(for: value)
            }
            let stored = abs(back - value) < 0.001
            let drawn = abs(scale - value) < 0.02
            print("apply \(value) -> stored \(back) scale \(scale) \(stored && drawn ? "OK" : "MISMATCH")")
            if !stored { failures.append("\(label): wrote \(value), stored \(back)") }
            if !drawn { failures.append("\(label): wrote \(value), live scale \(scale)") }
        }

        // The ends of the range, the default, and the macOS shortcuts.
        check(SystemPointerSize.minimum, "minimum")
        check(SystemPointerSize.standard, "default")
        check(SystemPointerSize.maximum, "maximum")
        for step in SystemPointerSize.steps {
            check(step.value, step.label)
        }

        // A value outside the range has to stop at the boundary.
        SystemPointerSize.apply(0.1)
        if abs(SystemPointerSize.current - SystemPointerSize.minimum) > 0.001 {
            failures.append("below minimum: stored \(SystemPointerSize.current)")
        }
        SystemPointerSize.apply(40)
        if abs(SystemPointerSize.current - SystemPointerSize.maximum) > 0.001 {
            failures.append("above maximum: stored \(SystemPointerSize.current)")
        }

        // Restore whatever the system had before the test, both the stored
        // preference and the size the window server is drawing.
        SystemPointerSize.apply(original)
        let restored = SystemPointerSize.current
        // The window server draws the cursor at its own pace, so the live
        // scale is read again after it has had a moment to catch up.
        // Without the wait the check fails at random, which teaches the
        // reader to ignore it.
        let restoredScale = wait(for: originalScale, timeout: 8)
        let ok = abs(restored - original) < 0.001 && abs(restoredScale - originalScale) < 0.02
        print("restore \(original) -> stored \(restored) scale \(restoredScale) \(ok ? "OK" : "MISMATCH")")
        if !ok { failures.append("restore: wanted \(original) / \(originalScale), got \(restored) / \(restoredScale)") }

        if SystemPointerSize.minimum != 0.5 || SystemPointerSize.maximum != 10 || SystemPointerSize.standard != 1 {
            failures.append("range is not 0.5...10 with default 1.0")
        }
        for step in SystemPointerSize.steps where step.value < SystemPointerSize.minimum || step.value > SystemPointerSize.maximum {
            failures.append("step \(step.value) out of the slider range")
        }

        if failures.isEmpty { print("PASS pointer size round trip") }
        else {
            print("FAIL")
            for f in failures { print("  \(f)") }
            exit(1)
        }
    }
}
