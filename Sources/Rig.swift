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
enum Part: Float { case body = 0, neck, head, foreleg, forelow, hindleg, hindlow, paw, ear, tail, acc, white, muzzle, spike, plate, frill, horn, fin, comb, beak, wattle, plume, shell, leaf, claw, snout, hoof, birdLeg, nostril }

struct RigFrame {
    var prims: [Prim] = []
    /// How high the lower end of each primitive is above the ground, in world
    /// units, in the same order as `prims`.
    ///
    /// The ground is a plane, so this is the only honest way to ask whether a
    /// foot is touching it: on the screen the near feet are lower than the far
    /// ones. It lives beside the primitives rather than inside them, because
    /// the primitive buffer is copied straight into the shader and the two
    /// layouts have to match exactly.
    var groundHeights: [Float] = []
    /// The same primitives in world space, with the part they belong to.
    ///
    /// The screen-space primitives are what the shader draws, but a
    /// measurement of the animal's own proportions has to be made in three
    /// dimensions: the camera foreshortens the body, so a picture of an
    /// animal cannot tell how long it really is. This array is beside the
    /// primitives rather than inside them, for the same reason the ground
    /// heights are: the primitive buffer is copied straight into the shader
    /// and the two layouts have to match exactly.
    var worldPts: [(V3, V3, Float, Part)] = []
    var u = Uniforms()
    var head = V2(), earTop = V2(), paw = V2()
    var bones: [[V2]] = []
    /// Whether the bone chains need to be computed this frame.
    var wantBones = false
}

func projectGround(_ x: Float, _ y: Float) -> V2 { V2(x, y * camS) }

func buildRig(_ poseIn: Pose, style s: Style, heading: Float, eyes: EyeMode, spinner: Float, time: Float, shadow: Float = 1, bones: Bool = false, speed: Float = 0, gait: Float = 1.3, phase: Float = 0) -> RigFrame {
    var out = RigFrame()
    // The bone chains are only needed for the "Show Bones" overlay, so they are not
    // computed at all in the normal render path.
    out.wantBones = bones
    var pose = poseIn
    if s.animal == .corgi {
        pose.hip.z = max(14, pose.hip.z - 8.5)
        pose.chest.z = max(15, pose.chest.z - 8.0)
        pose.head.z = max(24, pose.head.z - 7.5)
        pose.hip.x -= 3.5; pose.chest.x += 2.5; pose.head.x += 2.0
    }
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
        out.groundHeights.append(min(wa.z, wb.z))
        out.worldPts.append((wa, wb, max(ra, rb), part))
    }

    // Torso
    let axis = simd_normalize(pose.chest - pose.hip)
    let dorsal = simd_normalize(V3(-axis.z, 0, axis.x) + V3(0, 0, 0.001))
    let hr = pose.hipR * s.chub, cr = pose.chestR * s.chub
    // Catalogue species draw their own torso from the profile, so the default
    // mammal capsule would fill in a spider's waist or a sheep's fleece.
    if s.animal.isBespoke {
        add(pose.hip, hr, pose.chest, cr, .body, k: 0, up: dorsal)
    }

    // Head frame
    let cyaw = cos(pose.headYaw), syaw = sin(pose.headYaw), cp = cos(pose.headPitch), sp = sin(pose.headPitch), cr2 = cos(pose.headRoll), sr = sin(pose.headRoll)
    let F = V3(cyaw * cp, syaw * cp, sp), L0 = V3(-syaw, cyaw, 0), U0 = simd_cross(F, L0)
    let L = L0 * cr2 + U0 * sr, U = U0 * cr2 - L0 * sr
    let hs = s.head * 1.1
    func H(_ f: Float, _ l: Float, _ u: Float) -> V3 { pose.head + (F * f + L * l + U * u) * hs }
    let neckEnd = simd_mix(pose.chest, pose.head, V3(repeating: 0.6))
    // The 50 catalogue species are built from their declarative profile instead of
    // bespoke branches, so their bodies stay in step with the shared rig.
    if !s.animal.isBespoke {
        let prof = s.animal.profile
        let bones = buildProfileBody(pose: pose, s: s, prof: prof, world: world, proj: proj, ground: ground, flat: flat,
                                    viewDir: viewDir, add: add, wantBones: out.wantBones, speed: speed, gait: gait, phase: phase)
        if out.wantBones { out.bones.append(contentsOf: bones) }
        // The face is drawn by the shader in the head's own frame, and the
        // shader needs to know how big that head really is. A catalogue
        // animal's head is scaled by its profile, so the frame has to use
        // the profile's size and not the generic one, or the eyes and the
        // muzzle of every catalogue animal are drawn at the wrong size.
        finishRig(out: &out, pose: pose, s: s, proj: proj, flat: flat, world: world, H: H, F: F, L: L, U: U,
                  R: prof.headRadiusBase * s.head * prof.headSize * 1.1,
                  viewDir: viewDir, eyes: eyes, spinner: spinner, time: time, shadow: shadow,
                  tailKind: s.resolvedTail, crest: s.resolvedCrest, neckEnd: neckEnd, tailBones: nil)
        return out
    }
    if s.animal.isBird {
        // Birds: a rooster has a short, feathered neck; a goose has a long, slim S-curved neck
        // that rises from the chest, bows back, then curves forward into the small head.
        if s.animal == .goose {
            let c = pose.chest, h = pose.head
            let pts: [(V3, Float)] = [
                (c + V3(1, 0, 2), 8.2 * hs),
                (simd_mix(c, h, V3(repeating: 0.30)) + V3(-5.5, 0, 0), 6.2 * hs),
                (simd_mix(c, h, V3(repeating: 0.58)) + V3(-4.5, 0, 0), 5.3 * hs),
                (simd_mix(c, h, V3(repeating: 0.82)) + V3(0.5, 0, 0), 4.9 * hs),
                (h + V3(-1, 0, -6) * hs, 5.2 * hs),
            ]
            for i in 1..<pts.count {
                add(pts[i - 1].0, pts[i - 1].1, pts[i].0, pts[i].1, .neck, k: 4, up: dorsal, t0: Float(i - 1) / 4, t1: Float(i) / 4)
            }
        } else {
            let c = pose.chest
            add(c + V3(0, 0, 2), cr * 0.78, simd_mix(c, pose.head, V3(repeating: 0.6)) + V3(1, 0, 0), 10.5 * hs, .neck, k: 7, up: dorsal, t0: 0, t1: 0.6)
            add(simd_mix(c, pose.head, V3(repeating: 0.6)) + V3(1, 0, 0), 10.5 * hs, pose.head + V3(-1, 0, -7) * hs, 8.5 * hs, .neck, k: 6, up: dorsal, t0: 0.6, t1: 1)
        }
    } else if s.animal.isGiraffe {
        // A giraffe's neck is a long, slightly S-curved chain of four tapering links.
        let c = pose.chest, h = pose.head
        let pts: [(V3, Float)] = [
            (c + V3(2, 0, 3), 8.0 * hs),
            (simd_mix(c, h, V3(repeating: 0.30)) + V3(-3.0, 0, 0), 6.6 * hs),
            (simd_mix(c, h, V3(repeating: 0.60)) + V3(-2.5, 0, 0), 5.6 * hs),
            (simd_mix(c, h, V3(repeating: 0.86)) + V3(1.0, 0, 0), 5.0 * hs),
            (h + V3(-1, 0, -4) * hs, 4.6 * hs),
        ]
        for i in 1..<pts.count {
            add(pts[i - 1].0, pts[i - 1].1, pts[i].0, pts[i].1, .neck, k: 5, up: dorsal, t0: Float(i - 1) / 4, t1: Float(i) / 4)
        }
    } else {
        add(pose.chest, cr * 0.92, neckEnd, 13 * hs, .neck, k: 9, up: dorsal)
    }
    let R = 19 * hs
    if s.animal.isBird {
        // Birds have proportionally smaller, rounder heads than mammals.
        if s.animal == .goose { add(H(-2, 0, 1), 10.2 * hs, H(3, 0, -1.5), 9.2 * hs, .head, k: 5, up: U) }
        else if s.animal == .penguin { add(H(-1.5, 0, 2), 14.5 * hs, H(2.5, 0, -2), 13.8 * hs, .head, k: 6, up: U) }
        else if s.animal == .owl { add(H(-1, 0, 2), 16.5 * hs, H(2.5, 0, -2), 15.8 * hs, .head, k: 7, up: U) }
        else { add(H(-1.5, 0, 1.5), 12.5 * hs, H(3, 0, -2.5), 11 * hs, .head, k: 6, up: U) }
    } else if s.animal == .dolphin {
        // Rounded dolphin melon forehead
        add(H(-2, 0, 2.5), 16.2 * hs, H(5.5, 0, 0.5), 13.0 * hs, .head, k: 7, up: U)
    } else if s.animal == .turtle {
        add(H(-1, 0, 1.5), 12.8 * hs, H(3, 0, -1.5), 11.4 * hs, .head, k: 6, up: U)
    } else if s.animal == .giraffe {
        // A giraffe's head is small and narrow, carried at the top of a very long neck.
        add(H(-1.5, 0, 1), 12.5 * hs, H(3, 0, -2), 11 * hs, .head, k: 5, up: U)
    } else if s.animal == .crab {
        // A crab's carapace is a broad, flat shield; the head merges into it.
        add(H(-3, 0, 1), 12.5 * hs, H(2, 0, -1), 11.5 * hs, .head, k: 5, up: U)
        // A crab's carapace is wider than it is tall, so the shell reads as a
        // flat shield rather than a round mammal body.
        for side in [Float(1), -1] {
            add(pose.hip + V3(0, side * 9, -1), 8.5 * s.chub, pose.chest + V3(1, side * 10, -1), 8.8 * s.chub, .body, k: 4, up: dorsal)
        }
    } else if s.animal == .frog {
        // A frog has a wide, flat, wedge-shaped head with bulging eyes on top.
        add(H(-3, 0, 0.5), 14 * hs, H(4, 0, -2.5), 11.5 * hs, .head, k: 6, up: U)
    } else if s.animal == .squirrel {
        add(H(-1.5, 0, 1.5), 13.5 * hs, H(3, 0, -2), 12.2 * hs, .head, k: 6, up: U)
    } else if s.animal == .pig {
        // A pig's head is a rounded wedge with a big flat snout disc at the front.
        add(H(-1.5, 0, 1.5), 14.5 * hs, H(3.5, 0, -2.5), 12.5 * hs, .head, k: 6, up: U)
    } else if s.animal == .hedgehog {
        // A hedgehog's face tapers to a fine pointy snout.
        add(H(-1.5, 0, 1.5), 13 * hs, H(3, 0, -2.5), 11.5 * hs, .head, k: 6, up: U)
    } else if s.animal == .shark {
        add(H(-2, 0, 1.5), 16.5 * hs, H(4, 0, -2.5), 13.5 * hs, .head, k: 7, up: U)
    } else if s.animal == .seal {
        add(H(-1.5, 0, 1.5), 16.8 * hs, H(2.5, 0, -2.5), 15.2 * hs, .head, k: 7, up: U)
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
    if s.animal == .giraffe {
        // A long, tapering muzzle with a dark nose bridge.
        add(H(7, 0, -3.5), 8.5 * hs, H(20, 0, -5.5), 5.0 * hs, .muzzle, k: 3.5, up: U)
    }
    if s.animal == .pig {
        // The famous flat pink snout disc.
        //
        // A pig's snout is a flat round plate on the end of its face, not a
        // ball. Drawn as one fat capsule it swallowed the nostrils and read
        // as a snout of a dog, so it is built from a fan of narrow bars
        // side by side, each of them a little shorter than the one beside
        // it, which together make a flat oval.
        let bars: [(Float, Float, Float)] = [
            (-8.5, 1.9, 14.0), (-4.5, 2.5, 15.5), (0, 2.8, 16.2), (4.5, 2.5, 15.5), (8.5, 1.9, 14.0)
        ]
        for (y, r, xEnd) in bars {
            add(H(11.5, y, -4.6), r * hs, H(xEnd, y, -5.0), r * 0.9 * hs, .snout, k: 2.2, up: U)
        }
        // The two nostrils are dark slits in the middle of the pink disc.
        // They are their own part, so they can be their own colour, and
        // they stand a little proud of the disc so they are not buried in
        // it.
        for side in [Float(1), -1] {
            add(H(17.4, side * 2.6, -4.2), 1.5 * hs, H(18.2, side * 2.6, -4.6), 1.2 * hs, .nostril, k: 0.9, up: U)
        }
    }
    if s.animal == .crab {
        // Two big pincers held in front of the face, each a two-segment claw.
        for side in [Float(1), -1] {
            let base = H(8, side * 10, -5)
            let knuckle = base + V3(6, side * 4, 3)
            add(base, 6.2 * hs, knuckle, 5.2 * hs, .claw, k: 2.2, up: U)
            add(knuckle, 5.2 * hs, knuckle + V3(9, side * 3.0, 3.5), 3.0 * hs, .claw, k: 1.8, up: U)
            add(knuckle + V3(9, side * 3.0, 3.5), 3.0 * hs, knuckle + V3(14, side * 2.4, 8.0), 1.0 * hs, .claw, k: 1.3, up: U)
        }
    }
    if s.animal == .frog {
        // A wide mouth line and two bulging eye bumps on top of the head.
        add(H(9, 0, -3.0), 6.0 * hs, H(17, 0, -4.5), 4.6 * hs, .muzzle, k: 2.5, up: U)
        for side in [Float(1), -1] {
            add(H(-1, side * 8.5, 8.5), 5.4 * hs, H(-1, side * 9.5, 9.0), 5.2 * hs, .acc, k: 1.5, up: U)
        }
    }
    if s.animal == .squirrel {
        // A short, blunt muzzle.
        add(H(7.5, 0, -4.5), 7.0 * hs, H(14.5, 0, -5.5), 5.0 * hs, .muzzle, k: 3.0, up: U)
    }
    if s.animal == .hedgehog {
        // A fine pointed snout.
        add(H(8, 0, -4.0), 5.2 * hs, H(18, 0, -5.0), 1.6 * hs, .muzzle, k: 2.0, up: U)
    }
    if s.animal == .shark {
        // Sleek pointed shark snout extending forward from the head.
        add(H(6, 0, -2.0), 11.2 * hs, H(23.5, 0, -4.8), 3.4 * hs, .muzzle, k: 3.5, up: U)
    }
    if s.animal == .seal {
        // Plump, rounded white seal muzzle with soft whisker-pad cheeks.
        add(H(7.5, 0, -5.5), 8.0 * hs, H(14.5, 0, -6.5), 6.0 * hs, .muzzle, k: 3.0, up: U)
        for side in [Float(1), -1] {
            add(H(8.5, side * 3.8, -6.5), 5.2 * hs, H(12.5, side * 4.5, -7.2), 4.6 * hs, .muzzle, k: 2.5, up: U)
        }
    }
    if s.animal == .capybara {
        // Iconic boxy/long chill capybara snout + a tangerine with a tiny green leaf on its head!
        add(H(6.5, 0, -2.5), 12.2 * hs, H(20.0, 0, -4.5), 9.4 * hs, .muzzle, k: 4.5, up: U)
        let orange = H(-1.0, 0, 19.2)
        add(orange, 6.2 * hs, orange + U * 0.9 * hs, 6.0 * hs, .acc, k: 0.8, up: U)
        add(orange + U * 5.8 * hs, 1.4 * hs, orange + U * 8.4 * hs + L * 4.4 * hs, 1.8 * hs, .leaf, k: 0.6, up: U)
    }
    if s.animal == .corgi {
        add(H(7.5, 0, -5.5), 9.5 * hs, H(19.0, 0, -6.8), 5.2 * hs, .muzzle, k: 4.0, up: U)
    }
    if s.animal == .dolphin {
        // Slender smiling bottlenose dolphin rostrum jutting cleanly below the melon forehead.
        add(H(9.5, 0, -4.8), 5.5 * hs, H(29.0, 0, -6.2), 2.3 * hs, .muzzle, k: 2.2, up: U)
    }
    if s.animal == .giraffe {
        // Two ossicones: the little knobbed horns on top of a giraffe's skull.
        for side in [Float(1), -1] {
            add(H(-1, side * 4.5, 12), 2.6 * hs, H(-2, side * 5.5, 21), 1.6 * hs, .horn, k: 1.0, up: F)
            add(H(-2, side * 5.5, 21), 2.4 * hs, H(-2.5, side * 5.5, 23.5), 2.2 * hs, .horn, k: 1.2, up: F)
        }
    }
    if s.animal == .penguin {
        // Neat pointed orange penguin beak.
        add(H(9.5, 0, -2.2), 4.6 * hs, H(22.0, 0, -5.5), 0.9 * hs, .beak, k: 1.2, up: U)
    }
    if s.animal == .owl {
        // Small sharp yellow owl beak tucked neatly between the big golden eyes.
        add(H(11.0, 0, -2.5), 3.4 * hs, H(17.5, 0, -6.8), 0.7 * hs, .beak, k: 1.0, up: U)
        // Two perky owl ear tufts (plumicorns)
        for side in [Float(1), -1] {
            add(H(-1, side * 11.5, 11.5), 4.2 * hs, H(-3, side * 15.5, 20.5 * s.ears), 1.4 * hs, .plume, k: 1.8, up: F)
        }
    }
    if s.animal == .rooster {
        // Short, pointed yellow beak: a cone from the face to a sharp tip.
        add(H(7.5, 0, -2.2), 4.2 * hs, H(20.5, 0, -6.2), 0.55 * hs, .beak, k: 1.2, up: U)
        // Comb: four serrated lobes whose roots sit inside the crown and whose tips rise well above it.
        let lobes: [(Float, Float, Float)] = [(-8.0, 9.0, 3.2), (-2.8, 13.0, 3.8), (2.6, 12.2, 3.7), (7.4, 8.6, 3.1)]
        for (fx, hgt, rad) in lobes {
            let base = H(fx, 0, 7.2)
            add(base, rad * hs, base + U * hgt * hs - F * 0.8 * hs, rad * 0.38 * hs, .comb, k: 1.1, up: L)
        }
        // Wattles: two red lobes hanging symmetrically under the beak.
        for side in [Float(1), -1] {
            add(H(10.2, side * 1.6, -7.2), 2.8 * hs, H(9.4, side * 2.0, -15.5), 2.3 * hs, .wattle, k: 1.0, up: U)
        }
    } else if s.animal == .goose {
        // Broad, flat orange goose bill, slightly wider toward the tip, plus a small basal knob.
        add(H(6.0, 0, -3.6), 3.0 * hs, H(21.5, 0, -4.8), 2.4 * hs, .beak, k: 1.2, up: U)
        add(H(6.5, 3.6 * hs, -3.6), 2.2 * hs, H(21.0, 4.4 * hs, -4.8), 1.8 * hs, .beak, k: 1.6, up: U)
        add(H(6.5, -3.6 * hs, -3.6), 2.2 * hs, H(21.0, -4.4 * hs, -4.8), 1.8 * hs, .beak, k: 1.6, up: U)
        add(H(5.2, 0, 0.6), 3.2 * hs, H(8.0, 0, 3.4), 2.6 * hs, .beak, k: 1.6, up: U)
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
        case .capybara:
            // Small rounded ears set back high on the chill capybara head
            add(H(-4.5, side * 11.5, 11.5), 5.0 * e, H(-6.5 - 3 * back, side * 13.5, 14.8), 4.4 * e, .ear, k: 2, up: F, side: side)
        case .corgi:
            // Iconic huge upright triangular corgi ears!
            let tall = (29 - 6 * back) * e * (1 - pose.tuck * 0.45)
            let mid = H(-2.5 - 4 * back, side * (12.5 + 2 * back), 9 + tall * 0.52)
            let tip = H(-4.5 - 10 * back, side * (16.5 + 5 * back), 9 + tall)
            add(H(-2, side * 9.5, 7), 11.5, mid, 7.6, .ear, k: 5, up: F, t0: 0, t1: 0.5, side: side)
            add(mid, 7.6, tip, 1.8 + pose.tuck * 2.5, .ear, k: 4, up: F, t0: 0.5, t1: 1, side: side)
        case .crab:
            // A crab has stalked eyes instead of ears; the eye stalks are drawn as thin legs.
            break
        case .frog:
            // Frogs have no ears at all: their tympanum sits flush on the head.
            break
        case .squirrel:
            // Tall, rounded squirrel ears with a slight tuft.
            add(H(-2, side * 9.5, 10), 6.5 * e, H(-3 - 3 * back, side * 11.5, 19), 5.4 * e, .ear, k: 2, up: F, side: side)
        case .pig:
            // Floppy triangular pig ears.
            add(H(-2, side * 11, 9), 6.0 * e, H(-5 - 4 * back, side * 16.5, -4), 4.4 * e, .ear, k: 2.2, up: F, side: side)
        case .hedgehog:
            // Tiny round hedgehog ears, mostly hidden by the spines.
            add(H(-2, side * 10, 9), 4.0 * e, H(-3 - 2 * back, side * 11.5, 12), 3.4 * e, .ear, k: 2, up: F, side: side)
        case .giraffe:
            // Small, leaf-shaped giraffe ears set high on the skull.
            add(H(-3, side * 8.5, 9), 4.6 * e, H(-5 - 3 * back, side * 10.5, 14), 3.6 * e, .ear, k: 2, up: F, side: side)
        case .shark, .seal, .dolphin, .turtle, .rooster, .goose, .penguin, .owl:
            break                                   // marine animals and birds have no external ears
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
    if s.animal.isCrab {
        // Eight jointed legs fan out sideways from the carapace, plus two eyestalks.
        // The legs are drawn from the body rather than from the pose, so they
        // step themselves: each one gives back the distance the body covers
        // while it is planted, so it stays over the ground.
        let drift: Float = speed > 0 ? speed / max(0.2, gait) : 0
        for i in 0..<8 {
            let side: Float = i < 4 ? 1 : -1
            let k = Float(i % 4)
            let root = pose.hip + V3(8 - k * 5.0, side * (hr * 0.78), 0 + k * 0.8)
            let knee = root + V3(8 - k * 6.2, side * (20 + k * 3.6), 6)
            // The crab scuttles sideways, so the legs give back sideways travel.
            let back = drift * frac(phase + k * 0.22 + (side > 0 ? 0 : 0.12))
            // Fan the legs around the shell, forward and back as well as out,
            // so they stay separate instead of collapsing into one rear spike.
            let foot = root + V3(14 - k * 12.5, side * (40 + k * 6.8) - back, 1)
            add(root, 4.6, knee, 3.2, .foreleg, k: 1.5, t1: 0.5)
            add(knee, 3.2, foot, 1.7, .forelow, k: 1.3, t0: 0.5)
            if out.wantBones { out.bones.append([flat(root), flat(knee), flat(foot)]) }
        }
        // Two long eyestalks rising from the front of the carapace.
        for side in [Float(1), -1] {
            let base = pose.chest + V3(8, side * 4.5, 3)
            add(base, 1.8, base + V3(3, side * 2.0, 12), 2.6, .claw, k: 1.5, up: U)
        }
    } else if s.animal.isFrog {
        // A frog's hind legs are enormous folded haunches; the front pair is small.
        for (side, paw) in [(Float(1), pose.fl), (Float(-1), pose.fr)] {
            let root = pose.chest + V3(2, side * 5, -4)
            let knee = V3(root.x - 6, root.y + side * 5, 6)
            add(root, 4.4, knee, 3.4, .foreleg, k: 3, t1: 0.5)
            add(knee, 3.4, paw, 2.8, .forelow, k: 2, t0: 0.5)
            add(paw, 3.4, paw + V3(5, 0, -1), 3.0, .paw, k: 1.5)
        }
        for (side, paw) in [(Float(1), pose.hl), (Float(-1), pose.hr)] {
            // A frog's thigh bulges far out sideways, which is its most recognisable shape.
            let root = pose.hip + V3(3, side * 6, -2)
            let thigh = V3(root.x - 1, root.y + side * 15, 15)
            let knee = V3(root.x - 7, root.y + side * 13, 8)
            let shin = V3(paw.x - 3, paw.y + side * 3, 5)
            add(root, 9.5, thigh, 8.0, .hindleg, k: 4, t1: 0.4)
            add(thigh, 8.0, knee, 5.4, .hindleg, k: 3, t0: 0.4, t1: 0.75)
            add(knee, 5.4, shin, 3.6, .hindlow, k: 2.5, t0: 0.75)
            add(shin, 4.0, paw + V3(8, 0, -1), 3.0, .paw, k: 1.5)
            if out.wantBones { out.bones.append([flat(root), flat(thigh), flat(knee), flat(shin), flat(paw)]) }
        }
    } else if s.animal.isSquirrel {
        // A squirrel sits up on its haunches; the front paws are held close to the chest.
        for (side, paw) in [(Float(1), pose.fl), (Float(-1), pose.fr)] {
            let root = pose.chest + V3(1, side * 5.5, -3)
            let elbow = V3(root.x + 4, root.y + side * 3.5, -8)
            add(root, 3.6, elbow, 3.0, .foreleg, k: 2.5, t1: 0.5)
            add(elbow, 3.0, paw, 2.6, .forelow, k: 2, t0: 0.5)
            add(paw, 3.0, paw + V3(4, 0, -1), 2.6, .paw, k: 1.5)
        }
        for (side, paw) in [(Float(1), pose.hl), (Float(-1), pose.hr)] {
            let root = pose.hip + V3(0, side * 6, -3)
            let knee = V3(root.x - 4, root.y + side * 4.5, 9)
            add(root, 7.2, knee, 5.4, .hindleg, k: 3.5, t1: 0.5)
            add(knee, 5.4, paw, 3.6, .hindlow, k: 2.5, t0: 0.5)
            add(paw, 4.4, paw + V3(6, 0, -1), 3.4, .paw, k: 1.5)
            if out.wantBones { out.bones.append([flat(root), flat(knee), flat(paw)]) }
        }
    } else if s.animal.isGiraffe {
        // A giraffe has four very long, very thin legs ending in small hooves.
        for (side, paw) in [(Float(1), pose.fl), (Float(-1), pose.fr)] {
            let root = pose.chest + V3(0, side * 6, -3)
            let knee = V3(root.x + 2, root.y + side * 2, -2)
            add(root, 3.4, knee, 2.4, .foreleg, k: 2, t1: 0.5)
            add(knee, 2.4, paw, 1.8, .forelow, k: 1.5, t0: 0.5)
            add(paw, 2.4, paw + V3(3, 0, 0), 2.2, .hoof, k: 1.2)
        }
        for (side, paw) in [(Float(1), pose.hl), (Float(-1), pose.hr)] {
            let root = pose.hip + V3(-1, side * 6, -3)
            let knee = V3(root.x - 2, root.y + side * 2, -2)
            add(root, 3.6, knee, 2.6, .hindleg, k: 2, t1: 0.5)
            add(knee, 2.6, paw, 2.0, .hindlow, k: 1.5, t0: 0.5)
            add(paw, 2.6, paw + V3(-3, 0, 0), 2.4, .hoof, k: 1.2)
        }
    } else if s.animal.isBird {
        // Two slender bird legs only, coloured like the beak (orange / yellow), with toes or a webbed foot.
        for (side, paw) in [(Float(1), pose.hl), (Float(-1), pose.hr)] {
            let root = pose.hip + V3(2, side * 5.5, -6)
            let ankle = V3(paw.x - 1, paw.y, paw.z + 3.5)
            add(root, 3.6, ankle, 2.3, .beak, k: 2)
            add(ankle, 2.3, V3(paw.x, paw.y, max(paw.z, 1.6)), 2.0, .beak, k: 1.5)
            let fx = paw.x, fy = paw.y, fz: Float = 1.4
            if s.animal == .goose || s.animal == .penguin {
                // Webbed foot: three toes joined by a flat web.
                add(V3(fx - 1, fy, fz), 3.2, V3(fx + 9, fy, fz - 0.4), 4.6, .beak, k: 2)
                for t in [Float(-1), 0, 1] { add(V3(fx + 1, fy, fz), 1.3, V3(fx + 10, fy + t * 4.2, fz - 0.5), 0.9, .beak, k: 1) }
            } else {
                for t in [Float(-1), 0, 1] { add(V3(fx, fy, fz), 1.5, V3(fx + 8.5, fy + t * 3.6, fz - 0.4), 0.8, .beak, k: 1) }
                add(V3(fx, fy, fz), 1.3, V3(fx - 4.5, fy, fz - 0.2), 0.7, .beak, k: 1)   // back toe
            }
            if out.wantBones { out.bones.append([flat(root), flat(ankle), flat(paw)]) }
        }
    } else if !s.animal.isOcean {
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

    if s.animal == .giraffe {
        // A long, tapering muzzle with a dark nose bridge.
        add(H(7, 0, -3.5), 8.5 * hs, H(20, 0, -5.5), 5.0 * hs, .muzzle, k: 3.5, up: U)
    }
    if s.animal == .pig {
        // The famous flat pink snout disc.
        //
        // A pig's snout is a flat round plate on the end of its face, not a
        // ball. Drawn as one fat capsule it swallowed the nostrils and read
        // as a snout of a dog, so it is built from a fan of narrow bars
        // side by side, each of them a little shorter than the one beside
        // it, which together make a flat oval.
        let bars: [(Float, Float, Float)] = [
            (-8.5, 1.9, 14.0), (-4.5, 2.5, 15.5), (0, 2.8, 16.2), (4.5, 2.5, 15.5), (8.5, 1.9, 14.0)
        ]
        for (y, r, xEnd) in bars {
            add(H(11.5, y, -4.6), r * hs, H(xEnd, y, -5.0), r * 0.9 * hs, .snout, k: 2.2, up: U)
        }
        // The two nostrils are dark slits in the middle of the pink disc.
        // They are their own part, so they can be their own colour, and
        // they stand a little proud of the disc so they are not buried in
        // it.
        for side in [Float(1), -1] {
            add(H(17.4, side * 2.6, -4.2), 1.5 * hs, H(18.2, side * 2.6, -4.6), 1.2 * hs, .nostril, k: 0.9, up: U)
        }
    }
    if s.animal == .crab {
        // Two big pincers held in front of the face, each a two-segment claw.
        for side in [Float(1), -1] {
            let base = H(8, side * 10, -5)
            let knuckle = base + V3(6, side * 4, 3)
            add(base, 6.2 * hs, knuckle, 5.2 * hs, .claw, k: 2.2, up: U)
            add(knuckle, 5.2 * hs, knuckle + V3(9, side * 3.0, 3.5), 3.0 * hs, .claw, k: 1.8, up: U)
            add(knuckle + V3(9, side * 3.0, 3.5), 3.0 * hs, knuckle + V3(14, side * 2.4, 8.0), 1.0 * hs, .claw, k: 1.3, up: U)
        }
    }
    if s.animal == .frog {
        // A wide mouth line and two bulging eye bumps on top of the head.
        add(H(9, 0, -3.0), 6.0 * hs, H(17, 0, -4.5), 4.6 * hs, .muzzle, k: 2.5, up: U)
        for side in [Float(1), -1] {
            add(H(-1, side * 8.5, 8.5), 5.4 * hs, H(-1, side * 9.5, 9.0), 5.2 * hs, .acc, k: 1.5, up: U)
        }
    }
    if s.animal == .squirrel {
        // A short, blunt muzzle.
        add(H(7.5, 0, -4.5), 7.0 * hs, H(14.5, 0, -5.5), 5.0 * hs, .muzzle, k: 3.0, up: U)
    }
    if s.animal == .hedgehog {
        // A fine pointed snout.
        add(H(8, 0, -4.0), 5.2 * hs, H(18, 0, -5.0), 1.6 * hs, .muzzle, k: 2.0, up: U)
    }
    if s.animal == .shark {
        // Wide swept-back triangular pectoral fins + small lower pelvic fins.
        let swing = sin(time * 3.8) * 2.4
        for side in [Float(1), -1] {
            let flap = side > 0 ? pose.fl.z : pose.fr.z
            let root = pose.chest + V3(3, side * (cr * 0.68), -6)
            let mid = pose.chest + V3(-5, side * (cr * 0.95 + 11 * e), -11 + flap * 0.5)
            let tip = pose.chest + V3(-16, side * (cr * 0.95 + 20 * e + swing * side), -13 + flap * 0.9)
            add(root, 6.8 * e, mid, 4.6 * e, .fin, k: 3.0, up: V3(0, 0, 1))
            add(mid, 4.6 * e, tip, 1.5 * e, .fin, k: 2.0, up: V3(0, 0, 1))
            add(root + V3(-7, 0, -1), 4.5 * e, mid, 3.6 * e, .fin, k: 2.5, up: V3(0, 0, 1))
            let pv = pose.hip + V3(2, side * (hr * 0.55), -7)
            add(pv, 4.2, pv + V3(-9, side * 7, -5), 1.4, .fin, k: 2.0, up: V3(0, 0, 1))
        }
    }

    if s.animal == .dolphin {
        // Curved sleek dolphin pectoral flippers
        let swing = sin(time * 3.8) * 2.2
        for side in [Float(1), -1] {
            let root = pose.chest + V3(3, side * (cr * 0.68), -6)
            let mid = pose.chest + V3(-4, side * (cr * 0.90 + 10 * e), -11)
            let tip = pose.chest + V3(-14, side * (cr * 0.90 + 17 * e + swing * side), -13)
            add(root, 5.8 * e, mid, 4.0 * e, .fin, k: 2.8, up: V3(0, 0, 1))
            add(mid, 4.0 * e, tip, 1.4 * e, .fin, k: 1.8, up: V3(0, 0, 1))
        }
    }

    if s.animal == .turtle {
        // Large domed emerald-green carapace shell riding over the torso
        let shBack = pose.hip + V3(-4.5, 0, 5.0)
        let shFront = pose.chest + V3(-3.5, 0, 5.5)
        add(shBack, 19.0 * s.chub, shFront, 19.5 * s.chub, .shell, k: 4.5, up: dorsal)
        for side in [Float(1), -1] {
            add(shBack + V3(2, side * 9.0 * s.chub, -3.5), 11.0 * s.chub, shFront + V3(-1, side * 9.0 * s.chub, -3.5), 11.0 * s.chub, .shell, k: 4.0, up: dorsal)
        }
        // Wide flat paddle-shaped front flippers that row while moving
        for (side, paw) in [(Float(1), pose.fl), (Float(-1), pose.fr)] {
            let root = pose.chest + V3(5, side * (cr * 0.72), -4)
            let fwd = (paw.x - 12) * 0.85
            let lift = max(0, paw.z - 4) * 0.7
            let mid = pose.chest + V3(2 + fwd, side * (cr * 0.95 + 13 * e), -7 + lift * 0.6)
            let tip = pose.chest + V3(-8 + fwd * 1.1, side * (cr * 0.95 + 23 * e), -9 + lift)
            add(root, 6.2 * e, mid, 5.4 * e, .fin, k: 3.0, up: V3(0, 0, 1))
            add(mid, 5.4 * e, tip, 2.4 * e, .fin, k: 2.0, up: V3(0, 0, 1))
            if out.wantBones { out.bones.append([flat(root), flat(mid), flat(tip)]) }
        }
        // Small trailing hind flippers
        for (side, paw) in [(Float(1), pose.hl), (Float(-1), pose.hr)] {
            let root = pose.hip + V3(-3, side * (hr * 0.68), -5)
            let fwd = (paw.x + 14) * 0.5
            let tip = pose.hip + V3(-14 + fwd, side * (hr * 0.85 + 9), -7)
            add(root, 4.8, tip, 2.6, .fin, k: 2.5, up: V3(0, 0, 1))
        }
    }

    if s.animal == .seal {
        // Pair of flat, paddle-like front flippers that row while walking and wave on paw clicks.
        for (side, paw) in [(Float(1), pose.fl), (Float(-1), pose.fr)] {
            let root = pose.chest + V3(2, side * (cr * 0.72), -6)
            let lift = max(0, paw.z - 4) * 0.9
            let fwd = (paw.x - 10) * 0.7
            let mid = pose.chest + V3(-2 + fwd, side * (cr * 0.85 + 9 * e), -10 + lift * 0.7)
            let tip = pose.chest + V3(-9 + fwd * 1.1, side * (cr * 0.85 + 16 * e), -12 + lift * 1.1)
            add(root, 6.2 * e, mid, 5.2 * e, .fin, k: 3.5, up: V3(0, 0, 1))
            add(mid, 5.2 * e, tip, 3.0 * e, .fin, k: 2.5, up: V3(0, 0, 1))
            if out.wantBones { out.bones.append([flat(root), flat(mid), flat(tip)]) }
        }
    }

    if s.animal.isBird {
        let flap = (pose.fl.z + pose.fr.z) * 0.45
        for side in [Float(1), -1] {
            if s.animal == .giraffe {
        // Two ossicones: the little knobbed horns on top of a giraffe's skull.
        for side in [Float(1), -1] {
            add(H(-1, side * 4.5, 12), 2.6 * hs, H(-2, side * 5.5, 21), 1.6 * hs, .horn, k: 1.0, up: F)
            add(H(-2, side * 5.5, 21), 2.4 * hs, H(-2.5, side * 5.5, 23.5), 2.2 * hs, .horn, k: 1.2, up: F)
        }
    }
    if s.animal == .penguin {
                // Sleek black penguin flipper-wings hanging neatly at the sides
                let shoulder = pose.chest + V3(0, side * (cr * 0.78), 2)
                let mid = simd_mix(pose.chest, pose.hip, V3(repeating: 0.55)) + V3(1, side * (hr * 0.96 + flap * 0.7), 0 + flap)
                let tip = pose.hip + V3(-1, side * (hr * 0.85 + flap * 1.2), -7 + flap * 1.5)
                add(shoulder, 5.8, mid, 4.6, .fin, k: 2.5, up: V3(0, side, 0), t0: 0, t1: 0.55, side: side)
                add(mid, 4.6, tip, 2.0, .fin, k: 2.0, up: V3(0, side, 0), t0: 0.55, t1: 1, side: side)
            } else {
                let wingPart: Part = s.animal == .owl ? .plume : .body
                let shoulder = pose.chest + V3(-1, side * (cr * 0.72), 3)
                let mid = simd_mix(pose.chest, pose.hip, V3(repeating: 0.55)) + V3(0, side * (hr * 0.86), 1 + flap)
                let tip = pose.hip + V3(-9, side * (hr * 0.62), -1 + flap * 1.4)
                add(shoulder, 7.2, mid, 6.0, wingPart, k: 4, up: V3(0, side, 0), t0: 0, t1: 0.55, side: side)
                add(mid, 6.0, tip, 2.4, wingPart, k: 2.5, up: V3(0, side, 0), t0: 0.55, t1: 1, side: side)
            }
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
    } else if s.animal == .shark {
        // Iconic asymmetric crescent shark tail: taller swept upper lobe, shorter lower lobe, crisp fork.
        let base = pose.hip + V3(-hr * 0.65, 0, 1)
        let sway = sin(time * 4.6) * 5.8
        let len = 30 * s.tail
        let spread = 26 * s.tail
        let ped = base + V3(-15, sway * 0.55, 0.5)
        add(base, 11.5 * s.chub, ped, 4.6 * s.chub, .tail, k: 4)
        let uMid = ped + V3(-len * 0.55, sway * 1.15, spread * 0.68)
        let uTip = ped + V3(-len * 1.18, sway * 1.65, spread * 1.22)
        add(ped, 4.8 * s.chub, uMid, 3.6, .fin, k: 2.0, up: V3(0, 0, 1))
        add(uMid, 3.6, uTip, 1.0, .fin, k: 1.5, up: V3(0, 0, 1))
        let lMid = ped + V3(-len * 0.48, sway * 1.05, -spread * 0.48)
        let lTip = ped + V3(-len * 0.88, sway * 1.4, -spread * 0.85)
        add(ped, 4.4 * s.chub, lMid, 3.2, .fin, k: 2.0, up: V3(0, 0, 1))
        add(lMid, 3.2, lTip, 1.0, .fin, k: 1.5, up: V3(0, 0, 1))
        tailPts.append((uTip, 1.0, 1))
        tailBones.append(flat(ped)); tailBones.append(flat(uTip))
    } else if s.animal == .dolphin {
        // Horizontal crescent dolphin flukes (spread LEFT-RIGHT in Y, distinct from shark's vertical tail!)
        let base = pose.hip + V3(-hr * 0.65, 0, 1)
        let bob = sin(time * 5.0) * 5.5
        let len = 24 * s.tail
        let spread = 24 * s.tail
        let ped = base + V3(-16, 0, bob * 0.45)
        add(base, 11.0 * s.chub, ped, 4.4 * s.chub, .tail, k: 4)
        for side in [Float(1), -1] {
            let mid = ped + V3(-len * 0.45, side * spread * 0.55, bob * 0.85)
            let tip = ped + V3(-len, side * spread, bob * 1.2)
            add(ped, 4.5, mid, 3.8, .fin, k: 2.2, up: V3(0, 0, 1))
            add(mid, 3.8, tip, 1.2, .fin, k: 1.5, up: V3(0, 0, 1))
        }
        tailBones.append(flat(ped)); tailBones.append(flat(ped + V3(-len, 0, bob)))
    } else if s.animal == .turtle {
        let base = pose.hip + V3(-hr * 0.85, 0, -2)
        add(base, 4.2, base + V3(-9 * s.tail, 0, -2), 1.4, .tail, k: 2)
        tailBones.append(flat(base + V3(-9 * s.tail, 0, -2)))
    } else if s.animal == .seal {
        // Tapered rear body ending in two flat, tucked horizontal hind flippers with a cute V-notch.
        let base = pose.hip + V3(-hr * 0.55, 0, -2)
        let wag = sin(time * 3.0) * 2.5 + pose.tailSide * 8
        let ped = base + V3(-12, wag * 0.5, -2)
        add(base, 12.0 * s.chub, ped, 6.2 * s.chub, .body, k: 5)
        let len = 18 * s.tail
        for side in [Float(1), -1] {
            let mid = ped + V3(-len * 0.52, side * 5.2 + wag, -1.5)
            let tip = ped + V3(-len, side * 9.5 + wag * 1.2, -2.5)
            add(ped, 4.6, mid, 4.2, .fin, k: 2.0, up: V3(0, 0, 1))
            add(mid, 4.2, tip, 2.4, .fin, k: 1.8, up: V3(0, 0, 1))
        }
        tailBones.append(flat(ped)); tailBones.append(flat(ped + V3(-len, wag, -2)))
    } else if s.animal.isCrab {
        // A crab has no tail: the body ends in a tiny tucked abdomen nub.
        let base = pose.hip + V3(-hr * 0.80, 0, -1)
        add(base, 5.0 * s.chub, base + V3(-5, 0, -2), 3.2 * s.chub, .body, k: 3)
        tailBones.append(flat(base + V3(-5, 0, -2)))
    } else if s.animal == .pig {
        // A tightly curled pig tail: a small spiral of three links.
        let base = pose.hip + V3(-hr * 0.82, 0, 2)
        var q = base
        for i in 0..<3 {
            let a = Float(i) * 1.9
            let r = 3.4 - Float(i) * 0.7
            let nq = base + V3(-2.5 - Float(i) * 1.4, sin(a) * r * 0.9, 4 + cos(a) * r)
            add(q, 2.4 - Float(i) * 0.4, nq, 2.0 - Float(i) * 0.4, .tail, k: 1.2)
            q = nq
        }
        tailBones.append(flat(q))
    } else if s.animal.isCrab {
        // A crab has no tail: the body ends in a tiny tucked abdomen nub.
        let base = pose.hip + V3(-hr * 0.80, 0, -1)
        add(base, 5.0 * s.chub, base + V3(-5, 0, -2), 3.2 * s.chub, .body, k: 3)
        tailBones.append(flat(base + V3(-5, 0, -2)))
    } else if s.animal == .pig {
        // A tightly curled pig tail: a small spiral of three links.
        let base = pose.hip + V3(-hr * 0.82, 0, 2)
        var q = base
        for i in 0..<3 {
            let a = Float(i) * 1.9
            let r = 3.4 - Float(i) * 0.7
            let nq = base + V3(-2.5 - Float(i) * 1.4, sin(a) * r * 0.9, 4 + cos(a) * r)
            add(q, 2.4 - Float(i) * 0.4, nq, 2.0 - Float(i) * 0.4, .tail, k: 1.2)
            q = nq
        }
        tailBones.append(flat(q))
    } else if s.animal.isBird {
        let base = pose.hip + V3(-hr * 0.75, 0, 2)
        let sway = sin(time * 3.0) * 1.2
        if s.animal == .rooster {
            // Layered sickle tail: feathers sweep up and back, arch over, then droop forward.
            add(base, 6.2 * s.chub, base + V3(-7, 0, 4), 4.2 * s.chub, .plume, k: 2.5)
            let feathers: [(Float, Float, Float, Float)] = [
                (0, 22, 42, 30), (3.2, 20, 36, 26), (-3.2, 20, 36, 26), (6.2, 17, 28, 20), (-6.2, 17, 28, 20)
            ]
            for f in feathers {
                let sy = f.0, back = f.1, up = f.2, droop = f.3
                let root = base + V3(-2, sy * 0.25, 1)
                let mid = base + V3(-back * 0.85, sy * 0.7 + sway, up * 0.55)
                let crestP = base + V3(-back * 1.05, sy + sway, up)
                let tip = base + V3(-back * 1.35, sy * 1.2 + sway, up - droop)
                add(root, 2.1, mid, 1.9, .plume, k: 0.8, up: V3(0, 0, 1))
                add(mid, 1.9, crestP, 1.5, .plume, k: 0.7, up: V3(0, 0, 1))
                add(crestP, 1.5, tip, 0.55, .plume, k: 0.6, up: V3(0, 0, 1))
            }
        } else if s.animal == .penguin {
            // Cute stubby black penguin tail
            add(base + V3(2, 0, -3), 5.5, base + V3(-9, 0, -5), 2.2, .fin, k: 2.5)
        } else if s.animal == .owl {
            // Compact rounded owl tail feathers
            for f in [Float(-1), 0, 1] {
                add(base + V3(-1, f * 2.5, -2), 3.8, base + V3(-12, f * 5.0, -5), 2.0, .plume, k: 2.0, up: V3(0, 0, 1))
            }
        } else {
            // Goose: short, slightly upturned tail.
            add(base, 6.5 * s.chub, base + V3(-9, 0, 3), 4.5 * s.chub, .plume, k: 3)
            for f in [Float(-1), -0.5, 0, 0.5, 1] {
                add(base + V3(-6, 0, 2), 3.4, base + V3(-17 + abs(f) * 2, f * 6.5, 7 + (1 - abs(f)) * 1.5), 1.6, .plume, k: 2, up: V3(0, 0, 1))
            }
        }
        tailBones.append(flat(base + V3(-16, 0, 6)))
    } else {
        let dino = tailKind == .dino
        let n = 18, seg = 60 * s.tail * (dino ? 1.12 : 1) * (1 - pose.tuck * 0.55) / Float(n)
        let squirrel = s.animal.isSquirrel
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
                // A squirrel's tail is one huge plume: it stays thick from the base to the tip.
                if squirrel { return (11.5 - 4.2 * t) * max(s.fluff, 2.2) * 0.62 + (t == 0 ? 0.8 : 0) }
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

    // Dorsal fin: a soft triangular sail on fish, or a tall swept-back triangular fin on sharks.
    if s.animal.isFish {
        let base = simd_mix(pose.hip, pose.chest, V3(repeating: 0.40))
        let r = mix(hr, cr, 0.40)
        let root = base + dorsal * r * 0.80
        let h: Float = 24 * s.ears
        add(root, 10 * s.ears, root + dorsal * h, 2.0, .fin, k: 3.5, up: V3(0, 1, 0))
    } else if s.animal == .shark {
        let base = simd_mix(pose.hip, pose.chest, V3(repeating: 0.50))
        let r = mix(hr, cr, 0.50)
        let leadRoot = base + V3(7, 0, 0) + dorsal * (r * 0.65)
        let trailRoot = base + V3(-8, 0, 0) + dorsal * (r * 0.62)
        let h: Float = 31 * s.ears
        let peak = base + V3(-10 * s.ears, 0, 0) + dorsal * (r * 0.65 + h)
        let mid = simd_mix(leadRoot, peak, V3(repeating: 0.52)) + V3(2, 0, 0)
        add(leadRoot, 8.2 * s.ears, mid, 5.2 * s.ears, .fin, k: 3.0, up: V3(0, 1, 0))
        add(mid, 5.2 * s.ears, peak, 1.3 * s.ears, .fin, k: 1.8, up: V3(0, 1, 0))
        add(trailRoot, 6.0 * s.ears, mid, 4.4 * s.ears, .fin, k: 2.8, up: V3(0, 1, 0))
        let d2 = pose.hip + V3(-4, 0, hr * 0.68)
        add(d2, 3.6, d2 + V3(-6, 0, 7.5), 1.0, .fin, k: 1.5, up: V3(0, 1, 0))
    } else if s.animal == .dolphin {
        // Graceful curved falcate dolphin dorsal fin
        let base = simd_mix(pose.hip, pose.chest, V3(repeating: 0.45))
        let r = mix(hr, cr, 0.45)
        let root = base + V3(2, 0, 0) + dorsal * (r * 0.68)
        let mid = base + V3(-4 * s.ears, 0, 0) + dorsal * (r * 0.68 + 13 * s.ears)
        let tip = base + V3(-14 * s.ears, 0, 0) + dorsal * (r * 0.68 + 20 * s.ears)
        add(root, 6.8 * s.ears, mid, 4.2 * s.ears, .fin, k: 3.0, up: V3(0, 1, 0))
        add(mid, 4.2 * s.ears, tip, 1.3 * s.ears, .fin, k: 2.0, up: V3(0, 1, 0))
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
    finishRig(out: &out, pose: pose, s: s, proj: proj, flat: flat, world: world, H: H, F: F, L: L, U: U, R: R,
              viewDir: viewDir, eyes: eyes, spinner: spinner, time: time, shadow: shadow,
              tailKind: tailKind, crest: crest, neckEnd: neckEnd, tailBones: tailBones)
    return out
}

/// Fills in the shader uniforms and the head/paw anchors. Shared by the bespoke
/// rig and the profile-driven rig so both look identical in colour and shading.
private func finishRig(out: inout RigFrame, pose: Pose, s: Style, proj: (V3) -> V3, flat: (V3) -> V2,
                       world: (V3) -> V3,
                       H: (Float, Float, Float) -> V3, F: V3, L: V3, U: V3, R: Float?,
                       viewDir: (V3) -> V3, eyes: EyeMode, spinner: Float, time: Float, shadow: Float,
                       tailKind: TailKind, crest: Crest, neckEnd: V3, tailBones: [V2]?) {
    let hc = proj(world(H(1.2, 0, 0)))
    let furC = NSColorCache.rgba(s.fur), lum = simd_dot(V3(furC.x, furC.y, furC.z), V3(0.3, 0.59, 0.11))
    out.u.headC = SIMD4(hc, R ?? 19 * s.head * 1.1)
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
        out.u.bbox = SIMD4(x0 - 24, y0 - 24, x1 + 24, y1 + 24)
    }
    out.head = V2(hc.x, hc.y)
    let e1 = flat(H(-4, 13, 38)), e2 = flat(H(-4, -13, 38))
    out.earTop = V2(hc.x, max(e1.y, e2.y))
    let lead = clamp01((pose.fr.x - pose.fl.x) / 12 + 0.5)
    out.paw = flat(simd_mix(pose.fl, pose.fr, V3(repeating: lead)) + V3(5, 0, -4))
    if out.wantBones {
        if let tb = tailBones, !tb.isEmpty { out.bones.append(tb) }
        out.bones.append([flat(pose.hip), flat(simd_mix(pose.hip, pose.chest, V3(repeating: 0.5))), flat(pose.chest), flat(neckEnd), flat(pose.head)])
        out.bones.append([flat(pose.head), flat(H(-2, 9, 14)), flat(H(-4, 13, 36))]); out.bones.append([flat(pose.head), flat(H(-2, -9, 14)), flat(H(-4, -13, 36))])
    }
}

import AppKit
enum NSColorCache {
    private static let lock = NSLock()
    private static var map: [String: SIMD4<Float>] = [:]
    static func rgba(_ h: String) -> SIMD4<Float> {
        lock.lock()
        if let c = map[h] { lock.unlock(); return c }
        lock.unlock()
        let c = NSColor(hex: h).rgba
        lock.lock()
        if map.count > 400 { map.removeAll() }
        map[h] = c
        lock.unlock()
        return c
    }
}
