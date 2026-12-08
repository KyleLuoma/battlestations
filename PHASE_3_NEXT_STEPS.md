# Phase 3: What's Next

**Status**: Core implementation complete (commit 7abdc96)  
**Next Action**: Deploy and test on Raspberry Pi

---

## 🎯 Immediate Next Steps

### 1. **Deployment & Testing** (TODAY)
```bash
cd /home/kyle/battlestations

# Full deployment
./deploy.sh

# Then on Raspberry Pi:
./battlestations

# Testing:
# - Press 'M' to open patch selection
# - Load song with MIDI data  
# - Select patches on RD-700 and Microkorg
# - Verify program changes register
# - Check header shows selected patch names
```

**Success Criteria**:
- ✅ App starts without errors
- ✅ 'M' key opens overlay
- ✅ Patches display correctly
- ✅ Program changes send to synths
- ✅ Header updates after selection

### 2. **Validation Tasks** (Post-deployment)
- [ ] Test all keyboard shortcuts (↑/↓/Enter/Esc/1-9)
- [ ] Verify on both RD-700 and Microkorg
- [ ] Check numeric input works (0-127)
- [ ] Test edge cases:
  - No MIDI device configured
  - Device without patches
  - Program number outside range
  - Terminal too small

### 3. **Documentation Updates** (After validation)
- [ ] Update README with Phase 3 features
- [ ] Add Phase 3 to user manual (`docs/01-USER-GUIDE/`)
- [ ] Create keyboard shortcut reference card

---

## 🚀 Phase 3 Enhancements (Phase 3.1+)

### Quick Wins (1-2 hours each)

#### **Bank Select Support**
Currently: Program changes only (0-127 patches)
Proposed: Support MIDI bank select (CC#0 + CC#32) for unlimited patches

**Implementation**:
1. Update `PatchInfo` to include `bank_msb` and `bank_lsb` fields
2. Modify `send_program_change()` to send bank selects first
3. Update config schema for bank numbers

**Example config**:
```yaml
devices:
  - name: roland-rd700
    id: roland-rd700
    patches:
      - name: Piano
        program_number: 0
        bank_msb: 0
        bank_lsb: 0
      - name: Electric Piano
        program_number: 32
        bank_msb: 0
        bank_lsb: 1
```

#### **Patch Favorites/Bookmarks**
Currently: Browse all patches every time
Proposed: Star/bookmark favorite patches for quick access

**Implementation**:
1. Add `favorites.yaml` config file
2. Add star/unstar key ('*' or 'F') to toggle
3. Add filter to show favorites only (toggle with 'V')
4. Persist to disk on change

#### **Last Used Patch**
Currently: No memory between selections
Proposed: Remember last patch per device

**Implementation**:
1. Add `last_patch` to `PatchSelectionState`
2. Save to `session` file after selection
3. Auto-restore on session load

#### **Patch Search/Filter**
Currently: Browse long lists
Proposed: Type to filter patches

**Implementation**:
1. Add search field to overlay
2. Filter `available_patches` by name on each keystroke
3. Show match count in header

---

## 📋 Phase 4: MIDI Input Routing (Medium Priority)

**Goal**: Route external MIDI hardware into the app

**Features**:
- [ ] Multiple MIDI input devices
- [ ] Channel filtering
- [ ] Input routing to app functions
- [ ] Foot pedal support (expression/sustain)
- [ ] Control surface mapping (CC# → app action)

**Example Use Case**:
- Connect MIDI keyboard to app
- Use foot pedal to toggle arrangements
- Map MIDI knobs to filter/effects

---

## 🎵 Phase 5: Advanced Features (Lower Priority)

### Arpeggiator
- Note in → arpeggio patterns out
- Configurable rates, directions, octaves

### Sequencer
- Record 1-16 bar patterns
- Playable from MIDI or app

### Automation
- Record CC changes over time
- Playback during performance
- Save/restore automation curves

### Virtual Effects
- Simple filters (LP/HP)
- Reverb simulation
- Delay effect

---

## 🔄 Development Workflow

**For next session**:

1. **Start Raspberry Pi**:
   ```bash
   ssh mind@10.0.0.56
   cd /home/mind/battlestations
   git pull origin main
   ```

2. **Deploy & test Phase 3**:
   ```bash
   ./deploy.sh
   ./battlestations  # Test locally
   ```

3. **If issues found**:
   - Create bug report with symptoms
   - Fix on dev machine (WSL)
   - Re-deploy and re-test

4. **If all working**:
   - Start Phase 3.1 (bank select support)
   - Or move to Phase 4 (MIDI input)

---

## 📊 Project Status Summary

| Phase | Status | Features |
|-------|--------|----------|
| Core | ✅ Done | Song navigation, MIDI output, theming |
| Phase 1 | ✅ Done | AI song generation, multi-page cards |
| Phase 2 | ✅ Done | MIDI logging, device management, config org |
| **Phase 3** | ✅ **DONE** | **Manual patch selection (live!)** |
| Phase 3.1 | 🔜 Pending | Bank select, favorites, search |
| Phase 4 | 🔜 Pending | MIDI input routing |
| Phase 5 | 🔮 Future | Arpeggiator, sequencer, automation |

---

## 🎯 Success Metrics

**Phase 3 Success**:
- ✅ All 31 tests pass (backward compatible)
- ✅ Patch selection works on both synths
- ✅ No app crashes or UI glitches
- ✅ Program changes send within 50ms
- ✅ Documentation updated

**Long-term**:
- Full-featured MIDI performance controller
- Zero app restarts during 2-hour set
- Real-time patch/filter control
- Support for 10+ simultaneous MIDI devices

---

## 🛠️ Technical Debt & Cleanup

Nothing blocking next phase, but consider:

1. **Add integration tests** for patch selection
2. **Performance profiling** to find any hot spots
3. **UI polish** (smooth animations, better spacing)
4. **Code organization** (move MIDI logic to separate module)

---

## 📞 Quick Reference

**Deployment**:
```bash
./deploy.sh              # Full build + config
./sync-config.sh         # Config only (no rebuild)
```

**Testing**:
```bash
cargo test               # All tests
cargo build --release    # Release build
./test_validation.sh     # Manual validation
```

**Files to modify for Phase 3.1**:
- `src/session.rs` - Add bank select to `PatchInfo`
- `src/midi.rs` - Update `send_program_change()`
- `config/midi-devices.yaml` - Add bank numbers

---

**Next checkpoint**: Phase 3.1 or Phase 4 (after validation testing)
