//! Checks the pointer tracking speed round trip.
//!
//! Ported from the system pointer speed helpers in `Sources/SystemPointerSpeed.swift`.

use crate::system_pointer_speed::SystemPointerSpeed;

/// Runs the check: read, write, read back, restore.
pub fn run() -> bool {
    let original = SystemPointerSpeed::current();
    println!("system pointer speed now: {}", original);
    let mut failures: Vec<String> = Vec::new();

    for value in [0.0, 1.0, 5.0, 10.0] {
        if !SystemPointerSpeed::apply(value) {
            failures.push(format!("could not write {}", value));
            continue;
        }
        let back = SystemPointerSpeed::current();
        println!("apply {} -> {}", value, back);
        if (back - value).abs() > 0.05 {
            failures.push(format!("wrote {}, read {}", value, back));
        }
    }

    SystemPointerSpeed::apply(-1.0);
    if (SystemPointerSpeed::current() - SystemPointerSpeed::minimum()).abs() > 0.05 {
        failures.push(format!(
            "below minimum: stored {}",
            SystemPointerSpeed::current()
        ));
    }
    SystemPointerSpeed::apply(40.0);
    if (SystemPointerSpeed::current() - SystemPointerSpeed::maximum()).abs() > 0.05 {
        failures.push(format!(
            "above maximum: stored {}",
            SystemPointerSpeed::current()
        ));
    }

    if !SystemPointerSpeed::restore(original) {
        failures.push(format!("could not restore {}", original));
    }
    let restored = SystemPointerSpeed::current();
    println!("restore {} -> {}", original, restored);
    if (restored - original).abs() > 0.05 {
        failures.push(format!("restore: wanted {}, got {}", original, restored));
    }

    if SystemPointerSpeed::minimum() != 0.0 || SystemPointerSpeed::maximum() != 10.0 {
        failures.push("range is not 0...10".into());
    }

    if failures.is_empty() {
        println!("PASS pointer speed round trip");
        true
    } else {
        println!("FAIL");
        for f in failures {
            println!("  {}", f);
        }
        false
    }
}
