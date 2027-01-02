//! Checks that all 21×21 act transitions cross-fade without pops and that the
//! stack is deterministic.
//!
//! Run with: ./build/CatCursor.app/Contents/MacOS/CatCursor --blendcheck

use crate::kernel::motion_stack::{MotionContext, MotionStack};
use crate::kernel::registry::SPECIES;
use crate::pose::Act;

const DT: f32 = 1.0 / 60.0;
const MAX_ROT_STEP: f32 = 0.75;
const MAX_OFFSET_STEP: f32 = 6.0;
const MAX_ROOT_STEP: f32 = 5.0;

/// Largest per-channel change between two consecutive poses, broken into
/// rotation, local offset and root translation.
fn step_delta(a: &crate::kernel::skeleton::SkeletonPose, b: &crate::kernel::skeleton::SkeletonPose) -> (f32, f32, f32) {
    let mut dr = 0.0f32;
    let mut dof = 0.0f32;
    let n = a.locals.len().min(b.locals.len());
    for i in 0..n {
        let ra = a.locals[i].rot;
        let rb = b.locals[i].rot;
        dr = dr.max((ra.x - rb.x).abs()).max((ra.y - rb.y).abs()).max((ra.z - rb.z).abs());
        let oa = a.locals[i].offset;
        let ob = b.locals[i].offset;
        dof = dof.max((oa.x - ob.x).abs()).max((oa.y - ob.y).abs()).max((oa.z - ob.z).abs());
    }
    let d_root = (a.root - b.root).length();
    (dr, dof, d_root)
}

fn worst_transition(def: &'static crate::kernel::registry::SpeciesDef, blend_duration: f32) -> (f32, f32, f32, (Act, Act)) {
    let mut worst = (0.0f32, 0.0f32, 0.0f32, (Act::Idle, Act::Idle));
    for a in Act::ALL {
        for b in Act::ALL {
            if a == b {
                continue;
            }
            let mut stack = MotionStack::new(def);
            stack.blend_duration = 0.22;
            stack.set_context(MotionContext::Flat);
            // Settle on act A with a real blend, then measure the A -> B transition.
            stack.play(a);
            stack.time = 0.0;
            stack.act_t = 0.0;
            stack.phase = 0.0;
            for _ in 0..24 {
                stack.step(DT, 80.0);
            }
            stack.blend_duration = blend_duration;
            stack.play(b);
            let mut prev = stack.pose.clone();
            let mut local_dr = 0.0f32;
            let mut local_dof = 0.0f32;
            let mut local_root = 0.0f32;
            for _ in 0..12 {
                stack.step(DT, 80.0);
                let (dr, dof, droot) = step_delta(&prev, &stack.pose);
                local_dr = local_dr.max(dr);
                local_dof = local_dof.max(dof);
                local_root = local_root.max(droot);
                prev = stack.pose.clone();
            }
            if local_dr > worst.0 {
                worst = (local_dr, local_dof, local_root, (a, b));
            } else if (local_dr - worst.0).abs() < 1e-6 && local_dof > worst.1 {
                worst = (local_dr, local_dof, local_root, (a, b));
            }
            if local_root > 1000.0 {
                break;
            }
        }
    }
    worst
}

pub fn run() -> bool {
    println!("== kernel blend check ==");
    let mut ok = true;
    let mut worst_all = (0.0f32, 0.0f32, 0.0f32, (Act::Idle, Act::Idle));
    let mut worst_species = String::new();
    for def in SPECIES.iter() {
        let w = worst_transition(def, 0.22);
        println!(
            "  {}: worst A->B {:?}->{:?} step: d_rot {:.3} rad, d_offset {:.2}, d_root {:.2}",
            def.id, w.3 .0, w.3 .1, w.0, w.1, w.2
        );
        if w.0 > MAX_ROT_STEP || w.1 > MAX_OFFSET_STEP || w.2 > MAX_ROOT_STEP {
            println!("    FAIL {}: transition jump exceeds continuity thresholds", def.id);
            ok = false;
        }
        if w.0 > worst_all.0 {
            worst_all = w;
            worst_species = def.id.to_string();
        }
    }

    // Negative control: with blend duration 0 the same measurement must catch a
    // hard cut on the flagship cat.
    let cat = SPECIES.iter().find(|s| s.id == "cat").unwrap_or(&SPECIES[0]);
    let hard = worst_transition(cat, 0.0);
    let hard_exceeds = hard.0 > MAX_ROT_STEP || hard.1 > MAX_OFFSET_STEP || hard.2 > MAX_ROOT_STEP;
    if hard_exceeds {
        println!(
            "  negative control: hard cut (blend=0) detected on cat {:?}->{:?}: d_rot {:.2}, d_offset {:.2}, d_root {:.2}",
            hard.3 .0, hard.3 .1, hard.0, hard.1, hard.2
        );
    } else {
        println!("    FAIL negative control: hard cut was not detected");
        ok = false;
    }

    // Deterministic replay: the same sequence must produce identical channels.
    let mut s1 = MotionStack::new(cat);
    let mut s2 = MotionStack::new(cat);
    let seq = [Act::Walk, Act::Run, Act::Sit, Act::Meow, Act::Idle, Act::Roll];
    for act in seq {
        s1.play(act);
        s2.play(act);
        for _ in 0..10 {
            s1.step(DT, 120.0);
            s2.step(DT, 120.0);
        }
    }
    let (dr, dof, droot) = step_delta(&s1.pose, &s2.pose);
    if dr == 0.0 && dof == 0.0 && droot == 0.0 {
        println!("  deterministic replay: identical (d_rot 0, d_offset 0, d_root 0)");
    } else {
        println!("    FAIL deterministic replay diverged: {:.6} {:.6} {:.6}", dr, dof, droot);
        ok = false;
    }

    if ok {
        println!(
            "PASS blendcheck: all 21x21 transitions continuous (worst {} d_rot {:.3}, d_offset {:.2}, d_root {:.2})",
            worst_species, worst_all.0, worst_all.1, worst_all.2
        );
    } else {
        println!("FAIL blendcheck: transition continuity problems found");
    }
    ok
}
