//! Validates the declarative kernel registry and exercises negative controls.
//!
//! Run with: ./build/CatCursor.app/Contents/MacOS/CatCursor --skeletoncheck

use crate::kernel::morphology::{
    validate_morphology, AttachDef, MorphologyDef, ParamDef, PartDef, PrimitiveKind,
};
use crate::kernel::motion::{validate_motion, GaitDef, MotionDef, ReactionDef, SignatureWeight};
use crate::kernel::registry::{self, SPECIES};
use crate::kernel::skeleton::{
    validate_skeleton, BoneDef, ChainDef, ChainKind, SkeletonDef,
};

fn report(errors: Vec<String>, ok: &mut bool) {
    for e in errors.iter().take(8) {
        println!("    {}", e);
    }
    *ok = false;
}

pub fn run() -> bool {
    let mut ok = true;
    println!("== kernel skeleton check ==");
    for s in SPECIES.iter() {
        let sk = match validate_skeleton(s.skeleton) {
            Ok(st) => {
                println!(
                    "  {}: {} bones, {} DOF, {} chains ({} chain bones, max len {}, depth {})",
                    s.id, st.bone_count, st.dof, st.chain_count, st.chain_bones, st.max_chain_len, st.max_depth
                );
                st
            }
            Err(e) => {
                report(e, &mut ok);
                continue;
            }
        };
        match validate_morphology(s.morphology, s.skeleton) {
            Ok(m) => println!(
                "  {}: morphology {} parts, {} attachments, {} genome params",
                s.id, m.parts, m.attachments, m.genome
            ),
            Err(e) => report(e, &mut ok),
        }
        match validate_motion(s.motion) {
            Ok(m) => println!(
                "  {}: motion {} gaits, {} signature weights, {} reactions, {} acts",
                s.id, m.gaits, m.signature, m.reactions, m.acts
            ),
            Err(e) => report(e, &mut ok),
        }
        let _ = sk;
    }
    match registry::validate_all() {
        Ok(st) => println!(
            "  registry: {} species, max {} bones / {} DOF, chain bones {}, parts {}, attachments {}, genome {}, acts {}, primitive kinds {}/{} implemented",
            st.species,
            st.max_bones,
            st.max_dof,
            st.max_chain_bones,
            st.max_parts,
            st.max_attachments,
            st.max_genome,
            st.total_acts,
            st.implemented_kinds,
            st.declared_kinds
        ),
        Err(e) => report(e, &mut ok),
    }

    // Negative controls: a broken fixture must be rejected by the validators.
    // Fixtures are leaked for the duration of this check process so the
    // validators can take the same &'static data shape as the registry.
    let mut bad_bones = [BoneDef::zero(); 2];
    bad_bones[0].name = "a";
    bad_bones[0].parent = Some(1); // forward parent -> cycle
    bad_bones[1].name = "b";
    bad_bones[1].parent = Some(0);
    let bad_skel = SkeletonDef {
        name: "cycle-fixture",
        bones: Box::leak(Box::new(bad_bones)),
        chains: &[],
    };
    if validate_skeleton(&bad_skel).is_ok() {
        println!("    FAIL negative control: a cyclic skeleton was accepted");
        ok = false;
    } else {
        println!("  negative control: cyclic skeleton rejected");
    }

    let mut one_bone = [BoneDef::zero(); 1];
    one_bone[0].name = "root";
    let bad_chain = [ChainDef { name: "missing", kind: ChainKind::Tail, bones: &[7] }];
    let bad_skel2 = SkeletonDef {
        name: "chain-fixture",
        bones: Box::leak(Box::new(one_bone)),
        chains: Box::leak(Box::new(bad_chain)),
    };
    if validate_skeleton(&bad_skel2).is_ok() {
        println!("    FAIL negative control: a chain with a missing bone was accepted");
        ok = false;
    } else {
        println!("  negative control: chain with a missing bone rejected");
    }

    let mut good_bone = [BoneDef::zero(); 1];
    good_bone[0].name = "root";
    let good_skel = SkeletonDef {
        name: "morph-fixture",
        bones: Box::leak(Box::new(good_bone)),
        chains: &[],
    };
    let bad_parts = [PartDef {
        id: "p",
        bone: 99,
        kind: PrimitiveKind::Capsule,
        material: "fur",
        params: [1.0; 6],
    }];
    let bad_genome = [ParamDef { name: "g", min: 2.0, max: 1.0, default: 1.5 }];
    let bad_morph = MorphologyDef {
        name: "morph-fixture",
        parts: Box::leak(Box::new(bad_parts)),
        attachments: &[],
        genome: Box::leak(Box::new(bad_genome)),
    };
    if validate_morphology(&bad_morph, &good_skel).is_ok() {
        println!("    FAIL negative control: invalid morphology was accepted");
        ok = false;
    } else {
        println!("  negative control: invalid part bone / genome range rejected");
    }

    let bad_acts = ["no-such-act"];
    let bad_motion = MotionDef {
        name: "motion-fixture",
        gaits: &[],
        signature: &[],
        reactions: &[],
        acts: Box::leak(Box::new(bad_acts)),
    };
    if validate_motion(&bad_motion).is_ok() {
        println!("    FAIL negative control: invalid motion was accepted");
        ok = false;
    } else {
        println!("  negative control: unknown act / missing gaits rejected");
    }

    if ok {
        println!("PASS skeletoncheck: kernel registry and negative controls pass");
    } else {
        println!("FAIL skeletoncheck: kernel validation problems found");
    }
    ok
}
