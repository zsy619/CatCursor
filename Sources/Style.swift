import AppKit
import simd

enum Animal: String, Codable, CaseIterable, Identifiable {
    case cat, fox, bunny, bear, dog, picture, panda, redpanda, trex, triceratops, stegosaurus, pinkdino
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
        }
    }
    var isDino: Bool { self == .trex || self == .triceratops || self == .stegosaurus || self == .pinkdino }
    var isPanda: Bool { self == .panda || self == .redpanda }
    /// Tail used when the style leaves the tail type on "follow species".
    var defaultTail: TailKind {
        switch self {
        case .bunny, .bear, .panda: return .puff
        case .redpanda: return .ringed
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
        }
    }
}

enum Pattern: Int, Codable, CaseIterable, Identifiable {
    case solid, tabby, tuxedo, patches, points, spots, panda, redpanda, belly
    var id: Int { rawValue }
    var label: String {
        ["纯色 · Solid", "虎斑 · Tabby", "燕尾 · Tuxedo", "三花斑块 · Patches", "重点色 · Points", "波点 · Spots",
         "熊猫黑白 · Panda", "小熊猫面纹 · Red Panda", "恐龙肚皮 · Dino belly"][rawValue]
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
        "pinkdino": "糖果粉恐龙"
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
    ]
    var isBuiltin: Bool { Style.builtins.contains { $0.id == id } }

    static func random() -> Style {
        func hex(_ h: CGFloat, _ s: CGFloat, _ b: CGFloat) -> String { NSColor(hue: h.truncatingRemainder(dividingBy: 1), saturation: s, brightness: b, alpha: 1).hex }
        var s = Style()
        s.id = UUID().uuidString
        s.name = ["饼干 Biscuit", "像素 Pixel", "麻薯 Mochi", "面条 Noodle", "华夫 Waffles", "酸瓜 Pickle", "彗星 Comet", "橄榄 Olive", "豆腐 Tofu", "闪电 Ziggy"].randomElement()!
        s.animal = [.cat, .cat, .cat, .fox, .bunny, .bear, .dog, .panda, .redpanda, .trex, .triceratops, .stegosaurus, .pinkdino].randomElement()!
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
