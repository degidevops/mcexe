//! Roblox Executor — Minimal bootstrap
//!
//! This is the entry point for the Rust-based Roblox Lua executor.
//! It initializes stealth mode, injects into the Roblox client, and loads the Lua runtime.

use std::process;
use std::ffi::CString;
use winapi::um::processthreadsapi::{CreateProcessW, GetProcessId, OpenProcess, TerminateProcess};
use winapi::um::errhandlingapi::GetLastError;
use winapi::um::minwindef::{DWORD, LPVOID, MAX_PATH};

mod core;
mod stealth;
mod api;

fn main() {
    println!("🔧 Initializing Roblox Executor...");

    // Initialize stealth mode (randomized addresses, minimal logging)
    if let Err(e) = stealth::initialize() {
        eprintln!("❌ Stealth initialization failed: {}", e);
        process::exit(1);
    }

    // Spawn Roblox client process (for testing/debugging)
    let roblox_path = r"C:\Program Files\Roblox\RobloxPlayerBeta.exe";
    let cmd = CString::new(roblox_path).unwrap();
    let mut si = process::STARTUPINFOA {
        cb: std::mem::size_of::<process::STARTUPINFOA>() as u32,
        ..Default::default()
    };
    let mut pi = process::PROCESS_INFORMATION { ..Default::default() };

    unsafe {
        if CreateProcessW(cmd.as_ptr(), ptr::null_mut(),
                          ptr::null_mut(), ptr::null_mut(),
                          FALSE, 0, ptr::null_mut(),
                          ptr::null_mut(), &mut si, &mut pi) == 0 {
            eprintln!("⚠️  Failed to start Roblox: {}", GetLastError());
            // Continue anyway for demonstration
        }
    }

    let roblox_pid = unsafe { GetProcessId(&pi.hProcess) };
    println!("🎮 Roblox PID: {}", roblox_pid);

    // Open Roblox client process (for injection)
    let h_process = unsafe {
        OpenProcess(
            winapi::um::winnt::PROCESS_VM_OPERATION | winapi::um::winnt::PROCESS_VM_READ,
            FALSE,
            roblox_pid,
        )
    };

    if h_process.is_null() {
        eprintln!("⚠️  Failed to open Roblox process: {}", GetLastError());
        return;
    }

    // Initialize core executor and Lua runtime
    if let Err(e) = core::initialize(h_process) {
        eprintln!("❌ Core initialization failed: {}", e);
        TerminateProcess(h_process, 1);
        return;
    }

    // Start remote API server (127.0.0.1:3000)
    if let Err(e) = api::start_server() {
        eprintln!("⚠️  API server failed: {}", e);
    }

    println!("✅ Executor ready. Use curl to execute scripts:");
    println!("   curl -X POST http://127.0.0.1:3000/execute -d '{\"script\": \"print(\\\"Hello from Roblox!\\\")\"}'");
}
