//! Checks that every feature a species declares is actually drawn.
//!
//! Ported from `Sources/FeatureCheck.swift`.
//!
//! The rule names the parts of the rig that carry the feature, so the check is
//! about the geometry rather than about a picture.
//!
//! Run with: ./build/CatCursor.app/Contents/MacOS/CatCursor --features

use std::collections::HashMap;

use crate::pose::{Act, Animator, EyeMode};
use crate::rig::{buildRig, Part};
use crate::species::{Aspect, Extra};
use crate::style::Style;

/// The features a species needs, and how to see that they were drawn.
pub struct Want {
    /// The parts that must be present.
    pub parts: Vec<Part>,
    /// How many of them there must be at least.
    pub atLeast: i32,
}

impl Want {
    fn new(parts: Vec<Part>, atLeast: i32) -> Want {
        Want { parts, atLeast }
    }
}

/// What each species must have, by its own profile.
///
/// The rules are derived from the profile itself wherever the profile says
/// something, so a new species is covered without being listed.
pub fn wants(s: &Style) -> Vec<(String, Want)> {
    if s.animal.is_bespoke() {
        return Vec::new();
    }
    let p = s.animal.profile();
    let mut out: Vec<(String, Want)> = Vec::new();

    // A bird's bill is drawn with the beak part, and its kind of bill is
    // chosen by the extra that names it.
    if p.muzzle == crate::species::MuzzleShape::Beak {
        out.push(("beak".to_string(), Want::new(vec![Part::Beak], 1)));
    }
    // A horn or a tusk is drawn with the horn part.
    if p.has_extra(Extra::Horns)
        || p.has_extra(Extra::RhinoHorn)
        || p.has_extra(Extra::Tusks)
    {
        out.push(("horn".to_string(), Want::new(vec![Part::Horn], 1)));
    }
    if p.has_extra(Extra::Antlers) {
        out.push(("antlers".to_string(), Want::new(vec![Part::Horn], 2)));
    }
    if p.has_extra(Extra::Trunk) {
        out.push(("trunk".to_string(), Want::new(vec![Part::Muzzle], 3)));
    }
    if p.has_extra(Extra::Hump) {
        out.push(("hump".to_string(), Want::new(vec![Part::Body], 2)));
    }
    if p.has_extra(Extra::Crest) {
        out.push(("crest".to_string(), Want::new(vec![Part::Plume], 2)));
    }
    if p.has_extra(Extra::FanTail) {
        out.push(("fan tail".to_string(), Want::new(vec![Part::Plume], 4)));
    }
    if p.has_extra(Extra::ForkedTail) {
        out.push(("forked tail".to_string(), Want::new(vec![Part::Tail], 3)));
    }
    if p.has_extra(Extra::Shell) {
        out.push(("shell".to_string(), Want::new(vec![Part::Shell], 2)));
    }
    if p.has_extra(Extra::Claws) {
        out.push(("claws".to_string(), Want::new(vec![Part::Claw], 4)));
    }
    if p.has_extra(Extra::Stinger) {
        out.push(("sting".to_string(), Want::new(vec![Part::Spike], 1)));
    }
    if p.has_extra(Extra::Lure) {
        out.push(("lure".to_string(), Want::new(vec![Part::Fin], 1)));
    }
    if p.has_extra(Extra::Ridges) {
        out.push(("ridges".to_string(), Want::new(vec![Part::Spike], 3)));
    }
    if p.has_extra(Extra::Wool) {
        out.push(("wool".to_string(), Want::new(vec![Part::Body], 4)));
    }
    if p.has_extra(Extra::Whiskers) {
        out.push(("whiskers".to_string(), Want::new(vec![Part::Acc], 2)));
    }
    if p.has_extra(Extra::Beard) {
        out.push(("beard".to_string(), Want::new(vec![Part::Acc], 1)));
    }
    if p.has_extra(Extra::Mane) || p.has_extra(Extra::Ruff) {
        out.push(("mane".to_string(), Want::new(vec![Part::Acc], 3)));
    }
    if p.has_extra(Extra::BigEars) {
        out.push(("big ears".to_string(), Want::new(vec![Part::Ear], 2)));
    }
    if p.has_extra(Extra::Pouches) {
        out.push(("pouch".to_string(), Want::new(vec![Part::Acc], 1)));
    }
    // A fish or a bird's legs: the bird's legs have their own part, so a duck
    // does not walk on bill-coloured legs.
    if p.aspect == Aspect::Bird {
        out.push(("bird legs".to_string(), Want::new(vec![Part::BirdLeg], 4)));
    }
    // A fish's fins.
    if p.aspect == Aspect::Fish && !p.has_extra(Extra::Upright) {
        out.push(("fins".to_string(), Want::new(vec![Part::Fin], 3)));
    }
    // An octopus's arms and a jellyfish's tentacles.
    if p.aspect == Aspect::Cephalopod {
        out.push(("arms".to_string(), Want::new(vec![Part::Fin], 8)));
    }
    if p.aspect == Aspect::Jelly {
        out.push(("tentacles".to_string(), Want::new(vec![Part::Fin], 6)));
    }
    // An insect's antennae and a butterfly's wings.
    if p.aspect == Aspect::Insect {
        out.push(("antennae".to_string(), Want::new(vec![Part::Claw], 2)));
    }
    // A sheep's tail is a puff and a rabbit's is a puff, and both are drawn as
    // one round piece.
    if p.tail == crate::style::TailKind::Puff {
        out.push(("puff tail".to_string(), Want::new(vec![Part::Tail], 1)));
    }
    out
}

/// Runs the check.
pub fn check() -> bool {
    let mut problems: Vec<String> = Vec::new();
    let mut checked = 0;
    for s in Style::builtins() {
        if s.animal.is_bespoke() {
            continue;
        }
        let wants = wants(s);
        if wants.is_empty() {
            continue;
        }
        let mut a = Animator::new();
        a.heading = 0.0;
        a.isCatalog = true;
        a.catalogGait = s.animal.profile().gait;
        a.catalogAspect = s.animal.profile().aspect;
        a.catalogProfile = s.animal.profile();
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
        // How many pieces of each part the rig drew.
        let mut counts: HashMap<i32, i32> = HashMap::new();
        for (_, _, _, part) in f.worldPts.iter() {
            *counts.entry(part.rawValue() as i32).or_insert(0) += 1;
        }
        for (name, want) in wants {
            checked += 1;
            let n: i32 = want
                .parts
                .iter()
                .map(|p| *counts.get(&(p.rawValue() as i32)).unwrap_or(&0))
                .sum();
            if n < want.atLeast {
                problems.push(format!(
                    "{}: the {} is declared but the rig drew {} piece{} of it",
                    s.id,
                    name,
                    n,
                    if n == 1 { "" } else { "s" }
                ));
            }
        }
    }
    println!("features checked {} declarations", checked);
    if problems.is_empty() {
        println!("PASS every declared feature is actually drawn");
        return true;
    }
    println!("FAIL {} declared features are missing:", problems.len());
    for p in problems {
        println!("    {}", p);
    }
    false
}
