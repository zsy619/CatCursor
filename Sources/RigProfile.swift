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
    P(pose.hip, hr, pose.chest, cr, .body, k: 0, up: dorsal)

    // MARK: Neck
    let neckLen = prof.neck
    if neckLen > 1.15 {
        // A long neck is a chain of links that tapers towards the head.
        let c = pose.chest, h = pose.head
        let n = 4
        for i in 1...n {
            let t0 = Float(i - 1) / Float(n), t1 = Float(i) / Float(n)
            let p0 = simd_mix(c, h, V3(repeating: t0)), p1 = simd_mix(c, h, V3(repeating: t1))
            let r0 = cr * (0.85 - 0.12 * t0), r1 = cr * (0.85 - 0.12 * t1)
            P(p0, max(r0, 5 * hs), p1, max(r1, 4.4 * hs), .neck, k: 4, up: dorsal, t0: t0, t1: t1)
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
    P(H(-headLen, 0, 1.5), headR, H(headLen, 0, -2.5), headR * 0.88, .head, k: 7, up: U)

    // MARK: Muzzle
    switch prof.muzzle {
    case .soft:
        P(H(7, 0, -5), 9 * hs, H(14, 0, -6), 6.5 * hs, .muzzle, k: 3.5, up: U)
    case .long:
        P(H(7, 0, -4), 8 * hs, H(21, 0, -6), 4.0 * hs, .muzzle, k: 3.0, up: U)
    case .blunt:
        P(H(7, 0, -5), 8.5 * hs, H(13.5, 0, -6), 6.5 * hs, .muzzle, k: 3.0, up: U)
    case .disc:
        P(H(9, 0, -4.5), 9.5 * hs, H(17, 0, -5.5), 8.2 * hs, .snout, k: 2.5, up: U)
    case .beak:
        P(H(8, 0, -2.5), 4.6 * hs, H(21, 0, -5.5), 0.9 * hs, .beak, k: 1.2, up: U)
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
            P(H(-3, side * 15, 11), 12 * e, H(-5 - 5 * back, side * 19, 15), 11 * e, .ear, k: 3, up: F, side: side)
        case .floppy:
            P(H(-2, side * 11, 10), 6.2 * e, H(-4 - 5 * back, side * 15.5, 12.5), 4.0 * e, .ear, k: 2, up: F, side: side)
        case .long:
            P(H(-3, side * 9, 10), 6.5 * e, H(-3 - 3 * back, side * 11.5, 22 * e), 5.4 * e, .ear, k: 2, up: F, side: side)
        case .tufted:
            P(H(-2, side * 10, 10), 6.0 * e, H(-3 - 3 * back, side * 12, 19), 5.0 * e, .ear, k: 2, up: F, side: side)
        case .pointy:
            let tall = (24 - 6 * back) * e * (1 - pose.tuck * 0.55)
            let mid = H(-2.5 - 4 * back, side * (11 + 2 * back), 9 + tall * 0.5)
            let tip = H(-4 - 11 * back, side * (13 + 6 * back), 9 + tall)
            P(H(-2, side * 9, 7), 10.5, mid, 6.9, .ear, k: 6, up: F, t0: 0, t1: 0.5, side: side)
            P(mid, 6.9, tip, 1.5 + pose.tuck * 3, .ear, k: 5, up: F, t0: 0.5, t1: 1, side: side)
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
    func leg(_ root: V3, _ paw: V3, front: Bool) {
        let bend: Float = front ? -2 : 4
        let knee = simd_mix(root, paw, V3(repeating: 0.52)) + V3(bend, 0, 0)
        let foot = paw + V3(3.2, 0, 0)
        let r: Float = prof.legs == .hoofed ? 3.6 : (prof.legs == .tiny ? 4.6 : 7.6)
        let r2: Float = prof.legs == .hoofed ? 2.4 : (prof.legs == .tiny ? 3.4 : 5.6)
        if prof.legs == .hoofed {
            P(root, r, knee, r2, front ? .foreleg : .hindleg, k: 3, t1: 0.5)
            P(knee, r2, paw, r2 * 0.8, front ? .forelow : .hindlow, k: 2, t0: 0.5)
            P(paw, r2 * 1.2, foot, r2 * 1.1, .hoof, k: 1.2)
        } else {
            P(root, r, knee, r2, front ? .foreleg : .hindleg, k: 6, t1: 0.5)
            P(knee, r2, paw, r2 * 0.9, front ? .forelow : .hindlow, k: 4, t0: 0.5)
            P(paw, r2 * 0.9, foot, r2 * 0.9, .paw, k: 2)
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
        // Two slender legs with three forward toes and one back toe.
        for (side, paw) in [(Float(1), pose.hl), (Float(-1), pose.hr)] {
            let root = pose.hip + V3(2, side * 5.5, -6)
            let ankle = V3(paw.x - 1, paw.y, paw.z + 3.5)
            P(root, 3.6, ankle, 2.3, .beak, k: 2)
            P(ankle, 2.3, V3(paw.x, paw.y, max(paw.z, 1.6)), 2.0, .beak, k: 1.5)
            let fx = paw.x, fy = paw.y, fz: Float = 1.4
            for t in [Float(-1), 0, 1] { P(V3(fx, fy, fz), 1.5, V3(fx + 8.5, fy + t * 3.6, fz - 0.4), 0.8, .beak, k: 1) }
            P(V3(fx, fy, fz), 1.3, V3(fx - 4.5, fy, fz - 0.2), 0.7, .beak, k: 1)
        }
    case .fish, .cetacean:
        // No legs: the front pair becomes pectoral fins and the rear pair pelvic fins.
        for side in [Float(1), -1] {
            let p = pose.hip + V3(-1, side * 7, -3)
            P(p, 5.5, p + V3(-6, side * 5, -7), 2.2, .fin, k: 3, up: V3(0, 0, 1))
        }
    case .serpent:
        // Short splayed legs along the belly.
        for (i, p) in [pose.chest + V3(0, 7, -6), pose.chest + V3(0, -7, -6),
                       pose.hip + V3(-6, 7, -6), pose.hip + V3(-6, -7, -6)].enumerated() {
            let spread: Float = i % 2 == 0 ? 1 : -1
            // The foot is planted and gives back the body's travel, so it
            // stays over the ground while the body moves over it.
            let back = stepBack(Float(i) * 0.25)
            P(p, 3.4, p + V3(2 - back, spread * 7, -4), 2.4, i < 2 ? .foreleg : .hindleg, k: 2)
        }
    case .arachnid:
        // Eight jointed legs, four to a side, fanning outwards.
        for i in 0..<4 {
            let side: Float = i < 2 ? 1 : -1
            let k = Float(i % 2)
            let root = pose.hip + V3(4 - k * 5, side * (hr * 0.62), 0 + k * 3)
            let knee = root + V3(-4 - k * 3, side * (11 + k * 4), -3)
            // The foot is planted and gives back the body's travel, so it
            // stays over the ground while the body moves over it. The legs
            // are spread out in phase, so they step in a ripple.
            let back = stepBack(k * 0.5 + (side > 0 ? 0 : 0.25))
            let foot = root + V3(-9 - k * 4 - back, side * (22 + k * 6), 1)
            P(root, 3.2, knee, 2.2, .foreleg, k: 2, t1: 0.5)
            P(knee, 2.2, foot, 1.2, .forelow, k: 1.5, t0: 0.5)
            if wantBones { bones.append([flat(root), flat(knee), flat(foot)]) }
        }
    case .insect:
        // Six legs, three to a side.
        for i in 0..<3 {
            let side: Float = i < 2 ? 1 : -1
            let k = Float(i % 2)
            let root = pose.hip + V3(2 - k * 3, side * (hr * 0.55), -1)
            // The foot is planted and gives back the body's travel, so it
            // stays over the ground while the body moves over it.
            let back = stepBack(k * 0.5 + (side > 0 ? 0 : 0.25))
            let foot = root + V3(-4 - k * 2 - back, side * (16 + k * 4), -2)
            P(root, 2.6, foot, 1.4, .foreleg, k: 1.5)
        }
        // Two antennae.
        for side in [Float(1), -1] {
            let base = pose.chest + V3(5, side * 2.5, 4)
            P(base, 1.2, base + V3(8, side * 3.0, 7), 0.6, .claw, k: 1, up: U)
        }
    case .cephalopod:
        // A rounded mantle with eight radiating arms.
        P(pose.hip + V3(-4, 0, 4), 13 * s.chub, pose.chest + V3(4, 0, 3), 13 * s.chub, .body, k: 5, up: dorsal)
        for i in 0..<8 {
            let a = Float(i) / 8 * 2 * .pi
            let root = pose.chest + V3(4, 0, 0)
            let mid = root + V3(cos(a) * 10, sin(a) * 13, -3)
            let tip = mid + V3(cos(a) * 6, sin(a) * 8, -6)
            P(root, 3.4, mid, 2.4, .fin, k: 2, up: V3(0, 0, 1))
            P(mid, 2.4, tip, 1.2, .fin, k: 1.5, up: V3(0, 0, 1))
        }
    case .jelly:
        // A pulsing bell with trailing tentacles.
        P(pose.chest + V3(0, 0, 6), 13 * s.chub, pose.hip + V3(0, 0, -4), 9 * s.chub, .body, k: 5, up: dorsal)
        for i in 0..<6 {
            let side: Float = i < 3 ? 1 : -1
            let k = Float(i % 3)
            let root = pose.hip + V3(k * 2, side * (4 + k * 3), -4)
            P(root, 1.8, root + V3(-3 + k * 2, side * 2, -16), 0.8, .fin, k: 1.5, up: V3(0, 0, 1))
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
                // A butterfly's wings are broad and flat, and they beat fast.
                let beat = sin(pose.fl.z * 2.2) * 6
                P(shoulder, 5.0, shoulder + V3(-6, side * (20 + beat), 4), 2.6, .fin, k: 2, up: V3(0, side, 0))
                P(shoulder, 5.0, shoulder + V3(-2, side * (17 + beat), -8), 2.6, .fin, k: 2, up: V3(0, side, 0))
            } else {
                P(shoulder, 7.2, mid, 6.0, .body, k: 4, up: V3(0, side, 0), t0: 0, t1: 0.55, side: side)
                P(mid, 6.0, tip, 2.4, .body, k: 2.5, up: V3(0, side, 0), t0: 0.55, t1: 1, side: side)
            }
        }
    }

    // MARK: Tail
    var tailPts: [(p: V3, r: Float, t: Float)] = []
    let tailKind = prof.tail
    if tailKind == .puff {
        let n = pose.hip + V3(-hr * 0.95, 0, 4)
        let pr: Float = 7 * s.tail
        P(n, pr, n + V3(-1, 0, 1), pr, .tail, k: 1)
    } else {
        var tp = pose.hip + pose.tailBase
        let n = 16, seg = 60 * s.tail * prof.tailLen / Float(n)
        var el = pose.tailUp
        for i in 0..<n {
            let t0 = Float(i) / Float(n), t1 = Float(i + 1) / Float(n)
            let dir = V3(-cos(el) * cos(pose.tailSide), cos(el) * sin(pose.tailSide), sin(el))
            var q = tp + dir * seg
            q.z = max(q.z, 4.5)
            func rad(_ t: Float) -> Float {
                let thin = 5.2 - 2.2 * t
                let bushy = tailKind == .ringed ? max(s.fluff, 2.2) : s.fluff
                return thin + (bushy - 1) * 4.2 * sin(.pi * min(1, 0.12 + t * 0.86)) + (t == 0 ? 0.8 : 0)
            }
            P(tp, rad(t0), q, rad(t1), .tail, k: i == 0 ? 7 : 1.5, up: V3(-1, 0, 0), t0: t0, t1: t1)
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
            // An elephant's trunk: a tapering chain hanging from the muzzle.
            var q = H(13, 0, -6)
            for i in 0..<4 {
                let t0 = Float(i) / 4, t1 = Float(i + 1) / 4
                let nq = q + V3(2.5, 0, -7.5)
                P(q, 5.2 - Float(i) * 0.8, nq, 4.4 - Float(i) * 0.8, .muzzle, k: 3, t0: t0, t1: t1)
                q = nq
            }
        case .tusks:
            for side in [Float(1), -1] {
                P(H(10, side * 4.5, -3.5), 2.8, H(19, side * 6.5, -6.5), 1.2, .horn, k: 1, up: F)
            }
        case .hump:
            P(simd_mix(pose.hip, pose.chest, V3(repeating: 0.38)) + V3(0, 0, hr * 0.85), 12 * s.chub,
              simd_mix(pose.hip, pose.chest, V3(repeating: 0.52)) + V3(0, 0, hr * 0.85), 12 * s.chub, .body, k: 5, up: dorsal)
        case .mane:
            // A mane runs along the top of the neck, from the withers to the head.
            let c = pose.chest, h = pose.head
            for i in 0..<7 {
                let t = Float(i) / 6
                let root = simd_mix(c, h, V3(repeating: 0.30 + t * 0.55))
                let tip = root + V3(-3.5, 0, 7.5 - t * 3.0)
                P(root, 4.2, tip, 2.2, .acc, k: 2.5, up: dorsal)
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
                P(base, 2.4, H(-4, side * 8.5, 24), 1.2, .horn, k: 1, up: F)
                P(H(-4, side * 8.5, 24), 1.2, H(-9, side * 12.5, 28), 0.8, .horn, k: 1, up: F)
                P(H(-6, side * 6.5, 20), 1.0, H(-11, side * 9.5, 24), 0.7, .horn, k: 1, up: F)
            }
        case .bigEars:
            // Already handled by the ear shape, but the veins need a colour.
            break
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
                P(H(-2 + k * 3, 0, 13), 2.2, H(-3 + k * 4, k * 1.5, 24 - abs(k) * 3), 0.8, .plume, k: 1.2, up: U)
            }
        case .lure:
            // A dangling lure on a stalk above the head.
            P(H(2, 0, 14), 1.6, H(6, 0, 26), 1.0, .fin, k: 1.2, up: U)
            P(H(6, 0, 26), 3.4, H(6.5, 0, 29), 3.0, .acc, k: 1.5, up: U)
        case .webbed:
            break
        case .pouches:
            for side in [Float(1), -1] {
                P(H(2, side * 5.0, -8), 5.0, H(4, side * 6.5, -15), 4.0, .acc, k: 2.5, up: U)
            }
        }
    }
    return bones
}
