use winapi::um::memoryapi::{ReadProcessMemory, VirtualQueryEx};
use winapi::um::winnt::{MEMORY_BASIC_INFORMATION, MEM_COMMIT, MEM_PRIVATE};
use winapi::shared::minwindef::LPVOID;
fn rd(h: LPVOID, a: u64, n: usize) -> Vec<u8> {
    let mut v = vec![0u8; n]; let mut k = 0usize;
    unsafe { ReadProcessMemory(h, a as LPVOID, v.as_mut_ptr() as LPVOID, n, &mut k); }
    v.truncate(k); v
}
fn main() {
    let pid: u32 = std::env::args().nth(1).unwrap().parse().unwrap();
    let h = unsafe { winapi::um::processthreadsapi::OpenProcess(
        winapi::um::winnt::PROCESS_VM_READ | winapi::um::winnt::PROCESS_QUERY_INFORMATION, 0, pid) } as LPVOID;
    // kandidat lua_State: tt@8==8, global@0x10 heap, ci@0x18, top@0x20 dalam range [state, state+0x2000)
    // dan stack:last@0x28 mirip. Scan private heap regions sampai 512MB.
    let mut addr = 0u64;
    let mut scanned = 0u64;
    let mut hits = vec![];
    while addr < 0x7FFFFFFFFFFF && scanned < 512*1024*1024 {
        let mut mbi: MEMORY_BASIC_INFORMATION = unsafe { std::mem::zeroed() };
        if unsafe { VirtualQueryEx(h, addr as LPVOID, &mut mbi, std::mem::size_of::<MEMORY_BASIC_INFORMATION>()) } == 0 { break; }
        let rb = mbi.BaseAddress as u64; let rs = mbi.RegionSize as u64;
        addr = rb + rs;
        if mbi.State != MEM_COMMIT || mbi.Type != MEM_PRIVATE { continue; }
        if !(mbi.Protect == winapi::um::winnt::PAGE_READWRITE) { continue; }
        if rs > 64*1024*1024 { continue; }
        let buf = rd(h, rb, rs as usize);
        scanned += buf.len() as u64;
        for off in (0..buf.len().saturating_sub(0x30)).step_by(8) {
            let cand = rb + off as u64;
            let tt = buf[off+0x08];
            let global = u64::from_le_bytes(buf[off+0x10..off+0x18].try_into().unwrap());
            let top = u64::from_le_bytes(buf[off+0x20..off+0x28].try_into().unwrap());
            let base_s = u64::from_le_bytes(buf[off+0x28..off+0x30].try_into().unwrap());
            if tt != 8 { continue; }
            // global & stack harus heap; top dalam stack array; base_s (stack_last) heap
            if global == 0 || top == 0 || base_s == 0 { continue; }
            if !(top > cand && top < cand + 0x10000) { continue; }
            if !(base_s > cand && base_s < cand + 0x10000) { continue; }
            hits.push((cand, global, top, base_s));
        }
    }
    println!("scanned 0x{:X} bytes, {} kandidat tt=8", scanned, hits.len());
    for (c, g, t, b) in hits.iter().take(20) {
        println!("state 0x{:X} global=0x{:X} top=0x{:X} last=0x{:X}", c, g, t, b);
    }
}
