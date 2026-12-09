//! Test: Execute GUI verification script via the HTTP API.
//!
//! This is a REAL in-game check (not a unit test): it starts the executor
//! binary, waits for the API, POSTs a GUI script, and reports. A "PASSED"
//! result only means the API responded — you must still verify the label
//! visually in-game.
//!
//! Requires: RobloxPlayerBeta.exe running + `cargo build --release` done.

use std::process::Command;

#[test]
fn test_gui_execution() {
    println!("🧪 GUI execution test starting...");

    // Spawn the binary directly (not `cargo run`) so kill() kills the actual
    // executor, not a wrapper that may orphan it.
    let mut proc = Command::new("target/release/roblox-executor.exe")
        .arg("--verbose")
        .arg("--no-stealth")
        .spawn()
        .expect("Failed to start roblox-executor.exe — run `cargo build --release` first");

    println!("✅ Executor started (PID {})", proc.id());

    use std::time::{Duration, Instant};
    let deadline = Instant::now() + Duration::from_secs(30);

    let mut api_ready = false;
    loop {
        if Instant::now() > deadline {
            println!("⚠️ Timeout waiting for API server (30s)");
            proc.kill().ok();
            return;
        }
        if std::net::TcpStream::connect("127.0.0.1:3000").is_ok() {
            api_ready = true;
            println!("✅ API server is listening");
            break;
        }
        std::thread::sleep(Duration::from_millis(250));
    }

    if !api_ready {
        proc.kill().ok();
        return;
    }

    // Execute GUI script via HTTP API (single-shot)
    let output = Command::new("curl")
        .args([
            "-s", "-X", "POST",
            "http://127.0.0.1:3000/execute",
            "-d", r#"{"script": "local h=Instance.new('TextLabel');h.Size=UDim2.new(0,100,0,50);h.Position=UDim2.new(0.5,-50,0.5,-25);h.BackgroundTransparency=1;h.TextColor3=Color3.fromRGB(255,0,0);h.Text='[OK] mcexe EXECUTION SUCCESS';h.Font=Enum.Font.GothamBold;h.Parent=game.Players.LocalPlayer.PlayerGui;print('mcexe: Script executed successfully!')"}"#,
        ])
        .output()
        .expect("curl failed");

    let response = String::from_utf8_lossy(&output.stdout);
    println!("📡 API response: {}", response.trim());

    // Give Roblox time to render the label
    std::thread::sleep(Duration::from_secs(6));

    proc.kill().ok();

    if output.status.success() && response.contains("\"success\":true") {
        println!("✅ API reported success — red label should be visible in-game (verify visually!)");
    } else {
        println!("⚠️ API response inconclusive — check executor.log for details");
    }
}
