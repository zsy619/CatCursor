# CatCursor feature map

Maintained verification source for CatCursor (`rust` branch, Rust + AppKit +
Metal macOS app). Each file describes one user-facing feature from the user's
point of view and how to drive it with the project-local verifier
(`../scripts/verify.sh`, POSIX `sh`).

| Feature | Surface | Driver | Evidence produced by `verify.sh drive` |
| --- | --- | --- | --- |
| [Control centre](control-centre.md) | GUI window (4 tabs) | `--snapstudio`, `--uilayout` | `control-centre-playground.png`, `control-centre.log`, `control-centre-uilayout.log` |
| [Desktop pet & overlay](desktop-pet.md) | Desktop overlay + menu bar | `--snappet`, `--petmouse`, `--selftest`, `--background` launch | `desktop-pet-tiger.png`, `desktop-pet.log`, `desktop-pet-petmouse.log` |
| [Status menu & pause shortcut](status-menu.md) | Menu bar menu, global hotkey | `--dumpmenu` | `status-menu.log` |
| [Characters, zodiac & rendering](characters.md) | Gallery, thumbnails, custom styles | `--thumb`, `--views`, `--char`, `--logictest`, `--measure`, rendering checks | `characters-tiger-thumb.png`, `characters-zodiac-dragon.png`, `characters-logictest.log`, negative-control log |
| [System pointer customisation](pointer-customisation.md) | Control centre tab 1 sub 1 + real pointer | `--pointersize`, `--pointerspeed`, `--pointercolor`, `--cursorimage` | pointer logs + `universalaccess-before.json` |

Regression coverage for the whole app is `/Volumes/E/JYW/创意项目/CatCursor/regress.sh`
(27 safe checks; `--system` adds the 4 pointer checks). See
`brain/codebase/regression-suite.md`.

Evidence location: `/Volumes/E/JYW/创意项目/CatCursor/.verification/evidence/<UTC>-<feature>/`
(git-ignored). Cleanup never removes evidence.

Label every result as **tested**, **simulated**, or **unverified**. A missing
precondition reported by a drive is a failure of the run, not a reason to
weaken the drive; record it in the feature's `Gotchas`.
