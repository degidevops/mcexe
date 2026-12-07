// Cari QWORD di seluruh modul yang nilainya = target (pointer table entry), lalu LEA xref ke slot itu
use winapi::shared::minwindef::LPVOID;
fn main() {
    let args: Vec<String> = std::env::args().collect();
    let pid: u32 = args[1].parse().unwrap();
    let target = u64::from_str_radix(args[2].trim_start_matches("0x"), 16).unwrap();
    let base = 0x7FF6387C0000u64;
    let size = 0x94D4000u32;
    let h: LPVOID = unsafe { winapi::um::processthreadsapi::OpenProcess(0x410, 0, pid) } as LPVOID;
    // 1) cari qword == target
    let mut slots: Vec<u64> = Vec::new();
    for (off, buf) in roblox_executor::roblox::read_regions_pub(h, base, size) {
        let mut i = 0;
        while i + 8 <= buf.len() {
            let v = u64::from_le_bytes(buf[i..i+8].try_into().unwrap());
            if v == target {
                slots.push(base + off + i as u64);
            }
            i += 8; // aligned 8
        }
    }
    println!("qword slots containing 0x{:X}: {} found", target, slots.len());
    for s in &slots { println!("  slot at 0x{:X} (RVA 0x{:X})", s, s - base); }
    // 2) xref ke tiap slot (mov rax,[rip+d] / lea)
    for s in &slots {
        for (off, buf) in roblox_executor::roblox::read_regions_pub(h, base, size) {
            let mut i = 0;
            while i + 7 <= buf.len() {
                let b0 = buf[i];
                let op = buf[i+1];
                if (0x40..=0x4F).contains(&b0) && (op == 0x8D || op == 0x8B) {
                    let modrm = buf[i+2];
                    if modrm & 0xC7 == 0x05 {
                        let disp = i32::from_le_bytes(buf[i+3..i+7].try_into().unwrap());
                        let instr = base + off + i as u64;
                        let computed = instr.wrapping_add(7).wrapping_add(disp as i64 as u64);
                        if computed == *s {
                            println!("  XREF->slot @ 0x{:X} (RVA 0x{:X})", instr, instr - base);
                        }
                    }
                }
                i += 1;
            }
        }
    }
}
