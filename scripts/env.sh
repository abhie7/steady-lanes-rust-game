#!/bin/sh
# Source from the project root. Prefer the project toolchain when present.
if [ -d "$PWD/.tools/cargo/bin" ]; then
    export CARGO_HOME="$PWD/.tools/cargo" RUSTUP_HOME="$PWD/.tools/rustup"
    export PATH="$CARGO_HOME/bin:$PATH"
fi
if [ -d "$PWD/.tools/android" ]; then
    export JAVA_HOME="$PWD/.tools/jdk/Contents/Home"
    export ANDROID_HOME="$PWD/.tools/android"
    export ANDROID_USER_HOME="$PWD/.tools/android-user"
    export GRADLE_USER_HOME="$PWD/.tools/gradle-home"
    export PATH="$JAVA_HOME/bin:$ANDROID_HOME/platform-tools:$ANDROID_HOME/cmdline-tools/latest/bin:$PWD/.tools/gradle-8.13/bin:$PATH"
fi
