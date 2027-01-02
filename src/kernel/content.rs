//! Declarative content for every built-in species (M5).
//!
//! The 53 catalog species derive their kernel skeleton, morphology and motion
//! from their `SpeciesProfile` (`src/species_data.rs`). The 28 hand-tuned
//! bespoke species get an equivalent profile row here, and `Picture` gets a
//! sticker body plan, so all 82 `Animal::ALL` slots have declarative kernel
//! definitions and the coverage sweep reaches 82 × 21 × 5 = 8,610 cells.
//! The eight M1/M2/M3 flagship definitions in `registry.rs` stay hand-authored
//! as the parity reference.

use crate::species::{extra_index, Aspect, EarShape, Extra, SpeciesProfile};
use crate::style::{Animal, Pattern, TailKind};

use super::morphology::{AttachDef, MorphologyDef, ParamDef, PartDef, PrimitiveKind};
use super::motion::{GaitDef, MotionDef, ReactionDef, SignatureWeight};
use super::registry::SpeciesDef;
use super::skeleton::{BoneDef, ChainDef, ChainKind, SkeletonDef};

/// All 31 declared species extras, in declaration order.
pub const EXTRA_ALL: [Extra; 31] = [
    Extra::Trunk, Extra::Hump, Extra::Mane, Extra::Ruff, Extra::Antlers, Extra::BigEars,
    Extra::Shell, Extra::Whiskers, Extra::Tusks, Extra::Crest, Extra::Lure, Extra::Webbed,
    Extra::Pouches, Extra::ForkedTail, Extra::PointedWings, Extra::Horns, Extra::RhinoHorn,
    Extra::Beard, Extra::Wool, Extra::FlatBill, Extra::HookedBeak, Extra::HugeBill,
    Extra::BentBill, Extra::LongBeak, Extra::FanTail, Extra::Claws, Extra::Stinger,
    Extra::Limbless, Extra::Upright, Extra::Ridges, Extra::TwoToes,
];

fn leak(s: String) -> &'static str {
    Box::leak(s.into_boxed_str())
}

fn extras_set(list: &[Extra]) -> [bool; 31] {
    let mut b = [false; 31];
    for e in list {
        b[extra_index(*e)] = true;
    }
    b
}

fn bp(
    aspect: Aspect,
    ears: EarShape,
    tail: TailKind,
    tail_len: f32,
    neck: f32,
    leg: f32,
    body: f32,
    girth: f32,
    head: f32,
    extras: &[Extra],
    pattern: Pattern,
) -> SpeciesProfile {
    SpeciesProfile {
        aspect,
        ears,
        tail,
        tail_len,
        neck,
        leg_len: leg,
        body_len: body,
        girth,
        head_size: head,
        extras: extras_set(extras),
        pattern,
        ..SpeciesProfile::default()
    }
}

/// Profile row for the 28 bespoke species and Picture. Catalog names resolve
/// through `species_data::profile`.
fn bespoke_profile(animal: Animal) -> SpeciesProfile {
    use Animal::*;
    use Extra::*;
    use TailKind::*;
    match animal {
        Cat => bp(Aspect::Quadruped, EarShape::Pointy, Classic, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, &[Whiskers], Pattern::Tabby),
        Fox => bp(Aspect::Quadruped, EarShape::Pointy, Classic, 1.3, 1.0, 1.05, 1.0, 0.95, 1.02, &[Whiskers], Pattern::Tuxedo),
        Bunny => bp(Aspect::Quadruped, EarShape::Long, Puff, 0.4, 1.05, 0.9, 0.85, 1.0, 1.05, &[], Pattern::Solid),
        Bear => bp(Aspect::Quadruped, EarShape::Round, Puff, 0.35, 0.7, 1.0, 1.25, 1.25, 1.1, &[], Pattern::Solid),
        Dog => bp(Aspect::Quadruped, EarShape::Floppy, Classic, 1.0, 1.0, 1.05, 1.05, 1.0, 1.0, &[Whiskers], Pattern::Patches),
        Picture => SpeciesProfile::default(),
        Panda => bp(Aspect::Quadruped, EarShape::Round, Puff, 0.4, 0.6, 0.8, 1.15, 1.3, 1.1, &[], Pattern::Panda),
        Redpanda => bp(Aspect::Quadruped, EarShape::Round, Ringed, 1.2, 0.95, 0.9, 1.0, 1.05, 1.04, &[Whiskers], Pattern::Redpanda),
        Trex => bp(Aspect::Quadruped, EarShape::None, Classic, 1.4, 0.9, 1.35, 1.25, 1.14, 1.2, &[Horns], Pattern::Belly),
        Triceratops => bp(Aspect::Quadruped, EarShape::None, Classic, 0.9, 0.8, 1.0, 1.3, 1.24, 1.15, &[Horns, Crest], Pattern::Belly),
        Stegosaurus => bp(Aspect::Quadruped, EarShape::None, Classic, 1.2, 0.8, 1.05, 1.35, 1.2, 0.9, &[Ridges], Pattern::Belly),
        Pinkdino => bp(Aspect::Quadruped, EarShape::Round, Dino, 1.1, 0.9, 0.95, 1.1, 1.12, 1.08, &[], Pattern::Belly),
        Fish => bp(Aspect::Fish, EarShape::None, Classic, 1.0, 0.5, 0.3, 1.1, 1.0, 1.0, &[Webbed], Pattern::Scales),
        Rooster => bp(Aspect::Bird, EarShape::Pointy, Classic, 1.2, 1.2, 1.0, 1.0, 1.0, 0.95, &[Crest, FanTail], Pattern::Feather),
        Goose => bp(Aspect::Bird, EarShape::Round, Classic, 0.9, 1.55, 0.95, 1.15, 1.1, 0.95, &[LongBeak], Pattern::Feather),
        Shark => bp(Aspect::Fish, EarShape::None, Classic, 1.1, 0.4, 0.3, 1.4, 1.2, 1.15, &[], Pattern::Belly),
        Seal => bp(Aspect::Cetacean, EarShape::Round, Classic, 1.0, 0.5, 0.3, 1.2, 1.15, 1.0, &[Whiskers], Pattern::Tuxedo),
        Capybara => bp(Aspect::Quadruped, EarShape::Round, Puff, 0.3, 0.75, 0.8, 1.2, 1.15, 1.05, &[], Pattern::Solid),
        Corgi => bp(Aspect::Quadruped, EarShape::BigEars, Puff, 0.4, 0.9, 0.65, 1.15, 1.05, 1.05, &[Extra::BigEars], Pattern::Tuxedo),
        Penguin => bp(Aspect::Bird, EarShape::Tiny, Classic, 0.6, 0.7, 0.65, 1.1, 1.15, 1.0, &[Upright, FlatBill], Pattern::Tuxedo),
        Dolphin => bp(Aspect::Cetacean, EarShape::Round, Classic, 1.1, 0.4, 0.3, 1.5, 1.15, 1.1, &[], Pattern::Belly),
        Turtle => bp(Aspect::Quadruped, EarShape::Tiny, Puff, 0.4, 1.0, 0.7, 1.15, 1.2, 0.95, &[Shell], Pattern::Belly),
        Owl => bp(Aspect::Bird, EarShape::Tufted, Classic, 0.8, 0.8, 0.8, 1.05, 1.12, 1.15, &[HookedBeak, Crest], Pattern::Feather),
        Crab => bp(Aspect::Arachnid, EarShape::None, Puff, 0.2, 0.4, 1.0, 1.0, 1.1, 0.9, &[Claws, Shell], Pattern::Solid),
        Frog => bp(Aspect::Quadruped, EarShape::None, Puff, 0.2, 0.4, 1.35, 1.0, 1.05, 1.1, &[], Pattern::Solid),
        Squirrel => bp(Aspect::Quadruped, EarShape::Tufted, Ringed, 1.5, 0.9, 0.9, 1.0, 1.0, 1.05, &[Whiskers], Pattern::Solid),
        Pig => bp(Aspect::Quadruped, EarShape::Floppy, Classic, 0.5, 0.65, 0.75, 1.15, 1.2, 1.05, &[], Pattern::Patches),
        Hedgehog => bp(Aspect::Quadruped, EarShape::Tiny, Puff, 0.2, 0.7, 0.7, 1.05, 1.1, 1.0, &[Ridges], Pattern::Points),
        Giraffe => bp(Aspect::Quadruped, EarShape::Pointy, Classic, 1.0, 2.2, 1.65, 1.25, 0.95, 0.95, &[Horns], Pattern::Giraffe),
        _ => SpeciesProfile::default(),
    }
}

/// The profile a species' declarative kernel definition is derived from.
pub fn profile_for(animal: Animal) -> SpeciesProfile {
    crate::species_data::profile(animal.raw_value()).unwrap_or_else(|| bespoke_profile(animal))
}

/// True for the eight hand-authored M1–M3 flagship definitions kept in
/// `registry.rs`; the other 74 species are generated from their profiles.
pub fn is_flagship(animal: Animal) -> bool {
    matches!(
        animal,
        Animal::Cat
            | Animal::Octopus
            | Animal::Tiger
            | Animal::Rabbit
            | Animal::Goose
            | Animal::Koi
            | Animal::Snake
            | Animal::Spider
    )
}

pub fn is_catalog(animal: Animal) -> bool {
    crate::species_data::profile(animal.raw_value()).is_some()
}

#[derive(Copy, Clone, PartialEq, Eq)]
enum Plan {
    Quadruped,
    Biped,
    Bird,
    Fish,
    Cetacean,
    Serpent,
    Arachnid,
    Insect,
    Jelly,
    Picture,
}

fn plan_for(animal: Animal, p: &SpeciesProfile) -> Plan {
    if animal == Animal::Picture {
        return Plan::Picture;
    }
    if animal == Animal::Trex {
        return Plan::Biped;
    }
    match p.aspect {
        Aspect::Quadruped => Plan::Quadruped,
        Aspect::Bird => Plan::Bird,
        Aspect::Fish => Plan::Fish,
        Aspect::Serpent => Plan::Serpent,
        Aspect::Arachnid => Plan::Arachnid,
        Aspect::Insect => Plan::Insect,
        Aspect::Cetacean => Plan::Cetacean,
        Aspect::Jelly => Plan::Jelly,
        Aspect::Cephalopod => Plan::Quadruped,
    }
}

fn ear_scale(e: EarShape) -> f32 {
    match e {
        EarShape::Pointy => 1.0,
        EarShape::Round => 0.85,
        EarShape::Long => 1.7,
        EarShape::Floppy => 1.2,
        EarShape::Tiny => 0.5,
        EarShape::Tufted => 1.1,
        EarShape::BigEars => 1.9,
        EarShape::None => 0.35,
    }
}

const GENOME_12: [ParamDef; 12] = [
    ParamDef { name: "head_scale", min: 0.7, max: 1.4, default: 1.0 },
    ParamDef { name: "ear_scale", min: 0.5, max: 1.8, default: 1.0 },
    ParamDef { name: "tail_length", min: 0.5, max: 1.6, default: 1.0 },
    ParamDef { name: "leg_length", min: 0.6, max: 1.5, default: 1.0 },
    ParamDef { name: "body_length", min: 0.7, max: 1.5, default: 1.0 },
    ParamDef { name: "chub", min: 0.7, max: 1.6, default: 1.0 },
    ParamDef { name: "tail_fluff", min: 0.0, max: 3.0, default: 1.0 },
    ParamDef { name: "paw_size", min: 0.6, max: 1.4, default: 1.0 },
    ParamDef { name: "neck_length", min: 0.6, max: 1.6, default: 1.0 },
    ParamDef { name: "eye_size", min: 0.6, max: 1.4, default: 1.0 },
    ParamDef { name: "fur_detail", min: 0.0, max: 1.0, default: 0.5 },
    ParamDef { name: "ear_tilt", min: -0.4, max: 0.4, default: 0.0 },
];

const ALL_ACTS: [&str; 21] = [
    "idle", "walk", "run", "sit", "loading", "lieDown", "sleep", "wake", "leftPaw",
    "rightPaw", "bothPaws", "drag", "fall", "purr", "stretch", "meow", "roll",
    "scrollStretch", "dig", "shakeGently", "shakeHard",
];

const COMMON_REACTIONS: [ReactionDef; 4] = [
    ReactionDef { name: "tap", trigger: "click", duration: 0.42, strength: 1.0 },
    ReactionDef { name: "stretch", trigger: "scroll", duration: 0.8, strength: 0.9 },
    ReactionDef { name: "pounce", trigger: "toy", duration: 0.65, strength: 1.1 },
    ReactionDef { name: "perch", trigger: "ledge", duration: 1.2, strength: 0.7 },
];

const WALK_RUN_GAITS: [GaitDef; 2] = [
    GaitDef { name: "walk", duty: 0.55, stride: 40.0, lift: 8.0, pair_phase: 0.5 },
    GaitDef { name: "run", duty: 0.38, stride: 72.0, lift: 10.0, pair_phase: 0.5 },
];
const BIRD_GAITS: [GaitDef; 2] = [
    GaitDef { name: "walk", duty: 0.45, stride: 34.0, lift: 8.0, pair_phase: 0.5 },
    GaitDef { name: "run", duty: 0.35, stride: 66.0, lift: 10.0, pair_phase: 0.5 },
];
const FISH_GAITS: [GaitDef; 2] = [
    GaitDef { name: "swim", duty: 0.55, stride: 42.0, lift: 4.0, pair_phase: 0.5 },
    GaitDef { name: "run", duty: 0.45, stride: 70.0, lift: 4.0, pair_phase: 0.5 },
];
const SERPENT_GAITS: [GaitDef; 2] = [
    GaitDef { name: "slither", duty: 0.6, stride: 26.0, lift: 2.0, pair_phase: 0.5 },
    GaitDef { name: "run", duty: 0.5, stride: 48.0, lift: 2.0, pair_phase: 0.5 },
];
const ARACH_GAITS: [GaitDef; 2] = [
    GaitDef { name: "scuttle", duty: 0.55, stride: 24.0, lift: 3.0, pair_phase: 0.5 },
    GaitDef { name: "run", duty: 0.4, stride: 46.0, lift: 4.0, pair_phase: 0.5 },
];
const INSECT_GAITS: [GaitDef; 2] = [
    GaitDef { name: "scuttle", duty: 0.5, stride: 28.0, lift: 4.0, pair_phase: 0.5 },
    GaitDef { name: "run", duty: 0.4, stride: 52.0, lift: 5.0, pair_phase: 0.5 },
];
const JELLY_GAITS: [GaitDef; 2] = [
    GaitDef { name: "pulse", duty: 0.6, stride: 24.0, lift: 3.0, pair_phase: 0.5 },
    GaitDef { name: "run", duty: 0.5, stride: 46.0, lift: 3.0, pair_phase: 0.5 },
];
const CETACEAN_GAITS: [GaitDef; 2] = [
    GaitDef { name: "swim", duty: 0.55, stride: 50.0, lift: 4.0, pair_phase: 0.5 },
    GaitDef { name: "run", duty: 0.45, stride: 80.0, lift: 4.0, pair_phase: 0.5 },
];

const QUAD_SIGNATURE: [SignatureWeight; 4] = [
    SignatureWeight { name: "ear_twitch", value: 0.3 },
    SignatureWeight { name: "tail_sway", value: 0.32 },
    SignatureWeight { name: "head_bob", value: 0.9 },
    SignatureWeight { name: "tail_drag", value: 0.12 },
];
const BIRD_SIGNATURE: [SignatureWeight; 4] = [
    SignatureWeight { name: "wing_beat", value: 0.35 },
    SignatureWeight { name: "head_bob", value: 0.9 },
    SignatureWeight { name: "tail_sway", value: 0.3 },
    SignatureWeight { name: "neck_sway", value: 0.45 },
];
const FISH_SIGNATURE: [SignatureWeight; 4] = [
    SignatureWeight { name: "spine_wave", value: 0.3 },
    SignatureWeight { name: "tail_sway", value: 0.55 },
    SignatureWeight { name: "fin_flap", value: 0.35 },
    SignatureWeight { name: "head_bob", value: 0.3 },
];
const SERPENT_SIGNATURE: [SignatureWeight; 4] = [
    SignatureWeight { name: "spine_wave", value: 0.28 },
    SignatureWeight { name: "head_bob", value: 0.5 },
    SignatureWeight { name: "tail_sway", value: 0.4 },
    SignatureWeight { name: "coil", value: 0.3 },
];
const ARACH_SIGNATURE: [SignatureWeight; 4] = [
    SignatureWeight { name: "leg_wave", value: 0.38 },
    SignatureWeight { name: "body_bob", value: 0.6 },
    SignatureWeight { name: "tail_sway", value: 0.2 },
    SignatureWeight { name: "head_bob", value: 0.4 },
];
const INSECT_SIGNATURE: [SignatureWeight; 4] = [
    SignatureWeight { name: "leg_wave", value: 0.34 },
    SignatureWeight { name: "wing_beat", value: 0.45 },
    SignatureWeight { name: "antenna_sway", value: 0.4 },
    SignatureWeight { name: "head_bob", value: 0.3 },
];
const JELLY_SIGNATURE: [SignatureWeight; 4] = [
    SignatureWeight { name: "arm_travel_wave", value: 0.5 },
    SignatureWeight { name: "mantle_pulse", value: 0.22 },
    SignatureWeight { name: "arm_tip_curl", value: 0.4 },
    SignatureWeight { name: "jet_squash", value: 0.2 },
];

struct Builder {
    bones: Vec<BoneDef>,
    chains: Vec<(String, ChainKind, Vec<usize>)>,
    parts: Vec<(String, usize, PrimitiveKind, &'static str)>,
    attachments: Vec<(String, usize, PrimitiveKind, &'static str, [f32; 4])>,
}

impl Builder {
    fn new() -> Builder {
        Builder {
            bones: Vec::new(),
            chains: Vec::new(),
            parts: Vec::new(),
            attachments: Vec::new(),
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn bone(
        &mut self,
        name: &str,
        parent: Option<usize>,
        pos: [f32; 3],
        rot: [f32; 3],
        len: f32,
        radius: [f32; 2],
        side: f32,
        kind: PrimitiveKind,
        material: &'static str,
    ) -> usize {
        let idx = self.bones.len();
        let name_s: &'static str = leak(name.to_string());
        self.bones.push(BoneDef {
            name: name_s,
            parent,
            rest_pos: pos,
            rest_rot: rot,
            length: len,
            radius,
            rot_limits: [-2.6, 2.6],
            offset_limits: [-24.0, 24.0],
            side,
        });
        self.parts.push((name_s.to_string(), idx, kind, material));
        idx
    }

    fn chain(&mut self, name: &str, kind: ChainKind, bones: Vec<usize>) {
        self.chains.push((name.to_string(), kind, bones));
    }

    fn attach(
        &mut self,
        name: &str,
        bone: usize,
        kind: PrimitiveKind,
        material: &'static str,
        params: [f32; 4],
    ) {
        self.attachments.push((name.to_string(), bone, kind, material, params));
    }

    fn finish(self, name: &'static str) -> (&'static SkeletonDef, &'static MorphologyDef) {
        let bones: &'static [BoneDef] = Box::leak(self.bones.into_boxed_slice());
        let chains: &'static [ChainDef] = Box::leak(
            self.chains
                .into_iter()
                .map(|(nm, kind, segs)| ChainDef {
                    name: leak(nm),
                    kind,
                    bones: Box::leak(segs.into_boxed_slice()),
                })
                .collect::<Vec<_>>()
                .into_boxed_slice(),
        );
        let parts: &'static [PartDef] = Box::leak(
            self.parts
                .into_iter()
                .map(|(id, bone, kind, material)| PartDef {
                    id: leak(id),
                    bone,
                    kind,
                    material,
                    params: [1.0, 1.0, 0.0, 0.0, 0.0, 0.0],
                })
                .collect::<Vec<_>>()
                .into_boxed_slice(),
        );
        let attachments: &'static [AttachDef] = Box::leak(
            self.attachments
                .into_iter()
                .map(|(nm, bone, kind, material, params)| AttachDef {
                    name: leak(nm),
                    bone,
                    kind,
                    material,
                    params,
                })
                .collect::<Vec<_>>()
                .into_boxed_slice(),
        );
        let sk = Box::leak(Box::new(SkeletonDef { name, bones, chains }));
        let mo = Box::leak(Box::new(MorphologyDef {
            name,
            parts,
            attachments,
            genome: &GENOME_12,
        }));
        (sk, mo)
    }
}

struct Anchors {
    head: usize,
    neck: usize,
    chest: usize,
    hip: usize,
    tail_last: Option<usize>,
    paws: Vec<usize>,
    beak: Option<usize>,
    wings: bool,
}

fn add_extras(b: &mut Builder, p: &SpeciesProfile, a: &Anchors) {
    use Extra::*;
    if p.has_extra(Trunk) {
        let mut ids = Vec::new();
        let mut prev = a.head;
        for i in 0..6 {
            let (pos, rot) = if i == 0 { ([6.0, 0.0, -3.0], [0.0, 0.35, 0.0]) } else { ([5.0, 0.0, 0.0], [0.0, 0.12, 0.0]) };
            let id = b.bone(&format!("trunk_{i}"), Some(prev), pos, rot, 5.0, [4.0, 3.6], 0.0, PrimitiveKind::TaperedCapsule, "fur");
            ids.push(id);
            prev = id;
        }
        b.chain("trunk", ChainKind::Trunk, ids);
    }
    if p.has_extra(Mane) {
        let mut ids = Vec::new();
        let mut prev = a.neck;
        for i in 0..5 {
            let pos = if i == 0 { [0.0, 5.0, -2.0] } else { [4.0, 0.0, 0.0] };
            let id = b.bone(&format!("mane_{i}"), Some(prev), pos, [0.0, 0.1, 0.0], 5.0, [3.0, 1.8], 0.0, PrimitiveKind::Tuft, "fur");
            ids.push(id);
            prev = id;
        }
        b.chain("mane", ChainKind::Mane, ids);
    }
    if p.has_extra(Whiskers) {
        for (side, sgn) in [("l", 1.0f32), ("r", -1.0f32)] {
            let mut ids = Vec::new();
            let mut prev = a.head;
            for i in 0..3 {
                let pos = if i == 0 { [4.0, sgn * 6.0, 2.0] } else { [3.0, 0.0, 0.0] };
                let id = b.bone(&format!("whisker_{side}_{i}"), Some(prev), pos, [0.0, sgn * 0.25, 0.0], 4.0, [0.9, 0.6], sgn, PrimitiveKind::Tuft, "whisker");
                ids.push(id);
                prev = id;
            }
            b.chain(&format!("whisker_{side}"), ChainKind::Whisker, ids);
        }
    }
    if p.has_extra(Beard) {
        let mut ids = Vec::new();
        let mut prev = a.head;
        for i in 0..2 {
            let pos = if i == 0 { [3.0, 0.0, -3.0] } else { [3.0, 0.0, 0.0] };
            let id = b.bone(&format!("beard_{i}"), Some(prev), pos, [0.0, -0.2, 0.0], 3.0, [2.0, 1.2], 0.0, PrimitiveKind::Tuft, "fur");
            ids.push(id);
            prev = id;
        }
        b.chain("beard", ChainKind::Plume, ids);
    }
    if p.has_extra(Crest) {
        let mut ids = Vec::new();
        let mut prev = a.head;
        for i in 0..3 {
            let pos = if i == 0 { [0.0, 0.0, 5.0] } else { [3.0, 0.0, 0.0] };
            let id = b.bone(&format!("crest_{i}"), Some(prev), pos, [0.0, 0.35, 0.0], 4.0, [2.0, 0.8], 0.0, PrimitiveKind::Feather, "feather");
            ids.push(id);
            prev = id;
        }
        b.chain("crest", ChainKind::Plume, ids);
    }
    if p.has_extra(FanTail) {
        let mut ids = Vec::new();
        let mut prev = a.tail_last.unwrap_or(a.hip);
        for i in 0..5 {
            let pos = if i == 0 { [-3.0, 0.0, 0.0] } else { [5.0, 0.0, 0.0] };
            let id = b.bone(&format!("fan_tail_{i}"), Some(prev), pos, [0.0, -0.3, 0.0], 6.0, [3.0, 1.4], 0.0, PrimitiveKind::Feather, "feather");
            ids.push(id);
            prev = id;
        }
        b.chain("fan_tail", ChainKind::Plume, ids);
    }
    if p.has_extra(Lure) {
        let mut ids = Vec::new();
        let mut prev = a.head;
        for i in 0..2 {
            let pos = if i == 0 { [4.0, 0.0, 7.0] } else { [5.0, 0.0, 0.0] };
            let id = b.bone(&format!("lure_{i}"), Some(prev), pos, [0.0, 0.5, 0.0], 5.0, [1.4, 0.8], 0.0, PrimitiveKind::Fin, "beak");
            ids.push(id);
            prev = id;
        }
        b.chain("lure", ChainKind::Fin, ids);
        b.attach("lure_tip", prev, PrimitiveKind::Sparkle, "beak", [1.0, 1.0, 0.0, 0.0]);
    }
    if p.has_extra(Horns) {
        for (side, sgn) in [("l", 1.0f32), ("r", -1.0f32)] {
            b.bone(&format!("horn_{side}"), Some(a.head), [2.0, sgn * 5.0, 6.0], [0.0, 0.5, 0.0], 6.0, [2.2, 0.6], sgn, PrimitiveKind::Plate, "chitin");
        }
    }
    if p.has_extra(Antlers) {
        for (side, sgn) in [("l", 1.0f32), ("r", -1.0f32)] {
            let base = b.bone(&format!("antler_{side}_0"), Some(a.head), [2.0, sgn * 4.0, 7.0], [0.0, 0.6, sgn * 0.25], 6.0, [1.8, 0.8], sgn, PrimitiveKind::Plate, "chitin");
            b.bone(&format!("antler_{side}_1"), Some(base), [5.0, 0.0, 0.0], [0.0, 0.3, 0.0], 5.0, [1.4, 0.6], sgn, PrimitiveKind::Plate, "chitin");
        }
    }
    if p.has_extra(RhinoHorn) {
        b.bone("horn", Some(a.head), [6.0, 0.0, 6.0], [0.0, 0.7, 0.0], 7.0, [2.8, 0.6], 0.0, PrimitiveKind::Plate, "chitin");
    }
    if p.has_extra(Tusks) {
        for (side, sgn) in [("l", 1.0f32), ("r", -1.0f32)] {
            b.bone(&format!("tusk_{side}"), Some(a.head), [4.0, sgn * 3.5, -3.0], [0.0, -0.25, 0.0], 7.0, [1.6, 0.5], sgn, PrimitiveKind::Tuft, "beak");
        }
    }
    if p.has_extra(Shell) && b.bones.iter().all(|x| x.name != "shell") {
        let id = b.bone("shell", Some(a.chest), [0.0, 0.0, 8.0], [0.0, 0.0, 0.0], 12.0, [14.0, 10.0], 0.0, PrimitiveKind::ShellSector, "chitin");
        b.attach("shell_rim_l", id, PrimitiveKind::Plate, "chitin", [1.0, 1.0, 0.0, 0.0]);
        b.attach("shell_rim_r", id, PrimitiveKind::Plate, "chitin", [1.0, 1.0, 0.0, 0.0]);
    }
    if p.has_extra(Hump) {
        b.bone("hump", Some(a.chest), [0.0, 0.0, 9.0], [0.0, 0.2, 0.0], 8.0, [8.0, 7.0], 0.0, PrimitiveKind::Ellipsoid, "fur");
    }
    if p.has_extra(Ridges) {
        for i in 0..3 {
            let parent = if i == 0 { a.chest } else { a.hip };
            b.bone(&format!("ridge_{i}"), Some(parent), [4.0 * i as f32, 0.0, 9.0], [0.0, 0.5, 0.0], 5.0, [3.0, 0.8], 0.0, PrimitiveKind::Plate, "chitin");
        }
    }
    if p.has_extra(Stinger) {
        if let Some(t) = a.tail_last {
            if b.bones.iter().all(|x| x.name != "stinger") {
                b.bone("stinger", Some(t), [4.0, 0.0, 0.0], [0.0, -0.5, 0.0], 6.0, [1.8, 0.4], 0.0, PrimitiveKind::Sparkle, "chitin");
            }
        }
    }
    if p.has_extra(ForkedTail) {
        if let Some(t) = a.tail_last {
            for (side, sgn) in [("l", 1.0f32), ("r", -1.0f32)] {
                b.bone(&format!("tail_fork_{side}"), Some(t), [2.0, sgn * 2.0, 0.0], [0.0, 0.4, sgn * 0.35], 5.0, [1.8, 0.6], sgn, PrimitiveKind::TaperedCapsule, "fur");
            }
        }
    }
    if p.has_extra(BigEars) {
        b.attach("ear_inner_l", a.head, PrimitiveKind::Fin, "white", [1.0, 1.0, 0.0, 0.0]);
        b.attach("ear_inner_r", a.head, PrimitiveKind::Fin, "white", [1.0, 1.0, 0.0, 0.0]);
    }
    if p.has_extra(Claws) {
        if a.paws.is_empty() {
            for (side, sgn) in [("l", 1.0f32), ("r", -1.0f32)] {
                let id = b.bone(&format!("claw_{side}"), Some(a.head), [4.0, sgn * 4.0, 2.0], [0.0, 0.6, 0.0], 6.0, [2.2, 1.2], sgn, PrimitiveKind::Tuft, "chitin");
                b.attach(&format!("claw_tip_{side}"), id, PrimitiveKind::Tuft, "chitin", [1.0, 1.0, 0.0, 0.0]);
            }
        } else {
            for (i, &pw) in a.paws.iter().enumerate() {
                b.attach(&format!("claw_{i}"), pw, PrimitiveKind::Tuft, "chitin", [1.0, 1.0, 0.0, 0.0]);
            }
        }
    }
    if p.has_extra(Webbed) {
        if a.paws.is_empty() {
            b.attach("web_main", a.chest, PrimitiveKind::Fin, "feather", [1.0, 1.0, 0.0, 0.0]);
        } else {
            for (i, &pw) in a.paws.iter().enumerate() {
                b.attach(&format!("web_{i}"), pw, PrimitiveKind::Fin, "feather", [1.0, 1.0, 0.0, 0.0]);
            }
        }
    }
    if p.has_extra(Wool) {
        b.attach("wool_l", a.chest, PrimitiveKind::Tuft, "fur", [1.0, 1.0, 0.0, 0.0]);
        b.attach("wool_r", a.hip, PrimitiveKind::Tuft, "fur", [1.0, 1.0, 0.0, 0.0]);
    }
    if p.has_extra(Ruff) {
        b.attach("ruff", a.neck, PrimitiveKind::Tuft, "fur", [1.0, 1.0, 0.0, 0.0]);
    }
    if p.has_extra(Pouches) {
        b.attach("pouch", a.hip, PrimitiveKind::Blob, "fur", [1.0, 1.0, 0.0, 0.0]);
    }
    if p.has_extra(TwoToes) {
        for (i, &pw) in a.paws.iter().enumerate() {
            b.attach(&format!("toe_{i}"), pw, PrimitiveKind::Plate, "chitin", [1.0, 1.0, 0.0, 0.0]);
        }
    }
    if p.has_extra(FlatBill) || p.has_extra(HookedBeak) || p.has_extra(HugeBill) || p.has_extra(BentBill) || p.has_extra(LongBeak) {
        if let Some(beak) = a.beak {
            b.attach("bill_ridge", beak, PrimitiveKind::Fin, "beak", [1.0, 1.0, 0.0, 0.0]);
        }
    }
    if p.has_extra(PointedWings) {
        if let Some(w) = b.chains.iter().find(|c| c.1 == ChainKind::Wing).and_then(|c| c.2.last().copied()) {
            b.attach("wing_tip_l", w, PrimitiveKind::Fin, "feather", [1.0, 1.0, 0.0, 0.0]);
            b.attach("wing_tip_r", w, PrimitiveKind::Fin, "feather", [1.0, 1.0, 0.0, 0.0]);
        }
    }
    if p.has_extra(Upright) {
        b.attach("keel", a.chest, PrimitiveKind::Plate, "feather", [1.0, 1.0, 0.0, 0.0]);
    }
    let _ = a.wings;
}

fn build_quad(b: &mut Builder, p: &SpeciesProfile, biped: bool) {
    let body = p.body_len.clamp(0.6, 1.6);
    let girth = p.girth.clamp(0.7, 1.4);
    let neck = p.neck.clamp(0.35, 2.2);
    let leg = p.leg_len.clamp(0.55, 1.7);
    let hs = p.head_size.clamp(0.75, 1.35);
    let tail = p.tail_len.clamp(0.25, 1.7);
    let ear = ear_scale(p.ears);
    let hip = b.bone("hip", None, [0.0, 0.0, 0.0], [0.0, 0.0, 0.0], 12.0 * body, [13.0 * girth, 14.5 * girth], 0.0, PrimitiveKind::Capsule, "fur");
    let chest = b.bone("chest", Some(hip), [28.0 * body, 0.0, 1.0], [0.0, 0.0, 0.0], 12.0 * body, [12.0 * girth, 13.5 * girth], 0.0, PrimitiveKind::Capsule, "fur");
    let neck_b = b.bone("neck", Some(chest), [6.0 * body, 0.0, 12.0 * neck], [0.0, 0.0, 0.0], 6.0 * neck, [6.0, 7.0], 0.0, PrimitiveKind::Capsule, "fur");
    let head = b.bone("head", Some(neck_b), [6.0 * neck, 0.0, 12.0 * neck], [0.0, 0.0, 0.0], 6.0 * hs, [14.0 * hs, 15.5 * hs], 0.0, PrimitiveKind::Ellipsoid, "fur");
    let ear_l = b.bone("ear_l", Some(head), [0.0, 6.0 * hs, 12.0 * neck], [0.0, 0.0, 0.3], 8.0 * ear, [3.0 * ear, 1.2 * ear], 1.0, PrimitiveKind::Tuft, "fur");
    let ear_r = b.bone("ear_r", Some(head), [0.0, -6.0 * hs, 12.0 * neck], [0.0, 0.0, -0.3], 8.0 * ear, [3.0 * ear, 1.2 * ear], -1.0, PrimitiveKind::Tuft, "fur");
    b.chain("ear_l", ChainKind::Ear, vec![ear_l]);
    b.chain("ear_r", ChainKind::Ear, vec![ear_r]);

    let l1 = 14.0 * leg;
    let mut paws = Vec::new();
    let leg_specs: Vec<(&str, usize, [f32; 3], f32)> = if biped {
        vec![
            ("leg_hl", hip, [-1.0, 7.0 * girth, -3.0], -1.0),
            ("leg_hr", hip, [-1.0, -7.0 * girth, -3.0], 1.0),
        ]
    } else {
        vec![
            ("leg_fl", chest, [0.0, 6.0 * girth, -3.0], 1.0),
            ("leg_fr", chest, [0.0, -6.0 * girth, -3.0], -1.0),
            ("leg_hl", hip, [-1.0, 7.0 * girth, -3.0], 1.0),
            ("leg_hr", hip, [-1.0, -7.0 * girth, -3.0], -1.0),
        ]
    };
    for (nm, parent, pos, side) in leg_specs {
        let u = b.bone(&format!("{nm}_upper"), Some(parent), pos, [0.0, 2.3707963, 0.0], l1, [4.5, 3.8], side, PrimitiveKind::TaperedCapsule, "fur");
        let l = b.bone(&format!("{nm}_lower"), Some(u), [l1, 0.0, 0.0], [0.0, -1.6, 0.0], l1, [3.6, 3.0], side, PrimitiveKind::TaperedCapsule, "fur");
        let pw = b.bone(&format!("paw_{}", &nm[4..]), Some(l), [l1, 0.0, 0.0], [0.0, -0.77, 0.0], 4.0, [3.0, 2.6], side, PrimitiveKind::Blob, "white");
        b.chain(nm, ChainKind::Leg, vec![u, l, pw]);
        paws.push(pw);
    }
    if biped {
        for (side, sgn) in [("l", 1.0f32), ("r", -1.0f32)] {
            b.bone(&format!("arm_{side}_upper"), Some(chest), [2.0, sgn * 6.0, 2.0], [0.0, 1.6, 0.0], 6.0, [2.4, 2.0], sgn, PrimitiveKind::TaperedCapsule, "fur");
            b.bone(&format!("arm_{side}_claw"), Some(chest), [4.0, sgn * 5.0, 0.0], [0.0, 1.2, 0.0], 4.0, [1.6, 0.8], sgn, PrimitiveKind::Tuft, "white");
        }
    }
    let tail_each = 8.0 * tail;
    let tail_n = if p.tail == TailKind::Puff { 3 } else { 6 };
    let mut tail_bones = Vec::new();
    let mut prev = hip;
    for i in 0..tail_n {
        let (pos, rot) = if i == 0 {
            ([6.0 * body, 0.0, -18.0 * girth], [0.0, -2.1, 0.0])
        } else {
            ([tail_each, 0.0, 0.0], [0.0, 0.22, 0.0])
        };
        let k = 1.0 - 0.08 * i as f32;
        let nb = b.bone(&format!("tail_{}", i + 1), Some(prev), pos, rot, tail_each, [3.8 * k, 3.5 * k], 0.0, PrimitiveKind::TaperedCapsule, "fur");
        tail_bones.push(nb);
        prev = nb;
    }
    b.chain("tail", ChainKind::Tail, tail_bones.clone());
    b.chain("spine", ChainKind::Spine, vec![hip, chest, neck_b, head]);
    let tail_last = tail_bones.last().copied();
    if p.has_extra(Extra::PointedWings) {
        let mut ids_l = Vec::new();
        let mut ids_r = Vec::new();
        let mut prev_l = chest;
        let mut prev_r = chest;
        for i in 0..3 {
            let pos = if i == 0 { [2.0, 8.0 * girth, 6.0] } else { [8.0, 0.0, 0.0] };
            let l = b.bone(&format!("wing_l_{i}"), Some(prev_l), pos, [0.0, 0.2, 0.6], 7.0, [2.4, 1.2], 1.0, PrimitiveKind::Feather, "feather");
            ids_l.push(l);
            prev_l = l;
            let pos_r = if i == 0 { [2.0, -8.0 * girth, 6.0] } else { [8.0, 0.0, 0.0] };
            let r = b.bone(&format!("wing_r_{i}"), Some(prev_r), pos_r, [0.0, 0.2, -0.6], 7.0, [2.4, 1.2], -1.0, PrimitiveKind::Feather, "feather");
            ids_r.push(r);
            prev_r = r;
        }
        b.chain("wing_l", ChainKind::Wing, ids_l);
        b.chain("wing_r", ChainKind::Wing, ids_r);
    }
    let anchors = Anchors { head, neck: neck_b, chest, hip, tail_last, paws, beak: None, wings: false };
    add_extras(b, p, &anchors);
}

fn build_bird(b: &mut Builder, p: &SpeciesProfile) {
    let body = p.body_len.clamp(0.8, 1.5);
    let girth = p.girth.clamp(0.8, 1.3);
    let neck = p.neck.clamp(0.5, 2.0);
    let leg = p.leg_len.clamp(0.6, 1.4);
    let hs = p.head_size.clamp(0.8, 1.25);
    let tail = p.tail_len.clamp(0.4, 1.6);
    let body_b = b.bone("body", None, [0.0, 0.0, 0.0], [0.0, 0.0, 0.0], 16.0 * body, [10.0 * girth, 11.0 * girth], 0.0, PrimitiveKind::Ellipsoid, "feather");
    let n1 = b.bone("neck_1", Some(body_b), [8.0 * body, 0.0, 10.0 * neck], [0.0, 0.6, 0.0], 8.0 * neck, [4.0, 4.5], 0.0, PrimitiveKind::TaperedCapsule, "feather");
    let n2 = b.bone("neck_2", Some(n1), [8.0 * neck, 0.0, 0.0], [0.0, 0.3, 0.0], 8.0 * neck, [3.5, 4.0], 0.0, PrimitiveKind::TaperedCapsule, "feather");
    let n3 = b.bone("neck_3", Some(n2), [8.0 * neck, 0.0, 0.0], [0.0, 0.3, 0.0], 6.0 * neck, [3.0, 3.5], 0.0, PrimitiveKind::TaperedCapsule, "feather");
    let head = b.bone("head", Some(n3), [6.0 * neck, 0.0, 0.0], [0.0, -0.8, 0.0], 5.0 * hs, [6.0 * hs, 6.0 * hs], 0.0, PrimitiveKind::Ellipsoid, "feather");
    let mut beak_len = 6.0 * hs;
    if p.has_extra(Extra::LongBeak) { beak_len = 12.0 * hs; }
    if p.has_extra(Extra::HugeBill) { beak_len = 11.0 * hs; }
    if p.has_extra(Extra::HookedBeak) { beak_len = 8.0 * hs; }
    if p.has_extra(Extra::BentBill) { beak_len = 9.0 * hs; }
    if p.has_extra(Extra::FlatBill) { beak_len = 8.0 * hs; }
    let beak = b.bone("beak", Some(head), [5.0 * hs, 0.0, 0.0], [0.0, 0.1, 0.0], beak_len, [2.5, 0.8], 0.0, PrimitiveKind::Fin, "beak");
    b.chain("beak", ChainKind::Accessory, vec![beak]);

    let wing_n = if p.has_extra(Extra::PointedWings) { 3 } else { 2 };
    let mut wl = Vec::new();
    let mut wr = Vec::new();
    let mut prev_l = body_b;
    let mut prev_r = body_b;
    for i in 0..wing_n {
        let pl = if i == 0 { [2.0, 8.0 * girth, 6.0] } else { [8.0, 0.0, 0.0] };
        let l = b.bone(&format!("wing_l_{}", i + 1), Some(prev_l), pl, if i == 0 { [0.0, 0.3, 0.8] } else { [0.0, 0.2, 0.0] }, 8.0 * body, [2.5, 2.0], 1.0, PrimitiveKind::Feather, "feather");
        wl.push(l);
        prev_l = l;
        let pr = if i == 0 { [2.0, -8.0 * girth, 6.0] } else { [8.0, 0.0, 0.0] };
        let r = b.bone(&format!("wing_r_{}", i + 1), Some(prev_r), pr, if i == 0 { [0.0, 0.3, -0.8] } else { [0.0, 0.2, 0.0] }, 8.0 * body, [2.5, 2.0], -1.0, PrimitiveKind::Feather, "feather");
        wr.push(r);
        prev_r = r;
    }
    b.chain("wing_l", ChainKind::Wing, wl);
    b.chain("wing_r", ChainKind::Wing, wr);

    let tail_b = b.bone("tail", Some(body_b), [-12.0 * body, 0.0, 2.0], [0.0, -0.5, 0.0], 8.0 * tail, [3.0, 1.2], 0.0, PrimitiveKind::Feather, "feather");
    b.chain("tail", ChainKind::Tail, vec![tail_b]);

    // Long bird legs relative to the body keep IK targets as far from the
    // reach limit as the flagship quadrupeds (13 vs 10 units base length).
    let l1 = 13.0 * leg;
    let mut paws = Vec::new();
    for (nm, sgn) in [("leg_hl", 1.0f32), ("leg_hr", -1.0f32)] {
        let u = b.bone(&format!("{nm}_upper"), Some(body_b), [0.0, 4.0 * girth * sgn, -4.0], [0.0, 2.3707963, 0.0], l1, [3.0, 2.4], sgn, PrimitiveKind::TaperedCapsule, "beak");
        let l = b.bone(&format!("{nm}_lower"), Some(u), [l1, 0.0, 0.0], [0.0, -1.6, 0.0], l1, [2.2, 1.6], sgn, PrimitiveKind::TaperedCapsule, "beak");
        let pw = b.bone(&format!("paw_{}", &nm[4..]), Some(l), [l1, 0.0, 0.0], [0.0, -0.77, 0.0], 4.0, [1.6, 1.4], sgn, PrimitiveKind::Blob, "beak");
        b.chain(nm, ChainKind::Leg, vec![u, l, pw]);
        paws.push(pw);
    }
    b.chain("spine", ChainKind::Spine, vec![body_b, n1, n2, n3, head]);
    let anchors = Anchors { head, neck: n3, chest: body_b, hip: body_b, tail_last: Some(tail_b), paws, beak: Some(beak), wings: true };
    add_extras(b, p, &anchors);
}

fn build_fish(b: &mut Builder, p: &SpeciesProfile, cetacean: bool) {
    let body = p.body_len.clamp(0.8, 1.8);
    let g = p.girth.clamp(0.75, 1.35);
    let hs = p.head_size.clamp(0.8, 1.3);
    let tail = p.tail_len.clamp(0.5, 1.6);
    let mat = if cetacean { "scale" } else { "scale" };
    let head = b.bone("head", None, [0.0, 0.0, 0.0], [0.0, 0.0, 0.0], 8.0 * hs, [8.0 * hs * g, 8.0 * hs * g], 0.0, PrimitiveKind::Ellipsoid, mat);
    let mut spine_ids = vec![head];
    let mut prev = head;
    let n = 5usize;
    let seg_len = 7.0 * body;
    for i in 1..=n {
        let sp = b.bone(&format!("spine_{i}"), Some(prev), [-seg_len, 0.0, 0.0], [0.0, 0.0, 0.0], seg_len, [(6.5 - i as f32 * 0.7).max(2.0) * g, (7.0 - i as f32 * 0.75).max(2.0) * g], 0.0, PrimitiveKind::TaperedCapsule, mat);
        spine_ids.push(sp);
        prev = sp;
    }
    b.chain("spine", ChainKind::Spine, spine_ids.clone());
    let tail_fin = b.bone("tail_fin", Some(prev), [-seg_len, 0.0, 0.0], [0.0, -0.4, 0.0], 8.0 * tail, [4.0, 1.0], 0.0, PrimitiveKind::Fin, "feather");
    b.chain("tail", ChainKind::Tail, vec![tail_fin]);
    let sp1 = spine_ids[1];
    let sp2 = spine_ids[2];
    let sp3 = spine_ids[3.min(spine_ids.len() - 1)];
    for (i, parent) in [(1usize, sp1), (2usize, sp2)] {
        let d = b.bone(&format!("dorsal_{i}"), Some(parent), [0.0, 0.0, 9.0], [0.0, 0.4, 0.0], 6.0, [2.5, 1.0], 0.0, PrimitiveKind::Fin, "feather");
        b.chain(&format!("dorsal_{i}"), ChainKind::Fin, vec![d]);
    }
    let mut fins = Vec::new();
    for (nm, sgn) in [("pectoral_l", 1.0f32), ("pectoral_r", -1.0f32)] {
        let f = b.bone(nm, Some(sp1), [2.0, sgn * 7.0 * g, -2.0], [0.0, 0.4, -0.5 * sgn], 6.0, [2.0, 1.0], sgn, PrimitiveKind::Fin, "feather");
        b.chain(nm, ChainKind::Fin, vec![f]);
        fins.push(f);
    }
    if cetacean {
        let fl = b.bone("fluke_l", Some(tail_fin), [0.0, 0.0, 0.0], [0.0, 0.3, 0.5], 7.0, [3.0, 0.8], 1.0, PrimitiveKind::Fin, "scale");
        let fr = b.bone("fluke_r", Some(tail_fin), [0.0, 0.0, 0.0], [0.0, 0.3, -0.5], 7.0, [3.0, 0.8], -1.0, PrimitiveKind::Fin, "scale");
        b.chain("fluke_l", ChainKind::Fin, vec![fl]);
        b.chain("fluke_r", ChainKind::Fin, vec![fr]);
    }
    let eye_l = b.bone("eye_l", Some(head), [4.0, 5.0, 2.0], [0.0, 0.0, 0.0], 2.0, [2.0, 2.0], 1.0, PrimitiveKind::Ellipsoid, "eye");
    let eye_r = b.bone("eye_r", Some(head), [4.0, -5.0, 2.0], [0.0, 0.0, 0.0], 2.0, [2.0, 2.0], -1.0, PrimitiveKind::Ellipsoid, "eye");
    let _ = (sp3, eye_l, eye_r);
    let anchors = Anchors { head, neck: sp1, chest: sp1, hip: sp3, tail_last: Some(tail_fin), paws: vec![], beak: None, wings: false };
    add_extras(b, p, &anchors);
}

fn build_serpent(b: &mut Builder, p: &SpeciesProfile) {
    let body = p.body_len.clamp(0.8, 1.7);
    let hs = p.head_size.clamp(0.8, 1.3);
    let tail = p.tail_len.clamp(0.4, 1.7);
    let head = b.bone("head", None, [0.0, 0.0, 0.0], [0.0, 0.0, 0.0], 6.0 * hs, [5.0 * hs, 5.0 * hs], 0.0, PrimitiveKind::Ellipsoid, "scale");
    let n = 16usize;
    let seg_len = 8.0 * body * (0.6 + 0.4 * tail);
    let mut spine_ids = vec![head];
    let mut prev = head;
    for i in 1..=n {
        let taper = (4.2 - i as f32 * 0.18).max(1.1);
        let id = b.bone(&format!("spine_{i}"), Some(prev), [seg_len, 0.0, 0.0], [0.0, 0.02, 0.0], seg_len, [taper, (taper - 0.3).max(1.0)], 0.0, PrimitiveKind::TaperedCapsule, "scale");
        spine_ids.push(id);
        prev = id;
    }
    b.chain("spine", ChainKind::Spine, spine_ids.clone());
    let last = *spine_ids.last().unwrap();
    let anchors = Anchors { head, neck: spine_ids[1], chest: spine_ids[1], hip: spine_ids[5], tail_last: Some(last), paws: vec![], beak: None, wings: false };
    add_extras(b, p, &anchors);
}

fn build_arachnid(b: &mut Builder, p: &SpeciesProfile) {
    let g = p.girth.clamp(0.8, 1.3);
    let leg = p.leg_len.clamp(0.7, 1.4);
    let abdomen = b.bone("abdomen", None, [0.0, 0.0, 0.0], [0.0, 0.0, 0.0], 10.0 * g, [10.0 * g, 10.0 * g], 0.0, PrimitiveKind::Ellipsoid, "chitin");
    let cephalo = b.bone("cephalothorax", Some(abdomen), [8.0 * g, 0.0, 0.0], [0.0, 0.0, 0.0], 8.0 * g, [7.0 * g, 8.0 * g], 0.0, PrimitiveKind::Ellipsoid, "chitin");
    b.chain("spine", ChainKind::Spine, vec![abdomen, cephalo]);
    let dirs: [(f32, f32, f32); 8] = [
        (1.0, 0.3, 0.291), (1.0, -0.3, -0.291), (0.5, 1.0, 1.107), (0.5, -1.0, -1.107),
        (-0.5, 1.0, 2.034), (-0.5, -1.0, -2.034), (-1.0, 0.3, 2.850), (-1.0, -0.3, -2.850),
    ];
    for (t, (dx, dy, yaw)) in dirs.iter().enumerate() {
        let base = b.bone(&format!("leg{t}_0"), Some(cephalo), [2.0, dx * 8.0, dy * 8.0 - 2.0], [0.0, 0.4, *yaw], 7.0 * leg, [2.4, 2.0], *dy, PrimitiveKind::TaperedCapsule, "chitin");
        let mid = b.bone(&format!("leg{t}_1"), Some(base), [7.0 * leg, 0.0, 0.0], [0.0, -0.5, 0.0], 7.0 * leg, [2.0, 1.6], *dy, PrimitiveKind::TaperedCapsule, "chitin");
        let tip = b.bone(&format!("leg{t}_2"), Some(mid), [7.0 * leg, 0.0, 0.0], [0.0, 0.8, 0.0], 6.0 * leg, [1.6, 0.8], *dy, PrimitiveKind::TaperedCapsule, "chitin");
        b.chain(&format!("leg_{t}"), ChainKind::Leg, vec![base, mid, tip]);
    }
    let mut tail_last = None;
    if p.has_extra(Extra::Stinger) {
        let mut ids = Vec::new();
        let mut prev = abdomen;
        for i in 0..4 {
            let id = b.bone(&format!("scorp_tail_{i}"), Some(prev), if i == 0 { [-6.0, 0.0, 6.0] } else { [5.0, 0.0, 0.0] }, if i == 0 { [0.0, -0.9, 0.0] } else { [0.0, 0.3, 0.0] }, 6.0, [2.4, 2.0], 0.0, PrimitiveKind::TaperedCapsule, "chitin");
            ids.push(id);
            prev = id;
        }
        b.chain("tail", ChainKind::Tail, ids);
        tail_last = Some(prev);
    }
    let anchors = Anchors { head: cephalo, neck: cephalo, chest: cephalo, hip: abdomen, tail_last, paws: vec![], beak: None, wings: false };
    add_extras(b, p, &anchors);
    // Scorpion/crab stinger sits on the tail chain if it exists.
    if p.has_extra(Extra::Stinger) && tail_last.is_some() && b.bones.iter().all(|x| x.name != "stinger") {
        b.bone("stinger", tail_last, [4.0, 0.0, 0.0], [0.0, -0.5, 0.0], 6.0, [1.8, 0.4], 0.0, PrimitiveKind::Sparkle, "chitin");
    }
}

fn build_insect(b: &mut Builder, p: &SpeciesProfile) {
    let body = p.body_len.clamp(0.6, 1.2);
    let g = p.girth.clamp(0.6, 1.2);
    let thorax = b.bone("thorax", None, [0.0, 0.0, 0.0], [0.0, 0.0, 0.0], 6.0 * body, [4.0 * g, 4.0 * g], 0.0, PrimitiveKind::Ellipsoid, "chitin");
    let abdomen = b.bone("abdomen", Some(thorax), [-6.0 * body, 0.0, 0.0], [0.0, 0.0, 0.0], 8.0 * body, [4.5 * g, 4.0 * g], 0.0, PrimitiveKind::Ellipsoid, "chitin");
    let head = b.bone("head", Some(thorax), [5.0 * body, 0.0, 2.0], [0.0, 0.0, 0.0], 4.0 * body, [3.4 * g, 3.4 * g], 0.0, PrimitiveKind::Ellipsoid, "chitin");
    b.chain("spine", ChainKind::Spine, vec![thorax, abdomen]);
    let dirs: [(f32, f32, f32); 6] = [
        (1.0, 0.5, 0.464), (1.0, -0.5, -0.464), (0.2, 1.0, 1.373), (0.2, -1.0, -1.373),
        (-0.6, 0.8, 2.214), (-0.6, -0.8, -2.214),
    ];
    for (t, (dx, dy, yaw)) in dirs.iter().enumerate() {
        let base = b.bone(&format!("leg{t}_0"), Some(thorax), [1.0, dx * 4.0, dy * 4.0], [0.0, 0.3, *yaw], 5.0, [1.3, 1.1], *dy, PrimitiveKind::TaperedCapsule, "chitin");
        let mid = b.bone(&format!("leg{t}_1"), Some(base), [5.0, 0.0, 0.0], [0.0, -0.4, 0.0], 5.0, [1.1, 0.9], *dy, PrimitiveKind::TaperedCapsule, "chitin");
        let tip = b.bone(&format!("leg{t}_2"), Some(mid), [5.0, 0.0, 0.0], [0.0, 0.6, 0.0], 4.0, [0.9, 0.5], *dy, PrimitiveKind::TaperedCapsule, "chitin");
        b.chain(&format!("leg_{t}"), ChainKind::Leg, vec![base, mid, tip]);
    }
    for (side, sgn) in [("l", 1.0f32), ("r", -1.0f32)] {
        let mut ids = Vec::new();
        let mut prev = head;
        for i in 0..3 {
            let id = b.bone(&format!("antenna_{side}_{i}"), Some(prev), if i == 0 { [3.0, sgn * 2.0, 2.0] } else { [3.0, 0.0, 0.0] }, [0.0, sgn * 0.3, 0.0], 3.5, [0.7, 0.5], sgn, PrimitiveKind::Tuft, "whisker");
            ids.push(id);
            prev = id;
        }
        b.chain(&format!("antenna_{side}"), ChainKind::Antenna, ids);
    }
    let flutter = p.gait == crate::species::Gait::Flutter;
    let wing_len = if flutter { 10.0 } else { 5.0 };
    let wing_rad = if flutter { [5.0, 2.5] } else { [2.4, 1.2] };
    for (side, sgn) in [("l", 1.0f32), ("r", -1.0f32)] {
        let mut ids = Vec::new();
        let mut prev = thorax;
        for i in 0..3 {
            let pos = if i == 0 { [0.0, sgn * 3.0, 4.0] } else { [wing_len * 0.5, 0.0, 0.0] };
            let id = b.bone(&format!("wing_{side}_{i}"), Some(prev), pos, [0.0, 0.2, sgn * 0.5], wing_len, wing_rad, sgn, PrimitiveKind::Feather, "feather");
            ids.push(id);
            prev = id;
        }
        b.chain(&format!("wing_{side}"), ChainKind::Wing, ids);
    }
    let anchors = Anchors { head, neck: thorax, chest: thorax, hip: abdomen, tail_last: None, paws: vec![], beak: None, wings: true };
    add_extras(b, p, &anchors);
}

fn build_jelly(b: &mut Builder, p: &SpeciesProfile) {
    let hs = p.head_size.clamp(0.8, 1.3);
    let head = b.bone("head", None, [0.0, 0.0, 0.0], [0.0, 0.0, 0.0], 20.0 * hs, [20.0 * hs, 22.0 * hs], 0.0, PrimitiveKind::Ellipsoid, "mantle");
    let core = b.bone("core", Some(head), [0.0, 0.0, -4.0], [0.0, 0.0, 0.0], 14.0 * hs, [12.0 * hs, 13.0 * hs], 0.0, PrimitiveKind::Ellipsoid, "mantle");
    b.chain("spine", ChainKind::Spine, vec![head, core]);
    let eye_l = b.bone("eye_l", Some(head), [4.0, 6.0, 3.0], [0.0, 0.0, 0.0], 2.5, [2.6, 2.6], 1.0, PrimitiveKind::Ellipsoid, "eye");
    let eye_r = b.bone("eye_r", Some(head), [4.0, -6.0, 3.0], [0.0, 0.0, 0.0], 2.5, [2.6, 2.6], -1.0, PrimitiveKind::Ellipsoid, "eye");
    let _ = (eye_l, eye_r);
    b.attach("bell_rim_l", head, PrimitiveKind::Blob, "mantle", [1.0, 1.0, 0.0, 0.0]);
    b.attach("bell_rim_r", head, PrimitiveKind::Blob, "mantle", [1.0, 1.0, 0.0, 0.0]);
    const TENTACLES: usize = 16;
    const SEGS: usize = 24;
    for t in 0..TENTACLES {
        let ang = t as f32 / TENTACLES as f32 * std::f32::consts::TAU;
        let (dx, dy) = (ang.cos(), ang.sin());
        let mut ids = Vec::new();
        let mut prev = head;
        for s in 0..SEGS {
            let first = s == 0;
            let pos = if first { [2.0, dx * 12.0, dy * 12.0 - 6.0] } else { [6.0, 0.0, 0.0] };
            let rot = if first { [0.0, 0.9, dx * 0.3] } else { [0.0, 0.06, 0.0] };
            let taper = (3.2 - (s as f32 / SEGS as f32) * 2.2).max(0.8);
            let id = b.bone(&format!("tentacle{t}_{s}"), Some(prev), pos, rot, 6.0, [taper, (taper * 0.9).max(0.7)], 0.0, PrimitiveKind::TaperedCapsule, "sucker");
            ids.push(id);
            if s > 0 {
                b.attach(&format!("bead_{t}_{s}"), id, PrimitiveKind::Sparkle, "sucker", [1.0, 1.0, 0.0, 0.0]);
            }
            prev = id;
        }
        b.chain(&format!("tentacle_{t}"), ChainKind::Tentacle, ids);
    }
    let anchors = Anchors { head, neck: core, chest: core, hip: core, tail_last: None, paws: vec![], beak: None, wings: false };
    add_extras(b, p, &anchors);
}

fn build_picture(b: &mut Builder, p: &SpeciesProfile) {
    let _ = p;
    let head = b.bone("head", None, [0.0, 0.0, 0.0], [0.0, 0.0, 0.0], 8.0, [10.0, 10.0], 0.0, PrimitiveKind::Blob, "fur");
    let mut ids = vec![head];
    let mut prev = head;
    for i in 1..=5 {
        let id = b.bone(&format!("body_{i}"), Some(prev), [7.0, 0.0, 0.0], [0.0, 0.0, 0.0], 7.0, [6.5, 6.0], 0.0, PrimitiveKind::Blob, "fur");
        ids.push(id);
        prev = id;
    }
    b.chain("spine", ChainKind::Spine, ids);
    b.bone("eye_l", Some(head), [2.0, 3.0, 3.0], [0.0, 0.0, 0.0], 2.0, [2.0, 2.0], 1.0, PrimitiveKind::Ellipsoid, "eye");
    b.bone("eye_r", Some(head), [2.0, -3.0, 3.0], [0.0, 0.0, 0.0], 2.0, [2.0, 2.0], -1.0, PrimitiveKind::Ellipsoid, "eye");
    b.attach("frame", head, PrimitiveKind::Plate, "white", [1.0, 1.0, 0.0, 0.0]);
}

fn motion_for(
    id: &'static str,
    plan: Plan,
    p: &SpeciesProfile,
) -> &'static MotionDef {
    let (base, sig): (Vec<GaitDef>, &'static [SignatureWeight]) = match plan {
        Plan::Quadruped | Plan::Biped => {
            let leg = p.leg_len.clamp(0.55, 1.7);
            let lift_s = p.leg_len.clamp(0.55, 1.15);
            (WALK_RUN_GAITS.iter().map(|g| GaitDef {
                stride: g.stride * leg,
                lift: g.lift * lift_s,
                ..*g
            }).collect(), &QUAD_SIGNATURE)
        }
        Plan::Bird => {
            let stride_s = p.leg_len.clamp(0.75, 1.05);
            let lift_s = p.leg_len.clamp(0.55, 0.85);
            (BIRD_GAITS.iter().map(|g| GaitDef {
                stride: g.stride * stride_s,
                lift: g.lift * lift_s,
                ..*g
            }).collect(), &BIRD_SIGNATURE)
        }
        Plan::Fish | Plan::Cetacean => (FISH_GAITS.to_vec(), &FISH_SIGNATURE),
        Plan::Serpent | Plan::Picture => (SERPENT_GAITS.to_vec(), &SERPENT_SIGNATURE),
        Plan::Arachnid => (ARACH_GAITS.to_vec(), &ARACH_SIGNATURE),
        Plan::Insect => (INSECT_GAITS.to_vec(), &INSECT_SIGNATURE),
        Plan::Jelly => (JELLY_GAITS.to_vec(), &JELLY_SIGNATURE),
    };
    let gaits: &'static [GaitDef] = Box::leak(base.into_boxed_slice());
    Box::leak(Box::new(MotionDef {
        name: id,
        gaits,
        signature: sig,
        reactions: &COMMON_REACTIONS,
        acts: &ALL_ACTS,
    }))
}

/// Builds the declarative kernel definition for any non-flagship species.
pub fn build_species(animal: Animal) -> SpeciesDef {
    let id = animal.raw_value();
    let profile = profile_for(animal);
    let plan = plan_for(animal, &profile);
    let mut b = Builder::new();
    match plan {
        Plan::Quadruped => build_quad(&mut b, &profile, false),
        Plan::Biped => build_quad(&mut b, &profile, true),
        Plan::Bird => build_bird(&mut b, &profile),
        Plan::Fish => build_fish(&mut b, &profile, false),
        Plan::Cetacean => build_fish(&mut b, &profile, true),
        Plan::Serpent => build_serpent(&mut b, &profile),
        Plan::Arachnid => build_arachnid(&mut b, &profile),
        Plan::Insect => build_insect(&mut b, &profile),
        Plan::Jelly => build_jelly(&mut b, &profile),
        Plan::Picture => build_picture(&mut b, &profile),
    }
    let (skeleton, morphology) = b.finish(id);
    SpeciesDef {
        animal,
        id,
        skeleton,
        morphology,
        motion: motion_for(id, plan, &profile),
    }
}

/// True when the definition carries a bone, chain or attachment corresponding
/// to the given species-profile extra. Used by `--contentcheck` to prove the
/// declarative definitions were generated from the profile, not stubbed.
pub fn extra_marker_present(def: &SpeciesDef, e: Extra) -> bool {
    use Extra::*;
    let bone = |p: &str| def.skeleton.bones.iter().any(|b| b.name == p);
    let bone_pre = |p: &str| def.skeleton.bones.iter().any(|b| b.name.starts_with(p));
    let attach_pre = |p: &str| def.morphology.attachments.iter().any(|a| a.name.starts_with(p));
    let chain = |k: ChainKind| def.skeleton.chains.iter().any(|c| c.kind == k);
    let named_chain = |k: ChainKind, n: &str| def.skeleton.chains.iter().any(|c| c.kind == k && c.name == n);
    match e {
        Trunk => chain(ChainKind::Trunk),
        Mane => chain(ChainKind::Mane),
        Whiskers => chain(ChainKind::Whisker),
        Beard => named_chain(ChainKind::Plume, "beard"),
        Crest => named_chain(ChainKind::Plume, "crest"),
        FanTail => named_chain(ChainKind::Plume, "fan_tail"),
        Lure => named_chain(ChainKind::Fin, "lure"),
        Horns => bone("horn_l") && bone("horn_r"),
        RhinoHorn => bone("horn"),
        Antlers => bone("antler_l_0") && bone("antler_r_0"),
        Tusks => bone("tusk_l") && bone("tusk_r"),
        Shell => bone("shell"),
        Hump => bone("hump"),
        Ridges => bone("ridge_0") && bone("ridge_2"),
        Stinger => bone("stinger"),
        ForkedTail => bone("tail_fork_l") && bone("tail_fork_r"),
        Claws => attach_pre("claw") || bone_pre("claw"),
        Wool => attach_pre("wool"),
        Ruff => attach_pre("ruff"),
        Pouches => attach_pre("pouch"),
        Webbed => attach_pre("web"),
        TwoToes => attach_pre("toe"),
        BigEars => attach_pre("ear_inner"),
        FlatBill | HookedBeak | HugeBill | BentBill | LongBeak => attach_pre("bill"),
        PointedWings => attach_pre("wing_tip") || def.skeleton.chains.iter().any(|c| c.kind == ChainKind::Wing && c.bones.len() >= 3),
        Upright => attach_pre("keel"),
        Limbless => !chain(ChainKind::Leg),
    }
}
