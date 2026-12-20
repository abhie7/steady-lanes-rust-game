#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
. scripts/env.sh
ndk="$ANDROID_HOME/ndk/28.2.13676358/toolchains/llvm/prebuilt/darwin-x86_64/bin"
export CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER="$ndk/aarch64-linux-android26-clang"
export CARGO_TARGET_AARCH64_LINUX_ANDROID_RUSTFLAGS="-C link-arg=-Wl,-z,max-page-size=16384"
cargo build --locked --release --lib --target aarch64-linux-android
python3 mobile/android/prepare.py
gradle --no-daemon -p mobile/android :app:assembleRelease :app:bundleRelease
mkdir -p dist
# Preserve update compatibility with existing GitHub installs.
signer="$ANDROID_HOME/build-tools/36.0.0/apksigner"
"$signer" sign --ks "${ANDROID_USER_HOME:-$HOME/.android}/debug.keystore" --ks-pass pass:android \
    --out dist/SteadyLanes.apk mobile/android/app/build/outputs/apk/release/app-release-unsigned.apk
cp mobile/android/app/build/outputs/bundle/release/app-release.aab dist/SteadyLanes-unsigned.aab
"$ANDROID_HOME/build-tools/36.0.0/apksigner" verify dist/SteadyLanes.apk
"$ANDROID_HOME/build-tools/36.0.0/zipalign" -c -P 16 4 dist/SteadyLanes.apk
ls -lh dist/SteadyLanes-*
