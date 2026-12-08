# Editable View Mode - Future Feature

**Status**: Planned for Phase 4+  
**Priority**: Medium  
**Complexity**: High

## Overview

Editable View Mode will allow musicians and engineers to edit song structures, patch assignments, and other configuration directly within the Battlestations TUI, with real-time validation and persistent storage.

## User Experience

### Toggle Between Modes

**Read-Only Mode (Default)**:
- Current behavior: view song structures, chord progressions, instrument assignments
- Press `E` to enter Edit Mode

**Edit Mode**:
- Each editable field shows with a visual indicator (e.g., `>` prefix or color change)
- Navigate with arrow keys to select fields
- Press `Enter` to edit field
- Press `Esc` to cancel edit, `Enter` to confirm
- Press `Ctrl+S` to save changes
- Press `Ctrl+Shift+S` to open "Save As" dialog
- Press `E` again to exit Edit Mode

### Visual Indicators

**In Edit Mode**:
- Editable fields: highlighted in accent color with `[EDIT]` indicator
- Modified fields: shown with `*` prefix
- Unsaved changes: title bar shows `* Setlist Name (Unsaved)`
- Validation errors: shown in red with explanation

### Keyboard Shortcuts (Edit Mode)

| Key | Action |
|---|---|
| `E` | Toggle Edit Mode |
| `↑ / ↓` | Navigate fields |
| `↓` | Focus next field |
| `↑` | Focus previous field |
| `Enter` | Edit focused field |
| `Esc` | Cancel edit / Exit field |
| `Ctrl+S` | Save changes to current file |
| `Ctrl+Shift+S` | Save As (new file) |
| `Ctrl+Z` | Undo last change |
| `Ctrl+Y` | Redo last change |

## Editable Fields

### Song Level

- **Metadata**: Title, Artist, Key, Tempo, Time Signature, BPM
- **Structure**: Add/remove sections, edit section names and lengths
- **Arrangements**: Add/remove arrangements, rename
- **Instrument Patches**: Select device and patch for each arrangement

### Set Level

- **Metadata**: Set name, date created, notes
- **Song Order**: Drag/reorder songs, add/remove from setlist
- **Song References**: Change which song file is referenced

### Theme Level

- **Colors**: Edit color values for all UI elements
- **Preview**: See changes in real-time as you edit

### Device Configuration

- **Patch Definitions**: Add new patches, edit patch names and program numbers
- **Device Settings**: Modify channel, name, description

## Technical Implementation

### Architecture

```
┌─────────────────────────────────────┐
│   Edit Mode Controller              │
│  - Track current edit state         │
│  - Handle input validation          │
│  - Manage undo/redo stack           │
└──────────────┬──────────────────────┘
               │
        ┌──────▼────────┐
        │   Field Types │
        │  - Text       │
        │  - Number     │
        │  - Selector   │
        │  - Color      │
        └──────┬────────┘
               │
        ┌──────▼─────────────┐
        │  Validation Engine │
        │  - Type checking   │
        │  - Range validation│
        │  - Reference check │
        └──────┬─────────────┘
               │
        ┌──────▼──────────────┐
        │  Persistence Layer  │
        │  - Write to YAML    │
        │  - Backup original  │
        │  - Atomic writes    │
        └─────────────────────┘
```

### Data Model

```rust
pub struct EditSession {
    // Current file being edited
    file_path: PathBuf,
    
    // Original state (for undo/revert)
    original_data: serde_json::Value,
    current_data: serde_json::Value,
    
    // Edit history for undo/redo
    changes: Vec<Edit>,
    current_change_index: usize,
    
    // UI state
    selected_field: EditField,
    is_dirty: bool,
    validation_errors: Vec<ValidationError>,
}

pub enum EditField {
    SongTitle,
    SongArtist,
    SongKey,
    SongTempo,
    StructureSection(usize, SectionField),
    ArrangementPatch(usize),
    // ... more fields
}

pub struct ValidationError {
    field: EditField,
    message: String,
    suggestion: Option<String>,
}
```

### Validation Rules

**Song Fields**:
- Title: non-empty string
- Tempo: 1-300 BPM
- Key: valid music key (C, C#, D, etc.)
- Time Signature: valid format (4/4, 3/4, 5/4, etc.)

**MIDI Fields**:
- Channel: 1-16
- Program Number: 0-127
- Bank MSB/LSB: 0-127
- Device ID: must reference existing device

**Set Fields**:
- Set Name: non-empty
- Song References: must resolve to existing files

**Color Fields**:
- Format: hex (#RRGGBB) or RGB (r,g,b)
- Validation: check valid color ranges

### File Operations

**Save**:
1. Validate all fields before saving
2. Create backup of original: `filename.backup.yaml`
3. Write to temporary file: `filename.tmp.yaml`
4. Atomic rename: `filename.tmp.yaml` → `filename.yaml`
5. Display success message

**Save As**:
1. Open file dialog to select new location
2. Validate filename (no special chars, .yaml extension)
3. Follow same save procedure with new path
4. Update current edit session to new path

**Undo/Redo**:
1. Maintain change stack
2. Apply previous/next change to in-memory data
3. Update UI to reflect change
4. Mark as dirty if differs from saved version

## Phased Implementation

### Phase 4.1: Foundation
- [ ] Edit Mode toggle (UI only, no functionality)
- [ ] Edit state tracking
- [ ] Validation engine basics
- [ ] Single-field editing (Song Title)

### Phase 4.2: Song Editing
- [ ] All song metadata fields
- [ ] Song structure editing
- [ ] Arrangement patch selection
- [ ] Save/Save As functionality

### Phase 4.3: Set & Theme Editing
- [ ] Set song reordering
- [ ] Add/remove from set
- [ ] Theme color editing
- [ ] Real-time preview

### Phase 4.4: Advanced Features
- [ ] Undo/Redo stack
- [ ] Device configuration editing
- [ ] Patch definition creation
- [ ] Batch editing (multiple songs)

### Phase 4.5: Polish
- [ ] Edit mode keyboard shortcuts guide
- [ ] Conflict detection (file changed on disk)
- [ ] Edit history viewing
- [ ] Advanced validation messages

## Related Features

### Context Menu (Future)
When in Edit Mode, right-click to see:
- Edit field
- Add element (new section, patch)
- Delete element
- Duplicate
- Reset to default

### Diff Viewer (Future)
Show changes before saving:
```
  title: "When You Were Young"
- title: "When You Were Young - Extended"
  
+ tempo: 125
- tempo: 120
```

### Export/Import (Future)
Export edits as:
- YAML diff
- JSON patch format
- Human-readable change list

## Testing Strategy

### Unit Tests
- Validation rules for each field type
- Undo/redo stack behavior
- File operations (backup, atomic write)
- Serialization/deserialization

### Integration Tests
- Full edit session workflow
- Multi-field editing
- Save/load cycle
- Error recovery

### Manual Testing Checklist
- [ ] Edit mode toggle works
- [ ] All fields can be edited
- [ ] Validation prevents invalid input
- [ ] Save creates valid YAML
- [ ] Undo/redo maintain consistency
- [ ] Keyboard shortcuts responsive
- [ ] UI remains responsive during edits

## Future Enhancements

### Collaborative Editing (Phase 5+)
- Multiple users editing same file
- Conflict resolution
- Change synchronization

### Live Editing
- Apply changes without reloading
- Hot-reload device changes
- Real-time patch switching

### Template Creation
- Save current song as template
- Apply template to new songs
- Template library management

### Version Control Integration
- Show git status of files
- View commit history
- Revert to previous version
- Compare with git version

## Notes for Developers

### Entry Points
1. Main TUI controller receives `KeyEvent::Char('e')`
2. Toggle `edit_mode` flag
3. Switch render path to `render_edit_mode()`
4. Update input handler to `handle_edit_input()`

### Key Decisions
- **In-memory editing**: Changes kept in memory until save (don't write on every keystroke)
- **Atomic writes**: Use temp file + rename to prevent corruption
- **Backups**: Always keep backup of previous version
- **Validation early**: Validate on field blur, show errors inline

### Performance Considerations
- Large files (100+ songs in set): implement pagination
- Complex themes: cache color calculations
- File I/O: perform in background task to keep UI responsive

---

**Last Updated**: Dec 8, 2026  
**Estimated Effort**: 40-60 development hours  
**Prerequisite**: CONFIG_STRUCTURE.md refactoring (✓ Complete)
