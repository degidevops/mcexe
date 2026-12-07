use roblox_executor::roblox::read_regions_pub;
use winapi::shared::minwindef::LPVOID;
fn main() {
    let pid: u32 = std::env::args().nth(1).unwrap().parse().unwrap();
    let base = 0x7FF6387C0000u64;
    let size = 0x94D4000u32;
    let h: LPVOID = unsafe { winapi::um::processthreadsapi::OpenProcess(0x410, 0, pid) } as LPVOID;
    let regions = read_regions_pub(h, base, size);
    println!("{} regions", regions.len());
    let mut total = 0u64;
    for (off, buf) in &regions {
        total += buf.len() as u64;
        // check for typical x64 function prologue 48 89 5C 24 (mov [rsp+..], rbx)
        let mut prologues = 0;
        for i in 0..buf.len().saturating_sub(4) {
            if buf[i] == 0x48 && buf[i+1] == 0x89 && buf[i+2] == 0x5C && buf[i+3] == 0x24 { prologues += 1; }
        }
        if prologues > 100 || buf.len() > 100000 {
            println!("  region off=0x{:X} len=0x{:X} prologues48895C24={}", off, buf.len(), prologues);
        }
    }
    println!("total {:.1} MB", total as f64 / 1048576.0);
}
