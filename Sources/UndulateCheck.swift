import AppKit
import simd

// Measures how much a character's body undulates.
//
// A snake that is a rigid tube cannot swim, and a fish whose tail does not
// follow its body is a sliding log. The wave is measured from the rig's own
// world points, so it is the geometry that is read, not the picture.
//
// The measure is the sideways spread of the body's own joints: the distance
// between the leftmost and rightmost of the spine's points. A straight body
// has a spread of zero, and a body that waves has a spread that grows and
// shrinks over the cycle.
//
// Run with: ./build/CatCursor.app/Contents/MacOS/CatCursor --undulate

enum UndulateCheck {
    struct Stat {
        var id = ""
        /// The largest sideways travel of any one point of the body over the
        /// cycle. A body that waves moves every point of it from side to
        /// side; a rigid one moves none of it.
        var maxTravel: Float = 0
        /// The sideways spread of the body at its widest. This is the depth
        /// of the S, which is what makes a snake look like a snake.
        var spread: Float = 0
        /// The number of points the body was drawn with.
        var points: Int = 0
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
        // Each body point keeps its place in the chain, so the samples of
        // one point can be compared across the cycle.
        var history: [[Float]] = []
        var widest: Float = 0
        for step in 0..<8 {
            a.seek(Float(step) / 8)
            let f = buildRig(a.goalPose, style: s, heading: 0, eyes: .open, spinner: -1,
                             time: a.time, speed: 40, gait: 1.6, phase: a.phase, metrics: true)
            // The body's own points, in the order the rig drew them.
            var ys: [Float] = []
            for (wa, wb, _, part) in f.worldPts where part == .body {
                ys.append(wa.y); ys.append(wb.y)
            }
            guard ys.count >= 2 else { continue }
            if history.isEmpty { history = Array(repeating: [], count: ys.count) }
            for i in ys.indices where i < history.count { history[i].append(ys[i]) }
            widest = max(widest, ys.max()! - ys.min()!)
        }
        guard !history.isEmpty else { return nil }
        out.points = history.count
        out.spread = widest
        // How far the furthest-travelling point of the body moves sideways.
        for series in history where series.count >= 2 {
            out.maxTravel = max(out.maxTravel, series.max()! - series.min()!)
        }
        return out
    }

    /// The species whose body is supposed to wave.
    ///
    /// A fish swims by waving its body, and a snake slithering is nothing
    /// but a wave, so those two have to move. The others are rigid: a
    /// crocodile walks on a stiff belly, and a lizard is a rigid animal that
    /// runs on its legs.
    static let wantsWave: Set<String> = ["snake", "koi", "piranha", "anglerfish"]

    static func check() -> Bool {
        setvbuf(stdout, nil, _IOFBF, 1 << 16)
        var problems: [String] = []
        print("id                travel    spread   bodyPts")
        for s in Style.builtins where !s.animal.isBespoke {
            guard let m = measure(s) else { continue }
            print(String(format: "%-16@ %7.1f  %8.1f  %6d",
                         m.id as NSString, m.maxTravel, m.spread, m.points))
            if wantsWave.contains(m.id) && m.maxTravel < 3.0 {
                problems.append("\(m.id): the body only moves \(String(format: "%.1f", m.maxTravel)) units sideways, it should wave")
            }
        }
        print("\nundulation checked")
        if problems.isEmpty {
            print("PASS every swimming body undulates")
            return true
        }
        print("FAIL \(problems.count) undulation problems:")
        for p in problems { print("    \(p)") }
        return false
    }
}
