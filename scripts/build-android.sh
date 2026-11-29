#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."
command -v cargo >/dev/null
command -v gradle >/dev/null
cargo ndk --version
rustup target add aarch64-linux-android
# cargo-ndk 4.x uses --platform / -P for the API level; -p selects a Cargo package.
if [[ -n "${ANDROID_NDK_HOME:-}" ]]; then
    export ANDROID_NDK_ROOT="$ANDROID_NDK_HOME"
    export ANDROID_NDK="$ANDROID_NDK_HOME"
fi
cargo ndk -t arm64-v8a --platform 28 -o android/app/src/main/jniLibs build --locked --release -p filmcraft-android
sdk_api="${FILMCRAFT_ANDROID_SDK:-36}"
# Maven Central returned HTTP 429 on a previous CI run. Retry only transient
# rate limiting, without rebuilding Rust or hiding genuine Gradle failures.
gradle_log="$(mktemp)"
trap 'rm -f -- "$gradle_log"' EXIT
for attempt in 1 2 3; do
    if gradle -p android --no-daemon -PfilmcraftAndroidSdk="$sdk_api" :app:assembleDebug 2>&1 | tee "$gradle_log"; then
        break
    else
        result=$?
        if [[ "$attempt" -eq 3 ]] || ! grep -Eq 'status code 429|HTTP[^0-9]*429|429 Too Many Requests' "$gradle_log"; then
            exit "$result"
        fi
        sleep "$((attempt * 30))"
    fi
done
echo "Debug APK: android/app/build/outputs/apk/debug/app-debug.apk"
