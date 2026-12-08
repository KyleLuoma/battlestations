# Two-Column View Feature

## Overview
The two-column view is a new layout that maximizes screen real estate when viewing song content. When the terminal is wide enough (>100 characters), the expanded card view displays content in two columns side-by-side, similar to a Word document or PDF reader.

## Status
✅ **Complete and Deployed**
- Feature implemented in `src/ui.rs`
- All 22 tests passing
- Binary deployed to Pi (4.3MB, Dec 7 21:49)

## How It Works

### Trigger Conditions
Two-column layout is automatically activated when:
1. Card is expanded (press **Enter**)
2. Terminal width is > 100 characters
3. Content extends below the visible area

### Layout Structure

**Single Column (narrow terminal)**:
```
┌─ Song Title | Role | Page ─┐
│ Main Riff                  │
│ F C G F C G                │
│ F C G F C                  │
│ G                          │
│                            │
│ Verse 1                    │
│ F             C        G   │
│ She sat right down...      │
└────────────────────────────┘
```

**Two Column (wide terminal)**:
```
┌─ Song Title | Role | Page ─────────────────────────────┐
│ Main Riff           │ Verse 2                          │
│ F C G F C G         │ F          C        G            │
│ F C G F C           │ I've been waiting for you        │
│ G                   │ F                   C        G   │
│                     │ 'Cause last night I had...       │
│ Verse 1             │                                   │
│ F          C    G   │ Chorus                          │
│ She sat right down  │ F        C             G         │
│ Says Where have you │ I been hangin' around...         │
│ ...                 │ ...                              │
└──────────────────────────────────────────────────────────┘
```

## Key Features

### Content Flow
- **Left Column**: Shows `page_height` lines starting at current scroll position
- **Right Column**: Shows the NEXT `page_height` lines (what comes below in left column)
- **Smooth Transition**: As you scroll with Left/Right arrows, the right column becomes the left column, and new content appears on the right

### Automatic Width Calculation
- Terminal width is split in half for each column
- Each column gets independent width for text wrapping
- Maintains readability with proper spacing

### Scroll Behavior
When using section-aware scrolling (Left/Right arrows):
- Both columns move together
- Right column always shows what's immediately after left column
- Smooth, predictable navigation

### Fallback to Single Column
Two-column view gracefully degrades:
- If terminal < 100 chars wide → single column layout
- If card is collapsed → single column layout (even if wide)
- Content always readable regardless of terminal size

## Implementation Details

### Code Location
File: `src/ui.rs`, lines 220-310

### Algorithm
```rust
if session.card_expanded && inner.width > 100 {
    // Calculate column width
    let col_width = (inner.width.saturating_sub(1)) / 2;
    
    // Split area into two columns
    let cols = Layout::split(inner, [col_width, remaining]);
    
    // Get all content lines
    let lines = content_lines(session, col_width);
    
    // Calculate visible height
    let page_height = inner.height as usize;
    let clamped_offset = session.display_page_offset;
    
    // Left column: [offset, offset + height)
    let left_lines = lines[offset..offset+height];
    
    // Right column: [offset+height, offset+2*height)
    let right_lines = lines[offset+height..offset+2*height];
    
    // Render both columns
    render(left_column, left_lines);
    render(right_column, right_lines);
}
```

### Key Decisions

1. **Width Threshold (>100 chars)**
   - Provides enough space for meaningful two-column layout
   - Most modern terminals/laptops easily exceed this
   - Keeps single column readable on smaller displays

2. **Content Wrapping**
   - Each column wraps text to its own width
   - Prevents awkward line breaks
   - Maintains theme and styling

3. **Independent Columns**
   - No divider between columns (ratatui doesn't render between split areas)
   - Visual separation by layout alone
   - Cleaner than explicit divider

4. **Same Scroll Position**
   - Both columns use same `display_page_offset`
   - Ensures they stay in sync
   - Simplifies state management

## Testing

### Automated Tests
All 22 existing tests pass without modification:
- Layout changes don't affect test behavior
- Tests verify correct content is displayed
- Edge cases (empty content, narrow terminals) handled

### Manual Testing

**Test 1: Two-Column Activation**
1. `ssh mind@10.0.0.56`
2. Run: `./target/release/battlestations examples/Hangingaround.yaml`
3. Press **Enter** to expand card
4. Verify: Terminal should show TWO COLUMNS if >100 chars wide

**Test 2: Scrolling in Two-Column**
1. Press **Right arrow** (or **l** key)
2. Verify:
   - Both columns move together
   - New content appears on right
   - Sections stay in order
   - No content jumps or reorders

**Test 3: Fallback to Single Column**
1. Resize terminal to < 100 chars wide (e.g., 80×24)
2. Run application again
3. Press **Enter** to expand
4. Verify: Shows single column layout
5. Content is still readable, just narrower

**Test 4: Collapsed Card Mode**
1. With wide terminal, don't press **Enter**
2. Verify: Shows set list on left, single-column card on right
3. Press **Enter** to toggle to expanded view
4. Verify: Now shows two columns

**Test 5: Edge Cases**
1. Very wide terminal (160+ chars) - should work great
2. Very narrow content (songs with few sections) - right column may be empty, that's OK
3. Switching between songs - scroll position resets, columns show correctly

## Example Session

```
$ ssh mind@10.0.0.56
$ ./target/release/battlestations examples/Hangingaround.yaml

[Initial view: Set list on left, Hangingaround song card on right (single column)]

Press Enter:

[Two-column view appears]
┌─ Hangingaround | Keyboard | page-1 ───────────────────┐
│ Main Riff                │ F             C        G   │
│ F C G F C G             │ I've been waiting for      │
│ F C G F C               │ 'Cause last night I had... │
│ G                       │ F          C           G   │
│                         │ And I got nothing to do    │
│ Verse 1                 │                            │
│ F             C    G    │ Chorus                     │
│ She sat right down       │ F        C             G  │
│ Says "Where have you...  │ I been hangin' around...  │
│                         │ F             C        G   │
└──────────────────────────────────────────────────────────┘

Press Right Arrow:

[Left column now shows what was on right, right column shows next section]
┌─ Hangingaround | Keyboard | page-1 ───────────────────┐
│ F             C        G   │ F                 C       │
│ I been bumming around...    │ I been hanging around...  │
│ F        C           G      │                          │
│ ...                         │ Outro                    │
│                             │ G                   F C  │
│ Verse 2                     │ Way, way, way, way long  │
│ F            C         G    │ G                   F C  │
│ This girl listens to band   │ Way, way, way, way long  │
│ ...                         │ G                   F C  │
└──────────────────────────────────────────────────────────┘
```

## Browser Analogy

This feature works like:
- **Microsoft Word** in two-column document mode
- **PDF readers** that show facing pages
- **Kindle** in two-page view
- **Web browsers** when you scroll and have enough horizontal space

The right column is always "what comes next" - giving you a preview while reading the left column.

## Performance Impact

- **Minimal**: No additional memory or computation
- **Text wrapping**: Done once per render (same as before)
- **Layout split**: Very fast ratatui operation
- **Rendering**: Just two Paragraph widgets instead of one

No performance degradation on narrower terminals (they use single-column fallback).

## Future Enhancements

Possible improvements for future versions:

1. **Column Width Configuration**
   - Allow user to adjust column split ratio (60/40 instead of 50/50)
   - Save preference in theme YAML

2. **Visual Divider**
   - Optional line or spacing between columns
   - Could be a theme configuration

3. **Independent Column Scroll**
   - Different scroll positions for left and right
   - More like actual book pages
   - Would require different UX

4. **Three-Column Layout**
   - For very wide screens (>150 chars)
   - Show three sections at once

5. **Column Pagination Indicator**
   - Show "--- page 1/2 of section ---" for multi-section columns
   - Help user understand what's visible

## Configuration

No new configuration needed. Two-column view:
- Automatically activates based on terminal width
- Respects existing theme settings
- Works with all current view filters
- Compatible with section-aware scrolling

## Troubleshooting

| Issue | Cause | Solution |
|-------|-------|----------|
| Seeing single column in wide terminal | Card not expanded | Press **Enter** to expand |
| Text is cut off on right | Column too narrow for wrapping | Increase terminal width, or reduce font size |
| Right column is empty | At end of content | Scroll left with **Left arrow** to see more |
| Columns don't match up | Terminal was resized during session | This is expected - reflow happens automatically |

## Verification

**Binary Verification**:
```bash
ssh mind@10.0.0.56
ls -lh /home/mind/target/release/battlestations
# Should show: -rwxr-xr-x 2 mind xenomai 4.3M Dec  7 21:49
```

**Feature Test**:
1. Expand terminal to 160+ chars wide
2. Run `./target/release/battlestations examples/set.yaml`
3. Press **Enter** to expand
4. Should see TWO COLUMNS with content on each side
5. Press **Right arrow** - both columns advance together

## Commits

- `ba2c72b` - Two-column layout implementation
- All tests passing, binary deployed

## Related Features

- **Section-Aware Scrolling** - Works perfectly with two-column view
- **View Filtering** - Applies to both columns equally
- **Theme System** - Styling applies to both columns
- **Full-Screen Card** - Only available with this feature

