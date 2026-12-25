import Foundation
import simd

/// Canvas: 240 x 220 units, ground point of the cat at (120, 58), y up.
let canvasW: Float = 240, canvasH: Float = 220
let originU = V2(120, 58)
private let camS: Float = 0.42, camC: Float = 0.9075     // camera looks down about 25 degrees

struct Prim {               // one rounded bone, already projected to the screen
    var a: SIMD4<Float>     // x, y, depth, radius
    var b: SIMD4<Float>
    var sh: SIMD4<Float>    // shadow end points on the ground
    var up: SIMD4<Float>    // "back of the cat" direction in view space, w = blend softness
    var info: SIMD4<Float>  // part, t0, t1, which ear (1 or -1)
    var bb: SIMD4<Float>    // screen-space bounds x0,y0,x1,y1, used to reject pixels early
}
struct Uniforms {
    var view = SIMD4<Float>()       // px per unit, height px, prim count, time
    var headC = SIMD4<Float>(), headF = SIMD4<Float>(), headL = SIMD4<Float>(), headU = SIMD4<Float>()
    var fur = SIMD4<Float>(), fur2 = SIMD4<Float>(), eye = SIMD4<Float>(), pupil = SIMD4<Float>(), outline = SIMD4<Float>()
    var line = SIMD4<Float>(), inner = SIMD4<Float>(), acc = SIMD4<Float>()
    var p1 = SIMD4<Float>()         // pattern, outline width, eye mode, eye open
    var p2 = SIMD4<Float>()         // mouth, spinner (-1 = none), nose, eye size
    var p3 = SIMD4<Float>()         // shadow alpha, pupil size, animal, unused
    var p4 = SIMD4<Float>()         // coat pattern again (float), tail kind, crest kind, unused
    var bbox = SIMD4<Float>()       // union screen bounds x0,y0,x1,y1
    var viewport = SIMD4<Float>()    // visible area in canvas units (w, h, 0, 0)
}
enum Part: Float { case body = 0, neck, head, foreleg, forelow, hindleg, hindlow, paw, ear, tail, acc, white, muzzle, spike, plate, frill, horn, fin, comb, beak, wattle, plume }

struct RigFrame {
    var prims: [Prim] = []
    var u = Uniforms()
    var head = V2(), earTop = V2(), paw = V2()
    var bones: [[V2]] = []
    /// Whether the bone chains need to be computed this frame.
    var wantBones = false
}

func projectGround(_ x: Float, _ y: Float) -> V2 { V2(x, y * camS) }

func buildRig(_ poseIn: Pose, style s: Style, heading: Float, eyes: EyeMode, spinner: Float, time: Float, shadow: Float = 1, bones: Bool = false) -> RigFrame {
    var out = RigFrame()
    // The bone chains are only needed for the "Show Bones" overlay, so they are not
    // computed at all in the normal render path.
    out.wantBones = bones
    var pose = poseIn
    let fish = s.animal.isFish
    let ch = cos(heading), sh = sin(heading)
    let cx = cos(pose.rollX), sx = sin(pose.rollX), cy = cos(pose.rollY), sy = sin(pose.rollY)
    let pivot: Float = 23
    let rolling = abs(pose.rollX) > 0.01 || abs(pose.rollY) > 0.01

    func rot(_ v: V3) -> V3 {
        guard rolling else { return v }
        let a = V3(v.x * cy + v.z * sy, v.y, -v.x * sy + v.z * cy)
        return V3(a.x, a.y * cx - a.z * sx, a.y * sx + a.z * cx)
    }
    func world(_ p: V3) -> V3 {
        var q = p; q.z -= pivot; q = rot(q); q.z += pivot
        q.x *= 1 - pose.squash * 0.5; q.y *= 1 - pose.squash * 0.5; q.z = q.z * (1 + pose.squash) + pose.lift
        return V3(q.x * ch - q.y * sh, q.x * sh + q.y * ch, q.z)
    }
    func viewDir(_ d: V3) -> V3 {
        let q = rot(d), w = V3(q.x * ch - q.y * sh, q.x * sh + q.y * ch, q.z)
        return V3(w.x, w.y * camS + w.z * camC, -w.y * camC + w.z * camS)
    }
    func proj(_ w: V3) -> V3 { V3(w.x + originU.x, w.y * camS + w.z * camC + originU.y, -w.y * camC + w.z * camS) }
    func ground(_ w: V3) -> V2 { V2(w.x + w.z * 0.24 + originU.x, (w.y - w.z * 0.02) * camS + originU.y - 1) }
    func flat(_ p: V3) -> V2 { let q = proj(world(p)); return V2(q.x, q.y) }

    func add(_ a: V3, _ ra: Float, _ b: V3, _ rb: Float, _ part: Part, k: Float, up: V3 = V3(0, 0, 1), t0: Float = 0, t1: Float = 1, side: Float = 0) {
        let wa = world(a), wb = world(b), pa = proj(wa), pb = proj(wb), ga = ground(wa), gb = ground(wb), u = viewDir(up)
        // Screen bounds of the capsule, grown by the blend softness so smin() stays continuous.
        let g = k + 2.5
        let x0 = min(pa.x, pb.x) - max(ra, rb) - g, x1 = max(pa.x, pb.x) + max(ra, rb) + g
        let y0 = min(pa.y, pb.y) - max(ra, rb) - g, y1 = max(pa.y, pb.y) + max(ra, rb) + g
        out.prims.append(Prim(a: SIMD4(pa, ra), b: SIMD4(pb, rb), sh: SIMD4(ga.x, ga.y, gb.x, gb.y), up: SIMD4(u, k), info: SIMD4(part.rawValue, t0, t1, side), bb: SIMD4(x0, y0, x1, y1)))
    }

    // Torso
    let axis = simd_normalize(pose.chest - pose.hip)
    let dorsal = simd_normalize(V3(-axis.z, 0, axis.x) + V3(0, 0, 0.001))
    let hr = pose.hipR * s.chub, cr = pose.chestR * s.chub
    add(pose.hip, hr, pose.chest, cr, .body, k: 0, up: dorsal)

    // Head frame
    let cyaw = cos(pose.headYaw), syaw = sin(pose.headYaw), cp = cos(pose.headPitch), sp = sin(pose.headPitch), cr2 = cos(pose.headRoll), sr = sin(pose.headRoll)
    let F = V3(cyaw * cp, syaw * cp, sp), L0 = V3(-syaw, cyaw, 0), U0 = simd_cross(F, L0)
    let L = L0 * cr2 + U0 * sr, U = U0 * cr2 - L0 * sr
    let hs = s.head * 1.1
    func H(_ f: Float, _ l: Float, _ u: Float) -> V3 { pose.head + (F * f + L * l + U * u) * hs }
    let neckEnd = simd_mix(pose.chest, pose.head, V3(repeating: 0.6))
    if s.animal.isBird {
        // A bird's neck is a chain of tapered segments rather than one thick tube.
        // A goose gets a long S-curved neck, a rooster a short stout one.
        let goose: Float = s.animal == .goose ? 1.0 : 0.0
        let segs = goose > 0 ? 5 : 3
        var prev = pose.chest
        var prevR = cr * 0.9
        for i in 1...segs {
            let t = Float(i) / Float(segs)
            // The neck bows forward: the head reaches out ahead of the chest.
            let bow: Float = goose * 7.0
            let q = simd_mix(pose.chest, pose.head, V3(repeating: t)) + V3(bow * sin(t * .pi), 0, 0)
            let r = mix(prevR, 8.5 * hs, t)
            add(prev, prevR, q, r, .neck, k: 7, up: dorsal, t0: t - 1.0 / Float(segs), t1: t)
            prev = q; prevR = r
        }
    } else {
        add(pose.chest, cr * 0.92, neckEnd, 13 * hs, .neck, k: 9, up: dorsal)
    }
    let R = 19 * hs
    if s.animal.isBird {
        // Birds have proportionally smaller, rounder heads than mammals.
        add(H(-1.5, 0, 2), 13.5 * hs, H(3, 0, -3), 12 * hs, .head, k: 6, up: U)
    } else {
        add(H(-1.5, 0, 2), 18 * hs, H(3, 0, -3), 16 * hs, .head, k: 8, up: U)
    }
    if s.animal == .fox || s.animal == .dog { add(H(8, 0, -6), 10 * hs, H(s.animal == .fox ? 23 : 19, 0, -7), (s.animal == .fox ? 3.2 : 7) * hs, .muzzle, k: 5, up: U) }
    if s.animal == .bear { add(H(8, 0, -6), 9 * hs, H(15, 0, -6), 7 * hs, .muzzle, k: 3, up: U) }
    if s.animal == .panda { add(H(8, 0, -6), 8.5 * hs, H(14, 0, -6.5), 6.5 * hs, .muzzle, k: 3, up: U) }
    if s.animal == .redpanda { add(H(8, 0, -6), 8 * hs, H(16, 0, -7), 4.6 * hs, .muzzle, k: 4, up: U) }
    if s.animal.isDino {
        // Long reptile snout; the T-Rex has the heaviest one, the pink dino a short cute one.
        let len: Float = s.animal == .trex ? 25 : (s.animal == .pinkdino ? 18 : 21)
        let tip: Float = s.animal == .trex ? 7.2 : (s.animal == .triceratops ? 5.2 : 6)
        add(H(7, 0, -5), 11 * hs, H(len, 0, -7.5), tip * hs, .muzzle, k: 4.5, up: U)
    }
    if s.animal.isFish {
        // A fish has a blunt snout instead of a furry muzzle, and gill slits behind it.
        add(H(6, 0, -4), 11 * hs, H(15, 0, -6), 7 * hs, .muzzle, k: 3.5, up: U)
    }
    if s.animal.isBird {
        // A bird has a beak instead of a muzzle: a short cone for a goose, a
        // sharper hooked one for a rooster.
        let sharp: Float = s.animal == .rooster ? 1.0 : 0.0
        add(H(6, 0, -4), 9.5 * hs, H(16 + sharp * 3, 0, -7 - sharp * 2), (3.4 - sharp * 1.4) * hs, .beak, k: 2.5, up: U)
        if s.animal == .rooster {
            // Comb: the serrated crest on top of the head.
            let base = H(-1, 0, 13)
            let teeth = 4
            for i in 0..<teeth {
                let t0 = Float(i) / Float(teeth), t1 = Float(i + 1) / Float(teeth)
                let a0 = base + F * (-2 + 10 * t0) + U * (14 + 3 * sin(t0 * .pi))
                let a1 = base + F * (-2 + 10 * t1) + U * (14 + 3 * sin(t1 * .pi))
                add(a0, 3.4, a1, 3.4, .comb, k: 1.5, up: U)
            }
            // Wattles: the two red danglers under the beak.
            for side in [Float(1), -1] {
                add(H(11, side * 4, -10), 3.6, H(10, side * 5, -19), 2.4, .wattle, k: 1.5, up: U)
            }
        }
    }

    // Ears
    let e = s.ears, back = pose.earBack
    for side in [Float(1), -1] {
        switch s.animal {
        case .trex, .triceratops, .stegosaurus, .pinkdino:
            break                                   // dinosaurs have no ears; crests and horns replace them
        case .panda:
            add(H(-2, side * 13, 12), 7.6 * e, H(-3 - 4 * back, side * 15.5, 18), 7.6 * e, .ear, k: 2, up: F, side: side)
        case .bunny:
            let flop = 0.12 + back * 0.7
            let mid = H(-3 - 18 * flop, side * 9, 12 + 22 * e), tip = H(-4 - 46 * flop, side * (11 + 6 * flop), 10 + 46 * e * (1 - flop * 0.5))
            add(H(-1, side * 7, 11), 6, mid, 7.2, .ear, k: 5, up: F, t0: 0, t1: 0.5, side: side)
            add(mid, 7.2, tip, 3.6, .ear, k: 3, up: F, t0: 0.5, t1: 1, side: side)
        case .bear:
            add(H(-2, side * 12, 12), 7 * e, H(-3 - 4 * back, side * 14, 17), 7 * e, .ear, k: 2, up: F, side: side)
        case .dog:
            add(H(-2, side * 13, 12), 6, H(-3 - 6 * back, side * 20, 6), 7.5 * e, .ear, k: 3, up: F, t1: 0.5, side: side)
            add(H(-3 - 6 * back, side * 20, 6), 7.5 * e, H(-2 - 12 * back, side * 21, 6 - 15 * e), 6 * e, .ear, k: 2, up: F, t0: 0.5, side: side)
        case .fish:
            // Pectoral fins sit where ears would be: a broad base at the gills that
            // tapers to a soft trailing tip that swishes with the swimming motion.
            let swing = sin(time * 3.2 + side * 1.7) * 2.2
            add(H(-2, side * 11, -4), 9.5 * e, H(-13 - 6 * back, side * (23 + swing), -10 - 5 * e), 3.4 * e, .fin, k: 4, up: F)
        case .rooster, .goose:
            // Birds have no external ears. A small tuft of feathers sits where the
            // ear opening would be, which reads as a cheek tuft.
            add(H(-4, side * 12, 2), 5.5 * e, H(-7, side * 14, 6), 3.0 * e, .ear, k: 3, up: F, side: side)
        default:
            // Two bones, wide in the middle, for a leaf shape instead of a spike.
            let tall = (24 - 6 * back) * e * (1 - pose.tuck * 0.55)
            let mid = H(-2.5 - 4 * back, side * (11 + 2 * back), 9 + tall * 0.5), tip = H(-4 - 11 * back, side * (13 + 6 * back), 9 + tall)
            add(H(-2, side * 9, 7), 10.5, mid, 6.9, .ear, k: 6, up: F, t0: 0, t1: 0.5, side: side)
            add(mid, 6.9, tip, 1.5 + pose.tuck * 3, .ear, k: 5, up: F, t0: 0.5, t1: 1, side: side)
        }
    }

    // Legs: shoulder -> knee -> paw
    func leg(_ root: V3, _ paw: V3, front: Bool) {
        let bend: Float = front ? -2 : 4
        let knee = simd_mix(root, paw, V3(repeating: 0.52)) + V3(bend, 0, 0)
        let foot = paw + V3(3.2, 0, 0)
        add(root, front ? 8 : 9.4, knee, 6.7, front ? .foreleg : .hindleg, k: 6, t1: 0.5)
        add(knee, 6.7, paw, 6, front ? .forelow : .hindlow, k: 4, t0: 0.5)
        add(paw, 6.2, foot, 6, .paw, k: 2)
        if out.wantBones { out.bones.append([flat(root), flat(knee), flat(paw), flat(foot)]) }
    }
    if !s.animal.isFish {
        leg(pose.chest + V3(0, 6, -3), pose.fl, front: true); leg(pose.chest + V3(0, -6, -3), pose.fr, front: true)
        leg(pose.hip + V3(-1, 7, -3), pose.hl, front: false); leg(pose.hip + V3(-1, -7, -3), pose.hr, front: false)
    }

    if s.animal.isFish {
        // A fish has no legs. The front pair becomes pectoral fins (see above) and the
        // lower body carries a pair of small pelvic fins plus a single anal fin.
        for side in [Float(1), -1] {
            let p = pose.hip + V3(-1, side * 7, -3)
            add(p, 5.5, p + V3(-6, side * 5, -7), 2.2, .fin, k: 3, up: V3(0, 0, 1))
        }
        let a = pose.hip + V3(-1, 0, -3) - V3(0, 0, 4)
        add(a, 6.5, a + V3(-9, 0, -13), 2.0, .fin, k: 3, up: V3(0, 1, 0))
    }

    if s.animal.isBird {
        // Folded wings sit against the flanks: a broad shoulder tapering to a point
        // that reaches past the tail.
        for side in [Float(1), -1] {
            let sh = pose.chest + V3(0, side * 10, -2)
            let mid = pose.hip + V3(2, side * 12, -1)
            let tip = pose.hip + V3(-16 - 6 * s.fluff, side * 9, -2)
            add(sh, 9.0, mid, 7.0, .ear, k: 5, up: dorsal, t0: 0, t1: 0.55, side: side)
            add(mid, 7.0, tip, 2.2, .ear, k: 3, up: dorsal, t0: 0.55, t1: 1, side: side)
        }
    }
    // Tail
    var tp = pose.hip + pose.tailBase, el = pose.tailUp, sd = pose.tailSide
    var tailBones = [flat(pose.hip), flat(tp)]
    let tailKind = s.resolvedTail
    var tailPts: [(p: V3, r: Float, t: Float)] = []
    let short = tailKind == .puff
    if short {
        let n = pose.hip + V3(-hr * 0.95, 0, 4)
        let pr: Float = (s.animal == .panda ? 6.2 : 7) * s.tail
        add(n, pr, n + V3(-1, 0, 1), pr, s.animal == .bunny ? .white : .tail, k: 1)
    } else if s.animal.isFish {
        // A fish ends in a broad fan-shaped caudal fin, not a tapering tail.
        // The peduncle sweeps with the swimming wave and the fan follows it.
        let base = pose.hip + pose.tailBase
        let sway = sin(time * 4.2) * 5.5
        let spread: Float = 26 * s.tail * (1 - pose.tuck * 0.3)
        let len = 30 * s.tail * (1 - pose.tuck * 0.4)
        // Peduncle: the narrow wrist of the tail.
        let ped = base + V3(-8, sway * 0.5, 1)
        add(base, 7 * s.chub, ped, 5 * s.chub, .tail, k: 3)
        // Upper and lower lobes of the fan, plus a central ray filling the middle.
        add(ped, 5 * s.chub, ped + V3(-len, sway * 1.5, spread), 2.4, .fin, k: 2, up: V3(0, 0, 1))
        add(ped, 5 * s.chub, ped + V3(-len * 0.94, sway * 1.2, -spread * 0.85), 2.4, .fin, k: 2, up: V3(0, 0, 1))
        add(ped, 5 * s.chub, ped + V3(-len * 1.04, sway * 1.7, spread * 0.1), 2.6, .fin, k: 2, up: V3(0, 0, 1))
        tailPts.append((ped + V3(-len, sway * 1.5, spread), 2.4, 1))
        tailBones.append(flat(ped + V3(-len, sway * 1.5, spread)))
    } else if s.animal.isBird {
        // A bird's tail is a fan of feathers rather than a tapering tube.
        // The rooster gets two long sickle feathers arcing over its back; the goose
        // gets a short, blunt fan.
        let base = pose.hip + pose.tailBase
        let sickle: Float = s.animal == .rooster ? 1.0 : 0.0
        let sway = sin(time * 3.0) * 2.0
        // Short coverts at the root of the fan.
        add(base, 6.5 * s.chub, base + V3(-10, sway * 0.5, 1), 4.5 * s.chub, .tail, k: 3)
        // The fan itself: a handful of feathers spreading out and back.
        let fan = 5
        for i in 0..<fan {
            let f = (Float(i) / Float(fan - 1)) * 2 - 1          // -1 ... 1
            let spread = f * (13 + 5 * s.fluff)
            let len = (20 + 8 * s.fluff) * (1 - abs(f) * 0.18)
            add(base + V3(-8, sway * 0.4, 1), 4.2 * s.chub,
                base + V3(-len, spread, 3 + sickle * 6), 2.0, .plume, k: 2, up: V3(0, 0, 1))
        }
        if sickle > 0 {
            // The two long sickle feathers that arch up and over the rooster's back.
            for side in [Float(1), -1] {
                let root = base + V3(-8, side * 3, 2)
                let mid = base + V3(-26, side * 9, 22)
                let tip = base + V3(-14, side * 12, 36)
                add(root, 3.6, mid, 2.6, .plume, k: 2, up: V3(0, 0, 1))
                add(mid, 2.6, tip, 1.2, .plume, k: 2, up: V3(0, 0, 1))
            }
        }
        tailPts.append((base + V3(-20, 0, 3), 2.0, 1))
        tailBones.append(flat(base + V3(-20, 0, 3)))
    } else {
        let dino = tailKind == .dino
        let n = 18, seg = 60 * s.tail * (dino ? 1.12 : 1) * (1 - pose.tuck * 0.55) / Float(n)
        if dino { el = min(el, 0.42) }                 // a heavy tail carried out behind, not curled up
        tailPts.append((tp, dino ? 12.5 * s.chub : 6, 0))
        for i in 0..<n {
            if dino { el += (0.02 - el) * 0.22 }
            let dir = V3(-cos(el) * cos(sd), cos(el) * sin(sd), sin(el))
            var q = tp + dir * seg
            if !rolling { q.z = max(q.z, dino ? 5.5 : 4.5) }
            let t0 = Float(i) / Float(n), t1 = Float(i + 1) / Float(n)
            func rad(_ t: Float) -> Float {
                if dino { return (12.5 - 10.6 * pow(t, 0.85)) * s.chub + (t == 0 ? 0.6 : 0) }
                let thin = 5.2 - 2.2 * t
                let bushy = tailKind == .ringed ? max(s.fluff, 2.2) : s.fluff
                return thin + (bushy - 1) * 4.2 * sin(.pi * min(1, 0.12 + t * 0.86)) + (t == 0 ? 0.8 : 0)
            }
            add(tp, rad(t0), q, rad(t1), .tail, k: i == 0 ? 7 : 1.5, up: V3(-1, 0, 0), t0: t0, t1: t1)
            tp = q; tailBones.append(flat(q)); tailPts.append((q, rad(t1), t1))
            // Curls more towards the tip, with a slow wave running down it.
            let u = Float(i) / Float(n - 1), share = 7 / Float(n) * (0.55 + 0.9 * u)
            el += pose.tailCurl * 1.16 * share; sd += (pose.tailSideCurl + pose.tailWave * sin(time * 3.2 - u * 3.4)) * share
        }
    }

    // Dorsal fin: a soft triangular sail running along the fish's back.
    if s.animal.isFish {
        let base = simd_mix(pose.hip, pose.chest, V3(repeating: 0.40))
        let r = mix(hr, cr, 0.40)
        let root = base + dorsal * r * 0.80
        let h: Float = 24 * s.ears
        add(root, 10 * s.ears, root + dorsal * h, 2.0, .fin, k: 3.5, up: V3(0, 1, 0))
    }

    // Crests:锯齿背刺, stegosaur plates, triceratops frill and horns.
    let crest = s.resolvedCrest
    if crest != .none {
        let sideAxis = V3(0, 1, 0)
        func backAt(_ t: Float) -> (p: V3, up: V3, r: Float) {
            let c = simd_mix(pose.hip, pose.chest, V3(repeating: t))
            let r = mix(hr, cr, t)
            return (c + dorsal * r * 0.86, dorsal, r)
        }
        switch crest {
        case .spikes:
            let small = s.animal == .pinkdino
            let count = 7
            for i in 0..<count {
                let t = 0.02 + Float(i) / Float(count - 1) * 0.98
                let b = backAt(t)
                let h: Float = (small ? 6.5 : 9.5) * (0.75 + 0.25 * sin(.pi * t))
                let base = b.p - b.up * 1.5
                add(base, (small ? 3.0 : 3.8), base + b.up * h - axis * h * 0.35, 0.5, .spike, k: 0.6, up: sideAxis)
            }
            // Spikes continue down the tail.
            for i in stride(from: 2, to: tailPts.count - 1, by: 2) {
                let tp0 = tailPts[i]
                let h: Float = (small ? 5.5 : 8) * (1 - tp0.t * 0.7)
                let base = tp0.p + V3(0, 0, tp0.r * 0.8)
                add(base, small ? 2.4 : 3.0, base + V3(-h * 0.3, 0, h), 0.4, .spike, k: 0.5, up: sideAxis)
            }
            // Small neck spikes up to the head.
            for i in 0..<2 {
                let c = simd_mix(pose.chest, pose.head, V3(repeating: 0.25 + Float(i) * 0.3))
                add(c + dorsal * cr * 0.6, 2.6, c + dorsal * (cr * 0.6 + (small ? 4.5 : 6.5)) - axis * 2, 0.4, .spike, k: 0.5, up: sideAxis)
            }
        case .plates:
            let count = 6
            for i in 0..<count {
                let t = 0.0 + Float(i) / Float(count - 1) * 1.0
                let b = backAt(t)
                let h: Float = 25 * (0.6 + 0.4 * sin(.pi * (0.15 + 0.8 * t)))
                for side in [Float(1), -1] {
                    let base = b.p - b.up * 2 + sideAxis * side * 3.2 - axis * Float(i % 2) * 1.5
                    let tip = base + b.up * h - axis * 1.5 + sideAxis * side * 1.2
                    add(base, 7.0, tip, 1.2, .plate, k: 0.4, up: sideAxis)
                }
            }
            for i in stride(from: 3, to: tailPts.count - 2, by: 3) {
                let q = tailPts[i]
                for side in [Float(1), -1] {
                    let base = q.p + V3(0, side * 2.2, q.r * 0.75)
                    add(base, 4.6, base + V3(-1, side * 0.6, 13 * (1 - q.t * 0.5)), 0.9, .plate, k: 0.4, up: sideAxis)
                }
            }
            // Tail-end thagomizer spikes.
            if let last = tailPts.last {
                for side in [Float(1), -1] {
                    add(last.p, 1.8, last.p + V3(-7, side * 5, 4), 0.4, .spike, k: 0.3, up: sideAxis)
                }
            }
        case .frill:
            // Fan-shaped neck shield behind the skull.
            let root = H(-8, 0, 1)
            let rays = 11
            for i in 0..<rays {
                let a = -0.22 * .pi + Float(i) / Float(rays - 1) * 1.44 * .pi
                let reach: Float = 21 + 7 * sin(Float(i) / Float(rays - 1) * .pi)
                let tip = root - F * 6 + L * cos(a) * reach + U * (sin(a) * reach * 0.95 + 3)
                add(root, 10, tip, 5.0, .frill, k: 8, up: F)
            }
            // Scalloped bumps along the frill rim.
            for i in 0..<7 {
                let a = 0.05 * .pi + Float(i) / 6 * 0.9 * .pi
                let reach: Float = 27 + 6 * sin(Float(i) / 6 * .pi)
                let tip = root - F * 6 + L * cos(a) * reach + U * (sin(a) * reach * 0.95 + 3)
                add(tip, 3.4, tip - F * 0.5, 3.2, .horn, k: 1.5, up: F)
            }
            // Two brow horns and one nose horn.
            for side in [Float(1), -1] {
                add(H(4, side * 6.5, 8), 3.8, H(14, side * 9.5, 27), 0.6, .horn, k: 0.5, up: F)
            }
            add(H(16, 0, -3), 3.4, H(22, 0, 7), 0.5, .horn, k: 0.5, up: F)
        default: break
        }
    }

    // Accessories
    switch s.accessory {
    case .none: break
    case .collar, .bow:
        let n = simd_mix(pose.chest, pose.head, V3(repeating: 0.42)), f = simd_normalize(pose.head - pose.chest)
        let fw = simd_normalize(V3(f.z, 0, -f.x) + V3(0.001, 0, 0)), r = 12.6 * max(s.chub, hs)
        var prev = n + fw * r * 0.9
        for i in 1...10 {
            let a = Float(i) / 10 * 2 * .pi, q = n + (fw * cos(a) * 0.9 + V3(0, 1, 0) * sin(a)) * r
            add(prev, 2.6, q, 2.6, .acc, k: 0); prev = q
        }
        let c = n + fw * (r + 2.5) - f * 1
        if s.accessory == .collar { add(c - f * 2.5, 4, c - f * 3, 4, .white, k: 0) }
        else {
            for y in [Float(1), -1] { add(c + V3(0, y * 1, 0), 1.6, c + V3(0, y * 8.5, 0) + f * 0.5, 5, .acc, k: 0) }
            add(c + fw * 2, 2.6, c + fw * 2, 2.5, .white, k: 0)
        }
    case .santa:
        let tilt = sin(time * 2) * 2
        var prev = H(1, 12.5, 14.5)
        for i in 1...10 { let a = Float(i) / 10 * 2 * .pi, q = H(1 + 10 * -sin(a), 12.5 * cos(a), 14.5); add(prev, 3.6, q, 3.6, .white, k: 0); prev = q }
        add(H(0, 0, 17), 11.5, H(-5, 4, 33), 5.5, .acc, k: 0)
        add(H(-5, 4, 33), 5.5, H(-12, 14 + tilt, 34), 2.6, .acc, k: 1)
        add(H(-13, 18 + tilt, 30), 4.8, H(-13, 18 + tilt, 30.1), 4.8, .white, k: 0)
    }

    // Face frame, colours and switches for the shader
    let hc = proj(world(H(1.2, 0, 0)))
    let furC = NSColorCache.rgba(s.fur), lum = simd_dot(V3(furC.x, furC.y, furC.z), V3(0.3, 0.59, 0.11))
    out.u.headC = SIMD4(hc, R)
    out.u.headF = SIMD4(viewDir(F), 0); out.u.headL = SIMD4(viewDir(L), 0); out.u.headU = SIMD4(viewDir(U), 0)
    out.u.fur = furC; out.u.fur2 = NSColorCache.rgba(s.fur2); out.u.eye = NSColorCache.rgba(s.eye); out.u.pupil = NSColorCache.rgba(s.pupil)
    out.u.outline = NSColorCache.rgba(s.outline); out.u.inner = NSColorCache.rgba(s.inner); out.u.acc = NSColorCache.rgba(s.accessoryColor)
    let l3 = V3(furC.x, furC.y, furC.z)
    out.u.line = SIMD4(lum < 0.25 ? l3 + (V3(repeating: 1) - l3) * 0.26 : l3 * 0.72, 1)
    out.u.p1 = SIMD4(Float(s.pattern.rawValue), 3.4 * s.outlineWidth, eyes.rawValue, pose.eyeOpen)
    out.u.p2 = SIMD4(pose.mouth, spinner, s.nose ? 1 : 0, s.eyeSize)
    out.u.p3 = SIMD4(0.17 * shadow, s.pupilSize, Float(Animal.allCases.firstIndex(of: s.animal)!), 0)
    let tailCode: Float = [.classic: 0, .puff: 1, .ringed: 2, .dino: 3][tailKind] ?? 0
    let crestCode: Float = [.none: 0, .spikes: 1, .plates: 2, .frill: 3][crest] ?? 0
    out.u.p4 = SIMD4(Float(s.pattern.rawValue), tailCode, crestCode, 0)
    out.u.view.z = Float(out.prims.count); out.u.view.w = time
    // Union of every primitive's bounds: pixels outside it can be rejected in one test.
    // The ground shadow is included, otherwise a body-only box would clip the shadow away.
    if out.prims.isEmpty { out.u.bbox = SIMD4(0, 0, canvasW, canvasH) }
    else {
        var x0 = Float.greatestFiniteMagnitude, y0 = Float.greatestFiniteMagnitude, x1 = -Float.greatestFiniteMagnitude, y1 = -Float.greatestFiniteMagnitude
        for p in out.prims {
            x0 = min(x0, p.bb.x); y0 = min(y0, p.bb.y); x1 = max(x1, p.bb.z); y1 = max(y1, p.bb.w)
            let sr = max(p.a.w, p.b.w)
            x0 = min(x0, min(p.sh.x, p.sh.z) - sr); x1 = max(x1, max(p.sh.x, p.sh.z) + sr)
            y0 = min(y0, min(p.sh.y, p.sh.w) - sr); y1 = max(y1, max(p.sh.y, p.sh.w) + sr)
        }
        out.u.bbox = SIMD4(x0 - 10, y0 - 10, x1 + 10, y1 + 10)
    }
    out.head = V2(hc.x, hc.y)
    let e1 = flat(H(-4, 13, 38)), e2 = flat(H(-4, -13, 38))
    out.earTop = V2(hc.x, max(e1.y, e2.y))
    let lead = clamp01((pose.fr.x - pose.fl.x) / 12 + 0.5)
    out.paw = flat(simd_mix(pose.fl, pose.fr, V3(repeating: lead)) + V3(5, 0, -4))
    if out.wantBones {
        out.bones.append(tailBones)
        out.bones.append([flat(pose.hip), flat(simd_mix(pose.hip, pose.chest, V3(repeating: 0.5))), flat(pose.chest), flat(neckEnd), flat(pose.head)])
        out.bones.append([flat(pose.head), flat(H(-2, 9, 14)), flat(H(-4, 13, 36))]); out.bones.append([flat(pose.head), flat(H(-2, -9, 14)), flat(H(-4, -13, 36))])
    }
    return out
}

import AppKit
enum NSColorCache {
    private static var map: [String: SIMD4<Float>] = [:]
    static func rgba(_ h: String) -> SIMD4<Float> {
        if let c = map[h] { return c }
        if map.count > 400 { map.removeAll() }
        let c = NSColor(hex: h).rgba; map[h] = c; return c
    }
}
