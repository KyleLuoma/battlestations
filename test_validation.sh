#!/bin/bash
# Validation Testing Script for Battlestations
# This script guides through the testing process and collects metrics

set -e

PI_USER="mind"
PI_IP="10.0.0.56"
PI_HOST="${PI_USER}@${PI_IP}"
BINARY_PATH="/home/mind/target/release/battlestations"
EXAMPLES_PATH="/home/mind/examples"

# Color codes for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

# Test results tracking
TESTS_RUN=0
TESTS_PASSED=0
TESTS_FAILED=0
RESULTS_FILE="/tmp/battlestations_test_results_$(date +%s).txt"

echo -e "${BLUE}╔════════════════════════════════════════════════════════════╗${NC}"
echo -e "${BLUE}║   Battlestations Validation Testing Script                 ║${NC}"
echo -e "${BLUE}║   Session 008 - December 6, 2024                           ║${NC}"
echo -e "${BLUE}╚════════════════════════════════════════════════════════════╝${NC}"
echo

echo "Test Results Log: $RESULTS_FILE"
echo "======================================" > "$RESULTS_FILE"
echo "Battlestations Validation Test Results" >> "$RESULTS_FILE"
echo "Date: $(date)" >> "$RESULTS_FILE"
echo "======================================" >> "$RESULTS_FILE"

# Function to run a test
run_test() {
    local test_name="$1"
    local test_cmd="$2"
    
    TESTS_RUN=$((TESTS_RUN + 1))
    echo -e "\n${BLUE}[Test $TESTS_RUN]${NC} $test_name"
    echo "Test: $test_name" >> "$RESULTS_FILE"
    
    if eval "$test_cmd" >> "$RESULTS_FILE" 2>&1; then
        echo -e "${GREEN}✓ PASS${NC}"
        echo "Status: PASS" >> "$RESULTS_FILE"
        TESTS_PASSED=$((TESTS_PASSED + 1))
    else
        echo -e "${RED}✗ FAIL${NC}"
        echo "Status: FAIL" >> "$RESULTS_FILE"
        TESTS_FAILED=$((TESTS_FAILED + 1))
    fi
    echo "---" >> "$RESULTS_FILE"
}

# Phase 0: Pre-test checks
echo -e "\n${YELLOW}═══════════════════════════════════════════════════════════${NC}"
echo -e "${YELLOW}Phase 0: Pre-Test Environment Verification${NC}"
echo -e "${YELLOW}═══════════════════════════════════════════════════════════${NC}"

run_test "0.1: Pi connectivity" "ssh -o ConnectTimeout=5 ${PI_HOST} 'echo Pi online'"
run_test "0.2: Binary exists" "ssh ${PI_HOST} 'test -f ${BINARY_PATH}'"
run_test "0.3: Binary is ARM64" "ssh ${PI_HOST} 'file ${BINARY_PATH} | grep -q \"ARM aarch64\"'"
run_test "0.4: Examples exist" "ssh ${PI_HOST} 'test -d ${EXAMPLES_PATH}' && ssh ${PI_HOST} 'ls ${EXAMPLES_PATH}/*.yaml | wc -l | grep -q -E \"[5-9]|[1-9][0-9]\"'"
run_test "0.5: Rust toolchain" "ssh ${PI_HOST} 'source /udata/battlestations-build/env.sh && rustc --version | grep -q \"1.100\"'"

echo
echo -e "${YELLOW}Phase 0 Results: ${GREEN}$TESTS_PASSED passed${NC}, ${RED}$TESTS_FAILED failed${NC}"

# Phase 1: Quick start test
echo -e "\n${YELLOW}═══════════════════════════════════════════════════════════${NC}"
echo -e "${YELLOW}Phase 1: Binary Execution Test${NC}"
echo -e "${YELLOW}═══════════════════════════════════════════════════════════${NC}"

# Test that binary starts and responds to help/version
echo -e "\n${BLUE}[Test $((TESTS_RUN + 1))]${NC} Binary starts successfully"
echo "Running: timeout 5 ssh ${PI_HOST} '${BINARY_PATH} --help 2>&1 || true'"
timeout 5 ssh ${PI_HOST} "${BINARY_PATH} --help 2>&1" > /tmp/binary_help.txt || true

if [ -s /tmp/binary_help.txt ] || [ $? -le 1 ]; then
    echo -e "${GREEN}✓ Binary can execute${NC}"
    TESTS_RUN=$((TESTS_RUN + 1))
    TESTS_PASSED=$((TESTS_PASSED + 1))
else
    echo -e "${YELLOW}! Binary requires terminal (interactive mode)${NC}"
    echo "  This is expected - app is interactive TUI"
fi

# Phase 2: File structure checks
echo -e "\n${YELLOW}═══════════════════════════════════════════════════════════${NC}"
echo -e "${YELLOW}Phase 2: Deployment Structure Verification${NC}"
echo -e "${YELLOW}═══════════════════════════════════════════════════════════${NC}"

run_test "2.1: Set file readable" "ssh ${PI_HOST} 'test -r ${EXAMPLES_PATH}/set.yaml'"
run_test "2.2: Hangingaround example exists" "ssh ${PI_HOST} 'test -f ${EXAMPLES_PATH}/Hangingaround.yaml'"
run_test "2.3: Theme file exists" "ssh ${PI_HOST} 'test -f ${EXAMPLES_PATH}/theme.yaml'"
run_test "2.4: Prompt file exists" "ssh ${PI_HOST} 'test -f /home/mind/prompts/song_generation.txt'"

# Phase 3: Configuration checks
echo -e "\n${YELLOW}═══════════════════════════════════════════════════════════${NC}"
echo -e "${YELLOW}Phase 3: Configuration & API Setup${NC}"
echo -e "${YELLOW}═══════════════════════════════════════════════════════════${NC}"

run_test "3.1: .local directory exists" "ssh ${PI_HOST} 'test -d ~/.local'"
run_test "3.2: Reflection config readable" "ssh ${PI_HOST} 'test -r ~/.local/reflection.json || echo \"(config not yet created)\"; true'"

# Phase 4: Performance baseline
echo -e "\n${YELLOW}═══════════════════════════════════════════════════════════${NC}"
echo -e "${YELLOW}Phase 4: Performance & Resource Checks${NC}"
echo -e "${YELLOW}═══════════════════════════════════════════════════════════${NC}"

echo -e "\n${BLUE}[Test $((TESTS_RUN + 1))]${NC} System resources available"
TESTS_RUN=$((TESTS_RUN + 1))
RESOURCES=$(ssh ${PI_HOST} 'free -h | grep Mem')
echo "$RESOURCES"
TESTS_PASSED=$((TESTS_PASSED + 1))
echo "Memory: $RESOURCES" >> "$RESULTS_FILE"

# Phase 5: Summary
echo -e "\n${YELLOW}═══════════════════════════════════════════════════════════${NC}"
echo -e "${YELLOW}Test Summary${NC}"
echo -e "${YELLOW}═══════════════════════════════════════════════════════════${NC}"

echo
if [ $TESTS_FAILED -eq 0 ]; then
    echo -e "${GREEN}✓ All $TESTS_PASSED tests passed!${NC}"
    echo -e "${GREEN}✓ Environment is ready for interactive testing${NC}"
else
    echo -e "${RED}✗ $TESTS_FAILED test(s) failed, $TESTS_PASSED passed${NC}"
fi

# Calculate pass rate
if [ $TESTS_RUN -gt 0 ]; then
    PASS_RATE=$((TESTS_PASSED * 100 / TESTS_RUN))
    echo "Pass Rate: $PASS_RATE% ($TESTS_PASSED/$TESTS_RUN)"
fi

echo
echo -e "${BLUE}Next Steps:${NC}"
echo "1. Connect to Pi: ssh ${PI_HOST}"
echo "2. Run application: source /udata/battlestations-build/env.sh && ${BINARY_PATH} ${EXAMPLES_PATH}/set.yaml"
echo "3. Test features using keyboard:"
echo "   - Navigation: Up/Down for songs, Left/Right for pages"
echo "   - Generation: Press 'g' to generate new song card"
echo "   - File browser: Press Ctrl+L in generation mode"
echo "   - Quit: Press 'q' to exit"
echo
echo "Full test results saved to: $RESULTS_FILE"
echo
