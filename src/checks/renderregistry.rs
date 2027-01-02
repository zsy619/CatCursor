//! Checks the render registry: every declared primitive kind, material,
//! pattern, recipe and ordered layer is covered by a real shader branch and
//! actually renders through the Metal pipeline.
//!
//! Run with: ./build/CatCursor.app/Contents/MacOS/CatCursor --renderregistry

use crate::kernel::morphology::PrimitiveKind;
use crate::kernel::render_model::{
    self, LayerDef, RecipeDef, ALL_LAYER_BITS, LAYERS, LEGACY_PARTS, MATERIALS, PATTERNS,
};
use crate::math::V4;
use crate::style::Pattern;
use crate::renderer::{Renderer, SHADER_SOURCE};
use crate::rig::{canvasH, canvasW, Part, Prim, RigFrame, Uniforms};
use crate::still::Still;
use objc2_core_foundation::CGRect;

/// A single synthetic kernel primitive centered on the canvas.
fn kernel_frame(
    kind: PrimitiveKind,
    material: usize,
    pattern: usize,
    layers: u32,
    detail: u32,
) -> RigFrame {
    let mut u = Uniforms::default();
    u.view = V4(1.0, 1.0, 1.0, 0.0);
    u.fur = V4(0.62, 0.45, 0.30, 1.0);
    u.fur2 = V4(0.18, 0.14, 0.12, 1.0);
    u.eye = V4(0.80, 0.88, 0.20, 1.0);
    u.pupil = V4(0.04, 0.04, 0.05, 1.0);
    u.outline = V4(0.07, 0.06, 0.05, 1.0);
    u.line = V4(0.12, 0.10, 0.09, 1.0);
    u.inner = V4(0.96, 0.88, 0.80, 1.0);
    u.acc = V4(0.86, 0.32, 0.20, 1.0);
    u.p1 = V4(0.0, 1.6, 0.0, 1.0);
    u.p2 = V4(0.0, 0.0, 0.0, 1.0);
    u.p3 = V4(0.0, 0.5, 0.0, 0.0);
    u.bbox = V4(0.0, 0.0, canvasW, canvasH);
    u.view.z = 1.0;
    let prim = Prim {
        a: V4(95.0, 110.0, 5.0, 16.0),
        b: V4(145.0, 110.0, 5.0, 14.0),
        sh: V4(95.0, 60.0, 145.0, 60.0),
        up: V4(0.0, 1.0, 0.0, 3.0),
        info: V4(100.0, 0.0, 1.0, 0.9),
        bb: V4(95.0 - 24.0, 110.0 - 24.0, 145.0 + 24.0, 110.0 + 24.0),
        kind: V4(
            kind.code() as f32,
            material as f32,
            pattern as f32,
            render_model::encode_layers(layers, detail),
        ),
    };
    RigFrame {
        prims: vec![prim],
        u,
        ..RigFrame::default()
    }
}

fn empty_frame() -> RigFrame {
    let mut f = kernel_frame(PrimitiveKind::Capsule, 0, 0, 1, 0);
    f.prims.clear();
    f.u.view.z = 0.0;
    f
}

fn visible_pixels(bytes: &[u8]) -> usize {
    bytes.chunks_exact(4).filter(|p| p[3] > 16).count()
}

fn differing_pixels(a: &[u8], b: &[u8]) -> usize {
    a.chunks_exact(4)
        .zip(b.chunks_exact(4))
        .filter(|(x, y)| {
            (x[0] as i32 - y[0] as i32).abs() > 2
                || (x[1] as i32 - y[1] as i32).abs() > 2
                || (x[2] as i32 - y[2] as i32).abs() > 2
                || (x[3] as i32 - y[3] as i32).abs() > 2
        })
        .count()
}

fn render(f: &RigFrame, crop: CGRect, scale: f64) -> Option<Vec<u8>> {
    Renderer::shared()
        .image_bytes(f, crop, scale)
        .map(|(_, _, d)| d)
}

pub fn run() -> bool {
    if !Renderer::shared().isAvailable() {
        println!("FAIL Metal is not available, so the render registry cannot be verified");
        return false;
    }
    let mut failed = false;
    println!("== render registry ==");

    // 1. Registry declarations against the shader text.
    match render_model::validate(SHADER_SOURCE) {
        Ok(st) => {
            println!(
                "registry: {}/{} primitive kinds implemented, {} materials, {} patterns ({} legacy + {} new), {} recipes, {} ordered layers, legacy baselines {} parts / {} patterns",
                st.implemented_kinds, st.kinds, st.materials, st.patterns, st.legacy_patterns,
                st.patterns - st.legacy_patterns, st.recipes, st.layers, st.legacy_parts,
                st.legacy_patterns
            );
            if st.implemented_kinds < 12 {
                println!("FAIL primitive kinds implemented {} < 12", st.implemented_kinds);
                failed = true;
            }
            if st.recipes < 430 {
                println!("FAIL render recipes {} < 430", st.recipes);
                failed = true;
            }
            if st.layers < 10 {
                println!("FAIL ordered layers {} < 10", st.layers);
                failed = true;
            }
        }
        Err(errs) => {
            println!("FAIL render registry validation: {} errors", errs.len());
            for e in errs.iter().take(8) {
                println!("    {}", e);
            }
            failed = true;
        }
    }

    // 2. Legacy baselines kept verbatim: 29 parts and 14 patterns.
    let parts_ok = (0..29).all(|i| Part::from_raw_value(i as f32).is_some())
        && Part::from_raw_value(29.0).is_none();
    if parts_ok && LEGACY_PARTS.len() == 29 {
        println!("legacy parts: 29/29 mapped (0..=28), 29 rejected");
    } else {
        println!("FAIL legacy part mapping drifted");
        failed = true;
    }
    let legacy_pats: Vec<&str> = PATTERNS
        .iter()
        .filter(|p| p.legacy)
        .map(|p| p.id)
        .collect();
    let pats_ok = Pattern::ALL.len() == 14
        && legacy_pats.len() == 14
        && Pattern::ALL
            .iter()
            .enumerate()
            .all(|(i, p)| p.raw_value() == i as i32);
    if pats_ok {
        println!("legacy patterns: 14/14 mapped to kernel patterns 0..=13");
    } else {
        println!("FAIL legacy pattern baseline drifted");
        failed = true;
    }

    // 3. Fault injection: the coverage validator must reject broken shaders.
    let mut neg_ok = true;
    let bad_kind = SHADER_SOURCE.replace("if (kind == 7)", "if (kind == 70)");
    if render_model::validate_shader(&bad_kind).is_ok() {
        println!("FAIL negative control: missing primitive-kind branch was accepted");
        neg_ok = false;
    }
    let bad_mat = SHADER_SOURCE.replace("if (mat == 3)", "if (mat == 33)");
    if render_model::validate_shader(&bad_mat).is_ok() {
        println!("FAIL negative control: missing material branch was accepted");
        neg_ok = false;
    }
    let bad_pat = SHADER_SOURCE.replace("if (pat == 5)", "if (pat == 55)");
    if render_model::validate_shader(&bad_pat).is_ok() {
        println!("FAIL negative control: missing pattern branch was accepted");
        neg_ok = false;
    }
    let bad_layer = SHADER_SOURCE.replace("(mask & 16)", "(mask & 1024)");
    if render_model::validate_shader(&bad_layer).is_ok() {
        println!("FAIL negative control: missing layer branch was accepted");
        neg_ok = false;
    }
    let mut swapped: Vec<LayerDef> = LAYERS.to_vec();
    swapped.swap(1, 2);
    if render_model::validate_layers(&swapped).is_ok() {
        println!("FAIL negative control: out-of-order layer table was accepted");
        neg_ok = false;
    }
    let base = RecipeDef {
        id: "bad".to_string(),
        kind: PrimitiveKind::Capsule,
        material: 0,
        pattern: 0,
        layers: 255,
    };
    let mut r = base.clone();
    r.material = MATERIALS.len();
    if render_model::validate_recipe(&r, MATERIALS.len(), PATTERNS.len(), 12).is_ok() {
        println!("FAIL negative control: out-of-range material accepted");
        neg_ok = false;
    }
    let mut r = base.clone();
    r.pattern = PATTERNS.len();
    if render_model::validate_recipe(&r, MATERIALS.len(), PATTERNS.len(), 12).is_ok() {
        println!("FAIL negative control: out-of-range pattern accepted");
        neg_ok = false;
    }
    let mut r = base.clone();
    r.layers = ALL_LAYER_BITS | 2048;
    if render_model::validate_recipe(&r, MATERIALS.len(), PATTERNS.len(), 12).is_ok() {
        println!("FAIL negative control: undeclared layer bit accepted");
        neg_ok = false;
    }
    let mut r = base.clone();
    r.layers = 2;
    if render_model::validate_recipe(&r, MATERIALS.len(), PATTERNS.len(), 12).is_ok() {
        println!("FAIL negative control: recipe without base fill accepted");
        neg_ok = false;
    }
    if neg_ok {
        println!("negative controls: 8/8 rejected (shader branches, layer order, recipe ranges)");
    } else {
        failed = true;
    }

    // 4. Every primitive kind renders visible pixels.
    let crop = Still::crop_full();
    let mut kind_ok = 0usize;
    for k in PrimitiveKind::ALL {
        let f = kernel_frame(k, 0, 0, render_model::kind_layer_mask(k), 1);
        match render(&f, crop, 1.0) {
            Some(px) if visible_pixels(&px) >= 50 => kind_ok += 1,
            Some(px) => {
                println!(
                    "FAIL primitive kind '{}' rendered only {} visible pixels",
                    k.name(),
                    visible_pixels(&px)
                );
                failed = true;
            }
            None => {
                println!("FAIL primitive kind '{}' did not render", k.name());
                failed = true;
            }
        }
    }
    println!("primitive kinds rendered: {}/12", kind_ok);

    // 5. Every material renders and changes the colour.
    let mut mat_ok = 0usize;
    let mut mat0: Option<Vec<u8>> = None;
    let mut mat_distinct = 0usize;
    for (i, m) in MATERIALS.iter().enumerate() {
        let f = kernel_frame(PrimitiveKind::Ellipsoid, i, 0, 255, 0);
        match render(&f, crop, 1.0) {
            Some(px) if visible_pixels(&px) >= 50 => {
                mat_ok += 1;
                if i == 0 {
                    mat0 = Some(px);
                } else if let Some(base) = &mat0 {
                    if differing_pixels(base, &px) >= 20 {
                        mat_distinct += 1;
                    } else {
                        println!("FAIL material '{}' looks identical to 'fur'", m.id);
                        failed = true;
                    }
                }
            }
            Some(px) => {
                println!(
                    "FAIL material '{}' rendered only {} visible pixels",
                    m.id,
                    visible_pixels(&px)
                );
                failed = true;
            }
            None => {
                println!("FAIL material '{}' did not render", m.id);
                failed = true;
            }
        }
    }
    println!(
        "materials rendered: {}/{} ({} distinct from fur)",
        mat_ok,
        MATERIALS.len(),
        mat_distinct
    );

    // 6. Every pattern renders visibly over the solid baseline.
    let mut pat_ok = 0usize;
    let solid = render(
        &kernel_frame(PrimitiveKind::Ellipsoid, 0, 0, 255, 1),
        crop,
        1.0,
    );
    let Some(solid_px) = solid else {
        println!("FAIL solid pattern baseline did not render");
        return false;
    };
    for p in &PATTERNS {
        let f = kernel_frame(PrimitiveKind::Ellipsoid, 0, p.code as usize, 255, 1);
        match render(&f, crop, 1.0) {
            Some(px) if visible_pixels(&px) >= 50 => {
                if p.code == 0 {
                    pat_ok += 1;
                } else if differing_pixels(&solid_px, &px) >= 10 {
                    pat_ok += 1;
                } else {
                    println!("FAIL pattern '{}' is indistinguishable from solid", p.id);
                    failed = true;
                }
            }
            Some(px) => {
                println!(
                    "FAIL pattern '{}' rendered only {} visible pixels",
                    p.id,
                    visible_pixels(&px)
                );
                failed = true;
            }
            None => {
                println!("FAIL pattern '{}' did not render", p.id);
                failed = true;
            }
        }
    }
    println!("patterns rendered: {}/{}", pat_ok, PATTERNS.len());

    // 7. Every ordered layer has a visible effect.
    let base_f = kernel_frame(PrimitiveKind::Ellipsoid, 0, 1, 1, 1);
    let base_px = match render(&base_f, crop, 1.0) {
        Some(px) if visible_pixels(&px) >= 50 => px,
        Some(px) => {
            println!(
                "FAIL fill-only layer rendered only {} visible pixels",
                visible_pixels(&px)
            );
            return false;
        }
        None => {
            println!("FAIL fill-only layer did not render");
            return false;
        }
    };
    let mut layer_ok = 1usize;
    for l in &LAYERS[1..] {
        let f = kernel_frame(PrimitiveKind::Ellipsoid, 0, 1, 1 | l.bit, 1);
        match render(&f, crop, 1.0) {
            Some(px) => {
                let d = differing_pixels(&base_px, &px);
                if d >= 4 {
                    layer_ok += 1;
                } else {
                    println!("FAIL layer '{}' has no visible effect ({} px changed)", l.id, d);
                    failed = true;
                }
            }
            None => {
                println!("FAIL layer '{}' did not render", l.id);
                failed = true;
            }
        }
    }
    println!("layers verified: {}/{}", layer_ok, LAYERS.len());

    // 8. Every declared recipe renders visible pixels through the shader.
    let recipe_crop = CGRect::new(
        objc2_core_foundation::CGPoint::new(55.0, 70.0),
        objc2_core_foundation::CGSize::new(130.0, 80.0),
    );
    let mut recipe_ok = 0usize;
    let recipes = render_model::recipes();
    for r in recipes {
        let f = kernel_frame(
            r.kind,
            r.material,
            r.pattern,
            r.layers,
            1,
        );
        match render(&f, recipe_crop, 1.0) {
            Some(px) if visible_pixels(&px) >= 20 => recipe_ok += 1,
            Some(px) => {
                println!(
                    "FAIL recipe '{}' rendered only {} visible pixels",
                    r.id,
                    visible_pixels(&px)
                );
                failed = true;
            }
            None => {
                println!("FAIL recipe '{}' did not render", r.id);
                failed = true;
            }
        }
    }
    println!(
        "recipes rendered: {}/{} ({} not rendered)",
        recipe_ok,
        recipes.len(),
        recipes.len() - recipe_ok
    );
    if recipe_ok != recipes.len() {
        failed = true;
    }

    // 9. Blank-frame negative control: an empty frame has no visible pixels.
    let empty_px = render(&empty_frame(), crop, 1.0).unwrap_or_default();
    if visible_pixels(&empty_px) != 0 {
        println!(
            "FAIL negative control: empty frame reports {} visible pixels",
            visible_pixels(&empty_px)
        );
        failed = true;
    }

    if failed {
        println!("FAIL render registry check failed");
        false
    } else {
        println!(
            "PASS renderregistry: 12/12 kinds, {}/{} materials, {}/{} patterns, {}/{} recipes rendered, {}/{} layers, 8 negative controls rejected",
            mat_ok,
            MATERIALS.len(),
            pat_ok,
            PATTERNS.len(),
            recipe_ok,
            recipes.len(),
            layer_ok,
            LAYERS.len()
        );
        true
    }
}
