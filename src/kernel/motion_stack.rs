//! Layered procedural motion stack (M2).
//!
//! A `MotionStack` drives a declarative `SkeletonPose` from an `Act`, a gait
//! definition, a species signature, analytic leg IK and context modifiers:
//!
//! 1. context modifiers (flat / ledge / interaction / fast-turn / rest)
//! 2. locomotion gait layer (footfall + planar 2-bone IK, or undulation)
//! 3. act template layer (all 21 existing acts)
//! 4. species signature + secondary wave layer (tail, ears, tentacles, fins)
//! 5. cross-fade blending when the act changes
//!
//! The legacy `Animator`/`buildRig` path still draws the desktop pet; M2 runs
//! the stack in checks and coverage verification until the flip in M5.

use crate::math::{clamp01, frac, smooth, wrap_angle, V3};
use crate::pose::Act;

use super::dynamics::{Driver, SecondaryDynamics};
use super::ik::{solve_two_bone_planar, yaw_angle_for_dir};
use super::registry::{SpeciesDef, SPECIES};
use super::skeleton::{
    check_limits, forward_kinematics, ChainDef, ChainKind, FkFrame, Mat3, SkeletonPose,
};

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum MotionContext {
    Flat,
    Ledge,
    Interaction,
    FastTurn,
    Rest,
}

pub const ALL_CONTEXTS: [MotionContext; 5] = [
    MotionContext::Flat,
    MotionContext::Ledge,
    MotionContext::Interaction,
    MotionContext::FastTurn,
    MotionContext::Rest,
];

impl MotionContext {
    pub fn name(self) -> &'static str {
        match self {
            MotionContext::Flat => "flat",
            MotionContext::Ledge => "ledge",
            MotionContext::Interaction => "interaction",
            MotionContext::FastTurn => "fastTurn",
            MotionContext::Rest => "rest",
        }
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Archetype {
    Quadruped,
    Biped,
    Arachnid,
    Aquatic,
    Serpent,
    Cephalopod,
}

pub fn archetype(def: &SpeciesDef) -> Archetype {
    let chains = def.skeleton.chains;
    let legs = chains.iter().filter(|c| c.kind == ChainKind::Leg).count();
    let tentacles = chains.iter().filter(|c| c.kind == ChainKind::Tentacle).count();
    let fins = chains.iter().filter(|c| c.kind == ChainKind::Fin).count();
    if tentacles >= 4 {
        Archetype::Cephalopod
    } else if legs >= 6 {
        Archetype::Arachnid
    } else if legs == 2 {
        Archetype::Biped
    } else if legs >= 4 {
        Archetype::Quadruped
    } else if fins > 0 || def.id == "koi" {
        Archetype::Aquatic
    } else {
        Archetype::Serpent
    }
}

#[derive(Clone, Debug)]
pub struct FootContact {
    pub chain: &'static str,
    pub bone: usize,
    pub planted: bool,
    pub target: V3,
    pub toe: V3,
    pub residual: f32,
}

/// One species' live animation state.
#[derive(Clone, Debug)]
pub struct MotionStack {
    pub def: &'static SpeciesDef,
    pub act: Act,
    pub time: f32,
    pub act_t: f32,
    pub phase: f32,
    pub speed: f32,
    pub context: MotionContext,
    pub blend_duration: f32,
    pub pose: SkeletonPose,
    pub contacts: Vec<FootContact>,
    pub dynamics: SecondaryDynamics,
    pub turn_rate: f32,
    prev_pose: SkeletonPose,
    prev_root: V3,
    prev_root_vel: V3,
    blending: bool,
    blend_t: f32,
}

impl MotionStack {
    pub fn new(def: &'static SpeciesDef) -> MotionStack {
        let rest = SkeletonPose::new(def.skeleton);
        let dynamics = SecondaryDynamics::new(def);
        let (pose, contacts) = evaluate_target(
            def,
            Act::Idle,
            0.0,
            0.0,
            0.0,
            0.0,
            MotionContext::Flat,
        );
        let prev_root = pose.root;
        MotionStack {
            def,
            act: Act::Idle,
            time: 0.0,
            act_t: 0.0,
            phase: 0.0,
            speed: 0.0,
            context: MotionContext::Flat,
            blend_duration: 0.22,
            pose: pose.clone(),
            contacts,
            dynamics,
            turn_rate: 0.0,
            prev_pose: rest,
            prev_root,
            prev_root_vel: V3(0.0, 0.0, 0.0),
            blending: false,
            blend_t: 0.0,
        }
    }

    /// Sets the turning rate that drives the secondary chains.
    pub fn set_turn_rate(&mut self, turn: f32) {
        self.turn_rate = if turn.is_finite() { turn.clamp(-6.0, 6.0) } else { 0.0 };
    }

    /// Fires the reaction declared for `trigger` (click/scroll/toy/ledge),
    /// injecting an impulse into the flexible chains. Returns the matched
    /// reaction name, or None when the species has no reaction for it.
    pub fn react(&mut self, trigger: &str, strength: f32) -> Option<&'static str> {
        let r = self
            .def
            .motion
            .reactions
            .iter()
            .find(|r| r.trigger == trigger)?;
        self.dynamics.impulse(None, strength * r.strength, 1.0);
        Some(r.name)
    }

    pub fn set_context(&mut self, ctx: MotionContext) {
        self.context = ctx;
    }

    /// Switches to a new act, starting a cross-fade from the current pose.
    pub fn play(&mut self, act: Act) {
        if act == self.act {
            return;
        }
        self.prev_pose = self.pose.clone();
        self.act = act;
        self.act_t = 0.0;
        self.blending = true;
        self.blend_t = 0.0;
    }

    pub fn step(&mut self, dt: f32, speed: f32) {
        if !(dt > 0.0) || !dt.is_finite() {
            return;
        }
        self.time += dt;
        self.act_t += dt;
        self.speed = speed.max(0.0);
        let gait = gait_for(self.def, self.act);
        let moving = matches!(self.act, Act::Walk | Act::Run);
        let rate = if self.speed > 0.0 {
            self.speed / gait.stride.max(1.0)
        } else if moving {
            0.9
        } else {
            0.6
        };
        self.phase = frac(self.phase + rate * dt);
        let (target, contacts) = evaluate_target(
            self.def,
            self.act,
            self.time,
            self.act_t,
            self.phase,
            self.speed,
            self.context,
        );
        let mut pose = if self.blending && self.blend_duration > 0.0 {
            self.blend_t += dt;
            let k = smooth(clamp01(self.blend_t / self.blend_duration));
            if self.blend_t >= self.blend_duration {
                self.blending = false;
                target
            } else {
                lerp_pose(&self.prev_pose, &target, k)
            }
        } else {
            self.blending = false;
            target
        };
        // Secondary dynamics layer: driven by the base pose's root motion and
        // turning, plus any impulses fired through `react`.
        let root_vel = (pose.root - self.prev_root) * (1.0 / dt);
        let accel = (root_vel - self.prev_root_vel) * (1.0 / dt);
        let driver = Driver {
            accel,
            turn: self.turn_rate,
            speed: self.speed,
        };
        self.dynamics.step(dt, &driver);
        self.dynamics.apply_to_pose(&mut pose);
        clamp_pose(self.def, &mut pose);
        self.prev_root = pose.root;
        self.prev_root_vel = root_vel;
        self.pose = pose;
        self.contacts = contacts;
    }
}

fn gait_for(def: &SpeciesDef, act: Act) -> &'static super::motion::GaitDef {
    let gaits = def.motion.gaits;
    if act == Act::Run {
        gaits
            .iter()
            .find(|g| g.name == "run")
            .or_else(|| gaits.iter().find(|g| g.name != "run"))
            .unwrap_or(&gaits[0])
    } else {
        gaits
            .iter()
            .find(|g| g.name != "run")
            .or_else(|| gaits.iter().find(|g| g.name == "run"))
            .unwrap_or(&gaits[0])
    }
}

fn sig(def: &SpeciesDef, name: &str, default: f32) -> f32 {
    def.motion
        .signature
        .iter()
        .find(|s| s.name == name)
        .map(|s| s.value)
        .unwrap_or(default)
}

fn bone_index(def: &SpeciesDef, name: &str) -> Option<usize> {
    def.skeleton.bones.iter().position(|b| b.name == name)
}

fn chains_of(def: &SpeciesDef, kind: ChainKind) -> Vec<&'static ChainDef> {
    def.skeleton
        .chains
        .iter()
        .filter(|c| c.kind == kind)
        .collect()
}

fn add_rot(pose: &mut SkeletonPose, bone: usize, d: V3) {
    if let Some(l) = pose.locals.get_mut(bone) {
        l.rot = l.rot + d;
    }
}

fn add_offset(pose: &mut SkeletonPose, bone: usize, d: V3) {
    if let Some(l) = pose.locals.get_mut(bone) {
        l.offset = l.offset + d;
    }
}

fn set_rot_y(pose: &mut SkeletonPose, def: &SpeciesDef, bone: usize, y: f32) {
    if let Some(l) = pose.locals.get_mut(bone) {
        let b = &def.skeleton.bones[bone];
        l.rot.y = y.clamp(b.rot_limits[0], b.rot_limits[1]);
    }
}

fn world_y_angle(m: Mat3) -> f32 {
    // Only valid for a pure rotation about Y (legs' parents are chest/hip/body,
    // which the motion stack keeps unrotated during locomotion).
    (-m.0[2][0]).atan2(m.0[0][0])
}

fn lerp_pose(a: &SkeletonPose, b: &SkeletonPose, k: f32) -> SkeletonPose {
    let mut out = a.clone();
    out.root = a.root + (b.root - a.root) * k;
    let n = out.locals.len().min(b.locals.len());
    for i in 0..n {
        out.locals[i].offset =
            a.locals[i].offset + (b.locals[i].offset - a.locals[i].offset) * k;
        out.locals[i].rot = a.locals[i].rot + (b.locals[i].rot - a.locals[i].rot) * k;
    }
    out
}

fn clamp_pose(def: &SpeciesDef, pose: &mut SkeletonPose) {
    for (i, b) in def.skeleton.bones.iter().enumerate() {
        if let Some(l) = pose.locals.get_mut(i) {
            l.rot.x = l.rot.x.clamp(b.rot_limits[0], b.rot_limits[1]);
            l.rot.y = l.rot.y.clamp(b.rot_limits[0], b.rot_limits[1]);
            l.rot.z = l.rot.z.clamp(b.rot_limits[0], b.rot_limits[1]);
            l.offset.x = l.offset.x.clamp(b.offset_limits[0], b.offset_limits[1]);
            l.offset.y = l.offset.y.clamp(b.offset_limits[0], b.offset_limits[1]);
            l.offset.z = l.offset.z.clamp(b.offset_limits[0], b.offset_limits[1]);
        }
    }
}

struct LegTarget {
    chain: &'static ChainDef,
    planted: bool,
    target_toe: V3,
    bend: f32,
}

fn apply_act_layer(
    def: &SpeciesDef,
    arch: Archetype,
    act: Act,
    time: f32,
    act_t: f32,
    phase: f32,
    pose: &mut SkeletonPose,
    root_delta: &mut V3,
) {
    let sk = def.skeleton;
    let leg_chains = chains_of(def, ChainKind::Leg);
    let tentacles = chains_of(def, ChainKind::Tentacle);
    let fins = chains_of(def, ChainKind::Fin);
    let wings = chains_of(def, ChainKind::Wing);
    let limb_chains: Vec<&'static ChainDef> = if !leg_chains.is_empty() {
        leg_chains.clone()
    } else if !tentacles.is_empty() {
        tentacles.clone()
    } else if !wings.is_empty() {
        wings.clone()
    } else {
        fins.clone()
    };
    let head = bone_index(def, "head");
    let spine_bones: Vec<usize> = chains_of(def, ChainKind::Spine)
        .first()
        .map(|c| c.bones.to_vec())
        .unwrap_or_default();

    let env_tap = |t: f32, dur: f32| -> f32 {
        if t <= 0.0 || t >= dur {
            0.0
        } else {
            (std::f32::consts::PI * (t / dur)).sin().max(0.0)
        }
    };
    let env_one = |t: f32| -> f32 { smooth(clamp01(t)) };

    match act {
        Act::Idle => {
            if let Some(h) = head {
                add_rot(pose, h, V3(0.0, 0.05 * (time * 2.1).sin(), 0.0));
            } else if let Some(&b) = spine_bones.first() {
                add_rot(pose, b, V3(0.0, 0.03 * (time * 2.1).sin(), 0.0));
            }
        }
        Act::Purr => {
            if let Some(h) = head {
                add_rot(pose, h, V3(0.0, 0.02 * (time * 40.0).sin(), 0.03 * (time * 1.4).sin()));
                add_offset(pose, h, V3(0.0, 0.3 * (time * 40.0).sin(), 0.0));
            } else {
                root_delta.z += 0.15 * (time * 40.0).sin();
                if let Some(&b) = spine_bones.first() {
                    add_rot(pose, b, V3(0.0, 0.0, 0.03 * (time * 40.0).sin()));
                }
            }
        }
        Act::Meow => {
            let k = smooth(clamp01(act_t / 0.12)) * (1.0 - smooth(clamp01((act_t - 0.8) / 0.25)));
            if let Some(h) = head {
                add_rot(pose, h, V3(0.0, -0.25 * k, 0.0));
                add_offset(pose, h, V3(0.0, 0.0, 2.0 * k));
            } else {
                root_delta.z += 1.5 * k;
                if let Some(&b) = spine_bones.last() {
                    add_rot(pose, b, V3(0.0, -0.2 * k, 0.0));
                }
            }
        }
        Act::LeftPaw | Act::RightPaw | Act::BothPaws => {
            let env = env_tap(act_t, 0.42).max(0.15);
            let pick = |idx: usize| -> bool {
                match act {
                    Act::LeftPaw => idx % 2 == 0,
                    Act::RightPaw => idx % 2 == 1,
                    _ => true,
                }
            };
            if limb_chains.is_empty() {
                // Serpent/aquatic fallback: the two ends of the spine act as
                // the two "paws" so LeftPaw and RightPaw still differ.
                let first = spine_bones.get(1).copied().or_else(|| spine_bones.first().copied());
                let last = spine_bones.last().copied();
                match act {
                    Act::LeftPaw => {
                        if let Some(b) = first {
                            add_rot(pose, b, V3(0.0, 0.12 * env, 0.14 * env));
                        }
                    }
                    Act::RightPaw => {
                        if let Some(b) = last {
                            add_rot(pose, b, V3(0.0, -0.12 * env, -0.14 * env));
                        }
                    }
                    _ => {
                        if let Some(b) = first {
                            add_rot(pose, b, V3(0.0, 0.12 * env, 0.14 * env));
                        }
                        if let Some(b) = last {
                            add_rot(pose, b, V3(0.0, -0.12 * env, -0.14 * env));
                        }
                    }
                }
            } else {
                for (li, chain) in limb_chains.iter().enumerate() {
                    if !pick(li) {
                        continue;
                    }
                    if let Some(&b) = chain.bones.first() {
                        add_rot(pose, b, V3(0.0, -0.45 * env, 0.0));
                    }
                    if let Some(&b) = chain.bones.get(1) {
                        add_rot(pose, b, V3(0.0, 0.75 * env, 0.0));
                    }
                    if let Some(&b) = chain.bones.get(2) {
                        add_rot(pose, b, V3(0.0, -0.3 * env, 0.0));
                    }
                }
            }
        }
        Act::Walk | Act::Run => {}
        Act::Sit | Act::Loading => {
            root_delta.z -= 8.0;
            for chain in &leg_chains {
                if let Some(&b) = chain.bones.first() {
                    add_rot(pose, b, V3(0.0, -0.55, 0.0));
                }
                if let Some(&b) = chain.bones.get(1) {
                    add_rot(pose, b, V3(0.0, 0.95, 0.0));
                }
                if let Some(&b) = chain.bones.get(2) {
                    add_rot(pose, b, V3(0.0, -0.4, 0.0));
                }
            }
            if let Some(h) = head {
                add_rot(pose, h, V3(0.0, 0.18, 0.0));
            }
            if act == Act::Loading {
                if let Some(h) = head {
                    add_rot(pose, h, V3(0.0, 0.0, 0.2 * (time * 2.6).sin()));
                    add_offset(pose, h, V3(0.0, -2.5 * (time * 2.6).sin(), 0.0));
                } else {
                    root_delta.y += 0.8 * (time * 2.6).sin();
                    if let Some(&b) = spine_bones.last() {
                        add_rot(pose, b, V3(0.0, 0.0, 0.2 * (time * 2.6).sin()));
                    }
                }
            }
        }
        Act::LieDown | Act::Sleep => {
            let breath = if act == Act::Sleep {
                0.4 * (time * 0.8).sin()
            } else {
                0.5 * (time * 1.8).sin()
            };
            root_delta.z -= 16.0 - breath;
            for chain in &leg_chains {
                if let Some(&b) = chain.bones.first() {
                    add_rot(pose, b, V3(0.0, -0.8, 0.0));
                }
                if let Some(&b) = chain.bones.get(1) {
                    add_rot(pose, b, V3(0.0, 1.15, 0.0));
                }
                if let Some(&b) = chain.bones.get(2) {
                    add_rot(pose, b, V3(0.0, -0.35, 0.0));
                }
            }
            if let Some(h) = head {
                add_rot(pose, h, V3(0.0, 0.3, 0.0));
            }
        }
        Act::Wake => {
            let env = env_one(act_t / 0.6);
            root_delta.z -= 10.0 * (1.0 - env);
            for chain in &leg_chains {
                if let Some(&b) = chain.bones.first() {
                    add_rot(pose, b, V3(0.0, -0.5 * (1.0 - env), 0.0));
                }
                if let Some(&b) = chain.bones.get(1) {
                    add_rot(pose, b, V3(0.0, 0.8 * (1.0 - env), 0.0));
                }
            }
            if let Some(h) = head {
                add_rot(pose, h, V3(0.0, -0.15 * env, 0.0));
            }
        }
        Act::Stretch => {
            let env = env_tap(act_t, 1.1).max(0.2);
            root_delta.z -= 4.0 * env;
            for (si, &b) in spine_bones.iter().enumerate() {
                add_rot(pose, b, V3(0.0, 0.08 * env * (si as f32 + 1.0) / spine_bones.len().max(1) as f32, 0.0));
            }
            for chain in &leg_chains {
                if let Some(&b) = chain.bones.first() {
                    add_rot(pose, b, V3(0.0, -0.35 * env, 0.0));
                }
                if let Some(&b) = chain.bones.get(1) {
                    add_rot(pose, b, V3(0.0, 0.45 * env, 0.0));
                }
            }
            if let Some(h) = head {
                add_rot(pose, h, V3(0.0, -0.18 * env, 0.0));
            }
        }
        Act::Drag => {
            root_delta.z -= 5.0;
            let n = leg_chains.len();
            for (i, chain) in leg_chains.iter().enumerate() {
                let hind = i >= n.saturating_sub(2) && n >= 4;
                if let Some(&b) = chain.bones.first() {
                    add_rot(pose, b, V3(0.0, if hind { 0.9 } else { -0.3 }, 0.0));
                }
                if let Some(&b) = chain.bones.get(1) {
                    add_rot(pose, b, V3(0.0, if hind { 0.3 } else { 0.4 }, 0.0));
                }
            }
            if let Some(h) = head {
                add_rot(pose, h, V3(0.0, -0.12, 0.0));
            }
        }
        Act::Fall => {
            root_delta.z += 4.0 + 1.5 * (time * 9.0).sin();
            for chain in &leg_chains {
                if let Some(&b) = chain.bones.first() {
                    add_rot(pose, b, V3(0.0, -0.4, 0.0));
                }
                if let Some(&b) = chain.bones.get(1) {
                    add_rot(pose, b, V3(0.0, 0.55, 0.0));
                }
            }
            if let Some(&b) = spine_bones.first() {
                add_rot(pose, b, V3(0.35 * (time * 6.0).sin(), 0.0, 0.0));
            }
            if let Some(h) = head {
                add_rot(pose, h, V3(0.0, -0.2, 0.15 * (time * 4.0).sin()));
            }
        }
        Act::Roll => {
            root_delta.z -= 4.0;
            if let Some(&b) = spine_bones.first() {
                add_rot(pose, b, V3(1.1 * (act_t * 4.0).sin(), 0.0, 0.0));
            }
            for chain in &leg_chains {
                if let Some(&b) = chain.bones.first() {
                    add_rot(pose, b, V3(0.0, -0.5, 0.0));
                }
                if let Some(&b) = chain.bones.get(1) {
                    add_rot(pose, b, V3(0.0, 0.8, 0.0));
                }
            }
            if let Some(h) = head {
                add_rot(pose, h, V3(0.0, 0.2, 0.0));
            }
        }
        Act::ScrollStretch => {
            let w = (time * 5.0).sin();
            root_delta.z += 0.8 * w.abs();
            for (si, &b) in spine_bones.iter().enumerate() {
                add_rot(pose, b, V3(0.0, 0.09 * w * (si as f32 + 1.0) / spine_bones.len().max(1) as f32, 0.0));
            }
            for (i, chain) in leg_chains.iter().enumerate() {
                let dir = if i % 2 == 0 { 1.0 } else { -1.0 };
                if let Some(&b) = chain.bones.first() {
                    add_rot(pose, b, V3(0.0, 0.22 * dir * w, 0.0));
                }
            }
            if leg_chains.is_empty() {
                if let Some(&b) = spine_bones.first() {
                    add_rot(pose, b, V3(0.0, 0.0, 0.1 * w));
                }
            }
        }
        Act::Dig => {
            let w = (time * 13.0).sin();
            if leg_chains.len() >= 2 {
                for i in 0..2 {
                    let s = if i == 0 { w.max(0.0) } else { (-w).max(0.0) };
                    let chain = leg_chains[i];
                    if let Some(&b) = chain.bones.first() {
                        add_rot(pose, b, V3(0.0, -0.35 * s, 0.0));
                    }
                    if let Some(&b) = chain.bones.get(1) {
                        add_rot(pose, b, V3(0.0, 0.55 * s, 0.0));
                    }
                }
            } else if let Some(chain) = limb_chains.first() {
                for (si, &b) in chain.bones.iter().enumerate() {
                    add_rot(pose, b, V3(0.0, 0.25 * w * (si as f32 + 1.0) / chain.bones.len().max(1) as f32, 0.0));
                }
            }
            if let Some(h) = head {
                add_rot(pose, h, V3(0.0, 0.12 * w.abs(), 0.0));
            }
        }
        Act::ShakeGently | Act::ShakeHard => {
            let (amp, freq) = if act == Act::ShakeHard {
                (0.32, 22.0)
            } else {
                (0.14, 11.0)
            };
            let w = (time * freq).sin();
            let n = spine_bones.len().max(1) as f32;
            for (si, &b) in spine_bones.iter().enumerate() {
                add_rot(pose, b, V3(0.0, 0.0, amp * w * (si as f32 + 1.0) / n));
            }
            if let Some(h) = head {
                add_rot(pose, h, V3(0.0, 0.0, amp * 1.2 * w));
            }
        }
    }
    let _ = (arch, phase);
}

fn evaluate_target(
    def: &SpeciesDef,
    act: Act,
    time: f32,
    act_t: f32,
    phase: f32,
    speed: f32,
    context: MotionContext,
) -> (SkeletonPose, Vec<FootContact>) {
    let sk = def.skeleton;
    let arch = archetype(def);
    let mut pose = SkeletonPose::new(sk);
    let rest = forward_kinematics(sk, &pose);
    let mut root_delta = V3(0.0, 0.0, 0.0);
    let mut wave_gain = 1.0f32;
    let mut ground_lift = 0.0f32;

    match context {
        MotionContext::Flat => {}
        MotionContext::Ledge => {
            ground_lift = 3.0;
            wave_gain *= 0.95;
        }
        MotionContext::Interaction => {
            wave_gain *= 1.25;
        }
        MotionContext::FastTurn => {
            wave_gain *= 1.15;
        }
        MotionContext::Rest => {
            wave_gain *= 0.65;
        }
    }

    let moving = matches!(act, Act::Walk | Act::Run);
    let gait = gait_for(def, act);
    let planar = matches!(arch, Archetype::Quadruped | Archetype::Biped);
    let mut leg_targets: Vec<LegTarget> = Vec::new();

    // 1. Locomotion gait layer.
    if moving && planar {
        let duty = gait.duty.clamp(0.15, 0.9);
        let travel = gait.stride.max(2.0) * duty;
        let lift = gait.lift.max(0.5);
        let legs = chains_of(def, ChainKind::Leg);
        let offsets: Vec<f32> = if legs.len() == 2 {
            vec![0.0, gait.pair_phase]
        } else {
            vec![0.0, gait.pair_phase, gait.pair_phase, 0.0]
        };
        for (i, chain) in legs.iter().enumerate() {
            let off = *offsets.get(i).unwrap_or(&0.0);
            let p = frac(phase + off);
            let planted = p < duty;
            let (fx, fz) = if planted {
                (travel * (0.5 - p / duty), 0.0)
            } else {
                let q = (p - duty) / (1.0 - duty).max(0.05);
                let arc = (std::f32::consts::PI * q).sin().max(0.0).powf(0.6);
                (travel * (-0.5 + smooth(q)), lift * arc)
            };
            let last = *chain.bones.last().unwrap();
            let rest_toe = rest.bones[last].tail;
            // The rest legs are bent backward (upper back-down, lower
            // forward-down): the IK knee must fold to the same side as the
            // rest pose, otherwise the solver picks the mirrored elbow.
            let bend = -1.0;
            leg_targets.push(LegTarget {
                chain,
                planted,
                target_toe: rest_toe + V3(fx, 0.0, fz + ground_lift),
                bend,
            });
        }
        // Vertical bob and suspension lift.
        let mut bob = 0.0f32;
        if gait.duty < 0.5 && (gait.pair_phase - 0.5).abs() < 0.05 {
            let p = frac(phase);
            let gap = 0.5 - duty;
            let peak = lift * 0.7;
            if p > duty && p < 0.5 {
                let u = (p - duty) / gap;
                bob = peak * (std::f32::consts::PI * u).sin();
            } else if p > 0.5 + duty {
                let u = (p - 0.5 - duty) / gap;
                bob = peak * (std::f32::consts::PI * u).sin();
            }
        } else {
            bob = (phase * 4.0 * std::f32::consts::PI + 0.5).sin() * 1.2;
        }
        root_delta.z += bob + ground_lift;
    } else if moving {
        // Non-planar locomotion: undulation / scuttle handled in the layers
        // below; add a small body bob.
        root_delta.z += (phase * 4.0 * std::f32::consts::PI).sin() * 0.8 + ground_lift;
    }

    // 2. Act template layer.
    apply_act_layer(def, arch, act, time, act_t, phase, &mut pose, &mut root_delta);

    // 3. Species signature + secondary wave layer.
    let freq = if act == Act::Run { 2.0 } else { 1.0 };
    for (ci, chain) in def.skeleton.chains.iter().enumerate() {
        let n = chain.bones.len().max(1) as f32;
        match chain.kind {
            ChainKind::Tail => {
                let amp = sig(def, "tail_sway", 0.32) * wave_gain * 1.4;
                for (seg, &bi) in chain.bones.iter().enumerate() {
                    let k = (0.3 + 0.7 * (seg as f32 + 1.0) / n);
                    let a = std::f32::consts::PI * 2.0 * phase * freq - seg as f32 * 0.55 + ci as f32 * 0.7;
                    add_rot(&mut pose, bi, V3(0.0, 0.25 * amp * a.cos() * k, amp * a.sin() * k));
                }
            }
            ChainKind::Ear => {
                let amp = sig(def, "ear_twitch", 0.3) * wave_gain * 0.6;
                for (seg, &bi) in chain.bones.iter().enumerate() {
                    let k = if seg == 0 { 1.0 } else { 0.5 };
                    add_rot(
                        &mut pose,
                        bi,
                        V3(0.0, 0.5 * amp * (time * 3.0 + ci as f32).sin(), amp * (time * 7.0 + ci as f32 * 1.3).sin() * k),
                    );
                }
            }
            ChainKind::Tentacle => {
                let amp = sig(def, "arm_travel_wave", 0.5) * wave_gain * 0.5;
                for (seg, &bi) in chain.bones.iter().enumerate() {
                    let k = 0.4 + 0.6 * (seg as f32 + 1.0) / n;
                    let a = std::f32::consts::PI * 2.0 * phase * freq * 1.5 + ci as f32 * 0.8 - seg as f32 * 0.5;
                    add_rot(
                        &mut pose,
                        bi,
                        V3(0.0, 0.35 * amp * (a - 0.6).sin() * k, amp * a.sin() * k),
                    );
                }
            }
            ChainKind::Wing => {
                let amp = 0.35 * wave_gain;
                for (seg, &bi) in chain.bones.iter().enumerate() {
                    let a = time * 10.0 * freq + ci as f32 * 0.5 - seg as f32 * 0.3;
                    add_rot(&mut pose, bi, V3(0.0, amp * 0.7 * a.cos(), amp * a.sin()));
                }
            }
            ChainKind::Fin => {
                let amp = 0.3 * wave_gain;
                for (seg, &bi) in chain.bones.iter().enumerate() {
                    let a = std::f32::consts::PI * 2.0 * phase * freq * 2.0 + ci as f32 * 0.6 - seg as f32 * 0.4;
                    add_rot(&mut pose, bi, V3(0.0, 0.4 * amp * a.cos(), amp * a.sin()));
                }
            }
            ChainKind::Antenna => {
                let amp = sig(def, "antenna_sway", 0.32) * wave_gain * 0.7;
                for (seg, &bi) in chain.bones.iter().enumerate() {
                    let a = time * 6.0 + ci as f32 * 0.9 - seg as f32 * 0.4;
                    add_rot(&mut pose, bi, V3(0.0, 0.25 * amp * a.cos(), amp * a.sin()));
                }
            }
            ChainKind::Trunk => {
                let amp = sig(def, "trunk_sway", 0.35) * wave_gain * 0.6;
                for (seg, &bi) in chain.bones.iter().enumerate() {
                    let k = 0.4 + 0.6 * (seg as f32 + 1.0) / n;
                    let a = time * 2.6 + ci as f32 * 0.7 - seg as f32 * 0.45;
                    add_rot(&mut pose, bi, V3(amp * a.sin() * k, 0.3 * amp * a.cos() * k, 0.0));
                }
            }
            ChainKind::Mane => {
                let amp = sig(def, "mane_wave", 0.38) * wave_gain * 0.7;
                for (seg, &bi) in chain.bones.iter().enumerate() {
                    let k = 0.5 + 0.5 * (seg as f32 + 1.0) / n;
                    let a = time * 4.2 + ci as f32 * 0.8 - seg as f32 * 0.5;
                    add_rot(&mut pose, bi, V3(0.0, 0.3 * amp * a.cos() * k, amp * a.sin() * k));
                }
            }
            ChainKind::Whisker => {
                let amp = sig(def, "whisker_twitch", 0.35) * wave_gain * 0.7;
                for (seg, &bi) in chain.bones.iter().enumerate() {
                    let a = time * 9.0 + ci as f32 * 1.1 - seg as f32 * 0.6;
                    add_rot(&mut pose, bi, V3(0.0, amp * a.sin(), 0.2 * amp * a.cos()));
                }
            }
            ChainKind::Plume => {
                let amp = sig(def, "plume_sway", 0.4) * wave_gain * 0.8;
                for (seg, &bi) in chain.bones.iter().enumerate() {
                    let k = 0.4 + 0.6 * (seg as f32 + 1.0) / n;
                    let a = time * 3.6 + ci as f32 * 0.9 - seg as f32 * 0.45;
                    add_rot(&mut pose, bi, V3(0.0, 0.35 * amp * a.cos() * k, amp * a.sin() * k));
                }
            }
            ChainKind::Spine if matches!(arch, Archetype::Aquatic | Archetype::Serpent) => {
                let base = sig(def, "spine_wave", if arch == Archetype::Serpent { 0.28 } else { 0.2 })
                    * wave_gain;
                for (seg, &bi) in chain.bones.iter().enumerate() {
                    if seg == 0 {
                        continue;
                    }
                    let k = seg as f32 / n;
                    let a = std::f32::consts::PI * 2.0 * phase * freq * 1.6 - seg as f32 * 0.55;
                    add_rot(&mut pose, bi, V3(0.0, 0.05 * base * a.cos() * k, base * a.sin() * k));
                }
            }
            ChainKind::Leg if arch == Archetype::Arachnid => {
                let w = std::f32::consts::PI * 2.0 * phase * freq + ci as f32 * std::f32::consts::PI;
                for (seg, &bi) in chain.bones.iter().enumerate() {
                    let amp = match seg {
                        0 => 0.35,
                        1 => 0.42,
                        _ => 0.38,
                    } * wave_gain;
                    let sign = if seg % 2 == 0 { 1.0 } else { -1.0 };
                    let lift = if seg == 0 { 0.18 * w.sin().max(0.0) } else { 0.0 };
                    add_rot(&mut pose, bi, V3(0.0, lift, sign * amp * w.sin()));
                }
            }
            _ => {}
        }
    }
    // Cephalopod mantle pulse.
    if arch == Archetype::Cephalopod && moving {
        root_delta.z += sig(def, "mantle_pulse", 0.22) * 3.0 * (phase * 4.0 * std::f32::consts::PI).sin();
    }
    // Context-specific lean (kept off leg parents so IK stays exact).
    match context {
        MotionContext::FastTurn => {
            if let Some(h) = bone_index(def, "head") {
                add_rot(&mut pose, h, V3(0.0, 0.0, 0.18 * (time * 2.0).sin()));
            }
        }
        MotionContext::Ledge => {
            if let Some(h) = bone_index(def, "head") {
                add_rot(&mut pose, h, V3(0.0, 0.12, 0.0));
            }
        }
        MotionContext::Interaction => {
            if let Some(h) = bone_index(def, "head") {
                add_rot(&mut pose, h, V3(0.0, -0.06 * (time * 4.0).sin(), 0.0));
            }
        }
        _ => {}
    }
    clamp_pose(def, &mut pose);
    pose.root = root_delta;

    // 4. Planar leg IK against the (possibly breathing/bobbing) interim pose.
    if !leg_targets.is_empty() {
        let interim = forward_kinematics(sk, &pose);
        for t in &leg_targets {
            let chain = t.chain;
            if chain.bones.len() < 3 {
                continue;
            }
            let upper = chain.bones[0];
            let lower = chain.bones[1];
            let paw = chain.bones[2];
            let root_head = interim.bones[upper].head;
            let parent = sk.bones[upper].parent.unwrap_or(upper);
            let parent_y = world_y_angle(interim.bones[parent].rot);
            let ankle = t.target_toe - V3(sk.bones[paw].length, 0.0, 0.0);
            // Link lengths are the joint-to-joint rest offsets along each
            // bone axis (the skeleton keeps a bent rest pose for IK slack).
            let l1 = sk.bones[lower].rest_pos[0].abs();
            let l2 = sk.bones[paw].rest_pos[0].abs();
            let sol = match solve_two_bone_planar(root_head, ankle, l1, l2, t.bend) {
                Some(s) => s,
                None => continue,
            };
            let dir_a = sol.joint - root_head;
            let dir_b = ankle - sol.joint;
            let theta_a = yaw_angle_for_dir(dir_a);
            let theta_b = yaw_angle_for_dir(dir_b);
            let local_a = wrap_angle(theta_a - parent_y - sk.bones[upper].rest_rot[1]);
            let local_b = wrap_angle(theta_b - theta_a - sk.bones[lower].rest_rot[1]);
            let local_c = wrap_angle(0.0 - theta_b - sk.bones[paw].rest_rot[1]);
            set_rot_y(&mut pose, def, upper, local_a);
            set_rot_y(&mut pose, def, lower, local_b);
            set_rot_y(&mut pose, def, paw, local_c);
        }
    }

    // 5. Contacts from the final FK.
    let final_fk: FkFrame = forward_kinematics(sk, &pose);
    let mut contacts: Vec<FootContact> = Vec::new();
    for t in &leg_targets {
        let last = *t.chain.bones.last().unwrap();
        let toe = final_fk.bones[last].tail;
        let residual = (toe - t.target_toe).length();
        contacts.push(FootContact {
            chain: t.chain.name,
            bone: last,
            planted: t.planted,
            target: t.target_toe,
            toe,
            residual,
        });
    }
    (pose, contacts)
}

/// Validates one cell's pose (used by `--motioncoverage` and its negative
/// controls): finite root/locals, within limits, finite FK and bounded world.
pub fn validate_pose(def: &SpeciesDef, pose: &SkeletonPose) -> Vec<String> {
    let mut errs = Vec::new();
    if !(pose.root.x.is_finite() && pose.root.y.is_finite() && pose.root.z.is_finite()) {
        errs.push("root not finite".to_string());
    }
    errs.extend(check_limits(def.skeleton, pose));
    if errs.is_empty() {
        let frame = forward_kinematics(def.skeleton, &pose);
        for (i, b) in frame.bones.iter().enumerate() {
            if !(b.head.x.is_finite()
                && b.head.y.is_finite()
                && b.head.z.is_finite()
                && b.tail.x.is_finite()
                && b.tail.y.is_finite()
                && b.tail.z.is_finite())
            {
                errs.push(format!("bone {} FK not finite", i));
                break;
            }
        }
    }
    errs
}

/// Verifies every registered species × 21 acts × 5 contexts cell: each cell
/// must run without errors, stay within limits and produce a distinct pose
/// trajectory across acts.
pub fn verify_coverage() -> (usize, Vec<String>, Vec<(String, usize, usize)>) {
    let mut errors: Vec<String> = Vec::new();
    let mut ok_cells = 0usize;
    let mut summary: Vec<(String, usize, usize)> = Vec::new();
    for def in SPECIES.iter() {
        let mut act_sigs: Vec<(Act, Vec<f32>)> = Vec::new();
        let mut species_ok = 0usize;
        for act in Act::ALL {
            let mut first_sig: Option<Vec<f32>> = None;
            for ctx in ALL_CONTEXTS {
                let mut stack = MotionStack::new(def);
                stack.set_context(ctx);
                stack.play(act);
                // Restart at t=0 so every act gets the same sampling window.
                stack.act_t = 0.0;
                stack.time = 0.0;
                stack.phase = 0.0;
                let speed = if act == Act::Run { 260.0 } else { 100.0 };
                let mut errs: Vec<String> = Vec::new();
                let mut sig: Vec<f32> = Vec::new();
                for frame in 0..12 {
                    stack.step(1.0 / 60.0, speed);
                    errs.extend(validate_pose(def, &stack.pose));
                    if frame >= 8 {
                        for l in &stack.pose.locals {
                            sig.push(l.rot.x);
                            sig.push(l.rot.y);
                            sig.push(l.rot.z);
                        }
                        sig.push(stack.pose.root.z);
                    }
                }
                if errs.is_empty() {
                    ok_cells += 1;
                    species_ok += 1;
                } else if errors.len() < 24 {
                    errors.push(format!(
                        "{} act={} ctx={}: {}",
                        def.id,
                        act.rawValue(),
                        ctx.name(),
                        errs[0]
                    ));
                }
                if ctx == MotionContext::Flat {
                    first_sig = Some(sig);
                }
            }
            if let Some(sig) = first_sig {
                // Two acts must not be identical across the sampled window.
                for (prev_act, prev_sig) in &act_sigs {
                    if prev_sig.len() == sig.len()
                        && prev_sig.iter().zip(sig.iter()).all(|(a, b)| (a - b).abs() < 1e-5)
                    {
                        errors.push(format!(
                            "{}: acts {:?} and {:?} produce identical poses",
                            def.id, prev_act, act
                        ));
                    }
                }
                act_sigs.push((act, sig));
            }
        }
        summary.push((def.id.to_string(), species_ok, Act::ALL.len() * ALL_CONTEXTS.len()));
    }
    (ok_cells, errors, summary)
}
