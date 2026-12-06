# UI Guide: New Generation Features

## Generation Form - Text Entry with Cursor

### Display
```
╔ Generate song card ════════════════════════════════════════╗
║                                                              ║
║ Source text and context are sent to the configured model   ║
║ service. Ctrl+L: file browser                              ║
║                                                              ║
║ > Source file: external-assets/hangingarou█ndaround.txt    ║
║   Performance context: keyboard player                      ║
║   New card filename: hangingaround-generated.yaml           ║
║   Model config: .local/reflection.json                      ║
║                                                              ║
║ Tab/Up/Down: navigate  Left/Right/Home/End: cursor          ║
║ Enter on last: send  Esc: cancel                            ║
║                                                              ║
║                                                              ║
╚══════════════════════════════════════════════════════════════╝
```

### Key Features
- **`>`**: Shows currently selected field (highlighted/bold)
- **`█`**: Cursor position within field (shown as block character)
- **Text before cursor**: Visible text to the left
- **Text after cursor**: Visible text to the right of cursor

### Cursor Navigation Keys

```
Type: "external-assets/hangingaround.txt"
Cursor at different positions:

Home          End              Left/Right
|             |                |     |
▼             ▼                ▼     ▼
█external...  external...txX   ext█ernal...
^             ^                ^ ^
Start         End              Position moves
```

| Key | Action | Example |
|-----|--------|---------|
| `Home` | Cursor to start | `█external...` |
| `End` | Cursor to end | `...txt█` |
| `Left` | Move cursor left by 1 | `...rou█nda...` |
| `Right` | Move cursor right by 1 | `...round█a...` |
| `Backspace` | Delete char before cursor | `█` → `source.txt` deletes `e` |
| `Delete` | Delete char at cursor | `source█.txt` → `source.txt` |

### Editing Example

```
Field: "guitar.txt"
     
Cursor at position:
1. Start → "█guitar.txt"
2. Type "bass" → "bass█guitar.txt"
3. Home → "█bassguitar.txt"  
4. Right 4 times → "bass█guitar.txt"
5. Delete 6 times → "bass█.txt" (removed "guitar")
6. Type "vocals" → "bass█vocals.txt"
```

## File Browser - Ctrl+L

### Display
```
╔ Generate song card ════════════════════════════════════════╗
║                                                              ║
║ Source file: (opening file browser...)                      ║
║                                                              ║
║ /home/kyle/battlestations  (Up/Down: navigate  Enter: select║
║ Backspace: up  Esc: cancel)                                 ║
║                                                              ║
║   > .cargo/                   # Selected (directory)        ║
║     .git/                     # Directories end with /      ║
║     .session-artifacts/                                      ║
║     Cargo.lock                # Files show no extension     ║
║     Cargo.toml                # unless they have one       ║
║     README.md                 # .md, .yaml, .txt etc.      ║
║     examples/                                                ║
║     src/                                                     ║
║                                                              ║
╚══════════════════════════════════════════════════════════════╝
```

### Navigation Example

```
Starting directory: /home/kyle/battlestations

Initial view:
  > .cargo/
    .git/
    examples/
    src/

User presses 'Down' twice:
    .cargo/
    .git/
  > examples/      ← selected moves here
    src/

User presses 'Enter' to descend:
  > Hangingaround.yaml
    practice-song.yaml
    set.yaml
    song-card.yaml

User selects file and presses Enter:
Field auto-fills: "/home/kyle/battlestations/examples/Hangingaround.yaml"
Browser closes, back to form
```

### File Browser Keys

| Key | Action |
|-----|--------|
| `↑` | Move selection up one entry |
| `↓` | Move selection down one entry |
| `Enter` | Select file (fills field) OR descend into folder |
| `Backspace` | Go up one directory level |
| `Esc` | Cancel browser, return to form unchanged |

### File Filtering

```
Directory listing INCLUDES:
  - Regular files (any extension)
  - Subdirectories
  - Symlinks

Directory listing EXCLUDES:
  - Hidden files (starting with .)
  - Special files (device files, etc.)

This keeps the browser clean and uncluttered.
```

## Review Modal - Pagination

### Single Page (Shorter Content)

```
╔ Generate song card ════════════════════════════════════════╗
║ schema_version: 1                                            ║
║ id: hanging-around                                           ║
║ title: Hanging Around                                        ║
║ artist: [Artist Name]                                        ║
║ arrangements:                                                ║
║ - id: keyboard                                               ║
║   role: Keyboard                                             ║
║   pages:                                                     ║
║   - id: page-1                                               ║
║     sections:                                                ║
║     - type: chord_chart                                      ║
║       title: Intro                                           ║
║       content:                                               ║
║       - "C G Am F"                                           ║
║   ...etc (more content)...                                   ║
║                                                              ║
║ Review carefully. s: save and add to set  Esc: discard       ║
║ Up/Down: scroll                                              ║
║ All content fits in review area - single page visible.      ║
║                                                              ║
╚══════════════════════════════════════════════════════════════╝
```

### Multiple Pages (Long Content)

```
╔ Generate song card ════════════════════════════════════════╗
║ schema_version: 1                                            ║
║ id: hanging-around                                           ║
║ title: Hanging Around                                        ║
║ artist: [Artist Name]                                        ║
║ arrangements:                                                ║
║ - id: keyboard                                               ║
║   role: Keyboard                                             ║
║   pages:                                                     ║
║   - id: page-1          ← First page                         ║
║     sections:                                                ║
║     - type: chord_chart                                      ║
║       title: Verse                                           ║
║       content: [many lines...]                               ║
║   - id: page-2          ← Second page exists!                ║
║     sections:                                                ║
║     - type: chord_chart                                      ║
║       title: Chorus                                          ║
║       content: [many lines...]                               ║
║                                                              ║
║ Review carefully. s: save and add to set  Esc: discard       ║
║ Up/Down: scroll through pages             [scrolled to show  ║
║ content around page boundary]                                ║
║                                                              ║
╚══════════════════════════════════════════════════════════════╝
```

### Scrolling in Review

```
Press Up/Down to scroll through content:

Initial position (shows top of content):
|
v
╔════════════════════════════════╗
║ Line 1                         ║  Scroll up? Already at top
║ Line 2                         ║
║ Line 3                         ║
║ Line 4                         ║
║ Line 5                         ║
╚════════════════════════════════╝

After pressing Down 5 times (scrolled):
                           ↓
╔════════════════════════════════╗
║ Line 6                         ║
║ Line 7                         ║
║ Line 8                         ║
║ Line 9                         ║
║ Line 10                        ║  Continue down to see more
╚════════════════════════════════╝

Can scroll through entire YAML this way (all pages visible)
```

## Status Messages & Errors

### During Editing
```
Status line shows validation errors:

╔══════════════════════════════╗
║ Tab/Up/Down: navigate        ║
║ ...help text...              ║
║                              ║
║ Error: filename.txt          ║  ← Error message
║ All fields are required      ║
╚══════════════════════════════╝
```

### During Generation
```
╔══════════════════════════════╗
║                              ║
║ Waiting for model response   ║
║ (up to 90 seconds)...        ║  ← Status message
║ Ctrl+C quits.                ║
║                              ║
╚══════════════════════════════╝
```

### During Review
```
╔══════════════════════════════╗
║ [YAML content...]            ║
║                              ║
║ Review carefully. s: save... ║
║ File saved successfully      ║  ← Success or error message
╚══════════════════════════════╝
```

## Form Navigation Flow

```
                     Open generation form
                              │
                              v
                    ┌─────────────────┐
                    │  Editing Stage  │  ← You are here
                    │  Select field   │
                    │  Edit text      │
                    └────────┬────────┘
                             │
                    Press Enter on last field
                             │
                             v
                    ┌─────────────────┐
                    │  Waiting Stage  │  ← Sending to model
                    │  Spinning wait  │
                    └────────┬────────┘
                             │
                 Model responds (or timeout)
                             │
                             v
                    ┌─────────────────┐
                    │  Review Stage   │  ← Review generated YAML
                    │  Can scroll     │
                    │  'S' to save    │
                    │  'Esc' to cancel│
                    └────────┬────────┘
                             │
                        'S' pressed
                             │
                             v
                    ┌─────────────────┐
                    │ Set Updated!    │
                    │ Card saved and  │
                    │ added to set    │
                    └─────────────────┘

Escape at any stage returns to main navigation without saving.
```

## Keyboard Reference Card

```
╔════════════════════════════════════════════════════════════╗
║           GENERATION FORM - KEYBOARD REFERENCE             ║
╠════════════════════════════════════════════════════════════╣
║                                                             ║
║  NAVIGATION                                                 ║
║  Tab             → Next field                              ║
║  Shift+Tab       → Previous field                          ║
║  Up/Down         → Previous/Next field                     ║
║                                                             ║
║  CURSOR MOVEMENT (within field)                            ║
║  Home            → Jump to start of field                  ║
║  End             → Jump to end of field                    ║
║  Left/Right      → Move cursor by 1 character              ║
║                                                             ║
║  EDITING                                                    ║
║  Backspace       → Delete character before cursor          ║
║  Delete          → Delete character at cursor              ║
║  Type            → Insert character at cursor position     ║
║                                                             ║
║  FILE BROWSER                                               ║
║  Ctrl+L          → Open file browser for current field     ║
║  Up/Down         → Navigate file list (in browser)         ║
║  Enter           → Select file or descend into folder      ║
║  Backspace       → Go up one directory (in browser)        ║
║  Esc             → Close browser and return to form        ║
║                                                             ║
║  GENERATION & REVIEW                                        ║
║  Enter (last field) → Send form to model                   ║
║  Up/Down (review)   → Scroll through generated YAML        ║
║  'S'                → Save card to set                      ║
║  Esc               → Cancel and discard draft               ║
║                                                             ║
╚════════════════════════════════════════════════════════════╝
```

---

**Visual Guide Complete!** You now have a clear picture of how all the new features appear and work in the UI.
