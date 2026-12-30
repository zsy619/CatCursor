import Foundation

// MARK: - Declarative species description
//
// Adding an animal should be a row of DATA, not a new branch in Rig.swift.
// Every species is described by a `SpeciesProfile`: which rig family (aspect)
// builds its body, plus the proportions and features that make its silhouette
// recognisable. The rig and the animator read this profile and nothing else.

/// The rig family that builds a species' body.
enum Aspect: String {
    /// Four legs on the ground: the default mammal plan.
    case quadruped
    /// Two legs, wings and a beak.
    case bird
    /// Fins, no legs, a horizontal swimming body.
    case fish
    /// A long limbless body that undulates along the ground.
    case serpent
    /// Eight jointed legs.
    case arachnid
    /// Six legs and a pair of antennae.
    case insect
    /// Flippers and a horizontal tail fluke.
    case cetacean
    /// A round head with radiating arms.
    case cephalopod
    /// A pulsing bell with trailing tentacles.
    case jelly
}

/// Head outline variants.
enum HeadShape: String {
    /// Round and soft, like a cat or a bear.
    case round
    /// A long tapering wedge, like a horse or a crocodile.
    case wedge
    /// Wide and flat, like a frog or a hippo.
    case flat
    /// Small and narrow on a long neck.
    case long
    /// Short and blunt, like a bear or a koala.
    case blunt
}

/// Ear variants.
enum EarShape: String {
    case pointy      // triangular and upright
    case round       // circular
    case long        // tall and upright, like a rabbit
    case floppy      // hanging down
    case tiny        // barely visible
    case tufted      // upright with a tuft
    case bigEars     // oversized, like a mouse or a koala
    case none
}

/// Snout variants.
enum MuzzleShape: String {
    case soft        // a short furry snout
    case long        // an elongated snout
    case blunt       // a stubby muzzle
    case disc        // a flat disc, like a pig
    case beak        // a hard pointed bill
    case none
}

/// Foot variants.
enum LegStyle: String {
    case plantigrade  // the paw sits flat, like a bear
    case digitigrade  // the heel lifts, like a cat or a kangaroo
    case hoofed       // a single hard hoof, like a horse
    case cloven       // a split hoof, like a cow or a deer
    case tiny         // short legs close to the body
}

/// How a species moves.
enum Gait: String {
    case walk      // a four-beat walking cycle
    case trot      // a two-beat diagonal pace, like a horse
    case scamper   // very fast, small, jittery
    case waddle    // a side-to-side roll, like a bird
    case slither   // an undulating S-wave along the ground
    case scuttle   // many legs moving in a ripple
    case flutter   // wings beating
    case pulse     // the body contracts and relaxes
    case swim      // a horizontal S-wave
    case hop       // crouch, launch, glide
}

/// Optional features that a species carries.
enum Extra: String {
    case trunk      // an elephant's trunk
    case hump       // a camel's hump
    case mane       // a lion's or horse's mane
    case ruff       // a lion's cheek ruff
    case antlers    // a deer's antlers
    case bigEars    // oversized, veiny ears
    case shell      // a banded armoured shell
    case whiskers   // fine bristles around the muzzle
    case tusks      // curved ivory tusks
    case crest      // a plume on top of the head
    case lure       // a dangling fishing lure
    case webbed     // webbed feet
    case pouches    /// a belly pouch, like a kangaroo
    case forkedTail /// a deeply forked tail, like a swallow's
    case pointedWings // long, narrow, sharply pointed wings
    case horns      // a pair of horns, like a cow or a goat
    case rhinoHorn  // one or two horns on the snout
    case beard      // a chin beard, like a goat
    case wool       // a woolly coat that thickens the silhouette
    case flatBill   // a broad, flat bill, like a duck
    case hookedBeak // a hooked raptor or parrot beak
    case hugeBill   // an oversized bill, like a toucan
    case bentBill   // a bill that bends down, like a flamingo
    case longBeak   // a long slender bill, like a kiwi
    case fanTail    // a fanned train of feathers, like a peacock
    case claws      // a pair of pincers, like a lobster
    case stinger    // an arched tail ending in a sting
    case limbless   // no legs at all, like a snake
    case upright    // a vertical body, like a seahorse
    case ridges     // bony plates along the back, like a crocodile
    case twoToes    // two toes on a foot, like an ostrich
}

/// The menu and gallery grouping a species belongs to.
enum AnimalGroup: String, CaseIterable, Identifiable, Codable {
    case cats, pandas, zodiac, dinos, ocean, birds, farm, wild, reptile, small, invert, friends, custom
    var id: String { rawValue }
    var label: String {
        switch self {
        case .cats: return "猫咪与萌宠 · Cats & Friends"
        case .pandas: return "熊猫 · Pandas"
        case .zodiac: return "十二生肖 · Chinese Zodiac"
        case .dinos: return "恐龙 · Dinosaurs"
        case .ocean: return "海洋与极地 · Ocean & Polar"
        case .birds: return "鸟类 · Birds"
        case .farm: return "农场家畜 · Farm Animals"
        case .wild: return "野生动物 · Wildlife"
        case .reptile: return "爬行小兽 · Reptiles & Critters"
        case .small: return "袖珍萌物 · Tiny Companions"
        case .invert: return "无脊椎奇客 · Invertebrates"
        case .friends: return "新伙伴 · New Friends"
        case .custom: return "自定义 · Custom"
        }
    }
    /// The order groups appear in the menu.
    var order: Int {
        switch self {
        case .cats: return 0
        case .pandas: return 1
        case .zodiac: return 2
        case .dinos: return 3
        case .ocean: return 4
        case .birds: return 5
        case .farm: return 6
        case .wild: return 7
        case .reptile: return 8
        case .small: return 9
        case .invert: return 10
        case .friends: return 11
        case .custom: return 12
        }
    }
}

/// Everything the rig and the animator need to know about one species.
struct SpeciesProfile {
    var aspect: Aspect = .quadruped
    var head: HeadShape = .round
    var ears: EarShape = .pointy
    var muzzle: MuzzleShape = .soft
    var legs: LegStyle = .plantigrade
    var gait: Gait = .walk
    var extras: [Extra] = []
    /// Neck length as a multiple of the standard neck.
    var neck: Float = 1
    /// Leg length as a multiple of the standard leg.
    var legLen: Float = 1
    /// Torso length as a multiple of the standard torso.
    var bodyLen: Float = 1
    /// Torso girth as a multiple of the standard torso.
    var girth: Float = 1
    /// Head size as a multiple of the standard head.
    var headSize: Float = 1
    var tail: TailKind = .classic
    /// Tail length as a multiple of the standard tail.
    var tailLen: Float = 1
    var pattern: Pattern = .solid
    var group: AnimalGroup = .cats
}

extension SpeciesProfile {
    /// The radius of the head, before the style's own head size is applied.
    ///
    /// The head's shape decides how round it is, and that is what tells a
    /// cat from a horse from a crocodile. The radius lives here so the pose
    /// and the rig agree on it: the pose has to know how big the head is to
    /// place it high enough for the neck to show.
    var headRadiusBase: Float {
        switch head {
        case .wedge: return 15.5
        case .flat: return 15.0
        case .long: return 13.5
        case .blunt: return 14.5
        case .round: return 16.0
        }
    }
    /// How long the neck shows, in the units the rig works in.
    ///
    /// A short-necked animal's head sits almost on its shoulders; a
    /// long-necked one's is carried well above them. The number is what the
    /// gap between the chest and the head has to be, so the neck is a neck
    /// and not a gap hidden behind the head.
    ///
    /// The scale is chosen so that a neck of 1.0 already shows: even a dog
    /// has a visible neck between its shoulders and its skull, and the
    /// animals with a long neck show a long one.
    var neckGap: Float {
        max(0, (neck - 0.62) * 26)
    }
}

extension Animal {
    /// The species description. The hand-tuned animals keep their bespoke rigs,
    /// so they fall back to the default profile.
    var profile: SpeciesProfile { SpeciesData.profiles[rawValue] ?? SpeciesProfile() }

    /// The coat pattern a species starts with. The hand-tuned animals carry their
    /// own pattern, so the table below only covers the catalogue species.
    var profilePattern: Pattern {
        switch self {
        case .panda: return .panda
        case .redpanda: return .redpanda
        case .trex, .triceratops, .stegosaurus, .pinkdino, .shark, .dolphin, .turtle, .crocodile, .piranha, .anglerfish: return .belly
        case .fish: return .scales
        case .rooster, .goose, .owl: return .feather
        case .penguin: return .tuxedo
        case .seal, .corgi: return .tuxedo
        case .giraffe: return .giraffe
        case .cow, .sheepdog, .pig: return .patches
        case .sheep: return .points
        case .spider, .octopus, .koi, .leopard, .tiger, .deer, .peacock, .parrot, .lizard, .snake, .butterfly: return .spots
        case .fox, .raccoon, .crow: return .tuxedo
        default: return .solid
        }
    }

    /// Whether a species wears a nose by default.
    var profilePatternNeedsNose: Bool {
        switch self {
        case .fox, .bear, .panda, .redpanda, .corgi, .seal, .capybara, .squirrel, .pig, .hedgehog, .dog, .cat, .bunny: return true
        default: return false
        }
    }

    /// True for the animals whose geometry was hand-tuned one by one.
    /// Everything else is built from `profile`.
    var isBespoke: Bool {
        switch self {
        case .cat, .fox, .bunny, .bear, .dog, .picture, .panda, .redpanda, .trex, .triceratops,
             .stegosaurus, .pinkdino, .fish, .rooster, .goose, .shark, .seal, .capybara, .corgi,
             .penguin, .dolphin, .turtle, .owl, .crab, .frog, .squirrel, .pig, .hedgehog, .giraffe:
            return true
        default:
            return false
        }
    }

    /// The group shown in the menu and the gallery.
    var group: AnimalGroup { isBespoke ? bespokeGroup : profile.group }
    /// A character the user made themselves.
    var isCustom: Bool { false }

    private var bespokeGroup: AnimalGroup {
        switch self {
        case .panda, .redpanda: return .pandas
        case .trex, .triceratops, .stegosaurus, .pinkdino: return .dinos
        case .fish, .shark, .seal, .dolphin, .turtle: return .ocean
        case .penguin: return .ocean
        case .rooster, .goose, .owl: return .birds
        case .crab, .frog, .squirrel, .pig, .hedgehog, .giraffe: return .friends
        default: return .cats
        }
    }
}
