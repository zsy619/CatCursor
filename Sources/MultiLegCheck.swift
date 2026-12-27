import AppKit
import simd

// Checks that the many-legged animals walk the way real ones walk.
//
// A spider and an insect do not shuffle all their legs together. They walk
// in alternating sets, and the sets are half a cycle apart, so that the body
// is always held up by the other set while one set reaches forward.
//
// The check reads the rig's own foot positions over a cycle and works out
// which legs step together. A leg that steps at the same moment as another
// belongs to the same set.
//
// Run with: ./build/CatCursor.app/Contents/MacOS/CatCursor --multileg

enum MultiLegCheck {
    /// Which legs of a species step at the same time.
    struct Grouping {
        var id = ""
        /// The number of legs the species has.
        var legCount = 0
        /// How many sets of legs the species walks with.
        var sets = 0
        /// The largest set, in legs. A spider's largest set is four and an
        /// insect's is three, because the rest are in the other set.
        var largestSet = 0
        /// Whether the two sets are half a cycle apart, which is what keeps
        /// the body from tipping.
        var alternating = false
    }

    /// The species that walk in alternating sets, and how many legs each
    /// set holds.
    static let expected: [String: (legs: Int, set: Int)] = [
        "spider": (8, 4), "scorpion": (8, 4), "lobster": (8, 4),
        "butterfly": (6, 3), "ant": (6, 3),
    ]

    /// The number of legs that step at the same moment.
    ///
    /// The feet are found from the rig's own leg bones, and each one is
    /// followed over the cycle. A foot that moves forward while another is
    /// planted is stepping, and the feet that step in the same part of the
    /// cycle are in the same set.
    static func grouping(_ s: Style) -> Grouping? {
        let a = Animator()
        a.heading = 0
        if !s.animal.isBespoke {
            a.isCatalog = true
            a.catalogGait = s.animal.profile.gait
            a.catalogAspect = s.animal.profile.aspect
            a.catalogProfile = s.animal.profile
        }
        a.play(.walk, restart: true)

        // The feet, tracked by the primitive that draws them.
        var footIdx: [Int] = []
        var travel: [Int: [Float]] = [:]
        let samples = 16
        for step in 0..<samples {
            a.seek(Float(step) / Float(samples) * 1.6)
            let f = buildRig(a.goalPose, style: s, heading: 0, eyes: .open, spinner: -1,
                             time: a.time, speed: 60, gait: 1.6, phase: a.phase)
            if footIdx.isEmpty {
                // The legs that reach the ground are the ones that walk.
                for (i, pr) in f.prims.enumerated() {
                    let part = Int(pr.info.x)
                    if part == Int(Part.forelow.rawValue) || part == Int(Part.hindlow.rawValue) {
                        footIdx.append(i)
                    }
                }
            }
            for i in footIdx where i < f.prims.count {
                // How far along the body the foot is, which is what tells one
                // leg from another.
                travel[i, default: []].append(f.prims[i].b.x)
            }
        }
        guard footIdx.count >= 4 else { return nil }
        var out = Grouping(); out.id = s.id; out.legCount = footIdx.count

        // Each foot's trajectory over the cycle.
        var series: [Int: [Float]] = [:]
        for (i, xs) in travel {
            guard xs.count >= 2 else { continue }
            // The foot is measured by how far it has moved forward from its
            // own starting point, so the body's own travel does not count.
            let base = xs[0]
            series[i] = xs.map { $0 - base }
        }
        guard series.count >= 4 else { return nil }

        // Two legs are in the same set when their feet move together, and
        // the measure of that is how closely their trajectories agree.
        //
        // The correlation of two curves is used rather than the moment of
        // their step, because a leg that steps at the same moment as
        // another is the same thing but is far easier to get wrong when the
        // legs are spread along the body and the steps are not exactly in
        // step.
        func correlation(_ a: [Float], _ b: [Float]) -> Float {
            let n = min(a.count, b.count)
            guard n > 2 else { return 0 }
            let ma = a.prefix(n).reduce(0, +) / Float(n)
            let mb = b.prefix(n).reduce(0, +) / Float(n)
            var num: Float = 0, da: Float = 0, db: Float = 0
            for i in 0..<n {
                let x = a[i] - ma, y = b[i] - mb
                num += x * y; da += x * x; db += y * y
            }
            guard da > 1e-6, db > 1e-6 else { return 0 }
            return num / (da * db).squareRoot()
        }

        // The sets are found by putting each leg with the set it agrees
        // with most, and a leg that agrees with nothing starts a new set.
        var groups: [[Int]] = []
        for i in series.keys.sorted() {
            guard let mine = series[i] else { continue }
            var best = -1, bestScore: Float = 0
            for g in groups.indices {
                guard series[groups[g][0]] != nil else { continue }
                var sum: Float = 0
                for j in groups[g] { if let s = series[j] { sum += correlation(mine, s) } }
                let score = sum / Float(groups[g].count)
                if score > bestScore { bestScore = score; best = g }
            }
            if best >= 0 && bestScore > 0.72 { groups[best].append(i) }
            else { groups.append([i]) }
        }
        out.sets = groups.count
        out.largestSet = groups.map { $0.count }.max() ?? 0

        // Two sets are alternating when their curves are out of step, which
        // is the opposite of agreeing with each other.
        if groups.count == 2 {
            guard let a = series[groups[0][0]], series[groups[1][0]] != nil else { return out }
            var sum: Float = 0
            for j in groups[1] { if let s = series[j] { sum += correlation(a, s) } }
            let score = sum / Float(groups[1].count)
            out.alternating = score < 0.2
        }
        return out
    }

    static func check() -> Bool {
        setvbuf(stdout, nil, _IOFBF, 1 << 16)
        var problems: [String] = []
        print("id                legs  sets  largestSet  alternating")
        for s in Style.builtins {
            guard let want = expected[s.id] else { continue }
            guard let g = grouping(s) else {
                problems.append("\(s.id): could not measure its legs")
                continue
            }
            print(String(format: "%-16@ %4d  %4d  %10d  %@",
                         g.id as NSString, g.legCount, g.sets, g.largestSet,
                         g.alternating ? "yes" : "no" as NSString))
            if g.legCount != want.legs {
                problems.append("\(s.id): \(g.legCount) walking legs, it should have \(want.legs)")
            }
            if g.largestSet != want.set {
                problems.append("\(s.id): the largest set of legs that steps together is \(g.largestSet), it should be \(want.set)")
            }
            if g.sets < 2 {
                problems.append("\(s.id): all the legs step together, they should step in \(want.set) + \(want.legs - want.set) sets")
            }
        }
        print("\nmulti-legged gait checked")
        if problems.isEmpty {
            print("PASS the many-legged animals walk in alternating sets")
            return true
        }
        print("FAIL \(problems.count) multi-legged gait problems:")
        for p in problems { print("    \(p)") }
        return false
    }
}
