// calls.rs — dump all E8 rel32 call targets in a range
use roblox_executor::roblox::read_regions_pub;
use winapi::um::processthreadsapi::OpenProcess;
use winapi::um::winnt::PROCESS_VM_READ;
use winapi::shared::minwindef::LPVOID;
use std::env;

fn find_pid(name: &str) -> Option<u32> {
    use winapi::um::tlhelp32::*;
    unsafe {
        let snap = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if snap as usize == std::usize::MAX { return None; }
        let mut pe: PROCESSENTRY32W = std::mem::zeroed();
        pe.dwSize = std::mem::size_of::<PROCESSENTRY32W>() as u32;
        let mut ok = Process32FirstW(snap, &mut pe) != 0;
        while ok {
            let n = String::from_utf16_lossy(&pe.szExeFile);
            if n.to_lowercase().contains(name) { winapi::um::handleapi::CloseHandle(snap); return Some(pe.th32ProcessID); }
            ok = Process32NextW(snap, &mut pe) != 0;
        }
        winapi::um::handleapi::CloseHandle(snap);
        None
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let start = u64::from_str_radix(&args[1], 16).unwrap();
    let len: usize = args[2].parse().unwrap();
    let pid: u32 = args.get(3).map(|s| s.parse().unwrap()).or_else(|| find_pid("robloxplayerbeta")).unwrap();
    let h: LPVOID = unsafe { OpenProcess(PROCESS_VM_READ, 0, pid) };
    // read len bytes at start
    let mut buf = vec![0u8; len];
    let mut r: usize = 0;
    let ok = unsafe { winapi::um::memoryapi::ReadProcessMemory(h, start as *const _, buf.as_mut_ptr() as *mut _, len, &mut r) };
    println!("ok={} read={}", ok, r);
    buf.truncate(r);
    let mut i = 0;
    while i + 5 <= buf.len() {
        if buf[i] == 0xE8 {
            let rel = i32::from_le_bytes(buf[i+1..i+5].try_into().unwrap());
            let tgt = (start + i as u64 + 5) as i64 + rel as i64;
            println!("call at 0x{:X} (+0x{:X}) -> 0x{:X}", start + i as u64, i, tgt);
        }
        i += 1;
    }
}
