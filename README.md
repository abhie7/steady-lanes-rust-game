# Steady Lanes

**Two cars. One focus.**

Your left thumb steers one car. Your right thumb steers the other. A circle is worth one point, a square ends the run, and the circle you let slip past counts as a miss. How long can you keep both sides going?

[Download for Android](https://github.com/abhie7/steady-lanes-rust-game/releases/latest/download/SteadyLanes.apk) · [All releases](https://github.com/abhie7/steady-lanes-rust-game/releases)

<p>
  <img src="docs/screenshots/home.png" width="30%" alt="Home screen with two cars and the starting speed selector">
  <img src="docs/screenshots/play.png" width="30%" alt="Two cars collecting circles and dodging squares on the road">
  <img src="docs/screenshots/four-cars.png" width="30%" alt="Four cars in practice, each with its own color and pair of lanes">
</p>

### Why play?

Steady Lanes is for the spare minute when you want a game you can get straight into. Learn the two-thumb rhythm in the playable tour, chase your own record, or use Practice to see how many misses you can turn into clean passes. Runs and records stay on your device. Gameplay works offline.

- **Pick your pace.** Choose from nine starting speeds between 0.5× and 7×. Fixed keeps the rhythm steady. Rising gradually asks more of you.
- **Try four cars.** Open Settings → Modes. Each thumb now covers two tap zones, each with its own car and pair of lanes.
- **Make it yours.** Six themes, optional haptics, quiet-by-default audio, and reduced motion.

## Controls

| Action | Touch / mouse | Keyboard |
| --- | --- | --- |
| Start or retry | Play or Retry | Space or Return |
| Start practice | Practice | P from home |
| Switch left car | Tap left half | A or left arrow |
| Switch right car | Tap right half | D or right arrow |
| Pause or resume | Pause or Resume | Escape or Space |
| Select speed | Tap or drag the slider from 0.5× to 7× | Left and right on home |

A scored run ends when you miss a circle or hit a square. Resume gives you a three-count over the frozen road. Practice keeps rolling and counts would-be deaths.

**Progress and updates.** Settings → Game holds run history and the playable tour. Personal bests are tracked separately by starting speed, Fixed/Rising, and car count. To retain progress on Android, install an update over the existing game. Settings → About lets you check GitHub for updates or inspect current memory use.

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

Rust release builds use speed optimization (level 3), thin LTO, and one codegen unit. The Android script selects Gradle’s release variant and produces both an installable release APK and an **unsigned** release bundle for ARM64. After enabling USB debugging on your phone, connect it to this Mac, accept the device prompt and run

```sh
source scripts/env.sh
adb devices -l
adb install -r dist/SteadyLanes.apk
adb shell am start -n app.steadylanes.game/.MainActivity
```

The GitHub APK retains the original local debug signing certificate so existing players can update in place. Signing and compiler optimization are independent. For a separate distribution using your own release certificate, set `STEADY_RELEASE_KEYSTORE` and `STEADY_RELEASE_ALIAS` before running the Android script. It prompts for the password. An APK signed with a different key requires a separate install from the GitHub build.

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
| `mobile/` | Android Gradle project, iOS host and Mac bundle metadata |
| `scripts/`, `tools/` | Environment, build commands, artwork and sound source, notices |
| `dist/`, `target/` | Local deliverables and generated build files |

Use Rust 2021 conventions, snake_case for functions and files, UpperCamelCase for types and SCREAMING_SNAKE_CASE for constants. Keep game logic independent of Macroquad. Keep tests beside the code they exercise. Run rustfmt and Clippy before making a distribution build. Never edit files inside generated build directories. Lock dependency versions through Cargo.lock.

## Guides

- [Product, brand, game design, HLD and LLD](docs/design.md)
- [Device checks and performance targets](docs/verification.md)
- [Development environment and release process](docs/release.md)
- [Draft privacy and support copy](docs/store.md)
