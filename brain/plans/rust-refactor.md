# The Rust rewrite plan

Status: done. The Rust tree replaced the Swift one; the acceptance gate was
the full regression fence going green with no feature removed.

## Goal

Rebuild CatCursor in Rust with no feature loss: every character, every
action, the system-pointer controls, the perching, the yarn ball, the
sprite-sheet export, the four-page control centre, the sounds, the global
shortcut, the login item and the whole check suite.

## Approach

1. **Write the contract first.** `PORT_SPEC.md` fixes the naming rules and
   the API every module must expose, so several people can write
   subsystems in parallel without stepping on each other.
2. **Port in dependency order.** Shared data (math, style, species,
   catalogue) → animation (pose, rig, rig profile) → drawing (renderer,
   effects, still, cat view) → application (model, overlay, follower,
   system integration) → interface (control centre) → checks.
3. **Prove the numbers.** The rig was compared against a compiled Swift
   reference, field by field, rather than eyeballed.
   → [[codebase/rust-port]]
4. **Keep the Swift names.** So the two trees could be diffed while the
   port was in flight.
5. **Rewrite the UI in AppKit.** SwiftUI was the one thing with no Rust
   equivalent; that was the largest single piece of work.

## Acceptance

- `./regress.sh` — every check green.
- The Swift tree deleted, so the Rust tree is the only product.
- The status menu, the control centre, the hotkey, the login item and the
  export paths all present.

## Outcome

- 21 checks green, plus 4 more under `--system` (see
  [[codebase/regression-suite]]).
- ~33,800 lines of Rust against ~13,400 lines of Swift.
- The Swift sources are removed from the tree; `git log main` still has
  them if they are ever needed for reference.

## Follow-ups

- `src/rig_profile.rs` carries an `ordered_extras` table that has to be
  updated by hand when a species is added.
  → [[codebase/species-and-styles]]
- The `rust` branch is not yet merged into `main`; `main` still points at
  the last Swift commit.
- `scratch/` holds the old data generators and the Swift backup but is
  gitignored, so it is local only.
