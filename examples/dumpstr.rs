use winapi::shared::minwindef::LPVOID;
use winapi::um::memoryapi::ReadProcessMemory;
use winapi::um::processthreadsapi::OpenProcess;
use winapi::um::winnt::PROCESS_VM_READ;
use winapi::um::handleapi::CloseHandle;
fn main() {
    let pid: u32 = std::env::args().nth(1).unwrap().parse().unwrap();
    let addr = u64::from_str_radix(std::env::args().nth(2).unwrap().trim_start_matches("0x"), 16).unwrap();
    let h = unsafe { OpenProcess(PROCESS_VM_READ, 0, pid) };
    let mut db = [0u8; 0x100];
    let mut r: usize = 0;
    let ok = unsafe { ReadProcessMemory(h as LPVOID, addr as LPVOID, db.as_mut_ptr() as LPVOID, 0x100, &mut r) };
    println!("ok={} read={}", ok, r);
    for row in 0..16 {
        let line: Vec<String> = db[row*16..row*16+16].iter().map(|b| format!("{:02X}", b)).collect();
        let ascii: String = db[row*16..row*16+16].iter().map(|b| if (0x20..0x7F).contains(b) { *b as char } else { '.' }).collect();
        println!("  +{:03X}  {}  |{}|", row*16, line.join(" "), ascii);
    }
}
