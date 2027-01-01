//! Still pictures: gallery thumbnails, app icon, menu bar icon, 24-frame
//! sprite sheets, test sheets.
//!
//! Ported from `Sources/Still.swift`.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2_app_kit::{
    NSBitmapImageFileType, NSBitmapImageRep, NSColor, NSFont, NSFontAttributeName,
    NSGraphicsContext, NSImage, NSModalResponseOK, NSSavePanel, NSAttributedStringNSStringDrawing,
};
use objc2::{AnyThread, Message};
use objc2_core_foundation::{CGPoint, CGRect, CGSize, CFRetained};
use objc2_core_graphics::{
    kCGColorSpaceSRGB, CGBitmapContextCreate, CGBitmapContextCreateImage, CGBlendMode, CGColorSpace,
    CGContext, CGGradient, CGGradientDrawingOptions, CGImage, CGImageAlphaInfo,
    CGInterpolationQuality, CGMutablePath, CGPath,
};
use objc2_foundation::{NSArray, NSAttributedString, NSDictionary, NSString};

use crate::math::*;
use crate::pose::{Act, Animator, Pose};
use crate::renderer::Renderer;
use crate::rig::buildRig;
use crate::style::{builtins, Animal, Style};

/// Configures an animator for a style, the same way the overlay does.
pub fn configure_anim(a: &mut Animator, s: &Style) {
    a.isFish = s.animal.is_fish();
    a.isShark = s.animal.is_shark();
    a.isDolphin = s.animal == Animal::Dolphin;
    a.isSeal = s.animal.is_seal();
    a.isTurtle = s.animal == Animal::Turtle;
    a.isBird = s.animal.is_bird();
    a.birdIsGoose = s.animal == Animal::Goose;
    a.birdIsPenguin = s.animal == Animal::Penguin;
    a.birdIsOwl = s.animal == Animal::Owl;
    a.isCrab = s.animal.is_crab();
    a.isFrog = s.animal.is_frog();
    a.isSquirrel = s.animal.is_squirrel();
    a.isGiraffe = s.animal.is_giraffe();
    if !s.animal.is_bespoke() {
        a.isCatalog = true;
        a.catalogGait = s.animal.profile().gait;
        a.catalogAspect = s.animal.profile().aspect;
        a.catalogProfile = s.animal.profile();
    }
}

fn srgb() -> Option<CFRetained<CGColorSpace>> {
    CGColorSpace::with_name(Some(unsafe { kCGColorSpaceSRGB }))
}

fn bitmap(w: usize, h: usize) -> Option<CFRetained<CGContext>> {
    if w == 0 || h == 0 {
        return None;
    }
    let space = srgb()?;
    unsafe {
        CGBitmapContextCreate(
            std::ptr::null_mut(),
            w,
            h,
            8,
            0,
            Some(&space),
            CGImageAlphaInfo::PremultipliedLast.0,
        )
    }
}

fn hex_color(h: &str) -> Retained<NSColor> {
    let v = crate::rig::hex_rgba(h);
    NSColor::colorWithSRGBRed_green_blue_alpha(v.x as f64, v.y as f64, v.z as f64, v.w as f64)
}

/// Still pictures of a character.
pub enum Still {}

impl Still {
    /// The full canvas, in canvas units.
    pub fn crop_full() -> CGRect {
        CGRect::new(CGPoint::new(0.0, 0.0), CGSize::new(240.0, 220.0))
    }

    /// A still with the usual defaults: idle, heading -2.3, scale 2, full canvas.
    pub fn image_default(s: &Style) -> Option<CFRetained<CGImage>> {
        Self::image(s, Act::Idle, 0.0, -2.3, 2.0, Self::crop_full(), 1.0, false)
    }

    /// Renders one still of a character.
    pub fn image(
        s: &Style,
        act: Act,
        t: f32,
        heading: f32,
        scale: f64,
        crop: CGRect,
        shadow: f32,
        bones: bool,
    ) -> Option<CFRetained<CGImage>> {
        Self::image_tweak(s, act, t, heading, scale, crop, shadow, bones, None)
    }

    /// Renders one still, optionally tweaking the pose before the rig is built.
    pub fn image_tweak(
        s: &Style,
        act: Act,
        t: f32,
        heading: f32,
        scale: f64,
        crop: CGRect,
        shadow: f32,
        bones: bool,
        tweak: Option<&dyn Fn(&mut Pose)>,
    ) -> Option<CFRetained<CGImage>> {
        let w = (crop.size.width * scale) as usize;
        let h = (crop.size.height * scale) as usize;
        let c = bitmap(w, h)?;
        let mut a = Animator::new();
        a.heading = heading;
        configure_anim(&mut a, s);
        if act == Act::Walk {
            a.gait = 1.6;
        } else if act == Act::Run {
            a.gait = 2.6;
        }
        a.play(act, true);
        a.seek(t);
        CGContext::scale_ctm(Some(&c), scale, scale);
        CGContext::translate_ctm(Some(&c), -crop.origin.x, -crop.origin.y);
        if s.animal == Animal::Picture {
            let g = Sticker::image_pose(s, act, heading, t)?;
            CGContext::draw_image(
                Some(&c),
                CGRect::new(CGPoint::new(60.0, 46.0), CGSize::new(120.0, 120.0)),
                Some(&g),
            );
            return CGBitmapContextCreateImage(Some(&c));
        }
        let mut p = a.pose;
        if let Some(tweak) = tweak {
            tweak(&mut p);
        }
        let spinner = if act == Act::Loading { frac(t) } else { -1.0 };
        let f = buildRig(
            &p,
            s,
            heading + a.spin(),
            a.eyes(),
            spinner,
            t,
            shadow,
            bones,
            a.speed,
            a.gait,
            a.phase,
            false,
        );
        if let Some(g) = Renderer::shared().image(&f, crop, scale) {
            CGContext::draw_image(Some(&c), crop, Some(&g));
        }
        crate::effects::draw(&c, &a, &f, s, bones);
        CGBitmapContextCreateImage(Some(&c))
    }

    /// Evenly spaced transparent frames for the sprite-sheet preview.
    pub fn frames(
        s: &Style,
        act: Act,
        heading: f32,
        count: usize,
        scale: f64,
        bones: bool,
    ) -> Vec<CFRetained<CGImage>> {
        let dur = act.cycleDuration();
        let mut out = Vec::with_capacity(count);
        for i in 0..count {
            let t = dur * i as f32 / count.max(1) as f32;
            if let Some(img) = Self::image(s, act, t, heading, scale, Self::crop_full(), 1.0, bones) {
                out.push(img);
            }
        }
        out
    }

    /// A transparent sprite sheet of `count` frames.
    pub fn spriteSheet(
        s: &Style,
        act: Act,
        heading: f32,
        count: usize,
        cols: usize,
        cellW: usize,
        cellH: usize,
        bones: bool,
    ) -> Option<CFRetained<CGImage>> {
        let rows = (count + cols - 1) / cols.max(1);
        let W = cols * cellW;
        let H = rows * cellH;
        let c = bitmap(W, H)?;
        let dur = act.cycleDuration();
        for i in 0..count {
            let t = dur * i as f32 / count.max(1) as f32;
            let Some(frame) = Self::image(s, act, t, heading, 1.5, Self::crop_full(), 1.0, bones) else {
                continue;
            };
            let col = i % cols;
            let row = i / cols;
            let rect = CGRect::new(
                CGPoint::new((col * cellW) as f64, (H - (row + 1) * cellH) as f64),
                CGSize::new(cellW as f64, cellH as f64),
            );
            CGContext::draw_image(Some(&c), rect, Some(&frame));
        }
        CGBitmapContextCreateImage(Some(&c))
    }

    /// Asks where to save a 24-frame sprite sheet.
    pub fn chooseSpriteSheetURL(s: &Style, act: Act) -> Option<PathBuf> {
        let mtm = unsafe { objc2::MainThreadMarker::new_unchecked() };
        let panel = NSSavePanel::savePanel(mtm);
        let types = NSArray::from_retained_slice(&[NSString::from_str("png")]);
        #[allow(deprecated)]
        panel.setAllowedFileTypes(Some(&types));
        panel.setCanCreateDirectories(true);
        let safeName = s.name.replace(' ', "-");
        panel.setNameFieldStringValue(&NSString::from_str(&format!(
            "CatCursor-{}-{}-24f.png",
            safeName,
            act.rawValue()
        )));
        panel.setTitle(Some(&NSString::from_str("导出 24 帧透明 PNG 精灵图")));
        if panel.runModal() != NSModalResponseOK {
            return None;
        }
        let url = panel.URL()?;
        url.path().map(|p| PathBuf::from(p.to_string()))
    }

    /// Writes a 24-frame transparent PNG sprite sheet.
    pub fn writeSpriteSheet(s: &Style, act: Act, heading: f32, bones: bool, url: &Path) -> bool {
        let Some(sheetImg) = Self::spriteSheet(s, act, heading, 24, 6, 240, 220, bones) else {
            return false;
        };
        Self::png(&sheetImg, url.to_string_lossy().as_ref());
        url.exists()
    }

    /// Just the head, for icons.
    pub fn head(s: &Style, px: f64) -> Option<CFRetained<CGImage>> {
        if s.animal == Animal::Picture {
            return Sticker::image(s);
        }
        let tall: f64 = if s.animal == Animal::Bunny { 106.0 } else { 78.0 };
        let side = tall;
        Self::image_tweak(
            s,
            Act::Sit,
            0.0,
            -1.75,
            px / side,
            CGRect::new(
                CGPoint::new(120.0 - side / 2.0, 58.0 + 34.0),
                CGSize::new(side, side),
            ),
            0.0,
            false,
            Some(&|p: &mut Pose| {
                p.headPitch = 0.3;
                p.headRoll = 0.1;
                p.eyeOpen = 1.0;
                p.earBack = 0.0;
            }),
        )
    }

    /// The application icon.
    pub fn appIcon(s: &Style, px: usize) -> Option<CFRetained<CGImage>> {
        let c = bitmap(px, px)?;
        let S = px as f64 / 1024.0;
        CGContext::scale_ctm(Some(&c), S, S);
        CGContext::set_interpolation_quality(Some(&c), CGInterpolationQuality::High);
        let r = CGRect::new(CGPoint::new(100.0, 100.0), CGSize::new(824.0, 824.0));
        let path = unsafe { CGPath::with_rounded_rect(r, 186.0, 186.0, std::ptr::null()) };
        CGContext::save_g_state(Some(&c));
        CGContext::set_shadow_with_color(
            Some(&c),
            CGSize::new(0.0, -10.0 * S),
            24.0 * S,
            Some(&NSColor::colorWithWhite_alpha(0.0, 0.3).CGColor()),
        );
        CGContext::add_path(Some(&c), Some(&path));
        CGContext::set_fill_color_with_color(Some(&c), Some(&hex_color("E5B437").CGColor()));
        CGContext::fill_path(Some(&c));
        CGContext::restore_g_state(Some(&c));
        CGContext::add_path(Some(&c), Some(&path));
        CGContext::clip(Some(&c));
        let colors = objc2_core_foundation::CFArray::from_objects(&[
            &*hex_color("F3CB57").CGColor(),
            &*hex_color("DDA526").CGColor(),
        ]);
        if let Some(g) = unsafe { CGGradient::with_colors(None, Some(colors.as_opaque()), std::ptr::null()) } {
            CGContext::draw_linear_gradient(
                Some(&c),
                Some(&g),
                CGPoint::new(0.0, 924.0),
                CGPoint::new(0.0, 100.0),
                CGGradientDrawingOptions(0),
            );
        }
        if s.animal == Animal::Picture {
            if let Some(i) = Sticker::image(s) {
                let inset = CGRect::new(
                    CGPoint::new(r.origin.x + 110.0, r.origin.y + 110.0),
                    CGSize::new(r.size.width - 220.0, r.size.height - 220.0),
                );
                CGContext::draw_image(Some(&c), inset, Some(&i));
            }
        } else {
            let side: f64 = if s.animal == Animal::Bunny { 132.0 } else { 95.0 };
            if let Some(i) = Self::image_tweak(
                s,
                Act::Sit,
                0.0,
                -1.85,
                824.0 * S / side,
                CGRect::new(
                    CGPoint::new(120.0 - side / 2.0, 58.0 + 22.0),
                    CGSize::new(side, side),
                ),
                0.0,
                false,
                Some(&|p: &mut Pose| {
                    p.headRoll = 0.1;
                    p.headPitch = 0.3;
                    p.tailSide = 0.0;
                    p.tailUp = 0.0;
                    p.eyeOpen = 1.0;
                    p.earBack = 0.0;
                }),
            ) {
                CGContext::draw_image(Some(&c), r, Some(&i));
            }
        }
        CGBitmapContextCreateImage(Some(&c))
    }

    /// Debug picture of one built-in character.
    pub fn char(id: &str, path: &str) {
        let Some(s) = builtins().iter().find(|s| s.id == id) else {
            println!("no such character: {}", id);
            return;
        };
        let Some(i) = Self::image(
            s,
            Act::Idle,
            0.3,
            -2.3,
            2.0,
            CGRect::new(CGPoint::new(20.0, 4.0), CGSize::new(200.0, 212.0)),
            1.0,
            false,
        ) else {
            println!("render failed for {}", id);
            return;
        };
        Self::png(&i, path);
        println!("wrote {}", path);
    }

    /// A character seen from four angles.
    pub fn views(id: &str, path: &str) {
        let Some(s) = builtins().iter().find(|s| s.id == id) else {
            println!("no such character: {}", id);
            return;
        };
        let cw = 240usize;
        let ch = 220usize;
        let cols = 4usize;
        let Some(c) = bitmap(cw * cols, ch) else {
            return;
        };
        CGContext::set_fill_color_with_color(Some(&c), Some(&hex_color("E8E8E8").CGColor()));
        CGContext::fill_rect(
            Some(&c),
            CGRect::new(CGPoint::new(0.0, 0.0), CGSize::new((cw * cols) as f64, ch as f64)),
        );
        let views: [(Act, f32, f32); 4] = [
            (Act::Idle, 0.3, -2.3),
            (Act::Sit, 0.5, -1.2),
            (Act::Walk, 0.2, 3.0),
            (Act::Idle, 0.3, -0.2),
        ];
        for (k, v) in views.iter().enumerate() {
            if let Some(i) = Self::image(s, v.0, v.1, v.2, 1.0, Self::crop_full(), 1.0, false) {
                CGContext::draw_image(
                    Some(&c),
                    CGRect::new(
                        CGPoint::new((k * cw) as f64, 0.0),
                        CGSize::new(cw as f64, ch as f64),
                    ),
                    Some(&i),
                );
            }
        }
        if let Some(i) = CGBitmapContextCreateImage(Some(&c)) {
            Self::png(&i, path);
        }
        println!("wrote {}", path);
    }

    /// The gallery thumbnail of one character.
    pub fn thumb(id: &str, path: &str) {
        let Some(s) = builtins().iter().find(|s| s.id == id) else {
            println!("no such character: {}", id);
            return;
        };
        let Some(i) = Self::image(
            s,
            Act::Idle,
            0.0,
            -2.2,
            1.4,
            crate::checks::framingcheck::crop(s),
            1.0,
            false,
        ) else {
            println!("render failed");
            return;
        };
        Self::png(&i, path);
        println!("wrote {}", path);
    }

    /// Debug contact sheet of every built-in character.
    pub fn chars(path: &str) {
        let list: Vec<&Style> = builtins().iter().filter(|s| s.animal != Animal::Picture).collect();
        let cw = 240usize;
        let ch = 220usize;
        let cols = 4usize;
        let W = cw * cols;
        let H = ch * list.len();
        let Some(c) = bitmap(W, H) else {
            return;
        };
        CGContext::set_fill_color_with_color(Some(&c), Some(&hex_color("E8E8E8").CGColor()));
        CGContext::fill_rect(
            Some(&c),
            CGRect::new(CGPoint::new(0.0, 0.0), CGSize::new(W as f64, H as f64)),
        );
        let views: [(Act, f32, f32); 4] = [
            (Act::Idle, 0.3, -2.3),
            (Act::Sit, 0.5, -1.2),
            (Act::Walk, 0.2, 3.0),
            (Act::Idle, 0.3, -0.2),
        ];
        for (r, s) in list.iter().enumerate() {
            for (k, v) in views.iter().enumerate() {
                if let Some(i) = Self::image(s, v.0, v.1, v.2, 1.0, Self::crop_full(), 1.0, false) {
                    CGContext::draw_image(
                        Some(&c),
                        CGRect::new(
                            CGPoint::new((k * cw) as f64, (H - (r + 1) * ch) as f64),
                            CGSize::new(cw as f64, ch as f64),
                        ),
                        Some(&i),
                    );
                }
            }
        }
        if let Some(i) = CGBitmapContextCreateImage(Some(&c)) {
            Self::png(&i, path);
        }
    }

    /// Writes a PNG.
    pub fn png(i: &CGImage, path: &str) {
        let rep = NSBitmapImageRep::initWithCGImage(NSBitmapImageRep::alloc(), i);
        let props = NSDictionary::new();
        if let Some(data) =
            unsafe { rep.representationUsingType_properties(NSBitmapImageFileType::PNG, &props) }
        {
            data.writeToFile_atomically(&NSString::from_str(path), true);
        }
    }

    /// Debug sheet of the first character's actions.
    pub fn sheet(path: &str) {
        let acts: [(Act, [f32; 4]); 16] = [
            (Act::Idle, [0.0, 0.6, 1.2, 1.7]),
            (Act::Walk, [0.0, 0.15, 0.3, 0.45]),
            (Act::Run, [0.0, 0.1, 0.2, 0.3]),
            (Act::Sit, [0.0, 0.8, 1.6, 2.4]),
            (Act::Loading, [0.0, 0.4, 0.9, 1.3]),
            (Act::Sleep, [0.6, 1.5, 2.4, 3.3]),
            (Act::LeftPaw, [0.03, 0.12, 0.2, 0.4]),
            (Act::RightPaw, [0.03, 0.12, 0.2, 0.4]),
            (Act::BothPaws, [0.03, 0.12, 0.2, 0.4]),
            (Act::Fall, [0.2, 0.5, 1.4, 2.4]),
            (Act::Purr, [0.2, 0.7, 1.0, 1.5]),
            (Act::Stretch, [0.1, 0.3, 0.6, 1.0]),
            (Act::Meow, [0.08, 0.3, 0.6, 1.0]),
            (Act::Roll, [0.0, 0.3, 0.7, 1.0]),
            (Act::Drag, [0.0, 0.2, 0.4, 0.6]),
            (Act::Wake, [0.05, 0.3, 0.5, 0.8]),
        ];
        let cw = 200usize;
        let chh = 184usize;
        let W = cw * 8;
        let H = chh * 13;
        let Some(c) = bitmap(W, H) else {
            return;
        };
        CGContext::set_fill_color_with_color(Some(&c), Some(&hex_color("E8E8E8").CGColor()));
        CGContext::fill_rect(
            Some(&c),
            CGRect::new(CGPoint::new(0.0, 0.0), CGSize::new(W as f64, H as f64)),
        );
        let put = |i: Option<CFRetained<CGImage>>, col: usize, row: usize| {
            if let Some(i) = i {
                CGContext::draw_image(
                    Some(&c),
                    CGRect::new(
                        CGPoint::new((col * cw) as f64, (H - (row + 1) * chh) as f64),
                        CGSize::new(cw as f64, chh as f64),
                    ),
                    Some(&i),
                );
            }
        };
        let b = builtins();
        for (n, a) in acts.iter().enumerate() {
            for (k, t) in a.1.iter().enumerate() {
                put(
                    Self::image(&b[0], a.0, *t, -2.3, 1.0, Self::crop_full(), 1.0, false),
                    (n % 2) * 4 + k,
                    n / 2,
                );
            }
        }
        for k in 0..8 {
            put(
                Self::image(
                    &b[0],
                    Act::Walk,
                    0.2,
                    k as f32 * std::f32::consts::PI / 4.0,
                    1.0,
                    Self::crop_full(),
                    1.0,
                    false,
                ),
                k,
                8,
            );
        }
        for k in 0..8 {
            put(
                Self::image(
                    &b[1],
                    Act::Walk,
                    0.2,
                    k as f32 * std::f32::consts::PI / 4.0,
                    1.0,
                    Self::crop_full(),
                    1.0,
                    false,
                ),
                k,
                9,
            );
        }
        for (k, s) in b.iter().enumerate() {
            put(
                Self::image(
                    s,
                    if k < 8 { Act::Idle } else { Act::Sit },
                    0.0,
                    -2.3,
                    1.0,
                    Self::crop_full(),
                    1.0,
                    false,
                ),
                k % 8,
                10 + k / 8,
            );
        }
        for k in 0..4 {
            if k + 6 < b.len() {
                put(
                    Self::image(&b[k + 6], Act::Walk, 0.2, -0.6, 1.0, Self::crop_full(), 1.0, false),
                    4 + k,
                    11,
                );
            }
        }
        for k in 0..8 {
            let idx = if k + 2 > 10 { k } else { k + 2 };
            if idx < b.len() {
                let act = [Act::Sit, Act::Sleep, Act::Meow, Act::Run][k % 4];
                let t = if k % 4 == 2 { 0.3 } else { 1.5 };
                put(
                    Self::image(&b[idx], act, t, -2.3, 1.0, Self::crop_full(), 1.0, k == 7),
                    k,
                    12,
                );
            }
        }
        if let Some(i) = CGBitmapContextCreateImage(Some(&c)) {
            Self::png(&i, path);
        }
    }
}

/// "Picture" characters: an emoji or the user's own image with a sticker edge.
pub enum Sticker {}

struct StickerCache {
    cache: HashMap<String, CFRetained<CGImage>>,
    order: Vec<String>,
}

static STICKER: Mutex<Option<StickerCache>> = Mutex::new(None);

impl Sticker {
    /// The sticker picture for a picture character.
    pub fn image(s: &Style) -> Option<CFRetained<CGImage>> {
        Self::image_pose(s, Act::Idle, 0.0, 0.0)
    }

    /// The sticker picture for the current action, including one sprite-sheet cell.
    pub fn image_pose(s: &Style, act: Act, heading: f32, time: f32) -> Option<CFRetained<CGImage>> {
        let cell = s
            .sheet_map
            .as_ref()
            .map(|m| m.cell(act, heading, time))
            .unwrap_or([0, 0]);
        let key = format!(
            "{}|{}|{}|{}|{}|{}",
            s.emoji,
            s.image_file.clone().unwrap_or_default(),
            s.outline,
            s.outline_width,
            cell[0],
            cell[1]
        );
        {
            let mut guard = STICKER.lock().unwrap_or_else(|e| e.into_inner());
            if guard.is_none() {
                *guard = Some(StickerCache {
                    cache: HashMap::new(),
                    order: Vec::new(),
                });
            }
            if let Some(i) = guard.as_ref().unwrap().cache.get(&key) {
                return Some(i.clone());
            }
        }
        let N = 360usize;
        let make = || bitmap(N, N);
        let base = make()?;
        let boxr = CGRect::new(CGPoint::new(30.0, 30.0), CGSize::new(300.0, 300.0));
        CGContext::set_interpolation_quality(Some(&base), CGInterpolationQuality::High);
        let mut drew_image = false;
        if let Some(f) = &s.image_file {
            let path = Store::folder().join(f);
            if let Some(n) = NSImage::initWithContentsOfFile(
                NSImage::alloc(),
                &NSString::from_str(&path.to_string_lossy()),
            ) {
                let mut rect = CGRect::new(CGPoint::new(0.0, 0.0), CGSize::new(0.0, 0.0));
                if let Some(g) = unsafe { n.CGImageForProposedRect_context_hints(&mut rect, None, None) }
                {
                    let cut = if let Some(map) = &s.sheet_map {
                        let gw = CGImage::width(Some(&g)) as f64;
                        let gh = CGImage::height(Some(&g)) as f64;
                        let cols = map.cols.max(1) as f64;
                        let rows = map.rows.max(1) as f64;
                        let cw = (gw / cols).max(1.0);
                        let ch = (gh / rows).max(1.0);
                        let crop = CGRect::new(
                            CGPoint::new(cell[0] as f64 * cw, cell[1] as f64 * ch),
                            CGSize::new(cw, ch),
                        );
                        CGImage::with_image_in_rect(Some(&g), crop)
                    } else {
                        None
                    };
                    let drawn = cut.as_deref().unwrap_or(&g);
                    let gw = CGImage::width(Some(drawn)) as f64;
                    let gh = CGImage::height(Some(drawn)) as f64;
                    let k = (boxr.size.width / gw).min(boxr.size.height / gh);
                    let w = gw * k;
                    let h = gh * k;
                    CGContext::draw_image(
                        Some(&base),
                        CGRect::new(CGPoint::new(180.0 - w / 2.0, 30.0), CGSize::new(w, h)),
                        Some(drawn),
                    );
                    drew_image = true;
                }
            }
        }
        if !drew_image {
            let gc = NSGraphicsContext::graphicsContextWithCGContext_flipped(&base, false);
            NSGraphicsContext::setCurrentContext(Some(&gc));
            let emoji = if s.emoji.is_empty() { "🐾" } else { s.emoji.as_str() };
            let font = NSFont::systemFontOfSize(230.0);
            let attrs = unsafe {
                NSDictionary::from_retained_objects(
                    &[NSFontAttributeName],
                    &[Retained::cast_unchecked::<AnyObject>(font.retain())],
                )
            };
            let a = unsafe {
                NSAttributedString::new_with_attributes(&NSString::from_str(emoji), &attrs)
            };
            let z = a.size();
            a.drawAtPoint(CGPoint::new(180.0 - z.width / 2.0, 180.0 - z.height / 2.0));
            NSGraphicsContext::setCurrentContext(None);
        }
        let art = CGBitmapContextCreateImage(Some(&base))?;
        let mask = make()?;
        CGContext::draw_image(
            Some(&mask),
            CGRect::new(CGPoint::new(0.0, 0.0), CGSize::new(N as f64, N as f64)),
            Some(&art),
        );
        CGContext::set_blend_mode(Some(&mask), CGBlendMode::SourceIn);
        CGContext::set_fill_color_with_color(Some(&mask), Some(&hex_color(&s.outline).CGColor()));
        CGContext::fill_rect(
            Some(&mask),
            CGRect::new(CGPoint::new(0.0, 0.0), CGSize::new(N as f64, N as f64)),
        );
        let out = make()?;
        if let Some(m) = CGBitmapContextCreateImage(Some(&mask)) {
            for i in 0..32 {
                let g = i as f64 / 32.0 * 2.0 * std::f64::consts::PI;
                let r = 10.0 * s.outline_width as f64;
                CGContext::draw_image(
                    Some(&out),
                    CGRect::new(
                        CGPoint::new(cos(g as f32) as f64 * r, sin(g as f32) as f64 * r),
                        CGSize::new(N as f64, N as f64),
                    ),
                    Some(&m),
                );
            }
        }
        CGContext::draw_image(
            Some(&out),
            CGRect::new(CGPoint::new(0.0, 0.0), CGSize::new(N as f64, N as f64)),
            Some(&art),
        );
        let r = CGBitmapContextCreateImage(Some(&out))?;
        let mut guard = STICKER.lock().unwrap_or_else(|e| e.into_inner());
        let cache = guard.as_mut().unwrap();
        if !cache.cache.contains_key(&key) {
            cache.order.push(key.clone());
            if cache.order.len() > 64 {
                let old = cache.order.remove(0);
                cache.cache.remove(&old);
            }
        }
        cache.cache.insert(key, r.clone());
        Some(r)
    }
}

/// The folder the user's pictures and lock file live in.
pub enum Store {}

impl Store {
    /// The application support folder, or `CATCURSOR_DIR` when that is set.
    pub fn folder() -> PathBuf {
        crate::model::store_folder()
    }
}
