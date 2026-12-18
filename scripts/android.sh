#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
. scripts/env.sh
ndk="$ANDROID_HOME/ndk/28.2.13676358/toolchains/llvm/prebuilt/darwin-x86_64/bin"
export CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER="$ndk/aarch64-linux-android26-clang"
export CARGO_TARGET_AARCH64_LINUX_ANDROID_RUSTFLAGS="-C link-arg=-Wl,-z,max-page-size=16384"
cargo build --locked --release --lib --target aarch64-linux-android
python3 mobile/android/prepare.py
gradle --no-daemon -p mobile/android :app:assembleDebug :app:bundleRelease
mkdir -p dist
cp mobile/android/app/build/outputs/apk/debug/app-debug.apk dist/SteadyLanes-debug.apk
cp mobile/android/app/build/outputs/bundle/release/app-release.aab dist/SteadyLanes-unsigned.aab
"$ANDROID_HOME/build-tools/36.0.0/apksigner" verify dist/SteadyLanes-debug.apk
"$ANDROID_HOME/build-tools/36.0.0/zipalign" -c -P 16 4 dist/SteadyLanes-debug.apk
ls -lh dist/SteadyLanes-*
