use winapi::shared::minwindef::LPVOID;
pub fn read_regions_pub(h: LPVOID, base: u64, size: u32) -> Vec<(u64, Vec<u8>)> {
    crate::scanner::read_regions(h, base, size)
}
