//! Roblox Executor — Attach to running Roblox process (no hardcoded path)
//!
//! Usage:
//!   cargo run

use anyhow::Result;
use clap::Parser;
use winapi::shared::minwindef::{FALSE, LPVOID, DWORD, MAX_PATH};
use winapi::um::processthreadsapi::OpenProcess;
use winapi::um::winnt::{PROCESS_VM_OPERATION, PROCESS_VM_READ, PROCESS_VM_WRITE, PROCESS_QUERY_INFORMATION};
use winapi::um::tlhelp32::{PROCESSENTRY32W, TH32CS_SNAPPROCESS, CreateToolhelp32Snapshot, Process32FirstW, Process32NextW};
use winapi::um::handleapi::CloseHandle;
use winapi::shared::ntdef::WCHAR;

mod core;
mod stealth;
mod api;
mod updater;
mod optimizer;

/// Cari PID proses Roblox yang sedang berjalan, lalu buka handle-nya.
/// Tidak ada path hardcoded — works untuk install Roblox resmi, Fishstrap, Bootstrap, dll.
fn attach_roblox() -> Option<LPVOID> {
    unsafe {
        let snapshot = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if snapshot as DWORD == 0xFFFFFFFF {
            return None;
        }

        let mut pe: PROCESSENTRY32W = std::mem::zeroed();
        pe.dwSize = std::mem::size_of::<PROCESSENTRY32W>() as DWORD;

        if Process32FirstW(snapshot, &mut pe) == 0 {
            CloseHandle(snapshot);
            return None;
        }

        let target: Vec<WCHAR> = "RobloxPlayerBeta.exe\0".encode_utf16().collect();

        loop {
            // szExeFile adalah [WCHAR; MAX_PATH], bandingkan sebagai wide string
            let name_len = target.len() - 1; // tanpa null terminator
            let matches = pe.szExeFile[..name_len] == target[..name_len];

            if matches {
                let pid = pe.th32ProcessID;
                CloseHandle(snapshot);
                // Buka handle ke proses Roblox dengan hak akses penuh untuk injeksi
                let handle = OpenProcess(
                    PROCESS_VM_OPERATION | PROCESS_VM_READ | PROCESS_VM_WRITE | PROCESS_QUERY_INFORMATION,
                    FALSE,
                    pid,
                );
                if handle.is_null() {
                    return None;
                }
                println!("🎮 Attached to RobloxPlayerBeta.exe (PID: {})", pid);
                return Some(handle as LPVOID);
            }

            if Process32NextW(snapshot, &mut pe) == 0 {
                break;
            }
        }

        CloseHandle(snapshot);
        None
    }
}

#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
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
            return Err(anyhow::anyhow!(e.to_string()));
        }
    }

    // Attach ke proses Roblox yang sedang berjalan — tidak pakai path!
    let h_process = attach_roblox()
        .ok_or_else(|| anyhow::anyhow!("Roblox process not found. Pastikan Roblox sudah jalan."))?;

    // Initialize core executor and Lua runtime
    let core = match core::Core::new(h_process) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("❌ Core initialization failed: {}", e);
            return Err(anyhow::anyhow!(e));
        }
    };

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

    Ok(())
}
