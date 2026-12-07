use roblox_executor::roblox::read_regions_pub;
use winapi::shared::minwindef::LPVOID;
fn main() {
    let args: Vec<String> = std::env::args().collect();
    let pid: u32 = args[1].parse().unwrap();
    let target = u64::from_str_radix(args[2].trim_start_matches("0x"), 16).unwrap();
    let base = 0x7FF6387C0000u64;
    let size = 0x94D4000u32;
    let h: LPVOID = unsafe { winapi::um::processthreadsapi::OpenProcess(0x410, 0, pid) } as LPVOID;
    let mut total = 0u64;
    let mut mb = 0u64;
    let mut cnt = 0u64;
    for (off, buf) in read_regions_pub(h, base, size) {
        mb += buf.len() as u64;
        let mut i = 0;
        while i + 10 <= buf.len() {
            // REX form: 40-4F, opcode 8D/8B, modrm rm=101 → len 7
            let b0 = buf[i];
            let op = buf[i+1];
            if (0x40..=0x4F).contains(&b0) && (op == 0x8D || op == 0x8B) {
                if buf[i+2] & 0xC7 == 0x05 {
                    let disp = i32::from_le_bytes(buf[i+3..i+7].try_into().unwrap()) as i64;
                    let instr = base + off + i as u64;
                    if instr.wrapping_add(7).wrapping_add(disp as u64) == target {
                        println!("REX xref @ 0x{:X} (RVA 0x{:X})", instr, instr - base);
                        cnt += 1;
                    }
                }
            }
            // no-REX form: opcode 8D/8B, modrm rm=101 → len 6
            if op == 0x8D || op == 0x8B {
                if buf[i+1] & 0xC7 == 0x05 {
                    let disp = i32::from_le_bytes(buf[i+2..i+6].try_into().unwrap()) as i64;
                    let instr = base + off + i as u64;
                    if instr.wrapping_add(6).wrapping_add(disp as u64) == target {
                        println!("noREX xref @ 0x{:X} (RVA 0x{:X})", instr, instr - base);
                        cnt += 1;
                    }
                }
            }
            // mov imm64 (48 B8..BF): len 10
            if b0 == 0x48 || b0 == 0x49 {
                if (0xB8..=0xBF).contains(&buf[i+1]) {
                    let v = u64::from_le_bytes(buf[i+2..i+10].try_into().unwrap());
                    if v == target {
                        println!("imm64 mov @ 0x{:X} (RVA 0x{:X})", base + off + i as u64, off + i as u64);
                        cnt += 1;
                    }
                }
            }
            i += 1;
        }
        total += buf.len() as u64;
    }
    println!("scanned {:.1} MB, found {} xrefs", total as f64/1048576.0, cnt);
}
