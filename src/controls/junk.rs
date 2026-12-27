//! Safe Windows temporary cache & Recycle Bin scanner (on-demand only, 0 background RAM).
//!
//! Safety guarantee:
//! - Scanning is strictly read-only across safe cache folders (`%TEMP%`, `Windows\Temp`,
//!   `SoftwareDistribution\Download`, and Recycle Bin via `SHQueryRecycleBinW`).
//! - Cleaning (`clean_user_temp`) ONLY removes unlocked files inside the current user's `%TEMP%`
//!   directory; in-use files are skipped silently and user folders are NEVER touched.

use std::path::{Path, PathBuf};

use windows::Win32::UI::Shell::{SHQUERYRBINFO, SHQueryRecycleBinW};
use windows::core::PCWSTR;

const MAX_SCAN_FILES: usize = 25_000;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct JunkReport {
    pub user_temp_bytes: u64,
    pub user_temp_files: usize,
    pub win_temp_bytes: u64,
    pub wu_cache_bytes: u64,
    pub recycle_bytes: u64,
    pub recycle_items: u64,
}

impl JunkReport {
    pub fn total_bytes(&self) -> u64 {
        self.user_temp_bytes
            .saturating_add(self.win_temp_bytes)
            .saturating_add(self.wu_cache_bytes)
            .saturating_add(self.recycle_bytes)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CleanResult {
    pub freed_bytes: u64,
    pub removed_files: usize,
    pub skipped_files: usize,
}

pub fn format_bytes(bytes: u64) -> String {
    const KB: f64 = 1024.0;
    const MB: f64 = KB * 1024.0;
    const GB: f64 = MB * 1024.0;
    let b = bytes as f64;
    if b >= GB {
        format!("{:.2} GB", b / GB)
    } else if b >= MB {
        format!("{:.0} MB", b / MB)
    } else {
        format!("{:.0} KB", (b / KB).max(0.0))
    }
}

fn dir_size(root: &Path, limit: usize) -> (u64, usize) {
    let mut bytes = 0u64;
    let mut count = 0usize;
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let Ok(rd) = std::fs::read_dir(&dir) else { continue };
        for entry in rd.flatten() {
            if count >= limit {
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

fn recycle_bin_stats() -> (u64, u64) {
    let mut info = SHQUERYRBINFO {
        cbSize: size_of::<SHQUERYRBINFO>() as u32,
        ..Default::default()
    };
    let hr = unsafe { SHQueryRecycleBinW(PCWSTR::null(), &mut info) };
    if hr.is_ok() {
        (info.i64Size.max(0) as u64, info.i64NumItems.max(0) as u64)
    } else {
        (0, 0)
    }
}

/// Scans safe reclaimable Windows temp caches & Recycle Bin (strictly read-only).
pub fn scan() -> JunkReport {
    let user_temp = std::env::temp_dir();
    let (user_temp_bytes, user_temp_files) = dir_size(&user_temp, MAX_SCAN_FILES);
    let (win_temp_bytes, _) = dir_size(Path::new(r"C:\Windows\Temp"), MAX_SCAN_FILES / 2);
    let (wu_cache_bytes, _) = dir_size(Path::new(r"C:\Windows\SoftwareDistribution\Download"), MAX_SCAN_FILES / 2);
    let (recycle_bytes, recycle_items) = recycle_bin_stats();
    JunkReport {
        user_temp_bytes,
        user_temp_files,
        win_temp_bytes,
        wu_cache_bytes,
        recycle_bytes,
        recycle_items,
    }
}

/// Deletes unlocked files inside `root` only (skips locked/in-use files safely).
pub fn clean_dir_safe(root: &Path) -> CleanResult {
    let mut res = CleanResult::default();
    let mut dirs_to_prune: Vec<PathBuf> = Vec::new();
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let Ok(rd) = std::fs::read_dir(&dir) else { continue };
        for entry in rd.flatten() {
            let path = entry.path();
            let Ok(meta) = entry.metadata() else { continue };
            if meta.is_dir() {
                stack.push(path.clone());
                dirs_to_prune.push(path);
            } else if meta.is_file() {
                let len = meta.len();
                match std::fs::remove_file(&path) {
                    Ok(()) => {
                        res.freed_bytes = res.freed_bytes.saturating_add(len);
                        res.removed_files += 1;
                    }
                    Err(_) => res.skipped_files += 1,
                }
            }
        }
    }
    for d in dirs_to_prune.into_iter().rev() {
        let _ = std::fs::remove_dir(&d);
    }
    res
}

/// Cleans ONLY the current user's `%TEMP%` directory safely.
pub fn clean_user_temp() -> CleanResult {
    clean_dir_safe(&std::env::temp_dir())
}

pub fn format_report(r: &JunkReport) -> String {
    let mut lines = vec![format!("Sampah aman terdeteksi (~{}):", format_bytes(r.total_bytes()))];
    lines.push(format!("• %TEMP% pengguna: {} ({} file)", format_bytes(r.user_temp_bytes), r.user_temp_files));
    if r.win_temp_bytes > 0 {
        lines.push(format!("• Windows Temp: {}", format_bytes(r.win_temp_bytes)));
    }
    if r.wu_cache_bytes > 0 {
        lines.push(format!("• Cache Update: {}", format_bytes(r.wu_cache_bytes)));
    }
    lines.push(format!("• Recycle Bin: {} ({} item)", format_bytes(r.recycle_bytes), r.recycle_items));
    lines.push("Ketik \"bersihkan temp\" untuk hapus %TEMP% aman.".into());
    lines.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_byte_sizes_cleanly() {
        assert_eq!(format_bytes(1024), "1 KB");
        assert_eq!(format_bytes(15 * 1024 * 1024), "15 MB");
        assert_eq!(format_bytes(2 * 1024 * 1024 * 1024), "2.00 GB");
    }

    #[test]
    fn cleans_only_files_inside_target_temp_dir() {
        let dir = std::env::temp_dir().join(format!("finotch_junk_test_{}", std::process::id()));
        let _ = std::fs::create_dir_all(dir.join("sub"));
        std::fs::write(dir.join("a.tmp"), vec![0u8; 4096]).unwrap();
        std::fs::write(dir.join("sub").join("b.tmp"), vec![0u8; 2048]).unwrap();
        let res = clean_dir_safe(&dir);
        assert_eq!(res.removed_files, 2);
        assert_eq!(res.freed_bytes, 6144);
        assert_eq!(res.skipped_files, 0);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn formats_junk_report_summary() {
        let s = format_report(&JunkReport {
            user_temp_bytes: 500 * 1024 * 1024,
            user_temp_files: 42,
            win_temp_bytes: 100 * 1024 * 1024,
            wu_cache_bytes: 0,
            recycle_bytes: 256 * 1024 * 1024,
            recycle_items: 5,
        });
        assert!(s.contains("856 MB"));
        assert!(s.contains("42 file"));
        assert!(s.contains("bersihkan temp"));
    }
}
