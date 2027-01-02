# Species, styles and sounds

How a character is declared. Nothing about a species is hard-coded in the
drawing; it is all rows.

## The layers

- `Animal` (`src/style.rs`) — the 82 species codes the shader knows about.
  The order is the shader's species code, so **a new animal must be
  appended**, never inserted, or every existing character changes shape.
- `SpeciesProfile` (`src/species.rs`) — the body plan: aspect, head, ears,
  muzzle, legs, gait, extras, and the proportions.
- `SpeciesData` (`src/species_data.rs`) — one profile row per catalogue
  species, keyed by name.
- `Style` (`src/style.rs`) — a character: a species plus colours, pattern,
  proportions and accessories.
- `Catalog` (`src/catalog.rs`) — the Chinese and English names, the group,
  and the call each animal makes.

## Groups

`AnimalGroup` has 14 variants: `Cats`, `Pandas`, `Zodiac`, `Dinos`,
`Ocean`, `Birds`, `Farm`, `Wild`, `Reptile`, `Small`, `Invert`, `Friends`,
`Heroes`, `Custom`. The gallery filter and the status menu both read the
group from here, so they always agree.

## Sounds

- `Sounds/` holds 87 WAV files: five shared ones (`tap`, `tap2`, `roll`,
  `purr`, `fall`) and one `voice-<animal>.wav` per species that has one.
- `src/sounds.rs` maps an action to a file name. A bundled app finds them
  in `Contents/Resources/Sounds`; a raw binary run during development only
  falls back to the `Sounds/` folder next to it when
  `CATCURSOR_DEV_SOUNDS` is set, so a missing file in the bundle is not
  silently papered over.

## Extras are a bit set, and order matters

`SpeciesProfile.extras` is a `[bool; 31]` bit set, but Swift had an
ordered array, and the drawing draws the extras in that order. The order
is restored by the `ordered_extras(animal)` table in `src/rig_profile.rs`.

> If a species is added, that table needs a matching row, or its extras
> will be drawn in the wrong order.

## Adding a species

1. Add the animal to `Animal` **at the end** of the enum and of `Animal::ALL`.
2. Add the profile row in `src/species_data.rs`.
3. Add the catalogue row in `src/catalog.rs` (name, group, call).
4. Add the `ordered_extras` row in `src/rig_profile.rs`.
5. Add the voice WAV if it should have one.
6. Run `./regress.sh` — the anatomy, features and framing checks will say
   what is still missing.

→ [[codebase/regression-suite]]
