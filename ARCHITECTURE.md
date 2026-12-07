# Architecture — mcexe Roblox Executor

**Build Target:** `RobloxPlayerBeta.exe` version-a6be0dc9d0dd480e (Fishstrap/official). All RVAs are relative to module base (`GetModuleHandleA(nullptr)`).

## Attachment & Symbol Resolution
- **Attach by PID, never path**: `CreateToolhelp32Snapshot` → `Process32FirstW/NextW` finds `RobloxPlayerBeta.exe`, then `OpenProcess(PROCESS_VM_READ|VM_WRITE|THREAD_SUSPEND_RESUME)`.
- **Offset-based symbols** (Thorioum community offsets):
  - `Luau_Load`: RVA 0x23990E0 — C-API load function
  - `LuaVM_Load`: RVA 0x10D7E90 — 12-arg module loader
  - `Execute` (luau_execute): RVA 0x189D110
  - `GetGlobalState/GetLuaState`: RVA 0x1EE7C00
  - `TLS_Slot_get`: RVA 0x8840 — TLS accessor in hijacked thread
- **Heap lua_State**: `scan_lua_state_all()` scans MEM_COMMIT regions (≤256MB) for valid states: tt ≤ 20, top/global/ci nonzero. Current Roblox uses internal heap allocation; no exported pointers.

## Execution Pipeline
```
1. attach_roblox() → hProcess + pid
2. Core::new(hProcess, pid) → scratch RW memory (1MB)
3. execute_script(src):
   - resolve syms via base+offsets
   - scan_lua_state_all() → lua_State*
   - build_shellcode(param_block_addr, shell_code_addr, lua_State*, load_func*)
     [status=0 start] → Luau_Load(L, "=[mcexe]", src, size) → test eax → LuaVM_Execute(L)
       status=1 (loaded) / 2 (executed) / 3 (error)
   - hijack_and_run(): pick thread from find_threads(pid), suspend, SetThreadContext(RIP=shell), resume
4. Poll status byte at param+0x800 until done or timeout.
```

## Stealth & Anti-Cheat Awareness
- **Hyperion encryption**: ~75MB/148MB of module is PAGE_NOACCESS + high-entropy encrypted. External static scanning of those pages is useless; `VirtualProtectEx` can make them readable but contents are random bytes, not code.
- **RX-only execution path preferred**: Shellcode runs in-process, calls only RX-readable functions (Luau_Load confirmed at 0x23990E0). Avoid RWX allocations where possible.
- **Thread hijack over CreateRemoteThread**: Existing Roblox threads are already trusted by Byfron; context manipulation on them is less suspicious than a new thread with RWX payload. Current err=998 issue being debugged (busy/locked threads reject SetThreadContext).

## Module Contracts

### src/core.rs (`Core`)
- Encapsulates execution pipeline: symbol resolution, shellcode build, memory allocation, hijack.
- Exposes `execute_script(src: &str) -> Result<(), Error>` via global `OnceLock<Arc<Mutex<Core>>>`.

### src/scanner.rs
- Chunked pattern scanning (4MB + 64KB sub-chunk fallback) to survive unreadable mid-chunk pages.
- `scan_lua_state_all`, `read_regions` (VirtualQueryEx), `parse_ida_sig`. No hardcoded RVAs beyond verified offsets.

### src/api.rs
- HTTP server 127.0.0.1:3000, endpoints:
  - `/execute`: POST JSON `{"script": "..."}` → hijack + run script
  - `/hook` (stub): Reserved for future native hooks
  - `/firesignal` (stub): Reserved for Luau signal APIs
- All calls route to `core.execute_script()`.

### src/stealth.rs
- Random seed on startup, randomized base injection address. Currently cosmetic scaffolding.

## Decision Log

1. **Offset-based over signature scanning**: Community offsets are stable per build version; signatures fail due to Hyperion rebase and internal changes.
2. **Heap lua_State acquisition**: External pointer chasing (TaskScheduler/VisualEngine slots) reads garbage/uninit; heap scan is more reliable for current builds.
3. **No hardcoded installation paths required**: Works on official, Fishstrap, Bootstrap by attaching to running process name only.
4. **In-process shellcode resolution**: Protected pages are encrypted externally but decrypted in-resident when called. Final execution path may require injected code that can safely call internal functions.

## Future Expansion

- Implement `lua_pcall`/`luaD_rawrunprotected` (offset 0x237AE50) for safe error handling inside shellcode.
- Add TLS-based lua_State extraction from hijacked thread instead of heap scan.
- Plugin system for custom runtimes and hook APIs (`hookfunction`, `getrawmetatable`).
- Update offsets dynamically via embedded lookup table keyed by build version string.
