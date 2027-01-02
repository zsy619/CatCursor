//! Shared control-centre helpers: memory, confirmations, recents and copy.
//!
//! The four pages, the status menu and the desktop pet share one model.
//! These helpers keep that model visible, reversible and Chinese-first
//! without changing how a character is drawn.

use objc2::{msg_send, MainThreadOnly};
use objc2_app_kit::{
    NSAlert, NSAlertFirstButtonReturn, NSColor, NSColorSpace, NSScreen, NSView, NSWorkspace,
};
use objc2_core_foundation::CGPoint;
use objc2_foundation::{MainThreadMarker, NSString};

use crate::model::Defaults;
use crate::pose::Act;
use crate::species::AnimalGroup;
use crate::style::{Animal, Style};

fn mtm() -> MainThreadMarker {
    unsafe { MainThreadMarker::new_unchecked() }
}

/// Keys written to the same defaults suite as the rest of the app.
pub const KEY_TAB: &str = "studio.tab";
pub const KEY_SUB: &str = "studio.sub";
pub const KEY_GROUP: &str = "studio.group";
pub const KEY_SEARCH: &str = "studio.search";
pub const KEY_SCROLL: &str = "studio.galleryScroll";
pub const KEY_RECENT: &str = "studio.recent";
pub const KEY_FAV: &str = "studio.favorites";
pub const KEY_SEEN: &str = "studio.seenIntro";
pub const KEY_MECH_HINT: &str = "studio.seenMechHint";
pub const KEY_SANDBOX_HINT: &str = "studio.seenSandboxHint";
pub const KEY_HOTKEY: &str = "studio.hotkeyTaken";
pub const KEY_SHEET_COLS: &str = "studio.sheetCols";
pub const KEY_SHEET_KEYS: &str = "studio.sheetKeyframes";
pub const KEY_PERCH_OPEN: &str = "studio.perchDemoOpen";

/// True while a check or snapshot is driving the window.
pub fn tool_mode() -> bool {
    std::env::args().any(|a| {
        matches!(
            a.as_str(),
            "--snapstudio" | "--logictest" | "--uicheck" | "--layoutcheck" | "--selftest"
            | "--dumpmenu" | "--uilayout" | "--petmouse"
        )
    })
}

pub fn user_language_map() -> Option<std::collections::HashMap<String, String>> {
    let path = crate::model::store_folder().join("language.json");
    let text = std::fs::read_to_string(path).ok()?;
    serde_json::from_str(&text).ok()
}

/// Translates a Chinese menu label when the user picked another language.
pub fn tr(lang: &str, zh: &str) -> String {
    if lang == "custom" {
        if let Some(map) = user_language_map() {
            if let Some(v) = map.get(zh) {
                return v.clone();
            }
        }
        return zh.to_string();
    }
    let pair = match (lang, zh) {
        ("en", "打开控制中心…") => "Open Control Center…",
        ("en", "暂停桌面宠物") => "Pause Desktop Pet",
        ("en", "恢复桌面宠物") => "Resume Desktop Pet",
        ("en", "原地等待") => "Stay Put",
        ("en", "继续追逐") => "Keep Chasing",
        ("en", "抛毛线球") => "Toss Yarn",
        ("en", "收起玩具") => "Put Toy Away",
        ("en", "抛发条鼠") => "Toss Wind-up Mouse",
        ("en", "抛羽毛") => "Toss Feather",
        ("en", "抛毛绒鱼") => "Toss Plush Fish",
        ("en", "关于 CatCursor") => "About CatCursor",
        ("en", "退出 CatCursor") => "Quit CatCursor",
        ("fr", "打开控制中心…") => "Ouvrir le centre de contrôle…",
        ("fr", "暂停桌面宠物") => "Mettre le compagnon en pause",
        ("fr", "恢复桌面宠物") => "Relancer le compagnon",
        ("fr", "原地等待") => "Rester sur place",
        ("fr", "继续追逐") => "Reprendre la poursuite",
        ("fr", "抛毛线球") => "Lancer la pelote",
        ("fr", "收起玩具") => "Ranger le jouet",
        ("fr", "关于 CatCursor") => "À propos de CatCursor",
        ("fr", "退出 CatCursor") => "Quitter CatCursor",
        ("ja", "打开控制中心…") => "コントロールセンターを開く…",
        ("ja", "暂停桌面宠物") => "デスクトップペットを一時停止",
        ("ja", "恢复桌面宠物") => "デスクトップペットを再開",
        ("ja", "原地等待") => "その場で待つ",
        ("ja", "继续追逐") => "追跡を再開",
        ("ja", "抛毛线球") => "毛糸を投げる",
        ("ja", "收起玩具") => "おもちゃをしまう",
        ("ja", "关于 CatCursor") => "CatCursor について",
        ("ja", "退出 CatCursor") => "CatCursor を終了",
        ("es", "打开控制中心…") => "Abrir el centro de control…",
        ("es", "暂停桌面宠物") => "Pausar la mascota",
        ("es", "恢复桌面宠物") => "Reanudar la mascota",
        ("es", "原地等待") => "Quedarse quieto",
        ("es", "继续追逐") => "Seguir persiguiendo",
        ("es", "抛毛线球") => "Lanzar el ovillo",
        ("es", "收起玩具") => "Guardar el juguete",
        ("es", "关于 CatCursor") => "Acerca de CatCursor",
        ("es", "退出 CatCursor") => "Salir de CatCursor",
        _ => zh,
    };
    pair.to_string()
}

/// Whether the system asked for less animation.
pub fn reduce_motion() -> bool {
    NSWorkspace::sharedWorkspace().accessibilityDisplayShouldReduceMotion()
}

/// Whether the system asked for stronger contrast.
pub fn increase_contrast() -> bool {
    NSWorkspace::sharedWorkspace().accessibilityDisplayShouldIncreaseContrast()
}

/// Whether the system asked for less transparency.
pub fn reduce_transparency() -> bool {
    NSWorkspace::sharedWorkspace().accessibilityDisplayShouldReduceTransparency()
}

/// A modal yes/no. Tool modes accept the first button so checks stay quiet.
pub fn confirm(title: &str, info: &str, ok: &str) -> bool {
    if tool_mode() {
        return true;
    }
    let alert = NSAlert::init(NSAlert::alloc(mtm()));
    alert.setMessageText(&NSString::from_str(title));
    alert.setInformativeText(&NSString::from_str(info));
    alert.addButtonWithTitle(&NSString::from_str(ok));
    alert.addButtonWithTitle(&NSString::from_str("取消"));
    alert.runModal() == NSAlertFirstButtonReturn
}

/// Chinese-first label: drop the English half after a middle dot.
pub fn zh(text: &str) -> String {
    text.split(" · ").next().unwrap_or(text).trim().to_string()
}

/// Group chip title without the English half.
pub fn group_zh(g: AnimalGroup) -> String {
    zh(g.label())
}

/// Species menu title without the English half.
pub fn animal_zh(a: Animal) -> String {
    zh(&a.label())
}

/// Act title without the English half.
pub fn act_zh(a: Act) -> &'static str {
    a.shortLabel()
}

/// Reads a comma-separated id list.
pub fn id_list(key: &str) -> Vec<String> {
    Defaults::shared()
        .string(key)
        .unwrap_or_default()
        .split(',')
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect()
}

/// Writes a comma-separated id list.
pub fn set_id_list(key: &str, ids: &[String]) {
    Defaults::shared().set_string(key, &ids.join(","));
}

/// Remembers a character as recently used, newest first.
pub fn remember_recent(id: &str) {
    let mut ids = id_list(KEY_RECENT);
    ids.retain(|s| s != id);
    ids.insert(0, id.to_string());
    ids.truncate(12);
    set_id_list(KEY_RECENT, &ids);
}

/// Toggles a favourite and returns whether it is now starred.
pub fn toggle_favorite(id: &str) -> bool {
    let mut ids = id_list(KEY_FAV);
    if let Some(i) = ids.iter().position(|s| s == id) {
        ids.remove(i);
        set_id_list(KEY_FAV, &ids);
        false
    } else {
        ids.insert(0, id.to_string());
        set_id_list(KEY_FAV, &ids);
        true
    }
}

/// Whether this character is starred.
pub fn is_favorite(id: &str) -> bool {
    id_list(KEY_FAV).iter().any(|s| s == id)
}

/// Saved gallery filter. Negative tags are special lists.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GalleryFilter {
    All,
    Recent,
    Favorites,
    Custom,
    Group(AnimalGroup),
}

impl GalleryFilter {
    pub fn tag(self) -> isize {
        match self {
            GalleryFilter::All => -1,
            GalleryFilter::Recent => -2,
            GalleryFilter::Favorites => -3,
            GalleryFilter::Custom => -4,
            GalleryFilter::Group(g) => AnimalGroup::ALL
                .iter()
                .position(|x| *x == g)
                .map(|i| i as isize)
                .unwrap_or(-1),
        }
    }

    pub fn from_tag(tag: isize) -> Self {
        match tag {
            -2 => GalleryFilter::Recent,
            -3 => GalleryFilter::Favorites,
            -4 => GalleryFilter::Custom,
            t if t >= 0 => AnimalGroup::ALL
                .get(t as usize)
                .copied()
                .map(GalleryFilter::Group)
                .unwrap_or(GalleryFilter::All),
            _ => GalleryFilter::All,
        }
    }

    pub fn persist_value(self) -> String {
        match self {
            GalleryFilter::All => "all".into(),
            GalleryFilter::Recent => "recent".into(),
            GalleryFilter::Favorites => "fav".into(),
            GalleryFilter::Custom => "custom".into(),
            GalleryFilter::Group(g) => format!("g{}", g.order()),
        }
    }

    pub fn from_persist(s: &str) -> Self {
        match s {
            "recent" => GalleryFilter::Recent,
            "fav" => GalleryFilter::Favorites,
            "custom" => GalleryFilter::Custom,
            other if other.starts_with('g') => other[1..]
                .parse::<i32>()
                .ok()
                .and_then(|ord| AnimalGroup::ALL.iter().copied().find(|g| g.order() == ord))
                .map(GalleryFilter::Group)
                .unwrap_or(GalleryFilter::All),
            _ => GalleryFilter::All,
        }
    }
}

/// Restored control-centre place.
pub struct UiMemory {
    pub tab: i32,
    pub sub: i32,
    pub filter: GalleryFilter,
    pub search: String,
    pub scroll: f64,
    pub sheet_cols: usize,
    pub sheet_keys: bool,
    pub perch_open: bool,
}

impl UiMemory {
    pub fn load() -> Self {
        let d = Defaults::shared();
        let tab = if d.has(KEY_TAB) {
            d.integer(KEY_TAB) as i32
        } else {
            0
        };
        let sub = if d.has(KEY_SUB) {
            d.integer(KEY_SUB) as i32
        } else {
            0
        };
        let cols = if d.has(KEY_SHEET_COLS) {
            d.integer(KEY_SHEET_COLS) as usize
        } else {
            4
        };
        Self {
            tab: tab.clamp(0, 3),
            sub: sub.clamp(0, 1),
            filter: GalleryFilter::from_persist(&d.string(KEY_GROUP).unwrap_or_else(|| "all".into())),
            search: d.string(KEY_SEARCH).unwrap_or_default(),
            scroll: d.double(KEY_SCROLL),
            sheet_cols: match cols {
                4 | 6 | 8 => cols,
                _ => 4,
            },
            sheet_keys: d.bool(KEY_SHEET_KEYS),
            perch_open: if d.has(KEY_PERCH_OPEN) {
                d.bool(KEY_PERCH_OPEN)
            } else {
                true
            },
        }
    }

    pub fn save(tab: i32, sub: i32, filter: GalleryFilter, search: &str, scroll: f64, cols: usize, keys: bool, perch_open: bool) {
        let d = Defaults::shared();
        d.set_integer(KEY_TAB, tab as isize);
        d.set_integer(KEY_SUB, sub as isize);
        d.set_string(KEY_GROUP, &filter.persist_value());
        d.set_string(KEY_SEARCH, search);
        d.set_double(KEY_SCROLL, scroll);
        d.set_integer(KEY_SHEET_COLS, cols as isize);
        d.set_bool(KEY_SHEET_KEYS, keys);
        d.set_bool(KEY_PERCH_OPEN, perch_open);
    }
}

/// Whether the first-run card should appear.
pub fn needs_intro() -> bool {
    !tool_mode() && !Defaults::shared().bool(KEY_SEEN)
}

pub fn mark_intro_seen() {
    Defaults::shared().set_bool(KEY_SEEN, true);
}

pub fn needs_mech_hint() -> bool {
    !Defaults::shared().bool(KEY_MECH_HINT)
}

pub fn mark_mech_hint_seen() {
    Defaults::shared().set_bool(KEY_MECH_HINT, true);
}

pub fn needs_sandbox_hint() -> bool {
    !Defaults::shared().bool(KEY_SANDBOX_HINT)
}

pub fn mark_sandbox_hint_seen() {
    Defaults::shared().set_bool(KEY_SANDBOX_HINT, true);
}

pub fn set_hotkey_taken(taken: bool) {
    Defaults::shared().set_bool(KEY_HOTKEY, taken);
}

pub fn hotkey_taken() -> bool {
    Defaults::shared().bool(KEY_HOTKEY)
}

/// Screen that currently holds a desktop point, numbered from 1.
pub fn screen_label(p: CGPoint) -> String {
    let screens = NSScreen::screens(mtm());
    let n = screens.count();
    if n <= 1 {
        return "主屏幕".into();
    }
    for i in 0..n {
        let s = screens.objectAtIndex(i);
        let f = s.frame();
        if p.x >= f.origin.x
            && p.x < f.origin.x + f.size.width
            && p.y >= f.origin.y
            && p.y < f.origin.y + f.size.height
        {
            return format!("屏幕 {}", i + 1);
        }
    }
    "主屏幕".into()
}

/// Opens the Login Items pane in System Settings.
pub fn open_login_settings() {
    let url = objc2_foundation::NSURL::URLWithString(&NSString::from_str(
        "x-apple.systempreferences:com.apple.LoginItems-Settings.extension",
    ));
    if let Some(url) = url {
        NSWorkspace::sharedWorkspace().openURL(&url);
    }
}

/// Reveals a file in Finder.
pub fn reveal_path(path: &str) {
    let url = objc2_foundation::NSURL::fileURLWithPath(&NSString::from_str(path));
    let arr = objc2_foundation::NSArray::from_slice(&[&*url]);
    NSWorkspace::sharedWorkspace().activateFileViewerSelectingURLs(&arr);
}

/// Heading in degrees, 0° pointing right.
pub fn heading_degrees(h: f32) -> i32 {
    ((h.to_degrees() + 360.0) % 360.0).round() as i32
}

/// Walk cycle keyframes: contact, down, pass, up, mirrored.
pub fn is_keyframe(i: usize) -> bool {
    matches!(i, 0 | 3 | 6 | 9 | 12 | 15 | 18 | 21)
}

/// A short name for the current act phase.
pub fn frame_phase(act: Act, frame: usize) -> &'static str {
    let t = frame as f32 / 24.0;
    match act {
        Act::Walk | Act::Run => {
            if t < 0.25 {
                "落地"
            } else if t < 0.5 {
                "过渡"
            } else if t < 0.75 {
                "腾空"
            } else {
                "收回"
            }
        }
        Act::Sleep | Act::LieDown => "休息",
        Act::Meow => "叫唤",
        _ => "动作中",
    }
}

/// Animals sorted by group, then Chinese name, for the species menu.
pub fn animals_by_group() -> Vec<Animal> {
    let mut all: Vec<Animal> = Animal::ALL.to_vec();
    all.sort_by(|a, b| {
        a.group()
            .order()
            .cmp(&b.group().order())
            .then_with(|| animal_zh(*a).cmp(&animal_zh(*b)))
    });
    all
}

/// Whether a style still matches the snapshot taken when it was selected.
pub fn style_dirty(now: &Style, baseline: &Style) -> bool {
    now.visual_signature() != baseline.visual_signature() || now.name != baseline.name || now.word != baseline.word
}

/// Where the control centre should open for the work still in front of the user.
///
/// A hidden system arrow is the product default, so it is not treated as an
/// unfinished task. The sidebar banner already explains how to get the arrow back.
pub fn opening_place(login_error: bool, _hide_pointer: bool, mem: &UiMemory) -> (i32, i32) {
    if login_error {
        return (1, 1);
    }
    if !mem.search.trim().is_empty() || mem.filter != GalleryFilter::All {
        return (1, 0);
    }
    (mem.tab, mem.sub)
}

/// Sets VoiceOver text on a view.
pub fn ax(view: &NSView, label: &str) {
    unsafe {
        let _: () = msg_send![view, setAccessibilityLabel: &*NSString::from_str(label)];
        let _: () = msg_send![view, setAccessibilityElement: true];
    }
}

/// Sets VoiceOver text and the current value, used by sliders.
pub fn ax_value(view: &NSView, label: &str, value: &str) {
    ax(view, label);
    unsafe {
        let _: () = msg_send![view, setAccessibilityValue: &*NSString::from_str(value)];
    }
}

/// Makes a control reachable by keyboard and paints a focus ring.
pub fn focusable(view: &NSView) {
    unsafe {
        let _: () = msg_send![view, setFocusRingType: 1isize];
    }
}

thread_local! {
    static SAMPLER: std::cell::RefCell<Option<objc2::rc::Retained<objc2::runtime::AnyObject>>> =
        const { std::cell::RefCell::new(None) };
}

/// Lets the user pick a colour from the screen, including the live preview.
pub fn sample_screen_color(done: impl Fn(String) + 'static) {
    if tool_mode() {
        return;
    }
    let sampler: objc2::rc::Retained<objc2::runtime::AnyObject> =
        unsafe { msg_send![objc2::class!(NSColorSampler), new] };
    SAMPLER.with(|slot| *slot.borrow_mut() = Some(sampler.clone()));
    let block = block2::RcBlock::new(move |color: *mut objc2_app_kit::NSColor| {
        if color.is_null() {
            return;
        }
        let color = unsafe { &*color };
        done(color_hex(color));
    });
    unsafe {
        let _: () = msg_send![&*sampler, showSamplerWithSelectionHandler: &*block];
    }
    std::mem::forget(block);
}

fn color_hex(c: &NSColor) -> String {
    let space = NSColorSpace::sRGBColorSpace();
    let converted = c.colorUsingColorSpace(&space);
    let c = converted.as_deref().unwrap_or(c);
    format!(
        "{:02X}{:02X}{:02X}",
        (c.redComponent() * 255.0).round() as i32,
        (c.greenComponent() * 255.0).round() as i32,
        (c.blueComponent() * 255.0).round() as i32
    )
}

/// Short Chinese label for a species profile extra (used by the trait chips).
pub fn extra_zh(e: crate::species::Extra) -> &'static str {
    use crate::species::Extra::*;
    match e {
        Trunk => "象鼻",
        Hump => "驼峰",
        Mane => "鬃毛",
        Ruff => "颈毛",
        Antlers => "鹿角",
        BigEars => "大耳",
        Shell => "甲壳",
        Whiskers => "胡须",
        Tusks => "獠牙",
        Crest => "冠羽",
        Lure => "发光诱饵",
        Webbed => "蹼足",
        Pouches => "育儿袋",
        ForkedTail => "分叉尾",
        PointedWings => "尖翼",
        Horns => "角",
        RhinoHorn => "犀角",
        Beard => "山羊胡",
        Wool => "羊毛",
        FlatBill => "扁喙",
        HookedBeak => "钩喙",
        HugeBill => "大喙",
        BentBill => "弯喙",
        LongBeak => "长喙",
        FanTail => "扇尾",
        Claws => "螯爪",
        Stinger => "尾刺",
        Limbless => "无肢",
        Upright => "直立",
        Ridges => "背脊",
        TwoToes => "两趾",
    }
}

pub fn aspect_zh(a: crate::species::Aspect) -> &'static str {
    use crate::species::Aspect::*;
    match a {
        Quadruped => "四足",
        Bird => "鸟类",
        Fish => "鱼类",
        Serpent => "蛇形",
        Arachnid => "蛛形",
        Insect => "昆虫",
        Cetacean => "鲸类",
        Cephalopod => "头足",
        Jelly => "水母",
    }
}

pub fn gait_zh(g: crate::species::Gait) -> &'static str {
    use crate::species::Gait::*;
    match g {
        Walk => "步行",
        Trot => "小跑",
        Scamper => "疾窜",
        Waddle => "摇摆",
        Slither => "滑行",
        Scuttle => "爬行",
        Flutter => "拍翅",
        Pulse => "脉动",
        Swim => "游动",
        Hop => "跳跃",
    }
}

pub fn ears_zh(e: crate::species::EarShape) -> &'static str {
    use crate::species::EarShape::*;
    match e {
        Pointy => "尖耳",
        Round => "圆耳",
        Long => "长耳",
        Floppy => "垂耳",
        Tiny => "小耳",
        Tufted => "簇耳",
        BigEars => "大耳",
        None => "无耳",
    }
}

/// Chinese name for a kernel reaction trigger.
pub fn trigger_zh(trigger: &str) -> &'static str {
    match trigger {
        "click" => "点击",
        "scroll" => "滚轮",
        "toy" => "玩具",
        "ledge" => "窗沿",
        _ => "互动",
    }
}
