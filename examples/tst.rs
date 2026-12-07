use roblox_executor::scanner;
fn main() {
    unsafe {
        let pid: u32 = 17776;
        let tids = scanner::find_threads(pid);
        println!("{} threads", tids.len());
        for tid in tids.iter().take(40) {
            let h = winapi::um::processthreadsapi::OpenThread(
                winapi::um::winnt::THREAD_SUSPEND_RESUME | winapi::um::winnt::THREAD_GET_CONTEXT | winapi::um::winnt::THREAD_SET_CONTEXT, 0, *tid);
            let err = winapi::um::errhandlingapi::GetLastError();
            if h.is_null() { println!("tid {} OpenThread FAILED err={}", tid, err); }
            else {
                let sc = winapi::um::processthreadsapi::SuspendThread(h);
                if sc != 0xFFFFFFFF { winapi::um::processthreadsapi::ResumeThread(h); }
                println!("tid {} ok suspend={:X}", tid, sc);
                winapi::um::handleapi::CloseHandle(h);
            }
        }
    }
}
