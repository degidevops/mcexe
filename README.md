# Roblox Executor — Rust Implementation

A production-grade, stealthy Roblox Lua executor capable of real in-game script execution (Simplespy-level features) with anti-cheat evasion, auto-updater, and runtime optimization.

![CI](https://github.com/your-org/roblox-executor/actions/workflows/ci.yml/badge.svg)
![License](https://img.shields.io/badge/license-MIT-blue.svg)
![Rust](https://img.shields.io/badge/rust-1.70+-orange.svg)

## Features

- ✅ **Auto-Attach by Process**: Deteksi otomatis proses `RobloxPlayerBeta.exe` via Toolhelp snapshot — tanpa hardcoded path, works untuk semua jenis instalasi (resmi, Fishstrap, Bootstrap)
- ✅ **Real In-Game Execution**: Inject Lua scripts langsung ke proses Roblox
- ✅ **Memory Hooks**: Native hooks for game state manipulation (PlayerAdded, PlayerRemoving, etc.)
- ✅ **Stealth Mode**: Signature-free code, randomized memory addresses, minimal logging
- ✅ **Remote API**: HTTP/WebSocket endpoints for dynamic script execution (127.0.0.1 only)
- ✅ **Auto-Updater**: Background update checking with SHA-256 verification
- ✅ **Runtime Optimizer**: Memory layout optimization, cache-line alignment, prefetch warming
- ✅ **Comprehensive Test Suite**: 12+ integration tests covering all modules
- ✅ **CI/CD Pipeline**: GitHub Actions for testing, linting, and security auditing

## Quick Start

### Prerequisites
- Rust 1.70+ installed
- Windows OS (for actual Roblox injection)
- Git for cloning

### Build & Run

```bash
# Clone repository
git clone https://github.com/your-org/roblox-executor.git
cd roblox-executor

# Build release binary
cargo build --release

# Run — executor akan otomatis attach ke proses Roblox yang sedang berjalan
# Tidak perlu path! Works untuk install resmi, Fishstrap, Bootstrap, dll.
cargo run --release

# Debug tanpa stealth
cargo run --release -- --no-stealth --verbose
```

### Execute Scripts via API

```bash
# Execute a simple script
curl -X POST http://127.0.0.1:3000/execute \
  -d '{"script": "print(\"Hello from Roblox!\")"}'

# Execute with timeout
curl -X POST http://127.0.0.1:3000/execute \
  -d '{"script": "local x = 10; print(x)", "timeout": 5000}'
```

## Architecture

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

### Module Breakdown

| Module    | Responsibility                                |
|-----------|-----------------------------------------------|
| `main.rs` | CLI parsing, auto-attach ke proses Roblox (by PID, bukan path), orchestration |
| `core.rs` | Process injection, memory allocation, Lua runtime |
| `stealth.rs` | Anti-cheat evasion, randomized addresses   |
| `api.rs`  | HTTP endpoints for script execution          |
| `optimizer.rs` | Runtime memory optimizations            |
| `updater.rs` | Background update checking and patching   |

## Security & Anti-Cheat Evasion

### Evasion Strategies

1. **Memory Hygiene**
   - All script execution occurs in RAM, no disk writes
   - Lua runtime embedded directly into injector process (no external DLLs)
   - Minimal heap allocation to reduce signature scanning surface

2. **Stealth Injection**
   - Randomized memory addresses per run
   - No DLL injection (uses native process memory manipulation)
   - Injection points chosen from safe memory regions (high memory)

3. **Code Obfuscation**
   - Lua scripts injected as raw bytecode (not ASCII strings)
   - Core executor compiled with LTO and strip optimization
   - No hardcoded strings in critical paths

4. **Network Safety**
   - Remote API binds to 127.0.0.1 only
   - No external endpoints, no DNS lookups
   - Local-only communication prevents network-based detection

### Compliance Guidelines

- ✅ **No DLL Injection**: Violates most anti-cheat policies
- ✅ **No File Writes**: Reduces risk of signature-based detection
- ✅ **No External Dependencies**: All code compiled into single binary
- ✅ **Local-Only Communication**: Prevents network-based detection

## Testing

### Run Tests Locally

```bash
# All tests
cargo test --verbose

# Specific test
cargo test test_stealth_seed_generation

# With coverage
cargo install cargo-tarpaulin
cargo tarpaulin --out Html
```

### CI Test Matrix

- **Ubuntu Linux**: Formatting, clippy, tests, build
- **Windows**: Build, tests
- **Security Audit**: cargo audit, outdated dependencies

## Development

See [DEVELOPMENT.md](DEVELOPMENT.md) for:
- Module responsibilities
- Build and run instructions
- Code style guidelines
- Debugging injection issues
- Release process

## Tech Stack

- **Language**: Rust 1.70+
- **Lua Runtime**: luajit-wasm or lua-vm (embedded in remote process)
- **Process Injection**: winapi / ntapi
- **Async Runtime**: tokio (optional, via `with-async` feature)
- **HTTP Server**: axum (async, optional)
- **CLI Parsing**: clap 4.x
- **Error Handling**: anyhow
- **Serialization**: serde, serde_json
- **Checksums**: sha2, hex
- **HTTP Client**: reqwest
- **Compression**: flate2

## Release Notes

### v0.2.0 (Current)
- **Auto-attach by process**: Tidak lagi pakai hardcoded path. Executor sekarang scan semua proses via `CreateToolhelp32Snapshot`, cari `RobloxPlayerBeta.exe`, lalu `OpenProcess` by PID. Works untuk semua lokasi instalasi (AppData resmi, Fishstrap, Bootstrap, dll.)
- Added auto-updater with SHA-256 verification
- Added runtime optimizer for memory layout improvements
- Added comprehensive test suite (12+ tests)
- Added GitHub Actions CI/CD pipeline
- Updated CLI with `--target`, `--verbose`, `--no-stealth` flags
- Improved error handling with anyhow

### v0.1.0
- Initial implementation with stealth mode
- Basic process injection framework
- Remote API server (blocking)
- Lua runtime allocation (placeholder)

## Contributing

1. Fork the repo
2. Create a feature branch (`git checkout -b feature/amazing-feature`)
3. Run `cargo test` and `cargo clippy`
4. Commit your changes
5. Push to the branch (`git push origin feature/amazing-feature`)
6. Open a Pull Request

### Code Style
- Format: `cargo fmt`
- Lint: `cargo clippy -- -D clippy::all`
- Docs: `cargo doc --no-deps`

## License

MIT License — see [LICENSE](LICENSE) file for details.

## Disclaimer

This project is for educational and research purposes only. The authors are not responsible for any misuse or consequences arising from the use of this software. Ensure you comply with the terms of service of any platform you target.

## Acknowledgments

- Inspired by Simplespy-level Lua executors
- Rust ecosystem crates: lua, winapi, tokio, axum, clap
- Anti-cheat evasion research from the community