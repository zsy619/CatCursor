//! Declarative species description: the rig family, proportions and features.
//!
//! Ported from `Sources/Species.swift`. Every catalogue species is a row of
//! data (`SpeciesData`), and the rig and animator read only that profile.

use serde::{Deserialize, Serialize};

/// The rig family that builds a species' body.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Aspect {
    Quadruped,
    Bird,
    Fish,
    Serpent,
    Arachnid,
    Insect,
    Cetacean,
    Cephalopod,
    Jelly,
}

impl Aspect {
    /// The name the anatomy check prints for this body plan.
    pub fn raw_value(self) -> &'static str {
        match self {
            Aspect::Quadruped => "quadruped",
            Aspect::Bird => "bird",
            Aspect::Fish => "fish",
            Aspect::Serpent => "serpent",
            Aspect::Arachnid => "arachnid",
            Aspect::Insect => "insect",
            Aspect::Cetacean => "cetacean",
            Aspect::Cephalopod => "cephalopod",
            Aspect::Jelly => "jelly",
        }
    }
}

/// Head outline variants.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum HeadShape {
    Round,
    Wedge,
    Flat,
    Long,
    Blunt,
}

/// Ear variants.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum EarShape {
    Pointy,
    Round,
    Long,
    Floppy,
    Tiny,
    Tufted,
    BigEars,
    None,
}

/// Snout variants.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum MuzzleShape {
    Soft,
    Long,
    Blunt,
    Disc,
    Beak,
    None,
}

/// Foot variants.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LegStyle {
    Plantigrade,
    Digitigrade,
    Hoofed,
    Cloven,
    Tiny,
}

/// How a species moves.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Gait {
    Walk,
    Trot,
    Scamper,
    Waddle,
    Slither,
    Scuttle,
    Flutter,
    Pulse,
    Swim,
    Hop,
}

/// Optional features that a species carries.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Extra {
    Trunk,
    Hump,
    Mane,
    Ruff,
    Antlers,
    BigEars,
    Shell,
    Whiskers,
    Tusks,
    Crest,
    Lure,
    Webbed,
    Pouches,
    ForkedTail,
    PointedWings,
    Horns,
    RhinoHorn,
    Beard,
    Wool,
    FlatBill,
    HookedBeak,
    HugeBill,
    BentBill,
    LongBeak,
    FanTail,
    Claws,
    Stinger,
    Limbless,
    Upright,
    Ridges,
    TwoToes,
}

/// The menu and gallery grouping a species belongs to.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AnimalGroup {
    Cats,
    Pandas,
    Zodiac,
    Dinos,
    Ocean,
    Birds,
    Farm,
    Wild,
    Reptile,
    Small,
    Invert,
    Friends,
    Heroes,
    Custom,
}

impl AnimalGroup {
    pub const ALL: [AnimalGroup; 14] = [
        AnimalGroup::Cats,
        AnimalGroup::Pandas,
        AnimalGroup::Zodiac,
        AnimalGroup::Dinos,
        AnimalGroup::Ocean,
        AnimalGroup::Birds,
        AnimalGroup::Farm,
        AnimalGroup::Wild,
        AnimalGroup::Reptile,
        AnimalGroup::Small,
        AnimalGroup::Invert,
        AnimalGroup::Friends,
        AnimalGroup::Heroes,
        AnimalGroup::Custom,
    ];

    pub fn raw_value(self) -> &'static str {
        match self {
            AnimalGroup::Cats => "cats",
            AnimalGroup::Pandas => "pandas",
            AnimalGroup::Zodiac => "zodiac",
            AnimalGroup::Dinos => "dinos",
            AnimalGroup::Ocean => "ocean",
            AnimalGroup::Birds => "birds",
            AnimalGroup::Farm => "farm",
            AnimalGroup::Wild => "wild",
            AnimalGroup::Reptile => "reptile",
            AnimalGroup::Small => "small",
            AnimalGroup::Invert => "invert",
            AnimalGroup::Friends => "friends",
            AnimalGroup::Heroes => "heroes",
            AnimalGroup::Custom => "custom",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            AnimalGroup::Cats => "猫咪与萌宠 · Cats & Friends",
            AnimalGroup::Pandas => "熊猫 · Pandas",
            AnimalGroup::Zodiac => "十二生肖 · Chinese Zodiac",
            AnimalGroup::Dinos => "恐龙 · Dinosaurs",
            AnimalGroup::Ocean => "海洋与极地 · Ocean & Polar",
            AnimalGroup::Birds => "鸟类 · Birds",
            AnimalGroup::Farm => "农场家畜 · Farm Animals",
            AnimalGroup::Wild => "野生动物 · Wildlife",
            AnimalGroup::Reptile => "爬行小兽 · Reptiles & Critters",
            AnimalGroup::Small => "袖珍萌物 · Tiny Companions",
            AnimalGroup::Invert => "无脊椎奇客 · Invertebrates",
            AnimalGroup::Friends => "新伙伴 · New Friends",
            AnimalGroup::Heroes => "超级英雄 · Heroes",
            AnimalGroup::Custom => "自定义 · Custom",
        }
    }

    /// The order groups appear in the menu.
    pub fn order(self) -> i32 {
        match self {
            AnimalGroup::Cats => 0,
            AnimalGroup::Pandas => 1,
            AnimalGroup::Zodiac => 2,
            AnimalGroup::Dinos => 3,
            AnimalGroup::Ocean => 4,
            AnimalGroup::Birds => 5,
            AnimalGroup::Farm => 6,
            AnimalGroup::Wild => 7,
            AnimalGroup::Reptile => 8,
            AnimalGroup::Small => 9,
            AnimalGroup::Invert => 10,
            AnimalGroup::Friends => 11,
            AnimalGroup::Heroes => 12,
            AnimalGroup::Custom => 13,
        }
    }
}

/// Everything the rig and the animator need to know about one species.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct SpeciesProfile {
    pub aspect: Aspect,
    pub head: HeadShape,
    pub ears: EarShape,
    pub muzzle: MuzzleShape,
    pub legs: LegStyle,
    pub gait: Gait,
    pub extras: [bool; 31],
    /// Index into the `Extra` list order.
    /// Neck length as a multiple of the standard neck.
    pub neck: f32,
    /// Leg length as a multiple of the standard leg.
    pub leg_len: f32,
    /// Torso length as a multiple of the standard torso.
    pub body_len: f32,
    /// Torso girth as a multiple of the standard torso.
    pub girth: f32,
    /// Head size as a multiple of the standard head.
    pub head_size: f32,
    pub tail: crate::style::TailKind,
    /// Tail length as a multiple of the standard tail.
    pub tail_len: f32,
    pub pattern: crate::style::Pattern,
    pub group: AnimalGroup,
}

// A plain Vec<Extra> cannot be Copy; the profile is copied constantly by the
// rig and animator, so it stores a bit-set of extras instead and uses the
// helpers below to construct and query it.
impl SpeciesProfile {
    pub fn has_extra(&self, e: Extra) -> bool {
        self.extras[extra_index(e)]
    }
}

pub fn extra_index(e: Extra) -> usize {
    match e {
        Extra::Trunk => 0,
        Extra::Hump => 1,
        Extra::Mane => 2,
        Extra::Ruff => 3,
        Extra::Antlers => 4,
        Extra::BigEars => 5,
        Extra::Shell => 6,
        Extra::Whiskers => 7,
        Extra::Tusks => 8,
        Extra::Crest => 9,
        Extra::Lure => 10,
        Extra::Webbed => 11,
        Extra::Pouches => 12,
        Extra::ForkedTail => 13,
        Extra::PointedWings => 14,
        Extra::Horns => 15,
        Extra::RhinoHorn => 16,
        Extra::Beard => 17,
        Extra::Wool => 18,
        Extra::FlatBill => 19,
        Extra::HookedBeak => 20,
        Extra::HugeBill => 21,
        Extra::BentBill => 22,
        Extra::LongBeak => 23,
        Extra::FanTail => 24,
        Extra::Claws => 25,
        Extra::Stinger => 26,
        Extra::Limbless => 27,
        Extra::Upright => 28,
        Extra::Ridges => 29,
        Extra::TwoToes => 30,
    }
}

pub fn extras_set(list: &[Extra]) -> [bool; 31] {
    let mut bits = [false; 31];
    for &e in list {
        bits[extra_index(e)] = true;
    }
    bits
}

impl Default for SpeciesProfile {
    fn default() -> Self {
        SpeciesProfile {
            aspect: Aspect::Quadruped,
            head: HeadShape::Round,
            ears: EarShape::Pointy,
            muzzle: MuzzleShape::Soft,
            legs: LegStyle::Plantigrade,
            gait: Gait::Walk,
            extras: [false; 31],
            neck: 1.0,
            leg_len: 1.0,
            body_len: 1.0,
            girth: 1.0,
            head_size: 1.0,
            tail: crate::style::TailKind::Classic,
            tail_len: 1.0,
            pattern: crate::style::Pattern::Solid,
            group: AnimalGroup::Cats,
        }
    }
}

impl SpeciesProfile {
    /// The radius of the head, before the style's own head size is applied.
    pub fn head_radius_base(&self) -> f32 {
        match self.head {
            HeadShape::Wedge => 15.5,
            HeadShape::Flat => 15.0,
            HeadShape::Long => 13.5,
            HeadShape::Blunt => 14.5,
            HeadShape::Round => 16.0,
        }
    }

    /// How long the neck shows, in the units the rig works in.
    pub fn neck_gap(&self) -> f32 {
        (self.neck - 0.62) * 26.0
    }

    // Convenience helpers mirroring Swift's `.extras.contains(.x)`
    pub fn has(&self, e: Extra) -> bool { self.has_extra(e) }
}
