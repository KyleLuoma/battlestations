#!/bin/bash
# Deploy script for Battlestations to Raspberry Pi
# Usage: ./deploy.sh [host] [binary_path]
# Example: ./deploy.sh mind@10.0.0.56 ~/battlestations/bin/

set -e

HOST="${1:-mind@10.0.0.56}"
DEPLOY_DIR="${2:-~/battlestations/bin/}"

# Color output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

echo -e "${YELLOW}=== Battlestations Deploy Script ===${NC}"
echo "Target Host: $HOST"
echo "Deploy Directory: $DEPLOY_DIR"
echo ""

# Check if we're building locally or transferring
if [ -d "target/release" ] || [ -d "target/aarch64-unknown-linux-gnu/release" ]; then
    echo -e "${GREEN}[1/3] Found local build artifacts${NC}"
    
    # Look for the binary
    if [ -f "target/aarch64-unknown-linux-gnu/release/battlestations" ]; then
        BINARY="target/aarch64-unknown-linux-gnu/release/battlestations"
        echo -e "${GREEN}[2/3] Using ARM64 build: $BINARY${NC}"
    elif [ -f "target/release/battlestations" ]; then
        BINARY="target/release/battlestations"
        echo -e "${YELLOW}[2/3] Using x86_64 build (may not work on Pi): $BINARY${NC}"
    else
        echo -e "${RED}[ERROR] No binary found in target/release or target/aarch64-unknown-linux-gnu/release${NC}"
        echo ""
        echo "You can build locally with:"
        echo "  cargo build --release --target aarch64-unknown-linux-gnu"
        echo ""
        echo "Or rebuild on the Pi:"
        echo "  ssh $HOST 'cd battlestations && cargo build --release'"
        exit 1
    fi
    
    # Verify the binary exists
    if [ ! -f "$BINARY" ]; then
        echo -e "${RED}[ERROR] Binary file not found: $BINARY${NC}"
        exit 1
    fi
    
    echo -e "${GREEN}[3/3] Deploying $BINARY to $HOST:$DEPLOY_DIR${NC}"
    
    # Create destination directory if it doesn't exist
    ssh "$HOST" "mkdir -p $DEPLOY_DIR" 2>/dev/null || true
    
    scp "$BINARY" "$HOST:$DEPLOY_DIR"
    
else
    echo -e "${YELLOW}[1/3] No local build found${NC}"
    echo -e "${YELLOW}[2/3] Rebuilding on Raspberry Pi...${NC}"
    
    # Build on the Pi directly
    ssh "$HOST" "
        cd battlestations || { echo 'Directory battlestations not found'; exit 1; }
        
        # Ensure Rust is available
        . ~/.cargo/env 2>/dev/null || true
        
        # Build release binary
        cargo build --release
        
        echo 'Build complete'
    "
    
    echo -e "${GREEN}[3/3] Build complete on $HOST${NC}"
fi

echo ""
echo -e "${GREEN}✅ Deploy complete!${NC}"
echo ""
echo "To run:"
echo "  ssh $HOST"
echo "  $DEPLOY_DIR/battlestations examples/set.yaml"
