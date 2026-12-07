// dumpcode.rs — dump N bytes at absolute address (hex rows)
use winapi::um::processthreadsapi::OpenProcess;
use winapi::um::winnt::PROCESS_VM_READ;
use winapi::shared::minwindef::LPVOID;
fn main() {
    let args: Vec<String> = std::env::args().collect();
    let addr = u64::from_str_radix(args[1].trim_start_matches("0x"), 16).expect("addr");
    let n: usize = args[2].parse().expect("len");
    let pid: u32 = args[3].parse().expect("pid");
    let h = unsafe { OpenProcess(PROCESS_VM_READ, 0, pid) };
    let mut buf = vec![0u8; n];
    let mut r: usize = 0;
    let ok = unsafe { winapi::um::memoryapi::ReadProcessMemory(h, addr as LPVOID, buf.as_mut_ptr() as *mut _, n, &mut r) };
    println!("ok={} read={}", ok, r);
    for row in 0..(r / 16) {
        let off = row * 16;
        let line: Vec<String> = buf[off..off + 16].iter().map(|b| format!("{:02X}", b)).collect();
        let ascii: String = buf[off..off + 16].iter().map(|b| if b.is_ascii_graphic() || *b == b' ' { *b as char } else { '.' }).collect();
        println!("0x{:X}  {}  |{}|", addr + off as u64, line.join(" "), ascii);
    }
}
