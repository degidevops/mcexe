#!/usr/bin/env bash
# ============================================================
# Real Execution Test - mcexe v0.3.0 (POSIX / Git Bash)
# Prerequisite: RobloxPlayerBeta.exe must be running first!
# Usage: ./scripts/verify_execution.sh
# ============================================================
set -uo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
EXECUTOR="$REPO_ROOT/target/release/roblox-executor.exe"
API_URL="http://127.0.0.1:3000/execute"
SCRIPT='local h=Instance.new("TextLabel");h.Size=UDim2.new(0,150,0,60);h.Position=UDim2.new(0.5,-75,0.5,-30);h.BackgroundTransparency=1;h.TextColor3=Color3.fromRGB(48,255,79);h.Font=Enum.Font.GothamBold;h.Parent=game.Players.LocalPlayer.PlayerGui;print("mcexe v0.3.0 - EXECUTION VERIFIED")'
LOG_FILE="${TMPDIR:-/tmp}/mcexe-executor.log"

echo "============================================================"
echo "  mcexe Real Execution Test (v0.3.0) - POSIX"
echo "============================================================"
echo ""

if [ ! -f "$EXECUTOR" ]; then
    echo "[FAIL] Executor not found: $EXECUTOR"
    echo "       Build first: cargo build --release"
    exit 1
fi

if pgrep -f "RobloxPlayerBeta.exe" > /dev/null 2>&1; then
    echo "[OK]   RobloxPlayerBeta.exe detected"
else
    echo "[WARN] RobloxPlayerBeta.exe not detected - executor may fail to attach."
    echo "       Launch Roblox first, then re-run this script."
fi

echo ""
echo "[INFO] Starting executor (log: $LOG_FILE)..."
rm -f "$LOG_FILE"
nohup "$EXECUTOR" --verbose --no-stealth > "$LOG_FILE" 2>&1 &
EXECUTOR_PID=$!

cleanup() {
    kill "$EXECUTOR_PID" 2>/dev/null
}
trap cleanup EXIT

echo "[INFO] Waiting for API server (up to 30s)..."
READY=0
for i in $(seq 1 60); do
    if ! kill -0 "$EXECUTOR_PID" 2>/dev/null; then
        echo "[FAIL] Executor process died early (PID $EXECUTOR_PID). See $LOG_FILE"
        tail -20 "$LOG_FILE"
        exit 1
    fi
    if (echo > /dev/tcp/127.0.0.1/3000) 2>/dev/null; then
        READY=1
        echo "[OK]   API server ready"
        break
    fi
    sleep 0.5
done

if [ "$READY" -ne 1 ]; then
    echo "[FAIL] API server never became ready. See $LOG_FILE"
    tail -20 "$LOG_FILE"
    exit 1
fi

echo ""
echo "[INFO] Executing GUI verification script..."
RESPONSE=$(curl -s -X POST "$API_URL" -H 'Content-Type: application/json' \
    -d "{\"script\":\"$(printf '%s' "$SCRIPT" | sed -e 's/\\/\\\\/g' -e 's/"/\\"/g')\"}")

echo "[INFO] Response: $RESPONSE"

echo ""
echo "[INFO] Waiting 8s for GUI to appear..."
sleep 8

echo ""
echo "============================================================"
if [ -n "$RESPONSE" ]; then
    echo "  Test completed - please visually verify in-game:"
    echo "  - A green label should be floating at screen center"
    echo "  - Console output shows: mcexe v0.3.0 - EXECUTION VERIFIED"
else
    echo "  Response was empty - check $LOG_FILE for details"
fi
echo "============================================================"

exit 0
