import AppKit
import simd

// Checks the feet of the hoofed animals.
//
// A horse is odd-toed: it walks on one toe, so it has a single solid hoof.
// A cow, a sheep, a goat, a deer and a camel are even-toed: their hoof is
// split into two, which is the cleft you can see down the middle of it.
//
// That split is the difference between the two groups of farm animals, and
// it is easy to lose, because a single solid hoof is simpler to draw and
// every hoofed animal used to get one.
//
// The measure is the number of separate hoof pieces at the bottom of a leg.
// A horse has one and a cow has two.
//
// Run with: ./build/CatCursor.app/Contents/MacOS/CatCursor --hooves

enum HoofCheck {
    /// How many toes the species really has.
    static let toes: [String: Int] = [
        // Odd-toed: a single solid hoof.
        "horse": 1, "donkey": 1,
        // Even-toed: the hoof is split in two.
        "cow": 2, "sheep": 2, "goat": 2, "deer": 2, "camel": 2,
    ]

    /// Counts the separate pieces of hoof at the bottom of a leg.
    ///
    /// The hoof pieces are the rig's own hoof primitives, and they are
    /// counted per leg, because a cow has eight feet and each of them is
    /// split in two.
    static func toesOf(_ s: Style) -> Int {
        let a = Animator()
        a.heading = 0
        if !s.animal.isBespoke {
            a.isCatalog = true
            a.catalogGait = s.animal.profile.gait
            a.catalogAspect = s.animal.profile.aspect
            a.catalogProfile = s.animal.profile
        }
        a.play(.idle, restart: true); a.seek(0.2)
        let f = buildRig(a.pose, style: s, heading: 0, eyes: .open, spinner: -1, time: 0.2, shadow: 0, metrics: true)
        // The hoof pieces of one leg are the ones that share a position
        // along the body. The pieces of a split hoof are side by side, so
        // they share their place on the body and differ across it.
        var byPlace: [Int: [Float]] = [:]
        for (wa, wb, _, part) in f.worldPts where part == .hoof {
            let place = Int((wa.x + wb.x) / 4)
            byPlace[place, default: []].append(wa.y)
        }
        // The widest set of pieces at one place is the number of toes of
        // the foot there.
        return byPlace.values.map { $0.count }.max() ?? 0
    }

    static func check() -> Bool {
        setvbuf(stdout, nil, _IOFBF, 1 << 16)
        var problems: [String] = []
        print("id                toes  style")
        for (id, want) in toes.sorted(by: { $0.key < $1.key }) {
            guard let s = Style.builtins.first(where: { $0.id == id }) else { continue }
            let got = toesOf(s)
            let style = s.animal.profile.legs.rawValue
            print(String(format: "%-16@ %4d  %@", id as NSString, got, style as NSString))
            if got != want {
                problems.append("\(id): the foot has \(got) toe\(got == 1 ? "" : "s"), it should have \(want)")
            }
        }
        print("\nhooves checked")
        if problems.isEmpty {
            print("PASS every hoofed animal has the right foot")
            return true
        }
        print("FAIL \(problems.count) hoof problems:")
        for p in problems { print("    \(p)") }
        return false
    }
}
