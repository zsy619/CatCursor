# The regression fence

Every check is a measurement, not an opinion. `./regress.sh` runs the whole
fence; `--system` adds the checks that write to the user's own system
preferences.

A plain `./regress.sh` runs **29 checks** (30 output lines, one of them the
skip notice for the pointer checks). With `--system` it runs **33**, and
that is the full fence.

## Running it

```sh
./build.sh          # build/CatCursor.app
./regress.sh        # the safe checks
./regress.sh --system   # adds the pointer checks (they restore the pointer on exit)
```

The binary under test is `./build/CatCursor.app/Contents/MacOS/CatCursor`,
so the app bundle must be built first.

## The checks

| Check | What it measures |
| --- | --- |
| `layoutcheck` | the Rust `Prim`/`Uniforms` structs and the Metal shader agree field for field |
| `framingcheck` | every character is framed correctly in its crop |
| `anatomy` | every character matches the anatomy of its species |
| `skeletoncheck` | the kernel registry (82 species; max 388 bones / 2,328 DOF jellyfish, 386 chain bones) is acyclic, chains parent-to-child, morphology/motion valid; negative controls reject broken fixtures |
| `contentcheck` | all 82 `Animal::ALL` slots registered (53 catalog profiles + 28 bespoke rows + Picture), 105/105 built-in characters mapped, 74 generated + 8 flagship definitions, 64 profile-extra declarations backed by bones/chains/attachments; negative control rejects a missing feature marker |
| `rangeofmotion` | kernel skeletons sweep their limits with finite FK and preserved bone lengths; cat legacy shadow bridge error ≤ 1e-3 |
| `motioncoverage` | 82 species × 21 acts × 5 contexts = **8,610 cells** of the layered motion stack run finite, within limits and distinct per act |
| `contactcheck` | planar-footed species plant paws via analytic IK (slip ≤ 0.5 units/s, residual ≤ 0.05), Run has flight phase, Ledge context valid |
| `blendcheck` | all 21×21 act transitions cross-fade within per-frame continuity thresholds; deterministic replay; hard-cut negative control detected |
| `secondarycheck` | spring-chain dynamics: 384 links max (jellyfish), 10 flexible chain kinds (tail, ear, tentacle, wing, fin, antenna, trunk, mane, whisker, plume), cat tail lag 79 ms, tentacle propagation +11 ms, stable dt 1/15…1/120, impulse decays, NaN/invalid-spring/huge-impulse negative controls |
| `renderregistry` | render model registry: 12/12 primitive kinds, 10 materials, 15 patterns (14 legacy + 1 new), 540 material×pattern recipes and 10 ordered layers all have shader branches and render visible pixels through Metal; legacy 29 parts / 14 patterns baseline; 8 fault-injection negative controls |
| `undulate` | every swimming body undulates |
| `multileg` | the many-legged animals walk in alternating sets |
| `stance` | every stance is the stance of its species |
| `hooves` | every hoofed animal has the right foot |
| `features` | every declared feature is actually drawn |
| `air` | every jumping animal leaves the ground |
| `uicheck` | the palette swaps over as a whole |
| `uicolors` | the interface takes every colour from the palette |
| `uilayout` | the control centre lays out without overlapping at 1100×760 and 980×700, including the scrolled bottom of the style editor (trait chips + genome sliders) and the expanded 21-act + 4-reaction picker; runs in an isolated `CATCURSOR_DIR` so a running installed app cannot short-circuit it |
| `bench-live` | a live frame fits in 16.6 ms |
| `measure` | no character has visible foot slip |
| `bench` | every character draws inside a frame |
| `logictest` | 62 follower and model behaviour checks (incl. genome round-trip, older/newer `styles.json` compatibility, genome preview overlay) |
| `dumpmenu` | the status menu builds |
| `petmouse` | the overlay ignores the mouse |
| `selftest` | scripted-pointer snapshots |
| `snapstudio` | the control centre renders to a picture |
| `cargotest` | the Rust unit tests |

`--system` adds `pointercolor`, `pointerspeed`, `cursorimage` and
`pointersize`. These write to `com.apple.universalaccess` and put the
pointer back on exit; the script installs an `EXIT` trap so an interrupted
run still restores it.

## Conventions

- Every check prints lines that begin with `PASS` or `FAIL`. The script
  greps for `^(PASS|FAIL|characters with)` and takes the last one as the
  summary, so a check must not print those prefixes for anything else.
- `logictest` counts lines instead: zero `FAIL` lines means it passed.
- A check that needs its own settings gets its own `CATCURSOR_DIR`
  directory under `/tmp`, so a test never touches the real ones.
  → `CATCURSOR_DIR=/tmp/catcursor-logictest <bin> --logictest`
- `uilayout` also needs an isolated `CATCURSOR_DIR` while an installed app is running: the instance lock would otherwise make it exit 0 silently before the audit timer fires.
- Checks live in `src/checks/<name>.rs`, one module per check, declared in
  `src/checks.rs`.

## Layout check details

`layoutcheck` parses the shader out of `src/renderer.rs` and the structs
out of `src/rig.rs` **as source text**. Two lines must stay verbatim in the
shader string:

```
struct Prim { float4 a, b, sh, up, info, bb; };
struct U { float4 view, headC, headF, headL, headU, fur, fur2, eye, pupil, outline, line, inner, acc, p1, p2, p3, p4, bbox, viewport; };
```

→ [[codebase/objc2-gotchas]] for what happens when they drift.
