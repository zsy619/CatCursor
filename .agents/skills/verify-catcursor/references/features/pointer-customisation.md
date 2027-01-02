# System pointer customisation

## Sub-features

- Pointer size: read/write the real cursor scale via
  `CGSGetCursorScale` / `CGSSetCursorScale` (control centre 捏脸工坊 → 光标,
  0.5–? slider); restore on close/quit.
- Pointer colour: fill and outline colours written to
  `com.apple.universalaccess` (`cursorFill`, `cursorOutline`,
  `cursorIsCustomized`) and broadcast with the distributed
  `AXInterfaceCursorStatusDidChangeNotification` so every app rebuilds its
  cursor; restored when the switch is off or the app quits. The app reads
  colours back through the private AX interface so it agrees with System
  Settings.
- Pointer speed: `com.apple.mouse.scaling` tracking speed 0–10.
- Pointer hiding with crash/hidden-pointer recovery flag; click dot; the
  three switches default to off (read-only) until the user enables them.

## How to get to it (user POV)

- Control centre → 捏脸工坊 → 光标 (cursor) sub-tab: toggle 自定义颜色 /
  自定义大小 / 自定义速度, drag sliders; the real pointer updates immediately.
- Closing the control centre (and quitting the app) puts the user's previous
  pointer settings back; turning a switch off stops all writes for it.

## Driving it with verify.sh

```sh
/Volumes/E/JYW/创意项目/CatCursor/.agents/skills/verify-catcursor/scripts/verify.sh drive pointer-customisation
```

Precondition: **no other CatCursor instance is running** (the drive refuses
otherwise). The helper snapshots `cursorFill` / `cursorOutline` /
`cursorIsCustomized` to `<evidence>/universalaccess-before.json`, installs an
exit trap that restores numeric values, then runs with isolated
`CATCURSOR_DIR`s:

```sh
<bin> --cursorimage    # reads the pointer image via CGSDefaultCursorImage
<bin> --pointersize    # writes/reads/restores scale, prints round-trip
<bin> --pointerspeed   # writes/reads/restores com.apple.mouse.scaling
<bin> --pointercolor   # writes black, red probe, restores, checks image + witness
```

Assertions: every command exits 0; `--pointercolor` prints
`PASS pointer colour: the colour reaches the pointer the system draws`;
`--cursorimage` prints `pointer image colours:`; and the three
`com.apple.universalaccess` cursor prefs afterwards equal the pre-run snapshot
(`prefs_dump same`). The red probe and restoration are verified through the
pointer's own image (screen capture does not contain the pointer), and
`--pointercolor` spawns a `--cursornotifwitness` child to prove the
distributed notification arrived.

## Gotchas

- These checks write the user's real system pointer preferences. Never run
  them while the user's installed app is open (it re-applies its own colour
  and races the check), and never interrupt a run — `regress.sh --system`
  installs an `EXIT` trap calling `--pointersize` for the same reason.
- `cursorFill` / `cursorOutline` component values must be **numbers**
  (`CFNumber` doubles), not strings. If written as strings (e.g. `defaults
  write ... -dict red 0` without `-float`), the private AX copy API raises
  `-[NSTaggedPointerString _getValue:forType:]` inside C; Rust cannot catch
  foreign exceptions and aborts with exit 134 before any output. `verify.sh
  doctor` detects bad types; repair numeric prefs with `defaults write
  com.apple.universalaccess cursorFill -dict red -float 0 green -float 0 blue
  -float 0 alpha -float 1` (and the outline equivalent).
- The pointer image is not in screenshots; the only observables are
  `CGSDefaultCursorImage` (`--cursorimage`/`--pointercolor`) and the
  preferences. A running CatCursor that re-applies its own colours every timer
  tick makes the probe assertion flaky.
- The default arrow naturally contains `#D5444C` and `#FFFFFF`; the check's
  probe is pure red `(1,0,0,1)` and `contains()` requires >40 px, so keep the
  probe colour. The probe and restoration use `waitFor(..., 1.5)` because the
  window server redraws the cursor on its own schedule.
- `--pointersize` changes the real cursor scale while it runs (briefly 0.5,
  etc.) and restores the original value (observed 1.41 on this machine). If a
  run dies mid-way, re-run `--pointersize` or restore manually via System
  Settings.
- If the user's CatCursor app was closed for verification, relaunch
  `/Applications/CatCursor.app` afterwards so its configured pointer colour
  is re-applied.
