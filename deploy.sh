#!/bin/bash
# Deploy script for Battlestations to Raspberry Pi
#
# CONSOLIDATED BUILD ENVIRONMENT (December 2024)
# This script deploys to the standard Pi location: /home/mind/
#
# Usage: ./deploy.sh [host]
# Example: ./deploy.sh mind@10.0.0.56
#
# Options:
#   --rebuild-only    Build on Pi without transferring
#   --transfer-only   Transfer existing binary (don't rebuild)
#   --help           Show this message

set -e

HOST="${1:-mind@10.0.0.56}"
REBUILD_ONLY=false
TRANSFER_ONLY=false

# Parse options
while [[ $# -gt 0 ]]; do
    case $1 in
        --rebuild-only) REBUILD_ONLY=true; shift ;;
        --transfer-only) TRANSFER_ONLY=true; shift ;;
        --help) 
            head -n 15 "$0"
            exit 0
            ;;
        *) HOST="$1"; shift ;;
    esac
done

# Color output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

echo -e "${BLUE}╔════════════════════════════════════════════════╗${NC}"
echo -e "${BLUE}║  Battlestations Deploy Script (Consolidated)   ║${NC}"
echo -e "${BLUE}╚════════════════════════════════════════════════╝${NC}"
echo ""
echo -e "Target Host:     ${YELLOW}$HOST${NC}"
echo -e "Project Root:    ${YELLOW}/home/mind/${NC}"
echo -e "Build Location:  ${YELLOW}/home/mind/target/release/${NC}"
echo -e "Rust Tools:      ${YELLOW}/udata/battlestations-build/${NC}"
echo ""

# Check if we're building locally or transferring
if [ "$REBUILD_ONLY" = true ]; then
    echo -e "${YELLOW}[MODE] Rebuild-only (no transfer)${NC}"
    TRANSFER_ONLY=false
elif [ "$TRANSFER_ONLY" = true ]; then
    echo -e "${YELLOW}[MODE] Transfer-only (no rebuild)${NC}"
    REBUILD_ONLY=false
else
    # Default: rebuild on Pi (safest option)
    # Only transfer if explicitly requested with --transfer-only
    echo -e "${YELLOW}[MODE] Rebuild on Pi${NC}"
    REBUILD_ONLY=true
fi

echo ""

# PHASE 1: Transfer existing binary (if applicable)
if [ "$TRANSFER_ONLY" = true ]; then
    echo -e "${GREEN}[1/2] Locating binary...${NC}"
    
    if [ -f "target/aarch64-unknown-linux-gnu/release/battlestations" ]; then
        BINARY="target/aarch64-unknown-linux-gnu/release/battlestations"
        EDITOR_BINARY="target/aarch64-unknown-linux-gnu/release/battlestations-editor"
        echo -e "      ${GREEN}✓ Found ARM64 build: $BINARY${NC}"
    elif [ -f "target/release/battlestations" ]; then
        BINARY="target/release/battlestations"
        EDITOR_BINARY="target/release/battlestations-editor"
        echo -e "      ${YELLOW}⚠ Found x86_64 build (may not work on Pi)${NC}"
    else
        echo -e "${RED}[ERROR] No binary found!${NC}"
        echo ""
        echo "Options:"
        echo "  1. Build locally: cargo build --release --target aarch64-unknown-linux-gnu"
        echo "  2. Build on Pi:   ./deploy.sh $HOST --rebuild-only"
        echo "  3. Manual build:"
        echo "     ssh $HOST"
        echo "     source /udata/battlestations-build/env.sh"
        echo "     cd /home/mind"
        echo "     cargo build --release"
        exit 1
    fi
    
    echo -e "${GREEN}[2/2] Transferring to $HOST...${NC}"
    
    if [ ! -f "$EDITOR_BINARY" ]; then
        echo -e "${RED}[ERROR] Editor binary not found at $EDITOR_BINARY${NC}"
        exit 1
    fi
    scp "$BINARY" "$EDITOR_BINARY" "$HOST:/home/mind/target/release/"
    
    echo -e "      ${GREEN}✓ Binary transferred${NC}"
    
    echo ""
    echo -e "${GREEN}✅ Deploy complete!${NC}"
    echo ""
    echo "To run:"
    echo -e "  ${YELLOW}ssh $HOST${NC}"
    echo -e "  ${YELLOW}./target/release/battlestations config/sets/set.yaml${NC}"
    echo -e "  ${YELLOW}./target/release/battlestations-editor --help${NC}"
    exit 0
fi

# PHASE 2: Rebuild on Pi
echo -e "${GREEN}[1/3] Syncing source code to Raspberry Pi...${NC}"

# Create a temporary tarball of source code (faster than scp'ing individual files)
# Exclude: build artifacts, git metadata, and lock files
TEMP_TAR="/tmp/battlestations-src-$$.tar.gz"
tar czf "$TEMP_TAR" \
  --exclude='target' \
  --exclude='.git' \
  --exclude='Cargo.lock' \
  .

# Transfer and extract on Pi
scp "$TEMP_TAR" "$HOST:/tmp/"
ssh "$HOST" "cd /home/mind && rm -rf * && tar xzf /tmp/$(basename $TEMP_TAR) && rm /tmp/$(basename $TEMP_TAR)"

# Clean up local temp file
rm "$TEMP_TAR"

echo -e "      ${GREEN}✓ Source code synced${NC}"
echo ""

echo -e "${GREEN}[2/3] Building on Raspberry Pi...${NC}"
echo ""

ssh "$HOST" << EOSSH
set -e

# Verify we're in the right place
if [ ! -f /home/mind/Cargo.toml ]; then
    echo "Error: Cargo.toml not found in /home/mind/"
    exit 1
fi

# Activate Rust environment
echo "  Activating Rust environment..."
source /udata/battlestations-build/env.sh

# Verify Rust is available
echo "  Verifying Rust toolchain..."
rustc --version | head -1 | sed 's/^/    /'
cargo --version | head -1 | sed 's/^/    /'

# Navigate to project
cd /home/mind

# Show build start
echo ""
echo "  Starting build..."
BUILD_START=\$(date +%s)

# Build release binary
cargo build --release --features midi 2>&1 | tail -5

# Calculate build time
BUILD_END=\$(date +%s)
BUILD_TIME=\$((BUILD_END - BUILD_START))
BUILD_MINS=\$((BUILD_TIME / 60))

# Verify binaries exist
if [ ! -f target/release/battlestations ]; then
    echo "Error: Binary not found after build!"
    exit 1
fi
if [ ! -f target/release/battlestations-editor ]; then
    echo "Error: Editor binary not found!"
    exit 1
fi

# Show completion
BINARY_SIZE=\$(du -h target/release/battlestations | cut -f1)
echo ""
echo "  ✓ Build complete in \${BUILD_MINS}m (Binary: \$BINARY_SIZE)"
EOSSH

echo -e "${GREEN}[3/3] Verification...${NC}"

# Verify binary exists on Pi
ssh "$HOST" "ls -lh /home/mind/target/release/battlestations /home/mind/target/release/battlestations-editor" | sed 's/^/  /'

echo ""
echo -e "${GREEN}✅ Deploy complete!${NC}"
echo ""
echo "To run:"
echo -e "  ${YELLOW}ssh $HOST${NC}"
echo -e "  ${YELLOW}./target/release/battlestations config/sets/set.yaml${NC}"
echo ""
echo "Or directly:"
echo -e "  ${YELLOW}ssh $HOST /home/mind/target/release/battlestations config/sets/set.yaml${NC}"
echo ""
echo "Editor:"
echo -e "  ${YELLOW}See deploy/README.md for the systemd service and token setup.${NC}"
