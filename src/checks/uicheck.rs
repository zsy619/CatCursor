//! Checks that the interface still follows Telegram's design system.
//!
//! Ported from `Sources/UICheck.swift`.
//!
//! The colours were taken from Telegram's own palette file, and the metrics
//! from its own style file. Those numbers are easy to drift away from.

use crate::palette::Palette;
use crate::theme::TG;

/// One expected value.
pub struct Expectation {
    pub label: &'static str,
    pub actual: String,
    pub expected: String,
}

fn e(label: &'static str, actual: String, expected: &str) -> Expectation {
    Expectation {
        label,
        actual,
        expected: expected.to_string(),
    }
}

/// The light palette, against the values in Telegram's `colors.palette`.
pub fn lightExpectations() -> Vec<Expectation> {
    let p = Palette::light();
    vec![
        e("windowBg", p.bg.clone(), "FFFFFF"),
        e("windowBgOver", p.bgOver.clone(), "F1F1F1"),
        e("windowBgRipple", p.bgRipple.clone(), "E5E5E5"),
        e("windowBoldFg", p.text.clone(), "222222"),
        e("windowFg", p.body.clone(), "000000"),
        e("windowSubTextFg", p.secondary.clone(), "999999"),
        e("windowSubTextFgOver", p.secondaryOver.clone(), "919191"),
        e("windowBgActive", p.accent.clone(), "40A7E3"),
        e("activeButtonBgOver", p.accentOver.clone(), "39A5DB"),
        e("activeButtonBgRipple", p.accentRipple.clone(), "2095D0"),
        e("windowActiveTextFg", p.link.clone(), "168ACD"),
        e("windowFgActive", p.onAccent.clone(), "FFFFFF"),
        e("activeLineFg", p.focus.clone(), "37A1DE"),
        e("attentionButtonFg", p.danger.clone(), "D14E4E"),
        e("attentionButtonBgOver", p.dangerOver.clone(), "FCDFDE"),
        e("attentionButtonBgRipple", p.dangerRipple.clone(), "F4C3C2"),
        e("lightButtonBgOver", p.lightHover.clone(), "E3F1FA"),
        e("lightButtonBgRipple", p.lightRipple.clone(), "C9E4F6"),
        e("boxDividerBg", p.separator.clone(), "F1F1F1"),
        e("shadowFg", p.shadow.clone(), "00000018"),
    ]
}

/// The metrics, against Telegram's `basic.style`.
pub fn metricExpectations() -> Vec<Expectation> {
    fn n(v: f64) -> String {
        format!("{:.0}", v)
    }
    vec![
        e("fsize", n(TG::fontSize), "13"),
        e("boxFontSize", n(TG::fontSize + 1.0), "14"),
        e("roundRadiusLarge", n(TG::radius), "6"),
        e("roundRadiusSmall", n(TG::radiusSmall), "3"),
        e("defaultVerticalListSkip", n(TG::listSkip), "6"),
    ]
}

/// The ratio between two colours.
pub fn ratio(a: &str, b: &str) -> f64 {
    fn lum(hex: &str) -> f64 {
        let (r, g, b2) = Palette::rgb(hex);
        fn f(v: f64) -> f64 {
            if v <= 0.03928 {
                v / 12.92
            } else {
                ((v + 0.055) / 1.055).powf(2.4)
            }
        }
        0.2126 * f(r) + 0.7152 * f(g) + 0.0722 * f(b2)
    }
    let x = lum(a);
    let y = lum(b);
    let hi = x.max(y);
    let lo = x.min(y);
    (hi + 0.05) / (lo + 0.05)
}

/// The palette has to be swappable as a whole: the dark canvas must not be
/// left with light text, and the light canvas must not be left with dark text.
pub fn contrastExpectations() -> Vec<Expectation> {
    let l = Palette::light();
    let d = Palette::dark();
    fn r(a: &str, b: &str) -> String {
        format!("{:.1}", ratio(a, b))
    }
    vec![
        e("light text on canvas", r(&l.text, &l.bg), ">=12"),
        e("light secondary on canvas", r(&l.secondary, &l.bg), ">=2.8"),
        e("dark text on canvas", r(&d.text, &d.bg), ">=10"),
        e("dark secondary on canvas", r(&d.secondary, &d.bg), ">=2.8"),
        e("light on accent", r(&l.onAccent, &l.accent), ">=2.2"),
        e("dark on accent", r(&d.onAccent, &d.accent), ">=2.2"),
    ]
}

/// The states every interactive control has to have.
pub fn stateExpectations() -> Vec<Expectation> {
    let l = Palette::light();
    fn distinct(a: &str, b: &str, c: &str) -> bool {
        a != b && b != c && a != c
    }
    vec![
        e(
            "primary button has rest/hover/press",
            if distinct(&l.accent, &l.accentOver, &l.accentRipple) {
                "yes".into()
            } else {
                "no".into()
            },
            "yes",
        ),
        e(
            "secondary button has rest/hover/press",
            if distinct(&l.bgOver, &l.lightHover, &l.lightRipple) {
                "yes".into()
            } else {
                "no".into()
            },
            "yes",
        ),
        e(
            "danger button has rest/hover/press",
            if distinct(&l.bgOver, &l.dangerOver, &l.dangerRipple) {
                "yes".into()
            } else {
                "no".into()
            },
            "yes",
        ),
        // The hover state has to be a visible step away from the resting one,
        // or the pointer gives no feedback at all.
        e(
            "light hover is a visible step from rest",
            format!("{:.3}", ratio(&l.lightHover, &l.bg) - ratio(&l.bgOver, &l.bg)),
            ">=0.01",
        ),
    ]
}

/// Runs the check.
pub fn run() -> bool {
    let mut ok = true;

    fn compare(list: &[Expectation], kind: &str, ok: &mut bool) {
        for ex in list {
            if let Some(want) = ex.expected.strip_prefix(">=") {
                let want: f64 = want.parse().unwrap_or(0.0);
                let got: f64 = ex.actual.parse().unwrap_or(0.0);
                if got < want {
                    println!(
                        "FAIL {} {}: {}, expected {}",
                        kind, ex.label, ex.actual, ex.expected
                    );
                    *ok = false;
                }
            } else if ex.actual != ex.expected {
                println!(
                    "FAIL {} {}: {}, expected {}",
                    kind, ex.label, ex.actual, ex.expected
                );
                *ok = false;
            }
        }
    }

    compare(&lightExpectations(), "palette", &mut ok);
    compare(&metricExpectations(), "metric", &mut ok);
    compare(&contrastExpectations(), "contrast", &mut ok);
    compare(&stateExpectations(), "state", &mut ok);

    // The palette has to be swappable as a whole. If the dark canvas is
    // applied but the text stays light, the interface is unreadable, and
    // that is the kind of mistake a screenshot cannot be trusted to catch.
    // So the swap is applied and the result is measured.
    let savedDark = TG::isDark();
    TG::apply(true);
    let darkBg = Palette::hexString(TG::bg().0, TG::bg().1, TG::bg().2);
    let darkText = Palette::hexString(TG::text().0, TG::text().1, TG::text().2);
    let darkSecondary = Palette::hexString(TG::secondary().0, TG::secondary().1, TG::secondary().2);
    TG::apply(false);
    let lightBg = Palette::hexString(TG::bg().0, TG::bg().1, TG::bg().2);
    let lightText = Palette::hexString(TG::text().0, TG::text().1, TG::text().2);
    let lightSecondary = Palette::hexString(TG::secondary().0, TG::secondary().1, TG::secondary().2);
    TG::apply(savedDark);

    if darkBg == lightBg {
        println!("FAIL appearance: the dark palette does not change the canvas");
        ok = false;
    }
    if darkText == lightText {
        println!("FAIL appearance: the dark palette does not change the text");
        ok = false;
    }
    if darkSecondary == lightSecondary {
        println!("FAIL appearance: the dark palette does not change the secondary text");
        ok = false;
    }
    // The secondary text has to be readable on the dark canvas. It is the
    // colour most likely to be left behind by accident, because it is used
    // on the least important things.
    if ratio(&darkSecondary, &darkBg) < 2.8 {
        println!("FAIL appearance: the dark secondary text is too faint on the dark canvas");
        ok = false;
    }

    if ok {
        println!("PASS palette: {} colours match Telegram", lightExpectations().len());
        println!("PASS metric: {} measurements match Telegram", metricExpectations().len());
        println!("PASS contrast: {} pairs are readable", contrastExpectations().len());
        println!("PASS state: {} control states are distinct", stateExpectations().len());
        println!("PASS appearance: the palette swaps over as a whole");
    }
    ok
}
