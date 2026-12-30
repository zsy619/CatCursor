import AppKit
import CoreFoundation

/// Checks that the pointer's colours really reach the screen.
///
/// The pointer is drawn by the window server, and a screenshot of the screen
/// does not include it. The only way to know what the pointer looks like is
/// to read the image the system has drawn: `NSCursor.currentSystem` gives
/// the pointer's own picture.
///
/// So the check writes a colour, asks the system to redraw the pointer, and
/// then looks for that colour in the pointer's own image. A colour that only
/// reached the preferences but not the screen would pass a check that read
/// the preferences, and fail this one.
///
/// It also runs a separate witness process that listens for the distributed
/// `AXInterfaceCursorStatusDidChangeNotification`. AccessibilityFoundation in
/// every running process observes that notification to rebuild its cached
/// cursor images; without it, other applications keep the old pointer and the
/// cursor reverts as soon as it leaves this app's window.
enum PointerColorCheck {
    /// The colour used for the check. It is deliberately unlike any colour
    /// the system uses, so that finding it in the pointer proves it was the
    /// check that put it there.
    static let probe = SystemPointerColor.Color(red: 1, green: 0, blue: 0, alpha: 1)

    /// The system notification that tells other running processes to rebuild
    /// their cached cursor images.
    private static let statusNotification = "AXInterfaceCursorStatusDidChangeNotification"

    /// Waits in a separate process for the distributed cursor-status notification.
    ///
    /// Run as `--cursornotifwitness`.
    static func witness() -> Bool {
        let box = UnsafeMutablePointer<Bool>.allocate(capacity: 1)
        box.initialize(to: false)
        defer { box.deallocate() }
        let callback: CFNotificationCallback = { _, observer, _, _, _ in
            observer?.assumingMemoryBound(to: Bool.self).pointee = true
        }
        let center = CFNotificationCenterGetDistributedCenter()
        let name = CFNotificationName(statusNotification as CFString)
        CFNotificationCenterAddObserver(center, box, callback, name.rawValue, nil, .deliverImmediately)
        print("READY")
        fflush(stdout)
        let deadline = Date().addingTimeInterval(4.0)
        while !box.pointee && Date() < deadline {
            RunLoop.current.run(mode: .default, before: Date().addingTimeInterval(0.05))
        }
        CFNotificationCenterRemoveObserver(center, box, name, nil)
        if box.pointee {
            print("NOTIFIED")
            fflush(stdout)
        }
        return box.pointee
    }

    /// The colours in the pointer's own image, with their pixel counts.
    static func pointerColours() -> [(r: Int, g: Int, b: Int, count: Int)] {
        var out: [(Int, Int, Int, Int)] = []
        guard let cursor = NSCursor.currentSystem,
              let tiff = cursor.image.tiffRepresentation,
              let rep = NSBitmapImageRep(data: tiff) else { return out }
        var counts: [Int: Int] = [:]
        for x in 0..<rep.pixelsWide {
            for y in 0..<rep.pixelsHigh {
                guard let c = rep.colorAt(x: x, y: y) else { continue }
                if c.alphaComponent < 0.03 { continue }
                let r = Int((c.redComponent * 255).rounded())
                let g = Int((c.greenComponent * 255).rounded())
                let b = Int((c.blueComponent * 255).rounded())
                counts[(r << 16) | (g << 8) | b, default: 0] += 1
            }
        }
        for (key, n) in counts.sorted(by: { $0.value > $1.value }) {
            out.append(((key >> 16) & 255, (key >> 8) & 255, key & 255, n))
        }
        return out
    }

    /// Whether the pointer's image contains a colour.
    static func contains(_ colour: SystemPointerColor.Color, in colours: [(r: Int, g: Int, b: Int, count: Int)]) -> Bool {
        func part(_ v: Double) -> Int { Int((max(0, min(1, v)) * 255).rounded()) }
        let target = (part(colour.red), part(colour.green), part(colour.blue))
        return colours.contains { $0.r == target.0 && $0.g == target.1 && $0.b == target.2 && $0.count > 40 }
    }

    /// Waits until the pointer's image shows the colour, or the time runs
    /// out. The window server redraws the pointer on its own schedule, so a
    /// single fixed wait was not always enough when the machine was busy.
    static func waitFor(_ colour: SystemPointerColor.Color, timeout: TimeInterval = 1.5) -> [(r: Int, g: Int, b: Int, count: Int)] {
        let deadline = Date().addingTimeInterval(timeout)
        var cols = pointerColours()
        while !contains(colour, in: cols), Date() < deadline {
            usleep(100_000)
            cols = pointerColours()
        }
        return cols
    }

    /// Runs the check.
    ///
    /// The system's own colours are remembered and put back at the end, so
    /// that running the check does not leave the pointer in an odd state.
    @discardableResult
    static func run() -> Bool {
        let originalFill = SystemPointerColor.fill
        let originalOutline = SystemPointerColor.outline
        let wasCustomized = SystemPointerColor.isCustomized

        var ok = true
        // The pointer starts as the system draws it: black on white.
        SystemPointerColor.apply(fill: .black, outline: .white)
        let before = waitFor(.black)
        let hadBlack = contains(.black, in: before)
        if !hadBlack {
            print("FAIL pointer colour: the pointer's own image does not contain the black it was given")
            ok = false
        }

        // Now the probe colour. A separate witness process listens for the
        // distributed notification that makes other running applications
        // rebuild their cursors too.
        let witness = Process()
        witness.executableURL = URL(fileURLWithPath: CommandLine.arguments[0])
        witness.arguments = ["--cursornotifwitness"]
        let pipe = Pipe()
        witness.standardOutput = pipe
        var witnessReady = false
        var witnessNotified = false
        var witnessStarted = false
        do {
            try witness.run()
            witnessStarted = true
            // Wait for the witness to announce that its observer is registered.
            var readyBuf = Data()
            let deadline = Date().addingTimeInterval(2.0)
            while !witnessReady && Date() < deadline {
                let chunk = pipe.fileHandleForReading.availableData
                if chunk.isEmpty { break }
                readyBuf.append(chunk)
                if readyBuf.contains(UInt8(ascii: "\n")) { witnessReady = true }
            }
        } catch {
            print("FAIL pointer colour: could not start the cursor notification witness: \(error)")
            ok = false
        }

        SystemPointerColor.apply(fill: probe, outline: .white)
        let after = waitFor(probe)
        let hasProbe = contains(probe, in: after)
        if !hasProbe {
            print("FAIL pointer colour: the colour was written but the pointer was not redrawn with it")
            for c in after.prefix(6) { print(String(format: "    #%02X%02X%02X  %d px", c.r, c.g, c.b, c.count)) }
            ok = false
        }

        if witnessStarted {
            witness.waitUntilExit()
            let rest = pipe.fileHandleForReading.readDataToEndOfFile()
            if let s = String(data: rest, encoding: .utf8), s.contains("NOTIFIED") { witnessNotified = true }
        }
        if !witnessReady || !witnessNotified || witness.terminationStatus != 0 {
            print("FAIL pointer colour: other applications were not notified to rebuild their cursors")
            ok = false
        }

        // The colours have to come back the way they were.
        if wasCustomized {
            SystemPointerColor.apply(fill: originalFill, outline: originalOutline)
        } else {
            SystemPointerColor.restoreSystemColors()
        }
        let restored = waitFor(wasCustomized ? originalFill : .black)
        let restoredRight = wasCustomized
            ? contains(originalFill, in: restored)
            : contains(.black, in: restored)
        if !restoredRight {
            print("FAIL pointer colour: the pointer's original colours were not restored")
            ok = false
        }

        if ok {
            print("PASS pointer colour: the colour reaches the pointer the system draws")
        }
        return ok
    }
}

/// Checks that the tracking speed reaches the system's own storage.
///
/// The mouse's tracking speed lives in the global domain, and that domain
/// keeps one value per host. A write to the wrong scope reads back
/// correctly in the writing process and then disappears, so the check
/// writes the value and then reads it back through a fresh path.
enum PointerSpeedCheck {
    /// Runs the check.
    ///
    /// The system's own speed is remembered and put back at the end.
    @discardableResult
    static func run() -> Bool {
        let original = SystemPointerSpeed.current
        var ok = true

        for value in [2.0, 6.5, 4.0] {
            let wrote = SystemPointerSpeed.apply(value)
            // The value is read back from the domain, not from the writing
            // process's own cache.
            let back = SystemPointerSpeed.current
            if !wrote || abs(back - value) > 0.001 {
                print("FAIL pointer speed: wrote \(value), the system has \(back)")
                ok = false
            }
        }

        // The range is the system's own: the slider runs from 0 to 10.
        // A value outside it has to be pulled back to the edge, not written
        // as it is.
        SystemPointerSpeed.apply(-5)
        if SystemPointerSpeed.current < SystemPointerSpeed.minimum - 0.001 {
            print("FAIL pointer speed: a value below the range was accepted")
            ok = false
        }
        SystemPointerSpeed.apply(20)
        if SystemPointerSpeed.current > SystemPointerSpeed.maximum + 0.001 {
            print("FAIL pointer speed: a value above the range was accepted")
            ok = false
        }

        SystemPointerSpeed.restore(original)
        if abs(SystemPointerSpeed.current - original) > 0.001 {
            print("FAIL pointer speed: the original speed was not restored")
            ok = false
        }

        if ok {
            print("PASS pointer speed: the tracking speed reaches the system")
        }
        return ok
    }
}
