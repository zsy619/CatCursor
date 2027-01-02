# Architecture

What each file owns. The tree is Rust only; the Swift original is gone.

## Entry points

- `src/main.rs` — module list and the process entry point.
- `src/app.rs` — CLI flags, the menu bar item, the global shortcut, the
  single-instance lock, and the AppKit application lifecycle.

## Data (declarative, no drawing logic)

- `src/style.rs` — `Style`, `Animal` (82 variants), `Pattern`, `TailKind`,
  `Crest`, `Accessory`, and the 105 built-in characters.
- `src/builtins.rs` — the generated built-in character table.
- `src/species.rs` — `SpeciesProfile` and the body-plan enums
  (`Aspect`, `HeadShape`, `EarShape`, `MuzzleShape`, `LegStyle`, `Gait`,
  `Extra`, `AnimalGroup`).
- `src/species_data.rs` — one profile row per catalogue species.
- `src/catalog.rs` — Chinese and English names, groups, and call sounds.
- `src/body_wave.rs` — the travelling wave along a fish or snake body.
- `src/powers.rs` — the hero abilities (lightning, fire, frost, …).

## Animation and geometry

- `src/pose.rs` — the 21 actions, the eye modes, the spring solver, and the
  animator that turns an action and a time into a pose.
- `src/rig.rs` — turns a pose into drawable primitives and uniforms.
- `src/rig_profile.rs` — the generic body builder for catalogue species.

## Drawing

- `src/renderer.rs` — Metal pipeline, the shader source (incl. M4 kernel SDF/material/pattern/layer library keyed by `Prim.kind`), offscreen image
  rendering.
- `src/effects.rs` — hand-drawn extras: speech bubble, Zzz, hearts, stars,
  dust, dizzy puddle, tap marks, bone overlay.
- `src/still.rs` — still pictures: gallery thumbnails, app icon, menu bar
  icon, 24-frame sprite sheets, test sheets.
- `src/cat_view.rs` — one live character in a view, used by the overlay and
  by the control-centre previews.

## Application

- `src/model.rs` — settings, the current character, persistence, the
  appearance, the pointer settings, and the login item.
- `src/overlay.rs` — the desktop overlay: the pet window, the click dot,
  the ball of yarn, window-perching ledges, pointer hiding.
- `src/follower.rs` — decides what the pet does and where it stands.
- `src/studio.rs` — the control centre (four pages) in AppKit.
- `src/studio_ux.rs` — the shared control-centre widgets.
- `src/palette.rs`, `src/theme.rs` — the Telegram-style palette and the
  light/dark token set.

## System integration

- `src/system_pointer_size.rs`, `src/system_pointer_color.rs`,
  `src/system_pointer_speed.rs` — read and write the real system pointer.
- `src/sounds.rs` — the bundled WAV files.
- `src/safety.rs` — the frame guard and the signal handler.
- `src/cursor_image_probe.rs` — reads the pointer image the window server
  is drawing.

## Kernel (M1, shadow mode)

- `src/kernel/mod.rs` — declarative animation kernel access point.
- `src/kernel/skeleton.rs` — `SkeletonDef`/`BoneDef`/`ChainDef`, FK, joint/offset limits, validation.
- `src/kernel/morphology.rs` — parts, attachments, genome parameters and the 12-kind primitive vocabulary.
- `src/kernel/motion.rs` — gait definitions, species signature weights, reactions and act coverage.
- `src/kernel/registry.rs` — flagship definitions (`cat` 24 bones / 144 DOF, `octopus` 101 bones / 606 DOF) and registry validation.
- `src/kernel/compat.rs` — projects legacy `Pose` ↔ `SkeletonPose` for shadow comparison; the legacy renderer still draws.
- `src/kernel/ik.rs` — analytic planar two-bone IK (`solve_two_bone_planar`, `yaw_angle_for_dir`).
- `src/kernel/motion_stack.rs` — layered motion stack (context → gait/IK → 21 act templates → signature/secondary waves → cross-fade blend → secondary dynamics); `verify_coverage` backs `--motioncoverage`.
- `src/kernel/dynamics.rs` — spring-damper secondary chains (10 flexible kinds: `Tail`/`Ear`/`Tentacle`/`Wing`/`Fin`/`Antenna`/`Trunk`/`Mane`/`Whisker`/`Plume`), root-accel/turn driver, event impulses, fixed substeps stable at 15–120 fps; backs `--secondarycheck`.
- `src/kernel/content.rs` — M5 declarative content for all 82 species: 53 catalog profiles from `species_data` + 28 bespoke rows + Picture → generated skeletons/morphology/motion per body plan (quadruped, biped, bird, fish, cetacean, serpent, arachnid, insect, jellyfish, picture), profile extras backed by chains/bones/attachments; backs `--contentcheck`.
- `src/style.rs` — `Style` also carries optional `genome: BTreeMap<String, f32>` (serde default, skipped when empty) for M6 kernel genome persistence; `apply_genome_preview()` overlays stored genome values on the preview fields without mutating saved Style fields.
- `src/studio.rs` — M6 UI exposure inside the four existing tabs: 捏脸工坊 has species trait chips (from `content::profile_for`), a scrollable "内核基因组" section generated from `registry::lookup(animal).morphology.genome` (sliders tagged 100+i, clamped to declared min/max, persisted per character), and the expanded 更多动作 picker exposes all 21 acts plus 4 reaction-preview buttons generated from `motion.reactions` (runs `MotionStack::react` and plays a mapped act).
- `src/kernel/render_model.rs` — M4 render registry: 12 primitive kinds (all implemented in the shader), 10 materials, 15 patterns (14 legacy + 1 new), 540 curated kind×material×pattern recipes, 10 ordered compositing layers (bitmask + detail level packed into `Prim.kind`), plus legacy 29 parts / 14 patterns baselines and shader-text validation; backs `--renderregistry` and the scorecard D axis.
- Registry species (82): all `Animal::ALL` slots; 8 hand-authored flagships (cat, octopus, tiger, rabbit, goose, koi, snake, spider) + 74 generated from profiles (covers quadruped/biped/aquatic/serpent/arachnid/cephalopod archetypes).

## Checks

- `src/checks.rs` plus `src/checks/*.rs` — one module per check.
  → [[codebase/regression-suite]]
