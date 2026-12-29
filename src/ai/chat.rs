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
        default_model: "gemini-flash-latest",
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
    /// Legacy single-key field (auto-migrated into `keys` on read).
    #[serde(default)]
    sealed: String,
    /// Multi-key DPAPI-encrypted pool for auto-rotation on quota/rate-limit/auth errors.
    #[serde(default)]
    keys: Vec<String>,
    /// Preferred key index into `keys`.
    #[serde(default)]
    active: usize,
}

fn load_store() -> SealedKey {
    let path = config::data_dir().join(KEY_FILE);
    let mut store: SealedKey = kept::load(&path);
    if store.keys.is_empty() && !store.sealed.is_empty() {
        store.keys.push(std::mem::take(&mut store.sealed));
        store.active = 0;
    }
    if !store.keys.is_empty() && store.active >= store.keys.len() {
        store.active = 0;
    }
    store
}

fn save_store(store: &SealedKey) -> Result<(), String> {
    let path = config::data_dir().join(KEY_FILE);
    kept::save(&path, store).map_err(|e| e.to_string())
}

/// Replaces the key pool with a single key (or clears all keys if empty).
pub fn save_key(api_key: &str) -> Result<(), String> {
    let trimmed = api_key.trim();
    if trimmed.is_empty() {
        return save_store(&SealedKey::default());
    }
    let sealed = secret::seal(trimmed).ok_or_else(|| "Windows DPAPI refused to seal API key".to_string())?;
    save_store(&SealedKey { sealed: String::new(), keys: vec![sealed], active: 0 })
}

/// Appends a new API key to the DPAPI-encrypted auto-rotation pool (ignores exact duplicates).
pub fn add_key(api_key: &str) -> Result<usize, String> {
    let trimmed = api_key.trim();
    if trimmed.is_empty() {
        return Err("API key is empty.".into());
    }
    let mut store = load_store();
    if store.keys.iter().any(|s| secret::unseal(s).as_deref() == Some(trimmed)) {
        return Ok(store.keys.len());
    }
    let sealed = secret::seal(trimmed).ok_or_else(|| "Windows DPAPI refused to seal API key".to_string())?;
    store.keys.push(sealed);
    if store.keys.len() == 1 {
        store.active = 0;
    }
    save_store(&store)?;
    Ok(store.keys.len())
}

/// Removes key at index `idx` from the pool.
pub fn remove_key(idx: usize) -> Result<usize, String> {
    let mut store = load_store();
    if idx < store.keys.len() {
        store.keys.remove(idx);
        if store.active >= store.keys.len() {
            store.active = 0;
        }
        save_store(&store)?;
    }
    Ok(store.keys.len())
}

/// Returns all decrypted keys in the pool alongside the active index.
pub fn load_keys() -> (Vec<String>, usize) {
    let store = load_store();
    let mut out = Vec::with_capacity(store.keys.len());
    let mut mapped_active = 0usize;
    for (i, sealed) in store.keys.iter().enumerate() {
        if let Some(plain) = secret::unseal(sealed)
            && !plain.trim().is_empty()
        {
            if i == store.active {
                mapped_active = out.len();
            }
            out.push(plain);
        }
    }
    if !out.is_empty() && mapped_active >= out.len() {
        mapped_active = 0;
    }
    (out, mapped_active)
}

/// Returns the currently active key (if any).
pub fn load_key() -> Option<String> {
    let (keys, active) = load_keys();
    keys.get(active).cloned()
}

/// Masks a key for safe display (`AIza…sIllU`).
pub fn mask_key(raw: &str) -> String {
    let chars: Vec<char> = raw.trim().chars().collect();
    if chars.len() <= 8 {
        return "••••••".into();
    }
    let head: String = chars[..4].iter().collect();
    let tail: String = chars[chars.len() - 4..].iter().collect();
    format!("{head}…{tail}")
}

/// Returns true when an error indicates quota exhaustion, rate limiting, or invalid/revoked key.
pub fn is_rotatable_error(err: &str) -> bool {
    let low = err.to_ascii_lowercase();
    ["429", "403", "401", "quota", "rate limit", "ratelimit", "resource_exhausted", "exceeded", "billing", "api key not valid", "invalid api key"]
        .iter()
        .any(|needle| low.contains(needle))
}

/// Returns true when a model is temporarily overloaded / experiencing high demand.
pub fn is_overload_error(err: &str) -> bool {
    let low = err.to_ascii_lowercase();
    ["high demand", "overloaded", "503", "temporarily unavailable", "try again later"]
        .iter()
        .any(|needle| low.contains(needle))
}

fn fallback_model(endpoint: &str, model: &str) -> Option<&'static str> {
    if !endpoint.contains("generativelanguage.googleapis.com") {
        return None;
    }
    match model.trim() {
        "gemini-flash-latest" => Some("gemini-3.5-flash-lite"),
        "gemini-3.8-flash" => Some("gemini-3.5-flash-lite"),
        "gemini-3.5-flash-lite" => Some("gemini-flash-latest"),
        _ => Some("gemini-3.5-flash-lite"),
    }
}

/// Sets the preferred active key index in `ai_key.json` (used by Settings → AI click-to-select).
pub fn set_active_key(idx: usize) {
    set_active_index(idx);
}

fn key_matches_endpoint(key: &str, endpoint: &str) -> bool {
    let is_google_key = key.trim().starts_with("AIza");
    let is_google_url = endpoint.contains("generativelanguage.googleapis.com");
    is_google_key == is_google_url
}

fn set_active_index(idx: usize) {
    let mut store = load_store();
    if idx < store.keys.len() && store.active != idx {
        store.active = idx;
        let _ = save_store(&store);
    }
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
        .ok_or_else(|| {
            let preview: String = raw.trim().chars().take(120).collect();
            if preview.is_empty() {
                "Empty reply from AI provider (check API key & model)".to_string()
            } else {
                format!("Unexpected AI reply: {preview}")
            }
        })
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
    send_with_system(endpoint, model, api_key, messages, "Answer concisely for a compact desktop notch panel.")
}

/// Lightweight persisted usage stats displayed inside `Settings -> AI`.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct AiStats {
    #[serde(default)]
    pub requests: u64,
    #[serde(default)]
    pub rotations: u64,
    #[serde(default)]
    pub est_tokens_in: u64,
    #[serde(default)]
    pub est_tokens_out: u64,
    #[serde(default)]
    pub last_latency_ms: u64,
    #[serde(default)]
    pub last_model: String,
    #[serde(default)]
    pub last_key_num: usize,
}

const STATS_FILE: &str = "ai_stats.json";

pub fn load_stats() -> AiStats {
    kept::load(&config::data_dir().join(STATS_FILE))
}

fn record_stats(model: &str, key_num: usize, rotated: bool, latency_ms: u64, chars_in: usize, chars_out: usize) {
    let mut s = load_stats();
    s.requests = s.requests.saturating_add(1);
    if rotated {
        s.rotations = s.rotations.saturating_add(1);
    }
    s.est_tokens_in = s.est_tokens_in.saturating_add((chars_in as u64).div_ceil(4));
    s.est_tokens_out = s.est_tokens_out.saturating_add((chars_out as u64).div_ceil(4));
    s.last_latency_ms = latency_ms;
    s.last_model = model.to_string();
    s.last_key_num = key_num;
    let _ = kept::save(&config::data_dir().join(STATS_FILE), &s);
}

/// Converts cryptic Win32 connection errors (like `0x80072EFD` on localhost Ollama)
/// into plain, actionable Bahasa Indonesia guidance for non-IT users.
pub fn friendly_error(endpoint: &str, raw_err: &str) -> String {
    let local = endpoint.contains("127.0.0.1") || endpoint.contains("localhost");
    if raw_err.contains("0x80072EFD") || raw_err.contains("could not be established") {
        if local {
            return "Server AI lokal (Ollama) belum berjalan di laptop ini. Untuk gratis & mudah, klik preset Gemini lalu tempel API key dari aistudio.google.com/apikey.".into();
        }
        return "Gagal terhubung ke server AI (cek koneksi internet atau Endpoint URL).".into();
    }
    raw_err.to_string()
}

pub fn send_with_system(endpoint: &str, model: &str, api_key: Option<&str>, messages: &[ChatMessage], system_prompt: &str) -> Result<String, String> {
    let url = normalize_endpoint(endpoint);
    if url.is_empty() {
        return Err("AI endpoint URL is empty. Set it in Settings → AI.".into());
    }
    let net = Net::new().map_err(|e| e.to_string())?;
    let body = build_payload(model, messages, system_prompt);
    let mut headers = Vec::new();
    let auth_header;
    if let Some(key) = api_key.map(str::trim).filter(|k| !k.is_empty()) {
        auth_header = format!("Bearer {key}");
        headers.push(("Authorization", auth_header.as_str()));
    }
    let raw = net.post_json(&url, &body, &headers).map_err(|e| friendly_error(&url, &e.to_string()))?;
    extract_reply(&raw)
}

/// Sends chat messages while automatically rotating across the saved DPAPI key pool
/// on quota / rate-limit / auth errors. Returns `(reply, key_index_1based, rotated)`.
pub fn send_with_rotation(
    endpoint: &str,
    model: &str,
    messages: &[ChatMessage],
) -> Result<(String, usize, bool), String> {
    send_with_rotation_system(endpoint, model, messages, "Answer concisely for a compact desktop notch panel.")
}

pub fn send_with_rotation_system(
    endpoint: &str,
    model: &str,
    messages: &[ChatMessage],
    system_prompt: &str,
) -> Result<(String, usize, bool), String> {
    let (keys, active) = load_keys();
    if keys.is_empty() {
        let reply = send_with_system(endpoint, model, None, messages, system_prompt)?;
        return Ok((reply, 0, false));
    }
    let n = keys.len();
    // Prefer keys matching the target endpoint (e.g. `AIza…` for Gemini, `sk-…` for 9Router/OpenAI).
    let mut order: Vec<usize> = (0..n).map(|o| (active + o) % n).collect();
    order.sort_by_key(|&i| if key_matches_endpoint(&keys[i], endpoint) { 0u8 } else { 1u8 });
    let mut last_err = String::new();
    let chars_in: usize = system_prompt.len() + messages.iter().map(|m| m.content.len()).sum::<usize>();
    for (pos, idx) in order.into_iter().enumerate() {
        let t0 = std::time::Instant::now();
        match send_with_system(endpoint, model, Some(&keys[idx]), messages, system_prompt) {
            Ok(reply) => {
                let rotated = pos > 0 || idx != active;
                if rotated {
                    set_active_index(idx);
                }
                record_stats(model, idx + 1, rotated, t0.elapsed().as_millis() as u64, chars_in, reply.len());
                return Ok((reply, idx + 1, rotated));
            }
            Err(err) => {
                last_err = err;
                if is_overload_error(&last_err)
                    && let Some(fb) = fallback_model(endpoint, model)
                    && let Ok(reply) = send_with_system(endpoint, fb, Some(&keys[idx]), messages, system_prompt)
                {
                    record_stats(fb, idx + 1, false, t0.elapsed().as_millis() as u64, chars_in, reply.len());
                    return Ok((reply, idx + 1, false));
                }
                if !is_rotatable_error(&last_err) || pos + 1 >= n {
                    break;
                }
            }
        }
    }
    Err(last_err)
}

/// Tests one specific key index in the saved DPAPI key pool (returns latency in ms).
pub fn test_single_key(endpoint: &str, model: &str, idx: usize) -> Result<u128, String> {
    let (keys, _) = load_keys();
    let key = keys.get(idx).ok_or_else(|| "Key not found".to_string())?;
    let start = std::time::Instant::now();
    let reply = send_with_system(endpoint, model, Some(key), &[ChatMessage::user("Reply with: ok")], "Be brief.")?;
    let ms = start.elapsed().as_millis();
    record_stats(model, idx + 1, false, ms as u64, 20, reply.len());
    Ok(ms)
}

/// Pings the configured AI endpoint with a tiny prompt (auto-rotating across saved keys).
pub fn test_connection_rotating(endpoint: &str, model: &str) -> Result<(u128, usize, bool), String> {
    let start = std::time::Instant::now();
    let (_, key_num, rotated) = send_with_rotation(endpoint, model, &[ChatMessage::user("Reply with: ok")])?;
    Ok((start.elapsed().as_millis(), key_num, rotated))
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
    fn friendly_error_guides_non_it_users_on_localhost_ollama() {
        let msg = friendly_error("http://127.0.0.1:11434/v1/chat/completions", "A connection with the server could not be established (0x80072EFD)");
        assert!(msg.contains("Ollama") && msg.contains("Gemini"));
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

    #[test]
    fn masks_keys_and_detects_rotatable_errors() {
        assert_eq!(mask_key("AIzaSyFAKE_TEST_KEY_00000000000000001234"), "AIza…1234");
        assert_eq!(mask_key("short"), "••••••");
        assert!(is_rotatable_error("HTTP 429: Resource has been exhausted (RESOURCE_EXHAUSTED)"));
        assert!(is_rotatable_error("Quota exceeded for quota metric"));
        assert!(is_rotatable_error("HTTP 401: Invalid API key"));
        assert!(!is_rotatable_error("DNS lookup failed"));
        assert!(is_overload_error("This model is currently experiencing high demand. Please try again later."));
        assert_eq!(
            fallback_model("https://generativelanguage.googleapis.com/v1beta/openai/chat/completions", "gemini-flash-latest"),
            Some("gemini-3.5-flash-lite")
        );
        assert!(key_matches_endpoint("AIzaFAKE", "https://generativelanguage.googleapis.com/v1beta/openai/chat/completions"));
        assert!(!key_matches_endpoint("AIzaFAKE", "https://mj9.itz-l.site/v1/chat/completions"));
        assert!(key_matches_endpoint("sk-FAKE", "https://mj9.itz-l.site/v1/chat/completions"));
    }
}
