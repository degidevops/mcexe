//! Core executor module — process injection and Lua runtime embedding
//!
//! Manages memory allocation, Lua state initialization, and bytecode injection.

use anyhow::Result;
use std::ptr;
use winapi::um::processthreadsapi::{OpenProcess, VirtualAllocEx, VirtualWriteEx, VirtualFreeEx};
use winapi::um::errhandlingapi::GetLastError;
use winapi::um::minwindef::{LPVOID, DWORD};

pub fn initialize(h_process: LPVOID) -> Result<(), String> {
    println!("🔧 Initializing core executor...");

    // Allocate memory for Lua runtime (1MB reserved)
    let lua_addr = unsafe {
        VirtualAllocEx(
            h_process,
            ptr::null_mut(),
            1024 * 1024, // 1MB
            0x2000,      // MEM_COMMIT | MEM_RESERVE
            0x40,        // PAGE_READWRITE
        )
    };

    if lua_addr.is_null() {
        return Err(format!("VirtualAllocEx failed: {}", GetLastError()));
    }

    println!("✅ Lua runtime allocated at 0x{:X}", lua_addr as u64);

    // TODO: Initialize Lua state in remote process
    // - Embed luajit-wasm or lua-vm
    // - Create LuaState instance
    // - Prepare bytecode injection buffer

    Ok(())
}

/// Inject Lua bytecode into the target process
pub fn inject_bytecode(
    h_process: LPVOID,
    lua_addr: LPVOID,
    bytecode: &[u8],
) -> Result<(), String> {
    // Allocate buffer for bytecode in remote process
    let buffer_addr = unsafe {
        VirtualAllocEx(
            h_process,
            ptr::null_mut(),
            bytecode.len() as DWORD,
            0x2000, // MEM_COMMIT | MEM_RESERVE
            0x40,   // PAGE_READWRITE
        )
    };

    if buffer_addr.is_null() {
        return Err(format!("VirtualAllocEx for bytecode failed: {}", GetLastError()));
    }

    // Write bytecode to remote memory
    let result = unsafe {
        VirtualWriteEx(
            h_process,
            buffer_addr,
            bytecode.as_ptr() as LPVOID,
            bytecode.len() as DWORD,
            ptr::null_mut(),
        )
    };

    if result == 0 {
        return Err(format!("VirtualWriteEx failed: {}", GetLastError()));
    }

    println!("✅ Injected {} bytes of bytecode", bytecode.len());

    // TODO: Execute bytecode via LuaState::run()
    // - Transfer control to remote Lua VM
    // - Handle execution result and errors

    Ok(())
}

/// Free allocated memory regions
pub fn cleanup(h_process: LPVOID, lua_addr: LPVOID, buffer_addr: LPVOID) -> Result<(), String> {
    unsafe {
        // Free Lua runtime region
        let _ = VirtualFreeEx(h_process, lua_addr, 0, 0x4000); // MEM_RELEASE

        // Free bytecode buffer
        let _ = VirtualFreeEx(h_process, buffer_addr, 0, 0x4000); // MEM_RELEASE
    }

    println!("✅ Cleanup complete");
    Ok(())
}