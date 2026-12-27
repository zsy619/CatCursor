import simd

// The travelling wave that runs along the body of a snake or a fish.
//
// A snake does not swing from side to side as one rigid piece: a wave runs
// from its head back towards its tail, so the head leads and the tail
// follows. A fish does the same thing with a much smaller amplitude, which
// is why the swing of the tail is the part you notice.
//
// The wave is drawn along the spine itself, so the body is one continuous
// curve. Drawing the body as a single straight capsule and then moving its
// three anchor points around gives a tube with its ends bent, which is not
// what a snake looks like.
//
// The amplitude and the wavelength come from the species' profile, so a
// snake's body is deeply waved and a crocodile's is barely waved, without
// either needing its own branch in the rig.

struct SpineWave {
    /// How far the body swings to the side, in the rig's own units.
    var amp: Float = 0
    /// How many wavelengths fit along the length of the body.
    var waves: Float = 2
    /// Where the wave is in its cycle, in radians.
    var phase: Float = 0
    /// Which way the envelope leans. Below one the crest sits towards the
    /// tail, which is how a fish's body is shaped: nearly straight at the
    /// head, and all of the movement at the tail.
    var bias: Float = 1
    /// How much the movement grows once it is past the end of the body.
    /// A fish's tail fin carries on moving after the body has stopped.
    var tailGain: Float = 0

    /// The envelope: how much the body moves at a point along the spine.
    ///
    /// It is zero at both ends, so the wave never pulls the body away from
    /// the neck or from the tail, and it peaks somewhere in between.
    private func envelope(_ t: Float) -> Float {
        let c = min(1, max(0, t))
        return sin(.pi * pow(c, bias))
    }

    /// The sideways offset at a point along the spine.
    ///
    /// `t` runs from 0 at the tail to 1 at the head. The phase grows with
    /// `t`, so the crest travels from the head towards the tail, which is
    /// the direction a snake's wave actually goes.
    ///
    /// Values below zero are past the tail, and are used to carry the wave
    /// on into a fish's tail fin.
    func offset(_ t: Float) -> Float {
        guard amp != 0 else { return 0 }
        let raw = sin(phase + t * waves * 2 * .pi)
        if t < 0 {
            // Past the end of the body: the movement carries on and grows.
            return amp * raw * (1 + (-t) * tailGain)
        }
        return amp * envelope(t) * raw
    }

    /// The points of a spine that follows the wave.
    ///
    /// The three base points are the tail, the middle and the head. The
    /// curve through them is a quadratic curve, so the spine has no kink
    /// where the three points meet, and the wave is laid on top of it.
    func points(_ base: [V3], _ n: Int) -> [V3] {
        guard base.count == 3, n >= 2 else { return base }
        let a = base[0], m = base[1], h = base[2]
        var out: [V3] = []
        out.reserveCapacity(n)
        for i in 0..<n {
            let t = Float(i) / Float(n - 1)
            let u = 1 - t
            let p = a * (u * u) + m * (2 * u * t) + h * (t * t)
            out.append(p + V3(0, offset(t), 0))
        }
        return out
    }
}

extension SpeciesProfile {
    /// How strongly the body of this species undulates.
    ///
    /// Zero means the body is a rigid tube, which is what a fish and a
    /// snake both used to be. A snake's body is deeply waved, a lizard's
    /// is waved a little, and a crocodile's barely at all, because it is
    /// stiff-backed and walks on its belly.
    var undulation: Float {
        switch aspect {
        case .serpent: return extras.contains(.limbless) ? 1.0 : 0.34
        case .fish: return extras.contains(.upright) ? 0 : 0.42
        case .cetacean: return 0.5
        default: return 0
        }
    }

    /// The wave that runs along this species' body.
    ///
    /// The phase comes from the gait's own phase, so the wave runs at the
    /// animal's rhythm and stops when the animal stops.
    func spineWave(_ phase: Float) -> SpineWave {
        let u = undulation
        guard u > 0 else { return SpineWave() }
        // A longer body carries more of the wave, and a deeper body swings
        // further, so both the length and the thickness of the animal set
        // the size of the movement.
        let amp = 9.0 * u * max(0.7, bodyLen) * max(0.6, girth)
        // A fish's wave sits towards the tail and grows as it goes, because
        // the fin is what the eye follows.
        let fish = aspect == .fish
        return SpineWave(amp: amp, waves: fish ? 1.6 : 2.2, phase: phase * 2 * .pi,
                         bias: fish ? 0.55 : 1.0, tailGain: fish ? 0.9 : 0)
    }
}
