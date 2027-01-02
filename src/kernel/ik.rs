//! Analytic planar two-bone inverse kinematics.
//!
//! Legs in CatCursor are sagittal chains (x forward, z up) with lengths `l1`
//! and `l2`. The solver returns the elbow/knee position and the reached end
//! point so callers can report the residual rather than silently stretching a
//! bone.

use crate::math::{V3, clampf};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TwoBoneSolution {
    pub joint: V3,
    pub reached: V3,
    pub residual: f32,
}

/// Solves a two-bone chain in the x-z plane. `bend` selects which side the
/// middle joint folds toward (+1 or -1). The chain is clamped to reachable
/// length; `residual` is the distance from `reached` to `target`.
pub fn solve_two_bone_planar(
    root: V3,
    target: V3,
    l1: f32,
    l2: f32,
    bend: f32,
) -> Option<TwoBoneSolution> {
    if !(l1 > 1e-4 && l2 > 1e-4) {
        return None;
    }
    let dx = target.x - root.x;
    let dz = target.z - root.z;
    let dist_raw = (dx * dx + dz * dz).sqrt();
    if !dist_raw.is_finite() {
        return None;
    }
    let min_d = (l1 - l2).abs() + 1e-3;
    let max_d = l1 + l2 - 1e-3;
    let dist = clampf(dist_raw, min_d, max_d);
    let base = dz.atan2(dx);
    let cos_a = clampf((l1 * l1 + dist * dist - l2 * l2) / (2.0 * l1 * dist), -1.0, 1.0);
    let alpha = cos_a.acos();
    let dir = if bend >= 0.0 { 1.0 } else { -1.0 };
    let joint_ang = base + dir * alpha;
    let joint = V3(
        root.x + l1 * joint_ang.cos(),
        root.y,
        root.z + l1 * joint_ang.sin(),
    );
    // Aim the second bone from the solved joint at the clamped target point.
    let end_x = root.x + dist * base.cos();
    let end_z = root.z + dist * base.sin();
    let ex = end_x - joint.x;
    let ez = end_z - joint.z;
    let el = (ex * ex + ez * ez).sqrt();
    let (rx, rz) = if el > 1e-5 {
        (joint.x + ex / el * l2, joint.z + ez / el * l2)
    } else {
        (end_x, end_z)
    };
    let reached = V3(rx, root.y, rz);
    let residual = ((target.x - rx).powi(2) + (target.z - rz).powi(2)).sqrt();
    let _ = (target.y - root.y).powi(2);
    Some(TwoBoneSolution {
        joint,
        reached,
        residual,
    })
}

/// The world angle (about Y) that maps a bone's local +X axis onto `dir`.
/// `R_y(theta) * (1,0,0) = (cos theta, 0, -sin theta)`.
pub fn yaw_angle_for_dir(dir: V3) -> f32 {
    (-dir.z).atan2(dir.x)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reaches_reachable_targets() {
        let root = V3(0.0, 0.0, 0.0);
        let target = V3(4.0, 0.0, -18.0);
        let s = solve_two_bone_planar(root, target, 13.0, 13.0, 1.0).unwrap();
        assert!(s.residual < 1e-3, "residual {}", s.residual);
    }

    #[test]
    fn reports_residual_for_out_of_reach() {
        let root = V3(0.0, 0.0, 0.0);
        let target = V3(0.0, 0.0, -100.0);
        let s = solve_two_bone_planar(root, target, 13.0, 13.0, 1.0).unwrap();
        assert!(s.residual > 70.0);
    }

    #[test]
    fn angle_maps_to_yaw() {
        let a = yaw_angle_for_dir(V3(0.0, 0.0, -1.0));
        assert!((a - std::f32::consts::FRAC_PI_2).abs() < 1e-4);
    }
}
