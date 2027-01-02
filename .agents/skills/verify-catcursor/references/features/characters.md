# Characters, zodiac & rendering

## Sub-features

- 105 built-in characters: original cats/fox/bunny/bear/puppy, heroes (6),
  fish, poultry, new friends (crab, tree frog, squirrel, pig, hedgehog,
  giraffe), 50 catalogue species across nine body-plan aspects and nine
  gaits, and the 12 zodiac characters `zodiac-rat` (子鼠), `zodiac-ox` (丑牛),
  `zodiac-tiger` (寅虎), `zodiac-rabbit` (卯兔), `zodiac-dragon` (辰龙),
  `zodiac-snake` (巳蛇), `zodiac-horse` (午马), `zodiac-goat` (未羊),
  `zodiac-monkey` (申猴), `zodiac-rooster` (酉鸡), `zodiac-dog` (戌狗),
  `zodiac-pig` (亥猪) in the Zodiac group.
- DIY styles: random/edited appearance saved to
  `$CATCURSOR_DIR/styles.json` (with `.bak` backup and atomic rename), picture
  stickers, per-sound settings.
- Gallery thumbnails, four-view sheets, full character sheet, sprite sheets,
  action sound words and species call sounds (87 bundled WAVs).
- Rendering/animation invariants: foot-slip = 0 for all 75 legged characters,
  anatomy/framing/features/hooves/stance/undulation/air checks, UI palette
  checks, per-frame performance budgets.

## How to get to it (user POV)

- Control centre 游乐场 / 捏脸工坊: gallery of all characters with thumbnails,
  search and group filter; pick one, edit appearance sliders, save as custom
  style, switch back anytime.
- Menu bar character submenu: search box, recents, grouped presets.
- The selected character appears on the desktop overlay and reacts with its
  species sounds.

## Driving it with verify.sh

```sh
/Volumes/E/JYW/创意项目/CatCursor/.agents/skills/verify-catcursor/scripts/verify.sh drive characters
```

Uses isolated `CATCURSOR_DIR`s:

```sh
CATCURSOR_DIR=<tmp>/thumb  <bin> --thumb tiger <evidence>/characters-tiger-thumb.png
CATCURSOR_DIR=<tmp>/dragon <bin> --char zodiac-dragon <evidence>/characters-zodiac-dragon.png
CATCURSOR_DIR=<tmp>/bad    <bin> --char no-such-character <evidence>/characters-should-not-exist.png
CATCURSOR_DIR=<tmp>/logic  <bin> --logictest
```

Assertions: both positive PNGs are non-empty and identified as PNG; the
negative control prints `no such character: no-such-character` and writes no
file; `--logictest` exits 0 with >0 `PASS` lines and 0 `FAIL` lines (59
behaviour checks including style round-trip, older saved styles and sound
settings). Other tools: `--views <id> <png>` (four poses), `--sheet <png>`
(16 actions × 4 frames), `--chars <png>` (all built-in characters grid),
`--measure summary`, `--features`, `--anatomy`, `--framingcheck`, or run the
whole fence with `/Volumes/E/JYW/创意项目/CatCursor/regress.sh`.

Persistence proof (tested separately): create/edit a custom style in the UI
or via `--logictest`; then inspect `$CATCURSOR_DIR/styles.json` and its
`.bak` in the same directory after the app saves. A fresh isolated run reads
it back through the model's load path.

## Gotchas

- Character ids are stable ASCII ids (`tiger`, `zodiac-dragon`), not the
  Chinese display names (`老虎`, `辰龙`). `set_selected` stores the id string.
- `--char` with an unknown id exits **0** and prints `no such character: …`;
  it does not write the output file. Assert on stdout + absent file, not exit
  code alone.
- `--chars` builds a giant W×H bitmap (240×220 per cell, 4 columns × ~104
  characters) — slow and memory-heavy; prefer `--thumb`/`--views` for quick
  drives.
- Rendering requires a Metal device; a headless/no-display session fails
  image tools (see `build.sh` icon fallback). `verify.sh doctor` runs a
  `--thumb tiger` render probe before anything else.
- `--thumb`/`--views`/`--char`/`--sheet`/`--chars` have no `CATCURSOR_DIR`
  requirement (they don't use settings), but pass one anyway so they can
  never touch user files.
- `--logictest` relies on `CATCURSOR_DIR` to redirect both files and the
  defaults suite (`local.catcursor.test`); without it, it would write the
  user's real defaults.
