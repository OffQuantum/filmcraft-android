# Experimental native Android port

This development branch adds a separate Rust cdylib host to the existing workspace. It uses the actual FilmCraft engine and egui editor, not a WebView. Android 17 devices, arm64-v8a, and Vulkan are the initial targets. CI defaults to compile/target API 36 for the first compatible smoke build because its SDK catalog did not expose API 37. API 37 remains an explicit workflow_dispatch option; Android 17-specific target behavior is not tested by the API 36 build. Android API 28 is the native minimum. Desktop entry points are unchanged.

## Build locally

Install JDK 17, Gradle 8.13, Rust 1.95, Android SDK platform 36 (or 37 if available) and NDK r28c (28.2.13676358). Set ANDROID_HOME and ANDROID_NDK_HOME, then:

    cargo install cargo-ndk --locked --version 4.1.2
    bash scripts/build-android.sh
    # For an installed API 37 SDK: FILMCRAFT_ANDROID_SDK=37 bash scripts/build-android.sh
    adb install -r android/app/build/outputs/apk/debug/app-debug.apk
    adb shell am start -n com.offquantum.filmcraft.android/android.app.NativeActivity
    adb logcat -s FilmCraftAndroid

The build uses Cargo.lock with --locked. The Android lockfile passed Cargo's resolver in Actions run 46141009017. The Gradle configuration accepts -PfilmcraftAndroidSdk=37 for the separate API 37 build.

## Acceptance gates

- [x] Cross-compile and package a debug APK (API 36 compatibility baseline; verified in Actions run 46141009017).
- [ ] Build with compile/target API 37 when the SDK is available.
- [ ] Launch on a physical Android 17 ARM64 device with Vulkan; confirm the editor and demo timeline appear.
- [ ] Exercise touch, back, suspend/resume, rotation, resize, and recovery.
- [ ] Implement Android Storage Access Framework import/export and persistent media access.
- [ ] Connect audio playback, then hardware MediaCodec decode/encode and benchmark thermal/memory behavior.
- [ ] Adapt desktop docking and shortcuts for touch; support stylus, mouse and keyboard.
- [ ] Restore Android accessibility integration (AccessKit requires GameActivity; the NativeActivity bootstrap disables only eframe's AccessKit feature on Android).
- [ ] Verify restricted ArtCraft images are absent from the Android binary and audit remaining branding before wider distribution; preserve MIT/Apache notices and attribution.
- [x] Verify the committed lockfile with Cargo --locked (run 46141009017).
- [ ] Validate 16 KB page-size compatibility and release signing.

The first API 36 ARM64 APK build succeeded in Actions run 46141009017. No runtime test is asserted yet. The demo is the initial smoke target. File-picker integration, audio, hardware video codecs and release distribution are deliberately incomplete. Do not advertise this branch as a working mobile editor until device acceptance passes.

## Debug download

The Android native bootstrap workflow uploads a seven-day ARM64 debug artifact after APK signature, alignment, known upstream image and license-asset checks. This is an unofficial development build for device testing, not a store release. Download the zip from the successful run's Artifacts section, extract the APK, and install it using adb or the system package installer. The artifact includes SHA256SUMS.txt and upstream notices. Android 17 launch, functionality, and complete redistribution compliance have not been verified.

## Android mobile shell

The device smoke test reported the desktop UI opened on Android but was crowded and overlapped system bars. The next build uses a dedicated Android shell instead of desktop docking: Edit (program monitor and tracks), Media (project/source), Tracks (full timeline), Clip (properties/effects/color), and Export (single-column settings/preview/queue). Compact landscape uses a navigation rail and a side-by-side edit workspace when space allows; portrait stacks the monitor and timeline. Android reserves fallback system-bar space, replaces desktop monitor controls and track headers, and exposes selection, razor, pan, fit, undo/redo and zoom buttons. Existing desktop code paths remain intact. Geometry tests cover both orientations. Device testing is still needed; pinch gestures, SAF file access, audio, accessibility, and full touch optimization of the reused panels are not claimed complete. The debug signing key may change between CI runners, so updating an existing install can require uninstalling it first (back up app-private projects before doing so).
