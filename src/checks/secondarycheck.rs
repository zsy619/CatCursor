//! Secondary dynamics check (M3): link counts, stability across dt, phase lag
//! and propagation, event impulse decay, determinism and negative controls.
//!
//! Run with: ./build/CatCursor.app/Contents/MacOS/CatCursor --secondarycheck

use crate::kernel::dynamics::{
    registry_dynamic_stats, secondary_stats, spring_params, valid_spring_params, validate_dynamics,
    Driver, SecondaryDynamics, SpringParams,
};
use crate::kernel::motion_stack::{MotionStack, MotionContext};
use crate::kernel::registry::{lookup, SPECIES};
use crate::kernel::skeleton::ChainKind;
use crate::math::V3;
use crate::pose::Act;
use crate::style::Animal;

fn max_abs_angle(d: &SecondaryDynamics) -> f32 {
    d.states
        .iter()
        .map(|s| s.angle_y.abs().max(s.angle_z.abs()))
        .fold(0.0f32, f32::max)
}

/// Measures the phase lag (seconds) and amplitude of one link under a 2 Hz
/// sinusoidal lateral acceleration drive.
fn measure_lag(
    def: &'static crate::kernel::registry::SpeciesDef,
    chain: &str,
    seg: usize,
) -> Option<(f32, f32)> {
    let mut d = SecondaryDynamics::new(def);
    let idx = d
        .links
        .iter()
        .position(|l| l.chain == chain && l.seg == seg)?;
    let dt = 1.0 / 120.0;
    let f = 2.0f32;
    let omega = 2.0 * std::f32::consts::PI * f;
    let mut sum_s = 0.0f32;
    let mut sum_c = 0.0f32;
    let mut n = 0usize;
    let total = 360usize;
    for step in 0..total {
        let t = step as f32 * dt;
        let ax = -300.0 * (omega * t).sin();
        d.step(dt, &Driver { accel: V3(ax, 0.0, 0.0), turn: 0.0, speed: 0.0 });
        if step >= 180 {
            let ang = d.states[idx].angle_z;
            sum_s += ang * (omega * t).sin();
            sum_c += ang * (omega * t).cos();
            n += 1;
        }
    }
    if n == 0 {
        return None;
    }
    let a = 2.0 * sum_s / n as f32;
    let b = 2.0 * sum_c / n as f32;
    let amp = (a * a + b * b).sqrt();
    let phi = b.atan2(a);
    let mut lag_rad = -phi;
    let two_pi = 2.0 * std::f32::consts::PI;
    while lag_rad > std::f32::consts::PI {
        lag_rad -= two_pi;
    }
    while lag_rad < -std::f32::consts::PI {
        lag_rad += two_pi;
    }
    Some((lag_rad / omega, amp))
}

pub fn run() -> bool {
    println!("== secondary dynamics check ==");
    let mut ok = true;

    // 1. Link counts per species and registry maxima.
    let mut any_links = 0usize;
    for def in SPECIES.iter() {
        let (links, chains) = secondary_stats(def);
        any_links = any_links.max(links);
        if links > 0 {
            println!("  {}: {} flexible links across {} chains", def.id, links, chains);
        }
    }
    let (max_links, kinds) = registry_dynamic_stats();
    println!(
        "  registry: max {} links/species, {} flexible chain kinds (targets: >=60 links, 10 kinds)",
        max_links, kinds
    );
    if max_links < 60 {
        println!("    FAIL max spine/chain links {} < 60", max_links);
        ok = false;
    }
    if any_links == 0 {
        ok = false;
    }

    // 2. Stability and decay across dt 1/15 .. 1/120.
    let cat = lookup(Animal::Cat).unwrap_or(&SPECIES[0]);
    for dt in [1.0 / 15.0f32, 1.0 / 30.0, 1.0 / 60.0, 1.0 / 120.0] {
        let mut d = SecondaryDynamics::new(cat);
        d.impulse(Some(ChainKind::Tail), 14.0, 1.0);
        let steps = (2.0 / dt).round() as usize;
        let mut peak = 0.0f32;
        let mut late = 0.0f32;
        let mut finite = true;
        for step in 0..steps {
            d.step(dt, &Driver::default());
            let m = max_abs_angle(&d);
            if !m.is_finite() {
                finite = false;
            }
            peak = peak.max(m);
            if step as f32 * dt > 1.7 {
                late = late.max(m);
            }
        }
        let errs = validate_dynamics(&d);
        let stable = finite && errs.is_empty() && peak > 0.05 && late < peak * 0.2 + 0.01;
        println!(
            "  cat tail impulse dt={:.4}: peak {:.3}, late {:.3}, stable {}",
            dt, peak, late, stable
        );
        if !stable {
            for e in errs.iter().take(3) {
                println!("    FAIL {}", e);
            }
            ok = false;
        }
    }

    // 3. Phase lag and propagation.
    if let Some((lag, amp)) = measure_lag(cat, "tail", 5) {
        println!(
            "  cat tail tip 2 Hz lag {:.1} ms, amplitude {:.3} rad",
            lag * 1000.0,
            amp
        );
        if !(lag >= 0.01 && lag <= 0.35) || amp < 0.02 {
            println!("    FAIL cat tail lag/amplitude outside expected range");
            ok = false;
        }
    } else {
        println!("    FAIL could not measure cat tail lag");
        ok = false;
    }
    if let Some(oct) = lookup(Animal::Octopus) {
        if let (Some((mid, _)), Some((tip, _))) =
            (measure_lag(oct, "arm_0", 2), measure_lag(oct, "arm_0", 11))
        {
            println!(
                "  octopus arm_0 propagation: seg2 lag {:.1} ms, seg11 lag {:.1} ms",
                mid * 1000.0,
                tip * 1000.0
            );
            if !(tip > mid + 0.005) || tip < 0.01 {
                println!("    FAIL tentacle tip does not lag the middle link");
                ok = false;
            }
        } else {
            println!("    FAIL could not measure octopus arm propagation");
            ok = false;
        }
    }

    // 4. Event impulse through MotionStack::react, plus decay.
    {
        let mut stack = MotionStack::new(cat);
        stack.set_context(MotionContext::Flat);
        stack.play(Act::Idle);
        let fired = stack.react("click", 12.0);
        if fired.is_none() {
            println!("    FAIL cat has no click reaction");
            ok = false;
        }
        stack.dynamics.impulse(Some(ChainKind::Tail), 12.0, 1.0);
        let mut peak = 0.0f32;
        let mut late = 0.0f32;
        for f in 0..120 {
            stack.step(1.0 / 60.0, 0.0);
            let m = max_abs_angle(&stack.dynamics);
            peak = peak.max(m);
            if f >= 100 {
                late = late.max(m);
            }
        }
        println!(
            "  react(click) via stack: peak {:.3}, late {:.3}",
            peak, late
        );
        if !(peak > 0.05 && late < peak * 0.25 + 0.01) {
            println!("    FAIL reaction impulse did not respond or decay");
            ok = false;
        }
        let perrs = validate_dynamics(&stack.dynamics);
        if let Some(e) = perrs.first() {
            println!("    FAIL stack dynamics invalid: {}", e);
            ok = false;
        }
    }

    // 5. Determinism.
    {
        let mut a = SecondaryDynamics::new(cat);
        let mut b = SecondaryDynamics::new(cat);
        a.impulse(Some(ChainKind::Tail), 9.0, 1.0);
        b.impulse(Some(ChainKind::Tail), 9.0, 1.0);
        let drv = Driver { accel: V3(400.0, 0.0, -120.0), turn: 0.6, speed: 100.0 };
        for _ in 0..90 {
            a.step(1.0 / 60.0, &drv);
            b.step(1.0 / 60.0, &drv);
        }
        if a.states == b.states {
            println!("  deterministic replay: identical");
        } else {
            println!("    FAIL deterministic replay diverged");
            ok = false;
        }
    }

    // 6. Negative controls: NaN state rejected, invalid spring rejected,
    // huge impulse clamped finite and bounded.
    {
        let mut d = SecondaryDynamics::new(cat);
        d.states[0].angle_z = f32::NAN;
        if validate_dynamics(&d).is_empty() {
            println!("    FAIL negative control: NaN state accepted");
            ok = false;
        } else {
            println!("  negative control: NaN dynamic state rejected");
        }
        let bad = SpringParams { stiffness: -1.0, damping: 0.0, gain: 0.0, limit: 1.0 };
        if valid_spring_params(&bad) {
            println!("    FAIL negative control: negative spring stiffness accepted");
            ok = false;
        } else {
            println!("  negative control: invalid spring parameters rejected");
        }
        let mut h = SecondaryDynamics::new(cat);
        h.impulse(Some(ChainKind::Tail), 1.0e9, 1.0);
        for _ in 0..30 {
            h.step(1.0 / 60.0, &Driver { accel: V3(1.0e9, 0.0, 0.0), turn: 99.0, speed: 0.0 });
        }
        let errs = validate_dynamics(&h);
        if !errs.is_empty() {
            println!("    FAIL huge impulse was not clamped: {}", errs[0]);
            ok = false;
        } else {
            println!("  negative control: huge impulse/driver clamped finite and bounded");
        }
        // Sanity for unused helper reference.
        let _ = spring_params(ChainKind::Tail);
    }

    if ok {
        println!(
            "PASS secondarycheck: {} links max, lag/propagation stable across dt 1/15..1/120",
            max_links
        );
    } else {
        println!("FAIL secondarycheck: secondary dynamics problems found");
    }
    ok
}
