//! The application itself: the menu bar item, the global shortcut, the
//! overlay window and the control centre.
//!
//! Ported from `Sources/main.swift`.

use std::cell::{Cell, RefCell};
use std::ffi::CString;
use std::os::raw::{c_int, c_void};
use std::rc::Rc;
use std::sync::{Arc, Mutex};

use objc2::rc::Retained;
use objc2::runtime::{AnyObject, ProtocolObject};
use objc2::{define_class, msg_send, sel, AnyThread, DefinedClass, MainThreadOnly, Message};
use objc2_app_kit::{
    NSApplication, NSApplicationActivationOptions, NSApplicationActivationPolicy, NSApplicationDelegate,
    NSControlStateValueOn, NSControlTextEditingDelegate, NSEvent, NSEventModifierFlags, NSImage, NSMenu,
    NSMenuDelegate, NSMenuItem, NSRunningApplication, NSStatusBar, NSTextField, NSTextFieldDelegate,
    NSVariableStatusItemLength, NSView, NSWindow, NSWindowDelegate,
};
use objc2_foundation::{
    MainThreadMarker, NSAppleEventManager, NSAutoreleasePool, NSBundle, NSNotification, NSObject,
    NSObjectProtocol, NSPoint, NSRect, NSSize, NSString, NSTimer,
};

use crate::model::{store_folder, Model, ModelRef};
use crate::overlay::{Overlay, SystemPointer, ToyKind};
use crate::pose::Act;
use crate::species::AnimalGroup;
use crate::still::Still;
use crate::studio::Thumbs;
use crate::style::{builtins, Style};

fn mtm() -> MainThreadMarker {
    unsafe { MainThreadMarker::new_unchecked() }
}

/// The arguments the program was started with.
pub fn args() -> Vec<String> {
    std::env::args().collect()
}

/// The value that follows a flag, if there is one.
pub fn flag_value(args: &[String], flag: &str) -> Option<String> {
    let i = args.iter().position(|a| a == flag)?;
    args.get(i + 1).cloned()
}

/// The index of a flag, if it is there at all.
pub fn flag_index(args: &[String], flag: &str) -> Option<usize> {
    args.iter().position(|a| a == flag)
}

/// Whether the flag is there at all.
pub fn has_flag(args: &[String], flag: &str) -> bool {
    args.iter().any(|a| a == flag)
}

fn check_code(ok: bool) -> i32 {
    if ok {
        0
    } else {
        1
    }
}

/// Runs the command line tools. `Some(code)` means the program should stop.
pub fn run_tools(args: &[String]) -> Option<i32> {
    if let Some(v) = flag_value(args, "--sheet") {
        crate::still::Still::sheet(&v);
        return Some(0);
    }
    if let Some(v) = flag_value(args, "--chars") {
        crate::still::Still::chars(&v);
        return Some(0);
    }
    if let Some(i) = flag_index(args, "--thumb") {
        if args.len() > i + 2 {
            crate::still::Still::thumb(&args[i + 1], &args[i + 2]);
            return Some(0);
        }
    }
    if let Some(i) = flag_index(args, "--views") {
        if args.len() > i + 2 {
            crate::still::Still::views(&args[i + 1], &args[i + 2]);
            return Some(0);
        }
    }
    if let Some(i) = flag_index(args, "--char") {
        if args.len() > i + 2 {
            crate::still::Still::char(&args[i + 1], &args[i + 2]);
            return Some(0);
        }
    }
    if let Some(v) = flag_value(args, "--measure") {
        crate::checks::animmeasure::run(&v);
        return Some(0);
    }
    if has_flag(args, "--pointersize") {
        crate::checks::pointersize::run();
        return Some(0);
    }
    if has_flag(args, "--layoutcheck") {
        return Some(check_code(crate::checks::layoutcheck::run()));
    }
    if has_flag(args, "--framingcheck") {
        return Some(check_code(crate::checks::framingcheck::run()));
    }
    if has_flag(args, "--anatomy") {
        return Some(check_code(crate::checks::anatomy::check()));
    }
    if has_flag(args, "--undulate") {
        return Some(check_code(crate::checks::undulate::check()));
    }
    if has_flag(args, "--multileg") {
        return Some(check_code(crate::checks::multileg::check()));
    }
    if has_flag(args, "--stance") {
        return Some(check_code(crate::checks::stance::check()));
    }
    if has_flag(args, "--hooves") {
        return Some(check_code(crate::checks::hooves::check()));
    }
    if has_flag(args, "--features") {
        return Some(check_code(crate::checks::features::check()));
    }
    if has_flag(args, "--air") {
        return Some(check_code(crate::checks::air::check()));
    }
    if has_flag(args, "--uicheck") {
        return Some(check_code(crate::checks::uicheck::run()));
    }
    if has_flag(args, "--uicolors") {
        return Some(check_code(crate::checks::uicolors::run()));
    }
    if has_flag(args, "--scorecard") {
        return Some(check_code(crate::checks::scorecard::run()));
    }
    if has_flag(args, "--skeletoncheck") {
        return Some(check_code(crate::checks::skeletoncheck::run()));
    }
    if has_flag(args, "--rangeofmotion") {
        return Some(check_code(crate::checks::rangeofmotion::run()));
    }
    if has_flag(args, "--motioncoverage") {
        return Some(check_code(crate::checks::motioncoverage::run()));
    }
    if has_flag(args, "--contactcheck") {
        return Some(check_code(crate::checks::contactcheck::run()));
    }
    if has_flag(args, "--blendcheck") {
        return Some(check_code(crate::checks::blendcheck::run()));
    }
    if has_flag(args, "--secondarycheck") {
        return Some(check_code(crate::checks::secondarycheck::run()));
    }
    if has_flag(args, "--renderregistry") {
        return Some(check_code(crate::checks::renderregistry::run()));
    }
    if has_flag(args, "--contentcheck") {
        return Some(check_code(crate::checks::contentcheck::run()));
    }
    if has_flag(args, "--pointercolor") {
        return Some(check_code(crate::checks::pointercolor::run()));
    }
    if has_flag(args, "--cursornotifwitness") {
        return Some(check_code(crate::checks::pointercolor::witness()));
    }
    if has_flag(args, "--pointerspeed") {
        return Some(check_code(crate::checks::pointerspeed::run()));
    }
    if has_flag(args, "--cursorimage") {
        return Some(check_code(crate::checks::cursorimage::run()));
    }
    if let Some(v) = flag_value(args, "--bench") {
        let n: usize = v.parse().unwrap_or(40);
        return Some(check_code(crate::checks::renderbench::run(n)));
    }
    if let Some(v) = flag_value(args, "--bench-live") {
        let n: usize = v.parse().unwrap_or(60);
        return Some(check_code(crate::checks::renderbench::live(n)));
    }
    if has_flag(args, "--logictest") {
        return Some(check_code(crate::checks::selftest::logic()));
    }
    if let Some(i) = flag_index(args, "--icon") {
        if args.len() > i + 2 {
            let px: usize = args[i + 1].parse().unwrap_or(512);
            if let Some(g) = crate::still::Still::appIcon(&crate::style::builtins()[0], px) {
                crate::still::Still::png(&g, &args[i + 2]);
            }
            return Some(0);
        }
    }
    None
}

#[repr(C)]
struct EventTypeSpec {
    eventClass: u32,
    eventKind: u32,
}

#[repr(C)]
struct EventHotKeyID {
    signature: u32,
    id: u32,
}

type EventHandlerRef = *mut c_void;
type EventHotKeyRef = *mut c_void;
type EventTargetRef = *mut c_void;
type EventHandlerCallRef = *mut c_void;
type EventRef = *mut c_void;

#[link(name = "Carbon", kind = "framework")]
extern "C" {
    fn GetApplicationEventTarget() -> EventTargetRef;
    fn InstallEventHandler(
        target: EventTargetRef,
        handler: extern "C" fn(EventHandlerCallRef, EventRef, *mut c_void) -> i32,
        numTypes: u32,
        list: *const EventTypeSpec,
        userData: *mut c_void,
        outRef: *mut EventHandlerRef,
    ) -> i32;
    fn RegisterEventHotKey(
        key: u32,
        modifiers: u32,
        id: EventHotKeyID,
        target: EventTargetRef,
        options: u32,
        outRef: *mut EventHotKeyRef,
    ) -> i32;
    fn UnregisterEventHotKey(hotKey: EventHotKeyRef) -> i32;
    fn RemoveEventHandler(handler: EventHandlerRef) -> i32;
}

const K_EVENT_CLASS_KEYBOARD: u32 = u32::from_be_bytes(*b"keyb");
const K_EVENT_HOT_KEY_PRESSED: u32 = 5;
const K_VK_ANSI_C: u32 = 0x08;
const CONTROL_KEY: u32 = 1 << 12;
const OPTION_KEY: u32 = 1 << 11;
const CMD_KEY: u32 = 1 << 8;
const KEY_AE_PROP_DATA: u32 = u32::from_be_bytes(*b"prdt");
const KEY_AE_LAUNCHED_AS_LOGIN_ITEM: u32 = u32::from_be_bytes(*b"lgit");

thread_local! {
    static LIVE: RefCell<Option<Retained<AppDelegate>>> = const { RefCell::new(None) };
}

extern "C" fn hotkey_handler(
    _next: EventHandlerCallRef,
    _event: EventRef,
    _user: *mut c_void,
) -> i32 {
    LIVE.with(|slot| {
        if let Some(app) = slot.borrow().as_ref() {
            app.togglePet();
        }
    });
    0
}

fn launched_as_login_item() -> bool {
    let mgr = NSAppleEventManager::sharedAppleEventManager();
    let Some(event) = mgr.currentAppleEvent() else {
        return false;
    };
    let desc: Option<Retained<objc2_foundation::NSAppleEventDescriptor>> =
        unsafe { msg_send![&*event, paramDescriptorForKeyword: KEY_AE_PROP_DATA] };
    desc.map(|d| d.enumCodeValue() == KEY_AE_LAUNCHED_AS_LOGIN_ITEM)
        .unwrap_or(false)
}

struct AppIvars {
    model: ModelRef,
    overlay: Rc<Overlay>,
    item: RefCell<Option<Retained<objc2_app_kit::NSStatusItem>>>,
    window: RefCell<Option<Retained<NSWindow>>>,
    hotKey: Cell<EventHotKeyRef>,
    hotKeyHandler: Cell<EventHandlerRef>,
    hotKeyRegistered: Cell<bool>,
    instanceLock: Cell<c_int>,
    iconsReady: Cell<bool>,
    iconGen: Cell<u32>,
    iconOut: Arc<Mutex<Option<(u32, Option<objc2_core_foundation::CFRetained<objc2_core_graphics::CGImage>>, Option<objc2_core_foundation::CFRetained<objc2_core_graphics::CGImage>>)>>>,
}

define_class!(
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[ivars = AppIvars]
    struct AppDelegate;

    unsafe impl NSObjectProtocol for AppDelegate {}
    unsafe impl NSApplicationDelegate for AppDelegate {}
    unsafe impl NSWindowDelegate for AppDelegate {}
    unsafe impl NSMenuDelegate for AppDelegate {}
    unsafe impl NSControlTextEditingDelegate for AppDelegate {}
    unsafe impl NSTextFieldDelegate for AppDelegate {}

    impl AppDelegate {
        #[unsafe(method(applicationDidFinishLaunching:))]
        fn applicationDidFinishLaunching(&self, _n: &NSNotification) {
            SystemPointer::recoverIfLeftHidden();
            SystemPointer::armCrashFlag();
            let me = NSBundle::mainBundle()
                .bundleIdentifier()
                .map(|s| s.to_string())
                .unwrap_or_default();
            let lock_path = store_folder().join("catcursor.lock");
            if let Ok(cpath) = CString::new(lock_path.to_string_lossy().as_bytes()) {
                let fd = unsafe { libc::open(cpath.as_ptr(), libc::O_CREAT | libc::O_RDWR, 0o600) };
                if fd >= 0 {
                    if unsafe { libc::flock(fd, libc::LOCK_EX | libc::LOCK_NB) } != 0 {
                        unsafe { libc::close(fd) };
                        if !me.is_empty() {
                            let apps = NSRunningApplication::runningApplicationsWithBundleIdentifier(
                                &NSString::from_str(&me),
                            );
                            if let Some(first) = apps.firstObject() {
                                first.activateWithOptions(
                                    NSApplicationActivationOptions::ActivateAllWindows,
                                );
                            }
                        }
                        NSApplication::sharedApplication(mtm()).terminate(None);
                        return;
                    }
                    self.ivars().instanceLock.set(fd);
                }
            }

            let item = NSStatusBar::systemStatusBar().statusItemWithLength(NSVariableStatusItemLength);
            let menu = NSMenu::init(NSMenu::alloc(mtm()));
            menu.setDelegate(Some(ProtocolObject::from_ref(self)));
            item.setMenu(Some(&menu));
            *self.ivars().item.borrow_mut() = Some(item);

            {
                let overlay = self.ivars().overlay.clone();
                self.ivars().model.borrow_mut().onToggle = Some(Box::new(move |on| {
                    if on {
                        overlay.start();
                    } else {
                        overlay.stop();
                    }
                }));
            }
            {
                let this = self.retain();
                self.ivars().model.borrow_mut().onStyle = Some(Box::new(move || {
                    this.refreshIcons();
                    crate::studio::refresh_open_studio();
                }));
            }

            self.refreshIcons();
            self.registerHotKey();
            self.buildMainMenu();
            self.ivars().model.borrow_mut().applyAppearance();
            crate::safety::Safety::installGlobalHandler();
            crate::sounds::Sounds::preload(Some(self.ivars().model.borrow().current.animal));
            unsafe {
                NSTimer::scheduledTimerWithTimeInterval_target_selector_userInfo_repeats(
                    1.0,
                    self as &AppDelegate as &AnyObject,
                    sel!(prewarm:),
                    None,
                    false,
                );
            }

            let args: Vec<String> = std::env::args().collect();
            if has_flag(&args, "--selftest") {
                crate::checks::selftest::run(&self.ivars().overlay, &self.ivars().model);
                return;
            }
            if has_flag(&args, "--dumpmenu") {
                if self.ivars().model.borrow().enabled {
                    self.ivars().overlay.start();
                }
                let ok = self.dump_status_menu();
                std::process::exit(if ok { 0 } else { 1 });
            }
            if has_flag(&args, "--petmouse") {
                self.ivars().overlay.start();
                unsafe {
                    NSTimer::scheduledTimerWithTimeInterval_target_selector_userInfo_repeats(
                        0.6,
                        self as &AppDelegate as &AnyObject,
                        sel!(petMouseFinish:),
                        None,
                        false,
                    );
                }
            }
            if let Some(i) = flag_index(&args, "--snappet") {
                if args.len() > i + 2 {
                    self.startSnapPet(&args, i);
                }
            }

            {
                let mut m = self.ivars().model.borrow_mut();
                if m.customizePointer {
                    m.applyPointerColors();
                }
                if m.enabled {
                    self.ivars().overlay.start();
                }
            }

            let login = launched_as_login_item();
            if !login && !has_flag(&args, "--background") && !has_flag(&args, "--petmouse") {
                self.showStudio();
            }
            if let Some(i) = flag_index(&args, "--snapstudio") {
                if args.len() > i + 1 {
                    unsafe {
                        NSTimer::scheduledTimerWithTimeInterval_target_selector_userInfo_repeats(
                            2.5,
                            self as &AppDelegate as &AnyObject,
                            sel!(snapStudio:),
                            None,
                            false,
                        );
                    }
                }
            }
            if has_flag(&args, "--uilayout") {
                unsafe {
                    NSTimer::scheduledTimerWithTimeInterval_target_selector_userInfo_repeats(
                        2.5,
                        self as &AppDelegate as &AnyObject,
                        sel!(auditLayout:),
                        None,
                        false,
                    );
                }
            }
        }

        #[unsafe(method(applicationWillTerminate:))]
        fn applicationWillTerminate(&self, _n: &NSNotification) {
            self.ivars().model.borrow_mut().save();
            self.ivars().overlay.stop();
            let hot = self.ivars().hotKey.get();
            if !hot.is_null() {
                unsafe { UnregisterEventHotKey(hot) };
                self.ivars().hotKey.set(std::ptr::null_mut());
            }
            let handler = self.ivars().hotKeyHandler.get();
            if !handler.is_null() {
                unsafe { RemoveEventHandler(handler) };
                self.ivars().hotKeyHandler.set(std::ptr::null_mut());
            }
        }

        #[unsafe(method(applicationShouldHandleReopen:hasVisibleWindows:))]
        fn applicationShouldHandleReopen_hasVisibleWindows(
            &self,
            _a: &NSApplication,
            _f: bool,
        ) -> bool {
            self.showStudio();
            true
        }

        #[unsafe(method(windowDidResize:))]
        fn windowDidResize(&self, _n: &NSNotification) {
            crate::studio::layout_open_studio();
        }

        #[unsafe(method(windowWillClose:))]
        fn windowWillClose(&self, _n: &NSNotification) {
            crate::studio::persist_open_studio();
            self.ivars().model.borrow_mut().save();
            if let Some(w) = self.ivars().window.borrow().as_ref() {
                w.setContentView(None);
            }
            *self.ivars().window.borrow_mut() = None;
            crate::studio::forget_open_studio();
            NSApplication::sharedApplication(mtm())
                .setActivationPolicy(NSApplicationActivationPolicy::Accessory);
        }

        #[unsafe(method(menuNeedsUpdate:))]
        fn menuNeedsUpdate(&self, m: &NSMenu) {
            m.removeAllItems();
            let lang = self.ivars().model.borrow().language.clone();
            self.add_item(m, &crate::studio_ux::tr(&lang, "打开控制中心…"), sel!(openStudio:), false, ",");
            let enabled = self.ivars().model.borrow().enabled;
            let toggle_title = if enabled {
                crate::studio_ux::tr(&lang, "暂停桌面宠物")
            } else {
                crate::studio_ux::tr(&lang, "恢复桌面宠物")
            };
            let title = if self.ivars().hotKeyRegistered.get() {
                toggle_title.to_string()
            } else {
                format!("{}（快捷键已被占用）", toggle_title)
            };
            let key_eq = hotkey_equivalent(self.ivars().model.borrow().hotKeyCode);
            let t = unsafe {
                NSMenuItem::initWithTitle_action_keyEquivalent(
                    NSMenuItem::alloc(mtm()),
                    &NSString::from_str(&title),
                    Some(sel!(toggle:)),
                    &NSString::from_str(&key_eq),
                )
            };
            t.setKeyEquivalentModifierMask(carbon_to_cocoa_mods(self.ivars().model.borrow().hotKeyMods));
            unsafe { t.setTarget(Some(self as &AppDelegate as &AnyObject)) };
            m.addItem(&t);
            self.add_wait_items(m, &lang, enabled);
            m.addItem(&NSMenuItem::separatorItem(mtm()));

            let styles = unsafe {
                NSMenuItem::initWithTitle_action_keyEquivalent(
                    NSMenuItem::alloc(mtm()),
                    &NSString::from_str(&format!(
                        "切换角色（{} 预设 + 自定义）",
                        builtins().len()
                    )),
                    None,
                    &NSString::from_str(""),
                )
            };
            let sub = NSMenu::init(NSMenu::alloc(mtm()));
            let search_item = unsafe {
                NSMenuItem::initWithTitle_action_keyEquivalent(
                    NSMenuItem::alloc(mtm()),
                    &NSString::from_str(""),
                    None,
                    &NSString::from_str(""),
                )
            };
            let search_wrap = NSView::initWithFrame(
                NSView::alloc(mtm()),
                NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(260.0, 28.0)),
            );
            let search_field = NSTextField::textFieldWithString(&NSString::from_str(""), mtm());
            search_field.setFrame(NSRect::new(NSPoint::new(12.0, 3.0), NSSize::new(236.0, 22.0)));
            search_field.setPlaceholderString(Some(&NSString::from_str("搜索角色名称、物种或分组")));
            unsafe {
                search_field.setTarget(Some(self as &AppDelegate as &AnyObject));
                search_field.setAction(Some(sel!(menuSearch:)));
                search_field.setDelegate(Some(ProtocolObject::from_ref(self)));
            }
            search_wrap.addSubview(&search_field);
            search_item.setView(Some(&search_wrap));
            sub.addItem(&search_item);
            let mut order = AnimalGroup::ALL;
            order.sort_by_key(|g| g.order());
            let all = self.ivars().model.borrow().all();
            let selected = self.ivars().model.borrow().selected.clone();
            let recent_ids = crate::studio_ux::id_list(crate::studio_ux::KEY_RECENT);
            let recent: Vec<Style> = recent_ids
                .iter()
                .filter_map(|id| all.iter().find(|s| s.id == *id).cloned())
                .take(8)
                .collect();
            if !recent.is_empty() {
                let header = NSMenuItem::sectionHeaderWithTitle(&NSString::from_str("最近使用"), mtm());
                sub.addItem(&header);
                for s in recent {
                    let item = unsafe {
                        NSMenuItem::initWithTitle_action_keyEquivalent(
                            NSMenuItem::alloc(mtm()),
                            &NSString::from_str(&s.short_name()),
                            Some(sel!(pick:)),
                            &NSString::from_str(""),
                        )
                    };
                    unsafe { item.setTarget(Some(self as &AppDelegate as &AnyObject)) };
                    let id = NSString::from_str(&s.id);
                    unsafe { item.setRepresentedObject(Some(&*id as &NSString as &AnyObject)) };
                    item.setState(if s.id == selected {
                        NSControlStateValueOn
                    } else {
                        0
                    });
                    item.setImage(Some(&Thumbs::menuImage(&s)));
                    sub.addItem(&item);
                    std::mem::forget(id);
                }
                sub.addItem(&NSMenuItem::separatorItem(mtm()));
            }
            let search = unsafe {
                NSMenuItem::initWithTitle_action_keyEquivalent(
                    NSMenuItem::alloc(mtm()),
                    &NSString::from_str("在工坊搜索角色…"),
                    Some(sel!(openStudioSearch:)),
                    &NSString::from_str(""),
                )
            };
            unsafe { search.setTarget(Some(self as &AppDelegate as &AnyObject)) };
            sub.addItem(&search);
            sub.addItem(&NSMenuItem::separatorItem(mtm()));
            let mut first = true;
            for grp in order {
                let items: Vec<Style> = all.iter().filter(|s| s.group() == grp).cloned().collect();
                if items.is_empty() {
                    continue;
                }
                if !first {
                    sub.addItem(&NSMenuItem::separatorItem(mtm()));
                }
                first = false;
                let header = NSMenuItem::sectionHeaderWithTitle(&NSString::from_str(&crate::studio_ux::group_zh(grp)), mtm());
                sub.addItem(&header);
                for s in items {
                    let item = unsafe {
                        NSMenuItem::initWithTitle_action_keyEquivalent(
                            NSMenuItem::alloc(mtm()),
                            &NSString::from_str(&s.short_name()),
                            Some(sel!(pick:)),
                            &NSString::from_str(""),
                        )
                    };
                    unsafe { item.setTarget(Some(self as &AppDelegate as &AnyObject)) };
                    let id = NSString::from_str(&s.id);
                    unsafe { item.setRepresentedObject(Some(&*id as &NSString as &AnyObject)) };
                    item.setState(if s.id == selected {
                        NSControlStateValueOn
                    } else {
                        0
                    });
                    item.setImage(Some(&Thumbs::menuImage(&s)));
                    sub.addItem(&item);
                    std::mem::forget(id);
                }
            }
            styles.setSubmenu(Some(&sub));
            m.addItem(&styles);
            self.add_item(m, "导出角色…", sel!(exportCharacters:), false, "");
            self.add_item(m, "导入角色…", sel!(importCharacters:), false, "");

            self.add_item(
                m,
                &format!(
                    "宠物大小 {}pt（在游乐场调节）",
                    self.ivars().model.borrow().size.round() as i32
                ),
                sel!(openSize:),
                false,
                "",
            );
            m.addItem(&NSMenuItem::separatorItem(mtm()));

            let yarn_on = self.ivars().overlay.yarnPresent();
            self.add_item(
                m,
                &if yarn_on {
                    crate::studio_ux::tr(&self.ivars().model.borrow().language, "收起玩具")
                } else {
                    crate::studio_ux::tr(&self.ivars().model.borrow().language, "抛毛线球")
                },
                sel!(yarn:),
                false,
                "",
            );
            if let Some(last) = m.itemAtIndex(m.numberOfItems() - 1) {
                last.setEnabled(self.ivars().model.borrow().enabled);
            }
            if !yarn_on {
                let lang = self.ivars().model.borrow().language.clone();
                self.add_item(m, &crate::studio_ux::tr(&lang, "抛发条鼠"), sel!(tossMouse:), false, "");
                self.add_item(m, &crate::studio_ux::tr(&lang, "抛羽毛"), sel!(tossFeather:), false, "");
                self.add_item(m, &crate::studio_ux::tr(&lang, "抛毛绒鱼"), sel!(tossFish:), false, "");
                let on = self.ivars().model.borrow().enabled;
                let n = m.numberOfItems();
                for i in (n - 3)..n {
                    if let Some(item) = m.itemAtIndex(i) {
                        item.setEnabled(on);
                    }
                }
            }
            let perch = self.ivars().model.borrow().windowPerching;
            self.add_item(m, "窗口顶栏攀爬", sel!(togglePerch:), perch, "");
            let bones = self.ivars().model.borrow().showBones;
            self.add_item(
                m,
                if bones { "显示骨骼：开" } else { "显示骨骼：关" },
                sel!(toggleBones:),
                bones,
                "",
            );
            let sounds = self.ivars().model.borrow().sounds;
            let vol = self.ivars().model.borrow().soundVolume;
            let sound_title = if sounds {
                format!("互动音效（音量 {}%）", (vol * 100.0) as i32)
            } else {
                "互动音效（已静音）".to_string()
            };
            self.add_item(m, &sound_title, sel!(toggleSounds:), sounds, "");
            m.addItem(&NSMenuItem::separatorItem(mtm()));
            let lang = self.ivars().model.borrow().language.clone();
            self.add_item(m, "检查更新…", sel!(checkUpdates:), false, "");
            self.add_item(m, &crate::studio_ux::tr(&lang, "关于 CatCursor"), sel!(about:), false, "");
            self.add_item(m, &crate::studio_ux::tr(&lang, "退出 CatCursor"), sel!(quit:), false, "q");
            m.setAutoenablesItems(false);
        }

        #[unsafe(method(toggle:))]
        fn toggle(&self, _sender: Option<&AnyObject>) {
            self.togglePet();
        }

        #[unsafe(method(togglePetWait:))]
        fn togglePetWait(&self, sender: &NSMenuItem) {
            self.ivars().overlay.toggle_pet_waiting(sender.tag());
        }

        #[unsafe(method(toggleSounds:))]
        fn toggleSounds(&self, _sender: Option<&AnyObject>) {
            let mut m = self.ivars().model.borrow_mut();
            let on = !m.sounds;
            m.set_sounds(on);
            if on {
                m.sound(Act::Meow);
            }
        }

        #[unsafe(method(toggleBones:))]
        fn toggleBones(&self, _sender: Option<&AnyObject>) {
            let mut m = self.ivars().model.borrow_mut();
            let on = !m.showBones;
            m.set_showBones(on);
        }

        #[unsafe(method(togglePerch:))]
        fn togglePerch(&self, _sender: Option<&AnyObject>) {
            let mut m = self.ivars().model.borrow_mut();
            let on = !m.windowPerching;
            m.set_windowPerching(on);
        }

        #[unsafe(method(pick:))]
        fn pick(&self, item: &NSMenuItem) {
            if let Some(obj) = item.representedObject() {
                let s: Retained<NSString> = unsafe { Retained::cast_unchecked(obj) };
                let id = s.to_string();
                crate::studio_ux::remember_recent(&id);
                self.ivars().model.borrow_mut().set_selected(id);
            }
        }

        #[unsafe(method(exportCharacters:))]
        fn exportCharacters(&self, _sender: Option<&AnyObject>) {
            self.ivars().model.borrow_mut().exportCharacters();
        }

        #[unsafe(method(importCharacters:))]
        fn importCharacters(&self, _sender: Option<&AnyObject>) {
            self.ivars().model.borrow_mut().importCharacters();
        }

        #[unsafe(method(openSize:))]
        fn openSize(&self, _sender: Option<&AnyObject>) {
            self.showStudio();
            crate::studio::show_studio_page(0, 0);
        }

        #[unsafe(method(yarn:))]
        fn yarn(&self, _sender: Option<&AnyObject>) {
            if self.ivars().overlay.yarnPresent() {
                self.ivars().overlay.yarnRemove();
            } else {
                let loc = NSEvent::mouseLocation();
                self.ivars()
                    .overlay
                    .yarnToss(objc2_core_foundation::CGPoint::new(loc.x, loc.y));
            }
        }

        #[unsafe(method(tossMouse:))]
        fn tossMouse(&self, _sender: Option<&AnyObject>) {
            self.toss_toy(ToyKind::Mouse);
        }

        #[unsafe(method(tossFeather:))]
        fn tossFeather(&self, _sender: Option<&AnyObject>) {
            self.toss_toy(ToyKind::Feather);
        }

        #[unsafe(method(tossFish:))]
        fn tossFish(&self, _sender: Option<&AnyObject>) {
            self.toss_toy(ToyKind::Fish);
        }

        #[unsafe(method(controlTextDidChange:))]
        fn controlTextDidChange(&self, n: &NSNotification) {
            let Some(obj) = n.object() else { return };
            let field: Retained<NSTextField> = unsafe { Retained::cast_unchecked(obj) };
            self.filter_character_menu(&field.stringValue().to_string());
        }

        #[unsafe(method(checkUpdates:))]
        fn checkUpdates(&self, _sender: Option<&AnyObject>) {
            let current = "2.0.0";
            let latest = std::process::Command::new("curl")
                .args([
                    "-fsSL",
                    "--max-time",
                    "6",
                    "https://api.github.com/repos/zsy619/CatCursor/releases/latest",
                ])
                .output()
                .ok()
                .and_then(|o| String::from_utf8(o.stdout).ok())
                .and_then(|s| {
                    let v: serde_json::Value = serde_json::from_str(&s).ok()?;
                    v.get("tag_name")?.as_str().map(|t| t.trim_start_matches('v').to_string())
                });
            let alert = objc2_app_kit::NSAlert::init(objc2_app_kit::NSAlert::alloc(mtm()));
            alert.setMessageText(&NSString::from_str("检查更新"));
            let info = match latest {
                Some(tag) if tag != current => format!("当前版本 {}，最新版本 {}。", current, tag),
                Some(_) => format!("当前已是最新版本 {}。", current),
                None => format!(
                    "当前版本 {}。暂时读不到发布信息，可到 https://github.com/zsy619/CatCursor/releases 查看。",
                    current
                ),
            };
            alert.setInformativeText(&NSString::from_str(&info));
            alert.runModal();
        }

        #[unsafe(method(about:))]
        fn about(&self, _sender: Option<&AnyObject>) {
            let alert = objc2_app_kit::NSAlert::init(objc2_app_kit::NSAlert::alloc(mtm()));
            alert.setMessageText(&NSString::from_str("喵趣光标 CatCursor"));
            alert.setInformativeText(&NSString::from_str(
                "版本 2.0.0\n桌面宠物会跟随指针，并可在控制中心改角色与行为。\n窗口列表用于顶栏攀爬；滚动与点击用于动作；指针大小、颜色和速度只在你打开对应开关后才会写入系统。\n自定义贴纸保存在「资源库/Application Support/Cat Cursor」。",
            ));
            alert.runModal();
        }

        #[unsafe(method(quit:))]
        fn quit(&self, _sender: Option<&AnyObject>) {
            NSApplication::sharedApplication(mtm()).terminate(None);
        }

        #[unsafe(method(openStudio:))]
        fn openStudio(&self, _sender: Option<&AnyObject>) {
            self.showStudio();
        }

        #[unsafe(method(openStudioSearch:))]
        fn openStudioSearch(&self, _sender: Option<&AnyObject>) {
            self.showStudio();
            crate::studio::focus_workshop_search();
        }

        #[unsafe(method(menuSearch:))]
        fn menuSearch(&self, sender: &NSTextField) {
            self.filter_character_menu(&sender.stringValue().to_string());
        }

        #[unsafe(method(prewarm:))]
        fn prewarm(&self, _t: &NSTimer) {
            let current = self.ivars().model.borrow().current.clone();
            let _ = Thumbs::image(&current);
            let _ = Thumbs::menuImage(&current);
        }

        #[unsafe(method(applyIcons:))]
        fn applyIcons(&self, _t: &NSTimer) {
            self.drawIcons();
        }

        #[unsafe(method(iconReady:))]
        fn iconReady(&self, _t: &NSTimer) {
            let done = self.ivars().iconOut.lock().ok().and_then(|mut s| s.take());
            if let Some((gen, head, app)) = done {
                if gen == self.ivars().iconGen.get() {
                    self.applyIconImages(head, app);
                }
            } else {
                unsafe {
                    NSTimer::scheduledTimerWithTimeInterval_target_selector_userInfo_repeats(
                        0.05,
                        self as &AppDelegate as &AnyObject,
                        sel!(iconReady:),
                        None,
                        false,
                    );
                }
            }
        }

        #[unsafe(method(auditLayout:))]
        fn auditLayout(&self, _t: &NSTimer) {
            let ok = crate::studio::audit_layout();
            std::process::exit(if ok { 0 } else { 1 });
        }

        #[unsafe(method(snapStudio:))]
        fn snapStudio(&self, _t: &NSTimer) {
            let args: Vec<String> = std::env::args().collect();
            if let Some(path) = flag_value(&args, "--snapstudio") {
                if let Some(i) = flag_index(&args, "--snapstudio") {
                    let tab = args.get(i + 2).and_then(|s| s.parse().ok()).unwrap_or(0);
                    let sub = args.get(i + 3).and_then(|s| s.parse().ok()).unwrap_or(0);
                    crate::studio::show_studio_page(tab, sub);
                }
                unsafe {
                    NSTimer::scheduledTimerWithTimeInterval_target_selector_userInfo_repeats(
                        0.6,
                        self as &AppDelegate as &AnyObject,
                        sel!(snapStudioFinish:),
                        None,
                        false,
                    );
                }
            }
        }

        #[unsafe(method(snapStudioFinish:))]
        fn snapStudioFinish(&self, _t: &NSTimer) {
            let args: Vec<String> = std::env::args().collect();
            if let Some(path) = flag_value(&args, "--snapstudio") {
                if let Some(w) = self.ivars().window.borrow().as_ref() {
                    crate::checks::selftest::snap(w.windowNumber(), &path);
                }
                println!("arrow visible: {}", SystemPointer::visible());
                NSApplication::sharedApplication(mtm()).terminate(None);
            }
        }

        #[unsafe(method(snapPetStart:))]
        fn snapPetStart(&self, _t: &NSTimer) {
            let args: Vec<String> = std::env::args().collect();
            let Some(i) = flag_index(&args, "--snappet") else { return };
            let act = args
                .get(i + 3)
                .and_then(|s| Act::from_raw_value(s))
                .unwrap_or(Act::Idle);
            self.ivars().overlay.withInner(|inner| {
                inner.follower.anim.play(act, true);
                for _ in 0..30 {
                    inner.follower.anim.step(1.0 / 60.0);
                }
            });
            self.ivars().overlay.start();
            unsafe {
                NSTimer::scheduledTimerWithTimeInterval_target_selector_userInfo_repeats(
                    0.5,
                    self as &AppDelegate as &AnyObject,
                    sel!(snapPetFinish:),
                    None,
                    false,
                );
            }
        }

        #[unsafe(method(snapPetFinish:))]
        fn snapPetFinish(&self, _t: &NSTimer) {
            let args: Vec<String> = std::env::args().collect();
            if let Some(i) = flag_index(&args, "--snappet") {
                if let Some(path) = args.get(i + 1) {
                    crate::checks::selftest::snap(self.ivars().overlay.windowNumber(), path);
                    println!("wrote {}", path);
                }
            }
            NSApplication::sharedApplication(mtm()).terminate(None);
        }

        #[unsafe(method(petMouseFinish:))]
        fn petMouseFinish(&self, _t: &NSTimer) {
            let loc = NSEvent::mouseLocation();
            self.ivars()
                .overlay
                .yarnToss(objc2_core_foundation::CGPoint::new(loc.x, loc.y));
            if self.ivars().overlay.overlay_ignores_mouse() {
                println!("PASS overlay ignores mouse");
                std::process::exit(0);
            }
            println!("FAIL overlay window still takes mouse events");
            std::process::exit(1);
        }
    }
);

impl AppDelegate {
    /// Rebuilds the status menu and checks that wait/chase sits under pause.
    fn dump_status_menu(&self) -> bool {
        let Some(menu) = self.ivars().item.borrow().as_ref().and_then(|i| i.menu(mtm())) else {
            println!("FAIL status menu missing");
            return false;
        };
        let lang = self.ivars().model.borrow().language.clone();
        let wait = crate::studio_ux::tr(&lang, "原地等待");
        let chase = crate::studio_ux::tr(&lang, "继续追逐");
        unsafe {
            let _: () = msg_send![self, menuNeedsUpdate: &*menu];
        }
        let Some(item) = Self::menu_item_titled(&menu, &wait) else {
            println!("FAIL status menu missing {wait}");
            Self::print_menu(&menu);
            return false;
        };
        let pause = crate::studio_ux::tr(&lang, "暂停桌面宠物");
        let under_pause = menu
            .itemAtIndex(1)
            .map(|row| row.title().to_string().starts_with(&pause))
            .unwrap_or(false)
            && menu
                .itemAtIndex(2)
                .map(|row| row.title().to_string() == wait)
                .unwrap_or(false);
        if !under_pause {
            println!("FAIL wait item is not under pause");
            Self::print_menu(&menu);
            return false;
        }
        if item.tag() != -1 {
            println!("FAIL wait item tag {}", item.tag());
            return false;
        }
        if self.ivars().overlay.pet_waiting(-1) {
            println!("FAIL pet already waiting");
            return false;
        }
        unsafe {
            let _: () = msg_send![self, togglePetWait: &*item];
        }
        if !self.ivars().overlay.pet_waiting(-1) {
            println!("FAIL menu wait did not sit the pet");
            return false;
        }
        unsafe {
            let _: () = msg_send![self, menuNeedsUpdate: &*menu];
        }
        let Some(item) = Self::menu_item_titled(&menu, &chase) else {
            println!("FAIL status menu missing {chase}");
            Self::print_menu(&menu);
            return false;
        };
        unsafe {
            let _: () = msg_send![self, togglePetWait: &*item];
        }
        if self.ivars().overlay.pet_waiting(-1) {
            println!("FAIL menu chase did not resume");
            return false;
        }
        println!("PASS status menu wait");
        true
    }

    fn menu_item_titled(menu: &NSMenu, title: &str) -> Option<Retained<NSMenuItem>> {
        for i in 0..menu.numberOfItems() {
            let Some(item) = menu.itemAtIndex(i) else { continue };
            if item.isSeparatorItem() {
                continue;
            }
            if item.title().to_string() == title {
                return Some(item);
            }
        }
        None
    }

    fn print_menu(menu: &NSMenu) {
        for i in 0..menu.numberOfItems() {
            let Some(item) = menu.itemAtIndex(i) else { continue };
            if item.isSeparatorItem() {
                println!("    ---");
            } else {
                println!("    {}", item.title().to_string());
            }
        }
    }

    fn add_wait_items(&self, m: &NSMenu, lang: &str, enabled: bool) {
        let extras = self.ivars().overlay.extra_pet_count();
        self.add_wait_item(m, lang, enabled, -1, extras > 0);
        for slot in 0..extras {
            self.add_wait_item(m, lang, enabled, slot as isize, true);
        }
    }

    fn add_wait_item(&self, m: &NSMenu, lang: &str, enabled: bool, slot: isize, named: bool) {
        let waiting = self.ivars().overlay.pet_waiting(slot);
        let action = if waiting { "继续追逐" } else { "原地等待" };
        let title = if named {
            format!("{} · {}", self.pet_menu_name(slot), crate::studio_ux::tr(lang, action))
        } else {
            crate::studio_ux::tr(lang, action)
        };
        self.add_item(m, &title, sel!(togglePetWait:), false, "");
        if let Some(item) = m.itemAtIndex(m.numberOfItems() - 1) {
            item.setTag(slot);
            item.setEnabled(enabled);
        }
    }

    fn pet_menu_name(&self, slot: isize) -> String {
        let m = self.ivars().model.borrow();
        if slot < 0 {
            if m.petName.is_empty() {
                m.current.short_name()
            } else {
                m.petName.clone()
            }
        } else if m.extraPetName.is_empty() {
            format!("{} {}", m.current.short_name(), slot + 2)
        } else {
            m.extraPetName.clone()
        }
    }

    fn add_item(&self, m: &NSMenu, title: &str, action: objc2::runtime::Sel, on: bool, key: &str) {
        let item = unsafe {
            NSMenuItem::initWithTitle_action_keyEquivalent(
                NSMenuItem::alloc(mtm()),
                &NSString::from_str(title),
                Some(action),
                &NSString::from_str(key),
            )
        };
        unsafe { item.setTarget(Some(self as &AppDelegate as &AnyObject)) };
        item.setState(if on { NSControlStateValueOn } else { 0 });
        m.addItem(&item);
    }

    fn refreshIcons(&self) {
        self.ivars().iconGen.set(self.ivars().iconGen.get() + 1);
        let delay = if self.ivars().iconsReady.get() { 0.1 } else { 0.0 };
        unsafe {
            NSTimer::scheduledTimerWithTimeInterval_target_selector_userInfo_repeats(
                delay,
                self as &AppDelegate as &AnyObject,
                sel!(applyIcons:),
                None,
                false,
            );
        }
    }

    fn drawIcons(&self) {
        let gen = self.ivars().iconGen.get();
        let s = self.ivars().model.borrow().current.clone();
        let first = !self.ivars().iconsReady.get();
        self.ivars().iconsReady.set(true);
        if s.animal == crate::style::Animal::Picture || first {
            let head = Still::head(&s, 66.0);
            let app = Still::appIcon(&s, 512);
            if gen != self.ivars().iconGen.get() {
                return;
            }
            self.applyIconImages(head, app);
            return;
        }
        let out = self.ivars().iconOut.clone();
        std::thread::spawn(move || {
            let head = Still::head(&s, 66.0);
            let app = Still::appIcon(&s, 512);
            if let Ok(mut slot) = out.lock() {
                *slot = Some((gen, head, app));
            }
        });
        unsafe {
            NSTimer::scheduledTimerWithTimeInterval_target_selector_userInfo_repeats(
                0.05,
                self as &AppDelegate as &AnyObject,
                sel!(iconReady:),
                None,
                false,
            );
        }
    }

    fn applyIconImages(
        &self,
        head: Option<objc2_core_foundation::CFRetained<objc2_core_graphics::CGImage>>,
        app: Option<objc2_core_foundation::CFRetained<objc2_core_graphics::CGImage>>,
    ) {
        if let Some(i) = head {
            let g = NSImage::initWithCGImage_size(NSImage::alloc(), &i, NSSize::new(22.0, 22.0));
            let m = self.ivars().model.borrow();
            let state = if m.enabled { "运行中" } else { "已暂停" };
            g.setAccessibilityDescription(Some(&NSString::from_str(&format!(
                "喵趣光标 CatCursor，{}，{}，打开控制中心",
                m.current.short_name(),
                state
            ))));
            if let Some(item) = self.ivars().item.borrow().as_ref() {
                if let Some(button) = item.button(mtm()) {
                    button.setImage(Some(&g));
                }
            }
        }
        if let Some(i) = app {
            let g = NSImage::initWithCGImage_size(NSImage::alloc(), &i, NSSize::new(256.0, 256.0));
            unsafe {
                NSApplication::sharedApplication(mtm()).setApplicationIconImage(Some(&g));
            }
        }
    }

    fn registerHotKey(&self) {
        let mut spec = EventTypeSpec {
            eventClass: K_EVENT_CLASS_KEYBOARD,
            eventKind: K_EVENT_HOT_KEY_PRESSED,
        };
        let mut handler: EventHandlerRef = std::ptr::null_mut();
        unsafe {
            InstallEventHandler(
                GetApplicationEventTarget(),
                hotkey_handler,
                1,
                &spec,
                std::ptr::null_mut(),
                &mut handler,
            );
        }
        let _ = &mut spec;
        self.ivars().hotKeyHandler.set(handler);
        self.bindHotKey();
    }

    fn bindHotKey(&self) {
        let old = self.ivars().hotKey.get();
        if !old.is_null() {
            unsafe { UnregisterEventHotKey(old) };
            self.ivars().hotKey.set(std::ptr::null_mut());
        }
        let (code, mods) = {
            let m = self.ivars().model.borrow();
            (m.hotKeyCode as u32, m.hotKeyMods as u32)
        };
        let mut hot: EventHotKeyRef = std::ptr::null_mut();
        let status = unsafe {
            RegisterEventHotKey(
                code,
                mods,
                EventHotKeyID {
                    signature: 0x43415443,
                    id: 1,
                },
                GetApplicationEventTarget(),
                0,
                &mut hot,
            )
        };
        self.ivars().hotKey.set(hot);
        self.ivars().hotKeyRegistered.set(status == 0);
        crate::studio_ux::set_hotkey_taken(status != 0);
        if status != 0 {
            eprintln!(
                "CatCursor: global shortcut is already taken (OSStatus {})",
                status
            );
        }
    }

    fn buildMainMenu(&self) {
        let main = NSMenu::init(NSMenu::alloc(mtm()));
        let a = unsafe {
            NSMenuItem::initWithTitle_action_keyEquivalent(
                NSMenuItem::alloc(mtm()),
                &NSString::from_str(""),
                None,
                &NSString::from_str(""),
            )
        };
        let e = unsafe {
            NSMenuItem::initWithTitle_action_keyEquivalent(
                NSMenuItem::alloc(mtm()),
                &NSString::from_str(""),
                None,
                &NSString::from_str(""),
            )
        };
        let w = unsafe {
            NSMenuItem::initWithTitle_action_keyEquivalent(
                NSMenuItem::alloc(mtm()),
                &NSString::from_str(""),
                None,
                &NSString::from_str(""),
            )
        };
        // The first item above was created without unsafe; recreate consistently.
        let a = unsafe {
            NSMenuItem::initWithTitle_action_keyEquivalent(
                NSMenuItem::alloc(mtm()),
                &NSString::from_str(""),
                None,
                &NSString::from_str(""),
            )
        };
        let am = NSMenu::init(NSMenu::alloc(mtm()));
        unsafe {
            am.addItemWithTitle_action_keyEquivalent(
                &NSString::from_str("隐藏 CatCursor"),
                Some(sel!(hide:)),
                &NSString::from_str("h"),
            );
            am.addItemWithTitle_action_keyEquivalent(
                &NSString::from_str("退出 CatCursor"),
                Some(sel!(terminate:)),
                &NSString::from_str("q"),
            );
        }
        a.setSubmenu(Some(&am));
        let em = NSMenu::initWithTitle(NSMenu::alloc(mtm()), &NSString::from_str("编辑"));
        for (t, s, k) in [
            ("撤销", sel!(undo:), "z"),
            ("剪切", sel!(cut:), "x"),
            ("拷贝", sel!(copy:), "c"),
            ("粘贴", sel!(paste:), "v"),
            ("全选", sel!(selectAll:), "a"),
        ] {
            unsafe {
                em.addItemWithTitle_action_keyEquivalent(
                    &NSString::from_str(t),
                    Some(s),
                    &NSString::from_str(k),
                );
            }
        }
        e.setSubmenu(Some(&em));
        let wm = NSMenu::initWithTitle(NSMenu::alloc(mtm()), &NSString::from_str("窗口"));
        unsafe {
            wm.addItemWithTitle_action_keyEquivalent(
                &NSString::from_str("关闭"),
                Some(sel!(performClose:)),
                &NSString::from_str("w"),
            );
            wm.addItemWithTitle_action_keyEquivalent(
                &NSString::from_str("最小化"),
                Some(sel!(performMiniaturize:)),
                &NSString::from_str("m"),
            );
        }
        w.setSubmenu(Some(&wm));
        main.addItem(&a);
        main.addItem(&e);
        main.addItem(&w);
        NSApplication::sharedApplication(mtm()).setMainMenu(Some(&main));
    }

    fn togglePet(&self) {
        let mut m = self.ivars().model.borrow_mut();
        let on = !m.enabled;
        m.set_enabled(on);
        drop(m);
        self.refreshIcons();
    }

    fn toss_toy(&self, kind: ToyKind) {
        if !self.ivars().model.borrow().enabled {
            return;
        }
        let loc = NSEvent::mouseLocation();
        self.ivars()
            .overlay
            .yarnTossKind(objc2_core_foundation::CGPoint::new(loc.x, loc.y), kind);
    }

    fn filter_character_menu(&self, query: &str) {
        let Some(item) = self.ivars().item.borrow().as_ref().and_then(|i| i.menu(mtm())) else {
            return;
        };
        let q = query.trim().to_lowercase();
        let n = item.numberOfItems();
        for i in 0..n {
            let Some(top) = item.itemAtIndex(i) else { continue };
            let Some(sub) = top.submenu() else { continue };
            let count = sub.numberOfItems();
            for j in 0..count {
                let Some(row) = sub.itemAtIndex(j) else { continue };
                if row.view().is_some() || row.isSeparatorItem() {
                    continue;
                }
                let title = row.title().to_string();
                if title.starts_with("在工坊") || row.action().is_none() {
                    continue;
                }
                row.setHidden(!q.is_empty() && !title.to_lowercase().contains(&q));
            }
        }
    }

    fn showStudio(&self) {
        if self.ivars().window.borrow().is_none() {
            let w = crate::studio::open_control_center(
                self.ivars().model.clone(),
                self.ivars().overlay.clone(),
            );
            w.setDelegate(Some(ProtocolObject::from_ref(self)));
            *self.ivars().window.borrow_mut() = Some(w);
        } else {
            crate::studio::refresh_open_studio();
        }
        let nsapp = NSApplication::sharedApplication(mtm());
        nsapp.setActivationPolicy(NSApplicationActivationPolicy::Regular);
        if let Some(w) = self.ivars().window.borrow().as_ref() {
            w.makeKeyAndOrderFront(None);
        }
        nsapp.activateIgnoringOtherApps(true);
    }

    fn startSnapPet(&self, args: &[String], i: usize) {
        let style_id = args.get(i + 2).cloned().unwrap_or_default();
        self.ivars().model.borrow_mut().set_selected(style_id);
        unsafe {
            NSTimer::scheduledTimerWithTimeInterval_target_selector_userInfo_repeats(
                1.2,
                self as &AppDelegate as &AnyObject,
                sel!(snapPetStart:),
                None,
                false,
            );
        }
    }
}

fn hotkey_equivalent(code: isize) -> String {
    match code {
        0x23 => "p".to_string(),
        0x0B => "b".to_string(),
        _ => "c".to_string(),
    }
}

fn carbon_to_cocoa_mods(mods: isize) -> NSEventModifierFlags {
    let mut out = NSEventModifierFlags(0);
    if mods & (1 << 12) != 0 {
        out |= NSEventModifierFlags::Control;
    }
    if mods & (1 << 11) != 0 {
        out |= NSEventModifierFlags::Option;
    }
    if mods & (1 << 9) != 0 {
        out |= NSEventModifierFlags::Shift;
    }
    if mods & (1 << 8) != 0 {
        out |= NSEventModifierFlags::Command;
    }
    out
}

/// Rebinds the global pause shortcut after the user changes it.
pub fn reregister_hotkey() {
    LIVE.with(|slot| {
        if let Some(app) = slot.borrow().as_ref() {
            app.bindHotKey();
        }
    });
}

/// Starts the application and runs it until the user quits.
pub fn run(_args: &[String]) {
    let _pool = unsafe { NSAutoreleasePool::new() };
    let model: ModelRef = Rc::new(RefCell::new(Model::new()));
    let overlay = Rc::new(Overlay::new(model.clone()));
    let this = AppDelegate::alloc(mtm()).set_ivars(AppIvars {
        model,
        overlay,
        item: RefCell::new(None),
        window: RefCell::new(None),
        hotKey: Cell::new(std::ptr::null_mut()),
        hotKeyHandler: Cell::new(std::ptr::null_mut()),
        hotKeyRegistered: Cell::new(true),
        instanceLock: Cell::new(-1),
        iconsReady: Cell::new(false),
        iconGen: Cell::new(0),
        iconOut: Arc::new(Mutex::new(None)),
    });
    let this: Retained<AppDelegate> = unsafe { msg_send![super(this), init] };
    LIVE.with(|slot| *slot.borrow_mut() = Some(this.clone()));
    let app = NSApplication::sharedApplication(mtm());
    app.setDelegate(Some(ProtocolObject::from_ref(&*this)));
    app.setActivationPolicy(NSApplicationActivationPolicy::Accessory);
    std::mem::forget(this);
    app.run();
}

/// The action that plays a given animation on the desktop pet.
pub fn play_on_desktop(model: &ModelRef, act: Act) {
    let m = model.borrow();
    m.sound(act);
    drop(m);
    if let Some(app) = LIVE.with(|slot| slot.borrow().clone()) {
        app.ivars().overlay.play_act(act);
    }
}

/// Compatibility shims used by older call sites.
pub struct App {
    pub model: ModelRef,
    pub overlay: Rc<Overlay>,
    pub window: Option<Retained<NSWindow>>,
}

pub fn open_studio(app: &mut App) {
    if app.window.is_none() {
        let w = crate::studio::open_control_center(app.model.clone(), app.overlay.clone());
        app.window = Some(w);
    }
    let nsapp = NSApplication::sharedApplication(mtm());
    nsapp.setActivationPolicy(NSApplicationActivationPolicy::Regular);
    if let Some(w) = &app.window {
        w.makeKeyAndOrderFront(None);
    }
    nsapp.activateIgnoringOtherApps(true);
}
