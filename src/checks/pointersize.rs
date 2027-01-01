//! Checks the pointer size round trip.
//!
//! Ported from `Sources/PointerSizeCheck.swift`.

use crate::system_pointer_size::SystemPointerSize;

/// Waits for the window server to draw the cursor at the wanted size.
pub fn wait(value: f32, timeout: f64) -> f32 {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs_f64(timeout);
    let mut scale = SystemPointerSize::liveScale();
    while (scale - value).abs() >= 0.02 && std::time::Instant::now() < deadline {
        std::thread::sleep(std::time::Duration::from_millis(30));
        scale = SystemPointerSize::liveScale();
    }
    if (scale - value).abs() >= 0.02 {
        std::thread::sleep(std::time::Duration::from_millis(60));
        scale = SystemPointerSize::liveScale();
    }
    scale
}

/// Runs the check.
pub fn run() -> bool {
    let original = SystemPointerSize::current();
    let originalScale = SystemPointerSize::liveScale();
    println!("system pointer size now: {}", original);
    println!("live cursor scale now: {}", originalScale);
    println!("arrow points: {}", SystemPointerSize::arrowPoints());

    let mut failures: Vec<String> = Vec::new();

    let mut check = |value: f32, label: &str| {
        SystemPointerSize::apply(value);
        let back = SystemPointerSize::current();
        let mut scale = wait(value, 6.0);
        if (scale - value).abs() >= 0.02 {
            SystemPointerSize::apply(value);
            scale = wait(value, 6.0);
        }
        let stored = (back - value).abs() < 0.001;
        let drawn = (scale - value).abs() < 0.02;
        println!(
            "apply {} -> stored {} scale {} {}",
            value,
            back,
            scale,
            if stored && drawn { "OK" } else { "MISMATCH" }
        );
        if !stored {
            failures.push(format!("{}: wrote {}, stored {}", label, value, back));
        }
        if !drawn {
            failures.push(format!("{}: wrote {}, live scale {}", label, value, scale));
        }
    };

    check(SystemPointerSize::minimum(), "minimum");
    check(SystemPointerSize::standard(), "default");
    check(SystemPointerSize::maximum(), "maximum");
    for step in SystemPointerSize::steps() {
        check(step.1, &step.0);
    }

    SystemPointerSize::apply(0.1);
    if (SystemPointerSize::current() - SystemPointerSize::minimum()).abs() > 0.001 {
        failures.push(format!(
            "below minimum: stored {}",
            SystemPointerSize::current()
        ));
    }
    SystemPointerSize::apply(40.0);
    if (SystemPointerSize::current() - SystemPointerSize::maximum()).abs() > 0.001 {
        failures.push(format!(
            "above maximum: stored {}",
            SystemPointerSize::current()
        ));
    }

    SystemPointerSize::apply(original);
    let restored = SystemPointerSize::current();
    let restoredScale = wait(originalScale, 8.0);
    let ok = (restored - original).abs() < 0.001 && (restoredScale - originalScale).abs() < 0.02;
    println!(
        "restore {} -> stored {} scale {} {}",
        original,
        restored,
        restoredScale,
        if ok { "OK" } else { "MISMATCH" }
    );
    if !ok {
        failures.push(format!(
            "restore: wanted {} / {}, got {} / {}",
            original, originalScale, restored, restoredScale
        ));
    }

    if SystemPointerSize::minimum() != 0.5
        || SystemPointerSize::maximum() != 10.0
        || SystemPointerSize::standard() != 1.0
    {
        failures.push("range is not 0.5...10 with default 1.0".into());
    }
    for step in SystemPointerSize::steps() {
        if step.1 < SystemPointerSize::minimum() || step.1 > SystemPointerSize::maximum() {
            failures.push(format!("step {} out of the slider range", step.1));
        }
    }

    if failures.is_empty() {
        println!("PASS pointer size round trip");
        true
    } else {
        println!("FAIL");
        for f in failures {
            println!("  {}", f);
        }
        false
    }
}
