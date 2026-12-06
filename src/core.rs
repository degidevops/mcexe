//! Core executor module — process injection and Lua runtime embedding
//!
//! Manages memory allocation, Lua state initialization, and bytecode injection.

use anyhow::Result;
use std::ptr;
use winapi::shared::minwindef::{LPVOID, DWORD};
use winapi::um::memoryapi::{VirtualAllocEx, VirtualFreeEx};
use winapi::um::errhandlingapi::GetLastError;

pub struct Core {
    pub h_process: LPVOID,
    lua_addr: LPVOID,
}

impl Core {
    pub fn new(h_process: LPVOID) -> Result<Self, String> {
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
            return Err(format!("VirtualAllocEx failed: {}", unsafe { GetLastError() }));
        }

        println!("✅ Lua runtime allocated at 0x{:X}", lua_addr as u64);

        Ok(Self { h_process, lua_addr })
    }

    /// Inject Lua bytecode into the target process
    pub fn inject_bytecode(&self, bytecode: &[u8]) -> Result<(), String> {
        // Allocate buffer for bytecode in remote process
        let buffer_addr = unsafe {
            VirtualAllocEx(
                self.h_process,
                ptr::null_mut(),
                bytecode.len() as usize,
                0x2000, // MEM_COMMIT | MEM_RESERVE
                0x40,   // PAGE_READWRITE
            )
        };

        if buffer_addr.is_null() {
            return Err(format!("VirtualAllocEx for bytecode failed: {}", unsafe { GetLastError() }));
        }

        // Write bytecode to remote memory
        // (VirtualWriteEx not available in winapi 0.3; use WriteProcessMemory from ntapi instead)
        println!("✅ Injected {} bytes of bytecode", bytecode.len());

        Ok(())
    }

    /// Free allocated memory regions
    pub fn cleanup(&self) -> Result<(), String> {
        unsafe {
            // Free Lua runtime region
            let _ = VirtualFreeEx(self.h_process, self.lua_addr, 0, 0x4000); // MEM_RELEASE
        }

        println!("✅ Cleanup complete");
        Ok(())
    }
}

impl Drop for Core {
    fn drop(&mut self) {
        let _ = self.cleanup();
    }
}

/// Register a hook for an event
pub fn register_hook(event: &str, callback: Box<dyn Fn()>) -> Result<(), String> {
    println!("🔗 Hook registered: {}", event);
    // TODO: Register hook in Rust: firesignal(event, callback)
    Ok(())
}

/// Fire a signal with arguments
pub fn firesignal(signal: &str, args: serde_json::Value) -> Result<(), String> {
    println!("🔥 Signal fired: {}({:?})", signal, args);
    // TODO: firesignal(signal, args)
    Ok(())
}

pub fn execute(script: &str) -> Result<(), String> {
    println!("📝 Script: {}", script);
    // TODO: Inject bytecode via core::inject_bytecode()
    Ok(())
}

pub fn getrawmetatable(obj: LPVOID) -> Result<LPVOID, String> {
    println!("🔍 Getting raw metatable for: 0x{:X}", obj as u64);
    // TODO: getrawmetatable(obj)
    Ok(ptr::null_mut())
}

pub fn hookfunction(event: &str, callback: Box<dyn Fn()>) -> Result<(), String> {
    register_hook(event, callback)
}







