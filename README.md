# Steady Lanes

Two cars. One focus. An offline Rust and Macroquad arcade game for portrait screens.

## Play now

On this Mac, open **dist/Steady Lanes.app**. The standalone build doesn't need a running development server. Choose Play for a scored run or Practice to continue through mistakes.

| Action | Touch / mouse | Keyboard |
| --- | --- | --- |
| Start or retry | Play or Retry | Space or Return |
| Start practice | Practice | P from home |
| Switch left car | Tap left half | A or left arrow |
| Switch right car | Tap right half | D or right arrow |
| Pause or resume | Pause or Resume | Escape or Space |
| Select speed | Tap or drag the slider from 0.5× to 7× | Left and right on home |

Collect the circles and avoid filled squares. Both shapes match their car. Fixed holds your chosen speed. Rising adds 0.01× about every 0.36 seconds throughout the run. Each circle adds exactly one point. One missed circle or collision ends a scored run. Use both hands on the keyboard to switch simultaneously. Open the sliders at top right for themes, sound, haptics and reduced motion. Haptic feedback is mobile-only.

Resume counts 1, 2, 3 over the frozen road. After a loss, wait for the two buttons to brighten (550 ms) and tap Retry or Home. Earlier touches cannot trigger them.

Settings → Modes → Start scored run starts four-car play. Each quarter of the road controls its own car across two lanes (A/S/K/L on desktop). Its records are separate from classic runs.

Settings → Game → Run history lists completed runs and runs exited through Pause, newest first. Android’s Check for updates contacts the public GitHub release feed on demand and downloads the newer APK with a progress indicator, checks its package and signing certificate, and opens the Android installation prompt. Tap Memory use in Settings → About for current process PSS. Switching apps pauses and checkpoints an active Android run for recovery.

When updating, install over the existing app to retain your settings. Scores for matching speed labels carry over. The old save is backed up on the first write. Retired half-step presets round down to the next available whole speed. Open Settings → Game → Replay tour for the playable driving lesson. Steer with either thumb, or use A/D or the arrow keys on Mac.

## Local development

The installed toolchain is isolated in the ignored `.tools` directory. From this directory in each new terminal run

```sh
source scripts/env.sh
cargo run --locked --release
```

This adds the local Rust, Android and Java tools to this shell. It doesn't change login profiles. If an editor cannot find rust-analyzer, launch it from this configured shell. The platform scripts source the environment automatically.

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo check --locked --lib --target aarch64-linux-android
cargo check --locked --lib --target aarch64-apple-ios
./scripts/macos.sh
./scripts/android.sh
```

To regenerate the local UI previews without changing your saved preferences on macOS, run `STEADY_PREVIEW=1 cargo run --locked`. The preview switch is only present in debug builds.

The Android script produces both an installable debug APK and an **unsigned** release bundle for ARM64. After enabling USB debugging on your phone, connect it to this Mac, accept the device prompt and run

```sh
source scripts/env.sh
adb devices -l
adb install -r dist/SteadyLanes-debug.apk
adb shell am start -n app.steadylanes.game/.MainActivity
```

Only use the install command with your intended test phone attached. The debug signing key is local to this environment. Keep it to update that build in place.

## Project layout

| Path | Responsibility |
| --- | --- |
| `src/lib.rs`, `src/main.rs` | Macroquad boot, main loop, desktop and mobile entry points |
| `src/app.rs` | Screen transitions, player actions, timing and record updates |
| `src/game/` | Deterministic simulation, movement, contact rules, seeded generation and tests |
| `src/input.rs` | Touch beginnings, keyboard, mouse and interruption handling |
| `src/ui/` | Logical viewport, shared controls, menus, road rendering and palettes |
| `src/storage.rs`, `src/platform/` | Versioned local data, application paths, JNI and haptics |
| `assets/` | Embedded art, audio, fonts and font licence |
| `mobile/` | Android Gradle project, future iOS host and Mac bundle metadata |
| `scripts/`, `tools/` | Environment, build commands, artwork and sound source, notices |
| `dist/`, `target/` | Local deliverables and generated build files |

Use Rust 2021 conventions, snake_case for functions and files, UpperCamelCase for types and SCREAMING_SNAKE_CASE for constants. Keep game logic independent of Macroquad. Keep tests beside the code they exercise. Run rustfmt and Clippy before making a distribution build. Never edit files inside generated build directories. Lock dependency versions through Cargo.lock.

## Guides

- [Product, brand, game design, HLD and LLD](docs/design.md)
- [Device checks and performance targets](docs/verification.md)
- [Development environment and release process](docs/release.md)
- [Draft privacy and support copy](docs/store.md)
