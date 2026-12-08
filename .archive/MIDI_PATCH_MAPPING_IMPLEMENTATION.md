# MIDI Patch Mapping Implementation Plan

**Purpose**: Task-by-task implementation of patch mapping and AI generator  
**Timeline**: 6-8 hours for core features (parallelizable with main MIDI phases)  
**Phases**: 1.5 (Patch Mapping UI) + P (Patch Generator Tool)

---

## Phase 1.5: Patch Mapping UI (6-8 hours total)

### Task 1.5.1: Domain Structures (1-2 hours)

**Goal**: Create Rust types for patches and patch maps

**Files to Modify**: `src/domain.rs`

**Code Example**:
```rust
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

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MidiDevice {
    // ... existing fields ...
    pub patch_map_file: Option<PathBuf>,
    pub patch_map: Option<PatchMap>,
}

impl MidiDevice {
    pub fn get_patch_by_name(&self, name: &str) -> Option<(u8, u8)> {
        self.patch_map.as_ref()?
            .patches
            .iter()
            .find(|p| p.name == name)
            .map(|p| (p.bank, p.program))
    }
    
    pub fn get_patch_by_program(&self, program: u8) -> Option<&MidiPatch> {
        self.patch_map.as_ref()?
            .patches
            .iter()
            .find(|p| p.program == program)
    }
    
    pub fn patch_names(&self) -> Vec<String> {
        self.patch_map.as_ref()
            .map(|pm| pm.patches.iter().map(|p| p.name.clone()).collect())
            .unwrap_or_default()
    }
}
```

**Tests** (3):
1. Create MidiPatch and serialize/deserialize
2. PatchMap creation and validation
3. Device lookup methods work correctly

**Success Criteria**:
- ✅ Types compile
- ✅ All 3 tests pass
- ✅ Serialization works both ways

---

### Task 1.5.2: YAML Parsing & Loading (1-2 hours)

**Goal**: Parse patch maps from YAML files

**Files to Modify**: `src/config.rs`

**Code Example**:
```rust
fn load_patch_map(path: &Path) -> Result<PatchMap> {
    let content = std::fs::read_to_string(path)?;
    let mut patch_map: PatchMap = serde_yaml::from_str(&content)?;
    
    // Extract unique categories
    let categories: std::collections::HashSet<_> = patch_map.patches
        .iter()
        .filter_map(|p| p.category.clone())
        .collect();
    patch_map.categories = categories.into_iter().collect();
    patch_map.categories.sort();
    
    // Validate
    validate_patch_map(&patch_map)?;
    
    Ok(patch_map)
}

fn validate_patch_map(map: &PatchMap) -> Result<()> {
    let mut seen = std::collections::HashSet::new();
    for patch in &map.patches {
        let key = (patch.bank, patch.program);
        if !seen.insert(key) {
            return Err(anyhow!("Duplicate patch at bank {}, program {}", 
                patch.bank, patch.program));
        }
        if patch.bank > 15 || patch.program > 127 {
            return Err(anyhow!("Invalid patch numbers"));
        }
    }
    Ok(())
}
```

**Tests** (4):
1. Parse valid patch map YAML
2. Detect and reject duplicates
3. Category extraction works
4. Invalid program numbers rejected

**Success Criteria**:
- ✅ Patch maps load from files
- ✅ Validation prevents duplicates
- ✅ All 4 tests pass
- ✅ Categories automatically extracted

---

### Task 1.5.3: Patch UI Component (2-3 hours)

**Goal**: Create patch selector UI component with filtering

**Files to Add**: `src/patch_ui.rs`

**Code Outline**:
```rust
pub struct PatchSelector {
    device_id: String,
    patches: Vec<MidiPatch>,
    filtered: Vec<usize>,
    selected_index: usize,
    category_filter: Option<String>,
    search_query: String,
    categories: Vec<String>,
}

impl PatchSelector {
    pub fn new(device: &MidiDevice) -> Self {
        let patches = device.patch_map
            .as_ref()
            .map(|pm| pm.patches.clone())
            .unwrap_or_default();
        
        let categories = device.patch_map
            .as_ref()
            .map(|pm| pm.categories.clone())
            .unwrap_or_default();
        
        let mut selector = Self {
            device_id: device.id.clone(),
            patches,
            filtered: Vec::new(),
            selected_index: 0,
            category_filter: None,
            search_query: String::new(),
            categories,
        };
        
        selector.apply_filters();
        selector
    }
    
    fn apply_filters(&mut self) {
        self.filtered = (0..self.patches.len())
            .filter(|&i| {
                let p = &self.patches[i];
                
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
            .collect();
        
        // Reset selection if out of bounds
        if self.selected_index >= self.filtered.len() {
            self.selected_index = 0;
        }
    }
    
    pub fn selected_patch(&self) -> Option<&MidiPatch> {
        self.filtered.get(self.selected_index)
            .map(|&idx| &self.patches[idx])
    }
    
    pub fn handle_key(&mut self, key: KeyCode) -> Option<&MidiPatch> {
        match key {
            KeyCode::Up | KeyCode::Char('k') => {
                if self.selected_index > 0 {
                    self.selected_index -= 1;
                }
            }
            KeyCode::Down | KeyCode::Char('j') => {
                if self.selected_index < self.filtered.len().saturating_sub(1) {
                    self.selected_index += 1;
                }
            }
            KeyCode::Tab => {
                // Cycle category filter
                let next_idx = self.categories.iter().position(|c| {
                    Some(c) == self.category_filter.as_ref()
                }).unwrap_or(0);
                
                if next_idx + 1 >= self.categories.len() {
                    self.category_filter = None;
                } else {
                    self.category_filter = Some(self.categories[next_idx + 1].clone());
                }
                
                self.apply_filters();
            }
            KeyCode::Enter => {
                return self.selected_patch().map(|p| p);
            }
            _ => {}
        }
        None
    }
    
    pub fn render(&self, frame: &mut Frame, area: Rect) {
        // Render patch list with categories and search
        // Show selected patch highlighted
        // Show category filter buttons
    }
}
```

**Tests** (5):
1. Create selector with valid patches
2. Filter by category
3. Search by name
4. Navigation (up/down)
5. Tab cycles categories

**Success Criteria**:
- ✅ Patch selector compiles
- ✅ Filtering works correctly
- ✅ All 5 tests pass
- ✅ Keyboard navigation works

---

### Task 1.5.4: UI Integration (1 hour)

**Goal**: Integrate patch selector into card UI

**Files to Modify**: `src/ui.rs`

**Changes**:
- When editing MIDI automation, show patch menu instead of program input
- Display selected patch name in automation list
- Handle patch selection events
- Update session with selected patch name

**Code Outline**:
```rust
// In event handling
Event::Key(KeyEvent { code, .. }) if editing_automation => {
    if let Some(selected_patch) = patch_selector.handle_key(code) {
        automation.patch_name = Some(selected_patch.name.clone());
        editing_automation = false;
    }
}

// In rendering
if editing_automation {
    patch_selector.render(frame, patch_area);
} else {
    // Show selected patch name
    if let Some(patch_name) = &automation.patch_name {
        text.push_str(&format!("Patch: {}", patch_name));
    }
}
```

**Tests** (3):
1. Patch selector shows in edit mode
2. Selection updates session
3. Patch name displays correctly

**Success Criteria**:
- ✅ UI shows patch menu
- ✅ Selection updates YAML
- ✅ All tests pass
- ✅ No rendering issues

---

## Phase P: Patch Generator Tool (3-4 hours)

### Task P.1: CLI and PDF Extraction (1 hour)

**Goal**: Create CLI tool with argument parsing

**Files to Add**: `src/bin/patch_generator.rs`, update `Cargo.toml`

**Dependencies**:
```toml
[dependencies]
pdfium-render = "0.8"
clap = { version = "4", features = ["derive"] }
```

**Code Outline**:
```rust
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

fn extract_pdf_text(path: &Path) -> Result<String> {
    // Use pdfium-render to extract text from PDF
    // Handle multi-page documents
    // Return concatenated text
}

#[tokio::main]
async fn main() -> Result<()> {
    let args = Args::parse();
    
    let documentation = match (&args.manual, &args.text, &args.url) {
        (Some(path), None, None) => {
            println!("Extracting text from PDF...");
            extract_pdf_text(path)?
        }
        (None, Some(path), None) => {
            println!("Reading text file...");
            std::fs::read_to_string(path)?
        }
        (None, None, Some(url)) => {
            println!("Fetching and extracting from URL...");
            fetch_and_extract_pdf(url).await?
        }
        _ => {
            eprintln!("Error: Provide exactly one of --manual, --text, or --url");
            std::process::exit(1);
        }
    };
    
    println!("Sending to Claude AI for analysis...");
    // Continue to next task
}
```

**Tests** (2):
1. CLI parsing works
2. PDF extraction extracts text

**Success Criteria**:
- ✅ Binary compiles
- ✅ CLI arguments parse
- ✅ PDF extraction works

---

### Task P.2: Web Fetching (1 hour)

**Goal**: Fetch and extract PDFs from URLs

**Files**: Update `src/bin/patch_generator.rs`

**Dependencies**: Already have `reqwest`

**Code Outline**:
```rust
async fn fetch_and_extract_pdf(url: &str) -> Result<String> {
    let client = reqwest::Client::new();
    let response = client.get(url).send().await?;
    
    if !response.status().is_success() {
        return Err(anyhow!("HTTP error: {}", response.status()));
    }
    
    let content_type = response
        .headers()
        .get("content-type")
        .and_then(|ct| ct.to_str().ok())
        .unwrap_or("");
    
    if content_type.contains("pdf") {
        // Extract PDF
        let bytes = response.bytes().await?;
        let temp_file = tempfile::NamedTempFile::new()?;
        std::fs::write(temp_file.path(), bytes)?;
        extract_pdf_text(temp_file.path())
    } else {
        // Parse HTML if web page
        // For now, just return raw text
        response.text().await.map_err(|e| anyhow!(e))
    }
}
```

**Tests** (2):
1. HTTP fetch works (mock server)
2. PDF detection works

**Success Criteria**:
- ✅ URL fetching works
- ✅ PDF vs HTML handling works

---

### Task P.3: Claude AI Integration (1-2 hours)

**Goal**: Send documentation to Claude and parse patch response

**Files**: Update `src/bin/patch_generator.rs`

**Code Outline**:
```rust
async fn generate_patch_map(
    device: &str,
    documentation: &str,
) -> Result<PatchMap> {
    let client = anthropic::Anthropic::new();
    
    let prompt = format!(r#"
You are a MIDI synthesis expert. Extract all synth patches from this device manual.

Device: {}

The manual contains patches with:
- Bank numbers (0-based)
- Program numbers (0-127)
- Patch names
- Categories/families

Extract ALL patches found and output ONLY valid YAML structure:

patches:
  - bank: 0
    program: 0
    name: "Patch Name Exactly As In Manual"
    category: "Category"
    description: "Optional description"

Ensure valid YAML. Use exact names from manual. Infer categories from manual groups.

Manual text:
---
{}
---

Output ONLY the YAML structure, nothing else.
"#, device, documentation);

    let response = client.messages()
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

    let response_text = match &response.content[0] {
        ContentBlock::Text(TextBlock { text, .. }) => text.clone(),
        _ => return Err(anyhow!("Unexpected response format")),
    };

    // Parse response as YAML
    let mut patch_map: PatchMap = serde_yaml::from_str(&response_text)?;
    
    // Extract categories
    let categories: std::collections::HashSet<_> = patch_map.patches
        .iter()
        .filter_map(|p| p.category.clone())
        .collect();
    patch_map.categories = categories.into_iter().collect();
    patch_map.categories.sort();
    
    patch_map.device_id = device.to_string();
    
    Ok(patch_map)
}
```

**Tests** (3):
1. Prompt formatting correct
2. YAML parsing works
3. Category extraction works

**Success Criteria**:
- ✅ Claude integration works
- ✅ Patch response parsing works
- ✅ Validation passes

---

## Example Patch Map Generation

### Input
```bash
$ battlestations-patch-generator \
  --device "Roland RD-700" \
  --manual ~/manuals/rd700.pdf \
  --output patch_maps/rd700_patches.yaml
```

### Output
```
Extracting text from PDF...
✓ Read 450 KB of documentation

Sending to Claude AI for analysis...
✓ Claude analyzed device

Validating patch map...
✓ 128 patches found
✓ 8 categories identified
✓ No duplicates

Generated patch map: patch_maps/rd700_patches.yaml
  - 128 patches
  - Categories: Electric Piano, Organ, Synth, Pad, Bass, Strings, Misc, User
  - Bank 0: 48 patches
  - Bank 1: 48 patches
  - Bank 2: 32 patches

✓ Ready to use in songs!
```

---

## Success Criteria

### Phase 1.5: Patch Mapping UI
✅ Domain structures compile  
✅ YAML parsing and validation work  
✅ Patch UI renders correctly  
✅ Filtering and search work  
✅ UI integration complete  
✅ All 15 tests pass  
✅ No performance regression  

### Phase P: Patch Generator
✅ CLI tool compiles  
✅ PDF extraction works  
✅ URL fetching works  
✅ Claude AI integration works  
✅ Generated patch maps are valid  
✅ All 7 tests pass  

### Combined
✅ Full workflow: Manual → Generator → UI → MIDI works end-to-end  
✅ All example patch maps generated successfully  
✅ Hardware verification: Patches select and send PC correctly  

---

## Testing Examples

### Unit Test: Patch Lookup
```rust
#[test]
fn test_patch_lookup() {
    let patch_map = PatchMap {
        device_id: "test".to_string(),
        patches: vec![
            MidiPatch {
                bank: 0,
                program: 0,
                name: "Piano".to_string(),
                category: Some("Piano".to_string()),
                description: None,
            },
        ],
        categories: vec!["Piano".to_string()],
    };
    
    assert_eq!(patch_map.patches[0].name, "Piano");
}
```

### Integration Test: AI Generator
```rust
#[tokio::test]
async fn test_patch_generation() {
    let documentation = "... sample manual text ...".to_string();
    let patch_map = generate_patch_map("Test Device", &documentation)
        .await
        .expect("Failed to generate");
    
    assert!(!patch_map.patches.is_empty());
    assert!(!patch_map.categories.is_empty());
}
```

---

## Timeline

**Day 1**: Task 1.5.1 & 1.5.2 (3 hours)
→ Domain structures + YAML parsing working

**Day 1-2**: Task 1.5.3 & 1.5.4 (3-4 hours)
→ Patch UI integrated and tested

**Day 2-3**: Task P.1 & P.2 (2 hours)
→ CLI tool with PDF/URL support working

**Day 3**: Task P.3 (1-2 hours)
→ AI integration complete

**Result**: Full patch mapping pipeline ready, parallelizable with main MIDI phases

---

## Deployment Checklist

- [ ] Phase 1.5 all tasks complete
- [ ] Phase P.1-P.3 all tasks complete
- [ ] All 22 tests pass
- [ ] Example patch maps generated for all 4 synths
- [ ] Documentation updated
- [ ] Hangingaround.yaml updated with patch maps
- [ ] Binary compiles on Pi
- [ ] Hardware verification: All devices work with patches
- [ ] Performance verified: UI responsive with 128+ patches

