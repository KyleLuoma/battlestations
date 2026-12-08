# MIDI Features Quick Reference

## Hardware Setup
```
Battlestations
  ↓ MIDI Out
MIDI Hub (1 in → 4 out)
  ├── Port 1: Roland RD-700 (Channel 1)
  ├── Port 2: Korg Microkorg (Channel 2)
  ├── Port 3: FM-1 Baudgirl (Channels 3-4)
  └── Port 4: FM-1 Fellucca (Channels 5-8)

FL Key Controller
  ↓ MIDI In
Battlestations (MIDI Through mode)
  ↓ Routed to active device
Synth
```

## Feature 1: MIDI Device Section in Song Cards

### What It Does
Displays which MIDI devices are configured and their status for the current song.

### YAML Config
```yaml
midi_setup:
  devices:
    - id: rd700
      name: "Roland RD-700"
      channel: 1
      enabled: true
    - id: baudgirl_notes
      name: "FM-1 Baudgirl (Notes)"
      channel: 3
      enabled: true
    - id: baudgirl_fx
      name: "FM-1 Baudgirl (FX)"
      channel: 4
      enabled: true
```

### What You'll See
```
🎹 MIDI Configuration
────────────────────────────────────────
Primary Device: Roland RD-700 (Channel 1)
MIDI Through: Enabled
Active Devices: RD700 ✓  Baudgirl FX ✓  Baudgirl Notes ✓
```

---

## Feature 2: Program Change Automation

### What It Does
Automatically sends program change messages to your synths when you navigate to different sections of the song.

### YAML Config
```yaml
arrangements:
  - id: keyboard
    pages:
      - id: page-1
        sections:
          - type: chord_chart
            title: Main Riff
            content: ["F C G F C G"]
            midi_automation:
              on_enter:
                - device: rd700
                  program: 0  # Program 0 on RD-700
                - device: baudgirl_notes
                  program: 5
              on_exit:
                - device: rd700
                  program: 10
                  
          - type: chord_chart
            title: Verse 1
            content: ["F  C  G"]
            midi_automation:
              on_enter:
                - device: rd700
                  program: 10  # Different program
```

### What Happens
1. You load song with MIDI setup
2. Expand card (Enter)
3. Scroll to "Verse 1" section (Right arrow)
4. Roland RD-700 automatically switches to program 10
5. Scroll to "Main Riff" (Left arrow)
6. Roland switches back to program 0

### Controllers (Optional)
You can also send CC messages:
```yaml
midi_automation:
  on_enter:
    - device: rd700
      program: 10
      controllers:
        - [7, 100]    # CC 7 (Volume) = 100
        - [1, 50]     # CC 1 (Modulation) = 50
```

---

## Feature 3: MIDI Through (Keyboard Routing)

### What It Does
Routes input from your FL Key controller directly to the active MIDI device for the current song.

### How It Works
1. Load "Hangingaround" song with RD-700 as primary device
2. MIDI Through sees "primary_device: rd700"
3. Any note you play on FL Key Controller gets sent to RD-700's channel
4. Load "Different Song" with Microkorg as primary
5. MIDI Through now routes to Microkorg instead

### YAML Config
```yaml
midi_setup:
  devices:
    - id: rd700
      name: "Roland RD-700"
      channel: 1
      enabled: true
      
  routing:
    primary_device: rd700
    thru_enabled: true
```

### UI Display
```
MIDI Through: [ON] → Roland RD-700 (Channel 1)
Input Source: FL Key Controller
```

### Keyboard Shortcut
- **Shift+M**: Toggle MIDI Through on/off

---

## Feature 4: Arpeggiator (Note Generation)

### What It Does
Generates automatic arpeggio patterns that play on your synth. Great for sections where you want a consistent rhythmic background.

### YAML Config
```yaml
midi_automation:
  on_enter:
    - device: rd700
      program: 20
      arpeggiator:
        enabled: true
        pattern: "up"       # up, down, up-down, random
        rate: "sixteenth"   # sixteenth, eighth, quarter, half, whole
        octaves: 2          # Play across 2 octaves
        gate: 75            # Note-on duration (1-100%)
        notes: [53, 60, 67] # F, C, G (MIDI note numbers)
```

### Patterns
- **up**: Play notes bottom to top, repeat
- **down**: Play notes top to bottom, repeat
- **up-down**: Play bottom-to-top then top-to-bottom
- **down-up**: Play top-to-bottom then bottom-to-top
- **random**: Shuffle notes randomly
- **alternate**: (Future feature)

### Rates
- **sixteenth**: 4 notes per beat (fastest)
- **eighth**: 2 notes per beat
- **quarter**: 1 note per beat
- **half**: 1 note per 2 beats
- **whole**: 1 note per 4 beats

### How It Works
1. Configure arpeggiator on "Solo" section
2. Set pattern to "up", rate to "sixteenth"
3. Notes: F C G (from chord chart)
4. Enter Solo section
5. Arpeggiator starts playing: F → C → G → F → C → G → ...
6. Leave Solo section
7. Arpeggiator stops

### Example
```yaml
- type: chord_chart
  title: Solo
  content: ["F C G"]
  midi_automation:
    on_enter:
      - device: rd700
        program: 20
      - device: baudgirl_notes
        program: 15
        arpeggiator:
          enabled: true
          pattern: "up"
          rate: "sixteenth"
          octaves: 2
          gate: 75
          notes: [53, 60, 67]  # F, C, G
    on_exit:
      - device: rd700
        program: 10
      - device: baudgirl_notes
        program: 5
```

---

## MIDI Note Numbers Reference

```
Octave 1          Octave 2          Octave 3
C=12              C=24              C=36
D=14              D=26              D=38
E=16              E=28              E=40
F=17              F=29              F=41
G=19              G=31              G=43
A=21              A=33              A=45
B=23              B=35              B=47

Common Chords (from Hangingaround):
F = 53  (Octave 3)
C = 60  (Octave 4)
G = 67  (Octave 4)
```

---

## Usage Scenarios

### Scenario 1: Performance with Multiple Synths
```yaml
Verse 1:
  - PC to RD-700: Piano program
  
Chorus:
  - PC to RD-700: Electric Piano
  - PC to Microkorg: Synth Lead
  
Solo:
  - PC to RD-700: Synth program
  - Arpeggiator on Baudgirl: Up pattern, sixteenth rate
  - MIDI Through: Playing notes on FL Key adds to texture
```

### Scenario 2: Hands-Free Performance
```
1. Load song
2. MIDI Through automatically routes FL Key to primary device
3. Scroll through song sections
4. Program changes happen automatically
5. Arpeggiator plays background patterns
6. All you do: scroll sections + play FL Key
```

### Scenario 3: Testing New Setup
```yaml
# Test all 4 device outputs
midi_setup:
  devices:
    - id: rd700
      channel: 1
    - id: microkorg
      channel: 2
    - id: baudgirl_notes
      channel: 3
    - id: baudgirl_fx
      channel: 4

# Send PC to each
midi_automation:
  on_enter:
    - device: rd700
      program: 0
    - device: microkorg
      program: 0
    - device: baudgirl_notes
      program: 0
    - device: baudgirl_fx
      program: 0
```

---

## Implementation Status

| Feature | Phase | Status | Timeline |
|---------|-------|--------|----------|
| MIDI Device Section | 1 | 🎯 Ready to build | Days 1-2 |
| Program Change Auto | 2 | 🎯 Ready to build | Days 2-3 |
| MIDI Through | 3 | 🎯 Ready to build | Days 3-4 |
| Arpeggiator | 4 | 🎯 Ready to build | Days 4-5 |
| Polish & Testing | 5 | 🎯 Ready to build | Day 5 |

---

## Keyboard Controls

| Control | Action |
|---------|--------|
| **Right Arrow** / **l** | Next section (triggers MIDI automation) |
| **Left Arrow** / **h** | Previous section (triggers MIDI automation) |
| **Shift+M** | Toggle MIDI Through on/off |
| **Tab** | Change view filter |
| **Enter** | Expand/collapse card |
| **q** | Quit |

---

## YAML Validation

The system will validate:
- ✅ MIDI channels are 0-15
- ✅ Program numbers are 0-127
- ✅ Device IDs are unique
- ✅ All device references exist
- ✅ Primary device exists
- ✅ Arpeggiator note numbers are valid MIDI notes

---

## Troubleshooting

### "No MIDI output connected"
- Plug in MIDI device
- Restart app

### "Program change didn't send"
- Check MIDI cable
- Verify device channel in YAML
- Check synth channel settings

### "MIDI Through not working"
- Verify FL Key connected
- Check "MIDI Through: ON" in display
- Verify input channel matches YAML

### "Arpeggiator playing wrong notes"
- Check note numbers (0-127 range)
- Verify octaves setting
- Test with different pattern

---

## Next Steps

1. **Review this reference** - Understand features
2. **Prepare Hangingaround.yaml** - Add MIDI sections
3. **Start Phase 1** - Build foundation
4. **Hardware testing** - Verify with RD-700, etc.

---

## Questions?

Refer to:
- **MIDI_FEATURE_DESIGN.md** - Detailed architecture
- **MIDI_IMPLEMENTATION_PLAN.md** - Task breakdown
- **Code examples above** - YAML structure

Ready to implement! 🎹

