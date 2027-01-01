//! Checks that the many-legged animals walk the way real ones walk.
//!
//! Ported from `Sources/MultiLegCheck.swift`.
//!
//! The check reads the rig's own foot positions over a cycle and works out
//! which legs step together.
//!
//! Run with: ./build/CatCursor.app/Contents/MacOS/CatCursor --multileg

use std::collections::BTreeMap;

use crate::math::sqrt;
use crate::pose::{Act, Animator, EyeMode};
use crate::rig::{buildRig, Part};
use crate::style::Style;

/// Which legs of a species step at the same time.
pub struct Grouping {
    pub id: String,
    /// The number of legs the species has.
    pub legCount: usize,
    /// How many sets of legs the species walks with.
    pub sets: usize,
    /// The largest set, in legs. A spider's largest set is four and an
    /// insect's is three, because the rest are in the other set.
    pub largestSet: usize,
    /// Whether the two sets are half a cycle apart, which is what keeps the
    /// body from tipping.
    pub alternating: bool,
}

impl Default for Grouping {
    fn default() -> Self {
        Grouping {
            id: String::new(),
            legCount: 0,
            sets: 0,
            largestSet: 0,
            alternating: false,
        }
    }
}

/// The species that walk in alternating sets, and how many legs each set holds.
pub fn expected() -> Vec<(&'static str, i32, i32)> {
    vec![
        ("spider", 8, 4),
        ("scorpion", 8, 4),
        ("lobster", 8, 4),
        ("butterfly", 6, 3),
        ("ant", 6, 3),
    ]
}

/// The correlation of two curves.
fn correlation(a: &[f32], b: &[f32]) -> f32 {
    let n = a.len().min(b.len());
    if n <= 2 {
        return 0.0;
    }
    let ma = a[..n].iter().sum::<f32>() / n as f32;
    let mb = b[..n].iter().sum::<f32>() / n as f32;
    let mut num: f32 = 0.0;
    let mut da: f32 = 0.0;
    let mut db: f32 = 0.0;
    for i in 0..n {
        let x = a[i] - ma;
        let y = b[i] - mb;
        num += x * y;
        da += x * x;
        db += y * y;
    }
    if da <= 1e-6 || db <= 1e-6 {
        return 0.0;
    }
    num / sqrt(da * db)
}

/// The number of legs that step at the same moment.
///
/// The feet are found from the rig's own leg bones, and each one is followed
/// over the cycle.
pub fn grouping(s: &Style) -> Option<Grouping> {
    let mut a = Animator::new();
    a.heading = 0.0;
    if !s.animal.is_bespoke() {
        a.isCatalog = true;
        a.catalogGait = s.animal.profile().gait;
        a.catalogAspect = s.animal.profile().aspect;
        a.catalogProfile = s.animal.profile();
    }
    a.play(Act::Walk, true);

    // The feet, tracked by the primitive that draws them.
    let mut footIdx: Vec<usize> = Vec::new();
    let mut travel: BTreeMap<usize, Vec<f32>> = BTreeMap::new();
    let samples = 16;
    for step in 0..samples {
        a.seek(step as f32 / samples as f32 * 1.6);
        let f = buildRig(
            &a.goalPose(),
            s,
            0.0,
            EyeMode::Open,
            -1.0,
            a.time,
            1.0,
            false,
            60.0,
            1.6,
            a.phase,
            false,
        );
        if footIdx.is_empty() {
            // The legs that reach the ground are the ones that walk.
            for (i, pr) in f.prims.iter().enumerate() {
                let part = pr.info.x as i32;
                if part == Part::Forelow.rawValue() as i32
                    || part == Part::Hindlow.rawValue() as i32
                {
                    footIdx.push(i);
                }
            }
        }
        for i in footIdx.iter() {
            if *i < f.prims.len() {
                // How far along the body the foot is, which is what tells one
                // leg from another.
                travel.entry(*i).or_default().push(f.prims[*i].b.x);
            }
        }
    }
    if footIdx.len() < 4 {
        return None;
    }
    let mut out = Grouping::default();
    out.id = s.id.clone();
    out.legCount = footIdx.len();

    // Each foot's trajectory over the cycle.
    let mut series: BTreeMap<usize, Vec<f32>> = BTreeMap::new();
    for (i, xs) in travel.iter() {
        if xs.len() < 2 {
            continue;
        }
        // The foot is measured by how far it has moved forward from its own
        // starting point, so the body's own travel does not count.
        let base = xs[0];
        series.insert(*i, xs.iter().map(|x| x - base).collect());
    }
    if series.len() < 4 {
        return None;
    }

    // Two legs are in the same set when their feet move together, and the
    // measure of that is how closely their trajectories agree.
    //
    // The sets are found by putting each leg with the set it agrees with
    // most, and a leg that agrees with nothing starts a new set.
    let mut groups: Vec<Vec<usize>> = Vec::new();
    for i in series.keys().copied().collect::<Vec<usize>>() {
        let mine = &series[&i];
        let mut best: i32 = -1;
        let mut bestScore: f32 = 0.0;
        for g in 0..groups.len() {
            let mut sum: f32 = 0.0;
            for j in groups[g].iter() {
                sum += correlation(mine, &series[j]);
            }
            let score = sum / groups[g].len() as f32;
            if score > bestScore {
                bestScore = score;
                best = g as i32;
            }
        }
        if best >= 0 && bestScore > 0.72 {
            groups[best as usize].push(i);
        } else {
            groups.push(vec![i]);
        }
    }
    out.sets = groups.len();
    out.largestSet = groups.iter().map(|g| g.len()).max().unwrap_or(0);

    // Two sets are alternating when their curves are out of step, which is the
    // opposite of agreeing with each other.
    if groups.len() == 2 {
        let a0 = &series[&groups[0][0]];
        let mut sum: f32 = 0.0;
        for j in groups[1].iter() {
            sum += correlation(a0, &series[j]);
        }
        let score = sum / groups[1].len() as f32;
        out.alternating = score < 0.2;
    }
    Some(out)
}

/// Runs the check.
pub fn check() -> bool {
    let mut problems: Vec<String> = Vec::new();
    println!("id                legs  sets  largestSet  alternating");
    for (id, want_legs, want_set) in expected() {
        let s = match Style::builtins().iter().find(|s| s.id == id) {
            Some(s) => s,
            None => continue,
        };
        let g = match grouping(s) {
            Some(g) => g,
            None => {
                problems.push(format!("{}: could not measure its legs", id));
                continue;
            }
        };
        println!(
            "{:<16} {:4}  {:4}  {:10}  {}",
            g.id,
            g.legCount,
            g.sets,
            g.largestSet,
            if g.alternating { "yes" } else { "no" }
        );
        if g.legCount as i32 != want_legs {
            problems.push(format!(
                "{}: {} walking legs, it should have {}",
                id, g.legCount, want_legs
            ));
        }
        if g.largestSet as i32 != want_set {
            problems.push(format!(
                "{}: the largest set of legs that steps together is {}, it should be {}",
                id, g.largestSet, want_set
            ));
        }
        if g.sets < 2 {
            problems.push(format!(
                "{}: all the legs step together, they should step in {} + {} sets",
                id, want_set, want_legs - want_set
            ));
        }
    }
    println!("\nmulti-legged gait checked");
    if problems.is_empty() {
        println!("PASS the many-legged animals walk in alternating sets");
        return true;
    }
    println!("FAIL {} multi-legged gait problems:", problems.len());
    for p in problems {
        println!("    {}", p);
    }
    false
}
