use roblox_executor::roblox::read_regions_pub;
use roblox_executor::scanner::parse_ida_sig;
use winapi::shared::minwindef::LPVOID;
fn main() {
    let pid: u32 = std::env::args().nth(1).unwrap().parse().unwrap();
    let base = 0x7FF8CB660000u64; // RobloxPlayerBeta.dll
    let size = 0x11D0000u32;
    let h: LPVOID = unsafe { winapi::um::processthreadsapi::OpenProcess(0x410, 0, pid) } as LPVOID;
    let mut pats: Vec<(&str, Vec<Option<u8>>)> = vec![
        ("luau_load(RbxStu)", parse_ida_sig("48 89 5C 24 ? 48 89 4C 24 ? 55 56 57 41 54 41 55 41 56 41 57 48 81 EC ? ? ? ? 49 8B E9")),
        ("luaD_throw", parse_ida_sig("48 83 EC ? 44 8B C2 48 8B D1 48 8D 4C 24 ? E8 ? ? ? ? 48 8D 15 ? ? ? ? 48 8D 4C 24 ? E8 ? ? ? ? CC CC CC")),
        ("luau_execute", parse_ida_sig("80 79 06 00 0F 85 ? ? ? ? E9 ? ? ? ? CC")),
        ("lua_pushvalue", parse_ida_sig("48 89 5C 24 ? 57 48 83 EC ? F6 41 01 04 48 8B D9 48 63 FA 74 0C")),
        ("luaV_gettable", parse_ida_sig("48 89 5C 24 ? 55 41 54 41 55 41 56 41 57 48 83 EC ? 48 89 74 24 ? 4C 8D 2D ? ? ? ? 48 89 7C 24 ? 4D 8B E1 4D 8B F8 48 8B DA 4C 8B F1 33 ED 83 7B 0C 06 75 76")),
        ("scriptStart(Script Start prolog)", parse_ida_sig("48 89 54 24 ? 48 89 4C 24 ? 53 56 57 41 54 41 55 41 56 41 57 48 81 EC ? ? ? ? 4C 8B")),
    ];
    // collect needle results per region
    for (off, buf) in read_regions_pub(h, base, size) {
        for (name, pat) in &pats {
            if buf.len() < pat.len() { continue; }
            let n = buf.len() - pat.len();
            let mut i = 0;
            while i <= n {
                let mut ok = true;
                for (j, p) in pat.iter().enumerate() {
                    if let Some(b) = p { if buf[i+j] != *b { ok = false; break; } }
                }
                if ok { println!("✅ {} @ 0x{:X} (RVA 0x{:X})", name, base + off + i as u64, off + i as u64); }
                i += 1;
            }
        }
    }
    println!("done");
}
