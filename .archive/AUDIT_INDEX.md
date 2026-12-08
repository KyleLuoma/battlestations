# Root Markdown Audit & Archive Index

**Date**: 2026-12-08  
**Total Files**: 49 root `.md` files  
**Archived**: Files moved to `.archive/` (outdated/superseded)  
**Active**: Files kept in root (current/essential)

---

## ✅ ACTIVE FILES (Keep in Root)

### Core Project Files
- **README.md** - Main project introduction and quick start (ACTIVE - primary entry point)
- **PROJECT-CONCEPT.md** - Project vision and overview (ACTIVE - foundational reference)
- **INDEX.md** - Navigation guide for all documentation (ACTIVE - helps users navigate)

### Recent Development Guides (Phase 2 Complete)
- **SYNC_CONFIG_GUIDE.md** - Fast config-only sync script guide (ACTIVE - daily use)
- **SCRIPTS_REFERENCE.md** - Reference for all deployment scripts (ACTIVE - daily use)
- **BUILD_AND_DEPLOY_GUIDE.md** - Deployment procedures (ACTIVE - reference)
- **CONFIG_STRUCTURE.md** - Configuration directory organization (ACTIVE - reference)

### Current Features & Implementation
- **EDITABLE_VIEW_MODE_FEATURE.md** - Future editable mode feature spec (ACTIVE - planned work)
- **GM_MODE_FIX_SUMMARY.md** - Roland GM mode initialization fix (ACTIVE - implementation detail)
- **ADMIN_REFACTORING_SUMMARY.md** - Config refactoring recap (ACTIVE - context)
- **ADMIN_REFACTORING_QUICK_REFERENCE.md** - Admin refactoring quick ref (ACTIVE - development aid)

---

## 📦 ARCHIVED FILES (Moved to `.archive/`)

### Phase Completion Documents (Superseded by docs/ and INDEX.md)
- PHASE_1_COMPLETE.md - Phase 1 completion summary
- PHASE_1_DELIVERY_SUMMARY.md - Phase 1 delivery details
- PHASE_1_QUICK_START.md - Phase 1 quick start (outdated)
- PHASE_1_5_COMPLETE.md - Phase 1.5 completion
- PHASE_1_5_QUICK_START.md - Phase 1.5 quick start (outdated)
- PHASE_2_COMPLETE.md - Phase 2 completion
- PHASE_2_HANDOFF.md - Phase 2 handoff notes
- PHASE_2_IMPLEMENTATION.md - Phase 2 implementation details
- PHASE_2_QUICK_START.md - Phase 2 quick start (outdated)
- PHASE_2_SUMMARY.md - Phase 2 summary
- PHASE_PROGRESS.md - Phase progress tracking (outdated)

**Reason**: All documented in formal docs/ structure; replaced by INDEX.md navigation

### MIDI Implementation Documentation (Consolidated in docs/)
- MIDI_IMPLEMENTATION_PLAN.md - Original MIDI implementation plan
- MIDI_IMPLEMENTATION_INDEX.md - MIDI index (superseded by docs/)
- MIDI_FEATURE_DESIGN.md - MIDI feature design
- MIDI_FEATURE_SUMMARY.md - MIDI feature summary
- MIDI_PLANNING_COMPLETE.md - MIDI planning completion
- MIDI_COMPLETE_FEATURE_SET.md - Complete MIDI feature list
- MIDI_QUICK_REFERENCE.md - MIDI quick reference (superseded by docs/04-SONG-FORMAT/MIDI-QUICK-REFERENCE.md)
- MIDI_PATCH_MAPPING_DESIGN.md - Patch mapping design
- MIDI_PATCH_MAPPING_IMPLEMENTATION.md - Patch mapping implementation
- MIDI_OUTPUT_CHECKPOINT.md - MIDI output checkpoint

**Reason**: All consolidated in docs/04-SONG-FORMAT/ and docs/MIDI_OUTPUT_IMPLEMENTATION.md

### Consolidation & Documentation Tracking
- DOCUMENTATION_CONSOLIDATION.md - Consolidation tracking doc
- DOCUMENTATION_CONSOLIDATION_COMPLETE.md - Consolidation completion
- DOCUMENTATION_MIDI_CLARIFICATION_COMPLETE.md - MIDI clarification completion

**Reason**: Task completion documents; actual docs are in docs/

### Feature Implementation Tracking
- TWO_COLUMN_VIEW_FEATURE.md - Two-column view feature doc
- TWO_COLUMN_IMPLEMENTATION_COMPLETE.md - Completion summary
- TESTING_TWO_COLUMN_VIEW.md - Testing notes
- CODE_ARCHITECTURE_SCROLL.md - Code architecture notes
- STATUS_SECTION_AWARE_SCROLLING.md - Scrolling architecture notes
- TESTING_SECTION_AWARE_SCROLLING.md - Scrolling testing notes
- ARRANGEMENT_ARCHITECTURE.md - Arrangement architecture design

**Reason**: Implementation details; architecture is now in docs/03-DEVELOPMENT/

### Settings & UI Implementation
- SETTINGS_IMPLEMENTATION.md - Settings implementation details
- SETTINGS_QUICK_START.md - Settings quick start (outdated)
- INSTRUMENT_COLORS_SUMMARY.md - Instrument colors summary
- COLOR_TEST.md - Color testing notes

**Reason**: Implementation details; user guide is in docs/02-USER-GUIDE/

### Session & Deployment Notes
- SESSION_SUMMARY.md - Session summary notes
- DEPLOYMENT_COMPLETE.md - Deployment completion

**Reason**: Session artifacts; kept for reference but not needed actively

---

## 📊 Statistics

| Category | Count | Status |
|----------|-------|--------|
| Active (Root) | 13 | Essential |
| Archived | 36 | Historical/Reference |
| **Total** | **49** | - |

---

## 🔍 How to Use This Archive

**To review archived documentation:**
```bash
ls -lah .archive/
```

**To reference a specific phase:**
```bash
cat .archive/PHASE_2_SUMMARY.md
```

**If you need details from archived files:**
- Configuration structure → see root `CONFIG_STRUCTURE.md`
- MIDI details → see `docs/04-SONG-FORMAT/`
- Phase history → see `.archive/PHASE_*` files
- Architecture → see `docs/03-DEVELOPMENT/`

---

## 📝 Notes

- Root directory now has only essential, actively-used documentation
- All historical phase files preserved in `.archive/`
- Formal docs structure in `docs/` is the canonical reference
- `INDEX.md` provides navigation to all current documentation
- Nothing deleted; everything preserved for historical reference

