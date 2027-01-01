//! The desktop overlay: the pet, the click dot, the yarn ball, and the
//! system pointer hide.
//!
//! Ported from `Sources/Overlay.swift`.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::atomic::{AtomicI32, Ordering};
use std::sync::{Arc, Mutex};

use block2::RcBlock;
use objc2::rc::Retained;
use objc2::runtime::{AnyObject, ProtocolObject};
use objc2::{define_class, msg_send, DefinedClass, MainThreadOnly, Message};
use objc2_app_kit::{
    NSApplication, NSApplicationDidChangeScreenParametersNotification, NSBackingStoreType, NSColor,
    NSCursor, NSEvent, NSEventMask, NSGraphicsContext, NSImage, NSImageHintCTM, NSPanel, NSScreen, NSView,
    NSWindowAnimationBehavior, NSWindowCollectionBehavior, NSWindowStyleMask,
    NSWorkspace, NSWorkspaceDidActivateApplicationNotification,
    NSWorkspaceDidLaunchApplicationNotification, NSWorkspaceDidWakeNotification,
    NSWorkspaceWillLaunchApplicationNotification,
};
use objc2_core_foundation::{CGPoint, CGRect, CGSize, CFArray, CFDictionary, CFRetained};
use objc2_core_graphics::{
    kCGWindowAlpha, kCGWindowBounds, kCGWindowLayer, kCGWindowNumber, kCGWindowOwnerName,
    kCGWindowOwnerPID, CGBitmapContextCreate, CGBitmapContextCreateImage, CGColorSpace, CGContext,
    CGDirectDisplayID, CGDisplayHideCursor, CGDisplayShowCursor, CGError, CGEventSource,
    CGEventSourceStateID, CGEventType, CGGetActiveDisplayList, CGImage, CGImageAlphaInfo, CGLineCap,
    CGMainDisplayID, CGMutablePath, CGRectContainsPoint, CGRectMakeWithDictionaryRepresentation,
    CGWindowLevelForKey, CGWindowLevelKey, CGWindowListCopyWindowInfo, CGWindowListOption,
    kCGNullWindowID,
};
use objc2_foundation::{
    MainThreadMarker, NSAffineTransform, NSArray, NSDictionary, NSNotificationCenter, NSNumber, NSObject,
    NSObjectProtocol, NSOperationQueue, NSPoint, NSProcessInfo, NSRunLoop, NSRunLoopCommonModes,
    NSString, NSUserDefaults,
};
use objc2_quartz_core::{
    kCAGravityResize, CACurrentMediaTime, CADisplayLink, CAFrameRateRange, CALayer, CATransaction,
};

use crate::cat_view::CatView;
use crate::follower::{Follower, MouseSample, WindowLedge};
use crate::powers::Powers;
use crate::math::*;
use crate::model::ModelRef;
use crate::palette::Palette;
use crate::pose::Act;
use crate::rig::{canvasH, canvasW, originU};
use crate::system_pointer_size::SystemPointerSize;
use crate::system_pointer_speed::read_output_volume;

const FLAG_KEY: &str = "catCursorPointerHidden";
static HIDDEN: AtomicI32 = AtomicI32::new(0);
static WINDOW_LIST_FAILED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// Pre-opened so a signal handler can mark a hidden pointer with `write` only.
static RESTORE_FD: AtomicI32 = AtomicI32::new(-1);

fn crash_flag_path() -> std::path::PathBuf {
    crate::model::store_folder().join("pointer.crash")
}

fn defaults() -> Retained<NSUserDefaults> {
    NSUserDefaults::standardUserDefaults()
}

fn enable_background_cursor() -> bool {
    unsafe {
        let handle = libc::dlopen(std::ptr::null(), libc::RTLD_NOW);
        let a = libc::dlsym(handle, b"_CGSDefaultConnection\0".as_ptr() as *const _);
        let a = if a.is_null() {
            libc::dlsym(handle, b"CGSMainConnectionID\0".as_ptr() as *const _)
        } else {
            a
        };
        let b = libc::dlsym(handle, b"CGSSetConnectionProperty\0".as_ptr() as *const _);
        if a.is_null() || b.is_null() {
            return false;
        }
        let conn: extern "C" fn() -> i32 = std::mem::transmute(a);
        let set: extern "C" fn(i32, i32, *const std::ffi::c_void, *const std::ffi::c_void) -> i32 =
            std::mem::transmute(b);
        let c = conn();
        let key = NSString::from_str("SetsCursorInBackground");
        let yes = objc2_core_foundation::CFBoolean::new(true);
        set(
            c,
            c,
            Retained::as_ptr(&key) as *const _,
            yes as *const _ as *const std::ffi::c_void,
        ) == 0
    }
}

/// Hides the real arrow system-wide.
pub struct SystemPointer;

impl SystemPointer {
    /// Whether the pointer is currently visible.
    pub fn visible() -> bool {
        unsafe {
            let handle = libc::dlopen(std::ptr::null(), libc::RTLD_NOW);
            let sym = libc::dlsym(handle, b"CGCursorIsVisible\0".as_ptr() as *const _);
            if !sym.is_null() {
                let f: extern "C" fn() -> u32 = std::mem::transmute(sym);
                return f() != 0;
            }
        }
        objc2_core_graphics::CGCursorIsVisible()
    }

    fn displays() -> Vec<CGDirectDisplayID> {
        let mut ids = [0u32; 16];
        let mut count = 0u32;
        let err = unsafe { CGGetActiveDisplayList(16, ids.as_mut_ptr(), &mut count) };
        if err == CGError::Success && count > 0 {
            ids[..count as usize].to_vec()
        } else {
            vec![CGMainDisplayID()]
        }
    }

    fn hide_all() -> bool {
        let mut ok = true;
        for id in Self::displays() {
            if CGDisplayHideCursor(id) != CGError::Success {
                ok = false;
            }
        }
        ok
    }

    fn show_all() {
        for id in Self::displays() {
            CGDisplayShowCursor(id);
        }
    }

    /// Hides the pointer, and keeps it hidden if something brought it back.
    pub fn hide() -> bool {
        static READY: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
        if !*READY.get_or_init(enable_background_cursor) {
            return false;
        }
        let hidden = HIDDEN.load(Ordering::SeqCst);
        if hidden == 0 {
            if Self::hide_all() {
                HIDDEN.store(1, Ordering::SeqCst);
                defaults().setBool_forKey(true, &NSString::from_str(FLAG_KEY));
                Self::write_crash_flag();
                true
            } else {
                false
            }
        } else if Self::visible() {
            if Self::hide_all() {
                HIDDEN.store(hidden + 1, Ordering::SeqCst);
                true
            } else {
                false
            }
        } else {
            true
        }
    }

    /// Puts the pointer back.
    pub fn show() {
        while HIDDEN.load(Ordering::SeqCst) > 0 {
            Self::show_all();
            HIDDEN.fetch_sub(1, Ordering::SeqCst);
        }
        if HIDDEN.load(Ordering::SeqCst) == 0 {
            defaults().setBool_forKey(false, &NSString::from_str(FLAG_KEY));
            Self::clear_crash_flag();
        }
    }

    /// Opens the crash flag so a later signal can write to it.
    pub fn armCrashFlag() {
        let path = crash_flag_path();
        let Some(c) = std::ffi::CString::new(path.to_string_lossy().as_bytes()).ok() else {
            return;
        };
        let fd = unsafe { libc::open(c.as_ptr(), libc::O_CREAT | libc::O_RDWR, 0o600) };
        if fd < 0 {
            return;
        }
        let old = RESTORE_FD.swap(fd, Ordering::SeqCst);
        if old >= 0 {
            unsafe { libc::close(old) };
        }
        unsafe {
            libc::ftruncate(fd, 0);
            libc::lseek(fd, 0, libc::SEEK_SET);
        }
    }

    fn write_crash_flag() {
        let fd = RESTORE_FD.load(Ordering::SeqCst);
        if fd < 0 {
            return;
        }
        unsafe {
            libc::lseek(fd, 0, libc::SEEK_SET);
            libc::write(fd, b"1".as_ptr() as *const libc::c_void, 1);
        }
    }

    fn clear_crash_flag() {
        let fd = RESTORE_FD.load(Ordering::SeqCst);
        if fd >= 0 {
            unsafe {
                libc::ftruncate(fd, 0);
                libc::lseek(fd, 0, libc::SEEK_SET);
            }
        }
    }

    fn crash_flag_set() -> bool {
        std::fs::read(crash_flag_path())
            .map(|b| b.contains(&b'1'))
            .unwrap_or(false)
    }

    /// Puts the pointer back if a previous run left it hidden.
    pub fn recoverIfLeftHidden() {
        if !defaults().boolForKey(&NSString::from_str(FLAG_KEY)) && !Self::crash_flag_set() {
            return;
        }
        for _ in 0..4 {
            Self::show_all();
        }
        defaults().setBool_forKey(false, &NSString::from_str(FLAG_KEY));
        Self::clear_crash_flag();
    }

    /// Marks the pointer hidden from a signal handler.
    ///
    /// `CGDisplayShowCursor` is not async-signal-safe, so the handler only
    /// writes one byte to a file that was opened before the crash. The next
    /// launch reads that byte and shows the pointer.
    pub fn restoreOnCrash() {
        let fd = RESTORE_FD.load(Ordering::Relaxed);
        if fd >= 0 {
            unsafe {
                libc::write(fd, b"1".as_ptr() as *const libc::c_void, 1);
            }
        }
    }
}

/// The system output volume.
pub struct SystemVolume;

impl SystemVolume {
    /// The current output volume, or `None` if it cannot be read.
    pub fn read() -> Option<f32> {
        read_output_volume()
    }
}

/// Window levels for the overlay.
pub struct OverlayLevel;

impl OverlayLevel {
    pub fn cursor() -> i32 {
        CGWindowLevelForKey(CGWindowLevelKey::CursorWindowLevelKey)
    }
    pub fn dot() -> i32 {
        Self::cursor() - 1
    }
    pub fn pet() -> i32 {
        Self::cursor() - 2
    }
    pub fn yarn() -> i32 {
        Self::cursor() - 3
    }
}

/// A borderless overlay window.
pub fn overlayWindow(size: CGSize, level: i32) -> Retained<NSPanel> {
    let mtm = unsafe { MainThreadMarker::new_unchecked() };
    let w = unsafe {
        NSPanel::initWithContentRect_styleMask_backing_defer(
            NSPanel::alloc(mtm),
            CGRect::new(CGPoint::new(0.0, 0.0), size),
            NSWindowStyleMask::Borderless | NSWindowStyleMask::NonactivatingPanel,
            NSBackingStoreType::Buffered,
            false,
        )
    };
    unsafe { w.setReleasedWhenClosed(false) };
    w.setOpaque(false);
    w.setBackgroundColor(Some(&NSColor::clearColor()));
    w.setHasShadow(false);
    w.setIgnoresMouseEvents(true);
    w.setHidesOnDeactivate(false);
    w.setLevel(level as isize);
    w.setAnimationBehavior(NSWindowAnimationBehavior::None);
    w.setCollectionBehavior(
        NSWindowCollectionBehavior::CanJoinAllSpaces
            | NSWindowCollectionBehavior::Stationary
            | NSWindowCollectionBehavior::FullScreenAuxiliary
            | NSWindowCollectionBehavior::IgnoresCycle,
    );
    w
}

fn dict_number(d: &NSDictionary<NSString, AnyObject>, key: &objc2_core_foundation::CFString) -> Option<f64> {
    let k = unsafe { &*(key as *const _ as *const NSString) };
    let obj = d.objectForKey(k)?;
    obj.downcast::<NSNumber>().ok().map(|n| n.as_f64())
}

fn dict_int(d: &NSDictionary<NSString, AnyObject>, key: &objc2_core_foundation::CFString) -> Option<i64> {
    dict_number(d, key).map(|v| v as i64)
}

fn dict_string(d: &NSDictionary<NSString, AnyObject>, key: &objc2_core_foundation::CFString) -> String {
    let k = unsafe { &*(key as *const _ as *const NSString) };
    d.objectForKey(k)
        .and_then(|o| o.downcast::<NSString>().ok())
        .map(|s| s.to_string())
        .unwrap_or_default()
}

fn dict_rect(d: &NSDictionary<NSString, AnyObject>) -> Option<CGRect> {
    let k = unsafe { &*(kCGWindowBounds as *const _ as *const NSString) };
    let obj = d.objectForKey(k)?;
    let bounds = obj.downcast::<NSDictionary>().ok()?;
    let cf = unsafe { &*(Retained::as_ptr(&bounds) as *const CFDictionary) };
    let mut rect = CGRect::new(CGPoint::new(0.0, 0.0), CGSize::new(0.0, 0.0));
    if unsafe { CGRectMakeWithDictionaryRepresentation(Some(cf), &mut rect) } {
        Some(rect)
    } else {
        None
    }
}

/// Scans visible application windows.
pub struct WindowPerchScanner;

impl WindowPerchScanner {
    /// One pass over the window list.
    pub fn scan(includeLedges: bool, dotWindow: i32) -> (Vec<WindowLedge>, bool, bool) {
        Self::scan_at(includeLedges, dotWindow, Self::desktopTop(), &Self::screen_y_spans())
    }

    /// AppKit y-ranges of every screen, read on the main thread.
    pub fn screen_y_spans() -> Vec<(f64, f64)> {
        let mtm = unsafe { MainThreadMarker::new_unchecked() };
        let screens = NSScreen::screens(mtm);
        let mut spans = Vec::new();
        for i in 0..screens.count() {
            let f = screens.objectAtIndex(i).frame();
            spans.push((f.origin.y, f.origin.y + f.size.height));
        }
        spans
    }

    /// One pass over the window list, using a desktop height already read on
    /// the main thread.
    pub fn scan_at(
        includeLedges: bool,
        dotWindow: i32,
        desktopHeight: f64,
        screenYs: &[(f64, f64)],
    ) -> (Vec<WindowLedge>, bool, bool) {
        let Some(list) = CGWindowListCopyWindowInfo(CGWindowListOption::OptionOnScreenOnly, kCGNullWindowID)
        else {
            WINDOW_LIST_FAILED.store(true, Ordering::SeqCst);
            return (Vec::new(), false, false);
        };
        WINDOW_LIST_FAILED.store(false, Ordering::SeqCst);
        let n = list.count();
        let mut infos: Vec<Retained<NSDictionary<NSString, AnyObject>>> = Vec::new();
        for i in 0..n {
            let p = unsafe { list.value_at_index(i) };
            if p.is_null() {
                continue;
            }
            if let Some(d) = unsafe { Retained::retain(p as *mut NSDictionary<NSString, AnyObject>) } {
                infos.push(d);
            }
        }
        let mut menuOpen = false;
        for info in &infos {
            if dict_int(info, unsafe { kCGWindowLayer }) == Some(101) {
                menuOpen = true;
                break;
            }
        }
        let myPID = NSProcessInfo::processInfo().processIdentifier() as i64;
        let mut covered = false;
        if dotWindow > 0 {
            for info in &infos {
                let num = dict_int(info, unsafe { kCGWindowNumber }).unwrap_or(0);
                if num == dotWindow as i64 {
                    break;
                }
                if dict_int(info, unsafe { kCGWindowOwnerPID }) == Some(myPID) {
                    continue;
                }
                let owner = dict_string(info, unsafe { kCGWindowOwnerName });
                if ["Window Server", "Dock", "SystemUIServer", "Control Center"].contains(&owner.as_str())
                {
                    continue;
                }
                if dict_number(info, unsafe { kCGWindowAlpha }).unwrap_or(1.0) < 0.15 {
                    continue;
                }
                if dict_int(info, unsafe { kCGWindowLayer }).unwrap_or(0) < 0 {
                    continue;
                }
                let Some(rect) = dict_rect(info) else { continue };
                if rect.size.width < 40.0 || rect.size.height < 40.0 {
                    continue;
                }
                covered = true;
                break;
            }
        }
        if !includeLedges {
            return (Vec::new(), menuOpen, covered);
        }
        let mut ledges = Vec::new();
        for info in &infos {
            if dict_int(info, unsafe { kCGWindowLayer }) != Some(0) {
                continue;
            }
            if dict_int(info, unsafe { kCGWindowOwnerPID }) == Some(myPID) {
                continue;
            }
            if dict_number(info, unsafe { kCGWindowAlpha }).unwrap_or(1.0) < 0.2 {
                continue;
            }
            let Some(cgRect) = dict_rect(info) else { continue };
            if cgRect.size.width < 200.0 || cgRect.size.height < 100.0 {
                continue;
            }
            let topBarY = cg_to_appkit_y(cgRect.origin.y, desktopHeight);
            if !title_bar_usable(topBarY, desktopHeight, screenYs) {
                continue;
            }
            let minX = cgRect.origin.x + 40.0;
            let maxX = cgRect.origin.x + cgRect.size.width - 40.0;
            let mut covers = Vec::new();
            for other in &infos {
                if dict_int(other, unsafe { kCGWindowNumber }) == dict_int(info, unsafe { kCGWindowNumber }) {
                    break;
                }
                if dict_int(other, unsafe { kCGWindowLayer }) != Some(0) {
                    continue;
                }
                let Some(cover) = dict_rect(other) else { continue };
                let coverTop = cg_to_appkit_y(cover.origin.y, desktopHeight);
                let coverBot = cg_to_appkit_y(cover.origin.y + cover.size.height, desktopHeight);
                if topBarY < coverBot - 2.0 || topBarY > coverTop + 2.0 {
                    continue;
                }
                covers.push((cover.origin.x, cover.origin.x + cover.size.width));
            }
            for (a, b) in visible_slices(minX, maxX, &covers) {
                ledges.push(WindowLedge::bar(a, b, topBarY));
                if ledges.len() >= 16 {
                    break;
                }
            }
            if ledges.len() >= 16 {
                break;
            }
        }
        (ledges, menuOpen, covered)
    }

    /// Converts a Core Graphics y, measured down from the top of the main
    /// display, into an AppKit y.
    pub fn desktopTop() -> f64 {
        let mtm = unsafe { MainThreadMarker::new_unchecked() };
        let screens = NSScreen::screens(mtm);
        if screens.count() == 0 {
            return 900.0;
        }
        // Core Graphics y is measured down from the top of the primary
        // display, the one whose AppKit origin is (0, 0). The focused
        // screen can be a secondary display with a different origin.
        for i in 0..screens.count() {
            let f = screens.objectAtIndex(i).frame();
            if f.origin.x.abs() < 0.5 && f.origin.y.abs() < 0.5 {
                return f.size.height;
            }
        }
        let f = screens.objectAtIndex(0).frame();
        f.origin.y + f.size.height
    }

    /// The nearest ledge the pointer is hovering over.
    pub fn nearestLedge(ptr: CGPoint, ledges: &[WindowLedge], threshold: f64) -> Option<WindowLedge> {
        let mut best = None;
        let mut bestDist = threshold;
        for l in ledges {
            if ptr.x < l.minX - 24.0 || ptr.x > l.maxX + 24.0 {
                continue;
            }
            let dy = (ptr.y - l.y).abs();
            if dy < bestDist {
                bestDist = dy;
                best = Some(*l);
            }
        }
        best
    }
}

fn cg_to_appkit_y(cgY: f64, desktopHeight: f64) -> f64 {
    desktopHeight - cgY
}

/// A title bar is usable when it sits inside some screen, away from the
/// menu bar and the dock. Secondary displays can lie above or below the
/// primary one, so the primary height alone is not enough.
fn title_bar_usable(appkit_y: f64, desktop_height: f64, screen_ys: &[(f64, f64)]) -> bool {
    if screen_ys.is_empty() {
        return appkit_y > 60.0 && appkit_y < desktop_height - 24.0;
    }
    screen_ys
        .iter()
        .any(|&(lo, hi)| appkit_y >= lo + 24.0 && appkit_y <= hi - 24.0)
}

/// The uncovered pieces of a title bar after windows in front cut it.
fn visible_slices(min_x: f64, max_x: f64, covers: &[(f64, f64)]) -> Vec<(f64, f64)> {
    let mut spans = vec![(min_x, max_x)];
    for &(c0, c1) in covers {
        let mut next = Vec::new();
        for (a, b) in spans {
            if c1 <= a || c0 >= b {
                next.push((a, b));
                continue;
            }
            if c0 > a {
                next.push((a, c0));
            }
            if c1 < b {
                next.push((c1, b));
            }
        }
        spans = next;
    }
    spans.into_iter().filter(|(a, b)| b - a >= 48.0).collect()
}

#[cfg(test)]
mod coord_tests {
    use super::cg_to_appkit_y;

    #[test]
    fn primary_top_maps_to_the_desktop_height() {
        assert_eq!(cg_to_appkit_y(0.0, 982.0), 982.0);
        assert_eq!(cg_to_appkit_y(120.0, 982.0), 862.0);
    }

    #[test]
    fn a_window_in_the_middle_leaves_two_ledges() {
        let slices = super::visible_slices(40.0, 400.0, &[(160.0, 260.0)]);
        assert_eq!(slices, vec![(40.0, 160.0), (260.0, 400.0)]);
    }

    #[test]
    fn a_title_bar_on_a_screen_above_the_primary_is_kept() {
        let spans = [(0.0, 982.0), (982.0, 1882.0)];
        assert!(super::title_bar_usable(1200.0, 982.0, &spans));
        assert!(!super::title_bar_usable(990.0, 982.0, &spans));
        assert!(!super::title_bar_usable(10.0, 982.0, &spans));
    }
}

fn screen_edge_ledge(ptr: CGPoint) -> Option<WindowLedge> {
    let mtm = unsafe { MainThreadMarker::new_unchecked() };
    let screens = NSScreen::screens(mtm);
    for i in 0..screens.count() {
        let f = screens.objectAtIndex(i).visibleFrame();
        let left = f.origin.x;
        let right = f.origin.x + f.size.width;
        let top = f.origin.y + f.size.height;
        let bot = f.origin.y;
        if ptr.x < left || ptr.x > right || ptr.y < bot || ptr.y > top {
            continue;
        }
        if (top - ptr.y).abs() < 28.0 {
            return Some(WindowLedge::bar(left + 40.0, right - 40.0, top - 8.0));
        }
        if (ptr.x - left).abs() < 28.0 {
            return Some(WindowLedge::wall(left + 24.0, bot + 24.0, top - 24.0));
        }
        if (right - ptr.x).abs() < 28.0 {
            return Some(WindowLedge::wall(right - 24.0, bot + 24.0, top - 24.0));
        }
    }
    None
}

fn screen_wall_heading(ptr: CGPoint) -> Option<f32> {
    let mtm = unsafe { MainThreadMarker::new_unchecked() };
    let screens = NSScreen::screens(mtm);
    for i in 0..screens.count() {
        let f = screens.objectAtIndex(i).visibleFrame();
        let left = f.origin.x;
        let right = f.origin.x + f.size.width;
        let top = f.origin.y + f.size.height;
        let bot = f.origin.y;
        if ptr.x < left || ptr.x > right || ptr.y < bot || ptr.y > top {
            continue;
        }
        if (top - ptr.y).abs() < 28.0 {
            return None;
        }
        if (ptr.x - left).abs() < 28.0 {
            return Some(std::f32::consts::PI);
        }
        if (right - ptr.x).abs() < 28.0 {
            return Some(0.0);
        }
    }
    None
}

fn fullscreen_front() -> bool {
    let Some(list) = CGWindowListCopyWindowInfo(CGWindowListOption::OptionOnScreenOnly, kCGNullWindowID)
    else {
        return false;
    };
    let mtm = unsafe { MainThreadMarker::new_unchecked() };
    let Some(screen) = NSScreen::mainScreen(mtm) else { return false };
    let frame = screen.frame();
    let myPID = NSProcessInfo::processInfo().processIdentifier() as i64;
    for i in 0..list.count() {
        let p = unsafe { list.value_at_index(i) };
        if p.is_null() {
            continue;
        }
        let Some(info) = (unsafe { Retained::retain(p as *mut NSDictionary<NSString, AnyObject>) }) else {
            continue;
        };
        if dict_int(&info, unsafe { kCGWindowOwnerPID }) == Some(myPID) {
            continue;
        }
        if dict_int(&info, unsafe { kCGWindowLayer }).unwrap_or(0) != 0 {
            continue;
        }
        let Some(r) = dict_rect(&info) else { continue };
        if r.size.width >= frame.size.width - 4.0 && r.size.height >= frame.size.height - 4.0 {
            return true;
        }
        break;
    }
    false
}

struct PetHitIvars {}

define_class!(
    #[unsafe(super(NSView))]
    #[thread_kind = MainThreadOnly]
    #[ivars = PetHitIvars]
    struct PetHitView;

    unsafe impl NSObjectProtocol for PetHitView {}

    impl PetHitView {
        #[unsafe(method_id(hitTest:))]
        fn hitTest(&self, _p: NSPoint) -> Option<Retained<NSView>> {
            None
        }
    }
);

fn hex_color(h: &str) -> Retained<NSColor> {
    let v = crate::rig::hex_rgba(h);
    NSColor::colorWithSRGBRed_green_blue_alpha(v.x as f64, v.y as f64, v.z as f64, 1.0)
}

struct YarnViewIvars {
    owner: RefCell<Option<Yarn>>,
    spin: std::cell::Cell<f64>,
}

define_class!(
    #[unsafe(super(NSView))]
    #[thread_kind = MainThreadOnly]
    #[ivars = YarnViewIvars]
    struct YarnView;

    unsafe impl NSObjectProtocol for YarnView {}

    impl YarnView {
        #[unsafe(method_id(hitTest:))]
        fn hitTest(&self, _p: NSPoint) -> Option<Retained<NSView>> {
            None
        }

        #[unsafe(method(drawRect:))]
        fn drawRect(&self, _d: CGRect) {
            let Some(gc) = NSGraphicsContext::currentContext() else { return };
            let c = gc.CGContext();
            let r = 16.0;
            let kind = self
                .ivars()
                .owner
                .borrow()
                .as_ref()
                .map(|o| o.inner.borrow().kind)
                .unwrap_or(ToyKind::Yarn);
            let gold = hex_color(match kind {
                ToyKind::Yarn => Palette::Semantic::yarn,
                ToyKind::Mouse => Palette::Semantic::tip,
                ToyKind::Feather => Palette::Semantic::limb,
                ToyKind::Fish => Palette::Semantic::spine,
            });
            let dark = hex_color(Palette::Semantic::yarnShade);
            CGContext::set_fill_color_with_color(
                Some(&c),
                Some(&NSColor::colorWithWhite_alpha(0.0, 0.14).CGColor()),
            );
            CGContext::fill_ellipse_in_rect(
                Some(&c),
                CGRect::new(CGPoint::new(20.0, 11.0), CGSize::new(34.0, 11.0)),
            );
            let tail = CGMutablePath::new();
            unsafe {
                CGMutablePath::move_to_point(Some(&tail), std::ptr::null(), 38.0, 18.0);
                CGMutablePath::add_curve_to_point(
                    Some(&tail),
                    std::ptr::null(),
                    48.0,
                    8.0,
                    52.0,
                    22.0,
                    61.0,
                    15.0,
                );
            }
            CGContext::set_line_cap(Some(&c), CGLineCap::Round);
            CGContext::add_path(Some(&c), Some(&tail));
            CGContext::set_stroke_color_with_color(Some(&c), Some(&NSColor::whiteColor().CGColor()));
            CGContext::set_line_width(Some(&c), 4.6);
            CGContext::stroke_path(Some(&c));
            CGContext::set_fill_color_with_color(Some(&c), Some(&NSColor::whiteColor().CGColor()));
            CGContext::fill_ellipse_in_rect(
                Some(&c),
                CGRect::new(
                    CGPoint::new(32.0 - r - 1.8, 32.0 - r - 1.8),
                    CGSize::new(2.0 * r + 3.6, 2.0 * r + 3.6),
                ),
            );
            CGContext::add_path(Some(&c), Some(&tail));
            CGContext::set_stroke_color_with_color(Some(&c), Some(&gold.CGColor()));
            CGContext::set_line_width(Some(&c), 2.0);
            CGContext::stroke_path(Some(&c));
            CGContext::translate_ctm(Some(&c), 32.0, 32.0);
            CGContext::rotate_ctm(Some(&c), self.ivars().spin.get());
            CGContext::add_ellipse_in_rect(
                Some(&c),
                CGRect::new(CGPoint::new(-r, -r), CGSize::new(2.0 * r, 2.0 * r)),
            );
            CGContext::clip(Some(&c));
            CGContext::set_fill_color_with_color(Some(&c), Some(&gold.CGColor()));
            CGContext::fill_rect(
                Some(&c),
                CGRect::new(CGPoint::new(-r, -r), CGSize::new(2.0 * r, 2.0 * r)),
            );
            CGContext::set_stroke_color_with_color(Some(&c), Some(&dark.CGColor()));
            CGContext::set_line_width(Some(&c), 1.1);
            for (g, n) in [(0.5, 5), (-1.0, 4), (2.2, 4)] {
                CGContext::save_g_state(Some(&c));
                CGContext::rotate_ctm(Some(&c), g);
                for i in 0..n {
                    let y = 3.0 + i as f64 * 3.2;
                    CGContext::move_to_point(Some(&c), -r, y - 5.0);
                    CGContext::add_quad_curve_to_point(Some(&c), 0.0, y + 7.0, r * 0.7, y - 3.0);
                    CGContext::stroke_path(Some(&c));
                }
                CGContext::restore_g_state(Some(&c));
            }
        }
    }
);

struct YarnInner {
    win: Option<Retained<NSPanel>>,
    view: Option<Retained<YarnView>>,
    c: CGPoint,
    v: (f64, f64),
    spin: f64,
    lastP: CGPoint,
    kind: ToyKind,
}

/// Toys the pet can chase.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToyKind {
    Yarn,
    Mouse,
    Feather,
    Fish,
}

/// A ball of yarn that lives on the screen.
#[derive(Clone)]
pub struct Yarn {
    inner: Rc<RefCell<YarnInner>>,
}

impl Yarn {
    fn new() -> Yarn {
        Yarn {
            inner: Rc::new(RefCell::new(YarnInner {
                win: None,
                view: None,
                c: CGPoint::new(0.0, 0.0),
                v: (0.0, 0.0),
                spin: 0.0,
                lastP: CGPoint::new(0.0, 0.0),
                kind: ToyKind::Yarn,
            })),
        }
    }

    /// Whether the yarn is currently on screen and moving.
    pub fn moving(&self) -> bool {
        let i = self.inner.borrow();
        i.win.is_some() && i.v.0.hypot(i.v.1) > 3.0
    }

    /// Whether the yarn is on screen.
    pub fn present(&self) -> bool {
        self.inner.borrow().win.is_some()
    }

    /// Where the yarn is, if it is on screen.
    pub fn pos(&self) -> Option<CGPoint> {
        if self.present() {
            Some(self.inner.borrow().c)
        } else {
            None
        }
    }

    /// Lets a still toy rest on a nearby window title bar.
    pub fn rest_on_ledges(&self, ledges: &[WindowLedge]) {
        if !self.present() || self.moving() {
            return;
        }
        let c = self.inner.borrow().c;
        let Some(ledge) = WindowPerchScanner::nearestLedge(c, ledges, 28.0) else {
            return;
        };
        if c.x < ledge.minX || c.x > ledge.maxX {
            return;
        }
        {
            let mut i = self.inner.borrow_mut();
            i.c.y = ledge.y;
            i.v = (0.0, 0.0);
        }
        self.place();
    }

    fn place(&self) {
        let i = self.inner.borrow();
        if let Some(w) = &i.win {
            w.setFrameOrigin(NSPoint::new(i.c.x - 32.0, i.c.y - 32.0));
        }
    }

    /// Throws a toy onto the screen.
    pub fn toss_kind(&self, from: CGPoint, kind: ToyKind) {
        {
            let mut i = self.inner.borrow_mut();
            i.kind = kind;
            if let Some(v) = &i.view {
                v.setNeedsDisplay(true);
            }
        }
        self.toss(from);
    }

    /// Throws the yarn onto the screen.
    pub fn toss(&self, from: CGPoint) {
        {
            let mut i = self.inner.borrow_mut();
            if i.win.is_none() {
                let w = overlayWindow(CGSize::new(64.0, 64.0), OverlayLevel::yarn());
                let mtm = unsafe { MainThreadMarker::new_unchecked() };
                let view = YarnView::alloc(mtm).set_ivars(YarnViewIvars {
                    owner: RefCell::new(Some(self.clone())),
                    spin: std::cell::Cell::new(0.0),
                });
                let view: Retained<YarnView> =
                    unsafe { msg_send![super(view), initWithFrame: CGRect::new(CGPoint::new(0.0, 0.0), CGSize::new(64.0, 64.0))] };
                w.setContentView(Some(&Retained::into_super(view.clone())));
                i.win = Some(w);
                i.view = Some(view);
            }
            i.c = from;
            let dx = crate::style::rand_in(380.0, 620.0) as f64 * if crate::style::rand_bool() { 1.0 } else { -1.0 };
            let dy = crate::style::rand_in(-300.0, 300.0) as f64;
            i.v = (dx, dy);
        }
        if let Some(w) = &self.inner.borrow().win {
            w.orderFrontRegardless();
        }
        self.place();
    }

    /// Takes the yarn off the screen.
    pub fn remove(&self) {
        let mut i = self.inner.borrow_mut();
        if let Some(w) = &i.win {
            w.orderOut(None);
        }
        i.win = None;
        i.view = None;
    }

    /// Whether the yarn window lets mouse events pass through.
    fn ignores_mouse(&self) -> bool {
        self.inner
            .borrow()
            .win
            .as_ref()
            .is_some_and(|w| w.ignoresMouseEvents())
    }

    /// Advances the yarn by one frame.
    pub fn step(&self, dt: f64, pointer: CGPoint, held: bool, _catDrag: bool) {
        if self.inner.borrow().win.is_none() {
            return;
        }
        {
            let mut i = self.inner.borrow_mut();
            let d = dt;
            let pv = ((pointer.x - i.lastP.x) / d, (pointer.y - i.lastP.y) / d);
            i.lastP = pointer;
            let ox = i.c.x - pointer.x;
            let oy = i.c.y - pointer.y;
            let dd = ox.hypot(oy);
            let sp = pv.0.hypot(pv.1);
            if !held && dd < 21.0 && sp > 420.0 {
                let n = dd.max(1.0);
                let push = (sp * 0.45).min(700.0);
                i.v = (
                    ox / n * push * 0.4 + pv.0 / sp * push,
                    oy / n * push * 0.4 + pv.1 / sp * push,
                );
            }
            i.c.x += i.v.0 * d;
            i.c.y += i.v.1 * d;
            i.spin -= i.v.0 * d / 17.0;
            let f = (-1.5 * dt).exp();
            i.v.0 *= f;
            i.v.1 *= f;
            if i.v.0.hypot(i.v.1) < 3.0 {
                i.v = (0.0, 0.0);
            }
            let mtm = unsafe { MainThreadMarker::new_unchecked() };
            let screens = NSScreen::screens(mtm);
            let mut scr = CGRect::new(CGPoint::new(0.0, 0.0), CGSize::new(0.0, 0.0));
            let mut found = false;
            let mut best = f64::INFINITY;
            for k in 0..screens.count() {
                let s = screens.objectAtIndex(k);
                let fr = s.frame();
                if CGRectContainsPoint(fr, i.c) {
                    scr = s.visibleFrame();
                    found = true;
                    break;
                }
                let mid = CGPoint::new(fr.origin.x + fr.size.width / 2.0, fr.origin.y + fr.size.height / 2.0);
                let dist = (mid.x - i.c.x).hypot(mid.y - i.c.y);
                if dist < best {
                    best = dist;
                    scr = s.visibleFrame();
                    found = true;
                }
            }
            if found {
                let r = 17.0;
                let b = CGRect::new(
                    CGPoint::new(scr.origin.x + r, scr.origin.y + r),
                    CGSize::new((scr.size.width - 2.0 * r).max(0.0), (scr.size.height - 2.0 * r).max(0.0)),
                );
                if i.c.x < b.origin.x {
                    i.c.x = b.origin.x;
                    i.v.0 = i.v.0.abs() * 0.7;
                }
                if i.c.x > b.origin.x + b.size.width {
                    i.c.x = b.origin.x + b.size.width;
                    i.v.0 = -i.v.0.abs() * 0.7;
                }
                if i.c.y < b.origin.y {
                    i.c.y = b.origin.y;
                    i.v.1 = i.v.1.abs() * 0.7;
                }
                if i.c.y > b.origin.y + b.size.height {
                    i.c.y = b.origin.y + b.size.height;
                    i.v.1 = -i.v.1.abs() * 0.7;
                }
            }
        }
        if self.moving() {
            self.place();
            if let Some(v) = &self.inner.borrow().view {
                v.ivars().spin.set(self.inner.borrow().spin);
                v.setNeedsDisplay(true);
            }
        }
    }
}

struct ExtraPet {
    win: Retained<NSPanel>,
    cat: CatView,
    follower: Follower,
    hit: Retained<PetHitView>,
    powers: Powers,
}

impl ExtraPet {
    fn new() -> ExtraPet {
        let cat = CatView::new(CGRect::new(
            CGPoint::new(0.0, 0.0),
            CGSize::new(100.0, 100.0),
        ));
        let win = overlayWindow(CGSize::new(100.0, 100.0), OverlayLevel::pet());
        let mtm = unsafe { MainThreadMarker::new_unchecked() };
        let hit = PetHitView::alloc(mtm).set_ivars(PetHitIvars {});
        let hit: Retained<PetHitView> = unsafe {
            msg_send![super(hit), initWithFrame: CGRect::new(CGPoint::new(0.0, 0.0), CGSize::new(100.0, 100.0))]
        };
        hit.addSubview(&cat.view());
        win.setContentView(Some(&Retained::into_super(hit.clone())));
        cat.set_local_powers(false);
        ExtraPet {
            win,
            cat,
            follower: Follower::new(),
            hit,
            powers: Powers::new(),
        }
    }
}

fn screen_paw(pos: CGPoint, paw: (f64, f64), k: f64) -> (f64, f64) {
    (
        pos.x + (paw.0 - originU.x as f64) * k,
        pos.y + (paw.1 - originU.y as f64) * k,
    )
}

fn union_bounds(
    a: Option<(f64, f64, f64, f64)>,
    b: Option<(f64, f64, f64, f64)>,
) -> Option<(f64, f64, f64, f64)> {
    match (a, b) {
        (Some(a), Some(b)) => Some((a.0.min(b.0), a.1.min(b.1), a.2.max(b.2), a.3.max(b.3))),
        (Some(a), None) => Some(a),
        (None, Some(b)) => Some(b),
        (None, None) => None,
    }
}

fn step_screen_powers(
    powers: &mut Powers,
    dt: f64,
    style: &crate::style::Style,
    pos: CGPoint,
    k: f64,
    act: Act,
    paw: (f64, f64),
    cue: Option<Act>,
    quiet: bool,
) {
    powers.set_drift(0.0, 0.0);
    powers.set_cue(cue);
    powers.step(dt, style, (pos.x, pos.y), k, act, screen_paw(pos, paw, k), quiet);
}

/// Steps every hero's sparks in screen space and paints them on a window
/// that follows the union of those sparks, so a running trail is not clipped
/// to the pet canvas.
fn show_hero_powers(
    i: &mut OverlayInner,
    dt: f64,
    style: &crate::style::Style,
    k: f64,
    hidePet: bool,
    reduceMotion: bool,
    opacity: f64,
) {
    let quiet = hidePet || reduceMotion || i.fade < 0.05;
    let cue = i.follower.cue().or_else(|| {
        if i.follower.anim.t < 0.05
            && matches!(
                i.follower.anim.act,
                Act::LeftPaw | Act::RightPaw | Act::BothPaws | Act::Meow | Act::Fall
            )
        {
            Some(i.follower.anim.act)
        } else {
            None
        }
    });
    step_screen_powers(
        &mut i.powers,
        dt,
        style,
        i.follower.pos,
        k,
        i.follower.anim.act,
        i.cat.last_paw(),
        cue,
        quiet,
    );
    for n in 0..i.extras.len() {
        let extra_cue = i.extras[n].follower.cue().or_else(|| {
            if i.extras[n].follower.anim.t < 0.05
                && matches!(
                    i.extras[n].follower.anim.act,
                    Act::LeftPaw | Act::RightPaw | Act::BothPaws | Act::Meow | Act::Fall
                )
            {
                Some(i.extras[n].follower.anim.act)
            } else {
                None
            }
        });
        let pos = i.extras[n].follower.pos;
        let act = i.extras[n].follower.anim.act;
        let paw = i.extras[n].cat.last_paw();
        step_screen_powers(
            &mut i.extras[n].powers,
            dt,
            style,
            pos,
            k,
            act,
            paw,
            extra_cue,
            quiet,
        );
    }
    if hidePet {
        i.powerWin.orderOut(None);
        return;
    }
    let mut box_ = i.powers.bounds();
    for extra in &i.extras {
        box_ = union_bounds(box_, extra.powers.bounds());
    }
    let Some((min_x, min_y, max_x, max_y)) = box_ else {
        i.powerWin.orderOut(None);
        unsafe {
            i.powerLayer.setContents(None);
        }
        return;
    };
    let pad = 28.0;
    let origin = CGPoint::new(min_x - pad, min_y - pad);
    let size = CGSize::new(
        (max_x - min_x + pad * 2.0).max(8.0),
        (max_y - min_y + pad * 2.0).max(8.0),
    );
    i.powerWin.setFrame_display(CGRect::new(origin, size), false);
    if let Some(v) = i.powerWin.contentView() {
        v.setFrame(CGRect::new(CGPoint::new(0.0, 0.0), size));
    }
    i.powerLayer.setFrame(CGRect::new(CGPoint::new(0.0, 0.0), size));
    let scale = i.powerWin.backingScaleFactor().max(1.0);
    i.powerLayer.setContentsScale(scale);
    let w = (size.width * scale).max(1.0) as usize;
    let h = (size.height * scale).max(1.0) as usize;
    let Some(space) = CGColorSpace::with_name(Some(unsafe { objc2_core_graphics::kCGColorSpaceSRGB }))
    else {
        return;
    };
    let Some(c) = (unsafe {
        CGBitmapContextCreate(
            std::ptr::null_mut(),
            w,
            h,
            8,
            0,
            Some(&space),
            CGImageAlphaInfo::PremultipliedLast.0,
        )
    }) else {
        return;
    };
    CGContext::scale_ctm(Some(&c), scale, scale);
    i.powers.draw(&c, style, (origin.x, origin.y));
    for extra in &i.extras {
        extra.powers.draw(&c, style, (origin.x, origin.y));
    }
    if let Some(img) = CGBitmapContextCreateImage(Some(&c)) {
        unsafe {
            i.powerLayer
                .setContents(Some(&*(&*img as *const CGImage as *const AnyObject)));
        }
    }
    i.powerWin.setAlphaValue(i.fade * opacity);
    i.powerWin.orderFrontRegardless();
    i.win.orderFrontRegardless();
    for extra in &i.extras {
        extra.win.orderFrontRegardless();
    }
}

fn follower_slot(i: &mut OverlayInner, slot: isize) -> Option<&mut Follower> {
    if slot < 0 {
        Some(&mut i.follower)
    } else {
        i.extras.get_mut(slot as usize).map(|e| &mut e.follower)
    }
}

/// The live overlay state.
pub struct OverlayInner {
    pub follower: Follower,
    pub yarn: Yarn,
    pub script: Option<Box<dyn FnMut(f64) -> Option<MouseSample>>>,
    cat: CatView,
    win: Retained<NSPanel>,
    powerWin: Retained<NSPanel>,
    powerLayer: Retained<CALayer>,
    powers: Powers,
    dotWin: Retained<NSPanel>,
    dot: Retained<CALayer>,
    glyph: Retained<CALayer>,
    link: Option<Retained<CADisplayLink>>,
    ticker: Option<Retained<OverlayTicker>>,
    before: f64,
    slow: f64,
    tick: i32,
    counts: (u32, u32, u32),
    keys: u32,
    typingHidden: bool,
    fade: f64,
    scroll: f64,
    monitors: Vec<Retained<AnyObject>>,
    volume: Option<f32>,
    volumeEvent: Option<f32>,
    busyUntil: f64,
    menuOpen: bool,
    observers: Vec<Retained<ProtocolObject<dyn NSObjectProtocol>>>,
    ledges: Vec<WindowLedge>,
    scanInFlight: bool,
    scanOut: Arc<Mutex<Option<(Vec<WindowLedge>, bool, bool)>>>,
    scanJoin: Option<std::thread::JoinHandle<()>>,
    windowListFailed: bool,
    heldBlocks: Vec<Box<dyn std::any::Any>>,
    petHit: Retained<PetHitView>,
    extras: Vec<ExtraPet>,
    scrollMonitorFailed: bool,
    pointerCovered: bool,
    arrowSig: String,
    glyphSig: String,
    dotScale: f32,
    pointerSide: f64,
    orderedOnTop: bool,
    topLevel: Option<(i32, i32)>,
    wantPointerHidden: bool,
    scriptT: f64,
    running: bool,
    model: ModelRef,
}

struct TickerIvars {
    overlay: RefCell<Option<Overlay>>,
}

define_class!(
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[ivars = TickerIvars]
    struct OverlayTicker;

    unsafe impl NSObjectProtocol for OverlayTicker {}

    impl OverlayTicker {
        #[unsafe(method(frame:))]
        fn frame(&self, link: &CADisplayLink) {
            if let Some(o) = self.ivars().overlay.borrow().as_ref() {
                o.frame(link);
            }
        }
    }
);

/// The desktop overlay. Cheap to clone; every clone talks to the same pet.
#[derive(Clone)]
pub struct Overlay {
    inner: Rc<RefCell<OverlayInner>>,
}

fn readCounts() -> (u32, u32, u32) {
    (
        CGEventSource::counter_for_event_type(CGEventSourceStateID::CombinedSessionState, CGEventType::LeftMouseDown),
        CGEventSource::counter_for_event_type(CGEventSourceStateID::CombinedSessionState, CGEventType::RightMouseDown),
        CGEventSource::counter_for_event_type(CGEventSourceStateID::CombinedSessionState, CGEventType::OtherMouseDown),
    )
}

fn clamp_pet(p: CGPoint) -> CGPoint {
    let mtm = unsafe { MainThreadMarker::new_unchecked() };
    let screens = NSScreen::screens(mtm);
    if screens.count() == 0 {
        return p;
    }
    let mut best = p;
    let mut bestDist = f64::INFINITY;
    let mut inside = false;
    for i in 0..screens.count() {
        let f = screens.objectAtIndex(i).frame();
        let minX = f.origin.x + 24.0;
        let maxX = f.origin.x + f.size.width - 24.0;
        let minY = f.origin.y + 24.0;
        let maxY = f.origin.y + f.size.height - 24.0;
        if p.x >= f.origin.x
            && p.x <= f.origin.x + f.size.width
            && p.y >= f.origin.y
            && p.y <= f.origin.y + f.size.height
        {
            inside = true;
            best = CGPoint::new(p.x.max(minX).min(maxX), p.y.max(minY).min(maxY));
            break;
        }
        let cx = p.x.max(minX).min(maxX);
        let cy = p.y.max(minY).min(maxY);
        let d = (p.x - cx).hypot(p.y - cy);
        if d < bestDist {
            bestDist = d;
            best = CGPoint::new(cx, cy);
        }
    }
    let _ = inside;
    best
}

fn signature(c: &NSCursor) -> String {
    let size = c.image().size();
    let hot = c.hotSpot();
    format!("{}x{}@{},{}", size.width, size.height, hot.x, hot.y)
}

impl Overlay {
    /// Builds the overlay windows. Nothing is shown until `start`.
    pub fn new(model: ModelRef) -> Overlay {
        let cat = CatView::new(CGRect::new(
            CGPoint::new(0.0, 0.0),
            CGSize::new(100.0, 100.0),
        ));
        let win = overlayWindow(CGSize::new(100.0, 100.0), OverlayLevel::pet());
        let mtm0 = unsafe { MainThreadMarker::new_unchecked() };
        let petHit = PetHitView::alloc(mtm0).set_ivars(PetHitIvars {});
        let petHit: Retained<PetHitView> = unsafe {
            msg_send![super(petHit), initWithFrame: CGRect::new(CGPoint::new(0.0, 0.0), CGSize::new(100.0, 100.0))]
        };
        petHit.addSubview(&cat.view());
        win.setContentView(Some(&Retained::into_super(petHit.clone())));
        cat.set_local_powers(false);
        let powerWin = overlayWindow(CGSize::new(8.0, 8.0), OverlayLevel::yarn());
        let powerView = NSView::initWithFrame(
            NSView::alloc(mtm0),
            CGRect::new(CGPoint::new(0.0, 0.0), CGSize::new(8.0, 8.0)),
        );
        powerView.setWantsLayer(true);
        let powerLayer = CALayer::layer();
        if let Some(layer) = powerView.layer() {
            layer.addSublayer(&powerLayer);
        }
        powerWin.setContentView(Some(&powerView));
        let dotWin = overlayWindow(CGSize::new(96.0, 96.0), OverlayLevel::dot());
        let mtm = unsafe { MainThreadMarker::new_unchecked() };
        let v = NSView::initWithFrame(
            NSView::alloc(mtm),
            CGRect::new(CGPoint::new(0.0, 0.0), CGSize::new(96.0, 96.0)),
        );
        v.setWantsLayer(true);
        let dot = CALayer::layer();
        dot.setBounds(CGRect::new(CGPoint::new(0.0, 0.0), CGSize::new(9.0, 9.0)));
        dot.setCornerRadius(4.5);
        dot.setPosition(CGPoint::new(48.0, 48.0));
        dot.setBorderWidth(1.5);
        dot.setBorderColor(Some(&NSColor::whiteColor().CGColor()));
        dot.setBackgroundColor(Some(&NSColor::colorWithWhite_alpha(0.25, 0.95).CGColor()));
        dot.setShadowOpacity(0.3);
        dot.setShadowRadius(1.5);
        let glyph = CALayer::layer();
        if let Some(layer) = v.layer() {
            layer.addSublayer(&dot);
            layer.addSublayer(&glyph);
        }
        dotWin.setContentView(Some(&v));
        let overlay = Overlay {
            inner: Rc::new(RefCell::new(OverlayInner {
                follower: Follower::new(),
                yarn: Yarn::new(),
                script: None,
                cat,
                win,
                powerWin,
                powerLayer,
                powers: Powers::new(),
                dotWin,
                dot,
                glyph,
                link: None,
                ticker: None,
                before: 0.0,
                slow: 0.0,
                tick: 0,
                counts: (0, 0, 0),
                keys: 0,
                typingHidden: false,
                fade: 1.0,
                scroll: 0.0,
                monitors: Vec::new(),
                volume: None,
                volumeEvent: None,
                busyUntil: 0.0,
                menuOpen: false,
                observers: Vec::new(),
                ledges: Vec::new(),
                scanInFlight: false,
                scanOut: Arc::new(Mutex::new(None)),
                scanJoin: None,
                windowListFailed: false,
                heldBlocks: Vec::new(),
                petHit,
                extras: Vec::new(),
                scrollMonitorFailed: false,
                pointerCovered: false,
                arrowSig: String::new(),
                glyphSig: String::new(),
                dotScale: 0.0,
                pointerSide: 96.0,
                orderedOnTop: false,
                topLevel: None,
                wantPointerHidden: false,
                scriptT: 0.0,
                running: false,
                model,
            })),
        };
        overlay.applyDotSize();
        overlay
    }

    /// Runs a closure against the inner state.
    pub fn withInner<R>(&self, f: impl FnOnce(&mut OverlayInner) -> R) -> R {
        f(&mut self.inner.borrow_mut())
    }

    /// Whether the overlay is running.
    pub fn isRunning(&self) -> bool {
        self.inner.borrow().running
    }

    /// The pet window's number, for snapshots.
    pub fn windowNumber(&self) -> isize {
        self.inner.borrow().win.windowNumber()
    }

    /// Whether every desktop overlay window lets mouse events pass through.
    pub fn overlay_ignores_mouse(&self) -> bool {
        let i = self.inner.borrow();
        i.win.ignoresMouseEvents()
            && i.extras.iter().all(|e| e.win.ignoresMouseEvents())
            && i.powerWin.ignoresMouseEvents()
            && i.dotWin.ignoresMouseEvents()
            && i.yarn.ignores_mouse()
    }

    /// Whether the yarn is on screen.
    pub fn yarnPresent(&self) -> bool {
        self.inner.borrow().yarn.present()
    }

    /// Throws the yarn.
    pub fn yarnToss(&self, from: CGPoint) {
        self.inner.borrow().yarn.toss_kind(from, ToyKind::Yarn);
    }

    /// Throws a named toy.
    pub fn yarnTossKind(&self, from: CGPoint, kind: ToyKind) {
        self.inner.borrow().yarn.toss_kind(from, kind);
    }

    /// Takes the yarn away.
    pub fn yarnRemove(&self) {
        self.inner.borrow().yarn.remove();
    }

    /// Where the desktop pet currently stands, in screen points.
    pub fn pet_pos(&self) -> CGPoint {
        self.inner.borrow().follower.pos
    }

    /// The action the desktop pet is playing.
    pub fn pet_act(&self) -> crate::pose::Act {
        self.inner.borrow().follower.anim.act
    }

    /// Plays an action on the desktop pet.
    pub fn play_act(&self, act: Act) {
        self.inner.borrow_mut().follower.anim.play(act, true);
    }

    /// Whether this desktop pet is sitting still instead of chasing the pointer.
    pub fn pet_waiting(&self, slot: isize) -> bool {
        let i = self.inner.borrow();
        if slot < 0 {
            i.follower.waiting
        } else {
            i.extras.get(slot as usize).map(|e| e.follower.waiting).unwrap_or(false)
        }
    }

    /// How many extra desktop pets are currently on screen.
    pub fn extra_pet_count(&self) -> usize {
        self.inner.borrow().extras.len()
    }

    /// Flips wait/chase for one desktop pet and plays the matching pose.
    pub fn toggle_pet_waiting(&self, slot: isize) {
        let mut i = self.inner.borrow_mut();
        if let Some(f) = follower_slot(&mut i, slot) {
            f.waiting = !f.waiting;
            let act = if f.waiting { Act::Sit } else { Act::Walk };
            f.anim.play(act, true);
        }
    }

    /// Whether the last window-list scan failed.
    pub fn windowListFailed(&self) -> bool {
        self.inner.borrow().windowListFailed
    }

    fn applyDotSize(&self) {
        let mut i = self.inner.borrow_mut();
        let s = SystemPointerSize::size() as f64;
        Self::fitPointerWindow(&mut i, s);
        let d = (9.0 * s).max(4.0);
        let mid = i.pointerSide / 2.0;
        CATransaction::begin();
        CATransaction::setDisableActions(true);
        i.dot.setBounds(CGRect::new(CGPoint::new(0.0, 0.0), CGSize::new(d, d)));
        i.dot.setCornerRadius(d / 2.0);
        i.dot.setBorderWidth((1.5 * s).max(1.0));
        i.dot.setPosition(CGPoint::new(mid, mid));
        CATransaction::commit();
    }

    fn fitPointerWindow(i: &mut OverlayInner, scale: f64) {
        let side = 96.0f64.max(((48.0 * scale.max(1.0)).ceil()) * 2.0);
        if (side - i.pointerSide).abs() <= 0.5 {
            return;
        }
        i.pointerSide = side;
        i.dotWin.setContentSize(CGSize::new(side, side));
        if let Some(v) = i.dotWin.contentView() {
            v.setFrameSize(CGSize::new(side, side));
        }
    }

    fn keepPointerOnTop(&self, force: bool) {
        let mut i = self.inner.borrow_mut();
        let pl = OverlayLevel::pet();
        let dl = OverlayLevel::dot();
        if force || !i.orderedOnTop || i.topLevel != Some((pl, dl)) {
            i.win.setLevel(pl as isize);
            i.dotWin.setLevel(dl as isize);
            i.topLevel = Some((pl, dl));
        }
        if force || !i.orderedOnTop {
            i.powerWin.setLevel(OverlayLevel::yarn() as isize);
            i.powerWin.orderFrontRegardless();
            i.win.orderFrontRegardless();
            i.dotWin.orderFrontRegardless();
            for extra in &i.extras {
                extra.win.setLevel(pl as isize);
                extra.win.orderFrontRegardless();
            }
            i.orderedOnTop = true;
        }
    }

    fn sample(&self) -> MouseSample {
        let mut i = self.inner.borrow_mut();
        let mut m = MouseSample::default();
        let loc = NSEvent::mouseLocation();
        m.p = CGPoint::new(loc.x, loc.y);
        let b = NSEvent::pressedMouseButtons();
        m.left = b & 1 != 0;
        m.right = b & 2 != 0;
        m.other = b & 4 != 0;
        if i.tick & 1 == 0 {
            let c = readCounts();
            m.leftClicks = c.0.wrapping_sub(i.counts.0) as i32;
            m.rightClicks = c.1.wrapping_sub(i.counts.1) as i32;
            m.otherClicks = c.2.wrapping_sub(i.counts.2) as i32;
            i.counts = c;
        }
        m.scroll = i.scroll;
        i.scroll = 0.0;
        m.volume = i.volumeEvent;
        i.volumeEvent = None;
        m.busy = CACurrentMediaTime() < i.busyUntil;
        m.small = i.menuOpen;
        let perch = i.model.borrow().windowPerching && !i.menuOpen;
        if perch {
            m.perchLedge = WindowPerchScanner::nearestLedge(m.p, &i.ledges, 42.0)
                .or_else(|| screen_edge_ledge(m.p));
        }
        m.yarn = i.yarn.pos();
        let edge = screen_edge_ledge(m.p);
        m.nearWall = edge.map(|l| l.vertical).unwrap_or(false);
        m.wallHeading = if m.nearWall {
            screen_wall_heading(m.p)
        } else {
            None
        };
        m
    }

    /// Whether the global scroll monitor could not be installed.
    pub fn scrollMonitorFailed(&self) -> bool {
        self.inner.borrow().scrollMonitorFailed
    }

    fn slowPoll(&self) {
        if let Some(v) = SystemVolume::read() {
            let mut i = self.inner.borrow_mut();
            if let Some(o) = i.volume {
                if (o - v).abs() > 0.004 {
                    i.volumeEvent = Some(v);
                }
            }
            i.volume = Some(v);
        }
        {
            let mut i = self.inner.borrow_mut();
            let wantLedges = i.model.borrow().windowPerching;
            if !wantLedges && !i.ledges.is_empty() {
                i.ledges.clear();
            }
            let scanned = i.scanOut.lock().ok().and_then(|mut slot| slot.take());
            if let Some((ledges, menuOpen, covered)) = scanned {
                i.menuOpen = menuOpen;
                i.ledges = if i.model.borrow().windowPerching {
                    ledges
                } else {
                    Vec::new()
                };
                i.pointerCovered = covered;
                i.scanInFlight = false;
            }
            if !i.scanInFlight {
                i.scanInFlight = true;
                let dotNum = i.dotWin.windowNumber() as i32;
                let desktopTop = WindowPerchScanner::desktopTop();
                let screenYs = WindowPerchScanner::screen_y_spans();
                let out = i.scanOut.clone();
                if let Some(h) = i.scanJoin.take() {
                    let _ = h.join();
                }
                drop(i);
                let handle = std::thread::spawn(move || {
                    let result = WindowPerchScanner::scan_at(wantLedges, dotNum, desktopTop, &screenYs);
                    if let Ok(mut slot) = out.lock() {
                        *slot = Some(result);
                    }
                });
                let mut inner = self.inner.borrow_mut();
                inner.scanJoin = Some(handle);
                inner.windowListFailed = WINDOW_LIST_FAILED.load(Ordering::SeqCst);
            } else {
                drop(i);
            }
        }
        {
            let inner = self.inner.borrow();
            let mut m = inner.model.borrow_mut();
            if m.followSystemPointer {
                let sys = SystemPointerSize::liveScale();
                if (sys - m.systemPointerSize).abs() > 0.01 {
                    m.systemPointerSize = sys;
                    drop(m);
                    crate::studio::refresh_pointer_size_label();
                }
            }
        }
        if (SystemPointerSize::size() - self.inner.borrow().dotScale).abs() > 0.01 {
            self.inner.borrow_mut().dotScale = SystemPointerSize::size();
            self.applyDotSize();
            self.inner.borrow_mut().glyphSig.clear();
        }
        self.keepPointerOnTop(false);
        let showDot = self.inner.borrow().model.borrow().showDot;
        if showDot {
            #[allow(deprecated)]
            if let Some(c) = NSCursor::currentSystemCursor() {
                let scale = SystemPointerSize::size() as f64;
                let sig = format!("{}|{}", signature(&c), scale);
                if sig != self.inner.borrow().glyphSig {
                    self.inner.borrow_mut().glyphSig = sig;
                    CATransaction::begin();
                    CATransaction::setDisableActions(true);
                    let mut i = self.inner.borrow_mut();
                    if signature(&c) == i.arrowSig {
                        i.glyph.setHidden(true);
                        i.dot.setHidden(false);
                    } else {
                        let mut r = CGRect::new(CGPoint::new(0.0, 0.0), c.image().size());
                        let transform = NSAffineTransform::transform();
                        transform.scaleBy(2.0);
                        let hints = objc2_foundation::NSDictionary::from_slices(
                            &[unsafe { NSImageHintCTM }],
                            &[transform.as_ref() as &AnyObject],
                        );
                        if let Some(img) = unsafe {
                            c.image()
                                .CGImageForProposedRect_context_hints(&mut r, None, Some(&hints))
                        } {
                            unsafe {
                                i.glyph.setContents(Some(&*(&*img as *const _ as *const AnyObject)));
                            }
                        }
                        Self::fitPointerWindow(&mut i, scale);
                        let mid = i.pointerSide / 2.0;
                        let w = c.image().size().width * scale;
                        let h = c.image().size().height * scale;
                        i.glyph.setFrame(CGRect::new(
                            CGPoint::new(
                                mid - c.hotSpot().x * scale,
                                mid - (c.image().size().height - c.hotSpot().y) * scale,
                            ),
                            CGSize::new(w, h),
                        ));
                        unsafe { i.glyph.setContentsGravity(kCAGravityResize) };
                        i.glyph.setHidden(false);
                        i.dot.setHidden(true);
                    }
                    CATransaction::commit();
                }
            }
        }
    }

    fn frame(&self, l: &CADisplayLink) {
        let now = l.timestamp();
        let dt = {
            let mut i = self.inner.borrow_mut();
            let dt = if i.before == 0.0 {
                1.0 / 60.0
            } else {
                (now - i.before).min(0.05)
            };
            i.before = now;
            i.tick += 1;
            i.slow += dt;
            dt
        };
        let scanEvery = if self.inner.borrow().ledges.len() > 8 { 0.7 } else { 0.35 };
        if self.inner.borrow().slow > scanEvery {
            self.inner.borrow_mut().slow = 0.0;
            crate::model::Model::flushPendingDefaults();
            if self.inner.borrow().script.is_none() {
                self.slowPoll();
                crate::studio::follow_system_appearance();
            }
        }
        let m = {
            let mut i = self.inner.borrow_mut();
            if i.script.is_some() {
                i.scriptT += dt;
                let t = i.scriptT;
                let sample = i.script.as_mut().unwrap()(t);
                match sample {
                    Some(x) => x,
                    None => {
                        drop(i);
                        let mtm = unsafe { MainThreadMarker::new_unchecked() };
                        NSApplication::sharedApplication(mtm).terminate(None);
                        return;
                    }
                }
            } else {
                drop(i);
                self.sample()
            }
        };

        let (hidePointer, enabled_script) = {
            let i = self.inner.borrow();
            let hidePointer = i.model.borrow().hidePointer;
            (hidePointer, i.script.is_none())
        };
        let shouldHide = hidePointer && enabled_script && !self.inner.borrow().pointerCovered;
        let want = self.inner.borrow().wantPointerHidden;
        if shouldHide != want {
            self.inner.borrow_mut().wantPointerHidden = shouldHide;
            if shouldHide {
                let ok = SystemPointer::hide();
                self.inner.borrow().model.borrow_mut().hidePointerFailed = !ok;
            } else {
                SystemPointer::show();
                self.inner.borrow().model.borrow_mut().hidePointerFailed = false;
            }
        } else if shouldHide && self.inner.borrow().tick % 6 == 0 {
            let ok = SystemPointer::hide();
            self.inner.borrow().model.borrow_mut().hidePointerFailed = !ok;
        }

        let (k, naps, size, opacity, showBones, current, showDot, hideTyping) = {
            let inner = self.inner.borrow();
            let m = inner.model.borrow();
            (
                m.size / 100.0,
                m.naps,
                m.size,
                m.opacity,
                m.showBones,
                m.current.clone(),
                m.showDot,
                m.hideTyping,
            )
        };
        let _ = size;
        let wasP;
        {
            let mut i = self.inner.borrow_mut();
            i.follower.size = k;
            i.follower.allowSleep = naps;
            {
                let (gap, smooth, speed, sleep, fidget) = {
                    let model = i.model.borrow();
                    (
                        model.followGap,
                        model.followSmooth,
                        model.chaseSpeed,
                        model.sleepDelay,
                        model.fidgetEnabled,
                    )
                };
                i.follower.followGap = gap;
                i.follower.followSmooth = smooth;
                i.follower.chaseSpeed = speed;
                i.follower.sleepDelay = sleep;
                i.follower.fidget = fidget;
            }
            wasP = i.follower.pos;
            i.follower.step(dt, &m);
            let beforeClamp = i.follower.pos;
            i.follower.pos = clamp_pet(i.follower.pos);
            if (i.follower.pos.x - beforeClamp.x).hypot(i.follower.pos.y - beforeClamp.y) > 0.4
                && i.follower.idle() > 1.2
                && i.follower.fidget
            {
                if m.nearWall {
                    i.follower.anim.wallScratch = true;
                    if let Some(h) = m.wallHeading {
                        i.follower.anim.heading = h;
                    }
                }
                i.follower.anim.play(Act::Dig, true);
            }
            if i.script.is_none() {
                if let Some(c) = i.follower.cue() {
                    i.model.borrow().sound(c);
                }
            }
            if i.tick % 6 == 0 {
                let kc = CGEventSource::counter_for_event_type(
                    CGEventSourceStateID::CombinedSessionState,
                    CGEventType::KeyDown,
                );
                if kc != i.keys {
                    i.keys = kc;
                    if hideTyping && i.follower.idle() > 0.3 {
                        i.typingHidden = true;
                    }
                }
            }
            if i.follower.idle() < 0.05 {
                i.typingHidden = false;
            }
            i.fade += ((if i.typingHidden { 0.0 } else { 1.0 }) - i.fade) * (1.0 - (-10.0 * dt).exp());
            let mut hidePet = false;
            {
                let model = i.model.borrow();
                if model.hideOnHover {
                    let d = (m.p.x - i.follower.pos.x).hypot(m.p.y - i.follower.pos.y);
                    if d < 70.0 * k {
                        hidePet = true;
                    }
                }
                if model.hideWhenIdle && i.follower.idle() > 8.0 {
                    hidePet = true;
                }
                if model.hideFullscreen && fullscreen_front() {
                    hidePet = true;
                }
            }
            i.win.setAlphaValue(if hidePet { 0.0 } else { i.fade * opacity });
            i.win.setIgnoresMouseEvents(true);
            i.petHit.setFrame(CGRect::new(
                CGPoint::new(0.0, 0.0),
                i.win.frame().size,
            ));
            i.cat.setFrame(CGRect::new(
                CGPoint::new(0.0, 0.0),
                i.win.frame().size,
            ));
            let q = k * i.follower.shrink();
            let sz = CGSize::new(canvasW as f64 * k, canvasH as f64 * k);
            let o = CGPoint::new(
                i.follower.pos.x - originU.x as f64 * k,
                i.follower.pos.y - originU.y as f64 * k,
            );
            if q < k * 0.995 {
                let r = i.follower.shrink();
                i.win.setFrame_display(
                    CGRect::new(
                        CGPoint::new(
                            i.follower.pos.x - originU.x as f64 * q,
                            i.follower.pos.y - originU.y as f64 * q,
                        ),
                        CGSize::new(sz.width * r, sz.height * r),
                    ),
                    false,
                );
            } else if i.win.frame().size != sz {
                i.win.setFrame_display(CGRect::new(o, sz), false);
            } else if o != i.win.frame().origin {
                i.win.setFrameOrigin(NSPoint::new(o.x, o.y));
            }
            {
                let sleeping = i.follower.anim.act == Act::Sleep && i.follower.idle() > 25.0;
                let still = (i.follower.pos.x - wasP.x).hypot(i.follower.pos.y - wasP.y) < 0.05;
                if !(sleeping && still && i.tick > 2) {
                    let cue = i.follower.cue();
                    let drift = if dt > 0.0 {
                        (
                            -(i.follower.pos.x - wasP.x) / dt / k.max(0.01),
                            -(i.follower.pos.y - wasP.y) / dt / k.max(0.01),
                        )
                    } else {
                        (0.0, 0.0)
                    };
                    i.cat.set_motion(drift.0, drift.1, cue);
                    let OverlayInner { cat, follower, .. } = &mut *i;
                    cat.render(&mut follower.anim, &current, showBones);
                }
            }
            let typingHidden = i.typingHidden;
            let covered = i.pointerCovered;
            let show = showDot && !typingHidden && !covered;
            i.dotWin.setAlphaValue(if show { 1.0 } else { 0.0 });
            let mid = i.pointerSide / 2.0;
            i.dotWin
                .setFrameOrigin(NSPoint::new(m.p.x - mid, m.p.y - mid));
            i.yarn.step(dt, m.p, m.left, false);
            i.yarn.rest_on_ledges(&i.ledges);
            let wantExtras = {
                let model = i.model.borrow();
                if model.extraPet && model.enabled {
                    (model.herdCap.max(1).min(4) - 1).max(0) as usize
                } else {
                    0
                }
            };
            while i.extras.len() < wantExtras {
                i.extras.push(ExtraPet::new());
            }
            while i.extras.len() > wantExtras {
                if let Some(extra) = i.extras.pop() {
                    extra.win.orderOut(None);
                }
            }
            let mut lead = i.follower.pos;
            let gap = i.follower.followGap;
            let smooth = i.follower.followSmooth;
            let speed = i.follower.chaseSpeed;
            let sleep = i.follower.sleepDelay;
            let fidget = i.follower.fidget;
            let fade = i.fade;
            for n in 0..i.extras.len() {
                let mut sample = m.clone();
                sample.p = CGPoint::new(lead.x + 46.0, lead.y);
                sample.yarn = None;
                sample.perchLedge = None;
                {
                    let extra = &mut i.extras[n];
                    extra.follower.size = k;
                    extra.follower.followGap = gap;
                    extra.follower.followSmooth = smooth;
                    extra.follower.chaseSpeed = speed;
                    extra.follower.sleepDelay = sleep;
                    extra.follower.fidget = fidget;
                    extra.follower.step(dt, &sample);
                    extra.follower.pos = clamp_pet(extra.follower.pos);
                    let close = (extra.follower.pos.x - lead.x).hypot(extra.follower.pos.y - lead.y) < 36.0 * k;
                    if close && extra.follower.anim.act != Act::Purr {
                        extra.follower.anim.play(Act::Purr, true);
                    }
                    let eo = CGPoint::new(
                        extra.follower.pos.x - originU.x as f64 * k,
                        extra.follower.pos.y - originU.y as f64 * k,
                    );
                    extra.win.setFrame_display(CGRect::new(eo, sz), false);
                    extra.hit.setFrame(CGRect::new(CGPoint::new(0.0, 0.0), sz));
                    extra.cat.setFrame(CGRect::new(CGPoint::new(0.0, 0.0), sz));
                    extra.win.setIgnoresMouseEvents(true);
                    extra.win.setAlphaValue(if hidePet { 0.0 } else { fade * opacity });
                    extra.win.orderFrontRegardless();
                    lead = extra.follower.pos;
                }
                let style = i.model.borrow().current.clone();
                let extra = &mut i.extras[n];
                extra.cat.set_motion(0.0, 0.0, extra.follower.cue());
                extra.cat.render(&mut extra.follower.anim, &style, showBones);
            }
            let reduceMotion = NSWorkspace::sharedWorkspace().accessibilityDisplayShouldReduceMotion();
            show_hero_powers(&mut i, dt, &current, k, hidePet, reduceMotion, opacity);
        }

        let lowPower = NSProcessInfo::processInfo().isLowPowerModeEnabled();
        let reduceMotion = NSWorkspace::sharedWorkspace().accessibilityDisplayShouldReduceMotion();
        let i = self.inner.borrow();
        let quiet = i.follower.idle() > 1.5
            && (i.follower.pos.x - wasP.x).hypot(i.follower.pos.y - wasP.y) < 0.05
            && !i.yarn.moving();
        let want: f32 = if reduceMotion {
            if quiet { 15.0 } else { 30.0 }
        } else if lowPower {
            30.0
        } else if i.follower.anim.act == Act::Sleep && i.follower.idle() > 25.0 {
            15.0
        } else if quiet {
            30.0
        } else {
            120.0
        };
        if l.preferredFrameRateRange().preferred != want {
            l.setPreferredFrameRateRange(CAFrameRateRange {
                minimum: want,
                maximum: want,
                preferred: want,
            });
        }
    }

    /// Starts the overlay.
    pub fn start(&self) {
        if self.inner.borrow().running {
            return;
        }
        {
            let mut i = self.inner.borrow_mut();
            i.running = true;
            i.before = 0.0;
            i.counts = readCounts();
            i.keys = CGEventSource::counter_for_event_type(
                CGEventSourceStateID::CombinedSessionState,
                CGEventType::KeyDown,
            );
            i.volume = SystemVolume::read();
            i.arrowSig = signature(&NSCursor::arrowCursor());
            let loc = NSEvent::mouseLocation();
            i.follower.jump(CGPoint::new(loc.x + 60.0, loc.y + 30.0));
        }
        self.applyDotSize();
        self.keepPointerOnTop(true);

        let overlay = self.clone();
        let scroll_block = RcBlock::new(move |e: std::ptr::NonNull<NSEvent>| {
            let e = unsafe { e.as_ref() };
            let dy = e.scrollingDeltaY();
            let dx = e.scrollingDeltaX();
            overlay.inner.borrow_mut().scroll += if dy == 0.0 { dx } else { dy };
        });
        if let Some(g) = NSEvent::addGlobalMonitorForEventsMatchingMask_handler(
            NSEventMask::ScrollWheel,
            &scroll_block,
        ) {
            self.inner.borrow_mut().monitors.push(g);
            self.inner.borrow_mut().scrollMonitorFailed = false;
        } else {
            self.inner.borrow_mut().scrollMonitorFailed = true;
        }
        let overlay = self.clone();
        let local_block = RcBlock::new(move |e: std::ptr::NonNull<NSEvent>| -> *mut NSEvent {
            let ev = unsafe { e.as_ref() };
            let dy = ev.scrollingDeltaY();
            let dx = ev.scrollingDeltaX();
            overlay.inner.borrow_mut().scroll += if dy == 0.0 { dx } else { dy };
            e.as_ptr()
        });
        if let Some(l) = unsafe {
            NSEvent::addLocalMonitorForEventsMatchingMask_handler(NSEventMask::ScrollWheel, &local_block)
        } {
            self.inner.borrow_mut().monitors.push(l);
        }
        {
            let mut i = self.inner.borrow_mut();
            i.heldBlocks.push(Box::new(scroll_block));
            i.heldBlocks.push(Box::new(local_block));
        }

        let nc = NSWorkspace::sharedWorkspace().notificationCenter();
        let main = NSOperationQueue::mainQueue();
        let overlay = self.clone();
        let launch = RcBlock::new(move |_n: std::ptr::NonNull<objc2_foundation::NSNotification>| {
            overlay.inner.borrow_mut().busyUntil = CACurrentMediaTime() + 12.0;
        });
        let o1 = unsafe {
            nc.addObserverForName_object_queue_usingBlock(
                Some(NSWorkspaceWillLaunchApplicationNotification),
                None,
                Some(&main),
                &launch,
            )
        };
        let overlay = self.clone();
        let launched = RcBlock::new(move |_n: std::ptr::NonNull<objc2_foundation::NSNotification>| {
            let mut i = overlay.inner.borrow_mut();
            i.busyUntil = i.busyUntil.min(CACurrentMediaTime() + 0.8);
        });
        let o2 = unsafe {
            nc.addObserverForName_object_queue_usingBlock(
                Some(NSWorkspaceDidLaunchApplicationNotification),
                None,
                Some(&main),
                &launched,
            )
        };
        let overlay = self.clone();
        let activated = RcBlock::new(move |_n: std::ptr::NonNull<objc2_foundation::NSNotification>| {
            overlay.keepPointerOnTop(true);
        });
        let o3 = unsafe {
            nc.addObserverForName_object_queue_usingBlock(
                Some(NSWorkspaceDidActivateApplicationNotification),
                None,
                Some(&main),
                &activated,
            )
        };
        let overlay = self.clone();
        let wake = RcBlock::new(move |_n: std::ptr::NonNull<objc2_foundation::NSNotification>| {
            overlay.keepPointerOnTop(true);
            overlay.inner.borrow().win.orderFrontRegardless();
        });
        let o5 = unsafe {
            nc.addObserverForName_object_queue_usingBlock(
                Some(NSWorkspaceDidWakeNotification),
                None,
                Some(&main),
                &wake,
            )
        };
        let overlay = self.clone();
        let screens = RcBlock::new(move |_n: std::ptr::NonNull<objc2_foundation::NSNotification>| {
            overlay.inner.borrow_mut().ledges.clear();
            overlay.applyDotSize();
        });
        let o4 = unsafe {
            NSNotificationCenter::defaultCenter().addObserverForName_object_queue_usingBlock(
                Some(NSApplicationDidChangeScreenParametersNotification),
                None,
                Some(&main),
                &screens,
            )
        };
        {
            let mut i = self.inner.borrow_mut();
            i.observers = vec![o1, o2, o3, o4, o5];
        }
        {
            let mut i = self.inner.borrow_mut();
            i.heldBlocks.push(Box::new(launch));
            i.heldBlocks.push(Box::new(launched));
            i.heldBlocks.push(Box::new(activated));
            i.heldBlocks.push(Box::new(screens));
            i.heldBlocks.push(Box::new(wake));
        }

        let mtm = unsafe { MainThreadMarker::new_unchecked() };
        let ticker = OverlayTicker::alloc(mtm).set_ivars(TickerIvars {
            overlay: RefCell::new(Some(self.clone())),
        });
        let ticker: Retained<OverlayTicker> = unsafe { msg_send![super(ticker), init] };
        let link = unsafe {
            self.inner
                .borrow()
                .win
                .displayLinkWithTarget_selector(&ticker, objc2::sel!(frame:))
        };
        unsafe {
            link.addToRunLoop_forMode(&NSRunLoop::mainRunLoop(), NSRunLoopCommonModes);
        }
        let mut i = self.inner.borrow_mut();
        i.link = Some(link);
        i.ticker = Some(ticker);
    }

    /// Stops the overlay and puts the pointer back.
    pub fn stop(&self) {
        if !self.inner.borrow().running {
            return;
        }
        let mut i = self.inner.borrow_mut();
        i.running = false;
        if let Some(l) = i.link.take() {
            l.invalidate();
        }
        i.ticker = None;
        for m in i.monitors.drain(..) {
            unsafe { NSEvent::removeMonitor(&m) };
        }
        i.heldBlocks.clear();
        let nc = NSWorkspace::sharedWorkspace().notificationCenter();
        for o in i.observers.drain(..) {
            unsafe {
                nc.removeObserver(o.as_ref() as &AnyObject);
                NSNotificationCenter::defaultCenter().removeObserver(o.as_ref() as &AnyObject);
            }
        }
        i.win.orderOut(None);
        i.powerWin.orderOut(None);
        i.dotWin.orderOut(None);
        i.powers = Powers::new();
        for extra in &i.extras {
            extra.win.orderOut(None);
        }
        i.extras.clear();
        i.yarn.remove();
        if let Some(h) = i.scanJoin.take() {
            drop(i);
            let _ = h.join();
        } else {
            drop(i);
        }
        SystemPointer::show();
        let mut i = self.inner.borrow_mut();
        i.pointerCovered = false;
        i.menuOpen = false;
        i.ledges.clear();
        i.glyphSig.clear();
        i.dotScale = 0.0;
        i.typingHidden = false;
        i.fade = 1.0;
        i.tick = 0;
        i.slow = 0.0;
        i.orderedOnTop = false;
        i.wantPointerHidden = false;
    }
}
