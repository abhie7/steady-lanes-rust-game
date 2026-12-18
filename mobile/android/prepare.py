"""Use the Java host shipped by the exact miniquad version pinned in Cargo.lock."""
import json
import pathlib
import shutil
import subprocess

Path = pathlib.Path
metadata = json.loads(subprocess.check_output(
    ["cargo", "metadata", "--format-version=1", "--locked", "--offline"]))
package = next(p for p in metadata["packages"] if p["name"] == "miniquad")
java = Path(package["manifest_path"]).parent / "java"
output = Path("mobile/android/app/build/generated/steady")
for folder in ["java", "jniLibs/arm64-v8a", "res/drawable-xxxhdpi"]:
    (output / folder).mkdir(parents=True, exist_ok=True)
host = (java / "MainActivity.java").read_text()
assert "//% MAIN_ACTIVITY_BODY" in host
host = host.replace("TARGET_PACKAGE_NAME", "app.steadylanes.game")
host = host.replace("LIBRARY_NAME", "steady_lanes")
host = host.replace("//% MAIN_ACTIVITY_BODY", Path("mobile/android/ActivityMethods.java.inc").read_text())
surface_change = "QuadNative.surfaceOnSurfaceChanged(surface, width, height);"
assert host.count(surface_change) == 1
host = host.replace(surface_change, surface_change + "\n        ((MainActivity)getContext()).requestDisplayRate(surface);")
key = "public boolean onKey(View v, int keyCode, KeyEvent event) {"
assert host.count(key) == 1
host = host.replace(key,key + """
        if (keyCode == KeyEvent.KEYCODE_VOLUME_UP || keyCode == KeyEvent.KEYCODE_VOLUME_DOWN
                || keyCode == KeyEvent.KEYCODE_VOLUME_MUTE) return false;
""")
on_stop = "super.onStop();"
assert host.count(on_stop) == 1
host = host.replace(on_stop, on_stop + "\n        if (isFinishing()) applyBackgroundIcon();")
for hook, call in [("ON_RESUME", "postFrameCallback"), ("ON_PAUSE", "removeFrameCallback")]:
    marker = "//% MAIN_ACTIVITY_" + hook
    assert host.count(marker) == 1
    lifecycle = ("setVolumeControlStream(android.media.AudioManager.STREAM_MUSIC); if (apkUpdate == null) apkUpdate = new ApkUpdate(this); apkUpdate.resume();" if hook=="ON_RESUME" else "saveActiveRun(); if (apkUpdate != null) apkUpdate.pause();")
    host = host.replace(marker, lifecycle + f"android.view.Choreographer.getInstance().{call}(frameClock);")
(output / "java/MainActivity.java").write_text(host)
shutil.copy("mobile/android/ApkUpdate.java",output / "java")
shutil.copy(java / "QuadNative.java", output / "java")
shutil.copy("assets/art/launcher.png", output / "res/drawable-xxxhdpi/cars_foreground.png")
(output / "res/drawable-nodpi/steady_lanes.png").unlink(missing_ok=True)
shutil.copy("target/aarch64-linux-android/release/libsteady_lanes.so", output / "jniLibs/arm64-v8a")
for art in Path("assets/art").glob("launcher_*.png"):
    shutil.copy(art, output / "res/drawable-xxxhdpi" / art.name)
notices = output / "assets"
notices.mkdir(exist_ok=True)
shutil.copy("assets/fonts/OFL.txt", notices)
subprocess.run(["python3", "tools/notices.py", notices / "ThirdPartyNotices.txt"], check=True)
