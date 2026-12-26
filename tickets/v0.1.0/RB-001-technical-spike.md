# RB-001 — Technical Spike: Walking Skeleton

| Field | Value |
|---|---|
| Ticket | RB-001 |
| Version milestone | v0.1.0 — Core Tracker Preview |
| Type | Technical spike / timeboxed proof |
| Status | Ready to start |
| Effort | M |
| Platforms | macOS reference Mac + reference Android tablet |
| Depends on | None |
| Blocks | FFI, audio-boundary, and threading decisions for the rest of v0.1.0 |
| Spec references | §2.1, §2.2, §8, §9.3, §10 |

## 1. Summary

Build the thinnest end-to-end Rowbit proof on both target platforms: a minimal Flutter UI that controls a Rust audio engine, plays a hard-coded sample-and-synth loop through the device, and renders the same loop offline to a WAV file.

This ticket proves that the chosen stack and architecture can actually deliver real-time audio plus offline rendering on the reference Mac and Android tablet before the project model, pattern editor, touch dock, effects UI, and full DSP are built.

This is not a public release and does not implement a tracker feature.

## 2. Goal

Reduce the highest technical risks in the Rust + Flutter stack to measured evidence and explicit decisions:

1. Flutter ↔ Rust FFI works cleanly on macOS and Android without putting Dart in the audio callback.
2. Core Audio and Oboe/AAudio can pull audio from the Rust renderer with stable, low-latency output on the reference devices.
3. Sample playback and a placeholder synth voice can share one Rust renderer for both live output and offline WAV export.
4. The Rust library builds and links into both Flutter apps through repeatable scripts.
5. Android audio lifecycle/focus and normal macOS output behavior are understood well enough to design v0.1.0.

## 3. Non-goals

Out of scope for RB-001:

- Project model, channels/pattern data structures, undo, serialization, recovery
- Pattern editor, order list, dock, sidebars, instrument editor, settings
- All ten row effects and the full timing system
- The production retro-flex synth, presets, or final sample instruments
- Project file format, autosave, library, native file pickers beyond writing the proof WAV to an accessible path
- Final visual design or accessibility work
- Packaging, signing, notarization, store setup, CI pipeline

Temporary proof code is allowed. It must be small, clearly marked, and either evolved into the v0.1.0 foundation or removed.

## 4. Fixed proof fixture

Unless a documented reason requires an adjustment, use this exact fixture so both platforms are compared against the same thing.

| Element | Fixture |
|---|---|
| Loop length | 8 rows at 120 BPM, 4 rows per beat = 1.000 second |
| Channels | 2, mixed to stereo |
| Channel 1 | Generated one-shot kick sample on rows 1 and 5, centered |
| Channel 2 | Placeholder synth tone on rows 1, 3, 5, 7: A3, C#4, E4, D4; short attack and decay; panned 30% left |
| Synth voice | Simple sine or pulse oscillator with a short amplitude envelope. This is not the retro-flex synth. |
| Live output | Stereo engine output at the device's operating sample rate, looping continuously |
| Offline output | Same engine code rendered at 48 kHz to a valid stereo 24-bit PCM WAV covering 4 loops (4.000 seconds) |
| UI | Minimal single screen: Play/Stop, Export WAV, and status/telemetry readouts |
| WAV destination | A known, accessible path displayed in the UI (system save-picker integration is not required for this ticket) |

The fixture deliberately exercises a sample voice, a synth voice, stereo panning, row timing, a seamless loop, live device output, and offline WAV writing in the smallest useful form.

## 5. Technical unknowns to resolve

### 5.1 Flutter ↔ Rust boundary

Evaluate at least one practical binding approach, starting with `flutter_rust_bridge`; a minimal C ABI with `dart:ffi` is the fallback if codegen or build integration is a problem.

Decide:

- How generated bindings are produced and checked in or regenerated.
- How the Rust library is built for macOS and each required Android ABI.
- How errors and status are returned to Flutter.
- How control commands reach the engine without blocking or allocating in the audio callback.

Acceptance for this decision: a clean rebuild is scriptable, Dart can call engine controls reliably, and the audio callback never passes through Dart.

### 5.2 Audio I/O ownership

Compare the two candidate boundaries:

- **Option A:** Rust owns the output stream/device (Core Audio on macOS; Oboe/AAudio on Android) and calls the renderer directly.
- **Option B:** A thin native platform layer owns the stream and pulls frames from a Rust C ABI render function.

Pick one based on real measurements and implementation behavior on both devices. Record why the alternative was rejected.

### 5.3 Threading and real-time handoff

- Audio callback performs no allocation, locking, filesystem access, logging, or blocking calls.
- Flutter/Dart controls start/stop and query status; it is never called from the audio callback.
- Shared state between UI commands and audio thread uses an allocation-free, lock-free handoff or immutable state swap.
- Loop wrap and stop/start are clean; no clicks, gaps, or drift.

### 5.4 Sample rate, buffer, and latency policy

- Record the device sample rate, requested buffer size, actual frames per callback, and any platform-reported latency.
- Test a low-latency configuration and a conservative fallback if the first is unstable.
- Decide whether the engine renders at the device rate or resamples; record the choice.
- Bluetooth output is not part of the latency pass/fail criterion; it may be checked as a behavior note only.

### 5.5 Build and reproducibility

- Record exact toolchain versions (Rust, Flutter, Dart, Xcode, Android SDK/NDK, Gradle, plugin/crate versions).
- Build scripts or documented commands must rebuild and run both apps from a clean checkout without undocumented IDE-only steps.
- Use placeholder application/package IDs where name clearance is incomplete.

### 5.6 Offline parity and determinism

- Confirm live audio and offline export use the same Rust render logic.
- Compare the 24-bit WAV rendered on macOS and Android.
- Target bit-identical files. If they differ, quantify the difference and identify the cause; the minimum pass bar is a maximum absolute sample difference of 1 LSB at 24-bit, with the cause understood and documented.

## 6. Step-by-step checklist

### Step 0 — Preflight

- [ ] Confirm reference devices and OS versions: 14-inch MacBook Pro (2021), Apple M1 Pro, 16 GB RAM; Android 16 tablet (record exact model).
- [ ] Record installed toolchain versions and verify Android device debugging and macOS build tools.
- [ ] Create the minimal repository layout for the spike (Rust crate, Flutter app, platform runners, docs) using placeholder package identifiers.
- [ ] Confirm the fixed proof fixture in Section 4.

### Step 1 — Flutter shells

- [ ] Create a minimal Flutter app that builds and launches on macOS and Android.
- [ ] Lock Android to landscape orientation for the spike.
- [ ] Show a placeholder status line and the Play/Stop and Export buttons; no production UI work.

### Step 2 — Rust core skeleton and FFI

- [ ] Create a Rust crate exposing a version/probe call and the engine entry points needed by the spike.
- [ ] Build the Rust library for macOS and Android (at minimum `arm64-v8a`; add emulator ABI only if needed).
- [ ] Wire the binding into Flutter and verify Rust code executes on both devices.
- [ ] Add build script(s) or documented commands for both platforms. Verify from a clean build directory.

### Step 3 — Audio output

- [ ] Implement the chosen audio boundary from Section 5.2 on macOS and Android.
- [ ] Connect the stereo callback to the Rust renderer; keep Dart out of the callback.
- [ ] Verify device audio plays a simple test tone from the Rust engine on both devices.
- [ ] Record the audio backend, device name, sample rate, buffer frames, buffer duration, and any obtainable latency figures.

### Step 4 — Proof loop engine

- [ ] Add sample playback for the generated one-shot kick.
- [ ] Add the placeholder synth voice with short amplitude envelope.
- [ ] Implement the fixed 8-row / 2-channel / stereo-panned loop with exact frame timing and a seamless 1.000-second wrap.
- [ ] Verify the loop contains the correct event schedule, panning, and no audible gap at the loop boundary.
- [ ] Verify stop/restart is clean and does not require restarting the app.

### Step 5 — Offline WAV export and parity

- [ ] Add an offline render path using the same render logic for the fixed fixture: 4 loops at 48 kHz, stereo, 24-bit PCM.
- [ ] Write the WAV to an accessible location, display the path in the UI, and verify it opens and plays in an external player.
- [ ] Run the export on both platforms and compare the files; record hashes and/or sample-difference metrics.
- [ ] If outputs differ beyond the target, diagnose and document the cause.

### Step 6 — Lifecycle and behavior

- [ ] Android: background the app and return; lock/unlock the screen; trigger an audio-focus interruption (for example, another app playing audio); record behavior and ensure no crash or stuck audio.
- [ ] Android: attempt rotation and confirm landscape lock.
- [ ] macOS: stop/start, switch output device or connect headphones if available, change focus, and quit cleanly.
- [ ] Record all anomalies and any workaround or follow-up ticket needed.

### Step 7 — Soak and measurements

- [ ] Play the loop continuously for at least 5 minutes on each reference device with the app in the foreground and the screen on.
- [ ] Record underruns/glitches, buffer settings, latency observations, and approximate CPU/memory behavior.
- [ ] Test a second, more conservative buffer configuration if the low-latency setting shows instability.
- [ ] Fill in the measurement table in the spike report.

### Step 8 — Report and decision

- [ ] Write `docs/spikes/v0.1.0-technical-spike.md` with setup, commands, measurements, issues, and recommendation.
- [ ] Record decisions (short ADRs or report sections) for FFI approach, audio ownership, threading/handoff, buffer/sample-rate policy, determinism result, and repository/build layout.
- [ ] List follow-up tickets needed for production v0.1.0 work.
- [ ] Label or remove temporary fixture code so it cannot be mistaken for final instrument/UI implementation.
- [ ] Record the final decision: **Go**, **Adjust**, or **Stop**.

## 7. Pass/fail criteria

### 7.1 Go criteria

The spike passes and v0.1.0 implementation proceeds when all of the following are true:

1. **Both apps run the loop live on the reference devices:** macOS and Android build, launch, play, stop, and restart the fixed proof loop without crashes.
2. **Stable audio:** 5 minutes of continuous foreground playback on each reference device produces no audible dropouts or glitches in the steady-state low-latency configuration; measured/observed underruns are zero or explained by a documented, avoided test condition.
3. **Real-time discipline:** the audio callback path contains no allocation, locking, blocking I/O, or Dart involvement; commands from Flutter arrive safely, and stop/start and loop wrap are clean.
4. **Offline export works on both platforms:** each platform produces a valid 48 kHz/24-bit stereo WAV of 4 loops from the same Rust renderer; external players open it; it sounds equivalent to the live loop.
5. **Cross-platform parity:** WAV outputs from macOS and Android are bit-identical, or differ by at most 1 LSB at 24-bit with the cause identified and documented.
6. **Latency is acceptable or a hardware floor is proven:** configured output buffer duration is at or below the targets (about 10 ms on macOS, about 20 ms on Android) on the reference devices. If a device's real floor is higher, measurements/evidence document the floor, and the recommendation explains how the target and app behavior should adapt. Bluetooth is excluded.
7. **Lifecycle is survivable:** Android background/foreground, audio-focus interruption, and macOS output/focus changes do not crash the app or leave it producing stuck audio; behavior is documented and any remaining production work has follow-up tickets.
8. **Reproducible build:** from a clean checkout, documented commands rebuild and run the proof on both platforms without undocumented manual steps; versions are pinned/recorded.
9. **Decisions are recorded:** the spike report states Go and captures the final choices for FFI, audio boundary, threading, sample-rate/buffer policy, project layout, and follow-up work.

### 7.2 Adjust triggers

Stop and revise the architecture before continuing v0.1.0 if any of these occur and cannot be resolved with a contained adjustment:

- Real-time audio on either reference device requires Dart in the callback, callback allocation/locking, or suffers persistent dropouts during the 5-minute soak.
- The FFI/build integration is too fragile to rebuild reproducibly or requires undocumented manual intervention.
- The same Rust renderer cannot serve both live audio and offline export, or cross-platform output diverges beyond the parity bar for unexplained reasons.
- Android audio lifecycle cannot be made safe without changing the audio-boundary choice or stack.
- Meeting acceptable latency requires a platform path outside the chosen architecture and no practical fallback is found.

An **Adjust** outcome is a valid spike result: it must state the evidence, the revised architecture, and what to prototype next. Do not hide a failed assumption by adding scope.

## 8. Deliverables

- Working spike code on a clearly named branch or directory with placeholder identifiers as needed.
- Build/run instructions for macOS and Android.
- `docs/spikes/v0.1.0-technical-spike.md` containing:
  - Environment and toolchain versions
  - Final architecture decisions and alternatives rejected
  - Build/run commands
  - Measurement table for both devices
  - WAV parity result (hashes and/or difference metrics)
  - Lifecycle/interruption observations
  - Known issues and follow-up tickets
  - Final Go / Adjust / Stop recommendation
- List of production tickets or ticket updates needed for the remainder of v0.1.0.

## 9. Measurement record

Fill in for each device/configuration; add rows as needed.

| Field | macOS reference | Android reference |
|---|---|---|
| Device / OS | MacBook Pro 14-inch 2021, M1 Pro, 16 GB, macOS version: | Android 16 tablet, exact model/RAM: |
| Build commit / date | | |
| Flutter / Dart / Rust versions | | |
| FFI approach | | |
| Audio backend / API | | |
| Output device tested | | |
| Device sample rate | | |
| Requested / actual buffer frames | | |
| Buffer duration | | |
| Reported or estimated latency | | |
| Underruns / audible glitches in 5-minute soak | | |
| Offline WAV hash (4 loops) | | |
| Cross-platform comparison result | | |
| Lifecycle notes | | |

## 10. Execution log

| Date | Status | Notes |
|---|---|---|
| 2026-12-26 | Ready | Ticket written; not started. |
