import Foundation
import simd

typealias V3 = SIMD3<Float>
typealias V2 = SIMD2<Float>

func mix(_ a: Float, _ b: Float, _ t: Float) -> Float { a + (b - a) * t }
func clamp01(_ x: Float) -> Float { min(max(x, 0), 1) }
func smooth(_ x: Float) -> Float { let t = clamp01(x); return t * t * (3 - 2 * t) }
func frac(_ x: Float) -> Float { x - floor(x) }

/// One step of a leg that is drawn from the body rather than from the pose's
/// foot joints.
///
/// The leg is planted for most of the cycle, and while it is planted it gives
/// back exactly the distance the body covers, so it stays over the ground. In
/// the rest of the cycle it lifts and reaches forward to the next plant.
///
/// The planted part slides back at exactly the body's own speed, which is
/// what makes the foot world-fixed. The swinging part has to leave the
/// ground, otherwise the leg would jump forward without lifting and would
/// read as a slide rather than a step.
///
/// `offset` staggers the legs, so they step in a ripple rather than all at
/// once. `stride` is how far the body travels in one cycle.
func legStep(_ offset: Float, _ stride: Float, _ stance: Float, _ lift: Float) -> V3 {
    guard stride > 0 else { return V3(0, 0, 0) }
    let u = frac(offset)
    if u < stance {
        // Planted: the leg slides back with the body, so it stays put.
        return V3(-stride * u, 0, 0)
    }
    // Swinging: the leg lifts and reaches forward to the next plant.
    let q = (u - stance) / max(0.05, 1 - stance)
    return V3(-stride * stance * (1 - smooth(q)), 0, lift * sin(.pi * q))
}
func wrapAngle(_ a: Float) -> Float { var x = a.truncatingRemainder(dividingBy: 2 * .pi); if x > .pi { x -= 2 * .pi }; if x < -.pi { x += 2 * .pi }; return x }

enum Act: String, CaseIterable, Identifiable {
    case idle, walk, run, sit, loading, lieDown, sleep, wake
    case leftPaw, rightPaw, bothPaws, drag, fall, purr, stretch, meow
    case roll, scrollStretch, dig, shakeGently, shakeHard

    var id: String { rawValue }

    /// 20 featured actions exposed in Mechanism & Sprite Sheet tabs.
    static let featured: [Act] = [
        .idle, .walk, .run, .sit, .loading, .lieDown, .sleep, .wake,
        .leftPaw, .rightPaw, .bothPaws, .fall, .purr, .stretch, .meow,
        .roll, .scrollStretch, .dig, .shakeGently, .shakeHard
    ]

    /// 12 quick-trigger actions for the Playground tab.
    static let quickBar: [Act] = [
        .idle, .walk, .run, .sit, .lieDown, .sleep,
        .leftPaw, .bothPaws, .meow, .purr, .dig, .shakeHard
    ]

    var label: String {
        switch self {
        case .idle: return "待机 · Idle"
        case .walk: return "散步 · Walk"
        case .run: return "奔跑 · Run"
        case .sit: return "坐姿 · Sit"
        case .loading: return "等待 · Loading"
        case .lieDown: return "趴卧 · Lie down"
        case .sleep: return "睡觉 · Sleep"
        case .wake: return "醒来 · Wake up"
        case .leftPaw: return "左爪 · Left paw"
        case .rightPaw: return "右爪 · Right paw"
        case .bothPaws: return "双爪 · Both paws"
        case .drag: return "拖拽 · Drag"
        case .fall: return "旋转摔倒 · Spin & fall"
        case .purr: return "呼噜转圈 · Purr & turn"
        case .stretch: return "伸懒腰 · Stretch"
        case .meow: return "叫声 · Voice"
        case .roll: return "翻滚 · Roll"
        case .scrollStretch: return "滚轮拉长 · Scroll stretch"
        case .dig: return "刨地嗅探 · Dig/sniff"
        case .shakeGently: return "轻摇 · Shake gently"
        case .shakeHard: return "剧烈摇晕 · Shake hard"
        }
    }

    var shortLabel: String {
        switch self {
        case .idle: return "待机"
        case .walk: return "散步"
        case .run: return "奔跑"
        case .sit: return "坐姿"
        case .loading: return "等待"
        case .lieDown: return "趴卧"
        case .sleep: return "睡觉"
        case .wake: return "醒来"
        case .leftPaw: return "左爪"
        case .rightPaw: return "右爪"
        case .bothPaws: return "双爪"
        case .drag: return "拖拽"
        case .fall: return "摔倒"
        case .purr: return "呼噜"
        case .stretch: return "伸懒腰"
        case .meow: return "叫声"
        case .roll: return "翻滚"
        case .scrollStretch: return "拉长"
        case .dig: return "刨地"
        case .shakeGently: return "轻摇"
        case .shakeHard: return "摇晕"
        }
    }

    /// Length of one play; nil = lasts as long as the situation does.
    var duration: Float? {
        switch self {
        case .leftPaw, .rightPaw: return 0.42
        case .bothPaws: return 0.5
        case .fall: return 2.6
        case .purr: return 2.0
        case .stretch: return 1.3
        case .wake: return 0.9
        case .meow: return 1.1
        case .shakeGently: return 1.4
        case .shakeHard: return 2.4
        default: return nil
        }
    }

    /// Representative full cycle duration for 24-frame Mechanism scrubbing & Sprite Sheet export.
    var cycleDuration: Float {
        if let d = duration { return d }
        switch self {
        case .walk, .drag: return 0.8
        case .run: return 0.55
        case .roll, .scrollStretch: return 1.25
        case .dig: return 1.2
        case .sleep: return 3.6
        default: return 2.0
        }
    }
}

/// Joint positions in cat space: x forward, y left, z up, in units where a standing cat is about 100 tall.
/// Plain floats only, so the springs can walk over the memory.
struct Pose {
    var hip = V3(-17, 0, 33), chest = V3(11, 0, 34), head = V3(23, 0, 58)
    var fl = V3(13, 7, 5), fr = V3(13, -7, 5), hl = V3(-20, 7.5, 5), hr = V3(-20, -7.5, 5)
    var tailBase = V3(-11, 0, 7)
    var headYaw: Float = 0, headPitch: Float = 0.24, headRoll: Float = 0, earBack: Float = 0
    var tailUp: Float = 0.98, tailCurl: Float = 0.135, tailSide: Float = 0, tailSideCurl: Float = 0
    var rollX: Float = 0, rollY: Float = 0, lift: Float = 0, hipR: Float = 14.5
    var chestR: Float = 13.5, eyeOpen: Float = 1, mouth: Float = 0, tuck: Float = 0
    var squash: Float = 0, tailWave: Float = 0.1

    static let speed: Pose = {
        // The feet get a much stiffer spring than the body. A foot that is on
        // the ground has to stay exactly where it was put down, and a soft
        // spring always lags a little, which shows up as the foot sliding
        // across the ground. The stiff spring keeps the plant crisp.
        var p = Pose(); let feet = V3(repeating: 6), one = V3(repeating: 1)
        p.hip = one; p.chest = one; p.head = one * 0.82; p.fl = feet; p.fr = feet; p.hl = feet; p.hr = feet; p.tailBase = one
        p.headYaw = 0.8; p.headPitch = 0.8; p.headRoll = 0.7; p.earBack = 0.95; p.tailUp = 0.55; p.tailCurl = 0.42; p.tailSide = 0.5; p.tailSideCurl = 0.4
        p.rollX = 0.8; p.rollY = 0.8; p.lift = 1; p.hipR = 1; p.chestR = 1; p.eyeOpen = 2; p.mouth = 1.4; p.tuck = 1.2; p.squash = 0.9; p.tailWave = 0.6
        return p
    }()
    static let calm: Pose = {
        var p = Pose(); let feet = V3(repeating: 1), body = V3(repeating: 0.68)
        p.hip = body; p.chest = body; p.head = V3(repeating: 0.55); p.fl = feet; p.fr = feet; p.hl = feet; p.hr = feet; p.tailBase = V3(repeating: 1)
        p.headYaw = 0.6; p.headPitch = 0.5; p.headRoll = 0.5; p.earBack = 0.35; p.tailUp = 0.75; p.tailCurl = 0.7; p.tailSide = 0.5; p.tailSideCurl = 0.55
        p.rollX = 0.8; p.rollY = 1; p.lift = 0.8; p.hipR = 0.6; p.chestR = 0.6; p.eyeOpen = 1; p.mouth = 0.7; p.tuck = 1; p.squash = 0.34; p.tailWave = 1
        return p
    }()

    static func spring(_ a: inout Pose, _ v: inout Pose, _ goal: Pose, _ rate: Float, _ dt: Float) {
        let steps = max(1, Int((dt * 240).rounded(.up))), h = dt / Float(steps)
        withUnsafeMutableBytes(of: &a) { ap in withUnsafeMutableBytes(of: &v) { vp in withUnsafeBytes(of: goal) { gp in withUnsafeBytes(of: speed) { sp in withUnsafeBytes(of: calm) { cp in
            let x = ap.bindMemory(to: Float.self), u = vp.bindMemory(to: Float.self), g = gp.bindMemory(to: Float.self), s = sp.bindMemory(to: Float.self), c = cp.bindMemory(to: Float.self)
            for i in 0..<x.count {
                let w = rate * s[i]
                // The step is taken in small enough pieces that the
                // integration cannot go unstable, and the velocity is
                // capped so that a single huge step cannot throw the
                // pose apart.
                for _ in 0..<steps {
                    var du = (u[i] + w * w * h * (g[i] - x[i])) / (1 + 2 * c[i] * w * h)
                    // The cap is generous enough that a fast move is never
                    // slowed down, and tight enough that the pose cannot
                    // fly off to infinity.
                    if du > 400 { du = 400 } else if du < -400 { du = -400 }
                    u[i] = du
                    x[i] += u[i] * h
                }
            }
        } } } } }
    }
    static var still: Pose { var p = Pose(); withUnsafeMutableBytes(of: &p) { for i in $0.indices { $0[i] = 0 } }; return p }
}

enum EyeMode: Float { case open = 0, happy = 1, closed = 2, dizzy = 3 }

/// Turns "what the cat is doing" into a pose, blending smoothly between moves.
final class Animator {
    private(set) var act = Act.idle
    private(set) var t: Float = 0
    private(set) var time: Float = 0
    private(set) var pose = Pose()
    private var motion = Pose.still
    var turnRate: Float = 0
    var push: Float = 0
    var heading: Float = -2.3
    var phase: Float = 0
    /// The number of stride cycles that have run since the start. The phase
    /// alone is not enough for the animals whose feet cycle several times in
    /// one body cycle, because the phase wraps at the end of every cycle and
    /// the foot would jump back every time it did.
    private(set) var cycles: Float = 0
    var gait: Float = 1.3
    var held = false
    var rollAngle: Float = 0
    var rollSpeed: Float = 5
    var loudness: Float = 0.7
    /// The body speed in body units per second. The follower sets this so the
    /// feet can plant where the body actually arrives.
    var speed: Float = 0
    /// How far the body travels in one stride cycle. Every gait uses this to
    /// work out how much the feet have to give back, so the rule is the same
    /// everywhere instead of being re-derived in each one.
    private(set) var drift: Float = 0
    /// The share of the stride cycle the foot stays on the ground. A walking
    /// animal keeps a foot down for most of the cycle; a running one has a
    /// flight phase.
    private let stanceShare: Float = 0.55
    /// The stride the animal takes at a comfortable pace, in body units per
    /// cycle. The step rate follows from it, so the animal takes more steps
    /// rather than longer ones when it has to go faster.
    private var naturalStride: Float { act == .run ? 72 : 40 }
    /// Set when the current character is a fish: the body plan and the poses change
    /// completely, because a fish swims instead of walking on four legs.
    var isFish = false
    /// Set when the current character is a shark.
    var isShark = false
    /// Set when the current character is a dolphin.
    var isDolphin = false
    /// Set when the current character is a seal.
    var isSeal = false
    /// Set when the current character is a sea turtle.
    var isTurtle = false
    /// Set when the current character is a bird (rooster, goose, penguin, owl).
    var isBird = false
    var birdIsPenguin = false
    var birdIsOwl = false
    /// Set when the current character is a crab: it scuttles sideways on eight legs.
    var isCrab = false
    /// Set when the current character is a frog: it squats and hops.
    var isFrog = false
    /// Set when the current character is a squirrel: it sits upright with a huge tail.
    var isSquirrel = false
    /// Set when the current character is a giraffe: it has a very long neck and legs.
    var isGiraffe = false
    /// Set when the current character comes from the declarative catalogue.
    /// The catalogue species share one parameterised body plan, so the animator
    /// only needs to know which gait the profile asks for.
    var isCatalog = false
    var catalogGait: Gait = .walk
    var catalogAspect: Aspect = .quadruped
    /// The species profile, so the pose can honour its proportions.
    var catalogProfile = SpeciesProfile()
    private var blinkAt: Float = 2, twitchAt: Float = 3

    var finished: Bool { act.duration.map { t >= $0 } ?? false }

    func play(_ a: Act, restart: Bool = false) {
        guard a != act || restart else { return }
        switch (act, a) {
        case (.run, .idle), (.run, .walk), (.roll, _): motion.squash -= 2.6
        case (_, .run): motion.squash -= 1.6
        case (_, .sit), (_, .sleep), (_, .lieDown): motion.squash -= 1.4
        case (_, .meow), (_, .purr), (_, .shakeGently): motion.squash += 1.8
        case (_, .bothPaws), (_, .scrollStretch): motion.squash += 2.4
        case (_, .stretch), (_, .wake), (_, .dig): motion.squash += 1
        default: break
        }
        act = a; t = 0
        if a == .roll { rollAngle = 0 }
    }
    func snap() { pose = target(); motion = Pose.still }
    /// The pose the animator is aiming for, before the springs smooth it out.
    /// The measurement uses this, because the smoothing is a property of the
    /// transition rather than of the gait.
    var goalPose: Pose { target() }
    func seek(_ x: Float) { t = x; time = x; cycles = x * gait; phase = frac(cycles); rollAngle = x * rollSpeed; snap() }

    func step(_ dt: Float) {
        time += dt
        let d = act.duration
        if held, act == .leftPaw || act == .rightPaw || act == .bothPaws, t > 0.16 { t = 0.16 } else { t += dt }
        if let d, t > d { t = d }
        // The step rate has to match the stride the feet actually take, so the
        // body and the feet stay in step. A fast animal takes more steps, not
        // longer ones: the stride stays within what the leg can reach, and
        // the rate is what carries the extra speed.
        //
        // The rate is capped at what a leg can actually cycle at, because past
        // that the step would fall below one frame and the legs would turn
        // into a vibration rather than a stride.
        if speed > 0, act == .walk || act == .run || act == .drag {
            let low: Float = act == .run ? 2.0 : 1.1
            let high: Float = act == .run ? 12.0 : 9.0
            let want = speed / naturalStride
            gait = max(low, min(high, max(gait, want)))
        }
        // The travel per cycle follows from the cycle rate, so it has to be
        // worked out after the rate is known.
        drift = speed > 0 ? speed / max(0.2, gait) : 0
        cycles += gait * dt
        phase = frac(cycles)
        if act == .roll { rollAngle += rollSpeed * dt }
        if time > blinkAt + 0.16 { blinkAt = time + .random(in: 1.8...4.5) }
        if time > twitchAt + 0.25 { twitchAt = time + .random(in: 2.5...6) }
        let rate: Float
        switch act {
        case .leftPaw, .rightPaw, .bothPaws, .dig: rate = 46
        case .walk, .run, .drag, .roll, .shakeGently, .shakeHard: rate = 34
        case .sleep, .sit, .lieDown, .loading: rate = 11
        default: rate = 19
        }
        if act != .roll, abs(pose.rollY) > .pi { pose.rollY = wrapAngle(pose.rollY); motion.rollY = 0 }
        let goal = target()
        let keepRoll = act == .roll
        Pose.spring(&pose, &motion, goal, rate, min(dt, 0.05))
        if keepRoll { pose.rollY = goal.rollY; motion.rollY = 0 }
        pose.squash = max(-0.22, min(0.22, pose.squash)); pose.eyeOpen = clamp01(pose.eyeOpen); pose.mouth = max(0, pose.mouth); pose.tuck = clamp01(pose.tuck)
        pose.earBack = max(-0.15, min(1, pose.earBack))
        if act != .roll {
            // Cats keep the tail above the ground. A horse, a cow, a kangaroo
            // or a seahorse hangs or curls the tail, so those animals are
            // allowed to point it further down.
            var tailFloor: Float = -0.35
            if isCatalog {
                if catalogProfile.extras.contains(.upright) { tailFloor = -1.45 }
                else if catalogProfile.extras.contains(.pouches) { tailFloor = -1.05 }
                else if catalogProfile.legs == .hoofed && catalogProfile.tailLen >= 1.0 { tailFloor = -1.28 }
            }
            pose.tailUp = max(tailFloor, pose.tailUp)
            pose.tailCurl = max(-0.12, pose.tailCurl)
        }
    }

    var eyes: EyeMode {
        switch act {
        case .sleep: return t > 0.8 ? .closed : .open
        case .purr, .meow, .shakeGently: return .happy
        case .fall, .shakeHard: return .dizzy
        case .wake: return t < 0.55 ? .closed : .open
        case .stretch: return t > 0.35 && t < 0.95 ? .closed : .open
        default: return .open
        }
    }

    var spin: Float {
        switch act {
        case .purr: return smooth(t / 2) * 2 * .pi
        case .fall: return smooth(t / 0.8) * 4 * .pi
        case .shakeHard: return t < 0.65 ? sin(t * 28) * 0.45 : 0
        default: return 0
        }
    }

    private var viewSide: Float { cos(heading) <= 0 ? 1 : -1 }
    /// One foot's motion through a stride cycle.
    ///
    /// A foot that is on the ground must not move in the world, so in the
    /// body's own frame it has to travel backwards by exactly the distance the
    /// body covers while the foot is down. How long the foot stays down is not
    /// a free choice: the leg can only reach so far, so a fast animal takes
    /// shorter touches rather than longer steps. Without that rule the feet
    /// skate across the ground and every walk reads as a moonwalk.
    ///
    /// `reach` is how far the foot travels, from its forward plant to its back
    /// lift-off, which is what sets the animal's silhouette. `cycles` is how
    /// many times this foot cycles in one body cycle, for the animals that
    /// scurry rather than walk.
    /// The share of the cycle the foot stays down, for a given leg reach.
    private func stanceOf(_ reach: Float) -> Float {
        guard speed > 0 else { return stanceShare }
        let bodyStride = speed / max(0.2, gait)
        let travel = min(bodyStride * stanceShare, reach)
        return bodyStride > 0 ? travel / bodyStride : stanceShare
    }

    private func foot(_ p0: Float, _ lift: Float, _ reach: Float, _ cycles: Float = 1) -> V3 {
        let p = frac(p0)
        // How far the body travels in one cycle of this foot. A foot that
        // cycles several times in one body cycle travels further, so it has to
        // give back more.
        let bodyStride: Float = speed > 0 ? speed / max(0.2, gait) : 0
        let footStride = bodyStride / max(0.05, cycles)
        // The leg covers the stride between one plant and the next, so it has
        // to be able to reach it. A fast animal's stride grows, and the leg
        // grows with it, which is what lets the foot stay down instead of
        // touching for a moment and skating across the ground.
        let travel: Float = speed > 0 ? min(footStride * stanceShare, max(reach, footStride)) : reach
        let stance: Float = speed > 0 ? (footStride > 0 ? travel / footStride : stanceShare) : stanceShare
        if p < stance {
            // Planted: the foot slides back with the body, so it stays put.
            return V3(travel * (0.5 - p / max(0.02, stance)), 0, 0)
        }
        // Swinging: the foot lifts and reaches forward to the next plant.
        let q = (p - stance) / max(0.05, 1 - stance)
        return V3(-travel * 0.5 + travel * smooth(q), 0, lift * sin(.pi * q))
    }

    /// How high the body has to be so the feet can reach the ground.
    ///
    /// The body is on the ground while any foot is planted, and it rises in
    /// the gap between the last foot lifting off and the next one landing.
    /// That gap is what a gallop's flight phase is, and if the body is not
    /// lifted through it the feet land while the body is still in the air,
    /// which reads as the animal floating.
    ///
    /// The rise is a smooth arc between the two contacts, so the body is
    /// exactly on the ground at every landing.
    private func flightLift(_ offsets: [Float], _ stance: Float, _ maxLift: Float) -> Float {
        guard stance < 0.99, !offsets.isEmpty else { return 0 }
        var lastPlant: Float = 0, nextPlant: Float = 1
        for o in offsets {
            let c = frac(o)
            // A foot that is planted right now holds the body down.
            if c < stance { lastPlant = 0; nextPlant = min(nextPlant, 1 - c + stance); continue }
            // Otherwise the foot last touched down when its phase passed the
            // stance, and it will land again when the phase wraps around.
            lastPlant = max(lastPlant, -(c - stance))
            nextPlant = min(nextPlant, 1 - c)
        }
        let gap = nextPlant - lastPlant
        guard gap > 0.0001 else { return 0 }
        let u = -lastPlant / gap
        guard u > 0, u < 1 else { return 0 }
        return maxLift * sin(.pi * u)
    }

    /// Keeps the feet over the ground while the body travels.
    ///
    /// Every gait has to satisfy the same rule: a foot that is touching the
    /// ground must not move in world space. The species that hop, scuttle or
    /// slither each do it in their own way, so this helper gives them the
    /// shared part: how far the feet slide back in body space while the body
    /// is moving over them.
    private func groundDrift() -> Float { drift }

    private func target() -> Pose {
        if isFish || isShark || isDolphin { return fishTarget() }
        if isSeal { return sealTarget() }
        if isTurtle { return turtleTarget() }
        if isCrab { return crabTarget() }
        if isFrog { return frogTarget() }
        if isSquirrel { return squirrelTarget() }
        if isGiraffe { return giraffeTarget() }
        if isBird { return birdTarget() }
        // Every catalogue species uses the parameterised body plan, including
        // the walking quadrupeds. Those used to fall through to the cat pose,
        // so a cow, a horse and a lion all stood like a cat and ignored the
        // neck, leg and body proportions in their profile.
        if isCatalog { return catalogTarget() }
        var p = Pose()
        let breathe = sin(time * 2.4)
        switch act {
        case .idle, .purr, .meow, .leftPaw, .rightPaw, .bothPaws:
            p.head.z += breathe * 0.7; p.chest.z += breathe * 0.4
            p.tailUp += sin(time * 1.7) * 0.14; p.tailCurl += sin(time * 1.7 - 0.9) * 0.1; p.tailSide = sin(time * 1.1) * 0.3
        case .walk: walk(&p)
        case .run: run(&p)
        case .sit: sit(&p)
        case .loading:
            sit(&p)
            p.headRoll = sin(time * 2.6) * 0.2; p.head.y = -sin(time * 2.6) * 2.5
        case .lieDown:
            loaf(&p)
            p.head = V3(19, 0, 32 + sin(time * 1.8) * 0.9)
            p.headPitch = 0.26; p.headRoll = sin(time * 1.1) * 0.06
            p.fl = V3(23, 6.5, 5); p.fr = V3(23, -6.5, 5)
            p.tailSide = 0.9 + sin(time * 1.4) * 0.22; p.tailSideCurl = 0.35
        case .sleep:
            if t < 0.45 { sit(&p) } else { loaf(&p) }
        case .wake:
            if t < 0.12 { loaf(&p) } else if t < 0.65 { bow(&p) }
        case .stretch:
            if t < 1.1 { bow(&p); p.tailUp += sin(time * 6) * 0.1 }
        case .drag:
            walk(&p)
            let hl = p.hl, hr = p.hr
            bow(&p)
            p.hl = hl; p.hr = hr
            p.hip = V3(-13, 0, 35); p.chest = V3(15, 0, 24); p.head = V3(25, 0, 41)
            p.fl = V3(32, 5, 7); p.fr = V3(32, -5, 7)
        case .roll:
            p.hip = V3(-6, 0, 21); p.chest = V3(6, 0, 23); p.head = V3(9, 0, 27); p.hipR = 18.5; p.chestR = 18
            p.fl = V3(12, 5, 11); p.fr = V3(12, -5, 11); p.hl = V3(3, 7, 7); p.hr = V3(3, -7, 7)
            p.headPitch = -0.7; p.earBack = 0.8; p.tuck = 1; p.tailBase = V3(-13, 0, -4); p.tailUp = -1.2; p.tailCurl = 0.62; p.tailWave = 0
            p.rollY = rollAngle
        case .scrollStretch:
            let w = sin(time * 5.0)
            p.hip = V3(-25 - w * 5, 0, 30 + abs(w) * 3)
            p.chest = V3(19 + w * 5, 0, 28 - abs(w) * 3)
            p.head = V3(34 + w * 6, 0, 46 + w * 4)
            p.fl = V3(30 + w * 8, 6, 5 + max(0, w) * 6)
            p.fr = V3(30 - w * 6, -6, 5 + max(0, -w) * 6)
            p.hl = V3(-28 - w * 6, 7, 5); p.hr = V3(-28 + w * 4, -7, 5)
            p.squash = 0.14 * w; p.tailUp = 1.15 + w * 0.25; p.tailCurl = 0.1; p.headPitch = 0.15 + w * 0.18
        case .dig:
            let w = time * 13.0, l = max(0, sin(w)), r = max(0, sin(w + .pi))
            p.hip = V3(-14, 0, 38 + sin(w * 2) * 1.2)
            p.chest = V3(14, 0, 23 - sin(w * 2) * 1.0)
            p.head = V3(29, sin(w * 0.5) * 2.5, 29 + sin(w * 2) * 1.5)
            p.headPitch = -0.35; p.earBack = 0.25
            p.fl = V3(24 + sin(w) * 10, 6.5, 5 + l * 10)
            p.fr = V3(24 + sin(w + .pi) * 10, -6.5, 5 + r * 10)
            p.hl = V3(-18, 8, 5); p.hr = V3(-18, -8, 5)
            p.tailUp = 1.25; p.tailSide = sin(w * 0.5) * 0.45
        case .shakeGently:
            let s = sin(time * 18.0)
            p.hip = V3(-15, -s * 2.2, 32)
            p.chest = V3(11, s * 2.6, 35)
            p.head = V3(23, s * 4.5, 58)
            p.headRoll = s * 0.34; p.headYaw = s * 0.28; p.earBack = 0.15 + abs(s) * 0.25
            p.tailUp = 1.15; p.tailSide = -s * 0.7; p.squash = abs(s) * 0.05
        case .shakeHard:
            if t < 0.75 {
                let s = sin(time * 32.0)
                p.hip = V3(-16, -s * 5.5, 31 + abs(s) * 3)
                p.chest = V3(12, s * 6.0, 34)
                p.head = V3(25, s * 8.0, 54)
                p.headRoll = s * 0.55; p.earBack = 0.75; p.squash = -0.1
                p.fl = V3(14 + s * 6, 8, 5 + max(0, s) * 8); p.fr = V3(14 - s * 6, -8, 5 + max(0, -s) * 8)
            } else {
                let wob = sin(time * 7.0)
                loaf(&p)
                p.head = V3(20, wob * 4.0, 26 + cos(time * 7.0) * 2.0)
                p.headRoll = wob * 0.35; p.headYaw = wob * 0.25; p.earBack = 0.65
                p.squash = -0.12
            }
        case .fall:
            p.tailUp = 0.5
            if t < 0.8 {
                run(&p); p.head.z += 4
            } else if t < 2.15 {
                let k = sin(time * 9) * 1.5
                p.rollX = .pi * 0.9; p.lift = 2
                p.hip = V3(-16, 0, 33); p.chest = V3(12, 0, 34); p.head = V3(34, 0, 37); p.headPitch = -0.85; p.headYaw = 0.35 * viewSide
                p.fl = V3(14 + k, 8, 1); p.fr = V3(10 - k, -8, 1); p.hl = V3(-20 - k, 8, 1); p.hr = V3(-16 + k, -8, 1)
                p.tailUp = 0; p.tailCurl = 0.02
            } else { loaf(&p); p.head.z += 8 }
        }

        switch act {
        case .leftPaw, .rightPaw, .bothPaws:
            let both = act == .bothPaws, hit: Float = 0.07
            if t < hit {
                let up = V3(25, 0, 32)
                p.squash = 0.07
                if both { p.lift = 9; p.fl = up + V3(4, 6, -6); p.fr = up + V3(4, -6, -6); p.chest.z += 6; p.head += V3(0, 0, 5) }
                else {
                    p.chest += V3(0, 0, 4); p.head += V3(-2, 0, 4)
                    if act == .leftPaw { p.fl = up + V3(0, 7, 0) } else { p.fr = up + V3(0, -7, 0) }
                }
            } else if t < 0.3 {
                p.chest = V3(16, 0, 26); p.head = V3(28, 0, 45); p.headPitch = 0.05
                if both || act == .leftPaw { p.fl = V3(32, 4, 5) }
                if both || act == .rightPaw { p.fr = V3(32, -4, 5) }
                p.tailUp = 1.5; p.squash = both ? -0.12 : -0.07
            }
        case .meow:
            let k = smooth(t / 0.12) * (1 - smooth((t - 0.8) / 0.25))
            p.squash = 0.07 * k; p.headPitch = 0.24 + 0.3 * k; p.head.z += 3 * k; p.mouth = k; p.earBack = 0.35 * k
        case .purr:
            p.head.y = sin(time * 40) * 0.5; p.hip.y = -sin(time * 40) * 0.5; p.headPitch = 0.22
            let f = phase * 1
            p.fl += foot(f, 4, 6); p.hr += foot(f, 4, 6); p.fr += foot(f + 0.5, 4, 6); p.hl += foot(f + 0.5, 4, 6)
        default: break
        }

        let look = wrapAngle(-.pi / 2 - heading)
        switch act {
        case .sit, .loading, .sleep, .lieDown: p.headYaw = max(-0.5, min(0.5, look)); p.tailSide *= viewSide; p.tailSideCurl *= viewSide
        case .idle: p.headYaw = max(-0.25, min(0.25, look))
        default: break
        }
        if act == .idle || act == .walk || act == .run {
            let lean = push * 6, bend = max(-1, min(1, turnRate * 0.09))
            p.chest.x -= lean * 0.4; p.head.x -= lean; p.head.z -= abs(lean) * 0.3; p.hip.z -= max(0, -lean) * 0.6; p.earBack += max(0, push) * 0.5
            p.tailUp -= push * 0.12; p.tailSide -= bend * 0.8; p.tailSideCurl -= bend * 0.05
            p.headYaw += bend * 0.35; p.headRoll -= bend * 0.16; p.head.y += bend * 3; p.hip.y -= bend * 2
        }
        if [.idle, .sit, .lieDown, .walk, .loading].contains(act) {
            if time > blinkAt { p.eyeOpen = 0 }
            if time > twitchAt { p.earBack += 0.3 }
        }
        return p
    }

    private func walk(_ p: inout Pose) {
        let w = phase * 2 * .pi
        // The stride length is how far the body travels in one cycle, so a
        // planted foot stays exactly where it was put down. A stride longer
        // than the body can take would read as a scurry, so the animal takes
        // more steps instead of longer ones.
        p.fl += foot(phase, 8, 22); p.hr += foot(phase + 0.08, 7, 22)
        p.fr += foot(phase + 0.5, 8, 22); p.hl += foot(phase + 0.58, 7, 22)
        let bob = sin(w * 2) * 1.6
        p.hip.z += bob; p.chest.z -= bob * 0.6; p.head.z -= bob * 0.5; p.head.x += sin(w * 2 + 0.6) * 0.9
        p.hip.y = sin(w) * 1.2; p.chest.y = -sin(w) * 1
        p.tailUp = 0.95 + sin(w * 2) * 0.07; p.tailSide = sin(w) * 0.32; p.tailCurl = 0.15; p.tailWave = 0.14; p.squash = sin(w * 2 + 0.5) * 0.022; p.headRoll = sin(w) * 0.045
    }
    private func run(_ p: inout Pose) {
        let w = phase * 2 * .pi, s = sin(w), c = cos(w)
        p.hip = V3(-18 - s * 4, 0, 29 + c * 4); p.chest = V3(12 + s * 4, 0, 30 - c * 3); p.head = V3(27 + s * 3, 0, 50 - c * 2.5)
        // The body is lifted through the flight phase of the gallop, and the
        // height comes from the feet themselves, so the body is exactly on the
        // ground at every landing.
        let st = stanceOf(46)
        p.lift = flightLift([phase, phase + 0.5, phase + 0.58, phase + 0.08], st, 7)
        // A running animal's feet also have to plant where the body arrives.
        // The stance slides back with the body; the swing lifts and reaches forward.
        let fl = foot(phase, 9, 46), fr = foot(phase + 0.5, 9, 46)
        let hl = foot(phase + 0.58, 7, 44), hr = foot(phase + 0.08, 7, 44)
        p.fl = V3(14 + fl.x, 6, 5 + fl.z)
        p.fr = V3(14 + fr.x, -6, 5 + fr.z)
        p.hl = V3(-17 + hl.x, 6.5, 5 + hl.z)
        p.hr = V3(-17 + hr.x, -6.5, 5 + hr.z)
        p.squash = s * 0.05; p.tailUp = 0.6 + c * 0.2; p.tailCurl = 0.07 + s * 0.05; p.tailWave = 0.16; p.earBack = 0.35; p.hipR = 13.5; p.chestR = 12.5
    }
    private func sit(_ p: inout Pose) {
        let b = sin(time * 2.1)
        p.hip = V3(-8, 0, 17); p.chest = V3(4, 0, 38 + b * 0.5); p.head = V3(9, 0, 63 + b * 0.8); p.hipR = 18.5 + b * 0.2; p.chestR = 14.5
        p.fl = V3(12, 5, 5); p.fr = V3(12, -5, 5); p.hl = V3(5, 11, 5); p.hr = V3(5, -11, 5)
        p.tailBase = V3(-13, 0, -10); p.tailUp = -0.1; p.tailCurl = 0.07 + max(0, sin(time * 1.3)) * 0.09
        p.tailSide = 0.85 + sin(time * 0.9) * 0.12; p.tailSideCurl = 0.25 + sin(time * 0.9 - 0.8) * 0.07; p.tailWave = 0
    }
    private func loaf(_ p: inout Pose) {
        let b = sin(time * 1.6)
        p.hip = V3(-12, 0, 15 + b * 0.5); p.chest = V3(6, 0, 14); p.head = V3(17, 3, 20 + b * 0.5); p.hipR = 16 + b * 0.5; p.chestR = 14
        p.fl = V3(14, 7, 5); p.fr = V3(14, -7, 5); p.hl = V3(-6, 11, 5); p.hr = V3(-6, -11, 5)
        p.headPitch = 0.1; p.headRoll = 0.13; p.tailBase = V3(-13, 0, -9); p.tailUp = 0; p.tailCurl = 0; p.tailSide = 1; p.tailSideCurl = 0.42; p.tailWave = 0
    }
    private func bow(_ p: inout Pose) {
        p.hip = V3(-14, 0, 37); p.chest = V3(15, 0, 19); p.head = V3(24, 0, 34); p.headPitch = 0.2
        p.fl = V3(35, 6, 5); p.fr = V3(35, -6, 5); p.tailUp = 1.2; p.tailCurl = 0.1
    }

    /// The fish body plan: a long horizontal spindle that swims with a travelling wave.
    /// Each action maps onto a swimming motion rather than a mammalian one.
    private func fishTarget() -> Pose {
        var p = Pose()
        let longSwimmer = isShark || isDolphin
        p.hip = V3(longSwimmer ? -20 : -18, 0, isDolphin ? 27 : 25)
        p.chest = V3(longSwimmer ? 12 : 10, 0, isDolphin ? 30 : 28)
        p.head = V3(longSwimmer ? 29 : 26, 0, isDolphin ? 31 : (isShark ? 29 : 30))
        p.headPitch = 0.04
        p.headRoll = 0
        p.headYaw = 0
        p.earBack = 0
        p.tailBase = V3(-11, 0, 4)
        p.tailUp = 0.25
        p.tailCurl = 0.05
        p.tailSide = 0
        p.tailSideCurl = 0
        p.tailWave = 0.55
        p.hipR = 15.5
        p.chestR = 17.5
        p.squash = 0
        p.lift = 0
        p.eyeOpen = 1

        // How fast the body undulates, and how wide the tail sweeps.
        var rate: Float = 4.2
        var amp: Float = 1.0
        switch act {
        case .idle, .sit, .loading, .lieDown:
            rate = 2.0; amp = 0.45
        case .walk: rate = 4.2; amp = 0.9
        case .run: rate = 8.5; amp = 1.35
        case .sleep: rate = 1.2; amp = 0.25
        case .roll, .fall, .shakeHard:
            rate = 6.0; amp = 1.1
        case .stretch, .wake:
            rate = 3.0; amp = 0.6
        default:
            rate = 4.2; amp = 0.9
        }
        // The wave travels from the head towards the tail.
        let t: Float = time
        let w: Float = Float(sin(t * rate)) * amp
        let w1: Float = Float(sin(t * rate - 0.9))
        let w2: Float = Float(sin(t * rate - 2.0))
        let w3: Float = Float(sin(t * rate - 2.6))
        p.chest.y += w * 2.6
        p.head.y += w1 * 4.2 * amp
        p.headRoll = w1 * 0.12 * amp
        p.hip.y += w2 * 3.4 * amp
        p.tailSide = w3 * 0.35 * amp
        p.tailSideCurl = w3 * 0.28 * amp

        switch act {
        case .sleep:
            // Resting on the bottom: the body settles and the wave almost stops.
            p.hip = V3(-18, 0, 18); p.chest = V3(10, 0, 20); p.head = V3(26, 0, 22)
            p.headPitch = 0.1; p.hipR = 14.5; p.chestR = 15.5
        case .lieDown:
            p.hip = V3(-18, 0, 20); p.chest = V3(10, 0, 23); p.head = V3(26, 0, 25)
            p.hipR = 14.5; p.chestR = 16
        case .sit:
            // A fish "sitting" hovers upright, nose up.
            p.hip = V3(-16, 0, 22); p.chest = V3(8, 0, 30); p.head = V3(20, 0, 42)
            p.headPitch = -0.25; p.hipR = 13.5; p.chestR = 15.5
        case .run:
            // A sprinting fish arches and drives forward; a dolphin porpoises gracefully.
            p.lift = isDolphin ? 4.5 + sin(t * 7.5) * 4.0 : 3.5
            p.hip = V3(-19, 0, 26); p.chest = V3(11, 0, 29); p.head = V3(28, 0, 31)
            if isDolphin { p.headPitch = -sin(t * 7.5) * 0.2 }
        case .leftPaw, .rightPaw, .bothPaws:
            if isShark {
                let k = t < 0.09 ? t / 0.09 : max(0, 1 - (t - 0.09) / 0.26)
                p.mouth = k * 0.9
                p.head.x += k * 4
                p.headPitch = 0.04 + k * 0.16
                p.fl.z = (act != .rightPaw ? 1 : 0) * k * 8
                p.fr.z = (act != .leftPaw ? 1 : 0) * k * 8
            }
        case .meow, .purr:
            p.mouth = smooth(t / 0.12) * (1 - smooth((t - 0.8) / 0.25))
            p.headPitch = 0.04 + p.mouth * 0.22
            p.head.z += p.mouth * 3
        case .roll:
            p.rollY = rollAngle
            p.hip = V3(-10, 0, 22); p.chest = V3(8, 0, 24); p.head = V3(20, 0, 26)
            p.hipR = 15.5; p.chestR = 15.5
        case .stretch:
            // A fish "stretching" arches its back and fans the tail wide.
            p.chest.z += 6 * sin(min(1, t) * .pi)
            p.head.z += 8 * sin(min(1, t) * .pi)
            p.headPitch = -0.2 * sin(min(1, t) * .pi)
        case .loading:
            p.headRoll = sin(time * 2.6) * 0.16
        case .wake:
            p.head.z += 6 * smooth(t / 0.6)
            p.headPitch = 0.04 + 0.2 * smooth(t / 0.6)
        default:
            break
        }

        // Look toward the pointer, like the other animals do.
        let look = wrapAngle(-.pi / 2 - heading)
        if act == .idle || act == .walk || act == .run {
            p.headYaw = max(-0.22, min(0.22, look))
        }
        return p
    }

    /// The seal body plan: a plump teardrop body with front flippers and tucked hind tail flippers
    /// that galumphs forward with a bouncy inchworm rhythm.
    private func sealTarget() -> Pose {
        var p = Pose()
        p.hip = V3(-16, 0, 17)
        p.chest = V3(10, 0, 24)
        p.head = V3(23, 0, 39)
        p.headPitch = 0.08
        p.headRoll = 0
        p.headYaw = 0
        p.earBack = 0
        p.fl = V3(10, 14, 4); p.fr = V3(10, -14, 4)
        p.hl = V3(-18, 5, 4); p.hr = V3(-18, -5, 4)
        p.tailBase = V3(-11, 0, 2)
        p.tailUp = 0.12
        p.tailCurl = 0.04
        p.tailSide = 0
        p.tailSideCurl = 0
        p.tailWave = 0.25
        p.hipR = 15.5
        p.chestR = 18.5
        p.squash = 0
        p.lift = 0
        p.eyeOpen = 1

        let w: Float = phase * 2 * .pi
        let breathe = sin(time * 2.2)
        switch act {
        case .walk, .drag:
            let bounce = max(0, sin(w))
            let row = sin(w)
            p.chest.z += bounce * 5.0
            p.head.z += bounce * 6.0
            p.head.x += row * 3.0
            p.hip.x += sin(w - 1.1) * 3.5
            p.hip.z += max(0, sin(w - 1.2)) * 2.5
            p.squash = sin(w) * 0.07
            p.fl = V3(10 + row * 7, 15, 4 + bounce * 6)
            p.fr = V3(10 + row * 7, -15, 4 + bounce * 6)
            p.tailSide = sin(w) * 0.22
        case .run:
            let bounce = abs(sin(w))
            let row = sin(w)
            // The flippers push the body along, so they give back the travel.
            let back = groundDrift() * frac(phase)
            p.lift = bounce * 4.0
            p.chest.z += bounce * 6.5
            p.head.z += bounce * 7.5
            p.head.x += row * 4.5
            p.squash = sin(w * 2) * 0.09
            p.fl = V3(11 + row * 9 - back, 16, 5 + bounce * 8)
            p.fr = V3(11 + row * 9 - back, -16, 5 + bounce * 8)
            p.tailSide = sin(w) * 0.32
        case .sit:
            p.hip = V3(-14, 0, 16); p.chest = V3(9, 0, 31); p.head = V3(18, 0, 50)
            p.headPitch = -0.18
            p.fl = V3(12, 13, 5); p.fr = V3(12, -13, 5)
        case .lieDown, .sleep:
            p.hip = V3(-17, 0, 14); p.chest = V3(9, 0, 18); p.head = V3(23, 0, 26 + breathe * 0.8)
            p.headPitch = 0.22
            p.hipR = 16; p.chestR = 18
            p.fl = V3(8, 13, 2); p.fr = V3(8, -13, 2)
        case .leftPaw, .rightPaw, .bothPaws:
            let k = t < 0.08 ? t / 0.08 : max(0, 1 - (t - 0.08) / 0.32)
            p.chest.z += k * 4; p.head.z += k * 5; p.headPitch = -0.15 * k
            if act != .rightPaw { p.fl = V3(16, 12 - k * 4, 4 + k * 14) }
            if act != .leftPaw { p.fr = V3(16, -12 + k * 4, 4 + k * 14) }
        case .meow, .purr:
            let k = smooth(t / 0.12) * (1 - smooth((t - 0.75) / 0.25))
            p.mouth = k
            p.head.z += 5 * k; p.headPitch = -0.25 * k
            p.fl.z += 4 * k; p.fr.z += 4 * k
        case .roll:
            p.rollY = rollAngle
            p.hip = V3(-10, 0, 20); p.chest = V3(8, 0, 22); p.head = V3(18, 0, 28)
        case .stretch, .wake:
            let k = sin(min(1, t) * .pi)
            p.chest.z += 7 * k; p.head.z += 12 * k; p.headPitch = -0.28 * k
        case .loading:
            p.headRoll = sin(time * 2.6) * 0.22
        default:
            p.head.z += breathe * 0.9; p.chest.z += breathe * 0.5
            p.tailSide = sin(time * 1.4) * 0.15
        }

        let look = wrapAngle(-.pi / 2 - heading)
        if act == .idle || act == .sit || act == .walk || act == .run {
            p.headYaw = max(-0.24, min(0.24, look))
        }
        return p
    }

    /// The sea turtle body plan: a low gliding domed shell with rowing front paddle flippers.
    private func turtleTarget() -> Pose {
        var p = Pose()
        p.hip = V3(-14, 0, 20)
        p.chest = V3(10, 0, 22)
        p.head = V3(35, 0, 27)
        p.headPitch = 0.06
        p.headRoll = 0
        p.headYaw = 0
        p.earBack = 0
        p.fl = V3(12, 16, 4); p.fr = V3(12, -16, 4)
        p.hl = V3(-14, 11, 4); p.hr = V3(-14, -11, 4)
        p.tailBase = V3(-12, 0, 0)
        p.hipR = 16.0
        p.chestR = 16.5
        p.squash = 0
        p.lift = 0
        p.eyeOpen = 1

        let w: Float = phase * 2 * .pi
        let breathe = sin(time * 2.0)
        switch act {
        case .walk, .drag:
            let row = sin(w)
            let lift = max(0, sin(w))
            p.chest.z += lift * 2.2
            p.head.z += lift * 2.6
            p.fl = V3(12 + row * 11, 16, 4 + lift * 6)
            p.fr = V3(12 + row * 11, -16, 4 + lift * 6)
            p.hl = V3(-14 - row * 5, 11, 4)
            p.hr = V3(-14 - row * 5, -11, 4)
        case .run:
            let row = sin(w)
            let lift = abs(sin(w))
            p.lift = 2.5 + lift * 2.5
            p.fl = V3(13 + row * 14, 17, 5 + lift * 8)
            p.fr = V3(13 + row * 14, -17, 5 + lift * 8)
        case .sit:
            p.hip = V3(-14, 0, 18); p.chest = V3(10, 0, 22); p.head = V3(29, 0, 32)
            p.headPitch = -0.18
        case .sleep, .lieDown:
            // Tuck head slightly toward the shell while resting
            p.hip = V3(-14, 0, 16); p.chest = V3(10, 0, 17); p.head = V3(21, 0, 20 + breathe * 0.5)
            p.headPitch = 0.16
            p.fl = V3(6, 14, 2); p.fr = V3(6, -14, 2)
        case .leftPaw, .rightPaw, .bothPaws:
            let k = t < 0.09 ? t / 0.09 : max(0, 1 - (t - 0.09) / 0.3)
            if act != .rightPaw { p.fl = V3(18, 16, 4 + k * 12) }
            if act != .leftPaw { p.fr = V3(18, -16, 4 + k * 12) }
        case .meow, .purr:
            let k = smooth(t / 0.12) * (1 - smooth((t - 0.75) / 0.25))
            p.mouth = k; p.head.x += 4 * k; p.head.z += 3 * k
        case .roll:
            p.rollY = rollAngle
        default:
            p.head.z += breathe * 0.8
        }
        let look = wrapAngle(-.pi / 2 - heading)
        if act == .idle || act == .sit || act == .walk || act == .run {
            p.headYaw = max(-0.22, min(0.22, look))
        }
        return p
    }

    /// The crab body plan: a broad, flat carapace held sideways, with eight fanning legs.
    /// It scuttles sideways rather than forwards, so the whole body yaws with the gait.
    private func crabTarget() -> Pose {
        var p = Pose()
        p.hip = V3(-6, 0, 24)
        p.chest = V3(8, 0, 26)
        p.head = V3(20, 0, 29)
        p.headPitch = 0.02
        p.headRoll = 0
        p.headYaw = 0
        p.earBack = 0
        p.fl = V3(12, 22, 3); p.fr = V3(12, -22, 3)
        p.hl = V3(-8, 22, 3); p.hr = V3(-8, -22, 3)
        p.tailBase = V3(-11, 0, 0)
        p.tailUp = 0
        p.tailCurl = 0
        p.tailSide = 0
        p.tailSideCurl = 0
        p.tailWave = 0
        p.hipR = 11.0
        p.chestR = 11.5
        p.squash = 0
        p.lift = 0
        p.eyeOpen = 1

        let w: Float = phase * 2 * .pi
        let breathe = sin(time * 2.4)
        switch act {
        case .walk, .drag:
            // The legs scuttle in a sideways ripple, and the body rocks a little.
            let ripple = sin(w * 2)
            p.chest.z += abs(ripple) * 2.0
            p.head.z += abs(ripple) * 2.4
            p.chest.y += ripple * 2.6
            p.head.y += ripple * 4.0
            p.hip.y += ripple * 2.2
            p.squash = ripple * 0.05
            // The legs push sideways, so they step sideways.
            let fl0 = legStep(phase, groundDrift(), stanceShare, 4)
            let fr0 = legStep(phase + 0.5, groundDrift(), stanceShare, 4)
            let hl0 = legStep(phase + 0.5, groundDrift(), stanceShare, 4)
            let hr0 = legStep(phase, groundDrift(), stanceShare, 4)
            p.fl = V3(p.fl.x, p.fl.y - fl0.x, p.fl.z + fl0.z)
            p.fr = V3(p.fr.x, p.fr.y - fr0.x, p.fr.z + fr0.z)
            p.hl = V3(p.hl.x, p.hl.y - hl0.x, p.hl.z + hl0.z)
            p.hr = V3(p.hr.x, p.hr.y - hr0.x, p.hr.z + hr0.z)
        case .run:
            let ripple = sin(w * 3)
            p.lift = abs(ripple) * 2.5
            p.chest.z += abs(ripple) * 3.0
            p.head.z += abs(ripple) * 3.4
            p.chest.y += ripple * 4.0
            p.head.y += ripple * 6.0
            p.squash = ripple * 0.07
            // The legs push sideways, so they give back the sideways travel.
            let back = groundDrift() * frac(phase)
            p.fl = V3(p.fl.x, p.fl.y - back, p.fl.z); p.fr = V3(p.fr.x, p.fr.y - back, p.fr.z)
            p.hl = V3(p.hl.x, p.hl.y - back, p.hl.z); p.hr = V3(p.hr.x, p.hr.y - back, p.hr.z)
        case .sit:
            p.hip = V3(-6, 0, 18); p.chest = V3(8, 0, 30); p.head = V3(20, 0, 34)
            p.headPitch = -0.14
        case .sleep, .lieDown:
            p.hip = V3(-7, 0, 13); p.chest = V3(7, 0, 15); p.head = V3(19, 0, 16 + breathe * 0.5)
            p.headPitch = 0.14
            p.hipR = 11; p.chestR = 11.5
        case .leftPaw, .rightPaw, .bothPaws:
            // A crab snaps its claws shut.
            let k = t < 0.08 ? t / 0.08 : max(0, 1 - (t - 0.08) / 0.32)
            p.head.x += k * 4
            p.head.z += k * 3
            p.headPitch = -0.1 * k
            p.squash = -0.06 * k
        case .meow, .purr:
            let k = smooth(t / 0.12) * (1 - smooth((t - 0.75) / 0.25))
            p.mouth = k
            p.head.z += 3 * k
            p.headPitch = -0.12 * k
        case .roll:
            p.rollY = rollAngle
            p.hip = V3(-6, 0, 20); p.chest = V3(6, 0, 22); p.head = V3(16, 0, 24)
        case .stretch, .wake:
            let k = sin(min(1, t) * .pi)
            p.chest.z += 4 * k; p.head.z += 8 * k; p.headPitch = -0.2 * k
        case .loading:
            p.headRoll = sin(time * 2.6) * 0.16
        default:
            p.head.z += breathe * 0.7
            p.chest.z += breathe * 0.4
        }
        let look = wrapAngle(-.pi / 2 - heading)
        if act == .idle || act == .walk || act == .run {
            p.headYaw = max(-0.2, min(0.2, look))
        }
        return p
    }

    /// The frog body plan: a squat, wide body with huge folded hind legs.
    /// It moves by hopping, so the walk cycle is a series of crouch-and-leap arcs.
    private func frogTarget() -> Pose {
        var p = Pose()
        p.hip = V3(-16, 0, 20)
        p.chest = V3(8, 0, 24)
        p.head = V3(26, 0, 32)
        p.headPitch = 0.06
        p.headRoll = 0
        p.headYaw = 0
        p.earBack = 0
        p.fl = V3(12, 9, 3); p.fr = V3(12, -9, 3)
        p.hl = V3(-12, 11, 3); p.hr = V3(-12, -11, 3)
        p.tailBase = V3(-11, 0, 2)
        p.tailUp = 0
        p.tailCurl = 0
        p.tailSide = 0
        p.tailSideCurl = 0
        p.tailWave = 0
        p.hipR = 15.5
        p.chestR = 16.0
        p.squash = 0
        p.lift = 0
        p.eyeOpen = 1

        let w: Float = phase * 2 * .pi
        let breathe = sin(time * 2.6)
        switch act {
        case .walk, .drag:
            // A frog hops: crouch, launch, glide, land.
            let hop = max(0, sin(w))
            p.lift = hop * 7.0
            p.hip.z += hop * 3.0
            p.chest.z += hop * 4.0
            p.head.z += hop * 5.0
            p.squash = -hop * 0.10
            // The feet are on the ground only at the end of the cycle, while
            // the body pushes off and flies over them, and while they are
            // down they stay over the ground.
            let hl0 = foot(phase + 0.5, 5, 22), hr0 = foot(phase + 0.5, 5, 22)
            let fl0 = foot(phase + 0.5, 5, 22), fr0 = foot(phase + 0.5, 5, 22)
            p.hl = V3(p.hl.x + hl0.x, 11, p.hl.z + hl0.z)
            p.hr = V3(p.hr.x + hr0.x, -11, p.hr.z + hr0.z)
            p.fl = V3(p.fl.x + fl0.x, 9, p.fl.z + fl0.z)
            p.fr = V3(p.fr.x + fr0.x, -9, p.fr.z + fr0.z)
        case .run:
            // Faster, higher hops.
            let hop = max(0, sin(w))
            p.lift = hop * 11.0
            p.hip.z += hop * 4.5
            p.chest.z += hop * 6.0
            p.head.z += hop * 7.0
            p.squash = -hop * 0.14
            // The feet are on the ground only at the end of the cycle, while
            // the body pushes off and flies over them, and while they are
            // down they stay over the ground.
            let hl0 = foot(phase + 0.5, 8, 26), hr0 = foot(phase + 0.5, 8, 26)
            let fl0 = foot(phase + 0.5, 5, 26), fr0 = foot(phase + 0.5, 5, 26)
            p.hl = V3(-12 + hop * 8 + hl0.x, 11, 3 + hl0.z)
            p.hr = V3(-12 + hop * 8 + hr0.x, -11, 3 + hr0.z)
            p.fl = V3(12 + fl0.x, 9, 3 + fl0.z)
            p.fr = V3(12 + fr0.x, -9, 3 + fr0.z)
        case .sit:
            p.hip = V3(-16, 0, 17); p.chest = V3(7, 0, 26); p.head = V3(22, 0, 36)
            p.headPitch = -0.16
        case .sleep, .lieDown:
            // A frog rests flat on the ground, legs tucked.
            p.hip = V3(-16, 0, 13); p.chest = V3(7, 0, 15); p.head = V3(22, 0, 17 + breathe * 0.4)
            p.headPitch = 0.12
            p.hipR = 14; p.chestR = 14.5
            p.hl = V3(-8, 12, 2); p.hr = V3(-8, -12, 2)
        case .leftPaw, .rightPaw, .bothPaws:
            // A frog's long tongue lashes out at whatever was clicked.
            let k = t < 0.09 ? t / 0.09 : max(0, 1 - (t - 0.09) / 0.3)
            if act != .rightPaw { p.fl = V3(12 + k * 12, 9, 3 + k * 8) }
            if act != .leftPaw { p.fr = V3(12 + k * 12, -9, 3 + k * 8) }
            p.head.x += k * 3
        case .meow, .purr:
            let k = smooth(t / 0.12) * (1 - smooth((t - 0.75) / 0.25))
            p.mouth = k
            p.head.z += 4 * k
            p.headPitch = -0.16 * k
            p.chest.z += 2 * k
        case .roll:
            p.rollY = rollAngle
            p.hip = V3(-14, 0, 18); p.chest = V3(6, 0, 20); p.head = V3(20, 0, 23)
        case .stretch, .wake:
            let k = sin(min(1, t) * .pi)
            p.chest.z += 5 * k; p.head.z += 8 * k; p.headPitch = -0.24 * k
        case .loading:
            p.headRoll = sin(time * 2.6) * 0.16
        default:
            // Breathing: the whole body swells gently.
            p.chest.z += breathe * 0.9
            p.hip.z += breathe * 0.5
            p.squash = breathe * 0.03
        }
        let look = wrapAngle(-.pi / 2 - heading)
        if act == .idle || act == .walk || act == .run {
            p.headYaw = max(-0.2, min(0.2, look))
        }
        return p
    }

    /// The squirrel body plan: an upright torso perched on the haunches, with the
    /// front paws held at the chest and a huge bushy tail arched over the back.
    private func squirrelTarget() -> Pose {
        var p = Pose()
        p.hip = V3(-9, 0, 24)
        p.chest = V3(5, 0, 48)
        p.head = V3(11, 0, 66)
        p.headPitch = 0.06
        p.headRoll = 0
        p.headYaw = 0
        p.earBack = 0
        p.fl = V3(9, 6, 36); p.fr = V3(9, -6, 36)
        p.hl = V3(-7, 8, 4); p.hr = V3(-7, -8, 4)
        p.tailBase = V3(-13, 0, 24)
        // The tail sweeps up and forward over the back, ending in a plume above the head.
        p.tailUp = 1.38
        p.tailCurl = 0.24
        p.tailSide = 0
        p.tailSideCurl = 0
        p.tailWave = 0.22
        p.hipR = 16.5
        p.chestR = 15.0
        p.squash = 0
        p.lift = 0
        p.eyeOpen = 1

        let w: Float = phase * 2 * .pi
        let breathe = sin(time * 2.4)
        switch act {
        case .walk, .drag:
            // Squirrels scamper with a quick vertical bob.
            let bob = abs(sin(w * 2))
            p.chest.z += bob * 2.6
            p.head.z += bob * 3.0
            p.hip.z += bob * 1.4
            p.head.x += sin(w * 2 + 0.5) * 1.2
            p.squash = sin(w * 2) * 0.03
            // The hind feet carry the animal, so they step: they are planted
            // while the body moves over them, and they lift and reach forward
            // in the rest of the cycle. The front paws stay tucked at the chest.
            let hl0 = legStep(phase, groundDrift(), stanceShare, 5)
            let hr0 = legStep(phase + 0.5, groundDrift(), stanceShare, 5)
            p.hl = V3(p.hl.x + hl0.x, p.hl.y, p.hl.z + hl0.z)
            p.hr = V3(p.hr.x + hr0.x, p.hr.y, p.hr.z + hr0.z)
        case .run:
            let bob = abs(sin(w * 2))
            p.lift = bob * 3.0
            p.chest.z += bob * 3.4
            p.head.z += bob * 4.0
            // The hind feet carry the animal, so they step: they are planted
            // while the body moves over them, and they lift and reach forward
            // in the rest of the cycle.
            let hl0 = legStep(phase, groundDrift(), stanceShare, 6)
            let hr0 = legStep(phase + 0.5, groundDrift(), stanceShare, 6)
            p.hl = V3(p.hl.x + hl0.x, p.hl.y, p.hl.z + hl0.z)
            p.hr = V3(p.hr.x + hr0.x, p.hr.y, p.hr.z + hr0.z)
            p.squash = sin(w * 2) * 0.04
        case .sit:
            p.hip = V3(-9, 0, 22); p.chest = V3(5, 0, 44); p.head = V3(11, 0, 60)
        case .sleep, .lieDown:
            // A squirrel curls up, tail wrapped over its nose.
            p.hip = V3(-8, 0, 14); p.chest = V3(4, 0, 20); p.head = V3(10, 0, 26 + breathe * 0.5)
            p.headPitch = 0.16
            p.hipR = 15; p.chestR = 14
            p.tailUp = 1.5
        case .leftPaw, .rightPaw, .bothPaws:
            // A squirrel nibbles: the front paws come up to the mouth.
            let k = t < 0.08 ? t / 0.08 : max(0, 1 - (t - 0.08) / 0.32)
            p.fl = V3(14, 5, 48 + k * 6); p.fr = V3(14, -5, 48 + k * 6)
            p.head.z += k * 2
            p.headPitch = -0.12 * k
        case .meow, .purr:
            let k = smooth(t / 0.12) * (1 - smooth((t - 0.75) / 0.25))
            p.mouth = k
            p.head.z += 4 * k
            p.headPitch = -0.16 * k
        case .roll:
            p.rollY = rollAngle
            p.hip = V3(-8, 0, 20); p.chest = V3(4, 0, 22); p.head = V3(10, 0, 26)
        case .stretch, .wake:
            let k = sin(min(1, t) * .pi)
            p.chest.z += 5 * k; p.head.z += 9 * k; p.headPitch = -0.2 * k
            p.tailUp += 0.3 * k
        case .loading:
            p.headRoll = sin(time * 2.6) * 0.16
        default:
            p.chest.z += breathe * 0.8
            p.head.z += breathe * 0.5
            p.tailSide = sin(time * 1.3) * 0.2
        }
        let look = wrapAngle(-.pi / 2 - heading)
        if act == .idle || act == .walk || act == .run {
            p.headYaw = max(-0.24, min(0.24, look))
        }
        return p
    }

    /// The giraffe body plan: a tall body on very long legs, with a very long neck.
    /// The head rides high above everything else, which is the whole point of a giraffe.
    private func giraffeTarget() -> Pose {
        var p = Pose()
        p.hip = V3(-14, 0, 52)
        p.chest = V3(10, 0, 58)
        p.head = V3(24, 0, 122)
        p.headPitch = 0.12
        p.headRoll = 0
        p.headYaw = 0
        p.earBack = 0
        p.fl = V3(12, 7, 5); p.fr = V3(12, -7, 5)
        p.hl = V3(-16, 7.5, 5); p.hr = V3(-16, -7.5, 5)
        p.tailBase = V3(-13, 0, 14)
        p.tailUp = 0.55
        p.tailCurl = 0.10
        p.tailSide = 0
        p.tailSideCurl = 0
        p.tailWave = 0.30
        p.hipR = 13.5
        p.chestR = 13.0
        p.squash = 0
        p.lift = 0
        p.eyeOpen = 1

        let w: Float = phase * 2 * .pi
        let breathe = sin(time * 2.0)
        switch act {
        case .walk, .drag:
            // A giraffe's long legs stride in a slow, wide, rolling walk.
            let bob = sin(w * 2) * 1.4
            p.fl += foot(phase, 6, 18); p.hr += foot(phase + 0.08, 5, 18)
            p.fr += foot(phase + 0.5, 6, 18); p.hl += foot(phase + 0.58, 5, 18)
            p.hip.z += bob; p.chest.z -= bob * 0.6; p.head.z -= bob * 0.4
            p.squash = sin(w * 2 + 0.5) * 0.02
        case .run:
            let s = sin(w), c = cos(w)
            p.hip.z += c * 3.0; p.chest.z -= c * 2.0; p.head.z -= c * 1.5
            // The body is lifted through the flight phase, so it is on the
            // ground at every landing.
            p.lift = flightLift([phase, phase + 0.5, phase + 0.58, phase + 0.08], stanceOf(40), 4.0)
            let fl = foot(phase, 8, 40), fr = foot(phase + 0.5, 8, 40)
            let hl = foot(phase + 0.58, 6, 38), hr = foot(phase + 0.08, 6, 38)
            p.fl = V3(13 + fl.x, 7, 5 + fl.z); p.fr = V3(13 + fr.x, -7, 5 + fr.z)
            p.hl = V3(-15 + hl.x, 7.5, 5 + hl.z); p.hr = V3(-15 + hr.x, -7.5, 5 + hr.z)
            p.squash = s * 0.03
        case .sit:
            // A giraffe folds its long legs under its body.
            p.hip = V3(-13, 0, 30); p.chest = V3(9, 0, 44); p.head = V3(24, 0, 92)
            p.headPitch = 0.04
            p.fl = V3(10, 6, 5); p.fr = V3(10, -6, 5)
            p.hl = V3(0, 10, 5); p.hr = V3(0, -10, 5)
        case .sleep, .lieDown:
            // A giraffe folds its neck down to the ground to sleep.
            p.hip = V3(-14, 0, 22); p.chest = V3(10, 0, 26); p.head = V3(30, 0, 32 + breathe * 0.6)
            p.headPitch = 0.30
            p.hipR = 13; p.chestR = 13.5
        case .leftPaw, .rightPaw, .bothPaws:
            let k = t < 0.09 ? t / 0.09 : max(0, 1 - (t - 0.09) / 0.3)
            if act != .rightPaw { p.fl = V3(18 + k * 4, 6, 5 + k * 10) }
            if act != .leftPaw { p.fr = V3(18 + k * 4, -6, 5 + k * 10) }
            p.head.x += k * 3
        case .meow, .purr:
            let k = smooth(t / 0.12) * (1 - smooth((t - 0.8) / 0.25))
            p.mouth = k
            p.head.x += 3 * k
            p.head.z += 4 * k
            p.headPitch = 0.10 - 0.2 * k
        case .roll:
            p.rollY = rollAngle
            p.hip = V3(-10, 0, 24); p.chest = V3(8, 0, 26); p.head = V3(20, 0, 30)
        case .stretch, .wake:
            let k = sin(min(1, t) * .pi)
            p.chest.z += 4 * k; p.head.z += 10 * k
            p.headPitch = 0.10 - 0.16 * k
        case .loading:
            p.headRoll = sin(time * 2.6) * 0.14
        default:
            p.chest.z += breathe * 0.6
            p.head.z += breathe * 0.3
        }
        let look = wrapAngle(-.pi / 2 - heading)
        if act == .idle || act == .walk || act == .run {
            p.headYaw = max(-0.22, min(0.22, look))
        }
        return p
    }

    /// Catalogue animals keep their own body plan when they sit or lie down.
    /// The generic sit pose is a cat, which would turn a cow, a spider or a
    /// fish into the same upright blob.
    private func catalogSit(_ p: inout Pose, loaf: Bool) {
        let b = sin(time * 2.1)
        switch catalogAspect {
        case .fish, .cetacean, .serpent, .jelly, .cephalopod:
            // These animals do not sit up. They only settle a little lower.
            let drop: Float = loaf ? 4 : 1.5
            p.hip.z -= drop; p.chest.z -= drop; p.head.z -= drop
        case .arachnid, .insect:
            let drop: Float = loaf ? 5 : 2
            p.hip.z -= drop; p.chest.z -= drop; p.head.z -= drop * 0.8
        case .bird:
            let drop: Float = loaf ? 10 : 6
            p.hip.z -= drop; p.chest.z -= drop * 0.7; p.head.z -= drop * 0.45
            p.hl.z = 5; p.hr.z = 5
        default:
            if catalogGait == .hop && catalogProfile.extras.contains(.pouches) {
                // A kangaroo sits on its haunches with the tail braced behind.
                p.hip = V3(-6, 0, 18 + b * 0.3)
                p.chest = V3(2, 0, 40 + b * 0.4)
                p.head = V3(8, 0, 60 + b * 0.5)
                p.hipR = 12.4; p.chestR = 9.8
                p.hl = V3(-2, 10, 5); p.hr = V3(-2, -10, 5)
                p.fl = V3(10, 4, 28); p.fr = V3(10, -4, 28)
                p.tailUp = -0.72; p.tailCurl = 0.02
            } else {
                // A four-legged animal lowers its hindquarters and keeps its
                // own body thickness, rather than sitting up like a cat.
                let bodyGirth = min(catalogProfile.girth, 1.20)
                let long = catalogProfile.bodyLen
                p.hip = V3(-14 * long, 0, loaf ? 16 : 20)
                p.chest = V3(8 * long, 0, loaf ? 16 : 28 + b * 0.4)
                p.head = V3(20 * long, 0, loaf ? 22 : 46 + b * 0.5 + (catalogProfile.neck - 1) * 14)
                p.hipR = 14.5 * bodyGirth; p.chestR = 13.5 * bodyGirth
                p.fl = V3(12, 7, 5); p.fr = V3(12, -7, 5)
                p.hl = V3(loaf ? -8 : -4, 10, 5); p.hr = V3(loaf ? -8 : -4, -10, 5)
                if catalogProfile.head == .flat && catalogProfile.gait == .waddle {
                    p.hip = V3(-24, 0, loaf ? 16 : 20); p.chest = V3(8, 0, loaf ? 16 : 22)
                    p.head = V3(28, 0, loaf ? 22 : 30)
                    p.hipR = 16.0; p.chestR = 15.4
                }
                if catalogProfile.legs == .hoofed && catalogProfile.tailLen >= 1.0 {
                    p.tailUp = -1.05; p.tailCurl = 0.03
                } else {
                    p.tailUp = loaf ? 0.05 : 0.35
                }
            }
        }
        if loaf {
            p.headPitch = 0.12
            p.eyeOpen = 0.15
        }
    }

    /// The catalogue body plan: one parameterised pose driven by the species' gait.
    ///
    /// Every catalogue species shares this skeleton. The gait decides how the
    /// body moves, and the profile's proportions decide how it is built.
    private func catalogTarget() -> Pose {
        var p = Pose()
        let w: Float = phase * 2 * .pi
        // A small animal breathes faster than a large one: a mouse's chest
        // moves several times a second and an elephant's a fraction of a
        // time. The rate is scaled by the animal's own size, so the breathing
        // is what tells a mouse from a cow even when they stand still.
        let bodyScale = max(0.35, min(1.6, (catalogProfile.legLen + catalogProfile.bodyLen + catalogProfile.girth) / 3))
        let breatheRate: Float = 2.3 / bodyScale
        let breathe = sin(time * breatheRate)
        // The profile's proportions scale the body: how long it is, how thick it is,
        // how high the neck rides and how long the legs are.
        let bodyLen = catalogProfile.bodyLen, girth = catalogProfile.girth
        let legLen = catalogProfile.legLen, neckLen = catalogProfile.neck

        // A horizontal swimmer lies flat; a serpent lies even flatter; the rest stand.
        switch catalogAspect {
        case .fish, .cetacean:
            if catalogProfile.extras.contains(.upright) {
                // A seahorse holds its body upright, with the head at the top
                // and a prehensile tail curling down toward the ground.
                p.hip = V3(-2, 0, 22); p.chest = V3(2, 0, 38); p.head = V3(8, 0, 54)
                p.headPitch = 0.18
                p.hipR = 8.5 * girth; p.chestR = 10.5 * girth
                p.tailUp = -1.15; p.tailCurl = 0.55; p.tailWave = 0.2
                p.fl = V3(6, 5, 18); p.fr = V3(6, -5, 18)
                p.hl = V3(-4, 5, 10); p.hr = V3(-4, -5, 10)
            } else {
                p.hip = V3(-18 * bodyLen, 0, 26); p.chest = V3(10 * bodyLen, 0, 29); p.head = V3(26 * bodyLen, 0, 30)
                p.headPitch = 0.04
                p.hipR = 15.5 * girth; p.chestR = 17.5 * girth
                p.tailUp = 0.25; p.tailCurl = 0.05; p.tailWave = 0.55
                p.fl = V3(12, 8, 4); p.fr = V3(12, -8, 4)
                p.hl = V3(-14, 8, 4); p.hr = V3(-14, -8, 4)
            }
        case .serpent:
            p.hip = V3(-18 * bodyLen, 0, 14); p.chest = V3(10 * bodyLen, 0, 15); p.head = V3(24 * bodyLen, 0, 17)
            p.headPitch = 0.06
            p.hipR = 12.5 * girth; p.chestR = 13.0 * girth
            p.tailUp = 0.12; p.tailCurl = 0.06; p.tailWave = 0.7
            p.fl = V3(10, 9, 3); p.fr = V3(10, -9, 3)
            p.hl = V3(-14, 9, 3); p.hr = V3(-14, -9, 3)
            if !catalogProfile.extras.contains(.limbless) {
                // A lizard stands on four legs, higher than a snake, so the
                // legs can read instead of disappearing into a ground-hugging tube.
                p.hip.z += 10; p.chest.z += 10; p.head.z += 11
                p.hipR = 11.2 * girth; p.chestR = 10.4 * girth
            }
        case .jelly:
            p.hip = V3(-6, 0, 16); p.chest = V3(4, 0, 30); p.head = V3(4, 0, 32)
            p.headPitch = 0.0
            p.hipR = 9 * girth; p.chestR = 10 * girth
            p.tailUp = 0; p.tailCurl = 0
            p.eyeOpen = 0
            p.fl = V3(4, 6, 12); p.fr = V3(4, -6, 12)
            p.hl = V3(-4, 6, 10); p.hr = V3(-4, -6, 10)
        case .arachnid, .insect:
            if catalogProfile.extras.contains(.claws) && !catalogProfile.extras.contains(.stinger) {
                // A lobster lies long and low, with the claws held in front.
                p.hip = V3(-16 * bodyLen, 0, 16); p.chest = V3(8 * bodyLen, 0, 17); p.head = V3(20 * bodyLen, 0, 18)
                p.hipR = 7.2 * min(girth, 1.05); p.chestR = 7.6 * min(girth, 1.05)
            } else if catalogProfile.extras.contains(.stinger) {
                p.hip = V3(-12 * bodyLen, 0, 15); p.chest = V3(8 * bodyLen, 0, 16); p.head = V3(18 * bodyLen, 0, 17)
                p.hipR = 7.6 * min(girth, 1.05); p.chestR = 7.8 * min(girth, 1.05)
            } else if catalogAspect == .arachnid {
                // A spider carries a round abdomen behind a smaller front body.
                p.hip = V3(-12, 0, 18); p.chest = V3(4, 0, 20); p.head = V3(12, 0, 20)
                p.hipR = 9.2 * min(girth, 1.0); p.chestR = 6.4 * min(girth, 1.0)
            } else {
                p.hip = V3(-10 * bodyLen, 0, 16); p.chest = V3(6 * bodyLen, 0, 17); p.head = V3(14 * bodyLen, 0, 18)
                p.hipR = 7.2 * min(girth, 1.0); p.chestR = 6.6 * min(girth, 1.0)
            }
            p.headPitch = 0.04
            p.hip.z += 6; p.chest.z += 6; p.head.z += 6
            p.tailUp = 0.1; p.tailCurl = 0.05
            p.fl = V3(8, 9, 3); p.fr = V3(8, -9, 3)
            p.hl = V3(-9, 9, 3); p.hr = V3(-9, -9, 3)
        case .cephalopod:
            // An octopus sits as a rounded mantle, with the arms hanging down
            // rather than standing on four mammal legs.
            p.hip = V3(-3, 0, 26); p.chest = V3(3, 0, 34); p.head = V3(5, 0, 40)
            p.headPitch = 0.02
            p.hipR = 12.5 * min(girth, 1.18); p.chestR = 13.5 * min(girth, 1.18)
            p.tailUp = 0; p.tailCurl = 0
            p.fl = V3(6, 8, 8); p.fr = V3(6, -8, 8)
            p.hl = V3(-6, 8, 8); p.hr = V3(-6, -8, 8)
        case .bird:
            // A bird stands on two legs, with the body held more upright than
            // a mammal and the tail pointing back rather than curled over it.
            let stand = (legLen - 1) * 20
            p.hip = V3(-8 * bodyLen, 0, 30 + stand)
            p.chest = V3(6 * bodyLen, 0, 40 + stand)
            // The head clears the chest by the length of the neck, so a swan
            // shows a neck and a sparrow does not.
            let neckGap = catalogProfile.neckGap
            p.head = V3(14 * bodyLen, 0, 54 + stand + neckGap)
            p.headPitch = 0.04
            let bodyGirth = min(girth, 1.18)
            p.hipR = 12.4 * bodyGirth; p.chestR = 12.8 * bodyGirth
            p.fl = V3(4, 5, 28); p.fr = V3(4, -5, 28)
            p.hl = V3(-2, 6.5, 5); p.hr = V3(-2, -6.5, 5)
            p.tailUp = 0.16; p.tailCurl = 0.02; p.tailWave = 0.06
            if neckLen > 1.6 {
                // A swan, flamingo or ostrich keeps a level body, with the
                // long neck rising from the chest rather than stacking the
                // whole animal into one upright column.
                p.hip = V3(-18 * bodyLen, 0, 24 + stand)
                p.chest = V3(10 * bodyLen, 0, 28 + stand)
                // The neck rises in an S from the chest, so the head is set
                // well above the body and the neck reads as a neck. The gap
                // between the chest and the head has to clear the chest's
                // own thickness, or the neck is hidden behind the head.
                let birdGap = max(0, (neckLen - 1.6) * 30)
                p.head = V3(16 * bodyLen, 0, 62 + stand + birdGap)
                p.headPitch = 0.02
                p.hipR = 13.2 * bodyGirth; p.chestR = 11.6 * bodyGirth
                p.hl = V3(-6, 6.5, 5); p.hr = V3(-6, -6.5, 5)
            }
        default:
            // A four-legged animal stands on four legs. Longer legs raise the body,
            // which is what makes an ostrich tall and a mouse low.
            // A heavy body has to sit higher, or the belly swallows the legs.
            let stand = (legLen - 1) * 22 + max(0, min(girth, 1.20) - 1.0) * 10 + (legLen < 0.75 ? 14 : 0)
            p.hip = V3(-17 * bodyLen, 0, 30 + stand); p.chest = V3(11 * bodyLen, 0, 31 + stand)
            // The head has to clear the chest by the length of the neck, or
            // the neck is hidden behind the head and the animal has no neck
            // at all. The head's own radius is what it has to clear, so a
            // big-headed animal needs a higher head to show the same neck.
            let neckGap = catalogProfile.neckGap
            p.head = V3(23 * bodyLen, 0, 54 + stand + neckGap)
            p.headPitch = 0.24
            // Keep the torso from swelling so far that it swallows the legs.
            let bodyGirth = min(girth, 1.20)
            p.hipR = 14.5 * bodyGirth; p.chestR = 13.5 * bodyGirth
            p.fl = V3(13, 7, 5); p.fr = V3(13, -7, 5)
            p.hl = V3(-20, 7.5, 5); p.hr = V3(-20, -7.5, 5)
            if catalogProfile.aspect == .quadruped && catalogProfile.muzzle == .long && catalogProfile.ears == .tiny && catalogProfile.legLen < 0.6 {
                // A mole stands low, with the snout out front and the big
                // digging paws planted ahead of the chest.
                p.headPitch = 0.02
            }
            if catalogProfile.ears == .tiny && catalogProfile.head == .round && catalogProfile.muzzle == .blunt && catalogProfile.girth >= 1.14 && catalogProfile.tailLen < 0.4 {
                // A sloth hangs its long arms forward and out from a rounded body.
                p.chest.z += 2; p.head.z += 2
            }
            p.tailUp = 0.98; p.tailCurl = 0.135; p.tailWave = 0.1
            // A horse or a cow carries the tail down, not curled over the back
            // like a cat. A kangaroo stands on its hind legs with the tail
            // braced on the ground.
            if catalogProfile.legs == .hoofed && catalogProfile.tailLen >= 1.0 {
                p.tailUp = -1.12; p.tailCurl = 0.03
            }
            if catalogProfile.extras.contains(.hump) {
                // A camel carries the head high on a long neck, so the hump
                // and the neck both break the outline.
                p.head = V3(18 * bodyLen, 0, 64 + stand + (neckLen - 1) * 22)
                p.headPitch = 0.08
            }
            if catalogProfile.extras.contains(.mane) && !catalogProfile.extras.contains(.ruff) {
                // A horse holds the neck high and the head forward.
                p.chest.z += 4
                p.head = V3(26 * bodyLen, 0, 70 + stand + (neckLen - 1) * 18)
                p.headPitch = 0.10
            }
            if catalogProfile.head == .flat && catalogProfile.gait == .waddle && catalogAspect == .quadruped {
                // A hippo is a long barrel on short legs, with the heavy head
                // carried low and forward so the muzzle can read.
                p.hip = V3(-34, 0, 34); p.chest = V3(6, 0, 35); p.head = V3(38, 0, 38)
                p.headPitch = 0.02
                p.hipR = 14.4; p.chestR = 13.8
                p.fl = V3(16, 9.0, 5); p.fr = V3(16, -9.0, 5)
                p.hl = V3(-28, 9.5, 5); p.hr = V3(-28, -9.5, 5)
                p.tailUp = 0.15; p.tailCurl = 0.04
            }
            if catalogGait == .hop && catalogProfile.extras.contains(.pouches) {
                // A kangaroo stands on thick hind legs, with the chest high
                // and the small forepaws held in front of the belly.
                p.hip = V3(-10, 0, 28 + stand); p.chest = V3(0, 0, 52 + stand)
                p.head = V3(8, 0, 72 + stand + (neckLen - 1) * 12)
                p.headPitch = 0.04
                p.hipR = 12.2; p.chestR = 9.6
                p.hl = V3(-8, 11.0, 5); p.hr = V3(-8, -11.0, 5)
                p.fl = V3(11, 4.0, 36); p.fr = V3(11, -4.0, 36)
                p.tailUp = -0.78; p.tailCurl = 0.01
            } else if catalogGait == .hop && catalogProfile.ears == .bigEars && catalogProfile.bodyLen < 0.9 {
                // A jerboa hops on its hind legs, with the small forepaws
                // held up in front of its chest like a kangaroo's. A rabbit
                // hops too, but on all four feet.
                p.hip = V3(-8, 0, 30 + stand); p.chest = V3(0, 0, 50 + stand)
                p.head = V3(8, 0, 68 + stand + (neckLen - 1) * 12)
                p.headPitch = 0.04
                p.hipR = 11.0; p.chestR = 9.0
                p.hl = V3(-7, 9.0, 5); p.hr = V3(-7, -9.0, 5)
                p.fl = V3(10, 3.5, 34); p.fr = V3(10, -3.5, 34)
                p.tailUp = -0.62; p.tailCurl = 0.02
            }
        }
        // The gait decides the motion.
        switch catalogGait {
        case .walk:
            // The stride has to suit the animal's legs: a horse covers the
            // ground in long strides and a mouse in short ones, so the reach
            // is scaled by the length of the leg.
            let reach: Float = 22 * (0.55 + 0.45 * legLen)
            p.fl += foot(phase, 8, reach); p.hr += foot(phase + 0.08, 7, reach)
            p.fr += foot(phase + 0.5, 8, reach); p.hl += foot(phase + 0.58, 7, reach)
            let bob = sin(w * 2) * 1.6
            p.hip.z += bob; p.chest.z -= bob * 0.6; p.head.z -= bob * 0.5
            p.head.x += sin(w * 2 + 0.6) * 0.9
            p.hip.y = sin(w) * 1.2; p.chest.y = -sin(w)
            // A horse or a cow keeps the tail hanging while it walks. Other
            // walkers carry it up, the way a cat does.
            if catalogProfile.legs == .hoofed && catalogProfile.tailLen >= 1.0 {
                p.tailUp = -1.08 + sin(w * 2) * 0.04; p.tailSide = sin(w) * 0.22
                p.tailCurl = 0.03; p.tailWave = 0.08
            } else if catalogGait == .hop && catalogProfile.extras.contains(.pouches) {
                p.tailUp = -0.70; p.tailSide = sin(w) * 0.12
                p.tailCurl = 0.01; p.tailWave = 0.04
            } else {
                p.tailUp = 0.95 + sin(w * 2) * 0.07; p.tailSide = sin(w) * 0.32
                p.tailCurl = 0.15; p.tailWave = 0.14
            }
            p.squash = sin(w * 2 + 0.5) * 0.022
        case .trot:
            // A two-beat diagonal pace: the left front and the right hind
            // move together, and the right front and the left hind move
            // together. A horse trots this way, and it is what tells a
            // horse from a cow at a glance.
            let reach: Float = 24 * (0.55 + 0.45 * legLen)
            p.fl += foot(phase, 6, reach); p.hr += foot(phase + 0.5, 6, reach)
            p.fr += foot(phase + 0.5, 6, reach); p.hl += foot(phase, 6, reach)
            // The trot bounces the body twice for every stride.
            let bob = sin(w * 2) * 2.4
            p.hip.z += bob; p.chest.z -= bob * 0.6; p.head.z -= bob * 0.5
            p.head.x += sin(w * 2 + 0.6) * 1.2
            p.hip.y = sin(w) * 0.6; p.chest.y = -sin(w) * 0.5
            p.tailUp = 0.95 + sin(w * 2) * 0.06; p.tailSide = sin(w) * 0.24
            p.tailCurl = 0.14; p.tailWave = 0.12; p.squash = sin(w * 2 + 0.5) * 0.02
        case .scamper:
            // Small, fast, jittery: many tiny steps and a quick body tremble.
            // The feet cycle faster than the body, so each one has to give
            // back the distance the body covers in one of its own cycles. The
            // leg has to be long enough for that, or the foot only touches
            // the ground for a moment and skates.
            let sc: Float = 2.6
            let reach = max(14, (speed > 0 ? speed / max(0.2, gait) : 0) / sc * stanceShare)
            // The feet cycle several times in one body cycle, so they are
            // measured from the continuous cycle count rather than from the
            // phase, which wraps at the end of every body cycle.
            let c = cycles * sc
            p.fl += foot(c, 4, reach, sc); p.hr += foot(c + 0.08, 4, reach, sc)
            p.fr += foot(c + 0.5, 4, reach, sc); p.hl += foot(c + 0.58, 4, reach, sc)
            p.hip.z += sin(w * 6) * 0.7; p.chest.z += sin(w * 6 + 1) * 0.7
            p.head.z += sin(w * 6 + 0.5) * 0.9
            p.tailSide = sin(w * 3) * 0.4
            p.squash = sin(w * 6) * 0.02
        case .waddle:
            // A rolling side-to-side sway, the way a duck or a hippo moves.
            let roll = sin(w)
            p.hip.y += roll * 3.2; p.chest.y -= roll * 3.2; p.head.y += roll * 4.5
            p.hip.z += abs(roll) * 1.6; p.chest.z += abs(roll) * 1.2
            p.headRoll = roll * 0.10
            // The waddle rolls the body from side to side, and the feet
            // shuffle sideways with it. The feet also have to give back the
            // forward travel, or they skate along the ground behind the
            // animal.
            let rollBack = groundDrift() * frac(phase)
            let fl0 = foot(phase, 3, 20), fr0 = foot(phase + 0.5, 3, 20)
            let hl0 = foot(phase + 0.5, 3, 20), hr0 = foot(phase, 3, 20)
            p.fl = V3(p.fl.x + fl0.x, p.fl.y - rollBack, p.fl.z + fl0.z)
            p.fr = V3(p.fr.x + fr0.x, p.fr.y - rollBack, p.fr.z + fr0.z)
            p.hl = V3(p.hl.x + hl0.x, p.hl.y - rollBack, p.hl.z + hl0.z)
            p.hr = V3(p.hr.x + hr0.x, p.hr.y - rollBack, p.hr.z + hr0.z)
            p.tailSide = roll * 0.3
            p.squash = roll * 0.03
            if catalogAspect == .bird {
                // A wading bird lifts its head with every step and holds it
                // still in between, which is what makes a duck look like a
                // duck rather than a ball on a stick.
                let step = max(0, sin(w))
                p.head.z += step * 4.0
                p.head.x += step * 1.6
                p.headPitch -= step * 0.12
                if catalogProfile.extras.contains(.bentBill) {
                    // A flamingo stands on one leg and tucks the other up
                    // under its body, and it swaps the legs every so often.
                    // This is the pose that tells a flamingo from every
                    // other wading bird.
                    //
                    // A bird's legs come from the hind joints, so it is one
                    // of those that is lifted, not one of the front ones.
                    let swap = sin(time * 0.55) > 0
                    // The standing leg stays on the ground and steps; the
                    // tucked one is drawn up under the body, with its knee
                    // folded, so it hangs clear of the ground.
                    if swap {
                        p.hr = V3(p.hr.x - 2, p.hr.y, p.hr.z + 30)
                    } else {
                        p.hl = V3(p.hl.x - 2, p.hl.y, p.hl.z + 30)
                    }
                    // The body leans a little over the standing leg, the
                    // way a bird balances on one leg.
                    p.hip.y += swap ? -1.6 : 1.6
                    p.chest.y += swap ? 1.2 : -1.2
                }
            }
        case .slither:
            // An S-wave runs from the head down the body.
            //
            // The wave itself is drawn along the spine by the rig, so the
            // pose only has to carry the head and the tail, which are the
            // ends of that wave. They move together with it, so the head
            // leads and the tail follows, and neither end is left behind.
            let a = sin(w * 2) * 5.5
            p.chest.y += a; p.head.y += a * 1.6; p.hip.y += a * 0.8
            p.headRoll = sin(w * 2 - 0.8) * 0.10
            p.head.x += sin(w * 2) * 1.5
            p.tailSide = sin(w * 2 - 1.4) * 0.5
            p.tailSideCurl = sin(w * 2 - 1.4) * 0.35
            p.squash = sin(w * 4) * 0.02
            // The legs are short and stay on the ground, so they step: they
            // are planted while the body moves over them, and they lift and
            // reach forward in the rest of the cycle.
            let fl0 = legStep(phase, groundDrift(), stanceShare, 4)
            let fr0 = legStep(phase + 0.5, groundDrift(), stanceShare, 4)
            let hl0 = legStep(phase + 0.5, groundDrift(), stanceShare, 4)
            let hr0 = legStep(phase, groundDrift(), stanceShare, 4)
            p.fl = V3(p.fl.x + fl0.x, p.fl.y, p.fl.z + fl0.z)
            p.fr = V3(p.fr.x + fr0.x, p.fr.y, p.fr.z + fr0.z)
            p.hl = V3(p.hl.x + hl0.x, p.hl.y, p.hl.z + hl0.z)
            p.hr = V3(p.hr.x + hr0.x, p.hr.y, p.hr.z + hr0.z)
        case .scuttle:
            // Many legs move in a travelling ripple, and the body rocks with them.
            let ripple = sin(w * 2)
            p.hip.y += ripple * 2.4; p.chest.y += ripple * 1.6; p.head.y += ripple * 3.6
            p.chest.z += abs(ripple) * 1.6; p.head.z += abs(ripple) * 2.0
            p.headRoll = ripple * 0.08
            p.tailSide = ripple * 0.35
            p.squash = ripple * 0.025
            if catalogProfile.extras.contains(.stinger) {
                // A scorpion sweeps its tail from side to side, and the
                // sweep is what keeps the sting ready. It is slower than
                // the ripple of the legs, because a tail is heavy.
                p.tailSide = sin(w * 1.0) * 0.85
                p.tailCurl = 0.05 + sin(w * 1.0 + 0.8) * 0.06
                p.tailUp = 0.3 + sin(w * 0.6) * 0.12
            }
            // The same rule for the many-legged animals: their legs step.
            let fl0 = legStep(phase, groundDrift(), stanceShare, 4)
            let fr0 = legStep(phase + 0.5, groundDrift(), stanceShare, 4)
            let hl0 = legStep(phase + 0.5, groundDrift(), stanceShare, 4)
            let hr0 = legStep(phase, groundDrift(), stanceShare, 4)
            p.fl = V3(p.fl.x + fl0.x, p.fl.y, p.fl.z + fl0.z)
            p.fr = V3(p.fr.x + fr0.x, p.fr.y, p.fr.z + fr0.z)
            p.hl = V3(p.hl.x + hl0.x, p.hl.y, p.hl.z + hl0.z)
            p.hr = V3(p.hr.x + hr0.x, p.hr.y, p.hr.z + hr0.z)
        case .flutter:
            // Wings beat fast; the body lifts and drops with them.
            let beat = sin(w * 4)
            p.lift = max(0, beat) * 4.0
            p.chest.z += abs(beat) * 1.4; p.head.z += abs(beat) * 2.0
            p.fl.z += max(0, beat) * 9; p.fr.z += max(0, -beat) * 9
            p.tailSide = sin(w * 2) * 0.25
            p.squash = beat * 0.03
        case .pulse:
            // A bell contracts and relaxes.
            //
            // An octopus works differently: it fills its mantle with water and
            // then pushes the water out through a funnel, which is what sends
            // it backwards through the sea. So the animal gathers itself,
            // squashes hard, and shoots backwards.
            if catalogAspect == .cephalopod {
                // The jet: the body contracts and the animal is pushed back.
                let jet = max(0, sin(w))
                p.squash = -jet * 0.22
                p.chest.z += jet * 2.0; p.hip.z += jet * 1.2
                p.chest.x -= jet * 7.0; p.hip.x -= jet * 6.0
                p.head.x -= jet * 8.0
                // The arms stream backwards as the water goes out.
                p.fl = V3(6 - jet * 5, 8, 8 + jet * 2)
                p.fr = V3(6 - jet * 5, -8, 8 + jet * 2)
                p.hl = V3(-6 - jet * 5, 8, 8 + jet * 2)
                p.hr = V3(-6 - jet * 5, -8, 8 + jet * 2)
                p.tailSide = sin(w * 2) * 0.2
            } else {
                let pulse = sin(w * 2)
                p.chest.z += pulse * 3.5; p.hip.z += pulse * 2.0
                p.squash = pulse * 0.14
                p.head.z += pulse * 1.5
            }
        case .swim:
            // A horizontal S-wave, the same idea as the fish but slower.
            let a = sin(w * 1.6) * 4.0
            p.chest.y += a; p.head.y += a * 1.5; p.hip.y += a * 0.9
            p.headRoll = sin(w * 1.6 - 0.8) * 0.10
            p.tailSide = sin(w * 1.6 - 1.4) * 0.35
            p.tailSideCurl = sin(w * 1.6 - 1.4) * 0.28
        case .hop:
            // Crouch, launch, glide, land.
            //
            // A jump has a flight phase: the animal pushes off, leaves the
            // ground entirely and comes back down. Lifting the body while
            // the feet stay planted is a bounce, not a jump, and it is what
            // the hop used to do.
            //
            // The cycle is in four parts: the crouch, where the body
            // gathers itself; the push-off, where it goes up; the flight,
            // where nothing touches the ground; and the landing, where the
            // feet take the weight again.
            let t = frac(phase)
            // The flight is the middle of the cycle. It is zero at the start
            // and at the end, so the animal is on the ground when it
            // starts and when it lands.
            let flight = smooth((t - 0.16) / 0.28) * smooth((0.84 - t) / 0.28)
            // A kangaroo and a jerboa bound much higher than a rabbit,
            // because they push off with their hind legs rather than
            // hopping on all four.
            let bound = catalogProfile.extras.contains(.pouches)
                || (catalogProfile.ears == .bigEars && catalogProfile.bodyLen < 0.9)
            let height: Float = bound ? 22.0 : 13.0
            p.lift = flight * height
            p.hip.z += flight * height * 0.42
            p.chest.z += flight * height * 0.68
            p.head.z += flight * height * 0.85
            // The animal stretches out as it rises and gathers itself as it
            // falls, which is what gives a jump its arc.
            p.squash = -flight * (bound ? 0.15 : 0.10)
            p.headPitch += flight * 0.10
            // The feet are moved by the shared helper, which is the one
            // rule every gait obeys: a planted foot does not move in the
            // world.
            //
            // The jump needs one thing the helper cannot do on its own.
            // The whole body is lifted by `lift`, and the lift applies to
            // every point, so the feet would rise with the body and the
            // animal would never leave the ground. The feet are therefore
            // taken down by the same amount, and then tucked up by a
            // little, so that during the flight they are clear of the
            // ground and during the stance they are exactly on it.
            let tuck: Float = flight * (bound ? 9.0 : 6.0)
            let drop = flight * height
            let hl0 = foot(phase + 0.5, 6, 24), hr0 = foot(phase + 0.5, 6, 24)
            let fl0 = foot(phase + 0.5, 6, 24), fr0 = foot(phase + 0.5, 6, 24)
            p.hl = V3(p.hl.x + hl0.x, p.hl.y, p.hl.z + hl0.z - drop + tuck)
            p.hr = V3(p.hr.x + hr0.x, p.hr.y, p.hr.z + hr0.z - drop + tuck)
            p.fl = V3(p.fl.x + fl0.x, p.fl.y, p.fl.z + fl0.z - drop + tuck)
            p.fr = V3(p.fr.x + fr0.x, p.fr.y, p.fr.z + fr0.z - drop + tuck)
        }

        // The action overrides the gait.
        switch act {
        case .idle, .purr, .meow, .leftPaw, .rightPaw, .bothPaws:
            p.head.z += breathe * 0.7; p.chest.z += breathe * 0.4
            p.tailUp += sin(time * 1.7) * 0.14; p.tailCurl += sin(time * 1.7 - 0.9) * 0.1
            p.tailSide = sin(time * 1.1) * 0.3
            if act == .meow {
                // The call: the head lifts and the mouth opens.
                let k = smooth(t / 0.12) * (1 - smooth((t - 0.8) / 0.25))
                p.mouth = k; p.headPitch += 0.3 * k; p.head.z += 3 * k; p.earBack = 0.35 * k
            } else if act == .purr {
                p.head.y = sin(time * 40) * 0.5; p.hip.y = -sin(time * 40) * 0.5
            }
        case .sit:
            catalogSit(&p, loaf: false)
        case .lieDown:
            catalogSit(&p, loaf: true)
        case .sleep:
            if t < 0.45 { catalogSit(&p, loaf: false) } else { catalogSit(&p, loaf: true) }
        case .loading:
            catalogSit(&p, loaf: false)
            p.headRoll = sin(time * 2.6) * 0.2; p.head.y = -sin(time * 2.6) * 2.5
        case .roll:
            p.rollY = rollAngle
            p.hip = V3(-6, 0, 21); p.chest = V3(6, 0, 23); p.head = V3(9, 0, 27)
            p.hipR = 18.5; p.chestR = 18
            p.headPitch = -0.7; p.earBack = 0.8; p.tuck = 1
            p.tailBase = V3(-13, 0, -4); p.tailUp = -1.2; p.tailCurl = 0.62; p.tailWave = 0
        case .wake:
            if t < 0.12 { loaf(&p) } else if t < 0.65 { bow(&p) }
        case .stretch:
            if t < 1.1 { bow(&p); p.tailUp += sin(time * 6) * 0.1 }
        case .dig:
            let dw = time * 13.0, l = max(0, sin(dw)), r = max(0, sin(dw + .pi))
            p.hip = V3(-14, 0, 38 + sin(dw * 2) * 1.2)
            p.chest = V3(14, 0, 23 - sin(dw * 2) * 1.0)
            p.head = V3(29, sin(dw * 0.5) * 2.5, 29 + sin(dw * 2) * 1.5)
            p.headPitch = -0.35; p.earBack = 0.25
            p.fl = V3(24 + sin(dw) * 10, 6.5, 5 + l * 10)
            p.fr = V3(24 + sin(dw + .pi) * 10, -6.5, 5 + r * 10)
            p.hl = V3(-18, 8, 5); p.hr = V3(-18, -8, 5)
            p.tailUp = 1.25; p.tailSide = sin(dw * 0.5) * 0.45
        case .fall:
            p.tailUp = 0.5
            if t < 0.8 { run(&p); p.head.z += 4 }
            else if t < 2.15 {
                let k = sin(time * 9) * 1.5
                p.rollX = .pi * 0.9; p.lift = 2
                p.hip = V3(-16, 0, 33); p.chest = V3(12, 0, 34); p.head = V3(34, 0, 37)
                p.headPitch = -0.85; p.headYaw = 0.35 * viewSide
                p.fl = V3(14 + k, 8, 1); p.fr = V3(10 - k, -8, 1)
                p.hl = V3(-20 - k, 8, 1); p.hr = V3(-16 + k, -8, 1)
                p.tailUp = 0; p.tailCurl = 0.02
            } else { loaf(&p); p.head.z += 8 }
        default:
            break
        }

        // Look toward the pointer, like the other animals do.
        let look = wrapAngle(-.pi / 2 - heading)
        if act == .idle || act == .walk || act == .run {
            p.headYaw = max(-0.25, min(0.25, look))
        }
        return p
    }

    /// The bird body plan: an upright body on two legs, with a bobbing head.
    /// A goose carries a long S-curved neck; a rooster is compact with a high tail.
    private func birdTarget() -> Pose {
        var p = Pose()

        // Torso: higher and more upright than a four-legged animal.
        if birdIsPenguin {
            p.hip = V3(-4, 0, 24)
            p.chest = V3(3, 0, 47)
            p.head = V3(6, 0, 68)
            p.hipR = 17.0
            p.chestR = 16.0
            p.headPitch = 0.06
        } else if birdIsOwl {
            p.hip = V3(-6, 0, 24)
            p.chest = V3(3, 0, 43)
            p.head = V3(5, 0, 61)
            p.hipR = 17.5
            p.chestR = 17.5
            p.headPitch = 0.04
        } else {
            p.hip = V3(-13, 0, 30)
            p.chest = V3(9, 0, isGoose ? 46 : 48)
            p.hipR = 15.5
            p.chestR = 16.5
            p.head = V3(isGoose ? 18 : 20, 0, isGoose ? 96 : 70)
            p.headPitch = isGoose ? 0.12 : 0.05
        }
        p.squash = 0
        p.lift = 0
        p.earBack = 0
        p.headRoll = 0
        p.headYaw = 0

        // Legs: birds stand on two legs, so the front pair is dropped.
        p.fl = V3(6, 6, 4); p.fr = V3(6, -6, 4)
        let footX: Float = (birdIsPenguin || birdIsOwl) ? -1 : -9
        p.hl = V3(footX, 7, 4); p.hr = V3(footX, -7, 4)

        // Tail feathers angle up behind the bird.
        p.tailBase = V3(-11, 0, 8)
        p.tailUp = isGoose ? 0.35 : 0.95
        p.tailCurl = 0.08
        p.tailSide = 0
        p.tailSideCurl = 0
        p.tailWave = 0.35
        p.eyeOpen = 1

        // A walking bird bobs its head and body with each step.
        let step: Float = phase * 2 * .pi
        var bob: Float = 0
        var stride: Float = 0
        switch act {
        case .walk, .drag:
            bob = Float(sin(step * 2)) * 2.2
            stride = Float(sin(step)) * 7
        case .run:
            bob = abs(Float(sin(step))) * 3.4
            stride = Float(sin(step)) * 10
        case .idle, .sit, .loading:
            bob = Float(sin(time * 2.2)) * 0.9
        case .sleep:
            bob = Float(sin(time * 1.4)) * 0.5
        default:
            bob = Float(sin(time * 2.4)) * 1.2
        }
        p.chest.z += bob
        p.head.z += bob * 1.6
        p.hip.z += bob * 0.3
        // The head leads the stride slightly, which is how birds actually walk.
        p.head.x += stride * 0.35
        p.chest.x += stride * 0.18
        // A bird's legs step in opposite directions, so each one has to give
        // back the distance the body covers, or the foot skates along the
        // branch. The leg only reaches a little, so the touch down is short.
        //
        // Each leg is planted for half of the cycle, so the shared helper is
        // asked for a half-length stance by running the foot at twice the rate.
        let fl0 = foot(phase * 2, 0, 9, 2), fr0 = foot(phase * 2 + 1, 0, 9, 2)
        let hl0 = foot(phase * 2 + 1, 0, 9, 2), hr0 = foot(phase * 2, 0, 9, 2)
        p.fl.x += stride + fl0.x; p.fr.x -= stride - fr0.x
        p.hl.x -= stride + hl0.x; p.hr.x += stride - hr0.x
        p.fl.z = max(0, sin(step) * 5); p.fr.z = max(0, sin(step + .pi) * 5)
        p.hl.z = max(0, sin(step + .pi) * 5); p.hr.z = max(0, sin(step) * 5)
        if birdIsPenguin && (act == .walk || act == .run) {
            let wad = sin(step)
            p.headRoll = wad * 0.22
            p.chest.y += wad * 2.5
            p.head.y += wad * 4.0
        }
        if birdIsOwl && act == .idle {
            p.headRoll = sin(time * 1.4) * 0.14
        }

        switch act {
        case .sit:
            // A sitting bird folds its legs under its body.
            if birdIsPenguin {
                p.hip = V3(-4, 0, 20); p.chest = V3(3, 0, 42); p.head = V3(6, 0, 62)
            } else if birdIsOwl {
                p.hip = V3(-5, 0, 20); p.chest = V3(3, 0, 39); p.head = V3(5, 0, 56)
            } else {
                p.hip = V3(-10, 0, 20); p.chest = V3(8, 0, isGoose ? 40 : 38)
                p.head = V3(isGoose ? 14 : 16, 0, isGoose ? 76 : 56)
            }
            p.fl = V3(12, 6, 4); p.fr = V3(12, -6, 4)
            p.hl = V3(2, 9, 4); p.hr = V3(2, -9, 4)
        case .lieDown:
            // Resting on the ground: the neck folds down and the body settles.
            p.hip = V3(-14, 0, 14); p.chest = V3(8, 0, isGoose ? 22 : 20)
            p.head = V3(isGoose ? 20 : 22, 0, isGoose ? 30 : 28)
            p.headPitch = isGoose ? 0.35 : 0.2
            p.hipR = 14.5; p.chestR = 15
        case .sleep:
            if t < 0.5 {
                p.hip = V3(-10, 0, 20); p.chest = V3(8, 0, isGoose ? 40 : 38)
                p.head = V3(isGoose ? 14 : 16, 0, isGoose ? 74 : 54)
                p.fl = V3(12, 6, 4); p.fr = V3(12, -6, 4)
                p.hl = V3(2, 9, 4); p.hr = V3(2, -9, 4)
            } else {
                p.hip = V3(-14, 0, 13); p.chest = V3(8, 0, isGoose ? 21 : 19)
                p.head = V3(isGoose ? 20 : 22, 0, isGoose ? 28 : 26)
                p.headPitch = isGoose ? 0.4 : 0.24
                p.hipR = 14; p.chestR = 14.5
            }
        case .wake:
            let k = smooth(t / 0.6)
            p.head.z += 10 * k
            p.headPitch = 0.2 - 0.14 * k
        case .stretch:
            // A bird stretches by standing tall and shaking out its wings.
            let k = sin(min(1, t) * .pi)
            p.chest.z += 5 * k
            p.head.z += 9 * k
            p.head.x += 3 * k
            p.tailUp += 0.25 * k
        case .meow:
            // A bird's call: the head thrusts forward and the beak opens.
            let k = smooth(t / 0.12) * (1 - smooth((t - 0.85) / 0.25))
            p.mouth = k
            p.head.x += 5 * k
            p.head.z += 4 * k
            p.headPitch = 0.05 - 0.2 * k
        case .purr:
            let k = smooth(t / 0.15) * (1 - smooth((t - 1.6) / 0.35))
            p.head.x += 4 * k
            p.head.z += 6 * k
            p.headPitch = 0.05 - 0.28 * k
        case .roll:
            p.rollY = rollAngle
            p.hip = V3(-8, 0, 22); p.chest = V3(8, 0, isGoose ? 28 : 26)
            p.head = V3(12, 0, isGoose ? 44 : 36)
            p.hipR = 15; p.chestR = 15
        case .loading:
            p.headRoll = sin(time * 2.6) * 0.16
            p.head.x += 3
        default:
            break
        }

        // Look toward the pointer, like the other animals do.
        let look = wrapAngle(-.pi / 2 - heading)
        if act == .idle || act == .walk || act == .run {
            p.headYaw = max(-0.3, min(0.3, look))
        }
        return p
    }

    /// A goose is the long-necked one; a rooster is the compact one.
    private var isGoose: Bool { birdIsGoose }
    var birdIsGoose = false
}
