import AppKit
import simd

// Measures how well each character's animation matches its body.
//
// The decisive number is the foot slip: how fast a planted foot travels across
// the ground during its stance. Zero means the feet plant and the body walks
// over them; a positive number means the feet slide, which reads as
// moonwalking no matter how good the rest of the motion is.
//
// The measurement works on the rendered geometry rather than on the pose, so it
// covers every animal, including the ones whose legs are drawn by the rig.
//
// Run with: ./build/CatCursor.app/Contents/MacOS/CatCursor --measure summary

enum AnimMeasure {
    static let dt: Float = 1.0 / 60.0

    struct Stat {
        /// How fast a planted foot moves along the ground, in units per second.
        /// The honest value is zero.
        var slip = 0.0
        /// How much of the time no foot is on the ground. A little is normal
        /// (a fast animal has a flight phase), a lot means the animal floats.
        var air = 0.0
        /// The distance the body covers in one stride cycle.
        var stride = 0.0
        /// The stride cycle in seconds.
        var cycle = 0.0
        /// The cycle rate in steps per second.
        var gait = 0.0
        /// The largest jerk of the head, in units per second squared.
        var jerk = 0.0
    }

    /// Mirrors what the follower does when it drives the animator.
    static func configure(_ a: Animator, _ s: Style) {
        a.heading = 0
        a.isFish = s.animal.isFish
        a.isShark = s.animal.isShark
        a.isDolphin = s.animal == .dolphin
        a.isSeal = s.animal.isSeal
        a.isTurtle = s.animal == .turtle
        a.isBird = s.animal.isBird
        a.birdIsGoose = s.animal == .goose
        a.birdIsPenguin = s.animal == .penguin
        a.birdIsOwl = s.animal == .owl
        a.isCrab = s.animal.isCrab
        a.isFrog = s.animal.isFrog
        a.isSquirrel = s.animal.isSquirrel
        a.isGiraffe = s.animal.isGiraffe
        if !s.animal.isBespoke {
            a.isCatalog = true
            a.catalogGait = s.animal.profile.gait
            a.catalogAspect = s.animal.profile.aspect
            a.catalogProfile = s.animal.profile
        }
    }

    /// The animals with no ground contact to slip on.
    static func legless(_ s: Style) -> Bool {
        switch s.animal {
        case .fish, .shark, .dolphin, .octopus, .jellyfish, .koi, .piranha, .seahorse, .anglerfish, .snake: return true
        default: return false
        }
    }

    /// Measures one action at one body speed, in body units per second.
    ///
    /// The body is walked forward at a constant rate and the feet are tracked,
    /// so the numbers describe what the viewer actually sees.
    ///
    /// The slip is measured the only way it can be measured honestly. A foot
    /// is planted when it is resting on the ground: its height is at the
    /// bottom of its travel and it is not moving vertically. While it is
    /// planted its position in the world must not change, so the travel over
    /// that run is the slip.
    ///
    /// The height test alone is not enough, because a swinging foot comes
    /// down to the ground just before it lands, and is still moving forward
    /// at that moment. So a foot only counts as planted when its height is
    /// also steady from one frame to the next.
    static func measure(_ s: Style, _ act: Act, _ speed: Float) -> Stat {
        let a = Animator(); configure(a, s)
        // The follower's rule: the cycle rate comes from the body speed.
        a.gait = act == .run ? Float(min(3.4, max(2, speed / 120))) : Float(min(2.6, max(1.1, speed / 55)))
        a.play(act, restart: true)
        var stat = Stat()

        // The body travels along the canvas x axis; the feet are tracked in the
        // same space, so a planted foot must not move.
        var bodyX: Float = 0
        var headX: [Float] = []
        // The feet that can touch the ground, and where each one is. They
        // are keyed by the primitive index, because a foot keeps the same one.
        var footX: [Int: [Float]] = [:], footZ: [Int: [Float]] = [:]
        var airFrames = 0, frames = 0
        var strideSamples: [Float] = []
        var lastPlant: [Int: Float] = [:]
        // Whether each foot was on the ground in the previous frame.
        var wasPlanted: [Int: Bool] = [:]

        for _ in 0..<300 {
            bodyX += speed * dt
            a.speed = speed
            a.step(dt)
            // The feet that are measured are the ones the rig actually draws.
            // Some animals get their feet from the pose and some get them from
            // the body, so the rig is the only place both can be seen.
            //
            // The rig is built from the goal pose, so the spring that smooths
            // the pose is not part of the reading.
            let f = buildRig(a.goalPose, style: s, heading: 0, eyes: a.eyes, spinner: -1,
                             time: a.time, speed: a.speed, gait: a.gait, phase: a.phase, metrics: true)
            for (idx, pr) in f.prims.enumerated() where pr.info.x == Part.paw.rawValue || pr.info.x == Part.hoof.rawValue {
                footX[idx, default: []].append(pr.b.x + bodyX)
                footZ[idx, default: []].append(f.groundHeights[idx])
            }
            frames += 1
            headX.append(bodyX + a.pose.head.x)
        }

        // The ground is the lowest point the animal's feet reach. A foot
        // that never gets near it is not a foot that walks: a squirrel's
        // front paws are held up at its chest, and a seal's flippers never
        // touch the ground, so those are left out of the reading.
        var ground = Float.greatestFiniteMagnitude
        for idx in footZ.keys {
            if let low = footZ[idx]!.min() { ground = min(ground, low) }
        }
        if !ground.isFinite { ground = 0 }
        // The ground is the floor the feet stand on, so a foot is in contact
        // when it is within a hair of it.
        let contact: Float = 1.2

        // A foot is planted when it is resting on the ground: its height is at
        // the bottom of its own travel, close to the ground, and steady.
        var onGround: [Int: [Bool]] = [:]
        for idx in footX.keys.sorted() {
            let zs = footZ[idx]!
            guard !zs.isEmpty else { continue }
            let own = zs.min() ?? 0
            // A foot that never comes down to the ground is not in contact.
            guard own <= ground + contact else { onGround[idx] = [Bool](repeating: false, count: zs.count); continue }
            let lowest = own
            var flags: [Bool] = []
            flags.reserveCapacity(zs.count)
            for i in zs.indices {
                // The height has to be at the ground, and steady, or the foot
                // is still on its way down and has not landed yet.
                let steady = i == 0 || abs(zs[i] - zs[i - 1]) < 0.35
                flags.append(zs[i] <= lowest + contact && steady)
            }
            onGround[idx] = flags
        }

        // The stride is the distance between two landings of the same foot.
        for idx in footX.keys.sorted() {
            let flags = onGround[idx]!, xs = footX[idx]!
            for i in flags.indices where flags[i] && wasPlanted[idx] != true {
                if let prev = lastPlant[idx] { strideSamples.append(xs[i] - prev) }
                lastPlant[idx] = xs[i]
            }
            wasPlanted[idx] = flags.last ?? false
        }

        // The frames where no foot is on the ground. A fast animal has a
        // flight phase, but a walking one must always have a foot down.
        let n = min(footX.values.map { $0.count }.min() ?? 0, frames)
        for i in 0..<n {
            var anyPlanted = false
            for idx in onGround.keys.sorted() where onGround[idx]!.count > i {
                if onGround[idx]![i] { anyPlanted = true; break }
            }
            if !anyPlanted { airFrames += 1 }
        }

        // The slip: how fast a foot that is in contact with the ground moves
        // along it. A foot in contact must not move at all, so the reading
        // should be zero.
        //
        // The frame a foot lands on is not counted: the foot is lifted, moved
        // forward and put down again, which is a step, not a slide. What is
        // counted is every frame where the foot was already in contact and
        // stayed in contact.
        var slipSum: Float = 0, slipCount: Float = 0
        for idx in footX.keys.sorted() {
            let xs = footX[idx]!, flags = onGround[idx]!
            guard xs.count == flags.count, xs.count > 1 else { continue }
            for i in 1..<xs.count {
                // The foot has to have been in contact before and now.
                guard flags[i], flags[i - 1] else { continue }
                let v = abs(xs[i] - xs[i - 1]) / dt
                slipSum += v; slipCount += 1
            }
        }
        if slipCount > 0 { stat.slip = Double(slipSum / slipCount) }
        stat.air = Double(airFrames) / Double(max(1, frames))
        stat.gait = Double(a.gait)
        stat.cycle = Double(1.0 / max(Float(0.001), a.gait))
        // The stride is the distance between two landings of the same foot.
        // The very small readings are the foot flickering on and off the
        // ground within one landing, so they are dropped.
        var real = strideSamples.filter { abs($0) > 1 }
        if !real.isEmpty {
            real.sort()
            stat.stride = Double(real[real.count / 2])
        }

        // The head jerk, which shows whether a step snaps.
        var j: Float = 0
        if headX.count > 4 {
            for i in 2..<(headX.count - 1) {
                j = max(j, abs(headX[i + 1] - 2 * headX[i] + headX[i - 1]) / (dt * dt))
            }
        }
        stat.jerk = Double(j)
        return stat
    }

    /// How far the head overshoots when a still character starts walking.
    static func overshoot(_ s: Style) -> Double {
        let a = Animator(); configure(a, s)
        a.gait = 1.6
        a.play(.idle, restart: true)
        for _ in 0..<60 { a.step(dt) }
        let rest = a.pose.head.x
        a.play(.walk, restart: true)
        var peak = rest
        for _ in 0..<90 { a.step(dt); peak = max(peak, a.pose.head.x) }
        return Double(peak - rest)
    }

    /// The speeds the pet actually moves at, taken from the follower itself.
    ///
    /// The whole foot-planting rule depends on this number, so it is measured
    /// rather than guessed: the follower is driven by a scripted mouse that
    /// behaves like a person moving a mouse, and the resulting body speed is
    /// reported as a distribution.
    static func followSpeedReport() {
        let f = Follower(); f.size = 0.72; f.jump(to: CGPoint(x: 500, y: 500))
        var units: [Float] = []
        for i in 0..<900 {
            let t = Double(i) / 60
            // Slow arcs most of the time, with a fast flick every few seconds.
            let fast = (i / 90) % 3 == 0
            let sp = fast ? 2200.0 : 700.0
            var m = MouseSample()
            m.p = CGPoint(x: 500 + CGFloat(sp * sin(t * 2.7) * cos(t * 1.3)), y: 500 + CGFloat(sp * 0.4 * sin(t * 1.9)))
            f.step(1 / 60, m)
            units.append(f.anim.speed)
        }
        let sorted = units.sorted()
        func pct(_ q: Float) -> Float { sorted[min(sorted.count - 1, Int(Float(sorted.count - 1) * q))] }
        print("pet speed in body units per second")
        print(String(format: "  median %.0f   p90 %.0f   p99 %.0f   max %.0f", pct(0.5), pct(0.9), pct(0.99), sorted.last!))
        let moving = sorted.filter { $0 > 1 }
        print("  frames moving \(moving.count)/\(sorted.count)")
        if !moving.isEmpty {
            let mv = moving.sorted()
            print(String(format: "  while moving: median %.0f   p90 %.0f   max %.0f", mv[mv.count / 2], mv[Int(Double(mv.count - 1) * 0.9)], mv.last!))
        }
    }

    /// Prints the ground track of one character's feet, so the plant can be seen.
    ///
    /// The track is the foot's position along the ground in world space. A
    /// planted foot draws a vertical line; a skating foot draws a diagonal.
    static func trace(_ s: Style, _ act: Act, _ speed: Float) {
        let a = Animator(); configure(a, s)
        a.gait = act == .run ? Float(min(3.4, max(2, speed / 120))) : Float(min(2.6, max(1.1, speed / 55)))
        a.play(act, restart: true)
        var bodyX: Float = 0
        var footX: [Int: [Float]] = [:], footY: [Int: [Float]] = [:]
        for _ in 0..<120 {
            bodyX += speed * dt
            a.speed = speed
            a.step(dt)
            let fr = buildRig(a.goalPose, style: s, heading: 0, eyes: a.eyes, spinner: -1, time: a.time, speed: a.speed, gait: a.gait)
            for (idx, pr) in fr.prims.enumerated() where pr.info.x == Part.paw.rawValue || pr.info.x == Part.hoof.rawValue {
                // The middle of the paw bone, not one of its ends: the two ends
                // are at slightly different heights, and taking the lower one
                // makes the foot flicker between planted and airborne.
                footX[idx, default: []].append((pr.a.x + pr.b.x) * 0.5 + bodyX)
                footY[idx, default: []].append((pr.a.y + pr.b.y) * 0.5)
            }
        }
        print("character \(s.shortName) action \(act.rawValue) speed \(Int(speed)) gait \(a.gait) drift \(a.drift)")
        for idx in footX.keys.sorted() {
            let xs = footX[idx]!, ys = footY[idx]!
            let lowest = ys.min() ?? 0
            print("  foot \(idx):")
            for i in xs.indices {
                // The world speed of the foot, and whether it is on the ground.
                let v = i > 0 ? (xs[i] - xs[i - 1]) / dt : 0
                let on = ys[i] <= lowest + 0.75
                print(String(format: "    f%3d x=%7.2f y=%7.2f v=%7.1f %@", i, xs[i], ys[i], v, on ? "PLANT" : "air  "))
            }
        }
    }

    static func run(_ mode: String) {
        // The names are Chinese, so the output has to be UTF-8.
        setvbuf(stdout, nil, _IOFBF, 1 << 16)
        let builtins = Style.builtins.filter { $0.animal != .picture }
        if mode == "summary" {
            // One line per species: the worst slip over its walk and run.
            var rows: [(String, Double, Double, Double, Double)] = []
            for s in builtins where !legless(s) {
                let walk = measure(s, .walk, 100)
                let run = measure(s, .run, 260)
                rows.append((s.shortName, max(walk.slip, run.slip), walk.air, run.air, run.jerk))
            }
            rows.sort { $0.1 > $1.1 }
            print("character            slip    walkAir  runAir   runJerk")
            for r in rows {
                let nm = Style.builtins.first { $0.shortName == r.0 }?.animal.rawValue ?? "?"
                _ = nm
                print(String(format: "%-16@ %6.2f  %7.1f%%  %6.1f%%  %8.0f", r.0 as NSString, r.1, r.2 * 100, r.3 * 100, r.4))
            }
            let bad = rows.filter { $0.1 > 12 }.count
            print("\ncharacters with visible foot slip (>12 units/s): \(bad) of \(rows.count)")
        } else if mode == "speed" {
            followSpeedReport()
        } else if mode.hasPrefix("trace:") {
            let parts = mode.dropFirst(6).split(separator: ",").map { $0.trimmingCharacters(in: .whitespaces) }
            let nm = parts.count > 0 ? String(parts[0]) : ""
            let act: Act = parts.count > 1 && parts[1] == "run" ? .run : .walk
            let sp: Float = parts.count > 2 ? (Float(parts[2]) ?? 100) : 100
            for s in builtins where s.shortName == nm || s.id == nm {
                trace(s, act, sp)
            }
        } else if mode == "overshoot" {
            print("character        overshoot")
            for s in builtins {
                print(String(format: "%-16@ %8.2f", s.shortName as NSString, overshoot(s)))
            }
        } else {
            let names = mode.split(separator: ",").map { $0.trimmingCharacters(in: .whitespaces) }
            print("character      action  speed   gait  cycle  slip   air%  stride   jerk")
            for s in builtins where names.contains(s.shortName) || names.contains(s.id) || names.contains(s.animal.rawValue) {
                for (act, speed) in [(Act.walk, Float(100)), (.run, Float(260)), (.walk, Float(950)), (.idle, Float(0))] {
                    let m = measure(s, act, speed)
                    print(String(format: "%-14@ %-7@ %5.0f %5.2f %6.2f %6.2f %6.1f %8.1f %8.0f",
                                 s.shortName as NSString, act.rawValue as NSString, speed, m.gait, m.cycle, m.slip, m.air * 100, m.stride, m.jerk))
                }
            }
        }
    }
}
