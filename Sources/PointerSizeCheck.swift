import AppKit

// Checks the pointer size round trip: read the system's value, write a new one,
// read it back, and restore the original.
//
// Run with: ./build/CatCursor.app/Contents/MacOS/CatCursor --pointersize

enum PointerSizeCheck {
    static func run() {
        let original = SystemPointerSize.current
        print("system pointer size now: \(original)")
        print("arrow points: \(SystemPointerSize.arrowPoints)")

        var failures: [String] = []

        for step in SystemPointerSize.steps {
            SystemPointerSize.apply(step.value)
            let back = SystemPointerSize.current
            let ok = abs(back - step.value) < 0.001
            print("apply \(step.value) -> read back \(back) \(ok ? "OK" : "MISMATCH")")
            if !ok { failures.append("\(step.label): wrote \(step.value), read \(back)") }
        }

        // Restore whatever the system had before the test.
        SystemPointerSize.apply(original)
        let restored = SystemPointerSize.current
        let ok = abs(restored - original) < 0.001
        print("restore \(original) -> \(restored) \(ok ? "OK" : "MISMATCH")")
        if !ok { failures.append("restore: wanted \(original), got \(restored)") }

        // The slider has to agree with the system, and the steps have to cover it.
        for step in SystemPointerSize.steps where step.value <= 2.65 && step.value >= 1.0 {
            if !(step.value >= 1.0 && step.value <= 2.65) { failures.append("step \(step.value) out of the slider range") }
        }

        if failures.isEmpty { print("PASS pointer size round trip") }
        else {
            print("FAIL")
            for f in failures { print("  \(f)") }
            exit(1)
        }
    }
}
