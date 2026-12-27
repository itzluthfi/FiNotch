//! Zero-API-key instant command parser AND clipboard-aware AI shortcuts for FiNotch's Ask box
//! (Bahasa Indonesia & English).

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AiTaskKind {
    Summarize,
    Fix,
    Explain,
    Translate(&'static str),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LocalCommand {
    StartTimer { minutes: u32 },
    SetVolume { percent: u8 },
    SetMute { mute: bool },
    SetMicMute { mute: bool },
    OpenApp { query: String },
    AddTodo { text: String },
    ListTodos,
    AppendNote { text: String },
    ListNotes,
    SystemStatus,
    Health,
    ScanJunk,
    CleanTemp,
    Calc { answer: String },
    NextPrayer,
    OpenSettings,
    Screenshot,
    LockPc,
    Help,
    /// Clipboard-or-inline LLM task (auto-reads clipboard when `text` is `None`).
    AiTask { kind: AiTaskKind, text: Option<String> },
}

pub fn parse_translate_code(code: &str) -> Option<&'static str> {
    match code.to_ascii_lowercase().as_str() {
        "id" | "ind" => Some("Indonesian"),
        "en" | "eng" => Some("English"),
        "ja" | "jp" => Some("Japanese"),
        "ko" | "kr" => Some("Korean"),
        "zh" | "cn" => Some("Chinese (Simplified)"),
        "ar" => Some("Arabic"),
        "es" => Some("Spanish"),
        "fr" => Some("French"),
        "de" => Some("German"),
        _ => None,
    }
}

pub fn parse(input: &str) -> Option<LocalCommand> {
    let raw = input.trim();
    if raw.is_empty() {
        return None;
    }
    let lower = raw.to_ascii_lowercase();

    // Help cheat-sheet
    if matches!(lower.as_str(), "bantuan" | "help" | "?" | "/help") {
        return Some(LocalCommand::Help);
    }

    // Timer: "timer 10", "timer 10 menit", "timer 10m", "pomodoro"
    if matches!(lower.as_str(), "pomodoro" | "pomo") {
        return Some(LocalCommand::StartTimer { minutes: 25 });
    }
    if let Some(rest) = lower.strip_prefix("timer ") {
        let num: String = rest.trim().chars().take_while(|c| c.is_ascii_digit()).collect();
        if let Ok(m) = num.parse::<u32>()
            && (1..=240).contains(&m)
        {
            return Some(LocalCommand::StartTimer { minutes: m });
        }
    }

    // Speaker / mic mute
    if matches!(lower.as_str(), "mute" | "bisu" | "senyap") {
        return Some(LocalCommand::SetMute { mute: true });
    }
    if matches!(lower.as_str(), "unmute" | "nyalakan suara" | "bunyi") {
        return Some(LocalCommand::SetMute { mute: false });
    }
    if matches!(lower.as_str(), "mute mic" | "mic mute" | "bisu mic") {
        return Some(LocalCommand::SetMicMute { mute: true });
    }
    if matches!(lower.as_str(), "unmute mic" | "mic unmute" | "nyalakan mic") {
        return Some(LocalCommand::SetMicMute { mute: false });
    }

    // Volume: "volume 40", "vol 80%"
    for prefix in ["volume ", "vol "] {
        if let Some(rest) = lower.strip_prefix(prefix) {
            let num: String = rest.trim().trim_end_matches('%').chars().take_while(|c| c.is_ascii_digit()).collect();
            if let Ok(p) = num.parse::<u8>() {
                return Some(LocalCommand::SetVolume { percent: p.min(100) });
            }
        }
    }

    // Live PC status
    if matches!(lower.as_str(), "pc" | "cek pc" | "cpu" | "ram" | "spek" | "status" | "baterai" | "battery" | "sistem") {
        return Some(LocalCommand::SystemStatus);
    }

    // Safe junk cache scanner & explicit %TEMP% cleaner
    if matches!(lower.as_str(), "sampah" | "cek sampah" | "junk" | "scan junk" | "clean" | "bersih") {
        return Some(LocalCommand::ScanJunk);
    }
    if matches!(lower.as_str(), "bersihkan temp" | "clean temp" | "hapus temp" | "bersihkan") {
        return Some(LocalCommand::CleanTemp);
    }

    // Battery & SSD/Disk health check (no API key; lazy WMI + powercfg)
    if matches!(
        lower.as_str(),
        "health" | "kesehatan" | "cek kesehatan" | "battery health" | "baterai health" | "cek baterai" | "ssd" | "disk health" | "cek ssd" | "cek disk"
    ) {
        return Some(LocalCommand::Health);
    }

    // Lock screen
    if matches!(lower.as_str(), "kunci" | "lock" | "kunci pc" | "lock pc") {
        return Some(LocalCommand::LockPc);
    }

    // Open app / site: "buka spotify", "open code"
    for prefix in ["buka ", "open "] {
        if lower.starts_with(prefix) {
            let query = raw[prefix.len()..].trim();
            if !query.is_empty() {
                return Some(LocalCommand::OpenApp { query: query.to_string() });
            }
        }
    }

    // Persistent To-Do list & add
    if matches!(lower.as_str(), "list tugas" | "daftar tugas" | "cek tugas" | "todos" | "list todo") {
        return Some(LocalCommand::ListTodos);
    }
    for prefix in ["tugas ", "todo "] {
        if lower.starts_with(prefix) {
            let text = raw[prefix.len()..].trim();
            if !text.is_empty() {
                return Some(LocalCommand::AddTodo { text: text.to_string() });
            }
        }
    }

    // Persistent Notes list & add
    if matches!(lower.as_str(), "list catatan" | "daftar catatan" | "cek catatan" | "notes" | "list note") {
        return Some(LocalCommand::ListNotes);
    }
    for prefix in ["catat ", "note "] {
        if lower.starts_with(prefix) {
            let text = raw[prefix.len()..].trim();
            if !text.is_empty() {
                return Some(LocalCommand::AppendNote { text: text.to_string() });
            }
        }
    }

    // Instant Calculator ("hitung 15*4800", "calc 12+8", or bare arithmetic like "15*4800")
    for prefix in ["hitung ", "calc "] {
        if lower.starts_with(prefix) {
            let expr = raw[prefix.len()..].trim();
            if let Some(ans) = crate::search::calc::answer(expr) {
                return Some(LocalCommand::Calc { answer: format!("{expr} = {ans}") });
            }
        }
    }
    if raw.chars().any(|c| "+-*/^%".contains(c))
        && let Some(ans) = crate::search::calc::answer(raw)
    {
        return Some(LocalCommand::Calc { answer: format!("{raw} = {ans}") });
    }

    // Prayer / settings / screenshot shortcuts
    if matches!(lower.as_str(), "sholat" | "salat" | "jadwal sholat" | "prayer" | "adzan") {
        return Some(LocalCommand::NextPrayer);
    }
    if matches!(lower.as_str(), "pengaturan" | "settings" | "setting") {
        return Some(LocalCommand::OpenSettings);
    }
    if matches!(lower.as_str(), "screenshot" | "tangkap layar" | "ss") {
        return Some(LocalCommand::Screenshot);
    }

    // Smart Clipboard / Inline AI tasks
    for (kw, kind) in [
        ("ringkas", AiTaskKind::Summarize),
        ("summarize", AiTaskKind::Summarize),
        ("summary", AiTaskKind::Summarize),
        ("perbaiki", AiTaskKind::Fix),
        ("rapikan", AiTaskKind::Fix),
        ("fix", AiTaskKind::Fix),
        ("jelaskan", AiTaskKind::Explain),
        ("explain", AiTaskKind::Explain),
    ] {
        if lower == kw {
            return Some(LocalCommand::AiTask { kind, text: None });
        }
        if lower.starts_with(kw) && raw.as_bytes().get(kw.len()).is_some_and(|b| b.is_ascii_whitespace() || *b == b':') {
            let rest = raw[kw.len()..].trim_start_matches([':', ' ', '\t']).trim();
            let text = (!rest.is_empty()).then(|| rest.to_string());
            return Some(LocalCommand::AiTask { kind, text });
        }
    }

    // Translate: `tr:en` (uses clipboard) or `tr:en selamat pagi`
    if let Some(rest) = raw.strip_prefix("tr:").or_else(|| raw.strip_prefix("TR:")) {
        let (code, body) = match rest.split_once(char::is_whitespace) {
            Some((c, b)) => (c, b.trim()),
            None => (rest.trim(), ""),
        };
        if let Some(lang) = parse_translate_code(code) {
            let text = (!body.is_empty()).then(|| body.to_string());
            return Some(LocalCommand::AiTask { kind: AiTaskKind::Translate(lang), text });
        }
    }

    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_indonesian_and_english_commands() {
        assert_eq!(parse("timer 10 menit"), Some(LocalCommand::StartTimer { minutes: 10 }));
        assert_eq!(parse("pomodoro"), Some(LocalCommand::StartTimer { minutes: 25 }));
        assert_eq!(parse("volume 40%"), Some(LocalCommand::SetVolume { percent: 40 }));
        assert_eq!(parse("vol 150"), Some(LocalCommand::SetVolume { percent: 100 }));
        assert_eq!(parse("mute"), Some(LocalCommand::SetMute { mute: true }));
        assert_eq!(parse("unmute mic"), Some(LocalCommand::SetMicMute { mute: false }));
        assert_eq!(parse("buka Spotify"), Some(LocalCommand::OpenApp { query: "Spotify".into() }));
        assert_eq!(parse("tugas kumpul laporan"), Some(LocalCommand::AddTodo { text: "kumpul laporan".into() }));
        assert_eq!(parse("list tugas"), Some(LocalCommand::ListTodos));
        assert_eq!(parse("catat ide baru"), Some(LocalCommand::AppendNote { text: "ide baru".into() }));
        assert_eq!(parse("list catatan"), Some(LocalCommand::ListNotes));
        assert_eq!(parse("cek pc"), Some(LocalCommand::SystemStatus));
        assert_eq!(parse("health"), Some(LocalCommand::Health));
        assert_eq!(parse("cek ssd"), Some(LocalCommand::Health));
        assert_eq!(parse("baterai health"), Some(LocalCommand::Health));
        assert_eq!(parse("kunci pc"), Some(LocalCommand::LockPc));
        assert_eq!(parse("bantuan"), Some(LocalCommand::Help));
        assert_eq!(parse("sampah"), Some(LocalCommand::ScanJunk));
        assert_eq!(parse("bersihkan temp"), Some(LocalCommand::CleanTemp));
        assert_eq!(parse("jadwal sholat"), Some(LocalCommand::NextPrayer));
        assert_eq!(parse("pengaturan"), Some(LocalCommand::OpenSettings));
        assert_eq!(parse("15 * 4"), Some(LocalCommand::Calc { answer: "15 * 4 = 60".into() }));
        assert_eq!(parse("ringkas"), Some(LocalCommand::AiTask { kind: AiTaskKind::Summarize, text: None }));
        assert_eq!(parse("perbaiki halo gaes"), Some(LocalCommand::AiTask { kind: AiTaskKind::Fix, text: Some("halo gaes".into()) }));
        assert_eq!(parse("tr:en"), Some(LocalCommand::AiTask { kind: AiTaskKind::Translate("English"), text: None }));
        assert_eq!(parse("tr:ja terima kasih"), Some(LocalCommand::AiTask { kind: AiTaskKind::Translate("Japanese"), text: Some("terima kasih".into()) }));
        assert_eq!(parse("what is rust?"), None);
    }
}
