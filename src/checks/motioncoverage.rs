//! Verifies every registered species × every act × every context cell of the
//! layered motion stack.
//!
//! Run with: ./build/CatCursor.app/Contents/MacOS/CatCursor --motioncoverage

use crate::kernel::motion_stack::{
    validate_pose, verify_coverage, MotionContext, MotionStack, ALL_CONTEXTS,
};
use crate::kernel::registry::SPECIES;
use crate::pose::Act;

pub const BASELINE_CELLS: f64 = 31.0;

/// Verified coverage cells, or 0 when any cell has an error.
pub fn verified_cells() -> usize {
    let (ok, errors, _) = verify_coverage();
    if errors.is_empty() {
        ok
    } else {
        0
    }
}

pub fn run() -> bool {
    println!("== kernel motion coverage ==");
    let (ok, errors, summary) = verify_coverage();
    let mut ok_all = errors.is_empty();
    let mut total = 0usize;
    for (id, species_ok, total_cells) in &summary {
        total += species_ok;
        println!("  {}: {}/{} cells verified", id, species_ok, total_cells);
        if species_ok != total_cells {
            ok_all = false;
        }
    }
    for e in errors.iter().take(12) {
        println!("    FAIL {}", e);
    }
    let ratio = total as f64 / BASELINE_CELLS;
    println!(
        "  total: {}/{} cells ({} species x {} acts x {} contexts), {:.1}x baseline (plan target 8610)",
        total,
        SPECIES.len() * Act::ALL.len() * ALL_CONTEXTS.len(),
        SPECIES.len(),
        Act::ALL.len(),
        ALL_CONTEXTS.len(),
        ratio
    );

    // Negative control: a poisoned pose must be rejected by the same validator
    // the coverage sweep uses.
    if let Some(def) = SPECIES.first() {
        let mut stack = MotionStack::new(def);
        stack.pose.locals[0].rot.x = 99.0;
        if validate_pose(def, &stack.pose).is_empty() {
            println!("    FAIL negative control: out-of-limit pose was accepted");
            ok_all = false;
        } else {
            println!("  negative control: out-of-limit pose rejected in coverage validator");
        }
        let mut stack2 = MotionStack::new(def);
        stack2.set_context(MotionContext::Flat);
        stack2.pose.root = crate::math::V3(f32::NAN, 0.0, 0.0);
        if validate_pose(def, &stack2.pose).is_empty() {
            println!("    FAIL negative control: NaN root was accepted");
            ok_all = false;
        } else {
            println!("  negative control: NaN root rejected in coverage validator");
        }
    }

    if ok_all && ok == total {
        println!("PASS motioncoverage: {} cells verified across {} species", total, SPECIES.len());
    } else {
        println!("FAIL motioncoverage: coverage holes found");
    }
    ok_all && ok == total
}
