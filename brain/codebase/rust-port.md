# The Rust rewrite

Scope: rebuild the whole app in Rust with no feature loss. The Swift tree
(`Sources/`, ~13,400 lines over 44 files) was deleted afterwards; `git log`
on `main` still has it.

## How it was done

- `PORT_SPEC.md` at the repo root is the porting contract: naming rules,
  the shared-module API, and the cross-module contracts for every subsystem.
- The port ran as several parallel subagents, one per subsystem, each
  writing only its own files.
- Swift names were kept verbatim (`#![allow(non_snake_case)]` is
  crate-wide) so the trees could be compared line by line.
- Swift stored properties became `pub` fields, Swift computed properties
  became same-named methods, Swift free functions became `pub fn`.

## What the Swift tree taught us

- `Rig.swift` + `RigProfile.swift` were validated by compiling the Swift
  originals and the Rust port side by side and comparing every primitive
  and uniform: ~3.5 M records, zero differences above 1e-3, worst 3.1e-5
  (f32 rounding).
- That comparison found six real porting defects (missing `side:` on ear
  and wing segments, an ordered-extras array flattened into a bit set, a
  Swift operator-precedence quirk in the kangaroo hind leg, a closure that
  captured a mutated local, and a wrong default `up:` vector on the seahorse
  tail).
- `SpeciesProfile.extras` is a bit set in Rust but an ordered array in
  Swift. Drawing order depends on it, so `rig_profile.rs` keeps an
  `ordered_extras(animal)` table mirroring `SpeciesData`. If a species is
  added, that table needs the same row.

## Where the port had to differ

- SwiftUI has no Rust equivalent, so the control centre was rewritten in
  AppKit (`src/studio.rs`, ~6,800 lines).
- `ObservableObject` / `@Published` have no equivalent, so `Model` exposes
  plain public fields and `set_*` methods that write straight through.
- Rust has no inherent associated types, so `Palette` is a module and
  `Palette::HSV` is a module-level type.
- `NSColor` is not `Send`/`Sync`, so the palette stores plain RGB triples
  and converts to `NSColor` at the point of drawing.
- `objc2` requires `unsafe` for every Objective-C call, and
  `MainThreadMarker::new_unchecked()` is used for main-thread work.

## Cost

- Rust tree: ~33,800 lines across `src/` (about 20 modules plus 19 check
  modules), against ~13,400 lines of Swift.
- The bulk of the growth is AppKit control code that SwiftUI used to
  provide, plus the explicitness Rust requires about optionals and
  threading.

## Branch state

- `rust` branch holds the Rust tree. `main` still points at the last Swift
  commit (`1b7faf4`).
- See [[codebase/regression-suite]] for the acceptance gate and
  [[plans/rust-refactor]] for the plan.
