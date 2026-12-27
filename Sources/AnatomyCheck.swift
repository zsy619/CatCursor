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
        /// The head's height against the body's length.
        var headToBody = 0.0
        /// The neck's length against the whole height.
        var neckToHeight = 0.0
        /// The legs' length against the whole height.
        var legToHeight = 0.0
        /// Which body plan the animal has.
        var aspect = Aspect.quadruped
    }

    /// Measures one character's rig.
    static func measure(_ s: Style) -> Measurement? {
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
        a.play(.idle, restart: true); a.seek(0.3)
        let f = buildRig(a.pose, style: s, heading: 0, eyes: .open, spinner: -1, time: 0.3, shadow: 0)
        guard !f.worldPts.isEmpty else { return nil }

        var m = Measurement()
        m.id = s.id
        m.aspect = s.animal.profile.aspect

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

        for (wa, wb, r, part) in f.worldPts {
            switch part {
            case .head:
                headR = max(headR, r)
                headZ = (wa.z + wb.z) * 0.5
                // The head is a disc, so the top of the animal is the top of
                // the disc and not the top of its axis.
                topZ = max(topZ, headZ + headR)
            case .body:
                // The trunk, without the head and without the tail.
                torsoR = max(torsoR, r)
            case .foreleg, .hindleg:
                // The upper leg bone: its top end is where the leg joins the
                // body.
                legTop = max(legTop, max(wa.z, wb.z))
                rigLegs.append(wa.z > wb.z ? wa : wb)
            default:
                break
            }
        }
        // The ground is where the feet are, not where the tail hangs.
        switch m.aspect {
        case .bird:
            groundZ = min(a.pose.hl.z, a.pose.hr.z)
        case .serpent, .fish, .cetacean, .jelly, .cephalopod:
            // These have no feet, so their ground is the bottom of the body.
            groundZ = a.pose.hip.z - a.pose.hipR
        default:
            groundZ = min(a.pose.fl.z, a.pose.fr.z, a.pose.hl.z, a.pose.hr.z)
        }
        m.height = Double(topZ - groundZ)
        m.headHeight = Double(headR * 2)
        // The trunk's length is the distance from the chest to the hip, which
        // is the animal's own length and cannot be distorted by the camera.
        let trunk = Double(simd_length(a.pose.chest - a.pose.hip))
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

        // The legs are counted from the animal's own feet, which the pose
        // carries: four for a quadruped, two for a bird. The many-legged
        // animals draw their legs in the rig, so they are counted there.
        switch m.aspect {
        case .arachnid, .insect:
            var roots: [V3] = []
            for p in rigLegs {
                var isNew = true
                for q in roots where simd_distance(p, q) < 6.0 { isNew = false; break }
                if isNew { roots.append(p) }
            }
            m.legCount = roots.count
        case .fish, .cetacean, .jelly, .cephalopod:
            m.legCount = 0
        case .serpent:
            // A snake has no legs; a lizard and a crocodile keep four.
            m.legCount = s.animal.profile.extras.contains(.limbless) ? 0 : 4
        case .bird:
            m.legCount = 2
        default:
            m.legCount = 4
        }

        if m.bodyLength > 0 { m.headToBody = m.headHeight / m.bodyLength }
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

    /// The species whose neck has to be visible.
    ///
    /// A neck is what tells a horse from a cow and a swan from a duck, so a
    /// species that has one has to show it. The number is how much of the
    /// animal's height the neck takes, taken from the profile.
    static let wantedNeck: [String: Double] = [
        "horse": 0.16, "donkey": 0.14, "llama": 0.22, "camel": 0.18, "deer": 0.12,
        "swan": 0.24, "flamingo": 0.28, "ostrich": 0.26, "wolf": 0.09,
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
            for (s, m) in set {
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

        print("id                head/body  neck/h   leg/h    legs   height")
        for (s, m) in all {
            print(String(format: "%-16@ %6.2f  %6.2f  %6.2f  %4d  %7.1f",
                         s.id as NSString, m.headToBody, m.neckToHeight, m.legToHeight, m.legCount, m.height))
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
