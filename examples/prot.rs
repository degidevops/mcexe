// prot.rs — cek apakah VirtualProtectEx bisa membuka page NOACCESS Hyperion untuk dibaca
use winapi::shared::minwindef::LPVOID;
use winapi::um::memoryapi::{VirtualQueryEx, ReadProcessMemory, VirtualProtectEx};
use winapi::um::processthreadsapi::OpenProcess;
use winapi::um::winnt::{MEMORY_BASIC_INFORMATION, MEM_COMMIT, PROCESS_VM_OPERATION, PROCESS_VM_READ, PAGE_NOACCESS};
use winapi::um::tlhelp32::{PROCESSENTRY32W, TH32CS_SNAPPROCESS, CreateToolhelp32Snapshot, Process32FirstW, Process32NextW};

fn find_pid(name: &str) -> Option<u32> {
    unsafe {
        let snap = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if snap as usize == std::usize::MAX { return None; }
        let mut pe: PROCESSENTRY32W = std::mem::zeroed();
        pe.dwSize = std::mem::size_of::<PROCESSENTRY32W>() as u32;
        let mut first = Process32FirstW(snap, &mut pe) != 0;
        while first {
            let n = String::from_utf16_lossy(&pe.szExeFile);
            if n.to_lowercase().contains(name) { winapi::um::handleapi::CloseHandle(snap); return Some(pe.th32ProcessID); }
            first = Process32NextW(snap, &mut pe) != 0;
        }
        winapi::um::handleapi::CloseHandle(snap);
        None
    }
}

fn main() {
    let pid = find_pid("robloxplayerbeta").expect("Roblox not found");
    println!("PID: {}", pid);
    let h = unsafe { OpenProcess(PROCESS_VM_READ | PROCESS_VM_OPERATION | winapi::um::winnt::PROCESS_QUERY_INFORMATION, 0, pid) };
    if h.is_null() { println!("OpenProcess failed: {}", unsafe { winapi::um::errhandlingapi::GetLastError() }); return; }
    println!("OpenProcess OK");

    // target: module RobloxPlayerBeta.exe — cari via alamat yang kita tahu dari scan sebelumnya.
    // Ambil module list via EnumProcessModules untuk dapat base+size.
    use winapi::um::psapi::{EnumProcessModules, GetModuleBaseNameW, GetModuleInformation, MODULEINFO};
    use winapi::shared::minwindef::HMODULE;
    let mut modules: Vec<HMODULE> = vec![0 as HMODULE; 1024];
    let mut needed = 0u32;
    let r = unsafe { EnumProcessModules(h, modules.as_mut_ptr(), (modules.len()*std::mem::size_of::<HMODULE>()) as u32, &mut needed) };
    if r == 0 { println!("EnumProcessModules failed"); return; }
    let count = needed as usize / std::mem::size_of::<HMODULE>();
    modules.truncate(count);
    let mut base = 0u64; let mut size = 0u32;
    for m in modules {
        let mut nb = [0u16; 260];
        let len = unsafe { GetModuleBaseNameW(h, m, nb.as_mut_ptr(), 260) };
        let name = String::from_utf16_lossy(&nb[..len as usize]);
        if name.eq_ignore_ascii_case("RobloxPlayerBeta.exe") {
            let mut info = MODULEINFO { lpBaseOfDll: std::ptr::null_mut(), SizeOfImage: 0, EntryPoint: std::ptr::null_mut() };
            unsafe { GetModuleInformation(h, m, &mut info, std::mem::size_of::<MODULEINFO>() as u32) };
            base = info.lpBaseOfDll as u64; size = info.SizeOfImage;
        }
    }
    println!("module base=0x{:X} size=0x{:X}", base, size);

    // enumerasi region NOACCESS dalam module, coba VirtualProtectEx → baca → kembalikan
    let mut addr = base;
    let end = base + size as u64;
    let mut total_noaccess = 0u64;
    let mut total_opened = 0u64;
    let mut opened_bytes = 0u64;
    let mut first_few = 0;
    while addr < end {
        let mut mbi: MEMORY_BASIC_INFORMATION = unsafe { std::mem::zeroed() };
        let r = unsafe { VirtualQueryEx(h, addr as *const _, &mut mbi, std::mem::size_of::<MEMORY_BASIC_INFORMATION>()) };
        if r == 0 { break; }
        let rbase = mbi.BaseAddress as u64;
        let rsize = mbi.RegionSize as u64;
        addr = if rsize > 0 { rbase + rsize } else { addr + 0x1000 };
        if mbi.State == MEM_COMMIT && mbi.Protect == PAGE_NOACCESS && rbase >= base && rbase < end && first_few < 5 {
            first_few += 1;
            let mut old = 0u32;
            let ok = unsafe { VirtualProtectEx(h, rbase as LPVOID, rsize as usize, 0x02 /*PAGE_READONLY*/, &mut old) };
            if ok != 0 {
                let mut buf = vec![0u8; rsize as usize];
                let mut n = 0usize;
                let rok = unsafe { ReadProcessMemory(h, rbase as *const _, buf.as_mut_ptr() as *mut _, rsize as usize, &mut n) };
                let mut old2 = 0u32;
                unsafe { VirtualProtectEx(h, rbase as LPVOID, rsize as usize, old, &mut old2); }
                println!("  NOACCESS region 0x{:X}+0x{:X}: protect OK, read ok={} n={}", rbase, rsize, rok, n);
                if n > 0 {
                    total_opened += 1; opened_bytes += n as u64;
                    // print first 32 bytes
                    let line: Vec<String> = buf[..32.min(n)].iter().map(|b| format!("{:02X}", b)).collect();
                    println!("    first bytes: {}", line.join(" "));
                }
            } else {
                println!("  NOACCESS region 0x{:X}+0x{:X}: VirtualProtectEx FAILED (err={})", rbase, rsize, unsafe { winapi::um::errhandlingapi::GetLastError() });
            }
        }
        if mbi.State == MEM_COMMIT && mbi.Protect == PAGE_NOACCESS && rbase >= base && rbase < end {
            total_noaccess += rsize;
        }
    }
    println!("total NOACCESS: 0x{:X} bytes; opened: {} regions, 0x{:X} bytes readable", total_noaccess, total_opened, opened_bytes);
}
