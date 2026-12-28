import AppKit
import SwiftUI

/// Checks that the interface still follows Telegram's design system.
///
/// The colours were taken from Telegram's own palette file, and the metrics
/// from its own style file. Those numbers are easy to drift away from: a
/// colour is nudged to look "nicer", a corner is rounded a little more, and
/// the interface slowly stops being the thing it was copied from.
///
/// So the values are written down here and compared, and the check fails if
/// one of them changes. If the design really should change, the number is
/// changed in the palette file as well, so the two stay in step.
enum UICheck {
    /// One expected value.
    struct Expectation {
        let label: String
        let actual: String
        let expected: String
    }

    /// The light palette, against the values in Telegram's `colors.palette`.
    static func lightExpectations() -> [Expectation] {
        let p = Palette.light
        return [
            Expectation(label: "windowBg", actual: p.bg, expected: "FFFFFF"),
            Expectation(label: "windowBgOver", actual: p.bgOver, expected: "F1F1F1"),
            Expectation(label: "windowBgRipple", actual: p.bgRipple, expected: "E5E5E5"),
            Expectation(label: "windowBoldFg", actual: p.text, expected: "222222"),
            Expectation(label: "windowFg", actual: p.body, expected: "000000"),
            Expectation(label: "windowSubTextFg", actual: p.secondary, expected: "999999"),
            Expectation(label: "windowSubTextFgOver", actual: p.secondaryOver, expected: "919191"),
            Expectation(label: "windowBgActive", actual: p.accent, expected: "40A7E3"),
            Expectation(label: "activeButtonBgOver", actual: p.accentOver, expected: "39A5DB"),
            Expectation(label: "activeButtonBgRipple", actual: p.accentRipple, expected: "2095D0"),
            Expectation(label: "windowActiveTextFg", actual: p.link, expected: "168ACD"),
            Expectation(label: "windowFgActive", actual: p.onAccent, expected: "FFFFFF"),
            Expectation(label: "activeLineFg", actual: p.focus, expected: "37A1DE"),
            Expectation(label: "attentionButtonFg", actual: p.danger, expected: "D14E4E"),
            Expectation(label: "attentionButtonBgOver", actual: p.dangerOver, expected: "FCDFDE"),
            Expectation(label: "attentionButtonBgRipple", actual: p.dangerRipple, expected: "F4C3C2"),
            Expectation(label: "lightButtonBgOver", actual: p.lightHover, expected: "E3F1FA"),
            Expectation(label: "lightButtonBgRipple", actual: p.lightRipple, expected: "C9E4F6"),
            Expectation(label: "boxDividerBg", actual: p.separator, expected: "F1F1F1"),
            Expectation(label: "shadowFg", actual: p.shadow, expected: "00000018"),
        ]
    }

    /// The metrics, against Telegram's `basic.style`.
    static func metricExpectations() -> [Expectation] {
        func n(_ v: CGFloat) -> String { String(format: "%.0f", v) }
        return [
            Expectation(label: "fsize", actual: n(TG.fontSize), expected: "13"),
            Expectation(label: "boxFontSize", actual: n(TG.fontSize + 1), expected: "14"),
            Expectation(label: "roundRadiusLarge", actual: n(TG.radius), expected: "6"),
            Expectation(label: "roundRadiusSmall", actual: n(TG.radiusSmall), expected: "3"),
            Expectation(label: "defaultVerticalListSkip", actual: n(TG.listSkip), expected: "6"),
        ]
    }

    /// The ratio between two colours.
    static func ratio(_ a: String, _ b: String) -> Double {
        func lum(_ hex: String) -> Double {
            let (r, g, b2) = Palette.rgb(hex)
            func f(_ v: Double) -> Double { v <= 0.03928 ? v / 12.92 : pow((v + 0.055) / 1.055, 2.4) }
            return 0.2126 * f(r) + 0.7152 * f(g) + 0.0722 * f(b2)
        }
        let x = lum(a), y = lum(b)
        let hi = max(x, y), lo = min(x, y)
        return (hi + 0.05) / (lo + 0.05)
    }

    /// The palette has to be swappable as a whole: the dark canvas must not
    /// be left with light text, and the light canvas must not be left with
    /// dark text. Both palettes are checked for that.
    static func contrastExpectations() -> [Expectation] {
        let l = Palette.light, d = Palette.dark
        func r(_ a: String, _ b: String) -> String { String(format: "%.1f", ratio(a, b)) }
        return [
            Expectation(label: "light text on canvas", actual: r(l.text, l.bg), expected: ">=12"),
            Expectation(label: "light secondary on canvas", actual: r(l.secondary, l.bg), expected: ">=2.8"),
            Expectation(label: "dark text on canvas", actual: r(d.text, d.bg), expected: ">=10"),
            Expectation(label: "dark secondary on canvas", actual: r(d.secondary, d.bg), expected: ">=2.8"),
            Expectation(label: "light on accent", actual: r(l.onAccent, l.accent), expected: ">=2.2"),
            Expectation(label: "dark on accent", actual: r(d.onAccent, d.accent), expected: ">=2.2"),
        ]
    }

    /// The states every interactive control has to have.
    ///
    /// Telegram gives every control three states: at rest, under the pointer
    /// and while it is held down. A control that only has a resting state
    /// reads as a picture of a control rather than as a control, and that is
    /// not something a screenshot of the resting state will ever reveal.
    ///
    /// The three fills are compared here, so a control that loses one of its
    /// states fails the check.
    static func stateExpectations() -> [Expectation] {
        let l = Palette.light
        func distinct(_ a: String, _ b: String, _ c: String) -> Bool {
            a != b && b != c && a != c
        }
        return [
            Expectation(label: "primary button has rest/hover/press",
                        actual: distinct(l.accent, l.accentOver, l.accentRipple) ? "yes" : "no",
                        expected: "yes"),
            Expectation(label: "secondary button has rest/hover/press",
                        actual: distinct(l.bgOver, l.lightHover, l.lightRipple) ? "yes" : "no",
                        expected: "yes"),
            Expectation(label: "danger button has rest/hover/press",
                        actual: distinct(l.bgOver, l.dangerOver, l.dangerRipple) ? "yes" : "no",
                        expected: "yes"),
            // The hover state has to be a visible step away from the resting
            // one, or the pointer gives no feedback at all.
            Expectation(label: "light hover is a visible step from rest",
                        actual: String(format: "%.3f", ratio(l.lightHover, l.bg) - ratio(l.bgOver, l.bg)),
                        expected: ">=0.01"),
        ]
    }

    /// Runs the check.
    @discardableResult
    static func run() -> Bool {
        var ok = true

        func compare(_ list: [Expectation], _ kind: String) {
            for e in list {
                if e.expected.hasPrefix(">=") {
                    let want = Double(e.expected.dropFirst(2)) ?? 0
                    let got = Double(e.actual) ?? 0
                    if got < want {
                        print("FAIL \(kind) \(e.label): \(e.actual), expected \(e.expected)")
                        ok = false
                    }
                } else if e.actual != e.expected {
                    print("FAIL \(kind) \(e.label): \(e.actual), expected \(e.expected)")
                    ok = false
                }
            }
        }

        compare(lightExpectations(), "palette")
        compare(metricExpectations(), "metric")
        compare(contrastExpectations(), "contrast")
        compare(stateExpectations(), "state")

        // The palette has to be swappable as a whole. If the dark canvas is
        // applied but the text stays light, the interface is unreadable, and
        // that is the kind of mistake a screenshot cannot be trusted to
        // catch. So the swap is applied and the result is measured.
        let saved = TG.token
        TG.apply(dark: true)
        let darkBg = Palette.hexString(TG.bg)
        let darkText = Palette.hexString(TG.text)
        let darkSecondary = Palette.hexString(TG.secondary)
        TG.apply(dark: false)
        let lightBg = Palette.hexString(TG.bg)
        let lightText = Palette.hexString(TG.text)
        let lightSecondary = Palette.hexString(TG.secondary)
        TG.token = saved

        if darkBg == lightBg {
            print("FAIL appearance: the dark palette does not change the canvas")
            ok = false
        }
        if darkText == lightText {
            print("FAIL appearance: the dark palette does not change the text")
            ok = false
        }
        if darkSecondary == lightSecondary {
            print("FAIL appearance: the dark palette does not change the secondary text")
            ok = false
        }
        // The secondary text has to be readable on the dark canvas. It is
        // the colour most likely to be left behind by accident, because it
        // is used on the least important things.
        if ratio(darkSecondary, darkBg) < 2.8 {
            print("FAIL appearance: the dark secondary text is too faint on the dark canvas")
            ok = false
        }

        if ok {
            print("PASS palette: \(lightExpectations().count) colours match Telegram")
            print("PASS metric: \(metricExpectations().count) measurements match Telegram")
            print("PASS contrast: \(contrastExpectations().count) pairs are readable")
            print("PASS state: \(stateExpectations().count) control states are distinct")
            print("PASS appearance: the palette swaps over as a whole")
        }
        return ok
    }
}
