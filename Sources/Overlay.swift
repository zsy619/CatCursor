import AppKit
import CoreAudio
import QuartzCore

/// Hides the real arrow system-wide. A background app needs this window-server property for the hide to stick.
enum SystemPointer {
    private typealias Conn = @convention(c) () -> Int32
    private typealias SetProp = @convention(c) (Int32, Int32, CFString, CFTypeRef) -> Int32
    private static var hidden = 0
    /// Whether this application has hidden the pointer.
    ///
    /// The flag is written to the defaults so that the next launch can tell
    /// that the previous run did not put the pointer back. A process that is
    /// killed outright never gets to run its cleanup, and the pointer would
    /// otherwise stay hidden for the rest of the session, leaving the user
    /// with no pointer at all.
    private static let flagKey = "catCursorPointerHidden"
    private static let defaults = UserDefaults.standard
    private static let ready: Bool = {
        let h = dlopen(nil, RTLD_NOW)
        guard let a = dlsym(h, "_CGSDefaultConnection") ?? dlsym(h, "CGSMainConnectionID"), let b = dlsym(h, "CGSSetConnectionProperty") else { return false }
        let c = unsafeBitCast(a, to: Conn.self)()
        return unsafeBitCast(b, to: SetProp.self)(c, c, "SetsCursorInBackground" as CFString, kCFBooleanTrue) == 0
    }()
    private static let isVisible: (@convention(c) () -> UInt32)? = dlsym(dlopen(nil, RTLD_NOW), "CGCursorIsVisible").map { unsafeBitCast($0, to: (@convention(c) () -> UInt32).self) }
    static var visible: Bool { (isVisible?() ?? 1) != 0 }

    static func hide() {
        guard ready else { return }
        if hidden == 0 { if CGDisplayHideCursor(CGMainDisplayID()) == .success { hidden = 1; defaults.set(true, forKey: flagKey) } }
        else if visible {
            // Something (an app activating, a cursor change) brought the arrow back.
            // Hide it again directly without calling CGDisplayShowCursor first (which flashes the arrow),
            // and keep the hide counter balanced so show() always restores the cursor cleanly.
            if CGDisplayHideCursor(CGMainDisplayID()) == .success { hidden += 1 }
        }
    }
    static func show() {
        while hidden > 0 {
            CGDisplayShowCursor(CGMainDisplayID())
            hidden -= 1
        }
        if hidden == 0 { defaults.set(false, forKey: flagKey) }
    }

    /// Puts the pointer back if a previous run left it hidden.
    ///
    /// This is called once when the application starts. A run that was
    /// killed outright never reached `show()`, so the window server still
    /// thinks the pointer is hidden, and the user would have no pointer at
    /// all until they logged out.
    static func recoverIfLeftHidden() {
        guard defaults.bool(forKey: flagKey) else { return }
        // The window server keeps its own count of how many times the cursor
        // was hidden, so it is asked to show the cursor a few times to make
        // sure the count reaches zero.
        for _ in 0..<4 { CGDisplayShowCursor(CGMainDisplayID()) }
        defaults.set(false, forKey: flagKey)
    }

    /// Shows the pointer from a signal handler, just before the process exits.
    ///
    /// Only the window server call itself is made here: a signal handler
    /// should not touch defaults or allocate. The flag is left as it is and
    /// cleared by `recoverIfLeftHidden` on the next launch, which asks the
    /// window server to show the pointer again (harmless when it is already
    /// visible).
    static func restoreOnCrash() {
        for _ in 0..<4 { CGDisplayShowCursor(CGMainDisplayID()) }
    }
}

enum SystemVolume {
    static func read() -> Float? {
        var dev = AudioDeviceID(0), n = UInt32(MemoryLayout<AudioDeviceID>.size)
        var a = AudioObjectPropertyAddress(mSelector: kAudioHardwarePropertyDefaultOutputDevice, mScope: kAudioObjectPropertyScopeGlobal, mElement: kAudioObjectPropertyElementMain)
        guard AudioObjectGetPropertyData(AudioObjectID(kAudioObjectSystemObject), &a, 0, nil, &n, &dev) == noErr else { return nil }
        var v = Float32(0); n = 4
        a = AudioObjectPropertyAddress(mSelector: AudioObjectPropertySelector(0x766D7663), mScope: kAudioDevicePropertyScopeOutput, mElement: kAudioObjectPropertyElementMain)
        guard AudioObjectGetPropertyData(dev, &a, 0, nil, &n, &v) == noErr else { return nil }
        var mute = UInt32(0); n = 4
        a.mSelector = kAudioDevicePropertyMute
        if AudioObjectGetPropertyData(dev, &a, 0, nil, &n, &mute) == noErr, mute == 1 { return 0 }
        return v
    }
}

/// The pet and the click dot sit just under the system cursor, so they stay
/// above permission alerts and other system dialogs. Level 2001 used to lose
/// to those dialogs, and with the real arrow hidden there was nothing to click.
enum OverlayLevel {
    static var cursor: Int { Int(CGWindowLevelForKey(.cursorWindow)) }
    static var dot: Int { cursor - 1 }
    static var pet: Int { cursor - 2 }
    static var yarn: Int { cursor - 3 }
}

func overlayWindow(_ size: CGSize, level: Int) -> NSWindow {
    let w = NSPanel(contentRect: CGRect(origin: .zero, size: size), styleMask: [.borderless, .nonactivatingPanel], backing: .buffered, defer: false)
    w.isOpaque = false; w.backgroundColor = .clear; w.hasShadow = false; w.ignoresMouseEvents = true; w.hidesOnDeactivate = false; w.isReleasedWhenClosed = false
    w.level = NSWindow.Level(level); w.animationBehavior = .none
    w.collectionBehavior = [.canJoinAllSpaces, .stationary, .fullScreenAuxiliary, .ignoresCycle]
    return w
}

/// Scans visible application window top bars via CGWindowListCopyWindowInfo (degrades silently if unavailable).
enum WindowPerchScanner {
    /// One pass over the window list that yields the menu-open flag, the perch
    /// ledges, and whether a window sits in front of the click dot.
    ///
    /// All three were worked out from separate calls to
    /// `CGWindowListCopyWindowInfo`, and the cover check ran on the main
    /// thread. They are answered from the same list now.
    static func scan(includeLedges: Bool, dotWindow: Int = 0) -> (ledges: [WindowLedge], menuOpen: Bool, covered: Bool) {
        guard let list = CGWindowListCopyWindowInfo([.optionOnScreenOnly], kCGNullWindowID) as? [[String: Any]] else {
            return ([], false, false)
        }
        var menuOpen = false
        for info in list where (info[kCGWindowLayer as String] as? Int) == 101 { menuOpen = true; break }
        let myPID = ProcessInfo.processInfo.processIdentifier
        // The list is in front-to-back order, so the check stops as soon as the
        // click dot itself is reached.
        var covered = false
        if dotWindow > 0 {
            for info in list {
                let num = info[kCGWindowNumber as String] as? Int ?? 0
                if num == dotWindow { break }
                if let pid = info[kCGWindowOwnerPID as String] as? pid_t, pid == myPID { continue }
                let owner = info[kCGWindowOwnerName as String] as? String ?? ""
                // The Dock, the menu bar and the status items are always drawn
                // over normal windows. They are not alerts sitting in front
                // of the pointer, and counting them made the real arrow flash
                // back whenever the pointer crossed those parts of the screen.
                if ["Window Server", "Dock", "SystemUIServer", "Control Center"].contains(owner) { continue }
                if (info[kCGWindowAlpha as String] as? Double ?? 1) < 0.15 { continue }
                if (info[kCGWindowLayer as String] as? Int ?? 0) < 0 { continue }
                guard let boundsDict = info[kCGWindowBounds as String] as? NSDictionary,
                      let rect = CGRect(dictionaryRepresentation: boundsDict),
                      rect.width >= 40, rect.height >= 40 else { continue }
                covered = true
                break
            }
        }
        guard includeLedges else { return ([], menuOpen, covered) }
        var ledges: [WindowLedge] = []
        // The window list is in CoreGraphics coordinates, which have their
        // origin at the top left of the whole desktop and count up as they go
        // down. The pet's coordinates have their origin at the bottom left
        // and count up as they go up. The conversion therefore has to go
        // through the height of the whole desktop, not the height of the
        // main screen: on a machine with a second screen above the first,
        // using the main screen's height puts every window a whole screen
        // out of place.
        let desktopHeight = desktopTop
        for info in list {
            guard let layer = info[kCGWindowLayer as String] as? Int, layer == 0 else { continue }
            if let pid = info[kCGWindowOwnerPID as String] as? pid_t, pid == myPID { continue }
            if let alpha = info[kCGWindowAlpha as String] as? Double, alpha < 0.2 { continue }
            guard let boundsDict = info[kCGWindowBounds as String] as? NSDictionary,
                  let cgRect = CGRect(dictionaryRepresentation: boundsDict),
                  cgRect.width >= 200, cgRect.height >= 100 else { continue }
            // Convert CoreGraphics top-left origin to AppKit bottom-left origin
            let topBarY = desktopHeight - cgRect.minY
            guard topBarY > 60 && topBarY < desktopHeight - 24 else { continue }
            ledges.append(WindowLedge(minX: cgRect.minX + 40, maxX: cgRect.maxX - 40, y: topBarY))
            if ledges.count >= 16 { break }
        }
        return (ledges, menuOpen, covered)
    }

    /// The height of the whole desktop in CoreGraphics coordinates.
    ///
    /// This is the distance from the top of the topmost screen to the bottom
    /// of the bottommost one, which is the number the conversion above
    /// needs. It is worked out from the screens rather than taken from the
    /// main screen, so that a second screen above the first is accounted for.
    static var desktopTop: CGFloat {
        let screens = NSScreen.screens
        guard !screens.isEmpty else { return NSScreen.main?.frame.height ?? 900 }
        // The CoreGraphics origin is the top left of the main screen, so the
        // top of the desktop is the smallest screen origin in that space.
        // NSScreen's frames are already in the same space, with the origin
        // at the bottom left of the bottom-left screen.
        let union = screens.reduce(CGRect.null) { $0.union($1.frame) }
        return union.maxY
    }

    static func nearestLedge(for pointer: CGPoint, in ledges: [WindowLedge], threshold: CGFloat = 42) -> WindowLedge? {
        var best: WindowLedge?
        var bestDist = threshold
        for l in ledges {
            guard pointer.x >= l.minX - 24 && pointer.x <= l.maxX + 24 else { continue }
            let dy = abs(pointer.y - l.y)
            if dy < bestDist {
                bestDist = dy
                best = l
            }
        }
        return best
    }
}

final class Overlay: NSObject {
    let follower = Follower()
    private let cat = CatView(frame: .zero)
    private let win = overlayWindow(CGSize(width: 100, height: 100), level: OverlayLevel.pet)
    private let dotWin = overlayWindow(CGSize(width: 96, height: 96), level: OverlayLevel.dot)
    private let dot = CALayer(), glyph = CALayer()
    private var link: CADisplayLink?, before: CFTimeInterval = 0, slow: Double = 0, tick = 0
    private var counts: (l: UInt32, r: UInt32, o: UInt32) = (0, 0, 0), keys: UInt32 = 0, typingHidden = false, fade: CGFloat = 1
    private var scroll: CGFloat = 0, monitors: [Any] = [], volume: Float?, volumeEvent: Float?, busyUntil: CFTimeInterval = 0, menuOpen = false, observers: [NSObjectProtocol] = []
    private var ledges: [WindowLedge] = []
    private let scanQueue = DispatchQueue(label: "local.catcursor.windowscan", qos: .utility)
    private var scanInFlight = false
    /// A system dialog is currently drawn in front of the click dot.
    private var pointerCovered = false
    private var arrowSig = "", glyphSig = ""
    /// The pointer size the click dot was last drawn for.
    private var dotScale: Float = 0
    /// Side length of the click-dot window. It grows with the pointer so a
    /// scaled hand or I-beam still fits around the hotspot.
    private var pointerSide: CGFloat = 96
    /// Whether the overlay windows have been put on top at least once.
    /// They only need to be ordered again when the level changes or when
    /// another application becomes active, not on every poll.
    private var orderedOnTop = false
    private var topLevel: (pet: Int, dot: Int)?
    private var wantPointerHidden = false
    let yarn = Yarn()
    var script: ((Double) -> MouseSample?)?
    private var scriptT = 0.0
    private(set) var running = false
    var model: Model!

    override init() {
        super.init()
        win.contentView = cat
        let v = NSView(); v.wantsLayer = true; dotWin.contentView = v
        dot.bounds = CGRect(x: 0, y: 0, width: 9, height: 9); dot.cornerRadius = 4.5; dot.position = CGPoint(x: 48, y: 48)
        dot.borderWidth = 1.5; dot.borderColor = NSColor.white.cgColor; dot.backgroundColor = NSColor(white: 0.25, alpha: 0.95).cgColor
        applyDotSize()
        // The dot stands in for the pointer, so it is sized from the pointer.
        dot.shadowOpacity = 0.3; dot.shadowRadius = 1.5; dot.shadowOffset = .zero
        v.layer!.addSublayer(dot); v.layer!.addSublayer(glyph)
    }

    func start() {
        guard !running else { return }
        running = true; before = 0
        counts = readCounts(); keys = CGEventSource.counterForEventType(.combinedSessionState, eventType: .keyDown)
        volume = SystemVolume.read(); arrowSig = Self.signature(NSCursor.arrow)
        follower.jump(to: CGPoint(x: NSEvent.mouseLocation.x + 60, y: NSEvent.mouseLocation.y + 30))
        keepPointerOnTop()
        let onScroll: (NSEvent) -> Void = { [weak self] e in self?.scroll += e.scrollingDeltaY == 0 ? e.scrollingDeltaX : e.scrollingDeltaY }
        if let g = NSEvent.addGlobalMonitorForEvents(matching: .scrollWheel, handler: onScroll) { monitors.append(g) }
        if let l = NSEvent.addLocalMonitorForEvents(matching: .scrollWheel, handler: { onScroll($0); return $0 }) { monitors.append(l) }

        let nc = NSWorkspace.shared.notificationCenter
        observers = [nc.addObserver(forName: NSWorkspace.willLaunchApplicationNotification, object: nil, queue: .main) { [weak self] _ in self?.busyUntil = CACurrentMediaTime() + 12 },
                     nc.addObserver(forName: NSWorkspace.didLaunchApplicationNotification, object: nil, queue: .main) { [weak self] _ in self?.busyUntil = min(self?.busyUntil ?? 0, CACurrentMediaTime() + 0.8) },
                     nc.addObserver(forName: NSWorkspace.didActivateApplicationNotification, object: nil, queue: .main) { [weak self] _ in self?.keepPointerOnTop(force: true) },
                     NotificationCenter.default.addObserver(forName: NSApplication.didChangeScreenParametersNotification, object: nil, queue: .main) { [weak self] _ in
                         // A screen was added, removed or resized: the ledges were
                         // worked out in the old coordinates, so drop them and let
                         // the next scan fill them in again.
                         self?.ledges = []
                         self?.applyDotSize()
                     }]
        makeLink()
    }
    func stop() {
        guard running else { return }
        running = false; link?.invalidate(); link = nil
        monitors.forEach(NSEvent.removeMonitor); monitors = []
        observers.forEach { NSWorkspace.shared.notificationCenter.removeObserver($0) }
        observers.forEach { NotificationCenter.default.removeObserver($0) }
        observers = []
        win.orderOut(nil); dotWin.orderOut(nil); yarn.remove(); SystemPointer.show()
        // Reset the state the next start depends on, so resuming does not
        // begin from whatever the last run happened to leave behind.
        pointerCovered = false; menuOpen = false; ledges = []
        glyphSig = ""; dotScale = 0; typingHidden = false; fade = 1; tick = 0; slow = 0
        orderedOnTop = false
        wantPointerHidden = false
    }
    private func makeLink() {
        link?.invalidate()
        link = win.displayLink(target: self, selector: #selector(frame(_:)))
        link?.add(to: .main, forMode: .common)
    }

    private func readCounts() -> (l: UInt32, r: UInt32, o: UInt32) {
        (CGEventSource.counterForEventType(.combinedSessionState, eventType: .leftMouseDown),
         CGEventSource.counterForEventType(.combinedSessionState, eventType: .rightMouseDown),
         CGEventSource.counterForEventType(.combinedSessionState, eventType: .otherMouseDown))
    }
    private static func signature(_ c: NSCursor) -> String { "\(c.image.size)\(c.hotSpot)" }

    private func sample() -> MouseSample {
        var m = MouseSample()
        m.p = NSEvent.mouseLocation
        let b = NSEvent.pressedMouseButtons; m.left = b & 1 != 0; m.right = b & 2 != 0; m.other = b & 4 != 0
        // The three click counters are cumulative, so reading them every
        // other frame still sees every click, at most one frame later, and
        // halves the round trips to the window server.
        if tick & 1 == 0 {
            let c = readCounts()
            m.leftClicks = Int(c.l &- counts.l); m.rightClicks = Int(c.r &- counts.r); m.otherClicks = Int(c.o &- counts.o); counts = c
        }
        m.scroll = scroll; scroll = 0; m.volume = volumeEvent; volumeEvent = nil
        m.busy = CACurrentMediaTime() < busyUntil; m.small = menuOpen
        if model.windowPerching && !menuOpen {
            m.perchLedge = WindowPerchScanner.nearestLedge(for: m.p, in: ledges)
        }
        return m
    }

    /// Sizes the click dot from the pointer size, so the dot reads as the same
    /// pointer the system would draw.
    private func applyDotSize() {
        let s = CGFloat(SystemPointerSize.size)
        fitPointerWindow(scale: s)
        let d = max(4, 9 * s)
        let mid = pointerSide / 2
        CATransaction.begin(); CATransaction.setDisableActions(true)
        dot.bounds = CGRect(x: 0, y: 0, width: d, height: d)
        dot.cornerRadius = d / 2
        dot.borderWidth = max(1, 1.5 * s)
        dot.position = CGPoint(x: mid, y: mid)
        CATransaction.commit()
    }

    /// Grows the pointer window with the cursor scale. A 32 pt hand at 10×
    /// does not fit in the original 96 pt window.
    private func fitPointerWindow(scale: CGFloat) {
        let side = max(96, ceil(48 * max(scale, 1)) * 2)
        guard abs(side - pointerSide) > 0.5 else { return }
        pointerSide = side
        dotWin.setContentSize(CGSize(width: side, height: side))
        dotWin.contentView?.setFrameSize(CGSize(width: side, height: side))
    }

    private func slowPoll() {
        if let v = SystemVolume.read() { if let o = volume, abs(o - v) > 0.004 { volumeEvent = v }; volume = v }
        // Scan windows off the main thread so CGWindowListCopyWindowInfo never stalls CADisplayLink.
        let wantLedges = model.windowPerching
        if !wantLedges && !ledges.isEmpty { ledges = [] }
        if !scanInFlight {
            scanInFlight = true
            let dotNum = dotWin.windowNumber
            scanQueue.async { [weak self] in
                let result = WindowPerchScanner.scan(includeLedges: wantLedges, dotWindow: dotNum)
                DispatchQueue.main.async {
                    guard let self else { return }
                    self.menuOpen = result.menuOpen
                    self.ledges = self.model.windowPerching ? result.ledges : []
                    self.pointerCovered = result.covered
                    self.scanInFlight = false
                }
            }
        }
        // When the pet follows the system, the system pointer size is the
        // source of truth, so it is read on every poll.
        //
        // The value that is read goes into its own field. Writing it back
        // into `pointerSize` would count as a change made by the user, and
        // the model would then write the system's own value straight back
        // into the system preferences.
        if model.followSystemPointer {
            let sys = SystemPointerSize.liveScale
            if abs(sys - model.systemPointerSize) > 0.01 {
                model.systemPointerSize = sys
            }
        }
        // The click dot stands in for the pointer, so its size follows the
        // pointer whether the change came from the slider or from the system.
        if abs(SystemPointerSize.size - dotScale) > 0.01 {
            dotScale = SystemPointerSize.size
            applyDotSize()
            // The hand and I-beam images stay at their standard size. The
            // window server scales the real cursor, but this overlay draws
            // those images itself, so a size change has to redraw them.
            glyphSig = ""
        }
        keepPointerOnTop()
        if model.showDot, let c = NSCursor.currentSystem {
            let scale = CGFloat(SystemPointerSize.size)
            let sig = Self.signature(c) + "|\(scale)"
            if sig != glyphSig {
                glyphSig = sig
                CATransaction.begin(); CATransaction.setDisableActions(true)
                if Self.signature(c) == arrowSig { glyph.isHidden = true; dot.isHidden = false }
                else {
                    var r = CGRect(origin: .zero, size: c.image.size)
                    glyph.contents = c.image.cgImage(forProposedRect: &r, context: nil, hints: [.ctm: NSAffineTransform(transform: AffineTransform(scale: 2))])
                    fitPointerWindow(scale: scale)
                    let mid = pointerSide / 2
                    let w = c.image.size.width * scale, h = c.image.size.height * scale
                    // The hotspot is measured from the top of the image, and the
                    // layer is placed so that point stays on the real pointer.
                    glyph.frame = CGRect(x: mid - c.hotSpot.x * scale, y: mid - (c.image.size.height - c.hotSpot.y) * scale, width: w, height: h)
                    glyph.contentsGravity = .resize
                    glyph.isHidden = false; dot.isHidden = true
                }
                CATransaction.commit()
            }
        }
    }

    @objc private func frame(_ l: CADisplayLink) {
        let now = l.timestamp, dt = before == 0 ? 1 / 60.0 : min(0.05, now - before); before = now
        tick += 1; slow += dt
        if slow > 0.35 { slow = 0; if script == nil { slowPoll() } }
        var m: MouseSample
        if let s = script { scriptT += dt; guard let x = s(scriptT) else { NSApp.terminate(nil); return }; m = x } else { m = sample() }

        // The pointer only has to be shown again when the wish to hide it
        // changes; calling show() on every frame was a round trip to the
        // window server sixty times a second for nothing.
        let shouldHide = model.hidePointer && script == nil && !pointerCovered
        if shouldHide != wantPointerHidden {
            wantPointerHidden = shouldHide
            if shouldHide { SystemPointer.hide() } else { SystemPointer.show() }
        } else if shouldHide, tick % 6 == 0 {
            // Something (switching apps, a cursor change) may bring the arrow
            // back while it is meant to be hidden; hide() puts it away again.
            SystemPointer.hide()
        }
        let k = CGFloat(model.size) / 100
        follower.size = k; follower.allowSleep = model.naps
        let wasP = follower.pos
        follower.step(dt, m)
        if script == nil, let c = follower.cue { model.sound(c) }

        // Typing is checked at about 10 Hz rather than every frame; a single
        // missed key is still caught on the next look.
        if tick % 6 == 0 {
            let kc = CGEventSource.counterForEventType(.combinedSessionState, eventType: .keyDown)
            if kc != keys { keys = kc; if model.hideTyping, follower.idle > 0.3 { typingHidden = true } }
        }
        if follower.idle < 0.05 { typingHidden = false }
        fade += ((typingHidden ? 0 : 1) - fade) * CGFloat(1 - exp(-10 * dt))
        win.alphaValue = fade * CGFloat(model.opacity)

        let q = k * follower.shrink
        let sz = CGSize(width: CGFloat(canvasW) * k, height: CGFloat(canvasH) * k)
        let o = CGPoint(x: follower.pos.x - CGFloat(originU.x) * k, y: follower.pos.y - CGFloat(originU.y) * k)
        if q < k * 0.995 {
            let r = follower.shrink
            win.setFrame(CGRect(x: follower.pos.x - CGFloat(originU.x) * q, y: follower.pos.y - CGFloat(originU.y) * q, width: sz.width * r, height: sz.height * r), display: false)
        } else if win.frame.size != sz { win.setFrame(CGRect(origin: o, size: sz), display: false) }
        else if o != win.frame.origin { win.setFrameOrigin(o) }
        cat.render(follower.anim, model.current, bones: model.showBones)

        let showDot = model.showDot && model.hidePointer && !typingHidden && !pointerCovered
        dotWin.alphaValue = showDot ? 1 : 0
        let mid = pointerSide / 2
        dotWin.setFrameOrigin(CGPoint(x: m.p.x - mid, y: m.p.y - mid))
        yarn.step(dt, pointer: m.p, held: m.left, catDrag: false)

        // Keep active rendering at a comfortable rate: 60 fps normally, 30 fps
        // in Low Power Mode or after the pet has settled, and 15 fps once it
        // is asleep. A 120 Hz display gains nothing here because nothing the
        // pet does is fast enough to need it, and the extra frames cost power.
        let lowPower = ProcessInfo.processInfo.isLowPowerModeEnabled
        let reduceMotion = NSWorkspace.shared.accessibilityDisplayShouldReduceMotion
        let quiet = follower.idle > 1.5 && hypot(follower.pos.x - wasP.x, follower.pos.y - wasP.y) < 0.05 && !yarn.moving
        // When the system is asked to reduce motion, the pet settles for a
        // slower cadence instead of keeping the screen busy.
        let want: Float = reduceMotion ? (quiet ? 15 : 30) : (lowPower ? 30 : ((follower.anim.act == .sleep && follower.idle > 25) ? 15 : (quiet ? 30 : 60)))
        if l.preferredFrameRateRange.preferred != want {
            l.preferredFrameRateRange = CAFrameRateRange(minimum: want, maximum: want, preferred: want)
        }
    }

    var windowNumber: Int { win.windowNumber }

    /// Puts the pet and the click dot back above system dialogs.
    ///
    /// This used to reorder both windows on every poll, which is a round trip
    /// to the window server sixty times a second for no reason. The windows
    /// are only reordered when their level changes, when another application
    /// becomes active, or the first time after starting.
    private func keepPointerOnTop(force: Bool = false) {
        let pl = OverlayLevel.pet, dl = OverlayLevel.dot
        if force || !orderedOnTop || topLevel?.pet != pl || topLevel?.dot != dl {
            win.level = NSWindow.Level(pl)
            dotWin.level = NSWindow.Level(dl)
            topLevel = (pl, dl)
        }
        if force || !orderedOnTop {
            win.orderFrontRegardless()
            dotWin.orderFrontRegardless()
            orderedOnTop = true
        }
    }
}

/// A ball of yarn that lives on the screen. Drag it, throw it, or let the cat bump into it.
final class Yarn: NSObject {
    private var win: NSWindow?, view: YarnView?
    private var c = CGPoint.zero, v = CGVector.zero, spin: CGFloat = 0, grabbed = false, lastP = CGPoint.zero
    private let r: CGFloat = 17
    var moving: Bool { win != nil && (grabbed || hypot(v.dx, v.dy) > 3) }
    var present: Bool { win != nil }

    func toss(from p: CGPoint) {
        if win == nil {
            let w = overlayWindow(CGSize(width: 64, height: 64), level: OverlayLevel.yarn); w.ignoresMouseEvents = false
            let y = YarnView(frame: CGRect(x: 0, y: 0, width: 64, height: 64)); y.owner = self
            w.contentView = y; win = w; view = y
        }
        c = CGPoint(x: p.x, y: p.y); v = CGVector(dx: .random(in: 380...620) * (Bool.random() ? 1 : -1), dy: .random(in: -300...300))
        win?.orderFrontRegardless(); place()
    }
    func remove() { win?.orderOut(nil); win = nil; view = nil }
    func grab() { grabbed = true; v = .zero }
    private func place() { win?.setFrameOrigin(CGPoint(x: c.x - 32, y: c.y - 32)) }

    func step(_ dt: Double, pointer p: CGPoint, held: Bool, catDrag: Bool) {
        guard win != nil else { return }
        let d = CGFloat(dt), pv = CGVector(dx: (p.x - lastP.x) / d, dy: (p.y - lastP.y) / d); lastP = p
        if grabbed {
            if held {
                v.dx += (pv.dx - v.dx) * 0.35; v.dy += (pv.dy - v.dy) * 0.35
                spin -= (p.x - c.x) / r; c = p
            } else { grabbed = false; let s = hypot(v.dx, v.dy); if s > 1600 { v.dx *= 1600 / s; v.dy *= 1600 / s } }
        } else {
            let ox = c.x - p.x, oy = c.y - p.y, dd = hypot(ox, oy), sp = hypot(pv.dx, pv.dy)
            if !held, dd < r + 4, sp > 420 { let n = max(dd, 1), push = min(700, sp * 0.45); v = CGVector(dx: ox / n * push * 0.4 + pv.dx / sp * push, dy: oy / n * push * 0.4 + pv.dy / sp * push) }
            c.x += v.dx * d; c.y += v.dy * d; spin -= v.dx * d / r
            let f = CGFloat(exp(-1.5 * dt)); v.dx *= f; v.dy *= f
            if hypot(v.dx, v.dy) < 3 { v = .zero }
            let scr = (NSScreen.screens.first { $0.frame.contains(c) } ?? NSScreen.screens.min { a, b in hypot(a.frame.midX - c.x, a.frame.midY - c.y) < hypot(b.frame.midX - c.x, b.frame.midY - c.y) })?.visibleFrame ?? .zero
            let b = scr.insetBy(dx: r, dy: r)
            if c.x < b.minX { c.x = b.minX; v.dx = abs(v.dx) * 0.7 }; if c.x > b.maxX { c.x = b.maxX; v.dx = -abs(v.dx) * 0.7 }
            if c.y < b.minY { c.y = b.minY; v.dy = abs(v.dy) * 0.7 }; if c.y > b.maxY { c.y = b.maxY; v.dy = -abs(v.dy) * 0.7 }
        }
        if moving { place(); view?.spin = spin; view?.needsDisplay = true }
    }
}

final class YarnView: NSView {
    weak var owner: Yarn?
    var spin: CGFloat = 0
    override func acceptsFirstMouse(for e: NSEvent?) -> Bool { true }
    override func hitTest(_ p: NSPoint) -> NSView? { hypot(p.x - 32, p.y - 32) < 20 ? self : nil }
    override func mouseDown(with e: NSEvent) { owner?.grab() }
    override func rightMouseDown(with e: NSEvent) { owner?.remove() }
    override func draw(_ d: NSRect) {
        let c = NSGraphicsContext.current!.cgContext, r: CGFloat = 16, gold = NSColor(hex: Palette.Semantic.yarn).cgColor, dark = NSColor(hex: Palette.Semantic.yarnShade).cgColor
        c.setFillColor(NSColor(white: 0, alpha: 0.14).cgColor); c.fillEllipse(in: CGRect(x: 20, y: 11, width: 34, height: 11))
        let tail = CGMutablePath(); tail.move(to: CGPoint(x: 38, y: 18)); tail.addCurve(to: CGPoint(x: 61, y: 15), control1: CGPoint(x: 48, y: 8), control2: CGPoint(x: 52, y: 22))
        c.setLineCap(.round)
        c.addPath(tail); c.setStrokeColor(.white); c.setLineWidth(4.6); c.strokePath()
        c.setFillColor(.white); c.fillEllipse(in: CGRect(x: 32 - r - 1.8, y: 32 - r - 1.8, width: 2 * r + 3.6, height: 2 * r + 3.6))
        c.addPath(tail); c.setStrokeColor(gold); c.setLineWidth(2); c.strokePath()
        c.translateBy(x: 32, y: 32); c.rotate(by: spin)
        c.addEllipse(in: CGRect(x: -r, y: -r, width: 2 * r, height: 2 * r)); c.clip(); c.setFillColor(gold); c.fill(CGRect(x: -r, y: -r, width: 2 * r, height: 2 * r))
        c.setStrokeColor(dark); c.setLineWidth(1.1)
        for (g, n) in [(0.5, 5), (-1.0, 4), (2.2, 4)] as [(CGFloat, Int)] {
            c.saveGState(); c.rotate(by: g)
            for i in 0..<n { let y = 3 + CGFloat(i) * 3.2; c.move(to: CGPoint(x: -r, y: y - 5)); c.addQuadCurve(to: CGPoint(x: r * 0.7, y: y - 3), control: CGPoint(x: 0, y: y + 7)); c.strokePath() }
            c.restoreGState()
        }
    }
}
