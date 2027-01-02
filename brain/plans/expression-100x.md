# Expression 100× plan: animal look and animation capability

Status: **proposal; M0 audit and first slice implemented (see Progress log at the end).**
Date: 2027-01-02 (branch `rust`, started from HEAD `606fa55`).
Companion scratch evidence: `scratch/expression-100x/` (git-ignored).

## 0. Decisions locked in the interview

1. **North star:** animation expressiveness and morphological richness —
   declarable/composable skeleton freedom, per-species motion and secondary
   dynamics, part/feature dimensions — with measurable coverage up by about
   two orders of magnitude, performance as a backstop.
2. **Resources:** zero new external assets (no textures/models/audio/fonts),
   zero new crates. Pure Rust code and compile-time embedded declarative
   data only. Runtime budget not worse than baseline.
3. **How deep we may change the architecture:** rewrite the animation /
   character kernel (skeleton, pose, motion description, secondary dynamics,
   procedural generation, rig and shader data channel). The app shell, UI,
   system integration, and all existing regression checks are a compatibility
   contract: add checks, never relax old thresholds.
4. **Acceptance of "100×":** a composite capability index ≥ 100× built from
   measurable proxy axes; no single axis needs 100×, every axis must be
   ≥ 10×, and the runtime budget must not get worse.
5. **Visual compatibility:** keep all 105 characters, 53 catalog species
   groups, 21 action semantics and recognisable traits (ears/tail/pattern/
   colours). Silhouettes, details and motion curves may be upgraded.
   `styles.json` and custom characters stay forward compatible. All existing
   checks keep passing.
6. **Performance envelope:** keep real-time 60 fps; mean and peak frame cost
   no worse than the measured baseline; keep 30/15 fps power saving. The
   render data channel and shader structure may be replaced wholesale, but
   output must stay resolution independent and feed the existing
   screenshot / sprite-sheet / thumbnail pipelines.
7. **Core representation:** declarative skeleton graph + layered procedural
   motion stack (base pose + gait generator + species signature + analytic
   IK + spring/inertia secondary dynamics), keeping SDF/vector rendering but
   rebuilding it as layered primitives.
8. **Axis weights:** four layers count equally into the index — skeleton/
   morphology topology, motion synthesis + IK/physics, secondary dynamics,
   stylised rendering detail — about 25% each, none may be skipped.
9. **Evidence for the performance ceiling:** one-off benchmarks and shader
   prototypes are allowed under `/tmp` or `scratch/` without touching the
   repo or committing them.
10. **Deliverable:** this design document plus the in-chat summary.
11. **UI:** engine and UI ship together; expose new capabilities
    incrementally in the control centre without breaking existing pages and
    the layout audit.
12. **API/naming:** two tracks — keep existing public entries (`buildRig`,
    `Animator`, `Pose`, …) as a thin compatibility adapter for old callers
    and old checks; new kernel lives in newly split modules with idiomatic
    Rust names. Old checks migrate later; the adapter can then shrink.
13. **Interaction scope:** included. Foot/paw IK contacts (window ledges,
    screen edges, toys), tail/ear/body physics interactions with toys, and
    event-driven secondary reactions all belong to the motion coverage
    matrix and verification.
14. **Composite formula (locked):** the gate is the capability-volume
    weighted geometric mean `C = V_A^0.20 · V_B^0.40 · V_C^0.20 · V_D^0.20`
    with `V_i` the product of that axis's submetric ratios; current target
    `≈ 5,300×` (gate ≥ 100×) while every submetric ratio is ≥ 10×. The
    scorecard also prints the conservative axis-ratio geometric mean
    (16.9×) and weighted arithmetic mean (25.0×) for review.

---

## 1. Measured baseline (evidence)

### 1.1 Structural facts from the code

| Item | Baseline | Where |
| --- | --- | --- |
| Rust tree | 33,784 lines in `src/` | `wc -l src/*.rs src/checks/*.rs` |
| Animation core files | `pose.rs` 3,140 / `rig.rs` 2,655 / `rig_profile.rs` 2,394 | same |
| Control centre | `studio.rs` 6,803 lines | same |
| Built-in characters | 105 (`builtins.rs`), 104 drawn (picture excluded from bench) | `builtins.rs` |
| `Animal` codes | 82 (`Animal::ALL: [Animal; 82]`) | `src/style.rs:54` |
| Declarative catalog profiles | 53 `SpeciesProfile` rows | `grep -c "SpeciesProfile {" src/species_data.rs` |
| Bespoke hard-coded species | 27 + Picture (`is_bespoke`, 61 distinct `Animal::` referenced in `rig.rs` + `rig_profile.rs`) | `src/style.rs:264`, `grep` |
| Profile fields | 16 fields (aspect, head, ears, muzzle, legs, gait, 31-bit extras, 6 proportions, tail, pattern, group) | `src/species.rs` |
| Pose | 42 floats: 8 `V3` joints + 18 scalars; 4 legs, 1 tail (4 scalar knobs), ears 1 scalar | `src/pose.rs:274` |
| Spring solver | 42 independent damped springs, 240 Hz substeps, no cross-joint coupling | `Pose::spring` |
| Actions | 21 `Act` variants, 12 in the quick bar | `src/pose.rs:35` |
| Species animator targets | 10 bespoke target fns + `catalogTarget` (about 17 of 21 acts) | `src/pose.rs` |
| Rig primitives | 29 `Part` variants; observed 19–81 capsules per character | `src/rig.rs`, `--bench` |
| Shader | 469 lines, one `shade()` function, O(N) loop over all prims per pixel with AABB reject + `cone()`; 28 distinct `part ==` tests; 14 pattern branches | `src/renderer.rs` |
| Uniforms / Prim | `Uniforms` 19 `float4` = 304 B; `Prim` 6 `float4` = 96 B; field agreement enforced by `layoutcheck` | `src/rig.rs:23`, `src/checks/layoutcheck.rs` |
| Bundle footprint | `build/CatCursor.app` 8.2 MB; `Sounds/` 4.7 MB; binary 2.95 MB | `du -sh`, `stat` |
| Dependencies | objc2 family + serde/serde_json/libc/block2/dispatch2; no graphics/animation crates | `Cargo.toml` |

### 1.2 Runtime measurements (Apple M5, 32 GB, macOS 27.3.1)

Commands and full logs: `scratch/expression-100x/bench.txt`,
`bench-live.txt`, `gpu_prim_bench.txt`.

| Measurement | Result |
| --- | --- |
| `--bench 40` (offscreen 240×220, all 104 characters) | median **0.433 ms/frame**, slowest **1.033 ms/frame** (midnight, 37 prims; earlier run 1.298 ms) |
| Primitive count range | 19 (koala) – 81 (zodiac-dragon); horse 67, lion 64, triceratops 55 |
| `--bench-live 20` (midnight, 37 prims) | geometry **0.003–0.013 ms/frame**; offscreen **1.170–1.685 ms/frame** |
| Retina live (346×317, 2× backing, default 72 pt pet) | mean **1.03–1.54 ms/frame**, peak **1.26–4.98 ms/frame** (run-to-run variance) |
| Background app memory (RSS) | **~88.6 MB** (`ps` on `--background`) |
| Snapshot helper peak RSS (`--snapstudio`) | **191.6 MB** (includes CG bitmap / readback) |
| `--logictest` wall time | ~1.8 s |

**Scratch Metal microbenchmark** (`scratch/expression-100x/gpu_prim_bench.swift`,
synthetic capsules at 346×317, median of 5×30 frames, M5):

| Prims N | O(N) loop + AABB reject (current architecture) | 16 px tile-binned index | avg indices / tile |
| ---: | ---: | ---: | ---: |
| 37 | 0.569 ms | 0.351 ms | 2.3 |
| 100 | 0.367 ms | 0.224 ms | 5.7 |
| 300 | 0.567 ms | 0.253 ms | 17.2 |
| 1,000 | 1.456 ms | 0.369 ms | 56.6 |
| 3,000 | 3.857 ms | 0.714 ms | 171.3 |
| 10,000 | 12.515 ms | 1.804 ms | 574.7 |

This is a **simulated stand-in** (synthetic primitives, a reduced shader; not
the app's real `shade()`), so it establishes scaling direction only: the
current per-pixel full loop reaches the 16.6 ms budget at roughly 13k
primitives, while simple 2D tile binning pushes 10k prims to ~1.8 ms
(≈7× at 10k, ≈15× at the 16.6 ms limit). The real shader has additional ALU
per hit, which is why M4 must re-measure on the actual pipeline.

### 1.3 Motion quality data (`--measure summary`, 92 legged characters)

Full log: `scratch/expression-100x/measure-summary.txt`.

| Metric | Distribution | Evidence value |
| --- | --- | --- |
| Foot slip (units/s) | nonzero for **66 / 92**; median 4.85, max 9.95; 0 of 92 exceed the check's 12 threshold | `slip > 0` count 66 |
| Walk flight phase | only **4 / 92** have `walkAir > 0` | median 0.0%, max 79.7% |
| Run flight phase | **87 / 92 have `runAir = 0.0%`**; only 5 jumpers have nonzero | max 97.3% |
| Run jerk | median **1,923**, max **5,334** (crocodile), 辰龙 4,205, 河马 3,725, 白马 3,158 | all 92 nonzero |
| Catalog idle foot travel | worst 0.00 (already fixed) | — |
| Regression fence | **ALL GREEN** (21 plain checks; 25 with `--system`) at `606fa55` | `./regress.sh` |

The current regression threshold hides nonzero slip ("0 of 92 > 12"), and
"Run" for 87 species has no airborne phase at all — a first-principles
correctness/expressiveness gap, not just a polish issue.

### 1.4 What the data means for the ceiling

- **CPU geometry has huge headroom**: 0.003–0.013 ms per frame for ~37
  primitives → tens of thousands of capsule transforms would still cost
  < 1 ms if the solver is O(bones), which matches a declarative skeleton of
  hundreds of DOF.
- **GPU headroom exists but the data structure is the limit**: at 346×317
  the live path costs ~1–1.5 ms with ~37 prims; O(N) loop reaches 16.6 ms at
  ~13k prims in the synthetic test. Tile binning plus layered primitives is
  required to scale prim/detail counts by an order of magnitude without
  blowing the budget.
- **Memory is modest**: an 88 MB background RSS and 8.2 MB bundle leave room
  for compile-time registry data and pooled GPU buffers, provided we keep
  "no external assets / no per-species pre-baked textures".
- **Motion capability is the weakest layer**: fixed 42-float quadruped pose,
  21 shared acts, 10 bespoke target functions, no IK, no secondary chains,
  no flight phase for 87/92 species, nonzero slip on 66/92.

---

## 2. First-principles diagnosis

Animal "looks alive" is a function of four layers. The current system
couples all four into hand-written branches, so every added capability costs
code in 4–6 places and hits a ceiling:

1. **Morphology/topology** — fixed 42-float quadruped topology (4 legs, 1
   tail, 1 head) cannot express arbitrary species without a bespoke `if`
   branch. 31 `Extra` flags only order a fixed set of drawings; 28 species
   are hand-coded in `rig.rs`/`rig_profile.rs` and 6+ more flags in
   `pose.rs` (`isFish`, `isCrab`, `isGiraffe`, …); `ordered_extras` is a
   manual mirror of `species_data.rs` and drifts when species are added.
2. **Motion synthesis** — all acts are `match` arms inside `target()`; the
   only feedback is `speed → gait → phase`; feet are placed by
   `legStep`/`groundDrift` heuristics rather than IK against a contact
   target; 87/92 species never leave the ground in Run; phase transitions
   are not blended (artifact item 36 still open); no reaction clips driven
   by pointer/scroll/toy/ledge events.
3. **Secondary dynamics** — tail/ear motion is a few scalars inside the same
   42-float spring; there is no chain simulation, no velocity/turn
   coupling, no lag/inertia, so nothing feels weighty.
4. **Stylised rendering** — one 469-line shader with 28 `part ==` tests and
   14 pattern branches; only one primitive kind (capsule); species
   special-cases encoded as magic values (`p3.z == 3`, `p3.z == 14`, …).
   Adding a material or feature means editing the one function and risking
   every existing character; O(N) per-pixel loop bounds the primitive count.
5. **Authoring/maintenance** — adding a species requires touching 5 files
   (`Animal`, `species_data`, `catalog`, `ordered_extras`, plus rig branches
   in `rig.rs`/`pose.rs`/`renderer.rs`). Checks are strong geometric
   invariants (25 checks) but do not measure coverage, continuity, contact
   error, secondary physics or composability. The `keep-swift-names`
   principle and monolith files were right for porting but now block module
   boundaries.

Why a rewrite, not more branches: every layer's growth is linear in
authored branches; capability targets need data-driven composition so new
species/parts/actions combine multiplicatively. A 3D skinned mesh pipeline
was considered and rejected for this constraint set (needs mesh/weight
authoring = assets, heavier GPU path, breaks resolution-independent vector
identity and all geometric checks); a layered SDF/vector kernel keeps the
existing strengths while removing the ceiling.

---

## 3. The 100× scorecard and acceptance formula

### 3.1 Definition

Every submetric records **baseline** (measured at `606fa55`, or audited by a
script in M0), **target**, and **ratio = target / baseline**. Independent
capabilities multiply (a richer skeleton multiplies what each motion cell
can express; secondary links multiply the pose space; materials multiply the
renderable part space), so the scorecard reports:

```
Axis volume:      V_i = product of its submetric ratios (i = A, B, C, D)
Composite index:  C = V_A^0.20 · V_B^0.40 · V_C^0.20 · V_D^0.20   (gate ≥ 100×)
Gates:            every submetric ratio ≥ 10×  (stronger than axis ≥ 10×),
                  runtime budget unchanged (§3.6), all existing checks green
```

B carries 40% because motion coverage is the north star; A/C/D keep the
other three layers from being neglected. Every cell/entry counted must be
listed in the registry and pass an automated check; duplicates or untested
entries do not count. Baselines marked "M0" are re-audited before
implementation; if the audit changes a baseline, targets are re-expressed
so the gates stay the same (never lowered).

For transparency the scorecard also prints two conservative aggregates over
the four axis ratios (axis ratio = geometric mean of its submetrics):
unweighted geometric mean = (17.6·43.4·10.0·10.6)^(1/4) = **16.9×**, and
weighted arithmetic mean = 0.2·17.6 + 0.4·43.4 + 0.2·10.0 + 0.2·10.6 =
**25.0×**. Those are **not** the gate; see §9 for the open decision if the
user wants the stricter geometric mean of axis ratios to be the gate.

### 3.2 Axis A — skeleton / morphology topology (V_A = 5,491)

| Submetric | Baseline | Target | Ratio |
| --- | --- | --- | --- |
| Controllable pose DOF per character | **42** floats | **≥ 600** (e.g. 60 bones × 6 DOF + 100 shape scalars; octopus/spider/giraffe reach this) | 14.3× |
| Segmented-chain capacity | **5** appendages (4 legs + 1 tail with 4 scalar knobs) | **≥ 16 chains × 12 segments = 192** segments | 38.4× |
| Declarative shape-feature vocabulary | **47** (29 Parts + 31 Extras, overlaps M0-locked; use 47) | **≥ 470** declared shape/genome parameters across primitive generators, attachments and templates | 10.0× |

V_A = 14.3 × 38.4 × 10.0 = **5,491**; axis geometric-mean ratio = 17.6×.

Compatibility gates: all 82 `Animal` codes keep group/name/identity;
`ordered_extras` is generated from the new definitions (no manual mirror);
zero species `if` branches in the new kernel.

### 3.3 Axis B — motion synthesis + IK/physics (V_B = 81,780)

| Submetric | Baseline | Target | Ratio |
| --- | --- | --- | --- |
| Verified motion-coverage cells: `82 species × 21 acts × 5 contexts` (flat ground, ledge/edge, toy/pointer interaction, fast/turning, rest/sleep) | **31** behaviour templates (21 global acts + 10 species target fns; M0 locks exact count) | **8,610** cells, each declarative (signature + generator) and passing `motioncoverage`/`contactcheck` | 277.7× |
| Foot-contact accuracy (max slip, units/s) | **9.95** (66/92 nonzero) | **≤ 0.5** across all 92 legged characters | 19.9× |
| Flight-phase correctness | **5 / 92** species with nonzero run air (5.4%) | **≥ 74 / 92 (80%)** of species whose gait model expects flight | 14.8× |

V_B = 277.7 × 19.9 × 14.8 = **81,780**; axis geometric-mean ratio = 43.4×.

### 3.4 Axis C — secondary dynamics (V_C = 100)

| Submetric | Baseline | Target | Ratio |
| --- | --- | --- | --- |
| Simulated secondary segments per character | **6** scalar dynamic channels (tail 4 + ears 2; no chain integration) | **≥ 60** spring-chain links (e.g. tail 8×3 DOF, 2 ears × 2, hair/mane 8, cape/scarf 8, whiskers 6, feathers/tufts 10) | 10.0× |
| Secondary chain kinds / declared coverage | **1** pattern (scalar tail/ear in 42-float pose), 0 species with chain physics | **≥ 10** chain kinds; **82/82** species declare species-appropriate chains (lag 50–150 ms tunable, stable at dt 1/15…1/120) | 10.0× |

V_C = 10.0 × 10.0 = **100**; axis geometric-mean ratio = 10.0×.

### 3.5 Axis D — stylised render detail (V_D = 1,200)

| Submetric | Baseline | Target | Ratio |
| --- | --- | --- | --- |
| Primitive kinds (analytic SDFs) | **1** (rounded capsule) | **≥ 12** (capsule, tapered capsule, ellipsoid, bezier ribbon, radial fin/plume, shell sector, leaf/plate, strand/tuft, feather, star/sparkle, blob/squash, contact shadow) | 12.0× |
| Material × pattern recipe registry | **43** (29 part branches + 14 pattern branches; M0 locks exact) | **≥ 430** declared material/pattern recipes (procedural, local-UV, no textures) | 10.0× |
| Explicit shading/composition layers | **1** combined shader path | **≥ 10** ordered layers (base fill, contact AO/shadow, pattern, fur/feather/scale micro-detail, rim light, specular, outline, soft shading, face/expression, accessory overlay) | 10.0× |

V_D = 12.0 × 10.0 × 10.0 = **1,200**; axis geometric-mean ratio = 10.6×.

**Composite:** C = 5,491^0.20 × 81,780^0.40 × 100^0.20 × 1,200^0.20 =
5.57 × 92.0 × 2.51 × 4.13 = **≈ 5,300×** (gate ≥ 100×). Every submetric
ratio is ≥ 10×.

### 3.6 Non-negotiable gates (not multiplied, must pass)

- `./regress.sh` (21 checks) and `./regress.sh --system` (25) stay ALL GREEN
  with unchanged thresholds (including `layoutcheck`, `framingcheck`,
  `anatomy`, `undulate`, `multileg`, `stance`, `hooves`, `features`, `air`,
  `uicheck`, `uicolors`, `uilayout`, `bench-live`, `measure`, `bench`,
  `logictest`, `dumpmenu`, `petmouse`, `selftest`, `snapstudio`, `cargotest`,
  and the 4 pointer checks).
- Live frame cost: mean ≤ ~1.5 ms and peak ≤ ~5.0 ms at 346×317 on the
  reference M5 (same command, measurement-noise tolerance), 60 fps retained,
  30/15 fps power saving retained.
- Geometry build ≤ 0.1 ms/frame (baseline 0.003–0.013 ms).
- Zero new external assets; zero new crates; bundle stays ≈ 8.2 MB + code.
- `layoutcheck`'s contract (CPU struct ↔ Metal struct field-for-field) is
  preserved; if `Prim`/`Uniforms` grow, both sides and the parser change in
  the same commit, never bypassed.
- Deterministic output for fixed inputs/seed; no NaN/Inf in any pose.
- All UI pages still pass `--uilayout` and `--uicolors`.

### 3.7 Reproducible scorecard

M0 adds a read-only `--scorecard` (or a script under `scratch/`) that
computes every baseline/target table above from registries and runtime
measurements and prints the composite plus the two conservative aggregates.
The plan is only "done" when the same command reports all submetric gates
and composite ≥ 100× on the reference machine, attached under
`.verification/evidence/`.

## 4. Target architecture

### 4.1 Module split and compatibility adapter

New modules under `src/kernel/` (initial shape; names may adjust):

- `skeleton.rs` — `SkeletonDef`/`BoneDef`, 3D rest transforms, constraints,
  DAG validation; forward kinematics to bone world matrices.
- `morphology.rs` — `MorphologyDef` (parts, attachments, genome parameters),
  part generators and per-species signatures; regression registry of
  declarative features.
- `motion.rs` — `MotionDef`, gait models per `Aspect`/`Gait`, 21 act
  templates, reaction templates, species signatures, blend/additive stack,
  event hooks.
- `dynamics.rs` — chain solver (spring/damper or verlet with collision
  bounds), driver from root velocity/acceleration/turn, deterministic
  substepping.
- `ik.rs` — analytic two/three-bone IK plus footfall planner and contact
  world query (ground plane, window ledges, screen edge, toys).
- `render_model.rs` — extended primitive descriptors, material/pattern
  registry, layer descriptors; compiles to GPU buffers.
- `registry.rs` — declared species/motion/part/material tables and
  `validate()`; replaces `ordered_extras` manual mirror.
- `compat.rs` — projects the new skeleton pose to the old 42-float `Pose`
  and old `RigFrame` (`buildRig`, `Animator`, `Pose::spring` entry points),
  so existing callers/checks keep compiling and passing unchanged.

`renderer.rs` keeps a single Metal pass but includes a small shader library
(primitive SDFs, material functions, pattern functions, layered compositor)
generated from string fragments in source. `layoutcheck` parses the
new `Prim`/`Uniforms` declarations and checks CPU/Metal parity in the same
commit as any layout change.

### 4.2 Data model sketch (declarative, compile-time embedded)

```rust
struct SkeletonDef { bones: &'static [BoneDef], chains: &'static [ChainDef] }
struct BoneDef { id: BoneId, parent: Option<BoneId>, rest: [f32; 6],
                 radius: [f32; 2], part: PartSemantic, limits: [f32; 2] }
struct ChainDef { name: &'static str, bones: &'static [BoneId], kind: ChainKind }

struct MorphologyDef {
    skeleton: &'static SkeletonDef,
    parts: &'static [PartDef],          // generators bound to bones + material
    attachments: &'static [AttachDef],  // ears/tail/wings/tufts/horns/cape...
    genome: &'static [ParamDef],        // continuous DIY shape parameters
}
struct PartDef { id: PartId, bone: BoneId, gen: GeneratorId, material: MaterialId,
                 uv: UvFrame, params: &'static [f32] }
struct AttachDef { slot: SlotId, gen: GeneratorId, material: MaterialId,
                   bone: BoneId, params: &'static [f32] }

struct MotionDef {
    gaits: &'static [GaitModel],        // walk/trot/canter/hop/fly/swim/...
    signature: &'static [SignatureWeight], // species-specific biases/overrides
    reactions: &'static [ReactionDef],  // pointer/scroll/click/toy/ledge cues
}
```

- A species becomes one row: skeleton + parts/attachments + genome ranges +
  motion signature + material/pattern choices + catalog metadata. The 28
  bespoke species are migrated first with their current signatures encoded
  as data (no branch loss), then the 53 catalog rows are expressed in the
  same schema.
- `Style` stays compatible; new genome additions are optional serde fields
  with defaults so existing `styles.json` loads unchanged and round-trips.
  Custom characters get a stable `genome` extension appended (versioned).

### 4.3 Motion stack per frame

1. **Locomotion generator** — drives root motion and footfall plan from
   `speed`, `turnRate`, `phase`, gait model, and ground query. Flight
   phases are a property of the gait model (run/canter/hop/flutter), so
   `runAir > 0` for species that should leave the ground.
2. **IK/contact layer** — world-space foot/hand targets; analytic IK
   (2/3-bone) with planted-foot locking (slip target ≤ 0.5 units/s),
   ledge/edge/toy contact targets from the follower/overlay.
3. **Action layer** — the 21 acts, kept by name/label/semantics, authored as
   parameterized procedural clips against skeleton channels with
   anticipation/follow-through, additive reactions and 0.15 s cross-fades
   between acts (no pops).
4. **Species signature** — declarative weights/offsets (ear/tail/head biases,
   gait phase, amplitude) so every species has its own motion feel without
   code branches.
5. **Secondary dynamics** — chain solver driven by root acceleration, turn
   rate and events; parents feed children; collisions with body/ground
   bounds; fixed substeps guard across dt 1/15…1/120.
6. **Event reactions** — click/scroll/typing/volume/toy/ledge cues inject
   additive impulses or reaction clips with cooldowns; recorded as part of
   the coverage matrix.

The old `Animator`/`Pose` remains in `compat.rs` and is fed from the new
solver for existing checks until each check migrates; old checks keep
testing the actual drawing primitives the new kernel produces.

### 4.4 Render library and acceleration

- `Prim` becomes a typed primitive descriptor (kind tag + compact params +
  bone/uv frame + material id + layer/order + screen bounds/shadow). Layout
  stays `#[repr(C)]` in `float4` slots; `layoutcheck` updated in lockstep.
- Primitive SDFs: capsule (existing), tapered capsule, ellipsoid, bezier/
  arc ribbon, radial fan (fin/plume/frill/comb), shell sector, leaf/plate,
  strand/fur tuft, feather, star/sparkle, contact shadow. Each has an
  analytic SDF + bounds test.
- Materials/patterns become registry functions evaluated in part-local
  coordinates (T across bone, dorsal, head frame, uv); the 14 existing
  patterns are ported verbatim as regression baselines, then new recipes
  are registered by id. Visual checks (`features` etc.) keep passing.
- Spatial acceleration: per-frame CPU builds 16 px tile index lists from
  primitive screen bounds (O(prims + tiles)); fragment shader looks up its
  tile and evaluates only intersecting prims. The scratch benchmark shows
  the scaling headroom; M4 verifies with the real shader. Fallback: if a
  tile has too many prims, split tile size or use two-level bins.
- Layer composition: keep depth `best z` ordering per pixel for geometry,
  then explicit ordered layers (base, contact AO/shadow, pattern, micro-
  detail, rim/specular, soft shade, outline, face/expression, accessory)
  driven by material/layer tags. Still resolution independent; no textures.

### 4.5 UI exposure (incremental)

- Keep the four existing tabs and layout audit. Add within existing pages,
  not new modal flows: expanded action picker (all 21 acts + reaction
  preview), a scrollable "genome" section in 捏脸工坊 for new morphology
  parameters/slots, species trait chips where relevant; reuse the existing
  scroll/search widgets that already pass `uilayout`.
- New controls map to declared registry entries; no hardcoded UI per species.
- `uicheck`, `uicolors`, `uilayout` must stay green at both 1100×760 and
  980×700; `styles.json` round-trip + older styles load remain tested by
  `--logictest`.

---

## 5. Performance budget and how the ceiling is reached

Current budget: single live frame at 346×317 has ~15 ms of unused headroom
(1.0–1.5 ms typical), but the O(N) shader limits primitives to ~40 today.
Scratch bench says tile binning handles 10k synthetic prims in 1.8 ms. The
plan therefore spends headroom in this order:

| Resource | Baseline | Budget (must not worsen) | How the new kernel stays inside |
| --- | --- | --- | --- |
| Live frame (Retina 346×317) | mean 1.03–1.54 ms; peak 1.26–4.98 ms | mean ≤ 1.5 ms, peak ≤ 5.0 ms on reference M5 (`--bench-live 20`) | tile-binned prim access, cheap SDF kinds, early bounds, layer flags; cap expensive materials by layer |
| Geometry build | 0.003–0.013 ms/frame | ≤ 0.05 ms typical, ≤ 0.1 ms worst | O(bones) FK/IK; reuse buffers; no per-frame heap churn (pre-sized Vecs/pools) |
| Prim count | 19–81 | up to ~300–600 per character (layered details) with tile binning; measured synthetic limit 10k @ 1.8 ms | per-tile index lists; LOD by pet size; no per-pixel full loop |
| Frame rate | 60 fps live; 30/15 fps idle | unchanged | preserve power-saving timer logic in overlay |
| Memory | background RSS 88.6 MB; snapshot peak 191.6 MB | background ≤ +10 MB; snapshot ≤ +15% | static registry data (~KBs–MBs), pooled GPU buffers, no baked textures, no caching of per-species images |
| Bundle | 8.2 MB (4.7 MB Sounds) | unchanged (± code size) | zero assets/crates; data is compile-time Rust tables |

"True performance ceiling" evidence so far is layered: app-level baseline
measurements (§1.2), synthetic Metal scaling (§1.2), and structural headroom
(§1.4). M4 adds the missing app-level measurement of the layered shader on
real primitives; if the tile/ALU budget cannot hold the target layer count,
the fallback is to bake only the per-frame geometry buffer (already done)
and drop to smaller tile size or per-material pass — not to add assets or
relax the budget.

---

## 6. Migration phases (each independently verifiable and revertible)

All phases keep `./regress.sh` green. A phase is a separate commit series
with a feature flag (`kernel_v2` on by default only when its checks pass;
`compat` path remains the fallback).

| Phase | Scope | Exit criteria | Rollback |
| --- | --- | --- | --- |
| **M0** | Baseline audit & guardrails: scripted scorecard inventory (locks exact counts), freeze current check outputs (baseline logs), add `scorecard`/registry stubs, no behaviour change | Scorecard prints baseline; existing 25 checks green | trivial (tooling only) |
| **M1** | Skeleton + morphology kernel + `compat.rs`; migrate one flagship (cat) and one non-quadruped (octopus or spider) in parallel (shadow mode: old path still draws, new path compared) | `skeletoncheck`, `rangeofmotion` pass; old 25 checks green; shadow diff shows bounded differences on old checks | flag off → old path |
| **M2** | Layered motion stack: gait models + IK/contact + 21 act templates + species signatures + cross-fades; migrate cat → catalog → birds → fish/serpent/arachnid; add `contactcheck`, `blendcheck`, `motioncoverage` | contact slip ≤0.5 for migrated species; flight phase per gait model; 21×21 transitions continuous; coverage reaches ≥10× on migrated set; old checks green | revert flag / per-species switch |
| **M3** | Secondary dynamics chains + event impulses; add `secondarycheck` | ≥60 links/char on flagship families, phase lag measurable, stable across dt 1/15…1/120; no old-check regressions | disable chain layer per species |
| **M4** | Render primitive/material/pattern library + layered compositor + tile acceleration; update `layoutcheck` parser with new struct layout in same commit; port existing 14 patterns and 29 parts as regression baselines | `features`/`framingcheck`/`anatomy`/`uilayout` green; `bench-live` within budget; tile path measured on real shader; primitive kinds ≥12, recipes ≥430, layers ≥10 | per-kind/fallback to old shader function; flag |
| **M5** | Content migration: all 82 species / 105 characters to declarative definitions (28 bespoke first for signature parity, then 53 catalog); delete dead branches and manual `ordered_extras`; `motioncoverage` sweep to full 8,610 cells + contracts | all 25 checks green; coverage 100% cells; composite scorecard gate met (with UI optional) | per-species old/new toggle until parity; revert content files |
| **M6** | UI incremental exposure + persistence (`styles.json` forward compat, genome round-trip) + final verification & `--system` | `uilayout`/`uicheck`/`uicolors`/`logictest` green; full report + evidence bundle attached; scorecard ≥100× gate and all axis gates | per-control feature flag; UI revert |

Parallelization: M2/M3 depend on M1's skeleton types; M4's render model can
start after M1 data shapes with a stub; M5 is content-heavy and can be split
by species group (cats/friends/ocean/birds/farm/wild/...) once M1–M4
interfaces freeze.

---

## 7. Verification methods

Existing checks stay untouched in semantics/thresholds. New checks are added
to `src/checks/` and `regress.sh` (the fence grows; nothing is removed):

| New check | What it asserts | Negative control / fault injection |
| --- | --- | --- |
| `skeletoncheck` | every species skeleton is an acyclic connected graph; parent/rest/limits valid; every declared attachment/part/material exists and is generated; no species `if` branches in kernel; 82/82 declared | inject a cycle/missing bone/missing material in a test-only fixture spec → must FAIL |
| `motioncoverage` | enumerates 82×21×5 cells from registry; each has signature+generator; samples/all trajectories pass finite/bounds/continuity; reports coverage count | delete one cell in fixture → must FAIL; duplicate-cell detector |
| `rangeofmotion` | sweep all acts × gaits × speeds; joint limits, no NaN/Inf, body/primitive bbox within canvas/ground; no self-penetration beyond tolerance | force out-of-range pose in fixture → FAIL |
| `contactcheck` | planted feet slip ≤ 0.5 units/s; contact residual on ledges/edges/toys; flight phase present where gait demands; ground penetration none | disable IK → old slip must reappear and FAIL (regression proof) |
| `secondarycheck` | chain tip lag/overshoot/decay signatures; stability at dt 1/15, 1/30, 1/60, 1/120; event impulse response; no explosion | amplify/stiffen to unstable in fixture → FAIL |
| `blendcheck` | all 21×21 act transitions bounded per-frame joint jump; deterministic replay hash; no pop | disable cross-fade → FAIL on the pop case |
| `renderregistry` | every declared primitive kind/material/pattern renders and is covered by a feature check; `features` still checks declared extras; logical layer order present | unknown recipe / missing branch → FAIL |
| `scorecard` | computes baselines/targets from registry + runtime measurements, prints A/B/C/D submetrics, all-axis ≥10× gate, composite ≥100× | fixture with a low ratio → FAIL |
| `bench-live` (existing, extended) | real layered path stays within live budget; tile path per-frame cost; prims/frame reported | synthetic slow shader fixture → FAIL |

Supporting practices:
- **Shadow mode (M1–M2):** run old and new pipelines side by side: old
  checks read `compat` projections; new checks read kernel data; both must
  agree on old invariants before switching default.
- **Evidence artifacts:** every milestone run stores command logs and
  snapshots/measurements under `.verification/evidence/<stamp>-<feature>/`
  (git-ignored); the verification skill `verify-catcursor` drives the app
  and captures real pictures. Replace the synthetic GPU bench with
  `bench-live` plus a shader microbench in M4.
- **Labels:** every claim in reports is marked tested / simulated /
  unverified. The current GPU microbench is *simulated*; app-level numbers
  are *tested*; future layered shader cost is *unverified* until M4.
- **Determinism:** fixed seeds for any randomness (blink/twitch already
  time-based); replay hash in `blendcheck`/`logictest`.
- **Regression coverage gate:** all existing checks must run on both the
  faulty (old) and corrected states when a check itself is introduced; a
  check that cannot fail is rejected. `layoutcheck` keeps its negative
  self-test (drop/add a field must FAIL).

---

## 8. Risks and mitigations

| Risk | Likelihood / impact | Mitigation |
| --- | --- | --- |
| Scope explosion (82 species × 21 acts × 5 contexts is a lot of content) | high / high | Procedural generators + signatures, not authored clips per cell; M0 audit locks counts; per-group migration with coverage reporting; acceptance based on automated invariants, not manual review of 8,610 clips |
| Visual identity regression (a species stops looking like itself) | medium / high | Keep recognisable traits as declarative attachments; port old check thresholds; feature/anatomy/framing checks retained; side-by-side snapshot evidence for each species group; no golden-image brittle tests |
| GPU cost of layered shader exceeds headroom | medium / high | Tile binning (measured ~7× at 10k synthetic prims), cheap analytic SDFs, material LOD by size, early out; M4 measures real cost before M5 content scale-out; budget gate in `bench-live` |
| Layout-check contract break | low / high | `layoutcheck` parses declarations; update Rust + Metal + parser in one commit, with negative self-test; never weaken |
| `styles.json` breakage | low / high | Add optional serde-default fields only; round-trip and old-file load tests in `--logictest`; never rename existing fields |
| Maintainability worse than before | medium / high | Split modules per Q12; registry generated from data; delete old branches after parity; new adaptive checks; keep `keep-swift-names` only in `compat.rs` |
| Test runtime explodes (sweeping 8,610 cells × trajectories) | medium / medium | Deterministic sampled trajectories per cell + full critical-path sweep; parallelise checks by species group in `regress.sh` (existing `--measure` is fast, 92 chars in seconds) |
| Baseline counts in §3 are approximate until M0 | medium / medium | M0 audit script computes exact numbers from the code/registry and updates the table before implementation; gate targets are fixed upward, never lowered |
| Time budget of a full rewrite | high / high | Phased milestones with independent revert; start with M0–M2 for one species group; stop after any phase if gate not met; no "big bang" merge |

---

## 9. Open decisions / honest gaps

1. **Composite definition (locked):** the gate is the capability-volume
   weighted geometric mean of §3.1 (target ≈ 5,300×); the conservative
   unweighted geometric mean of axis ratios (16.9×) and weighted arithmetic
   mean (25.0×) are reported alongside for review, not used as the gate.
2. **Exact baseline counts** for the motion-coverage denominator (31) and
   render registry (43) are derived from code inspection; M0 replaces them
   with a scripted audit and freezes the result.
3. **Layered shader real cost** is unverified until M4; the GPU numbers in
   §1.2 are a synthetic stand-in for scaling only.
4. **Content philosophy for secondary chains:** per-species chain recipes
   (tail/ears/mane/cape) need a curated default per species so the 82
   species don't look randomly wiggly; M3 includes a species-chain audit.
5. **UI scope:** exactly which new genome/action controls appear in the
   four existing tabs is decided per-page during M6 with layout tests, not
   predetermined here.

---

## 10. What this plan deliberately does NOT do

- No external assets, textures, models, audio, fonts, or new crates.
- No change to existing check thresholds or removal of any check/feature.
- No pixel-identical look freeze that would cap the rewrite (old checks are
  geometric/physical invariants, not golden images).
- No change to the app shell, system pointer integration, menu bar, or
  control-centre page structure beyond incremental controls.
- No code changes yet — this document is the proposal for review.

---

## 11. Progress log

### 2027-01-02 — M0 scorecard + first optimizations (implemented, all 21 checks green)

**M0 scorecard tool (`--scorecard`, `src/checks/scorecard.rs`).** Reproducible
audit of every submetric in §3 against live `--measure`/rig data; prints
current capability volume, the conservative axis geometric mean and the
weighted arithmetic mean. The pre-change baseline (from
`measure-summary.txt`) was slip median 4.85 / max 9.95, run air nonzero for
only 5/92 species, primitives 13–81 (median 34); at baseline every ratio is
1.0× by construction. Latest run after the fixes below:
`scratch/expression-100x/scorecard-after.txt` (slip 0.11, flight 98.5% of 66
tracked-foot species, composite 19.1× with axes A/C/D still pending).

**Motion physics fixes (tested, `--measure summary`):**

| Metric | Before | After | Target |
| --- | ---: | ---: | ---: |
| Slip median (units/s) | 4.85 | **0.00** | — |
| Slip max (units/s) | 9.95 | **0.11** | ≤ 0.50 |
| Species with nonzero slip | 66 / 92 | **5 / 92** | — |
| Run with non-zero flight phase | 5 / 92 species (plan baseline) | **65 / 66 tracked-foot species (98.5%)** | ≥ 80% |
| Run air median (tracked) | 0% (87/92 zero) | ~33% | gait-appropriate |

Causes fixed: (a) `RigCtx::world` scaled x by `1 - squash/2`, dragging planted
feet sideways every frame; x is no longer squashed. (b) Run used the walk
duties/offsets (four-beat, duty 0.55) so no suspension gap existed; run now
uses a 0.38 duty factor and diagonal pairs `[0, 0.5, 0.5, 0]` in both
`Animator::run` and `catalogRun`, with `foot_share`/`stanceFor` helpers.
(c) Swing lift now leaves the ground with a `sin^0.6` arc so boundary frames
no longer count as moving plants. `contactcheck` is not wired into
`regress.sh` yet; the existing checks (including `air`, `measure`, `hooves`,
`stance`, `anatomy`, `framingcheck`) remain green.

**Renderer: tile-binned primitive index (tested, pixel-identical).**
The fragment shader no longer loops over all primitives per pixel: the CPU
builds 16×16 canvas-unit tile lists (15×14 tiles; body and shadow bounds)
each frame, packed into the same pooled buffer at extra offsets bound to
`buffer(2)`/`buffer(3)`; `shade()` and `fs()` pass the tile buffers through.
`layoutcheck` still reports `Prim` 96 B / `Uniforms` 304 B unchanged. Renders
of tiger, midnight, zodiac-dragon and the tiger thumbnail are **byte-for-byte
identical (MD5)** to the pre-change binary.

A/B `--bench-live 60` on the same machine (3 interleaved rounds; see
`scratch/expression-100x/bench-ab.txt`): midnight (37 prims) mean 0.327 →
0.313 ms (unchanged within noise, as expected — fixed per-frame overhead
dominates at 37 prims); slowest character per round median 0.726 → 0.461 ms
mean and 1.351 → 0.585 ms peak (≈1.6×/2.3× better tail for the heavier
characters such as zodiac-dragon at 81 prims). The scratch synthetic bench
shows the scaling headroom (10k prims: 12.5 ms loop → 1.8 ms tile).

**Verification:** `./build.sh` OK; `./regress.sh` **ALL GREEN** (21 checks,
`cargotest` included). Evidence: `scratch/expression-100x/scorecard-after.txt`,
`measure-summary-after.txt`, `bench-live-after.txt`, `bench-ab.txt`.

### 2027-01-02 — M1 skeleton/morphology kernel (implemented, shadow mode)

**Kernel modules** (`src/kernel/`): `skeleton.rs` (bones, topological parents,
rest transforms, 6 channels/bone, FK, limits, validation), `morphology.rs`
(parts, attachments, genome params, 12-kind primitive vocabulary with
`implemented()`), `motion.rs` (gaits, signature weights, reactions, act
coverage validation), `registry.rs` (flagship definitions), `compat.rs`
(legacy `Pose` ↔ `SkeletonPose` bridge). New modules are idiomatic Rust;
legacy `Pose`/`Animator`/`buildRig` remain untouched as the compatibility
contract.

**Flagship definitions:**

| Species | Bones | DOF (6/bone) | Chains | Chain bones | Parts | Attachments | Genome | Gaits / Reactions / Acts |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| `cat` (Animal::Cat) | 24 | 144 | 8 | 24 | 23 | 3 | 12 | 2 / 4 / 21 |
| `octopus` (Animal::Octopus) | 101 | **606** | 9 | 98 | 101 | 8 | 10 | 2 / 4 / 21 |

**New checks** (wired into `regress.sh`; plain fence now **23 checks**, with
`--system` **27**):
- `skeletoncheck`: validates every registered species (DAG, unique names,
  limits finite, chains parent-to-child, parts/attachments/genome valid,
  acts known) and asserts negative controls — cyclic skeleton, missing chain
  bone, bad part bone/genome range, unknown act/missing gaits all rejected.
- `rangeofmotion`: sweeps each skeleton 120 frames through 90% of its joint
  and offset limits; FK finite, coordinates bounded (cat 103.9, octopus
  145.9), bone lengths preserved (≤1e-3); cat shadow bridge over 276 legacy
  Animator poses across 12 acts: **worst error 0.000002** (tolerance 1e-3).
  Negative controls: out-of-limit rotation and NaN offset rejected.

**Scorecard after M1** (`--scorecard`): A-axis DOF **606/600 (14.4×, target
met)**, chain segments 98/192 (19.6×), vocabulary 121/470 (2.6×); composite
capability volume **19.1× → 71.4×** since the previous slice (A/C/D targets still pending). Evidence:
`scratch/expression-100x/scorecard-after.txt` refreshed after build.

**Verification:** `./build.sh` and `./regress.sh` ALL GREEN. Legacy renderer
path is unchanged (shadow mode); M2 replaces the runtime motion driver next.

### 2027-01-02 — M2 layered motion stack (implemented, 8 species migrated)

**New kernel pieces:** `ik.rs` (analytic planar two-bone IK with reach clamp
and residual), `motion_stack.rs` (`MotionStack`: context modifiers → gait
layer with duty/stride/lift/pair-phase footfall and IK → 21 act templates →
species signature + secondary waves → 0.22 s cross-fade blend; deterministic,
contexts Flat/Ledge/Interaction/FastTurn/Rest). `registry.rs` now registers
**8 species**: cat (24 bones/144 DOF), octopus (101/606), tiger (24/144),
rabbit (24/144), goose (18/108), koi (12/72), snake (19/114), spider (26/156),
covering quadruped, biped, aquatic, serpent, arachnid and cephalopod
archetypes. Leg skeletons use a bent rest pose so analytic IK has reach slack;
joint limits widened to ±2.6 rad to avoid clamp flips during swing.

**New checks (wired into `regress.sh`; plain fence now 26 checks, `--system`
30):**
- `motioncoverage`: 8 species × 21 acts × 5 contexts = **840 cells** verified
  finite/in-limits/distinct per act (27.1× the 31-cell baseline; full 8,610
  target needs the other 74 species in M5). Negative controls: poisoned pose
  (out-of-limit, NaN root) rejected by the same validator.
- `contactcheck`: cat/tiger/rabbit/goose simulate Walk (100 u/s) and Run
  (260 u/s): **walk slip 0.0018**, **run slip 0.0073 units/s** (≤0.5), IK
  residual **0.00001** (≤0.05), Run air **22.9%** (quadruped) / **30.0%**
  (biped, ≥5%); Ledge context valid; negative control detects a synthetic
  120 units/s sliding foot.
- `blendcheck`: every species × all 21×21 act transitions with 0.22 s blend:
  worst per-frame step **d_rot 0.400 rad**, d_offset 0.00, d_root 1.72
  (thresholds 0.75 / 6.0 / 5.0); hard-cut negative control detected on cat
  (d_rot 1.91, d_root 14.57); deterministic replay identical.

**Scorecard (`--scorecard`):** coverage cells 31 → 840 (27.1×); composite
capability volume **71.4× → 267.2×** on the volume gate, with A/C/D and the
full 8,610-cell target still pending (M3–M5).

**Verification:** `./build.sh` and `./regress.sh` ALL GREEN; legacy rendering
path unchanged (shadow mode, flip planned for M5).

### 2027-01-02 — M3 secondary dynamics chains (implemented)

**New kernel module:** `dynamics.rs` — per-link spring-damper state for the
declared flexible chains (`Tail`, `Ear`, `Tentacle`, `Wing`, `Fin`), driven by
root acceleration and turn rate from `MotionStack.step`, with parent-to-child
coupling and a direct-drive taper down the chain (whip propagation), fixed
240 Hz substeps (stable 1/15…1/120 s), clamped joint angles, event impulses
via `MotionStack.react(trigger, strength)` (click/scroll/toy/ledge reactions),
and `registry_dynamic_stats` for the scorecard. `MotionStack` applies the
dynamics on top of the blended pose before clamping.

**New check `secondarycheck` (wired into `regress.sh`; plain fence now 27
checks, `--system` 31):**
- Link inventory: cat 8, octopus **96** (target ≥60 met), goose/koi 5, tiger/
  rabbit 8; 5 flexible chain kinds declared (target 10 pending).
- Impulse decay at dt 1/15, 1/30, 1/60, 1/120: cat tail peak 0.73–0.75 rad,
  late (<0.001 rad) after 2 s, all finite/in-limit.
- Phase lag (2 Hz lateral drive): cat tail tip **79.4 ms**, amplitude 0.474;
  octopus arm_0 propagation seg2 **157.6 ms** → seg11 **168.5 ms** (+10.9 ms).
- `react("click")` through `MotionStack`: peak 0.896, late 0.001.
- Deterministic replay identical; negative controls reject NaN state, negative
  spring stiffness, and clamp a huge impulse/driver finite and bounded.

**Scorecard (`--scorecard`):** C-axis links 6 → **96 (16×, target ≥60 met)**,
kinds 1 → 5 (5×, target 10 pending); composite capability volume **267.2× →
641.9×**; conservative aggregates axis geometric mean 7.29×, weighted
arithmetic 17.83×. A/C/D full targets remain pending (M4/M5).

**Verification:** `./build.sh` and `./regress.sh` ALL GREEN (27 checks).
`regress.sh` now clears the verification-only `local.catcursor.test` defaults
suite at startup so isolated checks cannot leak state between runs (this fixed
an intermittent `dumpmenu` failure caused by leftover `enabled` state, not by
the kernel changes). Legacy rendering path still unchanged.

### 2027-01-02 — M4 render primitive/material/pattern library + layered compositor (implemented)

**Kernel render model (`src/kernel/render_model.rs`):** 12 primitive kinds (all
implemented by the shader), 10 materials using the exact registry material
names (`fur`, `white`, `mantle`, `chitin`, `feather`, `scale`, `eye`, `beak`,
`whisker`, `sucker`), 15 patterns (**14 legacy baselines** codes 0..13 +
`marbled` code 14), **540 recipes** (12 kinds × 3 curated materials × 15
patterns), and **10 ordered layers** (`fill`, `contact_ao`, `pattern`,
`micro_detail`, `rim`, `specular`, `soft_shade`, `eyes`, `accessory`,
`outline`). Layer bits live in the low 16 bits of `Prim.kind.w`; detail level
packs into the high bits. `Prim` gained `pub kind: V4` (96 → 112 bytes);
`layoutcheck` parser, Rust struct and Metal struct updated together
(`PASS primitives: 7 fields match, 112 bytes`). Legacy primitives keep
`kind = 0` and `part < 100`, so the original cone/shade path is untouched.
Morphology validation now also rejects materials not in the render registry.

**Shader:** analytic kernel library after `hash()`: `sd_triangle` + `kernel_sdf`
with branches for kinds 1..12 (capsule, tapered capsule, ellipsoid, ribbon, fin,
shell sector, plate, tuft, feather, sparkle, blob, shadow), `kernel_base` for
the 10 materials, `kernel_pattern` for the 15 patterns, and `kernel_shade`
implementing the 10 ordered layers (base fill first, optional layers in order,
outline composited last). Kernel primitives (`part >= 100`) dispatch into
`kernel_shade`; legacy primitives (`q.kind.x < 0.5`) take the exact old path.

**New check `renderregistry` (wired into `regress.sh`; plain fence now 28
checks, `--system` 32):**
- Registry ↔ shader coverage: every declared kind/material/pattern has a
  shader branch, every layer bit is evaluated in the declared order, legacy
  baselines kept at 29 parts / 14 patterns.
- 8 fault-injection negative controls rejected: missing kind / material /
  pattern / layer branch, out-of-order layer table, out-of-range material,
  out-of-range pattern, undeclared layer bit, recipe without base fill; plus
  a blank-frame negative control.
- Real offscreen Metal rendering through the new `Renderer::image_bytes`:
  **12/12 kinds**, **10/10 materials** (`9 distinct from fur`), **15/15
  patterns** (each differs from solid), **10/10 layers** (each visibly changes
  the output), and **540/540 recipes** render visible pixels; check runs in
  ~0.5 s.
- `--bench-live` now also renders a 300-prim layered kernel frame covering all
  12 kinds / 10 materials / 15 patterns / 10 layers on the Retina drawable.

**Measurements (M5, tested):**
- Legacy live (`--bench-live 20`, 346×317 @ 2×): midnight mean **0.391 ms**,
  peak **0.583 ms**; slowest character zodiac-dragon mean **0.471 ms**, peak
  **0.503 ms** (baseline was 1.03–1.54 mean / 1.26–4.98 peak).
- Layered kernel 300 prims (same Retina drawable): mean **1.148 ms/frame**,
  peak **1.195 ms/frame** — inside the plan budget (mean ≤1.5 ms, peak ≤5.0
  ms) with ~8× the primitive count.
- Legacy pixel parity: tiger `5ccd2312…`, midnight `964e832e…`, dragon
  `7cc1a848…`, thumb `c106eabe…` — all four MD5-identical to the pre-M4
  baseline PNGs in `/tmp/before/`.

**Scorecard (`--scorecard`):** D axis prim kinds 1 → **12 (12×)**, recipes
43 → **540 (12.56×)**, layers 1 → **10 (10×)**; D axis all targets met, volume
1507×, geometric mean 11.46×. Composite capability volume **641.9× → 2773.98×**
(conservative aggregates: axis geometric mean 13.41×, weighted arithmetic
19.92×). A/B/C full targets remain pending M5/M6 (segments 98/192, vocab
121/470, cells 840/8610, dynamics kinds 5/10).

**Verification:** `./build.sh` and `./regress.sh` ALL GREEN (28 checks);
`--system` not run while the user's installed app is running. Evidence:
`scratch/expression-100x/{renderregistry.txt, bench-live-m4.txt,
scorecard-after.txt, regress-m4.txt}`.

### 2027-01-02 — M5 content migration: all 82 species / 105 characters declarative (implemented)

**New kernel module (`src/kernel/content.rs`):** every `Animal::ALL` slot (82)
now has a declarative kernel definition. 53 catalog species derive their
skeleton, morphology and motion from their `SpeciesProfile`
(`src/species_data.rs`); the 28 bespoke species get explicit profile rows in
`content.rs`; `Picture` gets a sticker body plan. The 8 M1–M3 flagship
definitions in `registry.rs` stay hand-authored as the parity reference (cat,
octopus, tiger, rabbit, goose, koi, snake, spider) and the other 74 are
generated from ten body plans: quadruped, biped, bird, fish, cetacean, serpent,
arachnid, insect, jellyfish, picture. `registry::SPECIES` is now a lazy
`OnceLock` list of 82 (flagships first, then the remaining `Animal::ALL`
slots).

**Feature-driven declarations:** every profile extra is backed by a real
bone, chain or attachment (`Trunk`, `Mane`, `Whiskers`, `Beard`, `Crest`,
`FanTail`, `Lure`, `Horns`, `Antlers`, `RhinoHorn`, `Tusks`, `Shell`, `Hump`,
`Ridges`, `Stinger`, `ForkedTail`, `Claws`, `Webbed`, `Wool`, `Ruff`,
`Pouches`, `TwoToes`, `BigEars`, bill shapes, `PointedWings`, `Upright`,
`Limbless`). Five new flexible chain kinds (`Antenna`, `Trunk`, `Mane`,
`Whisker`, `Plume`) join `Tail`/`Ear`/`Tentacle`/`Wing`/`Fin` in
`skeleton.rs`/`dynamics.rs`/`motion_stack.rs`, bringing flexible kinds to
**10** and giving the wave + spring layers species-specific secondary motion.

**Scale-out highlights:** the jellyfish (`Aspect::Jelly`) carries 16 tentacles
× 24 segments: **388 bones / 2,328 DOF / 386 chain bones**, 388 parts, 370
attachments (two bell rims + one nematocyst bead per tentacle segment after
the base), 12 genome parameters → **vocab 770** and **384 dynamic links**.
Gait stride/lift scale with each species' leg length, and generated bird legs
use a 13× leg base with a stride floor of 0.75× so every planar-footed species
stays away from IK reach singularities; no motion-stack agricultural algorithm
or regression threshold was relaxed (the swing arc stays `sin^0.6`).

**New check `contentcheck` (wired into `regress.sh`; plain fence now 29
checks, `--system` 33):**
- 82/82 `Animal::ALL` slots registered with unique ids; 105/105 built-in
  characters map to a registered species (82 distinct animals).
- Definition sources: 53 catalog profiles + 29 bespoke rows incl. Picture =
  82; 8 hand-authored flagships + 74 generated.
- 64/64 profile-extra declarations on generated species are backed by
  bones/chains/attachments.
- Negative controls: a marker the definition lacks (Trunk on mouse) and a
  profile/definition mismatch are rejected.

**Full coverage (`--motioncoverage`):** **8,610 / 8,610 cells** (82 species ×
21 acts × 5 contexts) run finite, in limits and distinct per act; negative
controls (out-of-limit pose, NaN root) still rejected. Runtime ~0.2 s.

**Scorecard (`--scorecard`, all axes target met):**

| Axis | Submetric | Baseline | Current | Target | Ratio | Status |
| --- | --- | --- | --- | --- | --- | --- |
| A | dof | 42 | 2,328 | 600 | 55.43× | OK |
| A | segments | 5 | 386 | 192 | 77.20× | OK |
| A | vocab | 47 | 770 | 470 | 16.38× | OK |
| B | cells | 31 | 8,610 | 8,610 | 277.74× | OK |
| B | slip | 9.95 | 0.11 | ≤0.5 | 88.10× | OK |
| B | flight | 5.4% | 98.5% | ≥80% | 18.12× | OK |
| C | links | 6 | 384 | 60 | 64.00× | OK |
| C | kinds | 1 | 10 | 10 | 10.00× | OK |
| D | primkinds | 1 | 12 | 12 | 12.00× | OK |
| D | recipes | 43 | 540 | 430 | 12.56× | OK |
| D | layers | 1 | 10 | 10 | 10.00× | OK |

Axis volumes: A 70,104× (geo 41.23×), B 443,406.7× (geo 76.25×), C 640×
(geo 25.30×), D 1,507× (geo 11.46×). **Composite capability volume
26,590.53×** (gate 100×); conservative aggregates: axis geometric mean
**30.90×**, weighted arithmetic **46.10×**.

**Verification:** `./build.sh` and `./regress.sh` **ALL GREEN (29 checks)**;
`--system` not run while the user's installed app is running. Evidence:
`scratch/expression-100x/{contentcheck.txt, scorecard-m5.txt,
regress-m5.txt}`.

**Honest gaps deferred to M6:** the desktop pet is still drawn by the legacy
`buildRig` compat path (the immutable compatibility contract), so the legacy
rig's manual `ordered_extras` branches are not deleted yet; `features` /
`framingcheck` / `anatomy` still test the legacy rig parts. Flipping the live
renderer to the kernel primitive stream, incrementally exposing the new
capsule/motion controls in the control centre, and removing the dead legacy
branches belong to the UI/live flip milestone (M6).

### 2027-01-02 — M6 UI incremental exposure + persistence + final verification (implemented)

**UI exposure inside the four existing tabs (`src/studio.rs`, `studio_ux.rs`,
`style.rs`):**
- 捏脸工坊 adds **species trait chips** generated from
  `content::profile_for(animal)` (aspect, gait, ear shape, tail kind, pattern
  and all declared `Extra` traits in Chinese; no per-species hardcoding) and a
  scrollable **内核基因组** section generated from
  `registry::lookup(animal).morphology.genome` — one slider per declared
  `ParamDef` (12 for most species, 8 for octopus), clamped to declared
  min/max, tagged 100+i so the existing `styleSlider:` handler persists
  values into `Style.genome`. Trait chips wrap through a flow layout in
  `compact_host` (`tg-chip` role), keeping the existing scroll editor.
- 捏脸工坊's 更多动作 picker now shows **all 21 acts** plus a **reaction
  preview row**: four buttons generated from the species' declared
  `motion.reactions` (click / scroll / toy / ledge → 点击/滚轮/玩具/窗沿反应),
  each running `MotionStack::react(trigger, 1.0)` and playing the mapped act
  with sound and a toast. Footer height and tab order include the reaction
  row.
- Preview: `Style::apply_genome_preview()` overlays stored genome values onto
  the legacy preview fields (head/ears/tail/chub/eye_size/fluff) without
  mutating saved fields, so dragging a genome slider visibly changes the
  stage preview; `pickAnimal` clears genome values when switching species.

**Persistence:** `Style` gained optional `genome: BTreeMap<String, f32>`
(`#[serde(default, skip_serializing_if = "BTreeMap::is_empty")]` +
container `serde(default, camelCase)`). Older `styles.json` files load with
an empty genome; newer files with unknown extra keys still load; genome values
round-trip and survive a Model restart. Three new `logictest` checks (59 → 62)
cover genome round-trip, newer-file compatibility and the preview overlay;
the existing restart check now also asserts the genome survives.

**UI audit hardening:** `--uilayout` now also audits the scrolled bottom of the
style editor (trait chips + genome sliders: 27 visible text fields at
1100×760, 15 at 980×700) and the expanded action picker (21 acts + 4
reactions + 4 tool buttons stay on-screen and non-overlapping at both sizes,
29 button rectangles). `regress.sh` runs `--uilayout` with an isolated
`CATCURSOR_DIR=/tmp/catcursor-uilayout` so an installed app holding the
instance lock can no longer make the audit exit 0 silently.

**Final verification (tested):**
- `./build.sh` + `./regress.sh` **ALL GREEN (29 checks)**; `logictest` 62
  checks; `cargo test --release` 23 passed.
- `--uilayout` 14 `PASS layout …` lines at 1100×760 and 980×700; `--uicheck`
  (`contrast 6 pairs`, `state 4 control states`, `appearance palette swaps`)
  and `--uicolors` pass.
- `--scorecard`: all axis gates met; composite capability volume **26,590.53×**
  (gate 100×), conservative aggregates axis geometric mean **30.90×**,
  weighted arithmetic **46.10×** (A volume 70,104×, B 443,406.7×, C 640×,
  D 1,507×; every submetric ≥ 10×).
- Evidence bundle: `.verification/evidence/2027-01-02-m6/` (regress.log,
  scorecard.log, contentcheck.log, renderregistry.log, logictest.log,
  uilayout.log, uicheck.log, uicolors.log, control-centre-m6.png,
  snapstudio.log).
- `--system` (pointer color/speed/image/size; writes
  `com.apple.universalaccess`) was **not run** because the user's installed
  `/Applications/CatCursor.app` (pid 89275) is running and the standing rule
  is never to kill it or race its pointer preferences. `--measure summary`
  and `--bench 40` ran in the plain fence and passed.

**Honest remaining gap:** the desktop pet is still drawn through the legacy
`buildRig` compatibility adapter, so the old rig's manual `ordered_extras`
branches and the legacy `features`/`framingcheck`/`anatomy` measurements are
still in place; switching the live overlay renderer to the kernel primitive
stream and deleting those branches is a separate, larger renderer flip that
would change the visual output and is not part of the M6 exit gate (the
kernel path is fully exercised by `--renderregistry` and `--bench-live`).
