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
    // Google Gemini OpenAI-compat endpoint returns `[{"error":{"message":"..."}}]` when key is missing/invalid.
    if let Some(err) = v.pointer("/0/error/message").and_then(Value::as_str) {
        return Err(err.to_string());
    }
    v.pointer("/choices/0/message/content")
        .and_then(Value::as_str)
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .ok_or_else(|| "Empty reply from AI provider (check API key & model)".to_string())
}

/// Accepts full chat-completions URLs or OpenAI-compatible base URLs (e.g. self-hosted 9Router).
pub fn normalize_endpoint(endpoint: &str) -> String {
    let s = endpoint.trim().trim_end_matches('/');
    if s.is_empty() {
        return String::new();
    }
    if s.ends_with("/chat/completions") {
        s.to_string()
    } else if s.ends_with("/v1") || s.ends_with("/openai") || s.ends_with("/api/v1") {
        format!("{s}/chat/completions")
    } else {
        format!("{s}/v1/chat/completions")
    }
}

pub fn send(endpoint: &str, model: &str, api_key: Option<&str>, messages: &[ChatMessage]) -> Result<String, String> {
    let url = normalize_endpoint(endpoint);
    if url.is_empty() {
        return Err("AI endpoint URL is empty. Set it in Settings → AI.".into());
    }
    let net = Net::new().map_err(|e| e.to_string())?;
    let body = build_payload(model, messages, "Answer concisely for a compact desktop notch panel.");
    let mut headers = Vec::new();
    let auth_header;
    if let Some(key) = api_key.map(str::trim).filter(|k| !k.is_empty()) {
        auth_header = format!("Bearer {key}");
        headers.push(("Authorization", auth_header.as_str()));
    }
    let raw = net.post_json(&url, &body, &headers).map_err(|e| e.to_string())?;
    extract_reply(&raw)
}

/// Pings the configured AI endpoint with a tiny prompt and returns round-trip latency (ms).
pub fn test_connection(endpoint: &str, model: &str, api_key: Option<&str>) -> Result<u128, String> {
    let start = std::time::Instant::now();
    let _ = send(endpoint, model, api_key, &[ChatMessage::user("Reply with: ok")])?;
    Ok(start.elapsed().as_millis())
}

/// Parses quick-translate prefixes like `tr:en selamat pagi` or `tr:id hello world`.
pub fn parse_translate(input: &str) -> Option<(&'static str, &str)> {
    let s = input.trim();
    let rest = s.strip_prefix("tr:").or_else(|| s.strip_prefix("TR:"))?;
    let (code, text) = rest.split_once(char::is_whitespace)?;
    let text = text.trim();
    if text.is_empty() {
        return None;
    }
    let lang = match code.to_ascii_lowercase().as_str() {
        "id" | "ind" => "Indonesian",
        "en" | "eng" => "English",
        "ja" | "jp" => "Japanese",
        "ko" | "kr" => "Korean",
        "zh" | "cn" => "Chinese (Simplified)",
        "ar" => "Arabic",
        "es" => "Spanish",
        "fr" => "French",
        "de" => "German",
        _ => return None,
    };
    Some((lang, text))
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
        let arr_err = r#"[{"error":{"message":"API key missing"}}]"#;
        assert_eq!(extract_reply(arr_err).unwrap_err(), "API key missing");
    }

    #[test]
    fn parses_quick_translate_commands() {
        assert_eq!(parse_translate("tr:en selamat pagi"), Some(("English", "selamat pagi")));
        assert_eq!(parse_translate("TR:id Good morning!"), Some(("Indonesian", "Good morning!")));
        assert_eq!(parse_translate("tr:ja terima kasih"), Some(("Japanese", "terima kasih")));
        assert_eq!(parse_translate("tr:xx hello"), None);
        assert_eq!(parse_translate("tr:en   "), None);
    }

    #[test]
    fn normalizes_openai_compatible_base_urls() {
        assert_eq!(normalize_endpoint("http://127.0.0.1:20128"), "http://127.0.0.1:20128/v1/chat/completions");
        assert_eq!(normalize_endpoint("https://router.example.com/v1/"), "https://router.example.com/v1/chat/completions");
        assert_eq!(
            normalize_endpoint("https://generativelanguage.googleapis.com/v1beta/openai/chat/completions"),
            "https://generativelanguage.googleapis.com/v1beta/openai/chat/completions"
        );
        assert_eq!(normalize_endpoint("https://openrouter.ai/api/v1"), "https://openrouter.ai/api/v1/chat/completions");
    }
}
