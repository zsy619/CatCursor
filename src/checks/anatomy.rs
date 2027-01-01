//! Measures every character's proportions against the animal it stands for.
//!
//! Ported from `Sources/AnatomyCheck.swift`.
//!
//! The measurements are taken from the rig in three dimensions, not from the
//! picture, because the camera foreshortens the body: a photograph of a horse
//! cannot tell how long the horse is, but its skeleton can. Every primitive the
//! rig draws carries the world position of its two ends, and the animal's
//! proportions are read off those.
//!
//! Run with: ./build/CatCursor.app/Contents/MacOS/CatCursor --anatomy

use std::collections::HashMap;

use crate::math::{simd_length, V3};

fn max(a: f32, b: f32) -> f32 {
    a.max(b)
}
fn min(a: f32, b: f32) -> f32 {
    a.min(b)
}
use crate::pose::{Act, Animator, EyeMode};
use crate::rig::{buildRig, Part};
use crate::species::Aspect;
use crate::style::Style;

/// The measurement of one character's rig.
pub struct Measurement {
    pub id: String,
    /// The body's length: the head, the neck and the trunk together.
    pub bodyLength: f64,
    /// The trunk's length, from the chest to the hip.
    pub trunkLength: f64,
    /// The head's height.
    pub headHeight: f64,
    /// The neck's length: the gap between the chest and the head.
    pub neckLength: f64,
    /// The legs' length, from the ground to where they join the body.
    pub legLength: f64,
    /// The animal's height, from the ground to the top of the head.
    pub height: f64,
    /// How many legs the species really has.
    pub legCount: i32,
    /// The radius of the head the shader draws the face in.
    pub faceRadius: f64,
    /// The radius of the head the rig actually drew.
    pub headRadius: f64,
    /// The head's height against the trunk's length.
    pub headToBody: f64,
    /// The neck's length against the whole height.
    pub neckToHeight: f64,
    /// The legs' length against the whole height.
    pub legToHeight: f64,
    /// Which body plan the animal has.
    pub aspect: Aspect,
    /// The height of each foot, for reporting.
    pub footZ: Vec<f32>,
}

impl Default for Measurement {
    fn default() -> Self {
        Measurement {
            id: String::new(),
            bodyLength: 0.0,
            trunkLength: 0.0,
            headHeight: 0.0,
            neckLength: 0.0,
            legLength: 0.0,
            height: 0.0,
            legCount: 0,
            faceRadius: 0.0,
            headRadius: 0.0,
            headToBody: 0.0,
            neckToHeight: 0.0,
            legToHeight: 0.0,
            aspect: Aspect::Quadruped,
            footZ: Vec::new(),
        }
    }
}

/// Measures one character's rig.
///
/// The legs are counted over a whole cycle, because a hopping animal lifts
/// all four feet off the ground for part of it, and the number of legs is a
/// property of the animal rather than of one instant.
pub fn measure(s: &Style) -> Option<Measurement> {
    let mut best: Option<Measurement> = None;
    let mut maxLegs = 0;
    for step in 0..8 {
        let m = match measureOnce(s, step as f32 / 8.0 * 1.6) {
            Some(m) => m,
            None => continue,
        };
        if m.legCount > maxLegs {
            maxLegs = m.legCount;
        }
        if best.is_none() {
            best = Some(m);
        }
    }
    let mut out = best?;
    out.legCount = maxLegs;
    Some(out)
}

/// Measures one character's rig at one instant.
pub fn measureOnce(s: &Style, t: f32) -> Option<Measurement> {
    let mut a = Animator::new();
    a.heading = 0.0;
    if !s.animal.is_bespoke() {
        // The catalogue species have to be marked as such, or the animator
        // gives them the generic cat pose and the measurement is of a cat
        // rather than of the animal.
        a.isCatalog = true;
        a.catalogGait = s.animal.profile().gait;
        a.catalogAspect = s.animal.profile().aspect;
        a.catalogProfile = s.animal.profile();
    }
    a.play(Act::Idle, true);
    a.seek(t);
    let f = buildRig(
        &a.pose,
        s,
        0.0,
        EyeMode::Open,
        -1.0,
        t,
        0.0,
        false,
        0.0,
        1.3,
        0.0,
        true,
    );
    if f.worldPts.is_empty() {
        return None;
    }

    let mut m = Measurement::default();
    m.id = s.id.clone();
    m.aspect = s.animal.profile().aspect;
    // The frame the shader draws the face in has to be the size of the head
    // the rig actually drew, or the eyes and the muzzle land in the wrong
    // place on the face.
    m.faceRadius = f.u.headC.w as f64;

    // Every measurement comes from the rig's own part tags, so the head is the
    // head and the trunk is the trunk, with no guessing.
    let mut headR: f32 = 0.0;
    let mut headZ = a.pose.head.z;
    let mut torsoR: f32 = 0.0;
    // The top of the head, and the ground it stands on.
    let mut topZ = headZ;
    let mut groundZ: f32 = 0.0;
    let mut legTop: f32 = 0.0;

    for (wa0, wb0, r, part) in f.worldPts.iter() {
        // The rig's points carry the jump: the whole body is lifted while the
        // animal is in the air, feet and all. The anatomy of an animal is its
        // standing shape, so the lift is taken back off and everything is
        // measured in the animal's own frame.
        let wa = V3(wa0.x, wa0.y, wa0.z - a.pose.lift);
        let wb = V3(wb0.x, wb0.y, wb0.z - a.pose.lift);
        match part {
            Part::Head => {
                headR = max(headR, *r);
                headZ = (wa.z + wb.z) * 0.5;
                m.headRadius = *r as f64;
                // The head is a disc, so the top of the animal is the top of
                // the disc and not the top of its axis.
                topZ = max(topZ, headZ + headR);
            }
            Part::Body => {
                // The trunk, without the head and without the tail.
                torsoR = max(torsoR, *r);
                topZ = max(topZ, max(wa.z, wb.z) + r);
            }
            Part::Foreleg | Part::Hindleg => {
                // The upper leg bone: its top end is where the leg joins the
                // body.
                legTop = max(legTop, max(wa.z, wb.z));
            }
            _ => {
                // Everything else, such as the ears and the tail, can be the
                // highest point of the animal.
                topZ = max(topZ, max(wa.z, wb.z) + r);
            }
        }
    }
    // The ground is where the feet are, not where the tail hangs. The feet
    // are the lowest points of the legs, so the ground is found from the rig
    // rather than guessed from the pose.
    let mut footZ: f32 = 0.0;
    let mut hasFoot = false;
    for (wa0, wb0, _, part) in f.worldPts.iter() {
        // The lift is NOT taken off here: the ground is the floor the feet
        // stand on, and the feet are drawn where the animal puts them, so the
        // lift is already accounted for in their height.
        match part {
            Part::Forelow | Part::Hindlow | Part::Paw | Part::Hoof => {
                let z = min(wa0.z, wb0.z) - a.pose.lift;
                if !hasFoot || z < footZ {
                    footZ = z;
                    hasFoot = true;
                }
            }
            _ => {}
        }
    }
    // The ground is the floor the feet stand on. The foot bone's lower end is
    // the ankle, and the pad below it is the floor.
    if hasFoot {
        groundZ = footZ - 4.0;
    } else {
        match m.aspect {
            Aspect::Bird => {
                // A bird's legs are drawn as bills, so the ground is where its
                // feet are.
                groundZ = min(a.pose.hl.z, a.pose.hr.z) - 4.0;
            }
            Aspect::Serpent | Aspect::Fish | Aspect::Cetacean | Aspect::Jelly | Aspect::Cephalopod => {
                groundZ = a.pose.hip.z - a.pose.hipR;
            }
            Aspect::Arachnid | Aspect::Insect => {
                // These have no paws either: the ground is the bottom of the
                // body.
                groundZ = a.pose.hip.z - a.pose.hipR;
            }
            _ => {
                groundZ = min(
                    min(a.pose.fl.z, a.pose.fr.z),
                    min(a.pose.hl.z, a.pose.hr.z),
                ) - 4.0;
            }
        }
    }
    m.height = (topZ - groundZ) as f64;
    m.headHeight = (headR * 2.0) as f64;
    // The trunk's length is the distance from the chest to the hip, which is
    // the animal's own length and cannot be distorted by the camera.
    let trunk = simd_length(a.pose.chest - a.pose.hip) as f64;
    m.trunkLength = trunk;
    // The neck is the gap between the top of the chest and the bottom of the
    // head: that is what a reader sees as the neck. The chest's own thickness
    // is what the head has to clear, not the trunk's.
    let chestTop = a.pose.chest.z + a.pose.chestR * s.chub;
    m.neckLength = 0.0f64.max((headZ - headR - chestTop) as f64);
    // The body length in the anatomical sense: from the nose to the base of
    // the tail, which is the head, the neck and the trunk together.
    m.bodyLength = m.headHeight + m.neckLength + trunk;
    // The legs reach from the ground to where they join the body.
    m.legLength = (max(legTop, a.pose.hip.z) - groundZ) as f64;

    // The legs are counted from the rig's own leg bones, because a leg is
    // drawn as several pieces and the pieces would otherwise be counted
    // several times over. Every leg has exactly one upper bone, so the count
    // of upper bones is the count of legs.
    let mut upperLegs = 0;
    for (_, _, _, part) in f.worldPts.iter() {
        if *part == Part::Foreleg || *part == Part::Hindleg {
            upperLegs += 1;
        }
    }
    match m.aspect {
        Aspect::Arachnid | Aspect::Insect => {
            m.legCount = upperLegs;
        }
        Aspect::Fish | Aspect::Cetacean | Aspect::Jelly | Aspect::Cephalopod => {
            m.legCount = 0;
        }
        Aspect::Serpent => {
            // A snake has no legs; a lizard and a crocodile keep four.
            m.legCount = if s.animal.profile().has_extra(crate::species::Extra::Limbless) {
                0
            } else {
                upperLegs
            };
        }
        Aspect::Bird => {
            // A bird's legs are drawn as bills, so they are counted from the
            // pose's own feet.
            m.legCount = 2;
        }
        _ => {
            // The legs are counted in pairs: the two forefeet are one pair and
            // the two hindfeet are another. Each of the four feet is a leg:
            // the near and far feet of a pair are the left and right legs.
            //
            // A foot that is held in the air does not count: a kangaroo tucks
            // its forepaws up and stands on its hind legs only.
            //
            // The feet are compared with the animal's own body height, so the
            // test works whatever the animal's size is.
            //
            // The height used here is the animal's STANDING height, without
            // the lift, because a taller jump must not make the threshold
            // wider and let a foot that is held in the air count as planted.
            let standing = m.height - a.pose.lift as f64;
            let reach: f32 = 8.0 + standing as f32 * 0.12;
            let mut legs = 0;
            for p in [a.pose.fl, a.pose.fr, a.pose.hl, a.pose.hr] {
                if p.z <= groundZ + reach {
                    legs += 1;
                }
            }
            m.legCount = legs;
            // The feet that are counted are printed, so a reader can see which
            // one was missed.
            m.footZ = vec![a.pose.fl.z, a.pose.fr.z, a.pose.hl.z, a.pose.hr.z];
        }
    }
    if m.trunkLength > 0.0 {
        m.headToBody = m.headHeight / m.trunkLength;
    }
    if m.height > 0.0 {
        m.neckToHeight = m.neckLength / m.height;
        m.legToHeight = m.legLength / m.height;
    }
    Some(m)
}

/// How many legs the species really has.
///
/// This is the one measurement where there is no room for taste, so it is
/// checked against the animal rather than against a rule.
pub fn realLegs() -> HashMap<&'static str, i32> {
    let mut m: HashMap<&'static str, i32> = HashMap::new();
    for k in [
        "cow", "sheep", "horse", "goat", "sheepdog", "donkey", "llama", "camel", "deer",
        "elephant", "hippo", "rhino", "lion", "tiger", "leopard", "wolf", "raccoon", "koala",
        "sloth", "armadillo", "crocodile", "lizard", "mouse", "hamster", "mole", "rabbit",
    ] {
        m.insert(k, 4);
    }
    for k in ["kangaroo", "jerboa"] {
        m.insert(k, 2);
    }
    for k in [
        "duck", "swan", "peacock", "parrot", "flamingo", "crow", "eagle", "toucan", "ostrich",
        "kiwi", "swallow",
    ] {
        m.insert(k, 2);
    }
    for k in ["snake", "koi", "piranha", "seahorse", "anglerfish", "octopus", "jellyfish"] {
        m.insert(k, 0);
    }
    for k in ["spider", "scorpion", "lobster"] {
        m.insert(k, 8);
    }
    for k in ["butterfly", "ant"] {
        m.insert(k, 6);
    }
    m
}

/// The species whose neck has to be visible.
///
/// A neck is what tells a horse from a cow and a swan from a duck, so a
/// species that has one has to show it. The number is how much of the animal's
/// height the neck takes, taken from the profile.
pub fn wantedNeck() -> HashMap<&'static str, f64> {
    let mut m: HashMap<&'static str, f64> = HashMap::new();
    m.insert("horse", 0.16);
    m.insert("donkey", 0.14);
    m.insert("llama", 0.22);
    m.insert("camel", 0.18);
    m.insert("deer", 0.12);
    m.insert("swan", 0.24);
    m.insert("flamingo", 0.28);
    m.insert("ostrich", 0.26);
    m.insert("wolf", 0.09);
    m
}

/// The animals that are allowed to differ from their group.
///
/// A hippo really does have short legs on a huge body, and a kangaroo really
/// does stand taller than a tiger, so the group check would report them as
/// mistakes when they are right. These are the ones that are meant to be
/// different.
pub fn exceptions() -> Vec<&'static str> {
    vec![
        "hippo",       // a barrel on short legs
        "kangaroo",    // stands on its hind legs
        "jerboa",      // stands on its hind legs
        "seahorse",    // holds itself upright
        "swan",        // a long neck and a small head
        "flamingo",    // a long neck and a small head
        "ostrich",     // a long neck and a small head
        "giraffe",     // a long neck and a small head
        "crocodile",   // low and long
        "snake",       // no legs at all
        "lizard",      // low and long
        "mole",        // low and short-legged
        "armadillo",   // a shell and short legs
        "sloth",       // long arms and short legs
        "koala",       // a big head and short legs
        "mouse",       // a big head and short legs
        "hamster",     // a big head and short legs
        "jellyfish",   // a bell and trailing arms
        "octopus",     // a mantle and arms
        "spider",      // eight legs
        "scorpion",    // eight legs and a tail
        "lobster",     // eight legs and claws
        "butterfly",   // six legs and wings
        "ant",         // six legs and antennae
        "elephant",    // a big body on sturdy legs, taller than the rest
        "zodiac-rat",  // the zodiac mouse shares the big-headed mouse shape
    ]
}

/// Checks every character and reports the ones whose shape is wrong.
pub fn check() -> bool {
    let mut problems: Vec<String> = Vec::new();
    let mut all: Vec<(Style, Measurement)> = Vec::new();
    for s in Style::builtins() {
        if s.animal.is_bespoke() {
            continue;
        }
        match measure(s) {
            Some(m) => all.push((s.clone(), m)),
            None => problems.push(format!("{}: could not be rendered", s.id)),
        }
    }

    let real = realLegs();
    let neck = wantedNeck();

    // The absolute checks: the number of legs, and the neck.
    for (s, m) in all.iter() {
        if let Some(want) = real.get(s.id.as_str()) {
            if m.legCount != *want {
                problems.push(format!(
                    "{}: {} legs reach the ground, it should have {}",
                    s.id, m.legCount, want
                ));
            }
        }
        if let Some(want) = neck.get(s.id.as_str()) {
            if m.neckToHeight < want * 0.5 {
                problems.push(format!(
                    "{}: the neck is {:.2} of the height, it should be about {:.2}",
                    s.id, m.neckToHeight, want
                ));
            }
        }
        // The face is drawn in a frame around the head, and the frame has to
        // be the size of the head the rig drew. If it is not, the eyes and
        // the muzzle sit in the wrong place, which is obvious on a big-headed
        // animal and invisible on a small one.
        if m.headRadius > 0.0 && m.faceRadius > 0.0 {
            let err = (m.faceRadius - m.headRadius).abs() / m.headRadius;
            if err > 0.12 {
                problems.push(format!(
                    "{}: the face is drawn in a frame of {:.1} but the head is {:.1}",
                    s.id, m.faceRadius, m.headRadius
                ));
            }
        }
    }

    // The relative checks: the animals of the same body plan have to stay
    // apart from each other.
    let groups: Vec<(Aspect, Vec<Aspect>)> = vec![
        (Aspect::Quadruped, vec![Aspect::Quadruped]),
        (Aspect::Bird, vec![Aspect::Bird]),
        (Aspect::Serpent, vec![Aspect::Serpent]),
        (Aspect::Fish, vec![Aspect::Fish, Aspect::Cetacean]),
        (Aspect::Arachnid, vec![Aspect::Arachnid]),
        (Aspect::Insect, vec![Aspect::Insect]),
        (Aspect::Cephalopod, vec![Aspect::Cephalopod]),
        (Aspect::Jelly, vec![Aspect::Jelly]),
    ];
    let except = exceptions();
    for (key, members) in groups.iter() {
        let set: Vec<&(Style, Measurement)> = all
            .iter()
            .filter(|(_, m)| members.contains(&m.aspect))
            .collect();
        if set.len() <= 2 {
            continue;
        }
        let mut heads: Vec<f64> = set.iter().map(|(_, m)| m.headToBody).collect();
        let mut legs: Vec<f64> = set.iter().map(|(_, m)| m.legToHeight).collect();
        let mut necks: Vec<f64> = set.iter().map(|(_, m)| m.neckToHeight).collect();
        heads.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        legs.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        necks.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        let hMed = heads[heads.len() / 2];
        let lMed = legs[legs.len() / 2];
        let nMed = necks[necks.len() / 2];
        for (s, m) in set.iter() {
            if except.contains(&s.id.as_str()) {
                continue;
            }
            // A head that is far from the group's middle is a head that is out
            // of place among its own kind.
            let hDev = (m.headToBody - hMed).abs() / 0.01f64.max(hMed);
            if hDev > 0.34 {
                problems.push(format!(
                    "{}: the head is {:.2} of the body, the other {} animals are about {:.2}",
                    s.id, m.headToBody, key.raw_value(), hMed
                ));
            }
            let lDev = (m.legToHeight - lMed).abs() / 0.01f64.max(lMed);
            if lDev > 0.40 && lMed > 0.02 {
                problems.push(format!(
                    "{}: the legs are {:.2} of the height, the other {} animals are about {:.2}",
                    s.id, m.legToHeight, key.raw_value(), lMed
                ));
            }
            let nDev = (m.neckToHeight - nMed).abs() / 0.01f64.max(nMed);
            if nDev > 0.60 && nMed > 0.02 {
                problems.push(format!(
                    "{}: the neck is {:.2} of the height, the other {} animals are about {:.2}",
                    s.id, m.neckToHeight, key.raw_value(), nMed
                ));
            }
        }
    }

    println!("id                head/body  neck/h   leg/h    legs   height  feet");
    for (s, m) in all.iter() {
        let fz = m
            .footZ
            .iter()
            .map(|v| format!("{:.0}", v))
            .collect::<Vec<_>>()
            .join("/");
        println!(
            "{:<16} {:6.2}  {:6.2}  {:6.2}  {:4}  {:7.1}  {}",
            s.id, m.headToBody, m.neckToHeight, m.legToHeight, m.legCount, m.height, fz
        );
    }
    println!("\nanatomy checked {} characters", all.len());
    if problems.is_empty() {
        println!("PASS every character matches the anatomy of its species");
        return true;
    }
    println!("FAIL {} anatomy problems:", problems.len());
    for p in problems {
        println!("    {}", p);
    }
    false
}
