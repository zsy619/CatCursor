//! The palette: Telegram's own colours, and the rules that move them.
//!
//! Ported from `Sources/Palette.swift`.
//!
//! Telegram does not store a palette. It stores a handful of accent colours
//! and derives the rest from them, which is why a user can recolour the
//! whole application by picking one colour, and why the light and the dark
//! versions of Telegram are recognisably the same design.
//!
//! The derivation works in HSV. The hue of every colour that is "the same
//! kind of blue" is shifted by the same amount as the accent, so the whole
//! palette moves together. The saturation and the value are moved towards
//! the accent's, but only for the colours that were already brighter or
//! more saturated than it, so the dark parts of the interface stay dark.

/// The palette itself.
pub mod Palette {
    use std::collections::BTreeSet;

    /// A colour in hue, saturation and value, the way Telegram thinks about
    /// its colours.
    #[derive(Clone, Copy, Debug, PartialEq)]
    pub struct HSV {
        pub hue: f64,
        pub saturation: f64,
        pub value: f64,
    }

    impl HSV {
        /// Builds a colour from red, green and blue, each from 0 to 1.
        pub fn new(r: f64, g: f64, b: f64) -> HSV {
            let maxV = r.max(g).max(b);
            let minV = r.min(g).min(b);
            let d = maxV - minV;
            let value = maxV;
            if d < 0.0001 {
                HSV { hue: 0.0, saturation: 0.0, value }
            } else {
                let saturation = if maxV < 0.0001 { 0.0 } else { d / maxV };
                let h: f64 = if maxV == r {
                    (g - b) / d
                } else if maxV == g {
                    (b - r) / d + 2.0
                } else {
                    (r - g) / d + 4.0
                };
                let mut hue = (h * 60.0) % 360.0;
                if hue < 0.0 {
                    hue += 360.0;
                }
                HSV { hue, saturation, value }
            }
        }

        /// The colour back as red, green and blue, each from 0 to 1.
        pub fn rgb(&self) -> (f64, f64, f64) {
            if self.saturation <= 0.0001 {
                return (self.value, self.value, self.value);
            }
            let c = self.value * self.saturation;
            let seg = ((self.hue / 60.0) as i64) % 6;
            let x = c * (1.0 - ((self.hue / 60.0) % 2.0 - 1.0).abs());
            let m = self.value - c;
            match seg {
                0 => (c + m, x + m, m),
                1 => (x + m, c + m, m),
                2 => (m, c + m, x + m),
                3 => (m, x + m, c + m),
                4 => (x + m, m, c + m),
                _ => (c + m, m, x + m),
            }
        }
    }

    /// One colour, in Telegram's palette, as a hex string.
    #[derive(Clone, Debug, PartialEq, Eq)]
    pub struct Token {
        pub bg: String,
        pub bgOver: String,
        pub bgRipple: String,
        pub text: String,
        pub body: String,
        pub secondary: String,
        pub secondaryOver: String,
        pub accent: String,
        pub accentOver: String,
        pub accentRipple: String,
        pub link: String,
        pub separator: String,
        pub focus: String,
        pub danger: String,
        pub dangerOver: String,
        pub dangerRipple: String,
        pub lightHover: String,
        pub lightRipple: String,
        /// `windowFgActive`: the text on an accent background.
        pub onAccent: String,
        /// The stage the character is drawn on.
        pub stageBg: String,
        /// The title bar of the mock window in the sandbox.
        pub chromeBg: String,
        /// The title text of the mock window in the sandbox.
        pub chromeText: String,
        /// The top of the stage's wash.
        pub stageTop: String,
        /// The bottom of the stage's wash.
        pub stageBottom: String,
        /// `shadowFg`.
        pub shadow: String,
    }

    impl Default for Token {
        fn default() -> Self {
            Token {
                bg: "FFFFFF".into(),
                bgOver: "F1F1F1".into(),
                bgRipple: "E5E5E5".into(),
                text: "222222".into(),
                body: "000000".into(),
                secondary: "999999".into(),
                secondaryOver: "919191".into(),
                accent: "40A7E3".into(),
                accentOver: "39A5DB".into(),
                accentRipple: "2095D0".into(),
                link: "168ACD".into(),
                separator: "F1F1F1".into(),
                focus: "37A1DE".into(),
                danger: "D14E4E".into(),
                dangerOver: "FCDFDE".into(),
                dangerRipple: "F4C3C2".into(),
                lightHover: "E3F1FA".into(),
                lightRipple: "C9E4F6".into(),
                onAccent: "FFFFFF".into(),
                stageBg: "F4F7F9".into(),
                chromeBg: "EAEAE6".into(),
                chromeText: "595959".into(),
                stageTop: "F7FBFD".into(),
                stageBottom: "E7F0F6".into(),
                shadow: "00000018".into(),
            }
        }
    }

    /// The colours that carry meaning rather than belonging to the theme.
    ///
    /// The bones are drawn in three colours so that the spine, the limbs and
    /// the tips can be told apart at a glance, and the yarn ball is gold
    /// because that is what a ball of wool is. None of these follow the
    /// theme, so they are kept out of the palette's theme tokens but are
    /// named here rather than typed into the drawing code.
    pub mod Semantic {
        use std::collections::BTreeSet;

        /// The spine of a skeleton.
        pub const spine: &str = "F2545B";
        /// The limbs of a skeleton.
        pub const limb: &str = "3B9EFF";
        /// The tips, ears and tail tip of a skeleton.
        pub const tip: &str = "F5C542";
        /// The ball of wool.
        pub const yarn: &str = "E5B437";
        /// The shading on the ball of wool.
        pub const yarnShade: &str = "B98A1E";
        /// The red, yellow and green of the mock window's buttons.
        pub const closeLight: &str = "FF5F57";
        pub const minLight: &str = "FEBC2E";
        pub const zoomLight: &str = "28C840";

        /// Every one of them, so the check can tell them apart from a colour
        /// that was typed in by mistake.
        pub fn all() -> BTreeSet<String> {
            [
                spine, limb, tip, yarn, yarnShade, closeLight, minLight, zoomLight,
            ]
            .iter()
            .map(|s| s.to_string())
            .collect()
        }
    }

    /// The blue Telegram ships with, in HSV.
    pub fn telegramBlue() -> HSV {
        HSV::new(0x40 as f64 / 255.0, 0xA7 as f64 / 255.0, 0xE3 as f64 / 255.0)
    }

    /// The blue the palette was built around.
    pub fn appBlue() -> HSV {
        telegramBlue()
    }

    /// Telegram's light palette, in Telegram's own values.
    pub fn light() -> Token {
        Token::default()
    }

    /// Telegram's dark palette.
    ///
    /// Telegram's dark theme is not a second set of hand-picked colours: it
    /// is the light palette with the canvas turned dark and the accents
    /// lifted, so that the text on them is still readable. The values here
    /// follow that rule.
    pub fn dark() -> Token {
        Token {
            bg: "212121".into(),
            bgOver: "2F2F2F".into(),
            bgRipple: "3A3A3A".into(),
            text: "F5F5F5".into(),
            body: "FFFFFF".into(),
            secondary: "8A8A8A".into(),
            secondaryOver: "9C9C9C".into(),
            accent: "6AB3F3".into(),
            accentOver: "7BBDF4".into(),
            accentRipple: "5FA8E8".into(),
            link: "6AB3F3".into(),
            separator: "2F2F2F".into(),
            focus: "6AB3F3".into(),
            danger: "EE4F58".into(),
            dangerOver: "3A2626".into(),
            dangerRipple: "482C2C".into(),
            lightHover: "2C3A44".into(),
            lightRipple: "354452".into(),
            onAccent: "FFFFFF".into(),
            stageBg: "272727".into(),
            chromeBg: "3A3A3A".into(),
            chromeText: "B4B4B4".into(),
            stageTop: "2C2C2C".into(),
            stageBottom: "1C1C1C".into(),
            shadow: "00000038".into(),
        }
    }

    /// The red, green and blue of a hex colour, from 0 to 1.
    pub fn rgb(hex: &str) -> (f64, f64, f64) {
        let mut s = hex.to_string();
        if let Some(rest) = s.strip_prefix('#') {
            s = rest.to_string();
        }
        if s.chars().count() == 8 {
            s = s.chars().take(6).collect();
        }
        let v = match u32::from_str_radix(&s, 16) {
            Ok(v) if s.chars().count() == 6 => v,
            _ => return (0.0, 0.0, 0.0),
        };
        let r = ((v & 0xFF0000) >> 16) as f64 / 255.0;
        let g = ((v & 0x00FF00) >> 8) as f64 / 255.0;
        let b = (v & 0x0000FF) as f64 / 255.0;
        (r, g, b)
    }

    /// Moves one colour towards an accent, the way Telegram does it.
    ///
    /// The hue is shifted by the difference between the two accents, the
    /// saturation and the value are blended towards the new accent's, and
    /// the blending is only applied in the direction that makes sense: a
    /// colour that was brighter than the old accent gets brighter, and a
    /// colour that was darker stays dark.
    ///
    /// The result is the new colour as red, green and blue, each from 0 to 1.
    pub fn colorize(hex: &str, from: HSV, to: HSV) -> (f64, f64, f64) {
        let (r, g, b) = rgb(hex);
        let c = HSV::new(r, g, b);

        // The hue moves by the same amount as the accent's, unless the
        // colour is far enough away that moving it would change what it
        // is: a red warning colour stays red.
        let oldAccent = from;
        let newAccent = to;
        let hueDelta = newAccent.hue - oldAccent.hue;
        let hueDistance = (c.hue - oldAccent.hue).abs();
        let mut hue = c.hue;
        if hueDistance < 40.0 {
            hue = (c.hue + hueDelta) % 360.0;
            if hue < 0.0 {
                hue += 360.0;
            }
        }

        // The saturation and the value are blended towards the accent's, but
        // only where the colour was already on that side of the accent.
        let mut saturation = c.saturation;
        if c.saturation > oldAccent.saturation && newAccent.saturation > oldAccent.saturation {
            let denom = 1.0 - oldAccent.saturation;
            let a = newAccent.saturation * denom;
            let b2 = (c.saturation - oldAccent.saturation) * (1.0 - newAccent.saturation);
            saturation = (a + b2) / denom;
        } else if c.saturation != oldAccent.saturation && oldAccent.saturation != 0.0 {
            saturation = c.saturation * newAccent.saturation / oldAccent.saturation;
        } else {
            saturation = newAccent.saturation;
        }

        let mut value = c.value;
        if c.value > oldAccent.value {
            let denom = 1.0 - oldAccent.value;
            let a = newAccent.value * denom;
            let b2 = (c.value - oldAccent.value) * (1.0 - newAccent.value);
            value = (a + b2) / denom;
        } else if c.value < oldAccent.value {
            value = c.value * newAccent.value / oldAccent.value;
        } else {
            value = newAccent.value;
        }

        HSV::new(hue, saturation.max(0.0).min(1.0), value.max(0.0).min(1.0)).rgb()
    }

    /// Builds a palette, moved to a new accent.
    pub fn colorized(token: &Token, accent: HSV, from: HSV) -> Token {
        fn c(hex: &str, oldAccent: HSV, newAccent: HSV) -> String {
            let (r, g, b) = super::Palette::colorize(hex, oldAccent, newAccent);
            super::Palette::hexString(r, g, b)
        }
        let newAccent = accent;
        let oldAccent = from;
        let mut t = token.clone();
        t.accent = c(&token.accent, oldAccent, newAccent);
        t.accentOver = c(&token.accentOver, oldAccent, newAccent);
        t.accentRipple = c(&token.accentRipple, oldAccent, newAccent);
        t.link = c(&token.link, oldAccent, newAccent);
        t.focus = c(&token.focus, oldAccent, newAccent);
        t.lightHover = c(&token.lightHover, oldAccent, newAccent);
        t.lightRipple = c(&token.lightRipple, oldAccent, newAccent);
        t
    }

    /// The hex of a colour, in the form the palette stores it.
    ///
    /// Swift takes a `Color` here; in Rust the colour is given as its red,
    /// green and blue components, each from 0 to 1.
    pub fn hexString(r: f64, g: f64, b: f64) -> String {
        let ri = (r * 255.0).round() as i64;
        let gi = (g * 255.0).round() as i64;
        let bi = (b * 255.0).round() as i64;
        format!("{:02X}{:02X}{:02X}", ri, gi, bi)
    }

    /// The hex of a colour given as red, green and blue components.
    pub fn hexStringRGB(r: f64, g: f64, b: f64) -> String {
        hexString(r, g, b)
    }
}

pub use self::Palette::{HSV, Semantic, Token};
