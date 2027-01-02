//! Declarative skeleton graph and forward kinematics.
//!
//! This is the M1 foundation of the expression-100× plan: a species declares
//! its bones, parents, rest transforms, limits and chains as data, and the
//! kernel evaluates a pose in 3D instead of a fixed 42-float quadruped
//! layout. The legacy `Pose`/`buildRig` path remains in the app through
//! `kernel::compat`.

use crate::math::V3;

/// A 3×3 row-major rotation matrix.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Mat3(pub [[f32; 3]; 3]);

impl Mat3 {
    pub const IDENTITY: Mat3 = Mat3([[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]);

    pub fn from_euler(r: V3) -> Mat3 {
        let (sx, cx) = r.x.sin_cos();
        let (sy, cy) = r.y.sin_cos();
        let (sz, cz) = r.z.sin_cos();
        // R = Rz * Ry * Rx (XYZ euler applied x then y then z).
        Mat3([
            [cz * cy, cz * sy * sx - sz * cx, cz * sy * cx + sz * sx],
            [sz * cy, sz * sy * sx + cz * cx, sz * sy * cx - cz * sx],
            [-sy, cy * sx, cy * cx],
        ])
    }

    pub fn apply(self, v: V3) -> V3 {
        V3(
            self.0[0][0] * v.x + self.0[0][1] * v.y + self.0[0][2] * v.z,
            self.0[1][0] * v.x + self.0[1][1] * v.y + self.0[1][2] * v.z,
            self.0[2][0] * v.x + self.0[2][1] * v.y + self.0[2][2] * v.z,
        )
    }

    pub fn mul(self, o: Mat3) -> Mat3 {
        let mut out = [[0.0f32; 3]; 3];
        for i in 0..3 {
            for j in 0..3 {
                out[i][j] = self.0[i][0] * o.0[0][j]
                    + self.0[i][1] * o.0[1][j]
                    + self.0[i][2] * o.0[2][j];
            }
        }
        Mat3(out)
    }
}

/// One bone's static description. `parent` must point to an earlier bone
/// (index < own index), which makes the graph acyclic by construction.
#[derive(Clone, Copy, Debug)]
pub struct BoneDef {
    pub name: &'static str,
    pub parent: Option<usize>,
    /// Rest translation from the parent's head, in the parent's local frame.
    pub rest_pos: [f32; 3],
    /// Rest rotation (euler radians) in the parent's local frame.
    pub rest_rot: [f32; 3],
    pub length: f32,
    pub radius: [f32; 2],
    /// Allowed rotation range per axis, in radians.
    pub rot_limits: [f32; 2],
    /// Allowed local translation offset per axis.
    pub offset_limits: [f32; 2],
    /// +1 right/left side, -1 opposite, 0 mid-line.
    pub side: f32,
}

impl BoneDef {
    pub fn rest_head_offset(&self) -> V3 {
        V3(self.rest_pos[0], self.rest_pos[1], self.rest_pos[2])
    }
    pub fn rest_rotation(&self) -> V3 {
        V3(self.rest_rot[0], self.rest_rot[1], self.rest_rot[2])
    }
    pub const fn zero() -> BoneDef {
        BoneDef {
            name: "",
            parent: None,
            rest_pos: [0.0; 3],
            rest_rot: [0.0; 3],
            length: 0.0,
            radius: [0.0, 0.0],
            rot_limits: [-1.0, 1.0],
            offset_limits: [-1.0, 1.0],
            side: 0.0,
        }
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum ChainKind {
    Spine,
    Tail,
    Leg,
    Ear,
    Tentacle,
    Wing,
    Fin,
    Accessory,
    Antenna,
    Trunk,
    Mane,
    Whisker,
    Plume,
}

impl ChainKind {
    pub fn name(self) -> &'static str {
        match self {
            ChainKind::Spine => "spine",
            ChainKind::Tail => "tail",
            ChainKind::Leg => "leg",
            ChainKind::Ear => "ear",
            ChainKind::Tentacle => "tentacle",
            ChainKind::Wing => "wing",
            ChainKind::Fin => "fin",
            ChainKind::Accessory => "accessory",
            ChainKind::Antenna => "antenna",
            ChainKind::Trunk => "trunk",
            ChainKind::Mane => "mane",
            ChainKind::Whisker => "whisker",
            ChainKind::Plume => "plume",
        }
    }
}

/// A named ordered chain of bones, parent-to-child.
#[derive(Clone, Copy, Debug)]
pub struct ChainDef {
    pub name: &'static str,
    pub kind: ChainKind,
    pub bones: &'static [usize],
}

/// One species' skeleton.
#[derive(Clone, Copy, Debug)]
pub struct SkeletonDef {
    pub name: &'static str,
    pub bones: &'static [BoneDef],
    pub chains: &'static [ChainDef],
}

/// A local channel set for one bone: translation offset and euler rotation.
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct LocalPose {
    pub offset: V3,
    pub rot: V3,
}

/// A full skeleton pose: root position plus one local pose per bone.
#[derive(Clone, Debug, Default)]
pub struct SkeletonPose {
    pub root: V3,
    pub locals: Vec<LocalPose>,
}

impl SkeletonPose {
    pub fn new(def: &SkeletonDef) -> SkeletonPose {
        SkeletonPose {
            root: V3(0.0, 0.0, 0.0),
            locals: vec![LocalPose::default(); def.bones.len()],
        }
    }

    pub fn reset(&mut self, def: &SkeletonDef) {
        self.root = V3(0.0, 0.0, 0.0);
        self.locals.clear();
        self.locals.resize(def.bones.len(), LocalPose::default());
    }

    /// All controllable channels: 3 rotations + 3 offsets per bone.
    pub fn dof(&self) -> usize {
        self.locals.len() * 6
    }
}

#[derive(Copy, Clone, Debug, PartialEq)]
pub struct WorldBone {
    pub head: V3,
    pub tail: V3,
    pub rot: Mat3,
}

/// One forward-kinematics result, one entry per bone in definition order.
#[derive(Clone, Debug, Default)]
pub struct FkFrame {
    pub bones: Vec<WorldBone>,
}

impl FkFrame {
    pub fn bone(&self, def: &SkeletonDef, name: &str) -> Option<&WorldBone> {
        def.bones
            .iter()
            .position(|b| b.name == name)
            .and_then(|i| self.bones.get(i))
    }
}

/// Evaluates the skeleton pose in world space.
pub fn forward_kinematics(def: &SkeletonDef, pose: &SkeletonPose) -> FkFrame {
    let n = def.bones.len();
    let mut out = vec![
        WorldBone {
            head: V3(0.0, 0.0, 0.0),
            tail: V3(0.0, 0.0, 0.0),
            rot: Mat3::IDENTITY,
        };
        n
    ];
    for i in 0..n {
        let b = &def.bones[i];
        let local = pose.locals.get(i).copied().unwrap_or_default();
        let local_pos = b.rest_head_offset() + local.offset;
        let local_rot = b.rest_rotation() + local.rot;
        let (head, parent_rot) = match b.parent {
            Some(p) if p < i => {
                let pw = out[p];
                (pw.head + pw.rot.apply(local_pos), pw.rot)
            }
            _ => (pose.root + local_pos, Mat3::IDENTITY),
        };
        let rot = parent_rot.mul(Mat3::from_euler(local_rot));
        let tail = head + rot.apply(V3(b.length, 0.0, 0.0));
        out[i] = WorldBone { head, tail, rot };
    }
    FkFrame { bones: out }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct SkeletonStats {
    pub bone_count: usize,
    pub dof: usize,
    pub chain_count: usize,
    pub chain_bones: usize,
    pub max_chain_len: usize,
    pub max_depth: usize,
}

/// Validates a skeleton definition: topological parents, finite rest values,
/// sensible limits, unique names, valid parent-to-child chains.
pub fn validate_skeleton(def: &SkeletonDef) -> Result<SkeletonStats, Vec<String>> {
    let mut errors: Vec<String> = Vec::new();
    if def.bones.is_empty() {
        errors.push(format!("{}: has no bones", def.name));
        return Err(errors);
    }
    let mut names: Vec<&str> = Vec::new();
    let mut depths: Vec<usize> = vec![0; def.bones.len()];
    let mut roots = 0usize;
    for (i, b) in def.bones.iter().enumerate() {
        if b.name.is_empty() {
            errors.push(format!("{}: bone {} has no name", def.name, i));
        } else if names.contains(&b.name) {
            errors.push(format!("{}: duplicate bone name '{}'", def.name, b.name));
        } else {
            names.push(b.name);
        }
        match b.parent {
            None => {
                roots += 1;
                depths[i] = 0;
            }
            Some(p) => {
                if p >= i {
                    errors.push(format!(
                        "{}: bone {} '{}' has parent {} (must be earlier than child; cycle)",
                        def.name, i, b.name, p
                    ));
                } else {
                    depths[i] = depths[p] + 1;
                }
            }
        }
        for (v, label) in [
            (b.rest_pos, "rest_pos"),
            (b.rest_rot, "rest_rot"),
        ] {
            for x in v {
                if !x.is_finite() {
                    errors.push(format!("{}: bone '{}' {} is not finite", def.name, b.name, label));
                }
            }
        }
        if !b.length.is_finite() || b.length < 0.0 {
            errors.push(format!("{}: bone '{}' has invalid length {}", def.name, b.name, b.length));
        }
        for r in b.radius {
            if !r.is_finite() || r < 0.0 {
                errors.push(format!("{}: bone '{}' has invalid radius", def.name, b.name));
            }
        }
        if !(b.rot_limits[0].is_finite()
            && b.rot_limits[1].is_finite()
            && b.rot_limits[0] <= b.rot_limits[1])
        {
            errors.push(format!("{}: bone '{}' has invalid rot_limits", def.name, b.name));
        }
        if !(b.offset_limits[0].is_finite()
            && b.offset_limits[1].is_finite()
            && b.offset_limits[0] <= b.offset_limits[1])
        {
            errors.push(format!("{}: bone '{}' has invalid offset_limits", def.name, b.name));
        }
    }
    if roots == 0 {
        errors.push(format!("{}: no root bone", def.name));
    }
    let mut chain_names: Vec<&str> = Vec::new();
    let mut used: Vec<usize> = Vec::new();
    let mut max_chain_len = 0usize;
    let mut chain_bones = 0usize;
    for c in def.chains {
        if c.name.is_empty() {
            errors.push(format!("{}: chain has no name", def.name));
        } else if chain_names.contains(&c.name) {
            errors.push(format!("{}: duplicate chain '{}'", def.name, c.name));
        } else {
            chain_names.push(c.name);
        }
        if c.bones.is_empty() {
            errors.push(format!("{}: chain '{}' has no bones", def.name, c.name));
            continue;
        }
        max_chain_len = max_chain_len.max(c.bones.len());
        chain_bones += c.bones.len();
        for (k, &bi) in c.bones.iter().enumerate() {
            if bi >= def.bones.len() {
                errors.push(format!(
                    "{}: chain '{}' references missing bone {}",
                    def.name, c.name, bi
                ));
                continue;
            }
            if used.contains(&bi) {
                errors.push(format!(
                    "{}: bone '{}' belongs to more than one chain",
                    def.name, def.bones[bi].name
                ));
            } else {
                used.push(bi);
            }
            if k > 0 {
                let prev = c.bones[k - 1];
                if def.bones[bi].parent != Some(prev) {
                    errors.push(format!(
                        "{}: chain '{}' is not parent-to-child at '{}'",
                        def.name, c.name, def.bones[bi].name
                    ));
                }
            }
        }
    }
    let stats = SkeletonStats {
        bone_count: def.bones.len(),
        dof: def.bones.len() * 6,
        chain_count: def.chains.len(),
        chain_bones,
        max_chain_len,
        max_depth: depths.iter().copied().max().unwrap_or(0),
    };
    if errors.is_empty() {
        Ok(stats)
    } else {
        Err(errors)
    }
}

/// Tests whether a pose stays inside every declared joint and offset limit.
pub fn check_limits(def: &SkeletonDef, pose: &SkeletonPose) -> Vec<String> {
    let mut errors = Vec::new();
    if pose.locals.len() != def.bones.len() {
        errors.push(format!(
            "{}: pose has {} locals for {} bones",
            def.name,
            pose.locals.len(),
            def.bones.len()
        ));
        return errors;
    }
    for (i, b) in def.bones.iter().enumerate() {
        let l = pose.locals[i];
        for (v, axis) in [(l.rot.x, "rot.x"), (l.rot.y, "rot.y"), (l.rot.z, "rot.z")] {
            if !v.is_finite() {
                errors.push(format!("{}: {} {axis} not finite", b.name, i));
            } else if v < b.rot_limits[0] - 1e-4 || v > b.rot_limits[1] + 1e-4 {
                errors.push(format!(
                    "{}: {axis} {:.3} outside [{:.2}, {:.2}]",
                    b.name, v, b.rot_limits[0], b.rot_limits[1]
                ));
            }
        }
        for (v, axis) in [(l.offset.x, "offset.x"), (l.offset.y, "offset.y"), (l.offset.z, "offset.z")] {
            if !v.is_finite() {
                errors.push(format!("{}: {} {axis} not finite", b.name, i));
            } else if v < b.offset_limits[0] - 1e-4 || v > b.offset_limits[1] + 1e-4 {
                errors.push(format!(
                    "{}: {axis} {:.2} outside [{:.2}, {:.2}]",
                    b.name, v, b.offset_limits[0], b.offset_limits[1]
                ));
            }
        }
    }
    errors
}
