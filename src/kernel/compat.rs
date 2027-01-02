//! Compatibility bridge between the declarative kernel and the existing
//! 42-float `Pose` / `buildRig` pipeline.
//!
//! M1 runs in shadow mode: the old renderer keeps drawing from `Pose`, while
//! the kernel projects legacy poses into a declarative skeleton, evaluates FK,
//! and projects the named joints back. `shadow_error` measures the gap; the
//! range-of-motion check requires it to be ~0 for the flagship cat.

use crate::math::V3;
use crate::pose::Pose;

use super::registry::SpeciesDef;
use super::skeleton::{forward_kinematics, Mat3, SkeletonPose};

fn legacy_target(pose: &Pose, bone_name: &str) -> Option<V3> {
    match bone_name {
        "hip" => Some(pose.hip),
        "chest" => Some(pose.chest),
        "head" => Some(pose.head),
        "paw_fl" => Some(pose.fl),
        "paw_fr" => Some(pose.fr),
        "paw_hl" => Some(pose.hl),
        "paw_hr" => Some(pose.hr),
        "tail_1" => Some(pose.tailBase),
        _ => None,
    }
}

fn transpose(m: Mat3) -> Mat3 {
    let mut out = [[0.0f32; 3]; 3];
    for i in 0..3 {
        for j in 0..3 {
            out[i][j] = m.0[j][i];
        }
    }
    Mat3(out)
}

/// Projects a legacy `Pose` into a declarative skeleton pose by solving each
/// mapped bone's local translation so FK lands on the legacy joint exactly.
/// Rotations stay at rest; this is the shadow bridge until M2 drives the
/// rotation channels from motion generators.
pub fn skeleton_from_legacy(def: &SpeciesDef, legacy: &Pose) -> Option<SkeletonPose> {
    let sk = def.skeleton;
    let mut out = SkeletonPose::new(sk);
    for i in 0..sk.bones.len() {
        let b = &sk.bones[i];
        if let Some(target) = legacy_target(legacy, b.name) {
            if b.parent.is_none() {
                out.root = target;
                out.locals[i].offset = V3(0.0, 0.0, 0.0);
            } else {
                // Parents precede children in the definition, so their solved
                // transforms are already exact in this FK frame. Express the
                // offset in the parent's world frame.
                let frame = forward_kinematics(sk, &out);
                let p = b.parent?;
                let pw = frame.bones[p];
                let inv = transpose(pw.rot);
                let want = inv.apply(target - pw.head) - b.rest_head_offset();
                out.locals[i].offset = want;
            }
        }
    }
    Some(out)
}

/// Projects a skeleton pose back onto a legacy `Pose`, copying mapped bone
/// head positions and leaving all other legacy fields at `base`.
pub fn legacy_from_skeleton(def: &SpeciesDef, skel: &SkeletonPose, base: &Pose) -> Pose {
    let frame = forward_kinematics(def.skeleton, skel);
    let mut out = *base;
    for (name, setter) in [
        ("hip", (|p: &mut Pose, v: V3| p.hip = v) as fn(&mut Pose, V3)),
        ("chest", |p, v| p.chest = v),
        ("head", |p, v| p.head = v),
        ("paw_fl", |p, v| p.fl = v),
        ("paw_fr", |p, v| p.fr = v),
        ("paw_hl", |p, v| p.hl = v),
        ("paw_hr", |p, v| p.hr = v),
        ("tail_1", |p, v| p.tailBase = v),
    ] {
        if let Some(b) = frame.bone(def.skeleton, name) {
            setter(&mut out, b.head);
        }
    }
    out
}

/// Largest position error between the legacy joints and the kernel's FK
/// projection of those joints, or `None` if the definition lacks a mapped bone.
pub fn shadow_error(def: &SpeciesDef, legacy: &Pose) -> Option<f32> {
    let skel = skeleton_from_legacy(def, legacy)?;
    let frame = forward_kinematics(def.skeleton, &skel);
    let mut worst = 0.0f32;
    for name in [
        "hip", "chest", "head", "paw_fl", "paw_fr", "paw_hl", "paw_hr", "tail_1",
    ] {
        let target = legacy_target(legacy, name)?;
        let b = frame.bone(def.skeleton, name)?;
        let d = (b.head - target).length();
        if !d.is_finite() {
            return Some(f32::INFINITY);
        }
        worst = worst.max(d);
    }
    Some(worst)
}
