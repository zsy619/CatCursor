//! Reads the pointer image the window server is drawing.
//!
//! Ported from `Sources/CursorImageProbe.swift`.

/// Runs the probe as a command.
pub fn run() -> bool {
    crate::cursor_image_probe::CursorImageProbe::run()
}
