// findsub.rs — cari sub-pattern di RX readable module via read_regions (lib)
use roblox_executor::scanner;
use winapi::um::processthreadsapi::OpenProcess;
use winapi::um::winnt::PROCESS_VM_READ;
use winapi::um::winnt::PROCESS_QUERY_INFORMATION;
fn main() {
    let args: Vec<String> = std::env::args().collect();
    let pid: u32 = args[1].parse().unwrap();
    let h = unsafe { OpenProcess(PROCESS_VM_READ | PROCESS_QUERY_INFORMATION, 0, pid) };
    // module list
    let mods = scanner::enum_modules(h);
    let (base, size) = mods.iter().find(|(n, _, _)| n.to_lowercase().contains("robloxplayerbeta")).map(|(_, b, s)| (*b, *s)).unwrap();
    println!("base=0x{:X} size=0x{:X}", base, size);
    let pat = scanner::parse_ida_sig("48 FF C3 80 3C 1A 00 75 F7");
    let mut hits = 0;
    for (off, buf) in scanner::read_regions(h, base, size) {
        // hanya region executable? read_regions tak menyimpan prot — scan semua, filter manual by entropy nanti
        let mut i = 0;
        if buf.len() < pat.len() { continue; }
        while i + pat.len() <= buf.len() {
            if buf[i..i+pat.len()] == pat[..].iter().map(|o| o.unwrap()).collect::<Vec<u8>>()[..] {
                let abs = base + off + i as u64;
                println!("HIT at 0x{:X} (RVA 0x{:X})", abs, abs - base);
                hits += 1;
                if hits > 10 { return; }
            }
            i += 1;
        }
    }
    println!("total hits: {}", hits);
}
