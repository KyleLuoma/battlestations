# Architecture Proposal

**Status:** Initial implementation with a draft roadmap; hardware choices remain subject to `DISC-01`.  
**Related:** [`PROJECT-PLAN.md`](./PROJECT-PLAN.md), [`IMPLEMENTATION-BACKLOG.md`](./IMPLEMENTATION-BACKLOG.md)

An initial Pi inventory and image-update assessment are recorded in [`feasibility/target-platform.md`](./feasibility/target-platform.md); the owner identified the audio hat as a HiFiBerry DAC+ ADC, while functional audio and end-to-end integration gates remain open.

## 1. Architectural shape

Prefer a small Rust workspace with a platform-neutral domain/core and a thin application shell. Exact crate names and UI/MIDI libraries are deliberately undecided until the Elk Pi feasibility spike.

```text
                  YAML files / future editor
                             |
                    config load + validate
                             |
      +----------------------+----------------------+
      |                                             |
 domain model + set/session state            device profiles
      |                                             |
 view projection                              adapter interfaces
      |                                      /       |       \
 live UI + safe area                    MIDI input MIDI output audio (later)
```

The performance manager owns song/set state and presentation. It does not own low-level audio hardware or encode the behavior of a named pedal. The platform integration layer implements narrow interfaces selected after target validation.

## 2. Proposed module boundaries

Names below describe responsibilities, not a required directory layout.

| Boundary | Owns | Must not own |
|---|---|---|
| `domain` | IDs, songs, arrangements, typed card sections/cues, sets, role selection, navigation state, validation-independent invariants | Filesystem, UI toolkit, MIDI port handles |
| `config` | Versioned serialization, loading/saving, validation diagnostics, migrations | Performance device state or UI widgets |
| `session` | Current set/song/arrangement/page, navigation commands, selection side effects as intents | Direct hardware calls |
| `presentation` | View model for selected arrangement, configured visible sections, safe-area/layout preferences | Song file parsing or MIDI protocol details |
| `devices` | Device profile model and narrow MIDI/audio adapter contracts | Song-specific business logic |
| `platform` | Concrete adapters for the chosen Elk/Linux and development-host mechanisms | Song-card schema or view policy |
| `app` | Startup, dependency wiring, logging/diagnostics, lifecycle and shutdown | Domain rules duplicated from `domain` |
| `ai` (future) | Optional draft generation integration and provenance | Required path for opening or performing a set |

Keep crates/modules consolidated until there is a real isolation or reuse need; these boundaries are logical, not a mandate to create many crates.

The initial implementation uses Rust modules `domain`, `config`, `session`, and `ui`, with `main` providing terminal/input wiring. The owner selected separate future adapters rather than runtime-loadable plugins: new integration and application wiring code may be required, but the card and rendering modules should not need changes for each device. Device actions are not implemented and nonempty `actions` are rejected, not ignored.

## 3. Runtime flow and reliability

1. At startup, load the selected profile, set, and referenced cards.
2. Validate references and configuration before entering live mode. Report all useful validation errors together where safe.
3. Create a session state with a known set/song/arrangement/page selection.
4. Convert user or MIDI navigation input to explicit domain commands.
5. Apply the command to session state; derive a view model and any device intents (for example a configured Program Change).
6. Render the view independently from device I/O. Report intent delivery success/failure in the UI/logs without rolling the visible song back silently.
7. On shutdown, release device resources cleanly and retain only state that is intentionally configured for persistence.

Define the exact message ordering and whether a MIDI send failure blocks or warns before live operation in Phase 0/3. Never change selection or send a patch based on an ambiguous or guessed mapping.

If audio is added later, isolate its real-time callback from UI/config/logging. Communicate using bounded, non-blocking mechanisms appropriate to the selected host. No allocation, filesystem access, blocking lock, or unbounded logging should be introduced into a real-time callback.

## 4. Draft domain concepts

- **Song:** Stable ID, display title/artist, and one or more arrangements.
- **Arrangement:** How this performer approaches the song (for example rhythm guitar or keys), with song sections, cues, and optional instrument/device actions.
- **Card section:** Typed content such as chord chart, lyric text supplied by the user, melody annotation, guitar-effects note, synth patch note, or sample cue. A view can choose which section types to show.
- **Set:** Ordered references to songs/arrangements plus optional breaks and set metadata.
- **View profile:** Visible section selection, ordering, text sizing, and screen safe-area insets.
- **Device profile:** User-defined endpoints and mappings. Keep configured identity distinct from detected runtime port identity.
- **Cue/action:** An explicit, validated event associated with a defined trigger (such as song or arrangement selection). MIDI message fields must be explicit.

Exact field names and serialization are proposals only. The first schema should be intentionally small; avoid a generic arbitrary plugin/automation language before a concrete use case exists.

## 5. Configuration and data lifecycle

- YAML is the initial human-editable format candidate because the concept requests intuitive configuration; compare it with JSON during `DISC-01` and record the choice.
- Include a schema version from the first persisted example. Reject unsupported major versions with an actionable diagnostic.
- Use stable IDs for references; display names may change without breaking set/card links.
- Validate file references and all numeric MIDI fields before live mode.
- Keep original user files intact on failed load or migration. A future editor must write atomically and preserve recoverable backups.
- Make migration explicit and test old-version fixtures; do not silently rewrite user files at startup.
- Keep examples illustrative and use placeholders where actual endpoints, channels, programs, or content are unknown.

## 6. MIDI contract (MVP candidate)

The domain emits semantic actions, not raw platform port operations. An adapter translates configured MIDI 1.0 messages to/from the selected host API. The profile must make output endpoint, channel, message kind, and program value explicit; validate legal ranges according to MIDI 1.0 semantics. Input mappings similarly identify the source and trigger.

Do not assume MIDI Program Change bank-selection behavior or whether a device expects zero-based/one-based program display. Record the chosen representation, test it with the actual gear, and provide clear UI labels. Keep transport selection separate from device model identity.

The RP-360X USB integration, if pursued, should be an optional `device-adapter` implementation behind this boundary. It is not part of MVP and must not require the native PC app or undocumented protocol behavior to be assumed by the core.

## 7. Audio and plugin boundary (future)

Phase 0 should discover what Elk OS already supplies and how it expects applications/plugins to integrate. If audio processing or generation is added:

- Reuse a supported host/service rather than implementing a second engine.
- Define a narrow audio service/host adapter and keep song/session state independent of plugin format.
- Model per-song route/processor selection as validated configuration only after lifecycle, latency, CPU, and failure semantics are known.
- Ensure failure to start an optional audio component does not corrupt song navigation.
- Test performance and recovery on the Pi, not just on a desktop.

Do not choose VST/VST3/CLAP or another format in the abstract. Confirm target support, licensing/distribution implications, and usable Rust bindings before committing.

## 8. UI and input behavior

The view is a projection of session state plus a view profile. Safe-area insets are layout inputs, not hard-coded screen offsets. Support a preview/configuration flow that can show the usable viewport. Avoid putting critical live controls only in screen corners.

For the TUI, explore ASCII and Unicode box-drawing or other characters for GUI-like panels and controls, as the owner requested. Keep the primary information readable at performance distance: provide configurable text/terminal sizing where the platform allows, test actual glyph width and contrast on the Pi, and offer an ASCII fallback if Unicode rendering is unreliable. Do not rely on decoration or color alone to convey state. The first screen mockup's text was somewhat small, so verify the finished design rather than assuming the mockup's density is sufficient.

Normalize keyboard, mouse, and MIDI inputs into the same navigation command vocabulary. MIDI input must not directly mutate UI widgets. Keep keyboard navigation as the guaranteed fallback if an external controller is missing.

## 9. Testing seams

- Domain tests: navigation, arrangement selection, section visibility, validation invariants.
- Config tests: valid examples, malformed fields, unsupported versions, missing references, non-destructive failure.
- Presentation tests: projection and safe-area geometry at representative 4:3 and target resolutions.
- Adapter contract tests: fake MIDI ports for mapping, ordering, disconnects, and send errors.
- Hardware acceptance: real Pi/Elk boot, screen legibility, MIDI I/O, recovery, and a representative rehearsal.
- Future audio tests: callback safety review, bounded communications, latency/CPU measurements, and device-loss behavior on target.

