# Instrument Color Coding

Battlestations displays instrument-specific sections using text color coding, making it easy to track which instrument you're playing during a song with multiple instruments.

## How It Works

When a song has multiple instruments defined in an arrangement, each section can specify which instrument(s) are active. The content in that section will be displayed in the instrument's assigned color.

### Example Song Configuration

```yaml
arrangements:
  - id: multi-instrument
    role: Full Performance
    
    instruments:
      - id: guitar
        name: "Guitar"
        color: "#FF8C00"           # Orange
      
      - id: synth
        name: "Synth"
        color: "#00BFFF"           # Deep sky blue
      
      - id: keys
        name: "Keyboard"
        color: "#FF1493"           # Deep pink
    
    pages:
      - id: full-song
        sections:
          - type: lyric_cues
            title: "Verse 1"
            instruments: ["guitar"]  # This section in orange
            lines:
              - segments:
                  - events: []
                    lyrics: "Guitar lyrics here"
          
          - type: lyric_cues
            title: "Chorus"
            instruments: ["synth"]    # This section in deep sky blue
            lines:
              - segments:
                  - events: []
                    lyrics: "Synth lyrics here"
          
          - type: lyric_cues
            title: "Bridge"
            instruments: ["keys"]     # This section in deep pink
            lines:
              - segments:
                  - events: []
                    lyrics: "Keys lyrics here"
```

## Color Specification

Colors are specified in hex format: `#RRGGBB`

Common colors:
- `#FF8C00` - Orange (guitar)
- `#00BFFF` - Deep sky blue (synth)
- `#FF1493` - Deep pink (keys/pads)
- `#FFD700` - Gold (drums/rhythm)
- `#90EE90` - Light green (bass)
- `#DDA0DD` - Plum (violin/strings)

## Text Color vs Background

The app uses **text color** (foreground) for instrument coloring because:

1. **Terminal compatibility**: ASCII terminals have limited color support; text color is universally supported
2. **UTF-8 support**: Ratatui and modern terminals handle full RGB colors via ANSI 24-bit color codes
3. **Readability**: Text color provides good contrast while maintaining readability

## Visual Example

When you're performing "When You Were Young" with guitar, synth, and keys:

```
Intro
Em      Am                          ← Guitar text (orange)
Em      Am

Verse 1
You sit there in your heartache     ← Guitar text (orange)
Waiting on some beautiful boy...

Chorus
If you ever were alone               ← Synth text (deep sky blue)
Forget about it now...

Bridge
Oh, and what did you think          ← Keys text (deep pink)
I would say to that?
```

## Multiple Instruments in One Section

If a section uses multiple instruments, the first instrument's color is applied:

```yaml
- type: lyric_cues
  title: "Layered Section"
  instruments: ["guitar", "synth"]  # First instrument (guitar) color used
  lines:
    - segments:
        - events: []
          lyrics: "Both instruments playing"
```

If you need different colors for different phrases within a section, create separate sections:

```yaml
- type: lyric_cues
  title: "Guitar Solo"
  instruments: ["guitar"]
  lines:
    - segments:
        - events: []
          lyrics: "Solo phrase"

- type: lyric_cues
  title: "Synth Response"
  instruments: ["synth"]
  lines:
    - segments:
        - events: []
          lyrics: "Response phrase"
```

## Terminal Considerations

- **RGB Colors**: Modern terminals (VS Code, iTerm2, Windows Terminal, etc.) support 24-bit RGB colors
- **Legacy Terminals**: 256-color mode will use nearest available color
- **No Background**: The app uses text color only to avoid readability issues with limited terminal palettes

## Testing Colors

To verify your instrument colors display correctly:

1. Load a multi-instrument song in Battlestations
2. Navigate between sections with different instruments
3. Confirm each section displays in its assigned color
4. Test on your target terminal/platform

## Performance Impact

Color rendering has negligible performance impact:
- Colors are parsed once at startup
- Applied during line rendering
- No additional calculations or frame redraws needed
