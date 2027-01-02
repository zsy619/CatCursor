# objc2 and AppKit gotchas

Traps hit while porting the app from Swift to Rust. Each one cost real time.

## Where the API actually is

- objc2 0.6 / objc2-* 0.3. Read the generated bindings rather than
  guessing: `~/.cargo/registry/src/*/objc2-app-kit-0.3.2/src/generated/`.
- Names keep the Objective-C spelling with the first letter lowercased:
  `setFrameOrigin`, `orderFrontRegardless`, `initWithContentRect_styleMask_backing_defer`.
- `NSCursor.currentSystem()` is `NSCursor::currentSystemCursor()` and returns
  `Option<Retained<NSCursor>>`.

## Subclassing

- `define_class!` (objc2 0.6) is the way to subclass `NSView` or `CALayer`.
  The example lives in `~/.cargo/registry/src/*/objc2-0.6.5/src/macros/define_class.rs`.
- Instance variables go in an `#[ivars = Ivars]` struct; the struct must be
  `Clone`.
- The class needs `unsafe impl NSObjectProtocol for MyClass {}`.

## Threading

- `AVAudioPlayer` is not `Send`/`Sync`, so a `OnceLock<Sounds>` holding one
  will not compile. Either `unsafe impl Send/Sync` (AVFoundation allows
  creating and playing on any thread) or a `thread_local!`.
- `objc2_app_kit` types are main-thread-only. `MainThreadMarker` must be
  used to create them:
  `let mtm = unsafe { objc2::MainThreadMarker::new_unchecked() };`

## The distributed-notification run loop

- A CoreFoundation distributed-notification observer only fires if the
  **run loop is running**. A Rust port that sleeps on a thread instead of
  running `CFRunLoop` waits for the full timeout and never hears the
  notification.
  → `objc2_core_foundation::CFRunLoop::run_in_mode(kCFRunLoopDefaultMode, …)`
- Order matters when a check uses a witness process: the notification must
  be posted **while the witness is alive**, and the witness's output may only
  be read afterwards. Reading the pipe first deadlocks the check into
  "the other applications were not notified".
  → `src/checks/pointercolor.rs`

## The private cursor image

- `CGSDefaultCursorImage` returns the pointer's own image, which is the only
  way to see the pointer (a screen capture does not include it).
- The bitmap has to be read back with `premultipliedLast` and the same
  colour space as the image, or the colours come out wrong.
  → `src/cursor_image_probe.rs`

## The system pointer's colours

- The colours live in `com.apple.universalaccess` as `cursorFill`,
  `cursorOutline` and `cursorIsCustomized`.
- Reading them back through the accessibility interface
  (`_AXInterfaceCopyCursorColorFill`) keeps the app and the system in
  agreement even when the user changed them in the system settings pane.
- The redraw is a **distributed** notification
  (`AXInterfaceCursorStatusDidChangeNotification`). Posting it only to the
  local centre leaves every other application with the old cursor.
  → `src/system_pointer_color.rs`

## Preferences

- `CFPreferencesAnyHost` and `CFPreferencesCurrentUser` are named
  `kCFPreferencesAnyHost` and `kCFPreferencesCurrentUser` in
  `objc2_core_foundation`.
- `UserDefaults(suiteName: "com.apple.universalaccess")` sees the system's
  own pointer settings. `CFPreferencesCopyValue` on that domain came back
  empty in testing, so the defaults path is the one that works.
- `registerDefaults` needs an `NSDictionary` whose key type is awkward to
  build; writing a default once when the key is absent has the same
  end state.

## Private symbols

- `CGSMainConnectionID`, `CGSGetCursorScale`, `CGSSetCursorScale`,
  `CGSDefaultCursorImage`, `CGCursorIsVisible` are resolved with
  `libc::dlsym` at run time, not linked.
- `CursorImageProbe` falls back to `NSCursor::currentSystem()` when
  `CGSDefaultCursorImage` is not available.

## The shader and the structs

- The primitive buffer is memcpy'd into the shader's memory, so the Rust
  `#[repr(C)]` structs and the Metal structs must match field for field.
- `layoutcheck` parses both out of the source text, so the two shader
  lines must stay byte-identical.
  → [[codebase/regression-suite]]

## objc2 feature flags

- Each `objc2-*` crate exposes its frameworks as cargo features. A missing
  feature shows up as "unresolved import" for a module that is in the
  crate's own source tree — check `Cargo.toml` in the crate directory.

## universalaccess cursor prefs must be numeric, not strings

`_AXInterfaceCopyCursorColorFill` / `_AXInterfaceCopyCursorColorOutline` read
the `cursorFill` / `cursorOutline` dictionaries from `com.apple.universalaccess`
and call `_getValue:forType:` on each component. If a component was written as
a string (`defaults write ... -dict red 0 ...` without `-float`), that call
raises `-[NSTaggedPointerString _getValue:forType:]: unrecognized selector`
inside the C function. The Objective-C exception unwinds through the Rust
`extern "C"` frame and the runtime aborts with
`fatal runtime error: Rust cannot catch foreign exceptions, aborting` (exit
134), before the check prints anything. Only `SystemPointerColor` (which uses
`CFNumber`) or `defaults write ... -dict red -float 0 ...` should write these
keys.
