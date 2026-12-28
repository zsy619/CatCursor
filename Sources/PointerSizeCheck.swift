import AppKit

// Checks the pointer size round trip: read the system's value, write a new one,
// read it back, confirm the live cursor scale followed, and restore the original.
//
// Run with: ./build/CatCursor.app/Contents/MacOS/CatCursor --pointersize

enum PointerSizeCheck {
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
            // the reader to ignore it.
            var scale = SystemPointerSize.liveScale
            for _ in 0..<20 where abs(scale - value) >= 0.02 {
                usleep(25_000)
                scale = SystemPointerSize.liveScale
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
        var restoredScale = SystemPointerSize.liveScale
        for _ in 0..<20 where abs(restoredScale - originalScale) >= 0.02 {
            usleep(25_000)
            restoredScale = SystemPointerSize.liveScale
        }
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
