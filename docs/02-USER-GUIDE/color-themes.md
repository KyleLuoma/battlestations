# Color Themes & Customization

Customize how Battlestations displays songs with color themes. Create themes for different venues, lighting conditions, or personal preference.

## Quick Start

1. Create a file named `mytheme.yaml`
2. Add colors (see examples below)
3. Reference in song: `theme: mytheme.yaml`
4. Run: `battlestations examples/set.yaml`

---

## Theme Structure

### Basic Theme

```yaml
theme:
  name: "My Custom Theme"
  author: "Your Name"
  
  colors:
    section_header: "cyan"
    lyrics: "white"
    chords: "green"
  
  elements:
    instrument_colors:
      Keyboard: "blue"
      Synth: "magenta"
      Guitar: "yellow"
      Drums: "red"
```

### Full Example

```yaml
theme:
  name: "High Contrast"
  author: "Example Theme"
  version: "1.0"
  
  # Basic colors
  colors:
    background: "black"        # Terminal background
    foreground: "white"        # Default text color
    section_header: "cyan"     # Section titles (Verse, Chorus, etc.)
    lyrics: "white"            # Lyric text
    chords: "green"            # Chord notation
    empty: "gray"              # Empty space
    border: "white"            # Lines and borders
  
  # UI Elements
  elements:
    # Instrument colors (for multi-instrument display)
    instrument_colors:
      Keyboard: "blue"
      Synth: "magenta"
      Guitar: "yellow"
      Bass: "cyan"
      Drums: "red"
      Vocals: "white"
    
    # View indicators
    view_indicator: "white"
    
    # Navigation hints
    navigation_hint: "gray"
    
    # Settings menu
    menu_highlight: "green"
    menu_text: "white"
```

---

## Color Options

### Standard Colors

The following colors are supported on most terminals:

```
black        - Black
red          - Red
green        - Green
yellow       - Yellow
blue         - Blue
magenta      - Magenta / Purple
cyan         - Cyan / Light Blue
white        - White
gray         - Gray / Dark Gray
dark_gray    - Dark Gray
light_red    - Light Red / Bright Red
light_green  - Light Green / Bright Green
light_yellow - Light Yellow / Bright Yellow
light_blue   - Light Blue / Bright Blue
light_magenta - Light Magenta / Bright Magenta
light_cyan   - Light Cyan / Bright Cyan
```

### RGB Colors (256-Color Terminal)

For terminals that support 256 colors:

```yaml
# Using color codes (0-255)
section_header: 51  # Bright cyan
lyrics: 255         # Bright white
chords: 46          # Bright green
```

### Recommended Color Pairs

#### Light Terminal Background

```yaml
colors:
  background: "white"
  foreground: "black"
  section_header: "blue"
  lyrics: "black"
  chords: "green"
```

#### Dark Terminal Background

```yaml
colors:
  background: "black"
  foreground: "white"
  section_header: "cyan"
  lyrics: "white"
  chords: "green"
```

#### High Contrast (Performance)

```yaml
colors:
  background: "black"
  foreground: "white"
  section_header: "yellow"
  lyrics: "white"
  chords: "light_cyan"
```

#### Low Contrast (Calm Reading)

```yaml
colors:
  background: "black"
  foreground: "white"
  section_header: "gray"
  lyrics: "white"
  chords: "light_green"
```

---

## Instrument Coloring

### Single Instrument Display

```yaml
elements:
  instrument_colors:
    Keyboard: "blue"
```

When rendering sections:
- If instrument matches a configured color, text uses that color
- Section title still uses `section_header` color
- Lyrics show in instrument color

### Multi-Instrument Setup

```yaml
elements:
  instrument_colors:
    Keyboard: "blue"
    Synth: "magenta"
    Guitar: "yellow"
    Bass: "cyan"
    Drums: "red"
```

Sections with multiple instruments:
```
Verse 1              ← Section header (cyan)
Keyboard:            ← Instrument label (blue)
I've been waiting    ← Lyrics in blue
Synth:               ← Instrument label (magenta)
*synthesizer part*   ← Lyrics in magenta
```

### Color Legend

The header displays a legend of instrument colors:

```
Song Title | Artist | Page 1/3 | Keyboard(blue) Synth(magenta) Guitar(yellow)
```

This helps performers quickly identify which instrument plays which section.

---

## Theme Files

### Storing Themes

Organize themes in a folder:

```
project/
├─ examples/
│  └─ set.yaml
├─ songs/
│  └─ mysong.yaml
└─ themes/
   ├─ default.yaml
   ├─ performance.yaml
   ├─ studio.yaml
   └─ readable.yaml
```

### Referencing Themes

In a song file:

```yaml
title: "My Song"
theme: "themes/performance.yaml"
```

Or use relative paths:

```yaml
# From the directory where you run battlestations
theme: "./themes/my-theme.yaml"
theme: "themes/dark.yaml"
theme: "../shared-themes/bright.yaml"
```

---

## Built-in Themes

Battlestations includes default themes:

### Default Theme

```yaml
theme:
  name: "Default"
  
  colors:
    section_header: "cyan"
    lyrics: "white"
    chords: "green"
  
  elements:
    instrument_colors:
      Keyboard: "blue"
      Synth: "magenta"
      Guitar: "yellow"
      Bass: "cyan"
      Drums: "red"
```

### How to Override

1. Create `default.yaml` in your working directory
2. Place before examples/ in search path
3. Load custom default instead of built-in

---

## Example Themes

### Theme 1: Stage Performer (High Visibility)

For performing on stage with limited visibility:

```yaml
theme:
  name: "Stage Performer"
  author: "Example"
  
  colors:
    section_header: "light_yellow"  # Bright, easy to see
    lyrics: "white"
    chords: "light_cyan"            # Very visible
    empty: "black"
  
  elements:
    instrument_colors:
      Keyboard: "light_blue"
      Synth: "light_magenta"
      Guitar: "light_yellow"
      Bass: "light_cyan"
      Drums: "light_red"
```

### Theme 2: Studio Recording (Minimal Distraction)

For recording, minimize visual load:

```yaml
theme:
  name: "Studio Recording"
  author: "Example"
  
  colors:
    section_header: "gray"          # Subtle
    lyrics: "white"
    chords: "white"                 # Same as lyrics
    empty: "black"
  
  elements:
    instrument_colors:
      Keyboard: "white"
      Synth: "white"
      Guitar: "white"
```

### Theme 3: Readable Display (Low Vision)

For accessibility or reading from distance:

```yaml
theme:
  name: "Readable Display"
  author: "Example"
  
  colors:
    section_header: "light_yellow"
    lyrics: "white"
    chords: "light_green"
    empty: "black"
  
  elements:
    instrument_colors:
      Keyboard: "light_blue"
      Synth: "light_magenta"
      Guitar: "light_yellow"
```

### Theme 4: Dark Mode (Low Brightness)

For dark venues or night performance:

```yaml
theme:
  name: "Dark Mode"
  author: "Example"
  
  colors:
    section_header: "cyan"
    lyrics: "white"
    chords: "green"
    empty: "black"
  
  elements:
    instrument_colors:
      Keyboard: "blue"
      Synth: "magenta"
      Guitar: "yellow"
```

### Theme 5: Monochrome (Print-Friendly)

Single color for printing or B&W display:

```yaml
theme:
  name: "Monochrome"
  author: "Example"
  
  colors:
    section_header: "white"
    lyrics: "white"
    chords: "white"
    empty: "black"
  
  elements:
    instrument_colors:
      Keyboard: "white"
      Synth: "white"
      Guitar: "white"
```

---

## Testing Your Theme

### Visual Check

1. Create theme file
2. Add to song: `theme: mytheme.yaml`
3. Run: `battlestations examples/set.yaml`
4. Navigate through song
5. Check visibility and readability

### On Different Terminals

Test on:
- Terminal emulator (gnome-terminal, xterm)
- SSH session (might have fewer colors)
- Raspberry Pi (limited color support)

### Brightness Levels

Test in different lighting:
- Bright room (outdoor sunlight)
- Normal room lighting
- Dark room / on stage
- Very dark / no ambient light

---

## Advanced Theme Configuration

### Lyric Event Colors

`lyric_cues` event annotations use the section's `events` style independently
from lyric text. If omitted, annotations default to white.

```yaml
sections:
  lyric_cues:
    content:
      foreground: light_green
    events:
      foreground: white
```

This keeps event labels such as `[Em]` visually distinct when the lyric text
uses an instrument-specific color.

### Per-Section Theme Override

**Planned feature**: Override theme colors for specific sections

```yaml
title: "My Song"
theme: "themes/default.yaml"

sections:
  - name: "Solo"
    theme_override:
      colors:
        chords: "light_yellow"  # Brighter for solo section
```

### Theme Inheritance

**Planned feature**: Create themes that inherit from others

```yaml
theme:
  name: "My Custom"
  extends: "themes/default.yaml"
  
  colors:
    section_header: "yellow"  # Override just one color
```

---

## Troubleshooting Themes

### Colors Not Appearing

**Problem**: Text shows in wrong color or no color

**Solution**:
1. Verify terminal supports colors: `echo $TERM`
2. Force colors: `export TERM=xterm-256color`
3. Try a built-in color name instead of number
4. Check YAML syntax: colons, indentation

### Theme File Not Found

**Problem**: "Cannot load theme" error

**Solution**:
1. Check file path (absolute or relative to working directory)
2. Verify filename spelling (case-sensitive on Linux/Mac)
3. Ensure file exists: `ls -la themes/mytheme.yaml`
4. Try absolute path as test: `/home/user/themes/mytheme.yaml`

### Wrong Colors After SSH

**Problem**: Colors look wrong over SSH

**Solution**:
1. SSH uses different color support
2. Set terminal type: `export TERM=xterm-256color`
3. Try simpler color names (avoid numbers)
4. Test locally first to verify theme works

---

## Contributing Themes

Share your themes!

1. Create theme file
2. Test thoroughly
3. Add to `examples/themes/`
4. Submit pull request with:
   - Theme file
   - Description (use case)
   - Screenshot if possible

## Best Practices

1. **Test readability**: Ensure lyrics and chords are distinct
2. **Consider accessibility**: Sufficient contrast for visibility
3. **Document purpose**: Include `# Use case:` comment
4. **Provide alternatives**: Create multiple themes for different scenarios
5. **Version your theme**: Include version number in YAML

---

## See Also

- [Navigation Guide](./navigation.md) - How to use themes
- [Settings Guide](./settings.md) - Theme configuration
- [Song Format](../04-SONG-FORMAT/song-structure.md) - Applying themes to songs
- [Multi-Instrument Support](../05-FEATURES/multi-instrument.md) - Instrument coloring

---

**Last Updated**: 2024-12-07
