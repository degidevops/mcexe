# Real Execution Test Scripts - mcexe v0.3.0

These scripts automate the verification workflow: start the executor -> wait for the API -> execute a GUI script via the HTTP API -> report results.

**Important:** the executor still hangs on the hijack path (status byte stuck at 0xFF). A "completed" run does NOT prove in-game execution — always verify the green label visually. See AGENTS.md / README.md known-state notes.

## Prerequisites

1. **Build first:** `cargo build --release`
2. **Roblox running:** `RobloxPlayerBeta.exe` must be launched before starting tests
3. **No external internet** needed (local `127.0.0.1:3000`)

## Quick Start

### Windows (Batch, thin launcher)
```cmd
scripts\verify_execution.bat
```
Thin wrapper that runs `verify_execution.ps1` with the release profile. Add `-Debug` to use the debug build.

### Windows (PowerShell, direct)
```powershell
.\scripts\verify_execution.ps1
.\scripts\verify_execution.ps1 -Debug
```

### POSIX / Git Bash
```bash
./scripts/verify_execution.sh
```

## What the Test Does

1. Checks the executor binary exists
2. Detects a running `RobloxPlayerBeta.exe` (warns if missing)
3. Starts the executor (`--verbose --no-stealth`) in the background, logging to `%TEMP%/mcexe-executor.log` (or `$TMPDIR/mcexe-executor.log`)
4. Waits for the API port (127.0.0.1:3000) to accept connections (up to 30s) — TCP connect only, no script execution during the wait
5. POSTs a GUI script via `/execute`: creates a green `TextLabel` at screen center with unmistakable text
6. Waits 8 seconds for Roblox to render
7. Reports the API response and asks you to visually verify the label
8. Kills the executor process it started

## Troubleshooting

| Symptom | Likely Cause | Fix |
|---------|--------------|-----|
| `[FAIL] Executor not found` | Build never run | `cargo build --release` |
| `[WARN] RobloxPlayerBeta.exe not detected` | Game not launched | Launch Roblox, re-run |
| `[FAIL] Executor process died early` | Attach/init error | Check the log file for the error |
| `[FAIL] API server never became ready` | Core init panic / port in use | Check the log file; kill stale `roblox-executor.exe` processes |
| Green label does not appear | Hijack hang (known) | See AGENTS.md open objectives — this is the known-open issue |

## Expected Output

```
[OK]   RobloxPlayerBeta.exe detected
[INFO] Starting executor...
[OK]   API server ready
[INFO] Executing GUI verification script...
[INFO] Response: {"success":...}
[INFO] Waiting 8s for GUI to appear...
Test completed - please visually verify in-game
```

Exit codes: `0` = completed (verify visually!), `1` = fatal error (see log).
