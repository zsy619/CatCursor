# Build and release

## Toolchain

- Rust via rustup. Cargo lives in `$HOME/.cargo/bin`; every shell needs
  `source "$HOME/.cargo/env"` before `cargo` is on the path.
- macOS 14+ is the deployment target (`LSMinimumSystemVersion`).

## Building

```sh
./build.sh              # build/CatCursor.app
./build.sh --universal  # arm64 + x86_64 lipo build
```

`build.sh` does, in order:

1. `cargo build --release` and copies the binary into the app bundle.
2. Renders the app icon at five sizes with `--icon <px> <path>`, then
   `iconutil` packs them into `Cat.icns`. If the session has no Metal
   device the icon cannot be drawn; the script falls back to the icon from
   an installed copy in `/Applications` and warns if there is none.
3. Writes `Info.plist` (bundle id `local.catcursor.studio`, `LSUIElement`
   true so there is no Dock icon).
4. Copies `Sounds/` into `Contents/Resources/`.
5. Ad-hoc signs with `codesign --force --deep --sign -`.

## Disk image

```sh
./dmg.sh
```

Reads two optional environment variables:

- `CATCURSOR_SIGN_IDENTITY` — a Developer ID Application identity. When it
  is unset the ad-hoc signature from `build.sh` is kept.
- `CATCURSOR_NOTARY_PROFILE` — a `notarytool` keychain profile. The
  alternative is `APPLE_ID` + `APPLE_TEAM_ID` + `APPLE_APP_SPECIFIC_PASSWORD`.

Without credentials it still writes `build/CatCursor.dmg` and says that
notarization was skipped.

## Homebrew

`Formula/catcursor.rb` builds from the `rust` branch of
`https://github.com/zsy619/CatCursor.git`, version 2.0.0.

## Regression

`./regress.sh` and `./regress.sh --system`.
→ [[codebase/regression-suite]]

## Git

- `rust` is the product branch. `main` still points at the last Swift
  commit.
- `scratch/`, `.audit/`, `.omc/`, `build/` and `target/` are gitignored.
  `scratch/` holds the data generators and the Swift originals backup;
  it is local only, so anything needed by a build must live in `src/`.
