//! Hand-drawn extras around the character: speech bubble, Zzz, hearts, stars,
//! dust, dizzy puddle, tap marks, and the bone rig overlay.
//!
//! Ported from `Sources/Effects.swift`.

use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2_app_kit::{
    NSColor, NSFont, NSFontAttributeName, NSFontWeightBlack, NSForegroundColorAttributeName,
    NSGraphicsContext, NSStrokeColorAttributeName, NSStrokeWidthAttributeName,
    NSAttributedStringNSStringDrawing, NSStringDrawing,
};
use objc2::Message;
use objc2_core_foundation::{CGPoint, CGRect, CGSize};
use objc2_core_graphics::{
    CGContext, CGLineCap, CGLineJoin, CGMutablePath, CGPath,
};
use objc2_foundation::{NSAttributedString, NSDictionary, NSNumber, NSString};

use crate::math::*;
use crate::palette::Palette;
use crate::pose::{Act, Animator};
use crate::rig::{canvasH, canvasW, RigFrame};
use crate::style::Style;

/// Whether the current action draws extras around the character.
pub fn active(a: &Animator) -> bool {
    matches!(
        a.act,
        Act::LeftPaw
            | Act::RightPaw
            | Act::BothPaws
            | Act::Sleep
            | Act::Meow
            | Act::Purr
            | Act::Fall
            | Act::Dig
            | Act::ShakeGently
            | Act::ShakeHard
            | Act::ScrollStretch
    )
}

fn hex_color(h: &str) -> Retained<NSColor> {
    let v = crate::rig::hex_rgba(h);
    NSColor::colorWithSRGBRed_green_blue_alpha(v.x as f64, v.y as f64, v.z as f64, v.w as f64)
}

fn white_alpha(alpha: f64) -> Retained<NSColor> {
    NSColor::colorWithWhite_alpha(1.0, alpha)
}

/// Draws the extras for the current action, and the bones when asked.
pub fn draw(c: &CGContext, a: &Animator, f: &RigFrame, s: &Style, bones: bool) {
    let t = a.t as f64;
    let T = a.time as f64;
    let head = CGPoint::new(f.head.x as f64, f.head.y as f64);
    let top = f.earTop.y as f64;
    let accent = hex_color(&s.accent);
    let white = hex_color("FAFAF7");
    CGContext::set_line_cap(Some(c), CGLineCap::Round);
    CGContext::set_line_join(Some(c), CGLineJoin::Round);

    match a.act {
        Act::LeftPaw | Act::RightPaw | Act::BothPaws => {
            let k = (t - 0.09) / 0.3;
            if k > 0.0 && k < 1.0 {
                let p = CGPoint::new(f.paw.x as f64, f.paw.y as f64);
                let dir = a.heading as f64;
                let base = (sin(dir as f32) as f64 * 0.42).atan2(cos(dir as f32) as f64);
                for i in -2..=2 {
                    let g = base + i as f64 * 0.5;
                    let r0 = 9.0 + 7.0 * k;
                    let r1 = r0 + 7.0 * (1.0 - k * 0.6);
                    let u = CGPoint::new(cos(g as f32) as f64, sin(g as f32) as f64 * 0.75);
                    let halo = white.colorWithAlphaComponent(0.8 * (1.0 - k));
                    line(
                        c,
                        &[
                            CGPoint::new(p.x + u.x * r0, p.y + u.y * r0),
                            CGPoint::new(p.x + u.x * r1, p.y + u.y * r1),
                        ],
                        &NSColor::colorWithWhite_alpha(0.1, 1.0 - k),
                        1.7,
                        Some(&halo),
                    );
                }
            }
        }
        Act::Sleep if t > 1.2 => {
            for i in 0..3 {
                let k = ((t - 1.2) / 2.7 + i as f64 / 3.0).rem_euclid(1.0);
                text(
                    c,
                    "Z",
                    CGPoint::new(
                        head.x + 12.0 + 17.0 * k + sin((k * 7.0) as f32) as f64 * 2.0,
                        top + 2.0 + 36.0 * k,
                    ),
                    9.0 + 9.0 * k,
                    &NSColor::colorWithWhite_alpha(0.15, (k * 6.0).min(1.0) * (1.0 - k)),
                    Some(&white),
                    0.15,
                );
            }
        }
        Act::Meow => {
            let pop = (t / 0.13).min(1.0);
            let out = ((t - 0.88) / 0.22).max(0.0);
            let k = (if pop < 1.0 { pop * 1.12 } else { 1.0 }) * (1.0 - out * 0.35);
            let size = (0.62 + 0.5 * a.loudness as f64) * k;
            let alpha = 1.0 - out;
            if size > 0.05 {
                CGContext::save_g_state(Some(c));
                CGContext::set_alpha(Some(c), alpha);
                let left: f64 = if cos(a.heading) > 0.2 { 1.0 } else { -1.0 };
                let font = bubbleFont(23.0);
                let word = NSString::from_str(&s.word);
                let attrs = font_attrs(&font, None);
                let measured = unsafe { word.sizeWithAttributes(Some(&attrs)) };
                let w = (measured.width + 28.0).max(60.0);
                let half = w / 2.0 * size;
                let cx = (head.x + left * 26.0).clamp(half + 4.0, canvasW as f64 - half - 4.0);
                let cy = (top + 24.0).min(canvasH as f64 - 21.0);
                CGContext::translate_ctm(Some(c), cx, cy);
                CGContext::scale_ctm(Some(c), size, size);
                for (x, y, r) in [(-left * 14.0, -24.0, 4.2), (-left * 18.0, -32.0, 2.6)] {
                    oval(
                        c,
                        CGRect::new(
                            CGPoint::new(x - r, y - r * 0.85),
                            CGSize::new(2.0 * r, 1.7 * r),
                        ),
                        2.0,
                    );
                }
                let wob = sin((t * 18.0) as f32) as f64 * 0.02;
                CGContext::rotate_ctm(Some(c), wob + 0.02);
                oval(
                    c,
                    CGRect::new(CGPoint::new(-w / 2.0, -17.0), CGSize::new(w, 34.0)),
                    3.0,
                );
                text(
                    c,
                    &s.word,
                    CGPoint::new(0.0, 0.0),
                    23.0,
                    &NSColor::colorWithWhite_alpha(0.04, 1.0),
                    None,
                    0.03,
                );
                CGContext::restore_g_state(Some(c));
            }
        }
        Act::Purr => {
            for i in 0..4 {
                let k = t / 1.5 - i as f64 * 0.16;
                if k <= 0.0 || k >= 1.0 {
                    continue;
                }
                let side: f64 = if i % 2 == 0 { 1.0 } else { -1.0 };
                heart(
                    c,
                    CGPoint::new(
                        head.x + side * (17.0 + i as f64 * 4.0) + sin((k * 8.0) as f32) as f64 * 2.0,
                        top - 8.0 + 34.0 * k,
                    ),
                    5.5 + (i % 3) as f64 * 1.6,
                    &accent.colorWithAlphaComponent(1.0 - k * k),
                    &white.colorWithAlphaComponent(1.0 - k * k),
                );
            }
            let v = sin((t * 45.0) as f32) as f64;
            for side in [-1.0, 1.0] {
                for (i, r) in [46.0, 51.0].into_iter().enumerate() {
                    let q = CGMutablePath::new();
                    let x = 120.0 + side * (r + v);
                    unsafe {
                        CGMutablePath::move_to_point(Some(&q), std::ptr::null(), x, 82.0);
                        CGMutablePath::add_quad_curve_to_point(
                            Some(&q),
                            std::ptr::null(),
                            x + side * 5.0,
                            93.0,
                            x,
                            104.0,
                        );
                    }
                    CGContext::add_path(Some(c), Some(&q));
                    let col = NSColor::colorWithWhite_alpha(0.45, if i == 0 { 0.75 } else { 0.35 });
                    CGContext::set_stroke_color_with_color(Some(c), Some(&col.CGColor()));
                    CGContext::set_line_width(Some(c), 1.6);
                    CGContext::stroke_path(Some(c));
                }
            }
        }
        Act::Fall if t > 0.8 => {
            let fade = ((t - 0.8) * 5.0).min(1.0) * ((2.6 - t) * 4.0).clamp(0.0, 1.0);
            for i in 0..5 {
                let g = i as f64 / 5.0 * 2.0 * std::f64::consts::PI + t * 4.0;
                star(
                    c,
                    CGPoint::new(
                        head.x + cos(g as f32) as f64 * 23.0,
                        head.y + 27.0 + sin(g as f32) as f64 * 7.0,
                    ),
                    4.2 + sin(g as f32) as f64 * -1.0,
                    &accent.colorWithAlphaComponent(fade),
                    &white.colorWithAlphaComponent(fade),
                );
            }
        }
        Act::Dig => {
            let p = CGPoint::new(f.paw.x as f64, f.paw.y as f64);
            let dir: f64 = if a.wallScratch {
                if cos(a.heading) >= 0.0 { 1.0 } else { -1.0 }
            } else if cos(a.heading) >= 0.0 {
                -1.0
            } else {
                1.0
            };
            for i in 0..5 {
                let k = (T * 1.9 + i as f64 * 0.21).rem_euclid(1.0);
                let r = 3.2 + 5.2 * k;
                let ox = if a.wallScratch {
                    p.x + dir * (4.0 + 10.0 * k) + sin((k * 9.0 + i as f64) as f32) as f64 * 3.0
                } else {
                    p.x + dir * (6.0 + 24.0 * k) + sin((k * 9.0 + i as f64) as f32) as f64 * 4.0
                };
                let oy = if a.wallScratch {
                    p.y + 16.0 + 28.0 * k
                } else {
                    p.y + 3.0 + 22.0 * k - 10.0 * k * k
                };
                let col = hex_color("C8B69E").colorWithAlphaComponent((1.0 - k) * 0.85);
                CGContext::set_fill_color_with_color(Some(c), Some(&col.CGColor()));
                CGContext::fill_ellipse_in_rect(
                    Some(c),
                    CGRect::new(CGPoint::new(ox - r, oy - r), CGSize::new(2.0 * r, 2.0 * r)),
                );
                CGContext::set_stroke_color_with_color(
                    Some(c),
                    Some(&white.colorWithAlphaComponent((1.0 - k) * 0.6).CGColor()),
                );
                CGContext::set_line_width(Some(c), 1.0);
                CGContext::stroke_ellipse_in_rect(
                    Some(c),
                    CGRect::new(CGPoint::new(ox - r, oy - r), CGSize::new(2.0 * r, 2.0 * r)),
                );
            }
        }
        Act::ShakeGently => {
            let v = sin((T * 18.0) as f32) as f64 * 2.0;
            for side in [-1.0, 1.0] {
                let q = CGMutablePath::new();
                let x = head.x + side * (28.0 + v.abs());
                unsafe {
                    CGMutablePath::move_to_point(Some(&q), std::ptr::null(), x, head.y - 8.0);
                    CGMutablePath::add_quad_curve_to_point(
                        Some(&q),
                        std::ptr::null(),
                        x + side * 6.0,
                        head.y + 2.0,
                        x,
                        head.y + 12.0,
                    );
                }
                CGContext::add_path(Some(c), Some(&q));
                CGContext::set_stroke_color_with_color(
                    Some(c),
                    Some(&accent.colorWithAlphaComponent(0.75).CGColor()),
                );
                CGContext::set_line_width(Some(c), 1.8);
                CGContext::stroke_path(Some(c));
            }
        }
        Act::ShakeHard => {
            let puddleK = ((t - 0.35) / 0.4).clamp(0.0, 1.0) * ((2.4 - t) * 3.0).clamp(0.0, 1.0);
            if puddleK > 0.02 {
                let pr = CGRect::new(
                    CGPoint::new(120.0 - 44.0 * puddleK, 46.0 - 9.0 * puddleK),
                    CGSize::new(88.0 * puddleK, 18.0 * puddleK),
                );
                CGContext::set_fill_color_with_color(
                    Some(c),
                    Some(&hex_color("7BC6E8").colorWithAlphaComponent(0.32 * puddleK).CGColor()),
                );
                CGContext::fill_ellipse_in_rect(Some(c), pr);
                CGContext::set_stroke_color_with_color(
                    Some(c),
                    Some(&hex_color("4FA6D4").colorWithAlphaComponent(0.55 * puddleK).CGColor()),
                );
                CGContext::set_line_width(Some(c), 1.4);
                CGContext::stroke_ellipse_in_rect(Some(c), pr);
            }
            let fade = (t * 4.0).min(1.0) * ((2.4 - t) * 3.5).clamp(0.0, 1.0);
            for i in 0..4 {
                let g = i as f64 / 4.0 * 2.0 * std::f64::consts::PI + T * 5.2;
                star(
                    c,
                    CGPoint::new(
                        head.x + cos(g as f32) as f64 * 25.0,
                        top + 12.0 + sin(g as f32) as f64 * 7.0,
                    ),
                    4.0,
                    &accent.colorWithAlphaComponent(fade),
                    &white.colorWithAlphaComponent(fade),
                );
            }
        }
        Act::ScrollStretch => {
            let w = sin((T * 5.0) as f32).abs() as f64;
            for side in [-1.0, 1.0] {
                let x = 120.0 + side * (42.0 + w * 10.0);
                let col = NSColor::colorWithWhite_alpha(0.25, 0.55 * w);
                let halo = white.colorWithAlphaComponent(0.5 * w);
                line(
                    c,
                    &[CGPoint::new(x, 74.0), CGPoint::new(x + side * 12.0, 74.0)],
                    &col,
                    1.6,
                    Some(&halo),
                );
                line(
                    c,
                    &[CGPoint::new(x, 92.0), CGPoint::new(x + side * 15.0, 92.0)],
                    &col,
                    1.6,
                    Some(&halo),
                );
            }
        }
        _ => {}
    }

    if bones {
        let spineRed = hex_color(Palette::Semantic::spine);
        let limbBlue = hex_color(Palette::Semantic::limb);
        let tipYellow = hex_color(Palette::Semantic::tip);

        for (i, b) in f.bones.iter().enumerate() {
            let pts: Vec<CGPoint> = b.iter().map(|p| CGPoint::new(p.x as f64, p.y as f64)).collect();
            if pts.is_empty() {
                continue;
            }
            let chainColor = if i == 5 {
                &spineRed
            } else if i >= 6 {
                &tipYellow
            } else {
                &limbBlue
            };

            CGContext::save_g_state(Some(c));
            let dash = [3.8, 2.4];
            unsafe {
                CGContext::set_line_dash(Some(c), 0.0, dash.as_ptr(), 2);
            }
            line(c, &pts, chainColor, 1.5, Some(&white_alpha(0.55)));
            CGContext::restore_g_state(Some(c));

            for (j, p) in pts.iter().enumerate() {
                let isTip = j == pts.len() - 1 && (i <= 4 || i >= 6);
                let jointColor = if isTip {
                    &tipYellow
                } else if i == 5 {
                    &spineRed
                } else if i >= 6 {
                    &tipYellow
                } else {
                    &limbBlue
                };
                let r: f64 = if isTip {
                    2.5
                } else if i == 5 {
                    2.6
                } else {
                    2.2
                };
                CGContext::set_fill_color_with_color(Some(c), Some(&jointColor.CGColor()));
                CGContext::fill_ellipse_in_rect(
                    Some(c),
                    CGRect::new(CGPoint::new(p.x - r, p.y - r), CGSize::new(2.0 * r, 2.0 * r)),
                );
                CGContext::set_stroke_color_with_color(Some(c), Some(&NSColor::whiteColor().CGColor()));
                CGContext::set_line_width(Some(c), 0.9);
                CGContext::stroke_ellipse_in_rect(
                    Some(c),
                    CGRect::new(CGPoint::new(p.x - r, p.y - r), CGSize::new(2.0 * r, 2.0 * r)),
                );
            }
        }
    }
}

fn line(c: &CGContext, p: &[CGPoint], col: &NSColor, w: f64, halo: Option<&NSColor>) {
    if let Some(halo) = halo {
        unsafe {
            CGContext::add_lines(Some(c), p.as_ptr(), p.len());
        }
        CGContext::set_line_width(Some(c), w + 2.2);
        CGContext::set_stroke_color_with_color(Some(c), Some(&halo.CGColor()));
        CGContext::stroke_path(Some(c));
    }
    unsafe {
        CGContext::add_lines(Some(c), p.as_ptr(), p.len());
    }
    CGContext::set_line_width(Some(c), w);
    CGContext::set_stroke_color_with_color(Some(c), Some(&col.CGColor()));
    CGContext::stroke_path(Some(c));
}

fn oval(c: &CGContext, r: CGRect, w: f64) {
    CGContext::set_fill_color_with_color(Some(c), Some(&NSColor::whiteColor().CGColor()));
    CGContext::fill_ellipse_in_rect(Some(c), r);
    CGContext::set_stroke_color_with_color(
        Some(c),
        Some(&NSColor::colorWithWhite_alpha(0.04, 1.0).CGColor()),
    );
    CGContext::set_line_width(Some(c), w);
    CGContext::stroke_ellipse_in_rect(Some(c), r);
    if r.size.width > 30.0 {
        CGContext::set_line_width(Some(c), w * 0.55);
        let inset = CGRect::new(
            CGPoint::new(r.origin.x + 0.6 + 1.1, r.origin.y - 1.0 - 0.8),
            CGSize::new(r.size.width - 1.2, r.size.height + 2.0),
        );
        CGContext::stroke_ellipse_in_rect(Some(c), inset);
    }
}

/// The font the speech bubble is drawn with.
pub fn bubbleFont(s: f64) -> Retained<NSFont> {
    NSFont::fontWithName_size(&NSString::from_str("ChalkboardSE-Bold"), s).unwrap_or_else(|| unsafe {
        NSFont::systemFontOfSize_weight(s, NSFontWeightBlack)
    })
}

fn font_attrs(
    font: &NSFont,
    color: Option<&NSColor>,
) -> Retained<NSDictionary<objc2_foundation::NSAttributedStringKey, AnyObject>> {
    unsafe {
        if let Some(color) = color {
            NSDictionary::from_retained_objects(
                &[NSFontAttributeName, NSForegroundColorAttributeName],
                &[
                    Retained::cast_unchecked::<AnyObject>(font.retain()),
                    Retained::cast_unchecked::<AnyObject>(color.retain()),
                ],
            )
        } else {
            NSDictionary::from_retained_objects(
                &[NSFontAttributeName],
                &[Retained::cast_unchecked::<AnyObject>(font.retain())],
            )
        }
    }
}

fn text(c: &CGContext, s: &str, at: CGPoint, size: f64, color: &NSColor, halo: Option<&NSColor>, tilt: f64) {
    let font = bubbleFont(size);
    CGContext::save_g_state(Some(c));
    CGContext::translate_ctm(Some(c), at.x, at.y);
    CGContext::rotate_ctm(Some(c), tilt);
    let old = NSGraphicsContext::currentContext();
    let gc = NSGraphicsContext::graphicsContextWithCGContext_flipped(c, false);
    NSGraphicsContext::setCurrentContext(Some(&gc));
    let attrs = font_attrs(&font, Some(color));
    let a = unsafe { NSAttributedString::new_with_attributes(&NSString::from_str(s), &attrs) };
    let z = a.size();
    let draw_at = CGPoint::new(-z.width / 2.0, -z.height / 2.0);
    if let Some(halo) = halo {
        let stroke = halo.colorWithAlphaComponent(color.alphaComponent() * 0.9);
        let width = NSNumber::numberWithDouble(22.0);
        let halo_attrs = unsafe {
            NSDictionary::from_retained_objects(
                &[
                    NSFontAttributeName,
                    NSStrokeColorAttributeName,
                    NSStrokeWidthAttributeName,
                ],
                &[
                    Retained::cast_unchecked::<AnyObject>(font.retain()),
                    Retained::cast_unchecked::<AnyObject>(stroke.retain()),
                    Retained::cast_unchecked::<AnyObject>(width.retain()),
                ],
            )
        };
        let ha = unsafe { NSAttributedString::new_with_attributes(&NSString::from_str(s), &halo_attrs) };
        ha.drawAtPoint(draw_at);
    }
    a.drawAtPoint(draw_at);
    NSGraphicsContext::setCurrentContext(old.as_deref());
    CGContext::restore_g_state(Some(c));
}

fn shape(c: &CGContext, p: &CGPath, col: &NSColor, halo: &NSColor) {
    CGContext::add_path(Some(c), Some(p));
    CGContext::set_stroke_color_with_color(Some(c), Some(&halo.CGColor()));
    CGContext::set_line_width(Some(c), 2.4);
    CGContext::stroke_path(Some(c));
    CGContext::add_path(Some(c), Some(p));
    CGContext::set_fill_color_with_color(Some(c), Some(&col.CGColor()));
    CGContext::fill_path(Some(c));
}

fn heart(c: &CGContext, o: CGPoint, r: f64, col: &NSColor, halo: &NSColor) {
    let p = CGMutablePath::new();
    let q = |x: f64, y: f64| CGPoint::new(o.x + x * r, o.y + y * r);
    let a = q(0.0, -0.9);
    unsafe {
        CGMutablePath::move_to_point(Some(&p), std::ptr::null(), a.x, a.y);
        let c1 = q(-1.5, 0.1);
        let c2 = q(-0.8, 1.25);
        let to = q(0.0, 0.5);
        CGMutablePath::add_curve_to_point(Some(&p), std::ptr::null(), c1.x, c1.y, c2.x, c2.y, to.x, to.y);
        let c1 = q(0.8, 1.25);
        let c2 = q(1.5, 0.1);
        let to = q(0.0, -0.9);
        CGMutablePath::add_curve_to_point(Some(&p), std::ptr::null(), c1.x, c1.y, c2.x, c2.y, to.x, to.y);
    }
    CGMutablePath::close_subpath(Some(&p));
    shape(c, &p, col, halo);
}

fn star(c: &CGContext, o: CGPoint, r: f64, col: &NSColor, halo: &NSColor) {
    let p = CGMutablePath::new();
    for i in 0..10 {
        let g = i as f64 / 10.0 * 2.0 * std::f64::consts::PI + std::f64::consts::FRAC_PI_2;
        let k = if i % 2 == 0 { r } else { r * 0.48 };
        let q = CGPoint::new(o.x + cos(g as f32) as f64 * k, o.y + sin(g as f32) as f64 * k);
        unsafe {
            if i == 0 {
                CGMutablePath::move_to_point(Some(&p), std::ptr::null(), q.x, q.y);
            } else {
                CGMutablePath::add_line_to_point(Some(&p), std::ptr::null(), q.x, q.y);
            }
        }
    }
    CGMutablePath::close_subpath(Some(&p));
    shape(c, &p, col, halo);
}
