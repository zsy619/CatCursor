//! Contact/IK check for the layered motion stack (M2).
//!
//! For planar-footed archetypes (quadruped, biped) it simulates Walk and Run
//! and measures planted paw movement in world space, IK residual and the Run
//! flight phase; then checks that Ledge context stays valid.
//!
//! Run with: ./build/CatCursor.app/Contents/MacOS/CatCursor --contactcheck

use crate::kernel::motion_stack::{archetype, Archetype, MotionContext, MotionStack};
use crate::kernel::registry::SpeciesDef;
use crate::kernel::skeleton::forward_kinematics;
use crate::pose::Act;

const DT: f32 = 1.0 / 60.0;

/// Measures the worst and mean slip from a sequence of (world_x, planted)
/// observations. Kept as a free function so the negative control can feed it a
/// known-sliding foot.
pub fn slip_from_observations(obs: &[(f32, bool)]) -> (f32, f32, usize) {
    let mut max_slip = 0.0f32;
    let mut sum = 0.0f32;
    let mut count = 0usize;
    for i in 1..obs.len() {
        let (x0, p0) = obs[i - 1];
        let (x1, p1) = obs[i];
        if p0 && p1 {
            let slip = (x1 - x0).abs() / DT;
            max_slip = max_slip.max(slip);
            sum += slip;
            count += 1;
        }
    }
    let mean = if count > 0 { sum / count as f32 } else { 0.0 };
    (max_slip, mean, count)
}

struct Measured {
    walk_slip: f32,
    run_slip: f32,
    run_air: f32,
    max_residual: f32,
    frames: usize,
}

fn measure_species(def: &'static SpeciesDef) -> Result<Measured, Vec<String>> {
    let mut errors = Vec::new();
    let mut out = Measured {
        walk_slip: 0.0,
        run_slip: 0.0,
        run_air: 0.0,
        max_residual: 0.0,
        frames: 0,
    };
    for (act, speed, warmup, measure_frames) in [
        (Act::Walk, 100.0f32, 40usize, 240usize),
        (Act::Run, 260.0f32, 40usize, 240usize),
    ] {
        let mut stack = MotionStack::new(def);
        stack.set_context(MotionContext::Flat);
        stack.play(act);
        stack.time = 0.0;
        stack.act_t = 0.0;
        stack.phase = 0.0;
        for _ in 0..warmup {
            stack.step(DT, speed);
        }
        let mut body_x = 0.0f32;
        let mut obs: std::collections::HashMap<&'static str, Vec<(f32, bool)>> =
            std::collections::HashMap::new();
        let mut air_frames = 0usize;
        for _ in 0..measure_frames {
            body_x += speed * DT;
            stack.step(DT, speed);
            let fk = forward_kinematics(def.skeleton, &stack.pose);
            let mut any_planted = false;
            for c in &stack.contacts {
                out.max_residual = out.max_residual.max(c.residual);
                if c.planted {
                    any_planted = true;
                }
                let toe = fk.bones[c.bone].tail;
                obs.entry(c.chain).or_default().push((toe.x + body_x, c.planted));
            }
            if !any_planted {
                air_frames += 1;
            }
            out.frames += 1;
        }
        let mut worst = 0.0f32;
        let mut worst_chain = "";
        let mut worst_frame = 0usize;
        for c in stack.contacts.iter() {
            if let Some(list) = obs.get(c.chain) {
                let (m, _, _) = slip_from_observations(list);
                if m > worst {
                    worst = m;
                    worst_chain = c.chain;
                    // Find the first frame with a planted jump for diagnostics.
                    for i in 1..list.len() {
                        if list[i - 1].1 && list[i].1 && (list[i].0 - list[i - 1].0).abs() / DT > 0.5 {
                            worst_frame = i;
                            break;
                        }
                    }
                }
            }
        }
        if act == Act::Walk {
            out.walk_slip = worst;
        } else {
            out.run_slip = worst;
            out.run_air = air_frames as f32 / measure_frames as f32;
        }
        if !(out.max_residual <= 0.05) {
            errors.push(format!(
                "{} {:?}: IK residual {:.4} > 0.05",
                def.id, act, out.max_residual
            ));
        }
        if worst > 0.5 {
            errors.push(format!(
                "{} {:?}: planted paw slip {:.3} units/s > 0.5 (chain {}, first frame {})",
                def.id, act, worst, worst_chain, worst_frame
            ));
        }
    }
    // Ledge context: raised contact targets must remain valid.
    let mut ledge = MotionStack::new(def);
    ledge.set_context(MotionContext::Ledge);
    ledge.play(Act::Walk);
    ledge.time = 0.0;
    ledge.act_t = 0.0;
    ledge.phase = 0.0;
    for _ in 0..40 {
        ledge.step(DT, 100.0);
    }
    let errs = crate::kernel::motion_stack::validate_pose(def, &ledge.pose);
    if let Some(e) = errs.first() {
        errors.push(format!("{} ledge: {}", def.id, e));
    }
    if let Some(c) = ledge.contacts.first() {
        // Ledge raises toe targets by 3 units compared to the rest toe height.
        let fk = forward_kinematics(def.skeleton, &ledge.pose);
        let _ = fk;
        if c.target.z.is_nan() {
            errors.push(format!("{} ledge target not finite", def.id));
        }
    }
    if errors.is_empty() {
        Ok(out)
    } else {
        Err(errors)
    }
}

pub fn run() -> bool {
    println!("== kernel contact check ==");
    let mut ok = true;
    let mut checked = 0usize;
    for def in crate::kernel::registry::SPECIES.iter() {
        let arch = archetype(def);
        if !matches!(arch, Archetype::Quadruped | Archetype::Biped) {
            println!("  {}: {} archetype (no planar foot IK; skipped)", def.id, match arch {
                Archetype::Arachnid => "arachnid",
                Archetype::Aquatic => "aquatic",
                Archetype::Serpent => "serpent",
                Archetype::Cephalopod => "cephalopod",
                _ => "other",
            });
            continue;
        }
        checked += 1;
        match measure_species(def) {
            Ok(m) => {
                println!(
                    "  {}: walk slip {:.4}, run slip {:.4} units/s, run air {:.1}%, IK residual {:.5}",
                    def.id,
                    m.walk_slip,
                    m.run_slip,
                    m.run_air * 100.0,
                    m.max_residual
                );
                // Run gait has duty < 0.5: expect a suspension phase.
                if m.run_air < 0.05 {
                    println!(
                        "    FAIL {}: Run has only {:.1}% air",
                        def.id,
                        m.run_air * 100.0
                    );
                    ok = false;
                }
            }
            Err(errs) => {
                for e in errs.iter().take(6) {
                    println!("    FAIL {}", e);
                }
                ok = false;
            }
        }
    }
    // Negative control: a foot that slides 2 units per frame must exceed 0.5.
    let slide: Vec<(f32, bool)> = (0..10).map(|i| (i as f32 * 2.0, true)).collect();
    let (max_slip, _, _) = slip_from_observations(&slide);
    if max_slip > 0.5 {
        println!("  negative control: synthetic sliding foot detected at {:.1} units/s", max_slip);
    } else {
        println!("    FAIL negative control: sliding foot was not detected");
        ok = false;
    }
    let planted: Vec<(f32, bool)> = (0..10).map(|_| (5.0, true)).collect();
    let (stable, _, _) = slip_from_observations(&planted);
    if stable > 1e-5 {
        println!("    FAIL negative control: stable foot reported slip {:.5}", stable);
        ok = false;
    }

    if ok && checked > 0 {
        println!("PASS contactcheck: IK plants paws and Run has a flight phase");
    } else {
        println!("FAIL contactcheck: contact problems found");
    }
    ok && checked > 0
}
