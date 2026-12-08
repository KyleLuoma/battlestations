# Phase 3: Visual Enhancements & Manual Patch Selection

**Status**: Planning  
**Estimated Duration**: 3-4 hours  
**Estimated Start**: After Phase 2 completion  
**Complexity**: Medium  

---

## Overview

Phase 3 extends the visual feedback from Phase 2 and adds interactive patch/program selection directly in the TUI. Performers can now see the active device and patch in real-time, and manually switch patches during performance without leaving the main view.

---

## Features

### 1. Display Active MIDI Device in Header

**Current State**:
```
When You Were Young | G | 1:14-2:07
Verse | Em Am | d:lead-full a:lead
```

**After Phase 3**:
```
When You Were Young | G | 1:14-2:07
Verse | Em Am | [Roland RD-700: Strings] | d:lead-full a:lead
```

**Implementation**:
- Track current active device in session state
- Track current active patch name
- Display in song header between arrangement info and details
- Update when patch changes automatically
- Handle missing/unavailable devices gracefully

### 2. Manual Patch Selection Mode

**Purpose**: Allow performers to manually select patches during performance

**Activation**:
- Press dedicated key (e.g., `M` for MIDI, or `P` for Patch)
- Opens patch selection interface overlaying current view
- Maintains song view context in background

**Selection Methods**:

#### Method 1: Defined Patch Selection (Preferred)
- Display list of available patches for current device
- Navigate with arrow keys (↑/↓)
- Press Enter to select and send program change
- Shows patch name + program number

Example:
```
╔════════════════════════════════════════╗
║ Select Patch for: Roland RD-700        ║
╠════════════════════════════════════════╣
║ > Piano                      (PC: 0)   ║
║   Strings                    (PC: 2)   ║
║   Electric Piano             (PC: 4)   ║
║   Organ                      (PC: 19)  ║
║   Vibraphone                 (PC: 11)  ║
╠════════════════════════════════════════╣
║ Enter: Select | Esc: Cancel            ║
╚════════════════════════════════════════╝
```

#### Method 2: Numerical Input
- Fallback when no defined patches available
- Accept numeric input 0-127
- Show program number in real-time
- Validate range and send program change

Example:
```
╔════════════════════════════════════════╗
║ Enter Program Number                   ║
║ Device: Roland RD-700                  ║
╠════════════════════════════════════════╣
║ Program: 42                            ║
║ (Patch names not configured)           ║
╠════════════════════════════════════════╣
║ Enter: Send | Esc: Cancel              ║
╚════════════════════════════════════════╝
```

### 3. Real-Time Visual Feedback

**On Screen**:
- Active device name displayed prominently
- Current patch name shown next to device
- Color highlighting for active device (optional)
- Quick status indicator showing:
  - Device connection status (✓/✗)
  - Last program change timestamp
  - Number of patches available

**Example Status Bar**:
```
[✓ Roland RD-700] [Strings (PC: 2)] | Last PC: 0.2s ago
```

### 4. Keyboard Shortcuts

| Key | Action |
|---|---|
| `M` or `P` | Open manual patch selection |
| `↑ / ↓` | Navigate patch list |
| `Enter` | Select patch / Send program change |
| `Esc` | Cancel patch selection |
| `1-9` | Quick select patches 1-9 (optional) |

### 5. Settings Integration

Add settings options:
```yaml
performance:
  manual_patch_selection: true        # Enable patch selection mode
  quick_select_enabled: true          # Enable 1-9 quick select
  show_device_in_header: true         # Display device name
  show_patch_name: true               # Display patch name
  patch_feedback_timeout: 2000        # Show feedback for N ms
```

---

## Implementation Details

### Architecture

```
┌─────────────────────────────────────┐
│   Patch Selection Controller        │
│  - Manage selection state           │
│  - Handle input                     │
│  - Track last selection             │
└──────────────┬──────────────────────┘
               │
        ┌──────▼─────────────┐
        │  Device Cache      │
        │  - Available devs  │
        │  - Patches/PC#     │
        │  - Quick select    │
        └──────┬─────────────┘
               │
        ┌──────▼─────────────┐
        │  MIDI Output       │
        │  - Send PC         │
        │  - Track status    │
        └─────────────────────┘
```

### Data Model

```rust
// Track patch selection state
pub struct PatchSelectionState {
    // Is patch selection mode active?
    is_active: bool,
    
    // Current device being configured
    current_device: String,
    
    // Available patches for device
    available_patches: Vec<(String, u8)>, // (name, program_number)
    
    // Currently highlighted/selected
    selected_index: usize,
    
    // For numeric input mode
    numeric_input: String,
    use_numeric: bool,
}

// Track active device/patch globally
pub struct ActivePatch {
    device: String,
    patch_name: Option<String>,
    program_number: u8,
    last_changed: Instant,
}
```

### Input Handling

```rust
fn handle_patch_selection_input(
    key_event: KeyEvent,
    state: &mut PatchSelectionState,
    midi: &MidiOutputHelper,
) {
    match key_event.code {
        // Navigation
        KeyCode::Up => {
            if state.selected_index > 0 {
                state.selected_index -= 1;
            }
        }
        KeyCode::Down => {
            if state.selected_index < state.available_patches.len() - 1 {
                state.selected_index += 1;
            }
        }
        
        // Selection
        KeyCode::Enter => {
            let (patch_name, program_num) = state.available_patches[state.selected_index];
            midi.send_program_change(program_num);
            state.is_active = false;
        }
        
        // Cancel
        KeyCode::Esc => {
            state.is_active = false;
        }
        
        // Numeric input
        KeyCode::Char(c) if c.is_ascii_digit() && state.use_numeric => {
            state.numeric_input.push(c);
            // Validate range 0-127
            if let Ok(num) = state.numeric_input.parse::<u8>() {
                if num <= 127 {
                    // Valid
                }
            }
        }
        
        // Quick select (1-9)
        KeyCode::Char(c) if ('1'..='9').contains(&c) => {
            let index = (c as usize) - ('1' as usize);
            if index < state.available_patches.len() {
                let (_, program_num) = state.available_patches[index];
                midi.send_program_change(program_num);
                state.is_active = false;
            }
        }
        
        _ => {}
    }
}
```

### Rendering

```rust
fn render_patch_selection(
    f: &mut Frame,
    state: &PatchSelectionState,
    theme: &Theme,
) {
    // Create centered popup
    let popup_area = centered_rect(50, 50, f.size());
    
    // Build list
    let items: Vec<String> = state.available_patches
        .iter()
        .enumerate()
        .map(|(i, (name, pc))| {
            let prefix = if i == state.selected_index { ">" } else { " " };
            format!("{} {} (PC: {})", prefix, name, pc)
        })
        .collect();
    
    // Render list with highlight
    let list = List::new(items)
        .block(Block::default().borders(Borders::ALL).title("Select Patch"))
        .highlight_style(theme.accent_style);
    
    f.render_widget(list, popup_area);
}

fn render_device_header(
    f: &mut Frame,
    active_patch: &ActivePatch,
    theme: &Theme,
) {
    // Display: [Device Name: Patch Name (PC: #)]
    let device_line = format!(
        "[{}: {} (PC: {})]",
        active_patch.device,
        active_patch.patch_name.as_deref().unwrap_or("?"),
        active_patch.program_number
    );
    
    // Render in header with accent color
    let display = Span::styled(device_line, theme.accent_style);
}
```

### Session State Updates

```rust
// In session.rs
pub struct Session {
    // ... existing fields ...
    
    // NEW for Phase 3
    pub active_patch: ActivePatch,
    pub patch_selection_state: PatchSelectionState,
}

impl Session {
    pub fn update_active_patch(
        &mut self,
        device: String,
        program_num: u8,
    ) {
        // Look up patch name from config
        let patch_name = self.midi_service
            .get_patch_name(&device, program_num);
        
        self.active_patch = ActivePatch {
            device: device.clone(),
            patch_name,
            program_number: program_num,
            last_changed: Instant::now(),
        };
    }
    
    pub fn get_patches_for_device(&self, device: &str) -> Vec<(String, u8)> {
        self.midi_service
            .get_device_patches(device)
            .unwrap_or_default()
    }
}
```

---

## UI Changes

### Header (Always Visible)

**Before**:
```
Song Title | Key | Time  
Section | Chords | Details
```

**After**:
```
Song Title | Key | Time
Section | Chords | [Device: Patch] | Details
```

### Main View (New Optional Overlay)

When patch selection is active, show centered popup over current view.

### Status Line (New)

Show brief device/patch info in status bar (optional).

---

## Configuration Integration

### Reading Patches from Config

The app already loads device config from `config/midi-devices.yaml`:

```yaml
devices:
  - name: roland-rd700
    display_name: Roland RD-700
    patches:
      - name: Piano
        program_number: 0
      - name: Strings
        program_number: 2
      - name: Electric Piano
        program_number: 4
```

**Phase 3 Change**: Build quick-access patch list from this config for manual selection mode.

---

## Testing Strategy

### Unit Tests

- Patch selection state transitions
- Numeric input validation (0-127)
- Patch lookup from device config
- Keyboard input handling

### Integration Tests

- Full patch selection workflow
- Program change sending
- State updates after selection
- Fallback to numeric when no patches

### Manual Testing Checklist

- [ ] Press `M` to open patch selection
- [ ] Navigate patch list with arrow keys
- [ ] Select patch and confirm with Enter
- [ ] See program change sent to device
- [ ] Patch name updates in header
- [ ] Multiple devices work correctly
- [ ] Numeric input works for undefined patches
- [ ] Esc cancels selection
- [ ] Quick select (1-9) works
- [ ] No MIDI device: shows numeric only
- [ ] All 128 program numbers valid

---

## Keyboard Shortcuts Summary

| Key | Mode | Action |
|---|---|---|
| `M` | Normal | Open patch selection |
| `↑ / ↓` | Patch Select | Navigate patches |
| `↓` | Patch Select | Confirm selection |
| `Esc` | Patch Select | Cancel |
| `1-9` | Patch Select | Quick select patch |
| `0-9` | Numeric Input | Enter program number |

---

## Performance Considerations

- Patch list caching (pre-load from config at startup)
- No MIDI device lag (all operations in memory first)
- Quick-select optimization (1-9 mapping pre-calculated)
- Minimal render overhead (only when active)

---

## Edge Cases & Error Handling

### Device Not Found
- Show "Device not found"
- Fall back to numeric input
- Allow user to continue

### No Patches Configured
- Skip to numeric input mode immediately
- Show "Enter program number 0-127"
- Send numeric input directly

### Invalid Program Number
- Highlight input in red
- Show error message
- Block Enter key until valid

### MIDI Send Failure
- Show "Failed to send PC"
- Display error briefly
- Remain in selection mode
- Retry capability

---

## Future Enhancements (Phase 4+)

1. **Bank Selection**
   - Support Bank MSB/LSB changes
   - Full 128x128 patch matrix

2. **Patch Favoriting**
   - Pin frequently used patches
   - Shortcuts for favorites

3. **Patch History**
   - Track last N patches used
   - Quick access to previous

4. **Device Switching**
   - Quick switch between active devices
   - Multi-device management

5. **Patch Naming**
   - Edit patch names on the fly
   - Save custom names to config

---

## Deliverables

- [ ] Patch selection UI component
- [ ] Keyboard input handling
- [ ] Manual patch selection logic
- [ ] Device/patch display in header
- [ ] Settings integration
- [ ] Unit tests (patch selection)
- [ ] Integration tests
- [ ] User documentation
- [ ] Example workflows

---

## Success Criteria

✅ Manual patch selection works for all defined patches  
✅ Numeric input fallback works for undefined patches  
✅ Program changes sent correctly on selection  
✅ Header shows active device and patch name  
✅ No performance regression  
✅ All keyboard shortcuts responsive  
✅ Graceful degradation without MIDI device  
✅ All 31 tests still passing  

---

**Last Updated**: 2026-12-08  
**Author**: Phase 3 Planning  
**Ready for Implementation**: Yes
