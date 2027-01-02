//! Declarative morphology: parts, attachments and genome parameters.
//!
//! A part binds an analytic primitive generator to a skeleton bone and a
//! material. `PrimitiveKind` is the vocabulary the layered renderer will
//! implement in M4; `implemented()` reports which kinds the current shader can
//! actually draw so the scorecard never counts planned kinds as shipped.

use super::skeleton::SkeletonDef;

#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum PrimitiveKind {
    Capsule,
    TaperedCapsule,
    Ellipsoid,
    Ribbon,
    Fin,
    ShellSector,
    Plate,
    Tuft,
    Feather,
    Sparkle,
    Blob,
    Shadow,
}

impl PrimitiveKind {
    pub const ALL: [PrimitiveKind; 12] = [
        PrimitiveKind::Capsule,
        PrimitiveKind::TaperedCapsule,
        PrimitiveKind::Ellipsoid,
        PrimitiveKind::Ribbon,
        PrimitiveKind::Fin,
        PrimitiveKind::ShellSector,
        PrimitiveKind::Plate,
        PrimitiveKind::Tuft,
        PrimitiveKind::Feather,
        PrimitiveKind::Sparkle,
        PrimitiveKind::Blob,
        PrimitiveKind::Shadow,
    ];

    pub fn name(self) -> &'static str {
        match self {
            PrimitiveKind::Capsule => "capsule",
            PrimitiveKind::TaperedCapsule => "taperedCapsule",
            PrimitiveKind::Ellipsoid => "ellipsoid",
            PrimitiveKind::Ribbon => "ribbon",
            PrimitiveKind::Fin => "fin",
            PrimitiveKind::ShellSector => "shellSector",
            PrimitiveKind::Plate => "plate",
            PrimitiveKind::Tuft => "tuft",
            PrimitiveKind::Feather => "feather",
            PrimitiveKind::Sparkle => "sparkle",
            PrimitiveKind::Blob => "blob",
            PrimitiveKind::Shadow => "shadow",
        }
    }

    /// Shader branch id in `kernel_sdf` (M4 implements all 12 kinds).
    pub fn code(self) -> i32 {
        match self {
            PrimitiveKind::Capsule => 1,
            PrimitiveKind::TaperedCapsule => 2,
            PrimitiveKind::Ellipsoid => 3,
            PrimitiveKind::Ribbon => 4,
            PrimitiveKind::Fin => 5,
            PrimitiveKind::ShellSector => 6,
            PrimitiveKind::Plate => 7,
            PrimitiveKind::Tuft => 8,
            PrimitiveKind::Feather => 9,
            PrimitiveKind::Sparkle => 10,
            PrimitiveKind::Blob => 11,
            PrimitiveKind::Shadow => 12,
        }
    }

    /// All 12 declared kinds have an analytic SDF branch in the shader.
    pub fn implemented(self) -> bool {
        matches!(
            self,
            PrimitiveKind::Capsule
                | PrimitiveKind::TaperedCapsule
                | PrimitiveKind::Ellipsoid
                | PrimitiveKind::Ribbon
                | PrimitiveKind::Fin
                | PrimitiveKind::ShellSector
                | PrimitiveKind::Plate
                | PrimitiveKind::Tuft
                | PrimitiveKind::Feather
                | PrimitiveKind::Sparkle
                | PrimitiveKind::Blob
                | PrimitiveKind::Shadow
        )
    }
}

#[derive(Clone, Copy, Debug)]
pub struct PartDef {
    pub id: &'static str,
    pub bone: usize,
    pub kind: PrimitiveKind,
    pub material: &'static str,
    pub params: [f32; 6],
}

#[derive(Clone, Copy, Debug)]
pub struct AttachDef {
    pub name: &'static str,
    pub bone: usize,
    pub kind: PrimitiveKind,
    pub material: &'static str,
    pub params: [f32; 4],
}

#[derive(Clone, Copy, Debug)]
pub struct ParamDef {
    pub name: &'static str,
    pub min: f32,
    pub max: f32,
    pub default: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct MorphologyDef {
    pub name: &'static str,
    pub parts: &'static [PartDef],
    pub attachments: &'static [AttachDef],
    pub genome: &'static [ParamDef],
}

#[derive(Clone, Copy, Debug, Default)]
pub struct MorphologyStats {
    pub parts: usize,
    pub attachments: usize,
    pub genome: usize,
    pub implemented_kinds: usize,
}

pub fn validate_morphology(
    def: &MorphologyDef,
    skeleton: &SkeletonDef,
) -> Result<MorphologyStats, Vec<String>> {
    let mut errors: Vec<String> = Vec::new();
    let mut ids: Vec<&str> = Vec::new();
    if def.parts.is_empty() {
        errors.push(format!("{}: morphology has no parts", def.name));
    }
    for p in def.parts {
        if p.id.is_empty() {
            errors.push(format!("{}: part with empty id", def.name));
        } else if ids.contains(&p.id) {
            errors.push(format!("{}: duplicate part id '{}'", def.name, p.id));
        } else {
            ids.push(p.id);
        }
        if p.bone >= skeleton.bones.len() {
            errors.push(format!(
                "{}: part '{}' references missing bone {}",
                def.name, p.id, p.bone
            ));
        }
        if p.material.is_empty() {
            errors.push(format!("{}: part '{}' has no material", def.name, p.id));
        } else if super::render_model::material_by_id(p.material).is_none() {
            errors.push(format!(
                "{}: part '{}' uses unknown material '{}'",
                def.name, p.id, p.material
            ));
        }
        for v in p.params {
            if !v.is_finite() {
                errors.push(format!("{}: part '{}' has non-finite params", def.name, p.id));
                break;
            }
        }
    }
    let mut attach_names: Vec<&str> = Vec::new();
    for a in def.attachments {
        if a.name.is_empty() {
            errors.push(format!("{}: attachment with empty name", def.name));
        } else if attach_names.contains(&a.name) {
            errors.push(format!("{}: duplicate attachment '{}'", def.name, a.name));
        } else {
            attach_names.push(a.name);
        }
        if a.bone >= skeleton.bones.len() {
            errors.push(format!(
                "{}: attachment '{}' references missing bone {}",
                def.name, a.name, a.bone
            ));
        }
        if a.material.is_empty() {
            errors.push(format!("{}: attachment '{}' has no material", def.name, a.name));
        } else if super::render_model::material_by_id(a.material).is_none() {
            errors.push(format!(
                "{}: attachment '{}' uses unknown material '{}'",
                def.name, a.name, a.material
            ));
        }
        for v in a.params {
            if !v.is_finite() {
                errors.push(format!("{}: attachment '{}' has non-finite params", def.name, a.name));
                break;
            }
        }
    }
    let mut genome_names: Vec<&str> = Vec::new();
    for g in def.genome {
        if g.name.is_empty() {
            errors.push(format!("{}: genome parameter with empty name", def.name));
        } else if genome_names.contains(&g.name) {
            errors.push(format!("{}: duplicate genome parameter '{}'", def.name, g.name));
        } else {
            genome_names.push(g.name);
        }
        if !(g.min.is_finite() && g.max.is_finite() && g.default.is_finite()) {
            errors.push(format!("{}: genome '{}' is not finite", def.name, g.name));
        } else if g.min > g.max {
            errors.push(format!("{}: genome '{}' has min > max", def.name, g.name));
        } else if g.default < g.min || g.default > g.max {
            errors.push(format!(
                "{}: genome '{}' default {} outside [{}, {}]",
                def.name, g.name, g.default, g.min, g.max
            ));
        }
    }
    let implemented_kinds = PrimitiveKind::ALL
        .iter()
        .filter(|k| k.implemented())
        .count();
    let stats = MorphologyStats {
        parts: def.parts.len(),
        attachments: def.attachments.len(),
        genome: def.genome.len(),
        implemented_kinds,
    };
    if errors.is_empty() {
        Ok(stats)
    } else {
        Err(errors)
    }
}
