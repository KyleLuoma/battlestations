# Battlestations Configuration Schema

## 1. Purpose and Authority

This is the master definition of the Battlestations configuration architecture.
It is authoritative for naming, semantics, identity, reference resolution,
validation, and runtime behavior.

When configuration behavior changes, the same change must update:

1. The serialized YAML schema documented here.
2. Rust domain/validation types under `src/`.
3. Runtime consumers and tests.
4. Web editor forms and conversion code.
5. AI generation instructions.
6. Representative files under `config/`.

`README.md`, `CONFIG_STRUCTURE.md`, and format guides are usage documentation.
They must not introduce schema semantics that differ from this document.

Status terminology:

- **Active**: validated, persisted, and consumed at runtime.
- **Editorial**: persisted and validated, but primarily used by the web editor.
- **Display-only**: rendered but not executed.
- **Reserved**: accepted for a future feature but deliberately not active.
- **Deprecated**: currently accepted only during migration; remove at the next
  approved breaking schema version.
- **Dead**: present in a type or example but not consumed. Dead fields must not
  be used in new configurations.

## 2. Configuration Root

The configuration root is the directory supplied to the editor or inferred
from the active set path.

Production convention:

```text
config/
  midi-devices.yaml
  settings.yaml
  songs/
  sets/
  themes/
  patches/
```

All document references are config-root-relative paths:

```yaml
song: songs/example.yaml
theme: themes/theme.yaml
```

Rules:

- Use POSIX `/` separators.
- Reject absolute paths.
- Reject `..`, symlink escapes, and unsupported directories.
- Exactly one file defines MIDI devices: `midi-devices.yaml`.
- Exactly one current TUI settings file is active: see Section 11.
- Set entries reference song paths; they do not embed song documents.

## 3. Schema Relationships

```text
Set
├── View
│   └── Theme reference
└── Entry[]
    ├── Song path
    └── Arrangement ID

Song
└── Arrangement[]
    ├── Instrument[]
    ├── Unassigned Section[]
    ├── MIDI routing
    ├── Effect changes
    └── Page[]
        └── Section[]
            ├── Instrument ID[]
            └── lyric_cues: Line[]
                └── Segment[]
                    ├── LyricEvent[]
                    └── lyrics

MIDI device document
└── Device[]
    ├── Bank metadata[]
    └── Patch map

Patch bank document
├── Bank metadata
└── Patch group[]
    └── Patch[]
```

### Identity scopes

| Entity | Identity/reference | Scope |
|---|---|---|
| Set document | File path and `id` | Repository |
| Song document | File path and `song.id` | Repository |
| Arrangement | `arrangement.id` | Song |
| Page | `page.id` | Arrangement |
| Instrument | `instrument.id` | Arrangement |
| Section | Array position; no persisted ID | Page |
| Unassigned section | Array position; no persisted ID | Arrangement |
| Lyric line | Array position; no persisted ID | Section |
| Lyric segment | Array position; no persisted ID | Line |
| MIDI device | `device.id` | MIDI device document |
| MIDI patch | Map key | Device |
| MIDI bank | Map key | Device |
| Patch bank group | Map key | Patch bank document |
| Patch-bank patch | `patch.id` | Patch bank document |

References are exact and case-sensitive. IDs must be stable because editing an
ID requires updating every reference; display names do not resolve references.

## 4. Global Validation Rules

1. Every persisted document has integer `schema_version`.
2. Current persisted schema version is `1`; unsupported versions fail loading.
3. IDs and reference keys are nonempty, trimmed, and unique in their declared
   scope.
4. Recommended ID form: lowercase kebab-case. Existing case-sensitive patch
   keys are currently allowed but should migrate to the same convention.
5. Display names may contain arbitrary printable UTF-8.
6. Runtime documents reject unknown fields.
7. Numeric protocol values are checked at the persistence boundary and again
   before wire encoding.
8. A complete configuration graph is validated before an editor save is
   committed or a runtime reload swaps state.

## 5. Set Schema

Rust:

- Persisted form: `config::SetFile`, `config::EntryFile`
- Runtime form: `domain::Set`, `domain::SetEntry`
- Loader: `config::load_set`

```yaml
schema_version: 1
id: rehearsal
title: Rehearsal
view: {}
entries:
  - song: songs/example.yaml
    arrangement: lead-full
```

### `SetFile`

| Attribute | Status | Required | Meaning and usage |
|---|---|---:|---|
| `schema_version` | Active | Yes | Set document version; only 1 accepted. |
| `id` | Editorial | Yes | Stable set identity; validated but discarded from runtime `Set`. |
| `title` | Active | Yes | Displayed in TUI header. |
| `view` | Active | No | TUI presentation and theme configuration. |
| `entries` | Active | Yes, nonempty | Ordered performance sequence. |

### `SetEntry`

| Attribute | Required | Meaning |
|---|---:|---|
| `song` | Yes | Config-root path to a song file. |
| `arrangement` | Yes | Exact `Arrangement.id` within that song. |

The entry is the performance unit. A set chooses one arrangement from a song;
it does not choose a page or section.

Runtime converts `arrangement` to an integer index inside `SetEntry`. This is
an implementation detail; the persisted identity remains the arrangement ID.

### `View`

| Attribute | Status | Meaning |
|---|---|---|
| `theme` | Active | Config-root path to a theme document. |
| `insets.top/right/bottom/left` | Active | Terminal safe-area offsets, clamped at render time. |
| `ascii_borders` | Active | Selects ASCII versus Unicode/rounded TUI borders. |
| `visible_sections` | Dead | Not consumed. Runtime filtering currently uses hard-coded `ViewManager` views. |

Canonical decision: remove `visible_sections` or wire it into `ViewManager`;
it must not remain as an accepted but ineffective field.

## 6. Song Schema

Rust: `domain::Song`.

```yaml
schema_version: 1
id: example-song
title: Example Song
artist: Example Artist
arrangements: []
```

| Attribute | Status | Required | Meaning |
|---|---|---:|---|
| `schema_version` | Active | Yes | Song document version. |
| `id` | Active/editorial | Yes | Stable song identity used for reload preservation and repository uniqueness. |
| `title` | Active | Yes | TUI/editor display name. |
| `artist` | Active | Yes | TUI/editor metadata. |
| `arrangements` | Active | Yes, nonempty | Complete set of playable variants/roles. |

### Arrangement

An arrangement is a **complete playable interpretation of a song** for a
particular performance role/setup. A set selects one arrangement by its ID.

```yaml
- id: lead-full
  role: Lead (Full Performance - Multi-Instrument)
  instruments: []
  midi: {}
  effects: []
  pages: []
  unassigned_sections: []
```

| Attribute | Status | Meaning |
|---|---|---|
| `id` | Active | Exact set-entry reference; unique within the song. |
| `role` | Active | Human display description; not a routing key. |
| `instruments` | Active | Arrangement-local instrument catalog used by section assignments. |
| `midi` | Partially active | Initial patch and routing configuration. See Section 9. |
| `effects` | Active | Arrangement-load effect changes. |
| `pages` | Active | Ordered display/navigation groups. |
| `unassigned_sections` | Active | Sections retained by the arrangement but not assigned to a page. |
| `actions` | Reserved | Nonempty values fail. Remove from examples and AI output when the placeholder is no longer part of the contract. |

An arrangement does **not** represent one physical instrument. A
multi-instrument performer should use one arrangement with multiple
`instruments`, then assign one or more instruments to each section.

### Instrument

An instrument is a performer-facing role within one arrangement.

```yaml
- id: guitar
  name: Guitar
  color: "#FF8C00"
  midi_device: roland-rd700
```

| Attribute | Status | Meaning |
|---|---|---|
| `id` | Active | Referenced by section `instruments` and instrument patch mappings. |
| `name` | Active | Legend and web-editor label. |
| `color` | Active | First active section instrument supplies TUI content color. Must be `#RRGGBB`. |
| `midi_device` | Editorial/validation-only | Declares an associated device, but runtime sends patches from `MidiRouting`, not from this field. |

Current semantics gap: `midi_device` and `instrument_patches[]` can disagree.
The canonical future model should place routing on the instrument itself and
remove duplicated device selection from arrangement MIDI routing.

The web editor presents these existing fields as one instrument card: changing
the MIDI device updates `midi_device`, and choosing an automatic patch updates
one `instrument_patches` record keyed by `instrument_id`.

### Page

A page is an **ordered presentation/navigation group inside an arrangement**.

```yaml
- id: full-song
  sections: []
```

| Attribute | Status | Meaning |
|---|---|---|
| `id` | Active | Unique within arrangement; used for TUI display and reload position preservation. |
| `sections` | Active | Ordered child section list. |

A page is not a printed paper page, a set entry, or a song section. Pagination
may be used for display organization, but the runtime scrolls section content
within the active page.

An arrangement must retain at least one page. Deleting the last page is not
allowed because the TUI session always has an active page. Deleting another
page moves all of its sections into `unassigned_sections` after confirmation.

## 7. Section Schema

A section is a logical musical/performance block and the smallest persistent
unit that receives instrument assignments.

Common fields:

| Attribute | Meaning |
|---|---|
| `type` | Tagged section variant; controls body fields and rendering. |
| `title` | Section display name. |
| `instruments` | Ordered arrangement-local instrument IDs active for this section. |

Active types:

- `lyric_cues`
- `melody`
- `guitar_effects`
- `synth_patch`
- `sample`
- `cue`

Only `lyric_cues` uses `lines`. All other types use `content: string[]`.

Instrument assignment semantics:

- A missing `instruments` field currently deserializes as an empty list.
- Existing comments claim inheritance, but the runtime does not inherit in
  rendering and only colors a section when its list is nonempty.

Canonical decision: document and implement one rule. Recommended rule:
section `instruments` is an **explicit list**; empty means no color assignment,
not “inherit”. If inheritance is desired, runtime must compute an effective
list and the editor must show the inherited state.

The TUI currently uses the first instrument ID for foreground color. All
assigned IDs remain meaningful for labeling and future simultaneous display.

## 8. Lyric Cue, Line, Segment, and Event Semantics

### Lyric line

A line is a visual/sung line. It has no persisted ID and no independent timing.

```yaml
- segments: []
```

### Segment

A segment is an **event anchor plus the lyrics that follow that anchor**.

```yaml
- events:
    - type: chord
      value: Em
  lyrics: "You sit there "
```

The event occurs at the beginning of `lyrics`. Lyrics in that segment continue
until the next segment in the same line.

Rules:

- Segments are ordered.
- A segment must contain either an event or lyrics.
- Preserve lyric whitespace exactly.
- An empty-lyrics segment is valid for an instrumental event.
- Multiple event entries at the same segment anchor are simultaneous.
- Editor offsets and node IDs are transient and never persisted.

Segments are **not** arrangements, bars, beats, or timed cue records. They
do not carry duration.

### Event variants

| Event | Status | Meaning |
|---|---|---|
| `chord {value}` | Display-only | Chord annotation at segment start. |
| `sample {value}` | Display-only | Named sample cue at segment start. |
| `cue {value}` | Display-only | Text performance cue. |
| `midi_patch {device, patch}` | Display-only + validated | MIDI label; currently never executed. |
| `effect {device, preset}` | Display-only | Effect label; currently never executed. |

Do not describe `midi_patch` or `effect` as executable until runtime behavior
is implemented. References are graph-validated but no event reaches a MIDI
or serial transport.

## 9. MIDI Configuration Schema

### MIDI device document

Rust: `midi_domain::MidiDeviceFile` / `MidiDevice`.

```yaml
schema_version: 1
devices: []
```

### `MidiDevice`

| Attribute | Canonical contract |
|---|---|
| `id` | Exact, case-sensitive device reference. |
| `name` | Display name. |
| `channel` | YAML human value **1–16**. Convert to wire 0–15 once when sending. |
| `patch_bank_file` | Optional config-root-relative patch-bank document. Matching patches are imported at runtime. |
| `patches` | Map of exact patch ID to patch definition. |
| `banks` | Display metadata only in current runtime; must not be assumed to participate in patch resolution. |

Current defect: `MidiDevice` is documented as 0–15 even though repository
validation and YAML use 1–16, and `MidiDeviceService` mutates the deserialized
value in-place. Introduce a validated channel conversion type.

### `PatchInfo`

| Attribute | Contract |
|---|---|
| `name` | Display name. |
| `program` | MIDI Program Change value 0–127. |
| `bank_msb` | Optional CC0, 0–127. |
| `bank_lsb` | Optional CC32, 0–127. |
| `description` | Editorial text. |

Invariant: `bank_msb` and `bank_lsb` are either both present or both absent.
The sender currently ignores bank selection unless both exist.

### Arrangement `midi`

Current persisted fields:

| Field | Status | Current behavior |
|---|---|---|
| `device` | Active/deprecated | Primary/legacy patch lookup. |
| `auto_patch` | Active/deprecated | Primary patch key. |
| `instrument_patches` | Active | Instrument mapping to device/patch, sent at arrangement load/reload. |
| `secondary_devices` | Dead | Validated, never used. |
| `through_enabled` | Dead | Never read. |
| `arpeggiator_enabled` | Dead | Never read. |
| `arpeggiator` | Dead | Never read. |

The active song currently sets both `device + auto_patch` and an
`instrument_patches` mapping for `roland-rd700/strings`. Runtime sends the
same patch more than once. The canonical model must have one authoritative
mapping per instrument.

Recommended shape:

```yaml
instruments:
  - id: keyboard
    name: Roland RD-700
    midi:
      device: roland-rd700
      initial_patch: strings
```

Until that migration, the loader must deduplicate by `(device, patch)` and
reject conflicting mappings for the same instrument.

## 10. Patch Bank Schema

Rust: `midi_domain::PatchBankFile`, `PatchBankInfo`, `PatchGroup`, `BankPatch`.

Patch banks are runtime-imported when a device has `patch_bank_file`. The bank
must belong to the same `device_id`; imported patch IDs must not collide with
the device's inline patch IDs. Imported patches use the containing group's
bank MSB/LSB and the patch's group-local `program`.

Current redundant/unused fields:

- `program_base`
- `patch_count`
- `bank_info.bank_msb/bank_lsb` duplicated by every group
- Group-level `bank_msb/bank_lsb`
- `group_name` and group IDs with no runtime reference

Song `auto_patch` references resolve against the merged inline/imported patch
map. The web editor must show the selected patch bank and a read-only preview
of imported patches while keeping inline patches editable.

## 11. Settings Schema

Rust: `settings::Settings`.

```yaml
schema_version: 1
midi:
  auto_program_change_on_load: false
```

Current inconsistency:

- The checked-in file is `config/settings.yaml`.
- The TUI loads user settings from
  `~/.config/battlestations/settings.yaml`.
- The editor edits the repository `config/settings.yaml`.
- The field gates both MIDI patch changes and RP360XP effects, despite its
  MIDI-specific name.

Canonical action:

1. Define one settings root for editor and runtime, or
2. Rename the two layers as `runtime-settings.yaml` and
   `application-defaults.yaml`.

Recommended persisted behavior:

```yaml
automation:
  apply_arrangement_devices_on_load: false
```

## 12. Theme Schema

Rust: `theme::Theme`.

`ui` supplies global TUI styles. `sections.<type>` supplies type-specific
overrides. `lyric_cues.events` styles event annotations separately from lyric
text.

Styles combine with first-active-instrument color. Therefore the final color
precedence is:

```text
global UI section_content
  < section-type content override
  < first assigned instrument color
```

Event annotations use `lyric_cues.events` and are not overridden by instrument
content color.

Invalid instrument hex colors must fail validation rather than silently
falling back.

## 13. Runtime/Editor/Persistence Rules

### Save

1. Parse as the exact document kind derived from path.
2. Validate local schema.
3. Validate complete reference graph.
4. Check expected revision.
5. Back up prior bytes.
6. Atomically replace.
7. Reload every affected runtime subsystem.

A save must only report “reloaded” when all affected subsystems are actually
reinitialized. Current runtime reload only reloads the set; MIDI service and
settings are still process-state snapshots.

### YAML round trip

Typed editor serialization currently canonicalizes YAML and drops comments.
This must be documented as expected behavior or replaced with AST-preserving
edits.

### AI

AI draft generation must target this document’s active schema, never reserved
or dead fields. A draft is never persisted until the user explicitly saves.

## 14. Schema Drift Inventory

### Remove or migrate

1. `Arrangement.actions`
2. `MidiRouting.secondary_devices`
3. `MidiRouting.through_enabled`
4. `MidiRouting.arpeggiator_enabled`
5. `MidiRouting.arpeggiator`
6. `View.visible_sections`
7. Unversioned external patch-bank imports are still limited to the current
   group schema
8. Duplicate legacy/per-instrument patch routes

### Validate and implement

1. Arrangement/set referenced paths.
2. Instrument ID/name nonempty.
3. Instrument color hex.
4. Section instrument list duplicates.
5. Mapping device consistency with `instrument.midi_device`.
6. Effect device IDs and preset ranges.
7. MIDI channels 1–16 at config boundary.
8. Patch bank MSB/LSB 0–127.
9. Patch bank/group IDs and names.
10. Arpeggiator values if retained.

### Clarify in code and UI

1. Section instrument inheritance versus explicit empty assignment.
2. Display-only versus executable lyric events.
3. `auto_program_change_on_load` versus effect automation.
4. Set `id` runtime identity.
5. Page `id` display/persistence semantics.
6. Settings source root. MIDI devices load relative to the active set's config
   root.

## 15. Source Reference Map

| Concern | Authoritative source |
|---|---|
| Song/arrangement/page/section types | `src/domain.rs` |
| Song/set runtime validation | `src/config.rs` |
| MIDI/patch-bank domain | `src/midi_domain.rs` |
| MIDI loading/conversion | `src/midi_service.rs` |
| Cross-document editor validation | `src/config_repository.rs` |
| TUI rendering/filtering | `src/ui.rs`, `src/view_manager.rs` |
| TUI runtime state/reload | `src/session.rs`, `src/main.rs` |
| Theme parsing/style | `src/theme.rs` |
| Runtime settings | `src/settings.rs` |
| AI target schema/prompt | `src/ai.rs`, `prompts/song_generation.txt` |
| Web editor representation | `web/editor/app.js` |
| Active examples | `config/` |

## 16. Change Checklist

Before merging a configuration-schema change:

- [ ] Master schema updated.
- [ ] Rust serialization/deserialization updated.
- [ ] Runtime validation updated.
- [ ] Repository graph validation updated.
- [ ] TUI consumer updated.
- [ ] Web editor updated.
- [ ] AI prompt/examples updated.
- [ ] `config/` sample migrated.
- [ ] Tests cover load, save, reload, and invalid references.
- [ ] Version/migration behavior specified.
