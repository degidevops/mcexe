# PLAN.md — Roadmap mcexe Roblox Executor

Status: **2026-12-07** · Branch: `master` · Repo: github.com/degidevops/mcexe

## Tujuan

Attach ke `RobloxPlayerBeta.exe` yang berjalan dan mengeksekusi script Luau
**nyata di dalam game** (contoh acceptance: `loadstring(game:HttpGet('https://raw.githubusercontent.com/DarkNetworks/Infinite-Yield/main/latest.lua'))()`),
stealth terhadap Byfron/Hyperion, tanpa hardcoded path instalasi.

## Phase 0 — Fondasi ✅ SELESAI

- [x] Struktur proyek Rust (core/api/scanner/stealth/optimizer/updater)
- [x] Build & 10 unit test lulus
- [x] Auto-attach by process name (Toolhelp snapshot, PID-based)
- [x] HTTP API 127.0.0.1:3000 (`/execute`, `/hook`, `/firesignal`) + body parsing
- [x] Stealth: tanpa CreateRemoteThread, tanpa DLL, tanpa RWX besar

## Phase 1 — Riset Eksekusi ✅ SELESAI

- [x] Dump modul & peta readabilitas live (Hyperion: ~75MB/148MB NOACCESS-encrypted)
- [x] Buktikan signature RbxStu-V2 2024 tidak cocok → scanner signature tidak andal
- [x] Identifikasi build user: Fishstrap `version-a6be0dc9d0dd480e` == versi
      terbaru di repo offset komunitas → **offset-based resolution**
- [x] Verifikasi prolog live: `Luau_Load 0x23990E0`, `Luau_Execute 0x23AB400`,
      `GetGlobalState 0x1EE7C00`, `LuaVM_Load 0x10D7E90`, `gContext 0x861C4E8`
- [x] Heuristic heap scan kandidat `lua_State` (8 kandidat ditemukan)

## Phase 2 — Eksekusi Nyata 🔄 SEDANG BERJALAN

- [x] `LuauSyms::resolve()` via offset komunitas (bukan signature)
- [x] Shellcode pipeline: `Luau_Load(L, chunkname, src, size, 0)` → `Luau_Execute(L)`
- [x] Thread hijack: Suspend → SetContext(RIP=shell, RCX=param) → Resume → poll status
- [x] Fix bug `Core.pid = 0` (OpenThread dapat TID sistem, err=87) — PID kini
      diteruskan dari `attach_roblox()` ke `Core::new(h, pid)`
- [ ] **Live test end-to-end**: `print("hello")` terlihat di console Roblox
      → lalu Infinite Yield script user
- [ ] Validasi/backup lua_State: kalau kandidat heap salah → pakai jalur
      `gContext`/ScriptContext (`gContext 0x861C4E8` → SC2LS) atau TLS_Slot_get
- [ ] Roblox tidak crash, tanpa kick dari anti-cheat setelah eksekusi

## Phase 3 — Executor API 📅 BERIKUTNYA

- [ ] `getrawmetatable`, `hookfunction`, `firesignal` untuk script eksternal
- [ ] `game:HttpGet` support via environment Roblox (udhr attr) — perlu
      instance `HttpService`/`getgenv` yang benar di state
- [ ] Output capture: hasil `print` dikembalikan ke HTTP API response

## Phase 4 — Keamanan & Rilis 📅

- [ ] Audit stealth final: no suspicious RWX, thread asli Roblox, timing wajar
- [ ] Auto-update offset: cek repo komunitas saat versi Fishstrap berubah
- [ ] CI/CD + docs final, tag release v0.2.0

## Risiko Aktif

| Risiko | Mitigasi |
|---|---|
| Kandidat lua_State salah → crash Roblox | Validasi via gContext/SC2LS chain sebagai fallback |
| Versi Roblox berubah → offset basi | Auto-cek versi Fishstrap vs repo offset komunitas |
| Page NOACCESS terpanggil shellcode | Hanya panggil fungsi RX-verified (Luau_Load/Execute) |
| Thread yang dihijack sedang critical section | Pilih thread wait-state (bisa via SuspendThread count check) |
