use roblox_executor::roblox::read_regions_pub;
use winapi::shared::minwindef::LPVOID;
fn main() {
    let pid: u32 = std::env::args().nth(1).unwrap().parse().unwrap();
    let base = 0x7FF6387C0000u64;
    let size = 0x94D4000u32;
    let h: LPVOID = unsafe { winapi::um::processthreadsapi::OpenProcess(0x410, 0, pid) } as LPVOID;
    let needle = b"Script Start";
    for (off, buf) in read_regions_pub(h, base, size) {
        let mut i = 0;
        while i + needle.len() <= buf.len() {
            if &buf[i..i+needle.len()] == needle {
                println!("found at 0x{:X} (RVA 0x{:X})", base + off + i as u64, off + i as u64);
            }
            i += 1;
        }
    }
    println!("done");
}
