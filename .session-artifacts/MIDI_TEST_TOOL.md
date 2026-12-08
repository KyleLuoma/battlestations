# MIDI Testing Tool - Quick Reference

A lightweight CLI tool for rapid MIDI protocol debugging without rebuilding the main application.

## Building

```bash
# From your dev machine:
cd /home/kyle/battlestations
./deploy_midi_test.sh
```

This automatically:
1. Syncs the latest code to the Pi
2. Builds the binary on the Pi
3. Verifies the build succeeded
4. Shows usage instructions

The binary will be at `~/target/release/midi_test` on the Pi

## Usage

**Quick one-liners from the Pi:**

```bash
cd ~
./target/release/midi_test list                    # List ports
./target/release/midi_test 1 pc 1 32               # Send PC to Roland
./target/release/midi_test 1 bank_select 1 0 0    # Bank select
./target/release/midi_test 1 interactive           # Interactive mode
```

Output:
```
Available MIDI output ports: 3
  Port 0: Midi Through:Midi Through Port-0 14:0
  Port 1: mio:mio MIDI 1 24:0
  Port 2: battlestations:battlestations-input 128:0
```

### Send Program Change
Send patch to Roland (channel 1) or Korg (channel 2):

```bash
midi_test 1 pc 1 32      # Port 1, Channel 1, Program 32
midi_test 1 pc 2 32      # Port 1, Channel 2, Program 32
```

Output:
```
SEND: Program Change - Channel 1 Program 32 [C0 20]
```

### Send Control Change
Test CC messages (bank MSB/LSB, volume, etc):

```bash
midi_test 1 cc 1 0 10    # Port 1, Channel 1, CC 0 (Bank MSB), Value 10
midi_test 1 cc 1 32 1    # Port 1, Channel 1, CC 32 (Bank LSB), Value 1
```

### Send Bank Select Sequence
Convenience command for the full bank select sequence (CC 0 MSB, CC 32 LSB):

```bash
midi_test 1 bank_select 1 0 1    # Port 1, Channel 1, MSB=0, LSB=1
```

Output:
```
Bank select sequence:
  CC 0 (MSB):  B0 00 00
  CC 32 (LSB): B0 20 01
SEND: [B0 00 00 B0 20 01]
```

### Send Raw Bytes
Full control - send exact byte sequences:

```bash
# Simple program change (Roland channel 1, program 32)
midi_test 1 raw 0xC0 0x20

# Bank select then program change (3 CC messages then PC)
midi_test 1 raw 0xB0 0x00 0x00 0xB0 0x20 0x01 0xC0 0x20
```

Accepts hex (0xHH) or decimal format.

## Interactive Mode

For rapid iteration, use interactive mode:

```bash
midi_test 1 interactive
```

Then type commands:
```
> pc 1 32          # Program change channel 1, program 32
> cc 1 0 10        # Control change channel 1, CC 0, value 10
> bank 1 0 1       # Bank select channel 1, MSB=0, LSB=1
> raw 0xC0 0x20    # Raw bytes
> help             # Show all commands
> quit             # Exit
```

## Debugging Roland RD-700

The Roland uses bank select (CC 0 for MSB, CC 32 for LSB) followed by program change.

**Expected sequence for bank 0, program 32:**

```bash
# Manual step-by-step
midi_test 1 cc 1 0 0        # Bank MSB = 0
midi_test 1 cc 1 32 0       # Bank LSB = 0
midi_test 1 pc 1 32         # Program = 32
```

Or all at once:
```bash
midi_test 1 raw 0xB0 0x00 0x00 0xB0 0x20 0x00 0xC0 0x20
```

**Troubleshooting:**

1. Check if bytes are sending: Look at logs with `tail -f ~/.battlestations/midi.log`
2. Verify port: Use `midi_test list` to find the correct port
3. Test on wrong channel: Try `midi_test 1 pc 2 32` to verify channel mapping
4. Try different banks: `midi_test 1 bank_select 1 1 0` (bank 1 instead of 0)

## Notes

- **Channels are 1-indexed** in the CLI (1-16) but converted to 0-15 internally
- **Port numbers** match the output from `midi_test list`
- Each command makes a new connection, so it's safe for one-off tests
- Interactive mode keeps a persistent connection for rapid testing
