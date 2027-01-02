# Desktop pet & overlay

## Sub-features

- Click-through borderless overlay: the pet follows the pointer, sits,
  sleeps, reacts to clicks/scroll/typing and can walk along screen edges and
  window-top ledges.
- 21 actions (Idle, Walk, Run, Sit, Loading, Sleep, paw taps, Fall, Purr,
  Stretch, Meow, Roll, Drag, Wake, …), 105 built-in characters with
  per-species rigs and sounds.
- Toys thrown from the menu bar or playground: yarn ball (physical bounce),
  wind-up mouse, feather, plush fish; toys can rest on window-top ledges and
  the pet walks over to play.
- Multi-pet: 1–4 pets on screen, individually named; hover/wait and chase
  modes; pointer hiding; click dot; typing avoidance.
- Overlay never intercepts mouse events from other applications.

## How to get to it (user POV)

- Launch `CatCursor.app`: the pet appears on the desktop following the
  pointer; the menu bar cat icon controls it.
- Menu bar: pause/resume pet, 原地等待 / 继续追逐, toy items, character switch
  submenu, open control centre.
- Control centre 游乐场 page: buttons to throw toys, pause, toggle skeleton,
  run actions.

## Driving it with verify.sh

```sh
/Volumes/E/JYW/创意项目/CatCursor/.agents/skills/verify-catcursor/scripts/verify.sh drive desktop-pet
```

Runs with isolated `CATCURSOR_DIR`s:

```sh
CATCURSOR_DIR=<tmp>/pet <bin> --snappet <evidence>/desktop-pet-tiger.png tiger
CATCURSOR_DIR=<tmp>/mouse <bin> --petmouse
```

Assertions: `--snappet` exits 0, prints `wrote <path>`, and writes a non-empty
PNG of the overlay window; `--petmouse` exits 0 and prints
`PASS overlay ignores mouse` (it starts the overlay, tosses the yarn ball and
checks `overlay_ignores_mouse()`).

For a live persistent overlay without studio, use the launcher:

```sh
/Volumes/E/JYW/创意项目/CatCursor/.agents/skills/verify-catcursor/scripts/verify.sh launch /tmp/catcursor-run
# inspect /tmp/catcursor-run/pid and catcursor.lock, then:
/Volumes/E/JYW/创意项目/CatCursor/.agents/skills/verify-catcursor/scripts/verify.sh cleanup /tmp/catcursor-run
```

The scripted reaction timeline `--selftest <dir>` saves ~one window snapshot
every 0.31 s while a fixed pointer script (circle → click → scroll → volume →
fast sweep → idle) plays; it is deterministic (no random seed).

## Gotchas

- `--snappet` takes `<png> <style-id>` (e.g. `tiger`), then waits 1.2 s + 0.5 s
  before capturing; an unknown id falls back to the current/default style
  instead of failing, so validate ids with `--char` (see `characters.md`).
- Overlay screenshots need Screen Recording permission for the terminal;
  otherwise the PNG is empty/black while exit status is still 0.
- The app is single-instance per `CATCURSOR_DIR` (`catcursor.lock` flock). A
  second launch on the same directory exits immediately and activates the
  first; verify.sh `launch` asserts this as a negative control.
- `--petmouse` exits via `std::process::exit`, skipping `applicationWillTerminate`,
  so don't expect `save()` side effects from that run.
- Never run a live drive while the user's installed CatCursor is running if it
  could steal focus or collide on the `local.catcursor.test` suite; check
  `verify.sh doctor` first.
- Render/measure invariants have dedicated checks (`--measure summary`,
  `--layoutcheck`, `--features`, `--anatomy`, …), runnable through
  `/Volumes/E/JYW/创意项目/CatCursor/regress.sh`; they are not replaced by this
  visual drive.
