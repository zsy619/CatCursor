//! Builds the body of a catalogue species from its declarative profile.
//!
//! Ported from `Sources/RigProfile.swift`. The hand-tuned animals in `rig.rs`
//! keep their bespoke geometry. Everything in the catalogue is assembled here
//! from a handful of shape parameters, so adding a species never adds a branch
//! to the rig: it only adds a row to `species_data`.

use crate::math::*;
use crate::rig::{Part, RigCtx};
use crate::species::{Aspect, EarShape, Extra, HeadShape, LegStyle, MuzzleShape, SpeciesProfile};
use crate::style::{Animal, TailKind};

/// The state the profile body is built in.
pub(crate) struct ProfileCtx<'a, 'b> {
    pub ctx: &'a mut RigCtx<'b>,
    pub prof: SpeciesProfile,
    pub wantBones: bool,
    pub speed: f32,
    pub gait: f32,
    pub phase: f32,
    pub bones: Vec<Vec<V2>>,
    // The head frame, matching the bespoke rig exactly so the face lines up.
    pub F: V3,
    pub L: V3,
    pub U: V3,
    pub hs: f32,
    pub dorsal: V3,
    pub hr: f32,
    pub cr: f32,
}

impl<'a, 'b> ProfileCtx<'a, 'b> {
    /// A point in the head's own frame.
    pub fn H(&self, f: f32, l: f32, u: f32) -> V3 {
        self.ctx.pose.head + (self.F * f + self.L * l + self.U * u) * self.hs
    }

    /// One bone of the body.
    pub fn P(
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
        self.ctx.add_raw(a, ra, b, rb, part, k, up, t0, t1, side);
    }
}

/// Builds one species' body into the rig's primitive list.
pub fn buildProfileBody(
    ctx: &mut RigCtx<'_>,
    prof: SpeciesProfile,
    wantBones: bool,
    speed: f32,
    gait: f32,
    phase: f32,
) -> Vec<Vec<V2>> {
    let pose = ctx.pose;
    let s = ctx.s;

    // The head frame, matching the bespoke rig exactly so the face lines up.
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
    let hs = s.head * prof.head_size * 1.1;

    let axis = simd_normalize(pose.chest - pose.hip);
    let dorsal = simd_normalize(V3(-axis.z, 0.0, axis.x) + V3(0.0, 0.0, 0.001));
    let hr = pose.hipR * s.chub;
    let cr = pose.chestR * s.chub;

    let mut p = ProfileCtx {
        ctx,
        prof,
        wantBones,
        speed,
        gait,
        phase,
        bones: Vec::new(),
        F,
        L,
        U,
        hs,
        dorsal,
        hr,
        cr,
    };

    // MARK: Torso
    let prof = p.prof;
    let has = move |e: Extra| prof.has_extra(e);
    if p.prof.aspect == Aspect::Arachnid && !has(Extra::Claws) && !has(Extra::Stinger) {
        // A spider is two masses: a round abdomen behind and a smaller
        // cephalothorax in front, joined by a narrow waist.
        p.P(
            pose.hip,
            p.hr * 1.12,
            pose.hip + V3(2.0, 0.0, 1.0),
            p.hr * 1.05,
            Part::Body,
            4.0,
            p.dorsal,
            0.0,
            1.0,
            0.0,
        );
        p.P(
            pose.chest,
            p.cr * 0.78,
            pose.chest + V3(3.0, 0.0, 0.0),
            p.cr * 0.72,
            Part::Body,
            3.0,
            p.dorsal,
            0.0,
            1.0,
            0.0,
        );
    } else if p.prof.aspect == Aspect::Arachnid && has(Extra::Claws) && !has(Extra::Stinger) {
        // A lobster is a long, low carapace, not a round mammal chest.
        p.P(
            pose.hip + V3(-4.0, 0.0, 0.0),
            p.hr * 0.92,
            pose.chest + V3(6.0, 0.0, 0.0),
            p.cr * 0.88,
            Part::Body,
            3.5,
            p.dorsal,
            0.0,
            1.0,
            0.0,
        );
    } else if p.prof.aspect == Aspect::Arachnid && has(Extra::Stinger) {
        // A scorpion is a flat, segmented body.
        p.P(
            pose.hip,
            p.hr * 0.95,
            pose.chest + V3(4.0, 0.0, 0.0),
            p.cr * 0.9,
            Part::Body,
            3.2,
            p.dorsal,
            0.0,
            1.0,
            0.0,
        );
    } else if p.prof.aspect == Aspect::Insect {
        // An insect has a small thorax and a longer abdomen.
        p.P(
            pose.hip,
            p.hr * 1.05,
            pose.hip + V3(3.0, 0.0, 0.0),
            p.hr * 0.95,
            Part::Body,
            3.2,
            p.dorsal,
            0.0,
            1.0,
            0.0,
        );
        p.P(
            pose.chest,
            p.cr * 0.82,
            pose.chest + V3(2.0, 0.0, 0.0),
            p.cr * 0.78,
            Part::Body,
            2.8,
            p.dorsal,
            0.0,
            1.0,
            0.0,
        );
    } else if p.prof.aspect == Aspect::Fish && !has(Extra::Upright) && p.prof.undulation() > 0.0 {
        // A fish's body is a curve, not a cylinder. The wave runs from the
        // head back to the tail, so the tail does the moving and the head
        // leads, which is what makes a fish look like it is swimming rather
        // than sliding.
        let wave = p.prof.spineWave(p.phase);
        let base = [
            pose.hip,
            simd_mix(pose.hip, pose.chest, 0.5),
            pose.chest,
        ];
        let pts = wave.points(&base, 9);
        for i in 0..pts.len() - 1 {
            let t0 = i as f32 / (pts.len() - 1) as f32;
            let t1 = (i + 1) as f32 / (pts.len() - 1) as f32;
            p.P(
                pts[i],
                mix(p.hr, p.cr, t0),
                pts[i + 1],
                mix(p.hr, p.cr, t1),
                Part::Body,
                4.5,
                p.dorsal,
                t0,
                t1,
                0.0,
            );
        }
    } else if p.prof.aspect == Aspect::Serpent && p.prof.undulation() > 0.0 {
        // A snake's body is one long curve, and the wave runs along it from
        // the head back to the tail. Drawing it as a single straight capsule
        // gives a rigid tube, which is the one thing a snake never is.
        let wave = p.prof.spineWave(p.phase);
        let base = [
            pose.hip,
            simd_mix(pose.hip, pose.chest, 0.5),
            pose.chest,
        ];
        let pts = wave.points(&base, 11);
        for i in 0..pts.len() - 1 {
            let t0 = i as f32 / (pts.len() - 1) as f32;
            let t1 = (i + 1) as f32 / (pts.len() - 1) as f32;
            let r0 = mix(p.hr, p.cr, t0);
            let r1 = mix(p.hr, p.cr, t1);
            p.P(
                pts[i],
                r0,
                pts[i + 1],
                r1,
                Part::Body,
                5.5,
                p.dorsal,
                t0,
                t1,
                0.0,
            );
        }
    } else {
        p.P(
            pose.hip,
            p.hr,
            pose.chest,
            p.cr,
            Part::Body,
            0.0,
            p.dorsal,
            0.0,
            1.0,
            0.0,
        );
    }

    // MARK: Neck
    let neckLen = p.prof.neck;
    if neckLen > 1.15 {
        // A long neck is a chain of links that tapers towards the head.
        // A long-necked bird rises first, then reaches forward, so the body
        // stays a separate mass under the neck.
        let c = pose.chest;
        let h = pose.head;
        let n = 5usize;
        let birdNeck = p.prof.aspect == Aspect::Bird;
        let swan = has(Extra::FlatBill) && neckLen > 2.0;
        let hs = p.hs;
        for i in 1..=n {
            let t0 = (i - 1) as f32 / n as f32;
            let t1 = i as f32 / n as f32;
            // A swan carries its neck in an S: it rises from the shoulders,
            // curves back over itself, and then reaches forward into the
            // head. A goose's neck is a straight ramp, so the curve is only
            // given to the birds whose neck really is an S.
            let bird_point = |t: f32| -> V3 {
                if t < 0.55 {
                    let u = t / 0.55;
                    return c + V3(1.5 * u, 0.0, (h.z - c.z) * 0.72 * u);
                }
                let u = (t - 0.55) / 0.45;
                let rise = c + V3(1.5, 0.0, (h.z - c.z) * 0.72);
                simd_mix(rise, h, u)
            };
            let swan_point = |t: f32| -> V3 {
                // The two bends of the S: the backward curve at the middle
                // and the forward reach into the head.
                let base = c + V3(2.0, 0.0, 0.0);
                let bend = c + V3(-7.0, 0.0, (h.z - c.z) * 0.66);
                if t < 0.6 {
                    return simd_mix(base, bend, t / 0.6);
                }
                simd_mix(bend, h, (t - 0.6) / 0.4)
            };
            let neck_point = |t: f32| -> V3 {
                if swan {
                    swan_point(t)
                } else {
                    bird_point(t)
                }
            };
            let p0 = if birdNeck {
                neck_point(t0)
            } else {
                simd_mix(c, h, t0)
            };
            let p1 = if birdNeck {
                neck_point(t1)
            } else {
                simd_mix(c, h, t1)
            };
            let r0 = if birdNeck {
                p.cr * (0.34 - 0.08 * t0)
            } else {
                p.cr * (0.85 - 0.12 * t0)
            };
            let r1 = if birdNeck {
                p.cr * (0.34 - 0.08 * t1)
            } else {
                p.cr * (0.85 - 0.12 * t1)
            };
            let (min0, min1) = if birdNeck {
                (3.0 * hs, 2.6 * hs)
            } else {
                (5.0 * hs, 4.4 * hs)
            };
            p.P(
                p0,
                max(r0, min0),
                p1,
                max(r1, min1),
                Part::Neck,
                4.0,
                p.dorsal,
                t0,
                t1,
                0.0,
            );
        }
    } else if neckLen < 0.8 {
        // A short neck is a single stub between the chest and the head.
        p.P(
            pose.chest,
            p.cr * 0.9,
            simd_mix(pose.chest, pose.head, 0.55),
            12.0 * p.hs * neckLen,
            Part::Neck,
            8.0,
            p.dorsal,
            0.0,
            1.0,
            0.0,
        );
    } else {
        p.P(
            pose.chest,
            p.cr * 0.92,
            simd_mix(pose.chest, pose.head, 0.6),
            13.0 * p.hs,
            Part::Neck,
            9.0,
            p.dorsal,
            0.0,
            1.0,
            0.0,
        );
    }

    // MARK: Head
    let headR: f32 = match p.prof.head {
        HeadShape::Wedge => 15.5 * p.hs,
        HeadShape::Flat => 15.0 * p.hs,
        HeadShape::Long => 13.5 * p.hs,
        HeadShape::Blunt => 14.5 * p.hs,
        HeadShape::Round => 16.0 * p.hs,
    };
    let headLen: f32 = match p.prof.head {
        HeadShape::Wedge => 7.0,
        HeadShape::Flat => 4.5,
        HeadShape::Long => 4.0,
        HeadShape::Blunt => 4.0,
        HeadShape::Round => 3.0,
    };
    if p.prof.head == HeadShape::Flat {
        // A hippo's head is a wide, low block, broader than it is tall,
        // so the muzzle can stick out in front instead of being swallowed
        // by a round skull.
        let a = p.H(-headLen - 2.0, 0.0, 0.5);
        let b = p.H(headLen + 2.0, 0.0, -2.0);
        p.P(
            a,
            headR * 1.02,
            b,
            headR * 0.92,
            Part::Head,
            4.0,
            p.U,
            0.0,
            1.0,
            0.0,
        );
    } else {
        let a = p.H(-headLen, 0.0, 1.5);
        let b = p.H(headLen, 0.0, -2.5);
        p.P(
            a,
            headR,
            b,
            headR * 0.88,
            Part::Head,
            7.0,
            p.U,
            0.0,
            1.0,
            0.0,
        );
    }
    if s.animal == Animal::Sloth {
        // A sloth's face is a dark mask around the eyes, not a plain round head.
        for side in [1.0f32, -1.0] {
            let a = p.H(8.0, side * 9.5, 2.4);
            let b = p.H(13.0, side * 10.5, 0.6);
            p.P(
                a,
                6.2 * p.hs,
                b,
                5.2 * p.hs,
                Part::Acc,
                1.1,
                p.U,
                0.0,
                1.0,
                0.0,
            );
        }
    }

    // MARK: Muzzle
    match p.prof.muzzle {
        MuzzleShape::Soft => {
            let a = p.H(7.0, 0.0, -5.0);
            let b = p.H(14.0, 0.0, -6.0);
            p.P(
                a,
                9.0 * p.hs,
                b,
                6.5 * p.hs,
                Part::Muzzle,
                3.5,
                p.U,
                0.0,
                1.0,
                0.0,
            );
        }
        MuzzleShape::Long => {
            if s.animal == Animal::Mole {
                // A mole's snout is a long, pointed probe, longer than the head.
                let a = p.H(6.0, 0.0, -3.2);
                let b = p.H(34.0, 0.0, -6.4);
                p.P(
                    a,
                    6.4 * p.hs,
                    b,
                    1.6 * p.hs,
                    Part::Snout,
                    1.0,
                    p.U,
                    0.0,
                    1.0,
                    0.0,
                );
            } else if has(Extra::Upright) {
                // A seahorse snout is a long tube, longer than the head.
                let a = p.H(8.0, 0.0, -3.0);
                let b = p.H(30.0, 0.0, -6.5);
                p.P(
                    a,
                    3.4 * p.hs,
                    b,
                    1.5 * p.hs,
                    Part::Muzzle,
                    1.0,
                    p.U,
                    0.0,
                    1.0,
                    0.0,
                );
                let a = p.H(-2.0, 0.0, 12.0);
                let b = p.H(-4.0, 0.0, 21.0);
                p.P(
                    a,
                    2.6,
                    b,
                    1.0,
                    Part::Spike,
                    0.6,
                    p.U,
                    0.0,
                    1.0,
                    0.0,
                );
                for side in [1.0f32, -1.0] {
                    let a = p.H(-1.0, side * 4.0, 11.0);
                    let b = p.H(-3.0, side * 7.5, 18.0);
                    p.P(
                        a,
                        1.8,
                        b,
                        0.7,
                        Part::Spike,
                        0.5,
                        p.U,
                        0.0,
                        1.0,
                        0.0,
                    );
                }
            } else {
                let a = p.H(7.0, 0.0, -4.0);
                let b = p.H(21.0, 0.0, -6.0);
                p.P(
                    a,
                    8.0 * p.hs,
                    b,
                    4.0 * p.hs,
                    Part::Muzzle,
                    3.0,
                    p.U,
                    0.0,
                    1.0,
                    0.0,
                );
            }
        }
        MuzzleShape::Blunt => {
            if p.prof.head == HeadShape::Flat {
                // A hippo's muzzle is a wide, heavy pad that juts well past the skull.
                let a = p.H(6.0, 0.0, -5.5);
                let b = p.H(36.0, 0.0, -7.5);
                p.P(
                    a,
                    14.5 * p.hs,
                    b,
                    13.2 * p.hs,
                    Part::Snout,
                    1.6,
                    p.U,
                    0.0,
                    1.0,
                    0.0,
                );
                for side in [1.0f32, -1.0] {
                    let a = p.H(32.0, side * 5.5, -6.0);
                    let b = p.H(35.0, side * 6.2, -6.4);
                    p.P(
                        a,
                        2.4 * p.hs,
                        b,
                        2.0 * p.hs,
                        Part::Acc,
                        0.8,
                        p.U,
                        0.0,
                        1.0,
                        0.0,
                    );
                }
            } else {
                let a = p.H(7.0, 0.0, -5.0);
                let b = p.H(13.5, 0.0, -6.0);
                p.P(
                    a,
                    8.5 * p.hs,
                    b,
                    6.5 * p.hs,
                    Part::Muzzle,
                    3.0,
                    p.U,
                    0.0,
                    1.0,
                    0.0,
                );
            }
        }
        MuzzleShape::Disc => {
            let a = p.H(9.0, 0.0, -4.5);
            let b = p.H(17.0, 0.0, -5.5);
            p.P(
                a,
                9.5 * p.hs,
                b,
                8.2 * p.hs,
                Part::Snout,
                2.5,
                p.U,
                0.0,
                1.0,
                0.0,
            );
        }
        MuzzleShape::Beak => {
            if has(Extra::HugeBill) {
                // A toucan's bill is longer than the head and slightly down-curved.
                let a = p.H(6.0, 0.0, -0.6);
                let b = p.H(30.0, 0.0, -2.4);
                p.P(
                    a,
                    10.5 * p.hs,
                    b,
                    9.0 * p.hs,
                    Part::Beak,
                    1.2,
                    p.U,
                    0.0,
                    1.0,
                    0.0,
                );
                let a = p.H(30.0, 0.0, -2.4);
                let b = p.H(46.0, 0.0, -8.5);
                p.P(
                    a,
                    9.0 * p.hs,
                    b,
                    3.2 * p.hs,
                    Part::Beak,
                    1.0,
                    p.U,
                    0.0,
                    1.0,
                    0.0,
                );
            } else if has(Extra::FlatBill) {
                // A duck or swan bill is broad and flat, wider toward the tip.
                let a = p.H(6.5, 0.0, -3.2);
                let b = p.H(24.0, 0.0, -4.6);
                p.P(
                    a,
                    3.8 * p.hs,
                    b,
                    5.2 * p.hs,
                    Part::Beak,
                    1.2,
                    p.U,
                    0.0,
                    1.0,
                    0.0,
                );
                let a = p.H(7.0, 3.8 * p.hs, -3.2);
                let b = p.H(23.5, 5.2 * p.hs, -4.6);
                p.P(
                    a,
                    2.4 * p.hs,
                    b,
                    2.8 * p.hs,
                    Part::Beak,
                    1.3,
                    p.U,
                    0.0,
                    1.0,
                    0.0,
                );
                let a = p.H(7.0, -3.8 * p.hs, -3.2);
                let b = p.H(23.5, -5.2 * p.hs, -4.6);
                p.P(
                    a,
                    2.4 * p.hs,
                    b,
                    2.8 * p.hs,
                    Part::Beak,
                    1.3,
                    p.U,
                    0.0,
                    1.0,
                    0.0,
                );
            } else if has(Extra::HookedBeak) {
                // A raptor or parrot beak hooks down at the tip.
                let a = p.H(8.0, 0.0, -1.6);
                let b = p.H(20.0, 0.0, -3.2);
                p.P(
                    a,
                    5.8 * p.hs,
                    b,
                    4.0 * p.hs,
                    Part::Beak,
                    1.1,
                    p.U,
                    0.0,
                    1.0,
                    0.0,
                );
                let a = p.H(20.0, 0.0, -3.2);
                let b = p.H(26.5, 0.0, -10.5);
                p.P(
                    a,
                    4.0 * p.hs,
                    b,
                    1.1 * p.hs,
                    Part::Beak,
                    0.9,
                    p.U,
                    0.0,
                    1.0,
                    0.0,
                );
            } else if has(Extra::BentBill) {
                // A flamingo bill bends sharply downward in the middle.
                let a = p.H(7.5, 0.0, -2.0);
                let b = p.H(18.0, 0.0, -3.2);
                p.P(
                    a,
                    4.4 * p.hs,
                    b,
                    3.6 * p.hs,
                    Part::Beak,
                    1.1,
                    p.U,
                    0.0,
                    1.0,
                    0.0,
                );
                let a = p.H(18.0, 0.0, -3.2);
                let b = p.H(23.0, 0.0, -13.0);
                p.P(
                    a,
                    3.6 * p.hs,
                    b,
                    1.3 * p.hs,
                    Part::Beak,
                    1.0,
                    p.U,
                    0.0,
                    1.0,
                    0.0,
                );
            } else if has(Extra::LongBeak) {
                // A kiwi's bill is a long, slender probe, longer than the head.
                let a = p.H(8.0, 0.0, -2.0);
                let b = p.H(48.0, 0.0, -6.5);
                p.P(
                    a,
                    3.6 * p.hs,
                    b,
                    0.9 * p.hs,
                    Part::Beak,
                    0.9,
                    p.U,
                    0.0,
                    1.0,
                    0.0,
                );
            } else {
                let a = p.H(8.0, 0.0, -2.5);
                let b = p.H(21.0, 0.0, -5.5);
                p.P(
                    a,
                    4.6 * p.hs,
                    b,
                    0.9 * p.hs,
                    Part::Beak,
                    1.2,
                    p.U,
                    0.0,
                    1.0,
                    0.0,
                );
            }
        }
        MuzzleShape::None => {}
    }

    // MARK: Ears
    let e = s.ears;
    let back = pose.earBack;
    for side in [1.0f32, -1.0] {
        match p.prof.ears {
            EarShape::None => {}
            EarShape::Tiny => {
                let a = p.H(-2.0, side * 10.0, 9.0);
                let b = p.H(-3.0 - 2.0 * back, side * 11.5, 12.0);
                p.P(
                    a,
                    4.0 * e,
                    b,
                    3.4 * e,
                    Part::Ear,
                    2.0,
                    p.F,
                    0.0,
                    1.0,
                    side,
                );
            }
            EarShape::Round => {
                let a = p.H(-2.0, side * 12.0, 12.0);
                let b = p.H(-3.0 - 4.0 * back, side * 14.0, 17.0);
                p.P(
                    a,
                    7.0 * e,
                    b,
                    7.0 * e,
                    Part::Ear,
                    2.0,
                    p.F,
                    0.0,
                    1.0,
                    side,
                );
            }
            EarShape::BigEars => {
                let a = p.H(-3.0, side * 15.0, 11.0);
                let b = p.H(-6.0 - 5.0 * back, side * 22.0, 14.0);
                p.P(
                    a,
                    13.0 * e,
                    b,
                    12.0 * e,
                    Part::Ear,
                    3.0,
                    p.F,
                    0.0,
                    1.0,
                    side,
                );
            }
            EarShape::Floppy => {
                // Floppy ears hang beside the head instead of standing up like a cat's.
                let a = p.H(-2.0, side * 11.0, 9.0);
                let b = p.H(-5.0 - 4.0 * back, side * 16.5, -3.5);
                p.P(
                    a,
                    6.0 * e,
                    b,
                    4.4 * e,
                    Part::Ear,
                    2.2,
                    p.F,
                    0.0,
                    1.0,
                    side,
                );
            }
            EarShape::Long => {
                let a = p.H(-3.0, side * 9.0, 10.0);
                let b = p.H(-3.0 - 3.0 * back, side * 11.5, 22.0 * e);
                p.P(
                    a,
                    6.5 * e,
                    b,
                    5.4 * e,
                    Part::Ear,
                    2.0,
                    p.F,
                    0.0,
                    1.0,
                    side,
                );
            }
            EarShape::Tufted => {
                let a = p.H(-2.0, side * 10.0, 10.0);
                let b = p.H(-3.0 - 3.0 * back, side * 12.0, 19.0);
                p.P(
                    a,
                    6.0 * e,
                    b,
                    5.0 * e,
                    Part::Ear,
                    2.0,
                    p.F,
                    0.0,
                    1.0,
                    side,
                );
            }
            EarShape::Pointy => {
                // A horse's ears stand taller and closer together than a cat's.
                let horse = has(Extra::Mane) && !has(Extra::Ruff);
                let tall = ((if horse { 30.0 } else { 24.0 }) - 6.0 * back) * e
                    * (1.0 - pose.tuck * 0.55);
                let spread: f32 = if horse { 8.0 } else { 11.0 };
                let mid = p.H(-2.5 - 4.0 * back, side * (spread + 2.0 * back), 9.0 + tall * 0.5);
                let tip = p.H(
                    -4.0 - 11.0 * back,
                    side * (spread + 2.0 + 6.0 * back),
                    9.0 + tall,
                );
                let a = p.H(-2.0, side * (spread - 2.0), 7.0);
                p.P(
                    a,
                    if horse { 8.4 } else { 10.5 },
                    mid,
                    if horse { 5.4 } else { 6.9 },
                    Part::Ear,
                    6.0,
                    p.F,
                    0.0,
                    0.5,
                    side,
                );
                p.P(
                    mid,
                    if horse { 5.4 } else { 6.9 },
                    tip,
                    1.5 + pose.tuck * 3.0,
                    Part::Ear,
                    5.0,
                    p.F,
                    0.5,
                    1.0,
                    side,
                );
            }
        }
    }

    // MARK: Legs
    // How far the body travels in one cycle. The animals whose legs are drawn
    // from the body itself, rather than from the pose's foot joints, have to
    // give this distance back, or their legs skid along behind them.
    let drift: f32 = if p.speed > 0.0 { p.speed / max(0.2, p.gait) } else { 0.0 };
    // The legs that are drawn from the body step, so the foot is planted for
    // most of the cycle and reaches forward in the rest. The travel is given
    // back as the cycle goes on, so the planted foot stays over the ground,
    // and the foot jumps forward at the moment it lifts.
    let phase = p.phase;
    let step_back = |offset: f32| -> f32 { drift * frac(phase + offset) };
    // The planted half stays on the ground. The swinging half lifts, using
    // the same stance share as `legStep`, so a spider no longer skates.
    let swing_lift = |offset: f32| -> f32 {
        if !(drift > 0.0) {
            return 0.0;
        }
        let u = frac(phase + offset);
        let stance = 0.55;
        if u < stance {
            return 0.0;
        }
        let q = (u - stance) / max(0.05, 1.0 - stance);
        4.0 * sin(std::f32::consts::PI * q)
    };
    // The pose already places the paw exactly where the foot has to be: the
    // animator slides it back in the body's own frame by the distance the body
    // covers, so that a planted foot stays put in the world. So the rig must
    // not compensate a second time, or the leg gets pulled twice as far back
    // as it should and ends up stretched behind the animal.
    //
    // The way the leg is bent is what tells a cat from a dog. A cat is a
    // digitigrade animal: it walks on its toes with the heel lifted, so the
    // ankle folds backwards and the long bone is set at an angle. A dog is a
    // plantigrade animal: it walks on the whole of its foot, so the leg comes
    // straight down and the foot lies flat. A hoofed animal has a single
    // hard hoof at the end of a straight leg.
    match p.prof.aspect {
        Aspect::Quadruped => {
            // The pose already lifts the body to match the leg length, so the legs
            // simply reach down from where the body sits.
            profile_leg(
                &mut p,
                pose.chest + V3(0.0, 6.0, -3.0),
                pose.fl,
                true,
            );
            profile_leg(
                &mut p,
                pose.chest + V3(0.0, -6.0, -3.0),
                pose.fr,
                true,
            );
            profile_leg(
                &mut p,
                pose.hip + V3(-1.0, 7.0, -3.0),
                pose.hl,
                false,
            );
            profile_leg(
                &mut p,
                pose.hip + V3(-1.0, -7.0, -3.0),
                pose.hr,
                false,
            );
        }
        Aspect::Bird => {
            // Two slender legs. A bird's leg bends backwards at the ankle, so
            // the shape is drawn as two pieces with the joint behind the line of
            // the body, rather than as one straight post.
            for (side, paw) in [(1.0f32, pose.hl), (-1.0f32, pose.hr)] {
                let root = pose.hip + V3(2.0, side * 5.5, -6.0);
                // The heel sits behind the ankle: that is the backward bend that
                // tells a bird's leg from a mammal's.
                let heel = V3(paw.x - 2.5, paw.y, paw.z + 5.0);
                let ankle = V3(paw.x + 0.5, paw.y, paw.z + 2.0);
                p.P(root, 3.4, heel, 2.2, Part::BirdLeg, 2.0, V3(0.0, 0.0, 1.0), 0.0, 1.0, 0.0);
                p.P(heel, 2.2, ankle, 2.0, Part::BirdLeg, 1.5, V3(0.0, 0.0, 1.0), 0.0, 1.0, 0.0);
                let fx = paw.x;
                let fy = paw.y;
                let fz: f32 = 1.4;
                if has(Extra::Webbed) {
                    // A duck and a swan have webbed feet: a single broad paddle
                    // instead of separate toes.
                    p.P(
                        V3(fx - 1.0, fy, fz),
                        3.0,
                        V3(fx + 9.0, fy, fz - 0.4),
                        4.2,
                        Part::BirdLeg,
                        1.8,
                        V3(0.0, 0.0, 1.0),
                        0.0,
                        1.0,
                        0.0,
                    );
                    // The webbing is a thin fan with three ribs showing through.
                    for t in [-1.0f32, 0.0, 1.0] {
                        p.P(
                            V3(fx + 6.0, fy + t * 1.4, fz - 0.3),
                            0.9,
                            V3(fx + 9.2, fy + t * 3.4, fz - 0.6),
                            0.5,
                            Part::BirdLeg,
                            0.8,
                            V3(0.0, 0.0, 1.0),
                            0.0,
                            1.0,
                            0.0,
                        );
                    }
                } else {
                    // Three toes forward and one back, which is the usual bird's
                    // foot. An ostrich has only two toes, and the shape of the
                    // foot tells them apart.
                    let twoToed = has(Extra::TwoToes);
                    if twoToed {
                        for t in [-1.0f32, 1.0] {
                            p.P(
                                V3(fx, fy, fz),
                                1.5,
                                V3(fx + 8.5, fy + t * 3.0, fz - 0.4),
                                0.8,
                                Part::BirdLeg,
                                1.0,
                                V3(0.0, 0.0, 1.0),
                                0.0,
                                1.0,
                                0.0,
                            );
                        }
                    } else {
                        for t in [-1.0f32, 0.0, 1.0] {
                            p.P(
                                V3(fx, fy, fz),
                                1.5,
                                V3(fx + 8.5, fy + t * 3.6, fz - 0.4),
                                0.8,
                                Part::BirdLeg,
                                1.0,
                                V3(0.0, 0.0, 1.0),
                                0.0,
                                1.0,
                                0.0,
                            );
                        }
                    }
                    p.P(
                        V3(fx, fy, fz),
                        1.3,
                        V3(fx - 4.5, fy, fz - 0.2),
                        0.7,
                        Part::BirdLeg,
                        1.0,
                        V3(0.0, 0.0, 1.0),
                        0.0,
                        1.0,
                        0.0,
                    );
                }
            }
        }
        Aspect::Fish | Aspect::Cetacean => {
            // No legs: the front pair becomes pectoral fins and the rear pair pelvic fins.
            for side in [1.0f32, -1.0] {
                let pt = pose.hip + V3(-1.0, side * 7.0, -3.0);
                p.P(
                    pt,
                    5.5,
                    pt + V3(-6.0, side * 5.0, -7.0),
                    2.2,
                    Part::Fin,
                    3.0,
                    V3(0.0, 0.0, 1.0),
                    0.0,
                    1.0,
                    0.0,
                );
            }
        }
        Aspect::Serpent => {
            // A snake has no legs. Lizards and crocodiles keep the short splayed pair.
            if !has(Extra::Limbless) {
                let feet = [
                    pose.chest + V3(2.0, 8.0, -5.0),
                    pose.chest + V3(2.0, -8.0, -5.0),
                    pose.hip + V3(-4.0, 8.0, -5.0),
                    pose.hip + V3(-4.0, -8.0, -5.0),
                ];
                for (i, pt) in feet.iter().enumerate() {
                    let spread: f32 = if i % 2 == 0 { 1.0 } else { -1.0 };
                    // The foot is planted and gives back the body's travel, so it
                    // stays over the ground while the body moves over it. The legs
                    // fan forward and back as well as out, so a side view still
                    // shows four separate feet.
                    let back = step_back(i as f32 * 0.25);
                    let along: f32 = if i < 2 { 10.0 } else { -8.0 };
                    let lift = swing_lift(i as f32 * 0.25);
                    p.P(
                        *pt,
                        4.0,
                        *pt + V3(along - back, spread * 16.0, -8.0 + lift),
                        2.2,
                        if i < 2 { Part::Foreleg } else { Part::Hindleg },
                        1.6,
                        V3(0.0, 0.0, 1.0),
                        0.0,
                        1.0,
                        0.0,
                    );
                }
            }
        }
        Aspect::Arachnid => {
            // Eight jointed legs, four to a side. They fan forward and back as
            // well as out, because a side-on camera squashes a purely sideways
            // spread and the legs otherwise collapse into one rear spike.
            //
            // A spider walks its legs in two alternating sets: the first, third,
            // fifth and seventh legs step together, and the second, fourth, sixth
            // and eighth step in the gaps between them. That is what keeps the
            // body from tipping, and it is the reason a spider never falls over.
            // The sets are offset by half a cycle, so at any moment half the legs
            // are planted and half are swinging.
            for i in 0..8usize {
                let side: f32 = if i < 4 { 1.0 } else { -1.0 };
                let k = (i % 4) as f32;
                let lobster = has(Extra::Claws) && !has(Extra::Stinger);
                let root = pose.chest + V3(8.0 - k * 5.4, side * (p.cr * 0.62), 0.0 + k * 0.6);
                let knee = root + V3(10.0 - k * 7.2, side * (16.0 + k * 3.2), if lobster { 4.0 } else { 9.0 });
                // The foot is planted and gives back the body's travel, so it
                // stays over the ground while the body moves over it. The two
                // sets of legs are half a cycle apart, so one set is always
                // holding the body up while the other reaches forward.
                //
                // The whole set steps together. The legs within a set are
                // spread out along the body, so a ripple between them would
                // tear the set apart and the body would start to wobble.
                let set: f32 = if i % 2 == 0 { 0.0 } else { 0.5 };
                let back = step_back(set);
                let reach: f32 = if lobster { 32.0 } else { 38.0 };
                let lift = swing_lift(set);
                let foot = root + V3(16.0 - k * 12.5 - back, side * (reach + k * 5.5), 1.0 + lift);
                p.P(
                    root,
                    if lobster { 3.4 } else { 4.2 },
                    knee,
                    if lobster { 2.4 } else { 3.0 },
                    Part::Foreleg,
                    1.5,
                    V3(0.0, 0.0, 1.0),
                    0.0,
                    0.5,
                    0.0,
                );
                p.P(
                    knee,
                    if lobster { 2.4 } else { 3.0 },
                    foot,
                    if lobster { 1.3 } else { 1.6 },
                    Part::Forelow,
                    1.2,
                    V3(0.0, 0.0, 1.0),
                    0.5,
                    1.0,
                    0.0,
                );
                if p.wantBones {
                    let chain = vec![p.ctx.flat(root), p.ctx.flat(knee), p.ctx.flat(foot)];
                    p.bones.push(chain);
                }
            }
        }
        Aspect::Insect => {
            // Six legs, three to a side.
            //
            // An insect walks on three legs at a time: the first, third and
            // fifth form one triangle and the second, fourth and sixth form the
            // other, and the two triangles are half a cycle apart. So the body
            // is always held by three points, which is why an insect never
            // wobbles.
            for i in 0..6usize {
                let side: f32 = if i < 3 { 1.0 } else { -1.0 };
                let k = (i % 3) as f32;
                let root = pose.chest + V3(6.0 - k * 5.0, side * (p.cr * 0.55), -1.0);
                // The foot is planted and gives back the body's travel, so it
                // stays over the ground while the body moves over it. The legs
                // fan forward and back so they stay separate from a side view.
                //
                // The three legs of a triangle step together, and the two
                // triangles are half a cycle apart.
                let set: f32 = if i % 2 == 0 { 0.0 } else { 0.5 };
                let back = step_back(set);
                let lift = swing_lift(set);
                let foot = root + V3(16.0 - k * 14.0 - back, side * (30.0 + k * 5.5), 1.0 + lift);
                // The leg is drawn in two pieces with a knee between them, so it
                // bends the way an insect's leg bends and the foot is the end
                // of the lower bone.
                let knee = root + V3(9.0 - k * 6.0, side * (16.0 + k * 3.0), 4.0);
                p.P(root, 2.4, knee, 1.8, Part::Foreleg, 1.4, V3(0.0, 0.0, 1.0), 0.0, 0.5, 0.0);
                p.P(knee, 1.8, foot, 1.2, Part::Forelow, 1.0, V3(0.0, 0.0, 1.0), 0.5, 1.0, 0.0);
            }
            // Two antennae. They twitch, because an ant's antennae are always
            // moving: they are how the animal feels its way.
            for side in [1.0f32, -1.0] {
                let base = pose.chest + V3(5.0, side * 2.5, 4.0);
                let flick = sin(p.phase * 2.0 * std::f32::consts::PI * 3.0
                    + if side > 0.0 { 0.0 } else { 1.1 })
                    * 1.8;
                p.P(
                    base,
                    1.3,
                    base + V3(14.0 + flick, side * 5.0, 10.0 + flick * 0.6),
                    0.5,
                    Part::Claw,
                    0.8,
                    p.U,
                    0.0,
                    1.0,
                    0.0,
                );
            }
        }
        Aspect::Cephalopod => {
            // A rounded mantle with eight radiating arms.
            p.P(
                pose.hip + V3(-4.0, 0.0, 4.0),
                13.0 * s.chub,
                pose.chest + V3(4.0, 0.0, 3.0),
                13.0 * s.chub,
                Part::Body,
                5.0,
                p.dorsal,
                0.0,
                1.0,
                0.0,
            );
            for i in 0..8usize {
                let a = i as f32 / 8.0 * 2.0 * std::f32::consts::PI;
                let root = pose.hip + V3(2.0, 0.0, -2.0);
                // Each arm follows the pulse a little later than the one
                // before it, the same phase delay the fish fins use.
                let delay = i as f32 * 0.42;
                let sway = sin(p.phase * 2.0 * std::f32::consts::PI - delay);
                let trail = sin(p.phase * 2.0 * std::f32::consts::PI - delay - 0.7);
                let mid = root + V3(cos(a) * 16.0 + sway * 1.6, sin(a) * 18.0 + sway * 2.2, -12.0 + trail * 1.8);
                let tip = mid + V3(cos(a) * 12.0 + trail * 2.4, sin(a) * 14.0 + trail * 2.8, -14.0 + sway * 2.2);
                p.P(root, 4.2, mid, 2.8, Part::Fin, 1.8, V3(0.0, 0.0, 1.0), 0.0, 1.0, 0.0);
                p.P(mid, 2.8, tip, 1.2, Part::Fin, 1.4, V3(0.0, 0.0, 1.0), 0.0, 1.0, 0.0);
            }
        }
        Aspect::Jelly => {
            // A pulsing bell with trailing tentacles.
            p.P(
                pose.chest + V3(0.0, 0.0, 8.0),
                15.0 * s.chub,
                pose.hip + V3(0.0, 0.0, -2.0),
                11.0 * s.chub,
                Part::Body,
                5.0,
                p.dorsal,
                0.0,
                1.0,
                0.0,
            );
            for i in 0..8usize {
                let side: f32 = if i < 4 { 1.0 } else { -1.0 };
                let k = (i % 4) as f32;
                let root = pose.hip + V3(k * 1.6, side * (3.0 + k * 2.4), -4.0);
                let delay = i as f32 * 0.38;
                let sway = sin(p.phase * 2.0 * std::f32::consts::PI * 1.4 - delay);
                let trail = sin(p.phase * 2.0 * std::f32::consts::PI * 1.4 - delay - 0.85);
                p.P(
                    root,
                    1.6,
                    root + V3(-2.0 + k + sway * 1.4, side * 1.6 + trail * 1.8, -22.0 - k * 2.0 + sway * 1.2),
                    0.6,
                    Part::Fin,
                    1.3,
                    V3(0.0, 0.0, 1.0),
                    0.0,
                    1.0,
                    0.0,
                );
            }
        }
    }

    // MARK: Wings
    if p.prof.aspect == Aspect::Bird || p.prof.aspect == Aspect::Insect {
        let flap = (pose.fl.z + pose.fr.z) * 0.45;
        for side in [1.0f32, -1.0] {
            let shoulder = pose.chest + V3(-1.0, side * (p.cr * 0.72), 3.0);
            let mid = simd_mix(pose.chest, pose.hip, 0.55) + V3(0.0, side * (p.hr * 0.86), 1.0 + flap);
            let tip = pose.hip + V3(-9.0, side * (p.hr * 0.62), -1.0 + flap * 1.4);
            if p.prof.aspect == Aspect::Insect {
                // A worker ant has no wings. A butterfly's wings are broad
                // plates that beat, and they reach forward and back because a
                // side-on camera squashes a purely sideways spread.
                if s.animal == Animal::Butterfly {
                    // Fat overlapping lobes make a wing plate. Thin tubes read
                    // as sticks, and a stick does not change the silhouette.
                    let beat = sin(pose.fl.z * 2.2) * 8.0;
                    p.P(
                        shoulder,
                        11.0,
                        shoulder + V3(20.0, side * (34.0 + beat), 14.0),
                        9.5,
                        Part::Fin,
                        2.4,
                        V3(0.0, side, 0.0),
                        0.0,
                        1.0,
                        0.0,
                    );
                    p.P(
                        shoulder,
                        11.0,
                        shoulder + V3(4.0, side * (40.0 + beat), 2.0),
                        9.5,
                        Part::Fin,
                        2.4,
                        V3(0.0, side, 0.0),
                        0.0,
                        1.0,
                        0.0,
                    );
                    p.P(
                        shoulder,
                        10.0,
                        shoulder + V3(-14.0, side * (34.0 + beat), -6.0),
                        8.5,
                        Part::Fin,
                        2.2,
                        V3(0.0, side, 0.0),
                        0.0,
                        1.0,
                        0.0,
                    );
                    p.P(
                        shoulder + V3(-3.0, 0.0, -2.0),
                        9.5,
                        shoulder + V3(-26.0, side * (30.0 + beat), -10.0),
                        8.0,
                        Part::Fin,
                        2.2,
                        V3(0.0, side, 0.0),
                        0.0,
                        1.0,
                        0.0,
                    );
                    p.P(
                        shoulder + V3(-3.0, 0.0, -2.0),
                        8.5,
                        shoulder + V3(-32.0, side * (22.0 + beat), -16.0),
                        7.0,
                        Part::Fin,
                        2.0,
                        V3(0.0, side, 0.0),
                        0.0,
                        1.0,
                        0.0,
                    );
                }
            } else if has(Extra::PointedWings) {
                // A swallow's wing is one long swept-back blade that comes to a
                // sharp point, rather than a broad rounded one.
                let wrist = simd_mix(pose.chest, pose.hip, 0.68)
                    + V3(-4.0, side * (p.hr * 0.80), 1.0 + flap * 1.2);
                let point = pose.hip + V3(-16.0, side * (p.hr * 0.46), -2.0 + flap * 1.8);
                p.P(
                    shoulder,
                    6.4,
                    wrist,
                    4.4,
                    Part::Body,
                    3.5,
                    V3(0.0, side, 0.0),
                    0.0,
                    0.5,
                    side,
                );
                p.P(
                    wrist,
                    4.4,
                    point,
                    0.9,
                    Part::Body,
                    2.0,
                    V3(0.0, side, 0.0),
                    0.5,
                    1.0,
                    0.0,
                );
            } else {
                p.P(
                    shoulder,
                    8.0,
                    mid + V3(0.0, side * 4.0, 0.0),
                    6.6,
                    Part::Body,
                    4.0,
                    V3(0.0, side, 0.0),
                    0.0,
                    0.55,
                    side,
                );
                p.P(
                    mid + V3(0.0, side * 4.0, 0.0),
                    6.6,
                    tip + V3(-2.0, side * 3.0, 0.0),
                    2.6,
                    Part::Body,
                    2.5,
                    V3(0.0, side, 0.0),
                    0.55,
                    1.0,
                    side,
                );
            }
        }
    }

    // MARK: Tail
    let mut tailPts: Vec<(V3, f32, f32)> = Vec::new();
    let tailKind = p.prof.tail;
    if p.prof.aspect == Aspect::Fish || p.prof.aspect == Aspect::Cetacean {
        if has(Extra::Upright) {
            // A seahorse tail curls down and forward, ready to grip.
            let mut q = pose.hip + V3(-1.0, 0.0, -2.0);
            for i in 0..11usize {
                let a = i as f32 * 0.52;
                let nq = q + V3(sin(a) * 5.2 - 0.6, 0.0, -cos(a) * 5.0);
                p.P(
                    q,
                    4.8 - i as f32 * 0.28,
                    nq,
                    4.2 - i as f32 * 0.28,
                    Part::Tail,
                    1.2,
                    V3(0.0, 0.0, 1.0),
                    0.0,
                    1.0,
                    0.0,
                );
                q = nq;
            }
        } else {
            // Catalogue fish end in a fan-shaped caudal fin, not a mammal tail.
            // The fin is carried on the end of the wave, so the body and the
            // tail move as one curve instead of the tail swinging on its own.
            let wave = p.prof.spineWave(p.phase);
            let base = pose.hip + pose.tailBase;
            let sway = pose.tailSide * 8.0;
            let spread: f32 = 22.0 * p.prof.tail_len;
            let len: f32 = 26.0 * p.prof.tail_len;
            let ped = base + V3(-8.0, sway * 0.4, 1.0);
            p.P(base, 6.5 * s.chub, ped, 4.4 * s.chub, Part::Tail, 2.5, V3(0.0, 0.0, 1.0), 0.0, 1.0, 0.0);
            // The fin sits where the wave has carried the end of the body.
            let finSway = wave.offset(-0.35) + sway;
            p.P(
                ped,
                4.4 * s.chub,
                ped + V3(-len, finSway, spread),
                2.0,
                Part::Fin,
                1.8,
                V3(0.0, 0.0, 1.0),
                0.0,
                1.0,
                0.0,
            );
            p.P(
                ped,
                4.4 * s.chub,
                ped + V3(-len * 0.92, finSway * 0.8, -spread * 0.85),
                2.0,
                Part::Fin,
                1.8,
                V3(0.0, 0.0, 1.0),
                0.0,
                1.0,
                0.0,
            );
            p.P(
                ped,
                4.4 * s.chub,
                ped + V3(-len * 1.02, finSway, spread * 0.08),
                2.2,
                Part::Fin,
                1.8,
                V3(0.0, 0.0, 1.0),
                0.0,
                1.0,
                0.0,
            );
            tailPts.push((ped + V3(-len, finSway, spread), 2.0, 1.0));
        }
        // Dorsal fin along the back.
        if !has(Extra::Upright) {
            let base = simd_mix(pose.hip, pose.chest, 0.42);
            let r = mix(p.hr, p.cr, 0.42);
            p.P(
                base + p.dorsal * r * 0.78,
                8.5,
                base + p.dorsal * (r * 0.78 + 18.0),
                1.6,
                Part::Fin,
                2.4,
                V3(0.0, 1.0, 0.0),
                0.0,
                1.0,
                0.0,
            );
        }
    } else if has(Extra::FanTail) {
        // A peacock's train is a fan of long feathers, not a single stick.
        let root = pose.hip + pose.tailBase;
        for i in 0..9usize {
            let k = i as f32 - 4.0;
            let tip = root + V3(-24.0 - abs(k) * 1.4, k * 6.2, 22.0 + (4.0 - abs(k)) * 2.6);
            p.P(root, 3.2, tip, 1.4, Part::Plume, 1.2, V3(0.0, 0.0, 1.0), 0.0, 1.0, 0.0);
            p.P(
                tip,
                2.4,
                tip + V3(-2.0, k * 0.4, 1.5),
                2.0,
                Part::Acc,
                1.0,
                V3(0.0, 0.0, 1.0),
                0.0,
                1.0,
                0.0,
            );
        }
    } else if p.prof.aspect == Aspect::Arachnid && has(Extra::Claws) && !has(Extra::Stinger) {
        // A lobster ends in a segmented tail fan, not a mammal tail.
        let mut q = pose.hip + V3(-4.0, 0.0, 0.0);
        for i in 0..5usize {
            let nq = q + V3(-7.5, pose.tailSide * 2.2, -0.4);
            p.P(
                q,
                6.4 - i as f32 * 0.7,
                nq,
                5.6 - i as f32 * 0.7,
                Part::Tail,
                1.6,
                V3(0.0, 0.0, 1.0),
                0.0,
                1.0,
                0.0,
            );
            q = nq;
        }
        p.P(q, 5.2, q + V3(-14.0, 12.0, 2.0), 1.8, Part::Fin, 1.4, V3(0.0, 0.0, 1.0), 0.0, 1.0, 0.0);
        p.P(q, 5.2, q + V3(-16.0, 0.0, 2.0), 2.0, Part::Fin, 1.4, V3(0.0, 0.0, 1.0), 0.0, 1.0, 0.0);
        p.P(q, 5.2, q + V3(-14.0, -12.0, 2.0), 1.8, Part::Fin, 1.4, V3(0.0, 0.0, 1.0), 0.0, 1.0, 0.0);
        for side in [1.0f32, -1.0] {
            p.P(
                pose.head + V3(6.0, side * 3.0, 4.0),
                1.4,
                pose.head + V3(26.0, side * 10.0, 12.0),
                0.5,
                Part::Claw,
                0.8,
                p.U,
                0.0,
                1.0,
                0.0,
            );
        }
    } else if has(Extra::Stinger) {
        // A scorpion carries its tail arched over the back, ending in a
        // sting. The tail sways, because the sting is held out ready and
        // the tail is what moves it.
        let root = pose.hip + V3(-4.0, 0.0, 4.0);
        // The sway grows towards the sting, so the tip moves most and the
        // base stays where it grows out of the body.
        let sway = pose.tailSide * 9.0;
        let mid = root + V3(-12.0, sway * 0.35, 18.0);
        let crest = mid + V3(8.0, sway * 0.75, 16.0);
        let tip = crest + V3(12.0, sway, 5.0);
        p.P(root, 5.0, mid, 3.8, Part::Tail, 1.8, V3(0.0, 0.0, 1.0), 0.0, 1.0, 0.0);
        p.P(mid, 3.8, crest, 2.8, Part::Tail, 1.5, V3(0.0, 0.0, 1.0), 0.0, 1.0, 0.0);
        p.P(crest, 2.8, tip, 1.6, Part::Tail, 1.2, V3(0.0, 0.0, 1.0), 0.0, 1.0, 0.0);
        p.P(tip, 2.6, tip + V3(7.0, sway * 0.2, -4.0), 0.5, Part::Spike, 0.6, V3(0.0, 0.0, 1.0), 0.0, 1.0, 0.0);
    } else if has(Extra::ForkedTail) {
        // A forked tail is two long streamers that splay apart, with a short
        // pair of feathers between them. The gap is what makes the shape
        // readable at a glance.
        let root = pose.hip + pose.tailBase;
        let dir = V3(
            -cos(pose.tailUp) * cos(pose.tailSide),
            cos(pose.tailUp) * sin(pose.tailSide),
            sin(pose.tailUp),
        );
        let len = 52.0 * s.tail * p.prof.tail_len;
        // The short middle feathers.
        let mid = root + dir * (len * 0.22);
        p.P(root, 5.0, mid, 2.6, Part::Tail, 2.0, V3(-1.0, 0.0, 0.0), 0.0, 1.0, 0.0);
        // The two long streamers, splayed out to the sides.
        for side in [1.0f32, -1.0] {
            let spread = V3(0.0, side * 9.5, 0.0);
            let a = root + spread * 0.5 + dir * (len * 0.25);
            let b = root + spread + dir * (len * 0.95);
            p.P(a, 4.0, b, 0.8, Part::Tail, 1.8, V3(-1.0, 0.0, 0.0), 0.3, 1.0, 0.0);
            tailPts.push((b, 0.8, 1.0));
        }
    } else if p.prof.aspect == Aspect::Bird && tailKind != TailKind::Puff && !has(Extra::ForkedTail) {
        // A bird's tail is a fan of feathers pointing back, not a cat tail
        // curled over the body.
        let root = pose.hip + pose.tailBase;
        let dir = V3(
            -cos(pose.tailUp) * cos(pose.tailSide),
            cos(pose.tailUp) * sin(pose.tailSide),
            sin(pose.tailUp),
        );
        let len = 24.0 * s.tail * max(p.prof.tail_len, 0.7);
        for i in 0..5usize {
            let k = i as f32 - 2.0;
            let tip = root + dir * len + V3(-1.5, k * 3.4, k * 0.35);
            p.P(root, 3.6, tip, 1.5, Part::Plume, 1.2, V3(0.0, 0.0, 1.0), 0.0, 1.0, 0.0);
            tailPts.push((tip, 1.5, 1.0));
        }
    } else if tailKind == TailKind::Puff {
        let n = pose.hip + V3(-p.hr * 0.95, 0.0, 4.0);
        let pr: f32 = 7.0 * s.tail;
        p.P(n, pr, n + V3(-1.0, 0.0, 1.0), pr, Part::Tail, 1.0, V3(0.0, 0.0, 1.0), 0.0, 1.0, 0.0);
    } else {
        let mut tp = pose.hip + pose.tailBase;
        let n = 16usize;
        let seg = 60.0 * s.tail * p.prof.tail_len / n as f32;
        let mut el = pose.tailUp;
        let kangarooTail = has(Extra::Pouches);
        for i in 0..n {
            let t0 = i as f32 / n as f32;
            let t1 = (i + 1) as f32 / n as f32;
            let dir = V3(
                -cos(el) * cos(pose.tailSide),
                cos(el) * sin(pose.tailSide),
                sin(el),
            );
            let mut q = tp + dir * seg;
            q.z = max(q.z, if kangarooTail { 3.2 } else { 4.5 });
            let rad = |t: f32| -> f32 {
                // A kangaroo's tail is a thick muscular prop, heavy at the base.
                if kangarooTail {
                    return 9.4 - 5.6 * t;
                }
                let thin = 5.2 - 2.2 * t;
                let bushy = if tailKind == TailKind::Ringed {
                    max(s.fluff, 2.2)
                } else {
                    s.fluff
                };
                thin + (bushy - 1.0) * 4.2 * sin(std::f32::consts::PI * min(1.0, 0.12 + t * 0.86))
                    + if t == 0.0 { 0.8 } else { 0.0 }
            };
            // A horse's tail is darker than the coat, so the hanging switch
            // still reads against a white body.
            let tailPart: Part = if has(Extra::Mane) && !has(Extra::Ruff) {
                Part::Acc
            } else {
                Part::Tail
            };
            p.P(
                tp,
                rad(t0),
                q,
                rad(t1),
                tailPart,
                if i == 0 { 7.0 } else { 1.5 },
                V3(-1.0, 0.0, 0.0),
                t0,
                t1,
                0.0,
            );
            tp = q;
            tailPts.push((q, rad(t1), t1));
            let u = i as f32 / (n - 1) as f32;
            let share = 7.0 / n as f32 * (0.55 + 0.9 * u);
            el += pose.tailCurl * 1.16 * share;
        }
    }

    // MARK: Extras
    //
    // Swift iterates the profile's own `extras` array, which is in the order
    // the species data lists them. The Rust profile keeps the extras in a
    // bit-set, which has no order, so the order is restored from this table.
    for extra in ordered_extras(s.animal).iter().copied() {
        if !has(extra) {
            continue;
        }
        match extra {
            Extra::Trunk => {
                // An elephant's trunk: a long tapering chain hanging from the muzzle.
                let mut q = p.H(14.0, 0.0, -6.0);
                for i in 0..6usize {
                    let t0 = i as f32 / 6.0;
                    let t1 = (i + 1) as f32 / 6.0;
                    let nq = q + V3(1.6, 0.0, -6.4);
                    p.P(
                        q,
                        6.0 - i as f32 * 0.7,
                        nq,
                        5.2 - i as f32 * 0.7,
                        Part::Muzzle,
                        2.8,
                        V3(0.0, 0.0, 1.0),
                        t0,
                        t1,
                        0.0,
                    );
                    q = nq;
                }
            }
            Extra::Tusks => {
                for side in [1.0f32, -1.0] {
                    let a = p.H(10.0, side * 4.5, -3.5);
                    let b = p.H(19.0, side * 6.5, -6.5);
                    p.P(a, 2.8, b, 1.2, Part::Horn, 1.0, p.F, 0.0, 1.0, 0.0);
                }
            }
            Extra::Hump => {
                let a = simd_mix(pose.hip, pose.chest, 0.28) + V3(0.0, 0.0, p.hr * 2.05);
                let b = simd_mix(pose.hip, pose.chest, 0.56) + V3(0.0, 0.0, p.hr * 2.22);
                p.P(
                    a,
                    20.0 * s.chub,
                    b,
                    18.0 * s.chub,
                    Part::Body,
                    1.4,
                    p.dorsal,
                    0.0,
                    1.0,
                    0.0,
                );
            }
            Extra::Mane => {
                // A horse mane runs along the neck. A lion, which also has a ruff,
                // wears a fuller mane that frames the head.
                let c = pose.chest;
                let h = pose.head;
                let lion = has(Extra::Ruff);
                // A raised neck needs the mane on its crest, not straight up in
                // world space, or the hair stays buried inside the neck.
                let neckAxis = simd_normalize(h - c);
                let crest = simd_normalize(V3(-neckAxis.z, 0.0, neckAxis.x) + V3(0.0, 0.0, 0.001));
                for i in 0..(if lion { 10usize } else { 12usize }) {
                    let t = i as f32 / (if lion { 9.0 } else { 11.0 });
                    let root = simd_mix(c, h, 0.10 + t * 0.82);
                    let tip = root + crest * ((if lion { 16.0 } else { 20.0 }) - t * 4.0) + V3(-6.0, 0.0, 0.0);
                    p.P(
                        root,
                        if lion { 9.0 } else { 6.4 },
                        tip,
                        if lion { 5.2 } else { 2.8 },
                        Part::Acc,
                        1.6,
                        crest,
                        0.0,
                        1.0,
                        0.0,
                    );
                }
                if lion {
                    // A lion's mane is a thick ring around the head, not a thin crest.
                    for i in 0..14usize {
                        let a = i as f32 / 14.0 * 2.0 * std::f32::consts::PI;
                        let root = p.H(-1.0, cos(a) * 8.0, sin(a) * 7.0);
                        let tip = p.H(-6.0, cos(a) * 22.0, sin(a) * 20.0);
                        p.P(root, 7.6, tip, 5.0, Part::Acc, 3.4, p.F, 0.0, 1.0, 0.0);
                    }
                } else {
                    // A horse's mane also falls down the side of the neck, which
                    // is what makes the crest readable from a three-quarter view.
                    for side in [1.0f32, -1.0] {
                        for i in 0..7usize {
                            let t = i as f32 / 6.0;
                            let root = simd_mix(c, h, 0.16 + t * 0.72);
                            let tip = root + crest * 8.0 + V3(-5.0, side * 9.0, -12.0 - t * 3.0);
                            p.P(root, 5.2, tip, 2.4, Part::Acc, 1.4, crest, 0.0, 1.0, 0.0);
                        }
                    }
                    // A horse's forelock falls over the forehead.
                    let a = p.H(2.0, 0.0, 12.0);
                    let b = p.H(10.0, 0.0, 4.0);
                    p.P(a, 5.0, b, 2.4, Part::Acc, 1.6, p.U, 0.0, 1.0, 0.0);
                }
            }
            Extra::Ruff => {
                // A cheek ruff frames the head on both sides.
                for side in [1.0f32, -1.0] {
                    for i in 0..3usize {
                        let k = i as f32;
                        let root = simd_mix(pose.chest, pose.head, 0.38 + k * 0.10);
                        p.P(
                            root,
                            3.4,
                            root + V3(-2.5 + k * 2.0, side * (8.5 + k * 1.5), -3.5),
                            2.0,
                            Part::Acc,
                            2.0,
                            p.dorsal,
                            0.0,
                            1.0,
                            0.0,
                        );
                    }
                }
            }
            Extra::Antlers => {
                for side in [1.0f32, -1.0] {
                    let base = p.H(-2.0, side * 5.5, 13.0);
                    p.P(base, 4.2, p.H(-6.0, side * 12.0, 36.0), 2.4, Part::Horn, 0.8, p.F, 0.0, 1.0, 0.0);
                    p.P(
                        p.H(-6.0, side * 12.0, 36.0),
                        2.4,
                        p.H(-14.0, side * 20.0, 46.0),
                        1.2,
                        Part::Horn,
                        0.7,
                        p.F,
                        0.0,
                        1.0,
                        0.0,
                    );
                    p.P(
                        p.H(-8.0, side * 10.0, 30.0),
                        2.0,
                        p.H(-16.0, side * 16.0, 40.0),
                        1.0,
                        Part::Horn,
                        0.7,
                        p.F,
                        0.0,
                        1.0,
                        0.0,
                    );
                }
            }
            Extra::BigEars => {
                // Elephant ears are huge fans set on the sides of the head.
                for side in [1.0f32, -1.0] {
                    let a = p.H(-3.0, side * 12.0, 4.0);
                    let b = p.H(-8.0, side * 24.0, -2.0);
                    p.P(
                        a,
                        11.0 * s.ears,
                        b,
                        9.0 * s.ears,
                        Part::Ear,
                        3.0,
                        p.F,
                        0.0,
                        1.0,
                        side,
                    );
                }
            }
            Extra::Shell => {
                // A banded carapace over the torso.
                let a = simd_mix(pose.hip, pose.chest, 0.15) + V3(0.0, 0.0, p.hr * 0.75);
                let b = simd_mix(pose.hip, pose.chest, 0.62) + V3(0.0, 0.0, p.hr * 0.75);
                p.P(
                    a,
                    15.0 * s.chub,
                    b,
                    15.5 * s.chub,
                    Part::Shell,
                    4.0,
                    p.dorsal,
                    0.0,
                    1.0,
                    0.0,
                );
                for side in [1.0f32, -1.0] {
                    let a = simd_mix(pose.hip, pose.chest, 0.15)
                        + V3(0.0, side * 8.0 * s.chub, p.hr * 0.45);
                    let b = simd_mix(pose.hip, pose.chest, 0.62)
                        + V3(0.0, side * 8.0 * s.chub, p.hr * 0.45);
                    p.P(
                        a,
                        10.0 * s.chub,
                        b,
                        10.0 * s.chub,
                        Part::Shell,
                        3.5,
                        p.dorsal,
                        0.0,
                        1.0,
                        0.0,
                    );
                }
            }
            Extra::Whiskers => {
                for side in [1.0f32, -1.0] {
                    for i in 0..2usize {
                        let a = p.H(12.0, side * (3.0 + i as f32 * 2.0), -5.0);
                        let b = p.H(19.0, side * (7.0 + i as f32 * 3.0), -6.0);
                        p.P(a, 0.8, b, 0.4, Part::Acc, 1.0, p.U, 0.0, 1.0, 0.0);
                    }
                }
            }
            Extra::Crest => {
                // A plume of feathers on top of the head.
                for i in 0..3usize {
                    let k = i as f32 - 1.0;
                    let a = p.H(-2.0 + k * 3.0, 0.0, 13.0);
                    let b = p.H(-4.0 + k * 4.5, k * 1.8, 30.0 - abs(k) * 3.5);
                    p.P(a, 2.6, b, 0.9, Part::Plume, 1.1, p.U, 0.0, 1.0, 0.0);
                }
            }
            Extra::Lure => {
                // A dangling lure on a stalk above the head.
                let a = p.H(2.0, 0.0, 14.0);
                let b = p.H(6.0, 0.0, 26.0);
                p.P(a, 1.6, b, 1.0, Part::Fin, 1.2, p.U, 0.0, 1.0, 0.0);
                let a = p.H(6.0, 0.0, 26.0);
                let b = p.H(6.5, 0.0, 29.0);
                p.P(a, 3.4, b, 3.0, Part::Acc, 1.5, p.U, 0.0, 1.0, 0.0);
            }
            Extra::Webbed => {}
            Extra::Pouches => {
                // A kangaroo's pouch sits on the belly, not on the cheeks.
                let a = pose.chest + V3(2.0, 0.0, -p.hr * 0.35);
                let b = pose.hip + V3(4.0, 0.0, -p.hr * 0.15);
                p.P(
                    a,
                    7.5 * s.chub,
                    b,
                    6.5 * s.chub,
                    Part::Acc,
                    2.4,
                    p.dorsal,
                    0.0,
                    1.0,
                    0.0,
                );
            }
            Extra::ForkedTail
            | Extra::PointedWings
            | Extra::FlatBill
            | Extra::HookedBeak
            | Extra::HugeBill
            | Extra::BentBill
            | Extra::LongBeak
            | Extra::FanTail
            | Extra::Stinger
            | Extra::Limbless
            | Extra::Upright => {
                // These are drawn with the body itself, not as extra pieces.
            }
            Extra::Horns => {
                for side in [1.0f32, -1.0] {
                    let a = p.H(-1.0, side * 6.0, 12.0);
                    let b = p.H(-8.0, side * 18.0, 26.0);
                    p.P(a, 4.8, b, 2.8, Part::Horn, 0.8, p.F, 0.0, 1.0, 0.0);
                    let a = p.H(-8.0, side * 18.0, 26.0);
                    let b = p.H(-2.0, side * 26.0, 36.0);
                    p.P(a, 2.8, b, 1.1, Part::Horn, 0.7, p.F, 0.0, 1.0, 0.0);
                }
            }
            Extra::RhinoHorn => {
                let a = p.H(10.0, 0.0, -2.0);
                let b = p.H(34.0, 0.0, 20.0);
                p.P(a, 7.4, b, 1.2, Part::Horn, 0.8, p.F, 0.0, 1.0, 0.0);
                let a = p.H(3.0, 0.0, 2.0);
                let b = p.H(12.0, 0.0, 18.0);
                p.P(a, 4.6, b, 1.0, Part::Horn, 0.7, p.F, 0.0, 1.0, 0.0);
            }
            Extra::Beard => {
                let a = p.H(8.0, 0.0, -8.0);
                let b = p.H(10.0, 0.0, -16.0);
                p.P(a, 3.2, b, 1.6, Part::Acc, 1.4, p.U, 0.0, 1.0, 0.0);
            }
            Extra::Wool => {
                // A sheep's fleece is a cloud of separate puffs, so the outline
                // stays lumpy instead of blending back into a smooth ball.
                for t in [0.04f32, 0.22, 0.40, 0.58, 0.76, 0.94] {
                    let c = simd_mix(pose.hip, pose.chest, t);
                    p.P(
                        c + p.dorsal * p.hr * 1.05,
                        11.2 * s.chub,
                        c + p.dorsal * p.hr * 1.62,
                        9.6 * s.chub,
                        Part::Body,
                        0.7,
                        p.dorsal,
                        0.0,
                        1.0,
                        0.0,
                    );
                    for side in [1.0f32, -1.0] {
                        p.P(
                            c + V3(0.0, side * p.hr * 1.18, 1.0),
                            10.4 * s.chub,
                            c + V3(0.0, side * p.hr * 1.68, 5.0),
                            8.8 * s.chub,
                            Part::Body,
                            0.65,
                            p.dorsal,
                            0.0,
                            1.0,
                            0.0,
                        );
                    }
                }
                p.P(
                    pose.hip + V3(-p.hr * 0.95, 0.0, 2.0),
                    11.0 * s.chub,
                    pose.hip + V3(-p.hr * 1.42, 0.0, 5.0),
                    9.0 * s.chub,
                    Part::Body,
                    0.7,
                    p.dorsal,
                    0.0,
                    1.0,
                    0.0,
                );
                p.P(
                    pose.chest + V3(p.hr * 0.62, 0.0, 1.0),
                    10.0 * s.chub,
                    pose.chest + V3(p.hr * 1.08, 0.0, 4.0),
                    8.0 * s.chub,
                    Part::Body,
                    0.7,
                    p.dorsal,
                    0.0,
                    1.0,
                    0.0,
                );
                // A woolly crown sits above the dark face.
                let a = p.H(-2.0, 0.0, 10.0);
                let b = p.H(-4.0, 0.0, 16.0);
                p.P(
                    a,
                    9.5 * p.hs,
                    b,
                    8.0 * p.hs,
                    Part::Body,
                    1.2,
                    p.U,
                    0.0,
                    1.0,
                    0.0,
                );
            }
            Extra::Claws => {
                for side in [1.0f32, -1.0] {
                    let base = pose.chest + V3(16.0, side * 14.0, 0.0);
                    // The claw opens and closes. A lobster's claw is not a
                    // static shape: it works, and the two claws work a little
                    // out of step with each other, which is what makes a
                    // lobster look alive rather than drawn.
                    let open = sin(
                        p.phase * 2.0 * std::f32::consts::PI * 1.5
                            + if side > 0.0 { 0.0 } else { 1.6 },
                    );
                    let knuckle = base + V3(18.0, side * 14.0, 6.0);
                    p.P(base, 9.8, knuckle, 8.4, Part::Claw, 1.3, p.U, 0.0, 1.0, 0.0);
                    // The upper half of the claw.
                    p.P(
                        knuckle,
                        8.4,
                        knuckle + V3(22.0 + open * 2.0, side * 6.0, 3.0 + open * 2.5),
                        3.0,
                        Part::Claw,
                        1.0,
                        p.U,
                        0.0,
                        1.0,
                        0.0,
                    );
                    // The lower half moves towards the upper one as the claw
                    // closes, so the gap between them is the claw's opening.
                    p.P(
                        knuckle + V3(8.0, side * 2.0, 1.0),
                        3.4,
                        knuckle + V3(24.0 - open * 3.0, side * -3.0, 0.0 - open * 3.0),
                        1.4,
                        Part::Claw,
                        0.8,
                        p.U,
                        0.0,
                        1.0,
                        0.0,
                    );
                }
            }
            Extra::Ridges => {
                for i in 0..6usize {
                    let t = 0.08 + i as f32 * 0.15;
                    let c = simd_mix(pose.hip, pose.chest, t);
                    p.P(
                        c + p.dorsal * p.hr * 0.7,
                        2.4,
                        c + p.dorsal * (p.hr * 0.7 + 5.5),
                        0.6,
                        Part::Spike,
                        0.5,
                        V3(0.0, 1.0, 0.0),
                        0.0,
                        1.0,
                        0.0,
                    );
                }
            }
            Extra::TwoToes => {
                // The two toes are drawn with the foot itself.
            }
        }
    }
    p.bones
}

/// The extras of a species, in the order its species data lists them.
///
/// The Swift profile keeps its extras in an array, and the rig walks that
/// array in order, so the order the extras are declared in is the order they
/// are drawn in. The Rust profile keeps them in a bit-set, which has no
/// order, so this table restores it. It mirrors `Sources/SpeciesData.swift`.
fn ordered_extras(animal: Animal) -> &'static [Extra] {
    match animal {
        Animal::Cow => &[Extra::Horns],
        Animal::Sheep => &[Extra::Wool],
        Animal::Horse => &[Extra::Mane],
        Animal::Goat => &[Extra::Horns, Extra::Beard],
        Animal::Camel => &[Extra::Hump],
        Animal::Deer => &[Extra::Antlers],
        Animal::Elephant => &[Extra::Trunk, Extra::Tusks],
        Animal::Rhino => &[Extra::RhinoHorn],
        Animal::Crocodile => &[Extra::Ridges],
        Animal::Snake => &[Extra::Limbless],
        Animal::Lion => &[Extra::Mane, Extra::Ruff],
        Animal::Tiger => &[Extra::Ruff],
        Animal::Raccoon => &[Extra::Whiskers],
        Animal::Kangaroo => &[Extra::Pouches],
        Animal::Armadillo => &[Extra::Shell],
        Animal::Mouse => &[Extra::Whiskers],
        Animal::Duck => &[Extra::FlatBill, Extra::Webbed],
        Animal::Swan => &[Extra::FlatBill, Extra::Webbed],
        Animal::Peacock => &[Extra::Crest, Extra::FanTail],
        Animal::Parrot => &[Extra::Crest, Extra::HookedBeak],
        Animal::Flamingo => &[Extra::BentBill, Extra::Webbed],
        Animal::Eagle => &[Extra::HookedBeak],
        Animal::Toucan => &[Extra::HugeBill],
        Animal::Ostrich => &[Extra::TwoToes],
        Animal::Kiwi => &[Extra::LongBeak],
        Animal::Swallow => &[Extra::ForkedTail, Extra::PointedWings],
        Animal::Seahorse => &[Extra::Upright],
        Animal::Anglerfish => &[Extra::Lure],
        Animal::Scorpion => &[Extra::Claws, Extra::Stinger],
        Animal::Lobster => &[Extra::Claws],
        Animal::Dragon => &[Extra::Horns, Extra::Mane, Extra::Whiskers, Extra::Ridges],
        _ => &[],
    }
}

/// One leg of a profile animal: root -> knee -> paw.
fn profile_leg(p: &mut ProfileCtx<'_, '_>, root: V3, paw: V3, front: bool) {
    let bend: f32 = if front { -2.0 } else { 4.0 };
    let knee = simd_mix(root, paw, 0.52) + V3(bend, 0.0, 0.0);
    let foot = paw + V3(3.2, 0.0, 0.0);
    let thick = max(1.0, p.prof.girth);
    let kangarooHind = !front && p.prof.has_extra(Extra::Pouches);
    let kangarooFore = front && p.prof.has_extra(Extra::Pouches);
    let moleFore = p.ctx.s.animal == Animal::Mole && front;
    let slothFore = p.ctx.s.animal == Animal::Sloth && front;
    let r: f32 = if kangarooHind {
        // Swift's operator precedence puts the `* thick` only on the
        // alternative branch, so a kangaroo's hind leg is not scaled by it.
        10.6
    } else {
        let base = if kangarooFore {
            3.4
        } else if moleFore {
            10.4
        } else if slothFore {
            7.2
        } else {
            match p.prof.legs {
                LegStyle::Hoofed => 3.6,
                LegStyle::Tiny => 4.6,
                _ => 7.6,
            }
        };
        base * thick
    };
    let r2: f32 = if kangarooHind {
        7.4
    } else {
        let base = if kangarooFore {
            2.4
        } else if moleFore {
            8.6
        } else if slothFore {
            5.0
        } else {
            match p.prof.legs {
                LegStyle::Hoofed => 2.4,
                LegStyle::Tiny => 3.4,
                _ => 5.6,
            }
        };
        base * thick
    };
    match p.prof.legs {
        LegStyle::Hoofed => {
            // A hoofed animal's leg is straight, and the hoof is a single
            // wedge at the bottom of it.
            p.P(
                root,
                r,
                knee,
                r2,
                if front { Part::Foreleg } else { Part::Hindleg },
                3.0,
                V3(0.0, 0.0, 1.0),
                0.0,
                0.5,
                0.0,
            );
            p.P(
                knee,
                r2,
                paw,
                r2 * 0.8,
                if front { Part::Forelow } else { Part::Hindlow },
                2.0,
                V3(0.0, 0.0, 1.0),
                0.5,
                1.0,
                0.0,
            );
            p.P(paw, r2 * 1.2, foot, r2 * 1.1, Part::Hoof, 1.2, V3(0.0, 0.0, 1.0), 0.0, 1.0, 0.0);
        }
        LegStyle::Cloven => {
            // A cloven hoof is split into two toes, which is what tells a
            // cow and a deer from a horse. The leg is straight, like a
            // horse's, and the two toes are drawn side by side at the
            // bottom of it, with a small gap between them.
            p.P(
                root,
                r,
                knee,
                r2,
                if front { Part::Foreleg } else { Part::Hindleg },
                3.0,
                V3(0.0, 0.0, 1.0),
                0.0,
                0.5,
                0.0,
            );
            p.P(
                knee,
                r2,
                paw,
                r2 * 0.8,
                if front { Part::Forelow } else { Part::Hindlow },
                2.0,
                V3(0.0, 0.0, 1.0),
                0.5,
                1.0,
                0.0,
            );
            // The two halves of the hoof. They are narrower and set apart,
            // so the pair reads as a split hoof rather than one wide one.
            for side in [1.0f32, -1.0] {
                p.P(
                    paw + V3(0.0, side * r2 * 0.62, 0.0),
                    r2 * 0.78,
                    foot + V3(0.0, side * r2 * 0.80, 0.0),
                    r2 * 0.70,
                    Part::Hoof,
                    0.9,
                    V3(0.0, 0.0, 1.0),
                    0.0,
                    1.0,
                    side,
                );
            }
        }
        LegStyle::Digitigrade => {
            // A digitigrade animal walks on its toes. The heel is lifted and
            // set behind the ankle, so the leg is a zigzag rather than a
            // post: the upper bone comes down and forwards, the lower bone
            // goes down and backwards to the heel, and the foot is the
            // short flat piece that stands on the ground.
            let ankle = simd_mix(root, paw, 0.62) + V3(bend * 1.6, 0.0, 0.0);
            let heel = paw + V3(-4.5, 0.0, 2.0);
            p.P(
                root,
                r,
                ankle,
                r2 * 1.05,
                if front { Part::Foreleg } else { Part::Hindleg },
                6.0,
                V3(0.0, 0.0, 1.0),
                0.0,
                0.5,
                0.0,
            );
            p.P(
                ankle,
                r2 * 1.05,
                heel,
                r2 * 0.78,
                if front { Part::Forelow } else { Part::Hindlow },
                4.0,
                V3(0.0, 0.0, 1.0),
                0.5,
                1.0,
                0.0,
            );
            // The foot is short and flat, because only the toes touch the
            // ground.
            p.P(heel, r2 * 0.8, foot, r2 * 0.72, Part::Paw, 2.0, V3(0.0, 0.0, 1.0), 0.0, 1.0, 0.0);
        }
        _ => {
            // A plantigrade animal walks on the whole of its foot, so the leg
            // comes straight down and the foot lies flat on the ground.
            p.P(
                root,
                r,
                knee,
                r2,
                if front { Part::Foreleg } else { Part::Hindleg },
                6.0,
                V3(0.0, 0.0, 1.0),
                0.0,
                0.5,
                0.0,
            );
            p.P(
                knee,
                r2,
                paw,
                r2 * 0.9,
                if front { Part::Forelow } else { Part::Hindlow },
                4.0,
                V3(0.0, 0.0, 1.0),
                0.5,
                1.0,
                0.0,
            );
            let footR = if moleFore {
                r2 * 1.45
            } else if slothFore {
                r2 * 1.15
            } else {
                r2 * 0.9
            };
            let footR2 = if moleFore {
                r2 * 1.3
            } else if slothFore {
                r2 * 1.05
            } else {
                r2 * 0.9
            };
            p.P(paw, footR, foot, footR2, Part::Paw, 2.0, V3(0.0, 0.0, 1.0), 0.0, 1.0, 0.0);
        }
    }
    if p.wantBones {
        let chain = vec![
            p.ctx.flat(root),
            p.ctx.flat(knee),
            p.ctx.flat(paw),
            p.ctx.flat(foot),
        ];
        p.bones.push(chain);
    }
}
