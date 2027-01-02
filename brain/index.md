# CatCursor Knowledge Base

macOS desktop cursor pet. Rust + AppKit + Metal. Rebuilt from a Swift original
during 2026-12-30 → 2027-01; the Swift tree (`Sources/`) was deleted afterwards.

## Index

### Principles
- [[principles]] — index of the engineering rules that hold across the project
- [[principles/measured-not-opined]] — every claim about the drawing is a check
- [[principles/layout-is-a-contract]] — the CPU/GPU boundary must be verified
- [[principles/features-are-data]] — a declared feature must actually be drawn
- [[principles/one-design-system]] — every interface colour comes from the palette
- [[principles/keep-swift-names]] — porting keeps the original names

### Codebase
- [[codebase]] — index of the project-specific notes
- [[codebase/architecture]] — module map and what each file owns
- [[codebase/rust-port]] — how the Swift→Rust port was done and what it cost
- [[codebase/regression-suite]] — the regression fence and how to run it
- [[codebase/objc2-gotchas]] — objc2 0.6 / AppKit / Metal traps hit while porting
- [[codebase/build-and-release]] — build, bundle, disk image, Homebrew formula
- [[codebase/species-and-styles]] — how characters, species and sounds are declared

### Plans
- [[plans]] — index of the plans
- [[plans/rust-refactor]] — the Rust rewrite plan and its outcome
- [[plans/expression-100x]] — 100× animal look / animation capability proposal (no code changes yet)
