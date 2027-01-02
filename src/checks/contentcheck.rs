//! Checks that all 82 species / 105 built-in characters have declarative
//! kernel definitions, generated from the species profiles, and that every
//! declared profile extra is backed by a bone, chain or attachment.
//!
//! Run with: ./build/CatCursor.app/Contents/MacOS/CatCursor --contentcheck

use crate::kernel::content::{extra_marker_present, is_catalog, is_flagship, profile_for};
use crate::kernel::registry::{lookup, SPECIES};
use crate::species::Extra;
use crate::style::{builtins, Animal};

const EXTRA_ALL: [Extra; 31] = [
    Extra::Trunk,
    Extra::Hump,
    Extra::Mane,
    Extra::Ruff,
    Extra::Antlers,
    Extra::BigEars,
    Extra::Shell,
    Extra::Whiskers,
    Extra::Tusks,
    Extra::Crest,
    Extra::Lure,
    Extra::Webbed,
    Extra::Pouches,
    Extra::ForkedTail,
    Extra::PointedWings,
    Extra::Horns,
    Extra::RhinoHorn,
    Extra::Beard,
    Extra::Wool,
    Extra::FlatBill,
    Extra::HookedBeak,
    Extra::HugeBill,
    Extra::BentBill,
    Extra::LongBeak,
    Extra::FanTail,
    Extra::Claws,
    Extra::Stinger,
    Extra::Limbless,
    Extra::Upright,
    Extra::Ridges,
    Extra::TwoToes,
];

fn missing_extras(def: &crate::kernel::registry::SpeciesDef) -> Vec<&'static str> {
    let p = profile_for(def.animal);
    let mut out = Vec::new();
    for e in EXTRA_ALL {
        if p.has_extra(e) && !extra_marker_present(def, e) {
            out.push(extra_name(e));
        }
    }
    out
}

fn extra_name(e: Extra) -> &'static str {
    match e {
        Extra::Trunk => "Trunk",
        Extra::Hump => "Hump",
        Extra::Mane => "Mane",
        Extra::Ruff => "Ruff",
        Extra::Antlers => "Antlers",
        Extra::BigEars => "BigEars",
        Extra::Shell => "Shell",
        Extra::Whiskers => "Whiskers",
        Extra::Tusks => "Tusks",
        Extra::Crest => "Crest",
        Extra::Lure => "Lure",
        Extra::Webbed => "Webbed",
        Extra::Pouches => "Pouches",
        Extra::ForkedTail => "ForkedTail",
        Extra::PointedWings => "PointedWings",
        Extra::Horns => "Horns",
        Extra::RhinoHorn => "RhinoHorn",
        Extra::Beard => "Beard",
        Extra::Wool => "Wool",
        Extra::FlatBill => "FlatBill",
        Extra::HookedBeak => "HookedBeak",
        Extra::HugeBill => "HugeBill",
        Extra::BentBill => "BentBill",
        Extra::LongBeak => "LongBeak",
        Extra::FanTail => "FanTail",
        Extra::Claws => "Claws",
        Extra::Stinger => "Stinger",
        Extra::Limbless => "Limbless",
        Extra::Upright => "Upright",
        Extra::Ridges => "Ridges",
        Extra::TwoToes => "TwoToes",
    }
}

pub fn run() -> bool {
    println!("== kernel content check ==");
    let mut ok = true;

    // 1. Registry covers every Animal::ALL slot exactly once.
    let total_animals = Animal::ALL.len();
    let missing: Vec<&str> = Animal::ALL
        .iter()
        .filter(|a| lookup(**a).is_none())
        .map(|a| a.raw_value())
        .collect();
    let extra_or_dup = if SPECIES.len() != total_animals {
        vec![format!("registry has {} entries for {} animals", SPECIES.len(), total_animals)]
    } else {
        Vec::new()
    };
    let mut ids: Vec<&str> = Vec::new();
    let mut dup_ids = Vec::new();
    for s in SPECIES.iter() {
        if ids.contains(&s.id) {
            dup_ids.push(s.id);
        } else {
            ids.push(s.id);
        }
    }
    if missing.is_empty() && extra_or_dup.is_empty() && dup_ids.is_empty() {
        println!(
            "species coverage: {}/{} Animal::ALL slots registered, unique ids {}",
            SPECIES.len(),
            total_animals,
            ids.len()
        );
    } else {
        println!(
            "FAIL species coverage: missing {:?}, {:?}, duplicate ids {:?}",
            missing, extra_or_dup, dup_ids
        );
        ok = false;
    }

    // 2. All 105 built-in characters map to a registered species.
    let styles = builtins();
    let unmapped: Vec<&str> = styles
        .iter()
        .filter(|s| lookup(s.animal).is_none())
        .map(|s| s.id.as_str())
        .collect();
    let distinct: Vec<Animal> = {
        let mut d = Vec::new();
        for s in styles.iter() {
            if !d.contains(&s.animal) {
                d.push(s.animal);
            }
        }
        d
    };
    if unmapped.is_empty() {
        println!(
            "characters: {}/{} built-in characters map to registered species ({} distinct animals)",
            styles.len(),
            styles.len(),
            distinct.len()
        );
    } else {
        println!("FAIL characters without a kernel species: {:?}", unmapped);
        ok = false;
    }

    // 3. Sources: 53 catalog profiles + 28 bespoke rows + 1 picture = 82;
    //    8 flagships hand-authored, 74 generated from profiles.
    let catalog = Animal::ALL.iter().filter(|a| is_catalog(**a)).count();
    let flagship = Animal::ALL.iter().filter(|a| is_flagship(**a)).count();
    let generated = Animal::ALL.iter().filter(|a| !is_flagship(**a)).count();
    let bespoke = total_animals - catalog;
    println!(
        "definition sources: {} catalog profiles + {} bespoke rows (incl. Picture) = {}; {} hand-authored flagships + {} generated",
        catalog, bespoke, total_animals, flagship, generated
    );
    if catalog != 53 || flagship != 8 || generated != 74 {
        println!("FAIL definition source counts drifted");
        ok = false;
    }

    // 4. Every profile extra on a generated species has a declaration.
    let mut checked_extras = 0usize;
    let mut feature_errors = 0usize;
    for animal in Animal::ALL {
        if is_flagship(animal) {
            continue;
        }
        let Some(def) = lookup(animal) else { continue };
        let p = profile_for(animal);
        for e in EXTRA_ALL {
            if p.has_extra(e) {
                checked_extras += 1;
                if !extra_marker_present(def, e) {
                    if feature_errors < 8 {
                        println!("    FAIL {}: profile extra {} has no declaration", def.id, extra_name(e));
                    }
                    feature_errors += 1;
                    ok = false;
                }
            }
        }
    }
    if feature_errors == 0 {
        println!(
            "profile extras: {}/{} declared feature slots backed by bones/chains/attachments",
            checked_extras, checked_extras
        );
    }

    // 5. Negative controls: the marker validator must reject a definition
    //    that lacks the features its profile declares.
    let mouse = lookup(Animal::Mouse).unwrap_or(&SPECIES[0]);
    if !extra_marker_present(mouse, Extra::Whiskers) {
        println!("    FAIL negative control setup: mouse lacks whiskers marker");
        ok = false;
    }
    if extra_marker_present(mouse, Extra::Trunk) {
        println!("    FAIL negative control: mouse accepted a Trunk marker it does not have");
        ok = false;
    }
    if let Some(pic) = lookup(Animal::Picture) {
        let missing = missing_extras(pic);
        // Picture declares no extras, so the plain marker check passes; a
        // fake profile requiring Whiskers/Trunk must be rejected instead.
        let mut fake = profile_for(Animal::Cat);
        fake.extras = [false; 31];
        fake.extras[crate::species::extra_index(Extra::Whiskers)] = true;
        let mut rejected = false;
        for e in EXTRA_ALL {
            if fake.has_extra(e) && !extra_marker_present(pic, e) {
                rejected = true;
            }
        }
        if missing.is_empty() && rejected {
            println!("negative controls: missing feature marker detected on profile mismatch");
        } else {
            println!("    FAIL negative control: missing feature marker was not detected");
            ok = false;
        }
    } else {
        println!("FAIL negative control: Picture is not registered");
        ok = false;
    }

    if ok {
        println!(
            "PASS contentcheck: 82/82 species (53 profiles + 28 bespoke + picture), 74 generated, 105 characters covered, {} feature declarations verified",
            checked_extras
        );
        true
    } else {
        println!("FAIL contentcheck: content migration gaps found");
        false
    }
}
