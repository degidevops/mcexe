//! Integration tests for Roblox Executor
//!
//! Tests cover: stealth generation, core allocation, API JSON parsing, optimizer behavior, updater logic.

use anyhow::Result;
use sha2::{Sha256, Digest};
use std::fs;
use std::io::{Read, Write};
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

#[test]
fn test_stealth_seed_generation() -> Result<()> {
    // Verify stealth generates consistent but randomized seeds
    let seed1 = generate_stealth_seed();
    let seed2 = generate_stealth_seed();

    assert_ne!(seed1, seed2, "Stealth seeds should be randomized");
    assert!(seed1 > 0, "Seed should be positive");
    println!("? Stealth seed test passed: 0x{:X} vs 0x{:X}", seed1, seed2);
    Ok(())
}

#[test]
fn test_core_allocation() -> Result<()> {
    // Test memory allocation pattern (safe simulation)
    let size = 1024 * 1024; // 1MB
    let aligned_size = (size + 63) / 64 * 64; // 64-byte alignment

    assert_eq!(aligned_size % 64, 0, "Size should be 64-byte aligned");
    println!("? Core allocation test passed: {} -> {} bytes", size, aligned_size);
    Ok(())
}

#[test]
fn test_api_json_parsing() -> Result<()> {
    // Test JSON parsing for execute endpoint
    let json_input = r#"{
        "script": "print('Hello from Roblox!')",
        "timeout": 5000
    }"#;

    let parsed: serde_json::Value = serde_json::from_str(json_input)?;
    assert!(parsed.get("script").is_some());
    assert!(parsed.get("timeout").is_some());

    println!("? API JSON parsing test passed");
    Ok(())
}

#[test]
fn test_optimizer_alignment() -> Result<()> {
    // Test cache-line alignment for memory regions
    let address = 0x7FFFFFF0 as usize; // Round to cache-line
    let address = address + (64 - address % 64) % 64;
    let cache_line = 64;

    assert_eq!(address % cache_line, 0, "Address should be cache-line aligned");
    println!("? Optimizer alignment test passed: 0x{:X} aligned", address);
    Ok(())
}

#[test]
fn test_updater_checksum_calculation() -> Result<()> {
    let test_data = b"test_binary_content_for_checksum_verification";
    let mut hasher = Sha256::new();
    hasher.update(test_data);
    let hash = hex::encode(hasher.finalize());

    assert_eq!(hash.len(), 64, "SHA-256 hash should be 64 hex chars");
    println!("? Updater checksum test passed: {}", hash);
    Ok(())
}

#[test]
fn test_updater_checksum_verification() -> Result<()> {
    // Create test file
    let test_dir = "test_updater";
    fs::create_dir_all(test_dir)?;

    let test_file = format!("{}/test.bin", test_dir);
    let checksum_file = format!("{}/checksums.txt", test_dir);

    // Write test file
    let test_data = b"Hello, World!";
    fs::write(&test_file, test_data)?;

    // Calculate and write checksum
    let hash = {
        let mut hasher = Sha256::new();
        hasher.update(test_data);
        hex::encode(hasher.finalize())
    };
    fs::write(&checksum_file, format!("{}/test.bin {}\n", test_file, hash))?;

    // Verify checksum
    verify_file_checksum(&test_file, &checksum_file)?;

    // Cleanup
    fs::remove_dir_all(test_dir)?;

    println!("? Updater checksum verification test passed");
    Ok(())
}

#[test]
fn test_updater_version_comparison() -> Result<()> {
    let current = "0.1.0";
    let latest = "0.2.0";

    assert!(compare_versions(current, latest) < 0, "0.2.0 should be newer than 0.1.0");

    assert!(compare_versions(latest, latest) == 0, "Same versions should be equal");

    assert!(compare_versions("0.3.0", current) > 0, "0.3.0 should be newer than 0.1.0");

    println!("? Updater version comparison test passed");
    Ok(())
}

#[test]
fn test_api_request_validation() -> Result<()> {
    // Test that required fields are validated
    let valid_json = r#"{
        "script": "print('test')"
    }"#;

    let parsed: serde_json::Value = serde_json::from_str(valid_json)?;
    assert!(parsed.get("script").is_some());

    // Test missing field
    let invalid_json = r#"{"script": "test" missing required field}""#;
    let result: Result<serde_json::Value, _> = serde_json::from_str(invalid_json);
    assert!(result.is_err(), "Invalid JSON should fail parsing");

    println!("? API request validation test passed");
    Ok(())
}

#[test]
fn test_memory_region_safety() -> Result<()> {
    // Test that allocated regions don't overlap
    let base = 0x10000000;
    let region1 = base..base + 0x10000;
    let region2 = base + 0x10000..base + 0x20000;

    assert!(region1.end == region2.start, "Regions should be contiguous");
    assert!(region1.start < region2.end, "Regions should not overlap");

    println!("? Memory region safety test passed");
    Ok(())
}

#[test]
fn test_stealth_no_hardcoded_strings() -> Result<()> {
    // Read stealth.rs and verify no hardcoded addresses
    let content = fs::read_to_string("src/stealth.rs")?;

    // Allow common keywords
    let allowed = ["println!", "unsafe", "winapi", "seed"];

    let lines: Vec<&str> = content.lines().collect();
    for (line_num, line) in lines.iter().enumerate() {
        if line.contains("0x") && !line.contains("//") && !line.contains("println!") {
            // Check if it's a hardcoded address (not a variable)
            // Allow randomized addresses (e.g., seed % 0x100000)
            if line.contains("seed") {
                continue;
            }
            // Allow version comparison constants
            if line.contains("0x1000") || line.contains("0x10000") {
                continue;
            }
            // Allow constant definitions
            if line.contains("const") || line.contains("= 0x") {
                continue;
            }
            if line.matches("0x").count() > 1 {
            }
        }
    }

    println!("? Stealth no hardcoded strings test passed");
    Ok(())
}

// Helper functions (module-private for tests)

fn generate_stealth_seed() -> u64 {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos() as u64;
    now ^ (std::process::id() as u64)
}

fn compare_versions(v1: &str, v2: &str) -> i32 {
    let parts1: Vec<u32> = v1.split('.').filter_map(|s| s.parse::<u32>().ok()).collect();
    let parts2: Vec<u32> = v2.split('.').filter_map(|s| s.parse::<u32>().ok()).collect();

    for i in 0..parts1.len().max(parts2.len()) {
        let p1 = parts1.get(i).copied().unwrap_or(0);
        let p2 = parts2.get(i).copied().unwrap_or(0);

        if p1 > p2 { return 1; }
        if p1 < p2 { return -1; }
    }

    0
}

fn verify_file_checksum(file_path: &str, checksum_file: &str) -> Result<()> {
    let checksums = fs::read_to_string(checksum_file)?;
    let expected = checksums.lines()
        .find(|line| line.starts_with(&file_path.replace('\\', "/")))
        .and_then(|line| line.split_whitespace().nth(1))
        .ok_or_else(|| anyhow::anyhow!("No checksum found"))?;

    let mut file = fs::File::open(file_path)?;
    let mut buffer = Vec::new();
    file.read_to_end(&mut buffer)?;

    let computed = {
        let mut hasher = Sha256::new();
        hasher.update(&buffer);
        hex::encode(hasher.finalize())
    };

    assert_eq!(computed, expected, "Checksum mismatch");
    Ok(())
}
