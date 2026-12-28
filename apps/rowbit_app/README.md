# Rowbit Spike App (RB-001)

Minimal Flutter proof app for issue #1. It controls the Rust `rowbit_spike_ffi` bridge to play the fixed RB-001 fixture through Core Audio (macOS) or AAudio (Android), shows callback telemetry, and exports the same engine's 4-loop 48 kHz / 24-bit stereo WAV.

This is **not** the production Rowbit UI or project model. Everything here is spike scope.

## Prerequisites

- Flutter 3.50.1 / Dart 3.14.0 (web target is not used by this proof)
- Rust via rustup with toolchain `1.101.0` and target `aarch64-linux-android` (see `packages/rowbit_spike_ffi/rust/rust-toolchain.toml`)
- macOS: full Xcode installed/active and CocoaPods
- Android: OpenJDK 21, Android SDK platform 36, build-tools 36.1.0, NDK 28.2.13676358, `adb`, and an arm64 Android 16 tablet with USB debugging authorized
- `ANDROID_HOME` / `ANDROID_SDK_ROOT`, `ANDROID_NDK_HOME`, and `JAVA_HOME` exported for Android builds

`native_toolchain_rust` (Dart build hooks) builds the Rust library for the target and bundles it automatically; no manual `.so`/`.dylib` copying is required.

## Run

```sh
flutter pub get
flutter run -d macos
flutter run -d <android-device-id>
```

The UI has three controls: **Play**, **Stop**, and **Export WAV**, plus live telemetry from the Rust engine (backend, device, sample rate, channels/format, callback frame counts and durations, callback/error counts).

WAV export writes `rowbit-spike.wav` (4 loops = 4.000 s, 48 kHz, 24-bit stereo PCM, 1,152,044 bytes):

- macOS: the app documents directory inside the sandbox container
- Android: the app-specific external files directory (`/storage/emulated/0/Android/data/com.example.rowbit_app/files/rowbit-spike.wav` on the reference tablet)

The exact exported path is shown in the app after export.

## Automated proof tests

With a device/emulator running:

```sh
# Start/stop audio, live callback measurements, export WAV, print stats and SHA-256.
flutter test integration_test/spike_test.dart -d macos
flutter test integration_test/spike_test.dart -d <android-device-id>

# 5-minute continuous playback soak (override duration for a quick smoke check).
flutter test integration_test/soak_test.dart -d macos
flutter test integration_test/soak_test.dart -d <android-device-id>
flutter test integration_test/soak_test.dart -d macos --dart-define=SOAK_SECONDS=20
```

The tests print `RB-001_TEST_RESULT` / `RB-001_SOAK_RESULT` lines with backend, device, sample rate, format, callback frame sizes/durations, callback/error counts, exported WAV SHA-256, and soak deltas.

## Android-specific notes for the spike

- `minSdk` is 29 so the NDK linker targets an API level that provides `libaaudio` (AAudio was introduced in API 26).
- `MainActivity` loads `rowbit_spike` through `System.loadLibrary` before Flutter starts so `JNI_OnLoad` can publish the Android application context required by cpal's AAudio backend.
- Play requests Android audio focus; focus loss/duck calls the native stop function. Stop/lifecycle pause abandons focus.
- The debug build includes `FocusProbeService`, a debug-only helper for exercising audio-focus loss via adb:
  `adb shell am startservice -n com.example.rowbit_app/.FocusProbeService`
- The spike manifest requests landscape (`sensorLandscape`); verify behavior on Android 16 large-screen policy when testing.

## Placeholder identifiers

`com.example.rowbit_app` and `com.example.rowbitApp` are placeholders until name/package-ID clearance. They are not release IDs.
