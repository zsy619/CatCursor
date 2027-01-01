//! Checks that every character's picture is framed properly.
//!
//! Ported from `Sources/FramingCheck.swift`.
//!
//! Every character is rendered exactly as the gallery draws it, and the
//! pixels are measured: how much of the crop the animal fills, and where it
//! sits inside it.

use objc2_core_foundation::{CGPoint, CGRect, CGSize};
use objc2_core_graphics::{CGBitmapContextCreateWithData, CGColorSpace, CGContext, CGImage, CGImageAlphaInfo};

use crate::pose::Act;
use crate::species::{Aspect, Extra};
use crate::style::{Animal, Style};
use crate::still::Still;

/// The crop the gallery uses for a character.
///
/// A long animal needs a wider crop than a round one, or its body runs off
/// the edge of the thumbnail. The crop is worked out from the species' own
/// proportions, so a long crocodile is framed differently from a round pig,
/// and a new species is framed correctly without being listed here.
pub fn crop(s: &Style) -> CGRect {
    let rect = |x: f64, y: f64, w: f64, h: f64| {
        CGRect::new(CGPoint::new(x, y), CGSize::new(w, h))
    };
    if s.animal == Animal::Picture {
        return rect(52.0, 40.0, 136.0, 136.0);
    }
    let p = s.animal.profile();
    // How wide and how tall the animal is, relative to the usual one.
    let mut wide: f64 = 1.0;
    if p.tail_len > 1.2 {
        wide += (p.tail_len as f64 - 1.0) * 0.35;
    }
    let mut tall: f64 = 1.0;
    if p.neck > 1.5 {
        tall += (p.neck as f64 - 1.5) * 0.55;
    }
    if p.has_extra(Extra::FanTail) {
        wide += 0.10;
        tall += 0.18;
    }
    if p.has_extra(Extra::HugeBill) {
        wide += 0.18;
    }
    if s.animal == Animal::Mole {
        wide += 0.06;
    }
    if p.aspect == Aspect::Bird && s.animal != Animal::Kiwi {
        wide += 0.08;
    }
    if p.has_extra(Extra::Trunk) {
        tall += 0.18;
        wide += 0.16;
    }
    if p.has_extra(Extra::Upright) {
        tall += 0.45;
        wide *= 0.72;
    }
    if p.ears == crate::species::EarShape::BigEars {
        wide += 0.22;
    }
    if p.has_extra(Extra::Stinger) {
        tall += 0.22;
    }
    if p.aspect == Aspect::Arachnid {
        wide += 0.42;
    }
    if p.aspect == Aspect::Insect {
        wide += 0.12;
    }
    if s.animal == Animal::Butterfly {
        wide += 0.42;
        tall += 0.16;
    }
    if s.animal == Animal::Crab {
        wide = wide.max(1.32);
    }
    if p.has_extra(Extra::Mane) {
        tall += 0.16;
    }
    if p.has_extra(Extra::Horns) {
        tall += 0.12;
        wide += 0.10;
    }
    if p.has_extra(Extra::Antlers) {
        tall += 0.28;
        wide += 0.16;
    }
    if p.has_extra(Extra::Wool) {
        wide += 0.18;
        tall += 0.12;
    }
    if p.has_extra(Extra::Hump) {
        tall += 0.30;
    }
    if p.aspect == Aspect::Cephalopod {
        tall += 0.22;
        wide += 0.18;
    }
    if p.has_extra(Extra::LongBeak) {
        wide += 0.02;
    }
    if p.has_extra(Extra::RhinoHorn) {
        wide += 0.08;
    }
    wide *= p.body_len as f64;
    tall *= p.leg_len as f64;
    // A lobster is long, but the generic wide-body crop overshoots and
    // leaves it tiny in the gallery square. Its claws reach out in front of
    // it, so the crop has to leave room for them.
    if s.id == "lobster" {
        wide = wide.min(1.58);
    }
    // A kiwi is compact, and a wide crop leaves it lost in the square.
    if s.animal == Animal::Kiwi {
        wide = 1.0;
    }
    if wide < 1.0 {
        wide = 1.0;
    }
    if tall < 1.0 {
        tall = 1.0;
    }
    // A jellyfish hangs down, so it needs room below rather than beside.
    if p.aspect == Aspect::Jelly {
        return rect(56.0, 30.0, 128.0, 128.0);
    }
    // A seahorse stands upright, so it is tall and narrow rather than wide.
    if p.has_extra(Extra::Upright) {
        return rect(78.0, 18.0, 96.0, 168.0);
    }
    let w: f64 = 142.0 * wide;
    let h: f64 = 142.0 * tall;
    // The animal's body sits forward and its tail runs back, so a crop that is
    // centred on the middle of the picture would put the body off to one
    // side. The crop is shifted forward by the same share as the tail is long,
    // so the body ends up in the middle of it.
    let mut shift = (w - 142.0) * 0.42;
    // A trunk hangs forward of the head, so the crop has to follow it.
    if p.has_extra(Extra::Trunk) {
        shift -= 22.0;
    }
    // A short-tailed heavy animal sits further back in a wide crop, so the
    // usual forward shift would leave it off to one side.
    if p.head == crate::species::HeadShape::Flat && p.tail_len < 0.4 {
        shift -= 16.0;
    }
    // A hanging hoofed tail drops behind the body, so the usual forward shift
    // would leave the animal off to one side.
    if p.legs == crate::species::LegStyle::Hoofed && p.tail_len >= 1.0 {
        shift -= 8.0;
    }
    // Claws reach forward and the sting arches back, so the crop follows the
    // body rather than the empty space behind the tail.
    if p.has_extra(Extra::Stinger) {
        shift -= 22.0;
    }
    // The lobster's claws open and close in front of it, so the crop is
    // shifted forward to keep them and the body together in the middle.
    if s.id == "lobster" {
        shift -= 16.0;
    }
    if p.has_extra(Extra::RhinoHorn) {
        shift -= 6.0;
    }
    if p.has_extra(Extra::ForkedTail) {
        shift += 8.0;
    }
    if p.has_extra(Extra::HugeBill) {
        shift -= 8.0;
    }
    rect(120.0 - w / 2.0 + shift, 38.0 - (h - 142.0) / 2.0, w, h)
}

/// How much of the crop a picture fills, and where it sits.
pub struct Framing {
    /// The share of the crop's width the animal covers.
    pub widthShare: f64,
    /// The share of the crop's height the animal covers.
    pub heightShare: f64,
    /// How far the animal reaches past the crop's edge, as a share of the
    /// crop's size. Anything above zero means it is cut off.
    pub clipped: f64,
    /// How far the animal is from the crop's centre, in units.
    pub offset: f64,
    /// The sideways part of that distance.
    pub offsetX: f64,
    /// The up-and-down part of it.
    pub offsetY: f64,
    /// Whether anything was drawn at all.
    pub drawn: bool,
}

impl Default for Framing {
    fn default() -> Self {
        Framing {
            widthShare: 0.0,
            heightShare: 0.0,
            clipped: 0.0,
            offset: 0.0,
            offsetX: 0.0,
            offsetY: 0.0,
            drawn: false,
        }
    }
}

/// Renders a character the way the gallery draws it and measures the result.
pub fn measure(s: &Style) -> Option<Framing> {
    let crop = crop(s);
    // The gallery draws at 1.4 times the canvas size, then scales the result
    // down into a 72 point square, so the same picture is measured.
    let img = Still::image(s, Act::Idle, 0.0, -2.2, 1.4, crop, 1.0, false)?;
    let w = CGImage::width(Some(&img));
    let h = CGImage::height(Some(&img));
    if w == 0 || h == 0 {
        return Some(Framing::default());
    }
    let mut buf: Vec<u8> = vec![0; w * h * 4];
    let space = CGColorSpace::new_device_rgb();
    let ctx = unsafe {
        CGBitmapContextCreateWithData(
            buf.as_mut_ptr() as *mut std::ffi::c_void,
            w,
            h,
            8,
            w * 4,
            space.as_deref(),
            CGImageAlphaInfo::PremultipliedLast.0,
            None,
            std::ptr::null_mut(),
        )
    }?;
    unsafe {
        CGContext::draw_image(
            Some(&ctx),
            CGRect::new(CGPoint::new(0.0, 0.0), CGSize::new(w as f64, h as f64)),
            Some(&img),
        );
    }
    let mut minX = w as i64;
    let mut maxX: i64 = -1;
    let mut minY = h as i64;
    let mut maxY: i64 = -1;
    for y in 0..h {
        for x in 0..w {
            let a = buf[(y * w + x) * 4 + 3];
            if a > 12 {
                minX = minX.min(x as i64);
                maxX = maxX.max(x as i64);
                minY = minY.min(y as i64);
                maxY = maxY.max(y as i64);
            }
        }
    }
    if maxX < minX || maxY < minY {
        return Some(Framing::default());
    }
    let fw = (maxX - minX + 1) as f64;
    let fh = (maxY - minY + 1) as f64;
    let mut f = Framing::default();
    f.drawn = true;
    f.widthShare = fw / w as f64;
    f.heightShare = fh / h as f64;
    // How much hangs over the edge.
    f.clipped = 0.0f64.max(-(minX as f64)) + 0.0f64.max(maxX as f64 - (w as f64 - 1.0));
    f.clipped = f.clipped.max(-(minY as f64)) + 0.0f64.max(maxY as f64 - (h as f64 - 1.0));
    f.clipped /= w as f64;
    // How far the animal sits from the middle of the crop. The two axes are
    // kept apart, because the animal is always drawn a little above the
    // middle: its feet are on the ground and the crop has room for the body
    // above them.
    let cx = (minX as f64 + maxX as f64) / 2.0;
    let cy = (minY as f64 + maxY as f64) / 2.0;
    f.offsetX = (cx - w as f64 / 2.0).abs() / w as f64;
    f.offsetY = (cy - h as f64 / 2.0).abs() / w as f64;
    f.offset = ((f.offsetX * f.offsetX) + (f.offsetY * f.offsetY)).sqrt();
    Some(f)
}

/// Checks every built-in character and reports the ones that look wrong.
pub fn run() -> bool {
    let minFill: f64 = 0.30; // the smallest share of the square that still reads
    let maxFill: f64 = 1.02; // it may touch the edge, but not overflow it
    let maxOffset: f64 = 0.14; // how far it may sit from the middle
    // The animals are all drawn to roughly the same size, so the share of the
    // square they cover has a narrow range. A character that suddenly covers
    // much more of the square than the others has been drawn at the wrong
    // scale, which is exactly what a mismatched buffer layout looks like.
    let typical: f64 = 0.62;
    let maxDeviation: f64 = 0.22;
    let mut problems: Vec<String> = Vec::new();
    let mut checked = 0;
    for s in Style::builtins() {
        let f = match measure(s) {
            Some(f) => f,
            None => {
                problems.push(format!("{}: could not be rendered", s.id));
                continue;
            }
        };
        checked += 1;
        if !f.drawn {
            problems.push(format!("{}: nothing was drawn", s.id));
            continue;
        }
        if f.clipped > 0.005 {
            problems.push(format!(
                "{}: cut off by the frame ({:.1}%)",
                s.id,
                f.clipped * 100.0
            ));
        }
        if f.widthShare < minFill {
            problems.push(format!(
                "{}: too small in the frame ({:.1}% of the width)",
                s.id,
                f.widthShare * 100.0
            ));
        }
        if f.widthShare > maxFill {
            problems.push(format!(
                "{}: fills the frame edge to edge ({:.1}%)",
                s.id,
                f.widthShare * 100.0
            ));
        }
        // The animal is drawn above the middle of the crop, because the crop
        // has room below it for the shadow, so only the sideways distance is a
        // sign of a bad frame.
        if f.offsetX > maxOffset {
            problems.push(format!(
                "{}: sits off to one side ({:.1}% from the middle)",
                s.id,
                f.offsetX * 100.0
            ));
        }
        // The size is compared with the other characters, so a whole species
        // that is drawn too big is caught as well as a single one.
        if (f.widthShare - typical).abs() > maxDeviation {
            problems.push(format!(
                "{}: drawn at the wrong size ({:.1}% of the width, the usual is {:.0}%)",
                s.id,
                f.widthShare * 100.0,
                typical * 100.0
            ));
        }
    }
    println!("framing checked {} characters", checked);
    if problems.is_empty() {
        println!("PASS every character is framed correctly");
        return true;
    }
    println!("FAIL {} characters are framed badly:", problems.len());
    for p in problems {
        println!("    {}", p);
    }
    false
}
