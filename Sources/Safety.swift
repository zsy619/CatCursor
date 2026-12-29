import AppKit

/// Keeps the pet alive when something goes wrong.
///
/// A desktop pet is a small program that draws a picture sixty times a
/// second for as long as the pointer moves. A single bad frame should not
/// take the whole thing down and leave the user with no cursor and no way
/// to open the control centre.
///
/// Two things are guarded.
///
/// The first is the draw itself. If the renderer throws, the frame is
/// skipped and the pet carries on with the last good picture. A pet that
/// skips a frame looks like a pet that stutters, which is much better than
/// a pet that has vanished.
///
/// The second is the whole application. An uncaught exception is caught,
/// the reason is written to the log, and the app keeps running instead of
/// disappearing. The menu bar icon is still there, so the control centre
/// can still be opened.
///
/// The guard is deliberately quiet. Nothing is shown to the user, because
/// a pet that complains on every frame is worse than a pet that skips one.

enum Safety {
    /// The number of frames that have been skipped because of an error.
    /// It is counted so the number can be reported, and so a fault that
    /// repeats every frame can be told apart from a one-off.
    static private(set) var skippedFrames = 0
    /// The reason for the last error, if there was one.
    static private(set) var lastError = ""

    /// Runs the app's own checks: the drawing and the update.
    ///
    /// The work is done inside a do-catch, so an error in the drawing or in
    /// the animator cannot take the app down.
    static func guarded(_ work: () throws -> Void) {
        do { try work() } catch {
            skippedFrames += 1
            lastError = String(describing: error)
            // The log is the only place the reason goes. A user watching a
            // pet should not have to read an error to enjoy it. A fault
            // that repeats every frame would otherwise write a line sixty
            // times a second, so the log is limited to one line every five
            // seconds.
            let now = CFAbsoluteTimeGetCurrent()
            if now - lastLog > 5 {
                lastLog = now
                NSLog("CatCursor: a frame was skipped (%@)", lastError)
            }
        }
    }
    private static var lastLog: CFTimeInterval = 0

    /// Installs the handler for anything that is not caught anywhere else.
    ///
    /// A Swift fatal error is not an Objective-C exception: it raises a signal
    /// and the process is gone before any handler runs. So the signals that
    /// end a process are caught as well, purely so the system pointer can be
    /// put back before exiting. Without that the user's cursor stays hidden
    /// until they log out. The Objective-C exception handler is kept for the
    /// log message; it cannot keep the app alive.
    static func installGlobalHandler() {
        NSSetUncaughtExceptionHandler { exception in
            let reason = exception.reason?.debugDescription ?? "unknown"
            NSLog("CatCursor: uncaught exception (%@)", reason)
        }
        let restore: @convention(c) (Int32) -> Void = { sig in
            SystemPointer.restoreOnCrash()
            signal(sig, SIG_DFL)
            raise(sig)
        }
        for sig in [SIGTERM, SIGINT, SIGHUP, SIGABRT, SIGSEGV, SIGBUS, SIGILL, SIGFPE, SIGTRAP] {
            signal(sig, restore)
        }
    }
}
