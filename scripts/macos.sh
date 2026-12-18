#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
. scripts/env.sh
cargo build --locked --release --bin steady-lanes
app="dist/Steady Lanes.app"
resources="$app/Contents/Resources"
icons=target/SteadyLanes.iconset
mkdir -p "$resources" "$app/Contents/MacOS" "$icons"
for size in 16 32 128 256 512; do
    sips -z "$size" "$size" assets/art/icon.png --out "$icons/icon_${size}x${size}.png" >/dev/null
    double=$((size * 2))
    sips -z "$double" "$double" assets/art/icon.png --out "$icons/icon_${size}x${size}@2x.png" >/dev/null
done
iconutil -c icns "$icons" -o "$resources/SteadyLanes.icns"
cp target/release/steady-lanes "$app/Contents/MacOS/steady-lanes"
cp mobile/macos/Info.plist "$app/Contents/"
cp assets/fonts/OFL.txt "$resources/"
python3 tools/notices.py "$resources/ThirdPartyNotices.txt"
codesign --force --sign - "$app"
codesign --verify --strict "$app"
