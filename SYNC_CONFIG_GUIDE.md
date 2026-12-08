# Config Sync Script Guide

The `sync-config.sh` script allows you to quickly sync configuration changes to your Raspberry Pi without rebuilding the entire application.

## Purpose

When developing locally, you may want to:
- Edit song definitions
- Adjust MIDI device mappings
- Change theme colors
- Modify setlists

Instead of running the full `deploy.sh` (which rebuilds the app), use `sync-config.sh` to transfer only config files in seconds.

## Workflow

### 1. Edit Locally

Make changes to your config files in the development machine:

```bash
# Edit a song
nano config/songs/when-you-were-young-multi.yaml

# Edit device config
nano config/midi-devices.yaml

# Edit theme colors
nano config/themes/theme.yaml

# Or make batch changes
# (edit multiple files in your editor)
```

### 2. Sync to Raspberry Pi

```bash
# Sync with default host (mind@10.0.0.56)
./sync-config.sh

# Or specify a different host
./sync-config.sh user@192.168.1.100
```

### 3. Restart Application

The easiest way to restart:

```bash
# Option 1: SSH and restart manually
ssh mind@10.0.0.56
# Kill the app (Ctrl+C if running in foreground)
# or use: pkill -f battlestations
# Start it again
./target/release/battlestations ~/config/sets/set.yaml
```

```bash
# Option 2: Remote restart (one command)
ssh mind@10.0.0.56 'pkill -f battlestations; sleep 1; ./target/release/battlestations ~/config/sets/set.yaml'
```

```bash
# Option 3: Use the helper command printed by sync-config.sh
# Just copy and paste the suggested command
```

## Usage

### Basic Usage

```bash
./sync-config.sh
```

Syncs `config/` to Pi at default location (`mind@10.0.0.56:~/config/`)

### With Custom Host

```bash
./sync-config.sh user@custom-pi.local
./sync-config.sh 192.168.1.50
./sync-config.sh root@10.0.0.56
```

### Dry-Run (Preview)

```bash
./sync-config.sh --dry-run
```

Shows what would be synced without actually transferring files.

### Verbose Mode

```bash
./sync-config.sh --verbose
```

Shows detailed file list being synced.

### Combine Options

```bash
./sync-config.sh --verbose --dry-run
```

Preview with detailed file list (useful for checking what will be transferred).

## Options

| Option | Effect |
|--------|--------|
| `--dry-run` | Preview files without transferring |
| `--verbose` | Show detailed file list |
| `--help` | Show help message |

## Examples

### Complete Workflow

```bash
# 1. Edit a song locally
nano config/songs/my-song.yaml

# 2. Preview what will be synced
./sync-config.sh --dry-run

# 3. Actually sync
./sync-config.sh

# 4. Restart the app on Pi
ssh mind@10.0.0.56 'pkill -f battlestations; sleep 1; ./target/release/battlestations ~/config/sets/set.yaml'

# 5. Done! Changes take effect
```

### Add a New Song

```bash
# 1. Create new song file
nano config/songs/new-song.yaml

# 2. Edit setlist to reference it
nano config/sets/set.yaml

# 3. Sync both changes
./sync-config.sh --verbose

# 4. Restart app
ssh mind@10.0.0.56 'pkill -f battlestations; ./target/release/battlestations ~/config/sets/set.yaml'
```

### Update MIDI Devices

```bash
# 1. Add new device or patch
nano config/midi-devices.yaml

# 2. Preview changes
./sync-config.sh --dry-run

# 3. Sync
./sync-config.sh

# 4. Load a song with the new device to test
ssh mind@10.0.0.56 './target/release/battlestations ~/config/sets/set.yaml'
```

## How It Works

1. **Tar Compression**: Creates compressed archive of `config/` directory
2. **SCP Transfer**: Sends tarball to Pi via SSH
3. **Extraction**: Pi extracts files to `~/config/`
4. **Verification**: Script confirms all files transferred successfully

### File Count

The script displays:
- Number of files being synced
- Total size
- Detailed list (with `--verbose`)

### Verification

After syncing, the script verifies:
- All files were transferred
- File count matches local count
- Reports any issues

## Troubleshooting

### "Cannot connect to host"

```
ssh: Could not resolve hostname...
```

**Solution**: 
- Check host is reachable: `ping 10.0.0.56`
- Verify SSH key setup: `ssh-keygen -R 10.0.0.56`
- Try with explicit user: `./sync-config.sh mind@10.0.0.56`

### "Config directory not found"

```
[ERROR] config/ directory not found!
```

**Solution**:
- Run from project root: `cd /path/to/battlestations`
- Verify structure: `ls config/`

### "File count mismatch"

```
Warning: File count mismatch
```

**Solution**:
- Usually harmless (rsync filtered some files)
- Verify manually: `ssh mind@10.0.0.56 'find ~/config -type f | wc -l'`

### Changes Not Taking Effect

If app is still showing old config:

```bash
# 1. Kill the running app
ssh mind@10.0.0.56 'pkill -f battlestations'

# 2. Wait a moment
sleep 1

# 3. Restart with new config
ssh mind@10.0.0.56 './target/release/battlestations ~/config/sets/set.yaml'
```

## Comparison: deploy.sh vs sync-config.sh

| Task | Use Script | Time |
|------|-----------|------|
| Full rebuild | `deploy.sh` | 8+ minutes |
| Fix bug in code | `deploy.sh` | 8+ minutes |
| Edit song | `sync-config.sh` | 5 seconds |
| Change device patches | `sync-config.sh` | 5 seconds |
| Update theme colors | `sync-config.sh` | 5 seconds |
| Fix MIDI routing | `sync-config.sh` | 5 seconds |

## Tips & Best Practices

### Quick Restart

Create a shell alias for fast restarts:

```bash
# Add to ~/.bashrc or ~/.zshrc
alias pi-restart='ssh mind@10.0.0.56 "pkill -f battlestations; sleep 1; ./target/release/battlestations ~/config/sets/set.yaml"'

# Then just type:
pi-restart
```

### Two-Step Edit & Sync

```bash
# Edit and sync in one line
nano config/songs/my-song.yaml && ./sync-config.sh
```

### Batch Config Updates

```bash
# Edit multiple files, then sync once
nano config/midi-devices.yaml
nano config/songs/*.yaml
# ... make all changes ...
./sync-config.sh  # sync everything at once
```

### Preview Large Changes

```bash
# Before making many changes:
git diff config/

# After changes, verify what will sync:
./sync-config.sh --verbose --dry-run

# Sync when ready
./sync-config.sh
```

## Integration with Development Workflow

### Recommended Setup

1. **Local Development**:
   - Edit files in your favorite editor
   - Use `sync-config.sh` for quick testing

2. **Git Workflow**:
   ```bash
   git add config/
   git commit -m "Update song config"
   ./sync-config.sh
   pi-restart  # (alias from above)
   ```

3. **Deployment**:
   - Final version committed to git
   - Use `deploy.sh` for production deployment
   - Use `sync-config.sh` for development iterations

## Related Scripts

- **`deploy.sh`** - Full build and deployment (includes code rebuild)
- **`sync-config.sh`** - Config-only sync (this script)
- **`test_validation.sh`** - Run test suite locally

## See Also

- [CONFIG_STRUCTURE.md](CONFIG_STRUCTURE.md) - Config directory and file format guide
- [README.md](README.md) - Project overview and quick start
- [ADMIN_REFACTORING_QUICK_REFERENCE.md](ADMIN_REFACTORING_QUICK_REFERENCE.md) - Config reorganization details
