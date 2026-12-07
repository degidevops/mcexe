//! Scanner — enumerate modules, threads & scan memory of the remote Roblox process
//! untuk menemukan base address RobloxPlayerBeta.exe dan kemungkinan fungsi Luau.

use winapi::shared::minwindef::{LPVOID, DWORD, FALSE, HMODULE};
use winapi::um::psapi::{EnumProcessModules, GetModuleBaseNameW, GetModuleInformation, MODULEINFO};
use winapi::um::winnt::{PROCESS_QUERY_INFORMATION, PROCESS_VM_READ};
use winapi::um::processthreadsapi::OpenProcess;
use winapi::um::memoryapi::{VirtualQueryEx, ReadProcessMemory};
use winapi::um::winnt::{MEMORY_BASIC_INFORMATION, MEM_COMMIT, MEM_IMAGE, PAGE_READONLY, PAGE_READWRITE, PAGE_EXECUTE_READ, PAGE_EXECUTE_READWRITE};
use winapi::um::tlhelp32::{THREADENTRY32, TH32CS_SNAPTHREAD, CreateToolhelp32Snapshot, Thread32First, Thread32Next};
use winapi::um::handleapi::CloseHandle;

/// Enumerate semua module (DLL/EXE) yang loaded di remote process, return (name, base, size)
pub fn enum_modules(h_process: LPVOID) -> Vec<(String, u64, u32)> {
    let mut modules: Vec<HMODULE> = vec![0 as HMODULE; 1024];
    let mut needed: DWORD = 0;
    let result = unsafe {
        EnumProcessModules(
            h_process,
            modules.as_mut_ptr(),
            (modules.len() * std::mem::size_of::<HMODULE>()) as DWORD,
            &mut needed,
        )
    };
    if result == 0 {
        return vec![];
    }
    let count = needed as usize / std::mem::size_of::<HMODULE>();
    modules.truncate(count);

    let mut out = Vec::new();
    for m in modules {
        let mut name_buf = [0u16; 260];
        let len = unsafe { GetModuleBaseNameW(h_process, m, name_buf.as_mut_ptr(), name_buf.len() as DWORD) };
        let name = String::from_utf16_lossy(&name_buf[..len as usize]);
        let mut info = MODULEINFO { lpBaseOfDll: std::ptr::null_mut(), SizeOfImage: 0, EntryPoint: std::ptr::null_mut() };
        unsafe { GetModuleInformation(h_process, m, &mut info, std::mem::size_of::<MODULEINFO>() as DWORD) };
        out.push((name, info.lpBaseOfDll as u64, info.SizeOfImage));
    }
    out
}

/// Cari module berdasarkan nama (case-insensitive), return (base, size)
pub fn find_module(h_process: LPVOID, name: &str) -> Option<(u64, u32)> {
    enum_modules(h_process)
        .into_iter()
        .find(|(n, _, _)| n.to_lowercase() == name.to_lowercase())
        .map(|(_, base, size)| (base, size))
}

/// Enumerate semua thread milik proses `pid` (untuk thread hijacking).
/// Byfron-safe: kita TIDAK membuat thread baru, hanya memakai thread Roblox yang sudah ada.
pub fn find_threads(pid: DWORD) -> Vec<DWORD> {
    let mut tids = Vec::new();
    unsafe {
        let snapshot = CreateToolhelp32Snapshot(TH32CS_SNAPTHREAD, 0);
        if snapshot as DWORD == 0xFFFFFFFF {
            return tids;
        }
        let mut te: THREADENTRY32 = std::mem::zeroed();
        te.dwSize = std::mem::size_of::<THREADENTRY32>() as DWORD;
        if Thread32First(snapshot, &mut te) == 0 {
            CloseHandle(snapshot);
            return tids;
        }
        loop {
            if te.th32OwnerProcessID == pid {
                tids.push(te.th32ThreadID);
            }
            if Thread32Next(snapshot, &mut te) == 0 {
                break;
            }
        }
        CloseHandle(snapshot);
    }
    tids
}

/// Pattern scan di memory region [base, base+size). pattern: byte values, None = wildcard.
/// Return absolute address pertama yang cocok. Chunked (1MB) supaya page
/// yang tidak readable di tengah region tidak menggagalkan scan keseluruhan.
pub fn scan_pattern(h_process: LPVOID, base: u64, size: u32, pattern: &[(Option<u8>)]) -> Option<u64> {
    scan_pattern_parallel(h_process, base, size, &[pattern.to_vec()]).into_iter().next().flatten()
}

/// Find semua instruksi x64 yang menunjuk ke `target` via RIP-relative LEA/MOV.
/// Pencocokan: [0x48|0x4C|0x40..0x4F REX] 0x8D modrm(=0x05 mask) disp32  → lea reg,[rip+disp]
/// plus mov reg, [rip+disp] (opcode 0x8B modrm 0x05). Return alamat instruksi.
pub fn find_lea_xrefs(h_process: LPVOID, base: u64, size: u32, target: u64) -> Vec<u64> {
    let mut out: Vec<u64> = Vec::new();
    for (off, buf) in read_regions(h_process, base, size) {
        scan_xrefs_in_buf(&mut out, base, off, &buf, target);
    }
    out
}

/// Baca [base, base+size) robust: enumerasi region via VirtualQueryEx, baca
/// HANYA yang readable (page NOACCESS dilewati). Ini menghindari RPM gagal
/// total di tengah chunk karena page Hyperion tersebar di seluruh modul.
/// RPM bisa gagal (ok=0) namun tetap menulis data parsial — data parsial
/// diterima juga (r>0 di luar return code).
pub fn read_regions(h_process: LPVOID, base: u64, size: u32) -> Vec<(u64, Vec<u8>)> {
    let mut regions: Vec<(u64, Vec<u8>)> = Vec::new();
    let mut addr = base;
    let end = base + size as u64;
    while addr < end {
        let mut mbi: MEMORY_BASIC_INFORMATION = unsafe { std::mem::zeroed() };
        let r = unsafe { VirtualQueryEx(h_process, addr as *const _, &mut mbi, std::mem::size_of::<MEMORY_BASIC_INFORMATION>()) };
        if r == 0 { break; }
        let rbase = mbi.BaseAddress as u64;
        let rsize = mbi.RegionSize as u64;
        // majukan alamat minimal 1 supaya tidak infinite loop
        addr = if rsize > 0 { rbase + rsize } else { addr + 0x1000 };
        if rbase >= end || rbase < base { continue; }
        let clamped_size = std::cmp::min(rsize, end - rbase);
        if clamped_size == 0 { continue; }
        let prot = mbi.Protect & 0xFF;
        let readable = mbi.State == MEM_COMMIT
            && prot != 0x01 // PAGE_NOACCESS
            && prot != 0x00
            && (mbi.Protect & winapi::um::winnt::PAGE_GUARD) == 0;
        if !readable || clamped_size > 512 * 1024 * 1024 { continue; }
        let mut buf = vec![0u8; clamped_size as usize];
        let mut n: usize = 0;
        let ok = unsafe { ReadProcessMemory(h_process, rbase as LPVOID, buf.as_mut_ptr() as LPVOID, clamped_size as usize, &mut n) };
        if n >= 8 {
            buf.truncate(n);
            regions.push((rbase - base, buf));
        }
    }
    regions
}

fn scan_xrefs_in_buf(out: &mut Vec<u64>, base: u64, off: u64, buf: &[u8], target: u64) {
    if buf.len() < 7 { return; }
    let n = buf.len() - 6;
    let mut i = 0;
    while i < n {
        let b0 = buf[i];
        let op = buf[i + 1];
        // Hanya opcode 0x8D (lea) atau 0x8B (mov) dengan REX/W (48,4C) atau REX umum (40-4F)
        let rex_ok = (0x40..=0x4F).contains(&b0) && (op == 0x8D || op == 0x8B);
        if rex_ok {
            let modrm = buf[i + 2];
            if modrm & 0xC7 == 0x05 { // mod=00, rm=101 → RIP-relative
                let disp = i32::from_le_bytes(buf[i + 3..i + 7].try_into().unwrap());
                let instr_abs = base + off + i as u64;
                let computed = (instr_abs + 7) as i64 + disp as i64;
                if computed as u64 == target {
                    out.push(instr_abs);
                }
            }
        }
        i += 1;
    }
}

/// Find fungsi (alamat prolog) yang memuat `ref_addr`: scan mundur dari titik xref
/// mencari batas fungsi (ret/jmp terminator) di ≤ 4KB sebelumnya.
pub fn find_function_start(h_process: LPVOID, ref_addr: u64) -> Option<u64> {
    let scan_back: u64 = 4096;
    let start = ref_addr.saturating_sub(scan_back);
    let len = ref_addr - start;
    let mut buf = vec![0u8; len as usize];
    let mut read: usize = 0;
    let ok = unsafe {
        ReadProcessMemory(h_process, start as LPVOID, buf.as_mut_ptr() as LPVOID, len as usize, &mut read)
    };
    if ok == 0 { return None; }
    buf.truncate(read);
    let local_ref = (ref_addr - start) as usize;
    // Scan mundur: cari terminator (CC padding / ret C3 / jmp E9 4B8B8D...) lalu fungsi
    // dimulai setelahnya. Simpel: ambil byte terakhir sebelum ref yang adalah CC/90/patched padding.
    let mut j = local_ref;
    while j > 0 {
        let b = buf[j - 1];
        if b == 0xCC || b == 0xC3 || b == 0x90 {
            return Some(start + j as u64);
        }
        j -= 1;
    }
    Some(start)
}

/// Multi-pattern single-pass chunked scan. Return address per pattern (None if tidak ketemu).
/// First-byte skip + memchr-style inner loop: ~GB/s per pattern class.
pub fn scan_pattern_parallel(h_process: LPVOID, base: u64, size: u32, patterns: &[Vec<Option<u8>>]) -> Vec<Option<u64>> {
    let mut results: Vec<Option<u64>> = vec![None; patterns.len()];
    let remaining = patterns.iter().map(|p| !p.is_empty()).collect::<Vec<_>>();
    let mut still_missing = patterns.len();
    // Fallback simple jika logika index error — pakai pendekatan langsung di bawah.
    let _ = remaining;
    const CHUNK: u64 = 4 * 1024 * 1024; // 4MB
    let maxpat = patterns.iter().map(|p| p.len()).max().unwrap_or(1) as u64;
    let overlap = maxpat.saturating_sub(1);
    let mut off: u64 = 0;
    while off < size as u64 {
        if still_missing == 0 { break; }
        let chunk_len = std::cmp::min(CHUNK, size as u64 - off);
        let mut buf = vec![0u8; chunk_len as usize];
        let mut read: usize = 0;
        let t0 = std::time::Instant::now();
        // Coba baca chunk penuh dulu; kalau ada page yang tidak readable di tengah,
        // fallback ke sub-chunk 64KB supaya page readable di dalamnya tetap ter-scan.
        let mut regions: Vec<(u64, Vec<u8>)> = Vec::new();
        let mut read_full: usize = 0;
        let ok = unsafe {
            ReadProcessMemory(
                h_process,
                (base + off) as LPVOID,
                buf.as_mut_ptr() as LPVOID,
                chunk_len as usize,
                &mut read_full,
            )
        };
        if ok != 0 && read_full == chunk_len as usize {
            regions.push((off, buf[..read_full].to_vec()));
        } else if read_full >= maxpat as usize {
            // partial: pakai bagian yang terbaca
            regions.push((off, buf[..read_full].to_vec()));
            // lanjut baca sisa chunk dengan sub-chunk kecil
            let sub = 64 * 1024u64;
            let done = off + read_full as u64;
            let mut o = done;
            while o < off + chunk_len {
                let l = std::cmp::min(sub, off + chunk_len - o);
                let mut b2 = vec![0u8; l as usize];
                let mut r2: usize = 0;
                let ok2 = unsafe {
                    ReadProcessMemory(h_process, (base + o) as LPVOID, b2.as_mut_ptr() as LPVOID, l as usize, &mut r2)
                };
                if ok2 != 0 && r2 > 0 {
                    b2.truncate(r2);
                    regions.push((o, b2));
                }
                o += l;
            }
        } else {
            // full fail: baca seluruh chunk dengan sub-chunk kecil
            let sub = 64 * 1024u64;
            let mut o = off;
            while o < off + chunk_len {
                let l = std::cmp::min(sub, off + chunk_len - o);
                let mut b2 = vec![0u8; l as usize];
                let mut r2: usize = 0;
                let ok2 = unsafe {
                    ReadProcessMemory(h_process, (base + o) as LPVOID, b2.as_mut_ptr() as LPVOID, l as usize, &mut r2)
                };
                if ok2 != 0 && r2 > 0 {
                    b2.truncate(r2);
                    regions.push((o, b2));
                }
                o += l;
            }
        }
        let _ = t0.elapsed();
        for (roff, rbuf) in &regions {
            for (pi, pat) in patterns.iter().enumerate() {
                if results[pi].is_some() || pat.is_empty() { continue; }
                if let Some(idx) = find_in_buf(rbuf, pat) {
                    results[pi] = Some(base + roff + idx as u64);
                }
            }
        }
        // Chunk terakhir bisa lebih kecil dari overlap — pastikan offset selalu maju
        off += std::cmp::max(1, chunk_len.saturating_sub(overlap));
    }
    results
}

/// Find pattern in buffer — first-byte skip table untuk kecepatan.
fn find_in_buf(buf: &[u8], pattern: &[Option<u8>]) -> Option<usize> {
    if buf.len() < pattern.len() { return None; }
    // Cari first concrete (non-wildcard) byte
    let (lead, lead_off) = pattern.iter().enumerate()
        .find(|(_, b)| b.is_some())
        .map(|(i, b)| (b.unwrap(), i))?;
    let n = buf.len() - pattern.len();
    let mut i = 0usize;
    while i <= n {
        if buf[i + lead_off] == lead {
            let mut ok = true;
            for (j, p) in pattern.iter().enumerate() {
                if let Some(b) = p {
                    if buf[i + j] != *b { ok = false; break; }
                }
            }
            if ok { return Some(i); }
        }
        i += 1;
    }
    None
}

/// Scan semua committed memory (image + private) untuk pattern — lebih lambat tapi lengkap.
pub fn scan_all_memory(h_process: LPVOID, pattern: &[(Option<u8>)], max_mb: usize) -> Option<u64> {
    let mut addr: u64 = 0;
    let max_addr: u64 = 0x7FFFFFFFFFFF;
    let limit_bytes = (max_mb as u64) * 1024 * 1024;
    let mut scanned: u64 = 0;
    while addr < max_addr && scanned < limit_bytes {
        let mut mbi: MEMORY_BASIC_INFORMATION = unsafe { std::mem::zeroed() };
        let r = unsafe {
            VirtualQueryEx(h_process, addr as LPVOID, &mut mbi, std::mem::size_of::<MEMORY_BASIC_INFORMATION>())
        };
        if r == 0 {
            break;
        }
        let region_size = mbi.RegionSize as u64;
        let state = mbi.State;
        let protect = mbi.Protect;
        let is_readable = state == MEM_COMMIT
            && (protect == PAGE_READONLY
                || protect == PAGE_READWRITE
                || protect == PAGE_EXECUTE_READ
                || protect == PAGE_EXECUTE_READWRITE
                || protect == winapi::um::winnt::PAGE_WRITECOPY
                || protect == winapi::um::winnt::PAGE_EXECUTE_WRITECOPY);
        if is_readable && region_size > 0 {
            if let Some(found) = scan_pattern(h_process, mbi.BaseAddress as u64, region_size as u32, pattern) {
                return Some(found);
            }
            scanned += region_size;
        }
        addr = mbi.BaseAddress as u64 + region_size;
        if region_size == 0 {
            addr += 0x1000;
        }
    }
    None
}

/// Dump semua module yang loaded — untuk diagnosa
pub fn dump_modules(h_process: LPVOID) {
    println!("📦 Modules loaded di remote process:");
    for (name, base, size) in enum_modules(h_process) {
        println!("   {:40} base=0x{:012X} size=0x{:X} ({:.1} MB)", name, base, size, size as f64 / 1048576.0);
    }
}

/// Parse "48 89 5C 24 ? ..." IDA-style signature menjadi Vec<Option<u8>>.
pub fn parse_ida_sig(s: &str) -> Vec<Option<u8>> {
    s.split_whitespace()
        .map(|tok| {
            if tok == "?" || tok == "??" {
                None
            } else {
                Some(u8::from_str_radix(tok, 16).expect("invalid hex byte in signature"))
            }
        })
        .collect()
}

/// Scan ALL committed readable memory (private + image) for a qword that points
/// to a plausible Luau lua_State. Version-independent heuristic.
pub fn scan_lua_state_all(h_process: LPVOID, max_mb: usize, limit: usize) -> Vec<u64> {
    let mut found = Vec::new();
    let mut addr: u64 = 0;
    let max_addr: u64 = 0x7FFFFFFFFFFF;
    let cap = (max_mb as u64) * 1024 * 1024;
    let mut scanned: u64 = 0;
    while addr < max_addr && scanned < cap {
        let mut mbi: MEMORY_BASIC_INFORMATION = unsafe { std::mem::zeroed() };
        let r = unsafe {
            VirtualQueryEx(h_process, addr as LPVOID, &mut mbi, std::mem::size_of::<MEMORY_BASIC_INFORMATION>())
        };
        if r == 0 { break; }
        let rbase = mbi.BaseAddress as u64;
        let rsize = mbi.RegionSize as u64;
        addr = rbase + rsize;
        let protect = mbi.Protect;
        let readable = mbi.State == MEM_COMMIT
            && (protect == PAGE_READONLY
                || protect == PAGE_READWRITE
                || protect == PAGE_EXECUTE_READ
                || protect == PAGE_EXECUTE_READWRITE
                || protect == winapi::um::winnt::PAGE_WRITECOPY
                || protect == winapi::um::winnt::PAGE_EXECUTE_WRITECOPY);
        if !readable || rsize == 0 || rsize > 256 * 1024 * 1024 { continue; }
        // fokus region private (heap tempat lua_State dialokasikan) & image (global)
        if mbi.Type != winapi::um::winnt::MEM_PRIVATE && mbi.Type != MEM_IMAGE { continue; }

        let mut buf = vec![0u8; rsize as usize];
        let mut n: usize = 0;
        let ok = unsafe { ReadProcessMemory(h_process, rbase as LPVOID, buf.as_mut_ptr() as LPVOID, rsize as usize, &mut n) };
        if ok == 0 { continue; }
        scanned += n as u64;

        for off in (0..n.saturating_sub(8)).step_by(8) {
            let cand = u64::from_le_bytes(buf[off..off + 8].try_into().unwrap());
            if cand < 0x10000 || cand > 0x7FFFFFFFFFFF { continue; }
            if looks_like_lua_state(h_process, cand) {
                println!("   🔎 lua_State candidate 0x{:X} (ref at 0x{:X})", cand, rbase + off as u64);
                found.push(cand);
                if found.len() >= limit { return found; }
            }
        }
    }
    println!("   scanned {:.1} MB, {} candidate(s)", scanned as f64 / 1048576.0, found.len());
    found
}

/// Scan SEMUA readable memory untuk string ASCII target. Return semua alamat yang ditemukan.
pub fn scan_strings(h_process: LPVOID, targets: &[&str]) -> Vec<(String, u64)> {
    let mut found: Vec<(String, u64)> = Vec::new();
    let mut addr: u64 = 0;
    let max_addr: u64 = 0x7FFFFFFFFFFF;
    let needles: Vec<Vec<u8>> = targets.iter().map(|s| s.as_bytes().to_vec()).collect();
    while addr < max_addr {
        let mut mbi: MEMORY_BASIC_INFORMATION = unsafe { std::mem::zeroed() };
        let r = unsafe {
            VirtualQueryEx(h_process, addr as LPVOID, &mut mbi, std::mem::size_of::<MEMORY_BASIC_INFORMATION>())
        };
        if r == 0 { break; }
        let rbase = mbi.BaseAddress as u64;
        let rsize = mbi.RegionSize as u64;
        addr = rbase + rsize;
        let protect = mbi.Protect;
        let readable = mbi.State == MEM_COMMIT
            && (protect == PAGE_READONLY
                || protect == PAGE_READWRITE
                || protect == PAGE_EXECUTE_READ
                || protect == PAGE_EXECUTE_READWRITE
                || protect == winapi::um::winnt::PAGE_WRITECOPY
                || protect == winapi::um::winnt::PAGE_EXECUTE_WRITECOPY);
        if !readable || rsize == 0 || rsize > 512 * 1024 * 1024 { continue; }
        let mut buf = vec![0u8; rsize as usize];
        let mut n: usize = 0;
        let ok = unsafe { ReadProcessMemory(h_process, rbase as LPVOID, buf.as_mut_ptr() as LPVOID, rsize as usize, &mut n) };
        if ok == 0 || n < 16 { continue; }
        buf.truncate(n);
        for (ti, t) in needles.iter().enumerate() {
            if t.is_empty() { continue; }
            let mut i = 0usize;
            while i + t.len() <= buf.len() {
                if &buf[i..i + t.len()] == t.as_slice() {
                    found.push((targets[ti].to_string(), rbase + i as u64));
                    i += t.len();
                } else {
                    i += 1;
                }
            }
        }
    }
    found
}

fn is_readable_addr(h: LPVOID, a: u64) -> bool {
    let mut mbi: MEMORY_BASIC_INFORMATION = unsafe { std::mem::zeroed() };
    let r = unsafe { VirtualQueryEx(h, a as LPVOID, &mut mbi, std::mem::size_of::<MEMORY_BASIC_INFORMATION>()) };
    r != 0 && mbi.State == MEM_COMMIT
}

/// Heuristik lua_State Luau: tt byte kecil, top/global/ci pointer valid readable
fn looks_like_lua_state(h: LPVOID, addr: u64) -> bool {
    let mut buf = [0u8; 64];
    let mut n: usize = 0;
    let ok = unsafe { ReadProcessMemory(h, addr as LPVOID, buf.as_mut_ptr() as LPVOID, buf.len(), &mut n) };
    if ok == 0 || n < 48 { return false; }
    let tt = buf[0];
    if tt > 20 { return false; }
    let top = u64::from_le_bytes(buf[8..16].try_into().unwrap());
    let global = u64::from_le_bytes(buf[16..24].try_into().unwrap());
    let ci = u64::from_le_bytes(buf[24..32].try_into().unwrap());
    if top == 0 || global == 0 || ci == 0 { return false; }
    is_readable_addr(h, top) && is_readable_addr(h, global) && is_readable_addr(h, ci)
}
