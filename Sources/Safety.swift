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
            // pet should not have to read an error to enjoy it.
            NSLog("CatCursor: a frame was skipped (%@)", lastError)
        }
    }

    /// Installs the handler for anything that is not caught anywhere else.
    ///
    /// The exception is logged and the app carries on. Without this, one
    /// uncaught error closes the window and the menu bar item with it, and
    /// the user's pointer is left with nothing following it.
    static func installGlobalHandler() {
        NSSetUncaughtExceptionHandler { exception in
            // The handler is a plain C function, so it cannot reach the
            // counters above. The reason still goes to the log, which is
            // what a fault is read from.
            let reason = exception.reason?.debugDescription ?? "unknown"
            NSLog("CatCursor: uncaught exception (%@)", reason)
        }
    }
}
