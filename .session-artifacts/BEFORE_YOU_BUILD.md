# Before You Build or Deploy - Critical Checklist

## ⚠️ Always Remember These Four Things

1. **Use `./deploy.sh` for Raspberry Pi deployment** (not manual installation)
2. **Pi has pre-configured Rust at `/udata/battlestations-build/env.sh`** (don't install Rust)
3. **YAML channels are 1-indexed (1-16) but MIDI protocol is 0-indexed (0-15)**
4. **Config schema changes must be synced: YAML examples ↔ Rust structs ↔ Parser logic**

---

## 🔧 Build Workflow

### Before Building Locally
- [ ] Check if you're just making code changes or deploying
- [ ] If deploying to Pi, skip local build and use `./deploy.sh` directly
- [ ] If testing locally, `cargo check --no-default-features` (fast syntax check)

### Local Build (Optional - mostly for syntax checking)
```bash
cd /home/kyle/battlestations

# Quick check without compilation
cargo check --no-default-features

# Full build (requires libasound2-dev on WSL)
cargo build --no-default-features --release
```

### Deployment to Pi (The Right Way)
```bash
# From /home/kyle/battlestations directory:
./deploy.sh                           # Default: rebuild on Pi
./deploy.sh --transfer-only           # Transfer pre-built binary only
./deploy.sh --rebuild-only            # Build on Pi without transferring
./deploy.sh mind@10.0.0.56            # Specify custom host
```

**That's it. Don't try:**
- SSH into Pi and run cargo
- scp files one-by-one
- Install Rust on Pi manually
- Use rsync without deploy.sh

---

## 🎵 MIDI Configuration Quick Reference

### Where are the config files?
- MIDI devices: `examples/midi-devices.yaml`
- Song arrangements: `examples/when-you-were-young-multi.yaml` (or other YAML files)

### MIDI Device Config Structure
```yaml
devices:
  - id: rd700                  # Device ID (used in arrangements)
    name: "Roland RD-700"      # Display name
    channel: 1                 # 1-indexed in YAML → 0-indexed in protocol
    patches:
      - name: "Pad"
        program: 0             # 0-127
        bank_msb: 0            # Optional - required for multi-bank devices
        bank_lsb: 0            # Optional - required for multi-bank devices
```

### Song Arrangement Config Structure
```yaml
arrangements:
  - id: "intro"
    role: "intro"
    midi:
      instrument_patches:      # List of devices to control
        - device: "rd700"      # Must match device ID above
          instrument_id: "pad" # Your identifier
          auto_patch: "Pad"    # Must match patch name exactly
        - device: "korg"
          instrument_id: "synth"
          auto_patch: "Pad"
```

### Common Configuration Mistakes
❌ **Wrong**: Channel 2 in YAML, expecting 0xC2 status byte (should be 0xC1)
   - Fix: Conversion happens automatically - 0xC1 is correct (channel 2 → 1 in protocol)

❌ **Wrong**: Patch name in YAML doesn't match device YAML
   - Fix: `auto_patch: "Pad"` must exactly match `name: "Pad"` in device definition

❌ **Wrong**: Device ID in arrangement doesn't exist in devices list
   - Fix: Check device id field matches exactly

❌ **Wrong**: Only bank_msb defined, no bank_lsb
   - Fix: Must have both or neither. Code checks: `if let (Some(msb), Some(lsb))`

---

## 🔄 Configuration Schema Synchronization

### The Rule: Always Keep These Three in Sync

When making ANY change to configuration structure, you MUST update all three:

#### 1. YAML Examples (examples/*.yaml)
- Update example files to match new structure
- Ensure all examples are valid according to new schema
- These are documentation AND tests

#### 2. Rust Structs (src/domain.rs, src/midi_domain.rs)
- Update struct definitions to match YAML changes
- Update serde derive attributes (#[serde(default)], etc.)
- Change field names, add new fields, remove deprecated ones

#### 3. Parser Logic (src/midi_service.rs, src/main.rs)
- Update any code that reads from YAML
- Handle new optional fields with serde(default)
- Update any hardcoded assumptions about structure
- Verify error messages match new field names

### Example: Adding a New MIDI Device Field

**Step 1: Update Rust Struct**
```rust
// src/midi_domain.rs
pub struct MidiDevice {
    pub id: String,
    pub name: String,
    pub channel: u8,
    pub patches: HashMap<String, PatchInfo>,
    pub new_field: Option<String>,  // ← NEW
}
```

**Step 2: Update YAML Examples**
```yaml
# examples/midi-devices.yaml
devices:
  - id: rd700
    name: "Roland RD-700"
    channel: 1
    patches: {...}
    new_field: "some_value"  # ← NEW
```

**Step 3: Update Parser Logic**
```rust
// src/midi_service.rs - if any manual parsing needed
// or verify serde(default) handles it correctly
```

**Step 4: Verify**
```bash
cargo check --no-default-features  # Syntax check
# Manually test YAML still loads correctly
```

### Common Schema Drift Problems (Avoid These)

❌ **Added field to Rust struct but forgot to update YAML examples**
   - Result: Examples won't load with new code
   - Fix: Always update examples first

❌ **Updated YAML but forgot to add field to Rust struct**
   - Result: Compiler error or serde error at runtime
   - Fix: Run cargo check to catch this immediately

❌ **Added optional field without #[serde(default)]**
   - Result: Old YAML files fail to load
   - Fix: Use #[serde(default)] for backward compatibility

❌ **Changed field name but forgot to update parser logic that reads it**
   - Result: Subtle bugs where values aren't read
   - Fix: Grep for old field name throughout codebase

---

## 📊 MIDI Message Verification

### Expected Bytes
**Simple Program Change (2 bytes)** - Korg in Bank A:
```
0xC2 0x20
│    │
│    └─ Program 32
└────── 0xC0 | channel (1) = 0xC1... wait, that's wrong!
```
Actually `0xC2` means channel 2 in protocol (YAML channel 3). For YAML channel 2:
```
0xC1 0x20  ✓ Correct
```

**Bank Select + Program Change (8 bytes)** - Roland Bank B, Program 10:
```
0xB0 0x00 0x01   0xB0 0x20 0x00   0xC0 0x0A
│    │    │      │    │    │      │    │
│    │    │      │    │    │      │    └─ Program 10
│    │    │      │    │    │      └─────── Program Change, channel 0
│    │    │      │    │    └────────────── LSB value
│    │    │      │    └───────────────── CC 32 (LSB)
│    │    │      └──────────────────── CC status, channel 0
│    │    └───────────────────────── MSB value (1 = Bank B)
│    └──────────────────────────── CC 0 (MSB)
└─────────────────────────────── CC status, channel 0
```

### How to Check Logs
```bash
# SSH into Pi
ssh mind@10.0.0.56

# Monitor MIDI log
tail -f ~/.battlestations/midi.log

# Look for:
# - PROGRAM_CHANGE entries with correct channel and program
# - RAW_SEND with correct byte count (2 or 8)
# - No SEND_ERROR entries
```

---

## 🚨 If Something Goes Wrong

### Build Fails Locally (WSL)
✓ Check if you have ALSA: `dpkg -l | grep alsa` or `pkg-config --list-all | grep alsa`
✓ Normal! Likely missing ALSA dev libs
✓ Solution: Use `--no-default-features` or just deploy with `./deploy.sh` (Pi has ALSA)

### Build Fails on Pi
✓ SSH to Pi: `ssh mind@10.0.0.56`
✓ Activate environment: `source /udata/battlestations-build/env.sh`
✓ Verify Rust: `rustc --version && cargo --version`
✓ Check project: `cd /home/mind && ls -la Cargo.toml`
✓ Check space: `df -h` (need ~500MB for build)
✓ Check if previous build locked: `ps aux | grep cargo`

### MIDI Not Working After Deploy
✓ Check configuration YAML syntax (run with `--help` to validate)
✓ Check device channel numbers (1-indexed in YAML)
✓ Check patch names match exactly
✓ Monitor log: `tail -f ~/.battlestations/midi.log`
✓ Look for SEND_ERROR entries in log
✓ Verify MIDI cable connections on hardware

### Wrong Patches Selecting
✓ Check MIDI log shows correct PC value
✓ Check device receives message (should be indicated in log)
✓ Check bank_msb/bank_lsb values in YAML
✓ Verify values match device manual
✓ For Roland: Usually bank 0 = A, 1 = B, 2 = C, 3 = D

---

## 📚 Documentation to Review

**Before Deploying:**
- `PHASE_4_BANK_SELECT_SUMMARY.md` - Latest feature status
- `BUILD_AND_DEPLOY_GUIDE.md` - Detailed build/deploy info
- `TESTING_PLAN.md` - How to verify deployment works

**For MIDI Issues:**
- `BANK_SELECT_IMPLEMENTATION.md` - Technical details
- `MIDI_SEQUENCE_REFERENCE.md` - Exact MIDI byte formats
- `CONFIG_STRUCTURE.md` - Configuration schema details

**Reference:**
- `.session-artifacts/QUICK_REFERENCE.md` - Quick lookup
- `.session-artifacts/MIDI_SEQUENCE_REFERENCE.md` - Byte sequences

---

## 🎯 Typical Session Workflow

### Session Goal: "Deploy changes to Pi"
1. ✓ Make code changes locally
2. ✓ Run `cargo check --no-default-features` to verify syntax
3. ✓ Run `./deploy.sh` (single command, handles everything)
4. ✓ Monitor build progress (shows in terminal)
5. ✓ Binary ready after build completes
6. ✓ Run via `ssh mind@10.0.0.56 ./target/release/battlestations`

### Session Goal: "Debug MIDI issue"
1. ✓ Check MIDI log on Pi: `tail -f ~/.battlestations/midi.log`
2. ✓ Look at bytes being sent (compare to MIDI_SEQUENCE_REFERENCE.md)
3. ✓ Check YAML configuration
4. ✓ Verify channel and program numbers
5. ✓ Make fixes locally
6. ✓ Deploy with `./deploy.sh`

### Session Goal: "Add new MIDI device"
1. ✓ Add device to `examples/midi-devices.yaml`
2. ✓ Define patches with names, programs, banks
3. ✓ Add to arrangement in song YAML
4. ✓ Run locally: `cargo check --no-default-features`
5. ✓ Deploy with `./deploy.sh`
6. ✓ Test on Pi with MIDI device connected

---

## ✅ Pre-Deployment Checklist

Before running `./deploy.sh`:
- [ ] All code changes committed (`git status` shows clean)
- [ ] Recent changes make sense (review git diff)
- [ ] YAML configurations are syntactically valid
- [ ] Device channels are 1-indexed (1-16)
- [ ] Patch names in arrangements match device YAML
- [ ] No TODO comments left in code
- [ ] Ready to test on actual hardware

---

## 🚀 The Deploy Command (Memorize This)

```bash
./deploy.sh
```

That's it. Seriously. Don't overthink it.

The script will:
1. Create tarball of source
2. SSH into Pi
3. Extract source
4. Build with `cargo build --release --features midi`
5. Report success with binary size and location
6. Show you how to run it

Just. Use. The. Script.
