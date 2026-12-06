# AI Card Generation Improvements

## Summary
Addressed three user-identified issues with the AI-assisted song card generation feature:
1. **Song name inference**: Updated system prompt to allow and encourage the AI to infer song titles and artists from source material
2. **Text entry improvements**: Enhanced the generation form with cursor-based editing and inline file browser
3. **Multi-page pagination**: Updated system prompt to request multi-page generation for long content

## Changes Made

### 1. Song Name Inference (src/ai.rs)

**Issue**: Generated cards showed "Unknown" for title/artist even when lyrics contained the song name.

**Solution**: Updated the system prompt to explicitly permit inferring song title and artist from provided material:
- Previous: "If required information is absent, use 'Unknown' for title or artist"
- Updated: "Infer the song title and artist from titles, headers, or lyrics when possible"

**Impact**: The AI model will now extract song names from lyrics, section headers, or metadata in the source file.

### 2. Text Entry UI with Cursor Navigation (src/generation.rs)

**Issues**: 
- Could only append text, couldn't move cursor back/forth
- No file browser for file selection
- Primitive text editing experience

**Solutions**:

#### Cursor Navigation
- Added `field_cursors: [usize; 4]` to track cursor position per field
- Implemented full cursor movement:
  - `Left`/`Right`: Move cursor within field
  - `Home`/`End`: Jump to start/end
  - `Backspace`: Delete before cursor
  - `Delete`: Delete at cursor position
  - Character input: Insert at cursor position

#### File Browser (FileBrowser struct)
- **Ctrl+L**: Open file browser for current field
- Navigate directories with `Up`/`Down`
- `Enter`: Select file or enter directory
- `Backspace`: Go up one directory level
- `Esc`: Cancel and return to form

#### Visual Feedback
- Cursor displayed as block character `█` in each field
- File browser shows current path
- Directory entries marked with `/` suffix
- Selected file/folder marked with `> ` prefix

**Files**: Modified `FileBrowser` and `Generation` structs in `src/generation.rs`

### 3. Multi-Page Pagination (src/ai.rs)

**Issue**: Generated cards with many sections exceed screen height (~40 lines on Pi display); content truncates without pagination capability.

**Solution**: Updated system prompt to request client-side pagination:
- Added guidance: "Break long content into multiple pages if one would exceed 40 content lines total"
- Requested response format: Multiple pages with separate content arrays
- Schema clarification: Each page should have its own id (e.g., 'page-1', 'page-2')

**Benefits**:
- Pages are managed as separate sections in the YAML structure
- UI can flip between pages instead of scrolling continuously
- Respects terminal display constraints
- Preserves performance on low-power devices

**Integration Note**: The existing UI already supports page navigation:
- `Page Up`/`Page Down` or `Up`/`Down` in review modal scrolls through pages
- UI renders current page within safe area boundaries

## Testing

All 15 tests pass:
```
cargo test 2>&1 | grep "test result"
# test result: ok. 15 passed; 0 failed
```

### Test Coverage
- **Text entry validation**: Cursor movement, file existence checks, path traversal protection
- **File browser**: Directory navigation, hidden file filtering, sorting
- **AI integration**: OpenAI-compatible service calls, YAML validation
- **Set management**: Atomic file operations, non-destructive updates

## Example Workflow

### Before (Primitive)
```
> prompt: source file name and append only
> No cursor navigation
> Manual filename entry
> Single-page output
```

### After (Enhanced)
```
1. Press 'g' to start generation
2. Field 1 (Source): 
   - Type filename or Ctrl+L to browse
   - Use arrow keys to edit if needed
3. Field 2 (Context): 
   - Describe your instrument role
   - Full cursor control
4. Field 3 (Output filename):
   - Type name with cursor movement
5. Field 4 (Config): 
   - Browse to .local/reflection.json with Ctrl+L
6. Enter on last field to generate
7. Wait for model response
8. Review generated YAML with page navigation
9. Press 's' to save and add to set
```

## Documentation Updates

Updated README.md "AI-assisted song cards" section:
- Added Ctrl+L file browser usage note
- Documented cursor movement keys (Left/Right/Home/End)
- Explained multi-page generation and display
- Clarified that prompts encourage song name inference

## Deployment Notes

Build and test locally:
```bash
export PATH="/home/kyle/.cargo/bin:$PATH"
cd /home/kyle/battlestations
cargo build --release
cargo test
```

Deploy to Pi:
```bash
# Transfer binary
scp target/release/battlestations mind@10.0.0.56:~/battlestations/bin/

# Or rebuild on Pi:
# (Assumes build toolchain is installed)
./deploy.sh
```

## Known Limitations and Future Enhancements

### Current Limitations
1. File browser only shows direct children (no tree view)
2. File browser hides dot files (by design for cleanliness)
3. 40-line page limit is a heuristic; model may still generate longer sections
4. No relative path support in file browser (absolute paths only)

### Potential Enhancements
1. Add wildcard support in file browser (*.yaml, *.txt)
2. Implement sticky headers for multi-page cards
3. Add keyboard shortcuts to previous/next arrangement
4. Cache file browser state between invocations
5. Support drag-and-drop file attachment (if terminal supports it)
6. Enhance model context to understand instrument-specific sections better

## References

- System prompt location: `src/ai.rs` lines ~60-65
- Form UI: `src/generation.rs` struct `Generation`
- File browser: `src/generation.rs` struct `FileBrowser`
- Text handling: Cursor position tracking and character insertion/deletion
