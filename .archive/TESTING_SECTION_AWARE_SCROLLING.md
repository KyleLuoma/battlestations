# Section-Aware Scrolling Testing Guide

## Overview
Section-aware scrolling allows you to navigate through song sections using Left/Right arrow keys. Each key press moves to the next section with its title appearing at the top of the screen.

## Prerequisites
- Battlestations running on Pi: `/home/mind/target/release/battlestations`
- Test file: `/home/mind/examples/Hangingaround.yaml` (12 sections)
- Terminal with at least 50 width x 12 height

## How to Enable Section-Aware Scrolling

### Step 1: Start the Application
```bash
ssh mind@10.0.0.56
cd /home/mind
./target/release/battlestations examples/Hangingaround.yaml
```

### Step 2: Navigate to the Song  
- Use **Up/Down arrows** to select "Hangingaround" from the set (if not already on it)
- Note: At startup, should show the first song with the set list visible on the left

### Step 3: Expand the Card
- Press **Enter** to toggle full-screen card view
- The card should expand to fill the entire viewing area
- You should see:
  - Header with song info and "page 1/1"
  - Full song content (all sections)
  - Footer with help text: "Up/Down: song  PgUp/PgDn: page  Left/Right: scroll  Tab: view  g: generate  Enter: toggle set  q: quit"

### Step 4: Test Section-Aware Scrolling
Once card is expanded, use these keys:

**Right Arrow** (`→` or `l`)
- Moves to the NEXT section
- Section title appears at the top of the screen
- Each press cycles through sections in order

**Left Arrow** (`←` or `h`)  
- Moves to the PREVIOUS section
- Section title appears at the top of the screen

**Expected Sequence for Hangingaround**:
```
Press 1: Main Riff (at top)
Press 2: Verse 1
Press 3: Chorus
Press 4: Verse 2
Press 5: Chorus (second occurrence)
Press 6: Post-Chorus
Press 7: Solo
Press 8: Verse 3
Press 9: Chorus (third occurrence)
Press 10: Outro
```

## Verification Checklist

- [ ] Card expands to full screen when pressing Enter
- [ ] "page 1/1" or "--- page 1/1 ---" indicator visible in expanded view
- [ ] Right arrow key advances to next section
- [ ] Section title appears at top of screen
- [ ] Left arrow key goes back to previous section
- [ ] No sections are skipped (maintains order)
- [ ] Reaches end gracefully (doesn't scroll past Outro)
- [ ] Can press Enter again to collapse card and see set list

## If Arrows Don't Work

### Troubleshooting Steps:

1. **Card not expanded?**
   - Look for the song set list on the left side
   - If you see the set list, the card is NOT expanded
   - Solution: Press **Enter** to expand

2. **Card is expanded but arrows don't respond?**
   - Verify terminal is active (cursor should be in the content area)
   - Try using `h`/`l` keys instead of left/right arrow keys
   - Try `j`/`k` keys for up/down movement (should change songs if card collapsed)

3. **Sections are skipping or out of order?**
   - This indicates the scrolling algorithm still has issues
   - The binary may not have been rebuilt with the latest fixes
   - Solution: Redeploy using: `cd /home/kyle/battlestations && ./deploy.sh mind@10.0.0.56`

4. **Getting "No sections visible" message?**
   - The view filter may be hiding sections
   - Solution: Press **Tab** to cycle through different views, ensuring sections are visible

## Technical Details

### Key Configuration
- **Left/Right**: Section-aware scroll (only when card expanded)
- **h/l**: Vim-style alternatives for Left/Right
- **PageUp/PageDown**: Navigate between defined arrangement pages (not related to scrolling within a page)
- **Tab**: Change view/filter (All, Keyboard, Guitar, Chords Only, Lyrics)
- **Enter**: Toggle between set view and full card view

### How It Works
1. Renders all visible sections with their content
2. Finds where each section TITLE starts (section boundaries)
3. When you press Right: finds the first section boundary AFTER the current view top
4. When you press Left: finds the first section boundary BEFORE the current view top
5. Scrolls to that boundary (puts section title at top of screen)

### Limitations
- Only works when card is EXPANDED (press Enter)
- PageUp/PageDown navigate between arrangement PAGES (defined in YAML), not scroll within a page
- Section boundaries are detected by BOLD styling (titles are styled bold)

## Example Test Session

```
1. ssh mind@10.0.0.56
2. cd /home/mind
3. ./target/release/battlestations examples/Hangingaround.yaml
   → Shows "Hangingaround - Unknown | Keyboard | page-1" in card area
   → Set list visible on left
4. Press Enter
   → Card expands, set list disappears
   → Header: "Hangingaround  |  song 1/1  |  page 1/1  |  [All]"
   → Content starts with "Main Riff" section
5. Press Right (→)
   → Display scrolls, now "Verse 1" at top
6. Press Right (→)
   → Display scrolls, now "Chorus" at top
7. Continue pressing Right to see: Verse 2, Chorus, Post-Chorus, Solo, Verse 3, Chorus, Outro
8. Press Left (←) several times
   → Should go backwards through sections in reverse order
9. Press Enter
   → Card collapses, set list reappears
10. Press q to quit
```

## Files Reference
- Application: `/home/mind/target/release/battlestations`
- Test song: `/home/mind/examples/Hangingaround.yaml`
- Source code: `/home/kyle/battlestations/src/main.rs` (line 115-150 for scroll logic)
- Scroll functions: `/home/kyle/battlestations/src/ui.rs` (find_section_boundaries, next_section_offset, prev_section_offset)

