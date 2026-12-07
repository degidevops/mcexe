# AGENTS.md — Panduan untuk AI Agents / Kontributor

Repo: **mcexe** — Roblox Lua/Luau executor eksternal berbasis Rust.
Tujuan akhir: attach ke `RobloxPlayerBeta.exe` yang sedang berjalan dan mengeksekusi
script Luau **secara nyata di dalam game**, stealth terhadap Byfron/Hyperion.

## Aturan Kerja (WAJIB)

1. **Tidak pernah hardcode path instalasi Roblox.** Attach selalu via nama proses
   (`RobloxPlayerBeta.exe`) + PID. Dukung resmi, Fishstrap, dan Bootstrap.
2. **Sukses API ≠ sukses eksekusi.** Acceptance test adalah script benar-benar
   berjalan terlihat di dalam Roblox (output console / efek in-game).
3. **Stealth dijaga:** tanpa `CreateRemoteThread`, tanpa page RWX besar, handle
   minimal (`PROCESS_VM_*|QUERY`), eksekusi via thread hijack thread Roblox sendiri.
4. **Push ke `origin master`** (bukan `main`), repo `https://github.com/degidevops/mcexe`.
5. Build & test sebelum commit: `cargo build --release && cargo test`.
6. Dokumentasi bahasa Indonesia, kode bahasa Inggris, commit message conventional (`feat:`, `fix:`, `docs:`).

## Layout Modul

| Path | Isi | Status |
|---|---|---|
| `src/main.rs` | CLI, `attach_roblox()` (Toolhelp snapshot → PID → OpenProcess), startup | ✅ stabil |
| `src/core.rs` | `Core` executor: scratch memory, `execute_script`, `hijack_and_run`, `build_shellcode`, `LuauSyms` (offset-based) | 🔄 aktif dikerjakan |
| `src/scanner.rs` | `find_module`, `find_threads`, `read_regions`, `scan_pattern(_parallel)`, `parse_ida_sig`, `scan_lua_state_all` | ✅ stabil |
| `src/api.rs` | HTTP server 127.0.0.1:3000, endpoint `/execute`, `/hook`, `/firesignal` | ✅ stabil |
| `src/stealth.rs` | Inisialisasi stealth (seed acak, alamat teracak) | ✅ |
| `src/optimizer.rs`, `src/updater.rs` | Optimasi memori & update check (non-kritis) | ✅ |
| `examples/` | Tool debug live-process: `dumpcode`, `calls`, `findstr`, `readrange`, `tst`, dll | ✅ |

## Pengetahuan Kunci (hasil riset live)

- **Build Roblox user**: Fishstrap `version-a6be0dc9d0dd480e` — cocok dengan
  repo offset komunitas `Offsetmanager/Roblox-Internal-External-Offsets`.
- **Offset terverifikasi** (RVA, REBASE = base module 0x... dari `find_module`):
  `Luau_Load = 0x23990E0`, `Luau_Execute = 0x23AB400`, `GetGlobalState = 0x1EE7C00`,
  `LuaVM_Load = 0x10D7E90`, `gContext = 0x861C4E8`.
  Prolog tiap fungsi sudah dicek byte-per-byte live (RX-readable).
- **Hyperion mengenkripsi ~75MB dari 148MB modul** (PAGE_NOACCESS, isi random).
  Scanning signature eksternal pada page itu DEAD END. Fungsi RX-readable aman
  dipanggil dari shellcode in-process.
- **lua_State** didapat via heuristic heap scan (`scan_lua_state_all`) — kandidat
  harus divalidasi sebelum dipakai; salah state = crash Roblox.
- Signature IDA dari RbxStu-V2 (2024) **tidak cocok** dengan build sekarang —
  pakai offset komunitas di atas untuk versi ini.

## Workflow Eksekusi (desain saat ini)

1. `attach_roblox()` → handle + PID.
2. `Core::new(h_process, pid)` → scratch memory (RW) 1MB.
3. `execute_script(src)`:
   - resolve syms via `LuauSyms::resolve()` (offset komunitas),
   - scan kandidat `lua_State` di heap,
   - tulis param block (state, script, status byte, errbuf) + shellcode RX,
   - `hijack_and_run`: Suspend → GetContext → RIP=shell, RCX=param → Resume,
   - poll status byte (`0xFF` pending, `2` executed, `3` load error).
4. Shellcode in-process: `Luau_Load(L, chunkname, src, size, 0)` → `Luau_Execute(L)`
   → status → `jmp [param+0x900]` kembali ke RIP asli thread.

## Gotcha Teknis (jangan diulang)

- `winapi` fitur yang harus aktif: `processthreadsapi`, `tlhelp32`, `impl-default`,
  `winbase`, `psapi`, `errhandlingapi`, `minwindef`, `handleapi`, `memoryapi`, `winnt`.
- `VirtualQueryEx` ada di `winapi::um::memoryapi`. `Thread32First/Next` tanpa `W`.
- Rust **tidak** menggabungkan string literal bersebelahan seperti C++.
- `ReadProcessMemory` pada modul besar bisa gagal karena 1 page unreadable →
  selalu baca chunked dengan overlap.
- `OpenThread` perlu `THREAD_SUSPEND_RESUME|GET_CONTEXT|SET_CONTEXT`.
- Param block: `OFF_STATE=0x00`, `OFF_SCRIPT=0x08` (max ~2KB),
  `OFF_STATUS=0x800`, `OFF_ERRBUF=0x810`, orig RIP `+0x900`, orig RSP `+0x908`.
