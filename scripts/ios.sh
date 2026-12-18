#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
. scripts/env.sh
cargo rustc --release --locked --lib --target aarch64-apple-ios --crate-type staticlib
stage=target/ios-device
mkdir -p "$stage" dist
cp -R mobile/ios/SteadyLanes.xcodeproj "$stage/"
cp -RL mobile/ios/SteadyIcons.xcassets "$stage/"
cp mobile/ios/main.m mobile/ios/Info.plist mobile/ios/DEVICE.md "$stage/"
cp target/aarch64-apple-ios/release/libsteady_lanes.a assets/fonts/OFL.txt "$stage/"
python3 tools/notices.py "$stage/ThirdPartyNotices.txt"
plutil -lint "$stage/SteadyLanes.xcodeproj/project.pbxproj" "$stage/Info.plist"
ditto -c -k --keepParent "$stage" dist/SteadyLanes-iPhone-device-project.zip
