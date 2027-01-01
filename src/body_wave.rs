//! The travelling wave that runs along the body of a snake or a fish.
//!
//! Ported from `Sources/BodyWave.swift`.

use crate::math::*;
use crate::species::{Aspect, Extra, SpeciesProfile};

/// How strongly the body of this species undulates.
///
/// Zero means the body is a rigid tube, which is what a fish and a
/// snake both used to be. A snake's body is deeply waved, a lizard's
/// is waved a little, and a crocodile's barely at all, because it is
/// stiff-backed and walks on its belly.
impl SpeciesProfile {
    pub fn undulation(&self) -> f32 {
        match self.aspect {
            Aspect::Serpent => {
                if self.has_extra(Extra::Limbless) { 1.0 } else { 0.34 }
            }
            Aspect::Fish => {
                if self.has_extra(Extra::Upright) { 0.0 } else { 0.42 }
            }
            Aspect::Cetacean => 0.5,
            _ => 0.0,
        }
    }

    /// The wave that runs along this species' body.
    ///
    /// The phase comes from the gait's own phase, so the wave runs at the
    /// animal's rhythm and stops when the animal stops.
    pub fn spineWave(&self, phase: f32) -> SpineWave {
        let u = self.undulation();
        if !(u > 0.0) { return SpineWave::default(); }
        // A longer body carries more of the wave, and a deeper body swings
        // further, so both the length and the thickness of the animal set
        // the size of the movement.
        let amp = 9.0 * u * max(0.7, self.body_len) * max(0.6, self.girth);
        // A fish's wave sits towards the tail and grows as it goes, because
        // the fin is what the eye follows.
        let fish = self.aspect == Aspect::Fish;
        SpineWave {
            amp,
            waves: if fish { 1.6 } else { 2.2 },
            phase: phase * 2.0 * std::f32::consts::PI,
            bias: if fish { 0.55 } else { 1.0 },
            tailGain: if fish { 0.9 } else { 0.0 },
        }
    }
}

pub struct SpineWave {
    /// How far the body swings to the side, in the rig's own units.
    pub amp: f32,
    /// How many wavelengths fit along the length of the body.
    pub waves: f32,
    /// Where the wave is in its cycle, in radians.
    pub phase: f32,
    /// Which way the envelope leans. Below one the crest sits towards the
    /// tail, which is how a fish's body is shaped: nearly straight at the
    /// head, and all of the movement at the tail.
    pub bias: f32,
    /// How much the movement grows once it is past the end of the body.
    /// A fish's tail fin carries on moving after the body has stopped.
    pub tailGain: f32,
}

impl Default for SpineWave {
    fn default() -> Self {
        SpineWave { amp: 0.0, waves: 2.0, phase: 0.0, bias: 1.0, tailGain: 0.0 }
    }
}

impl SpineWave {
    /// The envelope: how much the body moves at a point along the spine.
    ///
    /// It is zero at both ends, so the wave never pulls the body away from
    /// the neck or from the tail, and it peaks somewhere in between.
    fn envelope(&self, t: f32) -> f32 {
        let c = min(1.0, max(0.0, t));
        sin(std::f32::consts::PI * powf(c, self.bias))
    }

    /// The sideways offset at a point along the spine.
    ///
    /// `t` runs from 0 at the tail to 1 at the head. The phase grows with
    /// `t`, so the crest travels from the head towards the tail, which is
    /// the direction a snake's wave actually goes.
    ///
    /// Values below zero are past the tail, and are used to carry the wave
    /// on into a fish's tail fin.
    pub fn offset(&self, t: f32) -> f32 {
        if self.amp == 0.0 { return 0.0; }
        let raw = sin(self.phase + t * self.waves * 2.0 * std::f32::consts::PI);
        if t < 0.0 {
            // Past the end of the body: the movement carries on and grows.
            return self.amp * raw * (1.0 + (-t) * self.tailGain);
        }
        self.amp * self.envelope(t) * raw
    }

    /// The points of a spine that follows the wave.
    ///
    /// The three base points are the tail, the middle and the head. The
    /// curve through them is a quadratic curve, so the spine has no kink
    /// where the three points meet, and the wave is laid on top of it.
    pub fn points(&self, base: &[V3], n: usize) -> Vec<V3> {
        if base.len() != 3 || n < 2 { return base.to_vec(); }
        let a = base[0];
        let m = base[1];
        let h = base[2];
        let mut out: Vec<V3> = Vec::with_capacity(n);
        for i in 0..n {
            let t = i as f32 / (n - 1) as f32;
            let u = 1.0 - t;
            let p = a * (u * u) + m * (2.0 * u * t) + h * (t * t);
            out.push(p + V3(0.0, self.offset(t), 0.0));
        }
        out
    }
}
