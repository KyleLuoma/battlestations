#!/bin/bash
# Sync config files to Raspberry Pi (without rebuilding)
#
# This script transfers only the config/ directory to the Pi,
# allowing quick iteration on config changes without rebuilding the app.
#
# Usage: ./sync-config.sh [host]
# Example: ./sync-config.sh mind@10.0.0.56
#
# Options:
#   --dry-run     Show what would be transferred without actually copying
#   --verbose     Show detailed file list
#   --help        Show this message

set -e

DRY_RUN=false
VERBOSE=false
HOST="mind@10.0.0.56"

# Parse options
while [[ $# -gt 0 ]]; do
    case $1 in
        --dry-run) DRY_RUN=true; shift ;;
        --verbose) VERBOSE=true; shift ;;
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
CYAN='\033[0;36m'
NC='\033[0m' # No Color

echo -e "${BLUE}╔════════════════════════════════════════════════╗${NC}"
echo -e "${BLUE}║  Battlestations Config Sync Script              ║${NC}"
echo -e "${BLUE}╚════════════════════════════════════════════════╝${NC}"
echo ""
echo -e "Target Host:     ${YELLOW}$HOST${NC}"
echo -e "Source:          ${YELLOW}./config/${NC}"
echo -e "Destination:     ${YELLOW}~/config/${NC}"
echo ""

if [ "$DRY_RUN" = true ]; then
    echo -e "${YELLOW}[MODE] Dry-run (preview only, no actual transfer)${NC}"
    echo ""
fi

# Check if config directory exists
if [ ! -d "config" ]; then
    echo -e "${RED}[ERROR] config/ directory not found!${NC}"
    echo "Make sure you're in the battlestations project root."
    exit 1
fi

# Count files
TOTAL_FILES=$(find config -type f | wc -l)
TOTAL_SIZE=$(du -sh config | cut -f1)

echo -e "Files to sync:   ${CYAN}$TOTAL_FILES files${NC}"
echo -e "Total size:      ${CYAN}$TOTAL_SIZE${NC}"
echo ""

# Show file list if verbose
if [ "$VERBOSE" = true ]; then
    echo -e "${CYAN}Files to be synced:${NC}"
    find config -type f | sort | sed 's/^/  /'
    echo ""
fi

# Perform sync with rsync (dry-run if requested)
if [ "$DRY_RUN" = true ]; then
    echo -e "${YELLOW}[PREVIEW] Files that would be synced:${NC}"
    echo ""
    rsync -avz --dry-run config/ "$HOST:~/config/" 2>/dev/null | grep -E "^config/" || true
    echo ""
    echo -e "${YELLOW}To actually sync, run:${NC}"
    echo -e "  ${CYAN}./sync-config.sh $HOST${NC}"
    exit 0
fi

# Actual sync using tar (simple, reliable)
echo -e "${GREEN}[1/2] Syncing config files to Raspberry Pi...${NC}"
echo ""

TEMP_TAR="/tmp/battlestations-config-$$.tar.gz"
tar czf "$TEMP_TAR" config/

scp "$TEMP_TAR" "$HOST:/tmp/" > /dev/null 2>&1
ssh "$HOST" "cd ~ && tar xzf /tmp/$(basename $TEMP_TAR) && rm /tmp/$(basename $TEMP_TAR)" > /dev/null 2>&1

rm "$TEMP_TAR"
echo -e "      ${GREEN}✓ Config transferred via tar${NC}"

echo ""
echo -e "${GREEN}[2/2] Verification...${NC}"

# Verify sync was successful by checking file count
REMOTE_FILES=$(ssh "$HOST" "find ~/config -type f 2>/dev/null | wc -l" 2>/dev/null || echo "0")

if [ "$REMOTE_FILES" -eq "$TOTAL_FILES" ]; then
    echo -e "      ${GREEN}✓ All $TOTAL_FILES files synced successfully${NC}"
    echo ""
    echo -e "${GREEN}✅ Config sync complete!${NC}"
    echo ""
    echo "Next step:"
    echo -e "  ${YELLOW}Kill and restart the app:${NC}"
    echo -e "    ${CYAN}ssh $HOST${NC}"
    echo -e "    ${CYAN}# Kill current instance with Ctrl+C${NC}"
    echo -e "    ${CYAN}./target/release/battlestations ~/config/sets/set.yaml${NC}"
    echo ""
    echo "Or restart directly:"
    echo -e "  ${YELLOW}ssh $HOST 'pkill -f battlestations; sleep 1; ./target/release/battlestations ~/config/sets/set.yaml'${NC}"
else
    echo -e "      ${YELLOW}⚠ Warning: File count mismatch${NC}"
    echo -e "         Local:  $TOTAL_FILES files"
    echo -e "         Remote: $REMOTE_FILES files"
    echo ""
    echo "This might be okay if rsync filtered some files."
    echo "Verify manually with:"
    echo -e "  ${CYAN}find ~/config -type f | wc -l${NC}"
fi
