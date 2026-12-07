// cari instruksi lea/mov RIP-relative yang target = 0x7FF63FBB9120
use winapi::shared::minwindef::LPVOID;
use winapi::um::memoryapi::ReadProcessMemory;
use winapi::um::processthreadsapi::OpenProcess;
use winapi::um::winnt::PROCESS_VM_READ;

fn main() {
    let pid: u32 = std::env::args().nth(1).unwrap().parse().unwrap();
    let target = u64::from_str_radix(std::env::args().nth(2).unwrap().trim_start_matches("0x"), 16).unwrap();
    let h: LPVOID = unsafe { OpenProcess(PROCESS_VM_READ, 0, pid) } as LPVOID;
    let base: u64 = 0x7FF6387C0000;
    let size: u64 = 0x94D4000;
    const CHUNK: u64 = 4 * 1024 * 1024;
    let mut found = 0;
    let mut off: u64 = 0;
    while off < size {
        let clen = std::cmp::min(CHUNK, size - off);
        let mut buf = vec![0u8; clen as usize];
        let mut r: usize = 0;
        let ok = unsafe { ReadProcessMemory(h, (base + off) as LPVOID, buf.as_mut_ptr() as LPVOID, clen as usize, &mut r) };
        if ok != 0 && r == clen as usize {
            if buf.len() >= 8 {
                let n = buf.len() - 7;
                let mut i = 0;
                while i < n {
                    // mov eax,[rip+d] = A1 or 8B05 etc; lea = 48 8D 05..3F; mov r,[rip+d] = 48 8B 05..3F
                    let b0 = buf[i];
                    let op = buf[i + 1];
                    let is_lea_mov = (b0 == 0x48 || b0 == 0x4C) && (op == 0x8D || op == 0x8B);
                    let is_direct = b0 == 0x8B || b0 == 0x8D; // no-rex
                    if is_lea_mov || is_direct {
                        let modrm = buf[i + 2];
                        if modrm & 0xC7 == 0x05 {
                            let disp = i32::from_le_bytes(buf[i + 3..i + 7].try_into().unwrap());
                            let instr = base + off + i as u64;
                            let ilen = if is_direct { 6 } else { 7 };
                            let computed = instr.wrapping_add(ilen as u64).wrapping_add(disp as i64 as u64);
                            if computed == target {
                                println!("XREF @ 0x{:X} (RVA 0x{:X}) bytes={:02X} {:02X} {:02X}", instr, instr - base, b0, op, modrm);
                                found += 1;
                            }
                        }
                    }
                    i += 1;
                }
            }
        } else {
            eprintln!("chunk off=0x{:X} FAIL ok={} r={}", off, ok, r);
        }
        off += clen;
    }
    println!("total xrefs: {}", found);
}
