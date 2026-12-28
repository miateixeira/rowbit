# Rowbit

Rowbit is a tracker DAW for composing songs in a vertical pattern grid. It targets **macOS** and **Android tablets** with feature parity, using a shared **Rust** audio engine and a shared **Flutter** interface.

> **Make a sound → program patterns → arrange them → save and reopen → export WAV.**

## Status

Pre-implementation. The v0 specification and release train are confirmed, and the first v0.1.0 ticket is ready to start.

- **Current version target:** `v0.1.0` — Core Tracker Preview
- **First ticket:** [Issue #1](https://github.com/miateixeira/rowbit/issues/1) — `RB-001` Technical Spike: Walking Skeleton

## Project tracking

The backlog is broken into atomic issues grouped by version milestones on GitHub:

- **[Issues](https://github.com/miateixeira/rowbit/issues)** — atomic tickets with acceptance criteria, labels, and dependencies
- **[Milestones](https://github.com/miateixeira/rowbit/milestones)** — `v0.1.0` through `v1.2.0`, plus the unversioned `Backlog — v2+`

## Documentation

- **[Rowbit v0 Specification, Release Train, and Roadmap](rowbit-v0-spec-and-roadmap.md)** — product scope, behavior, architecture, release versions, and ticket workflow
- **[RB-001 Technical Spike](tickets/v0.1.0/RB-001-technical-spike.md)** — proof-of-concept criteria, checklist, and pass/fail gates

## Planned stack

- **Core engine:** Rust (project model, sequencing, sample playback, synth, export)
- **UI:** Flutter / Dart, shared across macOS and Android
- **Audio I/O:** Core Audio on macOS; Oboe/AAudio on Android
- **Connectivity:** fully offline and local

## Contributing

Work is issue-by-issue: one issue → one branch → atomic commits → one PR, reviewed and merged by the maintainer. See [`CONTRIBUTING.md`](CONTRIBUTING.md) for the workflow and [`AGENTS.md`](AGENTS.md) for the agent working agreement. Run `./scripts/setup-dev.sh` after cloning to enable the local hooks.

UI/UX is designed before implementation through checked-in HTML/CSS interactive prototypes and a small Flutter Design Lab, then approved in a design handoff before UI tickets begin. See [the design workflow](CONTRIBUTING.md#3-design-workflow-uiux); no Figma is required.

## License

Rowbit is released under the [MIT License](LICENSE).
