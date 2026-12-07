// dump region map of RobloxPlayerBeta.exe module — pakai approach yang sama dgn main
use winapi::um::memoryapi::VirtualQueryEx;
use winapi::um::winnt::{MEMORY_BASIC_INFORMATION, MEM_COMMIT};
use winapi::um::processthreadsapi::OpenProcess;
use winapi::um::winnt::PROCESS_VM_READ;
use winapi::shared::minwindef::DWORD;
use winapi::um::tlhelp32::{PROCESSENTRY32W, TH32CS_SNAPPROCESS, CreateToolhelp32Snapshot, Process32FirstW, Process32NextW};
use winapi::um::handleapi::CloseHandle;

fn main() {
    let pid: DWORD;
    unsafe {
        let snapshot = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if snapshot as DWORD == 0xFFFFFFFF { println!("snapshot fail"); return; }
        let mut pe: PROCESSENTRY32W = std::mem::zeroed();
        pe.dwSize = std::mem::size_of::<PROCESSENTRY32W>() as DWORD;
        if Process32FirstW(snapshot, &mut pe) == 0 { println!("first fail"); return; }
        let target: Vec<u16> = "RobloxPlayerBeta.exe\0".encode_utf16().collect();
        pid = loop {
            let n = target.len() - 1;
            if pe.szExeFile[..n] == target[..n] { break pe.th32ProcessID; }
            if Process32NextW(snapshot, &mut pe) == 0 { println!("not found"); return; }
        };
        CloseHandle(snapshot);
    }
    println!("pid={}", pid);
    let h = unsafe { OpenProcess(0x0410, 0, pid) };
    let base: u64 = 0x7FF6387C0000;
    let size: u64 = 0x94D4000;
    let mut addr = base;
    let end = base + size;
    while addr < end {
        let mut mbi: MEMORY_BASIC_INFORMATION = unsafe { std::mem::zeroed() };
        let r = unsafe { VirtualQueryEx(h, addr as *const _, &mut mbi, std::mem::size_of::<MEMORY_BASIC_INFORMATION>()) };
        if r == 0 { println!("vq fail at 0x{:X}", addr); break; }
        let state = if mbi.State == MEM_COMMIT { "COMMIT" } else { "FREE  " };
        println!("  +0x{:09X} size=0x{:08X} {} prot=0x{:02X} type=0x{:02X}", (mbi.BaseAddress as u64) - base, mbi.RegionSize as u64, state, mbi.Protect & 0xFF, mbi.Type & 0xFF);
        addr = mbi.BaseAddress as u64 + mbi.RegionSize as u64;
    }
}
