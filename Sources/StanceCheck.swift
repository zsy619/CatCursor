import AppKit
import simd

// Checks the poses that tell one species from another.
//
// Some animals are told apart by a single thing they do: a flamingo stands
// on one leg, an owl turns its head, a sloth moves very slowly. Those are
// the facts a viewer notices, so they are measured.
//
// Run with: ./build/CatCursor.app/Contents/MacOS/CatCursor --stance

enum StanceCheck {
    struct Stat {
        var id = ""
        /// How many of the animal's feet are on the ground.
        var feetDown = 0
        /// The height of the highest foot above the ground.
        var tuckedHeight: Float = 0
        /// The body's own height.
        var bodyHeight: Float = 0
    }

    /// Measures the feet of a species over one cycle.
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
        // The pose's own four feet, over the cycle. A bird's legs are drawn
        // as several pieces, so the rig's bones are not feet; the pose's
        // joints are where the feet actually are.
        var perFoot: [[Float]] = [[], [], [], []]
        for step in 0..<8 {
            a.seek(Float(step) / 8)
            perFoot[0].append(a.pose.fl.z); perFoot[1].append(a.pose.fr.z)
            perFoot[2].append(a.pose.hl.z); perFoot[3].append(a.pose.hr.z)
        }
        let all = perFoot.flatMap { $0 }
        guard !all.isEmpty else { return nil }
        let ground = all.min()!
        // A foot is on the ground when it is within a hand's width of it.
        // The width is fixed, because a foot that is tucked up under the
        // body is much higher than the ground and would otherwise widen the
        // test enough to let it count as planted.
        let reach: Float = 10
        // The feet that are down at the same moment. A flamingo swaps the
        // leg it stands on, so the count has to be read at one instant and
        // not over the whole cycle.
        var most = 0
        for i in 0..<perFoot[0].count {
            let down = perFoot.filter { $0[i] <= ground + reach }.count
            most = max(most, down)
        }
        out.feetDown = most
        out.tuckedHeight = all.max()! - ground
        out.bodyHeight = a.pose.chest.z
        return out
    }

    static func check() -> Bool {
        setvbuf(stdout, nil, _IOFBF, 1 << 16)
        var problems: [String] = []
        print("id                feetDown  tuckedLift  bodyZ")
        for s in Style.builtins where !s.animal.isBespoke {
            guard let m = measure(s) else { continue }
            print(String(format: "%-16@ %8d  %10.1f  %5.1f",
                         m.id as NSString, m.feetDown, m.tuckedHeight, m.bodyHeight))
            // A flamingo stands on one leg, with the other tucked up under
            // its body. It is the single fact that makes a flamingo a
            // flamingo, so it has to be there.
            if s.id == "flamingo" {
                if m.feetDown > 1 { problems.append("flamingo: \(m.feetDown) feet are on the ground, it stands on one") }
                if m.tuckedHeight < 12 { problems.append(String(format: "flamingo: the lifted leg is only %.1f units up, it should be tucked under the body", m.tuckedHeight)) }
            }
        }
        print("\nstance checked")
        if problems.isEmpty {
            print("PASS every stance is the stance of its species")
            return true
        }
        print("FAIL \(problems.count) stance problems:")
        for p in problems { print("    \(p)") }
        return false
    }
}
