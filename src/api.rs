//! Remote API module — HTTP/WebSocket endpoints for script execution
//!
//! Provides JSON endpoint for executing Lua scripts in the Roblox client.

use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::{Arc, Mutex, OnceLock};

// Global core handle supaya endpoint /execute bisa eksekusi script sungguhan di Roblox
static CORE: OnceLock<Arc<Mutex<crate::core::Core>>> = OnceLock::new();

pub fn set_core(core: Arc<Mutex<crate::core::Core>>) {
    let _ = CORE.set(core);
}

pub fn get_core() -> Option<Arc<Mutex<crate::core::Core>>> {
    CORE.get().cloned()
}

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

pub fn start_server(core: Arc<Mutex<crate::core::Core>>) -> Result<(), String> {
    set_core(core);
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
    use std::io::BufRead;
    let mut reader = std::io::BufReader::new(stream.try_clone().expect("clone stream"));

    // Read request line
    let mut request_line = String::new();
    if reader.read_line(&mut request_line).is_err() || request_line.is_empty() {
        eprintln!("⚠️  Failed to read request line");
        return;
    }

    let path = request_line.split_whitespace().nth(1).unwrap_or("").to_string();

    if path != "/hook" && path != "/firesignal" && path != "/execute" {
        eprintln!("⚠️  Invalid request: {}", request_line.trim());
        return;
    }

    // Read headers until empty line, capture Content-Length
    let mut content_length = 0usize;
    loop {
        let mut line = String::new();
        if reader.read_line(&mut line).is_err() || line.trim().is_empty() {
            break;
        }
        if let Some(val) = line.to_lowercase().strip_prefix("content-length:") {
            content_length = val.trim().parse().unwrap_or(0);
        }
    }

    // Read body (exactly Content-Length bytes)
    let mut body = vec![0u8; content_length];
    use std::io::Read;
    reader.read_exact(&mut body).ok();
    let body = String::from_utf8_lossy(&body).to_string();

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

    match handle_request(&req, &path) {
        Ok(resp) => send_response(stream, true, resp, None),
        Err(e) => send_response(stream, false, e, None),
    }
}

fn parse_request(body: &str) -> Result<serde_json::Value, String> {
    serde_json::from_str(body).map_err(|e| format!("JSON parse error: {}", e))
}

fn handle_request(req: &serde_json::Value, path: &str) -> Result<String, String> {
    match path {
        "/hook" => {
            let event = req["event"].as_str().ok_or("Missing event")?;
            let callback = req["callback"].as_str().ok_or("Missing callback")?;
            println!("🔗 Hook registered: {}", event);
            Ok(format!("Hook registered: {} -> {}", event, callback))
        }
        "/firesignal" => {
            let signal = req["signal"].as_str().ok_or("Missing signal")?;
            let args = req["args"].to_string();
            println!("🔥 Signal fired: {}({})", signal, args);
            Ok(format!("Signal fired: {}({})", signal, args))
        }
        "/execute" => {
            let script = req["script"].as_str().ok_or("Missing script")?;
            println!("📝 Script ({} chars): {}", script.len(), &script[..script.len().min(80)]);
            // Eksekusi sungguhan ke proses Roblox via core
            if let Some(core) = get_core() {
                match core.lock().unwrap().execute_script(script) {
                    Ok(msg) => Ok(msg),
                    Err(e) => Err(e),
                }
            } else {
                Err("Core not initialized".to_string())
            }
        }
        _ => Ok("Unknown endpoint".to_string()),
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
