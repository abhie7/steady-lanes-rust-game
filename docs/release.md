# Development environment and release

## Setup on another Apple Silicon Mac

Use Apple's command-line tools, stable Rust via rustup with rustfmt, Clippy, rust-src and rust-analyzer, and Python 3. The tested workspace uses Rust 1.100.1. From the project root run

```sh
rustup component add rustfmt clippy rust-analyzer rust-src
rustup target add aarch64-linux-android aarch64-apple-ios aarch64-apple-ios-sim
cargo fetch --locked
cargo test --locked
```

For Android set JAVA_HOME to JDK 17 and ANDROID_HOME to the Android SDK. Put Gradle 8.13 and the Android command-line tools on PATH. Install these exact components with the SDK manager and review the licence before accepting.

```sh
sdkmanager "platform-tools" "platforms;android-36" "build-tools;36.0.0" "ndk;28.2.13676358"
./scripts/android.sh
```

The Rust library is compiled by the NDK's API 26 ARM64 linker with 16 KB segment alignment. The host is generated from the miniquad source locked by Cargo. The Java extension supplies the files directory and a UI-thread haptic pulse. Gradle packages the native library, launch icon and notices. The APK verifier and alignment checker run after assembly. No emulator, system Java installation, Android Studio or separate cargo-ndk plugin is needed for this workflow.

## Artwork and sound

Assets are already bundled. To regenerate the coupe, icon or two short cues from this directory on macOS use `swift tools/art.swift` and `python3 tools/sounds.py`. Space Grotesk is bundled under its OFL, with 500 and 700 weight instances for interface text and headings. Native packages include third-party notices generated from dependency metadata and the available licence files.

## Distribution checklist

- Keep the title and provisional identifier `app.steadylanes.game` consistent. Verify trademark and store availability before creating permanent records. Reserve the identifiers under the actual publisher. Complete personal account verification and review which publisher details will be visible.
- Verify the [device checklist](verification.md) on actual phones. Review privacy disclosures, content ratings and final screenshots against the shipping build. Publish the support and privacy pages with a real contact address. No game server is needed.
- Android targets API 36 and supports ARM64 from Android 8.0. Increment versionCode on each upload. Use an upload key kept outside the project, back it up and sign a copy of the unsigned AAB. Enrol in Play App Signing. Never submit the debug APK. Run internal testing, then meet the Play Console personal account closed-test requirements before applying for production access.
- Run `./scripts/ios.sh` to build the iPhone ARM64 static library and package it with the UIKit host, Xcode project, icons and notices. The extracted device kit includes `DEVICE.md`. Use full Xcode and your own signing team to install on test phones or archive for TestFlight.
- Recheck store requirements at submission. Developer enrolment, fees, signing credentials, public pages and store uploads are separate from local builds. The Mac bundle is locally ad-hoc signed for trying the game here.
