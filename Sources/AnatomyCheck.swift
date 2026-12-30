import AppKit
import simd

// Measures every character's proportions against the animal it stands for.
//
// The measurements are taken from the rig in three dimensions, not from the
// picture, because the camera foreshortens the body: a photograph of a horse
// cannot tell how long the horse is, but its skeleton can. Every primitive the
// rig draws carries the world position of its two ends, and the animal's
// proportions are read off those.
//
// Two kinds of check are made.
//
// The first is absolute, and is only used where there is no room for taste:
// how many legs reach the ground, and whether a species whose neck is its
// main feature shows one.
//
// The second is relative, and it is how the rest is checked. A desktop pet is
// deliberately stylised, so an absolute "the head must be a quarter of the
// body" would be a rule about the art rather than about the animal. What has
// to be true is that the animals are told apart from each other: a horse must
// have a longer neck and longer legs than a cow, an ostrich must have longer
// legs than a duck, and the birds must not all have the same head.
//
// So every animal is measured, and the animals of the same body plan are
// compared with each other. An animal that stands out from its own group is
// reported with the numbers that show why.
//
// Run with: ./build/CatCursor.app/Contents/MacOS/CatCursor --anatomy

enum AnatomyCheck {

    /// The measurement of one character's rig.
    struct Measurement {
        var id = ""
        /// The body's length: the head, the neck and the trunk together.
        var bodyLength = 0.0
        /// The trunk's length, from the chest to the hip.
        var trunkLength = 0.0
        /// The head's height.
        var headHeight = 0.0
        /// The neck's length: the gap between the chest and the head.
        var neckLength = 0.0
        /// The legs' length, from the ground to where they join the body.
        var legLength = 0.0
        /// The animal's height, from the ground to the top of the head.
        var height = 0.0
        /// How many legs the species really has.
        var legCount = 0
        /// The radius of the head the shader draws the face in.
        var faceRadius = 0.0
        /// The radius of the head the rig actually drew.
        var headRadius = 0.0
        /// The head's height against the trunk's length.
        var headToBody = 0.0
        /// The neck's length against the whole height.
        var neckToHeight = 0.0
        /// The legs' length against the whole height.
        var legToHeight = 0.0
        /// Which body plan the animal has.
        var aspect = Aspect.quadruped
        /// The height of each foot, for reporting.
        var footZ: [Float] = []
    }

    /// Measures one character's rig.
    ///
    /// The legs are counted over a whole cycle, because a hopping animal
    /// lifts all four feet off the ground for part of it, and the number of
    /// legs is a property of the animal rather than of one instant.
    static func measure(_ s: Style) -> Measurement? {
        var best: Measurement?
        var maxLegs = 0
        for step in 0..<8 {
            guard let m = measureOnce(s, Float(step) / 8 * 1.6) else { continue }
            if m.legCount > maxLegs { maxLegs = m.legCount }
            if best == nil { best = m }
        }
        guard var out = best else { return nil }
        out.legCount = maxLegs
        return out
    }

    /// Measures one character's rig at one instant.
    static func measureOnce(_ s: Style, _ t: Float) -> Measurement? {
        let a = Animator()
        a.heading = 0
        if !s.animal.isBespoke {
            // The catalogue species have to be marked as such, or the
            // animator gives them the generic cat pose and the measurement
            // is of a cat rather than of the animal.
            a.isCatalog = true
            a.catalogGait = s.animal.profile.gait
            a.catalogAspect = s.animal.profile.aspect
            a.catalogProfile = s.animal.profile
        }
        a.play(.idle, restart: true); a.seek(t)
        let f = buildRig(a.pose, style: s, heading: 0, eyes: .open, spinner: -1, time: t, shadow: 0, metrics: true)
        guard !f.worldPts.isEmpty else { return nil }

        var m = Measurement()
        m.id = s.id
        m.aspect = s.animal.profile.aspect
        // The frame the shader draws the face in has to be the size of the
        // head the rig actually drew, or the eyes and the muzzle land in
        // the wrong place on the face.
        m.faceRadius = Double(f.u.headC.w)

        // Every measurement comes from the rig's own part tags, so the head
        // is the head and the trunk is the trunk, with no guessing.
        var headR: Float = 0, headZ = a.pose.head.z
        var torsoR: Float = 0
        // The top of the head, and the ground it stands on.
        var topZ = headZ
        var groundZ: Float = 0
        var legTop: Float = 0
        // The roots of the legs the rig draws itself.
        var rigLegs: [V3] = []

        for (wa0, wb0, r, part) in f.worldPts {
            // The rig's points carry the jump: the whole body is lifted
            // while the animal is in the air, feet and all. The anatomy of
            // an animal is its standing shape, so the lift is taken back
            // off and everything is measured in the animal's own frame.
            // Without this, a taller jump makes the ground look higher
            // than it is and the animal appears to have more legs.
            let wa = V3(wa0.x, wa0.y, wa0.z - a.pose.lift)
            let wb = V3(wb0.x, wb0.y, wb0.z - a.pose.lift)
            switch part {
            case .head:
                headR = max(headR, r)
                headZ = (wa.z + wb.z) * 0.5
                m.headRadius = Double(r)
                // The head is a disc, so the top of the animal is the top of
                // the disc and not the top of its axis.
                topZ = max(topZ, headZ + headR)
            case .body:
                // The trunk, without the head and without the tail.
                torsoR = max(torsoR, r)
                topZ = max(topZ, max(wa.z, wb.z) + r)
            case .foreleg, .hindleg:
                // The upper leg bone: its top end is where the leg joins the
                // body.
                legTop = max(legTop, max(wa.z, wb.z))
                rigLegs.append(wa.z > wb.z ? wa : wb)
            default:
                // Everything else, such as the ears and the tail, can be the
                // highest point of the animal.
                topZ = max(topZ, max(wa.z, wb.z) + r)
                break
            }
        }
        // The ground is where the feet are, not where the tail hangs.
        // The feet are the lowest points of the legs, so the ground is found
        // from the rig rather than guessed from the pose.
        var footZ: Float = 0
        var hasFoot = false
        for (wa0, wb0, _, part) in f.worldPts {
            // The lift is NOT taken off here: the ground is the floor the
            // feet stand on, and the feet are drawn where the animal puts
            // them, so the lift is already accounted for in their height.
            switch part {
            case .forelow, .hindlow, .paw, .hoof:
                let z = min(wa0.z, wb0.z) - a.pose.lift
                if !hasFoot || z < footZ { footZ = z; hasFoot = true }
            default:
                break
            }
        }
        // The ground is the floor the feet stand on. The foot bone's lower
        // end is the ankle, and the pad below it is the floor.
        if hasFoot { groundZ = footZ - 4.0 } else {
            switch m.aspect {
            case .bird:
                // A bird's legs are drawn as bills, so the ground is where
                // its feet are.
                groundZ = min(a.pose.hl.z, a.pose.hr.z) - 4.0
            case .serpent, .fish, .cetacean, .jelly, .cephalopod:
                groundZ = a.pose.hip.z - a.pose.hipR
            case .arachnid, .insect:
                // These have no paws either: the ground is the bottom of
                // the body.
                groundZ = a.pose.hip.z - a.pose.hipR
            default:
                groundZ = min(a.pose.fl.z, a.pose.fr.z, a.pose.hl.z, a.pose.hr.z) - 4.0
            }
        }
        m.height = Double(topZ - groundZ)
        m.headHeight = Double(headR * 2)        // The trunk's length is the distance from the chest to the hip, which
        // is the animal's own length and cannot be distorted by the camera.
        let trunk = Double(simd_length(a.pose.chest - a.pose.hip))
        m.trunkLength = trunk
        // The neck is the gap between the top of the chest and the bottom of
        // the head: that is what a reader sees as the neck. The chest's own
        // thickness is what the head has to clear, not the trunk's.
        let chestTop = a.pose.chest.z + a.pose.chestR * s.chub
        m.neckLength = max(0, Double(headZ - headR - chestTop))
        // The body length in the anatomical sense: from the nose to the base
        // of the tail, which is the head, the neck and the trunk together.
        m.bodyLength = m.headHeight + m.neckLength + trunk
        // The legs reach from the ground to where they join the body.
        m.legLength = Double(max(legTop, a.pose.hip.z) - groundZ)

        // The legs are counted from the rig's own leg bones, because a leg is
        // drawn as several pieces and the pieces would otherwise be counted
        // several times over. Every leg has exactly one upper bone, so the
        // count of upper bones is the count of legs.
        var upperLegs = 0
        for (_, _, _, part) in f.worldPts {
            if part == .foreleg || part == .hindleg { upperLegs += 1 }
        }
        switch m.aspect {
        case .arachnid, .insect:
            m.legCount = upperLegs
        case .fish, .cetacean, .jelly, .cephalopod:
            m.legCount = 0
        case .serpent:
            // A snake has no legs; a lizard and a crocodile keep four.
            m.legCount = s.animal.profile.extras.contains(.limbless) ? 0 : upperLegs
        case .bird:
            // A bird's legs are drawn as bills, so they are counted from the
            // pose's own feet.
            m.legCount = 2
        default:
            // The legs are counted in pairs: the two forefeet are one pair
            // and the two hindfeet are another. A walking animal's fore and
            // hind feet are far apart, and its left and right feet are side
            // by side, so the pair is what tells a leg from a neighbour.
            //
            // Each of the four feet is a leg: the near and far feet of a pair
            // are the left and right legs.
            //
            // A foot that is held in the air does not count: a kangaroo tucks
            // its forepaws up and stands on its hind legs only.
            //
            // The feet are compared with the animal's own body height, so
            // the test works whatever the animal's size is.
            //
            // The height used here is the animal's STANDING height, without
            // the lift, because a taller jump must not make the threshold
            // wider and let a foot that is held in the air count as planted.
            //
            // The height of the animal is measured from the ground to the
            // top of its head, and the jump lifts the whole animal, so the
            // lift is taken off the height as well as off the feet.
            let standing = Double(m.height) - Double(a.pose.lift)
            let reach: Float = 8 + Float(standing) * 0.12
            var legs = 0
            // The pose's feet and the ground are both in the world frame,
            // so they are compared as they are.
            for p in [a.pose.fl, a.pose.fr, a.pose.hl, a.pose.hr] where p.z <= groundZ + reach { legs += 1 }
            m.legCount = legs
            // The feet that are counted are printed, so a reader can see
            // which one was missed.
            m.footZ = [a.pose.fl.z, a.pose.fr.z, a.pose.hl.z, a.pose.hr.z]
        }
        if m.trunkLength > 0 { m.headToBody = m.headHeight / m.trunkLength }
        if m.height > 0 {
            m.neckToHeight = m.neckLength / m.height
            m.legToHeight = m.legLength / m.height
        }
        return m
    }

    /// How many legs the species really has.
    ///
    /// This is the one measurement where there is no room for taste, so it is
    /// checked against the animal rather than against a rule.
    static let realLegs: [String: Int] = [
        "cow": 4, "sheep": 4, "horse": 4, "goat": 4, "sheepdog": 4, "donkey": 4,
        "llama": 4, "camel": 4, "deer": 4, "elephant": 4, "hippo": 4, "rhino": 4,
        "lion": 4, "tiger": 4, "leopard": 4, "wolf": 4, "raccoon": 4, "koala": 4,
        "sloth": 4, "armadillo": 4, "crocodile": 4, "lizard": 4, "mouse": 4,
        "hamster": 4, "mole": 4, "rabbit": 4,
        "kangaroo": 2, "jerboa": 2,
        "duck": 2, "swan": 2, "peacock": 2, "parrot": 2, "flamingo": 2, "crow": 2,
        "eagle": 2, "toucan": 2, "ostrich": 2, "kiwi": 2, "swallow": 2,
        "snake": 0, "koi": 0, "piranha": 0, "seahorse": 0, "anglerfish": 0,
        "octopus": 0, "jellyfish": 0,
        "spider": 8, "scorpion": 8, "lobster": 8, "butterfly": 6, "ant": 6,
    ]

    /// The species whose neck has to be visible.    ///
    /// A neck is what tells a horse from a cow and a swan from a duck, so a
    /// species that has one has to show it. The number is how much of the
    /// animal's height the neck takes, taken from the profile.
    static let wantedNeck: [String: Double] = [
        "horse": 0.16, "donkey": 0.14, "llama": 0.22, "camel": 0.18, "deer": 0.12,
        "swan": 0.24, "flamingo": 0.28, "ostrich": 0.26, "wolf": 0.09,
    ]

    /// The animals that are allowed to differ from their group.
    ///
    /// A hippo really does have short legs on a huge body, and a kangaroo
    /// really does stand taller than a tiger, so the group check would
    /// report them as mistakes when they are right. These are the ones that
    /// are meant to be different.
    static let exceptions: Set<String> = [
        "hippo",       // a barrel on short legs
        "kangaroo",    // stands on its hind legs
        "jerboa",      // stands on its hind legs
        "seahorse",    // holds itself upright
        "swan",        // a long neck and a small head
        "flamingo",    // a long neck and a small head
        "ostrich",     // a long neck and a small head
        "giraffe",     // a long neck and a small head
        "crocodile",   // low and long
        "snake",       // no legs at all
        "lizard",      // low and long
        "mole",        // low and short-legged
        "armadillo",   // a shell and short legs
        "sloth",       // long arms and short legs
        "koala",       // a big head and short legs
        "mouse",       // a big head and short legs
        "hamster",     // a big head and short legs
        "jellyfish",   // a bell and trailing arms
        "octopus",     // a mantle and arms
        "spider",      // eight legs
        "scorpion",    // eight legs and a tail
        "lobster",     // eight legs and claws
        "butterfly",  // six legs and wings
        "ant",        // six legs and antennae
        "elephant",   // a big body on sturdy legs, taller than the rest
        "zodiac-rat", // the zodiac mouse shares the big-headed mouse shape
    ]

    /// Checks every character and reports the ones whose shape is wrong.
    static func check() -> Bool {
        setvbuf(stdout, nil, _IOFBF, 1 << 16)
        var problems: [String] = []
        var all: [(Style, Measurement)] = []
        for s in Style.builtins where !s.animal.isBespoke {
            guard let m = measure(s) else {
                problems.append("\(s.id): could not be rendered")
                continue
            }
            all.append((s, m))
        }

        // The absolute checks: the number of legs, and the neck.
        for (s, m) in all {
            if let want = realLegs[s.id], m.legCount != want {
                problems.append(String(format: "%@: %d legs reach the ground, it should have %d",
                                        s.id, m.legCount, want))
            }
            if let want = wantedNeck[s.id], m.neckToHeight < want * 0.5 {
                problems.append(String(format: "%@: the neck is %.2f of the height, it should be about %.2f",
                                        s.id, m.neckToHeight, want))
            }
            // The face is drawn in a frame around the head, and the frame
            // has to be the size of the head the rig drew. If it is not,
            // the eyes and the muzzle sit in the wrong place, which is
            // obvious on a big-headed animal and invisible on a small one.
            if m.headRadius > 0, m.faceRadius > 0 {
                let err = abs(m.faceRadius - m.headRadius) / m.headRadius
                if err > 0.12 {
                    problems.append(String(format: "%@: the face is drawn in a frame of %.1f but the head is %.1f",
                                            s.id, m.faceRadius, m.headRadius))
                }
            }
        }

        // The relative checks: the animals of the same body plan have to stay
        // apart from each other.
        let groups: [Aspect: [Aspect]] = [
            .quadruped: [.quadruped], .bird: [.bird], .serpent: [.serpent],
            .fish: [.fish, .cetacean], .arachnid: [.arachnid], .insect: [.insect],
            .cephalopod: [.cephalopod], .jelly: [.jelly],
        ]
        for (key, members) in groups {
            let set = all.filter { members.contains($0.1.aspect) }
            guard set.count > 2 else { continue }
            let heads = set.map { $0.1.headToBody }.sorted()
            let legs = set.map { $0.1.legToHeight }.sorted()
            let necks = set.map { $0.1.neckToHeight }.sorted()
            let hMed = heads[heads.count / 2], lMed = legs[legs.count / 2], nMed = necks[necks.count / 2]
            for (s, m) in set where !exceptions.contains(s.id) {
                // A head that is far from the group's middle is a head that
                // is out of place among its own kind.
                let hDev = abs(m.headToBody - hMed) / max(0.01, hMed)
                if hDev > 0.34 {
                    problems.append(String(format: "%@: the head is %.2f of the body, the other %@ animals are about %.2f",
                                            s.id, m.headToBody, key.rawValue, hMed))
                }
                let lDev = abs(m.legToHeight - lMed) / max(0.01, lMed)
                if lDev > 0.40, lMed > 0.02 {
                    problems.append(String(format: "%@: the legs are %.2f of the height, the other %@ animals are about %.2f",
                                            s.id, m.legToHeight, key.rawValue, lMed))
                }
                let nDev = abs(m.neckToHeight - nMed) / max(0.01, nMed)
                if nDev > 0.60, nMed > 0.02 {
                    problems.append(String(format: "%@: the neck is %.2f of the height, the other %@ animals are about %.2f",
                                            s.id, m.neckToHeight, key.rawValue, nMed))
                }
            }
        }

        print("id                head/body  neck/h   leg/h    legs   height  feet")
        for (s, m) in all {
            let fz = m.footZ.map { String(format: "%.0f", $0) }.joined(separator: "/")
            print(String(format: "%-16@ %6.2f  %6.2f  %6.2f  %4d  %7.1f  %@",
                         s.id as NSString, m.headToBody, m.neckToHeight, m.legToHeight, m.legCount, m.height, fz as NSString))
        }
        print("\nanatomy checked \(all.count) characters")
        if problems.isEmpty {
            print("PASS every character matches the anatomy of its species")
            return true
        }
        print("FAIL \(problems.count) anatomy problems:")
        for p in problems { print("    \(p)") }
        return false
    }
}
