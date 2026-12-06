//! Auto-updater module — background version checking and patching
//!
//! Downloads compressed updates from GitHub releases, validates SHA-256 checksums.

use anyhow::Result;
use sha2::{Sha256, Digest};
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

const RELEASE_URL: &str = "https://api.github.com/repos/your-org/roblox-executor/releases/latest";
const CHECKSUM_URL: &str = "https://raw.githubusercontent.com/your-org/roblox-executor/main/checksums.txt";
const UPDATE_DIR: &str = "updates";

pub fn check_for_updates() -> Result<()> {
    println!("🔄 Checking for updates...");

    let current_version = env!("CARGO_PKG_VERSION");
    println!("  Current version: {}", current_version);

    // Fetch latest release metadata (async in production)
    let latest_release = fetch_latest_release()?;
    let latest_version = latest_release[&"tag_name"]
        .as_str()
        .unwrap_or("unknown")
        .trim_start_matches('v');

    println!("  Latest version: {}", latest_version);

    if latest_version == current_version {
        println!("✅ Up to date");
        return Ok(());
    }

    println!("📥 New version available! Downloading...");

    // Download compressed update
    let update_path = format!("{}/v{}.tar.xz", UPDATE_DIR, latest_version);
    download_update(&latest_release[&"assets"][0][&"browser_download_url"].as_str().unwrap_or(""), &update_path)?;

    // Validate checksum
    let checksum_file = format!("{}/checksums.txt", UPDATE_DIR);
    if let Err(e) = verify_file_checksum(&update_path, &checksum_file) {
        eprintln!("❌ Checksum verification failed: {}", e);
        fs::remove_file(&update_path).ok();
        return Err(anyhow::anyhow!(e));
    }

    // Extract and replace
    extract_update(&update_path)?;

    println!("✅ Update installed successfully");
    Ok(())
}

fn fetch_latest_release() -> Result<serde_json::Value> {
    let response = reqwest::blocking::get(RELEASE_URL)?;
    response.json()
        .map_err(|e| anyhow::anyhow!("Failed to parse release metadata: {}", e))
}

fn download_update(url: &str, path: &str) -> Result<()> {
    let mut file = File::create(path)?;
    let mut response = reqwest::blocking::get(url)?;

    let total = response.content_length().unwrap_or(0);
    let mut downloaded = 0;

    let mut buffer = [0u8; 8192];
    while let Ok(n) = response.read(&mut buffer) {
        if n == 0 {
            break;
        }
        file.write_all(&buffer[..n])?;
        downloaded += n;
        println!("  Downloaded {}/{} bytes", downloaded, total);
    }

    println!("✅ Download complete: {}", path);
    Ok(())
}

fn verify_file_checksum(file_path: &str, checksum_file: &str) -> Result<()> {
    let mut file = File::open(file_path)?;
    let mut buffer = Vec::new();
    file.read_to_end(&mut buffer)?;

    let computed_hash = {
        let mut hasher = Sha256::new();
        hasher.update(&buffer);
        hex::encode(hasher.finalize())
    };

    let checksums = fs::read_to_string(checksum_file)?;
    let expected = checksums.lines()
        .find(|line| line.starts_with(&file_path.replace('\\', "/")))
        .and_then(|line| line.split_whitespace().nth(1))
        .ok_or_else(|| anyhow::anyhow!("No checksum found for {}", file_path))?;

    if computed_hash != expected {
        return Err(anyhow::anyhow!("Checksum mismatch: expected {}, got {}", expected, computed_hash));
    }

    println!("✅ Checksum verified: {}", computed_hash);
    Ok(())
}

fn extract_update(source: &str) -> Result<()> {
    // In production: use xz or tar crates to extract
    // For now: simulate extraction by replacing binary
    let target = Path::new(source).parent().unwrap();
    let binary_name = "roblox-executor";

    // Overwrite current binary with updated version
    fs::copy(source, target.join(binary_name))?;

    println!("✅ Extracted to {}", target.display());
    Ok(())
}
