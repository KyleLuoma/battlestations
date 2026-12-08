# Persistent Memories Stored for Future Sessions

This document lists all the information that has been stored in persistent memory using the `store_memory` tool. These facts will be available to any future session working on this repository.

## Purpose
To prevent repeated mistakes and ensure consistent workflow practices across sessions, especially regarding:
- Build and deployment procedures
- Configuration management
- MIDI implementation details
- Project-specific conventions

---

## Stored Memories

### 1. Deployment Process (Repository Scope)
**Subject**: deployment process

**Fact**: Use ./deploy.sh script for Pi deployment (default rebuilds on Pi). Call without arguments: `./deploy.sh` or `./deploy.sh mind@10.0.0.56`. Options: `--rebuild-only` (build on Pi), `--transfer-only` (transfer existing binary). Never try manual one-off deployments without checking this script first.

**Why It Matters**: Previous sessions attempted manual SSH and one-off commands instead of using the official deploy script, wasting time and creating inconsistent deployments.

---

### 2. Build Environment (Repository Scope)
**Subject**: build environment

**Fact**: Pi build environment: Rust toolchain at `/udata/battlestations-build/env.sh`, project at `/home/mind/`, build output at `/home/mind/target/release/battlestations`. Build with: `cargo build --release --features midi`. Target architecture is native ARM (aarch64). Never attempt to install Rust globally on Pi; use the pre-configured environment script.

**Why It Matters**: Previous sessions tried to install Rust when it was already pre-configured, wasting time and potentially conflicting with the existing setup.

---

### 3. Configuration Schemas (Repository Scope)
**Subject**: configuration schemas

**Fact**: Config schemas: `midi-devices.yaml` defines MIDI device channels (1-indexed, converted to 0-indexed in code), patches with program numbers, and optional `bank_msb`/`bank_lsb`. Song YAML has arrangements > pages > cards > midi settings with `instrument_patches` list. YAML files in `examples/` folder. Channels in YAML are 1-16 (human-readable), protocol uses 0-15 (conversion in `midi_service.rs` line 20).

**Why It Matters**: MIDI channel numbering is a frequent source of confusion. Knowing the exact conversion formula and file locations prevents configuration errors.

---

### 4. MIDI Protocol Implementation (Repository Scope)
**Subject**: MIDI protocol implementation

**Fact**: MIDI implementation: channels subtract 1 during load (YAML 1-indexed → 0-indexed protocol). Message generation: `program_change` = 2 bytes (0xC0|channel, program), `program_change_with_bank` = 8 bytes (CC0, CC32, Program Change). Bank messages send CC0 then CC32 before Program Change. All values masked to 7-bit (& 0x7F).

**Why It Matters**: Understanding the exact MIDI byte format is essential for debugging MIDI transmission issues and verifying correct behavior.

---

### 5. Bank Select Logic (Repository Scope)
**Subject**: bank select logic

**Fact**: Patch selection stores full `PatchInfo` objects (not tuples). `selected_patch_info()` returns complete patch data including `bank_msb`/`bank_lsb`. Auto-patch checks for bank data with: `if let (Some(msb), Some(lsb)) = (patch.bank_msb, patch.bank_lsb)` then use `program_change_with_bank()`, else `program_change()`.

**Why It Matters**: This pattern is used throughout the codebase. Understanding it prevents suggesting duplicate implementations or missing places that need updates.

---

### 6. User Deployment Preference (User Scope - @KyleLuoma)
**Subject**: deployment workflow

**Fact**: When deploying to Raspberry Pi, ALWAYS use `./deploy.sh` script as the first and only deployment method. Never attempt manual SSH, cargo installs, or one-off commands. The script handles all complexity including environment setup, source sync, and build.

**Why It Matters**: This is a user-specific preference based on observed repeated mistakes. It applies across all sessions for this user.

---

### 7. Configuration Schema Maintenance (Repository Scope)
**Subject**: configuration schema maintenance

**Fact**: YAML schema changes are bidirectional: when updating YAML structure, MUST update corresponding Rust structs (serde derive/fields). When updating Rust structs, MUST update example YAML files and documentation. When updating parser logic (`midi_service.rs`, `main.rs`), MUST verify YAML examples still work. Changes in one place require verification/changes in all three: YAML schema (`examples/`), Rust structs (`domain.rs`, `midi_domain.rs`), and parser logic (`midi_service.rs`, `main.rs`).

**Why It Matters**: Configuration schema drift is a common source of bugs where YAML examples don't match code or vice versa. This memory ensures synchronized updates across all three locations.

---

## How These Memories Help

### For Code Changes
- When modifying YAML config structure, the memory will remind to also update Rust structs and parser logic
- When adding MIDI features, the memory will provide exact protocol details needed
- When implementing patch selection, the memory will remind to use full PatchInfo objects

### For Deployment
- The memory will prevent attempting manual deployments
- It will redirect to the official deploy.sh script immediately
- It will prevent unnecessary Rust installations

### For Debugging
- MIDI problems: Memory provides exact byte formats and channel conversion logic
- Configuration errors: Memory explains schema structure and common mistakes
- Build issues: Memory provides exact paths and environment setup

---

## Documentation That Supports These Memories

Each memory is backed by documentation files:

| Memory | Supporting Docs |
|--------|-----------------|
| Deployment Process | `deploy.sh`, `.session-artifacts/BEFORE_YOU_BUILD.md` |
| Build Environment | `BUILD_AND_DEPLOY_GUIDE.md`, `.session-artifacts/BEFORE_YOU_BUILD.md` |
| Configuration Schemas | `CONFIG_STRUCTURE.md`, examples/ folder |
| MIDI Protocol | `MIDI_SEQUENCE_REFERENCE.md`, `src/midi.rs` |
| Bank Select Logic | `BANK_SELECT_IMPLEMENTATION.md`, `src/main.rs` |
| Configuration Maintenance | `.session-artifacts/BEFORE_YOU_BUILD.md` schema section |

---

## How to Access These Memories

Future sessions will automatically have access to these memories because they:
1. Are stored in the persistent memory system
2. Will be displayed in the session context
3. Can be verified with `vote_memory` if needed
4. Apply to all future work on this repository or (for user scope) all repositories

---

## Adding New Memories

When future sessions discover new patterns or best practices, they should:
1. Use `store_memory` to record the fact
2. Cite the exact location in code or documentation
3. Explain why this matters for future work
4. Set appropriate scope (repository or user)

---

## Verification Checklist

These memories were verified by:
- ✅ Reviewing actual code locations
- ✅ Checking deploy.sh script functionality
- ✅ Examining YAML configuration structure
- ✅ Verifying MIDI protocol implementation
- ✅ Confirming user preferences from conversation history
- ✅ Ensuring no duplicate memories exist

---

**Last Updated**: 2026-12-08
**Total Memories Stored**: 7
**Scope**: 6 Repository-scoped, 1 User-scoped (@KyleLuoma)
