//! Measures how much a character's body undulates.
//!
//! Ported from `Sources/UndulateCheck.swift`.
//!
//! The wave is measured from the rig's own world points, so it is the geometry
//! that is read, not the picture.
//!
//! Run with: ./build/CatCursor.app/Contents/MacOS/CatCursor --undulate

use crate::math::max;
use crate::pose::{Act, Animator, EyeMode};
use crate::rig::{buildRig, Part};
use crate::style::Style;

/// The measurement of one character's body.
pub struct Stat {
    pub id: String,
    /// The largest sideways travel of any one point of the body over the
    /// cycle. A body that waves moves every point of it from side to side; a
    /// rigid one moves none of it.
    pub maxTravel: f32,
    /// The sideways spread of the body at its widest. This is the depth of the
    /// S, which is what makes a snake look like a snake.
    pub spread: f32,
    /// The number of points the body was drawn with.
    pub points: usize,
}

impl Default for Stat {
    fn default() -> Self {
        Stat {
            id: String::new(),
            maxTravel: 0.0,
            spread: 0.0,
            points: 0,
        }
    }
}

/// Measures one character's body over a whole cycle.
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
    // Each body point keeps its place in the chain, so the samples of one
    // point can be compared across the cycle.
    let mut history: Vec<Vec<f32>> = Vec::new();
    let mut widest: f32 = 0.0;
    for step in 0..8 {
        a.seek(step as f32 / 8.0);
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
        // The body's own points, in the order the rig drew them.
        let mut ys: Vec<f32> = Vec::new();
        for (wa, wb, _, part) in f.worldPts.iter() {
            if *part == Part::Body {
                ys.push(wa.y);
                ys.push(wb.y);
            }
        }
        if ys.len() < 2 {
            continue;
        }
        if history.is_empty() {
            history = vec![Vec::new(); ys.len()];
        }
        for i in 0..ys.len().min(history.len()) {
            history[i].push(ys[i]);
        }
        let hi = ys.iter().cloned().fold(f32::MIN, f32::max);
        let lo = ys.iter().cloned().fold(f32::MAX, f32::min);
        widest = max(widest, hi - lo);
    }
    if history.is_empty() {
        return None;
    }
    out.points = history.len();
    out.spread = widest;
    // How far the furthest-travelling point of the body moves sideways.
    for series in history.iter() {
        if series.len() >= 2 {
            let hi = series.iter().cloned().fold(f32::MIN, f32::max);
            let lo = series.iter().cloned().fold(f32::MAX, f32::min);
            out.maxTravel = max(out.maxTravel, hi - lo);
        }
    }
    Some(out)
}

/// The species whose body is supposed to wave.
///
/// A fish swims by waving its body, and a snake slithering is nothing but a
/// wave, so those two have to move. The others are rigid.
pub fn wantsWave() -> Vec<&'static str> {
    vec!["snake", "koi", "piranha", "anglerfish"]
}

/// Runs the check.
pub fn check() -> bool {
    let mut problems: Vec<String> = Vec::new();
    println!("id                travel    spread   bodyPts");
    let wants = wantsWave();
    for s in Style::builtins() {
        if s.animal.is_bespoke() {
            continue;
        }
        let m = match measure(s) {
            Some(m) => m,
            None => continue,
        };
        println!(
            "{:<16} {:7.1}  {:8.1}  {:6}",
            m.id, m.maxTravel, m.spread, m.points
        );
        if wants.contains(&m.id.as_str()) && m.maxTravel < 3.0 {
            problems.push(format!(
                "{}: the body only moves {:.1} units sideways, it should wave",
                m.id, m.maxTravel
            ));
        }
    }
    println!("\nundulation checked");
    if problems.is_empty() {
        println!("PASS every swimming body undulates");
        return true;
    }
    println!("FAIL {} undulation problems:", problems.len());
    for p in problems {
        println!("    {}", p);
    }
    false
}
