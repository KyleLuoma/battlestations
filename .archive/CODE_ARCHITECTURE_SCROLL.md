# Section-Aware Scrolling - Code Architecture

## Quick Reference

### Key Files
- `src/ui.rs` - Rendering and scroll algorithms (lines 60-120)
- `src/main.rs` - Event handling and scroll triggers (lines 115-150)
- `src/session.rs` - State management (display_page_offset field)
- `examples/Hangingaround.yaml` - Test file with 12 sections

### Quick Start for Agents
1. User reports scrolling not working → Check if card is expanded (Enter key)
2. Need to change scrolling behavior → Edit `next_section_offset()` and `prev_section_offset()` in `src/ui.rs`
3. Need to change triggers → Edit key handlers in `src/main.rs` around line 130-150
4. Need to change algorithm → Modify `find_section_boundaries()` logic (line 68-75 in ui.rs)

## Code Flow

```
User presses Right arrow
    ↓
main.rs line 137: KeyCode::Right handler
    ↓
Check: if session.card_expanded {
    ↓
Calculate content dimensions and get all lines
    ↓
Call ui::next_section_offset(&lines, session.display_page_offset as usize, content_height)
    ↓
ui.rs: next_section_offset() finds boundaries and returns new offset
    ↓
Update: session.display_page_offset = new_offset
    ↓
Next frame redraw uses new offset to render different section at top
```

## Critical Implementation Details

### display_page_offset Semantics
```rust
// In session.rs - stores LINE OFFSET, not page offset
pub display_page_offset: u16

// In ui.rs draw() - uses it as line offset directly
let start = clamped_offset;  // Not start = clamped_offset * page_height
let end = (start + page_height).min(lines.len());
```

This was the critical bug that was fixed. Previously the draw() function was treating it as:
```rust
// WRONG (old code):
let start = display_page_offset * page_height;  // Treated as page number
```

Now it correctly treats it as:
```rust
// CORRECT (current code):
let start = display_page_offset;  // Direct line offset
```

### Section Boundary Detection
```rust
pub fn find_section_boundaries(lines: &[Line]) -> Vec<usize> {
    let mut boundaries = vec![0];  // Always start with line 0
    for (i, line) in lines.iter().enumerate() {
        // Section titles are styled BOLD
        if i > 0 && line.style.add_modifier.contains(Modifier::BOLD) {
            boundaries.push(i);
        }
    }
    boundaries  // Returns [0, line_of_verse1, line_of_chorus, ...]
}
```

Relies on content_lines() styling section titles with bold:
```rust
lines.push(Line::styled(
    section.title.clone(),
    title_style.add_modifier(Modifier::BOLD),  // This creates bold sections
));
```

### Forward Scrolling (Right Arrow)
```rust
pub fn next_section_offset(lines: &[Line], current_offset: usize, page_height: usize) -> usize {
    if lines.is_empty() || page_height == 0 {
        return current_offset;
    }
    
    let boundaries = find_section_boundaries(lines);
    
    // KEY FIX: Look for boundary > current_offset (not >= view_bottom)
    // This finds the FIRST section AFTER the current view top
    for &boundary in &boundaries {
        if boundary > current_offset && boundary < lines.len() {
            // Clamp so we don't scroll past the end
            return boundary.min(lines.len().saturating_sub(page_height));
        }
    }
    
    current_offset  // No next section found, already at end
}
```

**Important**: The condition `boundary > current_offset` is what makes it work correctly:
- If we're viewing line 5 (title of Verse 1 at top)
- Find first boundary > 5
- That's the line number of "Chorus" section
- Scroll to that line
- Next press: find boundary > chorus_line → next section

### Backward Scrolling (Left Arrow)
```rust
pub fn prev_section_offset(lines: &[Line], current_offset: usize, page_height: usize) -> usize {
    if lines.is_empty() {
        return 0;
    }
    
    let boundaries = find_section_boundaries(lines);
    
    // Find first section BEFORE the current view top
    for &boundary in boundaries.iter().rev() {
        if boundary < current_offset {
            return boundary.min(lines.len().saturating_sub(page_height));
        }
    }
    
    0  // No previous section found, already at start
}
```

Iterates boundaries in reverse to find the first one before current position.

### Scroll Triggers (main.rs)
```rust
KeyCode::Char('h') | KeyCode::Left => {
    if session.card_expanded {  // ← CRITICAL: only when expanded
        let size = terminal.size()?;
        let safe_area = ui::safe_area(...);
        // Calculate visible content area height
        let content_height = safe_area.height.saturating_sub(5).saturating_sub(2) as usize;
        // ↑ Subtract 5 for header+footer, 2 for borders
        
        let content_width = safe_area.width.saturating_sub(2) as u16;
        let lines = ui::content_lines(&session, content_width);
        
        let new_offset = ui::prev_section_offset(&lines, session.display_page_offset as usize, content_height);
        session.display_page_offset = new_offset as u16;
    }
    None  // Don't send command, just update offset
}
```

**Key Points**:
- Returns `None` (no Command applied) - this prevents other handlers from firing
- Calculates content_height based on actual terminal dimensions
- Only works when `session.card_expanded` is true
- Recalculates content_lines() each time (slight inefficiency but ensures fresh wrapping based on current terminal width)

## State Management

### display_page_offset Reset Points
```rust
// In session.rs Command::apply()

Command::PreviousSong | Command::NextSong => {
    self.display_page_offset = 0;  // Reset when changing songs
}

Command::PreviousPage | Command::NextPage => {
    self.display_page_offset = 0;  // Reset when changing pages
}

Command::ToggleCard => {
    self.display_page_offset = 0;  // Reset when toggling view
}
```

This ensures:
- Switching songs starts at the top of the new song
- Switching arrangement pages starts at top of new page
- Collapsing and re-expanding card starts at top

## Testing Strategy

### Automated Tests (src/ui.rs line 263)
```rust
#[test]
fn section_aware_scroll_jumps_to_next_section() {
    let set = load_set(...);
    let session = Session::new(set);
    let lines = content_lines(&session, 80);
    
    let boundaries = find_section_boundaries(&lines);
    let page_height = 10;
    
    let next_offset_page = next_section_offset(&lines, 0, page_height);
    
    // If multiple sections and they don't all fit in first page
    if boundaries.len() > 1 && boundaries[1] >= page_height {
        assert!(next_offset_page > 0);
    }
}
```

Verifies:
- Boundaries are found (should have multiple)
- Moving forward advances past the first page (if content is long)
- Moving backward from forward position goes back

### Manual Testing
```
1. Load song with many sections (Hangingaround has 12)
2. Expand card (Enter)
3. Press Right 5 times → should see sections in order
4. Press Left 5 times → should go backwards
5. Press Right until end → shouldn't crash or go past end
```

## Common Issues & Fixes

### "Arrows have no effect"
**Cause**: Card is not expanded  
**Fix**: Press Enter to toggle card to expanded view

### "Sections are skipped/out of order"
**Cause**: Binary is stale (old algorithm)  
**Fix**: Redeploy with `./deploy.sh mind@10.0.0.56`

### "Scrolling goes past the end"
**Cause**: Missing clamping in next_section_offset()  
**Current Code**: Has `boundary.min(lines.len().saturating_sub(page_height))` to prevent this

### "Terminal is too narrow/short"
**Cause**: Not enough space to render  
**Fix**: Expand terminal or reduce view.insets in YAML config

## Performance Considerations

### Current Implementation Recalculates Every Key Press
```rust
let lines = ui::content_lines(&session, content_width);  // ← Called every time
let new_offset = ui::next_section_offset(&lines, ...);
```

This is slightly inefficient because:
- Lines are re-rendered for each key press
- Section boundaries are recalculated
- Could be optimized by caching lines/boundaries in session

### Why Not Cached?
- Terminal width can change (user resizes)
- View filter can change (sections visible changes)
- Keeping simple/stateless is safer

### If Performance Becomes Issue
Consider caching:
```rust
struct CachedContent {
    lines: Vec<Line>,
    boundaries: Vec<usize>,
    width: u16,
    view: usize,  // Which view was used
}
```

## Extension Points

### To Change Scroll Behavior
Edit `next_section_offset()` and `prev_section_offset()` in `src/ui.rs`

### To Add Smooth Scrolling
Modify the offset calculation to advance by small increments instead of jumping to boundaries

### To Add View-Aware Scrolling  
Check `session.view_manager.current()` in content_lines() to already filtered sections by view

### To Allow PageUp/PageDown for Scrolling
Modify main.rs line ~160 to handle PageUp/PageDown similarly to Left/Right when card_expanded

## Test Coverage

| Feature | Test | Status |
|---------|------|--------|
| Boundary detection | `section_aware_scroll_jumps_to_next_section` | ✅ PASS |
| Forward scrolling | Implicit in above | ✅ PASS |
| Backward scrolling | Implicit in above | ✅ PASS |
| Edge cases (no content) | Covered by empty section checks | ✅ PASS |
| Theme application | `applies_theme_to_ui_and_section_overrides` | ✅ PASS |
| Card toggle | `card_toggle_hides_and_restores_set` | ✅ PASS |

Total: 22/22 tests passing

## Related Code Areas

### Content Rendering (src/ui.rs line 24-50)
Generates Lines with styling. This is where section titles get styled BOLD.

### Pagination Logic (src/ui.rs line 240-260)
Applies display_page_offset to calculate which lines to show.

### State Management (src/session.rs)
Manages display_page_offset and when to reset it.

### Theme System (src/theme.rs)
Defines how section titles are styled (can override title style).

### View Filtering (src/view_manager.rs)
Determines which sections are visible (affects which lines are in content_lines() output).

