//! The "File & Disk" page in FiNotch Settings:
//! - **Explorer**: full recursive file search across toggled drives (all ON by default, NO "All" button),
//!   extension filter chips, sort chips, and inline Open / Show in Explorer / Copy Path actions.
//! - **Cleaner**: Before/After disk space bar, animated scan/clean sweep, interactive category checkboxes
//!   (user chooses what to delete; safe defaults), and live freed summary.
//! - **Analyzer**: Drive space + Battery/SSD health strip, Largest Folders / Largest Files / Largest Apps
//!   with TreeMap-style proportional bars and Show in Explorer actions.

use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Instant;

use super::widgets::{INSET, Look, Pointer, R_CONTROL, WHITE, faint, ink, lit};
use crate::clipboard::watch::{Payload, write as clip_write};
use crate::config::Rgba;
use crate::controls::analyzer::{
    self, CleanCatInfo, CleanCategory, CleanSummary, ExtFilter, FileEntry, SizeEntry, SortMode,
    format_bytes,
};
use crate::layout::RectF;
use crate::search::index::available_drives;
use crate::search::shell::show_in_folder;
use crate::ui::painter::{Align, Painter, TextStyle};

const GREEN: Rgba = Rgba(0x22, 0xC5, 0x5E, 0xFF);
const AMBER: Rgba = Rgba(0xF5, 0x9E, 0x0B, 0xFF);
const RED: Rgba = Rgba(0xEF, 0x44, 0x44, 0xFF);

/// Picks dark ink on light accents (e.g. white Mono/Glass theme) and white on dark accents.
fn contrast_on(bg: Rgba) -> Rgba {
    let lum = 0.299 * bg.0 as f32 + 0.587 * bg.1 as f32 + 0.114 * bg.2 as f32;
    if lum > 155.0 {
        Rgba(0x0E, 0x11, 0x17, 0xFF)
    } else {
        WHITE
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SubTab {
    Explorer,
    Cleaner,
    Analyzer,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AnalyzeMode {
    Folders,
    Files,
    Apps,
}

#[derive(Clone, Debug)]
pub enum FilesHit {
    SubTab(SubTab),
    FocusSearch,
    RunSearch,
    CancelSearch,
    ToggleDrive(char),
    Ext(ExtFilter),
    Sort(SortMode),
    OpenPath(String),
    ShowFolder(String),
    CopyPath(String),
    ScanJunk,
    ToggleCat(CleanCategory),
    SelectAllCats(bool),
    CleanSelected,
    AnalyzeMode(AnalyzeMode),
    RunAnalyze,
    CancelAnalyze,
}

struct Shared {
    searching: bool,
    search_results: Vec<FileEntry>,
    search_done: bool,
    scanning_junk: bool,
    junk_cats: Vec<CleanCatInfo>,
    cleaning: bool,
    clean_summary: Option<CleanSummary>,
    analyzing: bool,
    analyze_mode_done: Option<AnalyzeMode>,
    analyze_results: Vec<SizeEntry>,
    status: Option<String>,
}

impl Default for Shared {
    fn default() -> Self {
        Self {
            searching: false,
            search_results: Vec::new(),
            search_done: false,
            scanning_junk: false,
            junk_cats: Vec::new(),
            cleaning: false,
            clean_summary: None,
            analyzing: false,
            analyze_mode_done: None,
            analyze_results: Vec::new(),
            status: None,
        }
    }
}

pub struct FilesState {
    pub tab: SubTab,
    pub query: String,
    pub search_focused: bool,
    pub drives: Vec<char>,
    pub active_drives: Vec<char>,
    pub ext: ExtFilter,
    pub sort: SortMode,
    pub checked_cats: Vec<CleanCategory>,
    pub analyze_mode: AnalyzeMode,
    pub anim_start: Instant,
    search_cancel: Arc<AtomicBool>,
    search_scanned: Arc<AtomicUsize>,
    analyze_cancel: Arc<AtomicBool>,
    analyze_scanned: Arc<AtomicUsize>,
    clean_progress: Arc<AtomicUsize>,
    shared: Arc<Mutex<Shared>>,
    junk_auto_started: bool,
    apps_auto_started: bool,
    /// Lazy-cached rounded image thumbnails for Explorer search results (capped at 36).
    thumbs: std::cell::RefCell<std::collections::HashMap<String, Option<windows::Win32::Graphics::Direct2D::ID2D1Bitmap1>>>,
}

impl Default for FilesState {
    fn default() -> Self {
        let drives = available_drives();
        let active_drives = drives.clone();
        let checked_cats = CleanCategory::ALL
            .into_iter()
            .filter(|c| c.default_checked())
            .collect();
        Self {
            tab: SubTab::Explorer,
            query: String::new(),
            search_focused: false,
            drives,
            active_drives,
            ext: ExtFilter::All,
            sort: SortMode::Newest,
            checked_cats,
            analyze_mode: AnalyzeMode::Folders,
            anim_start: Instant::now(),
            search_cancel: Arc::new(AtomicBool::new(false)),
            search_scanned: Arc::new(AtomicUsize::new(0)),
            analyze_cancel: Arc::new(AtomicBool::new(false)),
            analyze_scanned: Arc::new(AtomicUsize::new(0)),
            clean_progress: Arc::new(AtomicUsize::new(0)),
            shared: Arc::new(Mutex::new(Shared::default())),
            junk_auto_started: false,
            apps_auto_started: false,
            thumbs: std::cell::RefCell::new(std::collections::HashMap::new()),
        }
    }
}

impl FilesState {
    pub fn is_busy(&self) -> bool {
        self.shared
            .lock()
            .map(|g| g.searching || g.scanning_junk || g.cleaning || g.analyzing)
            .unwrap_or(false)
    }

    pub fn ensure_tab_loaded(&mut self) {
        if self.drives.is_empty() {
            self.drives = available_drives();
            self.active_drives = self.drives.clone();
        }
        if self.tab == SubTab::Cleaner && !self.junk_auto_started {
            self.junk_auto_started = true;
            self.start_scan_junk();
        }
        if self.tab == SubTab::Analyzer && self.analyze_mode == AnalyzeMode::Apps && !self.apps_auto_started {
            self.apps_auto_started = true;
            self.start_analyze();
        }
    }

    pub fn on_char(&mut self, ch: char) -> bool {
        if !self.search_focused || self.tab != SubTab::Explorer {
            return false;
        }
        match ch {
            '\r' | '\n' => {
                self.start_search();
                true
            }
            '\u{8}' => {
                self.query.pop();
                true
            }
            '\u{1b}' => {
                self.search_focused = false;
                true
            }
            c if !c.is_control() => {
                if self.query.chars().count() < 120 {
                    self.query.push(c);
                }
                true
            }
            _ => false,
        }
    }

    pub fn handle(&mut self, hit: FilesHit, hwnd: windows::Win32::Foundation::HWND) -> bool {
        match hit {
            FilesHit::SubTab(t) => {
                self.tab = t;
                if t != SubTab::Explorer {
                    self.search_focused = false;
                }
                self.ensure_tab_loaded();
                true
            }
            FilesHit::FocusSearch => {
                self.search_focused = true;
                false
            }
            FilesHit::RunSearch => {
                self.start_search();
                true
            }
            FilesHit::CancelSearch => {
                self.search_cancel.store(true, Ordering::Relaxed);
                false
            }
            FilesHit::ToggleDrive(d) => {
                if let Some(pos) = self.active_drives.iter().position(|x| *x == d) {
                    if self.active_drives.len() > 1 {
                        self.active_drives.remove(pos);
                    }
                } else {
                    self.active_drives.push(d);
                    self.active_drives.sort_unstable();
                }
                if self.tab == SubTab::Cleaner {
                    self.start_scan_junk();
                    return true;
                }
                false
            }
            FilesHit::Ext(e) => {
                self.ext = e;
                let had_results = self.shared.lock().map(|g| g.search_done).unwrap_or(false);
                if had_results {
                    self.start_search();
                    return true;
                }
                false
            }
            FilesHit::Sort(s) => {
                self.sort = s;
                if let Ok(mut g) = self.shared.lock() {
                    analyzer::sort_entries(&mut g.search_results, s);
                }
                false
            }
            FilesHit::OpenPath(path) => {
                unsafe {
                    windows::Win32::UI::Shell::ShellExecuteW(
                        None,
                        windows::core::w!("open"),
                        &windows::core::HSTRING::from(path),
                        None,
                        None,
                        windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL,
                    );
                }
                false
            }
            FilesHit::ShowFolder(path) => {
                show_in_folder(&path);
                false
            }
            FilesHit::CopyPath(path) => {
                let _ = clip_write(hwnd, Payload::Text(&path));
                if let Ok(mut g) = self.shared.lock() {
                    g.status = Some(format!("● Path disalin: {path}"));
                }
                false
            }
            FilesHit::ScanJunk => {
                self.junk_auto_started = true;
                self.start_scan_junk();
                true
            }
            FilesHit::ToggleCat(cat) => {
                if let Some(pos) = self.checked_cats.iter().position(|c| *c == cat) {
                    self.checked_cats.remove(pos);
                } else {
                    self.checked_cats.push(cat);
                }
                false
            }
            FilesHit::SelectAllCats(all) => {
                self.checked_cats = if all {
                    CleanCategory::ALL.to_vec()
                } else {
                    Vec::new()
                };
                false
            }
            FilesHit::CleanSelected => {
                self.start_clean();
                true
            }
            FilesHit::AnalyzeMode(m) => {
                self.analyze_mode = m;
                if m == AnalyzeMode::Apps {
                    self.apps_auto_started = true;
                    self.start_analyze();
                    return true;
                }
                false
            }
            FilesHit::RunAnalyze => {
                self.start_analyze();
                true
            }
            FilesHit::CancelAnalyze => {
                self.analyze_cancel.store(true, Ordering::Relaxed);
                false
            }
        }
    }

    pub fn start_search(&mut self) {
        self.search_cancel.store(true, Ordering::Relaxed);
        let cancel = Arc::new(AtomicBool::new(false));
        self.search_cancel = cancel.clone();
        self.search_scanned.store(0, Ordering::Relaxed);
        let scanned = self.search_scanned.clone();
        let query = self.query.clone();
        let drives = self.active_drives.clone();
        let ext = self.ext;
        let sort = self.sort;
        let shared = self.shared.clone();
        if let Ok(mut g) = shared.lock() {
            g.searching = true;
            g.status = None;
        }
        let _ = std::thread::Builder::new().name("finotch-file-search".into()).spawn(move || {
            let found = analyzer::search_files(&query, &drives, ext, sort, &cancel, &scanned);
            if let Ok(mut g) = shared.lock() {
                // Only commit if not cancelled by a newer search.
                if !cancel.load(Ordering::Relaxed) {
                    g.search_results = found;
                    g.search_done = true;
                }
                g.searching = false;
            }
        });
    }

    pub fn start_scan_junk(&mut self) {
        if let Ok(mut g) = self.shared.lock() {
            if g.scanning_junk || g.cleaning {
                return;
            }
            g.scanning_junk = true;
            g.clean_summary = None;
            g.status = None;
        }
        let drives = self.active_drives.clone();
        let shared = self.shared.clone();
        let _ = std::thread::Builder::new().name("finotch-junk-detail".into()).spawn(move || {
            let cats = analyzer::scan_categories_for(&drives);
            if let Ok(mut g) = shared.lock() {
                g.junk_cats = cats;
                g.scanning_junk = false;
            }
        });
    }

    pub fn start_clean(&mut self) {
        if self.checked_cats.is_empty() {
            return;
        }
        let selected = self.checked_cats.clone();
        self.clean_progress.store(5, Ordering::Relaxed);
        let progress = self.clean_progress.clone();
        let shared = self.shared.clone();
        if let Ok(mut g) = shared.lock() {
            if g.cleaning || g.scanning_junk {
                return;
            }
            g.cleaning = true;
            g.clean_summary = None;
        }
        let drives = self.active_drives.clone();
        let _ = std::thread::Builder::new().name("finotch-clean-detail".into()).spawn(move || {
            let sum = analyzer::clean_selected_for(&selected, &drives, &progress);
            let cats = analyzer::scan_categories_for(&drives);
            if let Ok(mut g) = shared.lock() {
                g.clean_summary = Some(sum);
                g.junk_cats = cats;
                g.cleaning = false;
            }
        });
    }

    pub fn start_analyze(&mut self) {
        self.analyze_cancel.store(true, Ordering::Relaxed);
        let cancel = Arc::new(AtomicBool::new(false));
        self.analyze_cancel = cancel.clone();
        self.analyze_scanned.store(0, Ordering::Relaxed);
        let scanned = self.analyze_scanned.clone();
        let mode = self.analyze_mode;
        let drives = self.active_drives.clone();
        let shared = self.shared.clone();
        if let Ok(mut g) = shared.lock() {
            g.analyzing = true;
            g.status = None;
        }
        let _ = std::thread::Builder::new().name("finotch-disk-analyze".into()).spawn(move || {
            let items = match mode {
                AnalyzeMode::Folders => analyzer::largest_folders(&drives, &cancel, &scanned),
                AnalyzeMode::Files => analyzer::largest_files(&drives, &cancel, &scanned),
                AnalyzeMode::Apps => analyzer::largest_installed_apps(),
            };
            if let Ok(mut g) = shared.lock() {
                if !cancel.load(Ordering::Relaxed) {
                    g.analyze_results = items;
                    g.analyze_mode_done = Some(mode);
                }
                g.analyzing = false;
            }
        });
    }

    pub fn height(&self) -> f32 {
        let g = self.shared.lock().ok();
        match self.tab {
            SubTab::Explorer => {
                let n = g.as_ref().map_or(0, |s| s.search_results.len()).min(80);
                let rows_h = if n == 0 { 96.0 } else { n as f32 * 44.0 };
                220.0 + rows_h
            }
            SubTab::Cleaner => 798.0,
            SubTab::Analyzer => {
                let n = g.as_ref().map_or(0, |s| s.analyze_results.len()).min(30);
                let rows_h = if n == 0 { 96.0 } else { n as f32 * 42.0 };
                340.0 + rows_h
            }
        }
    }

    pub fn draw(
        &self,
        p: &mut Painter,
        dev: Option<&crate::render::device::RenderDevice>,
        ptr: &Pointer,
        r: RectF,
        hits: &mut Vec<(RectF, FilesHit)>,
    ) {
        let accent = p.theme.accent;
        let full_w = r.w - 2.0 * INSET;
        let mut y = r.y + 56.0;

        // Top 3 sub-tab switcher pills
        let tabs = [
            (SubTab::Explorer, "Explorer & Cari"),
            (SubTab::Cleaner, "Bersihkan Disk"),
            (SubTab::Analyzer, "Analisis Ukuran"),
        ];
        let tab_bar = RectF { x: r.x + INSET, y, w: full_w, h: 32.0 };
        p.round_rect(tab_bar, 10.0, faint(0x10));
        let tw = full_w / 3.0;
        let tab_st = TextStyle { size: 12.0, weight: 600, align: Align::Center, ..TextStyle::default() };
        for (i, (t, lbl)) in tabs.into_iter().enumerate() {
            let tr_r = RectF { x: tab_bar.x + i as f32 * tw + 2.0, y: tab_bar.y + 2.0, w: tw - 4.0, h: 28.0 };
            let on = self.tab == t;
            if on {
                p.round_rect(tr_r, 8.0, Rgba(accent.0, accent.1, accent.2, 0x34));
                p.round_rect_stroke(tr_r, 8.0, 1.0, Rgba(accent.0, accent.1, accent.2, 0x7A));
            } else if ptr.look(tr_r) != Look::Idle {
                p.round_rect(tr_r, 8.0, lit(0x10, ptr.look(tr_r)));
            }
            p.text(lbl, tr_r, &TextStyle { color: if on { accent } else { ink() }, ..tab_st });
            hits.push((tr_r, FilesHit::SubTab(t)));
        }
        y += 44.0;

        let Ok(snap) = self.shared.lock() else { return };
        let phase = (self.anim_start.elapsed().as_secs_f32() * 1.4).fract();

        match self.tab {
            SubTab::Explorer => self.draw_explorer(p, dev, ptr, r.x + INSET, y, full_w, phase, &snap, hits),
            SubTab::Cleaner => self.draw_cleaner(p, ptr, r.x + INSET, y, full_w, phase, &snap, hits),
            SubTab::Analyzer => self.draw_analyzer(p, ptr, r.x + INSET, y, full_w, phase, &snap, hits),
        }
    }

    fn draw_drive_toggles(
        &self,
        p: &mut Painter,
        ptr: &Pointer,
        mut x: f32,
        y: f32,
        hits: &mut Vec<(RectF, FilesHit)>,
    ) -> f32 {
        let accent = p.theme.accent;
        let st = TextStyle { size: 11.5, weight: 700, align: Align::Center, ..TextStyle::default() };
        for &d in self.drives.iter().take(6) {
            let on = self.active_drives.contains(&d);
            let dr = RectF { x, y, w: 36.0, h: 28.0 };
            let bg = if on {
                Rgba(accent.0, accent.1, accent.2, 0x30)
            } else {
                lit(0x0E, ptr.look(dr))
            };
            p.round_rect(dr, 8.0, bg);
            if on {
                p.round_rect_stroke(dr, 8.0, 1.0, Rgba(accent.0, accent.1, accent.2, 0x80));
            }
            p.text(&format!("{d}:"), dr, &TextStyle { color: if on { accent } else { faint(0x88) }, ..st });
            hits.push((dr, FilesHit::ToggleDrive(d)));
            x += 41.0;
        }
        x
    }

    fn draw_sweep(&self, p: &mut Painter, x: f32, y: f32, w: f32, phase: f32) {
        let track = RectF { x, y, w, h: 3.0 };
        p.round_rect(track, 1.5, faint(0x16));
        let bar_w = w * 0.28;
        let bx = x + (w - bar_w) * (0.5 - 0.5 * (phase * std::f32::consts::TAU).cos());
        p.round_rect(RectF { x: bx, y, w: bar_w, h: 3.0 }, 1.5, p.theme.accent);
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_explorer(
        &self,
        p: &mut Painter,
        dev: Option<&crate::render::device::RenderDevice>,
        ptr: &Pointer,
        x: f32,
        mut y: f32,
        w: f32,
        phase: f32,
        snap: &Shared,
        hits: &mut Vec<(RectF, FilesHit)>,
    ) {
        let accent = p.theme.accent;
        // Row 1: Search input + drive toggles (all ON by default!) + Cari/Batal button
        let drive_count = self.drives.len().min(6);
        let drives_w = drive_count as f32 * 41.0;
        let btn_w = 72.0;
        let field_w = (w - drives_w - btn_w - 14.0).max(160.0);
        let field = RectF { x, y, w: field_w, h: 32.0 };
        p.round_rect(field, R_CONTROL, faint(if self.search_focused { 0x1E } else { 0x12 }));
        if self.search_focused {
            p.round_rect_stroke(field, R_CONTROL, 1.2, accent);
        }
        p.icon('\u{E721}', RectF { x: field.x + 8.0, y: field.y, w: 22.0, h: field.h }, 13.0, faint(0x9A));
        let text_val = if self.query.is_empty() {
            "Cari nama file / folder (kosongkan untuk filter ekstensi)…"
        } else {
            &self.query
        };
        let shown_text = if self.search_focused && !self.query.is_empty() {
            format!("{}|", self.query)
        } else {
            text_val.to_string()
        };
        p.text(
            &shown_text,
            RectF { x: field.x + 32.0, y: field.y, w: field.w - 40.0, h: field.h },
            &TextStyle { size: 12.0, color: if self.query.is_empty() { faint(0x78) } else { ink() }, ellipsis: true, ..TextStyle::default() },
        );
        hits.push((field, FilesHit::FocusSearch));

        let dx = self.draw_drive_toggles(p, ptr, field.x + field.w + 8.0, y + 2.0, hits);
        let btn = RectF { x: dx + 4.0, y, w: btn_w, h: 32.0 };
        if snap.searching {
            p.round_rect(btn, 8.0, Rgba(RED.0, RED.1, RED.2, 0x26));
            p.round_rect_stroke(btn, 8.0, 1.0, Rgba(RED.0, RED.1, RED.2, 0x60));
            p.text("Batal", btn, &TextStyle { size: 12.0, weight: 600, align: Align::Center, color: RED, ..TextStyle::default() });
            hits.push((btn, FilesHit::CancelSearch));
        } else {
            p.round_rect(btn, 8.0, accent);
            p.text("Cari", btn, &TextStyle { size: 12.0, weight: 700, align: Align::Center, color: contrast_on(accent), ..TextStyle::default() });
            hits.push((btn, FilesHit::RunSearch));
        }
        y += 40.0;

        // Row 2: Extension filter pills + Sort pills (theme-matched accent, zero hard-coded blue!)
        let mut cx = x;
        let chip_st = TextStyle { size: 11.0, weight: 600, align: Align::Center, ..TextStyle::default() };
        for ext in ExtFilter::ALL {
            let cw = p.text_width(ext.label(), &chip_st).ceil() + 18.0;
            let cr = RectF { x: cx, y, w: cw, h: 24.0 };
            let on = self.ext == ext;
            p.round_rect(cr, 7.0, if on { accent } else { lit(0x0E, ptr.look(cr)) });
            p.text(ext.label(), cr, &TextStyle { color: if on { contrast_on(accent) } else { faint(0xC0) }, ..chip_st });
            hits.push((cr, FilesHit::Ext(ext)));
            cx += cw + 5.0;
        }
        // Right-aligned sort pills
        let mut sx = x + w;
        for sort in [SortMode::Name, SortMode::Largest, SortMode::Newest] {
            let sw = p.text_width(sort.label(), &chip_st).ceil() + 16.0;
            sx -= sw;
            if sx > cx + 8.0 {
                let sr = RectF { x: sx, y, w: sw, h: 24.0 };
                let on = self.sort == sort;
                p.round_rect(sr, 7.0, if on { Rgba(accent.0, accent.1, accent.2, 0x26) } else { lit(0x0E, ptr.look(sr)) });
                if on {
                    p.round_rect_stroke(sr, 7.0, 1.0, Rgba(accent.0, accent.1, accent.2, 0x62));
                }
                p.text(sort.label(), sr, &TextStyle { color: if on { ink() } else { faint(0xA8) }, ..chip_st });
                hits.push((sr, FilesHit::Sort(sort)));
                sx -= 4.0;
            }
        }
        y += 32.0;

        if snap.searching {
            self.draw_sweep(p, x, y, w, phase);
            y += 10.0;
            let n = self.search_scanned.load(Ordering::Relaxed);
            p.text(
                &format!("Memindai {} item di {} drive…", n, self.active_drives.len()),
                RectF { x, y, w, h: 18.0 },
                &TextStyle { size: 11.5, color: accent, ..TextStyle::default() },
            );
            y += 24.0;
        } else {
            let msg = if let Some(st) = &snap.status {
                st.clone()
            } else if snap.search_done {
                format!("{} hasil ditemukan · {} item dipindai (klik Folder untuk tampilkan di File Explorer)", snap.search_results.len(), self.search_scanned.load(Ordering::Relaxed))
            } else {
                "Klik drive untuk menonaktifkan/mengaktifkan pencarian, pilih filter ekstensi, lalu tekan Cari.".into()
            };
            p.text(
                &msg,
                RectF { x, y, w, h: 18.0 },
                &TextStyle { size: 11.0, color: if msg.starts_with('●') { GREEN } else { faint(0x98) }, ellipsis: true, ..TextStyle::default() },
            );
            y += 24.0;
        }

        // Results list
        if snap.search_results.is_empty() {
            let box_r = RectF { x, y: y + 4.0, w, h: 72.0 };
            p.round_rect(box_r, 10.0, faint(0x0A));
            let empty_lbl = if snap.searching {
                "Sedang mencari file…"
            } else if snap.search_done {
                "Tidak ada file yang cocok. Coba ubah kata kunci, ekstensi, atau aktifkan drive lain."
            } else {
                "Siap mencari semua file di drive aktif (termasuk file yang tidak diindeks Windows)."
            };
            p.text(empty_lbl, box_r, &TextStyle { size: 12.0, align: Align::Center, color: faint(0x90), ..TextStyle::default() });
            return;
        }

        let btn_st = TextStyle { size: 10.5, weight: 600, align: Align::Center, ..TextStyle::default() };
        for e in snap.search_results.iter().take(80) {
            let row = RectF { x, y, w, h: 40.0 };
            p.round_rect(row, 8.0, lit(0x0E, ptr.look(row)));
            // Real image thumbnail preview (lazy-decoded) OR extension-matched icon badge!
            let icon_box = RectF { x: row.x + 8.0, y: row.y + 5.0, w: 30.0, h: 30.0 };
            let ext_low = std::path::Path::new(&e.path).extension().and_then(|s| s.to_str()).map(|s| s.to_ascii_lowercase()).unwrap_or_default();
            let is_img = !e.is_dir && matches!(ext_low.as_str(), "png" | "jpg" | "jpeg" | "webp" | "bmp" | "gif");
            let mut drew_thumb = false;
            if is_img {
                if let Some(dev) = dev {
                    if let Ok(mut cache) = self.thumbs.try_borrow_mut() {
                        if !cache.contains_key(&e.path) && cache.len() < 36 {
                            let bmp = std::fs::read(&e.path).ok().and_then(|b| crate::render::image::decode_art(dev, &b, 96).ok()).map(|a| a.bitmap);
                            cache.insert(e.path.clone(), bmp);
                        }
                        if let Some(Some(bmp)) = cache.get(&e.path) {
                            p.image(bmp, icon_box, 6.0);
                            drew_thumb = true;
                        }
                    }
                }
            }
            if !drew_thumb {
                let (glyph, ic) = ext_icon_style(e.is_dir, &ext_low, accent);
                p.round_rect(icon_box, 7.0, Rgba(ic.0, ic.1, ic.2, 0x20));
                p.icon(glyph, icon_box, 14.0, ic);
            }

            // Action buttons on right (theme-matched, crisp contrast!)
            let copy_r = RectF { x: row.x + row.w - 48.0, y: row.y + 9.0, w: 42.0, h: 22.0 };
            let fold_r = RectF { x: copy_r.x - 54.0, y: row.y + 9.0, w: 49.0, h: 22.0 };
            let open_r = RectF { x: fold_r.x - 48.0, y: row.y + 9.0, w: 43.0, h: 22.0 };

            p.round_rect(open_r, 6.0, lit(0x18, ptr.look(open_r)));
            p.text("Buka", open_r, &TextStyle { color: ink(), ..btn_st });
            hits.push((open_r, FilesHit::OpenPath(e.path.clone())));

            p.round_rect(fold_r, 6.0, if ptr.look(fold_r) != Look::Idle { Rgba(accent.0, accent.1, accent.2, 0x36) } else { Rgba(accent.0, accent.1, accent.2, 0x20) });
            p.text("Folder", fold_r, &TextStyle { color: ink(), ..btn_st });
            hits.push((fold_r, FilesHit::ShowFolder(e.path.clone())));

            p.round_rect(copy_r, 6.0, lit(0x16, ptr.look(copy_r)));
            p.text("Salin", copy_r, &TextStyle { color: faint(0xC0), ..btn_st });
            hits.push((copy_r, FilesHit::CopyPath(e.path.clone())));

            let sz_str = if e.is_dir { "Folder".into() } else { format_bytes(e.bytes) };
            let sz_r = RectF { x: open_r.x - 74.0, y: row.y, w: 66.0, h: row.h };
            p.text(&sz_str, sz_r, &TextStyle { size: 10.5, mono: true, align: Align::Right, color: faint(0xB8), ..TextStyle::default() });

            let text_w = (sz_r.x - (row.x + 46.0) - 8.0).max(80.0);
            p.text(&e.name, RectF { x: row.x + 46.0, y: row.y + 5.0, w: text_w, h: 16.0 }, &TextStyle { size: 12.0, weight: 600, color: ink(), ellipsis: true, ..TextStyle::default() });
            p.text(&e.dir, RectF { x: row.x + 46.0, y: row.y + 21.0, w: text_w, h: 14.0 }, &TextStyle { size: 10.0, color: faint(0x88), ellipsis: true, ..TextStyle::default() });
            y += 45.0;
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_cleaner(
        &self,
        p: &mut Painter,
        ptr: &Pointer,
        x: f32,
        mut y: f32,
        w: f32,
        phase: f32,
        snap: &Shared,
        hits: &mut Vec<(RectF, FilesHit)>,
    ) {
        let accent = p.theme.accent;
        // Dynamic drive-aware summary card (shows ALL detected mounted drives as toggle pills!)
        let active_drives = if self.active_drives.is_empty() { vec![analyzer::system_drive()] } else { self.active_drives.clone() };
        let (now_free, total_bytes) = analyzer::drives_space(&active_drives);
        let drives_lbl = active_drives.iter().map(|d| format!("{d}:")).collect::<Vec<_>>().join(" · ");
        let sys_drv = analyzer::system_drive();
        let has_sys = active_drives.iter().any(|d| d.to_ascii_uppercase() == sys_drv);

        let summary_box = RectF { x, y, w, h: 98.0 };
        p.round_rect(summary_box, 12.0, faint(0x10));
        p.round_rect_stroke(summary_box, 12.0, 1.0, faint(0x18));

        // Top row: Dynamic title + drive count + space ratio
        let title_lbl = format!("Drive {drives_lbl} · Status Ruang Sebelum & Sesudah");
        p.text(&title_lbl, RectF { x: x + 14.0, y: y + 10.0, w: w - 210.0, h: 18.0 }, &TextStyle { size: 12.0, weight: 600, color: ink(), ellipsis: true, ..TextStyle::default() });
        let free_lbl = format!("{} bebas / {}", format_bytes(now_free), format_bytes(total_bytes));
        p.text(&free_lbl, RectF { x: x + w - 204.0, y: y + 10.0, w: 190.0, h: 18.0 }, &TextStyle { size: 11.5, mono: true, align: Align::Right, color: ink(), ..TextStyle::default() });

        // Second row: Interactive detected-drive toggle pills (click any drive to include/exclude!)
        p.text("Target Drive:", RectF { x: x + 14.0, y: y + 36.0, w: 86.0, h: 20.0 }, &TextStyle { size: 10.8, weight: 600, color: faint(0xA8), ..TextStyle::default() });
        self.draw_drive_toggles(p, ptr, x + 98.0, y + 32.0, hits);
        let scope_note = if has_sys {
            format!("Cache OS di {sys_drv}: · Recycle Bin mengikuti drive terpilih")
        } else {
            format!("Hanya Recycle Bin di {drives_lbl} (cache OS ada di {sys_drv}:)")
        };
        let toggles_w = self.drives.len().max(1) as f32 * 40.0 + 12.0;
        p.text(&scope_note, RectF { x: x + 98.0 + toggles_w, y: y + 36.0, w: (w - 112.0 - toggles_w).max(60.0), h: 18.0 }, &TextStyle { size: 10.2, color: faint(0x90), align: Align::Right, ellipsis: true, ..TextStyle::default() });

        let used_frac = if total_bytes > 0 { 1.0 - (now_free as f32 / total_bytes as f32) } else { 0.0 };
        let bar_r = RectF { x: x + 14.0, y: y + 66.0, w: w - 28.0, h: 8.0 };
        p.round_rect(bar_r, 4.0, faint(0x1C));
        let used_color = if used_frac > 0.90 { RED } else if used_frac > 0.78 { AMBER } else { accent };
        p.round_rect(RectF { w: (bar_r.w * used_frac).max(6.0), ..bar_r }, 4.0, used_color);

        if let Some(sum) = &snap.clean_summary {
            let after_delta = format!(
                "✓ Selesai! Dibebaskan {} · {} file dihapus · {} dilewati  |  Bebas: {} → {}",
                format_bytes(sum.freed_bytes),
                sum.removed_files,
                sum.skipped_files,
                format_bytes(sum.before_free_c),
                format_bytes(sum.after_free_c),
            );
            p.text(&after_delta, RectF { x: x + 14.0, y: y + 78.0, w: w - 28.0, h: 16.0 }, &TextStyle { size: 10.8, weight: 600, color: GREEN, ellipsis: true, ..TextStyle::default() });
        } else if snap.cleaning {
            let pct = self.clean_progress.load(Ordering::Relaxed);
            p.text(&format!("Membersihkan kategori terpilih… {pct}%"), RectF { x: x + 14.0, y: y + 78.0, w: w - 28.0, h: 16.0 }, &TextStyle { size: 10.8, color: accent, ..TextStyle::default() });
            self.draw_sweep(p, x + 14.0, y + 93.0, w - 28.0, phase);
        } else if snap.scanning_junk {
            p.text(&format!("Memindai sampah aman di {drives_lbl}…"), RectF { x: x + 14.0, y: y + 78.0, w: w - 28.0, h: 16.0 }, &TextStyle { size: 10.8, color: accent, ..TextStyle::default() });
            self.draw_sweep(p, x + 14.0, y + 93.0, w - 28.0, phase);
        } else {
            p.text("Klik drive untuk memilih target, lalu centang kategori. Tidak ada file yang dihapus otomatis.", RectF { x: x + 14.0, y: y + 78.0, w: w - 28.0, h: 16.0 }, &TextStyle { size: 10.5, color: faint(0x98), ..TextStyle::default() });
        }
        y += 108.0;

        // Quick Select All / Clear pills
        let quick_st = TextStyle { size: 10.5, weight: 600, align: Align::Center, ..TextStyle::default() };
        let sel_all_r = RectF { x, y, w: 86.0, h: 22.0 };
        p.round_rect(sel_all_r, 6.0, lit(0x14, ptr.look(sel_all_r)));
        p.text("Pilih Semua", sel_all_r, &TextStyle { color: ink(), ..quick_st });
        hits.push((sel_all_r, FilesHit::SelectAllCats(true)));
        let clr_all_r = RectF { x: x + 92.0, y, w: 82.0, h: 22.0 };
        p.round_rect(clr_all_r, 6.0, lit(0x14, ptr.look(clr_all_r)));
        p.text("Kosongkan", clr_all_r, &TextStyle { color: faint(0xB8), ..quick_st });
        hits.push((clr_all_r, FilesHit::SelectAllCats(false)));
        y += 30.0;

        // Interactive category checklist
        let mut selected_bytes = 0u64;
        for cat in CleanCategory::ALL {
            let checked = self.checked_cats.contains(&cat);
            let info = snap.junk_cats.iter().find(|c| c.cat == cat);
            let bytes = info.map_or(0, |c| c.bytes);
            let items = info.map_or(0, |c| c.items);
            if checked {
                selected_bytes = selected_bytes.saturating_add(bytes);
            }

            let row = RectF { x, y, w, h: 52.0 };
            let bg = if checked { Rgba(accent.0, accent.1, accent.2, 0x16) } else { lit(0x0D, ptr.look(row)) };
            p.round_rect(row, 10.0, bg);
            if checked {
                p.round_rect_stroke(row, 10.0, 1.0, Rgba(accent.0, accent.1, accent.2, 0x45));
            }
            // Checkbox
            let cb = RectF { x: row.x + 14.0, y: row.y + 16.0, w: 20.0, h: 20.0 };
            p.round_rect(cb, 6.0, if checked { accent } else { faint(0x1E) });
            if !checked {
                p.round_rect_stroke(cb, 6.0, 1.0, faint(0x45));
            } else {
                p.icon('\u{E73E}', cb, 12.0, contrast_on(accent));
            }

            p.text(cat.label(), RectF { x: row.x + 46.0, y: row.y + 8.0, w: w - 190.0, h: 18.0 }, &TextStyle { size: 12.5, weight: 600, color: ink(), ..TextStyle::default() });
            p.text(cat.desc(), RectF { x: row.x + 46.0, y: row.y + 27.0, w: w - 190.0, h: 16.0 }, &TextStyle { size: 10.5, color: faint(0x98), ellipsis: true, ..TextStyle::default() });

            let size_lbl = if snap.scanning_junk { "…".into() } else { format_bytes(bytes) };
            let inspect_offset = if cat.folder().is_some() { 54.0 } else { 0.0 };
            if let Some(dir) = cat.folder() {
                let fold_r = RectF { x: row.x + w - 58.0, y: row.y + 15.0, w: 46.0, h: 22.0 };
                p.round_rect(fold_r, 6.0, lit(0x16, ptr.look(fold_r)));
                p.text("Buka", fold_r, &TextStyle { size: 10.0, weight: 600, align: Align::Center, color: ink(), ..TextStyle::default() });
                hits.push((fold_r, FilesHit::ShowFolder(dir.to_string_lossy().to_string())));
            }
            p.text(&size_lbl, RectF { x: row.x + w - 134.0 - inspect_offset, y: row.y + 9.0, w: 120.0, h: 18.0 }, &TextStyle { size: 13.0, weight: 700, mono: true, align: Align::Right, color: if checked { accent } else { ink() }, ..TextStyle::default() });
            let item_lbl = if snap.scanning_junk { "memindai".into() } else { format!("{items} item") };
            p.text(&item_lbl, RectF { x: row.x + w - 134.0 - inspect_offset, y: row.y + 28.0, w: 120.0, h: 15.0 }, &TextStyle { size: 10.0, align: Align::Right, color: faint(0x88), ..TextStyle::default() });

            hits.push((row, FilesHit::ToggleCat(cat)));
            y += 60.0;
        }

        // Action footer
        y += 8.0;
        let sel_lbl = format!("Dipilih: {} ({} kategori)", format_bytes(selected_bytes), self.checked_cats.len());
        p.text(&sel_lbl, RectF { x, y: y + 7.0, w: w - 280.0, h: 20.0 }, &TextStyle { size: 12.5, weight: 600, color: ink(), ..TextStyle::default() });

        let clean_btn = RectF { x: x + w - 160.0, y, w: 160.0, h: 34.0 };
        let can_clean = !self.checked_cats.is_empty() && !snap.cleaning && !snap.scanning_junk;
        p.round_rect(clean_btn, 9.0, if can_clean { accent } else { faint(0x18) });
        p.text(if snap.cleaning { "Membersihkan…" } else { "Bersihkan Dipilih" }, clean_btn, &TextStyle { size: 12.0, weight: 700, align: Align::Center, color: if can_clean { contrast_on(accent) } else { faint(0x70) }, ..TextStyle::default() });
        if can_clean {
            hits.push((clean_btn, FilesHit::CleanSelected));
        }

        let scan_btn = RectF { x: clean_btn.x - 108.0, y, w: 100.0, h: 34.0 };
        p.round_rect(scan_btn, 9.0, lit(0x16, ptr.look(scan_btn)));
        p.text(if snap.scanning_junk { "Memindai…" } else { "Scan Ulang" }, scan_btn, &TextStyle { size: 12.0, weight: 600, align: Align::Center, color: ink(), ..TextStyle::default() });
        if !snap.scanning_junk && !snap.cleaning {
            hits.push((scan_btn, FilesHit::ScanJunk));
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_analyzer(
        &self,
        p: &mut Painter,
        ptr: &Pointer,
        x: f32,
        mut y: f32,
        w: f32,
        phase: f32,
        snap: &Shared,
        hits: &mut Vec<(RectF, FilesHit)>,
    ) {
        let accent = p.theme.accent;
        // Rich 2-column Health Cards: generous spacing, zero icon/dot collision, theme-matched accents!
        let health = crate::controls::health::read_cached();
        let half = (w - 10.0) / 2.0;
        let card_h = 100.0;

        // Left card: Battery Health
        let bc_r = RectF { x, y, w: half, h: card_h };
        p.round_rect(bc_r, 12.0, faint(0x10));
        p.round_rect_stroke(bc_r, 12.0, 1.0, faint(0x1A));
        let bat_pct = health.battery.as_ref().map(|b| b.health_pct);
        let bat_color = match bat_pct {
            Some(v) if v >= 80 => GREEN,
            Some(v) if v >= 60 => AMBER,
            Some(_) => RED,
            None => faint(0x90),
        };
        let bicon_box = RectF { x: bc_r.x + 14.0, y: bc_r.y + 12.0, w: 28.0, h: 28.0 };
        p.round_rect(bicon_box, 8.0, Rgba(bat_color.0, bat_color.1, bat_color.2, 0x24));
        p.icon('\u{E83F}', bicon_box, 14.0, bat_color);
        p.text("Battery Health", RectF { x: bc_r.x + 50.0, y: bc_r.y + 12.0, w: half - 118.0, h: 16.0 }, &TextStyle { size: 12.0, weight: 600, color: ink(), ..TextStyle::default() });
        let bat_val = bat_pct.map_or("—".into(), |v| format!("{v}%"));
        p.text(&bat_val, RectF { x: bc_r.x + half - 68.0, y: bc_r.y + 11.0, w: 54.0, h: 22.0 }, &TextStyle { size: 16.0, weight: 700, mono: true, align: Align::Right, color: bat_color, ..TextStyle::default() });
        let bat_sub = health.battery.as_ref().map_or("Desktop / tidak terdeteksi".into(), |b| {
            let cyc = b.cycle_count.map_or(String::new(), |c| format!(" · {c} siklus"));
            format!("{} / {} mWh{cyc}", b.full_mwh, b.design_mwh)
        });
        p.text(&bat_sub, RectF { x: bc_r.x + 50.0, y: bc_r.y + 29.0, w: half - 64.0, h: 15.0 }, &TextStyle { size: 10.0, color: faint(0xA8), ellipsis: true, ..TextStyle::default() });
        let bbar = RectF { x: bc_r.x + 14.0, y: bc_r.y + 68.0, w: half - 28.0, h: 8.0 };
        p.round_rect(bbar, 4.0, faint(0x1C));
        if let Some(v) = bat_pct {
            p.round_rect(RectF { w: (bbar.w * (v as f32 / 100.0)).max(6.0), ..bbar }, 4.0, bat_color);
        }

        // Right card: SSD / Disk Health (dots cleanly below icon header — zero collision!)
        let dc_r = RectF { x: x + half + 10.0, y, w: half, h: card_h };
        p.round_rect(dc_r, 12.0, faint(0x10));
        p.round_rect_stroke(dc_r, 12.0, 1.0, faint(0x1A));
        let dicon_box = RectF { x: dc_r.x + 14.0, y: dc_r.y + 12.0, w: 28.0, h: 28.0 };
        p.round_rect(dicon_box, 8.0, Rgba(accent.0, accent.1, accent.2, 0x22));
        p.icon('\u{EDA2}', dicon_box, 14.0, ink());
        p.text("SSD & Disk Health", RectF { x: dc_r.x + 50.0, y: dc_r.y + 18.0, w: half - 64.0, h: 16.0 }, &TextStyle { size: 12.0, weight: 600, color: ink(), ..TextStyle::default() });
        if health.disks.is_empty() {
            p.text("Tidak ada info SMART", RectF { x: dc_r.x + 14.0, y: dc_r.y + 52.0, w: half - 28.0, h: 16.0 }, &TextStyle { size: 10.5, color: faint(0x98), ..TextStyle::default() });
        } else {
            for (di, d) in health.disks.iter().take(2).enumerate() {
                let dy = dc_r.y + 50.0 + di as f32 * 21.0;
                let ok = d.status.eq_ignore_ascii_case("Healthy");
                let sc = if ok { GREEN } else { AMBER };
                p.circle(dc_r.x + 20.0, dy + 8.0, 3.5, sc);
                let nm = d.name.chars().take(26).collect::<String>();
                p.text(&nm, RectF { x: dc_r.x + 32.0, y: dy, w: half - 108.0, h: 16.0 }, &TextStyle { size: 10.5, color: ink(), ellipsis: true, ..TextStyle::default() });
                p.text(d.status, RectF { x: dc_r.x + half - 76.0, y: dy, w: 62.0, h: 16.0 }, &TextStyle { size: 10.5, weight: 700, align: Align::Right, color: sc, ..TextStyle::default() });
            }
        }
        y += card_h + 14.0;

        // Mode switcher + drive toggles + Scan button
        let mut cx = x;
        let mode_st = TextStyle { size: 11.5, weight: 600, align: Align::Center, ..TextStyle::default() };
        for (m, lbl) in [
            (AnalyzeMode::Folders, "Folder Terbesar"),
            (AnalyzeMode::Files, "File Terbesar"),
            (AnalyzeMode::Apps, "App Terbesar"),
        ] {
            let mw = p.text_width(lbl, &mode_st).ceil() + 22.0;
            let mr = RectF { x: cx, y, w: mw, h: 30.0 };
            let on = self.analyze_mode == m;
            p.round_rect(mr, 8.0, if on { Rgba(accent.0, accent.1, accent.2, 0x30) } else { lit(0x10, ptr.look(mr)) });
            if on {
                p.round_rect_stroke(mr, 8.0, 1.0, Rgba(accent.0, accent.1, accent.2, 0x70));
            }
            p.text(lbl, mr, &TextStyle { color: if on { accent } else { ink() }, ..mode_st });
            hits.push((mr, FilesHit::AnalyzeMode(m)));
            cx += mw + 6.0;
        }
        if self.analyze_mode != AnalyzeMode::Apps {
            self.draw_drive_toggles(p, ptr, cx + 6.0, y + 1.0, hits);
        }
        let scan_r = RectF { x: x + w - 82.0, y, w: 82.0, h: 30.0 };
        if snap.analyzing {
            p.round_rect(scan_r, 8.0, Rgba(RED.0, RED.1, RED.2, 0x26));
            p.text("Batal", scan_r, &TextStyle { size: 11.5, weight: 600, align: Align::Center, color: RED, ..TextStyle::default() });
            hits.push((scan_r, FilesHit::CancelAnalyze));
        } else {
            p.round_rect(scan_r, 8.0, accent);
            p.text("Pindai", scan_r, &TextStyle { size: 11.5, weight: 700, align: Align::Center, color: contrast_on(accent), ..TextStyle::default() });
            hits.push((scan_r, FilesHit::RunAnalyze));
        }
        y += 40.0;

        if snap.analyzing {
            self.draw_sweep(p, x, y, w, phase);
            y += 10.0;
            p.text(&format!("Menganalisis ukuran… {} item dipindai", self.analyze_scanned.load(Ordering::Relaxed)), RectF { x, y, w, h: 18.0 }, &TextStyle { size: 11.5, color: accent, ..TextStyle::default() });
            y += 24.0;
        }

        if snap.analyze_results.is_empty() {
            let empty_r = RectF { x, y, w, h: 72.0 };
            p.round_rect(empty_r, 10.0, faint(0x0A));
            p.text(
                if snap.analyzing { "Sedang memindai ukuran…" } else { "Pilih Folder Terbesar / File Terbesar lalu tekan Pindai (App Terbesar terbaca instan dari Registry)." },
                empty_r,
                &TextStyle { size: 11.5, align: Align::Center, color: faint(0x90), ..TextStyle::default() },
            );
            return;
        }

        let max_bytes = snap.analyze_results.iter().map(|i| i.bytes).max().unwrap_or(1).max(1);
        let btn_st = TextStyle { size: 10.5, weight: 600, align: Align::Center, ..TextStyle::default() };
        for item in snap.analyze_results.iter().take(30) {
            let row = RectF { x, y, w, h: 36.0 };
            p.round_rect(row, 8.0, lit(0x0D, ptr.look(row)));
            // TreeMap-style proportional background bar
            let frac = (item.bytes as f32 / max_bytes as f32).clamp(0.03, 1.0);
            let bar_color = if item.is_dir { Rgba(accent.0, accent.1, accent.2, 0x22) } else { Rgba(AMBER.0, AMBER.1, AMBER.2, 0x22) };
            p.round_rect(RectF { x: row.x, y: row.y, w: row.w * frac, h: row.h }, 8.0, bar_color);

            let right_edge = if let Some(path) = &item.path {
                let fold_r = RectF { x: row.x + row.w - 54.0, y: row.y + 7.0, w: 48.0, h: 22.0 };
                p.round_rect(fold_r, 6.0, lit(0x18, ptr.look(fold_r)));
                p.text("Folder", fold_r, &TextStyle { color: ink(), ..btn_st });
                hits.push((fold_r, FilesHit::ShowFolder(path.clone())));
                fold_r.x - 8.0
            } else {
                row.x + row.w - 10.0
            };

            p.text(&format_bytes(item.bytes), RectF { x: right_edge - 80.0, y: row.y, w: 76.0, h: row.h }, &TextStyle { size: 11.5, weight: 700, mono: true, align: Align::Right, color: ink(), ..TextStyle::default() });
            let tw = (right_edge - 88.0 - (row.x + 12.0)).max(80.0);
            p.text(&item.name, RectF { x: row.x + 12.0, y: row.y + 4.0, w: tw, h: 15.0 }, &TextStyle { size: 12.0, weight: 600, color: ink(), ellipsis: true, ..TextStyle::default() });
            p.text(&item.detail, RectF { x: row.x + 12.0, y: row.y + 19.0, w: tw, h: 13.0 }, &TextStyle { size: 9.8, color: faint(0x90), ellipsis: true, ..TextStyle::default() });
            y += 42.0;
        }
    }
}

/// Extension-matched icon glyph & semantic tint for File & Disk Explorer rows.
fn ext_icon_style(is_dir: bool, ext: &str, accent: Rgba) -> (char, Rgba) {
    if is_dir {
        return ('\u{E8B7}', AMBER);
    }
    match ext {
        "png" | "jpg" | "jpeg" | "webp" | "gif" | "bmp" | "svg" | "ico" | "heic" => ('\u{EB9F}', GREEN),
        "mp4" | "mkv" | "mov" | "avi" | "webm" | "wmv" | "m4v" => ('\u{E714}', Rgba(0xA8, 0x55, 0xF7, 0xFF)),
        "mp3" | "wav" | "flac" | "m4a" | "aac" | "ogg" | "opus" => ('\u{E8D6}', AMBER),
        "zip" | "rar" | "7z" | "tar" | "gz" | "iso" => ('\u{F012}', Rgba(0xF9, 0x73, 0x16, 0xFF)),
        "rs" | "js" | "ts" | "tsx" | "jsx" | "py" | "go" | "php" | "html" | "css" | "json" | "toml" | "sql" | "c" | "cpp" => ('\u{E943}', Rgba(0x22, 0xD3, 0xEE, 0xFF)),
        "exe" | "msi" | "msix" | "bat" | "cmd" => ('\u{E756}', Rgba(0x94, 0xA3, 0xB8, 0xFF)),
        "pdf" => ('\u{EA90}', RED),
        _ => ('\u{E8A5}', accent),
    }
}
