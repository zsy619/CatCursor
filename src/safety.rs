//! Keeps the pet alive when something goes wrong.
//!
//! Ported from `Sources/Safety.swift`.
//!
//! A desktop pet is a small program that draws a picture sixty times a
//! second for as long as the pointer moves. A single bad frame should not
//! take the whole thing down and leave the user with no cursor and no way
//! to open the control centre.
//!
//! Two things are guarded.
//!
//! The first is the draw itself. If the renderer throws, the frame is
//! skipped and the pet carries on with the last good picture. A pet that
//! skips a frame looks like a pet that stutters, which is much better than
//! a pet that has vanished.
//!
//! The second is the whole application. An uncaught Objective-C exception
//! is logged so the next launch can say why the pet disappeared. The
//! process still ends after that log line: AppKit does not continue after
//! an uncaught exception.
//!
//! The guard is deliberately quiet. Nothing is shown to the user, because
//! a pet that complains on every frame is worse than a pet that skips one.

use std::cell::RefCell;
use std::panic::{catch_unwind, AssertUnwindSafe};

thread_local! {
    /// The number of frames that have been skipped because of an error.
    /// It is counted so the number can be reported, and so a fault that
    /// repeats every frame can be told apart from a one-off.
    static SKIPPED_FRAMES: RefCell<u32> = const { RefCell::new(0) };
    /// The reason for the last error, if there was one.
    static LAST_ERROR: RefCell<String> = const { RefCell::new(String::new()) };
    /// The time the last line was written to the log.
    static LAST_LOG: RefCell<f64> = const { RefCell::new(0.0) };
}

/// The guard around the app's own work.
pub struct Safety;

impl Safety {
    /// The number of frames that have been skipped because of an error.
    pub fn skippedFrames() -> u32 {
        SKIPPED_FRAMES.with(|s| *s.borrow())
    }

    /// The reason for the last error, if there was one.
    pub fn lastError() -> String {
        LAST_ERROR.with(|s| s.borrow().clone())
    }

    /// Runs the app's own checks: the drawing and the update.
    ///
    /// The work is done inside a guard, so an error in the drawing or in
    /// the animator cannot take the app down. The result is `None` when the
    /// work failed, and the reason is kept.
    pub fn guarded<T>(work: impl FnOnce() -> T) -> Option<T> {
        match catch_unwind(AssertUnwindSafe(work)) {
            Ok(value) => Some(value),
            Err(payload) => {
                SKIPPED_FRAMES.with(|s| *s.borrow_mut() += 1);
                let reason = describe(&payload);
                LAST_ERROR.with(|s| *s.borrow_mut() = reason.clone());
                // The log is the only place the reason goes. A user watching a
                // pet should not have to read an error to enjoy it. A fault
                // that repeats every frame would otherwise write a line sixty
                // times a second, so the log is limited to one line every five
                // seconds.
                let now = absolute_time();
                let should_log = LAST_LOG.with(|l| {
                    let mut b = l.borrow_mut();
                    if now - *b > 5.0 {
                        *b = now;
                        true
                    } else {
                        false
                    }
                });
                if should_log {
                    eprintln!("CatCursor: a frame was skipped ({})", reason);
                }
                None
            }
        }
    }

    /// Installs the handler for anything that is not caught anywhere else.
    ///
    /// A Swift fatal error is not an Objective-C exception: it raises a signal
    /// and the process is gone before any handler runs. So the signals that
    /// end a process are caught as well, purely so a hidden pointer is
    /// recorded before exiting. Showing the cursor inside the handler is not
    /// async-signal-safe, so the next launch puts the pointer back.
    pub fn installGlobalHandler() {
        unsafe {
            objc2_foundation::NSSetUncaughtExceptionHandler(
                uncaught_exception as *mut objc2_foundation::NSUncaughtExceptionHandler,
            );
            let restore: extern "C" fn(libc::c_int) = restore_signal;
            for sig in [
                libc::SIGTERM,
                libc::SIGINT,
                libc::SIGHUP,
                libc::SIGABRT,
                libc::SIGSEGV,
                libc::SIGBUS,
                libc::SIGILL,
                libc::SIGFPE,
                libc::SIGTRAP,
            ] {
                libc::signal(sig, restore as libc::sighandler_t);
            }
        }
    }
}

/// The signal handler: a hidden pointer is recorded, and the signal is
/// raised again so that the process ends the way it would have.
extern "C" fn restore_signal(sig: libc::c_int) {
    restoreOnCrash();
    unsafe {
        libc::signal(sig, libc::SIG_DFL);
        libc::raise(sig);
    }
}

/// Logs an uncaught Objective-C exception. The process still ends; the log
/// is what tells the next launch why the pet disappeared.
unsafe extern "C-unwind" fn uncaught_exception(exception: &objc2_foundation::NSException) {
    let reason = exception
        .reason()
        .map(|s| s.to_string())
        .unwrap_or_else(|| "unknown".to_string());
    eprintln!("CatCursor: uncaught exception ({})", reason);
}

/// Records that the pointer was hidden, in case the process is going down.
///
/// The write is the only thing a signal handler may do here. Showing the
/// cursor happens on the next launch.
pub fn restoreOnCrash() {
    crate::overlay::SystemPointer::restoreOnCrash();
}

/// Describes what a panic payload holds.
fn describe(payload: &Box<dyn std::any::Any + Send>) -> String {
    if let Some(s) = payload.downcast_ref::<&str>() {
        (*s).to_string()
    } else if let Some(s) = payload.downcast_ref::<String>() {
        s.clone()
    } else {
        "unknown".to_string()
    }
}

/// The number of seconds since the machine started, as a plain number.
fn absolute_time() -> f64 {
    // `CFAbsoluteTimeGetCurrent` is a plain clock read, so the system's own
    // call is used when it can be found.
    unsafe {
        let handle = libc::dlopen(
            b"/System/Library/Frameworks/CoreFoundation.framework/CoreFoundation\0".as_ptr()
                as *const libc::c_char,
            libc::RTLD_LAZY,
        );
        if !handle.is_null() {
            let sym = libc::dlsym(handle, b"CFAbsoluteTimeGetCurrent\0".as_ptr() as *const libc::c_char);
            if !sym.is_null() {
                type F = unsafe extern "C" fn() -> f64;
                let f: F = std::mem::transmute(sym);
                return f();
            }
        }
    }
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs_f64())
        .unwrap_or(0.0)
}
