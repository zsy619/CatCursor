//! Sweeps the declarative skeletons through their motion ranges and checks the
//! legacy shadow bridge for the flagship cat.
//!
//! Run with: ./build/CatCursor.app/Contents/MacOS/CatCursor --rangeofmotion

use crate::kernel::compat::{legacy_from_skeleton, shadow_error, skeleton_from_legacy};
use crate::kernel::registry::{lookup, SPECIES};
use crate::kernel::skeleton::{check_limits, forward_kinematics, SkeletonPose};
use crate::math::V3;
use crate::pose::{Act, Animator};
use crate::still::configure_anim;
use crate::style::{builtins, Animal};

fn sweep_species(species: &crate::kernel::registry::SpeciesDef) -> Result<(usize, f32), Vec<String>> {
    let sk = species.skeleton;
    let mut pose = SkeletonPose::new(sk);
    let mut errors = Vec::new();
    let mut max_coord = 0.0f32;
    for frame in 0..120 {
        let t = frame as f32 / 60.0;
        for (i, b) in sk.bones.iter().enumerate() {
            let phase = i as f32 * 0.37;
            let amp_r = (b.rot_limits[1] - b.rot_limits[0]) * 0.45;
            let mid_r = (b.rot_limits[1] + b.rot_limits[0]) * 0.5;
            let amp_o = (b.offset_limits[1] - b.offset_limits[0]) * 0.25;
            let mid_o = (b.offset_limits[1] + b.offset_limits[0]) * 0.5;
            pose.locals[i].rot = V3(
                mid_r + amp_r * (t * 1.3 + phase).sin(),
                mid_r + amp_r * (t * 1.7 + phase * 0.7).cos(),
                mid_r + amp_r * (t * 0.9 + phase * 1.3).sin(),
            );
            pose.locals[i].offset = V3(
                mid_o + amp_o * (t * 1.1 + phase).sin(),
                mid_o + amp_o * (t * 1.5 + phase * 0.5).cos(),
                mid_o + amp_o * (t * 1.2 + phase * 0.8).sin(),
            );
        }
        let limit_errors = check_limits(sk, &pose);
        if !limit_errors.is_empty() {
            errors.extend(limit_errors);
            break;
        }
        let frame_fk = forward_kinematics(sk, &pose);
        for (i, b) in frame_fk.bones.iter().enumerate() {
            let def = &sk.bones[i];
            for p in [b.head, b.tail] {
                if !(p.x.is_finite() && p.y.is_finite() && p.z.is_finite()) {
                    errors.push(format!("{}: frame {frame} bone {} not finite", species.id, def.name));
                    return Err(errors);
                }
                max_coord = max_coord.max(p.x.abs()).max(p.y.abs()).max(p.z.abs());
            }
            let len = (b.tail - b.head).length();
            if (len - def.length).abs() > 1e-3 {
                errors.push(format!(
                    "{}: frame {frame} bone {} length {:.4} != rest {:.4}",
                    species.id, def.name, len, def.length
                ));
                return Err(errors);
            }
        }
    }
    if max_coord > 2000.0 {
        errors.push(format!("{}: swept bounds {:.1} exceed 2000", species.id, max_coord));
    }
    if errors.is_empty() {
        Ok((120, max_coord))
    } else {
        Err(errors)
    }
}

pub fn run() -> bool {
    let mut ok = true;
    let mut worst_shadow = 0.0f32;
    let mut checked_points = 0usize;
    println!("== kernel range of motion ==");
    for s in SPECIES.iter() {
        match sweep_species(s) {
            Ok((frames, max_coord)) => println!(
                "  {}: {frames} frames within limits, max coordinate {:.1}",
                s.id, max_coord
            ),
            Err(e) => {
                for line in e.iter().take(6) {
                    println!("    {}", line);
                }
                ok = false;
            }
        }
    }

    // Legacy shadow bridge: the flagship cat's old Animator poses must project
    // through the declarative skeleton and back with no measurable error.
    if let Some(cat_def) = lookup(Animal::Cat) {
        let style = builtins().iter().find(|s| s.animal == Animal::Cat);
        if let Some(style) = style {
            let acts = [
                Act::Idle,
                Act::Walk,
                Act::Run,
                Act::Sit,
                Act::LieDown,
                Act::Meow,
                Act::Purr,
                Act::Stretch,
                Act::Roll,
                Act::LeftPaw,
                Act::BothPaws,
                Act::Fall,
            ];
            for act in acts {
                let mut a = Animator::new();
                configure_anim(&mut a, style);
                a.play(act, true);
                for f in 0..24 {
                    a.step(1.0 / 60.0);
                    if f == 0 {
                        continue;
                    }
                    match shadow_error(cat_def, &a.pose) {
                        Some(err) => {
                            if !err.is_finite() || err > 1e-3 {
                                println!(
                                    "    FAIL shadow {} {:?} frame {f}: error {:.5}",
                                    style.id, act, err
                                );
                                ok = false;
                            }
                            worst_shadow = worst_shadow.max(err);
                            checked_points += 1;
                            if let Some(skel) = skeleton_from_legacy(cat_def, &a.pose) {
                                let back = legacy_from_skeleton(cat_def, &skel, &a.pose);
                                let mut back_err = 0.0f32;
                                for (x, y) in [
                                    (back.hip, a.pose.hip),
                                    (back.chest, a.pose.chest),
                                    (back.head, a.pose.head),
                                    (back.fl, a.pose.fl),
                                    (back.fr, a.pose.fr),
                                    (back.hl, a.pose.hl),
                                    (back.hr, a.pose.hr),
                                    (back.tailBase, a.pose.tailBase),
                                ] {
                                    back_err = back_err.max((x - y).length());
                                }
                                if back_err > 1e-3 {
                                    println!(
                                        "    FAIL round trip {} {:?} frame {f}: {:.5}",
                                        style.id, act, back_err
                                    );
                                    ok = false;
                                }
                            } else {
                                ok = false;
                            }
                        }
                        None => {
                            println!("    FAIL shadow: cat definition is missing a mapped bone");
                            ok = false;
                        }
                    }
                }
            }
            println!(
                "  cat shadow bridge: {} poses checked, worst error {:.6}",
                checked_points, worst_shadow
            );
        }
    }

    // Negative controls: an out-of-limit pose and a NaN pose must be rejected.
    if let Some(cat_def) = lookup(Animal::Cat) {
        let sk = cat_def.skeleton;
        let mut bad = SkeletonPose::new(sk);
        bad.locals[0].rot = V3(99.0, 0.0, 0.0);
        if check_limits(sk, &bad).is_empty() {
            println!("    FAIL negative control: out-of-limit rotation was accepted");
            ok = false;
        } else {
            println!("  negative control: out-of-limit rotation rejected");
        }
        let mut nan = SkeletonPose::new(sk);
        nan.locals[0].offset = V3(f32::NAN, 0.0, 0.0);
        if check_limits(sk, &nan).is_empty() {
            println!("    FAIL negative control: NaN offset was accepted");
            ok = false;
        } else {
            println!("  negative control: NaN offset rejected");
        }
    }

    if ok {
        println!("PASS rangeofmotion: skeletons sweep cleanly and shadow bridge is exact");
    } else {
        println!("FAIL rangeofmotion: kernel motion errors found");
    }
    ok
}
