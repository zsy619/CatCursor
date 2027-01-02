//! Checks that the pointer's colours really reach the screen.
//!
//! Ported from `Sources/PointerColorCheck.swift`.
//!
//! The pointer is drawn by the window server, and a screenshot of the screen
//! does not include it. The only way to know what the pointer looks like is to
//! read the image the system has drawn.
//!
//! So the check writes a colour, asks the system to redraw the pointer, and
//! then looks for that colour in the pointer's own image.

use std::time::{Duration, Instant};

use crate::system_pointer_color::{Color, SystemPointerColor};

/// The colour used for the check. It is deliberately unlike any colour the
/// system uses, so that finding it in the pointer proves it was the check that
/// put it there.
pub fn probe() -> Color {
    Color::new(1.0, 0.0, 0.0, 1.0)
}

/// The system notification that tells other running processes to rebuild
/// their cached cursor images.
pub const statusNotification: &str = "AXInterfaceCursorStatusDidChangeNotification";

/// Waits in a separate process for the distributed cursor-status notification.
///
/// Run as `--cursornotifwitness`.
pub fn witness() -> bool {
    use objc2_core_foundation::{CFNotificationCenter, CFString};

    // The flag is the observer's address: it is set when the notification
    // arrives.
    let flag: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
    let ptr = &flag as *const _ as *mut std::sync::atomic::AtomicBool;

    let center = match CFNotificationCenter::distributed_center() {
        Some(c) => c,
        None => {
            println!("FAIL could not reach the distributed notification centre");
            return false;
        }
    };
    let name = CFString::from_str(statusNotification);
    unsafe extern "C-unwind" fn on_notify(
        _center: *mut objc2_core_foundation::CFNotificationCenter,
        observer: *mut std::ffi::c_void,
        _name: *const objc2_core_foundation::CFNotificationName,
        _object: *const std::ffi::c_void,
        _user_info: *const objc2_core_foundation::CFDictionary,
    ) {
        if !observer.is_null() {
            let flag = observer as *mut std::sync::atomic::AtomicBool;
            unsafe { (*flag).store(true, std::sync::atomic::Ordering::SeqCst) };
        }
    }
    let callback: objc2_core_foundation::CFNotificationCallback = Some(on_notify);
    unsafe {
        center.add_observer(
            ptr as *const std::ffi::c_void,
            callback,
            Some(&name),
            std::ptr::null(),
            objc2_core_foundation::CFNotificationSuspensionBehavior::DeliverImmediately,
        );
    }
    println!("READY");
    use std::io::Write;
    let _ = std::io::stdout().flush();

    let deadline = Instant::now() + Duration::from_secs_f64(4.0);
    while !flag.load(std::sync::atomic::Ordering::SeqCst) && Instant::now() < deadline {
        // The notification is delivered on the main run loop, so the loop has
        // to be run for the callback to arrive. Sleeping on a thread instead
        // would wait four seconds and never hear anything.
        let left = (deadline - Instant::now()).as_secs_f64().max(0.0);
        unsafe {
            objc2_core_foundation::CFRunLoop::run_in_mode(
                objc2_core_foundation::kCFRunLoopDefaultMode,
                left.min(0.05),
                false,
            );
        }
    }
    unsafe {
        center.remove_observer(
            ptr as *const std::ffi::c_void,
            Some(&name),
            std::ptr::null(),
        );
    }
    if flag.load(std::sync::atomic::Ordering::SeqCst) {
        println!("NOTIFIED");
        let _ = std::io::stdout().flush();
    }
    flag.load(std::sync::atomic::Ordering::SeqCst)
}

/// One colour found in the pointer's own image.
pub struct PointerColour {
    pub r: i32,
    pub g: i32,
    pub b: i32,
    pub count: i32,
}

/// The colours in the pointer's own image, with their pixel counts.
pub fn pointerColours() -> Vec<PointerColour> {
    let mut out: Vec<PointerColour> = Vec::new();
    let cols = match crate::cursor_image_probe::CursorImageProbe::colours() {
        Some(c) => c,
        None => return out,
    };
    // The probe's colours are the most common first, so the order already
    // matches the Swift version's sorted order.
    for c in cols {
        if c.a < 8 {
            // A nearly transparent pixel is not part of the pointer's colour.
            continue;
        }
        out.push(PointerColour {
            r: c.r as i32,
            g: c.g as i32,
            b: c.b as i32,
            count: c.count as i32,
        });
    }
    out
}

/// Whether the pointer's image contains a colour.
pub fn contains(colour: &Color, colours: &[PointerColour]) -> bool {
    fn part(v: f64) -> i32 {
        (v.clamp(0.0, 1.0) * 255.0).round() as i32
    }
    let target = (part(colour.red), part(colour.green), part(colour.blue));
    colours
        .iter()
        .any(|c| c.r == target.0 && c.g == target.1 && c.b == target.2 && c.count > 40)
}

/// Waits until the pointer's image shows the colour, or the time runs out.
///
/// The window server redraws the pointer on its own schedule, so a single
/// fixed wait was not always enough when the machine was busy.
pub fn waitFor(colour: &Color, timeout: f64) -> Vec<PointerColour> {
    let deadline = Instant::now() + Duration::from_secs_f64(timeout);
    let mut cols = pointerColours();
    while !contains(colour, &cols) && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(100));
        cols = pointerColours();
    }
    cols
}

/// Runs the check.
///
/// The system's own colours are remembered and put back at the end, so that
/// running the check does not leave the pointer in an odd state.
pub fn run() -> bool {
    let originalFill = SystemPointerColor::fill();
    let originalOutline = SystemPointerColor::outline();
    let wasCustomized = SystemPointerColor::isCustomized();

    let mut ok = true;
    // The pointer starts as the system draws it: black on white.
    SystemPointerColor::apply(Color::black(), Color::white());
    let before = waitFor(&Color::black(), 1.5);
    let hadBlack = contains(&Color::black(), &before);
    if !hadBlack {
        println!("FAIL pointer colour: the pointer's own image does not contain the black it was given");
        ok = false;
    }

    // Now the probe colour. A separate witness process listens for the
    // distributed notification that makes other running applications rebuild
    // their cursors too.
    let probe = probe();
    let mut witnessReady = false;
    let mut witnessNotified = false;
    let mut witnessStarted = false;
    let mut witnessStatus = -1;
    let exe = std::env::current_exe().ok();
    if let Some(exe) = exe {
        use std::process::{Command, Stdio};
        let child = Command::new(exe)
            .arg("--cursornotifwitness")
            .stdout(Stdio::piped())
            .spawn();
        match child {
            Ok(mut child) => {
                witnessStarted = true;
                // Wait for the witness to announce that its observer is
                // registered.
                let deadline = Instant::now() + Duration::from_secs_f64(2.0);
                let mut ready = String::new();
                while !witnessReady && Instant::now() < deadline {
                    use std::io::Read;
                    let mut buf = [0u8; 256];
                    match child.stdout.as_mut().map(|s| s.read(&mut buf)) {
                        Some(Ok(0)) | None => break,
                        Some(Ok(n)) => {
                            ready.push_str(&String::from_utf8_lossy(&buf[..n]));
                            if ready.contains('\n') {
                                witnessReady = true;
                            }
                        }
                        Some(Err(_)) => break,
                    }
                }
                // The colour is written while the witness is still listening:
                // the witness has to be alive when the notification is posted,
                // so it is only read and waited for afterwards.
                SystemPointerColor::apply(probe.clone(), Color::white());
                let after = waitFor(&probe, 1.5);
                let hasProbe = contains(&probe, &after);
                if !hasProbe {
                    println!("FAIL pointer colour: the colour was written but the pointer was not redrawn with it");
                    for c in after.iter().take(6) {
                        println!("    #{:02X}{:02X}{:02X}  {} px", c.r, c.g, c.b, c.count);
                    }
                    ok = false;
                }
                // The witness prints "NOTIFIED" when the notification arrives.
                // It is read only after the colour was written, because the
                // witness has to be alive when the notification is posted.
                let rest = {
                    use std::io::Read;
                    let mut s = String::new();
                    if let Some(out) = child.stdout.as_mut() {
                        let _ = out.read_to_string(&mut s);
                    }
                    s
                };
                witnessStatus = child.wait().ok().and_then(|s| s.code()).unwrap_or(-1);
                if rest.contains("NOTIFIED") {
                    witnessNotified = true;
                }
            }
            Err(e) => {
                println!("FAIL pointer colour: could not start the cursor notification witness: {}", e);
                ok = false;
            }
        }
    } else {
        println!("FAIL pointer colour: could not start the cursor notification witness");
        ok = false;
    }

    if witnessStarted && (!witnessReady || !witnessNotified || witnessStatus != 0) {
        println!("FAIL pointer colour: other applications were not notified to rebuild their cursors");
        ok = false;
    }

    // The colours have to come back the way they were.
    if wasCustomized {
        SystemPointerColor::apply(originalFill.clone(), originalOutline.clone());
    } else {
        SystemPointerColor::restoreSystemColors();
    }
    let want = if wasCustomized {
        originalFill.clone()
    } else {
        Color::black()
    };
    let restored = waitFor(&want, 1.5);
    let restoredRight = contains(&want, &restored);
    if !restoredRight {
        println!("FAIL pointer colour: the pointer's original colours were not restored");
        ok = false;
    }

    if ok {
        println!("PASS pointer colour: the colour reaches the pointer the system draws");
    }
    ok
}
