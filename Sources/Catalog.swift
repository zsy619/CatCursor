import AppKit
import simd

// MARK: - The 50 new catalogue species
//
// These are appended as a separate enum extension so the original Animal enum
// stays readable. `Animal.allCases` covers them through the catalogue list.

enum Catalog {
    /// The species added by the catalogue, in menu order.
    static let names: [(id: String, zh: String, en: String, group: AnimalGroup)] = [
        // Farm stock
        ("cow", "奶牛", "Cow", .farm),
        ("sheep", "绵羊", "Sheep", .farm),
        ("horse", "白马", "Horse", .farm),
        ("goat", "山羊", "Goat", .farm),
        ("sheepdog", "牧羊犬", "Sheepdog", .farm),
        ("donkey", "毛驴", "Donkey", .farm),
        ("llama", "羊驼", "Llama", .farm),
        ("camel", "骆驼", "Camel", .farm),
        // Wildlife
        ("deer", "小鹿", "Deer", .wild),
        ("elephant", "大象", "Elephant", .wild),
        ("hippo", "河马", "Hippo", .wild),
        ("rhino", "犀牛", "Rhino", .wild),
        ("lion", "狮子", "Lion", .wild),
        ("tiger", "老虎", "Tiger", .wild),
        ("leopard", "豹子", "Leopard", .wild),
        ("wolf", "灰狼", "Wolf", .wild),
        ("raccoon", "浣熊", "Raccoon", .wild),
        ("kangaroo", "袋鼠", "Kangaroo", .wild),
        ("koala", "考拉", "Koala", .wild),
        ("sloth", "树懒", "Sloth", .wild),
        // Reptiles and small critters
        ("crocodile", "鳄鱼", "Crocodile", .reptile),
        ("lizard", "蜥蜴", "Lizard", .reptile),
        ("snake", "小蛇", "Snake", .reptile),
        ("armadillo", "犰狳", "Armadillo", .reptile),
        // Tiny companions
        ("mouse", "小老鼠", "Mouse", .small),
        ("hamster", "仓鼠", "Hamster", .small),
        ("jerboa", "跳鼠", "Jerboa", .small),
        ("mole", "鼹鼠", "Mole", .small),
        ("rabbit", "野兔", "Rabbit", .small),
        // Birds
        ("duck", "鸭子", "Duck", .birds),
        ("swan", "天鹅", "Swan", .birds),
        ("peacock", "孔雀", "Peacock", .birds),
        ("parrot", "鹦鹉", "Parrot", .birds),
        ("flamingo", "火烈鸟", "Flamingo", .birds),
        ("crow", "乌鸦", "Crow", .birds),
        ("eagle", "雄鹰", "Eagle", .birds),
        ("toucan", "巨嘴鸟", "Toucan", .birds),
        ("ostrich", "鸵鸟", "Ostrich", .birds),
        ("kiwi", "几维鸟", "Kiwi", .birds),
        ("swallow", "家燕", "Swallow", .birds),
        // Marine life
        ("koi", "锦鲤", "Koi", .ocean),
        ("piranha", "食人鱼", "Piranha", .ocean),
        ("seahorse", "海马", "Seahorse", .ocean),
        ("anglerfish", "鮟鱇鱼", "Anglerfish", .ocean),
        ("octopus", "章鱼", "Octopus", .invert),
        ("jellyfish", "水母", "Jellyfish", .invert),
        // Invertebrates
        ("spider", "蜘蛛", "Spider", .invert),
        ("scorpion", "蝎子", "Scorpion", .invert),
        ("butterfly", "蝴蝶", "Butterfly", .invert),
        ("ant", "蚂蚁", "Ant", .invert),
        ("lobster", "龙虾", "Lobster", .invert),
        // Chinese zodiac pair with their own species (the other ten use existing species)
        ("dragon", "祥龙", "Dragon", .zodiac),
        ("monkey", "灵猴", "Monkey", .zodiac),
    ]

    /// The catalogue species, in menu order.
    static let animals: [String] = names.map { $0.id }

    /// The catalogue species, indexed by id.
    ///
    /// The lookups below used to walk the whole list for every question, and
    /// the gallery asks for a species name once per character per redraw.
    /// The dictionary turns each of those into a single hash lookup.
    static let byID: [String: (zh: String, en: String, group: AnimalGroup)] =
        Dictionary(names.map { ($0.id, (zh: $0.zh, en: $0.en, group: $0.group)) }, uniquingKeysWith: { a, _ in a })

    /// The Chinese display name for a catalogue species.
    static func zh(_ id: String) -> String? { byID[id]?.zh }
    /// The speech-bubble word for each catalogue species.
    static let words: [String: String] = [
        "cow": "MOO!", "sheep": "BAA!", "horse": "NEIGH!", "goat": "BAA!", "sheepdog": "WOOF!",
        "donkey": "BRAY!", "llama": "BAA!", "alpaca": "BAA!", "camel": "GRR!", "deer": "BARK!",
        "elephant": "PAW!", "hippo": "WHEE!", "rhino": "SNORT!", "lion": "ROAR!", "tiger": "ROAR!",
        "leopard": "ROAR!", "wolf": "HOWL!", "raccoon": "CHIRP!", "kangaroo": "HOP!", "koala": "MEOW!",
        "sloth": "SIGH~", "zebra": "WHINNY!", "crocodile": "GRR!", "lizard": "TICK!", "snake": "HISS!",
        "armadillo": "CLATTER!", "otter": "YIP!", "mouse": "SQUEAK!", "hamster": "SQUEAK!",
        "guineapig": "WHEEK!", "jerboa": "TRILL!", "mole": "SQUEAK!", "rabbit": "THUMP!",
        "duck": "QUACK!", "swan": "HISS!", "peacock": "SCREECH!", "parrot": "SQUAWK!",
        "flamingo": "HONK!", "pigeon": "COO!", "crow": "CAW!", "eagle": "SCREECH!", "toucan": "CLATTER!",
        "ostrich": "BOOM!", "kiwi": "SHRIEK!", "swallow": "CHEEP!", "macaw": "SCREECH!", "whale": "SONG!", "koi": "PLOP!",
        "piranha": "CHOMP!", "seahorse": "SNICK!", "anglerfish": "LURE!", "octopus": "BLUB!",
        "jellyfish": "PULSE!", "spider": "TICK!", "scorpion": "CHITTER!", "butterfly": "FLUTTER!",
        "ant": "SCRATCH!", "lobster": "CLICK!",
        "dragon": "ROAR!", "monkey": "OO-AA!"
    ]
    /// The English display name for a catalogue species.
    static func en(_ id: String) -> String? { byID[id]?.en }
    /// The group a catalogue species belongs to.
    static func group(_ id: String) -> AnimalGroup { byID[id]?.group ?? .cats }
}
