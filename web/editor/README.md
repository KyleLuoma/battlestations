# Battlestations web editor

This directory is a dependency-free static single-page application. There is no
asset build or package installation step: serve these files from a static web
server (or embed them into the backend) and open `index.html`.

The frontend expects same-origin endpoints:

- `GET /api/catalog`
- `GET /api/documents/{URL-encoded path}`
- `PUT /api/documents/{URL-encoded path}`
- `POST /api/validate`
- `POST /api/downloads`
- `GET /api/health`
- `POST /api/ai/jobs`
- `GET /api/ai/jobs/{id}`
- `DELETE /api/ai/jobs/{id}`

Every request includes `Authorization: Bearer <token>` when a token has been
entered. The token is stored only in `sessionStorage`; it is never placed in
local storage, URLs, or request bodies.

## API assumptions

- Catalog is a JSON array with at least `kind`, `path`, `revision`, and `bytes`.
  Kinds are `song`, `set`, `midi_devices`, `patch_bank`, `theme`, and
  `settings`.
- `LoadedDocument` contains `kind`, `path`, `revision`, and a tagged `document`:
  `{ "kind": "...", "content": { ... } }`. An optional `yaml` field is ignored.
- The document path is encoded with `encodeURIComponent`, including slashes, as
  one wildcard route parameter.
- Save sends `{ "expected_revision": "<revision>", "document": {...} }`.
  Stale revisions are expected to return `409`. A successful save may return a
  body containing the new `revision`.
- Validate sends `{ "path": "...", "document": {...} }` and returns `valid`,
  `errors`, and `warnings`.
- Downloads send `{ "paths": [...] }`. The response is a file blob. A filename
  from `Content-Disposition` is preferred; otherwise the UI uses `.yaml` for
  one document and `.zip` for multiple documents.
- The backend must permit browser requests for these same-origin URLs and
  expose `Content-Disposition` when downloads use a custom name.
- Stale saves return `409 Conflict`.
- New documents use the same `PUT` endpoint with `expected_revision: null`.
- Creation and map-key additions use native HTML dialogs rather than browser
  prompt dialogs.

## AI draft assistant

The AI assistant accepts pasted UTF-8 text or a text file plus performance
context. The browser posts `/api/ai/jobs`, polls job status, and displays a
review-only YAML draft. Opening a draft creates an unsaved in-memory song with
no revision; it is only persisted after the normal validation and Save action.

The server requires `--ai-config` to point to an OpenAI-compatible YAML/JSON
configuration containing `base_url`, `api_key`, and `model`. The credential
file and API key are never returned by the catalog or browser API.

## Set editor

Set entries are managed as performance cards rather than raw JSON. The editor
loads song titles, artists, arrangement roles, and instruments from the song
catalog while persisting only `{song, arrangement}` references. Performances can
be added from a searchable arrangement picker, removed, moved with arrow
controls, or dragged into a new order.

## MIDI instrument editor

MIDI devices render as instrument cards with editable identity, channel, inline
patches, and a patch-bank selector. Available selectors are filtered by the
patch bank's `device_id`; imported patches are previewed as read-only and merge
with inline patches at runtime. A patch ID collision between inline and
imported patches is rejected.

JSON is edited recursively with type-preserving primitive controls, object
cards, and reorderable arrays. Raw JSON is a read-only view of the tagged
document. The TUI preview is derived from `lyric_cues` sections and is
display-only.

## WYSIWYG lyric cues

Song sections with `type: lyric_cues` render as an inline lyric canvas instead
of raw nested JSON:

- Event chips are atomic, editable, draggable, and keyboard-movable.
- Place the cursor in lyric text and choose **+ Event** to insert at that
  position.
- Enter splits a lyric line at the caret.
- Multiline paste creates lyric lines while preserving trailing text.
- Event types are chord, sample, MIDI patch, effect, and cue.
- Undo and redo cover event and lyric-canvas mutations.

`lyric-model.js` provides the deterministic segment/anchor conversion helpers.
UTF-16 caret offsets are editor-only and are never persisted to YAML.

## Song explorer

Sections can be dragged before another section, to the end of another page, or
into the arrangement's **Section orphanage**. Orphaned sections persist as
`arrangement.unassigned_sections` and remain editable in the All sections
view.

Deleting a page with sections moves them to the orphanage after confirmation.
The last page of an arrangement cannot be deleted because the TUI requires an
active page.

## Arrangement editor

Arrangements are created from the song outline and render as purpose-built
cards rather than nested JSON. Instrument cards support:

- Manual/non-MIDI references such as guitar or ukulele
- MIDI device selection from `midi-devices.yaml`
- Hierarchical patch-bank group → patch selection
- Direct inline patch selection for devices without a patch bank
- Instrument ID/name/color editing
- Automatic cleanup of section assignments when an instrument is deleted

Effect changes have dedicated device/preset cards. A warning exposes legacy
arrangement-level primary routing so it can be cleared rather than silently
duplicating a per-instrument patch send.
