//! The rig: turns a pose and a style into the list of rounded bones the shader draws.
//!
//! Ported from `Sources/Rig.swift`. The geometry is written exactly as the Swift
//! code was, so the two can be compared line by line.

use crate::math::*;
use crate::pose::{EyeMode, Pose};
use crate::species::SpeciesProfile;
use crate::style::{Accessory, Animal, Crest, Style, TailKind};

/// Canvas: 240 x 220 units, ground point of the cat at (120, 58), y up.
pub const canvasW: f32 = 240.0;
pub const canvasH: f32 = 220.0;
/// The point on the canvas where the ground under the animal is.
pub const originU: V2 = V2 { x: 120.0, y: 58.0 };

const camS: f32 = 0.42;
const camC: f32 = 0.9075; // camera looks down about 25 degrees

/// One rounded bone, already projected to the screen.
#[repr(C)]
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct Prim {
    /// x, y, depth, radius
    pub a: V4,
    pub b: V4,
    /// shadow end points on the ground
    pub sh: V4,
    /// "back of the cat" direction in view space, w = blend softness
    pub up: V4,
    /// part, t0, t1, which ear (1 or -1)
    pub info: V4,
    /// screen-space bounds x0,y0,x1,y1, used to reject pixels early
    pub bb: V4,
    /// kernel render fields: primitive kind, material, pattern, layer mask.
    /// Zero for legacy rig primitives (which keeps the old shader path exact).
    pub kind: V4,
}

/// The uniforms the shader reads, in the order it reads them.
#[repr(C)]
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct Uniforms {
    /// px per unit, height px, prim count, time
    pub view: V4,
    pub headC: V4,
    pub headF: V4,
    pub headL: V4,
    pub headU: V4,
    pub fur: V4,
    pub fur2: V4,
    pub eye: V4,
    pub pupil: V4,
    pub outline: V4,
    pub line: V4,
    pub inner: V4,
    pub acc: V4,
    /// pattern, outline width, eye mode, eye open
    pub p1: V4,
    /// mouth, spinner (-1 = none), nose, eye size
    pub p2: V4,
    /// shadow alpha, pupil size, animal, unused
    pub p3: V4,
    /// coat pattern again (float), tail kind, crest kind, unused
    pub p4: V4,
    /// union screen bounds x0,y0,x1,y1
    pub bbox: V4,
    /// visible area in canvas units (w, h, 0, 0)
    pub viewport: V4,
}

/// The part of the body a primitive belongs to.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum Part {
    Body,
    Neck,
    Head,
    Foreleg,
    Forelow,
    Hindleg,
    Hindlow,
    Paw,
    Ear,
    Tail,
    Acc,
    White,
    Muzzle,
    Spike,
    Plate,
    Frill,
    Horn,
    Fin,
    Comb,
    Beak,
    Wattle,
    Plume,
    Shell,
    Leaf,
    Claw,
    Snout,
    Hoof,
    BirdLeg,
    Nostril,
}

impl Part {
    /// The number the shader knows this part by.
    pub fn rawValue(&self) -> f32 {
        *self as i32 as f32
    }
    /// The same number, in the crate's usual spelling.
    pub fn raw_value(&self) -> f32 {
        self.rawValue()
    }
    /// The part a raw number stands for.
    pub fn from_raw_value(v: f32) -> Option<Part> {
        let i = v as i32;
        if i < 0 {
            return None;
        }
        Some(match i {
            0 => Part::Body,
            1 => Part::Neck,
            2 => Part::Head,
            3 => Part::Foreleg,
            4 => Part::Forelow,
            5 => Part::Hindleg,
            6 => Part::Hindlow,
            7 => Part::Paw,
            8 => Part::Ear,
            9 => Part::Tail,
            10 => Part::Acc,
            11 => Part::White,
            12 => Part::Muzzle,
            13 => Part::Spike,
            14 => Part::Plate,
            15 => Part::Frill,
            16 => Part::Horn,
            17 => Part::Fin,
            18 => Part::Comb,
            19 => Part::Beak,
            20 => Part::Wattle,
            21 => Part::Plume,
            22 => Part::Shell,
            23 => Part::Leaf,
            24 => Part::Claw,
            25 => Part::Snout,
            26 => Part::Hoof,
            27 => Part::BirdLeg,
            28 => Part::Nostril,
            _ => return None,
        })
    }
}

/// One frame of the rig: everything the renderer needs to draw a character.
#[derive(Clone, Debug, Default)]
pub struct RigFrame {
    pub prims: Vec<Prim>,
    /// How high the lower end of each primitive is above the ground, in world
    /// units, in the same order as `prims`.
    ///
    /// The ground is a plane, so this is the only honest way to ask whether a
    /// foot is touching it: on the screen the near feet are lower than the far
    /// ones. It lives beside the primitives rather than inside them, because
    /// the primitive buffer is copied straight into the shader and the two
    /// layouts have to match exactly.
    pub groundHeights: Vec<f32>,
    /// The same primitives in world space, with the part they belong to.
    ///
    /// The screen-space primitives are what the shader draws, but a
    /// measurement of the animal's own proportions has to be made in three
    /// dimensions: the camera foreshortens the body, so a picture of an
    /// animal cannot tell how long it really is. This array is beside the
    /// primitives rather than inside them, for the same reason the ground
    /// heights are: the primitive buffer is copied straight into the shader
    /// and the two layouts have to match exactly.
    pub worldPts: Vec<(V3, V3, f32, Part)>,
    pub u: Uniforms,
    pub head: V2,
    pub earTop: V2,
    pub paw: V2,
    pub bones: Vec<Vec<V2>>,
    /// Whether the bone chains need to be computed this frame.
    pub wantBones: bool,
    /// Whether the measurement arrays (`groundHeights`, `worldPts`) are wanted.
    /// The drawing path does not read them, and filling them every frame cost
    /// an append and a 40-byte tuple per bone. They are only kept for the
    /// checks and the measurement tool.
    pub collectMetrics: bool,
}

impl RigFrame {
    /// The ground heights, in the crate's usual spelling.
    pub fn ground_heights(&self) -> &[f32] {
        &self.groundHeights
    }
    /// The world-space primitives, in the crate's usual spelling.
    pub fn world_pts(&self) -> &[(V3, V3, f32, Part)] {
        &self.worldPts
    }
    /// Whether the bone chains are wanted, in the crate's usual spelling.
    pub fn want_bones(&self) -> bool {
        self.wantBones
    }
    /// Whether the measurement arrays are wanted, in the crate's usual spelling.
    pub fn collect_metrics(&self) -> bool {
        self.collectMetrics
    }
    /// The top of the ears, in the crate's usual spelling.
    pub fn ear_top(&self) -> V2 {
        self.earTop
    }
}

/// Projects a point on the ground onto the screen.
pub fn projectGround(x: f32, y: f32) -> V2 {
    V2(x, y * camS)
}

/// The colour a hex string stands for, as the shader wants it.
pub fn hex_rgba(h: &str) -> V4 {
    let v = u32::from_str_radix(h, 16).unwrap_or(0);
    V4(
        ((v >> 16) & 255) as f32 / 255.0,
        ((v >> 8) & 255) as f32 / 255.0,
        (v & 255) as f32 / 255.0,
        1.0,
    )
}

/// The state the rig is built in: the transforms every bone goes through.
pub(crate) struct RigCtx<'a> {
    pub out: RigFrame,
    pub pose: Pose,
    pub s: &'a Style,
    pub eyes: EyeMode,
    pub spinner: f32,
    pub time: f32,
    pub shadow: f32,
    pub speed: f32,
    pub gait: f32,
    pub phase: f32,
    // camera
    ch: f32,
    sh: f32,
    cx: f32,
    sx: f32,
    cy: f32,
    sy: f32,
    rolling: bool,
    pivot: f32,
    // head frame
    pub F: V3,
    pub L: V3,
    pub U: V3,
    pub hs: f32,
    // torso
    pub dorsal: V3,
    pub hr: f32,
    pub cr: f32,
}

impl<'a> RigCtx<'a> {
    fn rot(&self, v: V3) -> V3 {
        if !self.rolling {
            return v;
        }
        let a = V3(v.x * self.cy + v.z * self.sy, v.y, -v.x * self.sy + v.z * self.cy);
        V3(a.x, a.y * self.cx - a.z * self.sx, a.y * self.sx + a.z * self.cx)
    }

    pub fn world(&self, p: V3) -> V3 {
        let mut q = p;
        q.z -= self.pivot;
        q = self.rot(q);
        q.z += self.pivot;
        // Squash shortens the body vertically. It must not scale x: a planted
        // paw is placed at a fixed world x by the stride, and scaling x around
        // the origin would drag it sideways once per frame (visible as foot
        // slip in --measure).
        q.y *= 1.0 - self.pose.squash * 0.5;
        q.z = q.z * (1.0 + self.pose.squash) + self.pose.lift;
        V3(q.x * self.ch - q.y * self.sh, q.x * self.sh + q.y * self.ch, q.z)
    }

    pub fn viewDir(&self, d: V3) -> V3 {
        let q = self.rot(d);
        let w = V3(q.x * self.ch - q.y * self.sh, q.x * self.sh + q.y * self.ch, q.z);
        V3(w.x, w.y * camS + w.z * camC, -w.y * camC + w.z * camS)
    }

    pub fn proj(&self, w: V3) -> V3 {
        V3(
            w.x + originU.x,
            w.y * camS + w.z * camC + originU.y,
            -w.y * camC + w.z * camS,
        )
    }

    pub fn ground(&self, w: V3) -> V2 {
        V2(
            w.x + w.z * 0.24 + originU.x,
            (w.y - w.z * 0.02) * camS + originU.y - 1.0,
        )
    }

    pub fn flat(&self, p: V3) -> V2 {
        let q = self.proj(self.world(p));
        V2(q.x, q.y)
    }

    /// A point in the head's own frame.
    pub fn H(&self, f: f32, l: f32, u: f32) -> V3 {
        self.pose.head + (self.F * f + self.L * l + self.U * u) * self.hs
    }

    /// The one bone primitive that everything else is built from.
    pub fn add_raw(
        &mut self,
        a: V3,
        ra: f32,
        b: V3,
        rb: f32,
        part: Part,
        k: f32,
        up: V3,
        t0: f32,
        t1: f32,
        side: f32,
    ) {
        let wa = self.world(a);
        let wb = self.world(b);
        let pa = self.proj(wa);
        let pb = self.proj(wb);
        let ga = self.ground(wa);
        let gb = self.ground(wb);
        let u = self.viewDir(up);
        // Screen bounds of the capsule, grown by the blend softness so smin() stays continuous.
        let g = k + 2.5;
        let x0 = min(pa.x, pb.x) - max(ra, rb) - g;
        let x1 = max(pa.x, pb.x) + max(ra, rb) + g;
        let y0 = min(pa.y, pb.y) - max(ra, rb) - g;
        let y1 = max(pa.y, pb.y) + max(ra, rb) + g;
        self.out.prims.push(Prim {
            a: V4(pa.x, pa.y, pa.z, ra),
            b: V4(pb.x, pb.y, pb.z, rb),
            sh: V4(ga.x, ga.y, gb.x, gb.y),
            up: V4(u.x, u.y, u.z, k),
            info: V4(part.rawValue(), t0, t1, side),
            bb: V4(x0, y0, x1, y1),
            kind: V4(0.0, 0.0, 0.0, 0.0),
        });
        if self.out.collectMetrics {
            self.out.groundHeights.push(min(wa.z, wb.z));
            self.out.worldPts.push((wa, wb, max(ra, rb), part));
        }
    }

    pub fn add(&mut self, a: V3, ra: f32, b: V3, rb: f32, part: Part, k: f32) {
        self.add_raw(a, ra, b, rb, part, k, V3(0.0, 0.0, 1.0), 0.0, 1.0, 0.0);
    }
    pub fn add_up(&mut self, a: V3, ra: f32, b: V3, rb: f32, part: Part, k: f32, up: V3) {
        self.add_raw(a, ra, b, rb, part, k, up, 0.0, 1.0, 0.0);
    }
    pub fn add_t0(&mut self, a: V3, ra: f32, b: V3, rb: f32, part: Part, k: f32, t0: f32) {
        self.add_raw(a, ra, b, rb, part, k, V3(0.0, 0.0, 1.0), t0, 1.0, 0.0);
    }
    pub fn add_t1(&mut self, a: V3, ra: f32, b: V3, rb: f32, part: Part, k: f32, t1: f32) {
        self.add_raw(a, ra, b, rb, part, k, V3(0.0, 0.0, 1.0), 0.0, t1, 0.0);
    }
    pub fn add_t(&mut self, a: V3, ra: f32, b: V3, rb: f32, part: Part, k: f32, t0: f32, t1: f32) {
        self.add_raw(a, ra, b, rb, part, k, V3(0.0, 0.0, 1.0), t0, t1, 0.0);
    }
    pub fn add_side(&mut self, a: V3, ra: f32, b: V3, rb: f32, part: Part, k: f32, side: f32) {
        self.add_raw(a, ra, b, rb, part, k, V3(0.0, 0.0, 1.0), 0.0, 1.0, side);
    }
    pub fn add_up_t0(&mut self, a: V3, ra: f32, b: V3, rb: f32, part: Part, k: f32, up: V3, t0: f32) {
        self.add_raw(a, ra, b, rb, part, k, up, t0, 1.0, 0.0);
    }
    pub fn add_up_t1(&mut self, a: V3, ra: f32, b: V3, rb: f32, part: Part, k: f32, up: V3, t1: f32) {
        self.add_raw(a, ra, b, rb, part, k, up, 0.0, t1, 0.0);
    }
    pub fn add_up_t(&mut self, a: V3, ra: f32, b: V3, rb: f32, part: Part, k: f32, up: V3, t0: f32, t1: f32) {
        self.add_raw(a, ra, b, rb, part, k, up, t0, t1, 0.0);
    }
    pub fn add_up_side(&mut self, a: V3, ra: f32, b: V3, rb: f32, part: Part, k: f32, up: V3, side: f32) {
        self.add_raw(a, ra, b, rb, part, k, up, 0.0, 1.0, side);
    }
    pub fn add_up_t_side(
        &mut self,
        a: V3,
        ra: f32,
        b: V3,
        rb: f32,
        part: Part,
        k: f32,
        up: V3,
        t0: f32,
        t1: f32,
        side: f32,
    ) {
        self.add_raw(a, ra, b, rb, part, k, up, t0, t1, side);
    }
    pub fn add_full(
        &mut self,
        a: V3,
        ra: f32,
        b: V3,
        rb: f32,
        part: Part,
        k: f32,
        up: V3,
        t0: f32,
        t1: f32,
        side: f32,
    ) {
        self.add_raw(a, ra, b, rb, part, k, up, t0, t1, side);
    }

    /// Legs: shoulder -> knee -> paw.
    pub fn leg(&mut self, root: V3, paw: V3, front: bool) {
        let bend: f32 = if front { -2.0 } else { 4.0 };
        let knee = simd_mix(root, paw, 0.52) + V3(bend, 0.0, 0.0);
        let foot = paw + V3(3.2, 0.0, 0.0);
        let upper = if front { Part::Foreleg } else { Part::Hindleg };
        let lower = if front { Part::Forelow } else { Part::Hindlow };
        self.add_t1(root, if front { 8.0 } else { 9.4 }, knee, 6.7, upper, 6.0, 0.5);
        self.add_t0(knee, 6.7, paw, 6.0, lower, 4.0, 0.5);
        self.add(paw, 6.2, foot, 6.0, Part::Paw, 2.0);
        if self.out.wantBones {
            let chain = vec![
                self.flat(root),
                self.flat(knee),
                self.flat(paw),
                self.flat(foot),
            ];
            self.out.bones.push(chain);
        }
    }
}

/// Builds the whole character.
pub fn buildRig(
    poseIn: &Pose,
    s: &Style,
    heading: f32,
    eyes: EyeMode,
    spinner: f32,
    time: f32,
    shadow: f32,
    bones: bool,
    speed: f32,
    gait: f32,
    phase: f32,
    metrics: bool,
) -> RigFrame {
    let mut out = RigFrame::default();
    // A character is built from a few dozen rounded bones. Reserving the space
    // up front stops the list from being reallocated and copied several times
    // on every frame.
    out.prims.reserve(120);
    // The bone chains are only needed for the "Show Bones" overlay, so they are not
    // computed at all in the normal render path.
    out.wantBones = bones;
    out.collectMetrics = metrics;
    let mut pose = *poseIn;
    if s.animal == Animal::Corgi {
        pose.hip.z = max(14.0, pose.hip.z - 8.5);
        pose.chest.z = max(15.0, pose.chest.z - 8.0);
        pose.head.z = max(24.0, pose.head.z - 7.5);
        pose.hip.x -= 3.5;
        pose.chest.x += 2.5;
        pose.head.x += 2.0;
    }
    let ch = cos(heading);
    let sh = sin(heading);
    let cx = cos(pose.rollX);
    let sx = sin(pose.rollX);
    let cy = cos(pose.rollY);
    let sy = sin(pose.rollY);
    let pivot: f32 = 23.0;
    let rolling = abs(pose.rollX) > 0.01 || abs(pose.rollY) > 0.01;

    // Head frame
    let cyaw = cos(pose.headYaw);
    let syaw = sin(pose.headYaw);
    let cp = cos(pose.headPitch);
    let sp = sin(pose.headPitch);
    let cr2 = cos(pose.headRoll);
    let sr = sin(pose.headRoll);
    let F = V3(cyaw * cp, syaw * cp, sp);
    let L0 = V3(-syaw, cyaw, 0.0);
    let U0 = simd_cross(F, L0);
    let L = L0 * cr2 + U0 * sr;
    let U = U0 * cr2 - L0 * sr;
    let hs = s.head * 1.1;

    // Torso
    let axis = simd_normalize(pose.chest - pose.hip);
    let dorsal = simd_normalize(V3(-axis.z, 0.0, axis.x) + V3(0.0, 0.0, 0.001));
    let hr = pose.hipR * s.chub;
    let cr = pose.chestR * s.chub;

    let mut ctx = RigCtx {
        out,
        pose,
        s,
        eyes,
        spinner,
        time,
        shadow,
        speed,
        gait,
        phase,
        ch,
        sh,
        cx,
        sx,
        cy,
        sy,
        rolling,
        pivot,
        F,
        L,
        U,
        hs,
        dorsal,
        hr,
        cr,
    };

    // Catalogue species draw their own torso from the profile, so the default
    // mammal capsule would fill in a spider's waist or a sheep's fleece.
    if s.animal.is_bespoke() {
        ctx.add_up(pose.hip, hr, pose.chest, cr, Part::Body, 0.0, dorsal);
    }

    let neckEnd = simd_mix(pose.chest, pose.head, 0.6);

    // The 50 catalogue species are built from their declarative profile instead of
    // bespoke branches, so their bodies stay in step with the shared rig.
    if !s.animal.is_bespoke() {
        let prof: SpeciesProfile = s.animal.profile();
        let wantBones = ctx.out.wantBones;
        let profileBones =
            crate::rig_profile::buildProfileBody(&mut ctx, prof, wantBones, speed, gait, phase);
        if wantBones {
            ctx.out.bones.extend(profileBones);
        }
        // The face is drawn by the shader in the head's own frame, and the
        // shader needs to know how big that head really is. A catalogue
        // animal's head is scaled by its profile, so the frame has to use
        // the profile's size and not the generic one, or the eyes and the
        // muzzle of every catalogue animal are drawn at the wrong size.
        let R = prof.head_radius_base() * s.head * prof.head_size * 1.1;
        let tailKind = s.resolved_tail();
        let crest = s.resolved_crest();
        drawAccessories(&mut ctx);
        finishRig(&mut ctx, Some(R), None, tailKind, crest);
        return ctx.out;
    }

    if s.animal.is_bird() {
        // Birds: a rooster has a short, feathered neck; a goose has a long, slim S-curved neck
        // that rises from the chest, bows back, then curves forward into the small head.
        if s.animal == Animal::Goose {
            let c = pose.chest;
            let h = pose.head;
            let pts: [(V3, f32); 5] = [
                (c + V3(1.0, 0.0, 2.0), 8.2 * hs),
                (simd_mix(c, h, 0.30) + V3(-5.5, 0.0, 0.0), 6.2 * hs),
                (simd_mix(c, h, 0.58) + V3(-4.5, 0.0, 0.0), 5.3 * hs),
                (simd_mix(c, h, 0.82) + V3(0.5, 0.0, 0.0), 4.9 * hs),
                (h + V3(-1.0, 0.0, -6.0) * hs, 5.2 * hs),
            ];
            for i in 1..pts.len() {
                let t0 = (i - 1) as f32 / 4.0;
                let t1 = i as f32 / 4.0;
                ctx.add_up_t(
                    pts[i - 1].0,
                    pts[i - 1].1,
                    pts[i].0,
                    pts[i].1,
                    Part::Neck,
                    4.0,
                    dorsal,
                    t0,
                    t1,
                );
            }
        } else {
            let c = pose.chest;
            ctx.add_up_t(
                c + V3(0.0, 0.0, 2.0),
                cr * 0.78,
                simd_mix(c, pose.head, 0.6) + V3(1.0, 0.0, 0.0),
                10.5 * hs,
                Part::Neck,
                7.0,
                dorsal,
                0.0,
                0.6,
            );
            ctx.add_up_t(
                simd_mix(c, pose.head, 0.6) + V3(1.0, 0.0, 0.0),
                10.5 * hs,
                pose.head + V3(-1.0, 0.0, -7.0) * hs,
                8.5 * hs,
                Part::Neck,
                6.0,
                dorsal,
                0.6,
                1.0,
            );
        }
    } else if s.animal.is_giraffe() {
        // A giraffe's neck is a long, slightly S-curved chain of four tapering links.
        let c = pose.chest;
        let h = pose.head;
        let pts: [(V3, f32); 5] = [
            (c + V3(2.0, 0.0, 3.0), 8.0 * hs),
            (simd_mix(c, h, 0.30) + V3(-3.0, 0.0, 0.0), 6.6 * hs),
            (simd_mix(c, h, 0.60) + V3(-2.5, 0.0, 0.0), 5.6 * hs),
            (simd_mix(c, h, 0.86) + V3(1.0, 0.0, 0.0), 5.0 * hs),
            (h + V3(-1.0, 0.0, -4.0) * hs, 4.6 * hs),
        ];
        for i in 1..pts.len() {
            let t0 = (i - 1) as f32 / 4.0;
            let t1 = i as f32 / 4.0;
            ctx.add_up_t(
                pts[i - 1].0,
                pts[i - 1].1,
                pts[i].0,
                pts[i].1,
                Part::Neck,
                5.0,
                dorsal,
                t0,
                t1,
            );
        }
    } else {
        ctx.add_up(pose.chest, cr * 0.92, neckEnd, 13.0 * hs, Part::Neck, 9.0, dorsal);
    }

    let R = 19.0 * hs;
    if s.animal.is_bird() {
        // Birds have proportionally smaller, rounder heads than mammals.
        if s.animal == Animal::Goose {
            ctx.add_up(
                ctx.H(-2.0, 0.0, 1.0),
                10.2 * hs,
                ctx.H(3.0, 0.0, -1.5),
                9.2 * hs,
                Part::Head,
                5.0,
                U,
            );
        } else if s.animal == Animal::Penguin {
            ctx.add_up(
                ctx.H(-1.5, 0.0, 2.0),
                14.5 * hs,
                ctx.H(2.5, 0.0, -2.0),
                13.8 * hs,
                Part::Head,
                6.0,
                U,
            );
        } else if s.animal == Animal::Owl {
            ctx.add_up(
                ctx.H(-1.0, 0.0, 2.0),
                16.5 * hs,
                ctx.H(2.5, 0.0, -2.0),
                15.8 * hs,
                Part::Head,
                7.0,
                U,
            );
        } else {
            ctx.add_up(
                ctx.H(-1.5, 0.0, 1.5),
                12.5 * hs,
                ctx.H(3.0, 0.0, -2.5),
                11.0 * hs,
                Part::Head,
                6.0,
                U,
            );
        }
    } else if s.animal == Animal::Dolphin {
        // Rounded dolphin melon forehead
        ctx.add_up(
            ctx.H(-2.0, 0.0, 2.5),
            16.2 * hs,
            ctx.H(5.5, 0.0, 0.5),
            13.0 * hs,
            Part::Head,
            7.0,
            U,
        );
    } else if s.animal == Animal::Turtle {
        ctx.add_up(
            ctx.H(-1.0, 0.0, 1.5),
            12.8 * hs,
            ctx.H(3.0, 0.0, -1.5),
            11.4 * hs,
            Part::Head,
            6.0,
            U,
        );
    } else if s.animal == Animal::Giraffe {
        // A giraffe's head is small and narrow, carried at the top of a very long neck.
        ctx.add_up(
            ctx.H(-1.5, 0.0, 1.0),
            12.5 * hs,
            ctx.H(3.0, 0.0, -2.0),
            11.0 * hs,
            Part::Head,
            5.0,
            U,
        );
    } else if s.animal == Animal::Crab {
        // A crab's carapace is a broad, flat shield; the head merges into it.
        ctx.add_up(
            ctx.H(-3.0, 0.0, 1.0),
            12.5 * hs,
            ctx.H(2.0, 0.0, -1.0),
            11.5 * hs,
            Part::Head,
            5.0,
            U,
        );
        // A crab's carapace is wider than it is tall, so the shell reads as a
        // flat shield rather than a round mammal body.
        for side in [1.0f32, -1.0] {
            ctx.add_up(
                pose.hip + V3(0.0, side * 9.0, -1.0),
                8.5 * s.chub,
                pose.chest + V3(1.0, side * 10.0, -1.0),
                8.8 * s.chub,
                Part::Body,
                4.0,
                dorsal,
            );
        }
    } else if s.animal == Animal::Frog {
        // A frog has a wide, flat, wedge-shaped head with bulging eyes on top.
        ctx.add_up(
            ctx.H(-3.0, 0.0, 0.5),
            14.0 * hs,
            ctx.H(4.0, 0.0, -2.5),
            11.5 * hs,
            Part::Head,
            6.0,
            U,
        );
    } else if s.animal == Animal::Squirrel {
        ctx.add_up(
            ctx.H(-1.5, 0.0, 1.5),
            13.5 * hs,
            ctx.H(3.0, 0.0, -2.0),
            12.2 * hs,
            Part::Head,
            6.0,
            U,
        );
    } else if s.animal == Animal::Pig {
        // A pig's head is a rounded wedge with a big flat snout disc at the front.
        ctx.add_up(
            ctx.H(-1.5, 0.0, 1.5),
            14.5 * hs,
            ctx.H(3.5, 0.0, -2.5),
            12.5 * hs,
            Part::Head,
            6.0,
            U,
        );
    } else if s.animal == Animal::Hedgehog {
        // A hedgehog's face tapers to a fine pointy snout.
        ctx.add_up(
            ctx.H(-1.5, 0.0, 1.5),
            13.0 * hs,
            ctx.H(3.0, 0.0, -2.5),
            11.5 * hs,
            Part::Head,
            6.0,
            U,
        );
    } else if s.animal == Animal::Shark {
        ctx.add_up(
            ctx.H(-2.0, 0.0, 1.5),
            16.5 * hs,
            ctx.H(4.0, 0.0, -2.5),
            13.5 * hs,
            Part::Head,
            7.0,
            U,
        );
    } else if s.animal == Animal::Seal {
        ctx.add_up(
            ctx.H(-1.5, 0.0, 1.5),
            16.8 * hs,
            ctx.H(2.5, 0.0, -2.5),
            15.2 * hs,
            Part::Head,
            7.0,
            U,
        );
    } else {
        ctx.add_up(
            ctx.H(-1.5, 0.0, 2.0),
            18.0 * hs,
            ctx.H(3.0, 0.0, -3.0),
            16.0 * hs,
            Part::Head,
            8.0,
            U,
        );
    }

    if s.animal == Animal::Fox || s.animal == Animal::Dog {
        let len = if s.animal == Animal::Fox { 23.0 } else { 19.0 };
        let tipR = if s.animal == Animal::Fox { 3.2 } else { 7.0 };
        ctx.add_up(
            ctx.H(8.0, 0.0, -6.0),
            10.0 * hs,
            ctx.H(len, 0.0, -7.0),
            tipR * hs,
            Part::Muzzle,
            5.0,
            U,
        );
    }
    if s.animal == Animal::Bear {
        ctx.add_up(
            ctx.H(8.0, 0.0, -6.0),
            9.0 * hs,
            ctx.H(15.0, 0.0, -6.0),
            7.0 * hs,
            Part::Muzzle,
            3.0,
            U,
        );
    }
    if s.animal == Animal::Panda {
        ctx.add_up(
            ctx.H(8.0, 0.0, -6.0),
            8.5 * hs,
            ctx.H(14.0, 0.0, -6.5),
            6.5 * hs,
            Part::Muzzle,
            3.0,
            U,
        );
    }
    if s.animal == Animal::Redpanda {
        ctx.add_up(
            ctx.H(8.0, 0.0, -6.0),
            8.0 * hs,
            ctx.H(16.0, 0.0, -7.0),
            4.6 * hs,
            Part::Muzzle,
            4.0,
            U,
        );
    }
    if s.animal.is_dino() {
        // Long reptile snout; the T-Rex has the heaviest one, the pink dino a short cute one.
        let len: f32 = if s.animal == Animal::Trex {
            25.0
        } else if s.animal == Animal::Pinkdino {
            18.0
        } else {
            21.0
        };
        let tip: f32 = if s.animal == Animal::Trex {
            7.2
        } else if s.animal == Animal::Triceratops {
            5.2
        } else {
            6.0
        };
        ctx.add_up(
            ctx.H(7.0, 0.0, -5.0),
            11.0 * hs,
            ctx.H(len, 0.0, -7.5),
            tip * hs,
            Part::Muzzle,
            4.5,
            U,
        );
    }
    if s.animal.is_fish() {
        // A fish has a blunt snout instead of a furry muzzle, and gill slits behind it.
        ctx.add_up(
            ctx.H(6.0, 0.0, -4.0),
            11.0 * hs,
            ctx.H(15.0, 0.0, -6.0),
            7.0 * hs,
            Part::Muzzle,
            3.5,
            U,
        );
    }
    if s.animal == Animal::Giraffe {
        // A long, tapering muzzle with a dark nose bridge.
        ctx.add_up(
            ctx.H(7.0, 0.0, -3.5),
            8.5 * hs,
            ctx.H(20.0, 0.0, -5.5),
            5.0 * hs,
            Part::Muzzle,
            3.5,
            U,
        );
    }
    if s.animal == Animal::Pig {
        // The famous flat pink snout disc.
        //
        // A pig's snout is a flat round plate on the end of its face, not a
        // ball. Drawn as one fat capsule it swallowed the nostrils and read
        // as a snout of a dog, so it is built from a fan of narrow bars
        // side by side, each of them a little shorter than the one beside
        // it, which together make a flat oval.
        let bars: [(f32, f32, f32); 5] = [
            (-8.5, 1.9, 14.0),
            (-4.5, 2.5, 15.5),
            (0.0, 2.8, 16.2),
            (4.5, 2.5, 15.5),
            (8.5, 1.9, 14.0),
        ];
        for &(y, r, xEnd) in bars.iter() {
            ctx.add_up(
                ctx.H(11.5, y, -4.6),
                r * hs,
                ctx.H(xEnd, y, -5.0),
                r * 0.9 * hs,
                Part::Snout,
                2.2,
                U,
            );
        }
        // The two nostrils are dark slits in the middle of the pink disc.
        // They are their own part, so they can be their own colour, and
        // they stand a little proud of the disc so they are not buried in
        // it.
        for side in [1.0f32, -1.0] {
            ctx.add_up(
                ctx.H(17.4, side * 2.6, -4.2),
                1.5 * hs,
                ctx.H(18.2, side * 2.6, -4.6),
                1.2 * hs,
                Part::Nostril,
                0.9,
                U,
            );
        }
    }
    if s.animal == Animal::Crab {
        // Two big pincers held in front of the face, each a two-segment claw.
        for side in [1.0f32, -1.0] {
            let base = ctx.H(8.0, side * 10.0, -5.0);
            let knuckle = base + V3(6.0, side * 4.0, 3.0);
            ctx.add_up(base, 6.2 * hs, knuckle, 5.2 * hs, Part::Claw, 2.2, U);
            ctx.add_up(
                knuckle,
                5.2 * hs,
                knuckle + V3(9.0, side * 3.0, 3.5),
                3.0 * hs,
                Part::Claw,
                1.8,
                U,
            );
            ctx.add_up(
                knuckle + V3(9.0, side * 3.0, 3.5),
                3.0 * hs,
                knuckle + V3(14.0, side * 2.4, 8.0),
                1.0 * hs,
                Part::Claw,
                1.3,
                U,
            );
        }
    }
    if s.animal == Animal::Frog {
        // A wide mouth line and two bulging eye bumps on top of the head.
        ctx.add_up(
            ctx.H(9.0, 0.0, -3.0),
            6.0 * hs,
            ctx.H(17.0, 0.0, -4.5),
            4.6 * hs,
            Part::Muzzle,
            2.5,
            U,
        );
        for side in [1.0f32, -1.0] {
            ctx.add_up(
                ctx.H(-1.0, side * 8.5, 8.5),
                5.4 * hs,
                ctx.H(-1.0, side * 9.5, 9.0),
                5.2 * hs,
                Part::Acc,
                1.5,
                U,
            );
        }
    }
    if s.animal == Animal::Squirrel {
        // A short, blunt muzzle.
        ctx.add_up(
            ctx.H(7.5, 0.0, -4.5),
            7.0 * hs,
            ctx.H(14.5, 0.0, -5.5),
            5.0 * hs,
            Part::Muzzle,
            3.0,
            U,
        );
    }
    if s.animal == Animal::Hedgehog {
        // A fine pointed snout.
        ctx.add_up(
            ctx.H(8.0, 0.0, -4.0),
            5.2 * hs,
            ctx.H(18.0, 0.0, -5.0),
            1.6 * hs,
            Part::Muzzle,
            2.0,
            U,
        );
    }
    if s.animal == Animal::Shark {
        // Sleek pointed shark snout extending forward from the head.
        ctx.add_up(
            ctx.H(6.0, 0.0, -2.0),
            11.2 * hs,
            ctx.H(23.5, 0.0, -4.8),
            3.4 * hs,
            Part::Muzzle,
            3.5,
            U,
        );
    }
    if s.animal == Animal::Seal {
        // Plump, rounded white seal muzzle with soft whisker-pad cheeks.
        ctx.add_up(
            ctx.H(7.5, 0.0, -5.5),
            8.0 * hs,
            ctx.H(14.5, 0.0, -6.5),
            6.0 * hs,
            Part::Muzzle,
            3.0,
            U,
        );
        for side in [1.0f32, -1.0] {
            ctx.add_up(
                ctx.H(8.5, side * 3.8, -6.5),
                5.2 * hs,
                ctx.H(12.5, side * 4.5, -7.2),
                4.6 * hs,
                Part::Muzzle,
                2.5,
                U,
            );
        }
    }
    if s.animal == Animal::Capybara {
        // Iconic boxy/long chill capybara snout + a tangerine with a tiny green leaf on its head!
        ctx.add_up(
            ctx.H(6.5, 0.0, -2.5),
            12.2 * hs,
            ctx.H(20.0, 0.0, -4.5),
            9.4 * hs,
            Part::Muzzle,
            4.5,
            U,
        );
        let orange = ctx.H(-1.0, 0.0, 19.2);
        ctx.add_up(
            orange,
            6.2 * hs,
            orange + U * 0.9 * hs,
            6.0 * hs,
            Part::Acc,
            0.8,
            U,
        );
        ctx.add_up(
            orange + U * 5.8 * hs,
            1.4 * hs,
            orange + U * 8.4 * hs + L * 4.4 * hs,
            1.8 * hs,
            Part::Leaf,
            0.6,
            U,
        );
    }
    if s.animal == Animal::Corgi {
        ctx.add_up(
            ctx.H(7.5, 0.0, -5.5),
            9.5 * hs,
            ctx.H(19.0, 0.0, -6.8),
            5.2 * hs,
            Part::Muzzle,
            4.0,
            U,
        );
    }
    if s.animal == Animal::Dolphin {
        // Slender smiling bottlenose dolphin rostrum jutting cleanly below the melon forehead.
        ctx.add_up(
            ctx.H(9.5, 0.0, -4.8),
            5.5 * hs,
            ctx.H(29.0, 0.0, -6.2),
            2.3 * hs,
            Part::Muzzle,
            2.2,
            U,
        );
    }
    if s.animal == Animal::Giraffe {
        // Two ossicones: the little knobbed horns on top of a giraffe's skull.
        for side in [1.0f32, -1.0] {
            ctx.add_up(
                ctx.H(-1.0, side * 4.5, 12.0),
                2.6 * hs,
                ctx.H(-2.0, side * 5.5, 21.0),
                1.6 * hs,
                Part::Horn,
                1.0,
                F,
            );
            ctx.add_up(
                ctx.H(-2.0, side * 5.5, 21.0),
                2.4 * hs,
                ctx.H(-2.5, side * 5.5, 23.5),
                2.2 * hs,
                Part::Horn,
                1.2,
                F,
            );
        }
    }
    if s.animal == Animal::Penguin {
        // Neat pointed orange penguin beak.
        ctx.add_up(
            ctx.H(9.5, 0.0, -2.2),
            4.6 * hs,
            ctx.H(22.0, 0.0, -5.5),
            0.9 * hs,
            Part::Beak,
            1.2,
            U,
        );
    }
    if s.animal == Animal::Owl {
        // Small sharp yellow owl beak tucked neatly between the big golden eyes.
        ctx.add_up(
            ctx.H(11.0, 0.0, -2.5),
            3.4 * hs,
            ctx.H(17.5, 0.0, -6.8),
            0.7 * hs,
            Part::Beak,
            1.0,
            U,
        );
        // Two perky owl ear tufts (plumicorns)
        for side in [1.0f32, -1.0] {
            ctx.add_up(
                ctx.H(-1.0, side * 11.5, 11.5),
                4.2 * hs,
                ctx.H(-3.0, side * 15.5, 20.5 * s.ears),
                1.4 * hs,
                Part::Plume,
                1.8,
                F,
            );
        }
    }
    if s.animal == Animal::Rooster {
        // Short, pointed yellow beak: a cone from the face to a sharp tip.
        ctx.add_up(
            ctx.H(7.5, 0.0, -2.2),
            4.2 * hs,
            ctx.H(20.5, 0.0, -6.2),
            0.55 * hs,
            Part::Beak,
            1.2,
            U,
        );
        // Comb: four serrated lobes whose roots sit inside the crown and whose tips rise well above it.
        let lobes: [(f32, f32, f32); 4] = [
            (-8.0, 9.0, 3.2),
            (-2.8, 13.0, 3.8),
            (2.6, 12.2, 3.7),
            (7.4, 8.6, 3.1),
        ];
        for &(fx, hgt, rad) in lobes.iter() {
            let base = ctx.H(fx, 0.0, 7.2);
            ctx.add_up(
                base,
                rad * hs,
                base + U * hgt * hs - F * 0.8 * hs,
                rad * 0.38 * hs,
                Part::Comb,
                1.1,
                L,
            );
        }
        // Wattles: two red lobes hanging symmetrically under the beak.
        for side in [1.0f32, -1.0] {
            ctx.add_up(
                ctx.H(10.2, side * 1.6, -7.2),
                2.8 * hs,
                ctx.H(9.4, side * 2.0, -15.5),
                2.3 * hs,
                Part::Wattle,
                1.0,
                U,
            );
        }
    } else if s.animal == Animal::Goose {
        // Broad, flat orange goose bill, slightly wider toward the tip, plus a small basal knob.
        ctx.add_up(
            ctx.H(6.0, 0.0, -3.6),
            3.0 * hs,
            ctx.H(21.5, 0.0, -4.8),
            2.4 * hs,
            Part::Beak,
            1.2,
            U,
        );
        ctx.add_up(
            ctx.H(6.5, 3.6 * hs, -3.6),
            2.2 * hs,
            ctx.H(21.0, 4.4 * hs, -4.8),
            1.8 * hs,
            Part::Beak,
            1.6,
            U,
        );
        ctx.add_up(
            ctx.H(6.5, -3.6 * hs, -3.6),
            2.2 * hs,
            ctx.H(21.0, -4.4 * hs, -4.8),
            1.8 * hs,
            Part::Beak,
            1.6,
            U,
        );
        ctx.add_up(
            ctx.H(5.2, 0.0, 0.6),
            3.2 * hs,
            ctx.H(8.0, 0.0, 3.4),
            2.6 * hs,
            Part::Beak,
            1.6,
            U,
        );
    }

    // Ears
    let e = s.ears;
    let back = pose.earBack;
    for side in [1.0f32, -1.0] {
        match s.animal {
            Animal::Trex | Animal::Triceratops | Animal::Stegosaurus | Animal::Pinkdino => {
                // dinosaurs have no ears; crests and horns replace them
            }
            Animal::Panda => {
                ctx.add_up_side(
                    ctx.H(-2.0, side * 13.0, 12.0),
                    7.6 * e,
                    ctx.H(-3.0 - 4.0 * back, side * 15.5, 18.0),
                    7.6 * e,
                    Part::Ear,
                    2.0,
                    F,
                    side,
                );
            }
            Animal::Bunny => {
                let flop = 0.12 + back * 0.7;
                let mid = ctx.H(-3.0 - 18.0 * flop, side * 9.0, 12.0 + 22.0 * e);
                let tip = ctx.H(
                    -4.0 - 46.0 * flop,
                    side * (11.0 + 6.0 * flop),
                    10.0 + 46.0 * e * (1.0 - flop * 0.5),
                );
                ctx.add_up_t_side(
                    ctx.H(-1.0, side * 7.0, 11.0),
                    6.0,
                    mid,
                    7.2,
                    Part::Ear,
                    5.0,
                    F,
                    0.0,
                    0.5,
                    side,
                );
                ctx.add_up_t_side(mid, 7.2, tip, 3.6, Part::Ear, 3.0, F, 0.5, 1.0, side);
            }
            Animal::Bear => {
                ctx.add_up_side(
                    ctx.H(-2.0, side * 12.0, 12.0),
                    7.0 * e,
                    ctx.H(-3.0 - 4.0 * back, side * 14.0, 17.0),
                    7.0 * e,
                    Part::Ear,
                    2.0,
                    F,
                    side,
                );
            }
            Animal::Dog => {
                ctx.add_up_t_side(
                    ctx.H(-2.0, side * 13.0, 12.0),
                    6.0,
                    ctx.H(-3.0 - 6.0 * back, side * 20.0, 6.0),
                    7.5 * e,
                    Part::Ear,
                    3.0,
                    F,
                    0.0,
                    0.5,
                    side,
                );
                ctx.add_up_t_side(
                    ctx.H(-3.0 - 6.0 * back, side * 20.0, 6.0),
                    7.5 * e,
                    ctx.H(-2.0 - 12.0 * back, side * 21.0, 6.0 - 15.0 * e),
                    6.0 * e,
                    Part::Ear,
                    2.0,
                    F,
                    0.5,
                    1.0,
                    side,
                );
            }
            Animal::Fish => {
                // Pectoral fins sit where ears would be: a broad base at the gills that
                // tapers to a soft trailing tip that swishes with the swimming motion.
                let swing = sin(time * 3.2 + side * 1.7) * 2.2;
                ctx.add_up(
                    ctx.H(-2.0, side * 11.0, -4.0),
                    9.5 * e,
                    ctx.H(-13.0 - 6.0 * back, side * (23.0 + swing), -10.0 - 5.0 * e),
                    3.4 * e,
                    Part::Fin,
                    4.0,
                    F,
                );
            }
            Animal::Capybara => {
                // Small rounded ears set back high on the chill capybara head
                ctx.add_up_side(
                    ctx.H(-4.5, side * 11.5, 11.5),
                    5.0 * e,
                    ctx.H(-6.5 - 3.0 * back, side * 13.5, 14.8),
                    4.4 * e,
                    Part::Ear,
                    2.0,
                    F,
                    side,
                );
            }
            Animal::Corgi => {
                // Iconic huge upright triangular corgi ears!
                let tall = (29.0 - 6.0 * back) * e * (1.0 - pose.tuck * 0.45);
                let mid = ctx.H(-2.5 - 4.0 * back, side * (12.5 + 2.0 * back), 9.0 + tall * 0.52);
                let tip = ctx.H(-4.5 - 10.0 * back, side * (16.5 + 5.0 * back), 9.0 + tall);
                ctx.add_up_t_side(
                    ctx.H(-2.0, side * 9.5, 7.0),
                    11.5,
                    mid,
                    7.6,
                    Part::Ear,
                    5.0,
                    F,
                    0.0,
                    0.5,
                    side,
                );
                ctx.add_up_t_side(
                    mid,
                    7.6,
                    tip,
                    1.8 + pose.tuck * 2.5,
                    Part::Ear,
                    4.0,
                    F,
                    0.5,
                    1.0,
                    side,
                );
            }
            Animal::Crab => {
                // A crab has stalked eyes instead of ears; the eye stalks are drawn as thin legs.
            }
            Animal::Frog => {
                // Frogs have no ears at all: their tympanum sits flush on the head.
            }
            Animal::Squirrel => {
                // Tall, rounded squirrel ears with a slight tuft.
                ctx.add_up_side(
                    ctx.H(-2.0, side * 9.5, 10.0),
                    6.5 * e,
                    ctx.H(-3.0 - 3.0 * back, side * 11.5, 19.0),
                    5.4 * e,
                    Part::Ear,
                    2.0,
                    F,
                    side,
                );
            }
            Animal::Pig => {
                // Floppy triangular pig ears.
                ctx.add_up_side(
                    ctx.H(-2.0, side * 11.0, 9.0),
                    6.0 * e,
                    ctx.H(-5.0 - 4.0 * back, side * 16.5, -4.0),
                    4.4 * e,
                    Part::Ear,
                    2.2,
                    F,
                    side,
                );
            }
            Animal::Hedgehog => {
                // Tiny round hedgehog ears, mostly hidden by the spines.
                ctx.add_up_side(
                    ctx.H(-2.0, side * 10.0, 9.0),
                    4.0 * e,
                    ctx.H(-3.0 - 2.0 * back, side * 11.5, 12.0),
                    3.4 * e,
                    Part::Ear,
                    2.0,
                    F,
                    side,
                );
            }
            Animal::Giraffe => {
                // Small, leaf-shaped giraffe ears set high on the skull.
                ctx.add_up_side(
                    ctx.H(-3.0, side * 8.5, 9.0),
                    4.6 * e,
                    ctx.H(-5.0 - 3.0 * back, side * 10.5, 14.0),
                    3.6 * e,
                    Part::Ear,
                    2.0,
                    F,
                    side,
                );
            }
            Animal::Shark | Animal::Seal | Animal::Dolphin | Animal::Turtle | Animal::Rooster
            | Animal::Goose | Animal::Penguin | Animal::Owl => {
                // marine animals and birds have no external ears
            }
            _ => {
                // Two bones, wide in the middle, for a leaf shape instead of a spike.
                let tall = (24.0 - 6.0 * back) * e * (1.0 - pose.tuck * 0.55);
                let mid = ctx.H(-2.5 - 4.0 * back, side * (11.0 + 2.0 * back), 9.0 + tall * 0.5);
                let tip = ctx.H(-4.0 - 11.0 * back, side * (13.0 + 6.0 * back), 9.0 + tall);
                ctx.add_up_t_side(
                    ctx.H(-2.0, side * 9.0, 7.0),
                    10.5,
                    mid,
                    6.9,
                    Part::Ear,
                    6.0,
                    F,
                    0.0,
                    0.5,
                    side,
                );
                ctx.add_up_t_side(
                    mid,
                    6.9,
                    tip,
                    1.5 + pose.tuck * 3.0,
                    Part::Ear,
                    5.0,
                    F,
                    0.5,
                    1.0,
                    side,
                );
            }
        }
    }

    // Legs: shoulder -> knee -> paw
    if s.animal.is_crab() {
        // Eight jointed legs fan out sideways from the carapace, plus two eyestalks.
        // The legs are drawn from the body rather than from the pose, so they
        // step themselves: each one gives back the distance the body covers
        // while it is planted, so it stays over the ground.
        let drift: f32 = if speed > 0.0 { speed / max(0.2, gait) } else { 0.0 };
        for i in 0..8 {
            let side: f32 = if i < 4 { 1.0 } else { -1.0 };
            let k = (i % 4) as f32;
            let root = pose.hip + V3(8.0 - k * 5.0, side * (hr * 0.78), 0.0 + k * 0.8);
            let knee = root + V3(8.0 - k * 6.2, side * (20.0 + k * 3.6), 6.0);
            // The crab scuttles sideways, so the legs give back sideways travel.
            let back = drift * frac(phase + k * 0.22 + if side > 0.0 { 0.0 } else { 0.12 });
            // Fan the legs around the shell, forward and back as well as out,
            // so they stay separate instead of collapsing into one rear spike.
            let foot = root + V3(14.0 - k * 12.5, side * (40.0 + k * 6.8) - back, 1.0);
            ctx.add_t1(root, 4.6, knee, 3.2, Part::Foreleg, 1.5, 0.5);
            ctx.add_t0(knee, 3.2, foot, 1.7, Part::Forelow, 1.3, 0.5);
            if ctx.out.wantBones {
                let chain = vec![ctx.flat(root), ctx.flat(knee), ctx.flat(foot)];
                ctx.out.bones.push(chain);
            }
        }
        // Two long eyestalks rising from the front of the carapace.
        for side in [1.0f32, -1.0] {
            let base = pose.chest + V3(8.0, side * 4.5, 3.0);
            ctx.add_up(
                base,
                1.8,
                base + V3(3.0, side * 2.0, 12.0),
                2.6,
                Part::Claw,
                1.5,
                U,
            );
        }
    } else if s.animal.is_frog() {
        // A frog's hind legs are enormous folded haunches; the front pair is small.
        for (side, paw) in [(1.0f32, pose.fl), (-1.0f32, pose.fr)] {
            let root = pose.chest + V3(2.0, side * 5.0, -4.0);
            let knee = V3(root.x - 6.0, root.y + side * 5.0, 6.0);
            ctx.add_t1(root, 4.4, knee, 3.4, Part::Foreleg, 3.0, 0.5);
            ctx.add_t0(knee, 3.4, paw, 2.8, Part::Forelow, 2.0, 0.5);
            ctx.add(paw, 3.4, paw + V3(5.0, 0.0, -1.0), 3.0, Part::Paw, 1.5);
        }
        for (side, paw) in [(1.0f32, pose.hl), (-1.0f32, pose.hr)] {
            // A frog's thigh bulges far out sideways, which is its most recognisable shape.
            let root = pose.hip + V3(3.0, side * 6.0, -2.0);
            let thigh = V3(root.x - 1.0, root.y + side * 15.0, 15.0);
            let knee = V3(root.x - 7.0, root.y + side * 13.0, 8.0);
            let shin = V3(paw.x - 3.0, paw.y + side * 3.0, 5.0);
            ctx.add_t1(root, 9.5, thigh, 8.0, Part::Hindleg, 4.0, 0.4);
            ctx.add_t(thigh, 8.0, knee, 5.4, Part::Hindleg, 3.0, 0.4, 0.75);
            ctx.add_t0(knee, 5.4, shin, 3.6, Part::Hindlow, 2.5, 0.75);
            ctx.add(shin, 4.0, paw + V3(8.0, 0.0, -1.0), 3.0, Part::Paw, 1.5);
            if ctx.out.wantBones {
                let chain = vec![
                    ctx.flat(root),
                    ctx.flat(thigh),
                    ctx.flat(knee),
                    ctx.flat(shin),
                    ctx.flat(paw),
                ];
                ctx.out.bones.push(chain);
            }
        }
    } else if s.animal.is_squirrel() {
        // A squirrel sits up on its haunches; the front paws are held close to the chest.
        for (side, paw) in [(1.0f32, pose.fl), (-1.0f32, pose.fr)] {
            let root = pose.chest + V3(1.0, side * 5.5, -3.0);
            let elbow = V3(root.x + 4.0, root.y + side * 3.5, -8.0);
            ctx.add_t1(root, 3.6, elbow, 3.0, Part::Foreleg, 2.5, 0.5);
            ctx.add_t0(elbow, 3.0, paw, 2.6, Part::Forelow, 2.0, 0.5);
            ctx.add(paw, 3.0, paw + V3(4.0, 0.0, -1.0), 2.6, Part::Paw, 1.5);
        }
        for (side, paw) in [(1.0f32, pose.hl), (-1.0f32, pose.hr)] {
            let root = pose.hip + V3(0.0, side * 6.0, -3.0);
            let knee = V3(root.x - 4.0, root.y + side * 4.5, 9.0);
            ctx.add_t1(root, 7.2, knee, 5.4, Part::Hindleg, 3.5, 0.5);
            ctx.add_t0(knee, 5.4, paw, 3.6, Part::Hindlow, 2.5, 0.5);
            ctx.add(paw, 4.4, paw + V3(6.0, 0.0, -1.0), 3.4, Part::Paw, 1.5);
            if ctx.out.wantBones {
                let chain = vec![ctx.flat(root), ctx.flat(knee), ctx.flat(paw)];
                ctx.out.bones.push(chain);
            }
        }
    } else if s.animal.is_giraffe() {
        // A giraffe has four very long, very thin legs ending in small hooves.
        for (side, paw) in [(1.0f32, pose.fl), (-1.0f32, pose.fr)] {
            let root = pose.chest + V3(0.0, side * 6.0, -3.0);
            let knee = V3(root.x + 2.0, root.y + side * 2.0, -2.0);
            ctx.add_t1(root, 3.4, knee, 2.4, Part::Foreleg, 2.0, 0.5);
            ctx.add_t0(knee, 2.4, paw, 1.8, Part::Forelow, 1.5, 0.5);
            ctx.add(paw, 2.4, paw + V3(3.0, 0.0, 0.0), 2.2, Part::Hoof, 1.2);
        }
        for (side, paw) in [(1.0f32, pose.hl), (-1.0f32, pose.hr)] {
            let root = pose.hip + V3(-1.0, side * 6.0, -3.0);
            let knee = V3(root.x - 2.0, root.y + side * 2.0, -2.0);
            ctx.add_t1(root, 3.6, knee, 2.6, Part::Hindleg, 2.0, 0.5);
            ctx.add_t0(knee, 2.6, paw, 2.0, Part::Hindlow, 1.5, 0.5);
            ctx.add(paw, 2.6, paw + V3(-3.0, 0.0, 0.0), 2.4, Part::Hoof, 1.2);
        }
    } else if s.animal.is_bird() {
        // Two slender bird legs only, coloured like the beak (orange / yellow), with toes or a webbed foot.
        for (side, paw) in [(1.0f32, pose.hl), (-1.0f32, pose.hr)] {
            let root = pose.hip + V3(2.0, side * 5.5, -6.0);
            let ankle = V3(paw.x - 1.0, paw.y, paw.z + 3.5);
            ctx.add(root, 3.6, ankle, 2.3, Part::Beak, 2.0);
            ctx.add(
                ankle,
                2.3,
                V3(paw.x, paw.y, max(paw.z, 1.6)),
                2.0,
                Part::Beak,
                1.5,
            );
            let fx = paw.x;
            let fy = paw.y;
            let fz: f32 = 1.4;
            if s.animal == Animal::Goose || s.animal == Animal::Penguin {
                // Webbed foot: three toes joined by a flat web.
                ctx.add(
                    V3(fx - 1.0, fy, fz),
                    3.2,
                    V3(fx + 9.0, fy, fz - 0.4),
                    4.6,
                    Part::Beak,
                    2.0,
                );
                for t in [-1.0f32, 0.0, 1.0] {
                    ctx.add(
                        V3(fx + 1.0, fy, fz),
                        1.3,
                        V3(fx + 10.0, fy + t * 4.2, fz - 0.5),
                        0.9,
                        Part::Beak,
                        1.0,
                    );
                }
            } else {
                for t in [-1.0f32, 0.0, 1.0] {
                    ctx.add(
                        V3(fx, fy, fz),
                        1.5,
                        V3(fx + 8.5, fy + t * 3.6, fz - 0.4),
                        0.8,
                        Part::Beak,
                        1.0,
                    );
                }
                // back toe
                ctx.add(
                    V3(fx, fy, fz),
                    1.3,
                    V3(fx - 4.5, fy, fz - 0.2),
                    0.7,
                    Part::Beak,
                    1.0,
                );
            }
            if ctx.out.wantBones {
                let chain = vec![ctx.flat(root), ctx.flat(ankle), ctx.flat(paw)];
                ctx.out.bones.push(chain);
            }
        }
    } else if !s.animal.is_ocean() {
        ctx.leg(pose.chest + V3(0.0, 6.0, -3.0), pose.fl, true);
        ctx.leg(pose.chest + V3(0.0, -6.0, -3.0), pose.fr, true);
        ctx.leg(pose.hip + V3(-1.0, 7.0, -3.0), pose.hl, false);
        ctx.leg(pose.hip + V3(-1.0, -7.0, -3.0), pose.hr, false);
    }

    if s.animal.is_fish() {
        // A fish has no legs. The front pair becomes pectoral fins (see above) and the
        // lower body carries a pair of small pelvic fins plus a single anal fin.
        for side in [1.0f32, -1.0] {
            let p = pose.hip + V3(-1.0, side * 7.0, -3.0);
            ctx.add_up(
                p,
                5.5,
                p + V3(-6.0, side * 5.0, -7.0),
                2.2,
                Part::Fin,
                3.0,
                V3(0.0, 0.0, 1.0),
            );
        }
        let a = pose.hip + V3(-1.0, 0.0, -3.0) - V3(0.0, 0.0, 4.0);
        ctx.add_up(
            a,
            6.5,
            a + V3(-9.0, 0.0, -13.0),
            2.0,
            Part::Fin,
            3.0,
            V3(0.0, 1.0, 0.0),
        );
    }

    if s.animal == Animal::Shark {
        // Wide swept-back triangular pectoral fins + small lower pelvic fins.
        let swing = sin(time * 3.8) * 2.4;
        for side in [1.0f32, -1.0] {
            let flap = if side > 0.0 { pose.fl.z } else { pose.fr.z };
            let root = pose.chest + V3(3.0, side * (cr * 0.68), -6.0);
            let mid = pose.chest + V3(-5.0, side * (cr * 0.95 + 11.0 * e), -11.0 + flap * 0.5);
            let tip = pose.chest
                + V3(
                    -16.0,
                    side * (cr * 0.95 + 20.0 * e + swing * side),
                    -13.0 + flap * 0.9,
                );
            ctx.add_up(root, 6.8 * e, mid, 4.6 * e, Part::Fin, 3.0, V3(0.0, 0.0, 1.0));
            ctx.add_up(mid, 4.6 * e, tip, 1.5 * e, Part::Fin, 2.0, V3(0.0, 0.0, 1.0));
            ctx.add_up(
                root + V3(-7.0, 0.0, -1.0),
                4.5 * e,
                mid,
                3.6 * e,
                Part::Fin,
                2.5,
                V3(0.0, 0.0, 1.0),
            );
            let pv = pose.hip + V3(2.0, side * (hr * 0.55), -7.0);
            ctx.add_up(
                pv,
                4.2,
                pv + V3(-9.0, side * 7.0, -5.0),
                1.4,
                Part::Fin,
                2.0,
                V3(0.0, 0.0, 1.0),
            );
        }
    }

    if s.animal == Animal::Dolphin {
        // Curved sleek dolphin pectoral flippers
        let swing = sin(time * 3.8) * 2.2;
        for side in [1.0f32, -1.0] {
            let root = pose.chest + V3(3.0, side * (cr * 0.68), -6.0);
            let mid = pose.chest + V3(-4.0, side * (cr * 0.90 + 10.0 * e), -11.0);
            let tip = pose.chest + V3(
                -14.0,
                side * (cr * 0.90 + 17.0 * e + swing * side),
                -13.0,
            );
            ctx.add_up(root, 5.8 * e, mid, 4.0 * e, Part::Fin, 2.8, V3(0.0, 0.0, 1.0));
            ctx.add_up(mid, 4.0 * e, tip, 1.4 * e, Part::Fin, 1.8, V3(0.0, 0.0, 1.0));
        }
    }

    if s.animal == Animal::Turtle {
        // Large domed emerald-green carapace shell riding over the torso
        let shBack = pose.hip + V3(-4.5, 0.0, 5.0);
        let shFront = pose.chest + V3(-3.5, 0.0, 5.5);
        ctx.add_up(
            shBack,
            19.0 * s.chub,
            shFront,
            19.5 * s.chub,
            Part::Shell,
            4.5,
            dorsal,
        );
        for side in [1.0f32, -1.0] {
            ctx.add_up(
                shBack + V3(2.0, side * 9.0 * s.chub, -3.5),
                11.0 * s.chub,
                shFront + V3(-1.0, side * 9.0 * s.chub, -3.5),
                11.0 * s.chub,
                Part::Shell,
                4.0,
                dorsal,
            );
        }
        // Wide flat paddle-shaped front flippers that row while moving
        for (side, paw) in [(1.0f32, pose.fl), (-1.0f32, pose.fr)] {
            let root = pose.chest + V3(5.0, side * (cr * 0.72), -4.0);
            let fwd = (paw.x - 12.0) * 0.85;
            let lift = max(0.0, paw.z - 4.0) * 0.7;
            let mid = pose.chest + V3(
                2.0 + fwd,
                side * (cr * 0.95 + 13.0 * e),
                -7.0 + lift * 0.6,
            );
            let tip = pose.chest + V3(
                -8.0 + fwd * 1.1,
                side * (cr * 0.95 + 23.0 * e),
                -9.0 + lift,
            );
            ctx.add_up(root, 6.2 * e, mid, 5.4 * e, Part::Fin, 3.0, V3(0.0, 0.0, 1.0));
            ctx.add_up(mid, 5.4 * e, tip, 2.4 * e, Part::Fin, 2.0, V3(0.0, 0.0, 1.0));
            if ctx.out.wantBones {
                let chain = vec![ctx.flat(root), ctx.flat(mid), ctx.flat(tip)];
                ctx.out.bones.push(chain);
            }
        }
        // Small trailing hind flippers
        for (side, paw) in [(1.0f32, pose.hl), (-1.0f32, pose.hr)] {
            let root = pose.hip + V3(-3.0, side * (hr * 0.68), -5.0);
            let fwd = (paw.x + 14.0) * 0.5;
            let tip = pose.hip + V3(-14.0 + fwd, side * (hr * 0.85 + 9.0), -7.0);
            ctx.add_up(root, 4.8, tip, 2.6, Part::Fin, 2.5, V3(0.0, 0.0, 1.0));
        }
    }

    if s.animal == Animal::Seal {
        // Pair of flat, paddle-like front flippers that row while walking and wave on paw clicks.
        for (side, paw) in [(1.0f32, pose.fl), (-1.0f32, pose.fr)] {
            let root = pose.chest + V3(2.0, side * (cr * 0.72), -6.0);
            let lift = max(0.0, paw.z - 4.0) * 0.9;
            let fwd = (paw.x - 10.0) * 0.7;
            let mid = pose.chest + V3(
                -2.0 + fwd,
                side * (cr * 0.85 + 9.0 * e),
                -10.0 + lift * 0.7,
            );
            let tip = pose.chest + V3(
                -9.0 + fwd * 1.1,
                side * (cr * 0.85 + 16.0 * e),
                -12.0 + lift * 1.1,
            );
            ctx.add_up(root, 6.2 * e, mid, 5.2 * e, Part::Fin, 3.5, V3(0.0, 0.0, 1.0));
            ctx.add_up(mid, 5.2 * e, tip, 3.0 * e, Part::Fin, 2.5, V3(0.0, 0.0, 1.0));
            if ctx.out.wantBones {
                let chain = vec![ctx.flat(root), ctx.flat(mid), ctx.flat(tip)];
                ctx.out.bones.push(chain);
            }
        }
    }

    if s.animal.is_bird() {
        let flap = (pose.fl.z + pose.fr.z) * 0.45;
        if s.animal == Animal::Penguin {
            // Sleek black penguin flipper-wings hanging neatly at the sides.
            for side in [1.0f32, -1.0] {
                let shoulder = pose.chest + V3(0.0, side * (cr * 0.78), 2.0);
                let mid = simd_mix(pose.chest, pose.hip, 0.55)
                    + V3(1.0, side * (hr * 0.96 + flap * 0.7), 0.0 + flap);
                let tip = pose.hip + V3(-1.0, side * (hr * 0.85 + flap * 1.2), -7.0 + flap * 1.5);
                ctx.add_full(
                    shoulder,
                    5.8,
                    mid,
                    4.6,
                    Part::Fin,
                    2.5,
                    V3(0.0, side, 0.0),
                    0.0,
                    0.55,
                    side,
                );
                ctx.add_up_t_side(
                    mid,
                    4.6,
                    tip,
                    2.0,
                    Part::Fin,
                    2.0,
                    V3(0.0, side, 0.0),
                    0.55,
                    1.0,
                    side,
                );
            }
        } else {
            let wingPart: Part = if s.animal == Animal::Owl { Part::Plume } else { Part::Body };
            for side in [1.0f32, -1.0] {
                let shoulder = pose.chest + V3(-1.0, side * (cr * 0.72), 3.0);
                let mid = simd_mix(pose.chest, pose.hip, 0.55)
                    + V3(0.0, side * (hr * 0.86), 1.0 + flap);
                let tip = pose.hip + V3(-9.0, side * (hr * 0.62), -1.0 + flap * 1.4);
                ctx.add_full(
                    shoulder,
                    7.2,
                    mid,
                    6.0,
                    wingPart,
                    4.0,
                    V3(0.0, side, 0.0),
                    0.0,
                    0.55,
                    side,
                );
                ctx.add_up_t_side(
                    mid,
                    6.0,
                    tip,
                    2.4,
                    wingPart,
                    2.5,
                    V3(0.0, side, 0.0),
                    0.55,
                    1.0,
                    side,
                );
            }
        }
    }

    // Tail
    let mut tp = pose.hip + pose.tailBase;
    let mut el = pose.tailUp;
    let mut sd = pose.tailSide;
    let mut tailBones = vec![ctx.flat(pose.hip), ctx.flat(tp)];
    let tailKind = s.resolved_tail();
    let mut tailPts: Vec<(V3, f32, f32)> = Vec::new();
    let short = tailKind == TailKind::Puff;
    if short {
        let n = pose.hip + V3(-hr * 0.95, 0.0, 4.0);
        let pr: f32 = if s.animal == Animal::Panda { 6.2 } else { 7.0 } * s.tail;
        ctx.add(
            n,
            pr,
            n + V3(-1.0, 0.0, 1.0),
            pr,
            if s.animal == Animal::Bunny { Part::White } else { Part::Tail },
            1.0,
        );
    } else if s.animal.is_fish() {
        // A fish ends in a broad fan-shaped caudal fin, not a tapering tail.
        // The peduncle sweeps with the swimming wave and the fan follows it.
        let base = pose.hip + pose.tailBase;
        let sway = sin(time * 4.2) * 5.5;
        let spread: f32 = 26.0 * s.tail * (1.0 - pose.tuck * 0.3);
        let len = 30.0 * s.tail * (1.0 - pose.tuck * 0.4);
        // Peduncle: the narrow wrist of the tail.
        let ped = base + V3(-8.0, sway * 0.5, 1.0);
        ctx.add(base, 7.0 * s.chub, ped, 5.0 * s.chub, Part::Tail, 3.0);
        // Upper and lower lobes of the fan, plus a central ray filling the middle.
        ctx.add_up(
            ped,
            5.0 * s.chub,
            ped + V3(-len, sway * 1.5, spread),
            2.4,
            Part::Fin,
            2.0,
            V3(0.0, 0.0, 1.0),
        );
        ctx.add_up(
            ped,
            5.0 * s.chub,
            ped + V3(-len * 0.94, sway * 1.2, -spread * 0.85),
            2.4,
            Part::Fin,
            2.0,
            V3(0.0, 0.0, 1.0),
        );
        ctx.add_up(
            ped,
            5.0 * s.chub,
            ped + V3(-len * 1.04, sway * 1.7, spread * 0.1),
            2.6,
            Part::Fin,
            2.0,
            V3(0.0, 0.0, 1.0),
        );
        tailPts.push((ped + V3(-len, sway * 1.5, spread), 2.4, 1.0));
        tailBones.push(ctx.flat(ped + V3(-len, sway * 1.5, spread)));
    } else if s.animal == Animal::Shark {
        // Iconic asymmetric crescent shark tail: taller swept upper lobe, shorter lower lobe, crisp fork.
        let base = pose.hip + V3(-hr * 0.65, 0.0, 1.0);
        let sway = sin(time * 4.6) * 5.8;
        let len = 30.0 * s.tail;
        let spread = 26.0 * s.tail;
        let ped = base + V3(-15.0, sway * 0.55, 0.5);
        ctx.add(base, 11.5 * s.chub, ped, 4.6 * s.chub, Part::Tail, 4.0);
        let uMid = ped + V3(-len * 0.55, sway * 1.15, spread * 0.68);
        let uTip = ped + V3(-len * 1.18, sway * 1.65, spread * 1.22);
        ctx.add_up(ped, 4.8 * s.chub, uMid, 3.6, Part::Fin, 2.0, V3(0.0, 0.0, 1.0));
        ctx.add_up(uMid, 3.6, uTip, 1.0, Part::Fin, 1.5, V3(0.0, 0.0, 1.0));
        let lMid = ped + V3(-len * 0.48, sway * 1.05, -spread * 0.48);
        let lTip = ped + V3(-len * 0.88, sway * 1.4, -spread * 0.85);
        ctx.add_up(ped, 4.4 * s.chub, lMid, 3.2, Part::Fin, 2.0, V3(0.0, 0.0, 1.0));
        ctx.add_up(lMid, 3.2, lTip, 1.0, Part::Fin, 1.5, V3(0.0, 0.0, 1.0));
        tailPts.push((uTip, 1.0, 1.0));
        tailBones.push(ctx.flat(ped));
        tailBones.push(ctx.flat(uTip));
    } else if s.animal == Animal::Dolphin {
        // Horizontal crescent dolphin flukes (spread LEFT-RIGHT in Y, distinct from shark's vertical tail!)
        let base = pose.hip + V3(-hr * 0.65, 0.0, 1.0);
        let bob = sin(time * 5.0) * 5.5;
        let len = 24.0 * s.tail;
        let spread = 24.0 * s.tail;
        let ped = base + V3(-16.0, 0.0, bob * 0.45);
        ctx.add(base, 11.0 * s.chub, ped, 4.4 * s.chub, Part::Tail, 4.0);
        for side in [1.0f32, -1.0] {
            let mid = ped + V3(-len * 0.45, side * spread * 0.55, bob * 0.85);
            let tip = ped + V3(-len, side * spread, bob * 1.2);
            ctx.add_up(ped, 4.5, mid, 3.8, Part::Fin, 2.2, V3(0.0, 0.0, 1.0));
            ctx.add_up(mid, 3.8, tip, 1.2, Part::Fin, 1.5, V3(0.0, 0.0, 1.0));
        }
        tailBones.push(ctx.flat(ped));
        tailBones.push(ctx.flat(ped + V3(-len, 0.0, bob)));
    } else if s.animal == Animal::Turtle {
        let base = pose.hip + V3(-hr * 0.85, 0.0, -2.0);
        ctx.add(
            base,
            4.2,
            base + V3(-9.0 * s.tail, 0.0, -2.0),
            1.4,
            Part::Tail,
            2.0,
        );
        tailBones.push(ctx.flat(base + V3(-9.0 * s.tail, 0.0, -2.0)));
    } else if s.animal == Animal::Seal {
        // Tapered rear body ending in two flat, tucked horizontal hind flippers with a cute V-notch.
        let base = pose.hip + V3(-hr * 0.55, 0.0, -2.0);
        let wag = sin(time * 3.0) * 2.5 + pose.tailSide * 8.0;
        let ped = base + V3(-12.0, wag * 0.5, -2.0);
        ctx.add(base, 12.0 * s.chub, ped, 6.2 * s.chub, Part::Body, 5.0);
        let len = 18.0 * s.tail;
        for side in [1.0f32, -1.0] {
            let mid = ped + V3(-len * 0.52, side * 5.2 + wag, -1.5);
            let tip = ped + V3(-len, side * 9.5 + wag * 1.2, -2.5);
            ctx.add_up(ped, 4.6, mid, 4.2, Part::Fin, 2.0, V3(0.0, 0.0, 1.0));
            ctx.add_up(mid, 4.2, tip, 2.4, Part::Fin, 1.8, V3(0.0, 0.0, 1.0));
        }
        tailBones.push(ctx.flat(ped));
        tailBones.push(ctx.flat(ped + V3(-len, wag, -2.0)));
    } else if s.animal.is_crab() {
        // A crab has no tail: the body ends in a tiny tucked abdomen nub.
        let base = pose.hip + V3(-hr * 0.80, 0.0, -1.0);
        ctx.add(
            base,
            5.0 * s.chub,
            base + V3(-5.0, 0.0, -2.0),
            3.2 * s.chub,
            Part::Body,
            3.0,
        );
        tailBones.push(ctx.flat(base + V3(-5.0, 0.0, -2.0)));
    } else if s.animal == Animal::Pig {
        // A tightly curled pig tail: a small spiral of three links.
        let base = pose.hip + V3(-hr * 0.82, 0.0, 2.0);
        let mut q = base;
        for i in 0..3 {
            let a = i as f32 * 1.9;
            let r = 3.4 - i as f32 * 0.7;
            let nq = base + V3(-2.5 - i as f32 * 1.4, sin(a) * r * 0.9, 4.0 + cos(a) * r);
            ctx.add(
                q,
                2.4 - i as f32 * 0.4,
                nq,
                2.0 - i as f32 * 0.4,
                Part::Tail,
                1.2,
            );
            q = nq;
        }
        tailBones.push(ctx.flat(q));
    } else if s.animal.is_bird() {
        let base = pose.hip + V3(-hr * 0.75, 0.0, 2.0);
        let sway = sin(time * 3.0) * 1.2;
        if s.animal == Animal::Rooster {
            // Layered sickle tail: feathers sweep up and back, arch over, then droop forward.
            ctx.add(
                base,
                6.2 * s.chub,
                base + V3(-7.0, 0.0, 4.0),
                4.2 * s.chub,
                Part::Plume,
                2.5,
            );
            let feathers: [(f32, f32, f32, f32); 5] = [
                (0.0, 22.0, 42.0, 30.0),
                (3.2, 20.0, 36.0, 26.0),
                (-3.2, 20.0, 36.0, 26.0),
                (6.2, 17.0, 28.0, 20.0),
                (-6.2, 17.0, 28.0, 20.0),
            ];
            for f in feathers.iter() {
                let sy = f.0;
                let back = f.1;
                let upv = f.2;
                let droop = f.3;
                let root = base + V3(-2.0, sy * 0.25, 1.0);
                let mid = base + V3(-back * 0.85, sy * 0.7 + sway, upv * 0.55);
                let crestP = base + V3(-back * 1.05, sy + sway, upv);
                let tip = base + V3(-back * 1.35, sy * 1.2 + sway, upv - droop);
                ctx.add_up(root, 2.1, mid, 1.9, Part::Plume, 0.8, V3(0.0, 0.0, 1.0));
                ctx.add_up(mid, 1.9, crestP, 1.5, Part::Plume, 0.7, V3(0.0, 0.0, 1.0));
                ctx.add_up(crestP, 1.5, tip, 0.55, Part::Plume, 0.6, V3(0.0, 0.0, 1.0));
            }
        } else if s.animal == Animal::Penguin {
            // Cute stubby black penguin tail
            ctx.add(
                base + V3(2.0, 0.0, -3.0),
                5.5,
                base + V3(-9.0, 0.0, -5.0),
                2.2,
                Part::Fin,
                2.5,
            );
        } else if s.animal == Animal::Owl {
            // Compact rounded owl tail feathers
            for f in [-1.0f32, 0.0, 1.0] {
                ctx.add_up(
                    base + V3(-1.0, f * 2.5, -2.0),
                    3.8,
                    base + V3(-12.0, f * 5.0, -5.0),
                    2.0,
                    Part::Plume,
                    2.0,
                    V3(0.0, 0.0, 1.0),
                );
            }
        } else {
            // Goose: short, slightly upturned tail.
            ctx.add(
                base,
                6.5 * s.chub,
                base + V3(-9.0, 0.0, 3.0),
                4.5 * s.chub,
                Part::Plume,
                3.0,
            );
            for f in [-1.0f32, -0.5, 0.0, 0.5, 1.0] {
                ctx.add_up(
                    base + V3(-6.0, 0.0, 2.0),
                    3.4,
                    base + V3(-17.0 + abs(f) * 2.0, f * 6.5, 7.0 + (1.0 - abs(f)) * 1.5),
                    1.6,
                    Part::Plume,
                    2.0,
                    V3(0.0, 0.0, 1.0),
                );
            }
        }
        tailBones.push(ctx.flat(base + V3(-16.0, 0.0, 6.0)));
    } else {
        let dino = tailKind == TailKind::Dino;
        let n = 18usize;
        let seg =
            60.0 * s.tail * (if dino { 1.12 } else { 1.0 }) * (1.0 - pose.tuck * 0.55) / n as f32;
        let squirrel = s.animal.is_squirrel();
        if dino {
            el = min(el, 0.42)
        } // a heavy tail carried out behind, not curled up
        tailPts.push((tp, if dino { 12.5 * s.chub } else { 6.0 }, 0.0));
        let s_chub = s.chub;
        let s_fluff = s.fluff;
        let rad = |t: f32| -> f32 {
            if dino {
                return (12.5 - 10.6 * powf(t, 0.85)) * s_chub + if t == 0.0 { 0.6 } else { 0.0 };
            }
            // A squirrel's tail is one huge plume: it stays thick from the base to the tip.
            if squirrel {
                return (11.5 - 4.2 * t) * max(s_fluff, 2.2) * 0.62 + if t == 0.0 { 0.8 } else { 0.0 };
            }
            let thin = 5.2 - 2.2 * t;
            let bushy = if tailKind == TailKind::Ringed {
                max(s_fluff, 2.2)
            } else {
                s_fluff
            };
            thin + (bushy - 1.0) * 4.2 * sin(std::f32::consts::PI * min(1.0, 0.12 + t * 0.86))
                + if t == 0.0 { 0.8 } else { 0.0 }
        };
        for i in 0..n {
            if dino {
                el += (0.02 - el) * 0.22;
            }
            let dir = V3(-cos(el) * cos(sd), cos(el) * sin(sd), sin(el));
            let mut q = tp + dir * seg;
            if !rolling {
                q.z = max(q.z, if dino { 5.5 } else { 4.5 });
            }
            let t0 = i as f32 / n as f32;
            let t1 = (i + 1) as f32 / n as f32;
            ctx.add_up_t(
                tp,
                rad(t0),
                q,
                rad(t1),
                Part::Tail,
                if i == 0 { 7.0 } else { 1.5 },
                V3(-1.0, 0.0, 0.0),
                t0,
                t1,
            );
            tp = q;
            tailBones.push(ctx.flat(q));
            tailPts.push((q, rad(t1), t1));
            // Curls more towards the tip, with a slow wave running down it.
            let u = i as f32 / (n - 1) as f32;
            let share = 7.0 / n as f32 * (0.55 + 0.9 * u);
            el += pose.tailCurl * 1.16 * share;
            sd += (pose.tailSideCurl + pose.tailWave * sin(time * 3.2 - u * 3.4)) * share;
        }
    }

    // Dorsal fin: a soft triangular sail on fish, or a tall swept-back triangular fin on sharks.
    if s.animal.is_fish() {
        let base = simd_mix(pose.hip, pose.chest, 0.40);
        let r = mix(hr, cr, 0.40);
        let root = base + dorsal * r * 0.80;
        let h: f32 = 24.0 * s.ears;
        ctx.add_up(
            root,
            10.0 * s.ears,
            root + dorsal * h,
            2.0,
            Part::Fin,
            3.5,
            V3(0.0, 1.0, 0.0),
        );
    } else if s.animal == Animal::Shark {
        let base = simd_mix(pose.hip, pose.chest, 0.50);
        let r = mix(hr, cr, 0.50);
        let leadRoot = base + V3(7.0, 0.0, 0.0) + dorsal * (r * 0.65);
        let trailRoot = base + V3(-8.0, 0.0, 0.0) + dorsal * (r * 0.62);
        let h: f32 = 31.0 * s.ears;
        let peak = base + V3(-10.0 * s.ears, 0.0, 0.0) + dorsal * (r * 0.65 + h);
        let mid = simd_mix(leadRoot, peak, 0.52) + V3(2.0, 0.0, 0.0);
        ctx.add_up(
            leadRoot,
            8.2 * s.ears,
            mid,
            5.2 * s.ears,
            Part::Fin,
            3.0,
            V3(0.0, 1.0, 0.0),
        );
        ctx.add_up(
            mid,
            5.2 * s.ears,
            peak,
            1.3 * s.ears,
            Part::Fin,
            1.8,
            V3(0.0, 1.0, 0.0),
        );
        ctx.add_up(
            trailRoot,
            6.0 * s.ears,
            mid,
            4.4 * s.ears,
            Part::Fin,
            2.8,
            V3(0.0, 1.0, 0.0),
        );
        let d2 = pose.hip + V3(-4.0, 0.0, hr * 0.68);
        ctx.add_up(
            d2,
            3.6,
            d2 + V3(-6.0, 0.0, 7.5),
            1.0,
            Part::Fin,
            1.5,
            V3(0.0, 1.0, 0.0),
        );
    } else if s.animal == Animal::Dolphin {
        // Graceful curved falcate dolphin dorsal fin
        let base = simd_mix(pose.hip, pose.chest, 0.45);
        let r = mix(hr, cr, 0.45);
        let root = base + V3(2.0, 0.0, 0.0) + dorsal * (r * 0.68);
        let mid = base + V3(-4.0 * s.ears, 0.0, 0.0) + dorsal * (r * 0.68 + 13.0 * s.ears);
        let tip = base + V3(-14.0 * s.ears, 0.0, 0.0) + dorsal * (r * 0.68 + 20.0 * s.ears);
        ctx.add_up(
            root,
            6.8 * s.ears,
            mid,
            4.2 * s.ears,
            Part::Fin,
            3.0,
            V3(0.0, 1.0, 0.0),
        );
        ctx.add_up(
            mid,
            4.2 * s.ears,
            tip,
            1.3 * s.ears,
            Part::Fin,
            2.0,
            V3(0.0, 1.0, 0.0),
        );
    }

    // Crests:锯齿背刺, stegosaur plates, triceratops frill and horns.
    let crest = s.resolved_crest();
    if crest != Crest::None {
        let sideAxis = V3(0.0, 1.0, 0.0);
        let backAt = |t: f32| -> (V3, V3, f32) {
            let c = simd_mix(pose.hip, pose.chest, t);
            let r = mix(hr, cr, t);
            (c + dorsal * r * 0.86, dorsal, r)
        };
        match crest {
            Crest::Spikes => {
                let small = s.animal == Animal::Pinkdino;
                let count = 7usize;
                for i in 0..count {
                    let t = 0.02 + i as f32 / (count - 1) as f32 * 0.98;
                    let b = backAt(t);
                    let h: f32 = if small { 6.5 } else { 9.5 }
                        * (0.75 + 0.25 * sin(std::f32::consts::PI * t));
                    let base = b.0 - b.1 * 1.5;
                    ctx.add_up(
                        base,
                        if small { 3.0 } else { 3.8 },
                        base + b.1 * h - axis * h * 0.35,
                        0.5,
                        Part::Spike,
                        0.6,
                        sideAxis,
                    );
                }
                // Spikes continue down the tail.
                let mut i = 2usize;
                while i + 1 < tailPts.len() {
                    let tp0 = tailPts[i];
                    let h: f32 = if small { 5.5 } else { 8.0 } * (1.0 - tp0.2 * 0.7);
                    let base = tp0.0 + V3(0.0, 0.0, tp0.1 * 0.8);
                    ctx.add_up(
                        base,
                        if small { 2.4 } else { 3.0 },
                        base + V3(-h * 0.3, 0.0, h),
                        0.4,
                        Part::Spike,
                        0.5,
                        sideAxis,
                    );
                    i += 2;
                }
                // Small neck spikes up to the head.
                for i in 0..2 {
                    let c = simd_mix(pose.chest, pose.head, 0.25 + i as f32 * 0.3);
                    ctx.add_up(
                        c + dorsal * cr * 0.6,
                        2.6,
                        c + dorsal * (cr * 0.6 + if small { 4.5 } else { 6.5 }) - axis * 2.0,
                        0.4,
                        Part::Spike,
                        0.5,
                        sideAxis,
                    );
                }
            }
            Crest::Plates => {
                let count = 6usize;
                for i in 0..count {
                    let t = 0.0 + i as f32 / (count - 1) as f32 * 1.0;
                    let b = backAt(t);
                    let h: f32 =
                        25.0 * (0.6 + 0.4 * sin(std::f32::consts::PI * (0.15 + 0.8 * t)));
                    for side in [1.0f32, -1.0] {
                        let base =
                            b.0 - b.1 * 2.0 + sideAxis * side * 3.2 - axis * (i % 2) as f32 * 1.5;
                        let tip = base + b.1 * h - axis * 1.5 + sideAxis * side * 1.2;
                        ctx.add_up(base, 7.0, tip, 1.2, Part::Plate, 0.4, sideAxis);
                    }
                }
                let mut i = 3usize;
                while i + 2 < tailPts.len() {
                    let q = tailPts[i];
                    for side in [1.0f32, -1.0] {
                        let base = q.0 + V3(0.0, side * 2.2, q.1 * 0.75);
                        ctx.add_up(
                            base,
                            4.6,
                            base + V3(-1.0, side * 0.6, 13.0 * (1.0 - q.2 * 0.5)),
                            0.9,
                            Part::Plate,
                            0.4,
                            sideAxis,
                        );
                    }
                    i += 3;
                }
                // Tail-end thagomizer spikes.
                if let Some(last) = tailPts.last() {
                    for side in [1.0f32, -1.0] {
                        ctx.add_up(
                            last.0,
                            1.8,
                            last.0 + V3(-7.0, side * 5.0, 4.0),
                            0.4,
                            Part::Spike,
                            0.3,
                            sideAxis,
                        );
                    }
                }
            }
            Crest::Frill => {
                // Fan-shaped neck shield behind the skull.
                let root = ctx.H(-8.0, 0.0, 1.0);
                let rays = 11usize;
                for i in 0..rays {
                    let a = -0.22 * std::f32::consts::PI
                        + i as f32 / (rays - 1) as f32 * 1.44 * std::f32::consts::PI;
                    let reach: f32 =
                        21.0 + 7.0 * sin(i as f32 / (rays - 1) as f32 * std::f32::consts::PI);
                    let tip =
                        root - F * 6.0 + L * cos(a) * reach + U * (sin(a) * reach * 0.95 + 3.0);
                    ctx.add_up(root, 10.0, tip, 5.0, Part::Frill, 8.0, F);
                }
                // Scalloped bumps along the frill rim.
                for i in 0..7 {
                    let a = 0.05 * std::f32::consts::PI + i as f32 / 6.0 * 0.9 * std::f32::consts::PI;
                    let reach: f32 = 27.0 + 6.0 * sin(i as f32 / 6.0 * std::f32::consts::PI);
                    let tip =
                        root - F * 6.0 + L * cos(a) * reach + U * (sin(a) * reach * 0.95 + 3.0);
                    ctx.add_up(tip, 3.4, tip - F * 0.5, 3.2, Part::Horn, 1.5, F);
                }
                // Two brow horns and one nose horn.
                for side in [1.0f32, -1.0] {
                    ctx.add_up(
                        ctx.H(4.0, side * 6.5, 8.0),
                        3.8,
                        ctx.H(14.0, side * 9.5, 27.0),
                        0.6,
                        Part::Horn,
                        0.5,
                        F,
                    );
                }
                ctx.add_up(
                    ctx.H(16.0, 0.0, -3.0),
                    3.4,
                    ctx.H(22.0, 0.0, 7.0),
                    0.5,
                    Part::Horn,
                    0.5,
                    F,
                );
            }
            _ => {}
        }
    }

    drawAccessories(&mut ctx);

    // Face frame, colours and switches for the shader
    finishRig(&mut ctx, Some(R), Some(tailBones), tailKind, crest);
    ctx.out
}

/// Collar, bow, cape and Santa hat. Shared by the bespoke rig and the
/// catalogue rig so a workshop accessory is not dropped on profile animals.
fn drawAccessories(ctx: &mut RigCtx<'_>) {
    let pose = ctx.pose;
    let s = ctx.s;
    let hs = ctx.hs;
    let hr = ctx.hr;
    let dorsal = ctx.dorsal;
    let speed = ctx.speed;
    let time = ctx.time;
    let rolling = ctx.rolling;
    match s.accessory {
        Accessory::None => {}
        Accessory::Collar | Accessory::Bow => {
            let n = simd_mix(pose.chest, pose.head, 0.42);
            let f = simd_normalize(pose.head - pose.chest);
            let fw = simd_normalize(V3(f.z, 0.0, -f.x) + V3(0.001, 0.0, 0.0));
            let r = 12.6 * max(s.chub, hs);
            let mut prev = n + fw * r * 0.9;
            for i in 1..=10 {
                let a = i as f32 / 10.0 * 2.0 * std::f32::consts::PI;
                let q = n + (fw * cos(a) * 0.9 + V3(0.0, 1.0, 0.0) * sin(a)) * r;
                ctx.add(prev, 2.6, q, 2.6, Part::Acc, 0.0);
                prev = q;
            }
            let c = n + fw * (r + 2.5) - f * 1.0;
            if s.accessory == Accessory::Collar {
                ctx.add(c - f * 2.5, 4.0, c - f * 3.0, 4.0, Part::White, 0.0);
            } else {
                for y in [1.0f32, -1.0] {
                    ctx.add(
                        c + V3(0.0, y * 1.0, 0.0),
                        1.6,
                        c + V3(0.0, y * 8.5, 0.0) + f * 0.5,
                        5.0,
                        Part::Acc,
                        0.0,
                    );
                }
                ctx.add(c + fw * 2.0, 2.6, c + fw * 2.0, 2.5, Part::White, 0.0);
            }
        }
        Accessory::Cape => {
            let back = simd_normalize(pose.hip - pose.chest);
            let n = simd_mix(pose.chest, pose.head, 0.3);
            let wind = (speed / 12.0).clamp(0.0, 1.0);
            for y in [0.0f32, -1.0, 1.0] {
                let flap = sin(time * (4.0 + 13.0 * wind) + y * 1.3) * (0.6 + 4.4 * wind);
                let a = n + V3(-3.0, y * 7.0, 3.0);
                let b = simd_mix(pose.chest, pose.hip, 0.55) + dorsal * (hr + 1.5 + 5.0 * wind) + V3(0.0, y * 9.0, flap * 0.4);
                let mut c = pose.hip + dorsal * (hr + 0.5 + 9.0 * wind) + back * (6.0 + 10.0 * wind) + V3(0.0, y * 12.0, flap);
                let mut d = c + simd_mix(
                    V3(-5.0, y * 2.0, -14.0),
                    V3(-19.0, y * 3.0, 3.0) + V3(0.0, 0.0, -flap * 1.7),
                    wind,
                );
                if !rolling {
                    c.z = max(c.z, 7.0);
                    d.z = max(d.z, 5.0);
                }
                ctx.add(a, 5.0, b, 5.5, Part::Acc, 3.0);
                ctx.add(b, 5.5, c, 6.0, Part::Acc, 3.0);
                ctx.add(c, 6.0, d, 5.0, Part::Acc, 3.0);
            }
            let f = simd_normalize(pose.head - pose.chest);
            let fw = simd_normalize(V3(f.z, 0.0, -f.x) + V3(0.001, 0.0, 0.0));
            let r = 12.4 * max(s.chub, hs);
            let o = simd_mix(pose.chest, pose.head, 0.4);
            let mut prev = o + fw * r * 0.9;
            for i in 1..=10 {
                let g = i as f32 / 10.0 * 2.0 * std::f32::consts::PI;
                let q = o + (fw * cos(g) * 0.9 + V3(0.0, 1.0, 0.0) * sin(g)) * r;
                ctx.add(prev, 2.8, q, 2.8, Part::Acc, 0.0);
                prev = q;
            }
        }
        Accessory::Santa => {
            let tilt = sin(time * 2.0) * 2.0;
            let mut prev = ctx.H(1.0, 12.5, 14.5);
            for i in 1..=10 {
                let a = i as f32 / 10.0 * 2.0 * std::f32::consts::PI;
                let q = ctx.H(1.0 + 10.0 * -sin(a), 12.5 * cos(a), 14.5);
                ctx.add(prev, 3.6, q, 3.6, Part::White, 0.0);
                prev = q;
            }
            ctx.add(ctx.H(0.0, 0.0, 17.0), 11.5, ctx.H(-5.0, 4.0, 33.0), 5.5, Part::Acc, 0.0);
            ctx.add(
                ctx.H(-5.0, 4.0, 33.0),
                5.5,
                ctx.H(-12.0, 14.0 + tilt, 34.0),
                2.6,
                Part::Acc,
                1.0,
            );
            ctx.add(
                ctx.H(-13.0, 18.0 + tilt, 30.0),
                4.8,
                ctx.H(-13.0, 18.0 + tilt, 30.1),
                4.8,
                Part::White,
                0.0,
            );
        }
    }
}

/// Fills in the shader uniforms and the head/paw anchors. Shared by the bespoke
/// rig and the profile-driven rig so both look identical in colour and shading.
pub(crate) fn finishRig(
    ctx: &mut RigCtx<'_>,
    R: Option<f32>,
    tailBones: Option<Vec<V2>>,
    tailKind: TailKind,
    crest: Crest,
) {
    let pose = ctx.pose;
    let s = ctx.s;
    let hc = ctx.proj(ctx.world(ctx.H(1.2, 0.0, 0.0)));
    let furC = hex_rgba(&s.fur);
    let lum = simd_dot(V3(furC.x, furC.y, furC.z), V3(0.3, 0.59, 0.11));
    ctx.out.u.headC = V4(hc.x, hc.y, hc.z, R.unwrap_or(19.0 * s.head * 1.1));
    let fv = ctx.viewDir(ctx.F);
    let lv = ctx.viewDir(ctx.L);
    let uv = ctx.viewDir(ctx.U);
    ctx.out.u.headF = V4(fv.x, fv.y, fv.z, 0.0);
    ctx.out.u.headL = V4(lv.x, lv.y, lv.z, 0.0);
    ctx.out.u.headU = V4(uv.x, uv.y, uv.z, 0.0);
    ctx.out.u.fur = furC;
    ctx.out.u.fur2 = hex_rgba(&s.fur2);
    ctx.out.u.eye = hex_rgba(&s.eye);
    ctx.out.u.pupil = hex_rgba(&s.pupil);
    ctx.out.u.outline = hex_rgba(&s.outline);
    ctx.out.u.inner = hex_rgba(&s.inner);
    ctx.out.u.acc = hex_rgba(&s.accessory_color);
    let l3 = V3(furC.x, furC.y, furC.z);
    let line = if lum < 0.25 {
        l3 + (V3::splat(1.0) - l3) * 0.26
    } else {
        l3 * 0.72
    };
    ctx.out.u.line = V4(line.x, line.y, line.z, 1.0);
    ctx.out.u.p1 = V4(
        s.pattern.raw_value() as f32,
        3.4 * s.outline_width,
        ctx.eyes.rawValue(),
        pose.eyeOpen,
    );
    ctx.out.u.p2 = V4(
        pose.mouth,
        ctx.spinner,
        if s.nose { 1.0 } else { 0.0 },
        s.eye_size,
    );
    ctx.out.u.p3 = V4(0.17 * ctx.shadow, s.pupil_size, s.animal.code(), 0.0);
    let tailCode: f32 = match tailKind {
        TailKind::Classic => 0.0,
        TailKind::Puff => 1.0,
        TailKind::Ringed => 2.0,
        TailKind::Dino => 3.0,
        TailKind::Auto => 0.0,
    };
    let crestCode: f32 = match crest {
        Crest::None => 0.0,
        Crest::Spikes => 1.0,
        Crest::Plates => 2.0,
        Crest::Frill => 3.0,
        Crest::Auto => 0.0,
    };
    ctx.out.u.p4 = V4(s.pattern.raw_value() as f32, tailCode, crestCode, 0.0);
    ctx.out.u.view.z = ctx.out.prims.len() as f32;
    ctx.out.u.view.w = ctx.time;
    // Union of every primitive's bounds: pixels outside it can be rejected in one test.
    // The ground shadow is included, otherwise a body-only box would clip the shadow away.
    if ctx.out.prims.is_empty() {
        ctx.out.u.bbox = V4(0.0, 0.0, canvasW, canvasH);
    } else {
        let mut x0 = f32::MAX;
        let mut y0 = f32::MAX;
        let mut x1 = -f32::MAX;
        let mut y1 = -f32::MAX;
        for p in ctx.out.prims.iter() {
            x0 = min(x0, p.bb.x);
            y0 = min(y0, p.bb.y);
            x1 = max(x1, p.bb.z);
            y1 = max(y1, p.bb.w);
            let sr = max(p.a.w, p.b.w);
            x0 = min(x0, min(p.sh.x, p.sh.z) - sr);
            x1 = max(x1, max(p.sh.x, p.sh.z) + sr);
            y0 = min(y0, min(p.sh.y, p.sh.w) - sr);
            y1 = max(y1, max(p.sh.y, p.sh.w) + sr);
        }
        ctx.out.u.bbox = V4(x0 - 24.0, y0 - 24.0, x1 + 24.0, y1 + 24.0);
    }
    ctx.out.head = V2(hc.x, hc.y);
    let e1 = ctx.flat(ctx.H(-4.0, 13.0, 38.0));
    let e2 = ctx.flat(ctx.H(-4.0, -13.0, 38.0));
    ctx.out.earTop = V2(hc.x, max(e1.y, e2.y));
    let lead = clamp01((pose.fr.x - pose.fl.x) / 12.0 + 0.5);
    ctx.out.paw = ctx.flat(simd_mix(pose.fl, pose.fr, lead) + V3(5.0, 0.0, -4.0));
    if ctx.out.wantBones {
        if let Some(tb) = tailBones {
            if !tb.is_empty() {
                ctx.out.bones.push(tb);
            }
        }
        let bodyChain = vec![
            ctx.flat(pose.hip),
            ctx.flat(simd_mix(pose.hip, pose.chest, 0.5)),
            ctx.flat(pose.chest),
            ctx.flat(simd_mix(pose.chest, pose.head, 0.6)),
            ctx.flat(pose.head),
        ];
        ctx.out.bones.push(bodyChain);
        let earL = vec![
            ctx.flat(pose.head),
            ctx.flat(ctx.H(-2.0, 9.0, 14.0)),
            ctx.flat(ctx.H(-4.0, 13.0, 36.0)),
        ];
        ctx.out.bones.push(earL);
        let earR = vec![
            ctx.flat(pose.head),
            ctx.flat(ctx.H(-2.0, -9.0, 14.0)),
            ctx.flat(ctx.H(-4.0, -13.0, 36.0)),
        ];
        ctx.out.bones.push(earR);
    }
}
