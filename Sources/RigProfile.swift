import Foundation
import simd

// Builds the body of a catalogue species from its declarative profile.
//
// The hand-tuned animals in Rig.swift keep their bespoke geometry. Everything in
// the catalogue is assembled here from a handful of shape parameters, so adding a
// species never adds a branch to the rig: it only adds a row to SpeciesData.

/// Builds one species' body into `out`.
func buildProfileBody(pose: Pose, s: Style, prof: SpeciesProfile,
                      world: (V3) -> V3, proj: (V3) -> V3, ground: (V3) -> V2, flat: (V3) -> V2,
                      viewDir: (V3) -> V3,
                      add: (V3, Float, V3, Float, Part, Float, V3, Float, Float, Float) -> Void,
                      wantBones: Bool, speed: Float = 0, gait: Float = 1.3, phase: Float = 0) -> [[V2]] {
    // The head frame, matching the bespoke rig exactly so the face lines up.
    let cyaw = cos(pose.headYaw), syaw = sin(pose.headYaw), cp = cos(pose.headPitch), sp = sin(pose.headPitch)
    let cr2 = cos(pose.headRoll), sr = sin(pose.headRoll)
    let F = V3(cyaw * cp, syaw * cp, sp), L0 = V3(-syaw, cyaw, 0), U0 = simd_cross(F, L0)
    let L = L0 * cr2 + U0 * sr, U = U0 * cr2 - L0 * sr
    let hs = s.head * prof.headSize * 1.1
    func H(_ f: Float, _ l: Float, _ u: Float) -> V3 { pose.head + (F * f + L * l + U * u) * hs }

    let axis = simd_normalize(pose.chest - pose.hip)
    let dorsal = simd_normalize(V3(-axis.z, 0, axis.x) + V3(0, 0, 0.001))
    let hr = pose.hipR * s.chub, cr = pose.chestR * s.chub

    func P(_ a: V3, _ ra: Float, _ b: V3, _ rb: Float, _ part: Part, k: Float,
           up: V3 = V3(0, 0, 1), t0: Float = 0, t1: Float = 1, side: Float = 0) {
        add(a, ra, b, rb, part, k, up, t0, t1, side)
    }
    // The bone chains are collected here and returned to the caller.
    var bones: [[V2]] = []

    // MARK: Torso
    if prof.aspect == .arachnid && !prof.extras.contains(.claws) && !prof.extras.contains(.stinger) {
        // A spider is two masses: a round abdomen behind and a smaller
        // cephalothorax in front, joined by a narrow waist.
        P(pose.hip, hr * 1.12, pose.hip + V3(2, 0, 1), hr * 1.05, .body, k: 4, up: dorsal)
        P(pose.chest, cr * 0.78, pose.chest + V3(3, 0, 0), cr * 0.72, .body, k: 3, up: dorsal)
    } else if prof.aspect == .arachnid && prof.extras.contains(.claws) && !prof.extras.contains(.stinger) {
        // A lobster is a long, low carapace, not a round mammal chest.
        P(pose.hip + V3(-4, 0, 0), hr * 0.92, pose.chest + V3(6, 0, 0), cr * 0.88, .body, k: 3.5, up: dorsal)
    } else if prof.aspect == .arachnid && prof.extras.contains(.stinger) {
        // A scorpion is a flat, segmented body.
        P(pose.hip, hr * 0.95, pose.chest + V3(4, 0, 0), cr * 0.9, .body, k: 3.2, up: dorsal)
    } else if prof.aspect == .insect {
        // An insect has a small thorax and a longer abdomen.
        P(pose.hip, hr * 1.05, pose.hip + V3(3, 0, 0), hr * 0.95, .body, k: 3.2, up: dorsal)
        P(pose.chest, cr * 0.82, pose.chest + V3(2, 0, 0), cr * 0.78, .body, k: 2.8, up: dorsal)
    } else if prof.aspect == .fish && !prof.extras.contains(.upright) && prof.undulation > 0 {
        // A fish's body is a curve, not a cylinder. The wave runs from the
        // head back to the tail, so the tail does the moving and the head
        // leads, which is what makes a fish look like it is swimming rather
        // than sliding.
        let wave = prof.spineWave(phase)
        let base = [pose.hip, simd_mix(pose.hip, pose.chest, V3(repeating: 0.5)), pose.chest]
        let pts = wave.points(base, 9)
        for i in 0..<(pts.count - 1) {
            let t0 = Float(i) / Float(pts.count - 1), t1 = Float(i + 1) / Float(pts.count - 1)
            P(pts[i], mix(hr, cr, t0), pts[i + 1], mix(hr, cr, t1), .body, k: 4.5, up: dorsal, t0: t0, t1: t1)
        }
    } else if prof.aspect == .serpent && prof.undulation > 0 {
        // A snake's body is one long curve, and the wave runs along it from
        // the head back to the tail. Drawing it as a single straight capsule
        // gives a rigid tube, which is the one thing a snake never is.
        let wave = prof.spineWave(phase)
        let base = [pose.hip, simd_mix(pose.hip, pose.chest, V3(repeating: 0.5)), pose.chest]
        let pts = wave.points(base, 11)
        for i in 0..<(pts.count - 1) {
            let t0 = Float(i) / Float(pts.count - 1), t1 = Float(i + 1) / Float(pts.count - 1)
            let r0 = mix(hr, cr, t0), r1 = mix(hr, cr, t1)
            P(pts[i], r0, pts[i + 1], r1, .body, k: 5.5, up: dorsal, t0: t0, t1: t1)
        }
    } else {
        P(pose.hip, hr, pose.chest, cr, .body, k: 0, up: dorsal)
    }

    // MARK: Neck
    let neckLen = prof.neck
    if neckLen > 1.15 {
        // A long neck is a chain of links that tapers towards the head.
        // A long-necked bird rises first, then reaches forward, so the body
        // stays a separate mass under the neck.
        let c = pose.chest, h = pose.head
        let n = 5
        let birdNeck = prof.aspect == .bird
        for i in 1...n {
            let t0 = Float(i - 1) / Float(n), t1 = Float(i) / Float(n)
            func birdPoint(_ t: Float) -> V3 {
                if t < 0.55 {
                    let u = t / 0.55
                    return c + V3(1.5 * u, 0, (h.z - c.z) * 0.72 * u)
                }
                let u = (t - 0.55) / 0.45
                let rise = c + V3(1.5, 0, (h.z - c.z) * 0.72)
                return simd_mix(rise, h, V3(repeating: u))
            }
            // A swan carries its neck in an S: it rises from the shoulders,
            // curves back over itself, and then reaches forward into the
            // head. A goose's neck is a straight ramp, so the curve is only
            // given to the birds whose neck really is an S.
            let swan = prof.extras.contains(.flatBill) && neckLen > 2.0
            func swanPoint(_ t: Float) -> V3 {
                // The two bends of the S: the backward curve at the middle
                // and the forward reach into the head.
                let base = c + V3(2, 0, 0)
                let bend = c + V3(-7, 0, (h.z - c.z) * 0.66)
                if t < 0.6 {
                    return simd_mix(base, bend, V3(repeating: t / 0.6))
                }
                return simd_mix(bend, h, V3(repeating: (t - 0.6) / 0.4))
            }
            func neckPoint(_ t: Float) -> V3 {
                if swan { return swanPoint(t) }
                return birdPoint(t)
            }
            let p0 = birdNeck ? neckPoint(t0) : simd_mix(c, h, V3(repeating: t0))
            let p1 = birdNeck ? neckPoint(t1) : simd_mix(c, h, V3(repeating: t1))
            let r0 = birdNeck ? cr * (0.34 - 0.08 * t0) : cr * (0.85 - 0.12 * t0)
            let r1 = birdNeck ? cr * (0.34 - 0.08 * t1) : cr * (0.85 - 0.12 * t1)
            P(p0, max(r0, birdNeck ? 3.0 * hs : 5 * hs), p1, max(r1, birdNeck ? 2.6 * hs : 4.4 * hs), .neck, k: 4, up: dorsal, t0: t0, t1: t1)
        }
    } else if neckLen < 0.8 {
        // A short neck is a single stub between the chest and the head.
        P(pose.chest, cr * 0.9, simd_mix(pose.chest, pose.head, V3(repeating: 0.55)), 12 * hs * neckLen, .neck, k: 8, up: dorsal)
    } else {
        P(pose.chest, cr * 0.92, simd_mix(pose.chest, pose.head, V3(repeating: 0.6)), 13 * hs, .neck, k: 9, up: dorsal)
    }

    // MARK: Head
    let headR: Float
    switch prof.head {
    case .wedge: headR = 15.5 * hs
    case .flat: headR = 15.0 * hs
    case .long: headR = 13.5 * hs
    case .blunt: headR = 14.5 * hs
    case .round: headR = 16.0 * hs
    }
    let headLen: Float
    switch prof.head {
    case .wedge: headLen = 7.0
    case .flat: headLen = 4.5
    case .long: headLen = 4.0
    case .blunt: headLen = 4.0
    case .round: headLen = 3.0
    }
        if prof.head == .flat {
            // A hippo's head is a wide, low block, broader than it is tall,
            // so the muzzle can stick out in front instead of being swallowed
            // by a round skull.
            P(H(-headLen - 2, 0, 0.5), headR * 1.02, H(headLen + 2, 0, -2.0), headR * 0.92, .head, k: 4, up: U)
        } else {
            P(H(-headLen, 0, 1.5), headR, H(headLen, 0, -2.5), headR * 0.88, .head, k: 7, up: U)
        }
        if s.animal == .sloth {
            // A sloth's face is a dark mask around the eyes, not a plain round head.
            for side in [Float(1), -1] {
                P(H(8, side * 9.5, 2.4), 6.2 * hs, H(13, side * 10.5, 0.6), 5.2 * hs, .acc, k: 1.1, up: U)
            }
        }

    // MARK: Muzzle
    switch prof.muzzle {
    case .soft:
        P(H(7, 0, -5), 9 * hs, H(14, 0, -6), 6.5 * hs, .muzzle, k: 3.5, up: U)
    case .long:
        if s.animal == .mole {
            // A mole's snout is a long, pointed probe, longer than the head.
            P(H(6, 0, -3.2), 6.4 * hs, H(34, 0, -6.4), 1.6 * hs, .snout, k: 1.0, up: U)
        } else if prof.extras.contains(.upright) {
            // A seahorse snout is a long tube, longer than the head.
            P(H(8, 0, -3.0), 3.4 * hs, H(30, 0, -6.5), 1.5 * hs, .muzzle, k: 1.0, up: U)
            P(H(-2, 0, 12), 2.6, H(-4, 0, 21), 1.0, .spike, k: 0.6, up: U)
            for side in [Float(1), -1] {
                P(H(-1, side * 4, 11), 1.8, H(-3, side * 7.5, 18), 0.7, .spike, k: 0.5, up: U)
            }
        } else {
            P(H(7, 0, -4), 8 * hs, H(21, 0, -6), 4.0 * hs, .muzzle, k: 3.0, up: U)
        }
    case .blunt:
        if prof.head == .flat {
            // A hippo's muzzle is a wide, heavy pad that juts well past the skull.
            P(H(6, 0, -5.5), 14.5 * hs, H(36, 0, -7.5), 13.2 * hs, .snout, k: 1.6, up: U)
            for side in [Float(1), -1] {
                P(H(32, side * 5.5, -6.0), 2.4 * hs, H(35, side * 6.2, -6.4), 2.0 * hs, .acc, k: 0.8, up: U)
            }
        } else {
            P(H(7, 0, -5), 8.5 * hs, H(13.5, 0, -6), 6.5 * hs, .muzzle, k: 3.0, up: U)
        }
    case .disc:
        P(H(9, 0, -4.5), 9.5 * hs, H(17, 0, -5.5), 8.2 * hs, .snout, k: 2.5, up: U)
    case .beak:
        if prof.extras.contains(.hugeBill) {
            // A toucan's bill is longer than the head and slightly down-curved.
            P(H(6, 0, -0.6), 10.5 * hs, H(30, 0, -2.4), 9.0 * hs, .beak, k: 1.2, up: U)
            P(H(30, 0, -2.4), 9.0 * hs, H(46, 0, -8.5), 3.2 * hs, .beak, k: 1.0, up: U)
        } else if prof.extras.contains(.flatBill) {
            // A duck or swan bill is broad and flat, wider toward the tip.
            P(H(6.5, 0, -3.2), 3.8 * hs, H(24, 0, -4.6), 5.2 * hs, .beak, k: 1.2, up: U)
            P(H(7.0, 3.8 * hs, -3.2), 2.4 * hs, H(23.5, 5.2 * hs, -4.6), 2.8 * hs, .beak, k: 1.3, up: U)
            P(H(7.0, -3.8 * hs, -3.2), 2.4 * hs, H(23.5, -5.2 * hs, -4.6), 2.8 * hs, .beak, k: 1.3, up: U)
        } else if prof.extras.contains(.hookedBeak) {
            // A raptor or parrot beak hooks down at the tip.
            P(H(8, 0, -1.6), 5.8 * hs, H(20, 0, -3.2), 4.0 * hs, .beak, k: 1.1, up: U)
            P(H(20, 0, -3.2), 4.0 * hs, H(26.5, 0, -10.5), 1.1 * hs, .beak, k: 0.9, up: U)
        } else if prof.extras.contains(.bentBill) {
            // A flamingo bill bends sharply downward in the middle.
            P(H(7.5, 0, -2.0), 4.4 * hs, H(18, 0, -3.2), 3.6 * hs, .beak, k: 1.1, up: U)
            P(H(18, 0, -3.2), 3.6 * hs, H(23, 0, -13.0), 1.3 * hs, .beak, k: 1.0, up: U)
        } else if prof.extras.contains(.longBeak) {
            // A kiwi's bill is a long, slender probe, longer than the head.
            P(H(8, 0, -2.0), 3.6 * hs, H(48, 0, -6.5), 0.9 * hs, .beak, k: 0.9, up: U)
        } else {
            P(H(8, 0, -2.5), 4.6 * hs, H(21, 0, -5.5), 0.9 * hs, .beak, k: 1.2, up: U)
        }
    case .none:
        break
    }

    // MARK: Ears
    let e = s.ears, back = pose.earBack
    for side in [Float(1), -1] {
        switch prof.ears {
        case .none:
            break
        case .tiny:
            P(H(-2, side * 10, 9), 4.0 * e, H(-3 - 2 * back, side * 11.5, 12), 3.4 * e, .ear, k: 2, up: F, side: side)
        case .round:
            P(H(-2, side * 12, 12), 7 * e, H(-3 - 4 * back, side * 14, 17), 7 * e, .ear, k: 2, up: F, side: side)
        case .bigEars:
            P(H(-3, side * 15, 11), 13 * e, H(-6 - 5 * back, side * 22, 14), 12 * e, .ear, k: 3, up: F, side: side)
        case .floppy:
            // Floppy ears hang beside the head instead of standing up like a cat's.
            P(H(-2, side * 11, 9), 6.0 * e, H(-5 - 4 * back, side * 16.5, -3.5), 4.4 * e, .ear, k: 2.2, up: F, side: side)
        case .long:
            P(H(-3, side * 9, 10), 6.5 * e, H(-3 - 3 * back, side * 11.5, 22 * e), 5.4 * e, .ear, k: 2, up: F, side: side)
        case .tufted:
            P(H(-2, side * 10, 10), 6.0 * e, H(-3 - 3 * back, side * 12, 19), 5.0 * e, .ear, k: 2, up: F, side: side)
        case .pointy:
            // A horse's ears stand taller and closer together than a cat's.
            let horse = prof.extras.contains(.mane) && !prof.extras.contains(.ruff)
            let tall = ((horse ? 30 : 24) - 6 * back) * e * (1 - pose.tuck * 0.55)
            let spread: Float = horse ? 8 : 11
            let mid = H(-2.5 - 4 * back, side * (spread + 2 * back), 9 + tall * 0.5)
            let tip = H(-4 - 11 * back, side * (spread + 2 + 6 * back), 9 + tall)
            P(H(-2, side * (spread - 2), 7), horse ? 8.4 : 10.5, mid, horse ? 5.4 : 6.9, .ear, k: 6, up: F, t0: 0, t1: 0.5, side: side)
            P(mid, horse ? 5.4 : 6.9, tip, 1.5 + pose.tuck * 3, .ear, k: 5, up: F, t0: 0.5, t1: 1, side: side)
        }
    }

    // MARK: Legs
    // How far the body travels in one cycle. The animals whose legs are drawn
    // from the body itself, rather than from the pose's foot joints, have to
    // give this distance back, or their legs skid along behind them.
    let drift: Float = speed > 0 ? speed / max(0.2, gait) : 0
    // The legs that are drawn from the body step, so the foot is planted for
    // most of the cycle and reaches forward in the rest. The travel is given
    // back as the cycle goes on, so the planted foot stays over the ground,
    // and the foot jumps forward at the moment it lifts.
    func stepBack(_ offset: Float) -> Float { drift * frac(phase + offset) }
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
    func leg(_ root: V3, _ paw: V3, front: Bool) {
        let bend: Float = front ? -2 : 4
        let knee = simd_mix(root, paw, V3(repeating: 0.52)) + V3(bend, 0, 0)
        let foot = paw + V3(3.2, 0, 0)
        let thick = max(1, prof.girth)
        let kangarooHind = !front && prof.extras.contains(.pouches)
        let kangarooFore = front && prof.extras.contains(.pouches)
        let moleFore = s.animal == .mole && front
        let slothFore = s.animal == .sloth && front
        let r: Float = kangarooHind ? 10.6 : (kangarooFore ? 3.4 : (moleFore ? 10.4 : (slothFore ? 7.2 : (prof.legs == .hoofed ? 3.6 : (prof.legs == .tiny ? 4.6 : 7.6))))) * thick
        let r2: Float = kangarooHind ? 7.4 : (kangarooFore ? 2.4 : (moleFore ? 8.6 : (slothFore ? 5.0 : (prof.legs == .hoofed ? 2.4 : (prof.legs == .tiny ? 3.4 : 5.6))))) * thick
        if prof.legs == .hoofed {
            // A hoofed animal's leg is straight, and the hoof is a single
            // wedge at the bottom of it.
            P(root, r, knee, r2, front ? .foreleg : .hindleg, k: 3, t1: 0.5)
            P(knee, r2, paw, r2 * 0.8, front ? .forelow : .hindlow, k: 2, t0: 0.5)
            P(paw, r2 * 1.2, foot, r2 * 1.1, .hoof, k: 1.2)
        } else if prof.legs == .cloven {
            // A cloven hoof is split into two toes, which is what tells a
            // cow and a deer from a horse. The leg is straight, like a
            // horse's, and the two toes are drawn side by side at the
            // bottom of it, with a small gap between them.
            P(root, r, knee, r2, front ? .foreleg : .hindleg, k: 3, t1: 0.5)
            P(knee, r2, paw, r2 * 0.8, front ? .forelow : .hindlow, k: 2, t0: 0.5)
            // The two halves of the hoof. They are narrower and set apart,
            // so the pair reads as a split hoof rather than one wide one.
            for s in [Float(1), -1] {
                P(paw + V3(0, s * r2 * 0.62, 0), r2 * 0.78,
                  foot + V3(0, s * r2 * 0.80, 0), r2 * 0.70, .hoof, k: 0.9, side: s)
            }
        } else if prof.legs == .digitigrade {
            // A digitigrade animal walks on its toes. The heel is lifted and
            // set behind the ankle, so the leg is a zigzag rather than a
            // post: the upper bone comes down and forwards, the lower bone
            // goes down and backwards to the heel, and the foot is the
            // short flat piece that stands on the ground.
            let ankle = simd_mix(root, paw, V3(repeating: 0.62)) + V3(bend * 1.6, 0, 0)
            let heel = paw + V3(-4.5, 0, 2.0)
            P(root, r, ankle, r2 * 1.05, front ? .foreleg : .hindleg, k: 6, t1: 0.5)
            P(ankle, r2 * 1.05, heel, r2 * 0.78, front ? .forelow : .hindlow, k: 4, t0: 0.5)
            // The foot is short and flat, because only the toes touch the
            // ground.
            P(heel, r2 * 0.8, foot, r2 * 0.72, .paw, k: 2)
        } else {
            // A plantigrade animal walks on the whole of its foot, so the leg
            // comes straight down and the foot lies flat on the ground.
            P(root, r, knee, r2, front ? .foreleg : .hindleg, k: 6, t1: 0.5)
            P(knee, r2, paw, r2 * 0.9, front ? .forelow : .hindlow, k: 4, t0: 0.5)
            P(paw, moleFore ? r2 * 1.45 : (slothFore ? r2 * 1.15 : r2 * 0.9), foot, moleFore ? r2 * 1.3 : (slothFore ? r2 * 1.05 : r2 * 0.9), .paw, k: 2)
        }
        if wantBones { bones.append([flat(root), flat(knee), flat(paw), flat(foot)]) }
    }

    switch prof.aspect {
    case .quadruped:
        // The pose already lifts the body to match the leg length, so the legs
        // simply reach down from where the body sits.
        let fl = pose.fl, fr = pose.fr, hl = pose.hl, hr2 = pose.hr
        leg(pose.chest + V3(0, 6, -3), fl, front: true)
        leg(pose.chest + V3(0, -6, -3), fr, front: true)
        leg(pose.hip + V3(-1, 7, -3), hl, front: false)
        leg(pose.hip + V3(-1, -7, -3), hr2, front: false)
    case .bird:
        // Two slender legs. A bird's leg bends backwards at the ankle, so
        // the shape is drawn as two pieces with the joint behind the line of
        // the body, rather than as one straight post.
        for (side, paw) in [(Float(1), pose.hl), (Float(-1), pose.hr)] {
            let root = pose.hip + V3(2, side * 5.5, -6)
            // The heel sits behind the ankle: that is the backward bend that
            // tells a bird's leg from a mammal's.
            let heel = V3(paw.x - 2.5, paw.y, paw.z + 5.0)
            let ankle = V3(paw.x + 0.5, paw.y, paw.z + 2.0)
            P(root, 3.4, heel, 2.2, .birdLeg, k: 2)
            P(heel, 2.2, ankle, 2.0, .birdLeg, k: 1.5)
            let fx = paw.x, fy = paw.y, fz: Float = 1.4
            if prof.extras.contains(.webbed) {
                // A duck and a swan have webbed feet: a single broad paddle
                // instead of separate toes.
                P(V3(fx - 1, fy, fz), 3.0, V3(fx + 9, fy, fz - 0.4), 4.2, .birdLeg, k: 1.8)
                // The webbing is a thin fan with three ribs showing through.
                for t in [Float(-1), 0, 1] {
                    P(V3(fx + 6, fy + t * 1.4, fz - 0.3), 0.9, V3(fx + 9.2, fy + t * 3.4, fz - 0.6), 0.5, .birdLeg, k: 0.8)
                }
            } else {
                // Three toes forward and one back, which is the usual bird's
                // foot. An ostrich has only two toes, and the shape of the
                // foot tells them apart.
                let twoToed = prof.extras.contains(.twoToes)
                if twoToed {
                    for t in [Float(-1), 1] { P(V3(fx, fy, fz), 1.5, V3(fx + 8.5, fy + t * 3.0, fz - 0.4), 0.8, .birdLeg, k: 1) }
                } else {
                    for t in [Float(-1), 0, 1] { P(V3(fx, fy, fz), 1.5, V3(fx + 8.5, fy + t * 3.6, fz - 0.4), 0.8, .birdLeg, k: 1) }
                }
                P(V3(fx, fy, fz), 1.3, V3(fx - 4.5, fy, fz - 0.2), 0.7, .birdLeg, k: 1)
            }
        }
    case .fish, .cetacean:
        // No legs: the front pair becomes pectoral fins and the rear pair pelvic fins.
        for side in [Float(1), -1] {
            let p = pose.hip + V3(-1, side * 7, -3)
            P(p, 5.5, p + V3(-6, side * 5, -7), 2.2, .fin, k: 3, up: V3(0, 0, 1))
        }
    case .serpent:
        // A snake has no legs. Lizards and crocodiles keep the short splayed pair.
        if !prof.extras.contains(.limbless) {
            for (i, p) in [pose.chest + V3(2, 8, -5), pose.chest + V3(2, -8, -5),
                           pose.hip + V3(-4, 8, -5), pose.hip + V3(-4, -8, -5)].enumerated() {
                let spread: Float = i % 2 == 0 ? 1 : -1
                // The foot is planted and gives back the body's travel, so it
                // stays over the ground while the body moves over it. The legs
                // fan forward and back as well as out, so a side view still
                // shows four separate feet.
                let back = stepBack(Float(i) * 0.25)
                let along: Float = i < 2 ? 10 : -8
                P(p, 4.0, p + V3(along - back, spread * 16, -8), 2.2, i < 2 ? .foreleg : .hindleg, k: 1.6)
            }
        }
    case .arachnid:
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
        for i in 0..<8 {
            let side: Float = i < 4 ? 1 : -1
            let k = Float(i % 4)
            let lobster = prof.extras.contains(.claws) && !prof.extras.contains(.stinger)
            let root = pose.chest + V3(8 - k * 5.4, side * (cr * 0.62), 0 + k * 0.6)
            let knee = root + V3(10 - k * 7.2, side * (16 + k * 3.2), lobster ? 4 : 9)
            // The foot is planted and gives back the body's travel, so it
            // stays over the ground while the body moves over it. The two
            // sets of legs are half a cycle apart, so one set is always
            // holding the body up while the other reaches forward.
            //
            // The whole set steps together. The legs within a set are
            // spread out along the body, so a ripple between them would
            // tear the set apart and the body would start to wobble.
            let set: Float = (i % 2 == 0) ? 0 : 0.5
            let back = stepBack(set)
            let reach: Float = lobster ? 32 : 38
            let foot = root + V3(16 - k * 12.5 - back, side * (reach + k * 5.5), 1)
            P(root, lobster ? 3.4 : 4.2, knee, lobster ? 2.4 : 3.0, .foreleg, k: 1.5, t1: 0.5)
            P(knee, lobster ? 2.4 : 3.0, foot, lobster ? 1.3 : 1.6, .forelow, k: 1.2, t0: 0.5)
            if wantBones { bones.append([flat(root), flat(knee), flat(foot)]) }
        }
    case .insect:
        // Six legs, three to a side.
        //
        // An insect walks on three legs at a time: the first, third and
        // fifth form one triangle and the second, fourth and sixth form the
        // other, and the two triangles are half a cycle apart. So the body
        // is always held by three points, which is why an insect never
        // wobbles.
        for i in 0..<6 {
            let side: Float = i < 3 ? 1 : -1
            let k = Float(i % 3)
            let root = pose.chest + V3(6 - k * 5.0, side * (cr * 0.55), -1)
            // The foot is planted and gives back the body's travel, so it
            // stays over the ground while the body moves over it. The legs
            // fan forward and back so they stay separate from a side view.
            //
            // The three legs of a triangle step together, and the two
            // triangles are half a cycle apart.
            let set: Float = (i % 2 == 0) ? 0 : 0.5
            let back = stepBack(set)
            let foot = root + V3(16 - k * 14.0 - back, side * (30 + k * 5.5), 1)
            // The leg is drawn in two pieces with a knee between them, so it
            // bends the way an insect's leg bends and the foot is the end
            // of the lower bone.
            let knee = root + V3(9 - k * 6.0, side * (16 + k * 3.0), 4)
            P(root, 2.4, knee, 1.8, .foreleg, k: 1.4, t1: 0.5)
            P(knee, 1.8, foot, 1.2, .forelow, k: 1.0, t0: 0.5)
        }
        // Two antennae. They twitch, because an ant's antennae are always
        // moving: they are how the animal feels its way.
        for side in [Float(1), -1] {
            let base = pose.chest + V3(5, side * 2.5, 4)
            let flick = sin(phase * 2 * .pi * 3 + (side > 0 ? 0 : 1.1)) * 1.8
            P(base, 1.3, base + V3(14 + flick, side * 5.0, 10 + flick * 0.6), 0.5, .claw, k: 0.8, up: U)
        }
    case .cephalopod:
        // A rounded mantle with eight radiating arms.
        P(pose.hip + V3(-4, 0, 4), 13 * s.chub, pose.chest + V3(4, 0, 3), 13 * s.chub, .body, k: 5, up: dorsal)
        for i in 0..<8 {
            let a = Float(i) / 8 * 2 * .pi
            let root = pose.hip + V3(2, 0, -2)
            let mid = root + V3(cos(a) * 16, sin(a) * 18, -12)
            let tip = mid + V3(cos(a) * 12, sin(a) * 14, -14)
            P(root, 4.2, mid, 2.8, .fin, k: 1.8, up: V3(0, 0, 1))
            P(mid, 2.8, tip, 1.2, .fin, k: 1.4, up: V3(0, 0, 1))
        }
    case .jelly:
        // A pulsing bell with trailing tentacles.
        P(pose.chest + V3(0, 0, 8), 15 * s.chub, pose.hip + V3(0, 0, -2), 11 * s.chub, .body, k: 5, up: dorsal)
        for i in 0..<8 {
            let side: Float = i < 4 ? 1 : -1
            let k = Float(i % 4)
            let root = pose.hip + V3(k * 1.6, side * (3 + k * 2.4), -4)
            P(root, 1.6, root + V3(-2 + k, side * 1.6, -22 - k * 2), 0.6, .fin, k: 1.3, up: V3(0, 0, 1))
        }
    }

    // MARK: Wings
    if prof.aspect == .bird || prof.aspect == .insect {
        let flap = (pose.fl.z + pose.fr.z) * 0.45
        for side in [Float(1), -1] {
            let shoulder = pose.chest + V3(-1, side * (cr * 0.72), 3)
            let mid = simd_mix(pose.chest, pose.hip, V3(repeating: 0.55)) + V3(0, side * (hr * 0.86), 1 + flap)
            let tip = pose.hip + V3(-9, side * (hr * 0.62), -1 + flap * 1.4)
            if prof.aspect == .insect {
                // A worker ant has no wings. A butterfly's wings are broad
                // plates that beat, and they reach forward and back because a
                // side-on camera squashes a purely sideways spread.
                if s.animal == .butterfly {
                    // Fat overlapping lobes make a wing plate. Thin tubes read
                    // as sticks, and a stick does not change the silhouette.
                    let beat = sin(pose.fl.z * 2.2) * 8
                    P(shoulder, 11.0, shoulder + V3(20, side * (34 + beat), 14), 9.5, .fin, k: 2.4, up: V3(0, side, 0))
                    P(shoulder, 11.0, shoulder + V3(4, side * (40 + beat), 2), 9.5, .fin, k: 2.4, up: V3(0, side, 0))
                    P(shoulder, 10.0, shoulder + V3(-14, side * (34 + beat), -6), 8.5, .fin, k: 2.2, up: V3(0, side, 0))
                    P(shoulder + V3(-3, 0, -2), 9.5, shoulder + V3(-26, side * (30 + beat), -10), 8.0, .fin, k: 2.2, up: V3(0, side, 0))
                    P(shoulder + V3(-3, 0, -2), 8.5, shoulder + V3(-32, side * (22 + beat), -16), 7.0, .fin, k: 2.0, up: V3(0, side, 0))
                }
            } else if prof.extras.contains(.pointedWings) {
                // A swallow's wing is one long swept-back blade that comes to a
                // sharp point, rather than a broad rounded one.
                let wrist = simd_mix(pose.chest, pose.hip, V3(repeating: 0.68)) + V3(-4, side * (hr * 0.80), 1 + flap * 1.2)
                let point = pose.hip + V3(-16, side * (hr * 0.46), -2 + flap * 1.8)
                P(shoulder, 6.4, wrist, 4.4, .body, k: 3.5, up: V3(0, side, 0), t0: 0, t1: 0.5, side: side)
                P(wrist, 4.4, point, 0.9, .body, k: 2, up: V3(0, side, 0), t0: 0.5, t1: 1)
            } else {
                P(shoulder, 8.0, mid + V3(0, side * 4, 0), 6.6, .body, k: 4, up: V3(0, side, 0), t0: 0, t1: 0.55, side: side)
                P(mid + V3(0, side * 4, 0), 6.6, tip + V3(-2, side * 3, 0), 2.6, .body, k: 2.5, up: V3(0, side, 0), t0: 0.55, t1: 1, side: side)
            }
        }
    }

    // MARK: Tail
    var tailPts: [(p: V3, r: Float, t: Float)] = []
    let tailKind = prof.tail
    if prof.aspect == .fish || prof.aspect == .cetacean {
        if prof.extras.contains(.upright) {
            // A seahorse tail curls down and forward, ready to grip.
            var q = pose.hip + V3(-1, 0, -2)
            for i in 0..<11 {
                let a = Float(i) * 0.52
                let nq = q + V3(sin(a) * 5.2 - 0.6, 0, -cos(a) * 5.0)
                P(q, 4.8 - Float(i) * 0.28, nq, 4.2 - Float(i) * 0.28, .tail, k: 1.2)
                q = nq
            }
        } else {
            // Catalogue fish end in a fan-shaped caudal fin, not a mammal tail.
            // The fin is carried on the end of the wave, so the body and the
            // tail move as one curve instead of the tail swinging on its own.
            let wave = prof.spineWave(phase)
            let base = pose.hip + pose.tailBase
            let sway = pose.tailSide * 8
            let spread: Float = 22 * prof.tailLen
            let len: Float = 26 * prof.tailLen
            let ped = base + V3(-8, sway * 0.4, 1)
            P(base, 6.5 * s.chub, ped, 4.4 * s.chub, .tail, k: 2.5)
            // The fin sits where the wave has carried the end of the body.
            let finSway = wave.offset(-0.35) + sway
            P(ped, 4.4 * s.chub, ped + V3(-len, finSway, spread), 2.0, .fin, k: 1.8, up: V3(0, 0, 1))
            P(ped, 4.4 * s.chub, ped + V3(-len * 0.92, finSway * 0.8, -spread * 0.85), 2.0, .fin, k: 1.8, up: V3(0, 0, 1))
            P(ped, 4.4 * s.chub, ped + V3(-len * 1.02, finSway, spread * 0.08), 2.2, .fin, k: 1.8, up: V3(0, 0, 1))
            tailPts.append((ped + V3(-len, finSway, spread), 2.0, 1))
        }
        // Dorsal fin along the back.
        if !prof.extras.contains(.upright) {
            let base = simd_mix(pose.hip, pose.chest, V3(repeating: 0.42))
            let r = mix(hr, cr, 0.42)
            P(base + dorsal * r * 0.78, 8.5, base + dorsal * (r * 0.78 + 18), 1.6, .fin, k: 2.4, up: V3(0, 1, 0))
        }
    } else if prof.extras.contains(.fanTail) {
        // A peacock's train is a fan of long feathers, not a single stick.
        let root = pose.hip + pose.tailBase
        for i in 0..<9 {
            let k = Float(i) - 4
            let tip = root + V3(-24 - abs(k) * 1.4, k * 6.2, 22 + (4 - abs(k)) * 2.6)
            P(root, 3.2, tip, 1.4, .plume, k: 1.2, up: V3(0, 0, 1))
            P(tip, 2.4, tip + V3(-2, k * 0.4, 1.5), 2.0, .acc, k: 1.0, up: V3(0, 0, 1))
        }
    } else if prof.aspect == .arachnid && prof.extras.contains(.claws) && !prof.extras.contains(.stinger) {
        // A lobster ends in a segmented tail fan, not a mammal tail.
        var q = pose.hip + V3(-4, 0, 0)
        for i in 0..<5 {
            let nq = q + V3(-7.5, pose.tailSide * 2.2, -0.4)
            P(q, 6.4 - Float(i) * 0.7, nq, 5.6 - Float(i) * 0.7, .tail, k: 1.6)
            q = nq
        }
        P(q, 5.2, q + V3(-14, 12, 2), 1.8, .fin, k: 1.4, up: V3(0, 0, 1))
        P(q, 5.2, q + V3(-16, 0, 2), 2.0, .fin, k: 1.4, up: V3(0, 0, 1))
        P(q, 5.2, q + V3(-14, -12, 2), 1.8, .fin, k: 1.4, up: V3(0, 0, 1))
        for side in [Float(1), -1] {
            P(pose.head + V3(6, side * 3, 4), 1.4, pose.head + V3(26, side * 10, 12), 0.5, .claw, k: 0.8, up: U)
        }
    } else if prof.extras.contains(.stinger) {
        // A scorpion carries its tail arched over the back, ending in a
        // sting. The tail sways, because the sting is held out ready and
        // the tail is what moves it.
        let root = pose.hip + V3(-4, 0, 4)
        // The sway grows towards the sting, so the tip moves most and the
        // base stays where it grows out of the body.
        let sway = pose.tailSide * 9
        let mid = root + V3(-12, sway * 0.35, 18)
        let crest = mid + V3(8, sway * 0.75, 16)
        let tip = crest + V3(12, sway, 5)
        P(root, 5.0, mid, 3.8, .tail, k: 1.8)
        P(mid, 3.8, crest, 2.8, .tail, k: 1.5)
        P(crest, 2.8, tip, 1.6, .tail, k: 1.2)
        P(tip, 2.6, tip + V3(7, sway * 0.2, -4), 0.5, .spike, k: 0.6)
    } else if prof.extras.contains(.forkedTail) {
        // A forked tail is two long streamers that splay apart, with a short
        // pair of feathers between them. The gap is what makes the shape
        // readable at a glance.
        let root = pose.hip + pose.tailBase
        let dir = V3(-cos(pose.tailUp) * cos(pose.tailSide), cos(pose.tailUp) * sin(pose.tailSide), sin(pose.tailUp))
        let len = 52 * s.tail * prof.tailLen
        // The short middle feathers.
        let mid = root + dir * (len * 0.22)
        P(root, 5.0, mid, 2.6, .tail, k: 2, up: V3(-1, 0, 0))
        // The two long streamers, splayed out to the sides.
        for side in [Float(1), -1] {
            let spread = V3(0, side * 9.5, 0)
            let a = root + spread * 0.5 + dir * (len * 0.25)
            let b = root + spread + dir * (len * 0.95)
            P(a, 4.0, b, 0.8, .tail, k: 1.8, up: V3(-1, 0, 0), t0: 0.3, t1: 1)
            tailPts.append((b, 0.8, 1))
        }
    } else if prof.aspect == .bird && tailKind != .puff && !prof.extras.contains(.forkedTail) {
        // A bird's tail is a fan of feathers pointing back, not a cat tail
        // curled over the body.
        let root = pose.hip + pose.tailBase
        let dir = V3(-cos(pose.tailUp) * cos(pose.tailSide), cos(pose.tailUp) * sin(pose.tailSide), sin(pose.tailUp))
        let len = 24 * s.tail * max(prof.tailLen, 0.7)
        for i in 0..<5 {
            let k = Float(i) - 2
            let tip = root + dir * len + V3(-1.5, k * 3.4, k * 0.35)
            P(root, 3.6, tip, 1.5, .plume, k: 1.2, up: V3(0, 0, 1))
            tailPts.append((tip, 1.5, 1))
        }
    } else if tailKind == .puff {
        let n = pose.hip + V3(-hr * 0.95, 0, 4)
        let pr: Float = 7 * s.tail
        P(n, pr, n + V3(-1, 0, 1), pr, .tail, k: 1)
    } else {
        var tp = pose.hip + pose.tailBase
        let n = 16, seg = 60 * s.tail * prof.tailLen / Float(n)
        var el = pose.tailUp
        let kangarooTail = prof.extras.contains(.pouches)
        for i in 0..<n {
            let t0 = Float(i) / Float(n), t1 = Float(i + 1) / Float(n)
            let dir = V3(-cos(el) * cos(pose.tailSide), cos(el) * sin(pose.tailSide), sin(el))
            var q = tp + dir * seg
            q.z = max(q.z, kangarooTail ? 3.2 : 4.5)
            func rad(_ t: Float) -> Float {
                // A kangaroo's tail is a thick muscular prop, heavy at the base.
                if kangarooTail { return 9.4 - 5.6 * t }
                let thin = 5.2 - 2.2 * t
                let bushy = tailKind == .ringed ? max(s.fluff, 2.2) : s.fluff
                return thin + (bushy - 1) * 4.2 * sin(.pi * min(1, 0.12 + t * 0.86)) + (t == 0 ? 0.8 : 0)
            }
            // A horse's tail is darker than the coat, so the hanging switch
            // still reads against a white body.
            let tailPart: Part = (prof.extras.contains(.mane) && !prof.extras.contains(.ruff)) ? .acc : .tail
            P(tp, rad(t0), q, rad(t1), tailPart, k: i == 0 ? 7 : 1.5, up: V3(-1, 0, 0), t0: t0, t1: t1)
            tp = q
            tailPts.append((q, rad(t1), t1))
            let u = Float(i) / Float(n - 1), share = 7 / Float(n) * (0.55 + 0.9 * u)
            el += pose.tailCurl * 1.16 * share
        }
    }

    // MARK: Extras
    for extra in prof.extras {
        switch extra {
        case .trunk:
            // An elephant's trunk: a long tapering chain hanging from the muzzle.
            var q = H(14, 0, -6)
            for i in 0..<6 {
                let t0 = Float(i) / 6, t1 = Float(i + 1) / 6
                let nq = q + V3(1.6, 0, -6.4)
                P(q, 6.0 - Float(i) * 0.7, nq, 5.2 - Float(i) * 0.7, .muzzle, k: 2.8, t0: t0, t1: t1)
                q = nq
            }
        case .tusks:
            for side in [Float(1), -1] {
                P(H(10, side * 4.5, -3.5), 2.8, H(19, side * 6.5, -6.5), 1.2, .horn, k: 1, up: F)
            }
        case .hump:
            P(simd_mix(pose.hip, pose.chest, V3(repeating: 0.28)) + V3(0, 0, hr * 2.05), 20 * s.chub,
              simd_mix(pose.hip, pose.chest, V3(repeating: 0.56)) + V3(0, 0, hr * 2.22), 18 * s.chub, .body, k: 1.4, up: dorsal)
        case .mane:
            // A horse mane runs along the neck. A lion, which also has a ruff,
            // wears a fuller mane that frames the head.
            let c = pose.chest, h = pose.head
            let lion = prof.extras.contains(.ruff)
            // A raised neck needs the mane on its crest, not straight up in
            // world space, or the hair stays buried inside the neck.
            let neckAxis = simd_normalize(h - c)
            let crest = simd_normalize(V3(-neckAxis.z, 0, neckAxis.x) + V3(0, 0, 0.001))
            for i in 0..<(lion ? 10 : 12) {
                let t = Float(i) / Float(lion ? 9 : 11)
                let root = simd_mix(c, h, V3(repeating: 0.10 + t * 0.82))
                let tip = root + crest * ((lion ? 16.0 : 20.0) - t * 4.0) + V3(-6.0, 0, 0)
                P(root, lion ? 9.0 : 6.4, tip, lion ? 5.2 : 2.8, .acc, k: 1.6, up: crest)
            }
            if lion {
                // A lion's mane is a thick ring around the head, not a thin crest.
                for i in 0..<14 {
                    let a = Float(i) / 14 * 2 * .pi
                    let root = H(-1, cos(a) * 8, sin(a) * 7)
                    let tip = H(-6, cos(a) * 22, sin(a) * 20)
                    P(root, 7.6, tip, 5.0, .acc, k: 3.4, up: F)
                }
            } else {
                // A horse's mane also falls down the side of the neck, which
                // is what makes the crest readable from a three-quarter view.
                for side in [Float(1), -1] {
                    for i in 0..<7 {
                        let t = Float(i) / 6
                        let root = simd_mix(c, h, V3(repeating: 0.16 + t * 0.72))
                        let tip = root + crest * 8 + V3(-5, side * 9, -12 - t * 3)
                        P(root, 5.2, tip, 2.4, .acc, k: 1.4, up: crest)
                    }
                }
                // A horse's forelock falls over the forehead.
                P(H(2, 0, 12), 5.0, H(10, 0, 4), 2.4, .acc, k: 1.6, up: U)
            }
        case .ruff:
            // A cheek ruff frames the head on both sides.
            for side in [Float(1), -1] {
                for i in 0..<3 {
                    let k = Float(i)
                    let root = simd_mix(pose.chest, pose.head, V3(repeating: 0.38 + k * 0.10))
                    P(root, 3.4, root + V3(-2.5 + k * 2.0, side * (8.5 + k * 1.5), -3.5), 2.0, .acc, k: 2, up: dorsal)
                }
            }
        case .antlers:
            for side in [Float(1), -1] {
                let base = H(-2, side * 5.5, 13)
                P(base, 4.2, H(-6, side * 12, 36), 2.4, .horn, k: 0.8, up: F)
                P(H(-6, side * 12, 36), 2.4, H(-14, side * 20, 46), 1.2, .horn, k: 0.7, up: F)
                P(H(-8, side * 10, 30), 2.0, H(-16, side * 16, 40), 1.0, .horn, k: 0.7, up: F)
            }
        case .bigEars:
            // Elephant ears are huge fans set on the sides of the head.
            for side in [Float(1), -1] {
                P(H(-3, side * 12, 4), 11 * s.ears, H(-8, side * 24, -2), 9 * s.ears, .ear, k: 3, up: F, side: side)
            }
        case .shell:
            // A banded carapace over the torso.
            P(simd_mix(pose.hip, pose.chest, V3(repeating: 0.15)) + V3(0, 0, hr * 0.75), 15 * s.chub,
              simd_mix(pose.hip, pose.chest, V3(repeating: 0.62)) + V3(0, 0, hr * 0.75), 15.5 * s.chub, .shell, k: 4, up: dorsal)
            for side in [Float(1), -1] {
                P(simd_mix(pose.hip, pose.chest, V3(repeating: 0.15)) + V3(0, side * 8 * s.chub, hr * 0.45), 10 * s.chub,
                  simd_mix(pose.hip, pose.chest, V3(repeating: 0.62)) + V3(0, side * 8 * s.chub, hr * 0.45), 10 * s.chub, .shell, k: 3.5, up: dorsal)
            }
        case .whiskers:
            for side in [Float(1), -1] {
                for i in 0..<2 {
                    P(H(12, side * (3 + Float(i) * 2), -5), 0.8, H(19, side * (7 + Float(i) * 3), -6), 0.4, .acc, k: 1, up: U)
                }
            }
        case .crest:
            // A plume of feathers on top of the head.
            for i in 0..<3 {
                let k = Float(i) - 1
                P(H(-2 + k * 3, 0, 13), 2.6, H(-4 + k * 4.5, k * 1.8, 30 - abs(k) * 3.5), 0.9, .plume, k: 1.1, up: U)
            }
        case .lure:
            // A dangling lure on a stalk above the head.
            P(H(2, 0, 14), 1.6, H(6, 0, 26), 1.0, .fin, k: 1.2, up: U)
            P(H(6, 0, 26), 3.4, H(6.5, 0, 29), 3.0, .acc, k: 1.5, up: U)
        case .webbed:
            break
        case .pouches:
            // A kangaroo's pouch sits on the belly, not on the cheeks.
            P(pose.chest + V3(2, 0, -hr * 0.35), 7.5 * s.chub, pose.hip + V3(4, 0, -hr * 0.15), 6.5 * s.chub, .acc, k: 2.4, up: dorsal)
        case .forkedTail, .pointedWings, .flatBill, .hookedBeak, .hugeBill, .bentBill, .longBeak, .fanTail, .stinger, .limbless, .upright:
            // These are drawn with the body itself, not as extra pieces.
            break
        case .horns:
            for side in [Float(1), -1] {
                P(H(-1, side * 6, 12), 4.8, H(-8, side * 18, 26), 2.8, .horn, k: 0.8, up: F)
                P(H(-8, side * 18, 26), 2.8, H(-2, side * 26, 36), 1.1, .horn, k: 0.7, up: F)
            }
        case .rhinoHorn:
            P(H(10, 0, -2), 7.4, H(34, 0, 20), 1.2, .horn, k: 0.8, up: F)
            P(H(3, 0, 2), 4.6, H(12, 0, 18), 1.0, .horn, k: 0.7, up: F)
        case .beard:
            P(H(8, 0, -8), 3.2, H(10, 0, -16), 1.6, .acc, k: 1.4, up: U)
        case .wool:
            // A sheep's fleece is a cloud of separate puffs, so the outline
            // stays lumpy instead of blending back into a smooth ball.
            for t in [Float(0.04), 0.22, 0.40, 0.58, 0.76, 0.94] {
                let c = simd_mix(pose.hip, pose.chest, V3(repeating: t))
                P(c + dorsal * hr * 1.05, 11.2 * s.chub, c + dorsal * hr * 1.62, 9.6 * s.chub, .body, k: 0.7, up: dorsal)
                for side in [Float(1), -1] {
                    P(c + V3(0, side * hr * 1.18, 1), 10.4 * s.chub, c + V3(0, side * hr * 1.68, 5), 8.8 * s.chub, .body, k: 0.65, up: dorsal)
                }
            }
            P(pose.hip + V3(-hr * 0.95, 0, 2), 11 * s.chub, pose.hip + V3(-hr * 1.42, 0, 5), 9.0 * s.chub, .body, k: 0.7, up: dorsal)
            P(pose.chest + V3(hr * 0.62, 0, 1), 10 * s.chub, pose.chest + V3(hr * 1.08, 0, 4), 8.0 * s.chub, .body, k: 0.7, up: dorsal)
            // A woolly crown sits above the dark face.
            P(H(-2, 0, 10), 9.5 * hs, H(-4, 0, 16), 8.0 * hs, .body, k: 1.2, up: U)
        case .claws:
            for side in [Float(1), -1] {
                let base = pose.chest + V3(16, side * 14, 0)
                // The claw opens and closes. A lobster's claw is not a
                // static shape: it works, and the two claws work a little
                // out of step with each other, which is what makes a
                // lobster look alive rather than drawn.
                let open = sin(phase * 2 * .pi * 1.5 + (side > 0 ? 0 : 1.6))
                let knuckle = base + V3(18, side * 14, 6)
                P(base, 9.8, knuckle, 8.4, .claw, k: 1.3, up: U)
                // The upper half of the claw.
                P(knuckle, 8.4, knuckle + V3(22 + open * 2.0, side * 6.0, 3.0 + open * 2.5), 3.0, .claw, k: 1.0, up: U)
                // The lower half moves towards the upper one as the claw
                // closes, so the gap between them is the claw's opening.
                P(knuckle + V3(8, side * 2, 1), 3.4,
                  knuckle + V3(24 - open * 3.0, side * -3, 0 - open * 3.0), 1.4, .claw, k: 0.8, up: U)
            }
        case .ridges:
            for i in 0..<6 {
                let t = 0.08 + Float(i) * 0.15
                let c = simd_mix(pose.hip, pose.chest, V3(repeating: t))
                P(c + dorsal * hr * 0.7, 2.4, c + dorsal * (hr * 0.7 + 5.5), 0.6, .spike, k: 0.5, up: V3(0, 1, 0))
            }
        case .twoToes:
            // The two toes are drawn with the foot itself.
            break
        }
    }
    return bones
}
