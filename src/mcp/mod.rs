//! Zero-dependency local MCP Server (HTTP JSON-RPC 2.0 on 127.0.0.1) so AI
//! coding agents (Antigravity, Claude Code, Cursor, Codex) can send live
//! progress pills, notifications, todos, notes, shelf files, and timers to
//! FiNotch. Disabled by default (`[mcp] enabled = false`).

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::config;
use crate::events::{AppEvent, EventSender};
use crate::kept;
use crate::log;

const TOKEN_FILE: &str = "mcp.json";
const MAX_REQUEST_BYTES: usize = 64 * 1024;
const PROTOCOL_VERSION: &str = "2025-03-26";

/// Actions triggered by an authenticated MCP `tools/call` request.
#[derive(Clone, Debug, PartialEq)]
pub enum McpCommand {
    Notify { title: String, body: String },
    Progress { id: String, label: String, percent: Option<u8>, done: bool },
    ClearProgress { id: String },
    TodoAdd { text: String },
    NoteAppend { text: String },
    ClipboardSet { text: String },
    ShelfAdd { path: String },
    TimerStart { minutes: u32 },
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
struct TokenState {
    token: String,
    port: u16,
}

/// Generates or loads the persistent local bearer token for MCP auth.
pub fn ensure_token(port: u16) -> String {
    let path = config::data_dir().join(TOKEN_FILE);
    let saved: TokenState = kept::load(&path);
    if !saved.token.is_empty() {
        return saved.token;
    }
    let token = generate_token();
    let _ = kept::save(&path, &TokenState { token: token.clone(), port });
    token
}

fn generate_token() -> String {
    use windows::Win32::Security::Cryptography::{BCRYPT_USE_SYSTEM_PREFERRED_RNG, BCryptGenRandom};
    let mut bytes = [0u8; 24];
    unsafe {
        let _ = BCryptGenRandom(None, &mut bytes, BCRYPT_USE_SYSTEM_PREFERRED_RNG);
    }
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// Ready-to-paste MCP client configuration JSON for Antigravity / Claude / Cursor.
pub fn client_config_json(port: u16, token: &str) -> String {
    serde_json::to_string_pretty(&json!({
        "mcpServers": {
            "finotch": {
                "url": format!("http://127.0.0.1:{port}/mcp"),
                "headers": {
                    "Authorization": format!("Bearer {token}")
                }
            }
        }
    }))
    .unwrap_or_default()
}

/// Starts the localhost MCP server on a background thread; stops when `stop` is set.
pub fn start(port: u16, token: String, tx: EventSender, stop: Arc<AtomicBool>) {
    thread::Builder::new()
        .name("finotch-mcp".into())
        .spawn(move || {
            let addr = format!("127.0.0.1:{port}");
            let Ok(listener) = TcpListener::bind(&addr) else {
                log::debug(&format!("mcp failed to bind {addr}"));
                return;
            };
            let _ = listener.set_nonblocking(true);
            log::debug(&format!("mcp listening on http://{addr}/mcp"));
            while !stop.load(Ordering::Relaxed) {
                match listener.accept() {
                    Ok((stream, _)) => {
                        let _ = stream.set_read_timeout(Some(Duration::from_secs(3)));
                        handle_connection(stream, &token, &tx);
                    }
                    Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                        thread::sleep(Duration::from_millis(120));
                    }
                    Err(_) => thread::sleep(Duration::from_millis(250)),
                }
            }
        })
        .ok();
}

fn handle_connection(mut stream: TcpStream, expected_token: &str, tx: &EventSender) {
    let mut buf = vec![0u8; MAX_REQUEST_BYTES];
    let n = match stream.read(&mut buf) {
        Ok(n) if n > 0 => n,
        _ => return,
    };
    let req = String::from_utf8_lossy(&buf[..n]);
    let Some((head, body)) = req.split_once("\r\n\r\n") else {
        return write_http(&mut stream, "400 Bad Request", r#"{"error":"malformed_http"}"#);
    };
    let first_line = head.lines().next().unwrap_or("");
    if first_line.starts_with("GET /health") {
        return write_http(&mut stream, "200 OK", r#"{"ok":true,"service":"finotch-mcp"}"#);
    }
    if !first_line.starts_with("POST /mcp") {
        return write_http(&mut stream, "404 Not Found", r#"{"error":"not_found"}"#);
    }
    if !has_valid_bearer(head, expected_token) {
        return write_http(&mut stream, "401 Unauthorized", r#"{"error":"unauthorized"}"#);
    }
    let response = dispatch_jsonrpc(body, |cmd| {
        tx.send(AppEvent::Mcp(cmd));
    });
    write_http(&mut stream, "200 OK", &response);
}

fn write_http(stream: &mut TcpStream, status: &str, json_body: &str) {
    let resp = format!(
        "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{json_body}",
        json_body.len()
    );
    let _ = stream.write_all(resp.as_bytes());
}

fn has_valid_bearer(head: &str, expected: &str) -> bool {
    let want = format!("Bearer {expected}");
    head.lines().any(|line| {
        line.split_once(':').is_some_and(|(k, v)| {
            k.trim().eq_ignore_ascii_case("authorization") && constant_eq(v.trim().as_bytes(), want.as_bytes())
        })
    })
}

fn constant_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    a.iter().zip(b).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}

pub fn tools_list() -> Value {
    json!([
        {
            "name": "notch_notify",
            "description": "Show a brief notification toast on the FiNotch dynamic island.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "title": { "type": "string" },
                    "body": { "type": "string" }
                },
                "required": ["title"]
            }
        },
        {
            "name": "notch_progress",
            "description": "Show or update a live activity progress indicator on the closed FiNotch pill.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "id": { "type": "string" },
                    "label": { "type": "string" },
                    "percent": { "type": "integer", "minimum": 0, "maximum": 100 },
                    "done": { "type": "boolean" }
                },
                "required": ["id", "label"]
            }
        },
        {
            "name": "notch_clear_progress",
            "description": "Clear an active progress pill by id.",
            "inputSchema": {
                "type": "object",
                "properties": { "id": { "type": "string" } },
                "required": ["id"]
            }
        },
        {
            "name": "todo_add",
            "description": "Add a task to the FiNotch Todo tab.",
            "inputSchema": {
                "type": "object",
                "properties": { "text": { "type": "string" } },
                "required": ["text"]
            }
        },
        {
            "name": "note_append",
            "description": "Append text to the FiNotch Notes tab.",
            "inputSchema": {
                "type": "object",
                "properties": { "text": { "type": "string" } },
                "required": ["text"]
            }
        },
        {
            "name": "clipboard_set",
            "description": "Copy text to the Windows clipboard via FiNotch.",
            "inputSchema": {
                "type": "object",
                "properties": { "text": { "type": "string" } },
                "required": ["text"]
            }
        },
        {
            "name": "shelf_add",
            "description": "Add a local file path to the FiNotch File Shelf.",
            "inputSchema": {
                "type": "object",
                "properties": { "path": { "type": "string" } },
                "required": ["path"]
            }
        },
        {
            "name": "timer_start",
            "description": "Start a countdown timer on FiNotch in minutes.",
            "inputSchema": {
                "type": "object",
                "properties": { "minutes": { "type": "integer", "minimum": 1, "maximum": 240 } },
                "required": ["minutes"]
            }
        }
    ])
}

/// Pure JSON-RPC 2.0 dispatcher — easy to unit-test without opening sockets.
pub fn dispatch_jsonrpc(body: &str, mut emit: impl FnMut(McpCommand)) -> String {
    let Ok(req) = serde_json::from_str::<Value>(body) else {
        return json!({"jsonrpc":"2.0","id":null,"error":{"code":-32700,"message":"Parse error"}}).to_string();
    };
    let id = req.get("id").cloned().unwrap_or(Value::Null);
    let method = req.get("method").and_then(Value::as_str).unwrap_or("");
    let params = req.get("params").cloned().unwrap_or(Value::Null);

    let result = match method {
        "initialize" => Ok(json!({
            "protocolVersion": PROTOCOL_VERSION,
            "capabilities": { "tools": {} },
            "serverInfo": { "name": "finotch-mcp", "version": env!("CARGO_PKG_VERSION") }
        })),
        "ping" => Ok(json!({})),
        "tools/list" => Ok(json!({ "tools": tools_list() })),
        "tools/call" => {
            let name = params.get("name").and_then(Value::as_str).unwrap_or("");
            let args = params.get("arguments").unwrap_or(&Value::Null);
            match parse_tool_call(name, args) {
                Ok((cmd, msg)) => {
                    emit(cmd);
                    Ok(json!({ "content": [{ "type": "text", "text": msg }] }))
                }
                Err(msg) => Err((-32602, msg)),
            }
        }
        _ => Err((-32601, format!("Method not found: {method}"))),
    };

    match result {
        Ok(val) => json!({ "jsonrpc": "2.0", "id": id, "result": val }).to_string(),
        Err((code, msg)) => json!({ "jsonrpc": "2.0", "id": id, "error": { "code": code, "message": msg } }).to_string(),
    }
}

fn parse_tool_call(name: &str, args: &Value) -> Result<(McpCommand, String), String> {
    let req_str = |k: &str| {
        args.get(k)
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(String::from)
            .ok_or_else(|| format!("Missing required string argument: {k}"))
    };
    match name {
        "notch_notify" => {
            let title = req_str("title")?;
            let body = args.get("body").and_then(Value::as_str).unwrap_or("").trim().to_string();
            Ok((McpCommand::Notify { title: title.clone(), body }, format!("Notified: {title}")))
        }
        "notch_progress" => {
            let id = req_str("id")?;
            let label = req_str("label")?;
            let percent = args.get("percent").and_then(Value::as_u64).map(|n| n.min(100) as u8);
            let done = args.get("done").and_then(Value::as_bool).unwrap_or(false);
            Ok((McpCommand::Progress { id, label: label.clone(), percent, done }, format!("Progress updated: {label}")))
        }
        "notch_clear_progress" => {
            let id = req_str("id")?;
            Ok((McpCommand::ClearProgress { id: id.clone() }, format!("Cleared progress: {id}")))
        }
        "todo_add" => {
            let text = req_str("text")?;
            Ok((McpCommand::TodoAdd { text: text.clone() }, format!("Added todo: {text}")))
        }
        "note_append" => {
            let text = req_str("text")?;
            Ok((McpCommand::NoteAppend { text }, "Appended note".into()))
        }
        "clipboard_set" => {
            let text = req_str("text")?;
            Ok((McpCommand::ClipboardSet { text }, "Copied to clipboard".into()))
        }
        "shelf_add" => {
            let path = req_str("path")?;
            Ok((McpCommand::ShelfAdd { path: path.clone() }, format!("Added to shelf: {path}")))
        }
        "timer_start" => {
            let minutes = args
                .get("minutes")
                .and_then(Value::as_u64)
                .filter(|m| (1..=240).contains(m))
                .ok_or_else(|| "minutes must be between 1 and 240".to_string())? as u32;
            Ok((McpCommand::TimerStart { minutes }, format!("Started {minutes} min timer")))
        }
        _ => Err(format!("Unknown tool: {name}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bearer_check_is_case_insensitive_on_header_name_only() {
        let head = "POST /mcp HTTP/1.1\r\nauthorization: Bearer secret123\r\nHost: 127.0.0.1";
        assert!(has_valid_bearer(head, "secret123"));
        assert!(!has_valid_bearer(head, "wrong"));
        assert!(!has_valid_bearer(head, "SECRET123"));
    }

    #[test]
    fn initialize_and_tools_call_dispatch_cleanly() {
        let mut seen = Vec::new();
        let init = dispatch_jsonrpc(r#"{"jsonrpc":"2.0","id":1,"method":"initialize"}"#, |c| seen.push(c));
        assert!(init.contains("finotch-mcp"));
        assert!(seen.is_empty());

        let call = r#"{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"notch_progress","arguments":{"id":"build","label":"Cargo build","percent":65}}}"#;
        let out = dispatch_jsonrpc(call, |c| seen.push(c));
        assert!(out.contains("Progress updated: Cargo build"));
        assert_eq!(
            seen,
            vec![McpCommand::Progress { id: "build".into(), label: "Cargo build".into(), percent: Some(65), done: false }]
        );
    }

    #[test]
    fn rejects_unknown_tool_and_invalid_timer() {
        let bad = r#"{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"timer_start","arguments":{"minutes":0}}}"#;
        assert!(dispatch_jsonrpc(bad, |_| {}).contains("-32602"));
        let unk = r#"{"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"name":"nope","arguments":{}}}"#;
        assert!(dispatch_jsonrpc(unk, |_| {}).contains("Unknown tool"));
    }
}
