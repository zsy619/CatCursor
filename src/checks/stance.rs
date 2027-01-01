//! Checks the poses that tell one species from another.
//!
//! Ported from `Sources/StanceCheck.swift`.
//!
//! Run with: ./build/CatCursor.app/Contents/MacOS/CatCursor --stance

use crate::pose::{Act, Animator};
use crate::style::Style;

/// The measurement of one character's feet over a cycle.
pub struct Stat {
    pub id: String,
    /// How many of the animal's feet are on the ground.
    pub feetDown: usize,
    /// The height of the highest foot above the ground.
    pub tuckedHeight: f32,
    /// The body's own height.
    pub bodyHeight: f32,
}

impl Default for Stat {
    fn default() -> Self {
        Stat {
            id: String::new(),
            feetDown: 0,
            tuckedHeight: 0.0,
            bodyHeight: 0.0,
        }
    }
}

/// Measures the feet of a species over one cycle.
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
    // The pose's own four feet, over the cycle. A bird's legs are drawn as
    // several pieces, so the rig's bones are not feet; the pose's joints are
    // where the feet actually are.
    let mut perFoot: [Vec<f32>; 4] = [Vec::new(), Vec::new(), Vec::new(), Vec::new()];
    for step in 0..8 {
        a.seek(step as f32 / 8.0);
        perFoot[0].push(a.pose.fl.z);
        perFoot[1].push(a.pose.fr.z);
        perFoot[2].push(a.pose.hl.z);
        perFoot[3].push(a.pose.hr.z);
    }
    let all: Vec<f32> = perFoot.iter().flat_map(|v| v.iter().copied()).collect();
    if all.is_empty() {
        return None;
    }
    let ground = all.iter().cloned().fold(f32::MAX, f32::min);
    // A foot is on the ground when it is within a hand's width of it. The
    // width is fixed, because a foot that is tucked up under the body is much
    // higher than the ground and would otherwise widen the test enough to let
    // it count as planted.
    let reach: f32 = 10.0;
    // The feet that are down at the same moment. A flamingo swaps the leg it
    // stands on, so the count has to be read at one instant and not over the
    // whole cycle.
    let mut most = 0;
    for i in 0..perFoot[0].len() {
        let down = perFoot.iter().filter(|f| f[i] <= ground + reach).count();
        if down > most {
            most = down;
        }
    }
    out.feetDown = most;
    out.tuckedHeight = all.iter().cloned().fold(f32::MIN, f32::max) - ground;
    out.bodyHeight = a.pose.chest.z;
    Some(out)
}

/// Runs the check.
pub fn check() -> bool {
    let mut problems: Vec<String> = Vec::new();
    println!("id                feetDown  tuckedLift  bodyZ");
    for s in Style::builtins() {
        if s.animal.is_bespoke() {
            continue;
        }
        let m = match measure(s) {
            Some(m) => m,
            None => continue,
        };
        println!(
            "{:<16} {:8}  {:10.1}  {:5.1}",
            m.id, m.feetDown, m.tuckedHeight, m.bodyHeight
        );
        // A flamingo stands on one leg, with the other tucked up under its
        // body. It is the single fact that makes a flamingo a flamingo, so it
        // has to be there.
        if s.id == "flamingo" {
            if m.feetDown > 1 {
                problems.push(format!(
                    "flamingo: {} feet are on the ground, it stands on one",
                    m.feetDown
                ));
            }
            if m.tuckedHeight < 12.0 {
                problems.push(format!(
                    "flamingo: the lifted leg is only {:.1} units up, it should be tucked under the body",
                    m.tuckedHeight
                ));
            }
        }
    }
    println!("\nstance checked");
    if problems.is_empty() {
        println!("PASS every stance is the stance of its species");
        return true;
    }
    println!("FAIL {} stance problems:", problems.len());
    for p in problems {
        println!("    {}", p);
    }
    false
}
