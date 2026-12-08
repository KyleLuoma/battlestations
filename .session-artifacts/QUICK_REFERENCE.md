# Bank Select Implementation - Quick Reference

## What Was Done

Implemented MIDI Bank Select (CC0 MSB, CC32 LSB) support for multi-bank synthesizers like Roland RD-700 and Korg microKorg.

## Key Files Changed

| File | Change | Purpose |
|------|--------|---------|
| `src/midi.rs` | Added `program_change_with_bank()` | Generate CC0, CC32, Program Change sequence |
| `src/main.rs` | Updated `handle_program_change_for_song()` | Auto-patch now uses bank select if available |
| `src/main.rs` | Updated patch selection handlers | Manual selection (Enter, 1-9) uses bank select |
| `src/session.rs` | Changed PatchSelection to use full PatchInfo | Patch info includes bank data |
| `src/ui.rs` | Updated rendering for PatchInfo | Display patches with full data |

## Deployment Steps

1. **On Pi**: Build with MIDI support
   ```bash
   cd /home/mind/battlestations
   cargo build --release --features midi
   ```

2. **Run application**
   ```bash
   ./target/release/battlestations
   ```

3. **Monitor MIDI log**
   ```bash
   tail -f ~/.battlestations/midi.log
   ```

## Verification Checklist

- [ ] Application starts without errors
- [ ] MIDI log shows Bank Select messages for Roland
- [ ] MIDI log shows Program Change only for Korg (unless banks are added to YAML)
- [ ] Auto-patch on page load works
- [ ] Manual patch selection works with 'p' key
- [ ] Multi-device switching works (Left/Right arrows)
- [ ] 'p' key resends patches without errors

## Expected MIDI Output

**Roland (with bank select)**:
```
RAW_SEND: Sending 8 bytes [bytes: 0xB0 0x00 0x00 0xB0 0x20 0x00 0xC0 0x00]
                            CC0        CC32           Program Change
```

**Korg (without bank select)**:
```
RAW_SEND: Sending 2 bytes [bytes: 0xC2 0x20]
                            Program Change
```

## If Tests Fail

1. Check YAML has correct `bank_msb`/`bank_lsb` values
2. Check MIDI port connections
3. Check git log to see recent changes: `git log --oneline -5`
4. See TESTING_PLAN.md for detailed troubleshooting

## Configuration Example

```yaml
# midi-devices.yaml
devices:
  - id: rd700
    channel: 1  # Note: 1-indexed in YAML, converted to 0-indexed in protocol
    patches:
      - name: "Pad"
        program: 0
        bank_msb: 0  # Required for bank select
        bank_lsb: 0  # Required for bank select
      - name: "String"
        program: 10
        bank_msb: 1  # Different bank
        bank_lsb: 0
  
  - id: korg
    channel: 2
    patches:
      - name: "Pad"
        program: 32
        # bank_msb/bank_lsb optional - omit for simple devices
```

## Commits to Review

- `aa37d8f` - Main implementation
- `450b5ba` - Documentation
- `5818b56` - Summary and sign-off

## Documentation Files

- `PHASE_4_BANK_SELECT_SUMMARY.md` - Overall status and completion
- `BANK_SELECT_IMPLEMENTATION.md` - Technical implementation details
- `TESTING_PLAN.md` - Detailed test cases and procedures

## Key Points

1. **No YAML changes needed** - Existing structure supports banks
2. **Backward compatible** - Devices without bank info still work
3. **Auto-fallback** - Checks for bank_msb/bank_lsb and uses accordingly
4. **Multi-device** - Both Roland and Korg work simultaneously
5. **Full integration** - Works with auto-patch and manual selection

## Questions?

Review the documentation files above. They contain comprehensive technical details, flow diagrams, and test procedures.
