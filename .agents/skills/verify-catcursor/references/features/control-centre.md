# Control centre

## Sub-features

- One window with four tabs: 游乐场 / Playground (`tab 0`), 捏脸工坊 /
  Make Your Own (`tab 1`, sub `0` 外观 style, sub `1` 光标 cursor), 骨骼与机制 /
  Mechanism (`tab 2`), 帧动画表 / Sprite Sheet (`tab 3`).
- Playground: live pet preview, size/speed/opacity/volume controls, toy
  buttons, pause/skeleton shortcuts, character quick actions.
- Make Your Own: appearance sliders (fur, pattern, ears, tail, etc.), M6
  species trait chips and a scrollable kernel genome section (12 declared
  morphology parameters per species, persisted in styles.json), random
  surprise, save/overwrite/delete custom styles, export/import picture
  stickers; cursor sub-tab: pointer size/colour/speed switches and sliders,
  follow distance/smoothing/speed/sleep wait, multi-pet count 1–4 and names.
- Mechanism: joint/bone overlay, action playback, mechanism notes.
- Sprite Sheet: frame grid with jump-to-frame, transparent PNG export.
- Expanded 更多动作 picker: all 21 acts plus 4 reaction-preview buttons
  (`click`/`scroll`/`toy`/`ledge`) from the species' declared kernel reactions.
- Layout audit: no overlapping text fields on any page at 1100×760 and
  980×700, plus the scrolled style-editor bottom and the expanded action /
  reaction grid; runs in an isolated `CATCURSOR_DIR`.

## How to get to it (user POV)

- Click the menu bar cat and choose 打开控制中心… (⌘, when active), or
  double-click/reopen the app (`applicationShouldHandleReopen` calls
  `showStudio`).
- Switch tabs with the top tab bar or arrow keys; inside 捏脸工坊 switch
  between 外观 and 光标 sub-tabs.
- Keys while the control centre has focus: Space pauses/resumes the pet, `Y`
  throws a toy, `B` toggles bones.

## Driving it with verify.sh

From anywhere:

```sh
/Volumes/E/JYW/创意项目/CatCursor/.agents/skills/verify-catcursor/scripts/verify.sh drive control-centre
```

It runs the real GUI binary twice with isolated `CATCURSOR_DIR`s:

```sh
CATCURSOR_DIR=<tmp>/cc /Volumes/E/JYW/创意项目/CatCursor/build/CatCursor.app/Contents/MacOS/CatCursor \
  --snapstudio <evidence>/control-centre-playground.png 0 0
CATCURSOR_DIR=<tmp>/audit /Volumes/E/JYW/创意项目/CatCursor/build/CatCursor.app/Contents/MacOS/CatCursor \
  --uilayout
```

Assertions: exit 0, stdout has `arrow visible: …`, the PNG is non-empty and
identified as PNG, and `--uilayout` prints only `PASS layout …` lines (one
per page and window size) with exit 0. `--snapstudio` accepts further args
`<png> <tab> <sub> [group-index]` (group index into `AnimalGroup::ALL`) to
capture other pages, e.g. `1 1` for cursor settings or `3 0` for the sheet.

## Gotchas

- `--snapstudio` and `--uilayout` only work in an Aqua GUI session; without
  WindowServer/AppKit the app cannot open its window.
- `snap()` uses `CGWindowListCreateImage` on the window's own number; without
  Screen Recording permission for the invoking terminal the PNG can be blank
  even though the command exits 0 — check file size/dimensions, not just exit
  code. Window capture fails if the window number is 0.
- `--snapstudio` does **not** pass `--background`, so the app auto-opens the
  studio; omitting the tab/sub args defaults both to 0. The app terminates
  itself ~3.1 s after launch.
- Preferences go to the shared `local.catcursor.test` suite whenever
  `CATCURSOR_DIR` is set; only one isolated run at a time.
- Do not run `--snapstudio` against the user's installed app or without
  `CATCURSOR_DIR`: it would open/touch the user's own preferences.
- If the drive reports a layout `FAIL`, do not weaken it; fix the layout in
  `src/studio.rs` / `src/studio_ux.rs` and re-run.
