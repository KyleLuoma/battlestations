#!/bin/bash
# Deploy midi_test binary to Raspberry Pi
# Usage: ./deploy_midi_test.sh [--remote user@host]

set -e

REMOTE_USER="mind"
REMOTE_HOST="10.0.0.56"
REMOTE="${REMOTE_USER}@${REMOTE_HOST}"

# Parse arguments
while [[ $# -gt 0 ]]; do
    case $1 in
        --remote)
            REMOTE="$2"
            shift 2
            ;;
        *)
            echo "Unknown option: $1"
            exit 1
            ;;
    esac
done

echo "=== Building midi_test for Raspberry Pi ==="
echo "Remote: $REMOTE"
echo ""

# Build on remote
ssh "$REMOTE" << 'EOF'
set -e
echo "Pulling latest code from git..."
cd ~
git pull origin main 2>&1 | head -15

echo ""
echo "Building midi_test on Pi..."
source /udata/battlestations-build/env.sh
cargo build --release --bin midi_test 2>&1 | tail -10
BINARY_PATH="target/aarch64-unknown-linux-gnu/release/midi_test"
if [ -f "$BINARY_PATH" ]; then
    echo "✓ Build successful"
    echo "Binary size: $(du -h $BINARY_PATH | cut -f1)"
    echo "Location: $BINARY_PATH"
    echo ""
    echo "Quick start:"
    echo "  ./$BINARY_PATH list                      # List MIDI ports"
    echo "  ./$BINARY_PATH 1 interactive             # Interactive mode"
    echo "  ./$BINARY_PATH 1 pc 1 32                 # Send program change"
else
    echo "✗ Build failed"
    exit 1
fi
EOF

echo ""
echo "=== Build Complete ==="
echo ""
echo "To use on the Pi:"
echo "  ssh $REMOTE"
echo "  cd /home/mind/battlestations"
echo "  ./target/aarch64-unknown-linux-gnu/release/midi_test list"
echo "  ./target/aarch64-unknown-linux-gnu/release/midi_test 1 interactive"
echo ""
echo "Or create a symlink for easy access:"
echo "  ssh $REMOTE ln -sf /home/mind/battlestations/target/aarch64-unknown-linux-gnu/release/midi_test /usr/local/bin/midi_test"
