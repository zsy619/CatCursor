//! Checks the feet of the hoofed animals.
//!
//! Ported from `Sources/HoofCheck.swift`.
//!
//! Run with: ./build/CatCursor.app/Contents/MacOS/CatCursor --hooves

use std::collections::HashMap;

use crate::pose::{Act, Animator, EyeMode};
use crate::rig::{buildRig, Part};
use crate::style::Style;

use crate::species::LegStyle;

/// The leg style's own name, the way the Swift `rawValue` spells it.
fn legStyleName(l: LegStyle) -> &'static str {
    match l {
        LegStyle::Plantigrade => "plantigrade",
        LegStyle::Digitigrade => "digitigrade",
        LegStyle::Hoofed => "hoofed",
        LegStyle::Cloven => "cloven",
        LegStyle::Tiny => "tiny",
    }
}

/// How many toes the species really has.
pub fn toes() -> HashMap<&'static str, i32> {
    let mut m: HashMap<&'static str, i32> = HashMap::new();
    // Odd-toed: a single solid hoof.
    m.insert("horse", 1);
    m.insert("donkey", 1);
    // Even-toed: the hoof is split in two.
    m.insert("cow", 2);
    m.insert("sheep", 2);
    m.insert("goat", 2);
    m.insert("deer", 2);
    m.insert("camel", 2);
    m
}

/// Counts the separate pieces of hoof at the bottom of a leg.
///
/// The hoof pieces are the rig's own hoof primitives, and they are counted
/// per leg, because a cow has eight feet and each of them is split in two.
pub fn toesOf(s: &Style) -> i32 {
    let mut a = Animator::new();
    a.heading = 0.0;
    if !s.animal.is_bespoke() {
        a.isCatalog = true;
        a.catalogGait = s.animal.profile().gait;
        a.catalogAspect = s.animal.profile().aspect;
        a.catalogProfile = s.animal.profile();
    }
    a.play(Act::Idle, true);
    a.seek(0.2);
    let f = buildRig(
        &a.pose,
        s,
        0.0,
        EyeMode::Open,
        -1.0,
        0.2,
        0.0,
        false,
        0.0,
        1.3,
        0.0,
        true,
    );
    // The hoof pieces of one leg are the ones that share a position along the
    // body. The pieces of a split hoof are side by side, so they share their
    // place on the body and differ across it.
    let mut byPlace: HashMap<i32, Vec<f32>> = HashMap::new();
    for (wa, wb, _, part) in f.worldPts.iter() {
        if *part == Part::Hoof {
            let place = ((wa.x + wb.x) / 4.0) as i32;
            byPlace.entry(place).or_default().push(wa.y);
        }
    }
    // The widest set of pieces at one place is the number of toes of the foot
    // there.
    byPlace.values().map(|v| v.len() as i32).max().unwrap_or(0)
}

/// Runs the check.
pub fn check() -> bool {
    let mut problems: Vec<String> = Vec::new();
    println!("id                toes  style");
    let mut ids: Vec<(&'static str, i32)> = toes().into_iter().collect();
    ids.sort_by(|a, b| a.0.cmp(b.0));
    for (id, want) in ids {
        let s = match Style::builtins().iter().find(|s| s.id == id) {
            Some(s) => s,
            None => continue,
        };
        let got = toesOf(s);
        let style = legStyleName(s.animal.profile().legs);
        println!("{:<16} {:4}  {}", id, got, style);
        if got != want {
            problems.push(format!(
                "{}: the foot has {} toe{}, it should have {}",
                id,
                got,
                if got == 1 { "" } else { "s" },
                want
            ));
        }
    }
    println!("\nhooves checked");
    if problems.is_empty() {
        println!("PASS every hoofed animal has the right foot");
        return true;
    }
    println!("FAIL {} hoof problems:", problems.len());
    for p in problems {
        println!("    {}", p);
    }
    false
}
