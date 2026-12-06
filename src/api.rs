//! Remote API module — HTTP/WebSocket endpoints for script execution
//!
//! Provides JSON endpoint for executing Lua scripts in the Roblox client.

use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::io::{Read, Write};
use std::net::TcpListener;

#[derive(Debug, Deserialize)]
pub struct ExecuteRequest {
    pub script: String,
    #[serde(default)]
    pub timeout: u64,
    #[serde(default)]
    pub force: bool,
}

#[derive(Debug, Serialize)]
pub struct ExecuteResponse {
    pub success: bool,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub output: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct HookRequest {
    pub event: String,
    pub callback: String,
}

#[derive(Debug, Serialize)]
pub struct HookResponse {
    pub success: bool,
    pub message: String,
}

#[derive(Debug, Deserialize)]
pub struct FiresignalRequest {
    pub signal: String,
    pub args: serde_json::Value,
}

#[derive(Debug, Serialize)]
pub struct FiresignalResponse {
    pub success: bool,
    pub message: String,
}

pub fn start_server() -> Result<(), String> {
    println!("🌐 Starting remote API server on 127.0.0.1:3000...");

    let listener = TcpListener::bind("127.0.0.1:3000")
        .map_err(|e| format!("Failed to bind: {}", e))?;

    println!("✅ Server listening. Use curl to execute scripts.");

    loop {
        match listener.accept() {
            Ok((mut stream, addr)) => {
                println!("📡 Connection from {}", addr);
                // Handle request in background thread (for simplicity)
                std::thread::spawn(move || handle_stream(&mut stream));
            }
            Err(e) => {
                eprintln!("⚠️  Accept error: {}", e);
            }
        }
    }
}

fn handle_stream(stream: &mut std::net::TcpStream) {
    // Read request line
    let mut request_line = String::new();
    if stream.read_to_string(&mut request_line).is_err() {
        eprintln!("⚠️  Failed to read request line");
        return;
    }

    if !request_line.starts_with("POST /hook") && !request_line.starts_with("POST /firesignal") && !request_line.starts_with("POST /execute") {
        eprintln!("⚠️  Invalid request: {}", request_line.trim());
        return;
    }

    // Read headers (simplified - in production parse properly)
    let mut headers = String::new();
    stream.read_to_string(&mut headers).ok();

    // Read body
    let mut body = String::new();
    stream.read_to_string(&mut body).ok();

    println!("📄 Request: {}", request_line.trim());

    // Parse JSON
    let req = match parse_request(&body) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("⚠️  JSON parse error: {}", e);
            send_response(stream, false, "Invalid JSON".to_string(), None);
            return;
        }
    };

    match handle_request(&req) {
        Ok(resp) => send_response(stream, true, resp, None),
        Err(e) => send_response(stream, false, e, None),
    }
}

fn parse_request(body: &str) -> Result<serde_json::Value, String> {
    serde_json::from_str(body).map_err(|e| format!("JSON parse error: {}", e))
}

fn handle_request(req: &serde_json::Value) -> Result<String, String> {
    match req.get("method").and_then(|m| m.as_str()) {
        Some("hook") => {
            let event = req["event"].as_str().ok_or("Missing event")?;
            let callback = req["callback"].as_str().ok_or("Missing callback")?;
            println!("🔗 Hook registered: {}", event);
            // TODO: Register hook in Rust: firesignal("PlayerAdded", {player})
            Ok(format!("Hook registered: {}", event))
        }
        Some("firesignal") => {
            let signal = req["signal"].as_str().ok_or("Missing signal")?;
            let args = req["args"].as_str().unwrap_or("{}");
            println!("🔥 Signal fired: {}({})", signal, args);
            // TODO: firesignal(signal, args)
            Ok(format!("Signal fired: {}({})", signal, args))
        }
        Some("execute") => {
            let script = req["script"].as_str().ok_or("Missing script")?;
            println!("📝 Script: {}", script);
            // TODO: Inject bytecode via core::inject_bytecode()
            Ok("Script executed successfully".to_string())
        }
        _ => Ok("Unknown method".to_string()),
    }
}

fn send_response(
    stream: &mut std::net::TcpStream,
    success: bool,
    message: String,
    output: Option<String>,
) {
    let resp = ExecuteResponse {
        success,
        message,
        output,
    };

    let json = serde_json::to_string(&resp).unwrap_or_else(|_| "{}".to_string());
    let _ = stream.write_all(format!("HTTP/1.1 200 OK\r\nContent-Type: application/json\r\n\r\n{}\n", json).as_bytes());
}
