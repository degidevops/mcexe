use winapi::um::memoryapi::{ReadProcessMemory, VirtualQueryEx};
use winapi::um::winnt::{MEMORY_BASIC_INFORMATION, MEM_COMMIT, MEM_PRIVATE};
use winapi::shared::minwindef::LPVOID;
use std::collections::HashMap;
fn rd(h: LPVOID, a: u64, n: usize) -> Vec<u8> {
    let mut v = vec![0u8; n]; let mut k = 0usize;
    unsafe { ReadProcessMemory(h, a as LPVOID, v.as_mut_ptr() as LPVOID, n, &mut k); }
    v.truncate(k); v
}
fn main() {
    let pid: u32 = std::env::args().nth(1).unwrap().parse().unwrap();
    let h = unsafe { winapi::um::processthreadsapi::OpenProcess(
        winapi::um::winnt::PROCESS_VM_READ | winapi::um::winnt::PROCESS_QUERY_INFORMATION, 0, pid) } as LPVOID;
    let mut addr = 0u64; let mut scanned = 0u64;
    let mut states: Vec<u64> = vec![];
    while addr < 0x7FFFFFFFFFFF && scanned < 512*1024*1024 {
        let mut mbi: MEMORY_BASIC_INFORMATION = unsafe { std::mem::zeroed() };
        if unsafe { VirtualQueryEx(h, addr as LPVOID, &mut mbi, std::mem::size_of::<MEMORY_BASIC_INFORMATION>()) } == 0 { break; }
        let rb = mbi.BaseAddress as u64; let rs = mbi.RegionSize as u64;
        addr = rb + rs;
        if mbi.State != MEM_COMMIT || mbi.Type != MEM_PRIVATE { continue; }
        if mbi.Protect != winapi::um::winnt::PAGE_READWRITE { continue; }
        if rs > 64*1024*1024 { continue; }
        let buf = rd(h, rb, rs as usize); scanned += buf.len() as u64;
        for off in (0..buf.len().saturating_sub(0x30)).step_by(8) {
            let cand = rb + off as u64;
            let tt = buf[off+0x08];
            let global = u64::from_le_bytes(buf[off+0x10..off+0x18].try_into().unwrap());
            let top = u64::from_le_bytes(buf[off+0x20..off+0x28].try_into().unwrap());
            let base_s = u64::from_le_bytes(buf[off+0x28..off+0x30].try_into().unwrap());
            if tt != 8 || global == 0 || top == 0 || base_s == 0 { continue; }
            if !(top > cand && top < cand + 0x10000) { continue; }
            if !(base_s > cand && base_s < cand + 0x10000) { continue; }
            if global > 0x7F0000000000 { continue; }
            if global < 0x10000 { continue; }  // buang nilai kecil seperti 0xF
            states.push(cand);
        }
    }
    let mut freq: HashMap<u64, Vec<u64>> = HashMap::new();
    for &s in &states {
        let b = rd(h, s + 0x10, 8);
        if b.len() == 8 { let g = u64::from_le_bytes(b.try_into().unwrap()); freq.entry(g).or_default().push(s); }
    }
    let mut sorted: Vec<_> = freq.iter().collect();
    sorted.sort_by(|a, b| b.1.len().cmp(&a.1.len()));
    println!("states valid: {}", states.len());
    for (g, ss) in sorted.iter().take(5) {
        println!("global 0x{:X} → {} state: {:?}", g, ss.len(), ss.iter().map(|x| format!("0x{:X}", x)).collect::<Vec<_>>());
    }
}
