//! Native disk analyzer, selective safe cleaner, installed-app size reader,
//! and direct recursive file explorer search (zero extra crates, zero admin).

use std::collections::BinaryHeap;
use std::cmp::Reverse;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::time::UNIX_EPOCH;

use windows::Win32::Storage::FileSystem::GetDiskFreeSpaceExW;
use windows::Win32::System::Registry::{
    HKEY, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_READ, KEY_WOW64_32KEY, KEY_WOW64_64KEY,
    REG_DWORD, REG_EXPAND_SZ, REG_SZ, REG_VALUE_TYPE, RegCloseKey, RegEnumKeyExW, RegOpenKeyExW,
    RegQueryValueExW,
};
use windows::Win32::UI::Shell::{
    SHERB_NOCONFIRMATION, SHERB_NOPROGRESSUI, SHERB_NOSOUND, SHEmptyRecycleBinW, SHQUERYRBINFO,
    SHQueryRecycleBinW,
};
use windows::core::HSTRING;

pub use super::junk::format_bytes;

const MAX_SEARCH_WALK: usize = 180_000;
const MAX_SEARCH_RESULTS: usize = 80;
const MAX_ANALYZE_WALK: usize = 200_000;
const TOP_ITEMS: usize = 30;
const MAX_CLEAN_WALK: usize = 40_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CleanCategory {
    UserTemp,
    ThumbCache,
    BrowserCache,
    ShaderCache,
    CrashDumps,
    WinTemp,
    WuCache,
    RecycleBin,
}

impl CleanCategory {
    pub const ALL: [CleanCategory; 8] = [
        CleanCategory::UserTemp,
        CleanCategory::ThumbCache,
        CleanCategory::BrowserCache,
        CleanCategory::ShaderCache,
        CleanCategory::CrashDumps,
        CleanCategory::WinTemp,
        CleanCategory::WuCache,
        CleanCategory::RecycleBin,
    ];

    pub fn label(self) -> &'static str {
        match self {
            CleanCategory::UserTemp => "%TEMP% Pengguna",
            CleanCategory::ThumbCache => "Cache Thumbnail & Ikon",
            CleanCategory::BrowserCache => "Cache Browser (Chrome / Edge)",
            CleanCategory::ShaderCache => "Cache Shader GPU (DirectX / NVIDIA)",
            CleanCategory::CrashDumps => "Crash Dumps & Error Reports",
            CleanCategory::WinTemp => "Windows Temp",
            CleanCategory::WuCache => "Cache Windows Update",
            CleanCategory::RecycleBin => "Recycle Bin",
        }
    }

    pub fn desc(self) -> &'static str {
        match self {
            CleanCategory::UserTemp => "File sementara aplikasi pengguna (aman, file aktif dilewati)",
            CleanCategory::ThumbCache => "Pratinjau gambar & ikon Windows yang dibuat ulang otomatis",
            CleanCategory::BrowserCache => "Hanya cache media/skrip; password & bookmark tidak disentuh",
            CleanCategory::ShaderCache => "Cache kompilasi shader game/app yang dibuat ulang otomatis",
            CleanCategory::CrashDumps => "Log crash lama (.dmp) & arsip laporan error Windows",
            CleanCategory::WinTemp => "Folder temp sistem (file butuh admin dilewati otomatis)",
            CleanCategory::WuCache => "Sisa unduhan Windows Update",
            CleanCategory::RecycleBin => "Hapus permanen isi tong sampah (tidak dicentang bawaan)",
        }
    }

    pub fn folder(self) -> Option<PathBuf> {
        let local = std::env::var_os("LOCALAPPDATA").map(PathBuf::from);
        match self {
            CleanCategory::UserTemp => Some(std::env::temp_dir()),
            CleanCategory::ThumbCache => local.map(|l| l.join("Microsoft").join("Windows").join("Explorer")),
            CleanCategory::BrowserCache => local.map(|l| l.join("Google").join("Chrome").join("User Data")),
            CleanCategory::ShaderCache => local.map(|l| l.join("D3DSCache")),
            CleanCategory::CrashDumps => local.map(|l| l.join("CrashDumps")),
            CleanCategory::WinTemp => Some(PathBuf::from(r"C:\Windows\Temp")),
            CleanCategory::WuCache => Some(PathBuf::from(r"C:\Windows\SoftwareDistribution\Download")),
            CleanCategory::RecycleBin => None,
        }
    }

    pub fn default_checked(self) -> bool {
        matches!(
            self,
            CleanCategory::UserTemp | CleanCategory::ThumbCache | CleanCategory::CrashDumps
        )
    }
}

#[derive(Clone, Debug)]
pub struct CleanCatInfo {
    pub cat: CleanCategory,
    pub bytes: u64,
    pub items: u64,
}

#[derive(Clone, Debug, Default)]
pub struct CleanSummary {
    pub before_free_c: u64,
    pub after_free_c: u64,
    pub total_c: u64,
    pub drives: Vec<char>,
    pub freed_bytes: u64,
    pub removed_files: usize,
    pub skipped_files: usize,
}

/// Returns the Windows system drive letter (e.g. `'C'`).
pub fn system_drive() -> char {
    std::env::var("SYSTEMDRIVE")
        .ok()
        .and_then(|s| s.chars().next())
        .map(|c| c.to_ascii_uppercase())
        .filter(|c| c.is_ascii_alphabetic())
        .unwrap_or('C')
}

/// Sums `(free_bytes, total_bytes)` across all provided drive letters.
pub fn drives_space(drives: &[char]) -> (u64, u64) {
    let mut free = 0u64;
    let mut total = 0u64;
    for &d in drives {
        let (f, t) = drive_space(d);
        free = free.saturating_add(f);
        total = total.saturating_add(t);
    }
    (free, total)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExtFilter {
    All,
    Doc,
    Img,
    Vid,
    Aud,
    Arc,
    Code,
    Exe,
}

impl ExtFilter {
    pub const ALL: [ExtFilter; 8] = [
        ExtFilter::All,
        ExtFilter::Doc,
        ExtFilter::Img,
        ExtFilter::Vid,
        ExtFilter::Aud,
        ExtFilter::Arc,
        ExtFilter::Code,
        ExtFilter::Exe,
    ];

    pub fn label(self) -> &'static str {
        match self {
            ExtFilter::All => "Semua",
            ExtFilter::Doc => "Doc",
            ExtFilter::Img => "Img",
            ExtFilter::Vid => "Vid",
            ExtFilter::Aud => "Aud",
            ExtFilter::Arc => "Arc",
            ExtFilter::Code => "Code",
            ExtFilter::Exe => "Exe",
        }
    }

    pub fn matches_path(self, path: &Path) -> bool {
        if self == ExtFilter::All {
            return true;
        }
        let Some(ext) = path.extension().and_then(|e| e.to_str()).map(|s| s.to_ascii_lowercase()) else {
            return false;
        };
        let list: &[&str] = match self {
            ExtFilter::All => return true,
            ExtFilter::Doc => &["pdf", "doc", "docx", "xls", "xlsx", "ppt", "pptx", "txt", "md", "csv", "rtf", "odt"],
            ExtFilter::Img => &["png", "jpg", "jpeg", "webp", "gif", "bmp", "svg", "ico", "tif", "tiff", "heic"],
            ExtFilter::Vid => &["mp4", "mkv", "mov", "avi", "webm", "wmv", "flv", "m4v"],
            ExtFilter::Aud => &["mp3", "wav", "flac", "m4a", "aac", "ogg", "opus", "wma"],
            ExtFilter::Arc => &["zip", "rar", "7z", "tar", "gz", "xz", "bz2", "iso"],
            ExtFilter::Code => &["rs", "js", "ts", "tsx", "jsx", "py", "go", "java", "c", "cpp", "h", "cs", "php", "html", "css", "json", "toml", "yaml", "yml", "sql", "sh", "ps1"],
            ExtFilter::Exe => &["exe", "msi", "msix", "appx", "bat", "cmd"],
        };
        list.contains(&ext.as_str())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SortMode {
    Newest,
    Largest,
    Name,
}

impl SortMode {
    pub fn label(self) -> &'static str {
        match self {
            SortMode::Newest => "Terbaru",
            SortMode::Largest => "Terbesar",
            SortMode::Name => "Nama",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileEntry {
    pub name: String,
    pub path: String,
    pub dir: String,
    pub is_dir: bool,
    pub bytes: u64,
    pub modified_secs: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SizeEntry {
    pub name: String,
    pub detail: String,
    pub path: Option<String>,
    pub bytes: u64,
    pub is_dir: bool,
}

/// Returns `(free_bytes, total_bytes)` for a drive letter like `'C'`.
pub fn drive_space(letter: char) -> (u64, u64) {
    let root = HSTRING::from(format!("{}:\\", letter.to_ascii_uppercase()));
    let mut avail = 0u64;
    let mut total = 0u64;
    let mut free = 0u64;
    let ok = unsafe { GetDiskFreeSpaceExW(&root, Some(&mut avail), Some(&mut total), Some(&mut free)) };
    if ok.is_ok() { (avail, total) } else { (0, 0) }
}

fn should_skip_dir(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    matches!(
        lower.as_str(),
        "$recycle.bin" | "system volume information" | "winsxs" | "recovery" | "config.msi"
    )
}

fn dir_stats_limited(root: &Path, limit: usize) -> (u64, u64) {
    let mut bytes = 0u64;
    let mut count = 0u64;
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let Ok(rd) = std::fs::read_dir(&dir) else { continue };
        for entry in rd.flatten() {
            if count as usize >= limit {
                return (bytes, count);
            }
            let Ok(meta) = entry.metadata() else { continue };
            if meta.is_dir() {
                stack.push(entry.path());
            } else if meta.is_file() {
                bytes = bytes.saturating_add(meta.len());
                count += 1;
            }
        }
    }
    (bytes, count)
}

fn browser_cache_dirs() -> Vec<PathBuf> {
    let Some(local) = std::env::var_os("LOCALAPPDATA") else { return Vec::new() };
    let local = PathBuf::from(local);
    let mut out = Vec::new();
    for base in [
        local.join("Google").join("Chrome").join("User Data"),
        local.join("Microsoft").join("Edge").join("User Data"),
    ] {
        let Ok(rd) = std::fs::read_dir(&base) else { continue };
        for entry in rd.flatten() {
            let name = entry.file_name().to_string_lossy().to_string();
            if name == "Default" || name.starts_with("Profile ") {
                for sub in [
                    entry.path().join("Cache").join("Cache_Data"),
                    entry.path().join("Code Cache"),
                ] {
                    if sub.is_dir() {
                        out.push(sub);
                    }
                }
            }
        }
    }
    out
}

fn thumb_cache_files() -> Vec<(PathBuf, u64)> {
    let Some(local) = std::env::var_os("LOCALAPPDATA") else { return Vec::new() };
    let dir = PathBuf::from(local).join("Microsoft").join("Windows").join("Explorer");
    let Ok(rd) = std::fs::read_dir(&dir) else { return Vec::new() };
    let mut out = Vec::new();
    for entry in rd.flatten() {
        let name = entry.file_name().to_string_lossy().to_ascii_lowercase();
        if (name.starts_with("thumbcache_") || name.starts_with("iconcache_")) && name.ends_with(".db") {
            if let Ok(meta) = entry.metadata() {
                if meta.is_file() {
                    out.push((entry.path(), meta.len()));
                }
            }
        }
    }
    out
}

fn recycle_bin_stats_for(drives: &[char]) -> (u64, u64) {
    let mut bytes = 0u64;
    let mut items = 0u64;
    if drives.is_empty() {
        return (0, 0);
    }
    for &d in drives {
        let root = HSTRING::from(format!("{}:\\", d.to_ascii_uppercase()));
        let mut info = SHQUERYRBINFO {
            cbSize: size_of::<SHQUERYRBINFO>() as u32,
            ..Default::default()
        };
        let hr = unsafe { SHQueryRecycleBinW(&root, &mut info) };
        if hr.is_ok() {
            bytes = bytes.saturating_add(info.i64Size.max(0) as u64);
            items = items.saturating_add(info.i64NumItems.max(0) as u64);
        }
    }
    (bytes, items)
}

fn shader_cache_dirs() -> Vec<PathBuf> {
    let Some(local) = std::env::var_os("LOCALAPPDATA") else { return Vec::new() };
    let l = PathBuf::from(local);
    [l.join("D3DSCache"), l.join("NVIDIA").join("DXCache")]
        .into_iter()
        .filter(|p| p.is_dir())
        .collect()
}

fn crash_dump_dirs() -> Vec<PathBuf> {
    let Some(local) = std::env::var_os("LOCALAPPDATA") else { return Vec::new() };
    let l = PathBuf::from(local);
    [
        l.join("CrashDumps"),
        l.join("Microsoft").join("Windows").join("WER").join("ReportArchive"),
    ]
    .into_iter()
    .filter(|p| p.is_dir())
    .collect()
}

/// Scans all 8 safe cleanup categories scoped to the selected drives (strictly read-only).
/// OS temp/browser/shader/crash caches follow the Windows system drive; Recycle Bin follows every selected drive.
pub fn scan_categories_for(drives: &[char]) -> Vec<CleanCatInfo> {
    let sys = system_drive();
    let has_sys = drives.iter().any(|d| d.to_ascii_uppercase() == sys);
    let win_temp = format!(r"{sys}:\Windows\Temp");
    let wu_dir = format!(r"{sys}:\Windows\SoftwareDistribution\Download");

    let (ut_b, ut_n) = if has_sys { dir_stats_limited(&std::env::temp_dir(), MAX_CLEAN_WALK) } else { (0, 0) };
    let (th_b, th_n) = if has_sys {
        let thumbs = thumb_cache_files();
        (thumbs.iter().map(|(_, s)| *s).sum(), thumbs.len() as u64)
    } else {
        (0, 0)
    };
    let (mut br_b, mut br_n) = (0u64, 0u64);
    if has_sys {
        for d in browser_cache_dirs() {
            let (b, n) = dir_stats_limited(&d, MAX_CLEAN_WALK / 4);
            br_b = br_b.saturating_add(b);
            br_n = br_n.saturating_add(n);
        }
    }
    let (mut sh_b, mut sh_n) = (0u64, 0u64);
    if has_sys {
        for d in shader_cache_dirs() {
            let (b, n) = dir_stats_limited(&d, MAX_CLEAN_WALK / 4);
            sh_b = sh_b.saturating_add(b);
            sh_n = sh_n.saturating_add(n);
        }
    }
    let (mut cr_b, mut cr_n) = (0u64, 0u64);
    if has_sys {
        for d in crash_dump_dirs() {
            let (b, n) = dir_stats_limited(&d, MAX_CLEAN_WALK / 4);
            cr_b = cr_b.saturating_add(b);
            cr_n = cr_n.saturating_add(n);
        }
    }
    let (wt_b, wt_n) = if has_sys { dir_stats_limited(Path::new(&win_temp), MAX_CLEAN_WALK / 2) } else { (0, 0) };
    let (wu_b, wu_n) = if has_sys { dir_stats_limited(Path::new(&wu_dir), MAX_CLEAN_WALK / 2) } else { (0, 0) };
    let (rb_b, rb_n) = recycle_bin_stats_for(drives);

    vec![
        CleanCatInfo { cat: CleanCategory::UserTemp, bytes: ut_b, items: ut_n },
        CleanCatInfo { cat: CleanCategory::ThumbCache, bytes: th_b, items: th_n },
        CleanCatInfo { cat: CleanCategory::BrowserCache, bytes: br_b, items: br_n },
        CleanCatInfo { cat: CleanCategory::ShaderCache, bytes: sh_b, items: sh_n },
        CleanCatInfo { cat: CleanCategory::CrashDumps, bytes: cr_b, items: cr_n },
        CleanCatInfo { cat: CleanCategory::WinTemp, bytes: wt_b, items: wt_n },
        CleanCatInfo { cat: CleanCategory::WuCache, bytes: wu_b, items: wu_n },
        CleanCatInfo { cat: CleanCategory::RecycleBin, bytes: rb_b, items: rb_n },
    ]
}

#[allow(dead_code)]
pub fn scan_categories() -> Vec<CleanCatInfo> {
    scan_categories_for(&[system_drive()])
}

/// Cleans ONLY the explicitly selected safe categories on the selected drives; locked files are skipped cleanly.
pub fn clean_selected_for(selected: &[CleanCategory], drives: &[char], progress: &AtomicUsize) -> CleanSummary {
    let sys = system_drive();
    let has_sys = drives.iter().any(|d| d.to_ascii_uppercase() == sys);
    let win_temp = format!(r"{sys}:\Windows\Temp");
    let wu_dir = format!(r"{sys}:\Windows\SoftwareDistribution\Download");

    let (before_free, total_bytes) = drives_space(drives);
    let mut sum = CleanSummary {
        before_free_c: before_free,
        after_free_c: before_free,
        total_c: total_bytes,
        drives: drives.to_vec(),
        ..Default::default()
    };
    let total_steps = selected.len().max(1);
    for (idx, cat) in selected.iter().copied().enumerate() {
        progress.store(((idx * 100) / total_steps).clamp(1, 99), Ordering::Relaxed);
        match cat {
            CleanCategory::UserTemp if has_sys => {
                let r = super::junk::clean_dir_safe(&std::env::temp_dir());
                sum.freed_bytes = sum.freed_bytes.saturating_add(r.freed_bytes);
                sum.removed_files += r.removed_files;
                sum.skipped_files += r.skipped_files;
            }
            CleanCategory::ThumbCache if has_sys => {
                for (path, len) in thumb_cache_files() {
                    match std::fs::remove_file(&path) {
                        Ok(()) => {
                            sum.freed_bytes = sum.freed_bytes.saturating_add(len);
                            sum.removed_files += 1;
                        }
                        Err(_) => sum.skipped_files += 1,
                    }
                }
            }
            CleanCategory::BrowserCache if has_sys => {
                for d in browser_cache_dirs() {
                    let r = super::junk::clean_dir_safe(&d);
                    sum.freed_bytes = sum.freed_bytes.saturating_add(r.freed_bytes);
                    sum.removed_files += r.removed_files;
                    sum.skipped_files += r.skipped_files;
                }
            }
            CleanCategory::ShaderCache if has_sys => {
                for d in shader_cache_dirs() {
                    let r = super::junk::clean_dir_safe(&d);
                    sum.freed_bytes = sum.freed_bytes.saturating_add(r.freed_bytes);
                    sum.removed_files += r.removed_files;
                    sum.skipped_files += r.skipped_files;
                }
            }
            CleanCategory::CrashDumps if has_sys => {
                for d in crash_dump_dirs() {
                    let r = super::junk::clean_dir_safe(&d);
                    sum.freed_bytes = sum.freed_bytes.saturating_add(r.freed_bytes);
                    sum.removed_files += r.removed_files;
                    sum.skipped_files += r.skipped_files;
                }
            }
            CleanCategory::WinTemp if has_sys => {
                let r = super::junk::clean_dir_safe(Path::new(&win_temp));
                sum.freed_bytes = sum.freed_bytes.saturating_add(r.freed_bytes);
                sum.removed_files += r.removed_files;
                sum.skipped_files += r.skipped_files;
            }
            CleanCategory::WuCache if has_sys => {
                let r = super::junk::clean_dir_safe(Path::new(&wu_dir));
                sum.freed_bytes = sum.freed_bytes.saturating_add(r.freed_bytes);
                sum.removed_files += r.removed_files;
                sum.skipped_files += r.skipped_files;
            }
            CleanCategory::RecycleBin => {
                let flags = SHERB_NOCONFIRMATION | SHERB_NOPROGRESSUI | SHERB_NOSOUND;
                for &d in drives {
                    let (rb_bytes, rb_items) = recycle_bin_stats_for(&[d]);
                    if rb_items > 0 {
                        let root = HSTRING::from(format!("{}:\\", d.to_ascii_uppercase()));
                        let hr = unsafe { SHEmptyRecycleBinW(None, &root, flags) };
                        if hr.is_ok() {
                            sum.freed_bytes = sum.freed_bytes.saturating_add(rb_bytes);
                            sum.removed_files += rb_items as usize;
                        }
                    }
                }
            }
            _ => {}
        }
    }
    let (after_free, _) = drives_space(drives);
    sum.after_free_c = after_free;
    progress.store(100, Ordering::Relaxed);
    sum
}

#[allow(dead_code)]
pub fn clean_selected(selected: &[CleanCategory], progress: &AtomicUsize) -> CleanSummary {
    clean_selected_for(selected, &[system_drive()], progress)
}

/// Direct recursive file search across toggled drives (finds unindexed files too!).
pub fn search_files(
    query: &str,
    drives: &[char],
    ext: ExtFilter,
    sort: SortMode,
    cancel: &AtomicBool,
    scanned: &AtomicUsize,
) -> Vec<FileEntry> {
    let q = query.trim().to_ascii_lowercase();
    let mut results = Vec::new();
    let mut visited = 0usize;

    // Prioritise user folders (and C:\laragon if present) when C: is included.
    let mut roots: Vec<PathBuf> = Vec::new();
    for &d in drives {
        let up = d.to_ascii_uppercase();
        if up == 'C' {
            let laragon = PathBuf::from(r"C:\laragon");
            if laragon.is_dir() {
                roots.push(laragon);
            }
            if let Some(profile) = std::env::var_os("USERPROFILE") {
                let p = PathBuf::from(profile);
                for sub in ["Desktop", "Downloads", "Documents", "Pictures", "Videos", "Music"] {
                    let dir = p.join(sub);
                    if dir.is_dir() {
                        roots.push(dir);
                    }
                }
            }
        }
        roots.push(PathBuf::from(format!("{up}:\\")));
    }

    let mut stack = roots;
    stack.reverse();
    let mut seen_dirs = std::collections::HashSet::new();

    while let Some(dir) = stack.pop() {
        if cancel.load(Ordering::Relaxed) || visited >= MAX_SEARCH_WALK {
            break;
        }
        let dir_key = dir.to_string_lossy().to_ascii_lowercase();
        if !seen_dirs.insert(dir_key) {
            continue;
        }
        let Ok(rd) = std::fs::read_dir(&dir) else { continue };
        for entry in rd.flatten() {
            if cancel.load(Ordering::Relaxed) {
                break;
            }
            visited += 1;
            if visited % 512 == 0 {
                scanned.store(visited, Ordering::Relaxed);
            }
            if visited >= MAX_SEARCH_WALK {
                break;
            }
            let path = entry.path();
            let name = entry.file_name().to_string_lossy().to_string();
            let Ok(meta) = entry.metadata() else { continue };
            let is_dir = meta.is_dir();
            if is_dir && (should_skip_dir(&name) || matches!(name.to_ascii_lowercase().as_str(), "node_modules" | ".git" | "__pycache__")) {
                continue;
            }
            if is_dir {
                // Avoid re-entering C:\Windows unless user typed something very specific.
                let lower_path = path.to_string_lossy().to_ascii_lowercase();
                if lower_path != r"c:\windows" && !lower_path.starts_with(r"c:\program files") {
                    stack.push(path.clone());
                } else if !q.is_empty() {
                    stack.push(path.clone());
                }
            }
            let name_match = q.is_empty() || name.to_ascii_lowercase().contains(&q);
            let ext_match = if is_dir { ext == ExtFilter::All } else { ext.matches_path(&path) };
            if name_match && ext_match {
                let modified_secs = meta.modified().ok().and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map_or(0, |d| d.as_secs());
                let full = path.to_string_lossy().to_string();
                let parent = path.parent().map(|p| p.to_string_lossy().to_string()).unwrap_or_default();
                results.push(FileEntry {
                    name,
                    path: full,
                    dir: parent,
                    is_dir,
                    bytes: if is_dir { 0 } else { meta.len() },
                    modified_secs,
                });
                // Keep a bounded pool when browsing with empty query so memory stays tiny.
                if q.is_empty() && results.len() >= 1200 {
                    break;
                }
                if !q.is_empty() && results.len() >= 400 {
                    break;
                }
            }
        }
    }
    scanned.store(visited, Ordering::Relaxed);
    sort_entries(&mut results, sort);
    results.truncate(MAX_SEARCH_RESULTS);
    results
}

pub fn sort_entries(entries: &mut [FileEntry], sort: SortMode) {
    match sort {
        SortMode::Newest => entries.sort_by(|a, b| b.modified_secs.cmp(&a.modified_secs).then_with(|| b.bytes.cmp(&a.bytes))),
        SortMode::Largest => entries.sort_by(|a, b| b.bytes.cmp(&a.bytes).then_with(|| a.name.to_ascii_lowercase().cmp(&b.name.to_ascii_lowercase()))),
        SortMode::Name => entries.sort_by(|a, b| a.name.to_ascii_lowercase().cmp(&b.name.to_ascii_lowercase())),
    }
}

/// Scans top largest files across toggled drives.
pub fn largest_files(drives: &[char], cancel: &AtomicBool, scanned: &AtomicUsize) -> Vec<SizeEntry> {
    let mut heap: BinaryHeap<Reverse<(u64, String, String)>> = BinaryHeap::new();
    let mut visited = 0usize;
    let mut stack: Vec<PathBuf> = drives.iter().map(|d| PathBuf::from(format!("{}:\\", d.to_ascii_uppercase()))).collect();

    while let Some(dir) = stack.pop() {
        if cancel.load(Ordering::Relaxed) || visited >= MAX_ANALYZE_WALK {
            break;
        }
        let Ok(rd) = std::fs::read_dir(&dir) else { continue };
        for entry in rd.flatten() {
            visited += 1;
            if visited % 512 == 0 {
                scanned.store(visited, Ordering::Relaxed);
            }
            if cancel.load(Ordering::Relaxed) || visited >= MAX_ANALYZE_WALK {
                break;
            }
            let path = entry.path();
            let name = entry.file_name().to_string_lossy().to_string();
            let Ok(meta) = entry.metadata() else { continue };
            if meta.is_dir() {
                if !should_skip_dir(&name) {
                    stack.push(path);
                }
                continue;
            }
            let len = meta.len();
            if len < 5 * 1024 * 1024 {
                continue;
            }
            if heap.len() < TOP_ITEMS {
                let full = path.to_string_lossy().to_string();
                let dir_s = path.parent().map(|p| p.to_string_lossy().to_string()).unwrap_or_default();
                heap.push(Reverse((len, name, format!("{full}|{dir_s}"))));
            } else if let Some(Reverse((min_b, _, _))) = heap.peek()
                && len > *min_b
            {
                let full = path.to_string_lossy().to_string();
                let dir_s = path.parent().map(|p| p.to_string_lossy().to_string()).unwrap_or_default();
                heap.pop();
                heap.push(Reverse((len, name, format!("{full}|{dir_s}"))));
            }
        }
    }
    scanned.store(visited, Ordering::Relaxed);
    let mut out: Vec<SizeEntry> = heap
        .into_iter()
        .map(|Reverse((bytes, name, packed))| {
            let (full, dir_s) = packed.split_once('|').unwrap_or((&packed, ""));
            SizeEntry { name, detail: dir_s.to_string(), path: Some(full.to_string()), bytes, is_dir: false }
        })
        .collect();
    out.sort_by(|a, b| b.bytes.cmp(&a.bytes));
    out
}

/// Scans top-level folders (and user profile subfolders for C:) by recursive byte total.
pub fn largest_folders(drives: &[char], cancel: &AtomicBool, scanned: &AtomicUsize) -> Vec<SizeEntry> {
    let mut candidates: Vec<PathBuf> = Vec::new();
    for &d in drives {
        let up = d.to_ascii_uppercase();
        let root = PathBuf::from(format!("{up}:\\"));
        let Ok(rd) = std::fs::read_dir(&root) else { continue };
        for entry in rd.flatten() {
            let name = entry.file_name().to_string_lossy().to_string();
            if should_skip_dir(&name) {
                continue;
            }
            if let Ok(meta) = entry.metadata()
                && meta.is_dir()
            {
                candidates.push(entry.path());
            }
        }
        if up == 'C'
            && let Some(profile) = std::env::var_os("USERPROFILE")
        {
            let p = PathBuf::from(profile);
            if let Ok(rd) = std::fs::read_dir(&p) {
                for entry in rd.flatten() {
                    if let Ok(meta) = entry.metadata()
                        && meta.is_dir()
                    {
                        candidates.push(entry.path());
                    }
                }
            }
        }
    }

    let mut visited = 0usize;
    let mut out = Vec::new();
    for folder in candidates {
        if cancel.load(Ordering::Relaxed) {
            break;
        }
        let (bytes, count) = dir_stats_limited(&folder, 35_000);
        visited += count as usize;
        scanned.store(visited, Ordering::Relaxed);
        if bytes > 10 * 1024 * 1024 {
            let name = folder.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_else(|| folder.to_string_lossy().to_string());
            let path = folder.to_string_lossy().to_string();
            out.push(SizeEntry { name, detail: path.clone(), path: Some(path), bytes, is_dir: true });
        }
    }
    out.sort_by(|a, b| b.bytes.cmp(&a.bytes));
    out.truncate(TOP_ITEMS);
    out
}

/// Reads largest installed desktop apps via Windows Registry `Uninstall` keys (<50ms, zero admin).
pub fn largest_installed_apps() -> Vec<SizeEntry> {
    let mut seen = std::collections::HashSet::new();
    let mut out = Vec::new();
    let hives = [
        (HKEY_LOCAL_MACHINE, r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall", KEY_READ | KEY_WOW64_64KEY),
        (HKEY_LOCAL_MACHINE, r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall", KEY_READ | KEY_WOW64_32KEY),
        (HKEY_CURRENT_USER, r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall", KEY_READ),
    ];
    for (hive, sub, access) in hives {
        let mut hkey = HKEY::default();
        if unsafe { RegOpenKeyExW(hive, &HSTRING::from(sub), Some(0), access, &mut hkey) }.is_err() {
            continue;
        }
        let mut idx = 0u32;
        let mut buf = [0u16; 256];
        loop {
            let mut len = buf.len() as u32;
            if unsafe { RegEnumKeyExW(hkey, idx, Some(windows::core::PWSTR(buf.as_mut_ptr())), &mut len, None, None, None, None) }.is_err() {
                break;
            }
            idx += 1;
            let key_name = String::from_utf16_lossy(&buf[..len as usize]);
            let mut child = HKEY::default();
            if unsafe { RegOpenKeyExW(hkey, &HSTRING::from(&key_name), Some(0), access, &mut child) }.is_err() {
                continue;
            }
            let name = reg_string(child, "DisplayName").unwrap_or_default();
            let kb = reg_dword(child, "EstimatedSize").unwrap_or(0) as u64;
            let publisher = reg_string(child, "Publisher").unwrap_or_default();
            let loc = reg_string(child, "InstallLocation").filter(|s| !s.trim().is_empty());
            unsafe {
                let _ = RegCloseKey(child);
            }
            if !name.is_empty() && kb > 1024 && seen.insert(name.to_ascii_lowercase()) {
                out.push(SizeEntry {
                    name,
                    detail: if publisher.is_empty() { "Terpasang".into() } else { publisher },
                    path: loc,
                    bytes: kb.saturating_mul(1024),
                    is_dir: true,
                });
            }
        }
        unsafe {
            let _ = RegCloseKey(hkey);
        }
    }
    out.sort_by(|a, b| b.bytes.cmp(&a.bytes));
    out.truncate(TOP_ITEMS);
    out
}

fn reg_string(hkey: HKEY, val: &str) -> Option<String> {
    let mut ty = REG_VALUE_TYPE::default();
    let mut size = 0u32;
    let name = HSTRING::from(val);
    if unsafe { RegQueryValueExW(hkey, &name, None, Some(&mut ty), None, Some(&mut size)) }.is_err() || size == 0 {
        return None;
    }
    if ty != REG_SZ && ty != REG_EXPAND_SZ {
        return None;
    }
    let mut buf = vec![0u8; size as usize];
    if unsafe { RegQueryValueExW(hkey, &name, None, Some(&mut ty), Some(buf.as_mut_ptr()), Some(&mut size)) }.is_err() {
        return None;
    }
    let u16s: Vec<u16> = buf.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect();
    let end = u16s.iter().position(|c| *c == 0).unwrap_or(u16s.len());
    let s = String::from_utf16_lossy(&u16s[..end]).trim().to_string();
    (!s.is_empty()).then_some(s)
}

fn reg_dword(hkey: HKEY, val: &str) -> Option<u32> {
    let mut ty = REG_VALUE_TYPE::default();
    let mut data = 0u32;
    let mut size = size_of::<u32>() as u32;
    let name = HSTRING::from(val);
    let ok = unsafe { RegQueryValueExW(hkey, &name, None, Some(&mut ty), Some((&raw mut data).cast()), Some(&mut size)) };
    (ok.is_ok() && ty == REG_DWORD).then_some(data)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ext_filter_matches_expected_extensions() {
        assert!(ExtFilter::Doc.matches_path(Path::new("report.PDF")));
        assert!(ExtFilter::Img.matches_path(Path::new("cat.webp")));
        assert!(ExtFilter::Vid.matches_path(Path::new("demo.mp4")));
        assert!(ExtFilter::Code.matches_path(Path::new("main.rs")));
        assert!(!ExtFilter::Doc.matches_path(Path::new("song.mp3")));
        assert!(ExtFilter::All.matches_path(Path::new("anything")));
    }

    #[test]
    fn sort_entries_orders_by_size_and_name() {
        let mut list = vec![
            FileEntry { name: "b.txt".into(), path: "".into(), dir: "".into(), is_dir: false, bytes: 100, modified_secs: 1 },
            FileEntry { name: "a.txt".into(), path: "".into(), dir: "".into(), is_dir: false, bytes: 500, modified_secs: 2 },
        ];
        sort_entries(&mut list, SortMode::Largest);
        assert_eq!(list[0].name, "a.txt");
        sort_entries(&mut list, SortMode::Name);
        assert_eq!(list[0].name, "a.txt");
    }

    #[test]
    fn clean_categories_default_to_safe_user_caches_only() {
        assert!(CleanCategory::UserTemp.default_checked());
        assert!(CleanCategory::ThumbCache.default_checked());
        assert!(!CleanCategory::RecycleBin.default_checked());
        assert!(!CleanCategory::WinTemp.default_checked());
    }
}
