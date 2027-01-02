# Status menu & global pause shortcut

## Sub-features

- Menu bar item with a generated cat icon and menu rebuilt on open
  (`menuNeedsUpdate:`).
- First item: 打开控制中心… (⌘,).
- Pause/resume pet toggle, with wait/chase items nested underneath it:
  原地等待 (Wait) and 继续追逐 (Chase); titles reflect enabled/paused state.
- Global pause hotkey (default ⌃⌥⌘C, configurable to ⌃⌥⌘P / ⌃⇧⌘C) via a
  Carbon hotkey; if occupied, the menu title says
  `（快捷键已被占用）`.
- Toy submenu, character-switch submenu with search field, recents and group
  ordering, language choice (中 / EN / FR / JA / ES plus `language.json`),
  login-item toggle, quit.

## How to get to it (user POV)

- Click the cat icon in the macOS menu bar at any time.
- Press the global pause shortcut (default ⌃⌥⌘C) anywhere to pause/resume the
  pet.

## Driving it with verify.sh

```sh
/Volumes/E/JYW/创意项目/CatCursor/.agents/skills/verify-catcursor/scripts/verify.sh drive status-menu
```

Runs:

```sh
CATCURSOR_DIR=<tmp>/menu <bin> --dumpmenu
```

Assertions: exit 0 and stdout contains `PASS status menu wait`.
`--dumpmenu` starts the overlay if enabled, rebuilds the status menu, locates
the wait/chase items under the pause item, checks the wait item's tag,
switches the pet to wait and then to chase, and dumps the menu item titles.

## Gotchas

- `--dumpmenu` only works in an Aqua GUI session: the menu bar item is an
  `NSStatusBar` item and the app needs a main run loop.
- It calls `std::process::exit` after dumping, so terminate-specific cleanup
  does not run.
- Hotkey registration (`RegisterEventHotKey`) can fail when another app owns
  the combo; the check reports registered/occupied via the menu title, not a
  failure. Real global keypresses are not synthesised by this drive —
  recorder/hotkey delivery remains **unverified** by automation.
- Menu titles are localised from the model's `language`; an isolated run with
  a clean `local.catcursor.test` suite uses the default language. If a
  previous run left a different language, `verify.sh cleanup` clears the test
  suite.
