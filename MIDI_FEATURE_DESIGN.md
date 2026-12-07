# MIDI Feature Design: Comprehensive Implementation Plan

## Overview
This document outlines a complete MIDI feature set for battlestations to support your hardware setup:
- Roland RD-700 (Channel 1)
- Korg Microkorg (Channel 2)
- FM-1 Baudgirl (Channels 3-4: notes and effects)
- FM-1 Fellucca (Channels 5-8: 4 voices)

Plus MIDI input from your FL Key controller for real-time control.

## Architecture Overview

```
Song Card (YAML)
├── midi_devices: [Device definitions with channels]
├── midi_routing: [Input routing config]
└── midi_automation: [Program changes on sections]
            ↓
Arrangement
├── Setup on load
├── Program changes on section entry
└── MIDI through on play
            ↓
MIDI Output Port
├── Outgoing messages to hardware
└── Synth state management
            ↓
MIDI Input (FL Key)
├── Note pass-through to active device
├── CC pass-through
└── Arpeggiator input
```

## 1. MIDI Device Section in Song Cards

### YAML Structure

```yaml
schema_version: 1
id: hangingaround
title: Hangingaround
artist: Counting Crows

midi_setup:
  devices:
    - id: rd700
      name: "Roland RD-700"
      channel: 1
      enabled: true
      
    - id: microkorg
      name: "Korg Microkorg"
      channel: 2
      enabled: false
      
    - id: baudgirl_notes
      name: "FM-1 Baudgirl (Notes)"
      channel: 3
      enabled: true
      
    - id: baudgirl_fx
      name: "FM-1 Baudgirl (FX)"
      channel: 4
      enabled: true
      
    - id: fellucca
      name: "FM-1 Fellucca"
      channel: 5
      enabled: false

arrangements:
  - id: keyboard
    role: Keyboard
    
    # Device setup on arrangement load
    device_setup:
      primary_device: rd700  # Active device for MIDI through
      
    # Automation on section entry
    sections:
      - id: main_riff
        # ... chord chart content ...
        midi_automation:
          on_enter:
            - device: rd700
              program: 0
            - device: baudgirl_notes
              program: 5
          on_exit: []
              
      - id: verse_1
        # ... content ...
        midi_automation:
          on_enter:
            - device: rd700
              program: 10
          on_exit: []
          
      - id: chorus
        # ... content ...
        midi_automation:
          on_enter:
            - device: rd700
              program: 20
          on_exit: []
```

### Rust Domain Structures

```rust
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct MidiSetup {
    pub devices: Vec<MidiDevice>,
    #[serde(default)]
    pub routing: MidiRouting,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct MidiDevice {
    pub id: String,
    pub name: String,
    pub channel: u8,  // 0-15 for MIDI channels
    pub enabled: bool,
    #[serde(default)]
    pub programs: Vec<MidiProgram>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct MidiProgram {
    pub number: u8,
    pub name: Option<String>,
    pub controllers: Vec<(u8, u8)>,  // [(controller, value), ...]
}

#[derive(Debug, Clone, Deserialize, Serialize, Default)]
pub struct MidiRouting {
    pub primary_device: Option<String>,  // Active device for MIDI through
    pub thru_enabled: bool,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct MidiAutomation {
    pub on_enter: Vec<MidiAction>,
    #[serde(default)]
    pub on_exit: Vec<MidiAction>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct MidiAction {
    pub device: String,  // Device ID
    pub program: u8,
    #[serde(default)]
    pub controllers: Vec<(u8, u8)>,  // Additional CC messages
}

// Extend existing Section struct
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Section {
    #[serde(rename = "type")]
    pub kind: SectionKind,
    pub title: String,
    pub content: Vec<String>,
    #[serde(default)]
    pub midi_automation: Option<MidiAutomation>,
}

// Extend Arrangement struct
#[derive(Debug, Deserialize)]
pub struct Arrangement {
    pub id: String,
    pub role: String,
    pub pages: Vec<Page>,
    #[serde(default)]
    pub actions: Vec<NeverAction>,
    #[serde(default)]
    pub midi_routing: Option<MidiRouting>,
    #[serde(default)]
    pub midi_automation: Option<MidiAutomation>,  // Page-level automation
}

// Extend Song struct
#[derive(Debug, Deserialize)]
pub struct Song {
    pub schema_version: u32,
    pub id: String,
    pub title: String,
    pub artist: String,
    pub arrangements: Vec<Arrangement>,
    #[serde(default)]
    pub midi_setup: Option<MidiSetup>,
}
```

## 2. MIDI Device and Control Section in UI

### Display in Song Card

When viewing a song with MIDI setup, show a new section:

```
┌─ Hangingaround | Keyboard | page-1 ───────────────────────────┐
│                                                                 │
│ MIDI Configuration                                              │
│ ─────────────────                                               │
│ Primary Device: Roland RD-700 (Channel 1) [PC: 0]               │
│ Routing: Enabled                                                │
│ Active Devices: RD700, Baudgirl Notes, Baudgirl FX              │
│                                                                 │
│ Main Riff                                                       │
│ F C G F C G                                                     │
│ ...                                                             │
└─────────────────────────────────────────────────────────────────┘
```

### Implementation

Create new `midi_ui.rs` module:
- Display MIDI device status
- Show active device and routing
- Display program number for current section
- Visual indicators for active devices

## 3. Program Change Automation

### On Section Entry

When navigating to a new section with `midi_automation` defined:

```rust
pub fn apply_section_automation(
    section: &Section,
    setup: &MidiSetup,
    output: &mut MidiOutput,
) {
    if let Some(automation) = &section.midi_automation {
        for action in &automation.on_enter {
            if let Some(device) = setup.devices.iter().find(|d| d.id == action.device) {
                // Send program change
                let msg = MidiOutputHelper::program_change(device.channel, action.program);
                output.send(&msg);
                
                // Send additional controllers
                for &(cc, value) in &action.controllers {
                    let msg = MidiOutputHelper::control_change(device.channel, cc, value);
                    output.send(&msg);
                }
            }
        }
    }
}
```

### Implementation Points

1. **In main.rs event loop**: After section scroll/change
2. **In session.rs**: Track current section, detect changes
3. **In ui.rs**: Display current program number for each device
4. **Cache**: Store MIDI state to avoid duplicate messages

## 4. MIDI Through Feature

### Design

Route MIDI input from FL Key controller to the active device:

```rust
pub struct MidiThrough {
    input_device: String,  // e.g., "FL Key Controller"
    output_device: String, // MIDI output port
    active_device: String, // Target device ID from song
    input_channel: u8,     // Channel from FL Key
    output_channel: u8,    // Target channel from setup
    enabled: bool,
}

impl MidiThrough {
    /// Route incoming MIDI message to active device
    pub fn route_message(
        &self,
        input_msg: MidiMessage,
        setup: &MidiSetup,
    ) -> Option<Vec<u8>> {
        if !self.enabled {
            return None;
        }
        
        // Find target device
        let device = setup.devices.iter()
            .find(|d| d.id == self.active_device)?;
        
        // Rewrite channel and forward
        match input_msg {
            MidiMessage::NoteOn { note, velocity } => {
                Some(MidiOutputHelper::note_on(device.channel, note, velocity))
            }
            MidiMessage::NoteOff { note } => {
                Some(MidiOutputHelper::note_off(device.channel, note))
            }
            MidiMessage::ControlChange { controller, value } => {
                Some(MidiOutputHelper::control_change(device.channel, controller, value))
            }
            _ => None,
        }
    }
    
    /// Set active device (called when switching songs)
    pub fn set_active_device(&mut self, setup: &MidiSetup) {
        if let Some(device_id) = &setup.routing.primary_device {
            if let Some(device) = setup.devices.iter().find(|d| d.id == device_id) {
                self.active_device = device_id.clone();
                self.output_channel = device.channel;
            }
        }
    }
}
```

### Implementation Points

1. **In main.rs**: Add MIDI through handler after MIDI input is received
2. **In session.rs**: Track active device, provide to MIDI layer
3. **In midi.rs**: Enhance MidiOutputHelper with note on/off methods
4. **New file: midi_through.rs**: Dedicated module for routing logic
5. **Config**: Add MIDI input/output port selection

### UI Indicators

```
┌─ Song | Keyboard | page-1 ───────────────────────────┐
│ MIDI Through: [ON] → Roland RD-700 (CH 1)             │
│ Input: FL Key Controller (CH 1)                       │
└──────────────────────────────────────────────────────┘
```

## 5. MIDI Generation: Arpeggiator

### Concept

Generate MIDI notes from a specified chord, rate, and pattern:

```yaml
midi_automation:
  on_enter:
    - device: rd700
      program: 0
      arpeggiator:
        enabled: true
        pattern: "up"  # up, down, up-down, random
        rate: "eighth"  # sixteenth, eighth, quarter, half
        octaves: 1
        gate: 80  # Percentage note-on time
        notes: "F C G"  # From chord chart
```

### Rust Structure

```rust
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Arpeggiator {
    pub enabled: bool,
    pub pattern: ArpPattern,
    pub rate: ArpRate,
    pub octaves: u8,
    pub gate: u8,  // 1-100
    pub notes: Vec<u8>,  // MIDI note numbers
    #[serde(default)]
    pub hold: bool,  // Sustain notes
}

#[derive(Debug, Clone, Copy, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum ArpPattern {
    Up,
    Down,
    UpDown,
    DownUp,
    Alternate,
    Random,
}

#[derive(Debug, Clone, Copy, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum ArpRate {
    Sixteenth,
    Eighth,
    Quarter,
    Half,
    Whole,
}

pub struct ArpeggiatorEngine {
    bpm: f32,
    is_running: bool,
    pattern: ArpPattern,
    rate: ArpRate,
    notes: Vec<u8>,
    octaves: u8,
    gate: u8,
    current_index: usize,
    note_sequence: Vec<u8>,  // Pre-calculated sequence
}

impl ArpeggiatorEngine {
    pub fn new(setup: &Arpeggiator, bpm: f32) -> Self {
        let note_sequence = Self::calculate_sequence(&setup.notes, setup.octaves, setup.pattern);
        Self {
            bpm,
            is_running: false,
            pattern: setup.pattern,
            rate: setup.rate,
            notes: setup.notes.clone(),
            octaves: setup.octaves,
            gate: setup.gate,
            current_index: 0,
            note_sequence,
        }
    }
    
    /// Generate MIDI messages for next tick
    pub fn tick(&mut self, output: &mut MidiOutput, channel: u8) -> Option<Vec<u8>> {
        if !self.is_running {
            return None;
        }
        
        // Calculate timing based on BPM and rate
        let ms_per_beat = 60000.0 / self.bpm;
        let rate_duration = match self.rate {
            ArpRate::Sixteenth => ms_per_beat / 4.0,
            ArpRate::Eighth => ms_per_beat / 2.0,
            ArpRate::Quarter => ms_per_beat,
            ArpRate::Half => ms_per_beat * 2.0,
            ArpRate::Whole => ms_per_beat * 4.0,
        };
        
        // Send note on
        let note = self.note_sequence[self.current_index % self.note_sequence.len()];
        let note_on = MidiOutputHelper::note_on(channel, note, 100);
        
        // Calculate note off timing based on gate
        let note_on_duration = (rate_duration * self.gate as f32) / 100.0;
        
        // Update index for next tick
        self.current_index = (self.current_index + 1) % self.note_sequence.len();
        
        Some(note_on)
    }
    
    fn calculate_sequence(notes: &[u8], octaves: u8, pattern: ArpPattern) -> Vec<u8> {
        let mut seq = Vec::new();
        for octave in 0..octaves {
            for &note in notes {
                seq.push(note + (octave * 12));
            }
        }
        
        match pattern {
            ArpPattern::Up => seq,
            ArpPattern::Down => {
                seq.reverse();
                seq
            }
            ArpPattern::UpDown => {
                let up = seq.clone();
                let mut down = seq.clone();
                down.reverse();
                down.pop();  // Remove duplicate middle note
                [up, down].concat()
            }
            ArpPattern::DownUp => {
                let mut down = seq.clone();
                down.reverse();
                let up = seq;
                up.pop();  // Remove duplicate middle note
                [down, up].concat()
            }
            ArpPattern::Alternate => seq,  // Implement later
            ArpPattern::Random => {
                use rand::seq::SliceRandom;
                seq.shuffle(&mut rand::thread_rng());
                seq
            }
        }
    }
    
    pub fn start(&mut self) {
        self.is_running = true;
        self.current_index = 0;
    }
    
    pub fn stop(&mut self) {
        self.is_running = false;
    }
}
```

## Implementation Roadmap

### Phase 1: Foundation
1. Update domain structures (Song, Arrangement, Section)
2. Add YAML parsing for `midi_setup`, `midi_automation`
3. Create `midi_ui.rs` for display
4. Add MIDI device list display in card view

### Phase 2: Automation
1. Implement program change sending on section entry
2. Add MIDI state tracking in session
3. Extend UI to show current program
4. Test with hardware setup

### Phase 3: MIDI Through
1. Create `midi_through.rs` module
2. Implement channel remapping
3. Add enable/disable toggle (default on)
4. UI indicator for routing status

### Phase 4: Arpeggiator
1. Create `arpeggiator.rs` module
2. Implement pattern generation
3. Add timing calculation based on BPM
4. Test with hardware
5. Create YAML configuration examples

### Phase 5: Extended Generators (Future)
1. Chord players (play full chord on single note)
2. Drum pattern generators
3. Stochastic generators
4. Step sequencers

## Example Song Configuration

```yaml
schema_version: 1
id: hangingaround
title: Hangingaround
artist: Counting Crows

midi_setup:
  devices:
    - id: rd700
      name: "Roland RD-700"
      channel: 1
      enabled: true
      programs:
        - number: 0
          name: "Piano Clean"
        - number: 10
          name: "Piano Bright"
        - number: 20
          name: "Electric Piano"
        
    - id: baudgirl_notes
      name: "FM-1 Baudgirl Notes"
      channel: 3
      enabled: true
      
    - id: baudgirl_fx
      name: "FM-1 Baudgirl FX"
      channel: 4
      enabled: true

arrangements:
  - id: keyboard
    role: Keyboard
    
    # Device setup on load
    midi_routing:
      primary_device: rd700
      thru_enabled: true
    
    pages:
      - id: page-1
        sections:
          - type: chord_chart
            title: Main Riff
            content: ["F C G F C G", "F C G F C", "G"]
            midi_automation:
              on_enter:
                - device: rd700
                  program: 0
                  
          - type: chord_chart
            title: Verse 1
            content: ["F             C             G", "She sat right down on the sofa"]
            midi_automation:
              on_enter:
                - device: rd700
                  program: 10
                - device: baudgirl_notes
                  program: 5
                  
          - type: chord_chart
            title: Chorus
            content: ["F        C               G"]
            midi_automation:
              on_enter:
                - device: rd700
                  program: 20
              on_exit:
                - device: rd700
                  program: 10
                  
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
                notes: [53, 60, 67]  # F, C, G MIDI notes
```

## Testing Strategy

### Unit Tests
- MIDI message parsing and generation
- Arpeggiator sequence calculation
- Channel remapping logic

### Integration Tests
- YAML loading with MIDI sections
- Section entry/exit automation
- MIDI through routing

### Hardware Tests
1. Connect to Roland RD-700, verify program changes
2. Send notes from FL Key, verify on hardware
3. Test arpeggiator with Baudgirl FM-1
4. Test multi-channel routing with Fellucca

## UI Mockups

### Song Card MIDI Section
```
┌─ Hangingaround | Keyboard | page-1 ───────────────────────────┐
│                                                                 │
│ 🎹 MIDI Configuration                                           │
│ ─────────────────────────────────────────────────────────────  │
│ ▶ Primary Device:  Roland RD-700 (CH 1)   [Program: 10]        │
│ ▶ MIDI Through:    ON (from FL Key)                            │
│ ▶ Active Devices:  RD700 ✓  Baudgirl FX ✓  Baudgirl Notes     │
│                                                                 │
│ Verse 1                                                        │
│ F             C             G                                   │
│ She sat right down on the sofa                                  │
│ ...                                                             │
└─────────────────────────────────────────────────────────────────┘
```

## Next Steps

1. **User Approval**: Review this design with your performance setup
2. **Domain Changes**: Implement YAML structures
3. **Phase 1**: Build MIDI device section in UI
4. **Phase 2**: Implement program change automation
5. **Phase 3**: Add MIDI through routing
6. **Testing**: Comprehensive hardware testing

Would you like me to proceed with Phase 1 implementation?

