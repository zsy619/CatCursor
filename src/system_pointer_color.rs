//! The system pointer's own colours.
//!
//! Ported from `Sources/SystemPointerColor.swift`.
//!
//! macOS lets the pointer be recoloured: the arrow is drawn with a fill
//! colour and an outline colour. The system's own settings pane does this
//! through the accessibility interface, which writes three preferences in
//! the `com.apple.universalaccess` domain — `cursorFill`, `cursorOutline`
//! and `cursorIsCustomized` — and then asks the window server to redraw.
//!
//! The colours are read back through the accessibility interface too, so
//! that the application and the system always agree about what colour the
//! pointer is, even if the user changed it in the settings pane.

use std::collections::HashMap;
use std::os::raw::c_void;

use objc2_core_graphics::CGColor;
use objc2_foundation::{NSNumber, NSString, NSUserDefaults};

use objc2::AnyThread;

/// The domain macOS keeps the pointer's settings in.
const DOMAIN: &str = "com.apple.universalaccess";
/// The preference that holds the arrow's fill colour.
const FILL_KEY: &str = "cursorFill";
/// The preference that holds the arrow's outline colour.
const OUTLINE_KEY: &str = "cursorOutline";
/// The preference that says the pointer has been given a colour of its own.
const CUSTOMIZED_KEY: &str = "cursorIsCustomized";

/// The system notification that tells every running process to rebuild
/// the cursor images from the accessibility preferences.
const STATUS_NOTIFICATION: &str = "AXInterfaceCursorStatusDidChangeNotification";

/// A pointer colour, in the components the system stores.
///
/// The `hex` field holds the colour the way the interface shows it, so that
/// the settings and the model can keep it as text.
#[derive(Clone, Debug, PartialEq)]
pub struct Color {
    pub red: f64,
    pub green: f64,
    pub blue: f64,
    pub alpha: f64,
    /// The colour as a hexadecimal string, the way the interface shows it.
    pub hex: String,
}

impl Color {
    /// The colour the system uses when nothing has been chosen.
    pub fn black() -> Color {
        Color::new(0.0, 0.0, 0.0, 1.0)
    }

    /// The outline the system uses when nothing has been chosen.
    pub fn white() -> Color {
        Color::new(1.0, 1.0, 1.0, 1.0)
    }

    /// The colour with the given components.
    pub fn new(red: f64, green: f64, blue: f64, alpha: f64) -> Color {
        fn part(v: f64) -> u32 {
            (v.clamp(0.0, 1.0) * 255.0).round() as u32
        }
        Color {
            red,
            green,
            blue,
            alpha,
            hex: format!(
                "#{:02X}{:02X}{:02X}",
                part(red),
                part(green),
                part(blue)
            ),
        }
    }

    /// The colour from a hexadecimal string, as the interface shows it.
    pub fn from_hex(hex: &str) -> Option<Color> {
        let mut s = hex.to_uppercase();
        if let Some(rest) = s.strip_prefix('#') {
            s = rest.to_string();
        }
        if s.chars().count() != 6 {
            return None;
        }
        let v = u32::from_str_radix(&s, 16).ok()?;
        Some(Color::new(
            ((v & 0xFF0000) >> 16) as f64 / 255.0,
            ((v & 0x00FF00) >> 8) as f64 / 255.0,
            (v & 0x0000FF) as f64 / 255.0,
            1.0,
        ))
    }

    /// The colour as a hexadecimal string, the way the interface shows it.
    pub fn hexString(&self) -> String {
        self.hex.clone()
    }

    /// The colour as the system stores it.
    pub fn dictionary(&self) -> HashMap<String, f64> {
        let mut out = HashMap::new();
        out.insert("red".to_string(), self.red);
        out.insert("green".to_string(), self.green);
        out.insert("blue".to_string(), self.blue);
        out.insert("alpha".to_string(), self.alpha);
        out
    }

    /// The colour read back from the system's own storage.
    pub fn from_dictionary(dictionary: &HashMap<String, f64>) -> Option<Color> {
        let r = *dictionary.get("red")?;
        let g = *dictionary.get("green")?;
        let b = *dictionary.get("blue")?;
        let alpha = *dictionary.get("alpha").unwrap_or(&1.0);
        Some(Color::new(r, g, b, alpha))
    }
}

/// The system pointer's own colours.
pub mod SystemPointerColor {
    use super::*;

    /// The pointer colour, in the components the system stores.
    pub use super::Color;

    /// The colours the pointer had before this application changed them.
    ///
    /// They are kept so that turning the application's own colours off puts
    /// the user's own choice back, rather than the default arrow.
    #[derive(Clone, Debug)]
    pub struct Snapshot {
        pub fill: Color,
        pub outline: Color,
    }

    thread_local! {
        /// The colours the pointer had before this application changed them.
        static SNAPSHOT: std::cell::RefCell<Option<Snapshot>> = const { std::cell::RefCell::new(None) };
    }

    /// The pointer's fill colour, as the system currently has it.
    pub fn fill() -> Color {
        if let Some(c) = axColour("_AXInterfaceCopyCursorColorFill") {
            return c;
        }
        stored(FILL_KEY).unwrap_or_else(Color::black)
    }

    /// The pointer's outline colour, as the system currently has it.
    pub fn outline() -> Color {
        if let Some(c) = axColour("_AXInterfaceCopyCursorColorOutline") {
            return c;
        }
        stored(OUTLINE_KEY).unwrap_or_else(Color::white)
    }

    /// Whether the pointer has been given colours of its own.
    pub fn isCustomized() -> bool {
        if let Some(over) = axIsOverridden() {
            return over();
        }
        if let Some(defaults) = unsafe {
            NSUserDefaults::initWithSuiteName(
                NSUserDefaults::alloc(),
                Some(&NSString::from_str(DOMAIN)),
            )
        } {
            return defaults.boolForKey(&NSString::from_str(CUSTOMIZED_KEY));
        }
        false
    }

    /// Sets the pointer's colours.
    ///
    /// The system's own pane writes three preferences and then asks the
    /// window server to redraw, so that is what happens here too. The
    /// window server caches the pointer's image, so without the redraw the
    /// change would sit in the preferences and never reach the screen.
    pub fn apply(fill: Color, outline: Color) {
        writeColourDictionary(FILL_KEY, &fill.dictionary());
        writeColourDictionary(OUTLINE_KEY, &outline.dictionary());
        writeBoolean(CUSTOMIZED_KEY, true);
        synchronize();
        redraw();
    }

    /// Puts the pointer's own colours back.
    ///
    /// The colours the user had chosen in the system's own settings pane are
    /// put back when there are any. Writing the default black-and-white
    /// instead would throw away a choice the user made themselves, and
    /// there would be no way of getting it back.
    pub fn restoreSystemColors() {
        let snapshot = snapshot();
        let fill = snapshot.as_ref().map(|s| s.fill.clone()).unwrap_or_else(Color::black);
        let outline = snapshot
            .as_ref()
            .map(|s| s.outline.clone())
            .unwrap_or_else(Color::white);
        writeColourDictionary(FILL_KEY, &fill.dictionary());
        writeColourDictionary(OUTLINE_KEY, &outline.dictionary());
        writeBoolean(CUSTOMIZED_KEY, snapshot.is_some());
        synchronize();
        setSnapshot(None);
        redraw();
    }

    /// Remembers the colours the pointer has right now.
    ///
    /// This is called before the application writes its own colours, and
    /// only the first time, so the original is remembered rather than the
    /// application's own choice.
    pub fn rememberCurrentColors() {
        if snapshot().is_some() {
            return;
        }
        if !isCustomized() {
            return;
        }
        setSnapshot(Some(Snapshot {
            fill: fill(),
            outline: outline(),
        }));
    }

    /// The snapshot of the colours the pointer had, if there is one.
    pub fn snapshot() -> Option<Snapshot> {
        SNAPSHOT.with(|s| s.borrow().clone())
    }

    fn setSnapshot(value: Option<Snapshot>) {
        SNAPSHOT.with(|s| *s.borrow_mut() = value);
    }

    /// A colour read straight out of the system's own storage.
    fn stored(key: &str) -> Option<Color> {
        let defaults = unsafe {
            NSUserDefaults::initWithSuiteName(
                NSUserDefaults::alloc(),
                Some(&NSString::from_str(DOMAIN)),
            )
        }?;
        let dict = defaults.dictionaryForKey(&NSString::from_str(key))?;
        let mut out: HashMap<String, f64> = HashMap::new();
        let (keys, values) = dict.to_vecs();
        for (k, v) in keys.iter().zip(values.iter()) {
            let key = k.to_string();
            let v = v.clone();
            if let Ok(number) = v.downcast::<NSNumber>() {
                out.insert(key, number.as_f64());
            }
        }
        Color::from_dictionary(&out)
    }

    /// Writes a colour dictionary where macOS keeps the pointer's colours.
    fn writeColourDictionary(key: &str, value: &HashMap<String, f64>) {
        use objc2_core_foundation::{
            kCFPreferencesAnyHost, kCFPreferencesCurrentUser, CFNumber, CFPreferencesSetValue,
            CFRetained, CFString,
        };
        let keys: Vec<CFRetained<CFString>> = ["red", "green", "blue", "alpha"]
            .iter()
            .map(|k| CFString::from_str(k))
            .collect();
        let values: Vec<CFRetained<CFNumber>> = [
            *value.get("red").unwrap_or(&0.0),
            *value.get("green").unwrap_or(&0.0),
            *value.get("blue").unwrap_or(&0.0),
            *value.get("alpha").unwrap_or(&1.0),
        ]
        .iter()
        .map(|v| CFNumber::new_f64(*v))
        .collect();
        let key_refs: Vec<&CFString> = keys.iter().map(|k| &**k).collect();
        let value_refs: Vec<&CFNumber> = values.iter().map(|v| &**v).collect();
        let dict = objc2_core_foundation::CFDictionary::from_slices(&key_refs, &value_refs);
        let domain = CFString::from_str(DOMAIN);
        let ckey = CFString::from_str(key);
        unsafe {
            CFPreferencesSetValue(
                &ckey,
                Some(&*dict),
                &domain,
                kCFPreferencesCurrentUser,
                kCFPreferencesAnyHost,
            );
        }
    }

    /// Writes a boolean where macOS keeps the pointer's colours.
    fn writeBoolean(key: &str, value: bool) {
        use objc2_core_foundation::{
            kCFPreferencesAnyHost, kCFPreferencesCurrentUser, CFBoolean, CFPreferencesSetValue,
            CFString,
        };
        let domain = CFString::from_str(DOMAIN);
        let ckey = CFString::from_str(key);
        unsafe {
            CFPreferencesSetValue(
                &ckey,
                Some(CFBoolean::new(value) as &CFBoolean),
                &domain,
                kCFPreferencesCurrentUser,
                kCFPreferencesAnyHost,
            );
        }
    }

    /// Asks the preferences daemon to write the changes out at once.
    fn synchronize() {
        use objc2_core_foundation::{
            kCFPreferencesAnyHost, kCFPreferencesCurrentUser, CFPreferencesSynchronize, CFString,
        };
        let domain = CFString::from_str(DOMAIN);
        unsafe {
            let _ = CFPreferencesSynchronize(&domain, kCFPreferencesCurrentUser, kCFPreferencesAnyHost);
        }
    }

    /// Asks the window server and every running application to redraw the pointer.
    ///
    /// The pointer's image is cached in each process by AccessibilityFoundation,
    /// which observes `AXInterfaceCursorStatusDidChangeNotification` on the
    /// distributed notification center. Posting that notification only to
    /// `NotificationCenter.default` stays inside this process, so every other
    /// application keeps the old black-and-white cursors and the pointer
    /// reverts as soon as it leaves this application's window. Hiding and
    /// showing the pointer is kept as a local redraw fallback.
    fn redraw() {
        use objc2_core_foundation::{
            CFNotificationCenterGetDistributedCenter, CFNotificationCenterPostNotification,
            CFString,
        };
        let name = CFString::from_str(STATUS_NOTIFICATION);
        let center = match unsafe { CFNotificationCenterGetDistributedCenter() } {
            Some(c) => c,
            None => {
                crate::system_pointer_size::post_distributed_notification(STATUS_NOTIFICATION);
                crate::system_pointer_size::hide_cursor();
                std::thread::sleep(std::time::Duration::from_micros(120_000));
                crate::system_pointer_size::show_cursor();
                return;
            }
        };
        unsafe {
            CFNotificationCenterPostNotification(
                &center,
                Some(&name),
                std::ptr::null(),
                None,
                true,
            );
        }
        crate::system_pointer_size::post_distributed_notification(STATUS_NOTIFICATION);
        crate::system_pointer_size::hide_cursor();
        // A short pause, so that the window server has put the new image away
        // before the pointer comes back.
        std::thread::sleep(std::time::Duration::from_micros(120_000));
        crate::system_pointer_size::show_cursor();
    }

    /// Reads a colour through the accessibility interface, if it is there.
    fn axColour(name: &str) -> Option<Color> {
        type Copy = unsafe extern "C" fn(*mut c_void, *const objc2_core_foundation::CFString) -> *mut c_void;
        let f = axResolve::<Copy>(name)?;
        let element = axSystemWideElement()?;
        let attr = if name.contains("Outline") { OUTLINE_KEY } else { FILL_KEY };
        let key = objc2_core_foundation::CFString::from_str(attr);
        let raw = unsafe { f(element, &*key) };
        if raw.is_null() {
            return None;
        }
        // The colour is a Core Graphics colour; its components are read here
        // and the object is released again.
        let colour = unsafe {
            let nn = std::ptr::NonNull::new(raw.cast::<CGColor>())?;
            objc2_core_foundation::CFRetained::<CGColor>::from_raw(nn)
        };
        let count = CGColor::number_of_components(Some(&colour));
        if count < 3 {
            return None;
        }
        let comps = CGColor::components(Some(&colour));
        if comps.is_null() {
            return None;
        }
        let c = unsafe { std::slice::from_raw_parts(comps, count) };
        Some(Color::new(
            c[0],
            c[1],
            c[2],
            if count > 3 { c[3] } else { 1.0 },
        ))
    }

    /// Whether the accessibility interface says the pointer is overridden.
    fn axIsOverridden() -> Option<Box<dyn Fn() -> bool>> {
        type Over = unsafe extern "C" fn(*mut c_void) -> bool;
        let f = axResolve::<Over>("_AXInterfaceCursorIsOverridden")?;
        let element = axSystemWideElement()?;
        Some(Box::new(move || unsafe { f(element) }))
    }

    /// The system-wide accessibility element.
    fn axSystemWideElement() -> Option<*mut c_void> {
        type Create = unsafe extern "C" fn() -> *mut c_void;
        let f = axResolve::<Create>("AXUIElementCreateSystemWide")?;
        let element = unsafe { f() };
        if element.is_null() {
            None
        } else {
            Some(element)
        }
    }

    /// Looks a function up in the accessibility framework.
    ///
    /// They are exported by HIServices but are not in the public headers, so
    /// they are looked up at runtime. If the system ever stops providing
    /// them, the colours simply cannot be read, and the application falls
    /// back to the preferences on its own.
    fn axResolve<T: Copy + Sized>(name: &str) -> Option<T> {
        static CACHE: std::sync::OnceLock<std::sync::Mutex<HashMap<String, usize>>> =
            std::sync::OnceLock::new();
        let cache = CACHE.get_or_init(|| std::sync::Mutex::new(HashMap::new()));
        let mut guard = cache.lock().ok()?;
        if let Some(v) = guard.get(name) {
            return if *v == 0 {
                None
            } else {
                Some(unsafe { std::mem::transmute_copy::<usize, T>(v) })
            };
        }
        let path = "/System/Library/Frameworks/ApplicationServices.framework/Versions/A/Frameworks/HIServices.framework/Versions/A/HIServices";
        let cpath = std::ffi::CString::new(path).ok()?;
        let handle = unsafe { libc::dlopen(cpath.as_ptr(), libc::RTLD_LAZY) };
        let cname = std::ffi::CString::new(name).ok()?;
        let sym = if handle.is_null() {
            std::ptr::null_mut()
        } else {
            unsafe { libc::dlsym(handle, cname.as_ptr()) }
        };
        let value = sym as usize;
        guard.insert(name.to_string(), value);
        if value == 0 {
            None
        } else {
            Some(unsafe { std::mem::transmute_copy::<usize, T>(&value) })
        }
    }
}
