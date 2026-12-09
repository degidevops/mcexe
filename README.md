# mcexe — Roblox Executor (Rust) v0.3.0

**Target:** `RobloxPlayerBeta.exe` version-a6be0dc9d0dd480e (Fishstrap/official). Offset-based symbol resolution + heap lua_State acquisition via thread hijack.

- GitHub: https://github.com/degidevops/mcexe → push to **origin master**
- Build test: `cargo build --release && cargo test`

## v0.3.0 Changes
- Extended hijack timeout from 10s to 30s; honest timeout error (no fake panic-string read)
- Removed unfinished `luaD_rawrununprotected` fallback path (was a no-op stub) and misleading comments — the direct `Luau_Load`+`Luau_Execute` shellcode path remains the only working path
- Added GUI verification scripts (`scripts/verify_execution.{bat,sh,ps1}`) + `tests/gui_test.rs` — real in-game checks, not unit tests
- `Cargo.toml` version bumped to 0.3.0

> ⚠️ Known state: thread hijack still hangs (status byte stuck at 0xFF). No visible in-game execution yet — see AGENTS.md open objectives.

## Quick Start

### Prerequisites
- Windows 10/11 (actual injection)
- Rust 1.75+ (`rustup update` if needed)
- RobloxPlayerBeta.exe running (official, Fishstrap, or Bootstrap install)

### Build & Run

```bash
cd D:/ROBLOX/mcexe

# Release build
cargo build --release

# Start executor — auto-attach ke proses `RobloxPlayerBeta.exe` yang sedang jalan
.\target/release/roblox-executor.exe

# Debug mode (no stealth, verbose)
.\target/debug/roblox-executor.exe --verbose --no-stealth
```

### Execute Scripts via HTTP API

```bash
# Simple print
curl -s -X POST http://127.0.0.1:3000/execute \
  -d '{"script": "print(\"Hello from mcexe!\")"}'

# Return value test (check status byte in executor.log)
curl -s -X POST http://127.0.0.1:3000/execute \
  -d '{"script": "return true"}'
```

## Architecture Summary

- **Attach by PID, never path**: Toolhelp snapshot → `OpenProcess` on running `RobloxPlayerBeta.exe`. Works for any install location (official AppData, Fishstrap custom dir, Bootstrap).
- **Offset-based symbols** (Thorioum community offsets):
  - `Luau_Load`: RVA 0x23990E0
  - `LuaVM_Load`: RVA 0x10D7E90
  - `GetGlobalState/GetLuaState`: RVA 0x1EE7C00
- **Heap lua_State acquisition**: `scan_lua_state_all()` scans MEM_COMMIT regions for valid states (tt ≤ 20, top/global/ci nonzero).
- **Execution pipeline**:
  ```
  attach_roblox() → Core::new(hProcess) → execute_script(src)
    ├─ resolve syms via base+offsets
    ├─ scan_lua_state_all() → lua_State*
    ├─ build_shellcode(param_block, shell_code, lua_State*, load_func*)
    └─ hijack_and_run(): suspend thread → SetThreadContext(RIP=shell) → resume
  ```
- **Stealth awareness**:
  - Hyperion encrypts ~75MB/148MB (PAGE_NOACCESS random bytes). External static scanning of those pages is useless.
  - RX-only execution path preferred; shellcode calls only confirmed readable functions.
  - Thread hijack over `CreateRemoteThread` for lower detection profile.

## Modules

| File    | Responsibility                                  |
|---------|-------------------------------------------------|
| src/main.rs   | CLI parsing, auto-attach by process name (PID), orchestration |
| src/core.rs   | Symbol resolution, shellcode build, hijack pipeline |
| src/scanner.rs| Chunked pattern scanning, heap lua_State scan, read_regions |
| src/api.rs    | HTTP server 127.0.0.1:3000 (`/execute`, `/hook` stub) |
| src/stealth.rs| Random seed + base injection address (scaffolding) |

## Build & Test

```bash
# All tests
cargo test --verbose

# Clippy
cargo clippy -- -D warnings

# Format check
cargo fmt --check
```

## Status

- ✅ Auto-attach by process name (no hardcoded path)
- ✅ Offset-based symbol resolution verified on Fishstrap build
- ⚠️ Thread hijack hangs during Luau_Load/LuaVM_Execute — debugging in progress
- 🎯 Goal: live script execution visibly inside Roblox, then commit+push to origin master.

## Notes

- Current offsets are for `version-a6be0dc9d0dd480e`. Other builds require new offset table or dynamic resolution.
- Byfron/Hyperion protection is active; advanced features (`hookfunction`, `getrawmetatable`) will need in-process symbol resolution once hijack stabilizes.
