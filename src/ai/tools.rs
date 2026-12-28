//! Universal provider-agnostic tool-calling protocol for `Ask FiNotch`.
//!
//! Works identically across **Gemini API Key**, **9Router**, **OpenAI**, **OpenRouter**,
//! **Groq**, and **Ollama** — zero provider-specific JSON `tools` schema quirks.
//!
//! How it works:
//! 1. `build_system_prompt()` injects live compact FiNotch context (local time, open todos,
//!    saved notes, Drive C free space, next prayer) + a concise list of `[[tool:arg]]` tags.
//! 2. `extract_actions()` parses any `[[tool:arg]]` tags emitted by the model and strips them
//!    cleanly from the shown message text.
//! 3. `AiPanel::on_event()` executes the real native FiNotch actions (saving `notes.json`,
//!    `todos.json`, `water.json`, starting timers, cleaning `%TEMP%`, searching files, etc.)
//!    and appends crisp confirmation lines beneath the reply.

use chrono::Timelike;

use crate::config;
use crate::controls::analyzer;
use crate::kept;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ToolAction {
    NoteAdd(String),
    TodoAdd(String),
    TodoDone(String),
    Timer(u32),
    WaterAdd(u32),
    Volume(u8),
    Mute(bool),
    CleanTemp,
    OpenSettings(String),
    OpenFolder(String),
    OpenApp(String),
    SearchFile(String),
    Health,
    Junk,
}

/// Builds a concise live-context system prompt so ANY LLM knows it lives inside FiNotch
/// and can directly manipulate Notes, To-Do, Timer, Water, Files, Volume, and Disk Cleaner.
pub fn build_system_prompt() -> String {
    let now = chrono::Local::now();
    let time_s = now.format("%Y-%m-%d %H:%M").to_string();

    let (free_c, total_c) = analyzer::drive_space('C');
    let disk_s = if total_c > 0 {
        format!("{} free / {}", analyzer::format_bytes(free_c), analyzer::format_bytes(total_c))
    } else {
        "unknown".into()
    };

    let todos_path = config::data_dir().join("todos.json");
    let todos: Vec<crate::todo::Todo> = crate::todo::ordered(&kept::load::<Vec<crate::todo::Todo>>(&todos_path));
    let open_todos: Vec<String> = todos.iter().filter(|t| !t.done).take(6).map(|t| format!("- {}", t.text)).collect();
    let todos_block = if open_todos.is_empty() { "none".into() } else { open_todos.join("\n") };

    let notes_path = config::data_dir().join("notes.json");
    let notes: Vec<crate::notes::Note> = crate::notes::tidied(&kept::load::<Vec<crate::notes::Note>>(&notes_path));
    let note_lines: Vec<String> = notes.iter().take(5).map(|n| format!("- {}", n.title())).collect();
    let notes_block = if note_lines.is_empty() { "none".into() } else { note_lines.join("\n") };

    let mins = (now.hour() * 60 + now.minute()) as u16;
    let city = crate::prayer::CITIES_ID[0];
    let pt = crate::prayer::calculate(now.date_naive(), city.lat, city.lon, city.tz_hours, crate::prayer::Method::KemenagRi);
    let (p_name, p_at, _) = pt.next_after(mins);

    format!(
        "You are FiNotch Assistant inside the user's Windows 11 Dynamic Island notch.\n\
Answer concisely in the user's language (usually Bahasa Indonesia or English).\n\
You DO have real built-in tools to act directly inside FiNotch! Whenever the user asks you to save/create/add a note, add/complete a task, start a timer, log water, change volume, mute, clean temp, check health/junk, open Settings/folder/app, or search a file, emit the matching tag(s) at the end of your reply:\n\
- [[note_add:<isi catatan>]] -> saves straight to FiNotch Notes\n\
- [[todo_add:<judul tugas>]] -> adds straight to FiNotch To-Do\n\
- [[todo_done:<kata kunci>]] -> marks matching To-Do done\n\
- [[timer:<menit>]] -> starts countdown timer (1..180)\n\
- [[water_add:<ml>]] -> logs water intake (default 250)\n\
- [[volume:<0-100>]] -> sets Windows master volume\n\
- [[mute:<on|off>]] -> mutes or unmutes audio\n\
- [[clean_temp]] -> safely cleans user %TEMP% cache\n\
- [[health]] -> shows real Battery Health % & SSD status\n\
- [[junk]] -> scans safe reclaimable cache sizes\n\
- [[search_file:<kata kunci>]] -> searches files across all drives\n\
- [[open_settings:<File & Disk|AI|Taskbar|Appearance|General>]] -> opens Settings page\n\
- [[open_folder:<Downloads|Desktop|Documents|Pictures|Home>]] -> opens folder in Explorer\n\
- [[open_app:<nama aplikasi>]] -> launches an app or URL\n\
Do NOT emit a tag when only chatting or asking a clarifying question. If the user asks to create a note or task without specifying content yet, offer politely and say you can save it straight into FiNotch Notes/To-Do.\n\
\n\
Live PC context:\n\
- Local time: {time_s}\n\
- Drive C: {disk_s}\n\
- Next prayer (approx): {p_name} {}\n\
- Open To-Dos:\n{todos_block}\n\
- Saved Notes:\n{notes_block}",
        crate::prayer::format_hhmm(p_at),
    )
}

/// Extracts all valid `[[tool:arg]]` or `[[tool]]` tags from `reply` and returns
/// `(clean_reply_without_tags, actions)`.
pub fn extract_actions(reply: &str) -> (String, Vec<ToolAction>) {
    let mut actions = Vec::new();
    let mut clean = String::with_capacity(reply.len());
    let mut rest = reply;

    while let Some(start) = rest.find("[[") {
        clean.push_str(&rest[..start]);
        let after_open = &rest[start + 2..];
        let Some(end) = after_open.find("]]") else {
            // Unclosed marker — keep literally so nothing is swallowed.
            clean.push_str(&rest[start..]);
            rest = "";
            break;
        };
        let raw_tag = after_open[..end].trim();
        if let Some(action) = parse_tag(raw_tag) {
            actions.push(action);
        } else {
            // Unknown tag — preserve cleanly rather than silently deleting user text.
            clean.push_str(&rest[start..start + 2 + end + 2]);
        }
        rest = &after_open[end + 2..];
    }
    clean.push_str(rest);

    // Tidy any trailing whitespace / empty lines left where tags were stripped.
    let tidied = clean
        .lines()
        .map(str::trim_end)
        .collect::<Vec<_>>()
        .join("\n")
        .trim()
        .to_string();
    (tidied, actions)
}

fn parse_tag(raw: &str) -> Option<ToolAction> {
    let (name, arg) = match raw.split_once(':') {
        Some((n, a)) => (n.trim().to_ascii_lowercase(), a.trim()),
        None => (raw.trim().to_ascii_lowercase(), ""),
    };
    match name.as_str() {
        "note_add" | "note" | "catat" if !arg.is_empty() => Some(ToolAction::NoteAdd(arg.to_string())),
        "todo_add" | "todo" | "tugas" if !arg.is_empty() => Some(ToolAction::TodoAdd(arg.to_string())),
        "todo_done" | "done" if !arg.is_empty() => Some(ToolAction::TodoDone(arg.to_string())),
        "timer" => {
            let m = arg.parse::<u32>().ok()?.clamp(1, 180);
            Some(ToolAction::Timer(m))
        }
        "water_add" | "water" | "minum" => {
            let ml = arg.parse::<u32>().ok().unwrap_or(250).clamp(50, 2000);
            Some(ToolAction::WaterAdd(ml))
        }
        "volume" | "vol" => {
            let pct = arg.parse::<u8>().ok()?.min(100);
            Some(ToolAction::Volume(pct))
        }
        "mute" => match arg.to_ascii_lowercase().as_str() {
            "off" | "false" | "0" | "unmute" => Some(ToolAction::Mute(false)),
            _ => Some(ToolAction::Mute(true)),
        },
        "clean_temp" => Some(ToolAction::CleanTemp),
        "health" => Some(ToolAction::Health),
        "junk" | "sampah" => Some(ToolAction::Junk),
        "open_settings" | "settings" => Some(ToolAction::OpenSettings(arg.to_string())),
        "open_folder" | "folder" if !arg.is_empty() => Some(ToolAction::OpenFolder(arg.to_string())),
        "open_app" | "open" if !arg.is_empty() => Some(ToolAction::OpenApp(arg.to_string())),
        "search_file" | "search" if !arg.is_empty() => Some(ToolAction::SearchFile(arg.to_string())),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_and_strips_multiple_tool_tags() {
        let raw = "Siap, sudah saya catat!\n[[note_add:Beli susu besok]]\n[[timer:15]]";
        let (clean, actions) = extract_actions(raw);
        assert_eq!(clean, "Siap, sudah saya catat!");
        assert_eq!(
            actions,
            vec![ToolAction::NoteAdd("Beli susu besok".into()), ToolAction::Timer(15)]
        );
    }

    #[test]
    fn leaves_unknown_or_unclosed_brackets_alone() {
        let (c1, a1) = extract_actions("Hello [[unknown:foo]] world");
        assert_eq!(c1, "Hello [[unknown:foo]] world");
        assert!(a1.is_empty());
        let (c2, a2) = extract_actions("Draft [[note_add:oops");
        assert_eq!(c2, "Draft [[note_add:oops");
        assert!(a2.is_empty());
    }

    #[test]
    fn system_prompt_advertises_core_tools() {
        let sp = build_system_prompt();
        assert!(sp.contains("[[note_add:"));
        assert!(sp.contains("[[todo_add:"));
        assert!(sp.contains("[[search_file:"));
        assert!(sp.contains("[[open_settings:"));
    }
}
