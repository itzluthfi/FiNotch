//! BYOK (Bring Your Own Key) OpenAI-compatible chat client for FiNotch.
//! API keys are sealed with Windows DPAPI via `clipboard::secret` and never
//! written in plaintext to `config.toml`.

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::clipboard::secret;
use crate::config;
use crate::kept;
use crate::net::Net;

const KEY_FILE: &str = "ai_key.json";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProviderPreset {
    pub id: &'static str,
    pub name: &'static str,
    pub endpoint: &'static str,
    pub default_model: &'static str,
    pub needs_key: bool,
}

pub const PRESETS: [ProviderPreset; 6] = [
    ProviderPreset {
        id: "ollama",
        name: "Ollama",
        endpoint: "http://127.0.0.1:11434/v1/chat/completions",
        default_model: "llama3.2",
        needs_key: false,
    },
    ProviderPreset {
        id: "gemini",
        name: "Gemini",
        endpoint: "https://generativelanguage.googleapis.com/v1beta/openai/chat/completions",
        default_model: "gemini-2.5-flash",
        needs_key: true,
    },
    ProviderPreset {
        id: "openrouter",
        name: "OpenRouter",
        endpoint: "https://openrouter.ai/api/v1/chat/completions",
        default_model: "google/gemini-2.5-flash",
        needs_key: true,
    },
    ProviderPreset {
        id: "groq",
        name: "Groq",
        endpoint: "https://api.groq.com/openai/v1/chat/completions",
        default_model: "llama-3.3-70b-versatile",
        needs_key: true,
    },
    ProviderPreset {
        id: "openai",
        name: "OpenAI",
        endpoint: "https://api.openai.com/v1/chat/completions",
        default_model: "gpt-4o-mini",
        needs_key: true,
    },
    ProviderPreset {
        id: "custom",
        name: "9Router / Custom",
        endpoint: "http://127.0.0.1:20128/v1/chat/completions",
        default_model: "kr/claude-sonnet-4",
        needs_key: true,
    },
];

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChatMessage {
    pub role: String,
    pub content: String,
}

impl ChatMessage {
    pub fn user(content: impl Into<String>) -> Self {
        Self { role: "user".into(), content: content.into() }
    }

    pub fn assistant(content: impl Into<String>) -> Self {
        Self { role: "assistant".into(), content: content.into() }
    }
}

#[derive(Default, Serialize, Deserialize)]
struct SealedKey {
    sealed: String,
}

pub fn save_key(api_key: &str) -> Result<(), String> {
    let path = config::data_dir().join(KEY_FILE);
    let trimmed = api_key.trim();
    if trimmed.is_empty() {
        return kept::save(&path, &SealedKey::default()).map_err(|e| e.to_string());
    }
    let sealed = secret::seal(trimmed).ok_or_else(|| "Windows DPAPI refused to seal API key".to_string())?;
    kept::save(&path, &SealedKey { sealed }).map_err(|e| e.to_string())
}

pub fn load_key() -> Option<String> {
    let path = config::data_dir().join(KEY_FILE);
    let saved: SealedKey = kept::load(&path);
    if saved.sealed.is_empty() {
        return None;
    }
    secret::unseal(&saved.sealed)
}

pub fn build_payload(model: &str, messages: &[ChatMessage], system_prompt: &str) -> String {
    let mut list = Vec::with_capacity(messages.len() + 1);
    if !system_prompt.trim().is_empty() {
        list.push(json!({ "role": "system", "content": system_prompt.trim() }));
    }
    for m in messages {
        list.push(json!({ "role": m.role, "content": m.content }));
    }
    json!({
        "model": model,
        "messages": list,
        "stream": false
    })
    .to_string()
}

pub fn extract_reply(raw: &str) -> Result<String, String> {
    let v: Value = serde_json::from_str(raw).map_err(|e| format!("Invalid JSON: {e}"))?;
    if let Some(err) = v.pointer("/error/message").and_then(Value::as_str) {
        return Err(err.to_string());
    }
    v.pointer("/choices/0/message/content")
        .and_then(Value::as_str)
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .ok_or_else(|| "Empty reply from AI provider".to_string())
}

pub fn send(endpoint: &str, model: &str, api_key: Option<&str>, messages: &[ChatMessage]) -> Result<String, String> {
    let net = Net::new().map_err(|e| e.to_string())?;
    let body = build_payload(model, messages, "Answer concisely for a compact desktop notch panel.");
    let mut headers = Vec::new();
    let auth_header;
    if let Some(key) = api_key.map(str::trim).filter(|k| !k.is_empty()) {
        auth_header = format!("Bearer {key}");
        headers.push(("Authorization", auth_header.as_str()));
    }
    let raw = net.post_json(endpoint, &body, &headers).map_err(|e| e.to_string())?;
    extract_reply(&raw)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn payload_includes_system_and_history() {
        let raw = build_payload("llama3.2", &[ChatMessage::user("hi")], "Be brief.");
        let v: Value = serde_json::from_str(&raw).unwrap();
        assert_eq!(v["model"], "llama3.2");
        assert_eq!(v["messages"][0]["role"], "system");
        assert_eq!(v["messages"][1]["content"], "hi");
    }

    #[test]
    fn extracts_reply_and_reports_provider_errors() {
        let ok = r#"{"choices":[{"message":{"content":"  Hello from FiNotch!  "}}]}"#;
        assert_eq!(extract_reply(ok).unwrap(), "Hello from FiNotch!");
        let err = r#"{"error":{"message":"Invalid API key"}}"#;
        assert_eq!(extract_reply(err).unwrap_err(), "Invalid API key");
    }
}
