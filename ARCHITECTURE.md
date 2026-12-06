# Architecture

## High-Level Design

The executor consists of three main components:

1. **Auto-Attach** — Scans running processes via Toolhelp snapshot, finds `RobloxPlayerBeta.exe` by name (no hardcoded path), opens handle by PID via `OpenProcess`. Works for any Roblox installation (official, Fishstrap, Bootstrap, etc.).
2. **Lua Runtime** — Embedded Lua VM in the remote process for script execution.
3. **Remote API** — Local HTTP/WebSocket server for dynamic script injection.

## Memory Layout

```
Roblox Client Process Memory:
┌─────────────────────────────────────────────────────┐
│ 0x00000000 — 0x00100000 │ Base game memory          │
│ 0x00100000 — 0x00200000 │ Game state (players, etc.) │
│ ...                                                             │
│ 0x7FFFFFF0 — 0x7FFFFFFF │ High memory (safe zone)   │
└─────────────────────────────────────────────────────┘

Injector Process Memory:
┌─────────────────────────────────────────────────────┐
│ 0x00000000 — 0x00100000 │ Core executor logic       │
│ 0x00100000 — 0x00200000 │ Lua runtime (embedded)    │
│ 0x00200000 — 0x00300000 │ Remote API server         │
└─────────────────────────────────────────────────────┘
```

## Module Contracts

### Core Executor (`core/`)
- Responsible for process injection, memory allocation, and Lua runtime embedding.
- Exposes `inject_script(script: &str) -> Result<(), Error>` API.

### Stealth Layer (`stealth/`)
- Handles anti-cheat evasion (randomized addresses, signature-free code).
- Exposes `initialize_stealth() -> Result<(), Error>` API.

### Remote API (`api/`)
- Provides HTTP/WebSocket endpoints for script execution.
- Binds to 127.0.0.1 only, never exposed externally.

### Hooks (`hooks/`)
- Implements native hooks for game state manipulation.
- Exposes `register_hook(name: &str, callback: Fn) -> Result<(), Error>` API.

## Decision Log

- **Choice 1: Rust over C++** — Better memory safety, easier cross-platform build.
- **Choice 2: luajit-wasm over lua-vm** — Faster JIT, better performance for in-game scripts.
- **Choice 3: 127.0.0.1 binding** — Reduces network scan risk, simpler implementation.
- **Choice 4: Attach by process name (not path)** — `CreateToolhelp32Snapshot` + `Process32FirstW/NextW` to find `RobloxPlayerBeta.exe`, then `OpenProcess` by PID. This works regardless of install location (official AppData, Fishstrap custom dir, Bootstrap, etc.). No hardcoded paths.

## Future Expansion

- Multiplayer support (shared Lua state across injector instances)
- Plugin system for custom runtimes
- Bytecode caching for faster script loading
