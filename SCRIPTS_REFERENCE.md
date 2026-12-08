# Battlestations Scripts Reference

Quick reference for available scripts and when to use them.

## Scripts Overview

| Script | Purpose | Time | Use For |
|--------|---------|------|---------|
| `deploy.sh` | Full build & deploy | 8-10 min | Code changes, initial setup |
| `sync-config.sh` | Config sync only | 5 sec | Song edits, MIDI patches, themes |
| `test_validation.sh` | Run test suite | 1-2 min | Verify code quality locally |

---

## deploy.sh - Full Build & Deploy

**When to use**: Code changes, bug fixes, production deployment

```bash
# Default: rebuild on Pi
./deploy.sh

# Custom host
./deploy.sh user@custom-host

# Transfer existing binary (don't rebuild)
./deploy.sh --transfer-only

# Build on Pi without transferring
./deploy.sh --rebuild-only
```

**What it does**:
1. Compresses entire source code
2. Transfers to Raspberry Pi
3. Builds release binary on Pi
4. Verifies binary size/integrity

**Time**: 8-10 minutes

---

## sync-config.sh - Config Only Sync ⚡

**When to use**: Song edits, MIDI device changes, theme colors, setlist updates

```bash
# Default: sync to mind@10.0.0.56
./sync-config.sh

# Custom host
./sync-config.sh user@custom-host

# Preview changes (dry-run)
./sync-config.sh --dry-run

# Show detailed file list
./sync-config.sh --verbose

# Preview with details
./sync-config.sh --verbose --dry-run
```

**What it does**:
1. Compresses `config/` directory
2. Transfers via scp
3. Extracts on Pi
4. Verifies file count

**Time**: 5 seconds

**Speed Comparison**:
- `deploy.sh`: 8-10 minutes (full rebuild)
- `sync-config.sh`: 5 seconds (config only)
- **Improvement**: 100x faster! ⚡

---

## test_validation.sh - Local Testing

**When to use**: Before committing code, verifying quality

```bash
./test_validation.sh
```

**What it does**:
1. Runs `cargo test` (unit tests)
2. Runs `cargo fmt --check` (formatting)
3. Runs `cargo clippy` (linting)
4. Reports results

**Time**: 1-2 minutes

---

## Development Workflow

### Quick Iteration (Config Changes)

```bash
# 1. Edit config
nano config/songs/my-song.yaml

# 2. Sync to Pi (5 seconds!)
./sync-config.sh

# 3. Restart app on Pi
ssh mind@10.0.0.56 'pkill -f battlestations; sleep 1; ./target/release/battlestations ~/config/sets/set.yaml'

# 4. Test changes immediately
# (app restarted with new config)
```

### Code Development Cycle

```bash
# 1. Make code changes
nano src/main.rs

# 2. Run local tests
./test_validation.sh

# 3. Fix any issues

# 4. Full build & deploy when ready
./deploy.sh

# 5. Test on Pi
ssh mind@10.0.0.56 './target/release/battlestations ~/config/sets/set.yaml'
```

### Production Deployment

```bash
# 1. Make all code changes
# 2. Update config as needed
# 3. Run full test suite
./test_validation.sh

# 4. Full build and deploy
./deploy.sh

# 5. Verify binary on Pi
ssh mind@10.0.0.56 'ls -lh ./target/release/battlestations'
```

---

## Tips for Fast Development

### Create a Restart Alias

Add to `~/.bashrc` or `~/.zshrc`:

```bash
alias pi-restart='ssh mind@10.0.0.56 "pkill -f battlestations; sleep 1; ./target/release/battlestations ~/config/sets/set.yaml"'
alias pi-sync-restart='./sync-config.sh && pi-restart'
```

Then use:

```bash
# Just sync and restart in one command
pi-sync-restart
```

### Combine Edit & Sync

```bash
# Edit and sync in one line
nano config/songs/song.yaml && ./sync-config.sh && pi-restart
```

### Preview Before Syncing

```bash
# See what will be transferred
./sync-config.sh --verbose --dry-run

# Then actually sync
./sync-config.sh
```

---

## Common Tasks

### Edit a Song

```bash
nano config/songs/my-song.yaml
./sync-config.sh
pi-restart
```

### Change MIDI Patches

```bash
nano config/midi-devices.yaml
./sync-config.sh
pi-restart
```

### Update Theme Colors

```bash
nano config/themes/theme.yaml
./sync-config.sh
pi-restart
```

### Add New Song to Setlist

```bash
nano config/sets/set.yaml
./sync-config.sh
pi-restart
```

### Code Change (new feature)

```bash
nano src/main.rs
./test_validation.sh      # local test
./deploy.sh               # build and deploy
pi-restart
```

---

## Script Options Summary

### deploy.sh
```
./deploy.sh [host] [options]

Options:
  --rebuild-only    Build on Pi without transferring
  --transfer-only   Transfer existing binary (no rebuild)
  --help           Show help
```

### sync-config.sh
```
./sync-config.sh [host] [options]

Options:
  --dry-run   Preview changes without transferring
  --verbose   Show detailed file list
  --help      Show help
```

### test_validation.sh
```
./test_validation.sh

No options (just runs tests)
```

---

## Troubleshooting

### "Command not found"

Make sure scripts are executable and you're in project root:

```bash
cd ~/battlestations
ls -la deploy.sh sync-config.sh test_validation.sh
# Should show: -rwxr-xr-x (executable)

# If not, make executable:
chmod +x *.sh
```

### SSH Connection Issues

```bash
# Test connection
ssh mind@10.0.0.56 'echo OK'

# If fails:
# 1. Check host is reachable
ping 10.0.0.56

# 2. Reset SSH key
ssh-keygen -R 10.0.0.56

# 3. Try with explicit user
./sync-config.sh mind@10.0.0.56
```

### Config Sync Verification

```bash
# After sync, verify files on Pi
ssh mind@10.0.0.56 'find ~/config -type f | sort'

# Count files
ssh mind@10.0.0.56 'find ~/config -type f | wc -l'
```

---

## Performance Comparison

```
Task: Edit 5 songs and test on Pi

Old Workflow (deploy.sh only):
  - Edit song 1 → build (8m) → test
  - Edit song 2 → build (8m) → test
  - Edit song 3 → build (8m) → test
  - Edit song 4 → build (8m) → test
  - Edit song 5 → build (8m) → test
  Total: ~40 minutes ⏱️

New Workflow (sync-config.sh):
  - Edit song 1 → sync (5s) → test
  - Edit song 2 → sync (5s) → test
  - Edit song 3 → sync (5s) → test
  - Edit song 4 → sync (5s) → test
  - Edit song 5 → sync (5s) → test
  Total: ~2 minutes ⚡

Speed Improvement: 20x faster!
```

---

## See Also

- [CONFIG_STRUCTURE.md](CONFIG_STRUCTURE.md) - Config directory and file format guide
- [SYNC_CONFIG_GUIDE.md](SYNC_CONFIG_GUIDE.md) - Detailed sync-config.sh guide
- [README.md](README.md) - Project overview

---

**Last Updated**: Dec 8, 2026  
**Status**: All scripts tested and working ✅
