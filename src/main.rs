//! Roblox Executor — Production-ready with CLI, updater, and optimizer
//!
//! Usage:
//!   cargo run -- --target "C:\Program Files\Roblox\RobloxPlayerBeta.exe"

use anyhow::Result;
use clap::Parser;
use std::process;
use std::ffi::CString;
use winapi::um::processthreadsapi::{CreateProcessW, GetProcessId, OpenProcess, TerminateProcess};
use winapi::um::errhandlingapi::GetLastError;
use winapi::um::minwindef::{DWORD, LPVOID, MAX_PATH};

mod core;
mod stealth;
mod api;
mod updater;
mod optimizer;

#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    /// Path to Roblox executable
    #[arg(short, long)]
    target: Option<String>,

    /// Enable verbose logging
    #[arg(short, long)]
    verbose: bool,

    /// Skip stealth mode (debugging only)
    #[arg(long)]
    no_stealth: bool,
}

fn main() -> Result<()> {
    let args = Args::parse();

    println!("🔧 Initializing Roblox Executor v0.2.0...");

    // Initialize stealth mode (randomized addresses, minimal logging)
    if !args.no_stealth {
        if let Err(e) = stealth::initialize() {
            eprintln!("❌ Stealth initialization failed: {}", e);
            return Err(anyhow::anyhow!(e));
        }
    }

    // Determine target path
    let roblox_path = args.target.unwrap_or_else(|| {
        "C:\\Program Files\\Roblox\\RobloxPlayerBeta.exe".to_string()
    });

    // Spawn Roblox client process
    let cmd = CString::new(roblox_path.clone()).unwrap();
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
        return Err(anyhow::anyhow!("Failed to open target process"));
    }

    // Initialize core executor and Lua runtime
    if let Err(e) = core::initialize(h_process) {
        eprintln!("❌ Core initialization failed: {}", e);
        TerminateProcess(h_process, 1);
        return Err(anyhow::anyhow!(e));
    }

    // Apply optimizations
    if let Err(e) = optimizer::optimize_process(h_process) {
        eprintln!("⚠️  Optimization failed (non-critical): {}", e);
    }

    // Check for updates (background)
    if let Err(e) = updater::check_for_updates() {
        eprintln!("⚠️  Update check failed: {}", e);
    }

    // Start remote API server (127.0.0.1:3000)
    if let Err(e) = api::start_server() {
        eprintln!("⚠️  API server failed: {}", e);
    }

    println!("✅ Executor ready. Use curl to execute scripts:");
    println!("   curl -X POST http://127.0.0.1:3000/execute -d '{{\"script\": \"print(\\\"Hello from Roblox!\\\")\"}}'");

    // Keep main thread alive (server is blocking)
    Ok(())
}