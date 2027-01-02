---
name: verify-catcursor
description: "Verify the CatCursor macOS desktop-pet app (AppKit + Metal menu bar app, control centre, overlay, pointer customization) by launching an isolated build, driving its scripted CLI/snapshot harness, and capturing evidence. Use when verifying a change to CatCursor or debugging a user-visible feature."
---

# Verify CatCursor

CatCursor is a macOS menu-bar desktop pet written in Rust with AppKit and
Metal. The primary user surface is the GUI: the menu bar item, the
click-through desktop overlay (pet, toys, ledges), and the control centre
window with four tabs. The secondary surface is the same binary's CLI
diagnostic and scripting flags (`--snapstudio`, `--snappet`, `--dumpmenu`,
`--petmouse`, `--logictest`, pointer checks, render/measure tools).

Everything below is POSIX `sh` on macOS 14+ with absolute paths.

## Launch

Build once from the project root:

```sh
cd /Volumes/E/JYW/创意项目/CatCursor && ./build.sh
```

This produces `/Volumes/E/JYW/创意项目/CatCursor/build/CatCursor.app`.
Always drive an isolated instance with its own `CATCURSOR_DIR`; never target
the user's installed `/Applications/CatCursor.app` or its data directory.

Persistent isolated instance (menu bar item + overlay, no studio window):

```sh
/Volumes/E/JYW/创意项目/CatCursor/.agents/skills/verify-catcursor/scripts/verify.sh launch /tmp/catcursor-run
```

The helper starts

```sh
CATCURSOR_DIR=/tmp/catcursor-run/data \
  /Volumes/E/JYW/创意项目/CatCursor/build/CatCursor.app/Contents/MacOS/CatCursor --background &
```

detached in its own session (`start_new_session`), records the PID in
`/tmp/catcursor-run/pid`, and **ready** means: the PID is
alive and `lsof` shows that PID holding
`/tmp/catcursor-run/data/catcursor.lock` (the single-instance `flock`), plus
0.4 s of survival. It also proves the negative control: a second instance on
the same `CATCURSOR_DIR` is refused by the lock and the first PID survives.
Wait for the `READY pid=...` line from the helper.

Teardown (kills only the recorded PID):

```sh
/Volumes/E/JYW/创意项目/CatCursor/.agents/skills/verify-catcursor/scripts/verify.sh stop /tmp/catcursor-run
/Volumes/E/JYW/创意项目/CatCursor/.agents/skills/verify-catcursor/scripts/verify.sh cleanup /tmp/catcursor-run
```

`cleanup` refuses paths outside `/tmp`, `$TMPDIR`, or
`<project>/.verification/runs/`.

`CATCURSOR_DIR` isolates files (`styles.json`, `catcursor.lock`), but the app's
`Defaults::shared()` then uses the shared suite `local.catcursor.test` for
preferences. `cleanup` deletes that verification-only suite. Two isolated
runs at the same time would share it, so run one isolated instance at a time.

## Doctor

Read-only health check (it writes only a temp render probe and removes it):

```sh
/Volumes/E/JYW/创意项目/CatCursor/.agents/skills/verify-catcursor/scripts/verify.sh doctor /tmp/catcursor-run
```

Pass the run directory to also verify that its PID is alive and owns the lock.
It checks macOS >= 14, the built binary and bundle version, an Aqua GUI
session, an offscreen Metal render probe (`--thumb tiger`), that the
`com.apple.universalaccess` cursor prefs are numeric (string values abort the
AX colour API), and lists any running CatCursor instances (including the
user's) without touching them. Run it first whenever a drive looks wrong.

## Drive

All mapped features, with the exact commands, are in
[references/features/README.md](references/features/README.md). The helper
runs a feature end to end, writes evidence, and cleans up its temp data dirs:

```sh
/Volumes/E/JYW/创意项目/CatCursor/.agents/skills/verify-catcursor/scripts/verify.sh drive control-centre
```

Available features: `control-centre`, `desktop-pet`, `status-menu`,
`characters`, `pointer-customisation`. Each invocation uses its own
`CATCURSOR_DIR` under a fresh `mktemp -d` directory, launches the real app
binary (single-shot GUI flags for `--snapstudio` / `--snappet` / `--dumpmenu`
/ `--petmouse` / `--uilayout`, or CLI tools such as `--logictest`), checks
observable outputs, and removes the temp dir.

`control-centre` example (the scripted studio snapshot):

```sh
CATCURSOR_DIR=/tmp/cc-data \
  /Volumes/E/JYW/创意项目/CatCursor/build/CatCursor.app/Contents/MacOS/CatCursor \
  --snapstudio /tmp/shot.png 0 0
```

`--snapstudio <png> <tab> <sub> [group]` opens the control centre window
(1100×760), switches to the tab, waits ~3 s and writes the window's own image.
Tabs: `0` 游乐场, `1` 捏脸工坊 (sub `0` 外观, sub `1` 光标), `2` 骨骼与机制,
`3` 帧动画表. `--snappet <png> <style-id>` captures the overlay for a
character (`tiger`, `zodiac-dragon`, …). `--dumpmenu` builds the status menu
and exercises wait/chase. `--petmouse` tosses the yarn ball and checks the
overlay ignores mouse events. `--uilayout` audits text overlap on every page
at 1100×760 and 980×700.

No randomized UI tests exist: the `--selftest` pointer timeline and
`--logictest` cases are fixed and deterministic, so there is no seed to
record. If you add randomized inputs, record the seed and replayable actions
in the evidence.

## Evidence

Default evidence directory:
`/Volumes/E/JYW/创意项目/CatCursor/.verification/evidence/<UTC>-<feature>/`
(`.verification/` is git-ignored). Pass an explicit directory as the second
argument to `drive` to override it. A proof needs:

- the real user path through the app binary or GUI, not an internal setter or
  test-only endpoint; for `control-centre`, the window image written by
  `--snapstudio` plus its stdout log and the `--uilayout` audit log;
- the action and the resulting state: command output/exit code **and** the
  produced file (PNG non-empty and identified as PNG) **and** persisted state
  where applicable (e.g. `$CATCURSOR_DIR/styles.json` when testing custom
  styles, `defaults export com.apple.universalaccess -` before/after for the
  pointer feature);
- every claim labelled **tested** (ran it), **simulated** (stand-in) or
  **unverified** (not run); a compile pass is not evidence;
- negative controls alongside the positive path: unknown character id
  (`--char no-such-character out.png` must print `no such character:` and
  write no file), duplicate launch on the same data dir (second process
  refused, first stays alive), corrupted/string cursor prefs (doctor flags
  them before any pointer check runs).

`drive pointer-customisation` touches the real user's
`com.apple.universalaccess` domain. It refuses to run while another CatCursor
instance is alive, snapshots `cursorFill` / `cursorOutline` /
`cursorIsCustomized` to `universalaccess-before.json`, restores them on
exit/abort, and compares them afterwards. Never run it while the user's app is
open.

## Cleanup

Every drive removes its own `mktemp -d` data directory; the launcher removes
only the PID it started. Evidence files live under `.verification/evidence/`
and survive teardown — never delete the evidence directory during cleanup.
After cleanup, confirm the evidence still exists:

```sh
ls -l /Volumes/E/JYW/创意项目/CatCursor/.verification/evidence/<stamp>-<feature>/
```

## Helpers

- [scripts/verify.sh](scripts/verify.sh) — executable POSIX `sh` helper:
  `verify.sh doctor [run-dir]`, `verify.sh launch <run-dir>`,
  `verify.sh stop <run-dir>`, `verify.sh cleanup <run-dir>`,
  `verify.sh drive <feature> [evidence-dir]`.
- [references/features/README.md](references/features/README.md) — feature
  index; one file per feature with `Sub-features`,
  `How to get to it (user POV)`, `Driving it with <harness>`, `Gotchas`.

The map is maintained as the app changes; use `/maintain-verification-skill`
to keep it honest.
