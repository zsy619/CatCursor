import Foundation

// The species catalogue. Every row here is DATA: the rig and the animator build
// the body from the profile, so no new code branches are needed for a new animal.
//
// The 50 new species are grouped by the silhouette that makes them recognisable
// at desktop-pet size: hoofed stock, big predators, tiny rodents, long bodies,
// birds, marine life and invertebrates.

enum SpeciesData {
    static let profiles: [String: SpeciesProfile] = {
        var p: [String: SpeciesProfile] = [:]

        func add(_ name: String, _ profile: SpeciesProfile) { p[name] = profile }

        // MARK: Farm stock
        add("cow", SpeciesProfile(aspect: .quadruped, head: .long, ears: .floppy, muzzle: .blunt,
                                  legs: .cloven, gait: .walk, extras: [.horns], neck: 1.2, legLen: 1.25,
                                  bodyLen: 1.32, girth: 1.18, headSize: 1.08, tail: .classic, tailLen: 1.15,
                                  pattern: .patches, group: .farm))
        add("sheep", SpeciesProfile(aspect: .quadruped, head: .long, ears: .floppy, muzzle: .long,
                                    legs: .cloven, gait: .walk, extras: [.wool], neck: 0.95, legLen: 0.92,
                                    bodyLen: 1.12, girth: 0.98, headSize: 0.95, tail: .puff, tailLen: 0.35,
                                    pattern: .points, group: .farm))
        add("horse", SpeciesProfile(aspect: .quadruped, head: .long, ears: .pointy, muzzle: .long,
                                    legs: .hoofed, gait: .trot, extras: [.mane], neck: 1.85, legLen: 1.5,
                                    bodyLen: 1.3, girth: 1.02, headSize: 1.08, tail: .classic, tailLen: 1.55,
                                    pattern: .solid, group: .farm))
        add("goat", SpeciesProfile(aspect: .quadruped, head: .wedge, ears: .floppy, muzzle: .blunt,
                                   legs: .cloven, gait: .walk, extras: [.horns, .beard], neck: 1.15, legLen: 0.95,
                                   bodyLen: 1.05, girth: 0.92, headSize: 0.94, tail: .puff, tailLen: 0.35,
                                   pattern: .solid, group: .farm))
        add("sheepdog", SpeciesProfile(aspect: .quadruped, head: .round, ears: .floppy, muzzle: .soft,
                                       legs: .plantigrade, gait: .scamper, neck: 1.05, legLen: 0.95,
                                       bodyLen: 1.05, girth: 1.0, headSize: 1.0, tail: .classic, tailLen: 0.9,
                                       pattern: .patches, group: .farm))
        add("donkey", SpeciesProfile(aspect: .quadruped, head: .long, ears: .long, muzzle: .long,
                                     legs: .hoofed, gait: .trot, neck: 1.4, legLen: 1.25, bodyLen: 1.15,
                                     girth: 0.95, headSize: 1.05, tail: .classic, tailLen: 0.8,
                                     pattern: .solid, group: .farm))
        add("llama", SpeciesProfile(aspect: .quadruped, head: .long, ears: .long, muzzle: .blunt,
                                    legs: .plantigrade, gait: .walk, neck: 2.0, legLen: 1.3, bodyLen: 1.15,
                                    girth: 1.05, headSize: 0.95, tail: .puff, tailLen: 0.4,
                                    pattern: .solid, group: .farm))
        add("camel", SpeciesProfile(aspect: .quadruped, head: .long, ears: .round, muzzle: .long,
                                    legs: .cloven, gait: .walk, extras: [.hump], neck: 2.05, legLen: 1.55,
                                    bodyLen: 1.2, girth: 1.0, headSize: 1.0, tail: .classic, tailLen: 0.7,
                                    pattern: .solid, group: .farm))
        add("deer", SpeciesProfile(aspect: .quadruped, head: .wedge, ears: .pointy, muzzle: .blunt,
                                   legs: .cloven, gait: .walk, extras: [.antlers], neck: 1.25, legLen: 1.3,
                                   bodyLen: 1.1, girth: 0.9, headSize: 0.95, tail: .puff, tailLen: 0.35,
                                   pattern: .spots, group: .wild))
        add("elephant", SpeciesProfile(aspect: .quadruped, head: .blunt, ears: .bigEars, muzzle: .long,
                                      legs: .plantigrade, gait: .walk, extras: [.trunk, .tusks], neck: 0.55,
                                      legLen: 1.45, bodyLen: 1.32, girth: 1.28, headSize: 1.18,
                                      tail: .classic, tailLen: 0.55, pattern: .solid, group: .wild))
        add("hippo", SpeciesProfile(aspect: .quadruped, head: .flat, ears: .tiny, muzzle: .blunt,
                                    legs: .plantigrade, gait: .waddle, neck: 0.40, legLen: 0.78,
                                    bodyLen: 1.62, girth: 1.06, headSize: 1.06, tail: .puff, tailLen: 0.25,
                                    pattern: .solid, group: .wild))
        add("rhino", SpeciesProfile(aspect: .quadruped, head: .wedge, ears: .round, muzzle: .long,
                                    legs: .plantigrade, gait: .walk, extras: [.rhinoHorn], neck: 0.7, legLen: 1.12,
                                    bodyLen: 1.28, girth: 1.18, headSize: 1.12, tail: .puff, tailLen: 0.3,
                                    pattern: .solid, group: .wild))
        add("crocodile", SpeciesProfile(aspect: .serpent, head: .wedge, ears: .none, muzzle: .long,
                                        legs: .tiny, gait: .slither, extras: [.ridges], neck: 0.55,
                                        bodyLen: 1.75, girth: 1.05, headSize: 1.12, tail: .classic, tailLen: 1.7,
                                        pattern: .belly, group: .reptile))
        add("lizard", SpeciesProfile(aspect: .serpent, head: .wedge, ears: .none, muzzle: .blunt,
                                     legs: .tiny, gait: .slither, neck: 0.7, bodyLen: 1.22, girth: 0.92,
                                     headSize: 1.02, tail: .classic, tailLen: 1.45, pattern: .spots,
                                     group: .reptile))
        add("snake", SpeciesProfile(aspect: .serpent, head: .wedge, ears: .none, muzzle: .blunt,
                                    legs: .tiny, gait: .slither, extras: [.limbless], neck: 0.35, bodyLen: 1.55, girth: 0.7,
                                    headSize: 0.88, tail: .classic, tailLen: 1.9, pattern: .spots,
                                    group: .reptile))

        // MARK: Big predators
        add("lion", SpeciesProfile(aspect: .quadruped, head: .round, ears: .round, muzzle: .soft,
                                   legs: .digitigrade, gait: .walk, extras: [.mane, .ruff], neck: 1.05,
                                   legLen: 1.15, bodyLen: 1.25, girth: 1.18, headSize: 1.18,
                                   tail: .classic, tailLen: 1.35, pattern: .solid, group: .wild))
        add("tiger", SpeciesProfile(aspect: .quadruped, head: .round, ears: .round, muzzle: .soft,
                                    legs: .digitigrade, gait: .walk, extras: [.ruff], neck: 1.0,
                                    legLen: 1.15, bodyLen: 1.25, girth: 1.15, headSize: 1.1,
                                    tail: .classic, tailLen: 1.3, pattern: .tabby, group: .wild))
        add("leopard", SpeciesProfile(aspect: .quadruped, head: .round, ears: .round, muzzle: .soft,
                                      legs: .digitigrade, gait: .walk, neck: 1.0, legLen: 1.05,
                                      bodyLen: 1.15, girth: 1.0, headSize: 1.05, tail: .classic, tailLen: 1.2,
                                      pattern: .spots, group: .wild))
        add("wolf", SpeciesProfile(aspect: .quadruped, head: .wedge, ears: .pointy, muzzle: .long,
                                   legs: .plantigrade, gait: .walk, neck: 1.35, legLen: 1.15,
                                   bodyLen: 1.2, girth: 0.95, headSize: 1.05, tail: .classic, tailLen: 1.2,
                                   pattern: .solid, group: .wild))
        add("raccoon", SpeciesProfile(aspect: .quadruped, head: .wedge, ears: .round, muzzle: .blunt,
                                      legs: .plantigrade, gait: .scamper, extras: [.whiskers], neck: 1.0, legLen: 0.85,
                                      bodyLen: 1.0, girth: 1.0, headSize: 1.0, tail: .ringed, tailLen: 1.0,
                                      pattern: .tuxedo, group: .wild))
        add("kangaroo", SpeciesProfile(aspect: .quadruped, head: .wedge, ears: .long, muzzle: .blunt,
                                       legs: .digitigrade, gait: .hop, extras: [.pouches], neck: 1.05,
                                       legLen: 1.35, bodyLen: 1.1, girth: 1.05, headSize: 0.92,
                                       tail: .classic, tailLen: 1.35, pattern: .solid, group: .wild))
        add("koala", SpeciesProfile(aspect: .quadruped, head: .blunt, ears: .bigEars, muzzle: .blunt,
                                    legs: .plantigrade, gait: .scamper, neck: 0.6, legLen: 0.7,
                                    bodyLen: 1.05, girth: 1.2, headSize: 1.2, tail: .puff, tailLen: 0.3,
                                    pattern: .solid, group: .wild))
        add("sloth", SpeciesProfile(aspect: .quadruped, head: .round, ears: .tiny, muzzle: .blunt,
                                    legs: .plantigrade, gait: .scamper, neck: 0.8, legLen: 0.75,
                                    bodyLen: 1.05, girth: 1.15, headSize: 0.95, tail: .puff, tailLen: 0.3,
                                    pattern: .solid, group: .wild))
        add("armadillo", SpeciesProfile(aspect: .quadruped, head: .wedge, ears: .round, muzzle: .long,
                                         legs: .tiny, gait: .scamper, extras: [.shell], neck: 0.7,
                                         legLen: 0.6, bodyLen: 1.2, girth: 1.2, headSize: 0.9,
                                         tail: .classic, tailLen: 1.1, pattern: .belly, group: .reptile))

        // MARK: Tiny companions
        add("mouse", SpeciesProfile(aspect: .quadruped, head: .round, ears: .bigEars, muzzle: .blunt,
                                    legs: .digitigrade, gait: .scamper, extras: [.whiskers], neck: 0.8, legLen: 0.55, bodyLen: 0.85,
                                    girth: 0.85, headSize: 1.05, tail: .classic, tailLen: 1.2,
                                    pattern: .solid, group: .small))
        add("hamster", SpeciesProfile(aspect: .quadruped, head: .round, ears: .round, muzzle: .blunt,
                                      legs: .tiny, gait: .scamper, neck: 0.7, legLen: 0.5, bodyLen: 0.9,
                                      girth: 1.05, headSize: 1.1, tail: .puff, tailLen: 0.25,
                                      pattern: .solid, group: .small))
        add("jerboa", SpeciesProfile(aspect: .quadruped, head: .round, ears: .bigEars, muzzle: .blunt,
                                     legs: .digitigrade, gait: .hop, neck: 0.7, legLen: 1.1, bodyLen: 0.8,
                                     girth: 0.85, headSize: 1.0, tail: .classic, tailLen: 1.1,
                                     pattern: .solid, group: .small))
        add("mole", SpeciesProfile(aspect: .quadruped, head: .wedge, ears: .tiny, muzzle: .long,
                                   legs: .plantigrade, gait: .scamper, neck: 0.6, legLen: 0.5,
                                   bodyLen: 1.1, girth: 1.05, headSize: 0.85, tail: .puff, tailLen: 0.4,
                                   pattern: .solid, group: .small))
        add("rabbit", SpeciesProfile(aspect: .quadruped, head: .round, ears: .long, muzzle: .soft,
                                     legs: .digitigrade, gait: .hop, neck: 0.85, legLen: 0.85,
                                     bodyLen: 1.15, girth: 1.0, headSize: 0.92, tail: .puff, tailLen: 0.3,
                                     pattern: .solid, group: .small))

        // MARK: Birds
        add("duck", SpeciesProfile(aspect: .bird, head: .round, ears: .none, muzzle: .beak,
                                   legs: .plantigrade, gait: .waddle, extras: [.flatBill, .webbed], neck: 0.95, legLen: 0.7, bodyLen: 1.1,
                                   girth: 1.15, headSize: 1.0, tail: .classic, tailLen: 0.55,
                                   pattern: .solid, group: .birds))
        add("swan", SpeciesProfile(aspect: .bird, head: .round, ears: .none, muzzle: .beak,
                                   legs: .plantigrade, gait: .waddle, extras: [.flatBill, .webbed], neck: 2.4, legLen: 0.75, bodyLen: 1.15,
                                   girth: 1.05, headSize: 0.88, tail: .classic, tailLen: 0.7,
                                   pattern: .solid, group: .birds))
        add("peacock", SpeciesProfile(aspect: .bird, head: .round, ears: .none, muzzle: .beak,
                                      legs: .plantigrade, gait: .waddle, extras: [.crest, .fanTail], neck: 1.2,
                                      legLen: 1.05, bodyLen: 1.05, girth: 1.0, headSize: 0.92,
                                      tail: .classic, tailLen: 1.9, pattern: .spots, group: .birds))
        add("parrot", SpeciesProfile(aspect: .bird, head: .round, ears: .none, muzzle: .beak,
                                     legs: .plantigrade, gait: .flutter, extras: [.crest, .hookedBeak], neck: 0.9,
                                     legLen: 0.8, bodyLen: 0.95, girth: 1.05, headSize: 1.08,
                                     tail: .classic, tailLen: 1.45, pattern: .spots, group: .birds))
        add("flamingo", SpeciesProfile(aspect: .bird, head: .round, ears: .none, muzzle: .beak,
                                       legs: .plantigrade, gait: .waddle, extras: [.bentBill, .webbed], neck: 2.6, legLen: 1.7,
                                       bodyLen: 0.95, girth: 0.92, headSize: 0.82, tail: .classic,
                                       tailLen: 0.5, pattern: .solid, group: .birds))
        add("crow", SpeciesProfile(aspect: .bird, head: .round, ears: .none, muzzle: .beak,
                                   legs: .plantigrade, gait: .flutter, neck: 1.0, legLen: 0.9,
                                   bodyLen: 1.0, girth: 1.0, headSize: 1.0, tail: .classic,
                                   tailLen: 1.1, pattern: .tuxedo, group: .birds))
        add("eagle", SpeciesProfile(aspect: .bird, head: .round, ears: .none, muzzle: .beak,
                                    legs: .plantigrade, gait: .flutter, extras: [.hookedBeak], neck: 0.9, legLen: 1.0,
                                    bodyLen: 1.1, girth: 1.08, headSize: 1.08, tail: .classic,
                                    tailLen: 1.05, pattern: .solid, group: .birds))
        add("toucan", SpeciesProfile(aspect: .bird, head: .round, ears: .none, muzzle: .beak,
                                     legs: .plantigrade, gait: .flutter, extras: [.hugeBill], neck: 0.85, legLen: 0.85,
                                     bodyLen: 1.0, girth: 1.02, headSize: 1.05, tail: .classic,
                                     tailLen: 0.85, pattern: .solid, group: .birds))
        add("ostrich", SpeciesProfile(aspect: .bird, head: .round, ears: .tiny, muzzle: .beak,
                                      legs: .plantigrade, gait: .waddle, extras: [.twoToes], neck: 2.5, legLen: 1.95,
                                      bodyLen: 1.1, girth: 1.18, headSize: 0.8, tail: .classic,
                                      tailLen: 0.7, pattern: .solid, group: .birds))
        add("kiwi", SpeciesProfile(aspect: .bird, head: .round, ears: .none, muzzle: .beak,
                                   legs: .plantigrade, gait: .scamper, extras: [.longBeak], neck: 0.7, legLen: 0.7,
                                   bodyLen: 1.28, girth: 1.22, headSize: 1.02, tail: .puff, tailLen: 0.2,
                                   pattern: .solid, group: .birds))
        add("swallow", SpeciesProfile(aspect: .bird, head: .round, ears: .none, muzzle: .beak,
                                      legs: .plantigrade, gait: .flutter, extras: [.forkedTail, .pointedWings],
                                      neck: 0.85, legLen: 0.7, bodyLen: 0.95, girth: 0.95,
                                      headSize: 0.92, tail: .classic, tailLen: 1.35,
                                      pattern: .tuxedo, group: .birds))

        // MARK: Marine life
        add("koi", SpeciesProfile(aspect: .fish, head: .round, ears: .none, muzzle: .soft,
                                  legs: .tiny, gait: .swim, neck: 0.6, bodyLen: 1.1, girth: 1.15,
                                  headSize: 1.0, tail: .classic, tailLen: 1.3, pattern: .spots,
                                  group: .ocean))
        add("piranha", SpeciesProfile(aspect: .fish, head: .wedge, ears: .none, muzzle: .blunt,
                                      legs: .tiny, gait: .swim, neck: 0.6, bodyLen: 0.95, girth: 1.2,
                                      headSize: 1.05, tail: .classic, tailLen: 1.0, pattern: .belly,
                                      group: .ocean))
        add("seahorse", SpeciesProfile(aspect: .fish, head: .long, ears: .none, muzzle: .long,
                                       legs: .tiny, gait: .swim, extras: [.upright], neck: 0.7, bodyLen: 0.85, girth: 0.72,
                                       headSize: 0.92, tail: .classic, tailLen: 1.15, pattern: .solid,
                                       group: .ocean))
        add("anglerfish", SpeciesProfile(aspect: .fish, head: .wedge, ears: .none, muzzle: .long,
                                         legs: .tiny, gait: .swim, extras: [.lure], neck: 0.6,
                                         bodyLen: 1.15, girth: 1.3, headSize: 1.25, tail: .classic,
                                         tailLen: 1.0, pattern: .belly, group: .ocean))
        add("octopus", SpeciesProfile(aspect: .cephalopod, head: .round, ears: .none, muzzle: .soft,
                                      legs: .tiny, gait: .pulse, neck: 0.4, bodyLen: 0.9, girth: 1.25,
                                      headSize: 1.15, tail: .puff, tailLen: 0.2, pattern: .spots,
                                      group: .invert))
        add("jellyfish", SpeciesProfile(aspect: .jelly, head: .round, ears: .none, muzzle: .none,
                                        legs: .tiny, gait: .pulse, neck: 0.3, bodyLen: 0.8, girth: 1.2,
                                        headSize: 1.1, tail: .puff, tailLen: 0.2, pattern: .solid,
                                        group: .invert))

        // MARK: Invertebrates
        add("spider", SpeciesProfile(aspect: .arachnid, head: .round, ears: .none, muzzle: .none,
                                     legs: .tiny, gait: .scuttle, neck: 0.35, bodyLen: 0.85, girth: 0.82,
                                     headSize: 0.78, tail: .puff, tailLen: 0.2, pattern: .spots,
                                     group: .invert))
        add("scorpion", SpeciesProfile(aspect: .arachnid, head: .flat, ears: .none, muzzle: .none,
                                       legs: .tiny, gait: .scuttle, extras: [.claws, .stinger], neck: 0.4,
                                       bodyLen: 1.15, girth: 1.0, headSize: 0.95, tail: .classic,
                                       tailLen: 1.7, pattern: .solid, group: .invert))
        add("butterfly", SpeciesProfile(aspect: .insect, head: .round, ears: .none, muzzle: .none,
                                        legs: .tiny, gait: .flutter, neck: 0.4, bodyLen: 0.72, girth: 0.62,
                                        headSize: 0.70, tail: .puff, tailLen: 0.2, pattern: .spots,
                                        group: .invert))
        add("ant", SpeciesProfile(aspect: .insect, head: .round, ears: .none, muzzle: .none,
                                  legs: .tiny, gait: .scuttle, neck: 0.4, bodyLen: 1.05, girth: 0.62,
                                  headSize: 0.72, tail: .puff, tailLen: 0.2, pattern: .solid,
                                  group: .invert))
        add("lobster", SpeciesProfile(aspect: .arachnid, head: .wedge, ears: .none, muzzle: .blunt,
                                      legs: .tiny, gait: .scuttle, extras: [.claws], neck: 0.40, bodyLen: 1.28, girth: 0.88,
                                      headSize: 0.92, tail: .classic, tailLen: 1.55, pattern: .solid,
                                      group: .invert))

        // MARK: Zodiac
        add("dragon", SpeciesProfile(aspect: .quadruped, head: .wedge, ears: .pointy, muzzle: .long,
                                     legs: .plantigrade, gait: .trot, extras: [.horns, .mane, .whiskers, .ridges],
                                     neck: 1.35, legLen: 1.1, bodyLen: 1.5, girth: 1.08, headSize: 1.06,
                                     tail: .classic, tailLen: 1.8, pattern: .scales, group: .zodiac))
        add("monkey", SpeciesProfile(aspect: .quadruped, head: .round, ears: .round, muzzle: .blunt,
                                     legs: .plantigrade, gait: .walk, neck: 0.95, legLen: 0.98,
                                     bodyLen: 1.02, girth: 0.98, headSize: 1.08, tail: .classic, tailLen: 1.45,
                                     pattern: .solid, group: .zodiac))

        return p
    }()
}
