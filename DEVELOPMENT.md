# Development Guide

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

## Module Responsibilities

| Module    | Responsibility                                |
|-----------|-----------------------------------------------|
| `main.rs` | CLI parsing, orchestration, startup sequence  |
| `core.rs` | Process injection, memory allocation          |
| `stealth.rs` | Anti-cheat evasion, randomized addresses    |
| `api.rs`  | HTTP/WebSocket endpoints for script execution |
| `optimizer.rs` | Runtime memory optimizations              |
| `updater.rs` | Background update checking and patching   |

## Build & Run

### Prerequisites
- Rust 1.70+
- Windows (for actual Roblox injection)
- Cargo installed

### Development Build
```bash
cargo build --verbose
```

### Release Build
```bash
cargo build --release
```

### Run with Custom Target
```bash
cargo run -- --target "C:\Program Files\Roblox\RobloxPlayerBeta.exe" --verbose
```

## Testing

### Run All Tests
```bash
cargo test --verbose
```

### Run Specific Test
```bash
cargo test test_stealth_seed_generation
```

### Run Tests with Coverage
```bash
cargo install cargo-tarpaulin
cargo tarpaulin --out Html --out Xml
```

### CI Test Matrix
- Ubuntu Linux (formatting, clippy, tests, build)
- Windows (build, tests)
- Security audit (cargo audit)

## Code Style

### Formatting
```bash
cargo fmt
cargo fmt --check  # Verify formatting
```

### Linting
```bash
cargo clippy -- -D clippy::all
```

### Common Clippy Warnings to Avoid
- `unused_imports` — Remove unused `use` statements
- `unused_variables` — Prefix with `_` if intentionally unused
- `dead_code` — Remove obsolete functions/modules
- `missing_docs` — Add `///` documentation for public items

## Adding New Features

### 1. New Module
```rust
// src/my_module.rs
pub fn my_function() -> Result<(), String> {
    // Implementation
    Ok(())
}
```

### 2. Update main.rs
```rust
mod my_module;

// In main():
if let Err(e) = my_module::my_function() {
    eprintln!("My module failed: {}", e);
}
```

### 3. Update Cargo.toml
```toml
# Add dependencies if needed
[dependencies]
my-crate = "1.0"
```

## Debugging Injection Issues

### Common Problems
1. **Process not found** — Verify Roblox path exists
2. **OpenProcess fails** — Check if process is already terminated
3. **VirtualAllocEx fails** — Insufficient permissions
4. **Lua runtime crash** — Invalid bytecode or version mismatch

### Debug Build
```bash
cargo build --features with-async
cargo run -- --verbose
```

### Logging Output
```
🔧 Initializing Roblox Executor v0.2.0...
🛡️  Initializing stealth mode...
🔐 Randomized seed: 0x1A2B3C4D5E6F7890
🎮 Roblox PID: 12345
🔧 Initializing core executor...
✅ Lua runtime allocated at 0x7FF00000
🚀 Optimizing target process memory layout...
✅ Process optimization complete
🔄 Checking for updates...
✅ Up to date
🌐 Starting remote API server on 127.0.0.1:3000...
✅ Executor ready.
```

## Release Process

### 1. Tag Release
```bash
git tag -a v0.2.0 -m "Release v0.2.0 with optimizer and updater"
git push origin v0.2.0
```

### 2. Generate Checksums
```bash
# Calculate SHA-256 for release artifacts
sha256sum target/release/roblox-executor > checksums.txt
```

### 3. Publish to GitHub Releases
- Upload binary
- Attach checksums.txt
- Update `checksums.txt` in main branch

## Security Considerations

### Anti-Cheat Evasion
- No file writes (all in-memory)
- Randomized addresses per run
- Minimal logging in critical paths
- Local-only API binding

### Memory Safety
- Rust ownership model prevents most bugs
- Panic=abort for crash safety
- LTO + stripped binary reduces surface area

### Future Enhancements
- [ ] DLL-less Lua runtime (luajit-wasm)
- [ ] WebSocket support for real-time updates
- [ ] Plugin system for custom runtimes
- [ ] Bytecode caching for faster loading
- [ ] Multiplayer sync (shared Lua state)