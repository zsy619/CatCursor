import AppKit

/// Hand-drawn extras around the character: speech bubble, Zzz, hearts, stars, dust, dizzy puddle, tap marks, and bone rig overlay.
enum Effects {
    static func active(_ a: Animator) -> Bool {
        switch a.act {
        case .leftPaw, .rightPaw, .bothPaws, .sleep, .meow, .purr, .fall, .dig, .shakeGently, .shakeHard, .scrollStretch:
            return true
        default:
            return false
        }
    }

    static func draw(_ c: CGContext, _ a: Animator, _ f: RigFrame, _ s: Style, bones: Bool = false) {
        let t = CGFloat(a.t), T = CGFloat(a.time)
        let head = CGPoint(x: CGFloat(f.head.x), y: CGFloat(f.head.y)), top = CGFloat(f.earTop.y)
        let accent = NSColor(hex: s.accent), white = NSColor(hex: "FAFAF7")
        c.setLineCap(.round); c.setLineJoin(.round)

        switch a.act {
        case .leftPaw, .rightPaw, .bothPaws:
            let k = (t - 0.09) / 0.3
            guard k > 0, k < 1 else { break }
            let p = CGPoint(x: CGFloat(f.paw.x), y: CGFloat(f.paw.y)), dir = CGFloat(a.heading)
            let base = atan2(sin(dir) * 0.42, cos(dir))
            for i in -2...2 {
                let g = base + CGFloat(i) * 0.5, r0 = 9 + 7 * k, r1 = r0 + 7 * (1 - k * 0.6)
                let u = CGPoint(x: cos(g), y: sin(g) * 0.75)
                line(c, [CGPoint(x: p.x + u.x * r0, y: p.y + u.y * r0), CGPoint(x: p.x + u.x * r1, y: p.y + u.y * r1)], NSColor(white: 0.1, alpha: 1 - k), 1.7, halo: white.withAlphaComponent(0.8 * (1 - k)))
            }
        case .sleep where t > 1.2:
            for i in 0..<3 {
                let k = ((t - 1.2) / 2.7 + CGFloat(i) / 3).truncatingRemainder(dividingBy: 1)
                text(c, "Z", at: CGPoint(x: head.x + 12 + 17 * k + sin(k * 7) * 2, y: top + 2 + 36 * k), size: 9 + 9 * k, color: NSColor(white: 0.15, alpha: min(1, k * 6) * (1 - k)), halo: white, tilt: 0.15)
            }
        case .meow:
            let pop = min(1, t / 0.13), out = max(0, (t - 0.88) / 0.22), k = (pop < 1 ? pop * 1.12 : 1) * (1 - out * 0.35)
            let size = (0.62 + 0.5 * CGFloat(a.loudness)) * k, alpha = 1 - out
            guard size > 0.05 else { break }
            c.saveGState(); c.setAlpha(alpha)
            let left: CGFloat = cos(CGFloat(a.heading)) > 0.2 ? 1 : -1
            let font = bubbleFont(23), w = max(60, (s.word as NSString).size(withAttributes: [.font: font]).width + 28)
            let half = w / 2 * size
            let cx = min(max(head.x + left * 26, half + 4), CGFloat(canvasW) - half - 4), cy = min(top + 24, CGFloat(canvasH) - 21)
            c.translateBy(x: cx, y: cy); c.scaleBy(x: size, y: size)
            for (x, y, r) in [(-left * 14, -24.0, 4.2), (-left * 18, -32.0, 2.6)] as [(CGFloat, CGFloat, CGFloat)] { oval(c, CGRect(x: x - r, y: y - r * 0.85, width: 2 * r, height: 1.7 * r), 2) }
            let wob = sin(t * 18) * 0.02
            c.rotate(by: wob + 0.02)
            oval(c, CGRect(x: -w / 2, y: -17, width: w, height: 34), 3)
            text(c, s.word, at: .zero, size: 23, color: NSColor(white: 0.04, alpha: 1), halo: nil, tilt: 0.03)
            c.restoreGState()
        case .purr:
            for i in 0..<4 {
                let k = t / 1.5 - CGFloat(i) * 0.16
                guard k > 0, k < 1 else { continue }
                let side: CGFloat = i % 2 == 0 ? 1 : -1
                heart(c, CGPoint(x: head.x + side * (17 + CGFloat(i) * 4) + sin(k * 8) * 2, y: top - 8 + 34 * k), 5.5 + CGFloat(i % 3) * 1.6, accent.withAlphaComponent(1 - k * k), white.withAlphaComponent(1 - k * k))
            }
            let v = sin(t * 45) * 1
            for side in [CGFloat(-1), 1] { for (i, r) in [CGFloat(46), 51].enumerated() {
                let q = CGMutablePath(), x = 120 + side * (r + v)
                q.move(to: CGPoint(x: x, y: 82)); q.addQuadCurve(to: CGPoint(x: x, y: 104), control: CGPoint(x: x + side * 5, y: 93))
                c.addPath(q); c.setStrokeColor(NSColor(white: 0.45, alpha: i == 0 ? 0.75 : 0.35).cgColor); c.setLineWidth(1.6); c.strokePath()
            } }
        case .fall where t > 0.8:
            let fade = min(1, (t - 0.8) * 5) * min(1, max(0, (2.6 - t) * 4))
            for i in 0..<5 {
                let g = CGFloat(i) / 5 * 2 * .pi + t * 4
                star(c, CGPoint(x: head.x + cos(g) * 23, y: head.y + 27 + sin(g) * 7), 4.2 + sin(g) * -1, accent.withAlphaComponent(fade), white.withAlphaComponent(fade))
            }
        case .dig:
            let p = CGPoint(x: CGFloat(f.paw.x), y: CGFloat(f.paw.y))
            let dir: CGFloat = cos(CGFloat(a.heading)) >= 0 ? -1 : 1
            for i in 0..<5 {
                let k = (T * 1.9 + CGFloat(i) * 0.21).truncatingRemainder(dividingBy: 1)
                let r = 3.2 + 5.2 * k
                let ox = p.x + dir * (6 + 24 * k) + sin(k * 9 + CGFloat(i)) * 4
                let oy = p.y + 3 + 22 * k - 10 * k * k
                let col = NSColor(hex: "C8B69E").withAlphaComponent((1 - k) * 0.85)
                c.setFillColor(col.cgColor)
                c.fillEllipse(in: CGRect(x: ox - r, y: oy - r, width: 2 * r, height: 2 * r))
                c.setStrokeColor(white.withAlphaComponent((1 - k) * 0.6).cgColor)
                c.setLineWidth(1.0)
                c.strokeEllipse(in: CGRect(x: ox - r, y: oy - r, width: 2 * r, height: 2 * r))
            }
        case .shakeGently:
            let v = sin(T * 18) * 2.0
            for side in [CGFloat(-1), 1] {
                let q = CGMutablePath(), x = head.x + side * (28 + abs(v))
                q.move(to: CGPoint(x: x, y: head.y - 8))
                q.addQuadCurve(to: CGPoint(x: x, y: head.y + 12), control: CGPoint(x: x + side * 6, y: head.y + 2))
                c.addPath(q); c.setStrokeColor(accent.withAlphaComponent(0.75).cgColor); c.setLineWidth(1.8); c.strokePath()
            }
        case .shakeHard:
            let puddleK = min(1, max(0, (t - 0.35) / 0.4)) * min(1, max(0, (2.4 - t) * 3))
            if puddleK > 0.02 {
                let pr = CGRect(x: 120 - 44 * puddleK, y: 46 - 9 * puddleK, width: 88 * puddleK, height: 18 * puddleK)
                c.setFillColor(NSColor(hex: "7BC6E8").withAlphaComponent(0.32 * puddleK).cgColor)
                c.fillEllipse(in: pr)
                c.setStrokeColor(NSColor(hex: "4FA6D4").withAlphaComponent(0.55 * puddleK).cgColor)
                c.setLineWidth(1.4)
                c.strokeEllipse(in: pr)
            }
            let fade = min(1, t * 4) * min(1, max(0, (2.4 - t) * 3.5))
            for i in 0..<4 {
                let g = CGFloat(i) / 4 * 2 * .pi + T * 5.2
                star(c, CGPoint(x: head.x + cos(g) * 25, y: top + 12 + sin(g) * 7), 4.0, accent.withAlphaComponent(fade), white.withAlphaComponent(fade))
            }
        case .scrollStretch:
            let w = abs(sin(T * 5.0))
            for side in [CGFloat(-1), 1] {
                let x = 120 + side * (42 + w * 10)
                line(c, [CGPoint(x: x, y: 74), CGPoint(x: x + side * 12, y: 74)], NSColor(white: 0.25, alpha: 0.55 * w), 1.6, halo: white.withAlphaComponent(0.5 * w))
                line(c, [CGPoint(x: x, y: 92), CGPoint(x: x + side * 15, y: 92)], NSColor(white: 0.25, alpha: 0.55 * w), 1.6, halo: white.withAlphaComponent(0.5 * w))
            }
        default: break
        }

        // Show Bones: dashed bone chains + Red (spine), Blue (limbs), Yellow (tips/ears/tail tip).
        if bones {
            let spineRed = NSColor(hex: Palette.Semantic.spine)
            let limbBlue = NSColor(hex: Palette.Semantic.limb)
            let tipYellow = NSColor(hex: Palette.Semantic.tip)

            for (i, b) in f.bones.enumerated() {
                let pts = b.map { CGPoint(x: CGFloat($0.x), y: CGFloat($0.y)) }
                guard !pts.isEmpty else { continue }
                let chainColor: NSColor
                if i == 5 { chainColor = spineRed }
                else if i >= 6 { chainColor = tipYellow }
                else { chainColor = limbBlue }

                c.saveGState()
                c.setLineDash(phase: 0, lengths: [3.8, 2.4])
                line(c, pts, chainColor, 1.5, halo: NSColor(white: 1, alpha: 0.55))
                c.restoreGState()

                for (j, p) in pts.enumerated() {
                    let isTip = (j == pts.count - 1) && (i <= 4 || i >= 6)
                    let jointColor: NSColor = isTip ? tipYellow : (i == 5 ? spineRed : (i >= 6 ? tipYellow : limbBlue))
                    let r: CGFloat = isTip ? 2.5 : (i == 5 ? 2.6 : 2.2)
                    c.setFillColor(jointColor.cgColor)
                    c.fillEllipse(in: CGRect(x: p.x - r, y: p.y - r, width: 2 * r, height: 2 * r))
                    c.setStrokeColor(NSColor.white.cgColor)
                    c.setLineWidth(0.9)
                    c.strokeEllipse(in: CGRect(x: p.x - r, y: p.y - r, width: 2 * r, height: 2 * r))
                }
            }
        }
    }

    private static func line(_ c: CGContext, _ p: [CGPoint], _ col: NSColor, _ w: CGFloat, halo: NSColor?) {
        if let halo { c.addLines(between: p); c.setLineWidth(w + 2.2); c.setStrokeColor(halo.cgColor); c.strokePath() }
        c.addLines(between: p); c.setLineWidth(w); c.setStrokeColor(col.cgColor); c.strokePath()
    }
    private static func oval(_ c: CGContext, _ r: CGRect, _ w: CGFloat) {
        c.setFillColor(.white); c.fillEllipse(in: r); c.setStrokeColor(NSColor(white: 0.04, alpha: 1).cgColor); c.setLineWidth(w); c.strokeEllipse(in: r)
        if r.width > 30 { c.setLineWidth(w * 0.55); c.strokeEllipse(in: r.insetBy(dx: -0.6, dy: 1).offsetBy(dx: 1.1, dy: -0.8)) }
    }
    static func bubbleFont(_ s: CGFloat) -> NSFont { NSFont(name: "ChalkboardSE-Bold", size: s) ?? .systemFont(ofSize: s, weight: .black) }
    private static func text(_ c: CGContext, _ s: String, at p: CGPoint, size: CGFloat, color: NSColor, halo: NSColor?, tilt: CGFloat) {
        let font = bubbleFont(size)
        c.saveGState(); c.translateBy(x: p.x, y: p.y); c.rotate(by: tilt)
        let old = NSGraphicsContext.current; NSGraphicsContext.current = NSGraphicsContext(cgContext: c, flipped: false)
        let a = NSAttributedString(string: s, attributes: [.font: font, .foregroundColor: color]), z = a.size(), at = CGPoint(x: -z.width / 2, y: -z.height / 2)
        if let halo { NSAttributedString(string: s, attributes: [.font: font, .strokeColor: halo.withAlphaComponent(color.alphaComponent * 0.9), .strokeWidth: 22]).draw(at: at) }
        a.draw(at: at)
        NSGraphicsContext.current = old; c.restoreGState()
    }
    private static func shape(_ c: CGContext, _ p: CGPath, _ col: NSColor, _ halo: NSColor) {
        c.addPath(p); c.setStrokeColor(halo.cgColor); c.setLineWidth(2.4); c.strokePath(); c.addPath(p); c.setFillColor(col.cgColor); c.fillPath()
    }
    private static func heart(_ c: CGContext, _ o: CGPoint, _ r: CGFloat, _ col: NSColor, _ halo: NSColor) {
        let p = CGMutablePath(); func q(_ x: CGFloat, _ y: CGFloat) -> CGPoint { CGPoint(x: o.x + x * r, y: o.y + y * r) }
        p.move(to: q(0, -0.9)); p.addCurve(to: q(0, 0.5), control1: q(-1.5, 0.1), control2: q(-0.8, 1.25)); p.addCurve(to: q(0, -0.9), control1: q(0.8, 1.25), control2: q(1.5, 0.1)); p.closeSubpath()
        shape(c, p, col, halo)
    }
    private static func star(_ c: CGContext, _ o: CGPoint, _ r: CGFloat, _ col: NSColor, _ halo: NSColor) {
        let p = CGMutablePath()
        for i in 0..<10 { let g = CGFloat(i) / 10 * 2 * .pi + .pi / 2, k = i % 2 == 0 ? r : r * 0.48, q = CGPoint(x: o.x + cos(g) * k, y: o.y + sin(g) * k); i == 0 ? p.move(to: q) : p.addLine(to: q) }
        p.closeSubpath(); shape(c, p, col, halo)
    }
}
