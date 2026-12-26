# Rowbit

Rowbit is a tracker DAW for composing songs in a vertical pattern grid. It targets **macOS** and **Android tablets** with feature parity, using a shared **Rust** audio engine and a shared **Flutter** interface.

> **Make a sound → program patterns → arrange them → save and reopen → export WAV.**

## Status

Pre-implementation. The v0 specification and release train are confirmed, and the first v0.1.0 ticket is ready to start.

- **Current version target:** `v0.1.0` — Core Tracker Preview
- **First ticket:** `RB-001` — Technical Spike: Walking Skeleton

## Documentation

- **[Rowbit v0 Specification, Release Train, and Roadmap](rowbit-v0-spec-and-roadmap.md)** — product scope, behavior, architecture, release versions, and ticket workflow
- **[RB-001 Technical Spike](tickets/v0.1.0/RB-001-technical-spike.md)** — proof-of-concept criteria, checklist, and pass/fail gates

## Planned stack

- **Core engine:** Rust (project model, sequencing, sample playback, synth, export)
- **UI:** Flutter / Dart, shared across macOS and Android
- **Audio I/O:** Core Audio on macOS; Oboe/AAudio on Android
- **Connectivity:** fully offline and local

## License

Rowbit is released under the [MIT License](LICENSE).
