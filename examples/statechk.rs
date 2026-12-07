use roblox_executor::scanner::scan_lua_state_all;
use winapi::um::memoryapi::ReadProcessMemory;
use winapi::shared::minwindef::LPVOID;
fn main() {
    let pid: u32 = std::env::args().nth(1).unwrap().parse().unwrap();
    let h = unsafe { winapi::um::processthreadsapi::OpenProcess(
        winapi::um::winnt::PROCESS_VM_READ | winapi::um::winnt::PROCESS_QUERY_INFORMATION, 0, pid) };
    assert!(!h.is_null());
    let cands = scan_lua_state_all(h as LPVOID, 256, 24);
    println!("== {} kandidat ==", cands.len());
    for c in &cands {
        let mut b = [0u8; 64]; let mut n = 0usize;
        unsafe { ReadProcessMemory(h as LPVOID, *c as LPVOID, b.as_mut_ptr() as LPVOID, 64, &mut n); }
        let tt = b[0x08];
        let global = u64::from_le_bytes(b[0x10..0x18].try_into().unwrap());
        let ci = u64::from_le_bytes(b[0x18..0x20].try_into().unwrap());
        let top = u64::from_le_bytes(b[0x20..0x28].try_into().unwrap());
        let b11 = b[0x0B];
        println!("cand 0x{:X} tt={} status={} global=0x{:X} ci=0x{:X} top=0x{:X}",
                 c, tt, b11, global, ci, top);
    }
}
