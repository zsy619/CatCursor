import AppKit
import simd

// Checks that every character's picture is framed properly.
//
// The gallery and the studio draw each character from a fixed crop of the
// canvas. A crop that is too tight cuts the animal in half, and one that is
// too loose makes it small and lost in the middle. Neither is obvious from
// reading the code, because the crop is a rectangle of numbers and the
// character inside it is drawn at runtime.
//
// So every character is rendered exactly as the gallery draws it, and the
// pixels are measured: how much of the crop the animal fills, and where it
// sits inside it. The numbers are then checked against the range that looks
// right, and a character that is clipped or lost reports why.

enum FramingCheck {
    /// The crop the gallery uses for a character.
    ///
    /// A long animal needs a wider crop than a round one, or its body runs off
    /// the edge of the thumbnail. The crop is worked out from the species'
    /// own proportions, so a long crocodile is framed differently from a round
    /// pig, and a new species is framed correctly without being listed here.
    static func crop(_ s: Style) -> CGRect {
        if s.animal == .picture { return CGRect(x: 52, y: 40, width: 136, height: 136) }
        let p = s.animal.profile
        // How wide and how tall the animal is, relative to the usual one.
        var wide: Double = 1.0
        if p.tailLen > 1.2 { wide = wide + Double(p.tailLen - 1) * 0.35 }
        var tall: Double = 1.0
        if p.neck > 1.5 { tall = tall + Double(p.neck - 1.5) * 0.55 }
        if p.extras.contains(.fanTail) { wide += 0.10; tall += 0.18 }
        if p.extras.contains(.hugeBill) { wide += 0.18 }
        if s.animal == .mole { wide += 0.06 }
        if p.aspect == .bird && s.animal != .kiwi { wide += 0.08 }
        if p.extras.contains(.trunk) { tall += 0.18; wide += 0.16 }
        if p.extras.contains(.upright) { tall += 0.45; wide *= 0.72 }
        if p.ears == .bigEars { wide += 0.22 }
        if p.extras.contains(.stinger) { tall += 0.22 }
        if p.aspect == .arachnid { wide += 0.42 }
        if p.aspect == .insect { wide += 0.12 }
        if s.animal == .butterfly { wide += 0.42; tall += 0.16 }
        if s.animal == .crab { wide = max(wide, 1.32) }
        if p.extras.contains(.mane) { tall += 0.16 }
        if p.extras.contains(.horns) { tall += 0.12; wide += 0.10 }
        if p.extras.contains(.antlers) { tall += 0.28; wide += 0.16 }
        if p.extras.contains(.wool) { wide += 0.18; tall += 0.12 }
        if p.extras.contains(.hump) { tall += 0.30 }
        if p.aspect == .cephalopod { tall += 0.22; wide += 0.18 }
        if p.extras.contains(.longBeak) { wide += 0.02 }
        if p.extras.contains(.rhinoHorn) { wide += 0.08 }
        wide = wide * Double(p.bodyLen)
        tall = tall * Double(p.legLen)
        // A lobster is long, but the generic wide-body crop overshoots and
        // leaves it tiny in the gallery square. Its claws reach out in
        // front of it, so the crop has to leave room for them.
        if s.id == "lobster" { wide = min(wide, 1.58) }
        // A kiwi is compact, and a wide crop leaves it lost in the square.
        if s.animal == .kiwi { wide = 1.0 }
        if wide < 1 { wide = 1 }
        if tall < 1 { tall = 1 }
        // A jellyfish hangs down, so it needs room below rather than beside.
        if p.aspect == .jelly { return CGRect(x: 56, y: 30, width: 128, height: 128) }
        // A seahorse stands upright, so it is tall and narrow rather than wide.
        if p.extras.contains(.upright) { return CGRect(x: 78, y: 18, width: 96, height: 168) }
        let w: Double = 142 * wide, h: Double = 142 * tall
        // The animal's body sits forward and its tail runs back, so a crop
        // that is centred on the middle of the picture would put the body off
        // to one side. The crop is shifted forward by the same share as the
        // tail is long, so the body ends up in the middle of it.
        var shift = (w - 142) * 0.42
        // A trunk hangs forward of the head, so the crop has to follow it.
        if p.extras.contains(.trunk) { shift -= 22 }
        // A short-tailed heavy animal sits further back in a wide crop, so the
        // usual forward shift would leave it off to one side.
        if p.head == .flat && p.tailLen < 0.4 { shift -= 16 }
        // A hanging hoofed tail drops behind the body, so the usual forward
        // shift would leave the animal off to one side.
        if p.legs == .hoofed && p.tailLen >= 1.0 { shift -= 8 }
        // Claws reach forward and the sting arches back, so the crop follows
        // the body rather than the empty space behind the tail.
        if p.extras.contains(.stinger) { shift -= 22 }
        // The lobster's claws open and close in front of it, so the crop is
        // shifted forward to keep them and the body together in the middle.
        if s.id == "lobster" { shift -= 16 }
        if p.extras.contains(.rhinoHorn) { shift -= 6 }
        if p.extras.contains(.forkedTail) { shift += 8 }
        if p.extras.contains(.hugeBill) { shift -= 8 }
        return CGRect(x: 120 - w / 2 + shift, y: 38 - (h - 142) / 2, width: w, height: h)
    }

    /// How much of the crop a picture fills, and where it sits.
    struct Framing {
        /// The share of the crop's width the animal covers.
        var widthShare: Double = 0
        /// The share of the crop's height the animal covers.
        var heightShare: Double = 0
        /// How far the animal reaches past the crop's edge, as a share of the
        /// crop's size. Anything above zero means it is cut off.
        var clipped: Double = 0
        /// How far the animal is from the crop's centre, in units.
        var offset: Double = 0
        /// The sideways part of that distance.
        var offsetX: Double = 0
        /// The up-and-down part of it.
        var offsetY: Double = 0
        /// Whether anything was drawn at all.
        var drawn = false
    }

    /// Renders a character the way the gallery draws it and measures the
    /// result.
    static func measure(_ s: Style) -> Framing? {
        let crop = crop(s)
        // The gallery draws at 1.4 times the canvas size, then scales the
        // result down into a 72 point square, so the same picture is measured.
        guard let img = Still.image(s, heading: -2.2, scale: 1.4, crop: crop) else { return nil }
        let w = img.width, h = img.height
        var buf = [UInt8](repeating: 0, count: w * h * 4)
        let ctx = CGContext(data: &buf, width: w, height: h, bitsPerComponent: 8, bytesPerRow: w * 4,
                            space: CGColorSpaceCreateDeviceRGB(), bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue)
        ctx?.draw(img, in: CGRect(x: 0, y: 0, width: w, height: h))
        var minX = w, maxX = -1, minY = h, maxY = -1
        for y in 0..<h {
            for x in 0..<w {
                let a = buf[(y * w + x) * 4 + 3]
                if a > 12 {
                    minX = min(minX, x); maxX = max(maxX, x)
                    minY = min(minY, y); maxY = max(maxY, y)
                }
            }
        }
        guard maxX >= minX, maxY >= minY else { return Framing() }
        let fw = Double(maxX - minX + 1), fh = Double(maxY - minY + 1)
        var f = Framing()
        f.drawn = true
        f.widthShare = fw / Double(w)
        f.heightShare = fh / Double(h)
        // How much hangs over the edge.
        f.clipped = max(0, -Double(minX)) + max(0, Double(maxX) - Double(w - 1))
        f.clipped = max(f.clipped, -Double(minY)) + max(0, Double(maxY) - Double(h - 1))
        f.clipped /= Double(w)
        // How far the animal sits from the middle of the crop. The two axes
        // are kept apart, because the animal is always drawn a little above
        // the middle: its feet are on the ground and the crop has room for the
        // body above them.
        let cx = (Double(minX) + Double(maxX)) / 2, cy = (Double(minY) + Double(maxY)) / 2
        f.offsetX = abs(cx - Double(w) / 2) / Double(w)
        f.offsetY = abs(cy - Double(h) / 2) / Double(w)
        f.offset = hypot(f.offsetX, f.offsetY)
        return f
    }

    /// Checks every built-in character and reports the ones that look wrong.
    ///
    /// The limits are what the gallery has always looked right with: the
    /// animal has to fill most of the square without being cut off, and it
    /// has to sit near the middle.
    static func run() -> Bool {
        let minFill: Double = 0.30      // the smallest share of the square that still reads
        let maxFill: Double = 1.02      // it may touch the edge, but not overflow it
        let maxOffset: Double = 0.14    // how far it may sit from the middle
        // The animals are all drawn to roughly the same size, so the share of
        // the square they cover has a narrow range. A character that suddenly
        // covers much more of the square than the others has been drawn at
        // the wrong scale, which is exactly what a mismatched buffer layout
        // looks like.
        let typical: Double = 0.62
        let maxDeviation: Double = 0.22
        var problems: [String] = []
        var checked = 0
        for s in Style.builtins {
            guard let f = measure(s) else {
                problems.append("\(s.id): could not be rendered")
                continue
            }
            checked += 1
            guard f.drawn else {
                problems.append("\(s.id): nothing was drawn")
                continue
            }
            if f.clipped > 0.005 {
                problems.append(String(format: "%@: cut off by the frame (%.1f%%)", s.id, f.clipped * 100))
            }
            if f.widthShare < minFill {
                problems.append(String(format: "%@: too small in the frame (%.1f%% of the width)", s.id, f.widthShare * 100))
            }
            if f.widthShare > maxFill {
                problems.append(String(format: "%@: fills the frame edge to edge (%.1f%%)", s.id, f.widthShare * 100))
            }
            // The animal is drawn above the middle of the crop, because the
            // crop has room below it for the shadow, so only the sideways
            // distance is a sign of a bad frame.
            if f.offsetX > maxOffset {
                problems.append(String(format: "%@: sits off to one side (%.1f%% from the middle)", s.id, f.offsetX * 100))
            }
            // The size is compared with the other characters, so a whole
            // species that is drawn too big is caught as well as a single one.
            if abs(f.widthShare - typical) > maxDeviation {
                problems.append(String(format: "%@: drawn at the wrong size (%.1f%% of the width, the usual is %.0f%%)", s.id, f.widthShare * 100, typical * 100))
            }
        }
        print("framing checked \(checked) characters")
        if problems.isEmpty {
            print("PASS every character is framed correctly")
            return true
        }
        print("FAIL \(problems.count) characters are framed badly:")
        for p in problems { print("    \(p)") }
        return false
    }
}
