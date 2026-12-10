# Getting Started with Battlestations

Battlestations is a Rust TUI application for navigating song arrangements with optional MIDI integration. This guide will get you up and running in 5 minutes.

## Installation

### Prerequisites

- **Rust**: 1.70+ (get it from [rustup.rs](https://rustup.rs/))
- **Git**: For cloning the repository
- **Linux/macOS/Windows (WSL)**: Main development platforms

### Download and Build

```bash
# Clone the repository
git clone https://github.com/KyleLuoma/battlestations.git
cd battlestations

# Build the application
cargo build --release

# The binary is at: target/release/battlestations
```

### Try the Example

```bash
# Run with the example song set
cargo run -- examples/set.yaml

# Or run the built binary
./target/release/battlestations examples/set.yaml
```

## First Run

### Navigation Keys

| Key | Action |
|---|---|
| `j` or `↓` | Next song |
| `k` or `↑` | Previous song |
| `l` or `→` | Next page / scroll right |
| `h` or `←` | Previous page / scroll left |
| `Page Down` | Scroll page down |
| `Page Up` | Scroll page up |
| `Enter` | Expand/collapse song card |
| `Tab` | Switch view filter |
| `s` | Open settings |
| `g` | Generate new song card (AI) |
| `q` or `Esc` | Quit |

### Quick Tour

1. **Start the app**: `cargo run -- examples/set.yaml`
2. **Look around**: Use `j`/`k` to browse songs
3. **Expand a card**: Press `Enter` to see full content
4. **Navigate content**: Use `l`/`h` to scroll through sections
5. **Filter sections**: Press `Tab` to show/hide section types
6. **Close settings**: Press `s` to open, `Esc` to close
7. **Exit**: Press `q`

---

## Understanding Song Files

Battlestations uses YAML files to define songs. The basic structure is:

### Set File (examples/set.yaml)

```yaml
schema_version: 1
id: my-set
title: "My Song Set"

view:
  insets: { top: 3, bottom: 2, left: 6, right: 2 }  # Optional
  theme: theme.yaml  # Optional

entries:
  - song: songs/my-song.yaml
    arrangement: main
```

### Song File (songs/my-song.yaml)

```yaml
schema_version: 1
id: my-song
title: "Song Title"
artist: "Artist Name"

arrangements:
  - id: main
    role: Main
    pages:
      - id: page-1
        sections:
          - type: lyric_cues
            title: "Verse"
            lines:
              - segments:
                  - events: []
                    lyrics: "Lyric line 1"
              - segments:
                  - events: []
                    lyrics: "Lyric line 2"
```

For more details, see [Song Structure](../04-SONG-FORMAT/song-structure.md).

---

## Key Concepts

### Songs and Arrangements

- A **song** contains the content (lyrics, chords, etc.)
- An **arrangement** is a specific arrangement or version of that song
- One song can have multiple arrangements (verse/chorus focus, alternate capo, etc.)

### Pages and Sections

- Each arrangement contains **pages**
- Each page contains **sections** (lyrics, chords, melody, effects, etc.)
- Sections help organize information by type

### Views

- Views are filters that show/hide section types
- Press `Tab` to cycle through available views
- Each view can be customized to show specific information

---

## Basic Workflow

### 1. Create a Song File

```bash
# Create a new song
cat > songs/my-song.yaml << 'EOF'
schema_version: 1
id: my-song
title: "My Song"
artist: "Me"

arrangements:
  - id: main
    role: Main
    pages:
      - id: page-1
        sections:
          - type: lyric_cues
            title: "Verse"
            lines:
              - segments:
                  - events:
                      - type: chord
                        value: C
                    lyrics: "Line "
                  - events:
                      - type: chord
                        value: F
                    lyrics: "1"
              - segments:
                  - events:
                      - type: chord
                        value: G
                    lyrics: "Line 2"
EOF
```

### 2. Add to Set File

```bash
# Edit examples/set.yaml and add:
entries:
  - song: songs/my-song.yaml
    arrangement: main
```

### 3. Run and Navigate

```bash
cargo run -- examples/set.yaml

# Use j/k to navigate to your song
# Press Enter to expand
# Use l/h to scroll
```

---

## Configuration Files

### Location

Battlestations stores config in your home directory:

```
~/.config/battlestations/
├── settings.yaml           # App settings
├── midi-devices.yaml       # MIDI device definitions
└── theme.yaml              # Theme customization
```

### Settings

Create `~/.config/battlestations/settings.yaml`:

```yaml
midi:
  auto_program_change_on_load: false  # Enable auto patch switching
```

### MIDI Devices (optional)

If using MIDI hardware, create `~/.config/battlestations/midi-devices.yaml`:

```yaml
schema_version: 1

devices:
  - id: my-synth
    name: "My Synthesizer"
    channel: 0
    patches:
      piano:
        name: "Piano"
        program: 0
      lead:
        name: "Lead"
        program: 25
```

For more details, see:
- [Settings Guide](../02-USER-GUIDE/settings.md)
- [MIDI Devices](../04-SONG-FORMAT/device-configuration.md)

---

## Common Tasks

### View Available Sections

```bash
# Press Tab to cycle through views
# Each view shows different section types
```

### Generate a Song Card with AI

```bash
# 1. Press 'g' in the app
# 2. Provide:
#    - Source file (lyrics, chords, notes)
#    - Your role (e.g., "keyboard player")
#    - New filename for the card
#    - Path to AI credentials
# 3. Review the generated card
# 4. Press 's' to save or Esc to cancel
```

For detailed instructions, see [AI Generation](../02-USER-GUIDE/ai-generation.md).

### Customize the UI

Create `examples/theme.yaml`:

```yaml
schema_version: 1

ui:
  background: black
  border: cyan
  header: white
  section_title: yellow

sections:
  lyric_cues:
    title: green
    content: green
    events:
      foreground: white
```

Then reference it in your set:

```yaml
view:
  theme: theme.yaml
```

For more options, see [Color Themes](../02-USER-GUIDE/color-themes.md).

---

## Troubleshooting

### "File not found" error

**Solution**: Make sure paths in the set file are relative to the set file location.

```yaml
# ✅ Correct (relative to set.yaml location)
entries:
  - song: songs/my-song.yaml

# ❌ Wrong (absolute or wrong relative path)
entries:
  - song: /home/user/songs/my-song.yaml
```

### App won't start

**Solution**: Check YAML syntax using an online YAML validator, or use:

```bash
# Validate your YAML
cargo run -- examples/set.yaml

# If it fails, check for missing colons, quotes, etc.
```

### UI looks wrong (too small or cut off)

**Solution**: Adjust terminal size or insets:

```yaml
view:
  insets: { top: 2, bottom: 1, left: 4, right: 2 }  # Smaller margins
```

For more troubleshooting, see [Troubleshooting Guide](../02-USER-GUIDE/troubleshooting.md).

---

## Next Steps

Now that you're running Battlestations, explore:

1. **[Navigation Guide](../02-USER-GUIDE/navigation.md)** - Master keyboard navigation
2. **[Song Format](../04-SONG-FORMAT/song-structure.md)** - Create and edit songs
3. **[Settings Guide](../02-USER-GUIDE/settings.md)** - Configure the app
4. **[Features Overview](../01-FEATURES.md)** - See what's available

---

## Development

If you want to contribute or modify Battlestations:

1. **[Architecture](../03-DEVELOPMENT/architecture.md)** - Understand the code
2. **[Development Setup](../03-DEVELOPMENT/setup.md)** - Set up your dev environment
3. **[Building](../03-DEVELOPMENT/building.md)** - Compile and test
4. **[Contributing](../03-DEVELOPMENT/contributing.md)** - Submit improvements

---

**Happy performing! 🎵**
