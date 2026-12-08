# Instrument Color Coding - Visual Test Guide

## Quick Test

To see the instrument color coding in action:

1. Run Battlestations with the example set:
   ```bash
   cargo run --no-default-features -- examples/set.yaml
   ```

2. Navigate to the "When You Were Young" song (press `d` for Next Song or select it with arrow keys)

3. Press `Tab` to open the song view

4. Use arrow keys to navigate through sections

## What You'll See

The song has three instruments with distinct colors:

- **Guitar** (Orange, `#FF8C00`)
  - Intro, Verse 1, Verse 2, Outro sections
  - Lyrics will appear in orange

- **microKorg Synth** (Deep Sky Blue, `#00BFFF`)
  - Verse 1 (shared with guitar), Pre-Chorus, Chorus sections
  - Lyrics will appear in deep sky blue

- **Roland RD-700** (Deep Pink, `#FF1493`)
  - Chorus, Bridge, Final Chorus sections
  - Lyrics will appear in deep pink

## Color Layout

```yaml
sections:
  - type: chord_chart
    title: "Intro"
    instruments: ["guitar"]                    # Orange
  
  - type: lyrics
    title: "Verse 1"
    instruments: ["guitar", "microkorg"]       # Orange (first instrument)
  
  - type: lyrics
    title: "Pre-Chorus"
    instruments: ["guitar", "microkorg"]       # Orange (first instrument)
  
  - type: lyrics
    title: "Chorus"
    instruments: ["rd700"]                     # Deep Pink
  
  - type: lyrics
    title: "Verse 2"
    instruments: ["guitar"]                    # Orange
  
  - type: lyrics
    title: "Bridge"
    instruments: ["rd700"]                     # Deep Pink
  
  - type: lyrics
    title: "Final Chorus"
    instruments: ["rd700"]                     # Deep Pink
  
  - type: lyrics
    title: "Outro"
    instruments: ["guitar"]                    # Orange
```

## Terminal Compatibility

The colors work best on:
- ✅ **Modern Terminals**: VS Code, iTerm2, Windows Terminal, Terminal.app
- ✅ **24-bit RGB Support**: Full RGB colors (#RRGGBB)
- ⚠️ **Legacy Terminals**: 256-color mode will use nearest available color
- ⚠️ **SSH Sessions**: May vary depending on remote terminal support

## Testing With Different Colors

To test with your own colors:

1. Edit `examples/when-you-were-young-multi.yaml`
2. Change the color hex codes in the instruments section
3. Rebuild and run
4. Navigate to that song to see your new colors

Example color palette:
```yaml
instruments:
  - id: guitar
    color: "#FFD700"      # Gold
  - id: microkorg
    color: "#90EE90"      # Light Green
  - id: rd700
    color: "#DDA0DD"      # Plum
```

## Terminal Color Test

Your terminal supports 24-bit RGB colors if you can see distinct colors in this example:

```
Text in Orange (#FF8C00)
Text in Deep Sky Blue (#00BFFF)
Text in Deep Pink (#FF1493)
Text in Gold (#FFD700)
Text in Light Green (#90EE90)
Text in Plum (#DDA0DD)
```

## Troubleshooting

### Colors not showing?
- Check if your terminal supports 24-bit color
- Try `echo $COLORTERM` - should output `truecolor` or `24bit`
- Some terminals require color support to be enabled in settings

### Colors look wrong?
- Different terminals may render colors slightly differently
- Try adjusting the hex color values
- Some terminals have color profiles that shift hues

### Need to disable colors?
Currently, there's no setting to disable colors. To work around:
- Use white (#FFFFFF) for all instruments
- Or set all instruments to the same color

## Performance

- Color rendering adds negligible overhead
- Colors are parsed once at startup
- No additional frame redraws needed
- Applies instantly during scrolling

## Accessibility

- Text color provides good contrast for readability
- Works with terminal themes (light/dark backgrounds)
- Color is supplemental information (section titles provide context)
- Instrument names are always visible in the arrangement info

