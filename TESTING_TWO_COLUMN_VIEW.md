# Quick Test: Two-Column View Feature

## What to Test
Two-column side-by-side layout in expanded card view when terminal is wide enough.

## Prerequisites
- Terminal window at least 160 characters wide (the wider the better)
- SSH access to Pi: `mind@10.0.0.56`
- Application running: `/home/mind/target/release/battlestations`

## Test Procedure

### Step 1: Verify Terminal Width
Before starting, make sure your terminal is wide:
```bash
echo $COLUMNS
# Should show 160 or higher
```

If too narrow, resize:
- Maximize terminal window
- Or use: `stty cols 160 rows 48` (optional, may not work over SSH)

### Step 2: Start Application
```bash
ssh mind@10.0.0.56
cd /home/mind
./target/release/battlestations examples/Hangingaround.yaml
```

**Initial View**: Should show set list on left, song card on right (single column)

### Step 3: Expand Card
Press **Enter**

**Expected Result**: 
- If terminal > 100 chars wide: **TWO COLUMNS** side-by-side
- If terminal < 100 chars wide: Single column (that's OK, feature is working as designed)

### Step 4: Verify Two-Column Layout
Look for:
- [ ] Content appears in TWO COLUMNS (left and right)
- [ ] Left column starts with "Main Riff" section
- [ ] Right column shows what comes AFTER left column (should be somewhere in Verse 1/Chorus)
- [ ] No text overlapping between columns
- [ ] Text wraps properly within each column width

### Step 5: Test Navigation with Arrows
Press **Right arrow** (or **l** key):

**Expected Result**:
- Left column now shows what was on right
- Right column shows the NEXT section after that
- Smooth transition, no jumps
- Sections stay in order

**Repeat**: Press Right arrow multiple times and verify:
- Main Riff → Verse 1 → Chorus → Verse 2 → etc.
- Right column always shows "what comes next"
- Reaching end (Outro) doesn't crash

### Step 6: Test Left Arrow
Press **Left arrow** (or **h** key):

**Expected Result**:
- Columns move backwards
- Shows previous sections
- Mirror of right arrow behavior

### Step 7: Collapse Card
Press **Enter** to collapse:

**Expected Result**:
- Returns to set list view on left
- Single-column card on right
- State preserved (still on same song/section)

### Step 8: Expand Again
Press **Enter** to re-expand:

**Expected Result**:
- Two-column view returns
- Position maintained (same content as before collapse)

## Success Criteria

✅ **Test Passes If**:
1. Two columns appear when terminal is wide and card is expanded
2. Left column shows current content
3. Right column shows content below left column
4. Arrows advance both columns together
5. Sections appear in correct order
6. No text overlaps or is cut off
7. Collapsing and expanding preserves state

❌ **Test Fails If**:
- Only seeing single column when terminal is definitely >100 chars wide (might need to press Enter)
- Columns are out of sync (showing same content, or jumping around)
- Text is cut off or illegible
- Reaching the end causes crash or strange behavior

## Narrow Terminal Test
If your terminal is <100 chars wide:

1. Expand card (Enter)
2. Should see SINGLE COLUMN (feature gracefully degrades)
3. This is correct behavior - feature is working as designed

To test two-column:
- Resize terminal larger
- Or reduce font size to fit more columns
- Or SSH from a wider window

## Terminal Width Check

```bash
# Check current width
ssh mind@10.0.0.56
stty size
# Output: rows columns (e.g., "48 160" means 160 chars wide)

# If too narrow, try resizing
# - Maximize your terminal window
# - Use terminal settings to increase columns
# - Or try: stty cols 160 (may not work over SSH)
```

## Screenshots

After pressing Enter in a wide terminal, you should see something like:

```
┌─ Hangingaround | Keyboard | page-1 ───────────────────────────┐
│ Main Riff                │ Verse 1                            │
│ F C G F C G              │ F             C             G       │
│ F C G F C                │ She sat right down on the sofa      │
│ G                        │ Says "Where have you been?"         │
│                          │ F          C            G          │
│ Verse 1                  │ I've been waiting for you          │
│ F             C    G     │ F                   C       G       │
│ She sat right down       │ 'Cause last night I had something  │
│ Says "Where have you...  │ These days get so long             │
│                          │ F          C           G           │
└──────────────────────────────────────────────────────────────────┘
```

Left column is what you're reading, right column is what comes next.

## Commands Quick Reference

| Key | Action |
|-----|--------|
| **Enter** | Toggle between set view and expanded card view |
| **Right (→)** or **l** | Advance to next section (both columns move) |
| **Left (←)** or **h** | Go to previous section (both columns move) |
| **Tab** | Cycle view filters (All, Keyboard, Guitar, etc.) |
| **q** | Quit |

## Troubleshooting

| Problem | Likely Cause | Solution |
|---------|--------------|----------|
| Seeing single column in wide terminal | Card isn't expanded | Press **Enter** |
| Right column is empty | At end of content | Press **Left arrow** to scroll back |
| Text is squished/hard to read | Column width too narrow | Increase terminal width |
| Columns are misaligned | Terminal resized during run | Scroll with arrows to fix layout |
| Only one line visible per column | Terminal height too small | Make terminal taller |

## Report Results

After testing, let me know:
1. Did two columns appear? (Yes/No)
2. Did scrolling work smoothly? (Yes/No/N/A)
3. Any text cut off or misaligned? (Yes/No)
4. Any crashes or errors? (Yes/No, describe if yes)
5. Terminal size used (e.g., 160×48)
6. Any other observations

## Related Features

This feature works with:
- **Section-Aware Scrolling** - Both columns advance together
- **View Filtering** - Filter applies to both columns
- **Full-Screen Card** - Only in expanded view
- **Theme System** - Styling applies to both columns

