# MIDI Patch Mapping & AI Generator Design

**Purpose**: Enable users to select synth patches by name instead of raw program numbers, with AI-assisted patch map generation from device documentation.

**Status**: Design phase | Ready for Phase 1.5 implementation

**Timeline**: 6-8 hours (can run parallel to main MIDI phases)

---

## Overview

### The Problem
Currently, users configure MIDI with raw program numbers (0-127), which are meaningless:
```yaml
midi_automation:
  on_enter:
    - device: rd700
      program: 10  # What program is this? No idea
```

### The Solution
1. **Patch Maps** - Device configuration includes a map of program numbers to human-readable patch names
2. **UI Menu Selection** - Users select patches from a dropdown menu instead of entering numbers
3. **AI Generator** - Tool to automatically generate patch maps from device documentation (PDF manual, text file, URL)

### Result
```yaml
midi_automation:
  on_enter:
    - device: rd700
      patch: "Electric Piano 1"  # Clear, memorable, selectable
```

User sees menu:
```
Select Patch for RD-700:
  ├─ Acoustic Grand Piano
  ├─ Bright Acoustic Piano
  ├─ Electric Piano 1  ← SELECT
  ├─ Electric Piano 2
  ├─ Honky Tonk
  ...
```

---

## YAML Structure: Patch Maps

### Device Definition with Patch Map

```yaml
midi_setup:
  devices:
    - id: rd700
      name: "Roland RD-700"
      channel: 1
      enabled: true
      
      # NEW: Patch map section
      patches:
        # Bank 0 (default)
        - bank: 0
          program: 0
          name: "Acoustic Grand Piano"
          category: "Piano"
          
        - bank: 0
          program: 1
          name: "Bright Acoustic Piano"
          category: "Piano"
          
        - bank: 0
          program: 2
          name: "Electric Piano 1"
          category: "Electric Piano"
          
        - bank: 0
          program: 3
          name: "Electric Piano 2"
          category: "Electric Piano"
          
        # Bank 1
        - bank: 1
          program: 0
          name: "Mellow Acoustic Piano"
          category: "Piano"
        
        # etc...
```

### Shorthand Format
For devices with 128 programs in multiple banks, provide shorthand:

```yaml
devices:
  - id: rd700
    name: "Roland RD-700"
    channel: 1
    
    # NEW: Patch map file reference
    patch_map_file: "patch_maps/rd700_patches.yaml"
```

The `patch_maps/rd700_patches.yaml` file contains:
```yaml
patches:
  - bank: 0
    program: 0
    name: "Acoustic Grand Piano"
    category: "Piano"
  
  - bank: 0
    program: 1
    name: "Bright Acoustic Piano"
    category: "Piano"
  
  # ... all 128+ patches ...
```

### Minimal Format
If no patch map provided, default to program numbers:
```yaml
devices:
  - id: synth_1
    name: "Generic Synth"
    channel: 1
    enabled: true
    # No patch_map → shows "Program 0", "Program 1", etc.
```

---

## Rust Domain Structures

### New Types

```rust
// In src/domain.rs

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MidiPatch {
    pub bank: u8,
    pub program: u8,
    pub name: String,
    pub category: Option<String>,
    pub description: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PatchMap {
    pub device_id: String,
    pub patches: Vec<MidiPatch>,
    pub categories: Vec<String>,
}

// Extended MidiDevice
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MidiDevice {
    pub id: String,
    pub name: String,
    pub channel: u8,
    pub enabled: bool,
    pub programs: Option<Vec<MidiProgram>>,  // Renamed from 'patches'
    pub patch_map_file: Option<PathBuf>,
    pub patch_map: Option<PatchMap>,
}

impl MidiDevice {
    /// Get patch by name
    pub fn get_patch_by_name(&self, name: &str) -> Option<&MidiPatch> {
        self.patch_map.as_ref()?
            .patches
            .iter()
            .find(|p| p.name == name)
    }
    
    /// Get patch by program number
    pub fn get_patch_by_program(&self, program: u8) -> Option<&MidiPatch> {
        self.patch_map.as_ref()?
            .patches
            .iter()
            .find(|p| p.program == program)
    }
    
    /// Get all patch names for UI menu
    pub fn patch_names(&self) -> Vec<String> {
        self.patch_map.as_ref()
            .map(|pm| pm.patches.iter().map(|p| p.name.clone()).collect())
            .unwrap_or_default()
    }
    
    /// Get all categories for filtering
    pub fn patch_categories(&self) -> Vec<String> {
        self.patch_map.as_ref()
            .map(|pm| pm.categories.clone())
            .unwrap_or_default()
    }
}
```

### YAML Parsing Updates

In `src/config.rs`:
```rust
impl From<RawMidiDevice> for MidiDevice {
    fn from(raw: RawMidiDevice) -> Self {
        let mut device = MidiDevice {
            id: raw.id,
            name: raw.name,
            channel: raw.channel,
            enabled: raw.enabled,
            programs: raw.programs,
            patch_map_file: raw.patch_map_file.clone(),
            patch_map: None,
        };
        
        // Load patch map if file specified
        if let Some(path) = &device.patch_map_file {
            device.patch_map = load_patch_map(path).ok();
        }
        
        device
    }
}

fn load_patch_map(path: &Path) -> Result<PatchMap> {
    let content = std::fs::read_to_string(path)?;
    let patch_map: PatchMap = serde_yaml::from_str(&content)?;
    Ok(patch_map)
}
```

---

## AI Patch Map Generator Tool

### Overview
A standalone CLI tool that ingests device documentation and generates patch maps automatically.

### Design

```bash
# CLI Usage
battlestations-patch-generator \
  --device "Roland RD-700" \
  --manual "path/to/rd700_manual.pdf" \
  --output "patch_maps/rd700_patches.yaml"

# Or from URL
battlestations-patch-generator \
  --device "Roland RD-700" \
  --url "https://roland.com/manuals/rd700_en.pdf" \
  --output "patch_maps/rd700_patches.yaml"

# Or from text file
battlestations-patch-generator \
  --device "Roland RD-700" \
  --text "path/to/rd700_patches.txt" \
  --output "patch_maps/rd700_patches.yaml"
```

### How It Works

```
Input: Device documentation
  ↓
Step 1: Extract text
  - PDF extraction
  - Text file parsing
  - URL fetch → extract
  ↓
Step 2: Analyze with Claude
  - Identify patch sections
  - Extract program numbers
  - Extract patch names
  - Identify categories
  - Infer descriptions
  ↓
Step 3: Generate YAML
  - Structure as PatchMap
  - Validate completeness
  - Generate output file
  ↓
Output: patch_maps/rd700_patches.yaml
```

### Implementation

New binary: `battlestations-patch-generator`

```rust
// In src/bin/patch_generator.rs

use anthropic::Client as AnthropicClient;
use clap::Parser;

#[derive(Parser)]
struct Args {
    #[arg(long)]
    device: String,
    
    #[arg(long)]
    manual: Option<PathBuf>,
    
    #[arg(long)]
    text: Option<PathBuf>,
    
    #[arg(long)]
    url: Option<String>,
    
    #[arg(long)]
    output: PathBuf,
}

async fn main() -> Result<()> {
    let args = Args::parse();
    
    // Extract text from input
    let documentation = match (&args.manual, &args.text, &args.url) {
        (Some(path), None, None) => extract_pdf(path)?,
        (None, Some(path), None) => std::fs::read_to_string(path)?,
        (None, None, Some(url)) => fetch_and_extract_pdf(url).await?,
        _ => return Err("Provide exactly one of --manual, --text, or --url".into()),
    };
    
    // Send to Claude AI
    let client = AnthropicClient::new();
    let patch_map = generate_patch_map(&client, &args.device, &documentation).await?;
    
    // Save output
    let yaml = serde_yaml::to_string(&patch_map)?;
    std::fs::write(&args.output, yaml)?;
    
    println!("✓ Generated patch map: {}", args.output.display());
    println!("  Found {} patches", patch_map.patches.len());
    println!("  Categories: {}", patch_map.categories.join(", "));
}

async fn generate_patch_map(
    client: &AnthropicClient,
    device: &str,
    documentation: &str,
) -> Result<PatchMap> {
    let prompt = format!(r#"
You are a MIDI patch expert. Extract all synth patches from this device documentation.

Device: {}

Documentation:
{}

Output a YAML structure with:
1. All patches found with their program numbers and banks
2. Patch names exactly as shown in manual
3. Categories/families (Piano, Electric Piano, Synth, Pad, Bass, etc.)
4. Brief descriptions if available

Format as valid YAML that can be parsed. Ensure:
- bank: 0-9 (most devices use 0-2)
- program: 0-127 (or higher if applicable)
- name: Exact patch name from manual
- category: Category from manual or inferred
- description: Optional brief description

Output only the YAML, no explanations.
"#, device, documentation);

    let message = client
        .messages()
        .create(CreateMessageRequest {
            model: "claude-3-5-sonnet-20241022".to_string(),
            max_tokens: 4096,
            messages: vec![MessageParam::User(UserMessageParam {
                content: vec![ContentBlockParam::Text(TextBlockParam {
                    text: prompt,
                })],
            })],
        })
        .await?;

    let response_text = match &message.content[0] {
        ContentBlock::Text(TextBlock { text, .. }) => text.clone(),
        _ => return Err("Unexpected response format".into()),
    };

    let patch_map: PatchMap = serde_yaml::from_str(&response_text)?;
    Ok(patch_map)
}
```

### Prompt Engineering

The Claude prompt is optimized to:
1. Extract patches accurately from device documentation
2. Handle different manual formats (Roland, Korg, Yamaha, etc.)
3. Infer categories when not explicitly stated
4. Output valid YAML immediately
5. Handle multibank devices (up to 16 banks)

### Error Handling

```rust
// Validation after AI generation
fn validate_patch_map(map: &PatchMap) -> Result<()> {
    // Check for duplicates
    let mut seen = std::collections::HashSet::new();
    for patch in &map.patches {
        let key = (patch.bank, patch.program);
        if !seen.insert(key) {
            return Err(format!("Duplicate patch: Bank {}, Program {}", 
                patch.bank, patch.program));
        }
    }
    
    // Warn about gaps
    let programs: Vec<_> = map.patches.iter()
        .map(|p| (p.bank, p.program))
        .collect();
    // Check for unexpected gaps...
    
    Ok(())
}
```

---

## UI Integration: Patch Selection Menu

### In Card View

When editing MIDI automation for a device, show patch menu instead of program number:

```
Automation On Enter: RD-700
┌────────────────────────────────────────────────────┐
│ Select Patch:                                      │
│ ┌──────────────────────────────────────────────┐  │
│ │ Electric Piano 1 (Program 2)         ✓       │  │
│ │ Electric Piano 2 (Program 3)                 │  │
│ │ Honky Tonk Piano                             │  │
│ │ Tine Electric Piano                          │  │
│ │ FM Electric Piano                            │  │
│ │ Percussive Electric Piano                    │  │
│ │ Harpsichord                                  │  │
│ │ Clavichord                                   │  │
│ └──────────────────────────────────────────────┘  │
│ Category Filter: [All ▼]                          │
│ Search: [________]                                │
└────────────────────────────────────────────────────┘
```

### Implementation in UI

New module: `src/patch_ui.rs`

```rust
pub struct PatchSelector {
    device_id: String,
    patches: Vec<MidiPatch>,
    selected_index: usize,
    category_filter: Option<String>,
    search_query: String,
}

impl PatchSelector {
    pub fn new(device: &MidiDevice) -> Self {
        let patches = device.patch_map
            .as_ref()
            .map(|pm| pm.patches.clone())
            .unwrap_or_default();
        
        Self {
            device_id: device.id.clone(),
            patches,
            selected_index: 0,
            category_filter: None,
            search_query: String::new(),
        }
    }
    
    pub fn filtered_patches(&self) -> Vec<&MidiPatch> {
        self.patches
            .iter()
            .filter(|p| {
                // Category filter
                if let Some(cat) = &self.category_filter {
                    if p.category.as_ref() != Some(cat) {
                        return false;
                    }
                }
                
                // Search filter
                if !self.search_query.is_empty() {
                    if !p.name.to_lowercase().contains(&self.search_query.to_lowercase()) {
                        return false;
                    }
                }
                
                true
            })
            .collect()
    }
    
    pub fn selected_patch(&self) -> Option<&MidiPatch> {
        self.filtered_patches().get(self.selected_index).copied()
    }
    
    pub fn render(&self, frame: &mut Frame, area: Rect) {
        // Render patch list with highlighting
        // Show category filter buttons
        // Show search box
    }
}
```

### Keyboard Controls in Patch Menu

```
├─ ↑/↓ or j/k: Navigate patches
├─ Type: Search patches
├─ Tab: Cycle category filter
├─ Enter: Select patch
├─ Esc: Cancel
└─ Ctrl+F: Toggle full list / favorites
```

---

## YAML Configuration Examples

### Example 1: RD-700 with Patch Map

```yaml
songs:
  - id: hangingaround
    title: Hanging Around
    
    midi_setup:
      devices:
        - id: rd700
          name: "Roland RD-700"
          channel: 1
          enabled: true
          patch_map_file: "patch_maps/rd700_patches.yaml"
        
        - id: microkorg
          name: "Korg Microkorg"
          channel: 2
          enabled: true
          patch_map_file: "patch_maps/microkorg_patches.yaml"
      
      routing:
        primary_device: rd700
    
    arrangements:
      - id: keyboard
        pages:
          - id: page-1
            sections:
              - type: chord_chart
                title: "Main Riff"
                content: ["F C G F C G"]
                
                midi_automation:
                  on_enter:
                    # NEW: Use patch names instead of program numbers
                    - device: rd700
                      patch: "Electric Piano 1"  # Will look up program number
                    - device: microkorg
                      patch: "Synth Lead Bright"
                  
                  on_exit:
                    - device: rd700
                      patch: "Acoustic Grand Piano"
              
              - type: chord_chart
                title: "Verse 1"
                content: ["F  C  G"]
                
                midi_automation:
                  on_enter:
                    - device: rd700
                      patch: "Honky Tonk Piano"
                    - device: microkorg
                      patch: "Pad Warm"
```

### Example 2: Mixed Patch and Program Numbers

Devices without patch maps can still use program numbers:

```yaml
midi_setup:
  devices:
    - id: rd700
      name: "Roland RD-700"
      channel: 1
      patch_map_file: "patch_maps/rd700_patches.yaml"
    
    - id: other_synth
      name: "No Patch Map"
      channel: 3
      # No patch_map_file → use program numbers
  
  arrangements:
    - sections:
        - midi_automation:
            on_enter:
              - device: rd700
                patch: "Electric Piano 1"      # Uses patch map
              - device: other_synth
                program: 42                     # Fallback to program number
```

---

## Workflow: User Setup with AI Generator

### Step 1: Get Device Documentation
```bash
# User has RD-700 manual as PDF
ls ~/Downloads/RD-700_Manual.pdf
```

### Step 2: Generate Patch Map
```bash
$ battlestations-patch-generator \
  --device "Roland RD-700" \
  --manual ~/Downloads/RD-700_Manual.pdf \
  --output patch_maps/rd700_patches.yaml

Analyzing RD-700 manual... (sending to Claude AI)
Extracting patches from documentation...
✓ Generated patch map: patch_maps/rd700_patches.yaml
  Found 128 patches
  Categories: Piano, Electric Piano, Organ, Synth, Pad, Bass, Strings, Misc
```

### Step 3: Use in Song Configuration
Edit `Hangingaround.yaml`:
```yaml
midi_setup:
  devices:
    - id: rd700
      name: "Roland RD-700"
      channel: 1
      patch_map_file: "patch_maps/rd700_patches.yaml"
```

### Step 4: Select Patches in UI
When editing automation:
1. Press 'e' to edit automation
2. See patch menu instead of program number
3. Type to search: "Electric Piano 1"
4. Press Enter to select
5. YAML automatically updates with patch name

### Step 5: Verification
When you scroll to that section:
1. App looks up "Electric Piano 1" in patch map
2. Finds Bank 0, Program 2
3. Sends MIDI PC to Roland RD-700
4. UI shows: "Electric Piano 1" (not "Program 2")

---

## Implementation Strategy

### Phase 1.5: Patch Mapping (New)
**Timeline**: 6-8 hours | **Parallelizable with Phase 2+**

#### Task 1.5.1: Domain Structures (1-2 hours)
- Create MidiPatch and PatchMap types in src/domain.rs
- Add patch_map to MidiDevice
- Implement helper methods (get_by_name, get_by_program, etc.)
- Tests: 3 test cases

#### Task 1.5.2: YAML Parsing (1-2 hours)
- Update config.rs to parse patch_map_file references
- Load patch map files from disk
- Validate patch maps (no duplicates, valid ranges)
- Tests: 4 test cases

#### Task 1.5.3: Patch UI Module (2-3 hours)
- Create src/patch_ui.rs with PatchSelector
- Implement filtering (category, search)
- Render patch menu in expanded card
- Keyboard navigation (up/down, search, enter)
- Tests: 5 test cases

#### Task 1.5.4: UI Integration (1 hour)
- Update src/ui.rs to show patch menu when editing automation
- Replace program number input with patch selector
- Display selected patch name in UI
- Tests: 3 test cases

### Phase 1.5.5: Patch Generator Tool (New Tool)
**Timeline**: 3-4 hours | **Can be separate binary**

#### Task P.1: CLI and PDF Extraction (1 hour)
- Create battlestations-patch-generator binary
- Add clap CLI argument parsing
- Implement PDF extraction using pdfium/pdf-extract crate
- Handle text files directly
- Tests: 2 test cases

#### Task P.2: Web Fetching (1 hour)
- Add URL fetch capability
- Detect PDF vs web pages
- Extract text from both
- Tests: 2 test cases

#### Task P.3: Claude AI Integration (1-2 hours)
- Set up Anthropic client (already used in main app)
- Design prompt for patch extraction
- Parse YAML response
- Validate results
- Tests: 3 test cases

### Phase 1.5.6: Example Patch Maps (1-2 hours)
- Generate patch maps for:
  - Roland RD-700 (using real manual)
  - Korg Microkorg (using real manual)
  - FM-1 Baudgirl (using real manual)
  - FM-1 Fellucca (using real manual)
- Include in repository for reference
- Tests: Integration tests with real maps

---

## Testing Strategy

### Unit Tests (20+ test cases)
- Patch lookup by name
- Patch lookup by program
- Duplicate detection
- Category filtering
- Search filtering
- YAML parsing
- Patch map loading
- AI response parsing
- PDF extraction
- URL fetching

### Integration Tests
- Load song with patch maps
- Select patches via UI menu
- Verify MIDI PC messages send correctly
- End-to-end: AI generator → patch map → UI → MIDI

### Hardware Tests
- Load Hangingaround.yaml with patches
- Select "Electric Piano 1" via patch menu
- Verify Roland RD-700 receives correct PC
- Test all devices with patch maps

---

## Example Patch Map File

`patch_maps/rd700_patches.yaml`:

```yaml
patches:
  # Bank 0: Grand Pianos
  - bank: 0
    program: 0
    name: "Acoustic Grand Piano"
    category: "Piano"
    description: "Classic acoustic grand piano"
  
  - bank: 0
    program: 1
    name: "Bright Acoustic Piano"
    category: "Piano"
    description: "Bright, articulate acoustic piano"
  
  # Bank 0: Electric Pianos
  - bank: 0
    program: 2
    name: "Electric Piano 1"
    category: "Electric Piano"
    description: "Fender Rhodes-style electric piano"
  
  - bank: 0
    program: 3
    name: "Electric Piano 2"
    category: "Electric Piano"
    description: "Yamaha CP-style electric piano"
  
  - bank: 0
    program: 4
    name: "Honky Tonk Piano"
    category: "Piano"
    description: "Honky tonk style piano"
  
  - bank: 0
    program: 5
    name: "Tine Electric Piano"
    category: "Electric Piano"
    description: "Tine-based electric piano"
  
  - bank: 0
    program: 6
    name: "FM Electric Piano"
    category: "Electric Piano"
    description: "FM synthesized electric piano"
  
  - bank: 0
    program: 7
    name: "Harpsichord"
    category: "Plucked"
    description: "Harpsichord"
  
  - bank: 0
    program: 8
    name: "Clavichord"
    category: "Plucked"
    description: "Clavichord"
  
  # Bank 0: Organs
  - bank: 0
    program: 16
    name: "Drawbar Organ"
    category: "Organ"
    description: "Classic Hammond-style drawbar organ"
  
  - bank: 0
    program: 17
    name: "Percussive Organ"
    category: "Organ"
    description: "Organ with percussive attack"
  
  - bank: 0
    program: 18
    name: "Rock Organ"
    category: "Organ"
    description: "Rock and roll organ"
  
  # ... more patches for bank 0, then bank 1, 2, etc.
  
  - bank: 1
    program: 0
    name: "Mellow Acoustic Piano"
    category: "Piano"
    description: "Softer acoustic grand piano"
  
  # ... more user/expansion bank patches
```

---

## Advantages of This Approach

### For Users
✅ Select patches by name, not number  
✅ Automatic patch map generation from manual  
✅ Visible patch categories and descriptions  
✅ Search and filter patches  
✅ No manual data entry needed  

### For Developers
✅ Clean YAML structure  
✅ Reusable patch maps across songs  
✅ Easy to extend with more device maps  
✅ Validation built-in  
✅ Fallback to program numbers if needed  

### For AI Integration
✅ Leverages Claude's document understanding  
✅ Handles PDF, text, and web sources  
✅ Accurate patch extraction  
✅ Handles different device formats  
✅ Self-healing (can regenerate if needed)  

---

## Questions & Answers

### Q: What if the AI generator makes mistakes?
**A**: Users can manually edit the YAML file. Validation catches duplicates and invalid ranges. Can re-generate if needed.

### Q: What about devices with hundreds of patches?
**A**: Patch maps support arbitrary programs. Store in separate YAML files. UI still loads all patches and allows filtering/search.

### Q: Can users create custom patch maps?
**A**: Yes, patch maps are just YAML files. Users can edit directly or use the AI generator.

### Q: Does this require internet access?
**A**: Only the AI generator tool needs Anthropic API. The main app reads pre-generated patch maps from files.

### Q: What about patch categories?
**A**: AI extracts from manual or infers (Piano → "Piano", Synth Lead → "Synth", etc.). Can be edited in YAML.

### Q: Can I mix patches and program numbers?
**A**: Yes, devices without patch maps still use program numbers. No breaking changes.

### Q: How do I update patch maps?
**A**: Re-run generator with updated manual, or edit YAML directly. Version control keeps history.

---

## Success Criteria

### Functional
✅ Patch maps load from YAML files  
✅ Patch lookup by name works  
✅ MIDI PC sends correct program numbers  
✅ UI menu shows all patches with filtering  
✅ AI generator produces valid patch maps  
✅ Validation prevents duplicates  

### Code Quality
✅ Patch tests pass (20+ test cases)  
✅ Generator tests pass (10+ test cases)  
✅ No compiler warnings  
✅ Documentation complete  

### Hardware
✅ Patches select correctly on Roland RD-700  
✅ Patches work on all devices  
✅ UI menu updates YAML correctly  

### Performance
✅ Patch lookup is O(1) or O(n) with filtering  
✅ UI rendering responsive with 128+ patches  
✅ No performance regression  

---

## Future Enhancements

1. **Patch Favorites** - Pin favorite patches for quick access
2. **Patch Presets** - Save combinations (like "Jazz Mode" = Piano + Pad + Bass)
3. **Bank Switching** - Add MIDI CC for bank select
4. **Patch Descriptions** - Longer descriptions, playing hints
5. **Community Patch Maps** - Share patch maps in git repository
6. **Smart Patch Suggestions** - "For Blues, try these patches"
7. **Hardware Sync** - Read patches directly from device via MIDI SysEx
8. **Patch Recording** - Capture live patch changes as macro

---

## Deployment

### Files to Add
- `src/patch_ui.rs` - Patch selector UI component
- `src/bin/patch_generator.rs` - CLI tool for generating patch maps
- `patch_maps/rd700_patches.yaml` - Example patch maps
- `patch_maps/microkorg_patches.yaml`
- `patch_maps/baudgirl_patches.yaml`
- `patch_maps/fellucca_patches.yaml`

### Dependencies
- `anthropic` crate (already used)
- `pdf` or `pdfium-render` for PDF extraction
- `reqwest` for URL fetching (already used)

### Binary Size
- Main app: ~50 KB additional (patch UI + structures)
- Patch generator: ~8 MB (includes PDF lib + Claude client)
  - Can be distributed separately
  - Don't need to ship with main binary

### Documentation Updates
- User guide: "Using Patch Maps"
- Getting started: "Generating Patch Maps with AI"
- Example songs with patch maps
- Troubleshooting patch map issues

