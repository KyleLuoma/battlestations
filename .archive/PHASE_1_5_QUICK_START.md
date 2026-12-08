# Phase 1.5 Quick Start: Multi-Instrument Songs

**TL;DR**: You can now define one arrangement with multiple instruments instead of requiring separate arrangements for each instrument.

---

## 🎯 Your Use Case: "When You Were Young"

### Before (Phase 1)
You had to create 3 separate entries in your setlist:
```yaml
entries:
- song: when-you-were-young.yaml
  arrangement: guitar-intro
- song: when-you-were-young.yaml
  arrangement: synth-verse
- song: when-you-were-young.yaml
  arrangement: keyboard-chorus
```

### After (Phase 1.5)
One entry for the complete performance:
```yaml
entries:
- song: when-you-were-young-multi.yaml
  arrangement: lead-full
```

---

## 📝 How to Create a Multi-Instrument Song

### Step 1: Define Instruments

```yaml
arrangements:
  - id: lead-full
    role: Lead (Full Performance)
    
    instruments:
      - id: guitar
        name: "Guitar"
        color: "#FF8C00"           # Optional: hex color for visual markers
      
      - id: synth
        name: "microKorg Synth"
        color: "#00BFFF"
        midi_device: korg-microkorg  # Optional: MIDI device for PC/routing
      
      - id: keyboard
        name: "Roland RD-700"
        color: "#FF1493"
        midi_device: roland-rd700
```

**Key Points**:
- Color is optional (UI can use defaults)
- MIDI device is optional (supports acoustic instruments)
- Each instrument has an `id` you'll reference in sections

### Step 2: Mark Instruments in Sections

```yaml
pages:
  - id: intro
    sections:
      - type: chord_chart
        title: "Intro"
        instruments: ["guitar"]  # Only guitar plays here
        content:
          - "Em  Am"
  
  - id: verse
    sections:
      - type: lyrics
        title: "Verse"
        instruments: ["guitar", "synth"]  # Both play here
        content:
          - "You sit there in your heartache"
  
  - id: chorus
    sections:
      - type: lyrics
        title: "Chorus"
        instruments: ["keyboard"]  # Switch to keyboard
        content:
          - "If you ever were alone"
```

**Key Points**:
- Sections list which instrument IDs are active
- Empty list means "inherit from previous section"
- Multiple IDs means those instruments play together

---

## 🎮 Navigation During Performance

### Song List (Up/Down arrows)
- Up: Previous song
- Down: Next song
- Shows one entry per arrangement

### Within Song (Left/Right arrows)
- Left: Scroll up through sections
- Right: Scroll down through sections
- As you scroll:
  - Section title shows which instruments are active
  - Background color indicates primary instrument (Phase 3)
  - MIDI device prepares for changes (Phase 2)

### Visual Feedback
- Section title shows instrument names
- Color coding (when implemented in Phase 3) matches your handwritten notes

---

## 🛠️ Implementation Example

**File**: `examples/when-you-were-young-multi.yaml`

This is a complete, working example showing:
- 3 instruments (guitar, microKorg, Roland RD-700)
- 5 pages of content
- Realistic song structure with section transitions
- Color coding for each instrument
- MIDI device mapping

**To use it**:
1. Add to your set.yaml:
   ```yaml
   entries:
   - song: when-you-were-young-multi.yaml
     arrangement: lead-full
   ```
2. Run the app
3. Navigate to that song
4. Scroll through with left/right arrows
5. See instruments change as you navigate

---

## 💡 Design Principles

### Single Arrangement = Complete Performance
- One arrangement represents everything you play
- No need to switch entries between sections
- Smooth navigation during performance

### Color-Coded Sections (Like Your Handwritten Notes)
- Each instrument gets a color
- Sections are color-coded to show active instruments
- Visual parallel to your underlined lyric sheets

### Flexible Instrument List
- Some sections: solo (one instrument)
- Other sections: ensemble (multiple instruments)
- Transition smoothly as you scroll

### MIDI-Ready
- Each instrument optionally maps to a MIDI device
- Phase 2 will auto-send program changes
- Current instrument guides your keyboard input

---

## 🔄 Backward Compatibility

**Existing songs still work exactly as before**:
```yaml
arrangements:
  - id: keyboard
    role: "Keyboard"
    pages: [...]
    midi:
      device: roland-rd700
      # (no instruments field - uses legacy MIDI routing)
```

No migration needed. Old and new styles can coexist in the same project.

---

## 🎓 Key Concepts

### Instrument ID vs. Instrument Name
- **ID**: Unique identifier used in sections (`"guitar"`, `"microkorg"`)
- **Name**: Display name shown to user (`"Guitar"`, `"microKorg Synth"`)

### Instrument Color
- Hex color code for visual identification
- Example: `"#FF8C00"` (orange)
- Used in Phase 3 for section background coloring

### MIDI Device Mapping
- References device ID from `midi-devices.yaml`
- Example: `"korg-microkorg"` → looks up device config
- Used in Phase 2 for automatic program changes

### Section Instruments List
- Vector of instrument IDs
- Example: `["guitar", "microkorg"]` (both play in this section)
- Empty list inherits from previous section

---

## 📊 Comparison: When to Use Each Pattern

| Scenario | Approach | Example |
|----------|----------|---------|
| One person, one instrument per song | Use old arrangements | "Lead Guitar" vs. "Keyboard" |
| One person, multiple instruments per song | Use multi-instrument | "When You Were Young" (guitar → synth → keyboard) |
| Band: each member has their own setlist | Use old arrangements | Guitarist: "Chords", Bassist: "Tabs", Drummer: "Counts" |
| Band: shared setlist, different roles per song | Use old arrangements + multiple entries | Same song with "Guitar", "Bass", "Keys" arrangements |

---

## 🚀 What's Next?

### Phase 2: MIDI Integration (Coming Soon)
When you scroll through a multi-instrument song:
1. UI detects instrument change
2. Looks up instrument's MIDI device
3. Sends program changes to that device
4. Your synth/keyboard switches patches automatically

### Phase 3: Visual Enhancement (Coming Soon)
- Section backgrounds color-coded by active instrument
- Instrument indicator in status bar
- Color palette customization

### Phase 4-5: Advanced Features
- MIDI input routing (play the selected synth with your keyboard)
- Built-in arpeggiator
- Automation and more

---

## ✅ Verification

The example file loads and validates:
```bash
$ cargo test --no-default-features
...
test result: ok. 30 passed; 0 failed
```

All existing functionality preserved. Ready for Phase 2.

---

## 📖 More Information

- **MULTI_INSTRUMENT_DESIGN.md** - Full technical design
- **PHASE_1_5_COMPLETE.md** - Implementation details
- **examples/when-you-were-young-multi.yaml** - Working example
- **ARRANGEMENT_ARCHITECTURE.md** - Navigation philosophy

