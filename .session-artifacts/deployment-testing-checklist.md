# AI Card Generation Improvements: Deployment & Testing Checklist

## Pre-Deployment Verification

### Local Environment (WSL x86)
- [x] Code compiles without warnings or errors
- [x] All 15 unit tests pass
- [x] Cargo.lock updated with dependency changes
- [x] README updated with new features and usage instructions
- [x] System prompt updated for song name inference and multi-page generation
- [x] Cursor navigation implemented and functional
- [x] File browser UI implemented and integrated

### Build Artifacts
```bash
export PATH="/home/kyle/.cargo/bin:$PATH"
cd /home/kyle/battlestations

# Clean build
cargo clean
cargo build --release

# Expected output:
# - Compiles to target/release/battlestations (~12-15 MB)
# - No warnings or errors
# - Completes in ~40-50 seconds
```

## Deployment Steps

### Step 1: Transfer to Raspberry Pi

```bash
# Option A: Direct binary transfer (if already built)
scp target/release/battlestations mind@10.0.0.56:~/battlestations/bin/

# Option B: Transfer source and rebuild on Pi
tar --exclude=target --exclude=.git -czf battlestations.tar.gz .
scp battlestations.tar.gz mind@10.0.0.56:~/
ssh mind@10.0.0.56 'cd ~ && tar -xzf battlestations.tar.gz && cd battlestations && cargo build --release'
```

### Step 2: Verify Deployment

```bash
# SSH into Pi
ssh mind@10.0.0.56

# Test binary runs
~/battlestations/bin/battlestations examples/set.yaml &
sleep 2
ps aux | grep battlestations
# Should show running process

# Terminate
kill %1
```

## Feature Testing

### Feature 1: Song Name Inference

**Objective**: Verify the AI model infers song title/artist from source material

**Test Materials**:
- Use `external-assets/hangingaround-chords-lyrics.txt` (contains "Hangin' around" lyrics)
- Or create a simple test file with clear song name in header:
  ```
  Song: "My Test Song"
  Artist: Test Artist
  
  [Verse]
  Test lyrics here
  ```

**Test Steps**:
1. Run battlestations on Pi: `~/battlestations/bin/battlestations examples/set.yaml`
2. Press `g` to open generation form
3. Enter:
   - Source: `external-assets/hangingaround-chords-lyrics.txt`
   - Context: `keyboard player`
   - Card filename: `hangingaround-generated.yaml`
   - Config: `.local/reflection.json`
4. Press Enter on last field to generate
5. Wait for response (~20-90 seconds)
6. Review the generated YAML

**Expected Result**:
- Title field should contain "Hanging Around" or similar inferred name (not "Unknown")
- Artist field should contain an inferred artist (not "Unknown")
- If inference fails, model limitation noted in logs

**Failure Recovery**:
- If title/artist remain "Unknown", verify model capability with direct API test:
  ```bash
  curl -X POST https://beam.reflection.ai/v1/chat/completions \
    -H "Authorization: Bearer $API_KEY" \
    -H "Content-Type: application/json" \
    -d '{"model":"beam","messages":[{"role":"user","content":"What song is this from? Hanging around this town on the corner"}]}'
  ```

### Feature 2: Text Entry with Cursor Navigation

**Objective**: Verify cursor movement and file browser work correctly

**Test Steps - Cursor Navigation**:
1. Press `g` to open generation form
2. Focus on Source field (should be first)
3. Type: `external/test.txt`
4. Use `Home` key → cursor should jump to beginning
5. Use `End` key → cursor should jump to end
6. Use `←` arrow key → cursor moves left
7. Use `→` arrow key → cursor moves right
8. Backspace at cursor position → character before cursor deleted
9. Delete key at cursor position → character at cursor deleted
10. Navigate to Context field with `Tab`
11. Repeat cursor tests in second field

**Expected Result**:
- Cursor visible as block character `█`
- Left/Right navigation moves cursor position
- Home/End jump to field boundaries
- Backspace/Delete work correctly at any cursor position
- Cursor position resets when changing fields

**Test Steps - File Browser**:
1. In generation form, in any field (e.g., Source), press `Ctrl+L`
2. File browser should open showing current directory listing
3. Use `↑`/`↓` arrows to navigate files/folders
4. Files are shown without leading dot, folders end with `/`
5. Current selection marked with `> ` prefix
6. Enter on a folder → descend into folder
7. Backspace → go up one directory level
8. Navigate to `external-assets/` folder
9. Select `hangingaround-chords-lyrics.txt` file
10. Press Enter → field should auto-fill with absolute path
11. Press Escape to cancel file browser (should return to form)

**Expected Result**:
- File browser displays correctly
- Folder navigation works (up/down)
- File selection populates field with absolute path
- Cursor position in field reflects new path length
- Pressing Escape returns to form without changing field

### Feature 3: Multi-Page Pagination

**Objective**: Verify long cards are split into multiple pages and can be navigated

**Test Materials**:
- Generate a card from song with many sections (use `hangingaround-chords-lyrics.txt`)
- Expected output: Multiple pages due to 40-line limit

**Test Steps**:
1. Generate card as described in Feature 1
2. Wait for model response with large card
3. In review modal, count total lines shown
4. If card exceeds ~40 lines of content:
   - Current page should be visible
   - Page indicator not yet visible in current UI
5. Press `↑` or `Page Up` to scroll up
6. Press `↓` or `Page Down` to scroll down
7. Verify scrolling reveals additional content
8. Continue scrolling to end of response

**Expected Result - If Multi-Page Generated**:
- YAML shows multiple page entries: `page-1`, `page-2`, etc.
- Each page has its own id and sections array
- Total content fits within safe area when viewing one page at a time
- Scrolling through review shows all pages sequentially

**Expected Result - If Single Page**:
- Single page-1 entry in YAML (model decided content fit in one page)
- Can still scroll through all content
- This is acceptable; heuristic limit is 40 lines but model may decide differently

**Potential Issue - Long Sections**:
- If a single section's content exceeds 40 lines, that section stays on its page
- Model was instructed to split but respects individual section integrity
- This is intentional design

### Feature 4: Card Review & Saving

**Test Steps**:
1. After generation completes, review the YAML in modal
2. Verify all fields are present and reasonable
3. Verify no invalid control characters or truncation
4. Press `s` to save and add to set
5. Wait for confirmation
6. Navigate to card and verify it displays correctly

**Expected Result**:
- Card saved to examples directory with filename provided
- Set updated with new card entry
- Can navigate to new card and display it
- Original set entries still present and working

## Troubleshooting

### "Cannot read current set" error
- Verify set.yaml exists and is readable
- Confirm path is correct relative to working directory
- Check file permissions: `ls -la examples/set.yaml`

### File browser shows empty directory
- May be filtering hidden files (intentional; starts with `.`)
- Verify folder contains non-hidden files
- Try navigating to `/tmp` or `/home` for testing

### "Card filename already exists" error
- Provide a different filename for the generated card
- Or manually delete the conflicting file first
- Filenames must end in `.yaml` or `.yml`

### Generation timeout (90 seconds)
- Model service may be slow or unresponsive
- Check network connectivity to beam.reflection.ai
- Verify API credentials in `.local/reflection.json`
- Try a simpler context or shorter source file

### Title/artist remain "Unknown"
- Model may not have been able to infer from source
- Verify source file contains song information clearly
- Try with different song or manually edit after generation
- Check model's training data doesn't include the song

### Cursor not visible in form fields
- Terminal may not support block character rendering
- Fallback to end-of-line cursor indicator (future enhancement)
- Cursor position still works; invisible text at cursor position can be edited

### File browser navigation broken
- Verify folder permissions: `ls -la /path/to/folder`
- May have symlink to restricted directory
- Try navigating to home directory first

## Cleanup & Verification

### After Testing
1. Remove test-generated cards from examples/
2. Verify original examples still intact
3. Test navigation in populated set works smoothly
4. Confirm no regressions in basic card viewing

### Sign-Off Checklist
- [ ] Song name inference works (title/artist populated or reasonable "Unknown")
- [ ] Cursor navigation responsive and visible in form
- [ ] File browser navigates directories and selects files
- [ ] Long cards show multiple pages in YAML
- [ ] Generated card displays correctly in TUI
- [ ] Set updated correctly with new entry
- [ ] No regressions in existing features (card display, navigation)
- [ ] README matches implemented behavior
- [ ] All 15 tests still passing

## Performance Notes

### Deployment Environment
- Raspberry Pi with Elk Audio OS (ARM processor)
- Limited RAM and CPU for model inference
- Local file I/O fast; network I/O depends on model service latency

### Expected Timings
- Form entry: Immediate cursor response
- File browser navigation: <100ms per key press
- Generation request: 20-90 seconds (depends on model)
- YAML review/save: <1 second
- Saving to set: <500ms (atomic tempfile operation)

### Optimization Opportunities (Future)
- Cache file browser listings
- Pre-filter large directories
- Implement background pagination calculation
- Add estimated generation time display

## References

- **System prompt**: `src/ai.rs` line ~62
- **Generation form**: `src/generation.rs` struct `Generation`
- **File browser**: `src/generation.rs` struct `FileBrowser`
- **Model config**: `.local/reflection.json` (Git-ignored, user-provided)
- **Example set**: `examples/set.yaml`
- **Example song**: `examples/song-card.yaml`, `examples/practice-song.yaml`
- **Test input**: `external-assets/hangingaround-chords-lyrics.txt`
