# mcexe — Execution Plan & Roadmap

**Build Target:** `RobloxPlayerBeta.exe` version-a6be0dc9d0dd480e (Fishstrap/official)  
**GitHub:** https://github.com/degidevops/mcexe → push to **origin master**

## Current State (as of 2026-12-08)

### ✅ Completed
1. **Process-based attachment**: No hardcoded paths; Toolhelp snapshot → OpenProcess on PID only. Works for official, Fishstrap, Bootstrap installs.
2. **Offset-based symbol resolution**: Verified community offsets for exact build:
   - Luau_Load: RVA 0x23990E0 (prolog `48 89 54 24 10...`) ✅ readable/RX
   - LuaVM_Load: RVA 0x10D7E90 (stack cookie, 12-arg) ✅ readable/RX
   - GetGlobalState/GetLuaState: RVA 0x1EE7C00 ✅ readable/RX
3. **Chunked pattern scanner**: Fixed ReadProcessMemory mid-module failure; scan_pattern_parallel uses 4MB + 64KB sub-chunk fallback with overlap.
4. **Heap lua_State acquisition**: scan_lua_state_all() finds ~8 candidates (tt ≤ 20, top/global/ci nonzero).
5. **HTTP API /execute**: POST JSON → core.execute_script() via global OnceLock<Arc<Mutex<Core>>>.

### ⚠️ Blocked
1. **Thread hijack hangs**: SetThreadContext succeeds but thread never completes Luau_Load/LuaVM_Execute (status byte stuck at 0). Root cause unclear — possibly infinite loop in load function or crash without write.
2. **No visible execution proof**: No print() output, GUI creation, or console log verified inside Roblox yet.

## Key Research Findings (Saved for Context)

### Signature vs Offset Decision
- User selected option C: automatic signature scanner over hardcoded signatures.
- RbxStu-V2 dev branch provides verbatim IDA signatures but our build uses offsets from `Internal_Offsets_Thorioum.hpp`. Both viable; offsets more stable per version string.

### Hyperion Awareness
- ~75MB/148MB of module is PAGE_NOACCESS + high-entropy encrypted (random bytes). External static scanning returns None or garbage. Readable RX pages are safe to call from shellcode once running in-process.

### lua_State Acquisition Paths Investigated
1. **External pointer chasing** (.data slots at 0x8F17A58/0x8A07518): Reads uninit/garbage patterns; unreliable without internal decryption knowledge.
2. **Heap scan**: Current approach — reliable, found candidates earlier in session.
3. **TLS extraction from hijacked thread**: Not yet implemented but planned fallback.

### Execution Path Candidates
- Primary: Luau_Load(L, "=[mcexe]", src, size) → test eax → LuaVM_Execute/LuaD_rawrunprotected.
- Alternative if hanging persists: luaD_rawrununprotected (offset 0x237AE50) for safer protected execution in shellcode.

## Open Objectives & Next Steps

### Phase 1: Stabilize Hijack Execution
- [ ] Debug thread hang with extended timeout + log tailing; try LuaVM_Load instead of Luau_Load entry point.
- [ ] Implement luaD_rawrununprotected call inside shellcode as safer alternative to direct execute.
- [ ] Verify status byte transitions (0→1→2) via remote read after hijack completes.

### Phase 2: Visible Script Execution
- [ ] Test with minimal script: `print(1+1)` — check executor.log for any output or crash indicators.
- [ ] Test GUI creation: `local h = Instance.new("TextLabel"); h.Parent = game.Players.LocalPlayer.PlayerGui` — verify in-game appearance.

### Phase 3: Commit & Push Cycle (after successful run)
- [ ] Run full test suite: `cargo build --release && cargo test`.
- [ ] Update docs if needed based on final execution path chosen.
- [ ] Commit with conventional message → push to origin master.

## Architecture Notes for Contributors

### Core Modules
| File | Responsibility |
|------|----------------|
| src/main.rs | CLI, auto-attach by process name (PID), orchestration |
| src/core.rs | Symbol resolution via offsets, shellcode build, hijack pipeline |
| src/scanner.rs | Chunked pattern scanning, heap lua_State scan, VirtualQueryEx regions |
| src/api.rs | HTTP server 127.0.0.1:3000 (`/execute` → core.execute_script()) |

### Critical Offsets (version-a6be0dc9d0dd480e)
- Luau_Load: 0x23990E0, LuaVM_Load: 0x10D7E90, GetGlobalState: 0x1EE7C00
- luaD_rawrunprotected: 0x237AE50 (safer execute path alternative)

### Stealth Considerations
- Thread hijack preferred over CreateRemoteThread for lower detection profile.
- All execution in RAM; no disk writes; minimal heap allocation during shellcode runtime.

