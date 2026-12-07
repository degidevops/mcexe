use winapi::um::memoryapi::VirtualQueryEx;
use winapi::um::winnt::{MEMORY_BASIC_INFORMATION, MEM_COMMIT};
use winapi::um::processthreadsapi::OpenProcess;
use winapi::um::winnt::PROCESS_VM_READ;
use winapi::um::psapi::{EnumProcessModules, GetModuleBaseNameW, GetModuleInformation, MODULEINFO};
use winapi::shared::minwindef::{DWORD, HMODULE};
use winapi::um::handleapi::CloseHandle;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let pid: u32 = args[1].parse().unwrap();
    let h = unsafe { OpenProcess(0x410, 0, pid) };
    let mut modules: Vec<HMODULE> = vec![0 as HMODULE; 1024];
    let mut needed: DWORD = 0;
    unsafe {
        EnumProcessModules(h, modules.as_mut_ptr(), 1024*8, &mut needed);
        let count = needed as usize / 8;
        modules.truncate(count);
        for m in modules {
            let mut name = [0u16; 260];
            let len = GetModuleBaseNameW(h, m, name.as_mut_ptr(), 260);
            let n = String::from_utf16_lossy(&name[..len as usize]);
            if !n.to_lowercase().contains("roblox") { continue; }
            let mut info = MODULEINFO { lpBaseOfDll: std::ptr::null_mut(), SizeOfImage: 0, EntryPoint: std::ptr::null_mut() };
            GetModuleInformation(h, m, &mut info, std::mem::size_of::<MODULEINFO>() as DWORD);
            let base = info.lpBaseOfDll as u64;
            let size = info.SizeOfImage as u64;
            println!("\n=== {} base=0x{:X} size=0x{:X}", n, base, size);
            // region map
            let mut addr = base;
            let end = base + size;
            let mut tot: std::collections::HashMap<u32, u64> = std::collections::HashMap::new();
            while addr < end {
                let mut mbi: MEMORY_BASIC_INFORMATION = std::mem::zeroed();
                let r = VirtualQueryEx(h, addr as *const _, &mut mbi, std::mem::size_of::<MEMORY_BASIC_INFORMATION>());
                if r == 0 { break; }
                let rb = mbi.BaseAddress as u64;
                let rs = mbi.RegionSize as u64;
                addr = if rs > 0 { rb + rs } else { addr + 0x1000 };
                if mbi.State == MEM_COMMIT { *tot.entry(mbi.Protect & 0xFF).or_insert(0) += rs; }
            }
            for (p, t) in &tot { println!("  prot=0x{:02X} {:.1} MB", p, *t as f64/1048576.0); }
        }
    }
    unsafe { CloseHandle(h); }
}
