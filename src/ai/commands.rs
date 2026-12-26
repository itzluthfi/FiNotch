//! Zero-API-key instant command parser for FiNotch's AI box (Indonesian & English).
//! Handles natural quick actions like "timer 10 menit", "volume 40", "buka spotify",
//! "sholat", "catat beli kopi", "tugas kumpul laporan".

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LocalCommand {
    StartTimer { minutes: u32 },
    SetVolume { percent: u8 },
    OpenApp { query: String },
    AddTodo { text: String },
    AppendNote { text: String },
    NextPrayer,
    OpenSettings,
    Screenshot,
}

pub fn parse(input: &str) -> Option<LocalCommand> {
    let raw = input.trim();
    if raw.is_empty() {
        return None;
    }
    let lower = raw.to_ascii_lowercase();

    // Timer: "timer 10", "timer 10 menit", "timer 10m", "pomodoro"
    if lower == "pomodoro" {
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

    // Volume: "volume 40", "vol 80%"
    for prefix in ["volume ", "vol "] {
        if let Some(rest) = lower.strip_prefix(prefix) {
            let num: String = rest.trim().trim_end_matches('%').chars().take_while(|c| c.is_ascii_digit()).collect();
            if let Ok(p) = num.parse::<u8>() {
                return Some(LocalCommand::SetVolume { percent: p.min(100) });
            }
        }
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

    // Add todo: "tugas bayar kos", "todo buy milk"
    for prefix in ["tugas ", "todo "] {
        if lower.starts_with(prefix) {
            let text = raw[prefix.len()..].trim();
            if !text.is_empty() {
                return Some(LocalCommand::AddTodo { text: text.to_string() });
            }
        }
    }

    // Append note: "catat rapat jam 3", "note hello"
    for prefix in ["catat ", "note "] {
        if lower.starts_with(prefix) {
            let text = raw[prefix.len()..].trim();
            if !text.is_empty() {
                return Some(LocalCommand::AppendNote { text: text.to_string() });
            }
        }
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
        assert_eq!(parse("buka Spotify"), Some(LocalCommand::OpenApp { query: "Spotify".into() }));
        assert_eq!(parse("tugas kumpul laporan"), Some(LocalCommand::AddTodo { text: "kumpul laporan".into() }));
        assert_eq!(parse("catat ide baru"), Some(LocalCommand::AppendNote { text: "ide baru".into() }));
        assert_eq!(parse("jadwal sholat"), Some(LocalCommand::NextPrayer));
        assert_eq!(parse("pengaturan"), Some(LocalCommand::OpenSettings));
        assert_eq!(parse("what is rust?"), None);
    }
}
