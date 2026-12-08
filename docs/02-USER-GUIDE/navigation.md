# Navigation Guide

Master navigating Battlestations with keyboard shortcuts and effective use of views and filters.

## Keyboard Shortcuts

### Song Navigation

| Key | Action | Notes |
|---|---|---|
| `j` or `↓` | Next song | Wraps to first song |
| `k` or `↑` | Previous song | Wraps to last song |
| `Page Up` | Previous page | Within current arrangement |
| `Page Down` | Next page | Within current arrangement |

### Content Scrolling (Expanded Card)

| Key | Action | Notes |
|---|---|---|
| `h` or `←` | Scroll left / Previous section | Section-aware |
| `l` or `→` | Scroll right / Next section | Section-aware |
| `Page Up` | Scroll up | Within section |
| `Page Down` | Scroll down | Within section |

### Card Management

| Key | Action | Notes |
|---|---|---|
| `Enter` | Expand / Collapse card | Shows full content |
| `Tab` | Next view | Cycles through available views |
| `Shift + Tab` | Previous view | Cycles backward |

### App Control

| Key | Action | Notes |
|---|---|---|
| `s` | Open Settings | Configure MIDI, themes, etc. |
| `g` | Generate Song Card | AI-assisted generation |
| `q` or `Esc` | Quit Application | Closes gracefully |
| `Ctrl+C` | Force Quit | Emergency exit |

---

## Understanding Views

### What is a View?

A **view** is a filter that shows/hides section types. Each view focuses on different information:

- **All**: Shows all section types (default)
- **Chord Chart**: Only shows chords
- **Lyrics**: Only shows lyrics
- **Effects**: Only shows guitar effects, synth patches, etc.
- **Melody**: Only shows melodic content

### Switching Views

```
Current view:         All
         ↓
Press Tab
         ↓
Current view:         Chord Chart
         ↓
Press Tab
         ↓
Current view:         Lyrics
         ↓
Press Shift+Tab (or Tab 2 more times)
         ↓
Back to:              All
```

---

## Section-Aware Navigation

Battlestations uses smart scrolling to keep sections intact.

### How It Works

When you press `h` (scroll left) or `l` (scroll right) while a card is expanded:

1. **First scroll**: Jumps to the beginning of the NEXT section
2. **Subsequent scrolls**: Moves down within that section or to the next section

This prevents sections from being split across the screen.

### Example

```
Before scroll:
  ┌─────────────────────┐
  │ Main Riff           │  ← You're here
  │ F C G F C G         │
  │ F C G F C           │
  │                     │
  │ Verse 1             │  ← Next section
  │ F    C    G         │

Press 'l' (scroll right):
  ┌─────────────────────┐
  │ Verse 1             │  ← Jumped to next section
  │ F    C    G         │
  │ She sat right down  │
  │ on the sofa         │

Press 'l' again:
  ┌─────────────────────┐
  │ Chorus              │  ← Next section
  │ F  C  G             │
  │ I been hangin' around
```

---

## Page vs. Section Navigation

### Pages
- **Definition**: Distinct pages defined in your YAML file
- **Navigation**: Press `Page Up` / `Page Down` (or `h`/`l` in collapsed view)
- **Purpose**: Organize content into distinct sections
- **Example**: Main riff on page 1, verses on page 2, chorus on page 3

### Sections
- **Definition**: Content groups within a page (Lyrics, Chords, Effects, etc.)
- **Navigation**: Press `h`/`l` while card is expanded
- **Purpose**: Organize different types of information on one page
- **Example**: Lyrics and chords both on page 1, different sections

### Combined Navigation

```
Song: "When You Were Young"
├─ Page 1
│  ├─ Section: Main Riff
│  ├─ Section: Verse 1 (lyrics)
│  └─ Section: Verse 1 (chords)
├─ Page 2
│  ├─ Section: Chorus (lyrics)
│  └─ Section: Chorus (chords)
└─ Page 3
   ├─ Section: Bridge
   └─ Section: Outro

Navigation:
- 'h'/'l':          Move between sections on same page
- Page Up/Down:     Move between pages
- 'j'/'k':          Move to different song
```

---

## Workflow Examples

### Learning a New Song

1. **Start**: Press `j`/`k` to find the song
2. **Overview**: Leave card collapsed to see titles
3. **Expand**: Press `Enter` to see full content
4. **Lyrics**: Press `Tab` to show only lyrics view
5. **Chords**: Press `Tab` again to show chords
6. **Scroll**: Use `h`/`l` to move through sections
7. **Next**: Press `j` to move to next song

### Performance Setup

1. **Open Settings**: Press `s`
2. **Enable MIDI**: Toggle "Auto Program Change" if needed
3. **Close Settings**: Press `Esc`
4. **Select Song**: Use `j`/`k` to find song
5. **Expand Card**: Press `Enter`
6. **Review**: Use `h`/`l` and `Page Up/Down` to preview
7. **Go to Main View**: Press `Shift+Tab` until "All" view
8. **Start**: Press `q` to close if needed, or perform

### Reviewing Chords Only

1. **Navigate to song**: Press `j`/`k`
2. **Expand card**: Press `Enter`
3. **Switch view**: Press `Tab` until "Chord Chart" view
4. **Scroll through**: Use `h`/`l` to move through sections
5. **Review**: Read all chords without lyrics distraction

---

## Tips & Tricks

### Quick Song Finding
- Songs wrap around, so you can press `j` repeatedly to cycle through
- Use `k` to go backwards if you overshoot

### View Switching
- Views cycle in order, so `Tab` goes: All → Chord Chart → Lyrics → Effects → ...
- Use `Shift+Tab` to go backwards through views
- Views are remembered when you switch songs (mostly)

### Efficient Navigation
- Collapse the card (`Enter`) to see multiple songs at once
- Expand only the song you need to review
- Use views to focus on the information you need

### Section Boundaries
- Empty lines in content mark section boundaries
- Section titles are shown in a different color
- Smart scrolling prevents cutting sections in half

### Terminal Size
- Adjust terminal width/height as needed
- Use settings to adjust margins if UI looks wrong
- Very small terminals may require scrolling more frequently

---

## Configuration

### Customizing View Names

Edit your song YAML to customize available views:

```yaml
arrangements:
  - name: main
    pages:
      - sections: [...]
    views:  # Optional: customize view names
      - [chord_chart, lyrics]  # Only show chords and lyrics
      - [chord_chart]          # Only chords
      - [lyrics]               # Only lyrics
```

### Customizing Display

In `~/.config/battlestations/settings.yaml`:

```yaml
view:
  insets: 
    top: 3      # Lines from top
    bottom: 2   # Lines from bottom
    left: 6     # Columns from left
    right: 2    # Columns from right
  ascii_borders: false  # Use Unicode borders
  theme: theme.yaml     # Optional theme file
```

---

## Troubleshooting Navigation

### "Keys don't work"
- Make sure the terminal window is focused
- Try `Ctrl+C` to force quit and restart
- Check that terminal supports the keys (some older terminals don't)

### "Can't see all content"
- Expand the card with `Enter`
- Increase terminal window size
- Reduce margins in settings
- Use `Page Up`/`Page Down` to scroll

### "Scrolling doesn't work as expected"
- Collapse card first with `Enter`, then expand again
- Try using `Page Up`/`Page Down` instead of `h`/`l`
- Reset terminal and restart app

### "Views are missing or strange"
- Make sure your song YAML has sections defined
- Check that section types are spelled correctly
- Some sections may be empty (hidden in that view)

---

## Keyboard Reference Card

```
SONG NAVIGATION         CONTENT NAVIGATION      CARD MANAGEMENT
j / ↓ = Next           h / ← = Prev section    Enter = Expand/Collapse
k / ↑ = Previous       l / → = Next section    Tab = Switch view
                       PgUp = Scroll up        Shift+Tab = Prev view
                       PgDn = Scroll down      

APP CONTROL
s = Settings
g = Generate (AI)
q or Esc = Quit
Ctrl+C = Force quit
```

Print this out and keep it handy!

---

## Next Steps

- **[Settings Guide](settings.md)** - Configure the app
- **[Song Format](../04-SONG-FORMAT/song-structure.md)** - Create your own songs
- **[Troubleshooting](troubleshooting.md)** - Fix common issues

**Happy navigating! 🎵**
