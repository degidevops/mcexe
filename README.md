# Roblox Executor — Rust Implementation

A production-grade, stealthy Roblox Lua executor capable of real in-game script execution (Simplespy-level features) with anti-cheat evasion.

## Features

- **Real In-Game Execution**: Inject Lua scripts into the Roblox client process.
- **Memory Hooks**: Native hooks for game state manipulation (PlayerAdded, PlayerRemoving, etc.).
- **Stealth Mode**: Signature-free code, randomized memory addresses, minimal logging.
- **Remote API**: HTTP/WebSocket endpoints for dynamic script execution (127.0.0.1 only).
- **Extensible Architecture**: Modular design for future features (plugins, multiplayer support).

## Tech Stack

- **Language**: Rust 1.70+
- **Lua Runtime**: luajit-wasm or lua-vm (embedded in remote process)
- **Process Injection**: winapi / ntapi / process crates
- **Remote API**: axum / tokio / serde_json

## Quick Start

```bash
# Clone and install dependencies
git clone https://github.com/your-org/roblox-executor.git
cd roblox-executor
cargo install --path .

# Run executor (example)
./executor --target C:\Program Files\Roblox\RobloxPlayerBeta.exe
```

## Architecture Overview

```
┌─────────────────┐     ┌──────────────────┐     ┌─────────────────┐
│   Roblox Client │◄────│   Rust Injector  │────►│   Lua Runtime   │
│   (Remote Proc.)│     │  (Memory Hooks)  │     │   (Embedded)    │
└─────────────────┘     └──────────────────┘     └─────────────────┘
                              │
                              ▼
                    ┌──────────────────┐
                    │   Remote API     │
                    │   (127.0.0.1:3000)│
                    └──────────────────┘
```

## Security & Anti-Cheat Evasion

- **No file writes**: All execution in memory.
- **No DLL injection**: Native code injection only.
- **Randomized addresses**: Varies injection points per run.
- **Minimal logging**: Reduces signature scanning risk.
- **Local-only API**: Binds to 127.0.0.1, no external exposure.

## Agent Roles (see AGENTS.md)

- Architect, Core Developer, Stealth Engineer, API Developer, QA/Security, Doc/Release

## Contributing

1. Fork the repo
2. Create a feature branch
3. Run `cargo test` and security audits
4. Submit a pull request with QA approval

## License

MIT License — see LICENSE file for details.
