use roblox_executor::roblox::read_regions_pub;
use winapi::shared::minwindef::LPVOID;
fn main() {
    let pid: u32 = std::env::args().nth(1).unwrap().parse().unwrap();
    let base = 0x7FF8CB660000u64;
    let size = 0x11D0000u32;
    let h: LPVOID = unsafe { winapi::um::processthreadsapi::OpenProcess(0x410, 0, pid) } as LPVOID;
    let needles: Vec<&[u8]> = vec![b"Script Start", b"luau", b"lua_State", b"luau_load", b"getGlobalState", b"Luau"];
    for (off, buf) in read_regions_pub(h, base, size) {
        for t in &needles {
            let mut i = 0;
            while i + t.len() <= buf.len() {
                if &buf[i..i+t.len()] == *t {
                    println!("{} @ 0x{:X}", String::from_utf8_lossy(t), base + off + i as u64);
                }
                i += 1;
            }
        }
    }
    println!("done");
}
