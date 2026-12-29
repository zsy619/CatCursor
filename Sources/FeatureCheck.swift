import AppKit
import simd

// Checks that every feature a species declares is actually drawn.
//
// The species catalogue is data, and the rig reads it. A feature can be
// declared in the profile and never reach the picture, because the branch
// that draws it was never written or was written for a different animal.
// Nothing in the build would notice: the code compiles, the character
// renders, and the feature is simply missing.
//
// So the rig is asked what it actually drew, and the answer is compared
// with what the profile promised.
//
// Run with: ./build/CatCursor.app/Contents/MacOS/CatCursor --features

enum FeatureCheck {
    /// The features a species needs, and how to see that they were drawn.
    ///
    /// The rule names the parts of the rig that carry the feature, so the
    /// check is about the geometry rather than about a picture.
    struct Want {
        /// The parts that must be present.
        var parts: [Part] = []
        /// How many of them there must be at least.
        var atLeast = 1
    }

    /// What each species must have, by its own profile.
    ///
    /// The rules are derived from the profile itself wherever the profile
    /// says something, so a new species is covered without being listed.
    static func wants(_ s: Style) -> [(String, Want)] {
        guard !s.animal.isBespoke else { return [] }
        let p = s.animal.profile
        var out: [(String, Want)] = []

        // A bird's bill is drawn with the beak part, and its kind of bill
        // is chosen by the extra that names it.
        if p.muzzle == .beak {
            out.append(("beak", Want(parts: [.beak])))
        }
        // A horn or a tusk is drawn with the horn part.
        if p.extras.contains(.horns) || p.extras.contains(.rhinoHorn) || p.extras.contains(.tusks) {
            out.append(("horn", Want(parts: [.horn])))
        }
        if p.extras.contains(.antlers) {
            out.append(("antlers", Want(parts: [.horn], atLeast: 2)))
        }
        if p.extras.contains(.trunk) {
            out.append(("trunk", Want(parts: [.muzzle], atLeast: 3)))
        }
        if p.extras.contains(.hump) {
            out.append(("hump", Want(parts: [.body], atLeast: 2)))
        }
        if p.extras.contains(.crest) {
            out.append(("crest", Want(parts: [.plume], atLeast: 2)))
        }
        if p.extras.contains(.fanTail) {
            out.append(("fan tail", Want(parts: [.plume], atLeast: 4)))
        }
        if p.extras.contains(.forkedTail) {
            out.append(("forked tail", Want(parts: [.tail], atLeast: 3)))
        }
        if p.extras.contains(.shell) {
            out.append(("shell", Want(parts: [.shell], atLeast: 2)))
        }
        if p.extras.contains(.claws) {
            out.append(("claws", Want(parts: [.claw], atLeast: 4)))
        }
        if p.extras.contains(.stinger) {
            out.append(("sting", Want(parts: [.spike])))
        }
        if p.extras.contains(.lure) {
            out.append(("lure", Want(parts: [.fin], atLeast: 1)))
        }
        if p.extras.contains(.ridges) {
            out.append(("ridges", Want(parts: [.spike], atLeast: 3)))
        }
        if p.extras.contains(.wool) {
            out.append(("wool", Want(parts: [.body], atLeast: 4)))
        }
        if p.extras.contains(.whiskers) {
            out.append(("whiskers", Want(parts: [.acc], atLeast: 2)))
        }
        if p.extras.contains(.beard) {
            out.append(("beard", Want(parts: [.acc])))
        }
        if p.extras.contains(.mane) || p.extras.contains(.ruff) {
            out.append(("mane", Want(parts: [.acc], atLeast: 3)))
        }
        if p.extras.contains(.bigEars) {
            out.append(("big ears", Want(parts: [.ear], atLeast: 2)))
        }
        if p.extras.contains(.pouches) {
            out.append(("pouch", Want(parts: [.acc])))
        }
        // A fish or a bird's legs: the bird's legs have their own part, so
        // a duck does not walk on bill-coloured legs.
        if p.aspect == .bird {
            out.append(("bird legs", Want(parts: [.birdLeg], atLeast: 4)))
        }
        // A fish's fins.
        if p.aspect == .fish && !p.extras.contains(.upright) {
            out.append(("fins", Want(parts: [.fin], atLeast: 3)))
        }
        // An octopus's arms and a jellyfish's tentacles.
        if p.aspect == .cephalopod {
            out.append(("arms", Want(parts: [.fin], atLeast: 8)))
        }
        if p.aspect == .jelly {
            out.append(("tentacles", Want(parts: [.fin], atLeast: 6)))
        }
        // An insect's antennae and a butterfly's wings.
        if p.aspect == .insect {
            out.append(("antennae", Want(parts: [.claw], atLeast: 2)))
        }
        // A sheep's tail is a puff and a rabbit's is a puff, and both are
        // drawn as one round piece.
        if p.tail == .puff {
            out.append(("puff tail", Want(parts: [.tail])))
        }
        return out
    }

    static func check() -> Bool {
        setvbuf(stdout, nil, _IOFBF, 1 << 16)
        var problems: [String] = []
        var checked = 0
        for s in Style.builtins where !s.animal.isBespoke {
            let wants = wants(s)
            guard !wants.isEmpty else { continue }
            let a = Animator()
            a.heading = 0
            a.isCatalog = true
            a.catalogGait = s.animal.profile.gait
            a.catalogAspect = s.animal.profile.aspect
            a.catalogProfile = s.animal.profile
            a.play(.idle, restart: true); a.seek(0.2)
            let f = buildRig(a.pose, style: s, heading: 0, eyes: .open, spinner: -1, time: 0.2, shadow: 0, metrics: true)
            // How many pieces of each part the rig drew.
            var counts: [Int: Int] = [:]
            for (_, _, _, part) in f.worldPts { counts[Int(part.rawValue), default: 0] += 1 }
            for (name, want) in wants {
                checked += 1
                let n = want.parts.reduce(0) { $0 + (counts[Int($1.rawValue)] ?? 0) }
                if n < want.atLeast {
                    problems.append("\(s.id): the \(name) is declared but the rig drew \(n) piece\(n == 1 ? "" : "s") of it")
                }
            }
        }
        print("features checked \(checked) declarations")
        if problems.isEmpty {
            print("PASS every declared feature is actually drawn")
            return true
        }
        print("FAIL \(problems.count) declared features are missing:")
        for p in problems { print("    \(p)") }
        return false
    }
}
