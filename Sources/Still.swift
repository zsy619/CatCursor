import AppKit
import UniformTypeIdentifiers

/// Still pictures: gallery thumbnails, app icon, menu bar icon, 24-frame sprite sheets, test sheets.
enum Still {
    static func image(_ s: Style, act: Act = .idle, t: Float = 0, heading: Float = -2.3, scale: CGFloat = 2, crop: CGRect = CGRect(x: 0, y: 0, width: 240, height: 220), shadow: Float = 1, bones: Bool = false, tweak: ((inout Pose) -> Void)? = nil) -> CGImage? {
        let w = Int(crop.width * scale), h = Int(crop.height * scale)
        guard let c = CGContext(data: nil, width: w, height: h, bitsPerComponent: 8, bytesPerRow: 0, space: CGColorSpace(name: CGColorSpace.sRGB)!, bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue) else { return nil }
        let a = Animator(); a.heading = heading
        a.isFish = s.animal.isFish
        a.isShark = s.animal.isShark
        a.isDolphin = s.animal == .dolphin
        a.isSeal = s.animal.isSeal
        a.isTurtle = s.animal == .turtle
        a.isBird = s.animal.isBird
        a.birdIsGoose = s.animal == .goose
        a.birdIsPenguin = s.animal == .penguin
        a.birdIsOwl = s.animal == .owl
        a.isCrab = s.animal.isCrab
        a.isFrog = s.animal.isFrog
        a.isSquirrel = s.animal.isSquirrel
        a.isGiraffe = s.animal.isGiraffe
        if !s.animal.isBespoke {
            a.isCatalog = true
            a.catalogGait = s.animal.profile.gait
            a.catalogAspect = s.animal.profile.aspect
            a.catalogProfile = s.animal.profile
        }
        if act == .walk { a.gait = 1.6 } else if act == .run { a.gait = 2.6 }
        a.play(act); a.seek(t)
        c.scaleBy(x: scale, y: scale); c.translateBy(x: -crop.minX, y: -crop.minY)
        if s.animal == .picture {
            guard let g = Sticker.image(s) else { return nil }
            c.draw(g, in: CGRect(x: 120 - 60, y: 46, width: 120, height: 120))
            return c.makeImage()
        }
        var p = a.pose; tweak?(&p)
        let f = buildRig(p, style: s, heading: heading + a.spin, eyes: a.eyes, spinner: act == .loading ? frac(t) : -1, time: t, shadow: shadow, bones: bones, speed: a.speed, gait: a.gait, phase: a.phase)
        if let g = Renderer.shared.image(f, crop: crop, scale: scale) { c.draw(g, in: crop) }
        Effects.draw(c, a, f, s, bones: bones)
        return c.makeImage()
    }

    /// Generates an array of evenly-spaced transparent frames for the 24-frame Sprite Sheet preview.
    static func frames(_ s: Style, act: Act, heading: Float = -2.3, count: Int = 24, scale: CGFloat = 0.75, bones: Bool = false) -> [CGImage] {
        let dur = act.cycleDuration
        var out: [CGImage] = []
        out.reserveCapacity(count)
        for i in 0..<count {
            let t = dur * Float(i) / Float(max(1, count))
            if let img = image(s, act: act, t: t, heading: heading, scale: scale, bones: bones) {
                out.append(img)
            }
        }
        return out
    }

    /// Composes a transparent 24-frame PNG sprite sheet (6 columns × 4 rows).
    static func spriteSheet(_ s: Style, act: Act, heading: Float = -2.3, count: Int = 24, cols: Int = 6, cellW: Int = 240, cellH: Int = 220, bones: Bool = false) -> CGImage? {
        let rows = (count + cols - 1) / cols
        let W = cols * cellW, H = rows * cellH
        guard let c = CGContext(data: nil, width: W, height: H, bitsPerComponent: 8, bytesPerRow: 0, space: CGColorSpace(name: CGColorSpace.sRGB)!, bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue) else { return nil }
        let dur = act.cycleDuration
        for i in 0..<count {
            let t = dur * Float(i) / Float(max(1, count))
            guard let frame = image(s, act: act, t: t, heading: heading, scale: 1.5, bones: bones) else { continue }
            let col = i % cols, row = i / cols
            let rect = CGRect(x: col * cellW, y: H - (row + 1) * cellH, width: cellW, height: cellH)
            c.draw(frame, in: rect)
        }
        return c.makeImage()
    }

    /// Asks where to save a 24-frame sprite sheet. Rendering happens after this returns,
    /// so the caller can keep the window responsive while the frames are drawn.
    @MainActor
    static func chooseSpriteSheetURL(_ s: Style, act: Act) -> URL? {
        let panel = NSSavePanel()
        panel.allowedContentTypes = [.png]
        panel.canCreateDirectories = true
        let safeName = s.name.replacingOccurrences(of: " ", with: "-")
        panel.nameFieldStringValue = "CatCursor-\(safeName)-\(act.rawValue)-24f.png"
        panel.title = "导出 24 帧透明 PNG 精灵图"
        guard panel.runModal() == .OK else { return nil }
        return panel.url
    }

    /// Writes a 24-frame transparent PNG sprite sheet to `url`.
    static func writeSpriteSheet(_ s: Style, act: Act, heading: Float, bones: Bool, to url: URL) -> Bool {
        guard let sheetImg = spriteSheet(s, act: act, heading: heading, count: 24, cols: 6, cellW: 240, cellH: 220, bones: bones) else { return false }
        png(sheetImg, url.path)
        return FileManager.default.fileExists(atPath: url.path)
    }

    /// Just the head, for icons.
    static func head(_ s: Style, px: CGFloat) -> CGImage? {
        if s.animal == .picture { return Sticker.image(s) }
        let tall: CGFloat = s.animal == .bunny ? 106 : 78, side = tall
        return image(s, act: .sit, heading: -1.75, scale: px / side, crop: CGRect(x: 120 - side / 2, y: 58 + 34, width: side, height: side), shadow: 0) { $0.headPitch = 0.3; $0.headRoll = 0.1; $0.eyeOpen = 1; $0.earBack = 0 }
    }

    static func appIcon(_ s: Style, px: Int) -> CGImage? {
        guard let c = CGContext(data: nil, width: px, height: px, bitsPerComponent: 8, bytesPerRow: 0, space: CGColorSpace(name: CGColorSpace.sRGB)!, bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue) else { return nil }
        let S = CGFloat(px) / 1024; c.scaleBy(x: S, y: S); c.interpolationQuality = .high
        let r = CGRect(x: 100, y: 100, width: 824, height: 824), path = CGPath(roundedRect: r, cornerWidth: 186, cornerHeight: 186, transform: nil)
        c.saveGState(); c.setShadow(offset: CGSize(width: 0, height: -10 * S), blur: 24 * S, color: NSColor(white: 0, alpha: 0.3).cgColor); c.addPath(path); c.setFillColor(NSColor(hex: "E5B437").cgColor); c.fillPath(); c.restoreGState()
        c.addPath(path); c.clip()
        let g = CGGradient(colorsSpace: nil, colors: [NSColor(hex: "F3CB57").cgColor, NSColor(hex: "DDA526").cgColor] as CFArray, locations: nil)!
        c.drawLinearGradient(g, start: CGPoint(x: 0, y: 924), end: CGPoint(x: 0, y: 100), options: [])
        if s.animal == .picture { if let i = Sticker.image(s) { c.draw(i, in: r.insetBy(dx: 110, dy: 110)) } }
        else {
            let side: CGFloat = s.animal == .bunny ? 132 : 95
            if let i = image(s, act: .sit, heading: -1.85, scale: 824 * S / side * 1, crop: CGRect(x: 120 - side / 2, y: 58 + 22, width: side, height: side), shadow: 0, tweak: { $0.headRoll = 0.1; $0.headPitch = 0.3; $0.tailSide = 0; $0.tailUp = 0; $0.eyeOpen = 1; $0.earBack = 0 }) { c.draw(i, in: r) }
        }
        return c.makeImage()
    }

    /// Debug picture of one built-in character, large and centred (--char id out.png).
    static func char(_ id: String, _ path: String) {
        guard let s = Style.builtins.first(where: { $0.id == id }) else { print("no such character: \(id)"); return }
        guard let i = image(s, act: .idle, t: 0.3, heading: -2.3, scale: 2, crop: CGRect(x: 20, y: 4, width: 200, height: 212)) else {
            print("render failed for \(id)"); return
        }
        png(i, path)
        print("wrote \(path)")
    }

    /// A character seen from four angles, so the shape can be checked from
    /// every side (--views id out.png).
    static func views(_ id: String, _ path: String) {
        guard let s = Style.builtins.first(where: { $0.id == id }) else { print("no such character: \(id)"); return }
        let cw = 240, ch = 220, cols = 4
        guard let c = CGContext(data: nil, width: cw * cols, height: ch, bitsPerComponent: 8, bytesPerRow: 0, space: CGColorSpace(name: CGColorSpace.sRGB)!, bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue) else { return }
        c.setFillColor(NSColor(hex: "E8E8E8").cgColor); c.fill(CGRect(x: 0, y: 0, width: cw * cols, height: ch))
        let views: [(Act, Float, Float)] = [(.idle, 0.3, -2.3), (.sit, 0.5, -1.2), (.walk, 0.2, 3.0), (.idle, 0.3, -0.2)]
        for (k, v) in views.enumerated() {
            if let i = image(s, act: v.0, t: v.1, heading: v.2, scale: 1) { c.draw(i, in: CGRect(x: k * cw, y: 0, width: cw, height: ch)) }
        }
        if let i = c.makeImage() { png(i, path) }
        print("wrote \(path)")
    }

    /// The gallery thumbnail of one character, rendered exactly as the studio
    /// shows it (--thumb id out.png). Used to check the framing.
    static func thumb(_ id: String, _ path: String) {
        guard let s = Style.builtins.first(where: { $0.id == id }) else { print("no such character: \(id)"); return }
        guard let i = image(s, heading: -2.2, scale: 1.4, crop: FramingCheck.crop(s)) else { print("render failed"); return }
        png(i, path)
        print("wrote \(path)")
    }

    /// Debug contact sheet of every built-in character, four views each (--chars out.png).
    static func chars(_ path: String) {
        let list = Style.builtins.filter { $0.animal != .picture }
        let cw = 240, ch = 220, cols = 4
        let W = cw * cols, H = ch * list.count
        guard let c = CGContext(data: nil, width: W, height: H, bitsPerComponent: 8, bytesPerRow: 0, space: CGColorSpace(name: CGColorSpace.sRGB)!, bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue) else { return }
        c.setFillColor(NSColor(hex: "E8E8E8").cgColor); c.fill(CGRect(x: 0, y: 0, width: W, height: H))
        let views: [(Act, Float, Float)] = [(.idle, 0.3, -2.3), (.sit, 0.5, -1.2), (.walk, 0.2, 3.0), (.idle, 0.3, -0.2)]
        for (r, s) in list.enumerated() {
            for (k, v) in views.enumerated() {
                if let i = image(s, act: v.0, t: v.1, heading: v.2, scale: 1) { c.draw(i, in: CGRect(x: k * cw, y: H - (r + 1) * ch, width: cw, height: ch)) }
            }
        }
        if let i = c.makeImage() { png(i, path) }
    }

    static func png(_ i: CGImage, _ path: String) { try? NSBitmapImageRep(cgImage: i).representation(using: .png, properties: [:])?.write(to: URL(fileURLWithPath: path)) }

    static func sheet(_ path: String) {
        let acts: [(Act, [Float])] = [(.idle, [0, 0.6, 1.2, 1.7]), (.walk, [0, 0.15, 0.3, 0.45]), (.run, [0, 0.1, 0.2, 0.3]), (.sit, [0, 0.8, 1.6, 2.4]), (.loading, [0, 0.4, 0.9, 1.3]), (.sleep, [0.6, 1.5, 2.4, 3.3]),
            (.leftPaw, [0.03, 0.12, 0.2, 0.4]), (.rightPaw, [0.03, 0.12, 0.2, 0.4]), (.bothPaws, [0.03, 0.12, 0.2, 0.4]), (.fall, [0.2, 0.5, 1.4, 2.4]), (.purr, [0.2, 0.7, 1.0, 1.5]), (.stretch, [0.1, 0.3, 0.6, 1.0]),
            (.meow, [0.08, 0.3, 0.6, 1.0]), (.roll, [0, 0.3, 0.7, 1.0]), (.drag, [0, 0.2, 0.4, 0.6]), (.wake, [0.05, 0.3, 0.5, 0.8])]
        let cw = 200, chh = 184, W = cw * 8 , H = chh * 13
        guard let c = CGContext(data: nil, width: W, height: H, bitsPerComponent: 8, bytesPerRow: 0, space: CGColorSpace(name: CGColorSpace.sRGB)!, bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue) else { return }
        c.setFillColor(NSColor(hex: "E8E8E8").cgColor); c.fill(CGRect(x: 0, y: 0, width: W, height: H))
        func put(_ i: CGImage?, _ col: Int, _ row: Int) { if let i { c.draw(i, in: CGRect(x: col * cw, y: H - (row + 1) * chh, width: cw, height: chh)) } }
        for (n, a) in acts.enumerated() { for (k, t) in a.1.enumerated() { put(image(Style.builtins[0], act: a.0, t: t, scale: 1), (n % 2) * 4 + k, n / 2) } }
        for k in 0..<8 { put(image(Style.builtins[0], act: .walk, t: 0.2, heading: Float(k) * .pi / 4, scale: 1), k, 8) }
        for k in 0..<8 { put(image(Style.builtins[1], act: .walk, t: 0.2, heading: Float(k) * .pi / 4, scale: 1), k, 9) }
        for (k, s) in Style.builtins.enumerated() { put(image(s, act: k < 8 ? .idle : .sit, scale: 1), k % 8, 10 + k / 8) }
        for k in 0..<4 { put(image(Style.builtins[k + 6], act: .walk, t: 0.2, heading: -0.6, scale: 1), 4 + k, 11) }
        for k in 0..<8 { put(image(Style.builtins[k + 2 > 10 ? k : k + 2], act: [.sit, .sleep, .meow, .run][k % 4], t: 1 * (k % 4 == 2 ? 0.3 : 1.5), scale: 1, bones: k == 7), k, 12) }
        if let i = c.makeImage() { png(i, path) }
    }
}

/// "Picture" characters: an emoji or the user's own image with a sticker edge.
enum Sticker {
    /// The cache is shared by the main thread (the overlay) and the background
    /// queue that pre-warms thumbnails, so it is guarded. Clearing the whole
    /// cache whenever it got large also meant redrawing every sticker again;
    /// the oldest entry is dropped instead.
    private static let lock = NSLock()
    private static var cache: [String: CGImage] = [:]
    private static var order: [String] = []
    private static let limit = 64

    static func image(_ s: Style) -> CGImage? {
        let key = "\(s.emoji)|\(s.imageFile ?? "")|\(s.outline)|\(s.outlineWidth)"
        lock.lock()
        let hit = cache[key]
        lock.unlock()
        if let i = hit { return i }
        let N = 360, c = { CGContext(data: nil, width: N, height: N, bitsPerComponent: 8, bytesPerRow: 0, space: CGColorSpace(name: CGColorSpace.sRGB)!, bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue)! }
        let base = c(), box = CGRect(x: 30, y: 30, width: 300, height: 300)
        base.interpolationQuality = .high
        if let f = s.imageFile, let n = NSImage(contentsOf: Store.folder.appendingPathComponent(f)), let g = n.cgImage(forProposedRect: nil, context: nil, hints: nil) {
            let k = min(box.width / CGFloat(g.width), box.height / CGFloat(g.height)), w = CGFloat(g.width) * k, h = CGFloat(g.height) * k
            base.draw(g, in: CGRect(x: 180 - w / 2, y: 30, width: w, height: h))
        } else {
            NSGraphicsContext.current = NSGraphicsContext(cgContext: base, flipped: false)
            let a = NSAttributedString(string: s.emoji.isEmpty ? "🐾" : s.emoji, attributes: [.font: NSFont.systemFont(ofSize: 230)]), z = a.size()
            a.draw(at: CGPoint(x: 180 - z.width / 2, y: 180 - z.height / 2))
            NSGraphicsContext.current = nil
        }
        guard let art = base.makeImage() else { return nil }
        let mask = c(); mask.draw(art, in: CGRect(x: 0, y: 0, width: N, height: N)); mask.setBlendMode(.sourceIn); mask.setFillColor(NSColor(hex: s.outline).cgColor); mask.fill(CGRect(x: 0, y: 0, width: N, height: N))
        let out = c()
        if let m = mask.makeImage() { for i in 0..<32 { let g = CGFloat(i) / 32 * 2 * .pi, r = 10 * CGFloat(s.outlineWidth); out.draw(m, in: CGRect(x: cos(g) * r, y: sin(g) * r, width: CGFloat(N), height: CGFloat(N))) } }
        out.draw(art, in: CGRect(x: 0, y: 0, width: N, height: N))
        let r = out.makeImage()
        lock.lock()
        if cache[key] == nil {
            order.append(key)
            if order.count > limit { cache.removeValue(forKey: order.removeFirst()) }
            cache[key] = r
        } else {
            cache[key] = r
        }
        lock.unlock()
        return r
    }
}

enum Store {
    static let folder: URL = {
        if let t = ProcessInfo.processInfo.environment["CATCURSOR_DIR"] { return URL(fileURLWithPath: t) }
        var u = FileManager.default.urls(for: .applicationSupportDirectory, in: .userDomainMask)[0].appendingPathComponent("Cat Cursor")
        try? FileManager.default.createDirectory(at: u, withIntermediateDirectories: true)
        // The folder holds pictures the user picked as stickers, which can be
        // personal photos. They are not things to copy into a backup.
        var values = URLResourceValues(); values.isExcludedFromBackup = true
        try? u.setResourceValues(values)
        return u
    }()
}
