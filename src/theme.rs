//! Telegram Desktop's design tokens.
//!
//! Ported from `Sources/Theme.swift`.
//!
//! The values come from Telegram's own source: the `lib_ui` submodule's
//! `ui/colors.palette` and `ui/basic.style`. They are not an approximation
//! of Telegram's look, they are Telegram's numbers.
//!
//! The colours are values rather than constants, so that the whole palette
//! can be swapped over at once when the appearance changes. Telegram's dark
//! theme is not a second design: it is the same design with the canvas
//! turned dark, so every colour has to move together, or the interface ends
//! up half light and half dark.

use std::sync::Mutex;

use objc2_app_kit::{
    NSAppearance, NSAppearanceNameAqua, NSAppearanceNameDarkAqua, NSColor, NSWorkspace,
};
use objc2_foundation::NSString;

use crate::palette::Palette::{self, Token};

/// The colours the interface is drawn with.
///
/// Swift holds these in static stored properties and tells the views to
/// redraw through a bus. Rust has no `ObservableObject`, so the values live
/// behind a lock and the callers are told to redraw themselves.
#[derive(Clone, Debug)]
pub struct TGState {
    /// Whether the dark palette is in use.
    pub isDark: bool,
    /// The palette currently in force.
    pub token: Token,
    /// `windowBg`.
    pub bg: (f64, f64, f64),
    /// `windowBgOver`: the hover background.
    pub bgOver: (f64, f64, f64),
    /// `windowBgRipple`: the pressed background.
    pub bgRipple: (f64, f64, f64),
    /// `windowBoldFg`.
    pub text: (f64, f64, f64),
    /// `windowFg`: the plain body text.
    pub body: (f64, f64, f64),
    /// `windowSubTextFg`.
    pub secondary: (f64, f64, f64),
    /// `windowSubTextFgOver`: secondary text under the pointer.
    pub secondaryOver: (f64, f64, f64),
    /// `windowBgActive`.
    pub accent: (f64, f64, f64),
    /// `activeButtonBgOver`.
    pub accentOver: (f64, f64, f64),
    /// `activeButtonBgRipple`.
    pub accentRipple: (f64, f64, f64),
    /// `windowActiveTextFg`.
    pub link: (f64, f64, f64),
    /// `windowFgActive`: the text on an accent background.
    pub onAccent: (f64, f64, f64),
    /// `boxDividerBg`, which is `windowBgOver`.
    pub separator: (f64, f64, f64),
    /// `activeLineFg`: the focus ring.
    pub focus: (f64, f64, f64),
    /// `attentionButtonFg`.
    pub danger: (f64, f64, f64),
    /// `attentionButtonBgOver`.
    pub dangerOver: (f64, f64, f64),
    /// `attentionButtonBgRipple`.
    pub dangerRipple: (f64, f64, f64),
    /// The light button's hover, `lightButtonBgOver`.
    pub lightHover: (f64, f64, f64),
    /// The light button's press, `lightButtonBgRipple`.
    pub lightRipple: (f64, f64, f64),
    /// The track a slider runs in.
    pub sliderTrack: (f64, f64, f64),
    /// `shadowFg`.
    pub shadow: (f64, f64, f64),
    /// The stage the character is drawn on.
    pub stage: (f64, f64, f64),
    /// The AppKit background colour.
    pub nsBg: (f64, f64, f64),
    /// The AppKit stage colour.
    pub nsStage: (f64, f64, f64),
}

impl TGState {
    /// The colours the interface starts with: Telegram's light theme.
    pub fn light() -> TGState {
        let p = Palette::light();
        TGState::fromToken(&p, false)
    }

    /// Builds the whole set of colours from one palette.
    pub fn fromToken(p: &Token, dark: bool) -> TGState {
        TGState {
            isDark: dark,
            token: p.clone(),
            bg: Palette::rgb(&p.bg),
            bgOver: Palette::rgb(&p.bgOver),
            bgRipple: Palette::rgb(&p.bgRipple),
            text: Palette::rgb(&p.text),
            body: Palette::rgb(&p.body),
            secondary: Palette::rgb(&p.secondary),
            secondaryOver: Palette::rgb(&p.secondaryOver),
            accent: Palette::rgb(&p.accent),
            accentOver: Palette::rgb(&p.accentOver),
            accentRipple: Palette::rgb(&p.accentRipple),
            link: Palette::rgb(&p.link),
            onAccent: Palette::rgb(&p.onAccent),
            separator: Palette::rgb(&p.separator),
            focus: Palette::rgb(&p.focus),
            danger: Palette::rgb(&p.danger),
            dangerOver: Palette::rgb(&p.dangerOver),
            dangerRipple: Palette::rgb(&p.dangerRipple),
            lightHover: Palette::rgb(&p.lightHover),
            lightRipple: Palette::rgb(&p.lightRipple),
            sliderTrack: Palette::rgb(&p.bgOver),
            shadow: Palette::rgb(&p.shadow),
            stage: Palette::rgb(&p.stageBg),
            nsBg: Palette::rgb(&p.bg),
            nsStage: Palette::rgb(&p.stageBg),
        }
    }
}

/// The colours the interface is drawn with.
pub struct TG;

static TG_STATE: Mutex<Option<TGState>> = Mutex::new(None);

/// The brand blue, which Telegram calls `windowBgActive`.
pub const accentHex: &str = "40A7E3";
/// The link blue, `windowActiveTextFg`.
pub const linkHex: &str = "168ACD";

/// `roundRadiusLarge`.
pub const radius: f64 = 6.0;
/// `roundRadiusSmall`.
pub const radiusSmall: f64 = 3.0;
/// `defaultVerticalListSkip`.
pub const listSkip: f64 = 6.0;
/// The base size, `fsize: 13px`.
pub const fontSize: f64 = 13.0;
/// The height of an input field.
pub const fieldHeight: f64 = 30.0;
/// The height of a button.
pub const buttonHeight: f64 = 30.0;

fn with_state<R>(f: impl FnOnce(&TGState) -> R) -> R {
    let mut guard = TG_STATE.lock().unwrap_or_else(|e| e.into_inner());
    if guard.is_none() {
        *guard = Some(TGState::light());
    }
    f(guard.as_ref().unwrap())
}

/// Reads the colours the interface is drawn with.
pub fn state() -> TGState {
    with_state(|s| s.clone())
}

impl TG {
    /// `fsize: 13px`.
    pub const fontSize: f64 = fontSize;
    /// `roundRadiusLarge`.
    pub const radius: f64 = radius;
    /// `roundRadiusSmall`.
    pub const radiusSmall: f64 = radiusSmall;
    /// `defaultVerticalListSkip`.
    pub const listSkip: f64 = listSkip;

    /// Whether the dark palette is in use.
    pub fn isDark() -> bool {
        with_state(|s| s.isDark)
    }

    /// The palette currently in force.
    pub fn token() -> Token {
        with_state(|s| s.token.clone())
    }

    /// The AppKit background colour.
    pub fn nsBg() -> (f64, f64, f64) {
        with_state(|s| s.nsBg)
    }

    /// The AppKit stage colour.
    pub fn nsStage() -> (f64, f64, f64) {
        with_state(|s| s.nsStage)
    }

    /// The `windowBg` colour.
    pub fn bg() -> (f64, f64, f64) {
        with_state(|s| s.bg)
    }
    /// The `windowBgOver` colour.
    pub fn bgOver() -> (f64, f64, f64) {
        with_state(|s| s.bgOver)
    }
    /// The `windowBgRipple` colour.
    pub fn bgRipple() -> (f64, f64, f64) {
        with_state(|s| s.bgRipple)
    }
    /// The `windowBoldFg` colour.
    pub fn text() -> (f64, f64, f64) {
        with_state(|s| s.text)
    }
    /// The `windowFg` colour.
    pub fn body() -> (f64, f64, f64) {
        with_state(|s| s.body)
    }
    /// The `windowSubTextFg` colour.
    pub fn secondary() -> (f64, f64, f64) {
        if NSWorkspace::sharedWorkspace().accessibilityDisplayShouldIncreaseContrast() {
            return Self::body();
        }
        with_state(|s| s.secondary)
    }
    /// The `windowSubTextFgOver` colour.
    pub fn secondaryOver() -> (f64, f64, f64) {
        with_state(|s| s.secondaryOver)
    }
    /// The `windowBgActive` colour.
    pub fn accent() -> (f64, f64, f64) {
        with_state(|s| s.accent)
    }
    /// The `activeButtonBgOver` colour.
    pub fn accentOver() -> (f64, f64, f64) {
        with_state(|s| s.accentOver)
    }
    /// The `activeButtonBgRipple` colour.
    pub fn accentRipple() -> (f64, f64, f64) {
        with_state(|s| s.accentRipple)
    }
    /// The `windowActiveTextFg` colour.
    pub fn link() -> (f64, f64, f64) {
        with_state(|s| s.link)
    }
    /// The `windowFgActive` colour.
    pub fn onAccent() -> (f64, f64, f64) {
        with_state(|s| s.onAccent)
    }
    /// The `boxDividerBg` colour.
    pub fn separator() -> (f64, f64, f64) {
        with_state(|s| s.separator)
    }
    /// The `activeLineFg` colour.
    pub fn focus() -> (f64, f64, f64) {
        with_state(|s| s.focus)
    }
    /// The `attentionButtonFg` colour.
    pub fn danger() -> (f64, f64, f64) {
        with_state(|s| s.danger)
    }
    /// The `attentionButtonBgOver` colour.
    pub fn dangerOver() -> (f64, f64, f64) {
        with_state(|s| s.dangerOver)
    }
    /// The `attentionButtonBgRipple` colour.
    pub fn dangerRipple() -> (f64, f64, f64) {
        with_state(|s| s.dangerRipple)
    }
    /// The `lightButtonBgOver` colour.
    pub fn lightHover() -> (f64, f64, f64) {
        with_state(|s| s.lightHover)
    }
    /// The `lightButtonBgRipple` colour.
    pub fn lightRipple() -> (f64, f64, f64) {
        with_state(|s| s.lightRipple)
    }
    /// The track a slider runs in.
    pub fn sliderTrack() -> (f64, f64, f64) {
        with_state(|s| s.sliderTrack)
    }
    /// The `shadowFg` colour.
    pub fn shadow() -> (f64, f64, f64) {
        with_state(|s| s.shadow)
    }
    /// The stage the character is drawn on.
    pub fn stage() -> (f64, f64, f64) {
        with_state(|s| s.stage)
    }

    /// Swaps the whole palette over.
    pub fn apply(dark: bool) {
        let p = if dark { Palette::dark() } else { Palette::light() };
        let mut guard = TG_STATE.lock().unwrap_or_else(|e| e.into_inner());
        *guard = Some(TGState::fromToken(&p, dark));
    }

    /// The AppKit background colour, as an `NSColor`.
    pub fn nsBgColor() -> objc2::rc::Retained<NSColor> {
        let (r, g, b) = Self::nsBg();
        NSColor::colorWithSRGBRed_green_blue_alpha(r, g, b, 1.0)
    }

    /// The AppKit stage colour, as an `NSColor`.
    pub fn nsStageColor() -> objc2::rc::Retained<NSColor> {
        let (r, g, b) = Self::nsStage();
        NSColor::colorWithSRGBRed_green_blue_alpha(r, g, b, 1.0)
    }

    /// The `NSAppearance` the interface should be drawn in.
    pub fn nsAppearance() -> Option<objc2::rc::Retained<NSAppearance>> {
        // Safe: the appearance names are constants the framework provides.
        let name: &NSString = unsafe {
            if Self::isDark() {
                NSAppearanceNameDarkAqua
            } else {
                NSAppearanceNameAqua
            }
        };
        NSAppearance::appearanceNamed(name)
    }
}

// MARK: - Pill buttons

/// Primary and secondary buttons. Filled accent is the current choice;
/// otherwise the control is a light Telegram button with blue label.
///
/// The three states come straight from Telegram's palette: the resting
/// background, `lightButtonBgOver` under the pointer and `lightButtonBgRipple`
/// while it is held down. A button that does not react to the pointer reads
/// as a picture of a button, so the hover state is not optional.
#[derive(Clone, Copy, Debug, Default)]
pub struct Pill {
    pub on: bool,
    pub danger: bool,
}

impl Pill {
    /// The label colour of the button.
    pub fn labelColor(&self, hovered: bool) -> (f64, f64, f64) {
        if self.danger {
            return TG::danger();
        }
        if self.on {
            return TG::onAccent();
        }
        // A light button's label turns to the accent blue under the
        // pointer, which is Telegram's `windowActiveTextFg` behaviour.
        if hovered {
            TG::accent()
        } else {
            TG::link()
        }
    }

    /// The fill colour of the button.
    pub fn fill(&self, pressed: bool, hovered: bool) -> (f64, f64, f64) {
        if self.on {
            if pressed {
                return TG::accentRipple();
            }
            return if hovered { TG::accentOver() } else { TG::accent() };
        }
        if self.danger {
            if pressed {
                return TG::dangerRipple();
            }
            return if hovered { TG::dangerOver() } else { TG::bgOver() };
        }
        if pressed {
            return TG::lightRipple();
        }
        if hovered {
            TG::lightHover()
        } else {
            TG::bgOver()
        }
    }
}
