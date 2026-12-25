import AppKit
import simd

enum Animal: String, Codable, CaseIterable, Identifiable {
    case cat, fox, bunny, bear, dog, picture, panda, redpanda, trex, triceratops, stegosaurus, pinkdino, fish, rooster, goose, shark, seal, capybara, corgi, penguin, dolphin, turtle, owl
    case crab, frog, squirrel, pig, hedgehog, giraffe
    var id: String { rawValue }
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

    var resolvedTail: TailKind { tailKind == .auto ? animal.defaultTail : tailKind }
    var resolvedCrest: Crest { crest == .auto ? animal.defaultCrest : crest }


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
        "giraffe": "长颈鹿"
    ]

    var displayName: String {
        if let zh = Style.zhNames[id] { return "\(zh) · \(name)" }
        return name
    }

    var shortName: String {
        Style.zhNames[id] ?? name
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
        Style(id: "crab", name: "Flower Crab", animal: .crab, pattern: .solid, fur: "C25B3A", fur2: "F4E3C6", eye: "1A1210", pupil: "0A0605", pupilSize: 0.8, eyeSize: 1.1, outline: "FFF1E0", inner: "E8794A", nose: false, accent: "E8794A", accessoryColor: "E8794A", chub: 1.14, head: 0.9, ears: 1.0, tail: 0.5, fluff: 1.0, word: "CLICK!"),
        Style(id: "treefrog", name: "Tree Frog", animal: .frog, pattern: .belly, fur: "6BB04E", fur2: "EFE8C8", eye: "E8B23A", pupil: "1A1408", pupilSize: 0.74, eyeSize: 1.2, outline: "EAF7D8", inner: "E8B23A", nose: false, accent: "E8B23A", accessoryColor: "E8B23A", chub: 1.22, head: 1.16, ears: 1.0, tail: 0.3, fluff: 1.0, word: "RIBBIT!"),
        Style(id: "squirrel", name: "Squirrel", animal: .squirrel, pattern: .solid, fur: "B4723A", fur2: "F0DDC0", eye: "2A1A10", pupil: "120B06", pupilSize: 0.9, eyeSize: 1.04, outline: "FFF3E0", inner: "E8B49A", nose: true, accent: "F0DDC0", accessoryColor: "8A5426", chub: 1.02, head: 1.1, ears: 1.25, tail: 1.2, fluff: 2.6, word: "CHIRP!"),
        Style(id: "pig", name: "Pink Pig", animal: .pig, pattern: .patches, fur: "F2A7B5", fur2: "F7DDE2", eye: "3A2028", pupil: "1A0E12", pupilSize: 0.84, eyeSize: 0.98, outline: "FFEFF2", inner: "F27C90", nose: true, accent: "F27C90", accessoryColor: "F27C90", chub: 1.26, head: 1.06, ears: 1.0, tail: 0.55, fluff: 1.0, word: "OINK!"),
        Style(id: "hedgehog", name: "Hedgehog", animal: .hedgehog, pattern: .solid, fur: "9A7856", fur2: "E8DAC4", eye: "1A1210", pupil: "080605", pupilSize: 0.86, eyeSize: 1.06, outline: "FBF3E6", inner: "D8C4A8", nose: true, accent: "6B4A2E", accessoryColor: "6B4A2E", chub: 1.18, head: 0.96, ears: 0.7, tail: 0.4, fluff: 1.0, word: "HISS!"),
        Style(id: "giraffe", name: "Giraffe", animal: .giraffe, pattern: .giraffe, fur: "F0C264", fur2: "8A5A22", eye: "2A1C10", pupil: "140C06", pupilSize: 0.78, eyeSize: 1.08, outline: "FFF6DE", inner: "C08A4A", nose: false, accent: "6B4A2E", accessoryColor: "6B4A2E", chub: 1.06, head: 0.96, ears: 0.95, tail: 0.8, fluff: 1.0, word: "MOO!"),
    ]
    var isBuiltin: Bool { Style.builtins.contains { $0.id == id } }

    static func random() -> Style {
        func hex(_ h: CGFloat, _ s: CGFloat, _ b: CGFloat) -> String { NSColor(hue: h.truncatingRemainder(dividingBy: 1), saturation: s, brightness: b, alpha: 1).hex }
        var s = Style()
        s.id = UUID().uuidString
        s.name = ["饼干 Biscuit", "像素 Pixel", "麻薯 Mochi", "面条 Noodle", "华夫 Waffles", "酸瓜 Pickle", "彗星 Comet", "橄榄 Olive", "豆腐 Tofu", "闪电 Ziggy"].randomElement()!
        s.animal = [.cat, .cat, .cat, .fox, .bunny, .bear, .dog, .panda, .redpanda, .trex, .triceratops, .stegosaurus, .pinkdino, .fish, .rooster, .goose, .shark, .seal, .capybara, .corgi, .penguin, .dolphin, .turtle, .owl, .crab, .frog, .squirrel, .pig, .hedgehog, .giraffe].randomElement()!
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
        case accessory, accessoryColor, chub, head, ears, tail, fluff, word, emoji, imageFile, tailKind, crest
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
