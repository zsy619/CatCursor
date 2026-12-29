import AppKit
import simd

// Checks that the hopping animals really leave the ground.
//
// A hop is a jump: the animal pushes off, flies, and lands. The shape of
// the movement is not enough, because an animal can be drawn crouching and
// stretching while its feet stay planted the whole time, and that reads as
// a bounce rather than a jump.
//
// So the animal's own height above the ground is measured over a whole
// cycle, and the share of the cycle during which no foot is touching the
// ground is read from it.
//
// A walker has no air phase at all. A rabbit spends a good part of every
// hop in the air, and a kangaroo and a jerboa spend most of theirs there,
// because they bound rather than hop.
//
// Run with: ./build/CatCursor.app/Contents/MacOS/CatCursor --air

enum AirCheck {
    struct Stat {
        var id = ""
        /// The largest height the animal's body reaches above the ground.
        var peak: Float = 0
        /// The share of the cycle during which no foot is on the ground.
        var air: Float = 0
        /// The share of the cycle during which the animal's body is highest.
        var atTop: Float = 0
    }

    static func measure(_ s: Style) -> Stat? {
        let a = Animator()
        a.heading = 0
        if !s.animal.isBespoke {
            a.isCatalog = true
            a.catalogGait = s.animal.profile.gait
            a.catalogAspect = s.animal.profile.aspect
            a.catalogProfile = s.animal.profile
        }
        a.play(.walk, restart: true)
        var out = Stat(); out.id = s.id
        let samples = 24
        // The feet of the rig over the whole cycle, in the animal's own
        // frame, and the height of the body over the same cycle.
        //
        // The lift is taken off, because a jump lifts the whole animal and
        // the question is where the feet are relative to the animal, not
        // how high in the air they are.
        var footZ: [[Float]] = [[], [], [], []]
        var bodyZ: [Float] = []
        var ground: Float = Float.greatestFiniteMagnitude
        for step in 0..<samples {
            a.seek(Float(step) / Float(samples))
            let f = buildRig(a.goalPose, style: s, heading: 0, eyes: .open, spinner: -1,
                             time: a.time, speed: 40, gait: 1.6, phase: a.phase, metrics: true)
            let lift = a.pose.lift
            // The rig's own feet, which are the ones that touch the ground.
            var rigFeet: [Float] = []
            for (wa, wb, _, part) in f.worldPts where part == .paw || part == .hoof || part == .birdLeg {
                rigFeet.append(min(wa.z, wb.z) - lift)
            }
            if !rigFeet.isEmpty { ground = min(ground, rigFeet.min()!) }
            // The pose's four feet, which are where the animal is planted.
            footZ[0].append(a.pose.fl.z - lift); footZ[1].append(a.pose.fr.z - lift)
            footZ[2].append(a.pose.hl.z - lift); footZ[3].append(a.pose.hr.z - lift)
            // The lowest point of the body.
            var low = Float.greatestFiniteMagnitude
            for (wa, wb, r, part) in f.worldPts where part == .body || part == .head || part == .neck {
                low = min(low, min(wa.z, wb.z) - r - lift)
            }
            if low.isFinite { bodyZ.append(low) }
        }
        guard bodyZ.count == samples else { return nil }
        // An animal with no feet at all has no ground to speak of, so for
        // it the ground is the bottom of its own body.
        if ground > Float.greatestFiniteMagnitude / 2 {
            ground = bodyZ.min() ?? 0
        }
        // The height of the body's lowest point above the ground.
        let heights = bodyZ.map { $0 - ground }
        out.peak = heights.max() ?? 0
        // The air phase: the share of the cycle with no foot down.
        var air = 0
        for i in 0..<samples {
            let lowest = footZ.map { $0[i] }.min() ?? 0
            if lowest > ground + 4 { air += 1 }
        }
        out.air = Float(air) / Float(samples)
        // The share of the cycle spent near the top of the jump.
        let top = out.peak * 0.85
        out.atTop = Float(heights.filter { $0 >= top }.count) / Float(samples)
        return out
    }

    /// The species that jump, and how much of the cycle they spend in the
    /// air. A walker has no air phase, and the animals that bound spend
    /// most of theirs there.
    static let wantsAir: [String: Float] = [
        "rabbit": 0.18, "kangaroo": 0.25, "jerboa": 0.25,
    ]

    static func check() -> Bool {
        setvbuf(stdout, nil, _IOFBF, 1 << 16)
        var problems: [String] = []
        print("id                peakLift  air%   atTop%")
        for s in Style.builtins where !s.animal.isBespoke {
            guard let m = measure(s) else { continue }
            print(String(format: "%-16@ %8.1f  %5.1f  %6.1f",
                         m.id as NSString, m.peak, m.air * 100, m.atTop * 100))
            if let want = wantsAir[s.id] {
                if m.air < want {
                    problems.append(String(format: "%@: only %.0f%% of the cycle is in the air, a jump needs at least %.0f%%",
                                            s.id, m.air * 100, want * 100))
                }
                if m.peak < 6 {
                    problems.append(String(format: "%@: the body only rises %.1f units, it is not really jumping",
                                            s.id, m.peak))
                }
            }
        }
        print("\nair phases checked")
        if problems.isEmpty {
            print("PASS every jumping animal leaves the ground")
            return true
        }
        print("FAIL \(problems.count) air phase problems:")
        for p in problems { print("    \(p)") }
        return false
    }
}
