//! The kernel registry: declarative definitions for the flagship species.
//!
//! M1 registers two contrasting body plans (a quadruped and an eight-armed
//! cephalopod) to prove the skeleton/morphology/motion schema and run in
//! shadow mode against the legacy pipeline. Later milestones add the other
//! species rows.

use std::sync::OnceLock;

use crate::style::Animal;

use super::morphology::{
    validate_morphology, AttachDef, MorphologyDef, MorphologyStats, ParamDef, PartDef,
    PrimitiveKind,
};
use super::motion::{validate_motion, GaitDef, MotionDef, MotionStats, ReactionDef, SignatureWeight};
use super::skeleton::{validate_skeleton, BoneDef, ChainDef, ChainKind, SkeletonDef, SkeletonStats};

#[derive(Clone, Copy, Debug)]
pub struct SpeciesDef {
    pub animal: Animal,
    pub id: &'static str,
    pub skeleton: &'static SkeletonDef,
    pub morphology: &'static MorphologyDef,
    pub motion: &'static MotionDef,
}

const fn b(
    name: &'static str,
    parent: Option<usize>,
    rest_pos: [f32; 3],
    rest_rot: [f32; 3],
    length: f32,
    radius: [f32; 2],
) -> BoneDef {
    BoneDef {
        name,
        parent,
        rest_pos,
        rest_rot,
        length,
        radius,
        rot_limits: [-2.6, 2.6],
        offset_limits: [-24.0, 24.0],
        side: 0.0,
    }
}

const fn p(
    id: &'static str,
    bone: usize,
    kind: PrimitiveKind,
    material: &'static str,
) -> PartDef {
    PartDef {
        id,
        bone,
        kind,
        material,
        params: [1.0, 1.0, 0.0, 0.0, 0.0, 0.0],
    }
}

const fn g(name: &'static str, min: f32, max: f32, default: f32) -> ParamDef {
    ParamDef {
        name,
        min,
        max,
        default,
    }
}

// MARK: - Cat (quadruped flagship, 24 bones / 144 DOF)

const DOWN: [f32; 3] = [0.0, 1.5707963, 0.0];

const CAT_BONES: [BoneDef; 24] = [
    b("hip", None, [0.0, 0.0, 0.0], [0.0, 0.0, 0.0], 12.0, [13.0, 14.5]),
    b("chest", Some(0), [28.0, 0.0, 1.0], [0.0, 0.0, 0.0], 12.0, [12.0, 13.5]),
    b("neck", Some(1), [6.0, 0.0, 12.0], [0.0, 0.0, 0.0], 6.0, [6.0, 7.0]),
    b("head", Some(2), [6.0, 0.0, 12.0], [0.0, 0.0, 0.0], 6.0, [14.0, 15.5]),
    b("ear_l", Some(3), [0.0, 6.0, 12.0], [0.0, 0.0, 0.3], 8.0, [3.0, 1.2]),
    b("ear_r", Some(3), [0.0, -6.0, 12.0], [0.0, 0.0, -0.3], 8.0, [3.0, 1.2]),
    b("leg_fl_upper", Some(1), [0.0, 6.0, -3.0], [0.0, 2.3707963, 0.0], 14.0, [4.5, 3.8]),
    b("leg_fl_lower", Some(6), [14.0, 0.0, 0.0], [0.0, -1.6, 0.0], 14.0, [3.6, 3.0]),
    b("paw_fl", Some(7), [14.0, 0.0, 0.0], [0.0, -0.77, 0.0], 4.0, [3.0, 2.6]),
    b("leg_fr_upper", Some(1), [0.0, -6.0, -3.0], [0.0, 2.3707963, 0.0], 14.0, [4.5, 3.8]),
    b("leg_fr_lower", Some(9), [14.0, 0.0, 0.0], [0.0, -1.6, 0.0], 14.0, [3.6, 3.0]),
    b("paw_fr", Some(10), [14.0, 0.0, 0.0], [0.0, -0.77, 0.0], 4.0, [3.0, 2.6]),
    b("leg_hl_upper", Some(0), [-1.0, 7.0, -3.0], [0.0, 2.3707963, 0.0], 14.0, [4.8, 4.0]),
    b("leg_hl_lower", Some(12), [14.0, 0.0, 0.0], [0.0, -1.6, 0.0], 14.0, [3.8, 3.2]),
    b("paw_hl", Some(13), [14.0, 0.0, 0.0], [0.0, -0.77, 0.0], 4.0, [3.2, 2.8]),
    b("leg_hr_upper", Some(0), [-1.0, -7.0, -3.0], [0.0, 2.3707963, 0.0], 14.0, [4.8, 4.0]),
    b("leg_hr_lower", Some(15), [14.0, 0.0, 0.0], [0.0, -1.6, 0.0], 14.0, [3.8, 3.2]),
    b("paw_hr", Some(16), [14.0, 0.0, 0.0], [0.0, -0.77, 0.0], 4.0, [3.2, 2.8]),
    b("tail_1", Some(0), [6.0, 0.0, -26.0], [0.0, -2.1, 0.0], 8.0, [4.0, 3.8]),
    b("tail_2", Some(18), [8.0, 0.0, 0.0], [0.0, 0.30, 0.0], 8.0, [3.8, 3.5]),
    b("tail_3", Some(19), [8.0, 0.0, 0.0], [0.0, 0.28, 0.0], 8.0, [3.5, 3.2]),
    b("tail_4", Some(20), [8.0, 0.0, 0.0], [0.0, 0.26, 0.0], 8.0, [3.2, 2.9]),
    b("tail_5", Some(21), [8.0, 0.0, 0.0], [0.0, 0.24, 0.0], 8.0, [2.9, 2.6]),
    b("tail_6", Some(22), [8.0, 0.0, 0.0], [0.0, 0.22, 0.0], 8.0, [2.6, 2.3]),
];

const CAT_CHAINS: [ChainDef; 8] = [
    ChainDef { name: "spine", kind: ChainKind::Spine, bones: &[0, 1, 2, 3] },
    ChainDef { name: "ear_l", kind: ChainKind::Ear, bones: &[4] },
    ChainDef { name: "ear_r", kind: ChainKind::Ear, bones: &[5] },
    ChainDef { name: "leg_fl", kind: ChainKind::Leg, bones: &[6, 7, 8] },
    ChainDef { name: "leg_fr", kind: ChainKind::Leg, bones: &[9, 10, 11] },
    ChainDef { name: "leg_hl", kind: ChainKind::Leg, bones: &[12, 13, 14] },
    ChainDef { name: "leg_hr", kind: ChainKind::Leg, bones: &[15, 16, 17] },
    ChainDef { name: "tail", kind: ChainKind::Tail, bones: &[18, 19, 20, 21, 22, 23] },
];

const CAT_SKELETON: SkeletonDef = SkeletonDef {
    name: "cat",
    bones: &CAT_BONES,
    chains: &CAT_CHAINS,
};

const CAT_PARTS: [PartDef; 23] = [
    p("body", 1, PrimitiveKind::Capsule, "fur"),
    p("neck", 2, PrimitiveKind::Capsule, "fur"),
    p("head", 3, PrimitiveKind::Capsule, "fur"),
    p("ear_l", 4, PrimitiveKind::Capsule, "fur"),
    p("ear_r", 5, PrimitiveKind::Capsule, "fur"),
    p("leg_fl_upper", 6, PrimitiveKind::Capsule, "fur"),
    p("leg_fl_lower", 7, PrimitiveKind::Capsule, "fur"),
    p("paw_fl", 8, PrimitiveKind::Capsule, "white"),
    p("leg_fr_upper", 9, PrimitiveKind::Capsule, "fur"),
    p("leg_fr_lower", 10, PrimitiveKind::Capsule, "fur"),
    p("paw_fr", 11, PrimitiveKind::Capsule, "white"),
    p("leg_hl_upper", 12, PrimitiveKind::Capsule, "fur"),
    p("leg_hl_lower", 13, PrimitiveKind::Capsule, "fur"),
    p("paw_hl", 14, PrimitiveKind::Capsule, "white"),
    p("leg_hr_upper", 15, PrimitiveKind::Capsule, "fur"),
    p("leg_hr_lower", 16, PrimitiveKind::Capsule, "fur"),
    p("paw_hr", 17, PrimitiveKind::Capsule, "white"),
    p("tail_1", 18, PrimitiveKind::Capsule, "fur"),
    p("tail_2", 19, PrimitiveKind::Capsule, "fur"),
    p("tail_3", 20, PrimitiveKind::Capsule, "fur"),
    p("tail_4", 21, PrimitiveKind::Capsule, "fur"),
    p("tail_5", 22, PrimitiveKind::Capsule, "fur"),
    p("tail_6", 23, PrimitiveKind::Capsule, "fur"),
];

const CAT_ATTACHMENTS: [AttachDef; 3] = [
    AttachDef {
        name: "whiskers_l",
        bone: 3,
        kind: PrimitiveKind::Tuft,
        material: "whisker",
        params: [1.0, 0.3, 0.0, 0.0],
    },
    AttachDef {
        name: "whiskers_r",
        bone: 3,
        kind: PrimitiveKind::Tuft,
        material: "whisker",
        params: [-1.0, 0.3, 0.0, 0.0],
    },
    AttachDef {
        name: "tail_tip",
        bone: 23,
        kind: PrimitiveKind::Tuft,
        material: "fur",
        params: [1.0, 1.0, 0.0, 0.0],
    },
];

const CAT_GENOME: [ParamDef; 12] = [
    g("head_scale", 0.7, 1.4, 1.0),
    g("ear_scale", 0.5, 1.8, 1.0),
    g("tail_length", 0.5, 1.6, 1.0),
    g("leg_length", 0.6, 1.5, 1.0),
    g("body_length", 0.7, 1.5, 1.0),
    g("chub", 0.7, 1.6, 1.0),
    g("tail_fluff", 0.0, 3.0, 1.0),
    g("paw_size", 0.6, 1.4, 1.0),
    g("neck_length", 0.6, 1.6, 1.0),
    g("eye_size", 0.6, 1.4, 1.0),
    g("fur_detail", 0.0, 1.0, 0.5),
    g("ear_tilt", -0.4, 0.4, 0.0),
];

const CAT_MORPHOLOGY: MorphologyDef = MorphologyDef {
    name: "cat",
    parts: &CAT_PARTS,
    attachments: &CAT_ATTACHMENTS,
    genome: &CAT_GENOME,
};

const ALL_ACTS: [&str; 21] = [
    "idle",
    "walk",
    "run",
    "sit",
    "loading",
    "lieDown",
    "sleep",
    "wake",
    "leftPaw",
    "rightPaw",
    "bothPaws",
    "drag",
    "fall",
    "purr",
    "stretch",
    "meow",
    "roll",
    "scrollStretch",
    "dig",
    "shakeGently",
    "shakeHard",
];

const CAT_GAITS: [GaitDef; 2] = [
    GaitDef { name: "walk", duty: 0.55, stride: 40.0, lift: 8.0, pair_phase: 0.08 },
    GaitDef { name: "run", duty: 0.38, stride: 72.0, lift: 10.0, pair_phase: 0.5 },
];

const CAT_SIGNATURE: [SignatureWeight; 4] = [
    SignatureWeight { name: "ear_twitch", value: 0.3 },
    SignatureWeight { name: "tail_sway", value: 0.32 },
    SignatureWeight { name: "head_bob", value: 0.9 },
    SignatureWeight { name: "tail_drag", value: 0.12 },
];

const CAT_REACTIONS: [ReactionDef; 4] = [
    ReactionDef { name: "paw_tap", trigger: "click", duration: 0.42, strength: 1.0 },
    ReactionDef { name: "stretch", trigger: "scroll", duration: 0.8, strength: 0.9 },
    ReactionDef { name: "pounce", trigger: "toy", duration: 0.65, strength: 1.1 },
    ReactionDef { name: "perch_look", trigger: "ledge", duration: 1.2, strength: 0.7 },
];

const CAT_MOTION: MotionDef = MotionDef {
    name: "cat",
    gaits: &CAT_GAITS,
    signature: &CAT_SIGNATURE,
    reactions: &CAT_REACTIONS,
    acts: &ALL_ACTS,
};

// MARK: - Octopus (eight-armed flagship, 101 bones / 606 DOF)

const OCT_ARM_COUNT: usize = 8;
const OCT_ARM_SEGMENTS: usize = 12;
const OCT_ARM_BASE: usize = 5;
const OCT_BONE_COUNT: usize = OCT_ARM_BASE + OCT_ARM_COUNT * OCT_ARM_SEGMENTS;

const OCT_RING: [(f32, f32); 8] = [
    (1.0, 0.0),
    (0.7071, 0.7071),
    (0.0, 1.0),
    (-0.7071, 0.7071),
    (-1.0, 0.0),
    (-0.7071, -0.7071),
    (0.0, -1.0),
    (0.7071, -0.7071),
];

const OCT_ARM_NAMES: [&str; 96] = [
    "arm0_0", "arm0_1", "arm0_2", "arm0_3", "arm0_4", "arm0_5", "arm0_6", "arm0_7", "arm0_8", "arm0_9", "arm0_10", "arm0_11",
    "arm1_0", "arm1_1", "arm1_2", "arm1_3", "arm1_4", "arm1_5", "arm1_6", "arm1_7", "arm1_8", "arm1_9", "arm1_10", "arm1_11",
    "arm2_0", "arm2_1", "arm2_2", "arm2_3", "arm2_4", "arm2_5", "arm2_6", "arm2_7", "arm2_8", "arm2_9", "arm2_10", "arm2_11",
    "arm3_0", "arm3_1", "arm3_2", "arm3_3", "arm3_4", "arm3_5", "arm3_6", "arm3_7", "arm3_8", "arm3_9", "arm3_10", "arm3_11",
    "arm4_0", "arm4_1", "arm4_2", "arm4_3", "arm4_4", "arm4_5", "arm4_6", "arm4_7", "arm4_8", "arm4_9", "arm4_10", "arm4_11",
    "arm5_0", "arm5_1", "arm5_2", "arm5_3", "arm5_4", "arm5_5", "arm5_6", "arm5_7", "arm5_8", "arm5_9", "arm5_10", "arm5_11",
    "arm6_0", "arm6_1", "arm6_2", "arm6_3", "arm6_4", "arm6_5", "arm6_6", "arm6_7", "arm6_8", "arm6_9", "arm6_10", "arm6_11",
    "arm7_0", "arm7_1", "arm7_2", "arm7_3", "arm7_4", "arm7_5", "arm7_6", "arm7_7", "arm7_8", "arm7_9", "arm7_10", "arm7_11",
];

const fn build_octopus_bones() -> [BoneDef; OCT_BONE_COUNT] {
    let mut out = [BoneDef::zero(); OCT_BONE_COUNT];
    out[0] = b("mantle", None, [0.0, 0.0, 0.0], [0.0, 0.0, 0.0], 18.0, [15.0, 17.0]);
    out[1] = b("head", Some(0), [14.0, 0.0, 4.0], [0.0, 0.0, 0.0], 10.0, [12.0, 13.0]);
    out[2] = b("eye_l", Some(1), [4.0, 8.0, 4.3], [0.0, 0.0, 0.0], 3.0, [3.5, 3.5]);
    out[3] = b("eye_r", Some(1), [4.0, -8.0, 4.3], [0.0, 0.0, 0.0], 3.0, [3.5, 3.5]);
    out[4] = b("beak", Some(1), [8.0, 0.0, -6.0], [0.0, 0.0, 0.0], 4.0, [3.0, 1.5]);
    let mut t = 0usize;
    while t < OCT_ARM_COUNT {
        let (dx, dy) = OCT_RING[t];
        let mut seg = 0usize;
        while seg < OCT_ARM_SEGMENTS {
            let idx = OCT_ARM_BASE + t * OCT_ARM_SEGMENTS + seg;
            let is_base = seg == 0;
            let parent = if is_base { Some(1) } else { Some(idx - 1) };
            let rest_pos = if is_base {
                [2.0, dx * 10.0, dy * 10.0 - 5.0]
            } else {
                [6.0, 0.0, 0.0]
            };
            let rest_rot = if is_base {
                [0.0, 0.9, dx * 0.3]
            } else {
                [0.0, 0.08, 0.0]
            };
            out[idx] = b(
                OCT_ARM_NAMES[t * OCT_ARM_SEGMENTS + seg],
                parent,
                rest_pos,
                rest_rot,
                6.0,
                [3.2 - seg as f32 * 0.22, 3.0 - seg as f32 * 0.22],
            );
            seg += 1;
        }
        t += 1;
    }
    out
}

static OCTOPUS_BONES: [BoneDef; OCT_BONE_COUNT] = build_octopus_bones();

const OCT_ARM_0_BONES: [usize; 12] = [5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16];
const OCT_ARM_1_BONES: [usize; 12] = [17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28];
const OCT_ARM_2_BONES: [usize; 12] = [29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40];
const OCT_ARM_3_BONES: [usize; 12] = [41, 42, 43, 44, 45, 46, 47, 48, 49, 50, 51, 52];
const OCT_ARM_4_BONES: [usize; 12] = [53, 54, 55, 56, 57, 58, 59, 60, 61, 62, 63, 64];
const OCT_ARM_5_BONES: [usize; 12] = [65, 66, 67, 68, 69, 70, 71, 72, 73, 74, 75, 76];
const OCT_ARM_6_BONES: [usize; 12] = [77, 78, 79, 80, 81, 82, 83, 84, 85, 86, 87, 88];
const OCT_ARM_7_BONES: [usize; 12] = [89, 90, 91, 92, 93, 94, 95, 96, 97, 98, 99, 100];

const OCTOPUS_CHAINS: [ChainDef; 9] = [
    ChainDef { name: "core", kind: ChainKind::Spine, bones: &[0, 1] },
    ChainDef { name: "arm_0", kind: ChainKind::Tentacle, bones: &OCT_ARM_0_BONES },
    ChainDef { name: "arm_1", kind: ChainKind::Tentacle, bones: &OCT_ARM_1_BONES },
    ChainDef { name: "arm_2", kind: ChainKind::Tentacle, bones: &OCT_ARM_2_BONES },
    ChainDef { name: "arm_3", kind: ChainKind::Tentacle, bones: &OCT_ARM_3_BONES },
    ChainDef { name: "arm_4", kind: ChainKind::Tentacle, bones: &OCT_ARM_4_BONES },
    ChainDef { name: "arm_5", kind: ChainKind::Tentacle, bones: &OCT_ARM_5_BONES },
    ChainDef { name: "arm_6", kind: ChainKind::Tentacle, bones: &OCT_ARM_6_BONES },
    ChainDef { name: "arm_7", kind: ChainKind::Tentacle, bones: &OCT_ARM_7_BONES },
];

const OCTOPUS_SKELETON: SkeletonDef = SkeletonDef {
    name: "octopus",
    bones: &OCTOPUS_BONES,
    chains: &OCTOPUS_CHAINS,
};

const OCT_PART_COUNT: usize = 5 + OCT_ARM_COUNT * OCT_ARM_SEGMENTS;

const OCT_ARM_PART_IDS: [&str; 96] = [
    "arm0_seg0", "arm0_seg1", "arm0_seg2", "arm0_seg3", "arm0_seg4", "arm0_seg5", "arm0_seg6", "arm0_seg7", "arm0_seg8", "arm0_seg9", "arm0_seg10", "arm0_seg11",
    "arm1_seg0", "arm1_seg1", "arm1_seg2", "arm1_seg3", "arm1_seg4", "arm1_seg5", "arm1_seg6", "arm1_seg7", "arm1_seg8", "arm1_seg9", "arm1_seg10", "arm1_seg11",
    "arm2_seg0", "arm2_seg1", "arm2_seg2", "arm2_seg3", "arm2_seg4", "arm2_seg5", "arm2_seg6", "arm2_seg7", "arm2_seg8", "arm2_seg9", "arm2_seg10", "arm2_seg11",
    "arm3_seg0", "arm3_seg1", "arm3_seg2", "arm3_seg3", "arm3_seg4", "arm3_seg5", "arm3_seg6", "arm3_seg7", "arm3_seg8", "arm3_seg9", "arm3_seg10", "arm3_seg11",
    "arm4_seg0", "arm4_seg1", "arm4_seg2", "arm4_seg3", "arm4_seg4", "arm4_seg5", "arm4_seg6", "arm4_seg7", "arm4_seg8", "arm4_seg9", "arm4_seg10", "arm4_seg11",
    "arm5_seg0", "arm5_seg1", "arm5_seg2", "arm5_seg3", "arm5_seg4", "arm5_seg5", "arm5_seg6", "arm5_seg7", "arm5_seg8", "arm5_seg9", "arm5_seg10", "arm5_seg11",
    "arm6_seg0", "arm6_seg1", "arm6_seg2", "arm6_seg3", "arm6_seg4", "arm6_seg5", "arm6_seg6", "arm6_seg7", "arm6_seg8", "arm6_seg9", "arm6_seg10", "arm6_seg11",
    "arm7_seg0", "arm7_seg1", "arm7_seg2", "arm7_seg3", "arm7_seg4", "arm7_seg5", "arm7_seg6", "arm7_seg7", "arm7_seg8", "arm7_seg9", "arm7_seg10", "arm7_seg11",
];

const fn build_octopus_parts() -> [PartDef; OCT_PART_COUNT] {
    let mut out = [p("", 0, PrimitiveKind::Capsule, "fur"); OCT_PART_COUNT];
    out[0] = p("mantle", 0, PrimitiveKind::Ellipsoid, "mantle");
    out[1] = p("head", 1, PrimitiveKind::Ellipsoid, "mantle");
    out[2] = p("eye_l", 2, PrimitiveKind::Ellipsoid, "eye");
    out[3] = p("eye_r", 3, PrimitiveKind::Ellipsoid, "eye");
    out[4] = p("beak", 4, PrimitiveKind::Capsule, "beak");
    let mut i = 5usize;
    while i < OCT_PART_COUNT {
        out[i] = p(OCT_ARM_PART_IDS[i - 5], i, PrimitiveKind::Capsule, "mantle");
        i += 1;
    }
    out
}

static OCTOPUS_PARTS: [PartDef; OCT_PART_COUNT] = build_octopus_parts();

const OCTOPUS_ATTACHMENTS: [AttachDef; 8] = [
    AttachDef { name: "arm_tip_0", bone: 16, kind: PrimitiveKind::Tuft, material: "sucker", params: [1.0, 1.0, 0.0, 0.0] },
    AttachDef { name: "arm_tip_1", bone: 28, kind: PrimitiveKind::Tuft, material: "sucker", params: [1.0, 1.0, 0.0, 0.0] },
    AttachDef { name: "arm_tip_2", bone: 40, kind: PrimitiveKind::Tuft, material: "sucker", params: [1.0, 1.0, 0.0, 0.0] },
    AttachDef { name: "arm_tip_3", bone: 52, kind: PrimitiveKind::Tuft, material: "sucker", params: [1.0, 1.0, 0.0, 0.0] },
    AttachDef { name: "arm_tip_4", bone: 64, kind: PrimitiveKind::Tuft, material: "sucker", params: [1.0, 1.0, 0.0, 0.0] },
    AttachDef { name: "arm_tip_5", bone: 76, kind: PrimitiveKind::Tuft, material: "sucker", params: [1.0, 1.0, 0.0, 0.0] },
    AttachDef { name: "arm_tip_6", bone: 88, kind: PrimitiveKind::Tuft, material: "sucker", params: [1.0, 1.0, 0.0, 0.0] },
    AttachDef { name: "arm_tip_7", bone: 100, kind: PrimitiveKind::Tuft, material: "sucker", params: [1.0, 1.0, 0.0, 0.0] },
];

const OCTOPUS_GENOME: [ParamDef; 10] = [
    g("mantle_size", 0.7, 1.5, 1.0),
    g("arm_length", 0.5, 1.6, 1.0),
    g("arm_curl", 0.0, 1.0, 0.4),
    g("arm_spread", 0.0, 1.0, 0.6),
    g("head_size", 0.7, 1.4, 1.0),
    g("eye_size", 0.7, 1.5, 1.0),
    g("beak_size", 0.6, 1.4, 1.0),
    g("skin_wobble", 0.0, 1.0, 0.5),
    g("web_depth", 0.0, 1.0, 0.3),
    g("arm_taper", 0.2, 1.0, 0.6),
];

const OCTOPUS_MORPHOLOGY: MorphologyDef = MorphologyDef {
    name: "octopus",
    parts: &OCTOPUS_PARTS,
    attachments: &OCTOPUS_ATTACHMENTS,
    genome: &OCTOPUS_GENOME,
};

const OCTOPUS_GAITS: [GaitDef; 2] = [
    GaitDef { name: "crawl", duty: 0.65, stride: 26.0, lift: 4.0, pair_phase: 0.125 },
    GaitDef { name: "jet", duty: 0.5, stride: 56.0, lift: 3.0, pair_phase: 0.5 },
];

const OCTOPUS_SIGNATURE: [SignatureWeight; 4] = [
    SignatureWeight { name: "arm_travel_wave", value: 0.5 },
    SignatureWeight { name: "mantle_pulse", value: 0.22 },
    SignatureWeight { name: "arm_tip_curl", value: 0.4 },
    SignatureWeight { name: "jet_squash", value: 0.2 },
];

const OCTOPUS_REACTIONS: [ReactionDef; 4] = [
    ReactionDef { name: "arm_grab", trigger: "toy", duration: 0.7, strength: 1.0 },
    ReactionDef { name: "ink_puff", trigger: "click", duration: 0.5, strength: 0.8 },
    ReactionDef { name: "color_flash", trigger: "scroll", duration: 0.6, strength: 0.6 },
    ReactionDef { name: "perch_wrap", trigger: "ledge", duration: 1.0, strength: 0.7 },
];

const OCTOPUS_MOTION: MotionDef = MotionDef {
    name: "octopus",
    gaits: &OCTOPUS_GAITS,
    signature: &OCTOPUS_SIGNATURE,
    reactions: &OCTOPUS_REACTIONS,
    acts: &ALL_ACTS,
};


// MARK: - Shared builders and additional archetypes (M2 migration)

const QUAD_NAMES: [&str; 24] = [
    "hip", "chest", "neck", "head", "ear_l", "ear_r",
    "leg_fl_upper", "leg_fl_lower", "paw_fl", "leg_fr_upper", "leg_fr_lower", "paw_fr",
    "leg_hl_upper", "leg_hl_lower", "paw_hl", "leg_hr_upper", "leg_hr_lower", "paw_hr",
    "tail_1", "tail_2", "tail_3", "tail_4", "tail_5", "tail_6",
];

const fn parts_from_names<const N: usize>(
    names: &'static [&'static str; N],
    kind: PrimitiveKind,
    material: &'static str,
) -> [PartDef; N] {
    let mut out = [p("", 0, kind, material); N];
    let mut i = 0usize;
    while i < N {
        out[i] = p(names[i], i, kind, material);
        i += 1;
    }
    out
}

const fn scale_quadruped(
    leg: f32,
    neck: f32,
    tail: f32,
    ear: f32,
    body: f32,
) -> [BoneDef; 24] {
    let mut o = CAT_BONES;
    o[1].rest_pos[0] = 28.0 * body;
    o[2].rest_pos = [6.0 * body, 0.0, 12.0 * neck];
    o[3].rest_pos = [6.0 * body, 0.0, 12.0 * neck];
    o[4].rest_pos = [0.0, 6.0 * ear, 12.0 * neck];
    o[4].length = 8.0 * ear;
    o[5].rest_pos = [0.0, -6.0 * ear, 12.0 * neck];
    o[5].length = 8.0 * ear;
    let mut i = 6usize;
    while i <= 17 {
        let mod3 = (i - 6) % 3;
        match mod3 {
            0 => o[i].length = 14.0 * leg,
            1 => {
                o[i].rest_pos[0] = 14.0 * leg;
                o[i].length = 14.0 * leg;
            }
            _ => {
                o[i].rest_pos[0] = 14.0 * leg;
                o[i].length = 4.0;
            }
        }
        i += 1;
    }
    let mut t = 18usize;
    while t <= 23 {
        o[t].length = 8.0 * tail;
        t += 1;
    }
    o
}

static QUAD_PARTS: [PartDef; 24] =
    parts_from_names(&QUAD_NAMES, PrimitiveKind::Capsule, "fur");

const SMALL_GENOME: [ParamDef; 8] = [
    g("body_scale", 0.7, 1.5, 1.0),
    g("head_scale", 0.7, 1.4, 1.0),
    g("limb_length", 0.6, 1.6, 1.0),
    g("tail_length", 0.5, 1.6, 1.0),
    g("limb_width", 0.6, 1.5, 1.0),
    g("eye_size", 0.6, 1.5, 1.0),
    g("pattern_scale", 0.5, 2.0, 1.0),
    g("detail_amount", 0.0, 1.0, 0.5),
];

const COMMON_REACTIONS: [ReactionDef; 4] = [
    ReactionDef { name: "tap", trigger: "click", duration: 0.42, strength: 1.0 },
    ReactionDef { name: "stretch", trigger: "scroll", duration: 0.8, strength: 0.9 },
    ReactionDef { name: "pounce", trigger: "toy", duration: 0.65, strength: 1.1 },
    ReactionDef { name: "perch", trigger: "ledge", duration: 1.2, strength: 0.7 },
];

const QUAD_GAITS: [GaitDef; 2] = [
    GaitDef { name: "walk", duty: 0.55, stride: 40.0, lift: 8.0, pair_phase: 0.5 },
    GaitDef { name: "run", duty: 0.38, stride: 72.0, lift: 10.0, pair_phase: 0.5 },
];

const QUAD_SIGNATURE: [SignatureWeight; 4] = [
    SignatureWeight { name: "ear_twitch", value: 0.3 },
    SignatureWeight { name: "tail_sway", value: 0.32 },
    SignatureWeight { name: "head_bob", value: 0.9 },
    SignatureWeight { name: "tail_drag", value: 0.12 },
];

// Tiger (catalog quadruped)
static TIGER_BONES: [BoneDef; 24] = scale_quadruped(1.15, 1.0, 1.3, 0.95, 1.25);
const TIGER_SKELETON: SkeletonDef = SkeletonDef {
    name: "tiger",
    bones: &TIGER_BONES,
    chains: &CAT_CHAINS,
};
const TIGER_MORPHOLOGY: MorphologyDef = MorphologyDef {
    name: "tiger",
    parts: &QUAD_PARTS,
    attachments: &[],
    genome: &CAT_GENOME,
};
const TIGER_MOTION: MotionDef = MotionDef {
    name: "tiger",
    gaits: &QUAD_GAITS,
    signature: &QUAD_SIGNATURE,
    reactions: &COMMON_REACTIONS,
    acts: &ALL_ACTS,
};

// Rabbit (catalog quadruped; long ears, compact body)
static RABBIT_BONES: [BoneDef; 24] = scale_quadruped(0.9, 1.05, 0.5, 1.8, 0.85);
const RABBIT_SKELETON: SkeletonDef = SkeletonDef {
    name: "rabbit",
    bones: &RABBIT_BONES,
    chains: &CAT_CHAINS,
};
const RABBIT_MORPHOLOGY: MorphologyDef = MorphologyDef {
    name: "rabbit",
    parts: &QUAD_PARTS,
    attachments: &[],
    genome: &CAT_GENOME,
};
const RABBIT_MOTION: MotionDef = MotionDef {
    name: "rabbit",
    gaits: &QUAD_GAITS,
    signature: &QUAD_SIGNATURE,
    reactions: &COMMON_REACTIONS,
    acts: &ALL_ACTS,
};

// Goose (bird, biped)
const BIRD_NAMES: [&str; 18] = [
    "body", "neck_1", "neck_2", "neck_3", "head", "beak",
    "wing_l_1", "wing_l_2", "wing_r_1", "wing_r_2", "tail",
    "leg_hl_upper", "leg_hl_lower", "paw_hl",
    "leg_hr_upper", "leg_hr_lower", "paw_hr", "crest",
];

const fn build_bird_bones() -> [BoneDef; 18] {
    let mut o = [BoneDef::zero(); 18];
    o[0] = b("body", None, [0.0, 0.0, 0.0], [0.0, 0.0, 0.0], 16.0, [10.0, 11.0]);
    o[1] = b("neck_1", Some(0), [8.0, 0.0, 10.0], [0.0, 0.6, 0.0], 8.0, [4.0, 4.5]);
    o[2] = b("neck_2", Some(1), [8.0, 0.0, 0.0], [0.0, 0.3, 0.0], 8.0, [3.5, 4.0]);
    o[3] = b("neck_3", Some(2), [8.0, 0.0, 0.0], [0.0, 0.3, 0.0], 6.0, [3.0, 3.5]);
    o[4] = b("head", Some(3), [6.0, 0.0, 0.0], [0.0, -0.8, 0.0], 5.0, [6.0, 6.0]);
    o[5] = b("beak", Some(4), [5.0, 0.0, 0.0], [0.0, 0.1, 0.0], 6.0, [2.5, 0.8]);
    o[6] = b("wing_l_1", Some(0), [2.0, 8.0, 6.0], [0.0, 0.3, 0.8], 8.0, [2.5, 2.0]);
    o[7] = b("wing_l_2", Some(6), [8.0, 0.0, 0.0], [0.0, 0.2, 0.0], 8.0, [2.0, 1.0]);
    o[8] = b("wing_r_1", Some(0), [2.0, -8.0, 6.0], [0.0, 0.3, -0.8], 8.0, [2.5, 2.0]);
    o[9] = b("wing_r_2", Some(8), [8.0, 0.0, 0.0], [0.0, 0.2, 0.0], 8.0, [2.0, 1.0]);
    o[10] = b("tail", Some(0), [-12.0, 0.0, 2.0], [0.0, -0.5, 0.0], 8.0, [3.0, 1.2]);
    o[11] = b("leg_hl_upper", Some(0), [0.0, 4.0, -4.0], [0.0, 2.3707963, 0.0], 10.0, [3.0, 2.4]);
    o[12] = b("leg_hl_lower", Some(11), [10.0, 0.0, 0.0], [0.0, -1.6, 0.0], 10.0, [2.2, 1.6]);
    o[13] = b("paw_hl", Some(12), [10.0, 0.0, 0.0], [0.0, -0.77, 0.0], 4.0, [1.6, 1.4]);
    o[14] = b("leg_hr_upper", Some(0), [0.0, -4.0, -4.0], [0.0, 2.3707963, 0.0], 10.0, [3.0, 2.4]);
    o[15] = b("leg_hr_lower", Some(14), [10.0, 0.0, 0.0], [0.0, -1.6, 0.0], 10.0, [2.2, 1.6]);
    o[16] = b("paw_hr", Some(15), [10.0, 0.0, 0.0], [0.0, -0.77, 0.0], 4.0, [1.6, 1.4]);
    o[17] = b("crest", Some(4), [0.0, 0.0, 5.0], [0.0, 0.4, 0.0], 4.0, [2.0, 0.8]);
    o
}

static GOOSE_BONES: [BoneDef; 18] = build_bird_bones();
const GOOSE_CHAINS: [ChainDef; 8] = [
    ChainDef { name: "spine", kind: ChainKind::Spine, bones: &[0, 1, 2, 3, 4] },
    ChainDef { name: "beak", kind: ChainKind::Accessory, bones: &[5] },
    ChainDef { name: "wing_l", kind: ChainKind::Wing, bones: &[6, 7] },
    ChainDef { name: "wing_r", kind: ChainKind::Wing, bones: &[8, 9] },
    ChainDef { name: "tail", kind: ChainKind::Tail, bones: &[10] },
    ChainDef { name: "leg_hl", kind: ChainKind::Leg, bones: &[11, 12, 13] },
    ChainDef { name: "leg_hr", kind: ChainKind::Leg, bones: &[14, 15, 16] },
    ChainDef { name: "crest", kind: ChainKind::Accessory, bones: &[17] },
];
const GOOSE_SKELETON: SkeletonDef = SkeletonDef {
    name: "goose",
    bones: &GOOSE_BONES,
    chains: &GOOSE_CHAINS,
};
static GOOSE_PARTS: [PartDef; 18] =
    parts_from_names(&BIRD_NAMES, PrimitiveKind::Capsule, "feather");
const GOOSE_MORPHOLOGY: MorphologyDef = MorphologyDef {
    name: "goose",
    parts: &GOOSE_PARTS,
    attachments: &[],
    genome: &SMALL_GENOME,
};
const GOOSE_GAITS: [GaitDef; 2] = [
    GaitDef { name: "walk", duty: 0.45, stride: 34.0, lift: 8.0, pair_phase: 0.5 },
    GaitDef { name: "run", duty: 0.35, stride: 66.0, lift: 10.0, pair_phase: 0.5 },
];
const BIRD_SIGNATURE: [SignatureWeight; 4] = [
    SignatureWeight { name: "wing_beat", value: 0.35 },
    SignatureWeight { name: "head_bob", value: 0.9 },
    SignatureWeight { name: "tail_sway", value: 0.3 },
    SignatureWeight { name: "neck_sway", value: 0.45 },
];
const GOOSE_MOTION: MotionDef = MotionDef {
    name: "goose",
    gaits: &GOOSE_GAITS,
    signature: &BIRD_SIGNATURE,
    reactions: &COMMON_REACTIONS,
    acts: &ALL_ACTS,
};

// Koi (fish, aquatic undulation)
const KOI_NAMES: [&str; 12] = [
    "head", "spine_1", "spine_2", "spine_3", "spine_4", "tail_fin",
    "dorsal_1", "dorsal_2", "pectoral_l", "pectoral_r", "eye_l", "eye_r",
];

const fn build_koi_bones() -> [BoneDef; 12] {
    let mut o = [BoneDef::zero(); 12];
    o[0] = b("head", None, [0.0, 0.0, 0.0], [0.0, 0.0, 0.0], 8.0, [8.0, 8.0]);
    o[1] = b("spine_1", Some(0), [-6.0, 0.0, 0.0], [0.0, 0.0, 0.0], 8.0, [9.0, 10.0]);
    o[2] = b("spine_2", Some(1), [-8.0, 0.0, 0.0], [0.0, 0.0, 0.0], 8.0, [8.0, 9.0]);
    o[3] = b("spine_3", Some(2), [-8.0, 0.0, 0.0], [0.0, 0.0, 0.0], 7.0, [7.0, 8.0]);
    o[4] = b("spine_4", Some(3), [-7.0, 0.0, 0.0], [0.0, 0.0, 0.0], 6.0, [5.0, 6.0]);
    o[5] = b("tail_fin", Some(4), [-6.0, 0.0, 0.0], [0.0, -0.4, 0.0], 8.0, [4.0, 1.0]);
    o[6] = b("dorsal_1", Some(1), [0.0, 0.0, 9.0], [0.0, 0.4, 0.0], 6.0, [2.5, 1.0]);
    o[7] = b("dorsal_2", Some(2), [0.0, 0.0, 8.0], [0.0, 0.4, 0.0], 6.0, [2.5, 1.0]);
    o[8] = b("pectoral_l", Some(1), [2.0, 7.0, -2.0], [0.0, 0.4, -0.5], 6.0, [2.0, 1.0]);
    o[9] = b("pectoral_r", Some(1), [2.0, -7.0, -2.0], [0.0, 0.4, 0.5], 6.0, [2.0, 1.0]);
    o[10] = b("eye_l", Some(0), [4.0, 5.0, 2.0], [0.0, 0.0, 0.0], 2.0, [2.0, 2.0]);
    o[11] = b("eye_r", Some(0), [4.0, -5.0, 2.0], [0.0, 0.0, 0.0], 2.0, [2.0, 2.0]);
    o
}

static KOI_BONES: [BoneDef; 12] = build_koi_bones();
const KOI_CHAINS: [ChainDef; 6] = [
    ChainDef { name: "spine", kind: ChainKind::Spine, bones: &[0, 1, 2, 3, 4] },
    ChainDef { name: "tail", kind: ChainKind::Tail, bones: &[5] },
    ChainDef { name: "dorsal_1", kind: ChainKind::Fin, bones: &[6] },
    ChainDef { name: "dorsal_2", kind: ChainKind::Fin, bones: &[7] },
    ChainDef { name: "pectoral_l", kind: ChainKind::Fin, bones: &[8] },
    ChainDef { name: "pectoral_r", kind: ChainKind::Fin, bones: &[9] },
];
const KOI_SKELETON: SkeletonDef = SkeletonDef {
    name: "koi",
    bones: &KOI_BONES,
    chains: &KOI_CHAINS,
};
static KOI_PARTS: [PartDef; 12] =
    parts_from_names(&KOI_NAMES, PrimitiveKind::Capsule, "scale");
const KOI_MORPHOLOGY: MorphologyDef = MorphologyDef {
    name: "koi",
    parts: &KOI_PARTS,
    attachments: &[],
    genome: &SMALL_GENOME,
};
const KOI_GAITS: [GaitDef; 2] = [
    GaitDef { name: "swim", duty: 0.55, stride: 42.0, lift: 4.0, pair_phase: 0.5 },
    GaitDef { name: "run", duty: 0.45, stride: 70.0, lift: 4.0, pair_phase: 0.5 },
];
const KOI_SIGNATURE: [SignatureWeight; 4] = [
    SignatureWeight { name: "spine_wave", value: 0.3 },
    SignatureWeight { name: "tail_sway", value: 0.55 },
    SignatureWeight { name: "fin_flap", value: 0.35 },
    SignatureWeight { name: "head_bob", value: 0.3 },
];
const KOI_MOTION: MotionDef = MotionDef {
    name: "koi",
    gaits: &KOI_GAITS,
    signature: &KOI_SIGNATURE,
    reactions: &COMMON_REACTIONS,
    acts: &ALL_ACTS,
};

// Snake (serpent, long spine)
const SNAKE_NAMES: [&str; 19] = [
    "head", "snake_1", "snake_2", "snake_3", "snake_4", "snake_5", "snake_6",
    "snake_7", "snake_8", "snake_9", "snake_10", "snake_11", "snake_12",
    "snake_13", "snake_14", "snake_15", "snake_16", "snake_17", "snake_18",
];

const fn build_snake_bones() -> [BoneDef; 19] {
    let mut o = [BoneDef::zero(); 19];
    o[0] = b("head", None, [0.0, 0.0, 0.0], [0.0, 0.0, 0.0], 6.0, [5.0, 5.0]);
    let mut i = 1usize;
    while i < 19 {
        let taper = 4.2 - i as f32 * 0.15;
        o[i] = b(
            SNAKE_NAMES[i],
            Some(i - 1),
            [8.0, 0.0, 0.0],
            [0.0, 0.02, 0.0],
            8.0,
            [taper.max(1.2), (taper - 0.3).max(1.0)],
        );
        i += 1;
    }
    o
}

static SNAKE_BONES: [BoneDef; 19] = build_snake_bones();
const SNAKE_SPINE: [usize; 19] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18];
const SNAKE_CHAINS: [ChainDef; 1] = [ChainDef { name: "spine", kind: ChainKind::Spine, bones: &SNAKE_SPINE }];
const SNAKE_SKELETON: SkeletonDef = SkeletonDef {
    name: "snake",
    bones: &SNAKE_BONES,
    chains: &SNAKE_CHAINS,
};
static SNAKE_PARTS: [PartDef; 19] =
    parts_from_names(&SNAKE_NAMES, PrimitiveKind::Capsule, "scale");
const SNAKE_MORPHOLOGY: MorphologyDef = MorphologyDef {
    name: "snake",
    parts: &SNAKE_PARTS,
    attachments: &[],
    genome: &SMALL_GENOME,
};
const SNAKE_GAITS: [GaitDef; 2] = [
    GaitDef { name: "slither", duty: 0.6, stride: 26.0, lift: 2.0, pair_phase: 0.5 },
    GaitDef { name: "run", duty: 0.5, stride: 48.0, lift: 2.0, pair_phase: 0.5 },
];
const SNAKE_SIGNATURE: [SignatureWeight; 4] = [
    SignatureWeight { name: "spine_wave", value: 0.28 },
    SignatureWeight { name: "head_bob", value: 0.5 },
    SignatureWeight { name: "tail_sway", value: 0.4 },
    SignatureWeight { name: "coil", value: 0.3 },
];
const SNAKE_MOTION: MotionDef = MotionDef {
    name: "snake",
    gaits: &SNAKE_GAITS,
    signature: &SNAKE_SIGNATURE,
    reactions: &COMMON_REACTIONS,
    acts: &ALL_ACTS,
};

// Spider (arachnid, eight legs)
const SPIDER_NAMES: [&str; 26] = [
    "abdomen", "cephalothorax",
    "leg0_0", "leg0_1", "leg0_2", "leg1_0", "leg1_1", "leg1_2",
    "leg2_0", "leg2_1", "leg2_2", "leg3_0", "leg3_1", "leg3_2",
    "leg4_0", "leg4_1", "leg4_2", "leg5_0", "leg5_1", "leg5_2",
    "leg6_0", "leg6_1", "leg6_2", "leg7_0", "leg7_1", "leg7_2",
];

const fn build_spider_bones() -> [BoneDef; 26] {
    let mut o = [BoneDef::zero(); 26];
    o[0] = b("abdomen", None, [0.0, 0.0, 0.0], [0.0, 0.0, 0.0], 10.0, [10.0, 10.0]);
    o[1] = b("cephalothorax", Some(0), [8.0, 0.0, 0.0], [0.0, 0.0, 0.0], 8.0, [7.0, 8.0]);
    let dirs: [(f32, f32, f32); 8] = [
        (1.0, 0.3, 0.291), (1.0, -0.3, -0.291), (0.5, 1.0, 1.107), (0.5, -1.0, -1.107),
        (-0.5, 1.0, 2.034), (-0.5, -1.0, -2.034), (-1.0, 0.3, 2.850), (-1.0, -0.3, -2.850),
    ];
    let mut t = 0usize;
    while t < 8 {
        let base = 2 + t * 3;
        let (dx, dy, yaw) = dirs[t];
        o[base] = b(SPIDER_NAMES[base], Some(1), [2.0, dx * 8.0, dy * 8.0 - 2.0], [0.0, 0.4, yaw], 7.0, [2.4, 2.0]);
        o[base + 1] = b(SPIDER_NAMES[base + 1], Some(base), [7.0, 0.0, 0.0], [0.0, -0.5, 0.0], 7.0, [2.0, 1.6]);
        o[base + 2] = b(SPIDER_NAMES[base + 2], Some(base + 1), [7.0, 0.0, 0.0], [0.0, 0.8, 0.0], 6.0, [1.6, 0.8]);
        t += 1;
    }
    o
}

static SPIDER_BONES: [BoneDef; 26] = build_spider_bones();
const SPIDER_LEG0: [usize; 3] = [2, 3, 4];
const SPIDER_LEG1: [usize; 3] = [5, 6, 7];
const SPIDER_LEG2: [usize; 3] = [8, 9, 10];
const SPIDER_LEG3: [usize; 3] = [11, 12, 13];
const SPIDER_LEG4: [usize; 3] = [14, 15, 16];
const SPIDER_LEG5: [usize; 3] = [17, 18, 19];
const SPIDER_LEG6: [usize; 3] = [20, 21, 22];
const SPIDER_LEG7: [usize; 3] = [23, 24, 25];
const SPIDER_CHAINS: [ChainDef; 9] = [
    ChainDef { name: "spine", kind: ChainKind::Spine, bones: &[0, 1] },
    ChainDef { name: "leg_0", kind: ChainKind::Leg, bones: &SPIDER_LEG0 },
    ChainDef { name: "leg_1", kind: ChainKind::Leg, bones: &SPIDER_LEG1 },
    ChainDef { name: "leg_2", kind: ChainKind::Leg, bones: &SPIDER_LEG2 },
    ChainDef { name: "leg_3", kind: ChainKind::Leg, bones: &SPIDER_LEG3 },
    ChainDef { name: "leg_4", kind: ChainKind::Leg, bones: &SPIDER_LEG4 },
    ChainDef { name: "leg_5", kind: ChainKind::Leg, bones: &SPIDER_LEG5 },
    ChainDef { name: "leg_6", kind: ChainKind::Leg, bones: &SPIDER_LEG6 },
    ChainDef { name: "leg_7", kind: ChainKind::Leg, bones: &SPIDER_LEG7 },
];
const SPIDER_SKELETON: SkeletonDef = SkeletonDef {
    name: "spider",
    bones: &SPIDER_BONES,
    chains: &SPIDER_CHAINS,
};
static SPIDER_PARTS: [PartDef; 26] =
    parts_from_names(&SPIDER_NAMES, PrimitiveKind::Capsule, "chitin");
const SPIDER_MORPHOLOGY: MorphologyDef = MorphologyDef {
    name: "spider",
    parts: &SPIDER_PARTS,
    attachments: &[],
    genome: &SMALL_GENOME,
};
const SPIDER_GAITS: [GaitDef; 2] = [
    GaitDef { name: "scuttle", duty: 0.55, stride: 24.0, lift: 3.0, pair_phase: 0.5 },
    GaitDef { name: "run", duty: 0.4, stride: 46.0, lift: 4.0, pair_phase: 0.5 },
];
const SPIDER_SIGNATURE: [SignatureWeight; 4] = [
    SignatureWeight { name: "leg_wave", value: 0.38 },
    SignatureWeight { name: "body_bob", value: 0.6 },
    SignatureWeight { name: "tail_sway", value: 0.2 },
    SignatureWeight { name: "head_bob", value: 0.4 },
];
const SPIDER_MOTION: MotionDef = MotionDef {
    name: "spider",
    gaits: &SPIDER_GAITS,
    signature: &SPIDER_SIGNATURE,
    reactions: &COMMON_REACTIONS,
    acts: &ALL_ACTS,
};

/// The eight hand-authored M1–M3 flagship definitions kept as the parity
/// reference while the other 74 species are generated in `content.rs`.
pub fn flagships() -> Vec<SpeciesDef> {
    vec![
        SpeciesDef {
            animal: Animal::Cat,
            id: "cat",
            skeleton: &CAT_SKELETON,
            morphology: &CAT_MORPHOLOGY,
            motion: &CAT_MOTION,
        },
        SpeciesDef {
            animal: Animal::Octopus,
            id: "octopus",
            skeleton: &OCTOPUS_SKELETON,
            morphology: &OCTOPUS_MORPHOLOGY,
            motion: &OCTOPUS_MOTION,
        },
        SpeciesDef {
            animal: Animal::Tiger,
            id: "tiger",
            skeleton: &TIGER_SKELETON,
            morphology: &TIGER_MORPHOLOGY,
            motion: &TIGER_MOTION,
        },
        SpeciesDef {
            animal: Animal::Rabbit,
            id: "rabbit",
            skeleton: &RABBIT_SKELETON,
            morphology: &RABBIT_MORPHOLOGY,
            motion: &RABBIT_MOTION,
        },
        SpeciesDef {
            animal: Animal::Goose,
            id: "goose",
            skeleton: &GOOSE_SKELETON,
            morphology: &GOOSE_MORPHOLOGY,
            motion: &GOOSE_MOTION,
        },
        SpeciesDef {
            animal: Animal::Koi,
            id: "koi",
            skeleton: &KOI_SKELETON,
            morphology: &KOI_MORPHOLOGY,
            motion: &KOI_MOTION,
        },
        SpeciesDef {
            animal: Animal::Snake,
            id: "snake",
            skeleton: &SNAKE_SKELETON,
            morphology: &SNAKE_MORPHOLOGY,
            motion: &SNAKE_MOTION,
        },
        SpeciesDef {
            animal: Animal::Spider,
            id: "spider",
            skeleton: &SPIDER_SKELETON,
            morphology: &SPIDER_MORPHOLOGY,
            motion: &SPIDER_MOTION,
        },
    ]
}

/// Builds the full 82-slot registry: flagships first, then every remaining
/// `Animal::ALL` slot from its declarative profile.
fn build_all_species() -> Vec<SpeciesDef> {
    let mut out = flagships();
    for animal in Animal::ALL {
        if out.iter().any(|s| s.animal == animal) {
            continue;
        }
        out.push(super::content::build_species(animal));
    }
    out
}

/// All species registered in the kernel (82 = every `Animal::ALL` slot).
pub struct SpeciesList(OnceLock<Vec<SpeciesDef>>);

impl SpeciesList {
    pub fn all(&'static self) -> &'static [SpeciesDef] {
        self.0.get_or_init(build_all_species)
    }
}

impl std::ops::Deref for SpeciesList {
    type Target = [SpeciesDef];
    fn deref(&self) -> &[SpeciesDef] {
        self.0.get_or_init(build_all_species)
    }
}

impl std::ops::Index<usize> for SpeciesList {
    type Output = SpeciesDef;
    fn index(&self, i: usize) -> &SpeciesDef {
        let sl = self.0.get_or_init(build_all_species);
        &sl[i]
    }
}

/// All species currently registered in the kernel.
pub static SPECIES: SpeciesList = SpeciesList(OnceLock::new());

pub fn lookup(animal: Animal) -> Option<&'static SpeciesDef> {
    SPECIES.all().iter().find(|s| s.animal == animal)
}

#[derive(Clone, Copy, Debug, Default)]
pub struct RegistryStats {
    pub species: usize,
    pub max_bones: usize,
    pub max_dof: usize,
    pub max_chain_bones: usize,
    pub max_parts: usize,
    pub max_attachments: usize,
    pub max_genome: usize,
    pub total_acts: usize,
    pub implemented_kinds: usize,
    pub declared_kinds: usize,
}

/// Validates every registered species and returns registry-wide maxima.
pub fn validate_all() -> Result<RegistryStats, Vec<String>> {
    let mut errors: Vec<String> = Vec::new();
    let mut stats = RegistryStats::default();
    let mut seen: Vec<Animal> = Vec::new();
    for s in SPECIES.iter() {
        if seen.contains(&s.animal) {
            errors.push(format!("duplicate species registration for {:?}", s.animal));
        }
        seen.push(s.animal);
        match validate_skeleton(s.skeleton) {
            Ok(sk) => {
                stats.species += 1;
                stats.max_bones = stats.max_bones.max(sk.bone_count);
                stats.max_dof = stats.max_dof.max(sk.dof);
                stats.max_chain_bones = stats.max_chain_bones.max(sk.chain_bones);
            }
            Err(mut e) => errors.append(&mut e),
        }
        match validate_morphology(s.morphology, s.skeleton) {
            Ok(m) => {
                stats.max_parts = stats.max_parts.max(m.parts);
                stats.max_attachments = stats.max_attachments.max(m.attachments);
                stats.max_genome = stats.max_genome.max(m.genome);
                stats.implemented_kinds = m.implemented_kinds;
            }
            Err(mut e) => errors.append(&mut e),
        }
        match validate_motion(s.motion) {
            Ok(m) => {
                stats.total_acts = stats.total_acts.max(m.acts);
            }
            Err(mut e) => errors.append(&mut e),
        }
    }
    stats.declared_kinds = PrimitiveKind::ALL.len();
    if errors.is_empty() {
        Ok(stats)
    } else {
        Err(errors)
    }
}

pub fn skeleton_stats(def: &SkeletonDef) -> Option<SkeletonStats> {
    validate_skeleton(def).ok()
}

pub fn morphology_stats(def: &SpeciesDef) -> Option<MorphologyStats> {
    validate_morphology(def.morphology, def.skeleton).ok()
}

pub fn motion_stats(def: &SpeciesDef) -> Option<MotionStats> {
    validate_motion(def.motion).ok()
}
