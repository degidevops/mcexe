# AGENTS.md — mcexe Project Guide for AI Agents / Contributors

**Repo:** https://github.com/degidevops/mcexe  
**Target Build:** `RobloxPlayerBeta.exe` version-a6be0dc9d0dd480e (Fishstrap/official)

## One-Liner Goal
Attach to running Roblox by PID, execute external Lua scripts visibly inside the game via thread hijack + offset-based symbol resolution. Commit all changes to **origin master**.

## Core Constraints (Never Violate These)
1. ✅ Attach by process name/PID only — NEVER hardcode an installation path. Works for official AppData, Fishstrap custom dirs, Bootstrap installs.
2. ✅ Execution success = visible output in Roblox (console print or GUI). API "success" alone is not acceptance.
3. ✅ Stealth first: avoid CreateRemoteThread/RWX payloads; hijack existing Roblox threads where possible. Use RX-readable functions only in shellcode entry path.
4. ✅ Push to `origin master` on GitHub — never main branch, never local-only commits without push confirmation.

## Architecture at a Glance
```
attach_roblox() → Core::new(hProcess) → execute_script(src):
  ├─ resolve syms via base+offsets (Luau_Load=0x23990E0, LuaVM_Load=0x10D7E90...)
  ├─ scan_lua_state_all() → heap lua_State* candidate
  ├─ build_shellcode(param_block, shell_code, lua_State*, load_func*)
  └─ hijack_and_run(): suspend thread → SetThreadContext(RIP=shell) → resume
```

## Current Status (as of 2026-12-09)
- ✅ v0.3.0 cleanup (in this push): honest timeout error (no fake panic-string read), removed unfinished `luaD_rawrununprotected` no-op fallback + misleading comments, added GUI verification scripts (`scripts/verify_execution.*`) + `tests/gui_test.rs`, `Cargo.toml` version 0.3.0.
- ✅ Build green (`cargo build --release`).
- ⚠️ Hijack path still hangs — status byte stuck at 0xFF (30s timeout). No visible in-game execution yet.
- ⚠️ Heap-scanned `lua_State` is resolved but unused by shellcode (SC2LS TLS path still TODO).

## Key Open Objectives
1. m01654: Live in-game script run (print() or GUI test) via thread hijack.
2. Implement luaD_rawrununprotected (offset 0x237AE50) as safer execute alternative if current path hangs.
3. After stabilization → full build/test + commit+push cycle to origin master.

## For AI Agents: Quick Reference
- **When asked about offsets**: Use `Internal_Offsets_Thorioum.hpp` for exact build; they're version-tied and stable per string.
- **When debugging hijack hangs**: Extend timeout, tail executor.log for panic/hang keywords; try LuaVM_Load entry point or luaD_rawrununprotected in shellcode.
- **When verifying execution**: Use GUI test (`TextLabel.new("Hello")`) — visually unmistakable proof vs console print which may be buffered/suppressed.
- **Never forget**: Hyperion encrypts ~75MB/148MB externally; focus on RX-readable pages for initial entry, in-process resolution for advanced features later.

## Tools & Commands
```bash
# Build + test
cargo build --release && cargo test

# Start executor (auto-attach to running Roblox)
.\target/release\roblox-executor.exe

# Debug mode
.\target/debug\roblox-executor.exe --verbose --no-stealth

# Execute via API
curl -X POST http://127.0.0.1:3000/execute \
  -d '{"script": "local h = Instance.new(\"TextLabel\"); h.Parent = game.Players.LocalPlayer.PlayerGui"}'
```

