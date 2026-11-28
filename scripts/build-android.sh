#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."
command -v cargo >/dev/null
command -v gradle >/dev/null
cargo ndk --version
rustup target add aarch64-linux-android
cargo ndk -t arm64-v8a -p 28 -o android/app/src/main/jniLibs build --release -p filmcraft-android
gradle -p android --no-daemon :app:assembleDebug
echo "Debug APK: android/app/build/outputs/apk/debug/app-debug.apk"
