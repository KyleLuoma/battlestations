# Understanding the Set/Song/Arrangement Architecture

**Question**: Is it possible to have multiple arrangements tied to one song card? Or does the current design force individual song cards for each arrangement?

**Short Answer**: The current design puts each arrangement in a separate "card" in the navigation list (up/down arrows). There is no native "sub-menu" to select arrangements of the same song. However, this is intentional and has advantages we'll explore below.

---

## 🏗️ Current Architecture

### Data Model

```
Set (the entire performance list)
  └─ entries: Vec<SetEntry>
      └─ SetEntry {
          song: Song (loaded from YAML file),
          arrangement: usize (index into song.arrangements)
        }
```

Each `SetEntry` is **one item in the navigation list** (what you see when you press Up/Down arrows).

### Real Example from set.yaml

```yaml
entries:
  - song: song-with-midi.yaml
    arrangement: keyboard-arrangement    # Entry #1: Keyboard role
  - song: song-with-midi.yaml
    arrangement: synth-arrangement      # Entry #2: Synth role (same song!)
  - song: song-with-midi.yaml
    arrangement: bass-arrangement       # Entry #3: Bass role (same song!)
```

**Result**: Three separate items in the song list, all from the same song file.

**Display**: 
```
Song list (Up/Down arrows):
  #1: Example Song with MIDI - Keyboard  ← Current
  #2: Example Song with MIDI - Synth
  #3: Example Song with MIDI - Bass
```

---

## ✅ Why This Design Works Well

### 1. **Performance-Centric Navigation**
- Musicians think in terms of "what am I playing now?"
- Each arrangement (keyboard, synth, bass) is a different **role**
- Having separate entries lets band members easily jump to their part
- No nested menus = faster access during performance

### 2. **Flexible Band Setups**
- 2-piece band: Maybe 1 keyboard entry for all arrangements
- 5-piece band: Maybe 10+ entries covering different roles
- Each band member can navigate to their part instantly
- No "which arrangement do I want?" sub-menu delays

### 3. **MIDI Device Mapping**
- Each arrangement can have **different MIDI devices**
- Keyboard arrangement → Roland RD-700
- Synth arrangement → Korg microKorg
- Bass arrangement → FM-7 synthesizer

When switching entries (up/down), the application could auto-switch MIDI devices:
```
Song Entry #1 (Keyboard) → Load Roland patches
↓ [Press Down]
Song Entry #2 (Synth) → Load Korg patches
↓ [Press Down]
Song Entry #3 (Bass) → Load FM-7 patches
```

### 4. **Same Song, Multiple Contexts**
- Same song can appear multiple times in a set
- Different arrangements for different venues/gigs
- Build sets by picking which arrangements you need
- Example: "Sunday service" vs "Saturday gig" sets

### 5. **UI Simplicity**
- No nested navigation (arrangement selection within a song)
- No "expand to see arrangements" UI
- Consistent, simple Up/Down navigation
- Phase-based access (arrangement pages with PgUp/PgDn)

---

## 📊 Data Model Explanation

### SetEntry Structure

```rust
pub struct SetEntry {
    pub song: Song,              // The loaded YAML song file
    pub arrangement: usize,      // Index into song.arrangements
}

pub struct Song {
    pub id: String,
    pub title: String,
    pub artist: String,
    pub arrangements: Vec<Arrangement>,  // All arrangements in this song
}

pub struct Arrangement {
    pub id: String,              // keyboard-arrangement
    pub role: String,            // "Keyboard", "Synth", "Bass"
    pub pages: Vec<Page>,        // Pages within this arrangement
    pub midi: MidiRouting,       // MIDI device config
}
```

### Navigation Flow

```
Session:
  song: usize          ← Which SetEntry (index into entries)
  page: usize          ← Which Page within the arrangement
  
When you press:
  Up/Down    → Changes song (SetEntry)
  PgUp/PgDn  → Changes page within current arrangement
  Left/Right → Scrolls within current page
```

**Code reference**: [src/session.rs](/home/kyle/battlestations/src/session.rs)

```rust
pub fn apply(&mut self, command: Command) {
    match command {
        Command::PreviousSong if self.song > 0 => {
            self.song -= 1;         // ← Switch to different SetEntry
            self.page = 0;
        }
        Command::NextSong if self.song + 1 < self.set.entries.len() => {
            self.song += 1;         // ← Switch to different SetEntry
            self.page = 0;
        }
        // ... page navigation ...
    }
}
```

---

## 🎯 Real-World Examples

### Scenario 1: 3-Piece Band (All Same Song)

**Goal**: One song "Hangingaround" with three parts (keys, rhythm guitar, bass)

**set.yaml**:
```yaml
entries:
  - song: Hangingaround.yaml
    arrangement: keyboard
  - song: Hangingaround.yaml
    arrangement: guitar
  - song: Hangingaround.yaml
    arrangement: bass
```

**UI Display**:
```
Counting Crows - Hangingaround (Keyboard)  ← Keyboardist's view
↓ [Down arrow]
Counting Crows - Hangingaround (Guitar)    ← Guitarist's view
↓ [Down arrow]
Counting Crows - Hangingaround (Bass)      ← Bassist's view
```

**Result**: Each band member sees their part as the current "song" in the list.

### Scenario 2: Same Song, Different Setups

**Goal**: One song with different MIDI device routing for different gigs

**set.yaml**:
```yaml
entries:
  # Saturday gig: Use Roland
  - song: example-song.yaml
    arrangement: keyboard-with-roland
  
  # Sunday service: Use Korg
  - song: example-song.yaml
    arrangement: keyboard-with-korg
```

**Result**: Switch between hardware setups instantly with Up/Down arrows.

### Scenario 3: Mixed Songs in One Set

**Goal**: Build a coherent set list where each entry is whatever you need

**set.yaml**:
```yaml
entries:
  # Song 1: One arrangement
  - song: hangingaround.yaml
    arrangement: keyboard
  
  # Song 2: Multiple arrangements all in one set
  - song: example-song.yaml
    arrangement: keyboard-arrangement
  - song: example-song.yaml
    arrangement: synth-arrangement
  
  # Song 3: One arrangement
  - song: practice-song.yaml
    arrangement: keys
```

**Result**: 4 entries in the navigation list, mixed from 3 different song files.

---

## 🔄 Could We Build a Different UI?

Theoretically, yes—but it would require significant changes:

### Alternative Design 1: Nested Menu (Arrangements per Song)

```
Song Navigation (Up/Down):
  # Song 1: Hangingaround
  #   Arrangement 1: Keyboard
  #   Arrangement 2: Guitar
  #   Arrangement 3: Bass
  # Song 2: Example Song
  #   Arrangement 1: Keyboard
  #   Arrangement 2: Synth
```

**Pros**: No duplicate entries, cleaner for songs with many arrangements

**Cons**:
- More UI complexity (nested menu logic)
- Slower navigation in performance (need to open submenu)
- Harder to implement MIDI auto-switching
- More complex for displaying current role

### Alternative Design 2: Arrangement Selector in Header

```
Song: Hangingaround     | Arrangement: [Keyboard ▼]
↑ ↓ to change song, Tab to change arrangement
```

**Pros**: Shows arrangements explicitly

**Cons**:
- Different navigation for songs vs arrangements (confusing)
- Takes header space
- Breaks the elegant simplicity of the current Up/Down navigation

---

## 💡 The Philosophy

The current design follows **performance-first thinking**:

1. **During a live performance**, you don't think "I want to play Song X"
2. **You think**: "I need to play the keyboard part next"
3. **Each part is a SetEntry** in the list
4. **Navigation is linear**: Up/Down arrows cycle through what you play
5. **Context is local**: The role (keyboard/synth/bass) is in the UI

This is why the design is "one entry per arrangement" rather than "one entry per song with sub-menu."

---

## 📋 Summary Table

| Aspect | Current Design | Nested Alternative |
|--------|-----------------|-------------------|
| Navigation | Linear (Up/Down arrows) | Hierarchical (expand/contract) |
| Performance | Fast (1 keystroke/switch) | Slower (requires sub-menu) |
| Mental Model | "What am I playing?" | "Which song? Which part?" |
| MIDI Switching | Natural per-entry | Requires extra logic |
| Complexity | Simple (1 nav axis) | Complex (2 nav axes) |
| Customization | Flexible (pick arrangements to include) | Less flexible (all arrangements of song appear) |

---

## 🎯 Recommendations

### For Solo Musicians
Use multiple entries of the same song for different MIDI device setups:
```yaml
entries:
  - song: my-song.yaml
    arrangement: synth-setup
  - song: my-song.yaml
    arrangement: sampler-setup
```

### For Bands
Create separate entries for each musician's part:
```yaml
entries:
  - song: song1.yaml
    arrangement: keyboard
  - song: song1.yaml
    arrangement: bass
  - song: song1.yaml
    arrangement: drums-cues
```

### For Complex Arrangements
Use a single YAML file with multiple arrangements, then reference the ones you need:
```yaml
entries:
  - song: setlist.yaml
    arrangement: intro-keyboard
  - song: setlist.yaml
    arrangement: verse-synth
  - song: setlist.yaml
    arrangement: chorus-pad
```

---

## 🔮 Future Enhancement Possibilities

If Phase 2+ development needs arrangement selection within a song:

1. **Tab key**: Could cycle arrangements within current song
2. **New command**: "Shift+Tab" or "Alt+A" to select arrangement
3. **Display**: Add arrangement selector to header
4. **Example**: "Song 2/5 - Hangingaround | Arrangement: Keyboard [↑↓]"

This would still maintain the current flat navigation while adding optional arrangement selection.

---

## ✅ Updated set.yaml

The [examples/set.yaml](/home/kyle/battlestations/examples/set.yaml) has been updated to show how to add the MIDI song with multiple arrangements:

```yaml
entries:
  # ... existing entries ...
  
  # Example MIDI setup: Multiple arrangements of same song as separate entries
  - song: song-with-midi.yaml
    arrangement: keyboard-arrangement
  - song: song-with-midi.yaml
    arrangement: synth-arrangement
  - song: song-with-midi.yaml
    arrangement: bass-arrangement
```

Each appears as its own item when navigating with Up/Down arrows, with the role shown in parentheses:
```
Example Song with MIDI - Keyboard
Example Song with MIDI - Synth Player
Example Song with MIDI - Bass
```

---

## 🎓 Conclusion

The current architecture makes a **deliberate choice**: optimize for **performance-time navigation** (simple, fast, intuitive) rather than **data organization** (hierarchical, nested).

This is the right choice for a live performance tool. If you need to organize arrangements differently for editing or configuration, that would be handled in the YAML file itself—the application just presents them as a flat list of "things to play."

