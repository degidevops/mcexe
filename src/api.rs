//! Remote API module — HTTP/WebSocket endpoints for script execution
//!
//! Provides JSON endpoint for executing Lua scripts in the Roblox client.

use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::net::{SocketAddr, TcpListener};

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
                std::thread::spawn(move || handle_request(&mut stream));
            }
            Err(e) => {
                eprintln!("⚠️  Accept error: {}", e);
            }
        }
    }
}

fn handle_request(stream: &mut std::net::TcpStream) {
    // Read request line
    let mut request_line = String::new();
    if stream.read_line(&mut request_line).is_err() {
        eprintln!("⚠️  Failed to read request line");
        return;
    }

    if !request_line.starts_with("POST /execute") {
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
    let req: ExecuteRequest = match serde_json::from_str(&body) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("⚠️  JSON parse error: {}", e);
            send_response(stream, false, "Invalid JSON".to_string(), None);
            return;
        }
    };

    println!("📝 Script: {}", req.script);

    // TODO: Inject bytecode via core::inject_bytecode()
    let success = false; // Placeholder
    let message = if success {
        "Script executed successfully".to_string()
    } else {
        "Execution pending (core module not fully integrated)".to_string()
    };

    send_response(stream, success, message, None);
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

    let json = serde_json::to_string(&resp).unwrap_or_else(|_| "{}");
    let _ = stream.write_all(format!("HTTP/1.1 200 OK\r\nContent-Type: application/json\r\n\r\n{}\n", json).as_bytes());
}