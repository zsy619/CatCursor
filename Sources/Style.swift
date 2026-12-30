import AppKit
import simd

enum Animal: String, Codable, CaseIterable, Identifiable {
    case cat, fox, bunny, bear, dog, picture, panda, redpanda, trex, triceratops, stegosaurus, pinkdino, fish, rooster, goose, shark, seal, capybara, corgi, penguin, dolphin, turtle, owl
    case crab, frog, squirrel, pig, hedgehog, giraffe
    // The 50 catalogue species. These are appended at the end on purpose: the
    // shader uses the animal's index as a species code, so the order of the
    // original 29 must never change.
    case cow, sheep, horse, goat, sheepdog, donkey, llama, camel
    case deer, elephant, hippo, rhino, lion, tiger, leopard, wolf, raccoon, kangaroo, koala, sloth
    case crocodile, lizard, snake, armadillo
    case mouse, hamster, jerboa, mole, rabbit
    case duck, swan, peacock, parrot, flamingo, crow, eagle, toucan, ostrich, kiwi, swallow
    case koi, piranha, seahorse, anglerfish
    case octopus, jellyfish, spider, scorpion, butterfly, ant, lobster
    // The zodiac pair that had no species yet. Appended at the end like the
    // catalogue species above so the existing species codes never move.
    case dragon, monkey
    var id: String { rawValue }
    /// The species code the shader reads: the animal's position in the list.
    ///
    /// `allCases.firstIndex` builds a fresh array and walks it on every call,
    /// and this is asked for once per frame. The dictionary is built once.
    static let codeByAnimal: [String: Float] = Dictionary(
        uniqueKeysWithValues: allCases.enumerated().map { ($1.rawValue, Float($0)) }
    )
    var code: Float { Animal.codeByAnimal[rawValue] ?? 0 }
    var label: String {
        switch self {
        case .cat: return "猫咪 · Cat"
        case .fox: return "赤狐 · Fox"
        case .bunny: return "雪兔 · Bunny"
        case .bear: return "棕熊 · Bear"
        case .dog: return "小狗 · Dog"
        case .picture: return "表情/图片 · Emoji"
        case .panda: return "大熊猫 · Giant Panda"
        case .redpanda: return "小熊猫 · Red Panda"
        case .trex: return "霸王龙 · T-Rex"
        case .triceratops: return "三角龙 · Triceratops"
        case .stegosaurus: return "剑龙 · Stegosaurus"
        case .pinkdino: return "糖果粉恐龙 · Pink Dino"
        case .fish: return "游鱼 · Fish"
        case .rooster: return "公鸡 · Rooster"
        case .goose: return "鹅 · Goose"
        case .shark: return "鲨鱼 · Shark"
        case .seal: return "海豹 · Seal"
        case .capybara: return "水豚 · Capybara"
        case .corgi: return "柯基 · Corgi"
        case .penguin: return "帝企鹅 · Penguin"
        case .dolphin: return "海豚 · Dolphin"
        case .turtle: return "海龟 · Sea Turtle"
        case .owl: return "猫头鹰 · Owl"
        case .crab: return "螃蟹 · Crab"
        case .frog: return "绿蛙 · Frog"
        case .squirrel: return "松鼠 · Squirrel"
        case .pig: return "小猪 · Pig"
        case .hedgehog: return "刺猬 · Hedgehog"
        case .giraffe: return "长颈鹿 · Giraffe"
        default:
            // The catalogue species carry their names in the catalogue table.
            if let en = Catalog.en(rawValue) { return "\(Catalog.zh(rawValue) ?? en) · \(en)" }
            return rawValue
        }
    }
    var isDino: Bool { self == .trex || self == .triceratops || self == .stegosaurus || self == .pinkdino }
    var isPanda: Bool { self == .panda || self == .redpanda }
    var isFish: Bool { self == .fish }
    var isShark: Bool { self == .shark }
    var isSeal: Bool { self == .seal }
    /// Ocean animals have no land legs: goldfish/tang, shark, and seal.
    var isOcean: Bool { self == .fish || self == .shark || self == .seal || self == .dolphin || self == .turtle }
    /// Ocean & polar menu group (includes penguin).
    var isOceanOrPolar: Bool { isOcean || self == .penguin }
    /// Fluid swimmers share a horizontal S-wave swimming gait.
    var isSwimmer: Bool { self == .fish || self == .shark || self == .dolphin }
    /// Birds share a two-legged body plan with a beak and wings/flippers.
    var isBird: Bool { self == .rooster || self == .goose || self == .penguin || self == .owl }
    /// A crab scuttles sideways on eight legs and holds two big claws in front.
    var isCrab: Bool { self == .crab }
    /// A frog squats low and hops instead of walking on four legs.
    var isFrog: Bool { self == .frog }
    /// A squirrel sits upright with a huge bushy tail arched over its back.
    var isSquirrel: Bool { self == .squirrel }
    /// A giraffe carries a very long neck, very long legs and a pair of ossicones.
    var isGiraffe: Bool { self == .giraffe }
    /// Tail used when the style leaves the tail type on "follow species".
    var defaultTail: TailKind {
        switch self {
        case .bunny, .bear, .panda, .capybara, .corgi: return .puff
        case .redpanda: return .ringed
        case .squirrel: return .ringed
        case .hedgehog: return .puff
        case .trex, .triceratops, .stegosaurus, .pinkdino: return .dino
        default: return .classic
        }
    }
    /// Back / head crest used when the style leaves the crest on "follow species".
    var defaultCrest: Crest {
        switch self {
        case .trex, .pinkdino: return .spikes
        case .stegosaurus: return .plates
        case .triceratops: return .frill
        case .hedgehog: return .spikes
        default: return .none
        }
    }
    var word: String {
        switch self {
        case .cat: return "MEOW!"
        case .fox: return "YIP!"
        case .bunny: return "SQUEAK!"
        case .bear: return "ROAR!"
        case .dog: return "WOOF!"
        case .picture: return "HEY!"
        case .panda: return "MUNCH!"
        case .redpanda: return "CHIRP!"
        case .trex: return "RAWR!"
        case .triceratops: return "STOMP!"
        case .stegosaurus: return "GROWL!"
        case .pinkdino: return "MEEP!"
        case .fish: return "BLUB!"
        case .rooster: return "COCK-A-DOODLE!"
        case .goose: return "HONK!"
        case .shark: return "CHOMP!"
        case .seal: return "ARF!"
        case .capybara: return "CHILL~"
        case .corgi: return "BORK!"
        case .penguin: return "NOOT!"
        case .dolphin: return "CLICK!"
        case .turtle: return "BLOOP!"
        case .owl: return "HOOT!"
        case .crab: return "CLICK!"
        case .frog: return "RIBBIT!"
        case .squirrel: return "CHIRP!"
        case .pig: return "OINK!"
        case .hedgehog: return "HISS!"
        case .giraffe: return "MOO!"
        default:
            // Each catalogue species gets its own call, from the catalogue table.
            return Catalog.words[rawValue] ?? "HELLO!"
        }
    }
}

enum Pattern: Int, Codable, CaseIterable, Identifiable {
    case solid, tabby, tuxedo, patches, points, spots, panda, redpanda, belly, scales, feather, giraffe
    var id: Int { rawValue }
    var label: String {
        ["纯色 · Solid", "虎斑 · Tabby", "燕尾 · Tuxedo", "三花斑块 · Patches", "重点色 · Points", "波点 · Spots",
         "熊猫黑白 · Panda", "小熊猫面纹 · Red Panda", "恐龙肚皮 · Dino belly", "鱼鳞 · Scales", "羽毛 · Feathers", "长颈鹿斑纹 · Giraffe patches"][rawValue]
    }
}

/// Tail shape. "auto" follows the species, so older saved styles keep their original tail.
enum TailKind: String, Codable, CaseIterable, Identifiable {
    case auto, classic, puff, ringed, dino
    var id: String { rawValue }
    var label: String {
        ["auto": "跟随物种 · Auto", "classic": "经典长尾 · Classic", "puff": "圆球短尾 · Round puff", "ringed": "环纹蓬松尾 · Ringed bushy", "dino": "恐龙粗尾 · Dino tail"][rawValue]!
    }
}

/// Back spikes, stegosaur plates or triceratops frill. "auto" follows the species.
enum Crest: String, Codable, CaseIterable, Identifiable {
    case auto, none, spikes, plates, frill
    var id: String { rawValue }
    var label: String {
        ["auto": "跟随物种 · Auto", "none": "无 · None", "spikes": "锯齿背刺 · Dino spikes", "plates": "剑龙背板 · Stego plates", "frill": "三角龙颈盾与角 · Frill & horns"][rawValue]!
    }
}

enum Accessory: String, Codable, CaseIterable, Identifiable {
    case none, collar, bow, santa
    var id: String { rawValue }
    var label: String {
        ["none": "无 · None", "collar": "铃铛项圈 · Collar", "bow": "蝴蝶结 · Bow", "santa": "圣诞帽 · Santa Hat"][rawValue]!
    }
}

/// Everything that makes one character look different from another. Colours are "RRGGBB".
struct Style: Codable, Identifiable, Equatable {
    var id = UUID().uuidString
    var name = "Midnight"
    var animal = Animal.cat
    var pattern = Pattern.solid
    var fur = "050505"
    var fur2 = "2A2A2A"
    var eye = "E5B437"
    var pupil = "050505"
    var pupilSize: Float = 0.68
    var eyeSize: Float = 1
    var outline = "FAFAF7"
    var outlineWidth: Float = 1
    var inner = "161616"
    var nose = false
    var accent = "E5B437"
    var accessory = Accessory.none
    var accessoryColor = "D8392F"
    var chub: Float = 1
    var head: Float = 1
    var ears: Float = 1
    var tail: Float = 1
    var fluff: Float = 1
    var word = "MEOW!"
    var emoji = "🐸"
    var imageFile: String? = nil
    var tailKind: TailKind = .auto
    var crest: Crest = .auto
    /// The group this character is shown in, when it differs from its species'.
    /// The twelve zodiac presets are built from species that already exist,
    /// but they are shown together under their own heading; a custom copy of
    /// one still goes to the custom group.
    var groupOverride: AnimalGroup? = nil

    var resolvedTail: TailKind { tailKind == .auto ? animal.defaultTail : tailKind }
    var resolvedCrest: Crest { crest == .auto ? animal.defaultCrest : crest }
    /// The group this character belongs to, used by the menu and the gallery.
    /// A character the user made themselves sits in its own group.
    var group: AnimalGroup { isBuiltin ? (groupOverride ?? animal.group) : .custom }


    static let zhNames: [String: String] = [
        "midnight": "午夜黑猫",
        "marmalade": "橘子虎斑",
        "tuxedo": "燕尾绅士",
        "calico": "三花团子",
        "siamese": "暹罗奶茶",
        "smoke": "烟灰胖喵",
        "fox": "绒尾赤狐",
        "bunny": "垂耳雪兔",
        "bear": "蜂蜜棕熊",
        "puppy": "奶斑小狗",
        "santa": "圣诞黑喵",
        "frog": "萌蛙表情",
        "panda": "大熊猫",
        "redpanda": "小熊猫",
        "trex": "霸王龙",
        "triceratops": "三角龙",
        "stegosaurus": "剑龙",
        "pinkdino": "糖果粉恐龙",
        "goldfish": "金鱼",
        "tangfish": "蓝吊鱼",
        "rooster": "公鸡",
        "goose": "鹅",
        "shark": "大白鲨",
        "seal": "小海豹",
        "capybara": "水豚卡皮巴拉",
        "corgi": "柯基犬",
        "penguin": "帝企鹅",
        "dolphin": "小海豚",
        "turtle": "小海龟",
        "owl": "猫头鹰",
        "crab": "花蟹",
        "treefrog": "绿皮蛙",
        "squirrel": "小松鼠",
        "pig": "小粉猪",
        "hedgehog": "小刺猬",
        "giraffe": "长颈鹿",
        "cow": "奶牛",
        "sheep": "绵羊",
        "horse": "白马",
        "goat": "山羊",
        "sheepdog": "牧羊犬",
        "donkey": "毛驴",
        "llama": "羊驼",
        "camel": "骆驼",
        "deer": "小鹿",
        "elephant": "大象",
        "hippo": "河马",
        "rhino": "犀牛",
        "lion": "狮子",
        "tiger": "老虎",
        "leopard": "豹子",
        "wolf": "灰狼",
        "raccoon": "浣熊",
        "kangaroo": "袋鼠",
        "koala": "考拉",
        "sloth": "树懒",
        "crocodile": "鳄鱼",
        "lizard": "蜥蜴",
        "snake": "小蛇",
        "armadillo": "犰狳",
        "mouse": "小老鼠",
        "hamster": "仓鼠",
        "jerboa": "跳鼠",
        "mole": "鼹鼠",
        "rabbit": "野兔",
        "duck": "鸭子",
        "swan": "天鹅",
        "peacock": "孔雀",
        "parrot": "鹦鹉",
        "flamingo": "火烈鸟",
        "crow": "乌鸦",
        "eagle": "雄鹰",
        "toucan": "巨嘴鸟",
        "ostrich": "鸵鸟",
        "kiwi": "几维鸟",
        "koi": "锦鲤",
        "piranha": "食人鱼",
        "seahorse": "海马",
        "anglerfish": "鮟鱇鱼",
        "octopus": "章鱼",
        "jellyfish": "水母",
        "spider": "蜘蛛",
        "scorpion": "蝎子",
        "butterfly": "蝴蝶",
        "ant": "蚂蚁",
        "lobster": "龙虾",
        "zodiac-rat": "子鼠",
        "zodiac-ox": "丑牛",
        "zodiac-tiger": "寅虎",
        "zodiac-rabbit": "卯兔",
        "zodiac-dragon": "辰龙",
        "zodiac-snake": "巳蛇",
        "zodiac-horse": "午马",
        "zodiac-goat": "未羊",
        "zodiac-monkey": "申猴",
        "zodiac-rooster": "酉鸡",
        "zodiac-dog": "戌狗",
        "zodiac-pig": "亥猪",
    ]

    /// The built-in characters, indexed by id.
    ///
    /// The gallery asks "is this one of ours?" for every character it draws,
    /// and the answer used to mean walking the whole list of built-ins. The
    /// dictionary answers it with one hash lookup instead.
    static let builtinByID: [String: Style] = Dictionary(builtins.map { ($0.id, $0) }, uniquingKeysWith: { a, _ in a })

    var displayName: String {
        if let zh = Style.zhNames[id] { return "\(zh) · \(name)" }
        return name
    }

    var shortName: String {
        Style.zhNames[id] ?? name
    }

    /// A short fingerprint of the fields that change how a character looks.
    ///
    /// The name and the speech-bubble word are left out on purpose, so
    /// renaming a character does not make the gallery or the sprite sheet
    /// redraw it. It also replaces the reflection dump that `"\(s)"` used
    /// to produce on every lookup in the thumbnail cache.
    var visualSignature: String {
        "\(id)|\(animal.rawValue)|\(pattern.rawValue)|\(fur)|\(fur2)|\(eye)|\(pupil)|\(pupilSize)|\(eyeSize)|\(outline)|\(outlineWidth)|\(inner)|\(nose)|\(accent)|\(accessory.rawValue)|\(accessoryColor)|\(chub)|\(head)|\(ears)|\(tail)|\(fluff)|\(emoji)|\(imageFile ?? "")|\(tailKind.rawValue)|\(crest.rawValue)"
    }

    static let builtins: [Style] = [
        Style(id: "midnight"),
        Style(id: "marmalade", name: "Marmalade", pattern: .tabby, fur: "F08C2E", fur2: "B9531A", eye: "FFFFFF", pupil: "1A1210", pupilSize: 0.84, inner: "F6B07A", nose: false),
        Style(id: "tuxedo", name: "Tuxedo", pattern: .tuxedo, fur: "17181C", fur2: "FBFAF6", eye: "8CCB5E", pupil: "0B0B0B", pupilSize: 0.7, outline: "D9DCE3", inner: "E9A7A7", nose: true, accessory: .bow),
        Style(id: "calico", name: "Calico", pattern: .patches, fur: "FBF5EA", fur2: "E58A3A", eye: "5B9E6B", pupil: "171310", pupilSize: 0.74, outline: "C9BBA6", inner: "F2B6AC", nose: true),
        Style(id: "siamese", name: "Siamese", pattern: .points, fur: "EFE2CC", fur2: "4A382F", eye: "6FB6E8", pupil: "14202B", pupilSize: 0.62, inner: "6B5145", nose: false),
        Style(id: "smoke", name: "Smoke", pattern: .tabby, fur: "8E97A3", fur2: "59626F", eye: "F2D24B", pupil: "15181C", pupilSize: 0.66, inner: "C8A3A6", nose: true, accessory: .collar, chub: 1.1),
        Style(id: "fox", name: "Fox", animal: .fox, pattern: .tuxedo, fur: "E2642B", fur2: "FFF6EA", eye: "2A1712", pupil: "1A0E0A", pupilSize: 0.9, eyeSize: 0.85, inner: "3A2019", nose: true, ears: 1.05, tail: 1.05, fluff: 2.6, word: "YIP!"),
        Style(id: "bunny", name: "Bunny", animal: .bunny, pattern: .solid, fur: "FFF9F3", fur2: "F3DCD3", eye: "3A2B2B", pupil: "241919", pupilSize: 0.9, outline: "D9C6BF", inner: "F6B8BE", nose: true, accent: "F08CA0", word: "SQUEAK!"),
        Style(id: "bear", name: "Bear", animal: .bear, pattern: .solid, fur: "8A5A3A", fur2: "D9B48C", eye: "20130C", pupil: "160C07", pupilSize: 0.9, eyeSize: 0.8, inner: "D9B48C", nose: true, chub: 1.18, word: "ROAR!"),
        Style(id: "puppy", name: "Puppy", animal: .dog, pattern: .patches, fur: "FFF4E2", fur2: "A86A3D", eye: "2A1B12", pupil: "1B110B", pupilSize: 0.9, outline: "CDB79C", inner: "A86A3D", nose: true, accessory: .collar, accessoryColor: "3E8EDE", word: "WOOF!"),
        Style(id: "santa", name: "Santa Paws", fur: "050505", accessory: .santa),
        Style(id: "frog", name: "Emoji", animal: .picture, word: "RIBBIT!", emoji: "🐸"),
        Style(id: "panda", name: "Giant Panda", animal: .panda, pattern: .panda, fur: "F8F6F1", fur2: "1B1B1D", eye: "F6F1E4", pupil: "0A0A0A", pupilSize: 0.62, eyeSize: 0.92, outline: "D6D3CC", inner: "2A2A2C", nose: true, accent: "7BC67E", accessoryColor: "1B1B1D", chub: 1.3, head: 1.1, ears: 1.0, tail: 0.9, word: "MUNCH!"),
        Style(id: "redpanda", name: "Red Panda", animal: .redpanda, pattern: .redpanda, fur: "C8552A", fur2: "4A2418", eye: "3A2218", pupil: "140A06", pupilSize: 0.88, eyeSize: 1.0, outline: "F4E6D4", inner: "F8EBDD", nose: true, accent: "F2B35E", accessoryColor: "4A2418", chub: 0.96, head: 1.04, ears: 1.08, tail: 1.2, fluff: 2.3, word: "CHIRP!"),
        Style(id: "trex", name: "T-Rex", animal: .trex, pattern: .belly, fur: "3F9A4E", fur2: "F1DE7A", eye: "F6C945", pupil: "141414", pupilSize: 0.8, outline: "EAF5E4", inner: "2E7A3C", nose: true, accent: "F1DE7A", accessoryColor: "2C6E3A", chub: 1.14, head: 1.1, tail: 1.15, word: "RAWR!"),
        Style(id: "triceratops", name: "Triceratops", animal: .triceratops, pattern: .belly, fur: "6E8C9E", fur2: "F2E6CC", eye: "2B2B30", pupil: "101014", pupilSize: 0.86, eyeSize: 0.9, outline: "E8EEF1", inner: "D9C7A4", nose: true, accent: "F2E6CC", accessoryColor: "E9D7B0", chub: 1.24, head: 1.06, tail: 0.85, word: "STOMP!"),
        Style(id: "stegosaurus", name: "Stegosaurus", animal: .stegosaurus, pattern: .belly, fur: "E39A3B", fur2: "F8E3B0", eye: "3A2414", pupil: "160C06", pupilSize: 0.86, eyeSize: 0.92, outline: "FBF0DC", inner: "C9702A", nose: true, accent: "C9702A", accessoryColor: "B5532A", chub: 1.18, head: 0.98, tail: 1.1, word: "GROWL!"),
        Style(id: "pinkdino", name: "Pink Dino", animal: .pinkdino, pattern: .belly, fur: "F5A9C6", fur2: "FFF1E6", eye: "4A2A3A", pupil: "1E0E18", pupilSize: 0.9, eyeSize: 1.12, outline: "FFF6FA", inner: "F7C6DA", nose: true, accent: "C9B3F0", accessoryColor: "C3AAEE", chub: 1.08, head: 1.12, tail: 0.95, word: "MEEP!"),
        Style(id: "goldfish", name: "Goldfish", animal: .fish, pattern: .scales, fur: "F08A3C", fur2: "FFE2B0", eye: "2A1A10", pupil: "140C06", pupilSize: 0.78, eyeSize: 1.1, outline: "FFF3DC", inner: "FFD08A", nose: false, accent: "FFC24D", accessoryColor: "E2571F", chub: 1.16, head: 1.05, ears: 1.0, tail: 1.2, fluff: 1.4, word: "BLUB!"),
        Style(id: "tangfish", name: "Blue Tang", animal: .fish, pattern: .scales, fur: "3F7BD6", fur2: "F5D64A", eye: "101820", pupil: "000000", pupilSize: 0.8, eyeSize: 1.05, outline: "EAF4FF", inner: "FFD166", nose: false, accent: "F5D64A", accessoryColor: "FFC24D", chub: 1.22, head: 1.02, tail: 1.05, fluff: 1.1, word: "BLUB!"),
        Style(id: "rooster", name: "Rooster", animal: .rooster, pattern: .feather, fur: "C33A1E", fur2: "F2C14E", eye: "F2A516", pupil: "1A1008", pupilSize: 0.74, eyeSize: 1.02, outline: "FFF6E8", inner: "F5A516", nose: false, accent: "E8452F", accessoryColor: "E8452F", chub: 1.06, head: 0.98, ears: 1.0, tail: 1.35, fluff: 1.9, word: "COCK-A-DOODLE!"),
        Style(id: "goose", name: "Goose", animal: .goose, pattern: .feather, fur: "FBFAF6", fur2: "E4E2DA", eye: "2A2018", pupil: "120C08", pupilSize: 0.8, eyeSize: 1.0, outline: "FFFFFF", inner: "F5C542", nose: false, accent: "F5A516", accessoryColor: "F5761A", chub: 1.14, head: 0.95, ears: 1.0, tail: 1.05, fluff: 1.2, word: "HONK!"),
        Style(id: "shark", name: "Great White Shark", animal: .shark, pattern: .belly, fur: "4A6D8C", fur2: "F4F7FA", eye: "1A2430", pupil: "05080C", pupilSize: 0.84, eyeSize: 1.02, outline: "EBF3FA", inner: "3B5A75", nose: false, accent: "6E95B8", accessoryColor: "3A5770", chub: 1.08, head: 1.02, ears: 1.15, tail: 1.25, fluff: 1.0, word: "CHOMP!"),
        Style(id: "seal", name: "Harbor Seal", animal: .seal, pattern: .spots, fur: "ECEEEB", fur2: "B4BBC2", eye: "1A1816", pupil: "080808", pupilSize: 0.88, eyeSize: 1.18, outline: "FFFFFF", inner: "C5CBD0", nose: true, accent: "8EA2B2", accessoryColor: "9AA6B2", chub: 1.26, head: 1.04, ears: 1.0, tail: 1.05, fluff: 1.0, word: "ARF!"),
        Style(id: "capybara", name: "Capybara", animal: .capybara, pattern: .solid, fur: "9C6B43", fur2: "6B4428", eye: "2B1D12", pupil: "120B06", pupilSize: 0.78, eyeSize: 0.82, outline: "F5EADF", inner: "7D5132", nose: true, accent: "F58A1F", accessoryColor: "F58A1F", chub: 1.28, head: 1.08, ears: 0.75, tail: 0.4, fluff: 1.0, word: "CHILL~"),
        Style(id: "corgi", name: "Corgi", animal: .corgi, pattern: .tuxedo, fur: "D98A36", fur2: "FFFBF5", eye: "28180E", pupil: "120A05", pupilSize: 0.86, eyeSize: 1.02, outline: "FFF5E6", inner: "F2B5A7", nose: true, accent: "E8A148", accessoryColor: "E0583E", chub: 1.16, head: 1.06, ears: 1.12, tail: 0.45, fluff: 1.3, word: "BORK!"),
        Style(id: "penguin", name: "Emperor Penguin", animal: .penguin, pattern: .tuxedo, fur: "1C222B", fur2: "FBFCFE", eye: "1A1C20", pupil: "080A0C", pupilSize: 0.86, eyeSize: 1.02, outline: "EBF0F7", inner: "F29B2E", nose: false, accent: "F7C844", accessoryColor: "F29B2E", chub: 1.22, head: 1.02, ears: 1.0, tail: 0.7, fluff: 1.0, word: "NOOT!"),
        Style(id: "dolphin", name: "Bottlenose Dolphin", animal: .dolphin, pattern: .belly, fur: "5D9EC9", fur2: "F7F3F5", eye: "1A2633", pupil: "060A10", pupilSize: 0.84, eyeSize: 1.06, outline: "ECF5FC", inner: "4B8AB5", nose: false, accent: "8DC4E6", accessoryColor: "4A86B0", chub: 1.06, head: 1.02, ears: 1.05, tail: 1.22, fluff: 1.0, word: "CLICK!"),
        Style(id: "turtle", name: "Sea Turtle", animal: .turtle, pattern: .belly, fur: "5EA85C", fur2: "F2E8B6", eye: "1E2418", pupil: "080C06", pupilSize: 0.86, eyeSize: 1.14, outline: "F0F8EC", inner: "478A47", nose: false, accent: "2E7D4A", accessoryColor: "2E7D4A", chub: 1.18, head: 0.96, ears: 1.08, tail: 0.8, fluff: 1.0, word: "BLOOP!"),
        Style(id: "owl", name: "Owl", animal: .owl, pattern: .spots, fur: "8E6242", fur2: "F5E6CE", eye: "F4B928", pupil: "140C06", pupilSize: 0.72, eyeSize: 1.32, outline: "FAF2E6", inner: "F2B632", nose: false, accent: "6B462C", accessoryColor: "6B462C", chub: 1.24, head: 1.12, ears: 1.0, tail: 0.75, fluff: 1.4, word: "HOOT!"),
        Style(id: "crab", name: "Flower Crab", animal: .crab, pattern: .solid, fur: "C25B3A", fur2: "F4E3C6", eye: "1A1210", pupil: "0A0605", pupilSize: 0.8, eyeSize: 1.1, outline: "FFF1E0", inner: "E8794A", nose: false, accent: "E8794A", accessoryColor: "E8794A", chub: 1.02, head: 0.9, ears: 1.0, tail: 0.5, fluff: 1.0, word: "CLICK!"),
        Style(id: "treefrog", name: "Tree Frog", animal: .frog, pattern: .belly, fur: "6BB04E", fur2: "EFE8C8", eye: "E8B23A", pupil: "1A1408", pupilSize: 0.74, eyeSize: 1.2, outline: "EAF7D8", inner: "E8B23A", nose: false, accent: "E8B23A", accessoryColor: "E8B23A", chub: 1.22, head: 1.16, ears: 1.0, tail: 0.3, fluff: 1.0, word: "RIBBIT!"),
        Style(id: "squirrel", name: "Squirrel", animal: .squirrel, pattern: .solid, fur: "B4723A", fur2: "F0DDC0", eye: "2A1A10", pupil: "120B06", pupilSize: 0.9, eyeSize: 1.04, outline: "FFF3E0", inner: "E8B49A", nose: true, accent: "F0DDC0", accessoryColor: "8A5426", chub: 1.02, head: 1.1, ears: 1.25, tail: 1.2, fluff: 2.6, word: "CHIRP!"),
        Style(id: "pig", name: "Pink Pig", animal: .pig, pattern: .patches, fur: "F2A7B5", fur2: "F7DDE2", eye: "3A2028", pupil: "1A0E12", pupilSize: 0.84, eyeSize: 0.98, outline: "FFEFF2", inner: "F27C90", nose: true, accent: "F27C90", accessoryColor: "F27C90", chub: 1.26, head: 1.06, ears: 1.0, tail: 0.55, fluff: 1.0, word: "OINK!"),
        Style(id: "hedgehog", name: "Hedgehog", animal: .hedgehog, pattern: .solid, fur: "9A7856", fur2: "E8DAC4", eye: "1A1210", pupil: "080605", pupilSize: 0.86, eyeSize: 1.06, outline: "FBF3E6", inner: "D8C4A8", nose: true, accent: "6B4A2E", accessoryColor: "6B4A2E", chub: 1.18, head: 0.96, ears: 0.7, tail: 0.4, fluff: 1.0, word: "HISS!"),
        Style(id: "giraffe", name: "Giraffe", animal: .giraffe, pattern: .giraffe, fur: "F0C264", fur2: "8A5A22", eye: "2A1C10", pupil: "140C06", pupilSize: 0.78, eyeSize: 1.08, outline: "FFF6DE", inner: "C08A4A", nose: false, accent: "6B4A2E", accessoryColor: "6B4A2E", chub: 1.06, head: 0.96, ears: 0.95, tail: 0.8, fluff: 1.0, word: "MOO!"),
        Style(id: "cow", name: "Cow", animal: .cow, pattern: .patches, fur: "F5EFE6", fur2: "2A2018", eye: "2A1C10", pupil: "120C06", pupilSize: 0.82, eyeSize: 1.02, outline: "FFFFFF", inner: "E8A8A0", nose: false, accent: "E05A4A", accessoryColor: "E05A4A", chub: 1.24, head: 1.05, ears: 0.95, tail: 1.0, fluff: 1.0, word: "MOO!"),
        Style(id: "sheep", name: "Sheep", animal: .sheep, pattern: .points, fur: "F2EDE2", fur2: "3A3228", eye: "E8D8C0", pupil: "120C06", pupilSize: 0.86, eyeSize: 0.92, outline: "FFFFFF", inner: "E8C0C8", nose: false, accent: "C8A46A", accessoryColor: "C8A46A", chub: 1.02, head: 0.86, ears: 0.7, tail: 0.4, fluff: 1.4, word: "BAA!"),
        Style(id: "horse", name: "Horse", animal: .horse, pattern: .solid, fur: "F2EDE4", fur2: "5A4A3A", eye: "3A2A18", pupil: "1A1008", pupilSize: 0.84, eyeSize: 1.04, outline: "FFFFFF", inner: "E8B0A0", nose: false, accent: "8A5A2E", accessoryColor: "8A5A2E", chub: 1.05, head: 1.08, ears: 1.05, tail: 1.35, fluff: 1.0, word: "NEIGH!"),
        Style(id: "goat", name: "Goat", animal: .goat, pattern: .solid, fur: "E8E2D6", fur2: "4A3E30", eye: "2A2018", pupil: "120C06", pupilSize: 0.8, eyeSize: 1.0, outline: "FFFFFF", inner: "D8C8B8", nose: false, accent: "5A4634", accessoryColor: "5A4634", chub: 1.06, head: 0.94, ears: 1.1, tail: 0.5, fluff: 1.0, word: "BAA!"),
        Style(id: "sheepdog", name: "Sheepdog", animal: .sheepdog, pattern: .patches, fur: "FAF5EC", fur2: "2E2A24", eye: "3A2418", pupil: "1A0E06", pupilSize: 0.86, eyeSize: 1.0, outline: "FFFFFF", inner: "E8B8A8", nose: false, accent: "4A4238", accessoryColor: "4A4238", chub: 1.1, head: 1.0, ears: 1.1, tail: 0.9, fluff: 1.0, word: "WOOF!"),
        Style(id: "donkey", name: "Donkey", animal: .donkey, pattern: .solid, fur: "B8AC98", fur2: "6A5C48", eye: "2A1C10", pupil: "120C06", pupilSize: 0.84, eyeSize: 1.0, outline: "FFF8EE", inner: "D8C0A8", nose: false, accent: "7A6A52", accessoryColor: "7A6A52", chub: 1.1, head: 1.06, ears: 1.35, tail: 0.9, fluff: 1.0, word: "BRAY!"),
        Style(id: "llama", name: "Llama", animal: .llama, pattern: .solid, fur: "E8D8C0", fur2: "A08864", eye: "2A1C10", pupil: "120C06", pupilSize: 0.84, eyeSize: 1.0, outline: "FFFAF0", inner: "E0B0A0", nose: false, accent: "8A6A4A", accessoryColor: "8A6A4A", chub: 1.12, head: 0.96, ears: 1.2, tail: 0.5, fluff: 1.0, word: "BAA!"),
        Style(id: "camel", name: "Camel", animal: .camel, pattern: .solid, fur: "D9A86A", fur2: "8A5A2E", eye: "2A1C10", pupil: "120C06", pupilSize: 0.8, eyeSize: 1.0, outline: "FFF2DC", inner: "E8C090", nose: false, accent: "A8642E", accessoryColor: "A8642E", chub: 1.1, head: 1.06, ears: 0.95, tail: 0.8, fluff: 1.0, word: "GRR!"),
        Style(id: "deer", name: "Deer", animal: .deer, pattern: .spots, fur: "C8925A", fur2: "6A4224", eye: "2A1C10", pupil: "120C06", pupilSize: 0.84, eyeSize: 1.06, outline: "FFF4E2", inner: "E0B48A", nose: false, accent: "7A5228", accessoryColor: "7A5228", chub: 1.08, head: 0.98, ears: 1.15, tail: 0.4, fluff: 1.0, word: "BARK!"),
        Style(id: "elephant", name: "Elephant", animal: .elephant, pattern: .solid, fur: "A8A4A0", fur2: "7A7672", eye: "2A1C10", pupil: "120C06", pupilSize: 0.78, eyeSize: 1.0, outline: "FFFFFF", inner: "C8B0A8", nose: false, accent: "8A8682", accessoryColor: "8A8682", chub: 1.22, head: 1.14, ears: 1.5, tail: 0.4, fluff: 1.0, word: "PAW!"),
        Style(id: "hippo", name: "Hippo", animal: .hippo, pattern: .solid, fur: "9A8C84", fur2: "6A5C54", eye: "2A1C10", pupil: "120C06", pupilSize: 0.8, eyeSize: 1.04, outline: "F5EDE8", inner: "C4A898", nose: false, accent: "8A6A62", accessoryColor: "6A5048", chub: 1.04, head: 1.08, ears: 0.7, tail: 0.3, fluff: 1.0, word: "WHEE!"),
        Style(id: "rhino", name: "Rhino", animal: .rhino, pattern: .solid, fur: "8E8880", fur2: "5A544E", eye: "2A1C10", pupil: "120C06", pupilSize: 0.78, eyeSize: 1.0, outline: "F0EBE4", inner: "C8B0A0", nose: false, accent: "C8B89A", accessoryColor: "C8B89A", chub: 1.16, head: 1.08, ears: 0.7, tail: 0.35, fluff: 1.0, word: "SNORT!"),
        Style(id: "lion", name: "Lion", animal: .lion, pattern: .solid, fur: "D9A855", fur2: "8A5A22", eye: "E8B23A", pupil: "2A1408", pupilSize: 0.78, eyeSize: 1.06, outline: "FFF2D8", inner: "E8B87A", nose: false, accent: "8A4A1E", accessoryColor: "8A4A1E", chub: 1.18, head: 1.14, ears: 0.95, tail: 1.35, fluff: 1.0, word: "ROAR!"),
        Style(id: "tiger", name: "Tiger", animal: .tiger, pattern: .tabby, fur: "E8942A", fur2: "2A1C10", eye: "E8C84A", pupil: "140C06", pupilSize: 0.78, eyeSize: 1.04, outline: "FFF4DC", inner: "F0C88A", nose: false, accent: "2A1C10", accessoryColor: "2A1C10", chub: 1.18, head: 1.1, ears: 0.95, tail: 1.35, fluff: 1.0, word: "ROAR!"),
        Style(id: "leopard", name: "Leopard", animal: .leopard, pattern: .spots, fur: "E8C070", fur2: "2A2018", eye: "E8C040", pupil: "140C06", pupilSize: 0.78, eyeSize: 1.04, outline: "FFF6E2", inner: "F0D49A", nose: false, accent: "2A2018", accessoryColor: "2A2018", chub: 1.12, head: 1.06, ears: 0.95, tail: 1.25, fluff: 1.0, word: "ROAR!"),
        Style(id: "wolf", name: "Wolf", animal: .wolf, pattern: .solid, fur: "8A8C90", fur2: "3E4044", eye: "C8A83A", pupil: "140C06", pupilSize: 0.8, eyeSize: 1.04, outline: "F0F2F4", inner: "D0C0B0", nose: false, accent: "4A4C50", accessoryColor: "4A4C50", chub: 1.14, head: 1.1, ears: 1.15, tail: 1.2, fluff: 1.0, word: "HOWL!"),
        Style(id: "raccoon", name: "Raccoon", animal: .raccoon, pattern: .tuxedo, fur: "8A8A8E", fur2: "2E2E32", eye: "E8D06A", pupil: "140C06", pupilSize: 0.82, eyeSize: 1.02, outline: "F0F0F2", inner: "E0E0E4", nose: false, accent: "3A3A40", accessoryColor: "3A3A40", chub: 1.1, head: 1.02, ears: 0.95, tail: 1.0, fluff: 1.0, word: "CHIRP!"),
        Style(id: "kangaroo", name: "Kangaroo", animal: .kangaroo, pattern: .solid, fur: "C08A54", fur2: "7A5230", eye: "2A1C10", pupil: "120C06", pupilSize: 0.82, eyeSize: 1.04, outline: "FFF0DC", inner: "E0B48A", nose: false, accent: "8A5A30", accessoryColor: "8A5A30", chub: 1.06, head: 0.98, ears: 1.2, tail: 1.5, fluff: 1.0, word: "HOP!"),
        Style(id: "koala", name: "Koala", animal: .koala, pattern: .solid, fur: "A8A8A4", fur2: "6E6E6A", eye: "2A2018", pupil: "120C06", pupilSize: 0.8, eyeSize: 1.02, outline: "F4F4F0", inner: "C0B8B0", nose: false, accent: "5A5A56", accessoryColor: "5A5A56", chub: 1.22, head: 1.16, ears: 1.45, tail: 0.35, fluff: 1.0, word: "MEOW!"),
        Style(id: "sloth", name: "Sloth", animal: .sloth, pattern: .solid, fur: "B09A72", fur2: "7A6848", eye: "2A2018", pupil: "120C06", pupilSize: 0.84, eyeSize: 1.0, outline: "F8F0E0", inner: "D0C0A0", nose: false, accent: "8A7450", accessoryColor: "3A2A18", chub: 1.16, head: 0.96, ears: 0.75, tail: 0.3, fluff: 1.0, word: "SIGH~"),
        Style(id: "crocodile", name: "Crocodile", animal: .crocodile, pattern: .belly, fur: "5E7A44", fur2: "C8C088", eye: "D8B830", pupil: "140C06", pupilSize: 0.76, eyeSize: 1.02, outline: "F0F4E4", inner: "D8D0A0", nose: false, accent: "3E5228", accessoryColor: "3E5228", chub: 1.06, head: 1.05, ears: 0.6, tail: 1.7, fluff: 1.0, word: "GRR!"),
        Style(id: "lizard", name: "Lizard", animal: .lizard, pattern: .spots, fur: "6E9A4E", fur2: "D8C878", eye: "E8D048", pupil: "140C06", pupilSize: 0.78, eyeSize: 1.06, outline: "F4FAE8", inner: "D8E0A8", nose: false, accent: "4A6E32", accessoryColor: "4A6E32", chub: 0.98, head: 0.98, ears: 0.55, tail: 1.5, fluff: 1.0, word: "TICK!"),
        Style(id: "snake", name: "Snake", animal: .snake, pattern: .spots, fur: "5E8A46", fur2: "D0C46A", eye: "E8C838", pupil: "140C06", pupilSize: 0.76, eyeSize: 1.04, outline: "EFF6E2", inner: "D8DCA0", nose: false, accent: "3A5A28", accessoryColor: "3A5A28", chub: 0.92, head: 0.95, ears: 0.55, tail: 1.9, fluff: 1.0, word: "HISS!"),
        Style(id: "armadillo", name: "Armadillo", animal: .armadillo, pattern: .belly, fur: "A89880", fur2: "5E5244", eye: "2A2018", pupil: "120C06", pupilSize: 0.8, eyeSize: 1.0, outline: "F4EEE2", inner: "D0C4AC", nose: false, accent: "6A5A46", accessoryColor: "6A5A46", chub: 1.22, head: 0.94, ears: 0.7, tail: 1.1, fluff: 1.0, word: "CLATTER!"),
        Style(id: "mouse", name: "Mouse", animal: .mouse, pattern: .solid, fur: "A8A0A0", fur2: "6E6666", eye: "1A1414", pupil: "0A0808", pupilSize: 0.9, eyeSize: 1.1, outline: "F4F0F4", inner: "E8B8C0", nose: false, accent: "6A5E62", accessoryColor: "6A5E62", chub: 0.88, head: 1.04, ears: 1.5, tail: 1.2, fluff: 1.0, word: "SQUEAK!"),
        Style(id: "hamster", name: "Hamster", animal: .hamster, pattern: .solid, fur: "E8C878", fur2: "8A6A3A", eye: "1A1414", pupil: "0A0808", pupilSize: 0.9, eyeSize: 1.12, outline: "FFF8E8", inner: "E8B8C0", nose: false, accent: "8A6A3A", accessoryColor: "8A6A3A", chub: 1.06, head: 1.08, ears: 0.95, tail: 0.3, fluff: 1.0, word: "SQUEAK!"),
        Style(id: "jerboa", name: "Jerboa", animal: .jerboa, pattern: .solid, fur: "E0C898", fur2: "A08050", eye: "1A1414", pupil: "0A0808", pupilSize: 0.9, eyeSize: 1.1, outline: "FFF6E4", inner: "E8C0B8", nose: false, accent: "9A7A4A", accessoryColor: "9A7A4A", chub: 0.88, head: 1.0, ears: 1.45, tail: 1.15, fluff: 1.0, word: "TRILL!"),
        Style(id: "mole", name: "Mole", animal: .mole, pattern: .solid, fur: "6E6258", fur2: "3E362E", eye: "1A1414", pupil: "0A0808", pupilSize: 0.86, eyeSize: 0.96, outline: "E8E0D4", inner: "C0A8A0", nose: false, accent: "4A423A", accessoryColor: "4A423A", chub: 1.06, head: 0.88, ears: 0.4, tail: 0.5, fluff: 1.0, word: "SQUEAK!"),
        Style(id: "rabbit", name: "Rabbit", animal: .rabbit, pattern: .solid, fur: "C8B0A0", fur2: "8A7060", eye: "2A1C10", pupil: "120C06", pupilSize: 0.86, eyeSize: 1.06, outline: "FAF2EA", inner: "E8B8B8", nose: false, accent: "9A6A5A", accessoryColor: "9A6A5A", chub: 1.0, head: 1.02, ears: 1.3, tail: 0.35, fluff: 1.0, word: "THUMP!"),
        Style(id: "duck", name: "Duck", animal: .duck, pattern: .solid, fur: "E8C84A", fur2: "8A5A1E", eye: "1A1414", pupil: "0A0808", pupilSize: 0.82, eyeSize: 1.04, outline: "FFF8E4", inner: "F0A02E", nose: false, accent: "E8942A", accessoryColor: "E8942A", chub: 1.12, head: 1.02, ears: 0.6, tail: 0.8, fluff: 1.0, word: "QUACK!"),
        Style(id: "swan", name: "Swan", animal: .swan, pattern: .solid, fur: "FAF8F4", fur2: "E8E4DC", eye: "2A2018", pupil: "120C06", pupilSize: 0.78, eyeSize: 1.0, outline: "FFFFFF", inner: "E8402E", nose: false, accent: "D8382E", accessoryColor: "D8382E", chub: 1.08, head: 0.94, ears: 0.6, tail: 1.0, fluff: 1.0, word: "HISS!"),
        Style(id: "peacock", name: "Peacock", animal: .peacock, pattern: .spots, fur: "2A5A6E", fur2: "8A3A2A", eye: "E8C84A", pupil: "140C06", pupilSize: 0.8, eyeSize: 1.04, outline: "FFF8E8", inner: "D8A040", nose: false, accent: "1E7A8A", accessoryColor: "1E7A8A", chub: 1.1, head: 0.96, ears: 0.6, tail: 1.9, fluff: 1.0, word: "SCREECH!"),
        Style(id: "parrot", name: "Parrot", animal: .parrot, pattern: .spots, fur: "E85A2A", fur2: "2A7A4E", eye: "F2E23A", pupil: "140C06", pupilSize: 0.8, eyeSize: 1.06, outline: "FFF8E8", inner: "E8C84A", nose: false, accent: "2A7A4E", accessoryColor: "2A7A4E", chub: 1.02, head: 1.04, ears: 0.6, tail: 1.5, fluff: 1.0, word: "SQUAWK!"),
        Style(id: "flamingo", name: "Flamingo", animal: .flamingo, pattern: .solid, fur: "F2A8B4", fur2: "D8687C", eye: "2A2018", pupil: "120C06", pupilSize: 0.8, eyeSize: 1.0, outline: "FFF0F4", inner: "1A1414", nose: false, accent: "1A1414", accessoryColor: "1A1414", chub: 1.04, head: 0.9, ears: 0.55, tail: 1.0, fluff: 1.0, word: "HONK!"),
        Style(id: "crow", name: "Crow", animal: .crow, pattern: .tuxedo, fur: "2E2E32", fur2: "141416", eye: "E8C84A", pupil: "140C06", pupilSize: 0.78, eyeSize: 1.06, outline: "E8EAEE", inner: "4A4A52", nose: false, accent: "141416", accessoryColor: "141416", chub: 1.06, head: 1.04, ears: 0.6, tail: 1.0, fluff: 1.0, word: "CAW!"),
        Style(id: "eagle", name: "Eagle", animal: .eagle, pattern: .solid, fur: "6E4A2E", fur2: "3A2818", eye: "F2C83A", pupil: "140C06", pupilSize: 0.76, eyeSize: 1.08, outline: "FFF4E0", inner: "E8B840", nose: false, accent: "2A1C10", accessoryColor: "2A1C10", chub: 1.08, head: 1.06, ears: 0.6, tail: 1.05, fluff: 1.0, word: "SCREECH!"),
        Style(id: "toucan", name: "Toucan", animal: .toucan, pattern: .solid, fur: "2A2A30", fur2: "E8942A", eye: "2A1C10", pupil: "120C06", pupilSize: 0.8, eyeSize: 1.0, outline: "F0F0F4", inner: "E85A2A", nose: false, accent: "E8942A", accessoryColor: "E8942A", chub: 1.04, head: 1.02, ears: 0.6, tail: 1.0, fluff: 1.0, word: "CLATTER!"),
        Style(id: "ostrich", name: "Ostrich", animal: .ostrich, pattern: .solid, fur: "E0D8CC", fur2: "2A2420", eye: "2A1C10", pupil: "120C06", pupilSize: 0.8, eyeSize: 1.0, outline: "FFF8F0", inner: "E8944A", nose: false, accent: "E8944A", accessoryColor: "E8944A", chub: 1.14, head: 0.9, ears: 0.55, tail: 0.95, fluff: 1.0, word: "BOOM!"),
        Style(id: "kiwi", name: "Kiwi", animal: .kiwi, pattern: .solid, fur: "8A7460", fur2: "5A4A3A", eye: "1A1414", pupil: "0A0808", pupilSize: 0.84, eyeSize: 1.02, outline: "F4EDE2", inner: "D0B8A8", nose: false, accent: "3E3428", accessoryColor: "3E3428", chub: 1.14, head: 0.9, ears: 0.5, tail: 0.6, fluff: 1.0, word: "SHRIEK!"),
        Style(id: "swallow", name: "Swallow", animal: .swallow, pattern: .tuxedo, fur: "1E2A3A", fur2: "F0EAE0", eye: "2A1C10", pupil: "0A0808", pupilSize: 0.86, eyeSize: 0.96, outline: "F4F0EA", inner: "8A5A32", nose: false, accent: "A8632E", accessoryColor: "A8632E", chub: 0.94, head: 0.92, ears: 0.5, tail: 1.25, fluff: 1.0, word: "CHEEP!"),
        Style(id: "koi", name: "Koi", animal: .koi, pattern: .spots, fur: "F5EFE2", fur2: "D8482E", eye: "1A1414", pupil: "0A0808", pupilSize: 0.8, eyeSize: 1.08, outline: "FFFFFF", inner: "E8583A", nose: false, accent: "D8482E", accessoryColor: "D8482E", chub: 1.18, head: 1.0, ears: 0.55, tail: 1.35, fluff: 1.0, word: "PLOP!"),
        Style(id: "piranha", name: "Piranha", animal: .piranha, pattern: .belly, fur: "8A94A0", fur2: "C04838", eye: "1A1414", pupil: "0A0808", pupilSize: 0.78, eyeSize: 1.08, outline: "F0F4F8", inner: "C04838", nose: false, accent: "A03028", accessoryColor: "A03028", chub: 1.18, head: 1.06, ears: 0.55, tail: 1.05, fluff: 1.0, word: "CHOMP!"),
        Style(id: "seahorse", name: "Seahorse", animal: .seahorse, pattern: .solid, fur: "E8A84A", fur2: "C08A2E", eye: "1A1414", pupil: "0A0808", pupilSize: 0.8, eyeSize: 1.06, outline: "FFF4DC", inner: "E8C060", nose: false, accent: "B07A2A", accessoryColor: "B07A2A", chub: 0.94, head: 0.9, ears: 0.5, tail: 1.25, fluff: 1.0, word: "SNICK!"),
        Style(id: "anglerfish", name: "Anglerfish", animal: .anglerfish, pattern: .belly, fur: "3A4A56", fur2: "1E2A32", eye: "D8E058", pupil: "0A0E12", pupilSize: 0.82, eyeSize: 1.12, outline: "E8F0F4", inner: "6A7A84", nose: false, accent: "C8D848", accessoryColor: "C8D848", chub: 1.26, head: 1.2, ears: 0.55, tail: 1.05, fluff: 1.0, word: "LURE!"),
        Style(id: "octopus", name: "Octopus", animal: .octopus, pattern: .spots, fur: "D06A8A", fur2: "8A3A56", eye: "1A1414", pupil: "0A0808", pupilSize: 0.84, eyeSize: 1.14, outline: "FFF0F6", inner: "E8A0B8", nose: false, accent: "C04060", accessoryColor: "C04060", chub: 1.22, head: 1.12, ears: 0.5, tail: 0.9, fluff: 1.0, word: "BLUB!"),
        Style(id: "jellyfish", name: "Jellyfish", animal: .jellyfish, pattern: .solid, fur: "E8A8D8", fur2: "C078C0", eye: "2A1C28", pupil: "120C14", pupilSize: 0.84, eyeSize: 1.06, outline: "FFF4FC", inner: "F0C0E8", nose: false, accent: "C078C0", accessoryColor: "C078C0", chub: 1.2, head: 1.08, ears: 0.5, tail: 1.0, fluff: 1.0, word: "PULSE!"),
        Style(id: "spider", name: "Spider", animal: .spider, pattern: .spots, fur: "4A3A32", fur2: "221A16", eye: "1A1414", pupil: "0A0808", pupilSize: 0.84, eyeSize: 1.08, outline: "E8E0D8", inner: "B04848", nose: false, accent: "7A2A2A", accessoryColor: "7A2A2A", chub: 0.96, head: 0.92, ears: 0.5, tail: 0.9, fluff: 1.0, word: "TICK!"),
        Style(id: "scorpion", name: "Scorpion", animal: .scorpion, pattern: .solid, fur: "C8A048", fur2: "7A5220", eye: "1A1414", pupil: "0A0808", pupilSize: 0.82, eyeSize: 1.04, outline: "FFF2D8", inner: "E0B840", nose: false, accent: "4A3A1E", accessoryColor: "4A3A1E", chub: 1.04, head: 0.98, ears: 0.5, tail: 1.65, fluff: 1.0, word: "CHITTER!"),
        Style(id: "butterfly", name: "Butterfly", animal: .butterfly, pattern: .spots, fur: "E85A8A", fur2: "E8A83A", eye: "1A1414", pupil: "0A0808", pupilSize: 0.84, eyeSize: 1.12, outline: "FFF8F0", inner: "F0D060", nose: false, accent: "3A2A6A", accessoryColor: "3A2A6A", chub: 0.82, head: 0.88, ears: 0.5, tail: 1.0, fluff: 1.0, word: "FLUTTER!"),
        Style(id: "ant", name: "Ant", animal: .ant, pattern: .solid, fur: "5A4038", fur2: "2E201C", eye: "1A1414", pupil: "0A0808", pupilSize: 0.86, eyeSize: 1.08, outline: "F0E8E0", inner: "C06048", nose: false, accent: "8A3A2A", accessoryColor: "8A3A2A", chub: 0.78, head: 0.86, ears: 0.5, tail: 0.85, fluff: 1.0, word: "SCRATCH!"),
        Style(id: "lobster", name: "Lobster", animal: .lobster, pattern: .solid, fur: "D8502E", fur2: "8A2418", eye: "1A1414", pupil: "0A0808", pupilSize: 0.82, eyeSize: 1.06, outline: "FFF0E4", inner: "E86A3A", nose: false, accent: "B03A20", accessoryColor: "8A2014", chub: 1.02, head: 1.02, ears: 0.5, tail: 1.05, fluff: 1.0, word: "CLICK!"),
        // 十二生肖 · Chinese Zodiac (twelve characters shown under their own group)
        Style(id: "zodiac-rat", name: "Rat", animal: .mouse, pattern: .solid, fur: "B0A8A8", fur2: "6E6666", eye: "1A1414", pupil: "0A0808", pupilSize: 0.9, eyeSize: 1.1, outline: "F8F4F8", inner: "E8B8C0", nose: false, accent: "D0A040", accessoryColor: "C8342A", chub: 0.9, head: 1.04, ears: 1.5, tail: 1.2, fluff: 1.0, word: "SQUEAK!", groupOverride: .zodiac),
        Style(id: "zodiac-ox", name: "Ox", animal: .cow, pattern: .solid, fur: "8A5A38", fur2: "4A2C18", eye: "2A1C10", pupil: "120C06", pupilSize: 0.82, eyeSize: 1.02, outline: "F4E6D2", inner: "D8A48C", nose: false, accent: "C8342A", accessoryColor: "C8342A", chub: 1.26, head: 1.05, ears: 0.95, tail: 1.0, fluff: 1.0, word: "MOO!", groupOverride: .zodiac),
        Style(id: "zodiac-tiger", name: "Tiger", animal: .tiger, pattern: .tabby, fur: "F09A30", fur2: "2A1C10", eye: "E8C84A", pupil: "140C06", pupilSize: 0.78, eyeSize: 1.04, outline: "FFF4DC", inner: "F0C88A", nose: false, accent: "2A1C10", accessoryColor: "2A1C10", chub: 1.18, head: 1.1, ears: 0.95, tail: 1.35, fluff: 1.0, word: "ROAR!", groupOverride: .zodiac),
        Style(id: "zodiac-rabbit", name: "Rabbit", animal: .bunny, pattern: .solid, fur: "FFF9F3", fur2: "F3DCD3", eye: "3A2B2B", pupil: "241919", pupilSize: 0.9, outline: "D9C6BF", inner: "F6B8BE", nose: true, accent: "F08CA0", accessoryColor: "C8342A", word: "SQUEAK!", groupOverride: .zodiac),
        Style(id: "zodiac-dragon", name: "Dragon", animal: .dragon, pattern: .scales, fur: "3FA36A", fur2: "1E5A36", eye: "F2C230", pupil: "1A1208", pupilSize: 0.7, eyeSize: 1.04, outline: "F8F2D8", inner: "E8C45A", nose: false, accent: "E8B830", accessoryColor: "C8342A", chub: 1.06, head: 1.06, ears: 0.8, tail: 1.5, fluff: 1.0, word: "ROAR!", groupOverride: .zodiac),
        Style(id: "zodiac-snake", name: "Snake", animal: .snake, pattern: .spots, fur: "5E9A4E", fur2: "D8CC6A", eye: "E8C838", pupil: "140C06", pupilSize: 0.76, eyeSize: 1.04, outline: "EFF6E2", inner: "D8DCA0", nose: false, accent: "3A5A28", accessoryColor: "3A5A28", chub: 0.92, head: 0.95, ears: 0.55, tail: 1.9, fluff: 1.0, word: "HISS!", groupOverride: .zodiac),
        Style(id: "zodiac-horse", name: "Horse", animal: .horse, pattern: .solid, fur: "B86A3A", fur2: "5A3218", eye: "3A2A18", pupil: "1A1008", pupilSize: 0.84, eyeSize: 1.04, outline: "FFF4E6", inner: "E8B0A0", nose: false, accent: "4A2810", accessoryColor: "4A2810", chub: 1.05, head: 1.08, ears: 1.05, tail: 1.35, fluff: 1.0, word: "NEIGH!", groupOverride: .zodiac),
        Style(id: "zodiac-goat", name: "Goat", animal: .goat, pattern: .solid, fur: "EFE8DA", fur2: "4A3E30", eye: "2A2018", pupil: "120C06", pupilSize: 0.8, eyeSize: 1.0, outline: "FFFFFF", inner: "D8C8B8", nose: false, accent: "8A6A3A", accessoryColor: "8A6A3A", chub: 1.06, head: 0.94, ears: 1.1, tail: 0.5, fluff: 1.0, word: "BAA!", groupOverride: .zodiac),
        Style(id: "zodiac-monkey", name: "Monkey", animal: .monkey, pattern: .solid, fur: "8A5A36", fur2: "E8C8A0", eye: "3A2614", pupil: "140C06", pupilSize: 0.86, eyeSize: 1.04, outline: "F8EEDC", inner: "E8B090", nose: false, accent: "C8342A", accessoryColor: "C8342A", chub: 0.96, head: 1.08, ears: 1.2, tail: 1.3, fluff: 1.0, word: "OO-AA!", groupOverride: .zodiac),
        Style(id: "zodiac-rooster", name: "Rooster", animal: .rooster, pattern: .feather, fur: "C83A1E", fur2: "F2C14E", eye: "F2A516", pupil: "1A1008", pupilSize: 0.74, eyeSize: 1.02, outline: "FFF6E8", inner: "F5A516", nose: false, accent: "E8452F", accessoryColor: "E8452F", chub: 1.06, head: 0.98, ears: 1.0, tail: 1.35, fluff: 1.9, word: "COCK-A-DOODLE!", groupOverride: .zodiac),
        Style(id: "zodiac-dog", name: "Dog", animal: .dog, pattern: .patches, fur: "E8B056", fur2: "9A5A28", eye: "2A1B12", pupil: "1B110B", pupilSize: 0.9, outline: "FFF4E2", inner: "C88868", nose: true, accent: "C8342A", accessory: .collar, accessoryColor: "C8342A", word: "WOOF!", groupOverride: .zodiac),
        Style(id: "zodiac-pig", name: "Pig", animal: .pig, pattern: .patches, fur: "F2A7B5", fur2: "F7DDE2", eye: "3A2028", pupil: "1A0E12", pupilSize: 0.84, eyeSize: 0.98, outline: "FFEFF2", inner: "F27C90", nose: true, accent: "F27C90", accessoryColor: "F27C90", chub: 1.26, head: 1.06, ears: 1.0, tail: 0.55, fluff: 1.0, word: "OINK!", groupOverride: .zodiac),
    ]
    var isBuiltin: Bool { Style.builtinByID[id] != nil }

    static func random() -> Style {
        func hex(_ h: CGFloat, _ s: CGFloat, _ b: CGFloat) -> String { NSColor(hue: h.truncatingRemainder(dividingBy: 1), saturation: s, brightness: b, alpha: 1).hex }
        var s = Style()
        s.id = UUID().uuidString
        s.name = ["饼干 Biscuit", "像素 Pixel", "麻薯 Mochi", "面条 Noodle", "华夫 Waffles", "酸瓜 Pickle", "彗星 Comet", "橄榄 Olive", "豆腐 Tofu", "闪电 Ziggy"].randomElement()!
        s.animal = [.cat, .cat, .cat, .fox, .bunny, .bear, .dog, .panda, .redpanda, .trex, .triceratops, .stegosaurus, .pinkdino, .fish, .rooster, .goose, .shark, .seal, .capybara, .corgi, .penguin, .dolphin, .turtle, .owl, .crab, .frog, .squirrel, .pig, .hedgehog, .giraffe].randomElement()!
        // The catalogue species join the pool too, each with its own default pattern.
        if Bool.random() {
            let a = Animal.allCases.filter { !$0.isBespoke }.randomElement()!
            s.animal = a
            s.pattern = a.profile.pattern
            s.tailKind = .auto
        }
        s.word = s.animal.word
        s.pattern = Pattern.allCases.randomElement()!
        let h = CGFloat.random(in: 0...1), dark = Bool.random()
        s.fur = hex(h, .random(in: 0.15...0.7), dark ? .random(in: 0.1...0.35) : .random(in: 0.75...1))
        s.fur2 = hex(h + .random(in: -0.08...0.08), .random(in: 0.2...0.7), dark ? .random(in: 0.6...1) : .random(in: 0.3...0.6))
        s.eye = hex(h + 0.5, 0.65, 0.95)
        s.pupil = "101010"
        s.pupilSize = .random(in: 0.6...0.85)
        s.inner = hex(0.98, 0.3, 0.92)
        s.nose = Bool.random()
        s.accent = s.eye
        s.accessory = Accessory.allCases.randomElement()!
        s.accessoryColor = hex(h + 0.35, 0.75, 0.85)
        s.chub = .random(in: 0.88...1.22); s.head = .random(in: 0.9...1.15)
        s.ears = .random(in: 0.8...1.25); s.tail = .random(in: 0.7...1.2)
        s.fluff = s.animal == .fox ? 2.4 : .random(in: 0.9...1.9)
        return s
    }
}

extension Style {
    private enum CodingKeys: String, CodingKey {
        case id, name, animal, pattern, fur, fur2, eye, pupil, pupilSize, eyeSize, outline, outlineWidth, inner, nose, accent
        case accessory, accessoryColor, chub, head, ears, tail, fluff, word, emoji, imageFile, tailKind, crest, groupOverride
    }

    /// Styles saved before the panda and dinosaur update have no tailKind / crest, so missing keys fall back to defaults.
    init(from decoder: Decoder) throws {
        let c = try decoder.container(keyedBy: CodingKeys.self)
        let d = Style()
        id = try c.decodeIfPresent(String.self, forKey: .id) ?? d.id
        name = try c.decodeIfPresent(String.self, forKey: .name) ?? d.name
        animal = try c.decodeIfPresent(Animal.self, forKey: .animal) ?? d.animal
        pattern = try c.decodeIfPresent(Pattern.self, forKey: .pattern) ?? d.pattern
        fur = try c.decodeIfPresent(String.self, forKey: .fur) ?? d.fur
        fur2 = try c.decodeIfPresent(String.self, forKey: .fur2) ?? d.fur2
        eye = try c.decodeIfPresent(String.self, forKey: .eye) ?? d.eye
        pupil = try c.decodeIfPresent(String.self, forKey: .pupil) ?? d.pupil
        pupilSize = try c.decodeIfPresent(Float.self, forKey: .pupilSize) ?? d.pupilSize
        eyeSize = try c.decodeIfPresent(Float.self, forKey: .eyeSize) ?? d.eyeSize
        outline = try c.decodeIfPresent(String.self, forKey: .outline) ?? d.outline
        outlineWidth = try c.decodeIfPresent(Float.self, forKey: .outlineWidth) ?? d.outlineWidth
        inner = try c.decodeIfPresent(String.self, forKey: .inner) ?? d.inner
        nose = try c.decodeIfPresent(Bool.self, forKey: .nose) ?? d.nose
        accent = try c.decodeIfPresent(String.self, forKey: .accent) ?? d.accent
        accessory = try c.decodeIfPresent(Accessory.self, forKey: .accessory) ?? d.accessory
        accessoryColor = try c.decodeIfPresent(String.self, forKey: .accessoryColor) ?? d.accessoryColor
        chub = try c.decodeIfPresent(Float.self, forKey: .chub) ?? d.chub
        head = try c.decodeIfPresent(Float.self, forKey: .head) ?? d.head
        ears = try c.decodeIfPresent(Float.self, forKey: .ears) ?? d.ears
        tail = try c.decodeIfPresent(Float.self, forKey: .tail) ?? d.tail
        fluff = try c.decodeIfPresent(Float.self, forKey: .fluff) ?? d.fluff
        word = try c.decodeIfPresent(String.self, forKey: .word) ?? d.word
        emoji = try c.decodeIfPresent(String.self, forKey: .emoji) ?? d.emoji
        imageFile = try c.decodeIfPresent(String.self, forKey: .imageFile)
        tailKind = try c.decodeIfPresent(TailKind.self, forKey: .tailKind) ?? .auto
        crest = try c.decodeIfPresent(Crest.self, forKey: .crest) ?? .auto
        groupOverride = try c.decodeIfPresent(AnimalGroup.self, forKey: .groupOverride)
    }
}

extension NSColor {
    convenience init(hex: String) {
        let v = UInt32(hex, radix: 16) ?? 0
        self.init(srgbRed: CGFloat(v >> 16 & 255) / 255, green: CGFloat(v >> 8 & 255) / 255, blue: CGFloat(v & 255) / 255, alpha: 1)
    }
    var hex: String {
        guard let c = usingColorSpace(.sRGB) else { return "000000" }
        let f = { (x: CGFloat) in Int((min(max(x, 0), 1) * 255).rounded()) }
        return String(format: "%02X%02X%02X", f(c.redComponent), f(c.greenComponent), f(c.blueComponent))
    }
    var rgba: SIMD4<Float> {
        let c = usingColorSpace(.sRGB) ?? .black
        return SIMD4(Float(c.redComponent), Float(c.greenComponent), Float(c.blueComponent), 1)
    }
}
