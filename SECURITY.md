# Security & Anti-Cheat Evasion

## Evasion Strategies

### 1. Memory Hygiene
- All script execution occurs in RAM, no disk writes.
- Lua runtime embedded directly into injector process (no external DLLs).
- Minimal heap allocation to reduce signature scanning surface.

### 2. Stealth Injection
- Randomized memory addresses per run.
- No DLL injection (uses native process memory manipulation).
- Injection points chosen from safe memory regions (high memory).

### 3. Code Obfuscation
- Lua scripts injected as raw bytecode (not ASCII strings).
- Core executor compiled with LTO and strip optimization.
- No hardcoded strings in critical paths.

### 4. Network Safety
- Remote API binds to 127.0.0.1 only.
- No external endpoints, no DNS lookups.
- Local-only communication prevents network-based detection.

## Testing Procedures

### Anti-Cheat Scanning
- Run through multiple signature scanners (e.g., Cheat Engine, Process Hacker).
- Verify no file hashes or network signatures match known patterns.
- Check memory layout for unusual patterns.

### Roblox Client Compatibility
- Test against latest Roblox PlayerBeta version.
- Verify injection succeeds without crashes.
- Monitor for anti-cheat warnings or process termination.

### Memory Profiling
- Use `perf` or `VTune` to analyze memory allocation patterns.
- Ensure no excessive page faults or memory leaks.
- Validate Lua runtime overhead is minimal (<5% of total memory).

## Compliance Guidelines

- **No DLL Injection**: Violates most anti-cheat policies.
- **No File Writes**: Reduces risk of signature-based detection.
- **No External Dependencies**: All code compiled into single binary.
- **Local-Only Communication**: Prevents network-based detection.

## Incident Response

If detection is suspected:
1. Immediately disable the executor.
2. Review stealth logs in `stealth/` module.
3. Rotate randomized seed values.
4. Update to latest version with patched evasion techniques.
