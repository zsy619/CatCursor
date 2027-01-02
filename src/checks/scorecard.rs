//! The M0 capability scorecard.
//!
//! It audits the baseline numbers the 100× plan locks in
//! (`brain/plans/expression-100x.md`) and prints the current capability index
//! as the kernel is built out. It never decides pass/fail for the regression
//! fence; it is a read-only measurement tool (`--scorecard`).

use crate::checks::animmeasure;
use crate::pose::{Act, Animator, Pose};
use crate::rig::{buildRig, Part};
use crate::still::configure_anim;
use crate::style::{builtins, Animal, Style};

const BASELINE_DOF: f64 = 42.0;
const BASELINE_SEGMENTS: f64 = 5.0;
const BASELINE_VOCAB: f64 = 47.0;
const BASELINE_CELLS: f64 = 31.0;
const BASELINE_SLIP: f64 = 9.95;
const BASELINE_FLIGHT: f64 = 5.0 / 92.0;
const BASELINE_LINKS: f64 = 6.0;
const BASELINE_KINDS: f64 = 1.0;
const BASELINE_PRIM_KINDS: f64 = 1.0;
const BASELINE_RECIPES: f64 = 43.0;
const BASELINE_LAYERS: f64 = 1.0;

const TARGET_DOF: f64 = 600.0;
const TARGET_SEGMENTS: f64 = 192.0;
const TARGET_VOCAB: f64 = 470.0;
const TARGET_CELLS: f64 = 8610.0;
const TARGET_SLIP: f64 = 0.5;
const TARGET_FLIGHT: f64 = 0.80;
const TARGET_LINKS: f64 = 60.0;
const TARGET_KINDS: f64 = 10.0;
const TARGET_PRIM_KINDS: f64 = 12.0;
const TARGET_RECIPES: f64 = 430.0;
const TARGET_LAYERS: f64 = 10.0;

fn median(xs: &[f64]) -> f64 {
    if xs.is_empty() {
        return 0.0;
    }
    let mut v = xs.to_vec();
    v.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    v[v.len() / 2]
}

fn geo(xs: &[f64]) -> f64 {
    if xs.is_empty() {
        return 0.0;
    }
    let sum: f64 = xs.iter().map(|v| v.max(1e-9).ln()).sum();
    (sum / xs.len() as f64).exp()
}

fn axis_row(name: &str, subs: &[(&str, f64, f64, f64, bool)]) -> (f64, f64, bool) {
    // subs: (label, baseline, current, target, lower_is_better)
    let mut ratios: Vec<f64> = Vec::new();
    let mut all_target = true;
    for &(label, base, cur, target, lower) in subs {
        let r = if lower {
            if cur <= 0.0 {
                1e9
            } else {
                base / cur
            }
        } else {
            cur / base.max(1e-9)
        };
        let ok = if lower { cur <= target } else { cur >= target };
        all_target &= ok;
        println!(
            "  {:<9} {:>10.2} {:>10.2} {:>10.2}  {:>8.2}x  {}",
            label,
            base,
            cur,
            target,
            ratio_for_display(r, lower, base, cur),
            if ok { "OK" } else { "pending" }
        );
        ratios.push(r.max(1e-9));
    }
    let v = ratios.iter().product::<f64>();
    println!(
        "  axis {}: volume {:.1}x, geometric-mean ratio {:.2}x, target met: {}",
        name,
        v,
        geo(&ratios),
        all_target
    );
    (v, geo(&ratios), all_target)
}

fn ratio_for_display(_r: f64, lower: bool, base: f64, cur: f64) -> f64 {
    if lower {
        if cur <= 0.0 { 99.99 } else { base / cur }
    } else {
        cur / base.max(1e-9)
    }
}

pub fn run() -> bool {
    let list: Vec<&Style> = builtins()
        .iter()
        .filter(|s| s.animal != Animal::Picture)
        .collect();
    let mut prims: Vec<usize> = Vec::new();
    let mut has_paws: Vec<bool> = Vec::new();
    for s in &list {
        let mut a = Animator::new();
        configure_anim(&mut a, s);
        a.play(Act::Walk, true);
        a.seek(0.2);
        let f = buildRig(
            &a.pose,
            s,
            -2.3,
            a.eyes(),
            -1.0,
            0.2,
            1.0,
            false,
            a.speed,
            a.gait,
            a.phase,
            true,
        );
        prims.push(f.prims.len());
        has_paws.push(
            f.worldPts
                .iter()
                .any(|(_, _, _, p)| *p == Part::Paw || *p == Part::Hoof),
        );
    }
    let mut sorted_prims = prims.clone();
    sorted_prims.sort();
    let prim_med = sorted_prims[sorted_prims.len() / 2] as f64;
    let prim_min = *sorted_prims.first().unwrap_or(&0) as f64;
    let prim_max = *sorted_prims.last().unwrap_or(&0) as f64;

    let mut slips: Vec<f64> = Vec::new();
    let mut nonzero_slip = 0usize;
    let mut jerks: Vec<f64> = Vec::new();
    let mut tracked = 0usize;
    let mut flight_ok = 0usize;
    let mut walked_air_nonzero = 0usize;
    let mut rows = 0usize;
    for (idx, s) in list.iter().enumerate() {
        if animmeasure::legless(s) {
            continue;
        }
        rows += 1;
        let walk = animmeasure::measure(s, Act::Walk, 100.0);
        let run = animmeasure::measure(s, Act::Run, 260.0);
        let slip = walk.slip.max(run.slip);
        slips.push(slip);
        if slip > 0.01 {
            nonzero_slip += 1;
        }
        jerks.push(run.jerk);
        if walk.air > 0.005 {
            walked_air_nonzero += 1;
        }
        if has_paws[idx] {
            tracked += 1;
            if run.air > 0.005 {
                flight_ok += 1;
            }
        }
    }
    let slip_max = slips.iter().cloned().fold(0.0_f64, f64::max);
    let slip_med = median(&slips);
    let jerk_med = median(&jerks);
    let jerk_max = jerks.iter().cloned().fold(0.0_f64, f64::max);
    let flight_cov = if tracked > 0 { flight_ok as f64 / tracked as f64 } else { 0.0 };

    let registry_stats = crate::kernel::registry::validate_all().ok();
    let dof_legacy = Pose::default().flatten().len() as f64;
    let dof = registry_stats
        .map(|s| s.max_dof as f64)
        .unwrap_or(dof_legacy)
        .max(dof_legacy);
    let segments = registry_stats
        .map(|s| s.max_chain_bones as f64)
        .unwrap_or(BASELINE_SEGMENTS)
        .max(BASELINE_SEGMENTS);
    let vocab = registry_stats
        .map(|s| (s.max_parts + s.max_attachments + s.max_genome) as f64)
        .unwrap_or(BASELINE_VOCAB)
        .max(BASELINE_VOCAB);
    let cells = (crate::checks::motioncoverage::verified_cells() as f64).max(BASELINE_CELLS);
    let (dyn_links, dyn_kinds) = crate::kernel::dynamics::registry_dynamic_stats();
    let links = (dyn_links as f64).max(BASELINE_LINKS);
    let kinds = (dyn_kinds as f64).max(BASELINE_KINDS);
    let render_valid = crate::kernel::render_model::validate(crate::renderer::SHADER_SOURCE);
    let render_stats = render_valid.as_ref().ok().copied();
    let prim_kinds = render_stats
        .map(|s| s.implemented_kinds as f64)
        .unwrap_or(BASELINE_PRIM_KINDS)
        .max(BASELINE_PRIM_KINDS);
    let recipes = render_stats
        .map(|s| s.recipes as f64)
        .unwrap_or(BASELINE_RECIPES)
        .max(BASELINE_RECIPES);
    let layers = render_stats
        .map(|s| s.layers as f64)
        .unwrap_or(BASELINE_LAYERS)
        .max(BASELINE_LAYERS);

    println!("== CatCursor capability scorecard (M0 baseline audit) ==");
    println!("characters drawn: {} (of {} builtins)", list.len(), builtins().len());
    println!(
        "primitives per character: min {:.0}, median {:.0}, max {:.0}",
        prim_min, prim_med, prim_max
    );
    println!(
        "motion ({} legged): slip median {:.2}, max {:.2}, nonzero {}; tracked-foot species {}, run-flight {}/{} ({:.1}%); walk-air nonzero {}; runJerk median {:.0}, max {:.0}",
        rows, slip_med, slip_max, nonzero_slip, tracked, flight_ok, tracked, flight_cov * 100.0,
        walked_air_nonzero, jerk_med, jerk_max
    );
    println!("baseline flight coverage (plan, 5/92): {:.1}%", BASELINE_FLIGHT * 100.0);
    if let Some(st) = registry_stats {
        println!(
            "kernel registry: {} species, max {} bones / {} DOF, max chain bones {}, parts {}+{}+{} (parts+attachments+genome), declared primitive kinds {}/{} implemented",
            st.species,
            st.max_bones,
            st.max_dof,
            st.max_chain_bones,
            st.max_parts,
            st.max_attachments,
            st.max_genome,
            st.implemented_kinds,
            st.declared_kinds
        );
    } else {
        println!("kernel registry: validation FAILED (run --skeletoncheck)");
    }
    match (&render_valid, render_stats) {
        (Ok(_), Some(st)) => println!(
            "kernel render registry: {}/{} primitive kinds implemented, {} materials, {} patterns ({} legacy + {} new), {} recipes, {} ordered layers, legacy baselines {} parts / {} patterns",
            st.implemented_kinds, st.kinds, st.materials, st.patterns, st.legacy_patterns,
            st.patterns - st.legacy_patterns, st.recipes, st.layers, st.legacy_parts, st.legacy_patterns
        ),
        (Err(errs), _) => {
            println!("kernel render registry: validation FAILED ({} errors, run --renderregistry)", errs.len());
            for e in errs.iter().take(4) {
                println!("  - {}", e);
            }
        }
        _ => {}
    }
    println!();
    println!("{:<10} {:>10} {:>10} {:>10}  {:>9}  {}", "submetric", "baseline", "current", "target", "ratio", "status");

    let (v_a, a_geo, _) = axis_row(
        "A",
        &[
            ("dof", BASELINE_DOF, dof, TARGET_DOF, false),
            ("segments", BASELINE_SEGMENTS, segments, TARGET_SEGMENTS, false),
            ("vocab", BASELINE_VOCAB, vocab, TARGET_VOCAB, false),
        ],
    );
    let (v_b, b_geo, _) = axis_row(
        "B",
        &[
            ("cells", BASELINE_CELLS, cells, TARGET_CELLS, false),
            ("slip", BASELINE_SLIP, slip_max, TARGET_SLIP, true),
            ("flight", BASELINE_FLIGHT, flight_cov, TARGET_FLIGHT, false),
        ],
    );
    let (v_c, c_geo, _) = axis_row(
        "C",
        &[
            ("links", BASELINE_LINKS, links, TARGET_LINKS, false),
            ("kinds", BASELINE_KINDS, kinds, TARGET_KINDS, false),
        ],
    );
    let (v_d, d_geo, _) = axis_row(
        "D",
        &[
            ("primkinds", BASELINE_PRIM_KINDS, prim_kinds, TARGET_PRIM_KINDS, false),
            ("recipes", BASELINE_RECIPES, recipes, TARGET_RECIPES, false),
            ("layers", BASELINE_LAYERS, layers, TARGET_LAYERS, false),
        ],
    );

    let composite = v_a.powf(0.20) * v_b.powf(0.40) * v_c.powf(0.20) * v_d.powf(0.20);
    let conservative_geo = (a_geo * b_geo * c_geo * d_geo).powf(0.25);
    let weighted_arith = 0.2 * a_geo + 0.4 * b_geo + 0.2 * c_geo + 0.2 * d_geo;
    println!();
    println!("composite (capability volume, gate 100x): {:.2}x", composite);
    println!(
        "conservative aggregates: axis geometric mean {:.2}x, weighted arithmetic {:.2}x",
        conservative_geo, weighted_arith
    );
    println!(
        "PASS scorecard reported (slip {:.2} vs target {:.2}, flight {:.1}% vs target {:.0}%)",
        slip_max,
        TARGET_SLIP,
        flight_cov * 100.0,
        TARGET_FLIGHT * 100.0
    );
    true
}
