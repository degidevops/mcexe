use winapi::um::memoryapi::ReadProcessMemory;
use winapi::shared::minwindef::LPVOID;
fn main() {
    let pid: u32 = std::env::args().nth(1).unwrap().parse().unwrap();
    let h = unsafe { winapi::um::processthreadsapi::OpenProcess(
        winapi::um::winnt::PROCESS_VM_READ | winapi::um::winnt::PROCESS_QUERY_INFORMATION, 0, pid) };
    let mut base = 0u64;
    let mut size = 0u32;
    roblox_executor::scanner::dump_modules(h as LPVOID);
    if let Some((b, s)) = roblox_executor::scanner::find_module(h as LPVOID, "RobloxPlayerBeta.exe") { base = b; size = s; }
    println!("base=0x{:X} size=0x{:X}", base, size);
    // state nyata
    let s: u64 = u64::from_str_radix(std::env::args().nth(2).unwrap().trim_start_matches("0x"), 16).unwrap();
    let mut b = [0u8; 0x120]; let mut n = 0usize;
    unsafe { ReadProcessMemory(h as LPVOID, s as LPVOID, b.as_mut_ptr() as LPVOID, b.len(), &mut n); }
    for row in 0..9 {
        let off = row*32;
        if off+32 > b.len() { break; }
        print!("+0x{:03X} ", off);
        for i in 0..32 { print!("{:02X} ", b[off+i]); }
        println!();
    }
    // apakah global & ci dalam module?
    let global = u64::from_le_bytes(b[0x10..0x18].try_into().unwrap());
    let ci = u64::from_le_bytes(b[0x18..0x20].try_into().unwrap());
    println!("global in module: {} ci in module: {}", global >= base && global < base + size as u64, ci >= base && ci < base + size as u64);
}
