//! Render model registry (M4): primitive kinds, materials, patterns, recipes,
//! ordered layers and the legacy baseline mapping.
//!
//! Every entry here corresponds to a branch in the Metal shader
//! (`src/renderer.rs` `SHADER_SOURCE`). `validate_shader` checks the shader
//! text against the declarations so the scorecard never counts a recipe the
//! GPU cannot evaluate.

use std::sync::OnceLock;

use super::morphology::PrimitiveKind;

/// Legacy rig parts (0..=28) kept verbatim as the regression baseline.
pub const LEGACY_PARTS: [&str; 29] = [
    "body", "neck", "head", "foreleg", "forelow", "hindleg", "hindlow", "paw", "ear", "tail",
    "acc", "white", "muzzle", "spike", "plate", "frill", "horn", "fin", "comb", "beak",
    "wattle", "plume", "shell", "leaf", "claw", "snout", "hoof", "birdleg", "nostril",
];

#[derive(Clone, Copy, Debug)]
pub struct MaterialDef {
    pub id: &'static str,
    pub code: i32,
    pub label: &'static str,
}

/// Base materials evaluated by `kernel_base` in the shader. The ids are the
/// exact material names already declared by the kernel registry species.
pub const MATERIALS: [MaterialDef; 10] = [
    MaterialDef { id: "fur", code: 0, label: "Base fur coat" },
    MaterialDef { id: "white", code: 1, label: "White belly / socks" },
    MaterialDef { id: "mantle", code: 2, label: "Accent-tinted mantle" },
    MaterialDef { id: "chitin", code: 3, label: "Dark shell / chitin" },
    MaterialDef { id: "feather", code: 4, label: "Soft feather / down" },
    MaterialDef { id: "scale", code: 5, label: "Scaled undercoat" },
    MaterialDef { id: "eye", code: 6, label: "Eye / pupil" },
    MaterialDef { id: "beak", code: 7, label: "Warm beak / pad" },
    MaterialDef { id: "whisker", code: 8, label: "Pale whisker strand" },
    MaterialDef { id: "sucker", code: 9, label: "Soft sucker / pad" },
];

pub fn material_by_id(id: &str) -> Option<&'static MaterialDef> {
    MATERIALS.iter().find(|m| m.id == id)
}

#[derive(Clone, Copy, Debug)]
pub struct PatternDef {
    pub id: &'static str,
    pub code: i32,
    /// True for the 14 legacy pattern baselines (codes 0..=13).
    pub legacy: bool,
}

/// Coat patterns evaluated by `kernel_pattern` in the shader. Codes 0..=13
/// are the 14 legacy pattern families; code 14 is the new marbled coat.
pub const PATTERNS: [PatternDef; 15] = [
    PatternDef { id: "solid", code: 0, legacy: true },
    PatternDef { id: "tabby", code: 1, legacy: true },
    PatternDef { id: "tuxedo", code: 2, legacy: true },
    PatternDef { id: "patches", code: 3, legacy: true },
    PatternDef { id: "points", code: 4, legacy: true },
    PatternDef { id: "spots", code: 5, legacy: true },
    PatternDef { id: "panda", code: 6, legacy: true },
    PatternDef { id: "redpanda", code: 7, legacy: true },
    PatternDef { id: "belly", code: 8, legacy: true },
    PatternDef { id: "scales", code: 9, legacy: true },
    PatternDef { id: "feather", code: 10, legacy: true },
    PatternDef { id: "giraffe", code: 11, legacy: true },
    PatternDef { id: "suit", code: 12, legacy: true },
    PatternDef { id: "hood", code: 13, legacy: true },
    PatternDef { id: "marbled", code: 14, legacy: false },
];

#[derive(Clone, Copy, Debug)]
pub struct LayerDef {
    pub id: &'static str,
    pub bit: u32,
    pub order: usize,
}

/// Ordered compositing layers. The order matches the shader's evaluation
/// order in `kernel_shade`: base colour, contact AO, pattern, micro detail,
/// rim, specular, soft shade, eyes, accessory, and outline on top.
pub const LAYERS: [LayerDef; 10] = [
    LayerDef { id: "fill", bit: 1, order: 0 },
    LayerDef { id: "contact_ao", bit: 2, order: 1 },
    LayerDef { id: "pattern", bit: 4, order: 2 },
    LayerDef { id: "micro_detail", bit: 8, order: 3 },
    LayerDef { id: "rim", bit: 16, order: 4 },
    LayerDef { id: "specular", bit: 32, order: 5 },
    LayerDef { id: "soft_shade", bit: 64, order: 6 },
    LayerDef { id: "eyes", bit: 256, order: 7 },
    LayerDef { id: "accessory", bit: 512, order: 8 },
    LayerDef { id: "outline", bit: 128, order: 9 },
];

/// The original single-layer look: fill, AO, pattern, detail, rim, spec, soft
/// shade and outline (no face/accessory layers).
pub const BASE_LAYER_MASK: u32 = 255;
pub const ALL_LAYER_BITS: u32 = 1023;
/// Detail level is stored in the high bits of `Prim.kind.w`.
pub const DETAIL_SHIFT: u32 = 16;

pub fn encode_layers(layers: u32, detail: u32) -> f32 {
    (layers | ((detail & 0xFF) << DETAIL_SHIFT)) as f32
}

/// Curated materials per primitive kind (indexed by `PrimitiveKind::code() - 1`).
const KIND_MATERIALS: [[usize; 3]; 12] = [
    [0, 1, 2], // Capsule: fur, white, mantle
    [1, 2, 3], // TaperedCapsule: white, mantle, chitin
    [0, 1, 4], // Ellipsoid: fur, white, feather
    [2, 3, 8], // Ribbon: mantle, chitin, whisker
    [4, 9, 2], // Fin: feather, sucker, mantle
    [3, 5, 2], // ShellSector: chitin, scale, mantle
    [3, 2, 7], // Plate: chitin, mantle, beak
    [0, 4, 9], // Tuft: fur, feather, sucker
    [4, 9, 1], // Feather: feather, sucker, white
    [9, 6, 2], // Sparkle: sucker, eye, mantle
    [0, 4, 6], // Blob: fur, feather, eye
    [3, 5, 0], // Shadow: chitin, scale, fur
];

/// Default layer mask for a kind: the base look plus the face/accessory layers
/// the kind is meant to carry.
pub fn kind_layer_mask(kind: PrimitiveKind) -> u32 {
    match kind {
        PrimitiveKind::Tuft
        | PrimitiveKind::Feather
        | PrimitiveKind::Plate
        | PrimitiveKind::Sparkle => BASE_LAYER_MASK | 512,
        PrimitiveKind::Blob => BASE_LAYER_MASK | 256,
        _ => BASE_LAYER_MASK,
    }
}

#[derive(Clone, Debug)]
pub struct RecipeDef {
    pub id: String,
    pub kind: PrimitiveKind,
    pub material: usize,
    pub pattern: usize,
    pub layers: u32,
}

/// All declared primitive-kind × material × pattern recipes.
pub fn recipes() -> &'static [RecipeDef] {
    static RECIPES: OnceLock<Vec<RecipeDef>> = OnceLock::new();
    RECIPES.get_or_init(|| {
        let mut out = Vec::with_capacity(PrimitiveKind::ALL.len() * 3 * PATTERNS.len());
        for kind in PrimitiveKind::ALL {
            let idx = (kind.code() - 1) as usize;
            let layers = kind_layer_mask(kind);
            for &m in &KIND_MATERIALS[idx] {
                for p in &PATTERNS {
                    out.push(RecipeDef {
                        id: format!("{}/{}/{}", kind.name(), MATERIALS[m].id, p.id),
                        kind,
                        material: m,
                        pattern: p.code as usize,
                        layers,
                    });
                }
            }
        }
        out
    })
}

#[derive(Clone, Copy, Debug, Default)]
pub struct RenderStats {
    pub kinds: usize,
    pub implemented_kinds: usize,
    pub materials: usize,
    pub patterns: usize,
    pub legacy_patterns: usize,
    pub recipes: usize,
    pub layers: usize,
    pub legacy_parts: usize,
}

pub fn stats() -> RenderStats {
    RenderStats {
        kinds: PrimitiveKind::ALL.len(),
        implemented_kinds: PrimitiveKind::ALL.iter().filter(|k| k.implemented()).count(),
        materials: MATERIALS.len(),
        patterns: PATTERNS.len(),
        legacy_patterns: PATTERNS.iter().filter(|p| p.legacy).count(),
        recipes: recipes().len(),
        layers: LAYERS.len(),
        legacy_parts: LEGACY_PARTS.len(),
    }
}

/// Checks a list of recipes against declared ranges (used for fault injection
/// fixtures in `--renderregistry`).
pub fn validate_recipe(
    r: &RecipeDef,
    n_mats: usize,
    n_pats: usize,
    n_kinds: usize,
) -> Result<(), String> {
    if r.id.is_empty() {
        return Err("recipe with empty id".to_string());
    }
    if !r.kind.implemented() || (r.kind.code() - 1) as usize >= n_kinds {
        return Err(format!(
            "{}: primitive kind '{}' is not implemented",
            r.id,
            r.kind.name()
        ));
    }
    if r.material >= n_mats {
        return Err(format!("{}: material {} out of range", r.id, r.material));
    }
    if r.pattern >= n_pats {
        return Err(format!("{}: pattern {} out of range", r.id, r.pattern));
    }
    if r.layers == 0 || (r.layers & !ALL_LAYER_BITS) != 0 {
        return Err(format!("{}: layer mask {:#x} has undeclared bits", r.id, r.layers));
    }
    if r.layers & 1 == 0 {
        return Err(format!("{}: recipe has no base fill layer", r.id));
    }
    Ok(())
}

/// Validates the logical layer table: unique power-of-two bits covering
/// `ALL_LAYER_BITS`, with `order` matching the array position.
pub fn validate_layers(layers: &[LayerDef]) -> Result<(), Vec<String>> {
    let mut errs = Vec::new();
    let mut seen = 0u32;
    for (i, l) in layers.iter().enumerate() {
        if l.order != i {
            errs.push(format!("layer '{}' has order {}, expected {}", l.id, l.order, i));
        }
        if l.bit == 0 || !l.bit.is_power_of_two() {
            errs.push(format!("layer '{}' bit {} is not a single layer", l.id, l.bit));
        }
        if seen & l.bit != 0 {
            errs.push(format!("layer '{}' duplicates bit {}", l.id, l.bit));
        }
        seen |= l.bit;
    }
    if seen != ALL_LAYER_BITS {
        errs.push(format!("layer table covers {:#x}, expected {:#x}", seen, ALL_LAYER_BITS));
    }
    if errs.is_empty() {
        Ok(())
    } else {
        Err(errs)
    }
}

/// Verifies that the shader source has a branch for every declared kind,
/// material, pattern and layer, that the legacy path is guarded explicitly,
/// and that the layers are evaluated in the declared order.
pub fn validate_shader(src: &str) -> Result<(), Vec<String>> {
    let mut errs = Vec::new();
    for k in PrimitiveKind::ALL {
        let needle = format!("if (kind == {})", k.code());
        if !src.contains(&needle) {
            errs.push(format!(
                "shader has no SDF branch for primitive kind '{}' ({})",
                k.name(),
                needle
            ));
        }
    }
    for m in &MATERIALS {
        let needle = format!("if (mat == {})", m.code);
        if !src.contains(&needle) {
            errs.push(format!("shader has no material branch '{}' ({})", m.id, needle));
        }
    }
    for p in &PATTERNS {
        let needle = format!("if (pat == {})", p.code);
        if !src.contains(&needle) {
            errs.push(format!("shader has no pattern branch '{}' ({})", p.id, needle));
        }
    }
    if !src.contains("q.kind.x < 0.5") {
        errs.push("shader lost the legacy capsule guard (q.kind.x < 0.5)".to_string());
    }
    if !src.contains("part >= 100") {
        errs.push("shader lost the kernel primitive dispatch (part >= 100)".to_string());
    }
    if !src.contains("kernel_sdf(") {
        errs.push("shader never calls kernel_sdf".to_string());
    }

    // Layer coverage and evaluation order inside kernel_shade.
    let shade_start = src.find("static float4 kernel_shade(").unwrap_or(0);
    let shade_end = src[shade_start..]
        .find("static float4 shade(")
        .map(|i| shade_start + i)
        .unwrap_or(src.len());
    let body = &src[shade_start..shade_end];
    for l in &LAYERS {
        let needle = format!("(mask & {})", l.bit);
        if !body.contains(&needle) {
            errs.push(format!("kernel_shade does not evaluate layer '{}' ({})", l.id, needle));
        }
    }
    // The base fill is computed before the optional layers, and outline is
    // composited after them.
    let base_pos = body.find("kernel_base(").unwrap_or(usize::MAX);
    let first_layer = body.find("(mask & 2)").unwrap_or(usize::MAX);
    if base_pos == usize::MAX || base_pos > first_layer {
        errs.push("kernel_shade must compute the base fill before optional layers".to_string());
    }
    let mut prev = first_layer;
    // `contact_ao` (LAYERS[1]) is the first mask branch checked above.
    for l in &LAYERS[2..9] {
        let needle = format!("(mask & {})", l.bit);
        match body.find(&needle) {
            Some(pos) if pos > prev => prev = pos,
            Some(_) => errs.push(format!("kernel_shade evaluates layer '{}' out of order", l.id)),
            None => {}
        }
    }
    let outline = format!("(mask & {})", LAYERS[9].bit);
    match body.find(&outline) {
        Some(pos) if pos > prev => {}
        Some(_) => errs.push("kernel_shade must composite the outline layer last".to_string()),
        None => {}
    }
    if errs.is_empty() {
        Ok(())
    } else {
        Err(errs)
    }
}

/// Full registry validation against a shader source string.
pub fn validate(src: &str) -> Result<RenderStats, Vec<String>> {
    let mut errs = Vec::new();
    errs.extend(validate_shader(src).err().unwrap_or_default());
    if let Err(e) = validate_layers(&LAYERS) {
        errs.extend(e);
    }
    for (i, m) in MATERIALS.iter().enumerate() {
        if m.code as usize != i {
            errs.push(format!("material '{}' code {} expected {}", m.id, m.code, i));
        }
        if MATERIALS.iter().filter(|o| o.id == m.id).count() > 1 {
            errs.push(format!("duplicate material id '{}'", m.id));
        }
    }
    for (i, p) in PATTERNS.iter().enumerate() {
        if p.code as usize != i {
            errs.push(format!("pattern '{}' code {} expected {}", p.id, p.code, i));
        }
        if PATTERNS.iter().filter(|o| o.id == p.id).count() > 1 {
            errs.push(format!("duplicate pattern id '{}'", p.id));
        }
    }
    let mut ids: Vec<&str> = Vec::new();
    for r in recipes() {
        if let Err(e) = validate_recipe(r, MATERIALS.len(), PATTERNS.len(), PrimitiveKind::ALL.len()) {
            errs.push(e);
        }
        if ids.contains(&r.id.as_str()) {
            errs.push(format!("duplicate recipe id '{}'", r.id));
        } else {
            ids.push(&r.id);
        }
    }
    if LEGACY_PARTS.len() != 29 {
        errs.push(format!("legacy parts baseline drifted: {} != 29", LEGACY_PARTS.len()));
    }
    let legacy_patterns = PATTERNS.iter().filter(|p| p.legacy).count();
    if legacy_patterns != 14 {
        errs.push(format!("legacy patterns baseline drifted: {} != 14", legacy_patterns));
    }
    if errs.is_empty() {
        Ok(stats())
    } else {
        Err(errs)
    }
}
