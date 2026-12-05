# Live Music Performance Console — Project Plan

**Status:** Planning draft  
**Input:** [`PROJECT-CONCEPT.md`](../PROJECT-CONCEPT.md)  
**Purpose:** Give future contributors an agreed starting point, an implementation sequence, and clear boundaries between the first usable release and later experiments.

For the WSL-to-Pi development and physical testing workflow, see [`DEVELOPMENT-ENVIRONMENT.md`](./DEVELOPMENT-ENVIRONMENT.md).

## 1. Product goal

Build a dependable Rust application for a small-band performer that presents the right song information at the right time, advances reliably during a set, and sends configured MIDI messages to external instruments. It must remain usable on a Raspberry Pi 4 with a HiFiBerry DAC+ ADC audio hat (as confirmed by the owner) and on a development computer, and it must accommodate displays with obstructed edges.

The application is a performance manager, not a music-content service or a replacement for the operating system's audio infrastructure. Song content and device mappings belong in user-editable data, not in device-specific application code.

## 2. Outcomes and non-goals

### First usable release (MVP)

A performer can:

1. Load a set from local, validated configuration files.
2. Select a song and an arrangement appropriate to their playing role.
3. Read a configurable song-card view with pages and a user-adjustable safe display area.
4. Move between songs and pages using keyboard input; mouse support is useful for setup and optional during performance.
5. Receive MIDI input from a configured controller for supported navigation actions.
6. Send a configured MIDI Program Change (and, if needed by the validated device contract, related MIDI 1.0 messages) when selecting a song or arrangement.
7. Get a clear, actionable error when a song, device, endpoint, or configuration is invalid or unavailable.

The MVP should work without internet access after installation. Song cards can initially be authored by editing documented YAML files; a graphical editor is a later milestone.

### Explicitly not MVP

- Automatic song-card generation by an AI service.
- Direct, model-specific USB control of the Digitech RP-360X.
- A new audio engine, DAW, plugin format, or replacement for Elk OS services.
- Audio analysis or note-detection-driven scrolling.
- MIDI 2.0 support.
- A promise to load arbitrary VST plug-ins. Plugin formats, host availability, and real-time requirements must first be verified against the target Elk setup.

These are future directions, not implied commitments. See the architecture and backlog for their entry criteria.

## 3. Guiding constraints

- **Reliability first:** Live-mode errors must be visible. Never silently substitute a different song, MIDI endpoint, patch, or audio route.
- **Memory safety:** Implement in Rust and keep unsafe code, if any is unavoidable in an integration layer, small and documented.
- **Hardware-neutral domain:** The song model and performance UI must not depend on the owner's current gear.
- **Configurable and inspectable:** Users can edit and validate configuration files; user-facing UI configuration should use the same domain model.
- **Respect the platform:** Investigate and use Elk OS facilities where they already provide audio/MIDI or plugin hosting capabilities.
- **Protect the real-time path:** UI, file access, logging, and configuration parsing must not block an audio callback. Do not introduce an audio callback until an audio feature is selected.
- **Incremental delivery:** Keep the first release useful without AI, audio processing, or device-specific reverse engineering.

## 4. Delivery phases and exit criteria

### Phase 0 — Feasibility and requirements lock

**Purpose:** Resolve technical risks before choosing integration crates or promising hardware behavior.

- Inventory the actual Elk Pi image, supported Rust toolchain/target, audio and MIDI services, and ways to deploy and launch an application.
- Test build and startup on the Pi 4 as well as a development host; record exact commands and limitations.
- Determine how MIDI ports are enumerated, opened, and disconnected on the target. Verify MIDI 1.0 Program Change round-trip with available gear or a simulator.
- Determine whether the application's eventual plugin/audio needs are already served by Elk OS. Compare supported options; do not select a plugin API based on name alone.
- Confirm screen dimensions, orientation, usable/obstructed regions, and the intended primary live input controls.
- Resolve what “selected song sends patch” means: on song selection, arrangement selection, explicit user action, or a configurable combination. Define safe behavior when the output device is missing.

**Exit:** A short checked-in feasibility note records tested platform facts, selected MVP MIDI integration approach, unresolved risks, and the rationale for any dependency choices. No hardware-dependent architecture decision is treated as final before this gate.

### Phase 1 — Domain model and configuration foundation

- Establish a Rust project/workspace and a minimal repeatable build/test workflow.
- Define versioned song-card, arrangement, set, view, and device-profile data contracts.
- Implement parsing, validation, useful error paths, and fixtures for valid and invalid files.
- Define stable IDs and migration/versioning policy before users accumulate a library.
- Keep examples clearly marked as examples; do not bake the sample gear into defaults.

**Exit:** A test can load a local set and card into the domain model, report malformed or unsupported data precisely, and verify that the example files conform to the documented draft contract.

### Phase 2 — Read-only performer experience

- Render a set list and selected song card in a focused live view.
- Support song and page navigation from the keyboard.
- Implement a configurable safe-area inset and a preview/setup view that makes the resulting visible region understandable.
- Display only configured sections for the selected role/view; missing optional sections must not crash or fabricate content.
- Preserve the selected set/song/page predictably across redraws; document restart behavior.

**Exit:** A keyboard-only rehearsal walkthrough can advance through a sample set, change pages, and verify the layout within a simulated obstructed display area.

### Phase 3 — MIDI input/output and live-mode hardening

- Add a MIDI adapter behind the platform-neutral device boundary selected in Phase 0.
- Map configured MIDI input actions to navigation, with debouncing/edge semantics documented and tested.
- Send configured MIDI 1.0 messages through an explicit output mapping. Do not infer channels or program numbers.
- Surface endpoint loss and send failures; provide an explicit reconnect or recovery path.
- Add a rehearsal/test mode that can exercise mappings without sending unintended live changes.

**Exit:** Automated tests using a fake MIDI adapter verify mapping, ordering, and failures; a hardware rehearsal verifies expected messages on the target rig and that disconnects do not freeze or corrupt the UI.

### Phase 4 — MVP release and deployment

- Verify clean build, startup, configuration loading, and basic live operation on the target Raspberry Pi/Elk setup.
- Verify development-host build and tests.
- Document installation, configuration, backup/restore, troubleshooting, and a pre-performance checklist.
- Run a full representative set rehearsal, including a missing endpoint and malformed configuration exercise.

**Exit / release gate:** No known silent failure modes in the supported live path; all critical MVP acceptance criteria pass on the target device; all remaining known limitations are written down.

### Phase 5 — Post-MVP, ordered by evidence

1. **Song-card editor and view manager:** Add UI editing only after the data model has survived real use; preserve file-based editing and validation.
2. **Live assistance:** Evaluate click track and text-to-speech as separate features with explicit output routing and latency/reliability tests.
3. **Audio/plugin integration:** Revisit the Phase 0 platform findings. Reuse Elk OS facilities; isolate hosting behind an adapter and keep the performance manager useful when audio services are unavailable.
4. **AI-assisted card creation:** Make this opt-in and review-before-save. Treat generated material as a draft; support local/manual workflows and clear provenance. Do not require a network service for normal performance.
5. **Auto-scroll experiments:** Start with deterministic elapsed-time cues. Consider MIDI-note or audio analysis only if a concrete performer need justifies the added failure modes.
6. **MIDI 2.0:** Add only after the MIDI 1.0 abstraction has real users and a verified target transport.

## 5. Acceptance checklist for MVP

- [ ] A clean checkout builds and tests for the development host using documented commands.
- [ ] The chosen target deployment can build or install and launch on Raspberry Pi 4/Elk Pi.
- [ ] Invalid configuration identifies the file and field and prevents unsafe live operation.
- [ ] The set order, song identity, arrangement, and page navigation are deterministic.
- [ ] Safe-area configuration can exclude blocked screen edges and remains usable at the actual display resolution.
- [ ] Keyboard and configured MIDI navigation do not depend on mouse access.
- [ ] MIDI output uses explicit endpoint, channel, and program mapping; missing mappings never send guessed values.
- [ ] MIDI send/receive failures are visible and do not terminate or freeze the performer UI.
- [ ] No internet connection is required to load a set and perform the supported MVP workflow.
- [ ] Sample data contains no copied lyrics, tablature, or other unlicensed song transcription.
- [ ] Gear-specific behavior is represented through configuration/adapters, not hard-coded conditionals in the song or view model.

## 6. Risk register

| Risk | Why it matters | Mitigation / decision gate |
|---|---|---|
| Elk Pi OS capabilities or deployment constraints differ from assumptions | Can invalidate audio/MIDI or packaging choices | Verify on the actual image in Phase 0; record tested versions and commands |
| MIDI endpoint names vary or devices disconnect | A wrong or missing output can cause a bad live patch change | Explicit configured selection, startup diagnostics, disconnect handling, fake-adapter tests, rehearsal mode |
| Small/partly blocked display makes content unreadable | Core live workflow fails even if the app runs | Safe-area model, preview, target-resolution test, no critical controls at edges |
| Domain model becomes too complex before cards are used | Slows iteration and creates brittle migrations | Start with stable IDs and a small set of typed sections; version config from the start |
| Audio/plugin hosting expands MVP scope | Large real-time and compatibility burden | No audio engine in MVP; platform feasibility gate and separate post-MVP adapter |
| AI output is inaccurate or requires network access | Can create unsafe/untrustworthy live notes | Defer; opt-in drafts, human review, provenance, offline core |
| RP-360X protocol is unknown and model-specific | Reverse engineering may consume the project | Keep a documented extension seam; investigate separately, do not block MVP |

## 7. Decision and change policy

Record consequential choices in short Architecture Decision Records (ADRs), including alternatives and evidence. In particular, capture decisions for configuration format/schema evolution, UI backend, MIDI integration, and any audio/plugin boundary. Treat choices in this plan marked as “verify” or “proposed” as open until a target test or evidence supports them.

When implementing a backlog item, keep the change bounded to its acceptance criteria, add focused tests for new behavior, and update the architecture/example docs when a contract changes. Do not implement future phases opportunistically as part of MVP work.

## 8. Suggested first contributor sequence

1. Read this plan and [`ARCHITECTURE.md`](./ARCHITECTURE.md).
2. Complete backlog item `DISC-01` and save its findings in `docs/feasibility/`.
3. Confirm or revise the proposed MVP boundary with evidence from the target.
4. Complete `FOUND-01` through `FOUND-03` before creating feature-specific adapters.
5. Implement one vertical slice: load sample set → render card → navigate pages → test on target.

