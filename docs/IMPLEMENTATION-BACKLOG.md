# Implementation Backlog

**Status:** Proposed task sequence; task IDs are stable references for future agent handoffs.  
**Source of truth for scope:** [`PROJECT-PLAN.md`](./PROJECT-PLAN.md).

Items in a group are ordered where practical. Dependencies are stated explicitly; parallelize only when they do not touch the same contract or files.

## Discovery

### DISC-01 — Verify target platform and MIDI/audio capabilities

**Depends on:** None  
**Deliverable:** [`docs/feasibility/target-platform.md`](./feasibility/target-platform.md) (initial inventory recorded; task remains open).

- Follow the host, target, and hardware setup/checklists in [`DEVELOPMENT-ENVIRONMENT.md`](./DEVELOPMENT-ENVIRONMENT.md); record which paths actually work on the installed image.
- Record Elk Pi OS/image and toolchain details available on the target.
- Test the intended build/deploy/start workflow on Pi 4 and a development host.
- Verify MIDI port discovery, input, output, disconnect behavior, and Program Change semantics with the actual rig or a clearly identified simulator.
- Inventory Elk audio/plugin services and their application integration points; separate verified facts from assumptions.
- Record display resolution/orientation/blocked edges and operator input requirements.
- Recommend a small number of candidate crates/adapters with evidence; do not introduce dependencies as part of this discovery note.

**Acceptance:** Another contributor can reproduce the tests and understand which platform decisions are confirmed, rejected, or still open.

### DISC-02 — Define MVP event semantics

**Depends on:** DISC-01  
**Deliverable:** A short section in the feasibility note or an ADR.

- Specify when song/arrangement selection sends messages.
- Specify missing endpoint, failed send, reconnect, and “test mapping” behavior.
- Specify page/song navigation semantics from keyboard and MIDI, including repeat/debounce behavior.

**Acceptance:** The semantics are unambiguous enough to write behavior tests before connecting real devices.

## Foundation

### FOUND-01 — Establish Rust project and reproducible checks

**Depends on:** DISC-01  
**Deliverable:** Minimal application/library structure, documented build and test commands, CI or equivalent repeatable checks.

- Keep the initial dependency set small and justified by the feasibility findings.
- Support the host development workflow and document target cross-build/deploy requirements.
- Set linting/formatting expectations and ensure failures are visible.

**Acceptance:** A clean checkout passes the documented format, lint, test, and host build steps; target constraints are recorded rather than hidden.

### FOUND-02 — Specify versioned domain and file contracts

**Depends on:** FOUND-01  
**Deliverable:** Domain types and concise schema documentation; update the draft examples as needed.

- Define stable song, arrangement, set, view-profile, and device-profile IDs.
- Define only the initial section/action types required by MVP.
- Define schema versioning, required/optional fields, unknown-field policy, and migration policy.
- Keep runtime endpoints distinct from durable device profile IDs.

**Acceptance:** A reviewer can construct a valid set/card/profile without consulting implementation internals; schema decisions are recorded in an ADR.

### FOUND-03 — Implement config loading, validation, and diagnostics

**Depends on:** FOUND-02  
**Deliverable:** Config loader and tests.

- Parse the selected format with source-aware diagnostics.
- Validate IDs, references, values, supported versions, and required fields.
- Avoid partial/ambiguous startup when required data is invalid.
- Preserve user files on error; no implicit rewriting.

**Acceptance:** Tests cover representative success and failure cases, with diagnostics identifying file and field/path.

## Performer vertical slice

### LIVE-01 — Implement session navigation and view projection

**Depends on:** FOUND-02  
**Deliverable:** Platform-neutral session state and view model.

- Navigate songs, arrangements, and pages using domain commands.
- Project only the selected view's configured sections.
- Define empty/missing optional content behavior.

**Acceptance:** Focused tests cover first/last item boundaries, empty sections, arrangement changes, and deterministic page transitions.

### UI-01 — Render set and card with adjustable safe area

**Depends on:** FOUND-03, LIVE-01, DISC-01  
**Deliverable:** Minimal usable UI and safe-area setup/preview.

- Show ordered set, current song/arrangement, page state, and card content.
- Make the usable viewport configurable and previewable at target dimensions.
- Provide keyboard navigation; keep critical information away from excluded edges.

**Acceptance:** A sample set is navigable at the target/representative 4:3 resolution and a test or documented manual procedure verifies the inset geometry.

### MIDI-01 — Implement configured MIDI input/output adapter

**Depends on:** DISC-02, FOUND-02, LIVE-01  
**Deliverable:** Adapter contract, selected platform adapter, and fake adapter tests.

- Implement explicit input mappings and MIDI 1.0 output configuration.
- Send only valid configured messages; do not infer missing channel/program values.
- Report port and send failures to the app layer.
- Keep device I/O out of domain and UI code.

**Acceptance:** Contract tests cover valid message mapping, ordering, missing endpoint, disconnect, and send failure; target hardware confirms expected behavior.

### LIVE-02 — Add rehearsal/safe mapping test workflow

**Depends on:** MIDI-01  
**Deliverable:** User-visible way to verify mappings without changing song content or firing unintended messages.

**Acceptance:** A performer can identify the selected output and mapping, deliberately trigger a test, and see an explicit success/failure result.

### REL-01 — Complete target rehearsal and release documentation

**Depends on:** UI-01, MIDI-01, LIVE-02  
**Deliverable:** Installation/run guide, configuration guide, backup/restore guidance, troubleshooting, and rehearsal checklist.

**Acceptance:** A full representative rehearsal on target hardware passes the MVP checklist in `PROJECT-PLAN.md`, including negative-path checks.

## Post-MVP candidates (do not start before MVP unless reprioritized)

### EDIT-01 — Add graphical song-card editor

**Depends on:** Successful use of the versioned schema in rehearsal  
**Gate:** Demonstrate that UI editing solves a concrete authoring problem; preserve manual files and atomic saves.

### AUDIO-01 — Integrate optional audio/plugin services

**Depends on:** DISC-01 and a separately approved scope  
**Gate:** Document verified Elk service/host, target performance budget, routing lifecycle, failure behavior, and licensing/distribution implications before implementation.

### AI-01 — Add reviewed AI-assisted card drafts

**Depends on:** Stable card schema and an approved privacy/provider design  
**Gate:** Manual/offline authoring remains complete; generated content is an explicit draft with provenance and human approval.

### SCROLL-01 — Prototype automatic scrolling

**Depends on:** Demonstrated performer need and stable page/cue model  
**Gate:** Start with deterministic timing; compare usability and failure behavior before exploring note/audio analysis.

### PEDAL-01 — Investigate RP-360X USB adapter separately

**Depends on:** No MVP dependency; independent research spike only  
**Deliverable:** A protocol/integration feasibility note, not device-specific code in the core.

- Identify available interfaces and observable behavior using equipment the owner is authorized to inspect.
- Do not assume compatibility with the native PC app protocol or send undocumented messages to a connected device.
- Keep any eventual implementation in an optional adapter, with explicit user configuration and tests.

**Acceptance:** A written go/no-go recommendation includes evidence, risks, and a safe test plan. The MVP remains usable if this is a no-go.

