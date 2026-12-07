# Multi-Instrument Architecture Design

**Use Case**: Playing multiple instruments *within the same song*, with visual markers (colors) showing which instrument is active at different points.

**Example**: "When You Were Young" (The Killers)
- Start: Guitar
- Verse: microKorg synth
- Chorus: Roland RD-700 keyboard
- Bridge: Back to guitar

---

## 🎯 Requirements

1. **Visual Markers**: Color-code sections/lines to show active instrument
2. **Multiple Instruments Per Arrangement**: One arrangement for "Lead" that includes all instruments played
3. **Section-Level Instrument Tracking**: Mark which instrument(s) are active in each section
4. **Phase 2 MIDI Integration**: Send program changes when instrument changes within the same arrangement
5. **Flexible Representation**: Support color-coded underlining, backgrounds, or visual themes per instrument

---

## 🏗️ Proposed Architecture

### 1. Add Instrument Definition to Domain

```rust
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Instrument {
    pub id: String,              // "guitar", "microkorg", "rd700"
    pub name: String,            // "Guitar", "microKorg Synth", "Roland RD-700"
    pub color: Option<String>,   // Hex color: "#FF5733"
    pub midi_device: Option<String>,  // References device in midi-devices.yaml
}
```

### 2. Add Instruments to Section

```rust
pub struct Section {
    #[serde(rename = "type")]
    pub kind: SectionKind,
    pub title: String,
    pub content: Vec<String>,
    
    /// Instruments active in this section
    /// If empty, inherits from previous section
    /// If specified, overrides for this section onward
    #[serde(default)]
    pub instruments: Vec<String>,  // IDs: ["guitar", "microkorg"]
    
    /// Visual theme override for this section
    #[serde(default)]
    pub visual_theme: Option<String>,  // e.g., "guitar_theme", "synth_theme"
}
```

### 3. Add Instruments List to Arrangement

```rust
pub struct Arrangement {
    pub id: String,
    pub role: String,
    pub pages: Vec<Page>,
    
    /// All instruments played in this arrangement
    #[serde(default)]
    pub instruments: Vec<Instrument>,
    
    /// MIDI routing and device configuration
    #[serde(default)]
    pub midi: MidiRouting,
}
```

---

## 📋 YAML Configuration Example

### Song Definition with Multi-Instrument Arrangement

```yaml
schema_version: 1
id: when-you-were-young
title: When You Were Young
artist: The Killers
arrangements:
  - id: lead
    role: Lead (Multi-Instrument)
    
    # Define all instruments played in this arrangement
    instruments:
      - id: guitar
        name: "Guitar"
        color: "#FF8C00"           # Orange
        midi_device: null          # No MIDI device for guitar
      
      - id: microkorg
        name: "microKorg Synth"
        color: "#00BFFF"           # Deep sky blue
        midi_device: korg-microkorg
      
      - id: rd700
        name: "Roland RD-700"
        color: "#FF1493"           # Deep pink
        midi_device: roland-rd700
    
    pages:
      - id: page-1
        sections:
          - type: lyrics
            title: Intro
            instruments: ["guitar"]  # Active instrument(s)
            content:
              - "Mr. Brightside"
              - "Taking over you"
          
          - type: chord_chart
            title: Verse 1
            instruments: ["guitar", "microkorg"]  # Both play
            content:
              - "Dm"
              - "Bb"
              - "F"
          
          - type: lyrics
            title: Verse Lyrics
            instruments: ["guitar", "microkorg"]
            content:
              - "I got soul but I'm not a soldier"
              - "I got heart but I'm not a loser"
          
          - type: lyrics
            title: Chorus
            instruments: ["rd700"]  # Switch to RD700
            content:
              - "I know we're young still chasing that dream"
              - "But I know we'll be fine"
          
          - type: chord_chart
            title: Bridge
            instruments: ["guitar"]  # Back to guitar
            content:
              - "F"
              - "Bb"
              - "C"
```

---

## 🎨 Visual Rendering Approaches

### Approach 1: Color-Coded Background (Simple)
```
Current instrument: microKorg (Blue)

[Blue background section]
Verse 1 (microKorg + Guitar)
Dm  Bb  F
I got soul but I'm not a soldier
```

**Implementation**: 
- Section content rendered with background color matching active instrument
- Shows primary instrument or first in list

### Approach 2: Per-Line Highlighting (Advanced)
```
Current instrument: microKorg (Blue)

Verse 1 (microKorg + Guitar)
[Orange underline] I got soul but I'm not a soldier  [Guitar line]
[Blue underline]   I got heart but I'm not a loser   [microKorg line]
```

**Implementation**:
- Parse content lines
- Apply color based on content or alternating instruments
- More work but closer to handwritten notation

### Approach 3: Instrument Indicator (Minimal)
```
Current instrument: microKorg (Blue)

Verse 1 [Guitar + microKorg]
Dm  Bb  F
I got soul but I'm not a soldier
```

**Implementation**:
- Show instrument list in section title
- Color indicator dot next to title
- Simplest to implement

---

## 🔄 Implementation Path

### Phase 1.5: Add Multi-Instrument Support (Suggested)
Before Program Changes, add:
1. Instrument definition structure
2. Add instruments list to Arrangement
3. Add instruments list to Section
4. Update YAML parsing

**No UI changes yet** - just structure and parsing.

### Phase 2: Program Changes + Instrument Switching
1. Track current instrument as user scrolls/navigates
2. When instrument changes within arrangement:
   - Look up instrument's MIDI device
   - Send program change to that device
3. UI: Show current instrument in header
4. Visual: Color-code sections by instrument

### Phase 3: Visual Enhancements
1. Render sections with instrument colors
2. Per-line highlighting (if needed)
3. Instrument indicator widgets
4. Color theme system integration

---

## 💾 Data Model Changes Summary

### New Structures
```rust
pub struct Instrument {
    pub id: String,
    pub name: String,
    pub color: Option<String>,
    pub midi_device: Option<String>,
}
```

### Modified Structures
```rust
pub struct Arrangement {
    // ... existing fields ...
    pub instruments: Vec<Instrument>,  // NEW
}

pub struct Section {
    // ... existing fields ...
    pub instruments: Vec<String>,      // NEW - instrument IDs
}
```

### No Breaking Changes
- Both new fields are `#[serde(default)]`
- Existing songs without instruments still work
- Backward compatible with current YAML

---

## 🎼 Real-World Example: Your "When You Were Young" Setup

### YAML Structure
```yaml
arrangements:
  - id: lead
    role: Lead Performance
    
    instruments:
      - id: guitar
        name: Guitar
        color: "#FF8C00"
        
      - id: microkorg
        name: microKorg
        color: "#00BFFF"
        midi_device: korg-microkorg
        
      - id: rd700
        name: Roland RD-700
        color: "#FF1493"
        midi_device: roland-rd700
    
    pages:
      - id: intro
        sections:
          - type: chord_chart
            title: "Intro"
            instruments: ["guitar"]
            content: ["Em", "Am", "Em", "Am"]
      
      - id: verse
        sections:
          - type: lyrics
            title: "Verse 1"
            instruments: ["guitar", "microkorg"]
            content:
              - "I got soul but I'm not a soldier"
              - "I got heart but I'm not a loser"
      
      - id: chorus
        sections:
          - type: lyrics
            title: "Chorus"
            instruments: ["rd700"]
            content:
              - "I know we're young, still chasing that dream"
              - "But I know we'll be fine"
```

### Navigation Flow
1. User loads song (one entry in set list)
2. User scrolls through pages with Up/Down + Left/Right
3. When entering Intro section:
   - UI shows: "Guitar (Active)"
   - If MIDI connected, nothing yet (Phase 1)
   
4. When entering Verse section:
   - UI shows: "Guitar + microKorg (Active)"
   - MIDI: Sends PC to microKorg for chosen patch
   
5. When entering Chorus section:
   - UI shows: "Roland RD-700 (Active)"
   - MIDI: Sends PC to RD-700 for chosen patch

---

## 🔄 MIDI Integration (Phase 2)

### Auto-Routing Per Instrument
When entering a section with instrument changes:

```rust
// New in Phase 2
match section.instruments.as_slice() {
    [] => {}  // No change
    instruments => {
        for instrument_id in instruments {
            // Find instrument definition
            let instr = arrangement.instruments
                .iter()
                .find(|i| i.id == instrument_id)?;
            
            // If has MIDI device, send program change
            if let Some(device_id) = &instr.midi_device {
                // Look up device and auto-patch
                let device = midi_service.get_device(device_id)?;
                // Send PC...
            }
        }
    }
}
```

### Benefits
- Automatic device switching when you scroll through song
- One arrangement represents complete performance
- No need to switch entries for instrument changes
- Synchronized MIDI with visual navigation

---

## 📊 Comparison: Old vs. New Design

| Aspect | Current (Arrangements) | New (Instruments) |
|--------|------------------------|-------------------|
| "When You Were Young" | 3 entries (Guitar, microKorg, RD700) | 1 entry with instruments |
| Switching Instruments | Up/Down arrows (between entries) | Left/Right scroll (within entry) |
| Visual Indication | Different entry name | Color-coded sections |
| MIDI Device | Arrangement-level routing | Per-instrument routing |
| Navigation During Performance | Switch entries frequently | Smooth scroll through song |
| Band Context | Each member navigates to their part | One person plays full song |

---

## 🎓 Backward Compatibility

### Existing Songs Still Work
```yaml
# Old format (still works)
arrangements:
  - id: keyboard
    role: "Keyboard"
    pages: [...]
    midi:
      device: roland-rd700
```

Treated as:
```
Implicit instruments:
  - id: keyboard
    name: Keyboard
    midi_device: roland-rd700
```

### New Format
```yaml
# New format
arrangements:
  - id: lead
    role: "Lead (Multi-Instrument)"
    
    instruments:
      - id: guitar
        name: Guitar
      - id: synth
        name: Synth
    
    pages: [...]
```

---

## 🚀 Implementation Roadmap

### Phase 1.5: Structures (1-2 hours)
- [ ] Add Instrument struct to domain
- [ ] Add instruments field to Arrangement
- [ ] Add instruments field to Section
- [ ] Update YAML parsing
- [ ] Add tests

### Phase 2: MIDI Integration (3-4 hours)
- [ ] Track current section instruments
- [ ] Look up instruments' MIDI devices
- [ ] Send program changes on instrument change
- [ ] Update UI to show current instrument

### Phase 3: Visual (2-3 hours)
- [ ] Render sections with instrument colors
- [ ] Add instrument indicator in header
- [ ] Color theme system integration
- [ ] Optional: per-line highlighting

---

## ✅ Benefits of This Approach

1. **Single Entry Per Song**: "When You Were Young" is one item in your setlist
2. **Smooth Navigation**: Scroll through the song, instrument switches automatically
3. **Visual Markers**: Color-coded sections match your handwritten notes
4. **MIDI Aware**: Automatic program changes as you navigate
5. **One Arrangement, Multiple Roles**: You play lead across all instruments
6. **Flexible**: Works for solo performances and band context
7. **Extensible**: Can add per-line or per-phrase instrument marking later

---

## 🎯 Your Use Case Covered

**"When You Were Young" - Your Performance**:

```
One Song Entry → One Arrangement (Lead/Full) → Multiple Instruments

Intro:     [Orange] Guitar
Verse:     [Orange/Blue] Guitar + microKorg
Chorus:    [Pink] Roland RD-700
Bridge:    [Orange] Guitar
```

No switching entries. Smooth scroll through the song, instruments and visual markers guide you.

---

## 📝 Questions for Design Validation

1. **Instrument Switching**: Should the first listed instrument be "primary" or should all listed instruments be equally active?
2. **Visual Preference**: Background color, underline, indicator dot, or combination?
3. **MIDI Priority**: When multiple instruments listed, which device gets the focus for program changes?
4. **Future Need**: Do you ever need per-line or per-phrase instrument marking within a section?
5. **Color Standard**: Should we define a standard color palette for common instruments?

---

## 🔮 Future Enhancements

1. **Instrument Presets**: Save color/device preferences for instruments globally
2. **Per-Line Marking**: Mark individual lyric lines with instruments
3. **Instrument Cross-Fade**: Visual transition when switching instruments
4. **Performance Notes**: Link specific patches/effects to instrument changes
5. **Band Synchronization**: Show other band members' instrument changes
6. **Audio Track Sync**: Trigger backing tracks based on instrument context

