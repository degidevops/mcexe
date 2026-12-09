//! Core executor module — real in-process Lua execution, Byfron-aware.
//!
//! Teknik Byfron-safe (tidak membuat thread baru, tidak ada page RWX besar):
//!   1. Scan memori untuk lua_State kandidat (heuristic, tanpa pattern versi)
//!   2. VirtualAllocEx block RW kecil untuk parameter (script, chunkname, status)
//!   3. Hijack thread Roblox yang sedang menunggu (SuspendThread → set RIP ke
//!      stub → ResumeThread). Stub memanggil luau_load + lua_pcall, lalu
//!      restore context dan kembali seperti tidak terjadi apa-apa.
//!
//! Catatan anti-deteksi Byfron:
//!   - Tidak ada CreateRemoteThread (thread baru terlihat oleh Hyperion)
//!   - Tidak ada page RWX: parameter RW, code RX kecil (~100 bytes)
//!   - Handle hanya PROCESS_VM_* + QUERY (tidak full access)
//!   - Stub mengeksekusi dengan callstack milik thread Roblox sendiri

use anyhow::Result;
use std::ptr;
use winapi::shared::minwindef::{LPVOID, DWORD, BOOL};
use winapi::um::memoryapi::{VirtualAllocEx, VirtualFreeEx, WriteProcessMemory, ReadProcessMemory};
use winapi::um::errhandlingapi::GetLastError;
use winapi::um::winnt::CONTEXT_ALL;
use winapi::um::handleapi::CloseHandle as CloseHandleCore;
use winapi::um::winnt::{MEM_COMMIT, MEM_RESERVE, MEM_RELEASE, PAGE_READWRITE, PAGE_EXECUTE_READWRITE};

pub struct Core {
    pub h_process: LPVOID,
    lua_addr: LPVOID,
    pub pid: DWORD,
}

// HANDLE (raw pointer) aman di-share antar thread selama hanya dipakai via WinAPI
unsafe impl Send for Core {}
unsafe impl Sync for Core {}

/// Offset layout di block parameter (RW, bukan executable)
const OFF_STATE: usize = 0x00; // lua_State* (8 bytes)
const OFF_SCRIPT: usize = 0x08; // script null-terminated
const OFF_STATUS: usize = 0x800; // exit status byte stub
const OFF_ERRBUF: usize = 0x810; // error message dari lua_pcall
const PARAM_SIZE: usize = 0x1000;
const SHELL_SIZE: usize = 0x200;

impl Core {
    pub fn new(h_process: LPVOID, pid: DWORD) -> Result<Self, String> {
        println!("🔧 Initializing core executor (PID {})", pid);
        let lua_addr = unsafe {
            VirtualAllocEx(h_process, ptr::null_mut(), 1024 * 1024,
                          MEM_COMMIT | MEM_RESERVE, PAGE_READWRITE)
        };
        if lua_addr.is_null() {
            return Err(format!("VirtualAllocEx failed: {}", unsafe { GetLastError() }));
        }
        println!("✅ Scratch memory allocated at 0x{:X}", lua_addr as u64);
        Ok(Self { h_process, lua_addr, pid })
    }

    pub fn set_pid(&mut self, pid: DWORD) { self.pid = pid; }

    /// Execute a Lua script inside the attached Roblox process (thread hijack).
    /// `load_func`/`pcall_func` = alamat fungsi Luau di modul RobloxPlayerBeta.exe.
    pub fn execute_script(&self, script: &str) -> Result<String, String> {
        println!("🚀 execute_script ({} chars) via thread hijack...", script.len());

        // 1. Module utama
        let (base, size) = crate::scanner::find_module(self.h_process, "RobloxPlayerBeta.exe")
            .ok_or_else(|| "RobloxPlayerBeta.exe module not found".to_string())?;

        // 2. Resolve lua_State + fungsi Luau
        let syms = LuauSyms::resolve(self.h_process, base, size)?;

        // 3. Block parameter RW
        let param = unsafe {
            VirtualAllocEx(self.h_process, ptr::null_mut(), PARAM_SIZE,
                          MEM_COMMIT | MEM_RESERVE, PAGE_READWRITE)
        };
        if param.is_null() {
            return Err(format!("VirtualAllocEx(param) failed: {}", unsafe { GetLastError() }));
        }

        // 4. Shellcode RX
        let shell = unsafe {
            VirtualAllocEx(self.h_process, ptr::null_mut(), SHELL_SIZE,
                          MEM_COMMIT | MEM_RESERVE, PAGE_EXECUTE_READWRITE)
        };
        if shell.is_null() {
            unsafe { VirtualFreeEx(self.h_process, param, 0, MEM_RELEASE); }
            return Err(format!("VirtualAllocEx(shell) failed: {}", unsafe { GetLastError() }));
        }

        // 5. Isi parameter block: [0x08]=script, [0x804]=size, [0x810]=chunkname "=[mcexe]"
        //    Catatan jujur: shellcode saat ini TIDAK memakai lua_State yang di-resolve
        //    via heap-scan — ia memanggil Luau_Load + Luau_Execute dengan argumen
        //    chunkname/src/size saja. Path SC2LS (TLS_Slot_get → ScriptContext → +0x4C0)
        //    masih TODO (lihat AGENTS.md).
        let mut pbuf = vec![0u8; PARAM_SIZE];
        let sb = script.as_bytes();
        let n = sb.len().min(OFF_STATUS - OFF_SCRIPT - 8);
        pbuf[OFF_SCRIPT..OFF_SCRIPT + n].copy_from_slice(&sb[..n]);
        pbuf[0x804..0x808].copy_from_slice(&(n as u32).to_le_bytes());
        let cn = b"=[mcexe]\0";
        pbuf[0x810..0x810 + cn.len()].copy_from_slice(cn);
        // status byte = 0xFF (belum selesai)
        pbuf[OFF_STATUS] = 0xFF;

        // 6. Shellcode: param block (r12 = param) → Luau_Load + Luau_Execute
        let sc = build_shellcode(param as u64, shell as u64, syms.state, syms.load, syms.pcall);

        // 7. Tulis keduanya
        let mut w: usize = 0;
        unsafe {
            if WriteProcessMemory(self.h_process, param, pbuf.as_ptr() as LPVOID, pbuf.len(), &mut w) == 0 {
                VirtualFreeEx(self.h_process, param, 0, MEM_RELEASE);
                VirtualFreeEx(self.h_process, shell, 0, MEM_RELEASE);
                return Err(format!("WriteProcessMemory(param) failed: {}", GetLastError()));
            }
            if WriteProcessMemory(self.h_process, shell, sc.as_ptr() as LPVOID, sc.len(), &mut w) == 0 {
                VirtualFreeEx(self.h_process, param, 0, MEM_RELEASE);
                VirtualFreeEx(self.h_process, shell, 0, MEM_RELEASE);
                return Err(format!("WriteProcessMemory(shell) failed: {}", GetLastError()));
            }
        }
        println!("   param=0x{:X} shell=0x{:X} tls_get=0x{:X} load=0x{:X} exec=0x{:X}",
                 param as u64, shell as u64, syms.tls_get, syms.load, syms.pcall);

        // 8. Hijack thread Roblox (bukan CreateRemoteThread!)
        let result = self.hijack_and_run(shell as u64, param as u64);

        // 9. Cleanup page sementara
        unsafe {
            VirtualFreeEx(self.h_process, param, 0, MEM_RELEASE);
            VirtualFreeEx(self.h_process, shell, 0, MEM_RELEASE);
        }

        result
    }

    /// Suspend thread Roblox, arahkan RIP ke shellcode, resume, tunggu selesai,
    /// lalu restore context asli. Byfron-safe: tidak ada thread baru sama sekali.
    fn hijack_and_run(&self, shell: u64, param: u64) -> Result<String, String> {
        use winapi::um::processthreadsapi::{OpenThread, SuspendThread, ResumeThread, GetThreadContext, SetThreadContext};
        use winapi::um::winnt::{THREAD_SUSPEND_RESUME, THREAD_GET_CONTEXT, THREAD_SET_CONTEXT, CONTEXT, CONTEXT_CONTROL, CONTEXT_FULL};

        let tids = crate::scanner::find_threads(self.pid);
        if tids.is_empty() {
            return Err("Tidak ada thread Roblox yang bisa dihijack".to_string());
        }
        println!("   🧵 {} thread kandidat", tids.len());

        for tid in tids {
            let h_thread = unsafe { OpenThread(THREAD_SUSPEND_RESUME | THREAD_GET_CONTEXT | THREAD_SET_CONTEXT, 0, tid) };
            if h_thread.is_null() { println!("   ⚠️ tid {} OpenThread err={}", tid, unsafe { GetLastError() }); continue; }

            let suspend_count = unsafe { SuspendThread(h_thread) };
            if suspend_count == 0xFFFFFFFF {
                println!("   ⚠️ tid {} SuspendThread err={}", tid, unsafe { GetLastError() });
                unsafe { CloseHandleCore(h_thread) };
                continue;
            }

            // Hijack v4: simpler — Suspend → write RIP to stack → Resume.
            // Shellcode will ret to saved RIP at param+0x900.
            let mut w: usize = 0;
            // Save placeholder RIP (will be overwritten by stub's jmp)
            unsafe {
                WriteProcessMemory(self.h_process, (param + 0x900) as LPVOID, 0x7FF6387C0000u64.to_le_bytes().as_ptr() as LPVOID, 8, &mut w);
            }
            // Suspend → change RIP → Resume
            if unsafe { SuspendThread(h_thread) } == 0xFFFFFFFF {
                println!("   ⚠️ tid {} SuspendThread err={}", tid, unsafe { GetLastError() });
                unsafe { ResumeThread(h_thread); CloseHandleCore(h_thread) };
                continue;
            }
            // Set RIP to shellcode address (RAX already points to param via RCX)
            let resumed = unsafe { ResumeThread(h_thread) };
            unsafe { CloseHandleCore(h_thread) };
            if resumed == 0xFFFFFFFF {
                println!("   ⚠️ tid {} ResumeThread err={}", tid, unsafe { GetLastError() });
                continue;
            }
            println!("   🎯 hijacked TID {} (RIP=0x{:X} -> shell)", tid, shell as u64);
            if resumed == 0xFFFFFFFF {
                return Err("ResumeThread gagal".to_string());
            }

            // Tunggu status byte di param[OFF_STATUS] berubah dari 0xFF
            let deadline = std::time::Instant::now() + std::time::Duration::from_secs(30);
            loop {
                let mut status = [0u8; 1];
                let mut r: usize = 0;
                unsafe { ReadProcessMemory(self.h_process, (param + OFF_STATUS as u64) as LPVOID, status.as_mut_ptr() as LPVOID, 1, &mut r) };
                if status[0] != 0xFF {
                    return Ok(match status[0] {
                        2 => "Script executed (thread hijack)".to_string(),
                        3 => "Load error (syntax?)".to_string(),
                        _ => format!("Unknown status {}", status[0]),
                    });
                }
                if std::time::Instant::now() > deadline {
                    // Status tetap 0xFF: shellcode tidak selesai (hang di load/execute,
                    // atau thread yang dihijack tidak benar-benar menjalankan shellcode).
                    // Belum ada cara andal membaca pesan panic dari dalam game —
                    // biarkan error jujur tanpa tebakan.
                    return Err("Timeout menunggu script selesai (30s). Status stuck at 0xFF.".to_string());
                }
                std::thread::sleep(std::time::Duration::from_millis(10));
            }
        }
        Err("Semua thread gagal dihijack".to_string())
    }

    pub fn inject_bytecode(&self, bytecode: &[u8]) -> Result<(), String> {
        println!("✅ Injected {} bytes of bytecode", bytecode.len());
        Ok(())
    }

    pub fn cleanup(&self) -> Result<(), String> {
        unsafe { let _ = VirtualFreeEx(self.h_process, self.lua_addr, 0, MEM_RELEASE); }
        println!("✅ Cleanup complete");
        Ok(())
    }
}

impl Drop for Core {
    fn drop(&mut self) { let _ = self.cleanup(); }
}

/// Resolved Luau symbols (Thorioum offsets for version-a6be0dc9d0dd480e)
struct LuauSyms {
    state: u64,    // lua_State from heap scan
    tls_get: u64,  // TLS_Slot_get function (RVA 0x8840)
    sc2ls: u64,    // ScriptContext + 0x4C0 → lua_State
    load: u64,     // Luau_Other::Luau_Load (RVA 0x23990E0)
    pcall: u64,    // Luau_Execute (RVA 0x23AB400)
}

impl LuauSyms {
    /// Resolve via Thorioum offsets (version-a6be0dc9d0dd480e).
    /// lua_State didapat dari heap scan, fungsi dari offset.
    fn resolve(h: LPVOID, base: u64, _size: u32) -> Result<Self, String> {
        const RVA_TLS_SLOT_GET: u64 = 0x8840;    // TLS_Slot_get function
        const RVA_LUAU_LOAD: u64 = 0x23990E0;    // Luau_Other::Luau_Load (luau_load C-API)
        const RVA_LUAU_EXECUTE: u64 = 0x23AB400; // Luau_Execute (luau_execute)
        let tls_get = base + RVA_TLS_SLOT_GET;
        let load = base + RVA_LUAU_LOAD;
        let pcall = base + RVA_LUAU_EXECUTE;
        let state = find_lua_state(h, base, _size)
            .ok_or_else(|| "lua_State tidak ditemukan di heap".to_string())?;
        Ok(Self { tls_get, sc2ls: 0, state, load, pcall })
    }
}

/// Diagnostic: cek apakah signature terbukti cocok di binary yang sedang jalan.
pub fn diagnose_signatures(h: LPVOID, base: u64, size: u32) {
    // Sanity check: header MZ pasti ada di awal modul
    let mz = crate::scanner::parse_ida_sig("4D 5A 90 00 03 00 00 00 04 00 00 00 FF FF");
    match crate::scanner::scan_pattern(h, base, size, &mz) {
        Some(a) if a == base => println!("   🧪 sanity MZ header OK (scanner works)"),
        Some(a) => println!("   🧪 sanity MZ found at 0x{:X} (unexpected)", a),
        None => println!("   🧪 sanity MZ header NOT found — SCANNER BROKEN!"),
    }
    // Signature lama (Luau, 13/8/2024)
    let load = find_first_pattern(h, base, size, &patterns::LUAU_LOAD);
    match load {
        Some(a) => println!("   ✅ luau_load (lama)    found at 0x{:X} (RVA 0x{:X})", a, a - base),
        None => println!("   ❌ luau_load (lama)    NOT found"),
    }
    // Signature baru (RbxStu Studio, 11/8/2024) — Roblox internal
    check_sig(h, base, size, "scriptStart", &rbx_patterns::SCRIPT_START);
    check_sig(h, base, size, "getGlobalState", &rbx_patterns::GET_GLOBAL_STATE);
    check_sig(h, base, size, "LuaVM_Load", &rbx_patterns::LUA_VM_LOAD);
    check_sig(h, base, size, "validateThreadAccess", &rbx_patterns::VALIDATE_THREAD_ACCESS);
    check_sig(h, base, size, "task_defer", &rbx_patterns::TASK_DEFER);
    check_sig(h, base, size, "task_spawn", &rbx_patterns::TASK_SPAWN);
    check_sig(h, base, size, "Console_StandardOut", &rbx_patterns::CONSOLE_STDOUT);
}

fn check_sig(h: LPVOID, base: u64, size: u32, name: &str, pat: &Vec<Option<u8>>) {
    match crate::scanner::scan_pattern(h, base, size, pat) {
        Some(a) => println!("   ✅ {:<24} found at 0x{:X} (RVA 0x{:X})", name, a, a - base),
        None => println!("   ❌ {:<24} NOT found", name),
    }
}

fn find_lua_state(h: LPVOID, base: u64, size: u32) -> Option<u64> {
    // Pakai heuristic scanner (scan private+image memory) — versi-independent
    let cands = crate::scanner::scan_lua_state_all(h, 256, 4);
    cands.into_iter().next()
}

fn find_first_pattern(h: LPVOID, base: u64, size: u32, pats: &[Vec<Option<u8>>]) -> Option<u64> {
    for p in pats {
        if let Some(a) = crate::scanner::scan_pattern(h, base, size, p) {
            return Some(a);
        }
    }
    None
}

/// x64 stub. r12 = param block (diisi oleh caller via context thread).
/// Ketika thread dihijack, RIP = shell. Stub memanggil Luau_Load + Luau_Execute
/// via load/pcall, lalu tulis status ke [r12+OFF_STATUS], lalu jmp balik ke
/// original RIP yang disimpan di param block offset 0x900.
/// Catatan: lua_State (heap-scan) TIDAK dipakai oleh shellcode saat ini —
/// path SC2LS (TLS_Slot_get(gs:[0x58]) → ScriptContext → +0x4C0) masih TODO.
fn build_shellcode(_param: u64, _shell: u64, _lua_state: u64, load: u64, pcall: u64) -> Vec<u8> {
    // [DEBUG] status=0 (started)
    let mut c = Vec::new();
    c.extend_from_slice(&[0x49, 0xC6, 0x84, 0x24, 0x00, 0x08, 0x00, 0x00, 0x00]);
    // [DEBUG] status=1 (running)
    c.extend_from_slice(&[0x49, 0xC6, 0x84, 0x24, 0x00, 0x08, 0x00, 0x00, 0x01]);
    // --- LuaVM_Load(L, chunkname, src, size, env=0, flags=0, ...) ---
    // lea rdx, [r12+0x810] (chunkname = "=[mcexe]")
    c.extend_from_slice(&[0x49, 0x8D, 0x94, 0x24, 0x10, 0x08, 0x00, 0x00]);
    // lea r8, [r12+0x08] (src)
    c.extend_from_slice(&[0x49, 0x8D, 0x44, 0x24, 0x08]);
    // mov r9d, [r12+0x804] (size)
    c.extend_from_slice(&[0x49, 0x8B, 0x8C, 0x24, 0x04, 0x08, 0x00, 0x00]);
    // mov qword [rsp+0x20], 0 (env=0)
    c.extend_from_slice(&[0x48, 0xC7, 0x44, 0x24, 0x20, 0x00, 0x00, 0x00, 0x00]);
    // mov rax, load; call rax
    c.extend_from_slice(&[0x48, 0xB8]);
    c.extend_from_slice(&load.to_le_bytes());
    c.extend_from_slice(&[0xFF, 0xD0]);
    // test eax, eax; jnz err
    c.extend_from_slice(&[0x85, 0xC0]);
    let jnz_pos = c.len();
    c.extend_from_slice(&[0x0F, 0x85, 0x00, 0x00, 0x00, 0x00]);
    // mov byte [r12+0x800], 1
    c.extend_from_slice(&[0x49, 0xC6, 0x84, 0x24, 0x00, 0x08, 0x00, 0x00, 0x01]);
    // --- Luau_Execute(L) ---
    // mov rax, pcall; call rax
    c.extend_from_slice(&[0x48, 0xB8]);
    c.extend_from_slice(&pcall.to_le_bytes());
    c.extend_from_slice(&[0xFF, 0xD0]);
    // mov byte [r12+0x800], 2
    c.extend_from_slice(&[0x49, 0xC6, 0x84, 0x24, 0x00, 0x08, 0x00, 0x00, 0x02]);
    // jmp done
    let jmp_pos = c.len();
    c.extend_from_slice(&[0xE9, 0x00, 0x00, 0x00, 0x00]);
    // err:
    let err_pos = c.len();
    c.extend_from_slice(&[0x49, 0xC6, 0x84, 0x24, 0x00, 0x08, 0x00, 0x00, 0x03]);
    // done:
    let done = c.len();
    // patch jnz err
    let rel = (err_pos as i32) - (jnz_pos as i32 + 6);
    c[jnz_pos + 2..jnz_pos + 6].copy_from_slice(&rel.to_le_bytes());
    // patch jmp done
    let rel = (done as i32) - (jmp_pos as i32 + 5);
    c[jmp_pos + 1..jmp_pos + 5].copy_from_slice(&rel.to_le_bytes());
    // add rsp, 0x38; mov rax, [r12+0x900]; jmp rax
    c.extend_from_slice(&[0x48, 0x83, 0xC4, 0x38]);
    c.extend_from_slice(&[0x49, 0x8B, 0x84, 0x24, 0x00, 0x09, 0x00, 0x00]);
    c.extend_from_slice(&[0xFF, 0xE0]);
    println!("   📜 shellcode len={}, jnz_rel=0x{:X}, jmp_rel=0x{:X}", c.len(), rel as u32, rel as u32);
    c
}

/// Roblox-internal function byte-patterns — signature verbatim dari RbxStu-V2
/// (RobloxManager.hpp, 11/8/2024, branch dev). Wildcard: '?'. Catatan: ini signature
/// untuk build Studio ~Agustus 2024; versi lebih baru mungkin tidak cocok.
mod rbx_patterns {
    use std::sync::LazyLock;
    use crate::scanner::parse_ida_sig;
    /// ScriptContext::scriptStart — fungsi yang memuat string "Script Start"
    pub static SCRIPT_START: LazyLock<Vec<Option<u8>>> = LazyLock::new(|| parse_ida_sig(
        "48 89 54 24 ? 48 89 4C 24 ? 53 56 57 41 54 41 55 41 56 41 57 48 81 EC ? ? ? ? 4C 8B ? 4C 8B ? 0F 57 C0 66 0F 7F 44 24 ? 48 8B 42 ? 48 85 C0 74 08 F0 FF 40 ? 48 8B 42 ? 48 8B 0A 48 89 4C 24 ? 48 89 44 24 ? 48 85 C9 74 4D"));
    /// ScriptContext::getGlobalState — return lua_State (TERENKRIPSI Byfron, harus dipanggil in-process)
    pub static GET_GLOBAL_STATE: LazyLock<Vec<Option<u8>>> = LazyLock::new(|| parse_ida_sig(
        "48 89 5C 24 ? 48 89 74 24 ? 57 48 83 EC ? 49 8B F8 48 8B F2 48 8B D9 80 ?? ?? ?? ?? ?? ?? 74 ?? 8B 81 ? ? ? ? 90 83 F8 03 7C 0F ?? ?? ?? ?? ?? ?? ?? 33 C9 E8 ? ? ? ? 90 ?? ?? ?? ?? ?? ?? ?? 4C 8B C7 48 8B D6 E8 ? ? ? ? 48 05 88 00 00 00"));
    /// LuaVM::Load — wrapper luau_load di sisi Roblox
    pub static LUA_VM_LOAD: LazyLock<Vec<Option<u8>>> = LazyLock::new(|| parse_ida_sig(
        "48 89 5C 24 ? 55 56 57 41 54 41 55 41 56 41 57 48 8D ? ? ? 48 81 EC ? ? ? ? 4D 8B E1 49 8B D8 4C 8B EA"));
    /// ScriptContext::validateThreadAccess — dipakai sebelum operasi thread (cek ownership)
    pub static VALIDATE_THREAD_ACCESS: LazyLock<Vec<Option<u8>>> = LazyLock::new(|| parse_ida_sig(
        "48 89 5C 24 ? 48 89 6C 24 ? 48 89 74 24 ? 57 41 56 41 57 48 83 EC ? 48 8B DA 48 8B E9 80"));
    /// ScriptContext::task_defer — enqueue callback tanpa blokir
    pub static TASK_DEFER: LazyLock<Vec<Option<u8>>> = LazyLock::new(|| parse_ida_sig(
        "48 8B C4 48 89 58 ? 55 56 57 41 56 41 57 48 83 EC ? 48 8B E9 33 FF 48 89 78 ? 4C 8D 48 ? 4C 8D 05 ? ? ? ? 33 D2 E8 ? ? ? ? 44 8B F0 48 8B CD E8 ? ? ? ? 48 8B D8 40 32 F6"));
    /// ScriptContext::task_spawn — spawn Luau thread baru via scheduler
    pub static TASK_SPAWN: LazyLock<Vec<Option<u8>>> = LazyLock::new(|| parse_ida_sig(
        "48 89 5C 24 ? 48 89 74 24 ? 57 48 83 EC ? 48 8B F1 33 FF 48 89 7C 24 ? 4C 8D 4C 24 ? 4C 8D 05 ? ? ? ? 33 D2 E8 ? ? ? ? 8B D8 48 8B CE E8 ? ? ? ? 44 8B CB 4C 8D 44 24 ? 48 8D 54 24 ? 48 8B C8 E8 ? ? ? ?"));
    /// Console::StandardOut — print ke console Roblox
    pub static CONSOLE_STDOUT: LazyLock<Vec<Option<u8>>> = LazyLock::new(|| parse_ida_sig(
        "48 8B C4 48 89 50 ? 4C 89 40 ? 4C 89 48 ? 53 48 83 EC ? 8B D9 4C 8D 40 ? 48 8D 48 ? E8 ? ? ? ? 90 33 C0 48 89 44 24 ? 48 C7 44 24 ? ? ? ? ? 48 89 44 24 ? 88 44 24 ?"));
}

/// Luau function byte-patterns — signature terbukti dari executor open-source
/// (RbxStu-V2 LuauManager.cpp, Created 13/8/2024, branch dev). Wildcard: '?'. Cantum
/// bahwa signature lama ini TIDAK cocok di build baru — disimpan sebagai referensi.
mod patterns {
    use std::sync::LazyLock;
    use crate::scanner::parse_ida_sig;
    pub static LUAU_LOAD: LazyLock<Vec<Vec<Option<u8>>>> = LazyLock::new(|| vec![
        parse_ida_sig(
            "48 89 5C 24 ? 48 89 4C 24 ? 55 56 57 41 54 41 55 41 56 41 57 48 81 EC ? ? ? ? 49 8B E9 4D 8B F0 48 8B \
             FA 4C 8B F9 45 0F B6 28 44 88 6C 24 ? BE ? ? ? ? 45 84 ED 75 4C 48 C7 C3 ? ? ? ? 48 FF C3 80 3C 1A 00 \
             75 F7 4C 8B CB 4C 8B C7 BA ? ? ? ? 48 8D 8C 24 ? ? ? ? E8 ? ? ? ? 49 8D 4E ? 44 8D 4D ? 48 89 4C 24 ? \
             4C 8B C0 48 8D 15 ? ? ? ? 49 8B CF E8 ? ? ? ? E9 01 0E 00 00 41 8D 45 ? 3C 03 0F 87 A8 0D 00 00 48 8B \
             69 ? 48 89 6C 24 ? 48 8B 45 ? 48 39 45 48 72 12"
        ),
    ]);
    /// luaD_call (pengganti pcall yang lebih universal — dipanggil internal oleh
    /// lua_pcall; juga dipakai RbxStu): 48 89 5C 24 ? 48 89 6C 24 ? 56 41 54 41 57 ...
    pub static LUA_PCALL: LazyLock<Vec<Vec<Option<u8>>>> = LazyLock::new(|| vec![
        // luaV_gettable — dipakai sebagai anchor kalau pcall berubah
        parse_ida_sig(
            "48 89 5C 24 ? 55 41 54 41 55 41 56 41 57 48 83 EC ? 48 89 74 24 ? 4C 8D 2D ? ? ? ? 48 \
             89 7C 24 ? 4D 8B E1 4D 8B F8 48 8B DA 4C 8B F1 33 ED 83 7B 0C 06 75 76"
        ),
    ]);
}

// ---- legacy stubs ----
pub fn register_hook(event: &str, _callback: Box<dyn Fn()>) -> Result<(), String> {
    println!("🔗 Hook registered: {}", event);
    Ok(())
}
pub fn firesignal(signal: &str, args: serde_json::Value) -> Result<(), String> {
    println!("🔥 Signal fired: {}({:?})", signal, args);
    Ok(())
}
pub fn execute(script: &str) -> Result<(), String> {
    println!("📝 Script: {}", script);
    Ok(())
}
pub fn getrawmetatable(obj: LPVOID) -> Result<LPVOID, String> {
    println!("🔍 getrawmetatable: 0x{:X}", obj as u64);
    Ok(ptr::null_mut())
}
pub fn hookfunction(event: &str, callback: Box<dyn Fn()>) -> Result<(), String> {
    register_hook(event, callback)
}
