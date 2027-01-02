//! Declarative motion data: gait parameters, species signature weights,
//! reaction cues and the acts a species implements.
//!
//! M1 registers the data and validates it; the layered motion stack that reads
//! it at runtime arrives in M2.

use crate::pose::Act;

#[derive(Clone, Copy, Debug)]
pub struct GaitDef {
    pub name: &'static str,
    /// Share of the cycle a foot is planted (duty factor), 0 < duty <= 1.
    pub duty: f32,
    /// Travel per stride cycle in body units.
    pub stride: f32,
    /// Swing lift height in body units.
    pub lift: f32,
    /// Phase offset between the two diagonal pairs.
    pub pair_phase: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct SignatureWeight {
    pub name: &'static str,
    pub value: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct ReactionDef {
    pub name: &'static str,
    pub trigger: &'static str,
    pub duration: f32,
    pub strength: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct MotionDef {
    pub name: &'static str,
    pub gaits: &'static [GaitDef],
    pub signature: &'static [SignatureWeight],
    pub reactions: &'static [ReactionDef],
    pub acts: &'static [&'static str],
}

#[derive(Clone, Copy, Debug, Default)]
pub struct MotionStats {
    pub gaits: usize,
    pub signature: usize,
    pub reactions: usize,
    pub acts: usize,
}

pub fn validate_motion(def: &MotionDef) -> Result<MotionStats, Vec<String>> {
    let mut errors: Vec<String> = Vec::new();
    if def.gaits.is_empty() {
        errors.push(format!("{}: motion has no gaits", def.name));
    }
    let mut gait_names: Vec<&str> = Vec::new();
    for g in def.gaits {
        if g.name.is_empty() || gait_names.contains(&g.name) {
            errors.push(format!("{}: invalid or duplicate gait '{}'", def.name, g.name));
        } else {
            gait_names.push(g.name);
        }
        if !(g.duty > 0.0 && g.duty <= 1.0) || !g.duty.is_finite() {
            errors.push(format!("{}: gait '{}' duty {} invalid", def.name, g.name, g.duty));
        }
        if !(g.stride > 0.0) || !g.stride.is_finite() {
            errors.push(format!("{}: gait '{}' stride {} invalid", def.name, g.name, g.stride));
        }
        if !(g.lift >= 0.0) || !g.lift.is_finite() {
            errors.push(format!("{}: gait '{}' lift {} invalid", def.name, g.name, g.lift));
        }
        if !g.pair_phase.is_finite() {
            errors.push(format!("{}: gait '{}' pair_phase not finite", def.name, g.name));
        }
    }
    for s in def.signature {
        if s.name.is_empty() || !s.value.is_finite() {
            errors.push(format!("{}: invalid signature weight '{}'", def.name, s.name));
        }
    }
    for r in def.reactions {
        if r.name.is_empty() || r.trigger.is_empty() {
            errors.push(format!("{}: reaction with empty name/trigger", def.name));
        }
        if !(r.duration > 0.0) || !r.duration.is_finite() {
            errors.push(format!("{}: reaction '{}' has invalid duration", def.name, r.name));
        }
        if !r.strength.is_finite() {
            errors.push(format!("{}: reaction '{}' has non-finite strength", def.name, r.name));
        }
    }
    let mut acts: Vec<&str> = Vec::new();
    for a in def.acts {
        if acts.contains(a) {
            errors.push(format!("{}: duplicate act '{}'", def.name, a));
        } else {
            acts.push(a);
        }
        if Act::from_raw_value(a).is_none() {
            errors.push(format!("{}: unknown act '{}'", def.name, a));
        }
    }
    if def.acts.is_empty() {
        errors.push(format!("{}: motion declares no acts", def.name));
    }
    let stats = MotionStats {
        gaits: def.gaits.len(),
        signature: def.signature.len(),
        reactions: def.reactions.len(),
        acts: def.acts.len(),
    };
    if errors.is_empty() {
        Ok(stats)
    } else {
        Err(errors)
    }
}
