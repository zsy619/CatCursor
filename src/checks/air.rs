//! Checks that the hopping animals really leave the ground.
//!
//! Ported from `Sources/AirCheck.swift`.
//!
//! Run with: ./build/CatCursor.app/Contents/MacOS/CatCursor --air

use crate::pose::{Act, Animator, EyeMode};
use crate::rig::{buildRig, Part};
use crate::style::Style;

/// The measurement of one character's jump.
pub struct Stat {
    pub id: String,
    /// The largest height the animal's body reaches above the ground.
    pub peak: f32,
    /// The share of the cycle during which no foot is on the ground.
    pub air: f32,
    /// The share of the cycle during which the animal's body is highest.
    pub atTop: f32,
}

impl Default for Stat {
    fn default() -> Self {
        Stat {
            id: String::new(),
            peak: 0.0,
            air: 0.0,
            atTop: 0.0,
        }
    }
}

/// Measures the jump of one species over a whole cycle.
pub fn measure(s: &Style) -> Option<Stat> {
    let mut a = Animator::new();
    a.heading = 0.0;
    if !s.animal.is_bespoke() {
        a.isCatalog = true;
        a.catalogGait = s.animal.profile().gait;
        a.catalogAspect = s.animal.profile().aspect;
        a.catalogProfile = s.animal.profile();
    }
    a.play(Act::Walk, true);
    let mut out = Stat::default();
    out.id = s.id.clone();
    let samples = 24;
    // The feet of the rig over the whole cycle, in the animal's own frame, and
    // the height of the body over the same cycle.
    //
    // The lift is taken off, because a jump lifts the whole animal and the
    // question is where the feet are relative to the animal, not how high in
    // the air they are.
    let mut footZ: [Vec<f32>; 4] = [Vec::new(), Vec::new(), Vec::new(), Vec::new()];
    let mut bodyZ: Vec<f32> = Vec::new();
    let mut ground: f32 = f32::MAX;
    for step in 0..samples {
        a.seek(step as f32 / samples as f32);
        let f = buildRig(
            &a.goalPose(),
            s,
            0.0,
            EyeMode::Open,
            -1.0,
            a.time,
            1.0,
            false,
            40.0,
            1.6,
            a.phase,
            true,
        );
        let lift = a.pose.lift;
        // The rig's own feet, which are the ones that touch the ground.
        let mut rigFeet: Vec<f32> = Vec::new();
        for (wa, wb, _, part) in f.worldPts.iter() {
            if *part == Part::Paw || *part == Part::Hoof || *part == Part::BirdLeg {
                rigFeet.push(wa.z.min(wb.z) - lift);
            }
        }
        if !rigFeet.is_empty() {
            ground = ground.min(rigFeet.iter().cloned().fold(f32::MAX, f32::min));
        }
        // The pose's four feet, which are where the animal is planted.
        footZ[0].push(a.pose.fl.z - lift);
        footZ[1].push(a.pose.fr.z - lift);
        footZ[2].push(a.pose.hl.z - lift);
        footZ[3].push(a.pose.hr.z - lift);
        // The lowest point of the body.
        let mut low = f32::MAX;
        for (wa, wb, r, part) in f.worldPts.iter() {
            if *part == Part::Body || *part == Part::Head || *part == Part::Neck {
                low = low.min(wa.z.min(wb.z) - r - lift);
            }
        }
        if low.is_finite() {
            bodyZ.push(low);
        }
    }
    if bodyZ.len() != samples {
        return None;
    }
    // An animal with no feet at all has no ground to speak of, so for it the
    // ground is the bottom of its own body.
    if ground > f32::MAX / 2.0 {
        ground = bodyZ.iter().cloned().fold(f32::MAX, f32::min);
    }
    // The height of the body's lowest point above the ground.
    let heights: Vec<f32> = bodyZ.iter().map(|z| z - ground).collect();
    out.peak = heights.iter().cloned().fold(f32::MIN, f32::max);
    // The air phase: the share of the cycle with no foot down.
    let mut air = 0;
    for i in 0..samples {
        let lowest = footZ
            .iter()
            .filter_map(|f| f.get(i).copied())
            .fold(f32::MAX, f32::min);
        if lowest > ground + 4.0 {
            air += 1;
        }
    }
    out.air = air as f32 / samples as f32;
    // The share of the cycle spent near the top of the jump.
    let top = out.peak * 0.85;
    out.atTop = heights.iter().filter(|h| **h >= top).count() as f32 / samples as f32;
    Some(out)
}

/// The species that jump, and how much of the cycle they spend in the air.
///
/// A walker has no air phase, and the animals that bound spend most of theirs
/// there.
pub fn wantsAir() -> Vec<(&'static str, f32)> {
    vec![("rabbit", 0.18), ("kangaroo", 0.25), ("jerboa", 0.25)]
}

/// Runs the check.
pub fn check() -> bool {
    let mut problems: Vec<String> = Vec::new();
    println!("id                peakLift  air%   atTop%");
    for s in Style::builtins() {
        if s.animal.is_bespoke() {
            continue;
        }
        let m = match measure(s) {
            Some(m) => m,
            None => continue,
        };
        println!(
            "{:<16} {:8.1}  {:5.1}  {:6.1}",
            m.id, m.peak, m.air * 100.0, m.atTop * 100.0
        );
        for (id, want) in wantsAir() {
            if id != m.id {
                continue;
            }
            if m.air < want {
                problems.push(format!(
                    "{}: only {:.0}% of the cycle is in the air, a jump needs at least {:.0}%",
                    m.id,
                    m.air * 100.0,
                    want * 100.0
                ));
            }
            if m.peak < 6.0 {
                problems.push(format!(
                    "{}: the body only rises {:.1} units, it is not really jumping",
                    m.id, m.peak
                ));
            }
        }
    }
    println!("\nair phases checked");
    if problems.is_empty() {
        println!("PASS every jumping animal leaves the ground");
        return true;
    }
    println!("FAIL {} air phase problems:", problems.len());
    for p in problems {
        println!("    {}", p);
    }
    false
}
