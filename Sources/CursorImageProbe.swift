import AppKit

// Reads the pointer image the window server is drawing.
//
// The pointer is a private window server object, but the image it draws
// can be fetched with CGSDefaultCursorImage. Reading it is the only way to
// find out what the pointer actually looks like, because a screenshot of the
// screen does not include the pointer.

enum CursorImageProbe {
    private typealias GetImage = @convention(c) () -> CGImage?

    private static let getImage: GetImage? = {
        guard let sym = dlsym(dlopen(nil, RTLD_NOW), "CGSDefaultCursorImage") else { return nil }
        return unsafeBitCast(sym, to: GetImage.self)
    }()

    /// The colours in the pointer's own image, most common first.
    static func colours() -> [(r: Int, g: Int, b: Int, a: Int, count: Int)]? {
        // The window server's own call is the direct source. Where it is not
        // available, the system cursor's current image gives the same picture.
        let img: CGImage?
        if let getImage, let g = getImage() { img = g }
        else if let cur = NSCursor.currentSystem {
            var r = CGRect(origin: .zero, size: cur.image.size)
            img = cur.image.cgImage(forProposedRect: &r, context: nil, hints: nil)
        } else { img = nil }
        guard let img else { return nil }
        let w = img.width, h = img.height
        var buf = [UInt8](repeating: 0, count: w * h * 4)
        let space = CGColorSpace(name: CGColorSpace.sRGB)!
        guard let ctx = CGContext(data: &buf, width: w, height: h, bitsPerComponent: 8,
                                  bytesPerRow: w * 4, space: space,
                                  bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue) else { return nil }
        ctx.draw(img, in: CGRect(x: 0, y: 0, width: w, height: h))
        var counts: [Int: Int] = [:]
        for i in stride(from: 0, to: buf.count, by: 4) {
            let r = Int(buf[i])
            let g = Int(buf[i + 1])
            let b = Int(buf[i + 2])
            let a = Int(buf[i + 3])
            let key = (r << 24) | (g << 16) | (b << 8) | a
            counts[key, default: 0] += 1
        }
        return counts.sorted { $0.value > $1.value }.prefix(8).map { k, v in
            (r: (k >> 24) & 255, g: (k >> 16) & 255, b: (k >> 8) & 255, a: k & 255, count: v)
        }
    }

    /// Runs the probe as a command.
    @discardableResult
    static func run() -> Bool {
        guard let cols = colours() else {
            print("FAIL could not read the pointer image")
            return false
        }
        print("pointer image colours:")
        for c in cols {
            print(String(format: "  #%02X%02X%02X alpha %3d  %5d px", c.r, c.g, c.b, c.a, c.count))
        }
        print("PASS read the pointer image")
        return true
    }
}
