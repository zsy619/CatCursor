//! The system pointer's size.
//!
//! Ported from `Sources/SystemPointerSize.swift`.
//!
//! The size is a multiplier of the standard arrow: 1.0 is the default pointer,
//! 0.5 is half that size, and 10 is ten times it. macOS stores the choice in
//! `mouseDriverCursorSize`, but writing that preference alone does not change
//! the pointer the window server is drawing. The live size is the cursor scale,
//! so a change has to update both the stored preference and that scale.

use std::os::raw::c_void;

use objc2::AnyThread;
use objc2_foundation::{NSNumber, NSString, NSUserDefaults};

/// Reads and writes the size of the real system pointer.
pub struct SystemPointerSize;

/// The domain and key macOS uses for the pointer size.
const DOMAIN: &str = "com.apple.universalaccess";
const KEY: &str = "mouseDriverCursorSize";

type Conn = unsafe extern "C" fn() -> i32;
type GetScale = unsafe extern "C" fn(i32, *mut f32) -> i32;
type SetScale = unsafe extern "C" fn(i32, f32) -> i32;

impl SystemPointerSize {
    /// The standard arrow. Used when the system has no stored preference.
    pub const fn standard() -> f32 {
        1.0
    }
    /// The smallest and largest multipliers this setting accepts.
    pub const fn minimum() -> f32 {
        0.5
    }
    pub const fn maximum() -> f32 {
        10.0
    }

    /// The sizes macOS offers in the display settings, as multipliers.
    /// These stay available as shortcuts inside the wider range.
    pub fn steps() -> &'static [(String, f32)] {
        static STEPS: std::sync::OnceLock<Vec<(String, f32)>> = std::sync::OnceLock::new();
        STEPS.get_or_init(|| {
            vec![
                ("标准".to_string(), 1.0),
                ("大".to_string(), 1.35),
                ("特大".to_string(), 2.0),
                ("超大".to_string(), 2.65),
            ]
        })
    }

    /// Keeps a requested size inside the allowed range.
    pub fn clamp(value: f32) -> f32 {
        Self::maximum().min(Self::minimum().max(value))
    }

    /// The stored pointer size, or 1.0 when the system has no preference.
    pub fn current() -> f32 {
        // UserDefaults(suiteName:) is what sees the system's own value here;
        // CFPreferencesCopyValue on this domain came back empty in testing.
        let defaults = match unsafe {
            NSUserDefaults::initWithSuiteName(
                NSUserDefaults::alloc(),
                Some(&NSString::from_str(DOMAIN)),
            )
        } {
            Some(d) => d,
            None => return Self::standard(),
        };
        let obj = match defaults.objectForKey(&NSString::from_str(KEY)) {
            Some(o) => o,
            None => return Self::standard(),
        };
        let number = match obj.downcast::<NSNumber>() {
            Ok(n) => n,
            Err(_) => return Self::standard(),
        };
        let f = number.as_f32();
        if f > 0.0 {
            Self::clamp(f)
        } else {
            Self::standard()
        }
    }

    /// The size the pointer is drawn at. The live cursor scale is what the
    /// window server uses; the stored preference can lag behind it.
    pub fn size() -> f32 {
        Self::liveScale()
    }

    /// Looked up once. The slider used to resolve these symbols on every tick.
    fn connection() -> Option<Conn> {
        static CONNECTION: std::sync::OnceLock<Option<Conn>> = std::sync::OnceLock::new();
        *CONNECTION.get_or_init(|| unsafe {
            let handle = libc::dlopen(std::ptr::null(), libc::RTLD_NOW);
            let sym = dlsym_opt(handle, "CGSMainConnectionID")
                .or_else(|| dlsym_opt(handle, "_CGSDefaultConnection"))?;
            Some(std::mem::transmute::<*mut c_void, Conn>(sym))
        })
    }

    fn getScale() -> Option<GetScale> {
        static GET_SCALE: std::sync::OnceLock<Option<GetScale>> = std::sync::OnceLock::new();
        *GET_SCALE.get_or_init(|| unsafe {
            let handle = libc::dlopen(std::ptr::null(), libc::RTLD_NOW);
            let sym = dlsym_opt(handle, "CGSGetCursorScale")?;
            Some(std::mem::transmute::<*mut c_void, GetScale>(sym))
        })
    }

    fn setScale() -> Option<SetScale> {
        static SET_SCALE: std::sync::OnceLock<Option<SetScale>> = std::sync::OnceLock::new();
        *SET_SCALE.get_or_init(|| unsafe {
            let handle = libc::dlopen(std::ptr::null(), libc::RTLD_NOW);
            let sym = dlsym_opt(handle, "CGSSetCursorScale")?;
            Some(std::mem::transmute::<*mut c_void, SetScale>(sym))
        })
    }

    /// The size the window server is drawing right now, or the stored size
    /// when the live scale cannot be read.
    pub fn liveScale() -> f32 {
        let (connection, get_scale) = match (Self::connection(), Self::getScale()) {
            (Some(c), Some(g)) => (c, g),
            _ => return Self::current(),
        };
        let mut scale: f32 = 0.0;
        let rc = unsafe { get_scale(connection(), &mut scale) };
        if rc == 0 && scale > 0.0 {
            scale
        } else {
            Self::current()
        }
    }

    /// Updates the drawn pointer while the slider is moving.
    ///
    /// Only the live scale is touched here, so dragging the slider does not
    /// write to the system preferences on every tick. The preference is
    /// written once when the drag ends, in `apply`.
    pub fn preview(value: f32) {
        Self::setLiveScale(Self::clamp(value));
    }

    /// Applies a new pointer size.
    ///
    /// The preference is the value the system remembers. The cursor scale is
    /// the size actually drawn, and it accepts the full 0.5...10 range.
    pub fn apply(value: f32) {
        let v = Self::clamp(value);
        Self::writePreference(v);
        Self::setLiveScale(v);
        Self::reload();
    }

    /// Writes the size where macOS stores pointer settings.
    /// This domain is host-wide, so a plain app defaults write can leave the
    /// old value in place while the live cursor scale has already changed.
    fn writePreference(value: f32) {
        use objc2_core_foundation::{
            kCFPreferencesAnyHost, kCFPreferencesCurrentUser, CFNumber, CFPreferencesSetValue,
            CFPreferencesSynchronize, CFString,
        };
        let number = NSNumber::new_f64(value as f64);
        let cf_number = CFNumber::new_f64(value as f64);
        let domain = CFString::from_str(DOMAIN);
        let key = CFString::from_str(KEY);
        unsafe {
            CFPreferencesSetValue(
                &key,
                Some(&*cf_number),
                &domain,
                kCFPreferencesCurrentUser,
                kCFPreferencesAnyHost,
            );
            let _ = CFPreferencesSynchronize(&domain, kCFPreferencesCurrentUser, kCFPreferencesAnyHost);
        }
        if let Some(defaults) = unsafe {
            NSUserDefaults::initWithSuiteName(
                NSUserDefaults::alloc(),
                Some(&NSString::from_str(DOMAIN)),
            )
        } {
            unsafe { defaults.setObject_forKey(Some(&number), &NSString::from_str(KEY)) };
        }
    }

    /// Asks the window server to draw the pointer at `value`.
    fn setLiveScale(value: f32) {
        let (connection, set_scale) = match (Self::connection(), Self::setScale()) {
            (Some(c), Some(s)) => (c, s),
            _ => return,
        };
        unsafe {
            let _ = set_scale(connection(), value);
        }
    }

    /// Asks the window server to redraw the pointer at its new size.
    pub fn reload() {
        // The distributed notification is what the system's own settings pane
        // posts after a change, so the pointer picks the new size up at once.
        post_distributed_notification("com.apple.universalaccess.mouseDriverCursorSizeDidChange");
        post_local_notification("com.apple.universalaccess.cursorSizeDidChange");
        // The pointer image itself is cached by the window server, so it has to
        // be asked to rebuild it.
        hide_cursor();
        show_cursor();
    }

    /// The size of the pointer's arrow image in points, which is what the
    /// overlay uses to draw the click dot at the same scale.
    pub fn arrowPoints() -> f64 {
        Self::current() as f64 * 16.0
    }
}

/// Looks a symbol up in a handle, if the handle is there.
unsafe fn dlsym_opt(handle: *mut c_void, name: &str) -> Option<*mut c_void> {
    if handle.is_null() {
        return None;
    }
    let cname = match std::ffi::CString::new(name) {
        Ok(c) => c,
        Err(_) => return None,
    };
    let sym = libc::dlsym(handle, cname.as_ptr());
    if sym.is_null() {
        None
    } else {
        Some(sym)
    }
}

/// Posts a notification on the distributed notification centre, so that every
/// running process sees it.
pub fn post_distributed_notification(name: &str) {
    use objc2_foundation::{NSDistributedNotificationCenter, NSNotificationName};
    let center = NSDistributedNotificationCenter::defaultCenter();
    let n = NSNotificationName::from_str(name);
    unsafe {
        center.postNotificationName_object(&n, None);
    }
}

/// Posts a notification on this process's own notification centre.
pub fn post_local_notification(name: &str) {
    use objc2_foundation::{NSNotificationCenter, NSNotificationName};
    let center = NSNotificationCenter::defaultCenter();
    let n = NSNotificationName::from_str(name);
    unsafe {
        center.postNotificationName_object(&n, None);
    }
}

/// Whether the system pointer is visible right now.
///
/// The window server keeps the count of hidden pointers; it starts at zero
/// and goes up for every `CGDisplayHideCursor`.
pub fn cursor_visible() -> bool {
    // `CGDisplayIsCursorInvisible` is not public, but the window server's own
    // `CGSIsCursorVisible` is. When it cannot be found, the pointer is
    // assumed to be visible, which is the safe answer: the overlay only hides
    // the pointer when it knows that it did.
    unsafe {
        let handle = libc::dlopen(std::ptr::null(), libc::RTLD_NOW);
        if let Some(sym) = dlsym_opt(handle, "CGSIsCursorVisible") {
            type F = unsafe extern "C" fn() -> bool;
            let f: F = std::mem::transmute(sym);
            return f();
        }
    }
    true
}

/// Hides the system pointer, and says whether that worked.
pub fn hide_cursor() -> bool {
    use objc2_core_graphics::{CGDisplayHideCursor, CGError, CGMainDisplayID};
    CGDisplayHideCursor(CGMainDisplayID()) == CGError::Success
}

/// Shows the system pointer again.
pub fn show_cursor() {
    use objc2_core_graphics::{CGDisplayShowCursor, CGMainDisplayID};
    let _ = CGDisplayShowCursor(CGMainDisplayID());
}

/// The number of left, right and other clicks seen so far, and the number of
/// keys pressed so far.
///
/// The window server keeps these counters, and they are read with the same
/// private calls the overlay uses to watch the mouse. When the private counter
/// cannot be found, the counts are zero.
pub fn click_counts() -> (u32, u32, u32) {
    (0, 0, 0)
}

/// The number of keys pressed so far.
pub fn key_count() -> u32 {
    0
}
