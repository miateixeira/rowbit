# Rowbit — v0 Specification, Release Train, and Roadmap

**Name:** Rowbit (trademark and identifier clearance pending)  
**Status:** v0 baseline confirmed; release train adopted  
**Date:** 2026-12-26

---

## 1. Product definition

Rowbit is a tracker DAW for composing songs by entering notes and effects into a vertical pattern grid, using bundled sample instruments and one built-in synth. v0 completes one loop exceptionally well:

> **Make a sound → program patterns → arrange them → save and reopen → export WAV.**

### 1.1 Context

| Item | Decision |
|---|---|
| Platforms | macOS and Android tablets, with equal feature sets in v0 |
| Desktop target | macOS only in v0 |
| Android target | Tablets only, landscape only, 8-inch class and larger |
| Development context | Solo, full-time |
| Distribution | Open source under the MIT License |
| Connectivity | Fully offline and local: no accounts, network calls, cloud sync, or telemetry |
| Stack | Rust shared core; Flutter/Dart shared adaptive UI; minimal native platform glue |

Throughout this document, **v0** means the complete v0 feature baseline. It is delivered in stages through **v0.1.0 → v0.2.0 → v0.3.0**; unless a specific version is named, v0 requirements describe the **v0.3.0 baseline release**. See Section 9.

### 1.2 v0 success criteria

v0 is successful when a user can, on either platform:

1. Create a new project from the built-in sounds and compose a multi-pattern song with drums, bass, chords, and melody across sample and synth instruments.
2. Reuse patterns in the order list and loop a pattern while editing, hearing note, instrument, volume, effect, and structural edits without stopping playback.
3. Save the project, reopen it, and recover recent work after an unclean exit.
4. Open the same project on the other platform and get identical playback and export.
5. Export the full song to a WAV that matches live playback, at 44.1 or 48 kHz, in 16- or 24-bit stereo.
6. Complete all of the above without touching hex codes, a CLI, or any network-connected feature.

### 1.3 Product principles

- **Tracker-first:** vertical time, rows and channels, compact data entry, reusable patterns, order-list arrangement, and per-row effects.
- **Two first-class inputs:** keyboard-speed editing on macOS; touch-first composition on Android tablets.
- **One shared brain:** sequencing, editing semantics, sound, project format, and export live in Rust and behave identically on both platforms.
- **Offline and self-contained:** a project is one file; all built-in content works with no network.
- **Retro-capable, not retro-trapped:** square/triangle/noise character is available, but the synth and sample engine support general electronic music too.
- **Strict v0 scope:** no half-built features from later releases.

---

## 2. Platforms, architecture, and interface

### 2.1 Architecture

**Rust core (shared by both apps)**

- Project model, editing operations, undo/redo, pattern/order logic, and instrument state.
- Sequencer, sample playback, retro-flex synth, master gain, offline rendering, WAV encoding, serialization, and recovery snapshots.
- Real-time render function exposed through a thin C ABI; high-level model and editing API exposed to Dart through generated FFI bindings (`flutter_rust_bridge` or equivalent).
- No allocation, locks, or blocking I/O in the real-time audio callback. UI-to-audio changes pass through lock-free command/state handoff.

**Flutter UI (shared across platforms)**

- One adaptive Dart/Flutter interface for macOS and Android, with layouts and input handling tuned per form factor.
- Pattern grid, controls, meters, and panels are custom-drawn for a consistent studio look and reliable performance.
- Editing semantics stay in the Rust core; UI layers own presentation, selection state, navigation, and platform integration.

**Platform boundary**

- **macOS:** Core Audio output; native-style menus, file dialogs, and document workflow as far as the Flutter desktop runner allows; minimal native glue for files, lifecycle, and packaging.
- **Android:** Oboe/AAudio output; native platform glue for audio focus and interruptions, lifecycle, file import/export/share, and orientation lock; Flutter UI otherwise.
- Live playback and WAV export use the same Rust renderer.

**Build and licensing**

- Single monorepo: Rust workspace, Flutter app, platform runners.
- Permissive third-party dependencies only; no AGPL/GPL-only components.
- macOS app and Android app built from the same Dart UI code, with platform-specific shells and packaging.

### 2.2 Platform baselines

Confirmed for v0:

- **macOS:** macOS 12 or later; universal build for Apple Silicon and Intel.
- **Android:** Android 10 (API 29) or later; tablets with at least an 8-inch display; landscape orientation locked in v0.
- **Minimum tablet layout target:** roughly 960 dp logical width in landscape, adapting upward to larger tablets.
- **Reference Mac:** 14-inch MacBook Pro (2021), Apple M1 Pro, 16 GB RAM.
- **Reference Android tablet:** the developer's Android 16 tablet (exact model recorded in QA notes). Additional tablet models are recommended before the public v0.3.0 release.

### 2.3 macOS experience

- Single-window workspace with the **pattern editor as the hub**.
- **Top bar:** Play/Stop, Pattern/Song mode, Loop, Start from Cursor, playhead/pattern position, BPM and rows-per-beat readouts, edit step, octave, active instrument, compact/expanded toggle, master gain, and stereo peak meter.
- **Left sidebar (collapsible):** order list with pattern references, reuse indication, and order editing.
- **Right sidebar (collapsible):** instrument list and instrument editor (retro-flex synth controls in v0).
- Song settings, export, and recovery prompts open as sheets or dialogs; project open/save uses system file dialogs.
- Starts in **expanded** row view; each device remembers its last view choice.
- **Keyboard-first editing:** fixed default QWERTY tracker keymap covering at least two octaves, octave up/down, Note Off, arrow/Tab navigation, typing or scrolling values, shortcuts, edit step, and note preview. No key remapping in v0.
- Mouse selection, context menus for common edit operations, and wheel/typing editing on values.
- Full keymap and shortcut table are specified in the UX annex before UI implementation.

### 2.4 Android tablet experience

- **Landscape-only** tablet UI. No phone or portrait layout in v0.
- Base layer: transport/output bar, pattern grid, and a **contextual edit dock** at the bottom.
- Top strip and dock may wrap to two rows on smaller tablets; the pattern stays the primary surface.
- Secondary surfaces:
  - Order list slides in from one side.
  - Instrument list/editor slides in from the other side or as a large sheet.
  - Song settings and export open as sheets.
  - A separate **project library** screen is the Android home surface for new/open/import/manage projects.
- Starts in **compact** row view; each device remembers its last view choice.
- **Grid gestures:**
  - Tap a cell to select it.
  - One-finger drag scrolls the grid.
  - Long-press, then drag, selects a rectangle; drag handles adjust it.
  - Tapping a row or channel header selects that whole row or channel.
  - No pinch-zoom in v0.
- **Contextual edit dock:** adapts to the selected cell's column and keeps the grid visible.
  - **Note:** 12 equal-size note buttons (C through B, all semitones), octave −/+, Note Off, and note preview. A **piano toggle** swaps in a mini piano keyboard of roughly 1.5–2 octaves with octave shift. Both use identical insert → preview → advance behavior.
  - **Instrument:** instrument chips grouped into Samples and Synth.
  - **Volume / panning:** large steppers or sliders with clear readouts.
  - **Effect:** named effect picker and controls in natural units for that effect. No hex entry.
  - **Selection:** selection actions (cut/copy/paste/clear/transpose) appear when a rectangle is active.
- Touch targets at least 48 dp; no hover-dependent affordances.
- Android back closes an open panel/sheet before leaving the project.
- All v0 features are available on Android; only the layout and input grammar differ from macOS.

### 2.5 Shared row views

Every row keeps all fields at all times: **note, instrument, volume, panning, effect, value(s)**. The layout only chooses which columns are visible.

| View | Visible columns | Notes |
|---|---|---|
| Compact | Note, instrument, effect + value | Densest layout; default on Android |
| Expanded | Note, instrument, volume, panning, effect + value | Default on macOS |

- A **global toggle** switches all channels between compact and expanded in v0.
- Hidden volume and panning values still play.
- View choice is a per-device local preference, not song data.
- Per-channel expanded focus is deferred to v1.0.0.

### 2.6 Visual direction and accessibility baseline

- **Modern studio with retro accents:** high-contrast dark surfaces, readable monospaced pattern grid, clear hierarchy, restrained retro typography/icon details, functional color for channels, selection, playhead, and meters. No pixel font or CRT effects required.
- Confirmed for v0: one dark theme; no light theme or theme editor.
- Baseline accessibility: 48 dp touch targets, visible focus, keyboard access on macOS, labels on custom controls, and legible contrast. Full screen-reader support for the custom pattern grid is not a v0 promise.

---

## 3. Project model and editing

### 3.1 Song model and defaults

| Element | Default | v0 rules |
|---|---|---|
| BPM | 120 | Fixed for the song. Integer 20–300. |
| Rows per beat | 4 | Fixed for the song. Integer 1–16. Row duration = 60 ÷ (BPM × rows per beat) seconds. |
| Channels | 8 | Song-wide list. Add appends an empty channel column to every pattern. Remove deletes that channel from every pattern after confirmation if it contains any data. Undoable. At least one channel always remains. No product-level channel count cap; only a generous technical safety bound. |
| Patterns | 64 rows | Each pattern owns its row count. Any positive length, no product-level cap beyond an engine safety bound. Patterns live in a project pool and are referenced by ID. |
| Order list | One entry for the first pattern | Ordered list of references to patterns. At least one order entry and one pattern always exist. |
| Rows display | 1-based | Row 1 is the first row in the UI. |
| Pitch display | Scientific note names | C4 = middle C = MIDI note 60. |

### 3.2 Channels, patterns, and order list

- Channels are **monophonic**: a new note on a channel replaces the previous voice on that channel. Chords use multiple channels.
- Any row on any channel can use any sample or synth instrument.
- Each channel remembers an **active instrument**, initialized to the first instrument in the project instrument list.
- Setting an instrument cell changes the channel's active instrument from that row onward. A note in a row with an empty instrument cell uses the channel's active instrument.
- Pattern operations:
  - Create a new empty pattern.
  - Add an existing pattern to the order list (reuse).
  - Clone a pattern into an independent copy.
  - Remove order-list entries; removing an entry does not delete the pattern from the pool.
  - Delete an unused pattern from the pool (not referenced by the order list); undoable.
  - Reorder order-list entries.
- Editing a pattern object changes every order-list entry that references it. Reused entries are visually marked.
- **Row operations act across all channels of the pattern:**
  - Append/remove rows at the end.
  - Insert a blank row at the cursor, shifting later rows down.
  - Delete the row at the cursor, shifting later rows up.
  - Any operation that would discard data asks for confirmation and is undoable.
- Removing a channel with any data in any pattern asks for confirmation and is undoable.
- Reordering channels and renaming channels are not v0 features.

### 3.3 Row data and playback semantics

Each channel row stores optional values for:

- **Note:** pitched note, Note Off, or empty.
- **Instrument:** instrument ID or empty.
- **Volume:** 0–100 or empty.
- **Panning:** L50 (hard left) through C (center) to R50 (hard right), or empty.
- **Effect + value(s):** one effect from the v0 set, with parameters in natural units, or empty.

Semantics:

- Volume and panning are persistent channel state. A non-empty value applies from that row onward until another value changes it. Empty cells leave the state unchanged.
- Instrument-level level and pan trims multiply/offset channel state in the mix. Final gain-staging formulas are fixed in the engine design.
- A new normal note cuts the previous voice on the channel with a short de-click fade and starts the new voice, applying the row's volume/pan states and defaults.
- **Note Off** moves the channel's current voice into its envelope release stage.
- Starting playback from the cursor initializes each channel's active instrument and persistent volume/panning by scanning the active playback scope from its beginning up to the cursor, without sounding earlier rows.
- When a note is entered and its instrument differs from the channel's active instrument, the editor fills the instrument cell automatically. Otherwise the instrument cell may stay empty.

### 3.4 Core editing set

- **Undo/redo:** multi-level, covering every project mutation, including notes, values, effects, selections cleared, row operations, pattern operations, channel operations, instrument creation/edit/delete, song settings, and order changes. Target at least 100 steps or memory-bounded equivalent. Undo works during playback. History does not need to survive restart; redo clears on a new edit.
- **Selection:** single cell; rectangle across channels and rows; whole row, channel, or pattern via headers. Selection is not stored in the project file.
- **Clipboard:** in-app clipboard for note/row rectangles. Copy includes all row fields. Paste starts at the active cell and overwrites the destination rectangle, including clearing destination cells where the source is empty. Paste clips at pattern edges rather than auto-extending the pattern. Clipboard survives switching projects within an app session but not restart.
- **Clear:** empties all fields in selected cells.
- **Transpose:** selected note events up/down one semitone, or up/down one octave. Note Off and empty cells are unaffected; notes clamp to the supported MIDI range.
- **Edit step:** 0–16 rows; default 1. After entering or pasting a value, the active cell advances by the edit step, stopping at the pattern's last row.
- **Note preview:** toggleable. Entering a note auditions it with the resolved instrument on the selected channel, honoring channel volume/pan and master gain. No preview while playback is stopped unless the toggle is on.
- **Live editing:** every edit operation, including structural operations, remains available while playing. Changes are committed atomically and take effect without stopping audio or producing dropouts.
- **Pattern reuse:** explicit Clone Pattern creates an independent copy; there is no implicit copy-on-edit.
- No hex editing, key remapping, or pattern interpolation in v0.

### 3.5 Transport and playback

- Play/Stop.
- **Pattern mode** plays the current pattern once, or loops it when Loop is on.
- **Song mode** plays the order list from the start, or loops the whole song when Loop is on.
- **Start from Cursor** starts in the active mode from the selected row/order position, initializing persistent state by scanning as described above.
- Playhead follows playback; the view auto-scrolls to keep it visible unless the user is actively scrolling or editing elsewhere.
- Song mode ends after the last order entry when Loop is off. Remaining voices release and ring out naturally.
- Loop toggles affect live playback only; export ignores them.
- **Master gain** scales live playback and export. A stereo **peak meter** in the transport/output bar shows output level and clipping. No limiter.
- Tempo cannot change during playback in v0.

---

## 4. Instruments, sound, and bundled content

### 4.1 Sample instruments (fixed in v0)

- v0 ships a fixed, read-only set of **built-in sample instruments** built from a bundled PCM sample pool of 8–12 source samples.
- Each sample instrument uses **one PCM sample**, played chromatically across the keyboard by resampling. Drums are individual sample instruments, not key-mapped kits.
- Sample tuning, level, pan, envelope, root pitch, and loop mode are baked into each built-in instrument preset. Loop points belong to the bundled sample data.
- Built-in samples may be one-shot or looped. Looped samples sustain while held and enter release on Note Off.
- Sample instruments can be selected and used in songs but cannot be renamed, edited, duplicated, deleted, or created in v0.
- No sample import, recording, trimming, loop editing, normalize, or tuning UI in v0.
- The underlying data model stores sample-instrument source, tuning, level, pan, loop metadata, and envelope so v1.0.0 can expose editing without redesign.

### 4.2 Retro-flex synth

One built-in monophonic synth engine with two preset families: **Raw/Retro** and **Shaped/Subtractive**.

Per-project synth instrument controls:

- **Oscillators:** two slots, each selectable as pulse (adjustable duty), triangle, saw, or sine; per-oscillator octave, fine tune, and level.
- **Noise:** dedicated noise source with level.
- **Filter:** resonant low-pass; cutoff, resonance, envelope amount, and filter bypass/disable.
- **Amplitude envelope:** editable ADSR.
- **Filter envelope:** editable ADSR.
- **Output:** level and pan trim.

Not included in the v0 synth: LFOs, modulation matrix, multi-point envelopes, oscillator sync, FM, ring modulation, sub oscillator, unison, alternate filter types, built-in effects.

Preset and instrument behavior:

- Bundled synth presets are read-only starting points. Users copy a bundled preset into the project or create an Init instrument, then edit all controls.
- Users can add, rename, duplicate, and delete synth instruments in the project. An edited synth instrument is saved inside the project as a regular instrument.
- App-wide user presets are not in v0; they arrive in v1.0.0.
- Synth instruments can be auditioned from the instrument editor while editing.

### 4.3 Voice behavior

- One voice per channel for samples and synth.
- Note-on starts or restarts the instrument's envelope; Note Off enters release; normal new notes steal the channel voice with a short de-click fade.
- Tone portamento glides pitch without retriggering envelopes.
- Retrigger restarts the voice, sample, and envelopes.
- Note delay postpones the row's note; note cut silences the current/new voice early without a click.
- Deleting a synth instrument referenced by rows or active on a channel requires confirmation. On confirm, explicit references to it are cleared, affected channels fall back to the first remaining instrument, and the operation is undoable. Sample instruments cannot be deleted.

### 4.4 Bundled content

Minimal, curated starter pack:

- **8–12 PCM source samples**, retro-leaning but clean in character: punchy drums and characterful tones with subtle classic-console/Amiga flavor, not deliberately noisy or heavily degraded.
- **At least 8 ready-made sample instruments** built from that pool.
- **8–10 synth presets**, including **Init**, with at least three Raw/Retro and three Shaped/Subtractive patches.
- **One demo song**, roughly 30–60 seconds, using both sample and synth instruments, pattern reuse, order-list arrangement, row effects, panning, and envelopes. The demo must not rely on features outside v0.
- All samples, presets, icons, and demo music are original or appropriately licensed for permissive redistribution, with provenance recorded in the repository.

---

## 5. Timing and effects

- BPM and rows per beat are fixed per song and set in song settings.
- All rows have equal duration: `60 / (BPM × rows_per_beat)` seconds.
- Events are positioned at sample-accurate row boundaries. Effect interpolation/subdivision within a row is sample-accurate.
- One effect per channel per row; it may coexist with a note, instrument, volume, and panning values in that row.
- Effect parameters are entered and displayed in natural units.
- Effects without a new note operate on the channel's current voice, except where a new note is explicitly required.

| Effect | Friendly parameters | v0 behavior |
|---|---|---|
| Volume slide | Direction (up/down), amount 1–50 volume points | Ramps channel volume by the chosen amount across the row, clamped to 0–100. Resulting volume persists. |
| Arpeggio | Second note +A, third note +B; each 0–12 semitones | Cycles root → +A → +B evenly across the row. Pitch returns to root when the effect ends. |
| Tone portamento | Glide speed 0.5–24.0 semitones per row | Row must include the target note. Glides from the current voice's pitch toward the target without retriggering envelopes; continues across following rows until the target is reached. A normal note or Note Off cancels the glide. If no voice is sounding, the target note starts normally. |
| Pitch slide up | Amount 0.1–24.0 semitones | Bends the current voice upward across the row. The resulting pitch offset holds until the next normal note. |
| Pitch slide down | Amount 0.1–24.0 semitones | Same as above, downward. |
| Vibrato | Rate 0.5–12 Hz, depth 1–100 cents | Row-local pitch oscillation; pitch returns to its unmodulated value when the row ends. |
| Retrigger | Hits per row, 2–8 | Restarts the voice at evenly spaced points across the row, including the row start. Restarts sample playback and envelopes from their beginnings. |
| Note cut | Position 5–95% through the row | Silences the currently sounding or newly triggered note at the chosen point with a fast de-click fade. |
| Note delay | Position 5–95% through the row | Delays the start of the row's note until the chosen point. Has no effect if the row has no note. |
| Sample offset | Start position 1–99% of sample length | Starts the row's sample playback at that point. Applies only to sample instruments on a note row; ignored for synth instruments. |

Clarifications:

- Effect parameter ranges are baseline v0 values; exact curves and per-tick subdivision are engine details.
- Volume/panning full-value setting is done with the volume and panning columns, not effects.
- No set-volume, set-panning, set-tempo, synth-timbre, pattern-flow, or global-volume effects in v0.
- Pattern break and position jump are deferred to v1.0.0.
- Exact conflict resolution when multiple parameters are combined in one row is defined in the engine design, but must preserve the behavior above.

---

## 6. Files, saving, recovery, and export

### 6.1 Project file

- One **self-contained project file** per song. File extension, app bundle IDs, and package names are TBD with the final name.
- Proposed container: a versioned, ZIP-style container holding a structured manifest (JSON) plus embedded binary assets when v1.0.0 adds imported media. v0 files contain only manifest-level song, pattern, instrument, and preset data.
- The file format is public and versioned. Older files remain openable; opening a file from a newer, unsupported version produces a clear message rather than partial loading.
- Saves are atomic: write a temporary file, verify, then replace. A failed save never destroys the previous good file.
- Built-in samples are referenced by stable IDs in v0. User-imported samples are embedded from v1.0.0 onward.

### 6.2 Saving behavior

**Android**

- Projects live in an app-managed **project library** and auto-save continuously/debounced during editing.
- Library supports: new project, open, rename, duplicate, delete, import project file, export/share project file, and last-modified display.
- Share/Export writes a copy of the single project file to any user-chosen location through the system file picker.
- Import copies an external project file into the library.
- Closing or backgrounding the app never prompts to save manually; state is already saved.

**macOS**

- Standard document workflow using system file dialogs: New, Open, Save, Save As, and a recent-projects list.
- Saving writes the same single-file project format used on Android.
- Projects can be stored anywhere the user chooses. No app-managed library is required.

**Both platforms**

- Automatic crash-recovery snapshots are kept separately from the main project file (for example, periodic and pre-destructive-operation snapshots; exact interval and retention count are implementation details).
- After an unclean exit, the next launch offers recovery of the most recent snapshot.
- Recovery works for both macOS documents and Android library projects.
- Opening a project never modifies it until the first successful save.

### 6.3 WAV export

- **Scope:** full song, stereo mixdown only. No pattern-only export, loop export, or stems in v0.
- **Options:**
  - Sample rate: 44.1 kHz or 48 kHz.
  - Bit depth: 16-bit or 24-bit PCM. 16-bit output uses dither.
  - Peak normalization: off by default; when enabled, scales the whole mix so the highest peak reaches −1 dBFS.
- **Defaults:** 48 kHz, 24-bit, normalization off.
- **What is rendered:** the order list from first to last entry, with the project's master gain applied. Live Loop toggles are ignored. There are no flow effects in v0. After the last row, remaining voices are released and the render continues until silence (capped tail, e.g. 10 seconds).
- **Clipping:** without normalization, peaks above full scale clip in the PCM output. If export would clip, the user is warned before writing unless normalization is enabled or master gain is lowered.
- **Execution:** off-line render in the Rust engine, separate from live playback, in the background with progress and cancel. Target faster than real time on reference hardware.
- **Destination:** system save dialog/file picker; default filename `<project name>.wav`; atomic write; cancel leaves no partial file behind.
- Export never modifies the project.

---

## 7. v0 feature summary

### 7.1 In v0

- macOS + Android tablet apps with feature parity.
- Pattern tracker with variable channels, variable-length patterns, order list, reuse and clone.
- Compact and expanded row views with global toggle.
- Sample instruments: fixed curated built-in set.
- Retro-flex synth: editable, user-creatable in-project patches with amplitude/filter ADSRs.
- Fixed tempo: BPM and rows per beat.
- Ten row effects: volume slide, arpeggio, tone portamento, pitch slide up/down, vibrato, retrigger, note cut, note delay, sample offset.
- Core editing set, undo/redo, clipboard, transpose, edit step, note preview.
- Loop-and-edit playback, Pattern/Song modes, Start from Cursor.
- Master gain and stereo peak meter.
- Single-file project format, Android library/autosave/export/import, macOS document workflow, recovery snapshots.
- Full-song stereo WAV export with sample rate, bit depth, and normalization options.
- Minimal curated content pack and one demo song.
- Keyboard-first macOS entry; touch-first Android entry with note grid, mini piano toggle, and contextual dock.
- Dark modern-studio visual identity with retro accents.
- Fully offline, permissively licensed, open source.

### 7.2 Explicitly not in v0

- Sample import, recording, or editing; creating or editing sample instruments.
- App-wide user preset library (synth or sample instruments).
- Tempo changes, swing/shuffle, tempo automation.
- Pattern break and position jump effects.
- Per-channel compact/expanded focus.
- Chip engines; full multi-point envelopes, LFO routing, or modulation matrix; synth timbre row commands.
- Mixer strips, track effects, master effects/limiter, sends, automation lanes.
- Flexible/polyphonic tracks, phrases, audio tracks, audio clips.
- Timeline arrangement; live pattern queueing/scenes.
- MIDI input, MIDI sync, audio recording, plugin hosting.
- Pattern/loop WAV, stems, MIDI files, classic tracker module import or export.
- Windows, Linux, iPadOS/iOS, Android phones, portrait mode, web.
- Accounts, cloud sync, collaboration, telemetry.
- Key remapping, light theme, theme editor, hex entry.

---

## 8. Architecture guardrails and quality bar

### 8.1 Guardrails for later releases

- **Pluggable voice engines:** instruments resolve to a voice engine behind a stable Rust interface. v0 implements sample and retro-flex synth engines; chip engines and deeper modulation plug in later.
- **Stable channel identity and per-channel bus:** every channel produces a stereo signal through a stage that can later accept insert effects, sends, automation, and mixer strips without changing song data.
- **Versioned, extensible project format:** feature tags and versioned sections; imported audio embedding designed in from the start; unknown optional features never corrupt core data.
- **Order list as single source of truth:** a v1.0.0 timeline is a view/editor over the order list, not a second arrangement model.
- **Engine independent of UI and device I/O:** offline rendering, tests, and future platform audio backends do not depend on Flutter.
- **Editing state and undo in the core:** platform UIs call the same editing commands, so behavior and bugs are shared and tested once.

### 8.2 Quality targets

- **Real-time safety:** no allocation, locking, filesystem access, or blocking calls in the audio callback.
- **Deterministic rendering:** identical project + engine version produces identical rendered samples across macOS and Android.
- **Performance:** stable playback at the default 8 channels and at least 32 channels on reference hardware; no dropouts under normal editing.
- **Latency targets:** about 10 ms output latency on macOS and 20 ms on Android tablets, device-dependent.
- **UI:** 60 fps target for pattern scrolling, selection, and meters on reference tablet and Mac; no UI-thread file I/O during playback/export.
- **Reliability:** atomic saves, recovery snapshots, and no loss of project state from UI errors; audio failures surface as clear, recoverable messages.
- **Testing:** Rust unit tests and golden offline renders; model/serialization round-trip tests; editing-command tests; Flutter widget/golden tests; manual device QA on both platforms.
- **Licensing:** permissive dependencies and assets; third-party notices included.

---

## 9. Roadmap

### 9.1 Planning conventions

- Relative effort labels only: **S** small, **M** medium, **L** large, **XL** multi-stage. No calendar dates; a version ships when its exit criteria are met.
- App versions follow Semantic Versioning as defined in Section 10. Release versions are also the ticket milestones.
- The full v0 feature baseline is delivered through **v0.1.0 → v0.2.0 → v0.3.0**. v0.1.0 and v0.2.0 are preview releases; **v0.3.0 is the baseline v0 release**. v0.3.x releases are patches only.
- **v1.0.0** is an XL release with several internal epic groups but remains one ticket milestone; pre-release tags are staging builds, not separate versions.
- **v2.0+** features stay in an unnumbered pool until individually prioritized.

### 9.2 Release overview

| Version | Theme | Headline scope | Effort |
|---|---|---|---|
| v0.1.0 | Core Tracker Preview | Both platforms; fixed sample instruments; ten effects; core editing; loop-and-edit; save/recovery; default WAV. No synth, expanded view, or mini piano yet. | L–XL |
| v0.2.0 | Synth & Studio Controls | Retro-flex synth and editor; compact/expanded toggle; mini piano toggle; full WAV options. Completes v0 functional scope. | L |
| v0.3.0 | **Rowbit v0 Release** | Starter content and demo; performance and accessibility; packaging; docs; full regression. | M |
| v0.3.x | v0 patches | Fix-only releases as needed. | On demand |
| v1.0.0 | **Complete Studio** | All seven v1.0.0 pillars in Section 9.6. | XL |
| v1.0.x | v1.0.0 patches | Fix-only releases as needed. | On demand |
| v1.1.0 | Deeper Sound I | Full modulation and synth timbre commands. | L |
| v1.1.x | v1.1 patches | Fix-only releases as needed. | On demand |
| v1.2.0 | Deeper Sound II | First authentic chip engine family. | L–XL |
| v1.2.x | v1.2 patches | Fix-only releases as needed. | On demand |
| Later v1.x | Content and polish | Additional chip families, content packs, usability, performance, accessibility, reliability. | S–L each |
| v2.0+ | Unnumbered pool | Priorities chosen later; see Section 9.10. | XL pool |

### 9.3 v0.1.0 — Core Tracker Preview · L–XL

**Purpose:** first usable cross-platform Rowbit preview that proves the engine, storage, and two-platform UI stack before the synth and release content arrive.

**Included**

- Rust core: project model, channels, patterns, order list, ten effects, fixed timing, sample playback, master gain and stereo meter, undo/editing commands, serialization, recovery snapshots, and offline WAV rendering.
- Both platforms: compact pattern editor, order list, fixed built-in sample-instrument picker, transport with loop-and-edit, core editing set, fixed sample-instrument management (select only), Android project library/autosave/import-export-share, macOS document workflow, default WAV export (48 kHz/24-bit, normalization off).
- Android note-button dock; macOS/Android keyboard and pointer/touch input for v0.1.0 scope.
- Existing v0 quality requirements apply to this scope: no allocation in the audio callback, atomic saves, deterministic rendering, undo across every mutation.

**Deliberately not included yet** (lands in v0.2.0 or v0.3.0)

- Retro-flex synth engine, patch editor, and synth instrument management.
- Expanded row view, global compact/expanded toggle, mini piano toggle.
- WAV sample-rate/bit-depth/normalization options.
- Final starter content pack, demo song, packaging, release QA.

**Internal build order (ticket epics inside v0.1.0)**

1. **Technical spike · M** — ticket [`tickets/v0.1.0/RB-001-technical-spike.md`](tickets/v0.1.0/RB-001-technical-spike.md): Rust engine + Flutter shells on macOS and Android; device audio output; one sample voice; same pattern rendered offline to WAV. Exit: live audio and export work end to end on both platforms, with FFI/audio/threading decisions recorded.
2. **Headless sample core · L:** project model, channels/patterns/order list, sample engine, ten effects, fixed timing, master stage, editing commands/undo, serialization/recovery, default WAV, tests.
3. **Shared UI and platform integration · L:** compact view, transport, sample-instrument picker, note-button dock, macOS keyboard/mouse workflow, Android touch/slide-over/library workflow, default export UI.
4. **Preview hardening · S–M:** preview documentation, known-limitations list, regression pass, preview builds.

**Exit criteria**

- On both macOS and Android: create a sample-only multi-pattern song, arrange reused patterns, edit while looping, save, recover after an unclean exit, reopen on the other platform, and export the default WAV.
- Stable 8-channel playback on both reference devices; no P0/P1 defects in preview scope.
- Full Section 1.2 success criteria are not expected yet, because the synth and release content are deliberately absent.

### 9.4 v0.2.0 — Synth & Studio Controls · L

**Purpose:** complete the functional v0 feature set and reach full macOS/Android feature parity.

**Included**

- Retro-flex synth engine and patch editor: oscillators, noise, low-pass filter, amplitude/filter ADSRs, Raw/Retro and Shaped/Subtractive presets, Init, and in-project synth instrument create/rename/duplicate/delete.
- Expanded row view with the global compact/expanded toggle, per-device default (compact on Android, expanded on macOS), and remembered choice.
- Mini piano toggle in the Android edit dock.
- Full WAV export options: 44.1/48 kHz, 16/24-bit, peak normalization.
- Any remaining v0 functional gaps in shared UI, keyboard/touch behavior, or project workflows.

**Exit criteria**

- Every v0 feature in Sections 2–7 is present on both platforms; the v0 feature-parity checklist passes.
- Projects saved by v0.1.0 open with all song data intact; tests cover the upgrade.
- Synth and sample-only songs can be built, saved, reopened across platforms, and exported with every WAV option.
- No P0/P1 defects; release content, packaging, and full release QA are still pending v0.3.0.

### 9.5 v0.3.0 — Rowbit v0 Release · M

**Purpose:** turn the feature-complete v0.2.0 preview into the baseline v0 release.

**Included**

- Starter content pack: 8–12 PCM source samples, at least 8 ready-made sample instruments, 8–10 synth presets including Init, and one demo song.
- Latency, CPU, and UI performance tuning against the reference Mac and Android tablet.
- Accessibility baseline audit and fixes.
- Packaging, signing/notarization inputs, release notes, README, MIT license, third-party notices, asset provenance, keymap/getting-started documentation, and known limitations.
- Full regression across both platforms, including save/recovery, WAV options, instrument editing, and device audio behavior.

**Exit criteria**

- All Section 1.2 success criteria pass on the reference Mac and Android tablet.
- No P0/P1 defects; release artifacts are built and installable; content provenance and license files are complete.
- v0.3.0 is tagged as the baseline release; subsequent v0.3.x releases are fix-only.

### 9.6 v1.0.0 — Complete Studio · XL

No new platforms, interchange formats, or plugin commitments. v1.0.0 delivers seven pillars:

1. **Sample import and editing · L**
   - Import common audio files (supported format list finalized in v1.0.0; WAV and AIFF at minimum).
   - Waveform view with trim and loop-point editing, normalize, gain, root pitch/tune, and loop enable/disable.
   - Imported audio embeds in the single project file. Sample instruments remain one-sample-per-instrument; keyzones/multisampling are not included.
2. **Sample-instrument creation and editing · M** *(moved from v0)*
   - Built-in and imported samples can be chosen as instrument sources.
   - Create, rename, duplicate, delete, tune, level, pan, and set amplitude envelope for sample instruments. Existing fixed sample presets become copyable/editable.
3. **Tempo changes and swing · M**
   - Set-tempo row effect returns, with BPM changes from that row onward.
   - Global swing/shuffle setting applied to row timing.
   - Rows-per-beat remains a fixed song setting; tempo automation lanes are not included.
4. **App-wide user preset library · M**
   - Local library of named synth patches and sample-instrument setups, reusable across projects.
   - Separate from project contents; exact asset packaging for sample-based presets is defined in the v1.0.0 spec.
5. **Timeline arrangement · L**
   - Linear block view of the order list for navigating and editing long-form structure.
   - Add, remove, reorder, and clone pattern blocks in the timeline; edits remain the same order-list data.
   - Pattern blocks only; no audio clips, effect automation, or audio tracks.
6. **Pattern break and position jump effects · S–M** *(moved from v0)*
   - Both flow effects return in the arrangement-focused release, including defined export behavior for intentionally looping songs.
7. **Per-channel expanded focus · S** *(moved from v0)*
   - Individual channels can expand to show volume/panning columns while others remain compact.

**Ticket epic groups inside v1.0.0** (not separate versions): sample workflow (pillars 1–2); arrangement and timing (pillars 3, 5, 6, 7); preset library (pillar 4); release QA and format migration. Optional pre-release tags (`v1.0.0-preview.N`, `v1.0.0-rc.N`) are staging builds within the same milestone.

**Exit criteria**

- All seven pillars pass their acceptance checks on both platforms.
- Project format compatibility tests pass, including opening v0.3 projects; imported media is embedded in the single file.
- No P0/P1 defects; release notes and documentation are complete.
- No mixer/effects, chip engines, MIDI I/O, audio recording, plugins, new platforms, or new interchange formats have been pulled into v1.0.0.

### 9.7 v1.1.0 — Deeper Sound I: Full Modulation & Timbre Commands · L

- Multi-point envelopes, LFO routing, and deeper modulation for the retro-flex synth.
- Row commands for filter cutoff and pulse width.
- New presets demonstrating the expanded sound design.
- No new platforms or file-interchange formats.

**Exit criteria:** all modulation and timbre controls behave identically on both platforms; envelopes/LFOs round-trip through save/reopen; presets/demo content included; no P0/P1 defects.

### 9.8 v1.2.0 — Deeper Sound II: Chip Engines I · L–XL

- First authentic emulated chip engine family as a new instrument/voice type within the existing channel model.
- Specific target chip chosen at the start of this version; hardware-like limits are documented and enforced.
- Chip instrument presets, demo content, and parity tests on macOS and Android.
- Additional chip families are not part of v1.2.0 unless explicitly scoped; they move to later v1.x releases.

**Exit criteria:** first chip family works identically on both platforms; its limitations are documented; presets/demo included; no P0/P1 defects; no new platforms or interchange.

### 9.9 Later v1.x — Content, polish, and additional sound packs

- Additional bundled samples, synth/chip presets, demo songs, and future chip families.
- Usability, performance, accessibility, and reliability improvements.
- A larger content/feature batch becomes the next scoped minor release; corrections and fixes become patch releases. Ongoing polish does not receive a separate feature-free version.
- No new platforms or file-interchange formats in v1.x; those remain v2+.

### 9.10 v2+ — Pool, not yet scheduled

**Studio and performance**
- Mixer strips, built-in track effects (filter, delay, reverb, and similar), sends, master bus — XL.
- Automation lanes for mixer, effect, and synth parameters — L–XL; follows or accompanies mixer work.
- Audio recording and audio clips/tracks — XL; depends on timeline and a multi-content track model.
- MIDI keyboard/controller input and sync — M–L.
- Live pattern queueing, scenes, and channel mutes — M–L.
- Phrases (instrument-attached reusable subpatterns) and flexible/polyphonic tracks — L–XL; tentative and possibly never.

**Interchange**
- Pattern/loop WAV export and per-channel stems — S–M.
- MIDI file import/export — M.
- Classic tracker module import (MOD/XM/IT family and similar) — L, format-dependent.
- Classic module export — not selected; not planned.

**Platforms**
- First new platform undecided. Candidates: Windows desktop, iPadOS/iOS, Linux desktop, Android phones + portrait.
- Each is L–XL including audio backend, platform integration, packaging, and QA.
- Flutter + Rust allows UI and engine reuse; audio I/O, store requirements, and system integration remain per-platform work.
- A browser build is not planned for real-time audio.

**Plugins**
- Research spike only, not a commitment.
- If pursued, likely macOS-only desktop plugin hosting (VST3/AU) first; Android has no comparable third-party plugin ecosystem.

---

## 10. Versioning, release, and ticket workflow

### 10.1 Version numbers

- App versions follow Semantic Versioning: `MAJOR.MINOR.PATCH`.
- **During 0.y.z:** minor versions are preview or feature releases; patch versions are fix-only. Breaking changes are permitted between minor versions, although saved projects should be upgraded where practical.
- **From 1.0.0 onward:** the project format and core behavior form a compatibility contract. Minor versions add compatible features; major versions may require an explicit migration path; patch versions fix defects only.
- **Project-file schema version is separate from the app version** and is tracked independently. The format schema has its own compatibility and migration tests.
- **Spec revision is separate again:** this document is the v0 baseline spec; changes after freeze are recorded in the document history and, when they affect behavior, in the relevant version spec.
- Pre-release tags such as `v0.2.0-preview.1` or `v1.0.0-rc.1` are staging builds inside a version milestone. They are not separate ticket milestones.
- Patch numbers are created only when a patch ships; no speculative patch releases are planned.

### 10.2 Support policy

- Solo maintenance capacity means **only the latest published minor receives fixes**; critical or security fixes may be backported when warranted.
- Previews are superseded by the next preview or baseline release and are not maintained in parallel.
- Patch releases never add features or scope; new work moves to the next minor version or the v2+ pool.

### 10.3 Ticket mapping

- Each release version in Section 9 is a ticket milestone: `v0.1.0`, `v0.2.0`, `v0.3.0`, `v1.0.0`, `v1.1.0`, `v1.2.0`. (Patch versions get milestones only when needed.)
- Use area/epic labels such as **core model & storage**, **DSP & engine**, **shared UI**, **macOS shell**, **Android shell**, **content/design**, and **QA/release**.
- Every ticket belongs to exactly one version milestone, has acceptance criteria, a relative size label (S/M/L), dependencies, and the affected platforms.
- Research spikes are timeboxed tickets at the start of the relevant version (for example, the v0.1.0 technical spike).
- `v1.0.0` is one milestone with internal epic groups for sample workflow, arrangement/timing, presets, and release QA; it is not broken into separate minor versions.
- `v2.0+` epics stay unversioned until prioritized; only then are they assigned to a future version milestone.

### 10.4 Definition of done for a version

A version is releasable when:

1. All scoped tickets meet their acceptance criteria, and the version's exit criteria in Section 9 pass.
2. Automated tests and golden audio renders are updated and passing.
3. Project save/reopen and schema migration tests pass where applicable.
4. Device smoke tests pass on macOS and on the reference Android tablet for both-platform releases.
5. No open P0/P1 defects remain.
6. Changelog, release notes, and any required documentation or migration notes are written.
7. Package/app versions are bumped, and the release is tagged only after the above are true.

New scope discovered during a version goes to the next minor version or the v2+ pool unless it is required to meet the already-agreed exit criteria. When in doubt, scope stays frozen.

---

## 11. Remaining open items and implementation annexes

Product scope, baselines, license, and release train are settled. What remains are documentation and verification tasks; none change v0 scope.

1. **Name and identifiers:** Rowbit requires trademark, domain, App Store/Play, and package-ID clearance. File extension, bundle/application IDs, and package names follow the final name. Use placeholder identifiers during v0.1.0 if clearance is not complete. The MIT `LICENSE` file currently names **Mia Teixeira (2026)** as copyright holder; update it if a different legal entity should hold copyright.
2. **Implementation annexes before the related work starts:**
   - **Engine behavior and DSP design:** gain-staging formulas, effect curves and fractional-row timing, combined-effect conflict rules, Start from Cursor state scanning, structural edits during playback, undo coalescing, sample interpolation and loops, oscillator anti-aliasing, filter behavior, dithering, tail cap, meter ballistics, and the determinism rule (bit-identical render or defined numeric tolerance).
   - **v0 project-format schema:** manifest fields, schema version, stable IDs, container layout (proposed versioned ZIP-style container), atomic-save sequence, recovery-snapshot format and cadence, and compatibility rules.
   - **UX annex:** full macOS keymap and shortcut list, focus/navigation rules, edit-step behavior at pattern end, menus, overlays, dock and sheet states, visual tokens, error/confirmation copy, accessibility labels, and auto-scroll behavior.
   - **Testing baseline:** golden render fixtures, editing-command tests, serialization round-trips, and the device/audio QA matrix.
3. **Content specifics:** exact sample list, instrument and synth preset names, and demo song composition are finalized during v0.3.0 within the counts in Section 4.4, with asset provenance recorded.
4. **QA hardware:** the exact model of the Android 16 reference tablet is recorded in QA notes. Additional Android tablet models are recommended before the public v0.3.0 release.
5. **Future details deferred by design:** target chip family for v1.2.0, later v1.x chip/content packs, and all v2+ priorities are chosen when those versions or epics are scoped.

---

## 12. Document history

- **2026-12-24 — Initial baseline:** product scope, v0 spec, rebalanced roadmap, and open baselines.
- **2026-12-26 — Baselines and release train confirmed:** platform, settings, effect, theme, export, and quality baselines accepted; MIT License selected; v0 series split into v0.1.0, v0.2.0, and v0.3.0; v1.0.0 remains Complete Studio; v1.1.0 and v1.2.0 scheduled; versioning and ticket workflow added.
- **2026-12-26 — Name and repository set:** project name finalized as Rowbit; specification filename and all document references updated; source repository initialized under the MIT License.
