import AppKit
import SwiftUI

/// Builds a whole palette from a few accent colours.
///
/// Telegram does not store a palette. It stores a handful of accent colours
/// and derives the rest from them, which is why a user can recolour the
/// whole application by picking one colour, and why the light and the dark
/// versions of Telegram are recognisably the same design.
///
/// The derivation works in HSV. The hue of every colour that is "the same
/// kind of blue" is shifted by the same amount as the accent, so the whole
/// palette moves together. The saturation and the value are moved towards
/// the accent's, but only for the colours that were already brighter or
/// more saturated than it, so the dark parts of the interface stay dark.
///
/// This is the same rule Telegram's `style_palette_colorizer` uses, in a
/// form that SwiftUI can use directly.
enum Palette {
    /// A colour in hue, saturation and value, the way Telegram thinks about
    /// its colours.
    struct HSV {
        var hue: Double
        var saturation: Double
        var value: Double

        init(_ r: Double, _ g: Double, _ b: Double) {
            let maxV = max(r, g, b), minV = min(r, g, b)
            let d = maxV - minV
            value = maxV
            if d < 0.0001 {
                hue = 0
                saturation = 0
            } else {
                saturation = maxV < 0.0001 ? 0 : d / maxV
                var h: Double
                if maxV == r {
                    h = (g - b) / d
                } else if maxV == g {
                    h = (b - r) / d + 2
                } else {
                    h = (r - g) / d + 4
                }
                hue = (h * 60).truncatingRemainder(dividingBy: 360)
                if hue < 0 { hue += 360 }
            }
        }

        var rgb: (Double, Double, Double) {
            guard saturation > 0.0001 else { return (value, value, value) }
            let c = value * saturation
            let seg = Int(hue / 60) % 6
            let x = c * (1 - abs((hue / 60).truncatingRemainder(dividingBy: 2) - 1))
            let m = value - c
            switch seg {
            case 0: return (c + m, x + m, m)
            case 1: return (x + m, c + m, m)
            case 2: return (m, c + m, x + m)
            case 3: return (m, x + m, c + m)
            case 4: return (x + m, m, c + m)
            default: return (c + m, m, x + m)
            }
        }
    }

    /// One colour, in Telegram's palette, as a hex string.
    struct Token {
        var bg = "FFFFFF"
        var bgOver = "F1F1F1"
        var bgRipple = "E5E5E5"
        var text = "222222"
        var body = "000000"
        var secondary = "999999"
        var secondaryOver = "919191"
        var accent = "40A7E3"
        var accentOver = "39A5DB"
        var accentRipple = "2095D0"
        var link = "168ACD"
        var separator = "F1F1F1"
        var focus = "37A1DE"
        var danger = "D14E4E"
        var dangerOver = "FCDFDE"
        var dangerRipple = "F4C3C2"
        var lightHover = "E3F1FA"
        var lightRipple = "C9E4F6"
        /// `windowFgActive`: the text on an accent background.
        var onAccent = "FFFFFF"
        /// The stage the character is drawn on.
        var stageBg = "F4F7F9"
        /// The title bar of the mock window in the sandbox.
        var chromeBg = "EAEAE6"
        /// The title text of the mock window in the sandbox.
        var chromeText = "595959"
        /// The top of the stage's wash.
        var stageTop = "F7FBFD"
        /// The bottom of the stage's wash.
        var stageBottom = "E7F0F6"
        /// `shadowFg`.
        var shadow = "00000018"
    }

    /// The blue Telegram ships with, in HSV.
    static let telegramBlue = HSV(0x40 / 255.0, 0xA7 / 255.0, 0xE3 / 255.0)

    /// The blue the palette was built around.
    static let appBlue = telegramBlue

    /// Telegram's light palette, in Telegram's own values.
    static let light = Token()

    /// Telegram's dark palette.
    ///
    /// Telegram's dark theme is not a second set of hand-picked colours: it
    /// is the light palette with the canvas turned dark and the accents
    /// lifted, so that the text on them is still readable. The values here
    /// follow that rule.
    static let dark = Token(
        bg: "212121",
        bgOver: "2F2F2F",
        bgRipple: "3A3A3A",
        text: "F5F5F5",
        body: "FFFFFF",
        secondary: "8A8A8A",
        secondaryOver: "9C9C9C",
        accent: "6AB3F3",
        accentOver: "7BBDF4",
        accentRipple: "5FA8E8",
        link: "6AB3F3",
        separator: "2F2F2F",
        focus: "6AB3F3",
        danger: "EE4F58",
        dangerOver: "3A2626",
        dangerRipple: "482C2C",
        lightHover: "2C3A44",
        lightRipple: "354452",
        onAccent: "FFFFFF",
        stageBg: "272727",
        chromeBg: "3A3A3A",
        chromeText: "B4B4B4",
        stageTop: "2C2C2C",
        stageBottom: "1C1C1C",
        shadow: "00000038"
    )

    /// The red, green and blue of a hex colour, from 0 to 1.
    static func rgb(_ hex: String) -> (Double, Double, Double) {
        var s = hex
        if s.hasPrefix("#") { s.removeFirst() }
        if s.count == 8 { s = String(s.prefix(6)) }
        guard s.count == 6, let v = UInt32(s, radix: 16) else { return (0, 0, 0) }
        let r = Double((v & 0xFF0000) >> 16) / 255.0
        let g = Double((v & 0x00FF00) >> 8) / 255.0
        let b = Double(v & 0x0000FF) / 255.0
        return (r, g, b)
    }

    /// Moves one colour towards an accent, the way Telegram does it.
    ///
    /// The hue is shifted by the difference between the two accents, the
    /// saturation and the value are blended towards the new accent's, and
    /// the blending is only applied in the direction that makes sense: a
    /// colour that was brighter than the old accent gets brighter, and a
    /// colour that was darker stays dark.
    static func colorize(_ hex: String, from oldAccent: HSV, to newAccent: HSV) -> Color {
        let (r, g, b) = rgb(hex)
        let c = HSV(r, g, b)

        // The hue moves by the same amount as the accent's, unless the
        // colour is far enough away that moving it would change what it
        // is: a red warning colour stays red.
        let hueDelta = newAccent.hue - oldAccent.hue
        let hueDistance = abs(c.hue - oldAccent.hue)
        var hue = c.hue
        if hueDistance < 40 {
            hue = (c.hue + hueDelta).truncatingRemainder(dividingBy: 360)
            if hue < 0 { hue += 360 }
        }

        // The saturation and the value are blended towards the accent's, but
        // only where the colour was already on that side of the accent.
        var saturation = c.saturation
        if c.saturation > oldAccent.saturation && newAccent.saturation > oldAccent.saturation {
            let denom = 1.0 - oldAccent.saturation
            let a = newAccent.saturation * denom
            let b2 = (c.saturation - oldAccent.saturation) * (1.0 - newAccent.saturation)
            saturation = (a + b2) / denom
        } else if c.saturation != oldAccent.saturation && oldAccent.saturation != 0 {
            saturation = c.saturation * newAccent.saturation / oldAccent.saturation
        } else {
            saturation = newAccent.saturation
        }

        var value = c.value
        if c.value > oldAccent.value {
            let denom = 1.0 - oldAccent.value
            let a = newAccent.value * denom
            let b2 = (c.value - oldAccent.value) * (1.0 - newAccent.value)
            value = (a + b2) / denom
        } else if c.value < oldAccent.value {
            value = c.value * newAccent.value / oldAccent.value
        } else {
            value = newAccent.value
        }

        let out = HSV(hue, max(0, min(1, saturation)), max(0, min(1, value))).rgb
        return Color(nsColor: NSColor(srgbRed: out.0, green: out.1, blue: out.2, alpha: 1))
    }

    /// Builds a palette, moved to a new accent.
    static func colorized(_ token: Token, accent newAccent: HSV, from oldAccent: HSV) -> Token {
        func c(_ hex: String) -> String { hexString(colorize(hex, from: oldAccent, to: newAccent)) }
        var t = token
        t.accent = c(token.accent)
        t.accentOver = c(token.accentOver)
        t.accentRipple = c(token.accentRipple)
        t.link = c(token.link)
        t.focus = c(token.focus)
        t.lightHover = c(token.lightHover)
        t.lightRipple = c(token.lightRipple)
        return t
    }

    /// The colours that carry meaning rather than belonging to the theme.
    ///
    /// The bones are drawn in three colours so that the spine, the limbs and
    /// the tips can be told apart at a glance, and the yarn ball is gold
    /// because that is what a ball of wool is. None of these follow the
    /// theme, so they are kept out of the palette's theme tokens but are
    /// named here rather than typed into the drawing code.
    enum Semantic {
        /// The spine of a skeleton.
        static let spine = "F2545B"
        /// The limbs of a skeleton.
        static let limb = "3B9EFF"
        /// The tips, ears and tail tip of a skeleton.
        static let tip = "F5C542"
        /// The ball of wool.
        static let yarn = "E5B437"
        /// The shading on the ball of wool.
        static let yarnShade = "B98A1E"
        /// The red, yellow and green of the mock window's buttons.
        static let closeLight = "FF5F57"
        static let minLight = "FEBC2E"
        static let zoomLight = "28C840"
        /// Every one of them, so the check can tell them apart from a colour
        /// that was typed in by mistake.
        static let all: Set<String> = [spine, limb, tip, yarn, yarnShade, closeLight, minLight, zoomLight]
    }

    /// The hex of a colour, in the form the palette stores it.
    static func hexString(_ c: Color) -> String {
        let ns = NSColor(c).usingColorSpace(.sRGB) ?? NSColor.white
        let r = Int((ns.redComponent * 255).rounded())
        let g = Int((ns.greenComponent * 255).rounded())
        let b = Int((ns.blueComponent * 255).rounded())
        return String(format: "%02X%02X%02X", r, g, b)
    }
}
