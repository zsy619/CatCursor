//! Secondary dynamics chains (M3).
//!
//! Flexible chains declared in a skeleton (`Tail`, `Ear`, `Tentacle`, `Wing`,
//! `Fin`) carry a light spring-damper state per bone, driven by root
//! acceleration, turning and explicit event impulses. The solver uses fixed
//! substeps so it stays stable from 15 fps to 120 fps, couples each link to
//! its parent so motion travels down the chain, and clamps angles to keep the
//! pose inside the skeleton's joint limits.

use crate::math::V3;

use super::registry::SpeciesDef;
use super::skeleton::{ChainKind, SkeletonPose};

#[derive(Clone, Copy, Debug)]
pub struct Driver {
    /// World/local root acceleration in body units per second².
    pub accel: V3,
    pub turn: f32,
    pub speed: f32,
}

impl Default for Driver {
    fn default() -> Self {
        Driver {
            accel: V3(0.0, 0.0, 0.0),
            turn: 0.0,
            speed: 0.0,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct SpringParams {
    pub stiffness: f32,
    pub damping: f32,
    pub gain: f32,
    pub limit: f32,
}

/// Spring parameters per flexible chain kind. Stiffness is tuned so a 2 Hz
/// driver produces a 40–150 ms lag, with damping below critical so an impulse
/// rings briefly and then settles.
pub fn spring_params(kind: ChainKind) -> Option<SpringParams> {
    match kind {
        ChainKind::Tail => Some(SpringParams { stiffness: 320.0, damping: 11.0, gain: 0.0012, limit: 0.9 }),
        ChainKind::Ear => Some(SpringParams { stiffness: 640.0, damping: 15.0, gain: 0.0008, limit: 0.7 }),
        ChainKind::Tentacle => Some(SpringParams { stiffness: 210.0, damping: 9.0, gain: 0.0010, limit: 0.8 }),
        ChainKind::Wing => Some(SpringParams { stiffness: 520.0, damping: 13.0, gain: 0.0016, limit: 0.8 }),
        ChainKind::Fin => Some(SpringParams { stiffness: 260.0, damping: 10.0, gain: 0.0013, limit: 0.8 }),
        ChainKind::Antenna => Some(SpringParams { stiffness: 700.0, damping: 16.0, gain: 0.0007, limit: 0.65 }),
        ChainKind::Trunk => Some(SpringParams { stiffness: 240.0, damping: 10.0, gain: 0.0014, limit: 0.85 }),
        ChainKind::Mane => Some(SpringParams { stiffness: 480.0, damping: 14.0, gain: 0.0011, limit: 0.75 }),
        ChainKind::Whisker => Some(SpringParams { stiffness: 820.0, damping: 18.0, gain: 0.0006, limit: 0.6 }),
        ChainKind::Plume => Some(SpringParams { stiffness: 300.0, damping: 10.0, gain: 0.0014, limit: 0.9 }),
        _ => None,
    }
}

pub fn valid_spring_params(p: &SpringParams) -> bool {
    p.stiffness > 0.0
        && p.damping >= 0.0
        && p.gain >= 0.0
        && p.limit > 0.0
        && p.stiffness.is_finite()
        && p.damping.is_finite()
        && p.gain.is_finite()
        && p.limit.is_finite()
}

#[derive(Clone, Copy, Debug)]
pub struct DynamicLink {
    pub chain: &'static str,
    pub chain_idx: usize,
    pub kind: ChainKind,
    pub bone: usize,
    pub seg: usize,
    pub seg_count: usize,
    pub params: SpringParams,
    pub limit: f32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LinkState {
    pub angle_y: f32,
    pub angle_z: f32,
    pub vel_y: f32,
    pub vel_z: f32,
}

#[derive(Clone, Debug)]
pub struct SecondaryDynamics {
    pub links: Vec<DynamicLink>,
    pub states: Vec<LinkState>,
}

impl SecondaryDynamics {
    pub fn new(def: &SpeciesDef) -> SecondaryDynamics {
        let mut links = Vec::new();
        for (ci, chain) in def.skeleton.chains.iter().enumerate() {
            let Some(params) = spring_params(chain.kind) else {
                continue;
            };
            let n = chain.bones.len();
            for (seg, &bone) in chain.bones.iter().enumerate() {
                // The skeleton's own rot_limits are the outer clamp.
                let sk_limit = def.skeleton.bones[bone].rot_limits[1].abs();
                links.push(DynamicLink {
                    chain: chain.name,
                    chain_idx: ci,
                    kind: chain.kind,
                    bone,
                    seg,
                    seg_count: n.max(1),
                    params,
                    limit: params.limit.min(sk_limit),
                });
            }
        }
        let states = vec![LinkState::default(); links.len()];
        SecondaryDynamics { links, states }
    }

    pub fn link_count(&self) -> usize {
        self.links.len()
    }

    pub fn chain_count(&self) -> usize {
        let mut names: Vec<&str> = Vec::new();
        for l in &self.links {
            if !names.contains(&l.chain) {
                names.push(l.chain);
            }
        }
        names.len()
    }

    /// Adds an angular impulse to every link of the given kind (or all links
    /// when `kind` is None). `direction` is +1 or -1.
    pub fn impulse(&mut self, kind: Option<ChainKind>, strength: f32, direction: f32) {
        if !strength.is_finite() || !direction.is_finite() {
            return;
        }
        let s = strength.clamp(-40.0, 40.0);
        for (i, l) in self.links.iter().enumerate() {
            if let Some(k) = kind {
                if l.kind != k {
                    continue;
                }
            }
            let along = 0.55 + 0.75 * (l.seg as f32 + 1.0) / l.seg_count as f32;
            let st = &mut self.states[i];
            st.vel_z = (st.vel_z + s * along * direction).clamp(-80.0, 80.0);
            st.vel_y = (st.vel_y + s * 0.25 * along * direction).clamp(-80.0, 80.0);
        }
    }

    /// Advances the spring chains by `dt` seconds.
    pub fn step(&mut self, dt: f32, driver: &Driver) {
        if !(dt > 0.0) || !dt.is_finite() {
            return;
        }
        let dt = dt.min(0.1);
        let substeps = ((dt * 240.0).ceil() as usize).max(1);
        let h = dt / substeps as f32;
        let accel = V3(
            if driver.accel.x.is_finite() { driver.accel.x.clamp(-6000.0, 6000.0) } else { 0.0 },
            if driver.accel.y.is_finite() { driver.accel.y.clamp(-6000.0, 6000.0) } else { 0.0 },
            if driver.accel.z.is_finite() { driver.accel.z.clamp(-6000.0, 6000.0) } else { 0.0 },
        );
        let turn = if driver.turn.is_finite() { driver.turn.clamp(-6.0, 6.0) } else { 0.0 };

        for i in 0..self.links.len() {
            let link = self.links[i];
            let p = link.params;
            // Coupling from the parent link so motion travels down the chain.
            let (prev_y, prev_z) = if link.seg > 0 && i > 0 {
                (self.states[i - 1].angle_y, self.states[i - 1].angle_z)
            } else {
                (0.0, 0.0)
            };
            let seg_scale = 0.55 + 0.65 * (link.seg as f32 + 1.0) / link.seg_count as f32;
            let couple_z = if link.kind == ChainKind::Tentacle { 0.55 } else { 0.28 };
            let couple_y = if link.kind == ChainKind::Tentacle { 0.45 } else { 0.22 };
            // Direct drive weakens down the chain so the tip's motion is
            // mostly transmitted through its parents, which makes the phase
            // lag grow from base to tip (the whip effect).
            let direct = 1.0 - 0.6 * (link.seg as f32 / link.seg_count as f32);
            let drive_z = -accel.x * p.gain * seg_scale * direct + turn * 0.35 * direct;
            let drive_y = (-accel.z * p.gain * 0.55 - accel.y * p.gain * 0.35) * seg_scale * direct
                + turn * 0.10 * direct;
            let goal_z = (drive_z + prev_z * couple_z).clamp(-link.limit, link.limit);
            let goal_y = (drive_y + prev_y * couple_y).clamp(-link.limit * 0.7, link.limit * 0.7);
            let mut st = self.states[i];
            for _ in 0..substeps {
                let az = p.stiffness * (goal_z - st.angle_z) - p.damping * st.vel_z;
                let ay = p.stiffness * (goal_y - st.angle_y) - p.damping * st.vel_y;
                st.vel_z = (st.vel_z + az * h).clamp(-60.0, 60.0);
                st.vel_y = (st.vel_y + ay * h).clamp(-60.0, 60.0);
                st.angle_z += st.vel_z * h;
                st.angle_y += st.vel_y * h;
                if st.angle_z > link.limit {
                    st.angle_z = link.limit;
                    st.vel_z = st.vel_z.min(0.0);
                } else if st.angle_z < -link.limit {
                    st.angle_z = -link.limit;
                    st.vel_z = st.vel_z.max(0.0);
                }
                if st.angle_y > link.limit {
                    st.angle_y = link.limit;
                    st.vel_y = st.vel_y.min(0.0);
                } else if st.angle_y < -link.limit {
                    st.angle_y = -link.limit;
                    st.vel_y = st.vel_y.max(0.0);
                }
            }
            self.states[i] = st;
        }
    }

    /// Adds the dynamic angles onto the skeleton pose's chain bones.
    pub fn apply_to_pose(&self, pose: &mut SkeletonPose) {
        for (i, l) in self.links.iter().enumerate() {
            if let Some(local) = pose.locals.get_mut(l.bone) {
                let st = self.states[i];
                local.rot.y += st.angle_y;
                local.rot.z += st.angle_z;
            }
        }
    }
}

/// Number of flexible chain links and chains for one species.
pub fn secondary_stats(def: &SpeciesDef) -> (usize, usize) {
    let mut links = 0usize;
    let mut chains = 0usize;
    for chain in def.skeleton.chains {
        if spring_params(chain.kind).is_some() {
            links += chain.bones.len();
            chains += 1;
        }
    }
    (links, chains)
}

/// Validates all dynamic states: finite and within each link's limit.
pub fn validate_dynamics(dyns: &SecondaryDynamics) -> Vec<String> {
    let mut errs = Vec::new();
    if dyns.links.len() != dyns.states.len() {
        errs.push(format!(
            "link/state count mismatch {} vs {}",
            dyns.links.len(),
            dyns.states.len()
        ));
        return errs;
    }
    for (i, (l, s)) in dyns.links.iter().zip(dyns.states.iter()).enumerate() {
        for (v, name) in [
            (s.angle_y, "angle_y"),
            (s.angle_z, "angle_z"),
            (s.vel_y, "vel_y"),
            (s.vel_z, "vel_z"),
        ] {
            if !v.is_finite() {
                errs.push(format!("link {i} ({}) {name} not finite", l.chain));
                break;
            }
        }
        if s.angle_y.abs() > l.limit + 1e-3 || s.angle_z.abs() > l.limit + 1e-3 {
            errs.push(format!(
                "link {i} ({}) angle ({:.2},{:.2}) exceeds limit {:.2}",
                l.chain, s.angle_y, s.angle_z, l.limit
            ));
        }
    }
    errs
}

/// Registry-wide dynamic statistics: the largest number of flexible links in
/// any one species and the number of distinct flexible chain kinds declared.
pub fn registry_dynamic_stats() -> (usize, usize) {
    let mut max_links = 0usize;
    let mut kinds: Vec<ChainKind> = Vec::new();
    for def in super::registry::SPECIES.iter() {
        let (links, _) = secondary_stats(def);
        max_links = max_links.max(links);
        for c in def.skeleton.chains {
            if spring_params(c.kind).is_some() && !kinds.contains(&c.kind) {
                kinds.push(c.kind);
            }
        }
    }
    (max_links, kinds.len())
}
