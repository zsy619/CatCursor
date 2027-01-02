//! Characters, species enums and the built-in styles.
//!
//! Ported from `Sources/Style.swift`.

use crate::species::{AnimalGroup, SpeciesProfile};
use std::collections::BTreeMap;

use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::OnceLock;

// MARK: - Small id and random helpers

static ID_COUNTER: AtomicU64 = AtomicU64::new(0);

/// A UUID-shaped id. The program does not need cryptographic randomness here;
/// uniqueness within the run and across saves is what matters.
pub fn new_uuid() -> String {
    let n = ID_COUNTER.fetch_add(1, Ordering::Relaxed);
    let t = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0);
    let a = t ^ (n.wrapping_mul(0x9E3779B97F4A7C15));
    let b = a.wrapping_mul(0xBF58476D1CE4E5B9) ^ (a >> 29);
    format!(
        "{:08X}-{:04X}-{:04X}-{:04X}-{:012X}",
        (a & 0xFFFF_FFFF) as u32,
        ((a >> 32) & 0xFFFF) as u16,
        ((b >> 16) & 0xFFFF) as u16,
        ((b >> 32) & 0xFFFF) as u16,
        b & 0xFFFF_FFFF_FFFF
    )
}

// MARK: - Animal

#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Animal {
    Cat, Fox, Bunny, Bear, Dog, Picture, Panda, Redpanda, Trex, Triceratops, Stegosaurus, Pinkdino,
    Fish, Rooster, Goose, Shark, Seal, Capybara, Corgi, Penguin, Dolphin, Turtle, Owl,
    Crab, Frog, Squirrel, Pig, Hedgehog, Giraffe,
    // The 50+ catalogue species, appended so the species codes never move.
    Cow, Sheep, Horse, Goat, Sheepdog, Donkey, Llama, Camel,
    Deer, Elephant, Hippo, Rhino, Lion, Tiger, Leopard, Wolf, Raccoon, Kangaroo, Koala, Sloth,
    Crocodile, Lizard, Snake, Armadillo,
    Mouse, Hamster, Jerboa, Mole, Rabbit,
    Duck, Swan, Peacock, Parrot, Flamingo, Crow, Eagle, Toucan, Ostrich, Kiwi, Swallow,
    Koi, Piranha, Seahorse, Anglerfish,
    Octopus, Jellyfish, Spider, Scorpion, Butterfly, Ant, Lobster,
    Dragon, Monkey,
}

impl Animal {
    pub const ALL: [Animal; 82] = [
        Animal::Cat, Animal::Fox, Animal::Bunny, Animal::Bear, Animal::Dog, Animal::Picture,
        Animal::Panda, Animal::Redpanda, Animal::Trex, Animal::Triceratops, Animal::Stegosaurus,
        Animal::Pinkdino, Animal::Fish, Animal::Rooster, Animal::Goose, Animal::Shark, Animal::Seal,
        Animal::Capybara, Animal::Corgi, Animal::Penguin, Animal::Dolphin, Animal::Turtle, Animal::Owl,
        Animal::Crab, Animal::Frog, Animal::Squirrel, Animal::Pig, Animal::Hedgehog, Animal::Giraffe,
        Animal::Cow, Animal::Sheep, Animal::Horse, Animal::Goat, Animal::Sheepdog, Animal::Donkey,
        Animal::Llama, Animal::Camel,
        Animal::Deer, Animal::Elephant, Animal::Hippo, Animal::Rhino, Animal::Lion, Animal::Tiger,
        Animal::Leopard, Animal::Wolf, Animal::Raccoon, Animal::Kangaroo, Animal::Koala, Animal::Sloth,
        Animal::Crocodile, Animal::Lizard, Animal::Snake, Animal::Armadillo,
        Animal::Mouse, Animal::Hamster, Animal::Jerboa, Animal::Mole, Animal::Rabbit,
        Animal::Duck, Animal::Swan, Animal::Peacock, Animal::Parrot, Animal::Flamingo, Animal::Crow,
        Animal::Eagle, Animal::Toucan, Animal::Ostrich, Animal::Kiwi, Animal::Swallow,
        Animal::Koi, Animal::Piranha, Animal::Seahorse, Animal::Anglerfish,
        Animal::Octopus, Animal::Jellyfish, Animal::Spider, Animal::Scorpion, Animal::Butterfly,
        Animal::Ant, Animal::Lobster,
        Animal::Dragon, Animal::Monkey,
    ];

    pub fn raw_value(self) -> &'static str {
        // serde's lowercase rename makes these the same values as the JSON keys.
        match self {
            Animal::Cat => "cat", Animal::Fox => "fox", Animal::Bunny => "bunny", Animal::Bear => "bear",
            Animal::Dog => "dog", Animal::Picture => "picture", Animal::Panda => "panda",
            Animal::Redpanda => "redpanda", Animal::Trex => "trex", Animal::Triceratops => "triceratops",
            Animal::Stegosaurus => "stegosaurus", Animal::Pinkdino => "pinkdino", Animal::Fish => "fish",
            Animal::Rooster => "rooster", Animal::Goose => "goose", Animal::Shark => "shark",
            Animal::Seal => "seal", Animal::Capybara => "capybara", Animal::Corgi => "corgi",
            Animal::Penguin => "penguin", Animal::Dolphin => "dolphin", Animal::Turtle => "turtle",
            Animal::Owl => "owl", Animal::Crab => "crab", Animal::Frog => "frog", Animal::Squirrel => "squirrel",
            Animal::Pig => "pig", Animal::Hedgehog => "hedgehog", Animal::Giraffe => "giraffe",
            Animal::Cow => "cow", Animal::Sheep => "sheep", Animal::Horse => "horse", Animal::Goat => "goat",
            Animal::Sheepdog => "sheepdog", Animal::Donkey => "donkey", Animal::Llama => "llama",
            Animal::Camel => "camel", Animal::Deer => "deer", Animal::Elephant => "elephant",
            Animal::Hippo => "hippo", Animal::Rhino => "rhino", Animal::Lion => "lion", Animal::Tiger => "tiger",
            Animal::Leopard => "leopard", Animal::Wolf => "wolf", Animal::Raccoon => "raccoon",
            Animal::Kangaroo => "kangaroo", Animal::Koala => "koala", Animal::Sloth => "sloth",
            Animal::Crocodile => "crocodile", Animal::Lizard => "lizard", Animal::Snake => "snake",
            Animal::Armadillo => "armadillo", Animal::Mouse => "mouse", Animal::Hamster => "hamster",
            Animal::Jerboa => "jerboa", Animal::Mole => "mole", Animal::Rabbit => "rabbit",
            Animal::Duck => "duck", Animal::Swan => "swan", Animal::Peacock => "peacock",
            Animal::Parrot => "parrot", Animal::Flamingo => "flamingo", Animal::Crow => "crow",
            Animal::Eagle => "eagle", Animal::Toucan => "toucan", Animal::Ostrich => "ostrich",
            Animal::Kiwi => "kiwi", Animal::Swallow => "swallow", Animal::Koi => "koi",
            Animal::Piranha => "piranha", Animal::Seahorse => "seahorse", Animal::Anglerfish => "anglerfish",
            Animal::Octopus => "octopus", Animal::Jellyfish => "jellyfish", Animal::Spider => "spider",
            Animal::Scorpion => "scorpion", Animal::Butterfly => "butterfly", Animal::Ant => "ant",
            Animal::Lobster => "lobster", Animal::Dragon => "dragon", Animal::Monkey => "monkey",
        }
    }

    /// The species code the shader reads: the animal's position in the list.
    pub fn code(self) -> f32 {
        static CODES: OnceLock<std::collections::HashMap<&'static str, f32>> = OnceLock::new();
        let map = CODES.get_or_init(|| {
            Animal::ALL.iter().enumerate().map(|(i, a)| (a.raw_value(), i as f32)).collect()
        });
        *map.get(self.raw_value()).unwrap_or(&0.0)
    }

    pub fn label(self) -> String {
        match self {
            Animal::Cat => "猫咪 · Cat".into(),
            Animal::Fox => "赤狐 · Fox".into(),
            Animal::Bunny => "雪兔 · Bunny".into(),
            Animal::Bear => "棕熊 · Bear".into(),
            Animal::Dog => "小狗 · Dog".into(),
            Animal::Picture => "表情/图片 · Emoji".into(),
            Animal::Panda => "大熊猫 · Giant Panda".into(),
            Animal::Redpanda => "小熊猫 · Red Panda".into(),
            Animal::Trex => "霸王龙 · T-Rex".into(),
            Animal::Triceratops => "三角龙 · Triceratops".into(),
            Animal::Stegosaurus => "剑龙 · Stegosaurus".into(),
            Animal::Pinkdino => "糖果粉恐龙 · Pink Dino".into(),
            Animal::Fish => "游鱼 · Fish".into(),
            Animal::Rooster => "公鸡 · Rooster".into(),
            Animal::Goose => "鹅 · Goose".into(),
            Animal::Shark => "鲨鱼 · Shark".into(),
            Animal::Seal => "海豹 · Seal".into(),
            Animal::Capybara => "水豚 · Capybara".into(),
            Animal::Corgi => "柯基 · Corgi".into(),
            Animal::Penguin => "帝企鹅 · Penguin".into(),
            Animal::Dolphin => "海豚 · Dolphin".into(),
            Animal::Turtle => "海龟 · Sea Turtle".into(),
            Animal::Owl => "猫头鹰 · Owl".into(),
            Animal::Crab => "螃蟹 · Crab".into(),
            Animal::Frog => "绿蛙 · Frog".into(),
            Animal::Squirrel => "松鼠 · Squirrel".into(),
            Animal::Pig => "小猪 · Pig".into(),
            Animal::Hedgehog => "刺猬 · Hedgehog".into(),
            Animal::Giraffe => "长颈鹿 · Giraffe".into(),
            _ => {
                if let Some(en) = crate::catalog::en(self.raw_value()) {
                    let zh = crate::catalog::zh(self.raw_value()).unwrap_or(en);
                    format!("{zh} · {en}")
                } else {
                    self.raw_value().to_string()
                }
            }
        }
    }

    pub fn is_dino(self) -> bool {
        matches!(self, Animal::Trex | Animal::Triceratops | Animal::Stegosaurus | Animal::Pinkdino)
    }
    pub fn is_panda(self) -> bool { matches!(self, Animal::Panda | Animal::Redpanda) }
    pub fn is_fish(self) -> bool { self == Animal::Fish }
    pub fn is_shark(self) -> bool { self == Animal::Shark }
    pub fn is_seal(self) -> bool { self == Animal::Seal }
    pub fn is_ocean(self) -> bool {
        matches!(self, Animal::Fish | Animal::Shark | Animal::Seal | Animal::Dolphin | Animal::Turtle)
    }
    pub fn is_ocean_or_polar(self) -> bool { self.is_ocean() || self == Animal::Penguin }
    pub fn is_swimmer(self) -> bool { matches!(self, Animal::Fish | Animal::Shark | Animal::Dolphin) }
    pub fn is_bird(self) -> bool {
        matches!(self, Animal::Rooster | Animal::Goose | Animal::Penguin | Animal::Owl)
    }
    pub fn is_crab(self) -> bool { self == Animal::Crab }
    pub fn is_frog(self) -> bool { self == Animal::Frog }
    pub fn is_squirrel(self) -> bool { self == Animal::Squirrel }
    pub fn is_giraffe(self) -> bool { self == Animal::Giraffe }

    pub fn default_tail(self) -> TailKind {
        match self {
            Animal::Bunny | Animal::Bear | Animal::Panda | Animal::Capybara | Animal::Corgi => TailKind::Puff,
            Animal::Redpanda | Animal::Squirrel => TailKind::Ringed,
            Animal::Hedgehog => TailKind::Puff,
            Animal::Trex | Animal::Triceratops | Animal::Stegosaurus | Animal::Pinkdino => TailKind::Dino,
            _ => TailKind::Classic,
        }
    }

    pub fn default_crest(self) -> Crest {
        match self {
            Animal::Trex | Animal::Pinkdino => Crest::Spikes,
            Animal::Stegosaurus => Crest::Plates,
            Animal::Triceratops => Crest::Frill,
            Animal::Hedgehog => Crest::Spikes,
            _ => Crest::None,
        }
    }

    pub fn word(self) -> &'static str {
        match self {
            Animal::Cat => "MEOW!", Animal::Fox => "YIP!", Animal::Bunny => "SQUEAK!", Animal::Bear => "ROAR!",
            Animal::Dog => "WOOF!", Animal::Picture => "HEY!", Animal::Panda => "MUNCH!",
            Animal::Redpanda => "CHIRP!", Animal::Trex => "RAWR!", Animal::Triceratops => "STOMP!",
            Animal::Stegosaurus => "GROWL!", Animal::Pinkdino => "MEEP!", Animal::Fish => "BLUB!",
            Animal::Rooster => "COCK-A-DOODLE!", Animal::Goose => "HONK!", Animal::Shark => "CHOMP!",
            Animal::Seal => "ARF!", Animal::Capybara => "CHILL~", Animal::Corgi => "BORK!",
            Animal::Penguin => "NOOT!", Animal::Dolphin => "CLICK!", Animal::Turtle => "BLOOP!",
            Animal::Owl => "HOOT!", Animal::Crab => "CLICK!", Animal::Frog => "RIBBIT!",
            Animal::Squirrel => "CHIRP!", Animal::Pig => "OINK!", Animal::Hedgehog => "HISS!",
            Animal::Giraffe => "MOO!",
            _ => crate::catalog::word(self.raw_value()).unwrap_or("HELLO!"),
        }
    }

    /// The default call in the language the user picked.
    pub fn call_in(self, lang: &str) -> String {
        let base = self.word();
        if lang == "custom" {
            let zh = crate::catalog::localized_call(base, "zh");
            if let Some(map) = crate::studio_ux::user_language_map() {
                if let Some(v) = map.get(&zh).or_else(|| map.get(base)) {
                    return v.clone();
                }
            }
            return base.to_string();
        }
        crate::catalog::localized_call(base, lang)
    }

    /// The species description. Hand-tuned animals fall back to the default profile.
    pub fn profile(self) -> SpeciesProfile {
        crate::species_data::profile(self.raw_value()).unwrap_or_default()
    }

    pub fn profile_pattern(self) -> Pattern {
        match self {
            Animal::Panda => Pattern::Panda,
            Animal::Redpanda => Pattern::Redpanda,
            Animal::Trex | Animal::Triceratops | Animal::Stegosaurus | Animal::Pinkdino | Animal::Shark
            | Animal::Dolphin | Animal::Turtle | Animal::Crocodile | Animal::Piranha | Animal::Anglerfish => Pattern::Belly,
            Animal::Fish => Pattern::Scales,
            Animal::Rooster | Animal::Goose | Animal::Owl => Pattern::Feather,
            Animal::Penguin => Pattern::Tuxedo,
            Animal::Seal | Animal::Corgi => Pattern::Tuxedo,
            Animal::Giraffe => Pattern::Giraffe,
            Animal::Cow | Animal::Sheepdog | Animal::Pig => Pattern::Patches,
            Animal::Sheep => Pattern::Points,
            Animal::Spider | Animal::Octopus | Animal::Koi | Animal::Leopard | Animal::Tiger
            | Animal::Deer | Animal::Peacock | Animal::Parrot | Animal::Lizard | Animal::Snake
            | Animal::Butterfly => Pattern::Spots,
            Animal::Fox | Animal::Raccoon | Animal::Crow => Pattern::Tuxedo,
            _ => Pattern::Solid,
        }
    }

    pub fn profile_pattern_needs_nose(self) -> bool {
        matches!(
            self,
            Animal::Fox | Animal::Bear | Animal::Panda | Animal::Redpanda | Animal::Corgi | Animal::Seal
                | Animal::Capybara | Animal::Squirrel | Animal::Pig | Animal::Hedgehog | Animal::Dog
                | Animal::Cat | Animal::Bunny
        )
    }

    /// True for the animals whose geometry was hand-tuned one by one.
    pub fn is_bespoke(self) -> bool {
        matches!(
            self,
            Animal::Cat | Animal::Fox | Animal::Bunny | Animal::Bear | Animal::Dog | Animal::Picture
                | Animal::Panda | Animal::Redpanda | Animal::Trex | Animal::Triceratops | Animal::Stegosaurus
                | Animal::Pinkdino | Animal::Fish | Animal::Rooster | Animal::Goose | Animal::Shark
                | Animal::Seal | Animal::Capybara | Animal::Corgi | Animal::Penguin | Animal::Dolphin
                | Animal::Turtle | Animal::Owl | Animal::Crab | Animal::Frog | Animal::Squirrel
                | Animal::Pig | Animal::Hedgehog | Animal::Giraffe
        )
    }

    pub fn group(self) -> AnimalGroup {
        if self.is_bespoke() {
            self.bespoke_group()
        } else {
            self.profile().group
        }
    }

    fn bespoke_group(self) -> AnimalGroup {
        match self {
            Animal::Panda | Animal::Redpanda => AnimalGroup::Pandas,
            Animal::Trex | Animal::Triceratops | Animal::Stegosaurus | Animal::Pinkdino => AnimalGroup::Dinos,
            Animal::Fish | Animal::Shark | Animal::Seal | Animal::Dolphin | Animal::Turtle => AnimalGroup::Ocean,
            Animal::Penguin => AnimalGroup::Ocean,
            Animal::Rooster | Animal::Goose | Animal::Owl => AnimalGroup::Birds,
            Animal::Crab | Animal::Frog | Animal::Squirrel | Animal::Pig | Animal::Hedgehog | Animal::Giraffe => {
                AnimalGroup::Friends
            }
            _ => AnimalGroup::Cats,
        }
    }
}

// MARK: - Pattern / TailKind / Crest / Accessory

#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum Pattern {
    Solid = 0, Tabby = 1, Tuxedo = 2, Patches = 3, Points = 4, Spots = 5,
    Panda = 6, Redpanda = 7, Belly = 8, Scales = 9, Feather = 10, Giraffe = 11,
    Suit = 12, Hood = 13,
}

impl Pattern {
    pub const ALL: [Pattern; 14] = [
        Pattern::Solid, Pattern::Tabby, Pattern::Tuxedo, Pattern::Patches, Pattern::Points,
        Pattern::Spots, Pattern::Panda, Pattern::Redpanda, Pattern::Belly, Pattern::Scales,
        Pattern::Feather, Pattern::Giraffe, Pattern::Suit, Pattern::Hood,
    ];
    pub fn raw_value(self) -> i32 { self as i32 }
    pub fn label(self) -> &'static str {
        match self {
            Pattern::Solid => "纯色 · Solid",
            Pattern::Tabby => "虎斑 · Tabby",
            Pattern::Tuxedo => "燕尾 · Tuxedo",
            Pattern::Patches => "三花斑块 · Patches",
            Pattern::Points => "重点色 · Points",
            Pattern::Spots => "波点 · Spots",
            Pattern::Panda => "熊猫黑白 · Panda",
            Pattern::Redpanda => "小熊猫面纹 · Red Panda",
            Pattern::Belly => "恐龙肚皮 · Dino belly",
            Pattern::Scales => "鱼鳞 · Scales",
            Pattern::Feather => "羽毛 · Feathers",
            Pattern::Giraffe => "长颈鹿斑纹 · Giraffe patches",
            Pattern::Suit => "英雄战衣 · Hero suit",
            Pattern::Hood => "英雄头罩 · Hero hood",
        }
    }
}

impl Serialize for Pattern {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_i32(*self as i32)
    }
}
impl<'de> Deserialize<'de> for Pattern {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let i = i32::deserialize(d)?;
        Ok(match i {
            0 => Pattern::Solid, 1 => Pattern::Tabby, 2 => Pattern::Tuxedo, 3 => Pattern::Patches,
            4 => Pattern::Points, 5 => Pattern::Spots, 6 => Pattern::Panda, 7 => Pattern::Redpanda,
            8 => Pattern::Belly, 9 => Pattern::Scales, 10 => Pattern::Feather, 11 => Pattern::Giraffe,
            12 => Pattern::Suit, 13 => Pattern::Hood,
            _ => Pattern::Solid,
        })
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TailKind { Auto, Classic, Puff, Ringed, Dino }

impl TailKind {
    pub const ALL: [TailKind; 5] = [TailKind::Auto, TailKind::Classic, TailKind::Puff, TailKind::Ringed, TailKind::Dino];
    pub fn raw_value(self) -> &'static str {
        match self { TailKind::Auto => "auto", TailKind::Classic => "classic", TailKind::Puff => "puff", TailKind::Ringed => "ringed", TailKind::Dino => "dino" }
    }
    pub fn label(self) -> &'static str {
        match self {
            TailKind::Auto => "跟随物种 · Auto",
            TailKind::Classic => "经典长尾 · Classic",
            TailKind::Puff => "圆球短尾 · Round puff",
            TailKind::Ringed => "环纹蓬松尾 · Ringed bushy",
            TailKind::Dino => "恐龙粗尾 · Dino tail",
        }
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Crest { Auto, None, Spikes, Plates, Frill }

impl Crest {
    pub const ALL: [Crest; 5] = [Crest::Auto, Crest::None, Crest::Spikes, Crest::Plates, Crest::Frill];
    pub fn raw_value(self) -> &'static str {
        match self { Crest::Auto => "auto", Crest::None => "none", Crest::Spikes => "spikes", Crest::Plates => "plates", Crest::Frill => "frill" }
    }
    pub fn label(self) -> &'static str {
        match self {
            Crest::Auto => "跟随物种 · Auto",
            Crest::None => "无 · None",
            Crest::Spikes => "锯齿背刺 · Dino spikes",
            Crest::Plates => "剑龙背板 · Stego plates",
            Crest::Frill => "三角龙颈盾与角 · Frill & horns",
        }
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Accessory { None, Collar, Bow, Santa, Cape }

impl Accessory {
    pub const ALL: [Accessory; 5] = [Accessory::None, Accessory::Collar, Accessory::Bow, Accessory::Santa, Accessory::Cape];
    pub fn raw_value(self) -> &'static str {
        match self { Accessory::None => "none", Accessory::Collar => "collar", Accessory::Bow => "bow", Accessory::Santa => "santa", Accessory::Cape => "cape" }
    }
    pub fn label(self) -> &'static str {
        match self {
            Accessory::None => "无 · None",
            Accessory::Collar => "铃铛项圈 · Collar",
            Accessory::Bow => "蝴蝶结 · Bow",
            Accessory::Santa => "圣诞帽 · Santa Hat",
            Accessory::Cape => "英雄披风 · Cape",
        }
    }
}

/// A hero power. Saved styles from before heroes existed load as none.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Power { #[default] None, Lightning, Fire, Ice, Quake, Shadow, Stars }

impl Power {
    pub const ALL: [Power; 7] = [Power::None, Power::Lightning, Power::Fire, Power::Ice, Power::Quake, Power::Shadow, Power::Stars];
    pub fn raw_value(self) -> &'static str {
        match self {
            Power::None => "none", Power::Lightning => "lightning", Power::Fire => "fire",
            Power::Ice => "ice", Power::Quake => "quake", Power::Shadow => "shadow", Power::Stars => "stars",
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Power::None => "无 · None",
            Power::Lightning => "闪电 · Lightning",
            Power::Fire => "火焰 · Fire",
            Power::Ice => "冰霜 · Ice",
            Power::Quake => "震地 · Quake",
            Power::Shadow => "暗影 · Shadow",
            Power::Stars => "星光 · Stars",
        }
    }
}

// MARK: - Style

/// Everything that makes one character look different from another. Colours are "RRGGBB".
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Style {
    pub id: String,
    pub name: String,
    pub animal: Animal,
    pub pattern: Pattern,
    pub fur: String,
    pub fur2: String,
    pub eye: String,
    pub pupil: String,
    pub pupil_size: f32,
    pub eye_size: f32,
    pub outline: String,
    pub outline_width: f32,
    pub inner: String,
    pub nose: bool,
    pub accent: String,
    pub accessory: Accessory,
    pub accessory_color: String,
    pub chub: f32,
    pub head: f32,
    pub ears: f32,
    pub tail: f32,
    pub fluff: f32,
    pub word: String,
    pub emoji: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image_file: Option<String>,
    /// Sticker bytes packed into an exported character file.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub image_png: Option<String>,
    /// Frame map for an 8×4 sprite sheet stored in `image_file`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sheet_map: Option<SheetMap>,
    #[serde(default)]
    pub hero: Power,
    pub tail_kind: TailKind,
    pub crest: Crest,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub group_override: Option<AnimalGroup>,
    /// Per-character kernel genome values, keyed by the declared genome
    /// parameter name. Optional so older and newer files stay compatible.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub genome: BTreeMap<String, f32>,
}

impl Default for Style {
    fn default() -> Self {
        Style {
            id: new_uuid(),
            name: "Midnight".into(),
            animal: Animal::Cat,
            pattern: Pattern::Solid,
            fur: "050505".into(),
            fur2: "2A2A2A".into(),
            eye: "E5B437".into(),
            pupil: "050505".into(),
            pupil_size: 0.68,
            eye_size: 1.0,
            outline: "FAFAF7".into(),
            outline_width: 1.0,
            inner: "161616".into(),
            nose: false,
            accent: "E5B437".into(),
            accessory: Accessory::None,
            accessory_color: "D8392F".into(),
            chub: 1.0,
            head: 1.0,
            ears: 1.0,
            tail: 1.0,
            fluff: 1.0,
            word: "MEOW!".into(),
            emoji: "🐸".into(),
            image_file: None,
            image_png: None,
            sheet_map: None,
            hero: Power::None,
            tail_kind: TailKind::Auto,
            crest: Crest::Auto,
            group_override: None,
            genome: BTreeMap::new(),
        }
    }
}

impl Style {
    /// A stored kernel genome parameter, or the declared default.
    pub fn genome_value(&self, name: &str, default: f32) -> f32 {
        self.genome
            .get(name)
            .copied()
            .filter(|v| v.is_finite())
            .unwrap_or(default)
    }

    /// Stores a genome parameter (non-finite values are ignored).
    pub fn set_genome_value(&mut self, name: &str, value: f32) {
        if value.is_finite() {
            self.genome.insert(name.to_string(), value);
        }
    }

    /// Applies the stored genome parameters on top of the legacy preview
    /// fields for the lanes the legacy rig can show (head, ears, tail, chub,
    /// eye size, fluff). Stored Style fields are untouched.
    pub fn apply_genome_preview(&mut self) {
        let g = |name: &str, lo: f32, hi: f32| {
            self.genome
                .get(name)
                .copied()
                .filter(|v| v.is_finite())
                .unwrap_or(1.0)
                .clamp(lo, hi)
        };
        let (head, ears, tail, chub, eye, fluff) = (
            g("head_scale", 0.7, 1.4),
            g("ear_scale", 0.5, 1.8),
            g("tail_length", 0.5, 1.6),
            g("chub", 0.7, 1.6),
            g("eye_size", 0.6, 1.4),
            g("tail_fluff", 0.0, 3.0),
        );
        self.head = (self.head * head).clamp(0.8, 1.25);
        self.ears = (self.ears * ears).clamp(0.5, 1.5);
        self.tail = (self.tail * tail).clamp(0.4, 1.3);
        self.chub = (self.chub * chub).clamp(0.8, 1.35);
        self.eye_size = (self.eye_size * eye).clamp(0.8, 1.25);
        if fluff > 0.0 {
            self.fluff = (self.fluff * fluff).clamp(0.8, 3.0);
        }
    }

    /// The built-in styles.
    pub fn builtins() -> &'static Vec<Style> {
        builtins()
    }

    pub fn resolved_tail(&self) -> TailKind {
        if self.tail_kind == TailKind::Auto { self.animal.default_tail() } else { self.tail_kind }
    }
    pub fn resolved_crest(&self) -> Crest {
        if self.crest == Crest::Auto { self.animal.default_crest() } else { self.crest }
    }
    pub fn is_builtin(&self) -> bool {
        builtins().iter().any(|s| s.id == self.id)
    }
    /// The group this character belongs to. A user-made one has its own group.
    pub fn group(&self) -> AnimalGroup {
        if self.is_builtin() {
            self.group_override.unwrap_or_else(|| self.animal.group())
        } else {
            AnimalGroup::Custom
        }
    }
    pub fn display_name(&self) -> String {
        if let Some(zh) = crate::builtins::builtin_zh_name(&self.id) {
            return format!("{zh} · {}", self.name);
        }
        self.name.clone()
    }
    pub fn short_name(&self) -> String {
        crate::builtins::builtin_zh_name(&self.id)
            .map(|s| s.to_string())
            .unwrap_or_else(|| self.name.clone())
    }
    /// A short fingerprint of the fields that change how a character looks.
    pub fn visual_signature(&self) -> String {
        format!(
            "{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}",
            self.id, self.animal.raw_value(), self.pattern.raw_value(), self.fur, self.fur2, self.eye,
            self.pupil, self.pupil_size, self.eye_size, self.outline, self.outline_width, self.inner,
            self.nose as i32, self.accent, self.accessory.raw_value(), self.accessory_color, self.chub,
            self.head, self.ears, self.tail, self.fluff, self.emoji, self.image_file.clone().unwrap_or_default(),
            self.tail_kind.raw_value(), self.crest.raw_value(), self.hero.raw_value()
        )
    }
}

/// Which cells of an 8×4 sheet belong to each action.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct SheetMap {
    pub cols: u32,
    pub rows: u32,
    pub idle: Vec<[u32; 2]>,
    pub sit: Vec<[u32; 2]>,
    pub sleep: Vec<[u32; 2]>,
    pub walk_n: Vec<[u32; 2]>,
    pub walk_e: Vec<[u32; 2]>,
    pub walk_s: Vec<[u32; 2]>,
    pub walk_w: Vec<[u32; 2]>,
}

impl Default for SheetMap {
    fn default() -> Self {
        Self::oneko()
    }
}

impl SheetMap {
    /// The usual oneko layout: 8 columns, 4 rows, two frames per direction.
    pub fn oneko() -> Self {
        SheetMap {
            cols: 8,
            rows: 4,
            idle: vec![[3, 3]],
            sit: vec![[3, 2]],
            sleep: vec![[2, 0], [2, 1]],
            walk_n: vec![[1, 2], [1, 3]],
            walk_e: vec![[3, 0], [3, 1]],
            walk_s: vec![[6, 3], [7, 2]],
            walk_w: vec![[4, 2], [4, 3]],
        }
    }

    /// Picks a cell for the current action, heading and time.
    pub fn cell(&self, act: crate::pose::Act, heading: f32, time: f32) -> [u32; 2] {
        let frames = match act {
            crate::pose::Act::Sleep => &self.sleep,
            crate::pose::Act::Sit | crate::pose::Act::LieDown => &self.sit,
            crate::pose::Act::Walk | crate::pose::Act::Run | crate::pose::Act::Drag => {
                let deg = heading.to_degrees().rem_euclid(360.0);
                if deg < 45.0 || deg >= 315.0 {
                    &self.walk_e
                } else if deg < 135.0 {
                    &self.walk_n
                } else if deg < 225.0 {
                    &self.walk_w
                } else {
                    &self.walk_s
                }
            }
            _ => &self.idle,
        };
        if frames.is_empty() {
            return [0, 0];
        }
        let i = ((time.max(0.0) * 6.0) as usize) % frames.len();
        let cell = frames[i];
        [
            cell[0].min(self.cols.saturating_sub(1)),
            cell[1].min(self.rows.saturating_sub(1)),
        ]
    }
}

#[cfg(test)]
mod sheet_tests {
    use super::*;
    use crate::pose::Act;

    #[test]
    fn walk_east_uses_the_east_frames() {
        let map = SheetMap::oneko();
        assert_eq!(map.cell(Act::Walk, 0.0, 0.0), [3, 0]);
        assert_eq!(map.cell(Act::Walk, 0.0, 0.2), [3, 1]);
    }

    #[test]
    fn sleep_cycles_the_sleep_frames() {
        let map = SheetMap::oneko();
        assert_eq!(map.cell(Act::Sleep, 0.0, 0.0), [2, 0]);
    }
}

/// The built-in styles, built once.
pub fn builtins() -> &'static Vec<Style> {
    static BUILTINS: OnceLock<Vec<Style>> = OnceLock::new();
    BUILTINS.get_or_init(|| crate::builtins::builtin_styles())
}

pub fn builtin_by_id(id: &str) -> Option<&'static Style> {
    static BY_ID: OnceLock<std::collections::HashMap<String, Style>> = OnceLock::new();
    let map = BY_ID.get_or_init(|| {
        crate::builtins::builtin_styles().into_iter().map(|s| (s.id.clone(), s)).collect()
    });
    map.get(id)
}

// MARK: - Random character (used by self-test and the dice button)

static RNG_STATE: std::sync::Mutex<u64> = std::sync::Mutex::new(0);

fn rng_next() -> u64 {
    let mut g = RNG_STATE.lock().unwrap();
    if *g == 0 {
        let t = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(0x9E3779B97F4A7C15);
        *g = t | 1;
    }
    let mut x = *g;
    x ^= x << 13;
    x ^= x >> 7;
    x ^= x << 17;
    *g = x;
    x
}

pub fn rand_f32() -> f32 { (rng_next() >> 40) as f32 / (1u64 << 24) as f32 }
pub fn rand_range(lo: f32, hi: f32) -> f32 { lo + (hi - lo) * rand_f32() }
pub fn rand_bool() -> bool { rng_next() & 1 == 0 }

/// A random value in `lo..=hi`, mirroring `Float.random(in:)`.
pub fn rand_in(lo: f32, hi: f32) -> f32 { rand_range(lo, hi) }

pub fn hsv_hex(h: f32, s: f32, v: f32) -> String {
    let h = h.rem_euclid(1.0) * 360.0;
    let v = v.clamp(0.0, 1.0);
    let s = s.clamp(0.0, 1.0);
    if s <= 0.0001 {
        let c = (v * 255.0).round() as u32;
        return format!("{c:02X}{c:02X}{c:02X}");
    }
    let c = v * s;
    let seg = ((h / 60.0).floor() as i32) % 6;
    let x = c * (1.0 - (((h / 60.0).rem_euclid(2.0)) - 1.0).abs());
    let m = v - c;
    let (r, g, b) = match seg {
        0 => (c + m, x + m, m),
        1 => (x + m, c + m, m),
        2 => (m, c + m, x + m),
        3 => (m, x + m, c + m),
        4 => (x + m, m, c + m),
        _ => (c + m, m, x + m),
    };
    let p = |f: f32| (f.clamp(0.0, 1.0) * 255.0).round() as u32;
    format!("{:02X}{:02X}{:02X}", p(r), p(g), p(b))
}

impl Style {
    pub fn random() -> Style {
        let mut s = Style::default();
        s.id = new_uuid();
        let names = [
            "饼干 Biscuit", "像素 Pixel", "麻薯 Mochi", "面条 Noodle", "华夫 Waffles", "酸瓜 Pickle",
            "彗星 Comet", "橄榄 Olive", "豆腐 Tofu", "闪电 Ziggy",
        ];
        s.name = names[(rng_next() as usize) % names.len()].to_string();
        let bespoke = [
            Animal::Cat, Animal::Cat, Animal::Cat, Animal::Fox, Animal::Bunny, Animal::Bear, Animal::Dog,
            Animal::Panda, Animal::Redpanda, Animal::Trex, Animal::Triceratops, Animal::Stegosaurus,
            Animal::Pinkdino, Animal::Fish, Animal::Rooster, Animal::Goose, Animal::Shark, Animal::Seal,
            Animal::Capybara, Animal::Corgi, Animal::Penguin, Animal::Dolphin, Animal::Turtle, Animal::Owl,
            Animal::Crab, Animal::Frog, Animal::Squirrel, Animal::Pig, Animal::Hedgehog, Animal::Giraffe,
        ];
        s.animal = bespoke[(rng_next() as usize) % bespoke.len()];
        if rand_bool() {
            let pool: Vec<Animal> = Animal::ALL.iter().copied().filter(|a| !a.is_bespoke()).collect();
            let a = pool[(rng_next() as usize) % pool.len()];
            s.animal = a;
            s.pattern = a.profile().pattern;
            s.tail_kind = TailKind::Auto;
        }
        s.word = s.animal.word().to_string();
        s.pattern = Pattern::ALL[(rng_next() as usize) % 12];
        let h = rand_f32();
        let dark = rand_bool();
        s.fur = hsv_hex(h, rand_range(0.15, 0.70), if dark { rand_range(0.10, 0.35) } else { rand_range(0.75, 1.0) });
        s.fur2 = hsv_hex(h + rand_range(-0.08, 0.08), rand_range(0.2, 0.7), if dark { rand_range(0.6, 1.0) } else { rand_range(0.3, 0.6) });
        s.eye = hsv_hex(h + 0.5, 0.65, 0.95);
        s.pupil = "101010".into();
        s.pupil_size = rand_range(0.6, 0.85);
        s.inner = hsv_hex(0.98, 0.3, 0.92);
        s.nose = rand_bool();
        s.accent = s.eye.clone();
        s.accessory = Accessory::ALL[(rng_next() as usize) % Accessory::ALL.len()];
        s.accessory_color = hsv_hex(h + 0.35, 0.75, 0.85);
        s.chub = rand_range(0.88, 1.22);
        s.head = rand_range(0.9, 1.15);
        s.ears = rand_range(0.8, 1.25);
        s.tail = rand_range(0.7, 1.2);
        s.fluff = if s.animal == Animal::Fox { 2.4 } else { rand_range(0.9, 1.9) };
        s
    }
}
