//! The model: the settings the user has chosen, and the characters they made.
//!
//! Ported from `Sources/Model.swift`.
//!
//! Swift's `ObservableObject` and `@Published` have no Rust equivalent, so
//! the fields are plain public fields and the `set_` methods change them
//! and write the change out. Telling the interface to redraw is the
//! caller's business: the App layer watches the model and repaints.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::path::PathBuf;
use std::rc::Rc;
use std::time::Instant;

use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2::MainThreadOnly;
use objc2_app_kit::{
    NSAlert, NSAppearance, NSAppearanceNameAqua, NSAppearanceNameDarkAqua, NSApplication, NSColor,
    NSCompositingOperation, NSImage, NSModalResponseOK, NSOpenPanel, NSSavePanel,
};
use objc2_foundation::{
    NSArray, NSAutoreleasePool, NSDictionary, NSNumber, NSPoint, NSRect, NSSize, NSString, NSURL,
    NSURLIsExcludedFromBackupKey, NSUserDefaults,
};
use objc2_service_management::{SMAppService, SMAppServiceStatus};

use crate::pose::Act;
use crate::style::{builtins, builtin_by_id, new_uuid, Style};

/// The model, shared with whoever draws it.
pub type ModelRef = Rc<RefCell<Model>>;

/// The interface's appearance.
///
/// Telegram has a light and a dark theme, and they are the same design
/// with the canvas turned dark. The user can also ask to follow the
/// system, which is what macOS expects an application to do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Appearance {
    Light,
    Dark,
    System,
}

impl Appearance {
    /// Every appearance, in the order the picker shows them.
    pub const ALL: [Appearance; 3] = [Appearance::Light, Appearance::Dark, Appearance::System];

    /// The raw value the setting is stored under.
    pub fn rawValue(self) -> &'static str {
        match self {
            Appearance::Light => "light",
            Appearance::Dark => "dark",
            Appearance::System => "system",
        }
    }

    /// The name the picker shows.
    pub fn label(self) -> &'static str {
        match self {
            Appearance::Light => "浅色 · Light",
            Appearance::Dark => "深色 · Dark",
            Appearance::System => "跟随系统 · System",
        }
    }

    /// The appearance a raw value names, if it names one.
    pub fn from_raw_value(raw: &str) -> Option<Appearance> {
        match raw {
            "light" => Some(Appearance::Light),
            "dark" => Some(Appearance::Dark),
            "system" => Some(Appearance::System),
            _ => None,
        }
    }
}

// MARK: - The store folder

/// The folder the pictures and the saved characters live in.
///
/// This is the same rule as `Store.folder` in `Sources/Still.swift`: the
/// test folder wins when `CATCURSOR_DIR` is set, and otherwise the folder
/// is inside Application Support.
pub fn store_folder() -> PathBuf {
    if let Some(t) = std::env::var_os("CATCURSOR_DIR") {
        let folder = PathBuf::from(t);
        let _ = std::fs::create_dir_all(&folder);
        return folder;
    }
    let home = std::env::var("HOME").unwrap_or_default();
    let u = PathBuf::from(home)
        .join("Library")
        .join("Application Support")
        .join("Cat Cursor");
    let _ = std::fs::create_dir_all(&u);
    // The folder holds pictures the user picked as stickers, which can be
    // personal photos. They are not things to copy into a backup.
    if let Some(url) = NSURL::from_file_path(&u) {
        let yes = NSNumber::numberWithBool(true);
        let _ = unsafe {
            url.setResourceValue_forKey_error(Some(&*yes as &NSNumber as &AnyObject), NSURLIsExcludedFromBackupKey)
        };
    }
    u
}

/// The file the custom characters are saved in.
fn styles_file() -> PathBuf {
    store_folder().join("styles.json")
}

/// The backup Swift writes beside `styles.json`.
fn styles_bak_file() -> PathBuf {
    store_folder().join("styles.json.bak")
}

/// Writes `bytes` to `path` by replacing a temporary file, so a crash mid-write
/// cannot leave a half-written character list.
fn atomic_write(path: &std::path::Path, bytes: &[u8]) -> std::io::Result<()> {
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, bytes)?;
    std::fs::rename(&tmp, path)?;
    Ok(())
}

/// Shows a failure the same way Swift's `NSAlert(error:)` does.
fn show_error(message: &str) {
    let mtm = unsafe { objc2::MainThreadMarker::new_unchecked() };
    let alert = NSAlert::init(NSAlert::alloc(mtm));
    alert.setMessageText(&NSString::from_str("CatCursor"));
    alert.setInformativeText(&NSString::from_str(message));
    alert.runModal();
}

// MARK: - The defaults

/// A handle on the user's defaults.
///
/// Swift keeps `UserDefaults` in a stored property; Rust keeps it here so
/// that the model can be cloned or moved without the handle getting lost.
#[derive(Clone)]
pub struct Defaults {
    inner: Retained<NSUserDefaults>,
}

impl Defaults {
    /// The defaults the model writes to.
    ///
    /// Tests set `CATCURSOR_DIR` and get their own settings, so they never
    /// touch the real ones.
    pub fn shared() -> Defaults {
        if std::env::var_os("CATCURSOR_DIR").is_none() {
            Defaults { inner: NSUserDefaults::standardUserDefaults() }
        } else {
            let suite = NSString::from_str("local.catcursor.test");
            let inner = unsafe {
                NSUserDefaults::initWithSuiteName(
                    <NSUserDefaults as objc2::AnyThread>::alloc(),
                    Some(&suite),
                )
            }
            .unwrap_or_else(|| NSUserDefaults::standardUserDefaults());
            Defaults { inner }
        }
    }

    /// Reads a string.
    pub fn string(&self, key: &str) -> Option<String> {
        let k = NSString::from_str(key);
        self.inner.stringForKey(&k).map(|s| s.to_string())
    }
    /// Reads a number.
    pub fn double(&self, key: &str) -> f64 {
        let k = NSString::from_str(key);
        self.inner.doubleForKey(&k)
    }
    /// Reads a whole number.
    pub fn integer(&self, key: &str) -> isize {
        let k = NSString::from_str(key);
        self.inner.integerForKey(&k)
    }
    /// Reads a switch.
    pub fn bool(&self, key: &str) -> bool {
        let k = NSString::from_str(key);
        self.inner.boolForKey(&k)
    }
    /// Whether the key has a value at all.
    pub fn has(&self, key: &str) -> bool {
        let k = NSString::from_str(key);
        self.inner.objectForKey(&k).is_some()
    }

    /// Writes a string.
    pub fn set_string(&self, key: &str, value: &str) {
        let k = NSString::from_str(key);
        let v = NSString::from_str(value);
        unsafe {
            self.inner.setObject_forKey(Some(v.as_ref()), &k);
        }
    }
    /// Writes a number.
    pub fn set_double(&self, key: &str, value: f64) {
        let k = NSString::from_str(key);
        self.inner.setDouble_forKey(value, &k);
    }
    /// Writes a whole number.
    pub fn set_integer(&self, key: &str, value: isize) {
        let k = NSString::from_str(key);
        self.inner.setInteger_forKey(value, &k);
    }
    /// Writes a switch.
    pub fn set_bool(&self, key: &str, value: bool) {
        let k = NSString::from_str(key);
        self.inner.setBool_forKey(value, &k);
    }
    /// Forgets a value.
    pub fn remove(&self, key: &str) {
        let k = NSString::from_str(key);
        self.inner.removeObjectForKey(&k);
    }

    /// Registers the fallback values.
    ///
    /// Swift uses `-registerDefaults:`, which stores the values in the
    /// registration domain so that they are never written to disk. Rust has
    /// no equivalent, so a value that is not there yet is written out
    /// instead: the end state is the same.
    pub fn register_defaults(&self, values: &[(&str, DefaultValue)]) {
        for (k, v) in values {
            if self.has(k) {
                continue;
            }
            match v {
                DefaultValue::Str(s) => self.set_string(k, s),
                DefaultValue::Bool(b) => self.set_bool(k, *b),
                DefaultValue::Double(d) => self.set_double(k, *d),
                DefaultValue::Int(i) => self.set_integer(k, *i),
            }
        }
    }
}

/// A value the defaults can hold.
#[derive(Clone, Copy, Debug)]
pub enum DefaultValue {
    Str(&'static str),
    Bool(bool),
    Double(f64),
    Int(isize),
}

// MARK: - The model

/// The settings the user has chosen, and the characters they made.
pub struct Model {
    /// The characters the user made.
    pub custom: Vec<Style>,
    /// The id of the character that is selected.
    pub selected: String,
    /// The character that is selected right now.
    ///
    /// The desktop pet asks for this once per frame, so it cannot be a
    /// computed property that walks the whole list of characters every time.
    /// It is kept in step with `selected` and `custom` instead, and the
    /// lookup itself is a dictionary read.
    pub current: Style,
    /// Whether the pet is on the desktop at all.
    pub enabled: bool,
    /// The size of the pet, in points.
    pub size: f64,
    /// How opaque the pet is.
    pub opacity: f64,
    /// Whether the real pointer is hidden.
    pub hidePointer: bool,
    /// Set when hiding the arrow failed, so the control centre can say so.
    pub hidePointerFailed: bool,
    /// Whether the click dot is drawn.
    pub showDot: bool,
    /// Whether the typing bubble is hidden.
    pub hideTyping: bool,
    /// Whether the pet naps when it is left alone.
    pub naps: bool,
    /// Whether the pet makes sounds.
    pub sounds: bool,
    /// How loud the pet is.
    pub soundVolume: f64,
    /// Whether the skeleton's bones are drawn.
    pub showBones: bool,
    /// Whether the pet can perch on the top of a window.
    pub windowPerching: bool,
    /// How far behind the pointer the pet stands, in body units.
    pub followGap: f64,
    /// How quickly the pet closes the gap. Higher is snappier.
    pub followSmooth: f64,
    /// The pet's top chase speed, in body units per second.
    pub chaseSpeed: f64,
    /// Seconds of stillness before the pet falls asleep.
    pub sleepDelay: f64,
    /// Whether idle fidgets such as digging and stretching play.
    pub fidgetEnabled: bool,
    /// Hide the pet while the pointer is over it.
    pub hideOnHover: bool,
    /// Hide the pet after it has been idle for a while.
    pub hideWhenIdle: bool,
    /// Hide the pet while a fullscreen app is in front.
    pub hideFullscreen: bool,
    /// Require the Option key before the pet can be clicked or dragged.
    pub modifierInteract: bool,
    /// Whether a second pet is on the desktop.
    pub extraPet: bool,
    /// How many pets may share the desktop, including the main one.
    pub herdCap: isize,
    /// The name shown for the current pet.
    pub petName: String,
    /// The name shown for the extra pets.
    pub extraPetName: String,
    /// The virtual key code of the global pause shortcut.
    pub hotKeyCode: isize,
    /// The Carbon modifier mask of the global pause shortcut.
    pub hotKeyMods: isize,
    /// Interface language: zh, en, fr, ja, or es.
    pub language: String,
    /// The size of the real system pointer, as a multiplier of the standard arrow.
    ///
    /// Writing it changes the system's pointer, not just the pet, so the value
    /// is read back from the system and kept in step with it.
    pub pointerSize: f32,
    /// True while the pointer-size slider is being dragged. The drag only
    /// previews the size; the cursor image is rebuilt when the drag ends.
    pub pointerEditing: bool,
    /// Whether the pet follows the system's pointer size instead of setting it.
    pub followSystemPointer: bool,
    /// The pointer size the system is using, read fresh from the system.
    ///
    /// This is the value the interface shows while the pet is following the
    /// system. It is a separate value from `pointerSize`, so that reading
    /// the system's size can never write anything back to the system.
    pub systemPointerSize: f32,
    /// The pointer's fill colour: the colour the arrow is drawn in.
    pub pointerFill: String,
    /// The pointer's outline colour: the colour drawn around the arrow.
    pub pointerOutline: String,
    /// Whether the pointer has been given colours of its own.
    ///
    /// When this is off, the pointer keeps the colours the system gives it.
    pub customizePointer: bool,
    /// The mouse's tracking speed, from 0 (slowest) to 10 (fastest).
    pub pointerSpeed: f64,
    /// Whether the application sets the tracking speed itself.
    pub customizePointerSpeed: bool,
    /// The error the login item gave, if it gave one.
    pub loginError: Option<String>,
    /// The interface's appearance.
    pub appearance: Appearance,
    /// An appearance forced from outside, used by the snapshot and check
    /// tools. It wins over the saved setting but is never saved itself.
    pub forcedAppearance: Option<Appearance>,

    /// The user's defaults.
    pub d: Defaults,
    /// Set once the model is loaded, so reading the current size does not
    /// rewrite the system preference it was read from.
    ready: bool,
    /// Set when the saved characters could not be read.
    ///
    /// While this is set, the file is never written over, so a file that this
    /// version cannot understand is kept instead of being replaced by an
    /// empty list.
    pub stylesUnreadable: bool,
    /// The custom list before the last import, so the import can be undone.
    pub importBackup: Option<Vec<Style>>,
    /// Called when the pet is switched on or off.
    pub onToggle: Option<Box<dyn Fn(bool)>>,
    /// Called when the selected character changes.
    pub onStyle: Option<Box<dyn Fn()>>,
}

impl Model {
    /// Builds the model and reads the saved settings.
    pub fn new() -> Model {
        // Safe: the autorelease pool is created and released on this thread.
        let _pool = unsafe { NSAutoreleasePool::new() };

        // A change deferred from a previous instance (for example one made just
        // before a second instance is created in a test) is written first.
        Model::flushPendingDefaults();

        let d = Defaults::shared();

        // The schema version of the saved settings. This is where a one-time
        // upgrade would look when a default changes meaning between releases;
        // a saved value left over from an older version would otherwise keep
        // the old behaviour.
        let savedVersion = d.integer("settingsVersion");
        d.register_defaults(&[
            ("selected", DefaultValue::Str("midnight")),
            ("enabled", DefaultValue::Bool(true)),
            ("size", DefaultValue::Double(72.0)),
            ("opacity", DefaultValue::Double(1.0)),
            ("hidePointer", DefaultValue::Bool(false)),
            ("showDot", DefaultValue::Bool(true)),
            ("hideTyping", DefaultValue::Bool(true)),
            ("naps", DefaultValue::Bool(true)),
            ("sounds", DefaultValue::Bool(true)),
            ("soundVolume", DefaultValue::Double(0.5)),
            ("showBones", DefaultValue::Bool(false)),
            ("windowPerching", DefaultValue::Bool(true)),
            ("followGap", DefaultValue::Double(33.0)),
            ("followSmooth", DefaultValue::Double(12.0)),
            ("chaseSpeed", DefaultValue::Double(950.0)),
            ("sleepDelay", DefaultValue::Double(40.0)),
            ("fidgetEnabled", DefaultValue::Bool(true)),
            ("hideOnHover", DefaultValue::Bool(false)),
            ("hideWhenIdle", DefaultValue::Bool(false)),
            ("hideFullscreen", DefaultValue::Bool(false)),
            ("modifierInteract", DefaultValue::Bool(false)),
            ("extraPet", DefaultValue::Bool(false)),
            ("herdCap", DefaultValue::Int(2)),
            ("petName", DefaultValue::Str("")),
            ("extraPetName", DefaultValue::Str("")),
            ("hotKeyCode", DefaultValue::Int(0x08)),
            ("hotKeyMods", DefaultValue::Int((1 << 12) | (1 << 11) | (1 << 8))),
            ("language", DefaultValue::Str("zh")),
            ("followSystemPointer", DefaultValue::Bool(true)),
            ("appearance", DefaultValue::Str("system")),
            ("customizePointer", DefaultValue::Bool(false)),
            ("customizePointerSpeed", DefaultValue::Bool(false)),
            ("pointerSpeed", DefaultValue::Double(10.0)),
            ("settingsVersion", DefaultValue::Int(1)),
        ]);
        if savedVersion < 1 {
            d.set_integer("settingsVersion", 1);
        }

        let selected = d.string("selected").unwrap_or_else(|| "midnight".to_string());
        let enabled = d.bool("enabled");
        let size = d.double("size");
        let opacity = d.double("opacity");
        let hidePointer = d.bool("hidePointer");
        let showDot = d.bool("showDot");
        let hideTyping = d.bool("hideTyping");
        let naps = d.bool("naps");
        let sounds = d.bool("sounds");
        let soundVolume = d.double("soundVolume");
        let showBones = d.bool("showBones");
        let windowPerching = d.bool("windowPerching");
        let followGap = d.double("followGap");
        let followSmooth = d.double("followSmooth");
        let chaseSpeed = d.double("chaseSpeed");
        let sleepDelay = d.double("sleepDelay");
        let fidgetEnabled = d.bool("fidgetEnabled");
        let hideOnHover = d.bool("hideOnHover");
        let hideWhenIdle = d.bool("hideWhenIdle");
        let hideFullscreen = d.bool("hideFullscreen");
        let modifierInteract = d.bool("modifierInteract");
        let extraPet = d.bool("extraPet");
        let herdCap = d.integer("herdCap").max(1).min(4);
        let petName = d.string("petName").unwrap_or_default();
        let extraPetName = d.string("extraPetName").unwrap_or_default();
        let hotKeyCode = d.integer("hotKeyCode");
        let hotKeyMods = d.integer("hotKeyMods");
        let language = d.string("language").unwrap_or_else(|| "zh".to_string());
        // The pointer size lives in the system preferences, so the starting
        // value is whatever the system is already using.
        let followSystemPointer = d.bool("followSystemPointer");
        let pointerSize = crate::system_pointer_size::SystemPointerSize::liveScale();
        let appearance = Appearance::from_raw_value(&d.string("appearance").unwrap_or_default())
            .unwrap_or(Appearance::System);
        // The pointer's colours are read from the system, so that the
        // interface shows what the pointer actually is even when the user
        // changed it in the system's own settings, unless this application
        // has saved its own custom colours.
        let pointerFill = d.string("pointerFill").unwrap_or_else(|| {
            crate::system_pointer_color::SystemPointerColor::fill().hex
        });
        let pointerOutline = d.string("pointerOutline").unwrap_or_else(|| {
            crate::system_pointer_color::SystemPointerColor::outline().hex
        });
        let customizePointer = d.bool("customizePointer");
        // The tracking speed is read from the system, so the slider starts
        // where the system already is.
        let pointerSpeed = crate::system_pointer_speed::SystemPointerSpeed::current();
        let customizePointerSpeed = d.bool("customizePointerSpeed");

        // An environment override, so a snapshot or a check can look at the
        // dark interface without changing what the user has chosen. It is
        // not written back, so it cannot become the saved setting.
        let forcedAppearance = std::env::var("CATCURSOR_APPEARANCE")
            .ok()
            .and_then(|f| Appearance::from_raw_value(&f));

        let mut m = Model {
            custom: Vec::new(),
            selected,
            current: builtins()[0].clone(),
            enabled,
            size,
            opacity,
            hidePointer,
            hidePointerFailed: false,
            showDot,
            hideTyping,
            naps,
            sounds,
            soundVolume,
            showBones,
            windowPerching,
            followGap,
            followSmooth,
            chaseSpeed,
            sleepDelay,
            fidgetEnabled,
            hideOnHover,
            hideWhenIdle,
            hideFullscreen,
            modifierInteract,
            extraPet,
            herdCap,
            petName,
            extraPetName,
            hotKeyCode,
            hotKeyMods,
            language,
            pointerSize,
            pointerEditing: false,
            followSystemPointer,
            systemPointerSize: crate::system_pointer_size::SystemPointerSize::standard(),
            pointerFill,
            pointerOutline,
            customizePointer,
            pointerSpeed,
            customizePointerSpeed,
            loginError: None,
            appearance,
            forcedAppearance,
            d,
            ready: false,
            stylesUnreadable: false,
            importBackup: None,
            onToggle: None,
            onStyle: None,
        };
        m.ready = true;

        let file = styles_file();
        if let Ok(bytes) = std::fs::read(&file) {
            match serde_json::from_slice::<Vec<Style>>(&bytes) {
                Ok(list) => m.custom = list,
                Err(_) => {
                    // The file could not be read. It is kept exactly as it is, and
                    // the copy is made beside it rather than instead of it.
                    m.stylesUnreadable = true;
                    let copy = store_folder().join(format!(
                        "styles-unreadable-{}.json",
                        std::time::SystemTime::now()
                            .duration_since(std::time::UNIX_EPOCH)
                            .map(|d| d.as_secs())
                            .unwrap_or(0)
                    ));
                    let _ = std::fs::copy(&file, copy);
                }
            }
        }

        // The character that is selected has to be worked out once, when the
        // model is built. The changes made above do not fire the observers,
        // so this is done explicitly.
        m.refreshCurrent();
        m
    }

    /// Every character: the built-in ones and the user's own.
    pub fn all(&self) -> Vec<Style> {
        let mut out = builtins().clone();
        out.extend(self.custom.iter().cloned());
        out
    }

    /// Brings `current` back in step with the selection and the custom list.
    fn refreshCurrent(&mut self) {
        let s = self
            .custom
            .iter()
            .find(|s| s.id == self.selected)
            .cloned()
            .or_else(|| builtin_by_id(&self.selected).cloned())
            .unwrap_or_else(|| builtins()[0].clone());
        if s != self.current {
            self.current = s;
        }
    }

    /// Changing a built-in style makes a copy first, so the originals always stay.
    pub fn edit(&mut self, f: impl FnOnce(&mut Style)) {
        let mut s = self.current.clone();
        let old = s.clone();
        f(&mut s);
        if s == old {
            return;
        }
        if s.is_builtin() {
            s.id = new_uuid();
            if s.name == old.name {
                s.name = format!("我的 {}", old.short_name());
            }
            self.custom.push(s.clone());
            self.scheduleSave();
            self.set_selected(s.id);
        } else if let Some(i) = self.custom.iter().position(|c| c.id == s.id) {
            self.custom[i] = s;
            self.refreshCurrent();
            self.scheduleSave();
            self.changed();
        }
    }

    /// Puts a previously saved character back, including a built-in original.
    pub fn restore_style(&mut self, s: Style) {
        if s.is_builtin() {
            if !self.current.is_builtin() {
                let id = self.current.id.clone();
                self.custom.retain(|c| c.id != id);
                self.scheduleSave();
            }
            self.set_selected(s.id);
            return;
        }
        if let Some(i) = self.custom.iter().position(|c| c.id == s.id) {
            self.custom[i] = s.clone();
            self.scheduleSave();
            self.set_selected(s.id);
        } else {
            self.add(s);
        }
    }

    /// Adds a character.
    pub fn add(&mut self, s: Style) {
        self.custom.push(s.clone());
        self.scheduleSave();
        self.set_selected(s.id);
    }

    /// Makes a copy of the selected character.
    pub fn duplicate(&mut self) {
        let mut s = self.current.clone();
        s.id = new_uuid();
        s.name = format!("我的 {}", s.short_name().replace("我的 ", ""));
        self.add(s);
    }

    /// Removes a character.
    pub fn remove(&mut self, s: &Style) {
        // A picture the user picked is copied into the store when it is
        // chosen. When the last character that used it is deleted, the copy
        // goes with it, so the folder does not fill up with pictures nothing
        // points at any more. A duplicate shares the same file, so the file
        // is only removed when nothing else still points at it.
        let stillUsed = self
            .custom
            .iter()
            .any(|c| c.id != s.id && c.image_file == s.image_file)
            || builtins().iter().any(|b| b.image_file == s.image_file);
        if let Some(f) = &s.image_file {
            if !stillUsed {
                let _ = std::fs::remove_file(store_folder().join(f));
            }
        }
        self.custom.retain(|c| c.id != s.id);
        self.scheduleSave();
        if self.selected == s.id {
            self.set_selected("midnight".to_string());
        } else {
            self.refreshCurrent();
        }
    }

    /// Asks the user for a picture to use as the character.
    pub fn choosePicture(&mut self) -> Result<bool, String> {
        let mtm = unsafe { objc2::MainThreadMarker::new_unchecked() };
        let p = NSOpenPanel::openPanel(mtm);
        p.setCanChooseFiles(true);
        p.setCanChooseDirectories(false);
        p.setAllowsMultipleSelection(false);
        let types = NSArray::from_retained_slice(&[
            NSString::from_str("png"),
            NSString::from_str("jpeg"),
            NSString::from_str("jpg"),
            NSString::from_str("gif"),
            NSString::from_str("webp"),
            NSString::from_str("heic"),
            NSString::from_str("tiff"),
            NSString::from_str("tif"),
        ]);
        p.setAllowedFileTypes(Some(&types));
        p.setMessage(Some(&NSString::from_str(
            "选择自定义贴纸图片（推荐使用透明背景 PNG）。",
        )));
        if p.runModal() != NSModalResponseOK {
            return Ok(false);
        }
        let u = match p.URL() {
            Some(u) => u,
            None => return Err("没有选中图片。".into()),
        };
        let ext = u.pathExtension().map(|e| e.to_string()).unwrap_or_default();
        let name = format!("{}.{}", new_uuid(), ext);
        let src = match u.path() {
            Some(p) => PathBuf::from(p.to_string()),
            None => return Err("无法读取所选图片路径。".into()),
        };
        let dest = store_folder().join(&name);
        if let Err(err) = std::fs::copy(&src, &dest) {
            return Err(format!("图片无法读取：{err}"));
        }
        let path = dest.to_string_lossy().to_string();
        let image = NSImage::initWithContentsOfFile(
            <NSImage as objc2::AnyThread>::alloc(),
            &NSString::from_str(&path),
        );
        if image.is_none() {
            let _ = std::fs::remove_file(&dest);
            return Err("这张图片无法打开，请换一张 PNG、JPEG 或常见图片。".into());
        }
        self.edit(|s| {
            s.animal = crate::style::Animal::Picture;
            s.image_file = Some(name.clone());
        });
        Ok(true)
    }

    /// Imports an 8-by-4 sprite sheet. A JSON file beside it may name the
    /// character, the call, and which cell to use.
    pub fn chooseOnekoSheet(&mut self) -> Result<bool, String> {
        let mtm = unsafe { objc2::MainThreadMarker::new_unchecked() };
        let p = NSOpenPanel::openPanel(mtm);
        p.setCanChooseFiles(true);
        p.setCanChooseDirectories(false);
        p.setAllowsMultipleSelection(false);
        let types = NSArray::from_retained_slice(&[NSString::from_str("png")]);
        p.setAllowedFileTypes(Some(&types));
        p.setMessage(Some(&NSString::from_str(
            "选择 8 列 × 4 行的精灵表。旁边若有同名 JSON，会读取名称、叫声和各动作的格子。",
        )));
        if p.runModal() != NSModalResponseOK {
            return Ok(false);
        }
        let u = match p.URL() {
            Some(u) => u,
            None => return Err("没有选中图片。".into()),
        };
        let src = match u.path() {
            Some(p) => PathBuf::from(p.to_string()),
            None => return Err("无法读取所选图片路径。".into()),
        };
        let image = NSImage::initWithContentsOfFile(
            <NSImage as objc2::AnyThread>::alloc(),
            &NSString::from_str(&src.to_string_lossy()),
        )
        .ok_or_else(|| "这张精灵表无法打开。".to_string())?;
        let size = image.size();
        if size.width < 8.0 || size.height < 4.0 || (size.width / 8.0).fract() != 0.0 || (size.height / 4.0).fract() != 0.0 {
            return Err("精灵表的宽要能被 8 整除，高要能被 4 整除。".into());
        }
        let mut name = None;
        let mut word = None;
        let mut map = crate::style::SheetMap::oneko();
        let manifest = src.with_extension("json");
        if let Ok(bytes) = std::fs::read(&manifest) {
            if let Ok(v) = serde_json::from_slice::<serde_json::Value>(&bytes) {
                name = v.get("name").and_then(|x| x.as_str()).map(|s| s.to_string());
                word = v.get("word").and_then(|x| x.as_str()).map(|s| s.to_string());
                if let Some(frames) = v.get("frames") {
                    if let Ok(parsed) = serde_json::from_value::<crate::style::SheetMap>(frames.clone()) {
                        map = parsed;
                    }
                }
                if let (Some(column), Some(row)) = (
                    v.get("column").and_then(|x| x.as_u64()),
                    v.get("row").and_then(|x| x.as_u64()),
                ) {
                    if column > 7 || row > 3 {
                        return Err("JSON 里的格子要在 8 列 × 4 行之内。".into());
                    }
                    map.idle = vec![[column as u32, row as u32]];
                }
            }
        }
        let file = format!("{}.png", new_uuid());
        let dest = store_folder().join(&file);
        if let Err(err) = std::fs::copy(&src, &dest) {
            return Err(format!("精灵表无法读取：{err}"));
        }
        let _ = image;
        self.edit(|s| {
            s.animal = crate::style::Animal::Picture;
            s.image_file = Some(file.clone());
            s.sheet_map = Some(map);
            if let Some(n) = name {
                if !n.is_empty() {
                    s.name = n;
                }
            }
            if let Some(w) = word {
                if !w.is_empty() {
                    s.word = w;
                }
            }
        });
        Ok(true)
    }

    /// Writes the custom characters to a JSON file the user picks.
    pub fn exportCharacters(&mut self) {
        let mtm = unsafe { objc2::MainThreadMarker::new_unchecked() };
        let p = NSSavePanel::savePanel(mtm);
        let types = NSArray::from_retained_slice(&[NSString::from_str("json")]);
        p.setAllowedFileTypes(Some(&types));
        p.setNameFieldStringValue(&NSString::from_str("CatCursor-characters.json"));
        p.setTitle(Some(&NSString::from_str("导出自定义角色")));
        if p.runModal() != NSModalResponseOK {
            return;
        }
        let url = match p.URL() {
            Some(u) => u,
            None => return,
        };
        let path = match url.path() {
            Some(p) => PathBuf::from(p.to_string()),
            None => return,
        };
        let mut packed = self.custom.clone();
        for s in &mut packed {
            if let Some(file) = &s.image_file {
                if let Ok(bytes) = std::fs::read(store_folder().join(file)) {
                    s.image_png = Some(base64_encode(&bytes));
                }
            }
        }
        match serde_json::to_vec(&packed) {
            Ok(bytes) => {
                if let Err(err) = atomic_write(&path, &bytes) {
                    show_error(&err.to_string());
                }
            }
            Err(err) => show_error(&err.to_string()),
        }
    }

    /// Reads characters from a JSON file the user picks and adds them to the
    /// custom list. A character that duplicates a built-in or an existing one
    /// gets a new id so it can be edited without touching the original.
    pub fn importCharacters(&mut self) {
        let mtm = unsafe { objc2::MainThreadMarker::new_unchecked() };
        let p = NSOpenPanel::openPanel(mtm);
        p.setCanChooseFiles(true);
        p.setCanChooseDirectories(false);
        p.setAllowsMultipleSelection(false);
        let types = NSArray::from_retained_slice(&[NSString::from_str("json")]);
        p.setAllowedFileTypes(Some(&types));
        p.setTitle(Some(&NSString::from_str("导入角色")));
        if p.runModal() != NSModalResponseOK {
            return;
        }
        let url = match p.URL() {
            Some(u) => u,
            None => return,
        };
        let path = match url.path() {
            Some(p) => PathBuf::from(p.to_string()),
            None => return,
        };
        let bytes = match std::fs::read(path) {
            Ok(b) => b,
            Err(err) => {
                show_error(&err.to_string());
                return;
            }
        };
        let list: Vec<Style> = match serde_json::from_slice(&bytes) {
            Ok(l) => l,
            Err(err) => {
                show_error(&err.to_string());
                return;
            }
        };
        self.importBackup = Some(self.custom.clone());
        for mut s in list {
            if s.is_builtin() || self.custom.iter().any(|c| c.id == s.id) {
                s.id = new_uuid();
                s.name = format!("{} 导入", s.name);
            }
            if let Some(encoded) = s.image_png.take() {
                if let Some(bytes) = base64_decode(&encoded) {
                    let ext = s
                        .image_file
                        .as_ref()
                        .and_then(|f| f.rsplit('.').next())
                        .unwrap_or("png");
                    let name = format!("{}.{}", new_uuid(), ext);
                    if std::fs::write(store_folder().join(&name), bytes).is_ok() {
                        s.image_file = Some(name);
                    }
                }
            }
            self.custom.push(s);
        }
        self.scheduleSave();
        if let Some(last) = self.custom.last() {
            let id = last.id.clone();
            self.set_selected(id);
        }
    }

    /// Puts every user-facing setting back to its default value.
    ///
    /// The pointer colours and speed are switched back to "follow the
    /// system" first, which also puts the system's own values back.
    pub fn resetToDefaults(&mut self) {
        if self.customizePointer {
            self.set_customizePointer(false);
        }
        self.d.remove("pointerFill");
        self.d.remove("pointerOutline");
        if self.customizePointerSpeed {
            self.set_customizePointerSpeed(false);
        }
        self.set_selected("midnight".to_string());
        self.set_enabled(true);
        self.set_size(72.0);
        self.set_opacity(1.0);
        self.set_hidePointer(false);
        self.set_showDot(true);
        self.set_hideTyping(true);
        self.set_naps(true);
        self.set_sounds(true);
        self.set_soundVolume(0.5);
        self.set_showBones(false);
        self.set_windowPerching(true);
        self.set_followGap(33.0);
        self.set_followSmooth(12.0);
        self.set_chaseSpeed(950.0);
        self.set_sleepDelay(40.0);
        self.set_fidgetEnabled(true);
        self.set_hideOnHover(false);
        self.set_hideWhenIdle(false);
        self.set_hideFullscreen(false);
        self.set_modifierInteract(false);
        self.set_extraPet(false);
        self.set_herdCap(2);
        self.set_petName(String::new());
        self.set_extraPetName(String::new());
        self.set_hotKey(0x08, (1 << 12) | (1 << 11) | (1 << 8));
        self.set_language("zh".to_string());
        self.set_followSystemPointer(true);
        self.pointerSize = crate::system_pointer_size::SystemPointerSize::liveScale();
        self.set_appearance(Appearance::System);
        if self.atLogin() {
            self.setAtLogin(false);
        }
    }

    /// Whether the application starts when the user logs in.
    pub fn atLogin(&self) -> bool {
        let service = unsafe { SMAppService::mainAppService() };
        let status = unsafe { service.status() };
        status == SMAppServiceStatus::Enabled
    }

    /// Starts the application when the user logs in, or stops it.
    pub fn setAtLogin(&mut self, on: bool) {
        self.loginError = None;
        let service = unsafe { SMAppService::mainAppService() };
        let result = if on {
            unsafe { service.registerAndReturnError() }
        } else {
            unsafe { service.unregisterAndReturnError() }
        };
        if let Err(e) = result {
            self.loginError = Some(e.localizedDescription().to_string());
        }
    }

    /// Plays the sound the action makes.
    pub fn sound(&self, a: Act) {
        if self.sounds && self.soundVolume > 0.001 {
            crate::sounds::Sounds::shared().play(a, self.current.animal, self.soundVolume);
        }
    }

    /// Rebuilds the system pointer after a slider drag, using the size the
    /// slider settled on.
    pub fn commitPointerSize(&mut self) {
        self.pointerEditing = false;
        if self.followSystemPointer || !self.ready {
            return;
        }
        crate::system_pointer_size::SystemPointerSize::apply(self.pointerSize);
    }

    /// Puts the pointer's colours over.
    ///
    /// The system keeps the pointer's colours in three preferences and
    /// redraws the pointer when they change, so that is what happens here.
    pub fn applyPointerColors(&mut self) {
        if !self.customizePointer {
            return;
        }
        let fill = crate::system_pointer_color::Color::from_hex(&self.pointerFill)
            .unwrap_or(crate::system_pointer_color::Color::black());
        let outline =
            crate::system_pointer_color::Color::from_hex(&self.pointerOutline)
                .unwrap_or(crate::system_pointer_color::Color::white());
        crate::system_pointer_color::SystemPointerColor::apply(fill, outline);
    }

    /// Remembers the system's own colours the first time custom colours are
    /// switched on, so turning the switch back off restores them across launches.
    fn saveOriginalSystemColorsIfNeeded(&mut self) {
        if self.d.bool("pointerSnapshotSaved") {
            return;
        }
        let wasCustom = crate::system_pointer_color::SystemPointerColor::isCustomized();
        let fill = if wasCustom {
            crate::system_pointer_color::SystemPointerColor::fill()
        } else {
            crate::system_pointer_color::Color::black()
        };
        let outline = if wasCustom {
            crate::system_pointer_color::SystemPointerColor::outline()
        } else {
            crate::system_pointer_color::Color::white()
        };
        self.d.set_bool("pointerWasCustomizedBefore", wasCustom);
        self.d.set_string("pointerOriginalFill", &fill.hex);
        self.d.set_string("pointerOriginalOutline", &outline.hex);
        self.d.set_bool("pointerSnapshotSaved", true);
    }

    /// Puts back the system's own colours that were saved before custom colours were enabled.
    fn restoreOriginalSystemColors(&mut self) {
        if !self.d.bool("pointerSnapshotSaved") {
            crate::system_pointer_color::SystemPointerColor::restoreSystemColors();
            return;
        }
        let wasCustom = self.d.bool("pointerWasCustomizedBefore");
        let fh = self.d.string("pointerOriginalFill");
        let oh = self.d.string("pointerOriginalOutline");
        if wasCustom {
            if let (Some(fh), Some(oh)) = (fh, oh) {
                if let (Some(fill), Some(outline)) = (
                    crate::system_pointer_color::Color::from_hex(&fh),
                    crate::system_pointer_color::Color::from_hex(&oh),
                ) {
                    crate::system_pointer_color::SystemPointerColor::apply(fill, outline);
                } else {
                    crate::system_pointer_color::SystemPointerColor::restoreSystemColors();
                }
            } else {
                crate::system_pointer_color::SystemPointerColor::restoreSystemColors();
            }
        } else {
            crate::system_pointer_color::SystemPointerColor::restoreSystemColors();
        }
        self.d.remove("pointerSnapshotSaved");
        self.d.remove("pointerWasCustomizedBefore");
        self.d.remove("pointerOriginalFill");
        self.d.remove("pointerOriginalOutline");
    }

    /// Whether the dark palette is in use right now.
    pub fn isDarkAppearance(&self) -> bool {
        match self.forcedAppearance.unwrap_or(self.appearance) {
            Appearance::Light => false,
            Appearance::Dark => true,
            Appearance::System => {
                let mtm = unsafe { objc2::MainThreadMarker::new_unchecked() };
                let app = NSApplication::sharedApplication(mtm);
                let effective = app.effectiveAppearance();
                // Safe: the appearance names are constants the framework provides.
                let aqua: Retained<NSString> = unsafe { Retained::from(NSAppearanceNameAqua) };
                // Safe: the appearance names are constants the framework provides.
                let dark: Retained<NSString> = unsafe { Retained::from(NSAppearanceNameDarkAqua) };
                let names = NSArray::from_retained_slice(&[aqua.clone(), dark.clone()]);
                match effective.bestMatchFromAppearancesWithNames(&names) {
                    Some(n) => n.isEqualToString(&dark),
                    None => false,
                }
            }
        }
    }

    /// Puts the whole palette over at once.
    pub fn applyAppearance(&mut self) {
        crate::theme::TG::apply(self.isDarkAppearance());
        // The AppKit controls — the colour pickers, the switches, the
        // segmented picker — are not drawn by SwiftUI, so they follow the
        // application's appearance rather than the hosting view's. Without
        // this, a dark interface ends up with a row of white colour wells
        // sitting in the middle of it.
        //
        // When the user asks the application to follow the system, the
        // application's appearance is deliberately left alone. Setting it
        // here would pin the application to whichever look it was in when
        // the setting was chosen, and it would then never follow the system
        // again.
        let mtm = unsafe { objc2::MainThreadMarker::new_unchecked() };
        let app = NSApplication::sharedApplication(mtm);
        if self.appearance != Appearance::System {
            let name: &NSString = unsafe {
                if self.isDarkAppearance() {
                    NSAppearanceNameDarkAqua
                } else {
                    NSAppearanceNameAqua
                }
            };
            let a = NSAppearance::appearanceNamed(name);
            app.setAppearance(a.as_deref());
        } else {
            app.setAppearance(None);
        }
        // The notification that tells everything drawn outside SwiftUI to
        // repaint.
        let center = objc2_foundation::NSNotificationCenter::defaultCenter();
        let name = NSString::from_str("CatCursorAppearanceChanged");
        unsafe {
            center.postNotificationName_object(&name, None);
        }
    }

    /// The settings that are written out with a delay.
    fn changed(&mut self) {
        if let Some(f) = &self.onStyle {
            f();
        }
    }

    /// Writes the custom characters to disk.
    ///
    /// A copy of the previous file is kept first, so a write that goes wrong
    /// cannot take the characters with it. If the file could not be read when
    /// the application started, nothing is written at all: an unreadable
    /// file is kept exactly as it is rather than being replaced by an empty
    /// list.
    pub fn save(&mut self) {
        Model::flushPendingDefaults();
        if self.stylesUnreadable {
            return;
        }
        let bytes = match serde_json::to_vec(&self.custom) {
            Ok(b) => b,
            Err(_) => return,
        };
        let file = styles_file();
        if file.exists() {
            let bak = styles_bak_file();
            let _ = std::fs::remove_file(&bak);
            let _ = std::fs::copy(&file, &bak);
        }
        let _ = atomic_write(&file, &bytes);
    }

    /// Writes the custom characters to disk a moment later.
    ///
    /// Swift uses a `DispatchWorkItem` here; Rust writes the file straight
    /// away, because the file is small and the write is not on a hot path.
    pub fn scheduleSave(&mut self) {
        self.save();
    }

    // MARK: - The settings

    /// Chooses the character that is selected.
    pub fn set_selected(&mut self, s: String) {
        self.selected = s;
        self.d.set_string("selected", &self.selected);
        self.refreshCurrent();
        self.changed();
    }

    /// Switches the pet on or off.
    pub fn set_enabled(&mut self, v: bool) {
        self.enabled = v;
        self.d.set_bool("enabled", v);
        if let Some(f) = &self.onToggle {
            f(v);
        }
    }

    /// Sets the size of the pet.
    pub fn set_size(&mut self, v: f64) {
        self.size = v;
        Model::persist(&self.d, "size", DefaultValue::Double(v));
    }

    /// Sets how opaque the pet is.
    pub fn set_opacity(&mut self, v: f64) {
        self.opacity = v;
        Model::persist(&self.d, "opacity", DefaultValue::Double(v));
    }

    /// Sets how loud the pet is.
    pub fn set_soundVolume(&mut self, v: f64) {
        self.soundVolume = v;
        Model::persist(&self.d, "soundVolume", DefaultValue::Double(v));
    }

    /// Switches the pet's sounds on or off.
    pub fn set_sounds(&mut self, v: bool) {
        self.sounds = v;
        self.d.set_bool("sounds", v);
    }

    /// Switches the skeleton's bones on or off.
    pub fn set_showBones(&mut self, v: bool) {
        self.showBones = v;
        self.d.set_bool("showBones", v);
    }

    /// Switches window perching on or off.
    pub fn set_windowPerching(&mut self, v: bool) {
        self.windowPerching = v;
        self.d.set_bool("windowPerching", v);
    }

    pub fn set_followGap(&mut self, v: f64) {
        self.followGap = v.max(12.0).min(80.0);
        Model::persist(&self.d, "followGap", DefaultValue::Double(self.followGap));
    }
    pub fn set_followSmooth(&mut self, v: f64) {
        self.followSmooth = v.max(4.0).min(24.0);
        Model::persist(&self.d, "followSmooth", DefaultValue::Double(self.followSmooth));
    }
    pub fn set_chaseSpeed(&mut self, v: f64) {
        self.chaseSpeed = v.max(200.0).min(1400.0);
        Model::persist(&self.d, "chaseSpeed", DefaultValue::Double(self.chaseSpeed));
    }
    pub fn set_sleepDelay(&mut self, v: f64) {
        self.sleepDelay = v.max(10.0).min(120.0);
        Model::persist(&self.d, "sleepDelay", DefaultValue::Double(self.sleepDelay));
    }
    pub fn set_fidgetEnabled(&mut self, v: bool) {
        self.fidgetEnabled = v;
        self.d.set_bool("fidgetEnabled", v);
    }
    pub fn set_hideOnHover(&mut self, v: bool) {
        self.hideOnHover = v;
        self.d.set_bool("hideOnHover", v);
    }
    pub fn set_hideWhenIdle(&mut self, v: bool) {
        self.hideWhenIdle = v;
        self.d.set_bool("hideWhenIdle", v);
    }
    pub fn set_hideFullscreen(&mut self, v: bool) {
        self.hideFullscreen = v;
        self.d.set_bool("hideFullscreen", v);
    }
    pub fn set_modifierInteract(&mut self, v: bool) {
        self.modifierInteract = v;
        self.d.set_bool("modifierInteract", v);
    }
    pub fn set_extraPet(&mut self, v: bool) {
        self.extraPet = v;
        self.d.set_bool("extraPet", v);
    }
    pub fn set_herdCap(&mut self, v: isize) {
        self.herdCap = v.max(1).min(4);
        self.d.set_integer("herdCap", self.herdCap);
        if self.herdCap < 2 {
            self.set_extraPet(false);
        }
    }
    pub fn set_petName(&mut self, v: String) {
        self.petName = v;
        self.d.set_string("petName", &self.petName);
    }
    pub fn set_extraPetName(&mut self, v: String) {
        self.extraPetName = v;
        self.d.set_string("extraPetName", &self.extraPetName);
    }
    pub fn set_hotKey(&mut self, code: isize, mods: isize) {
        self.hotKeyCode = code;
        self.hotKeyMods = mods;
        self.d.set_integer("hotKeyCode", code);
        self.d.set_integer("hotKeyMods", mods);
    }
    pub fn set_language(&mut self, v: String) {
        self.language = v;
        self.d.set_string("language", &self.language);
    }

    /// Switches the real pointer's hiding on or off.
    pub fn set_hidePointer(&mut self, v: bool) {
        self.hidePointer = v;
        self.d.set_bool("hidePointer", v);
    }

    /// Switches the click dot on or off.
    pub fn set_showDot(&mut self, v: bool) {
        self.showDot = v;
        self.d.set_bool("showDot", v);
    }

    /// Switches the typing bubble's hiding on or off.
    pub fn set_hideTyping(&mut self, v: bool) {
        self.hideTyping = v;
        self.d.set_bool("hideTyping", v);
    }

    /// Switches the pet's naps on or off.
    pub fn set_naps(&mut self, v: bool) {
        self.naps = v;
        self.d.set_bool("naps", v);
    }

    /// Sets the size of the real system pointer.
    pub fn set_pointerSize(&mut self, v: f32) {
        let v = crate::system_pointer_size::SystemPointerSize::clamp(v);
        self.pointerSize = v;
        self.d.set_double("pointerSize", v as f64);
        // The value is only written to the system when the user asked for it;
        // while the pet follows the system, the system is the source of truth.
        if !self.followSystemPointer && self.ready {
            if self.pointerEditing {
                crate::system_pointer_size::SystemPointerSize::preview(v);
            } else {
                crate::system_pointer_size::SystemPointerSize::apply(v);
            }
        }
    }

    /// Switches following the system's pointer size on or off.
    pub fn set_followSystemPointer(&mut self, v: bool) {
        self.followSystemPointer = v;
        self.d.set_bool("followSystemPointer", v);
        // Turning follow off makes the slider the source of truth again, so
        // the size currently shown is written back to the system.
        if self.ready && !v {
            crate::system_pointer_size::SystemPointerSize::apply(self.pointerSize);
        }
    }

    /// Sets the pointer's fill colour.
    pub fn set_pointerFill(&mut self, v: String) {
        if self.pointerFill == v {
            return;
        }
        self.pointerFill = v.clone();
        self.d.set_string("pointerFill", &v);
        if self.ready && self.customizePointer {
            self.applyPointerColors();
        }
    }

    /// Sets the pointer's outline colour.
    pub fn set_pointerOutline(&mut self, v: String) {
        if self.pointerOutline == v {
            return;
        }
        self.pointerOutline = v.clone();
        self.d.set_string("pointerOutline", &v);
        if self.ready && self.customizePointer {
            self.applyPointerColors();
        }
    }

    /// Switches the pointer's own colours on or off.
    pub fn set_customizePointer(&mut self, v: bool) {
        let old = self.customizePointer;
        self.customizePointer = v;
        self.d.set_bool("customizePointer", v);
        if !self.ready {
            return;
        }
        if v && !old {
            self.saveOriginalSystemColorsIfNeeded();
            self.applyPointerColors();
        } else if !v && old {
            self.restoreOriginalSystemColors();
        } else {
            self.applyPointerColors();
        }
    }

    /// Sets the mouse's tracking speed.
    pub fn set_pointerSpeed(&mut self, v: f64) {
        self.pointerSpeed = v;
        Model::persist(&self.d, "pointerSpeed", DefaultValue::Double(v));
        if self.ready && self.customizePointerSpeed {
            crate::system_pointer_speed::SystemPointerSpeed::apply(v);
        }
    }

    /// Switches setting the tracking speed on or off.
    pub fn set_customizePointerSpeed(&mut self, v: bool) {
        let old = self.customizePointerSpeed;
        self.customizePointerSpeed = v;
        self.d.set_bool("customizePointerSpeed", v);
        if !self.ready || v == old {
            return;
        }
        if v {
            if !self.d.has("pointerSpeedOriginal") {
                let c = crate::system_pointer_speed::SystemPointerSpeed::current();
                self.d.set_double("pointerSpeedOriginal", c);
            }
            crate::system_pointer_speed::SystemPointerSpeed::apply(self.pointerSpeed);
        } else if self.d.has("pointerSpeedOriginal") {
            let original = self.d.double("pointerSpeedOriginal");
            crate::system_pointer_speed::SystemPointerSpeed::restore(original);
            self.d.remove("pointerSpeedOriginal");
        }
    }

    /// Sets the interface's appearance.
    pub fn set_appearance(&mut self, v: Appearance) {
        self.appearance = v;
        self.d.set_string("appearance", v.rawValue());
        self.applyAppearance();
    }

    // MARK: - The deferred writes

    /// Writes a continuous setting to the defaults.
    ///
    /// Slider drags fire many times a second. The latest number is kept and
    /// written out a moment later, so the defaults file is not rewritten on
    /// every pixel of the drag.
    fn persist(d: &Defaults, key: &'static str, value: DefaultValue) {
        match value {
            DefaultValue::Str(s) => d.set_string(key, s),
            DefaultValue::Bool(b) => d.set_bool(key, b),
            DefaultValue::Double(v) => {
                PENDING.with(|p| p.borrow_mut().insert(key, v));
                let due = LAST_FLUSH.with(|t| match *t.borrow() {
                    Some(at) => at.elapsed().as_secs_f64() >= 0.2,
                    None => true,
                });
                if due {
                    Model::flushPendingDefaults();
                }
            }
            DefaultValue::Int(v) => d.set_integer(key, v),
        }
    }

    /// Writes out the settings that were deferred.
    pub fn flushPendingDefaults() {
        let pending: Vec<(&'static str, f64)> =
            PENDING.with(|p| p.borrow_mut().drain().collect());
        if pending.is_empty() {
            return;
        }
        let d = Defaults::shared();
        for (key, v) in pending {
            d.set_double(key, v);
        }
        LAST_FLUSH.with(|t| *t.borrow_mut() = Some(Instant::now()));
    }
}

thread_local! {
    static PENDING: RefCell<HashMap<&'static str, f64>> = RefCell::new(HashMap::new());
    static LAST_FLUSH: RefCell<Option<Instant>> = const { RefCell::new(None) };
}

// MARK: - Small helpers for the AppKit colours

/// The colour the interface's background is drawn in, as an `NSColor`.
pub fn ns_color(hex: &str) -> Retained<NSColor> {
    let v = u32::from_str_radix(hex, 16).unwrap_or(0);
    NSColor::colorWithSRGBRed_green_blue_alpha(
        ((v >> 16) & 255) as f64 / 255.0,
        ((v >> 8) & 255) as f64 / 255.0,
        (v & 255) as f64 / 255.0,
        1.0,
    )
}

fn base64_encode(bytes: &[u8]) -> String {
    const T: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    let mut i = 0;
    while i < bytes.len() {
        let b0 = bytes[i];
        let b1 = if i + 1 < bytes.len() { bytes[i + 1] } else { 0 };
        let b2 = if i + 2 < bytes.len() { bytes[i + 2] } else { 0 };
        out.push(T[(b0 >> 2) as usize] as char);
        out.push(T[(((b0 & 3) << 4) | (b1 >> 4)) as usize] as char);
        if i + 1 < bytes.len() {
            out.push(T[(((b1 & 15) << 2) | (b2 >> 6)) as usize] as char);
        } else {
            out.push('=');
        }
        if i + 2 < bytes.len() {
            out.push(T[(b2 & 63) as usize] as char);
        } else {
            out.push('=');
        }
        i += 3;
    }
    out
}

fn base64_decode(s: &str) -> Option<Vec<u8>> {
    fn val(c: u8) -> Option<u8> {
        match c {
            b'A'..=b'Z' => Some(c - b'A'),
            b'a'..=b'z' => Some(c - b'a' + 26),
            b'0'..=b'9' => Some(c - b'0' + 52),
            b'+' => Some(62),
            b'/' => Some(63),
            _ => None,
        }
    }
    let bytes: Vec<u8> = s.bytes().filter(|c| !c.is_ascii_whitespace()).collect();
    if bytes.len() % 4 != 0 {
        return None;
    }
    let mut out = Vec::new();
    for chunk in bytes.chunks(4) {
        let a = val(chunk[0])?;
        let b = val(chunk[1])?;
        out.push((a << 2) | (b >> 4));
        if chunk[2] != b'=' {
            let c = val(chunk[2])?;
            out.push((b << 4) | (c >> 2));
            if chunk[3] != b'=' {
                let d = val(chunk[3])?;
                out.push((c << 6) | d);
            }
        }
    }
    Some(out)
}
