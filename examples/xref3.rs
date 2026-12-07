use roblox_executor::roblox::read_regions_pub;
use winapi::shared::minwindef::LPVOID;
fn main() {
    let args: Vec<String> = std::env::args().collect();
    let pid: u32 = args[1].parse().unwrap();
    let target = u64::from_str_radix(args[2].trim_start_matches("0x"), 16).unwrap();
    let base = 0x7FF6387C0000u64;
    let size = 0x94D4000u32;
    let h: LPVOID = unsafe { winapi::um::processthreadsapi::OpenProcess(0x410, 0, pid) } as LPVOID;
    // phase 1: collect all rip-rel xref candidates in module → the VALUE they point to
    // phase 2: for the heap copy target
    let mut cnt = 0u64;
    for (off, buf) in read_regions_pub(h, base, size) {
        let mut i = 0;
        while i + 10 <= buf.len() {
            let b0 = buf[i];
            let op = buf[i+1];
            if (0x40..=0x4F).contains(&b0) && (op == 0x8D || op == 0x8B) && buf[i+2] & 0xC7 == 0x05 {
                let disp = i32::from_le_bytes(buf[i+3..i+7].try_into().unwrap()) as i64;
                let instr = base + off + i as u64;
                let computed = instr.wrapping_add(7).wrapping_add(disp as u64);
                if computed == target { println!("REX xref @ 0x{:X} (RVA 0x{:X})", instr, instr - base); cnt += 1; }
            }
            if buf[i+1] & 0xC7 == 0x05 && (op == 0x8D || op == 0x8B) {
                let disp = i32::from_le_bytes(buf[i+2..i+6].try_into().unwrap()) as i64;
                let instr = base + off + i as u64;
                let computed = instr.wrapping_add(6).wrapping_add(disp as u64);
                if computed == target { println!("noREX xref @ 0x{:X} (RVA 0x{:X})", instr, instr - base); cnt += 1; }
            }
            i += 1;
        }
    }
    println!("module xrefs to heap string: {}", cnt);
}
