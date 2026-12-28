//! Optional Floating `Oneko` / `FiNotch` Desktop Pet Engine (Pure Rust + Win32).
//!
//! - Lazy-loaded: when `island.pip_mode != PipMode::Floating`, zero windows,
//!   zero timers, and zero decoded sprite buffers are allocated (`0 MB` extra RAM).
//! - Bundles 13 classic open-source `256×128` (`8×4` grid) sprite sheets from
//!   `oneko-swift` / `adryd325/oneko.js` / `k01e-01/catppuccineko` / `kyrie25/spicetify-oneko`
//!   (total ~174 KB on disk; only the 1 active pet is decoded into memory).
//! - Also supports external custom `data\pets\active.png` (auto-detects `8×4` oneko
//!   or `8×9` `petdex.dev` sprite sheets).
//! - Full 8-direction cursor chase (`N/NE/E/SE/S/SW/W/NW`), alert, scratch, tired,
//!   and sleeping `Zzz` animations with crisp nearest-neighbor pixel scaling.
//!
//! See `res/pets/LICENSE-oneko-swift.txt` and README for original artist credits.

use std::cell::RefCell;
use std::path::PathBuf;
use std::sync::Once;
use std::sync::atomic::{AtomicIsize, Ordering};

use windows::Win32::Foundation::{COLORREF, HWND, LPARAM, LRESULT, POINT, RECT, SIZE, WPARAM};
use windows::Win32::Graphics::Gdi::{
    AC_SRC_ALPHA, AC_SRC_OVER, BI_RGB, BITMAPINFO, BITMAPINFOHEADER, BLENDFUNCTION,
    CreateCompatibleDC, CreateDIBSection, DIB_RGB_COLORS, DeleteDC, DeleteObject,
    GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromPoint, SelectObject,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::SystemInformation::GetTickCount64;
use windows::Win32::UI::HiDpi::GetDpiForWindow;
use windows::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, ReleaseCapture, SetCapture, VK_LBUTTON};
use windows::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreatePopupMenu, CreateWindowExW, DefWindowProcW, DestroyMenu, DestroyWindow,
    GetCursorPos, GetForegroundWindow, GetSystemMetrics, GetWindowRect, HWND_TOPMOST, IDC_HAND,
    KillTimer, LoadCursorW, MF_SEPARATOR, MF_STRING, PostMessageW, RegisterClassExW,
    SM_CXVIRTUALSCREEN, SM_CYVIRTUALSCREEN, SM_XVIRTUALSCREEN, SM_YVIRTUALSCREEN, SPI_GETWORKAREA,
    SW_HIDE, SW_SHOWNOACTIVATE, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SWP_NOZORDER, SetTimer,
    SetWindowPos, ShowWindow, SystemParametersInfoW, TPM_RETURNCMD, TPM_RIGHTBUTTON,
    TrackPopupMenu, ULW_ALPHA, UpdateLayeredWindow, WM_DISPLAYCHANGE, WM_DPICHANGED,
    WM_LBUTTONDBLCLK, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MOUSEMOVE, WM_RBUTTONUP, WM_TIMER,
    WNDCLASSEXW, WS_EX_LAYERED, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP,
};
use windows::core::{PCWSTR, w};

use crate::config::{Rgba, data_dir};
use crate::events::WM_APP_SHOW;

pub const CLASS: PCWSTR = w!("FiNotchPet");
const PET_BASE_DIP: i32 = 64; // 64 px @100%, 80 px @125%, 96 px @150%, 112 px @175%, 128 px @200%

/// Computes a DPI-scaled pixel size clamped cleanly to `64..=128` for crisp mixed-monitor display.
pub fn pet_px_for_dpi(dpi: u32) -> i32 {
    let px = (PET_BASE_DIP as f32 * (dpi.max(72) as f32 / 96.0)).round() as i32;
    px.clamp(64, 128)
}

/// Returns true when the foreground non-desktop app covers the entire monitor (games / F11 video).
fn foreground_is_fullscreen(pet_hwnd: HWND) -> bool {
    unsafe {
        let fg = GetForegroundWindow();
        if fg.0.is_null() || fg == pet_hwnd {
            return false;
        }
        let mut class_buf = [0u16; 64];
        let len = windows::Win32::UI::WindowsAndMessaging::GetClassNameW(fg, &mut class_buf);
        let cls = String::from_utf16_lossy(&class_buf[..len as usize]);
        if matches!(cls.as_str(), "Progman" | "WorkerW" | "Shell_TrayWnd" | "Shell_SecondaryTrayWnd") {
            return false;
        }
        let mut wr = RECT::default();
        if GetWindowRect(fg, &mut wr).is_err() {
            return false;
        }
        let hm = MonitorFromPoint(POINT { x: (wr.left + wr.right) / 2, y: (wr.top + wr.bottom) / 2 }, MONITOR_DEFAULTTONEAREST);
        let mut mi = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
        if !GetMonitorInfoW(hm, &mut mi).as_bool() {
            return false;
        }
        let m = mi.rcMonitor;
        wr.left <= m.left && wr.top <= m.top && wr.right >= m.right && wr.bottom >= m.bottom
    }
}
const TIMER_FRAME: usize = 1;
const FRAME_MS: u32 = 24; // ~42 FPS silky movement & lighter dual-monitor DWM load
const ANIM_DIV: u32 = 5; // 5 × 24ms = 120ms authentic Oneko paw cadence

const MENU_MODE_FOLLOW: u32 = 10;
const MENU_MODE_ROAM: u32 = 11;
const MENU_MODE_STAY: u32 = 12;
const MENU_MODE_SLEEP: u32 = 13;
const MENU_COAT_BASE: u32 = 20;
const MENU_RETURN: u32 = 1;
const MENU_FOLDER: u32 = 2;
const MENU_HIDE: u32 = 3;

/// Bundled crisp `256×128` (`8×4`) sprite sheets (`~174 KB` total; 1 decoded at runtime).
pub struct BuiltinPet {
    pub id: &'static str,
    pub label: &'static str,
    pub bytes: &'static [u8],
}

pub const BUILTIN_PETS: &[BuiltinPet] = &[
    BuiltinPet { id: "calico", label: "Calico", bytes: include_bytes!("../../res/pets/calico.png") },
    BuiltinPet { id: "oneko", label: "Classic", bytes: include_bytes!("../../res/pets/oneko.png") },
    BuiltinPet { id: "black", label: "Black", bytes: include_bytes!("../../res/pets/black.png") },
    BuiltinPet { id: "tora", label: "Tabby (Tora)", bytes: include_bytes!("../../res/pets/tora-x11.png") },
    BuiltinPet { id: "catppuccin", label: "Catppuccin", bytes: include_bytes!("../../res/pets/catppuccin.png") },
    BuiltinPet { id: "gray", label: "Gray", bytes: include_bytes!("../../res/pets/gray.png") },
    BuiltinPet { id: "silver", label: "Silver", bytes: include_bytes!("../../res/pets/silver.png") },
    BuiltinPet { id: "sakura", label: "Sakura", bytes: include_bytes!("../../res/pets/sakura.png") },
    BuiltinPet { id: "maia", label: "Maia", bytes: include_bytes!("../../res/pets/maia.png") },
    BuiltinPet { id: "vaporwave", label: "Vaporwave", bytes: include_bytes!("../../res/pets/vaporwave.png") },
    BuiltinPet { id: "fox", label: "Fox", bytes: include_bytes!("../../res/pets/fox.png") },
    BuiltinPet { id: "bunny", label: "Bunny", bytes: include_bytes!("../../res/pets/bunny.png") },
    BuiltinPet { id: "dog", label: "Dog", bytes: include_bytes!("../../res/pets/dog.png") },
];

/// High-level semantic states triggered by FiNotch MCP / timer / UI.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[repr(u8)]
pub enum PetState {
    #[default]
    Idle = 0,
    RunningRight = 1,
    RunningLeft = 2,
    Waving = 3,
    Jumping = 4,
    Failed = 5,
    Waiting = 6,
    Running = 7,
    Review = 8,
}

impl PetState {
    pub const fn row(self) -> usize {
        self as usize
    }
    pub const fn frame_count(self) -> usize {
        match self {
            PetState::Idle | PetState::Waiting | PetState::Running | PetState::Review => 6,
            PetState::RunningRight | PetState::RunningLeft | PetState::Failed => 8,
            PetState::Waving => 4,
            PetState::Jumping => 5,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PetBehavior {
    #[default]
    Follow,
    Roam,
    Stay,
    Sleep,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum OnekoPose {
    Idle,
    Alert,
    ScratchSelf,
    Tired,
    Sleeping,
    N,
    NE,
    E,
    SE,
    S,
    SW,
    W,
    NW,
}

fn oneko_cell(pose: OnekoPose, frame: usize) -> (usize, usize) {
    let f = frame % 2;
    match pose {
        OnekoPose::Idle => (3, 3),
        OnekoPose::Alert => (7, 3),
        OnekoPose::ScratchSelf => [(5, 0), (6, 0), (7, 0)][frame % 3],
        OnekoPose::Tired => (3, 2),
        OnekoPose::Sleeping => [(2, 0), (2, 1)][f],
        OnekoPose::N => [(1, 2), (1, 3)][f],
        OnekoPose::NE => [(0, 2), (0, 3)][f],
        OnekoPose::E => [(3, 0), (3, 1)][f],
        OnekoPose::SE => [(5, 1), (5, 2)][f],
        OnekoPose::S => [(6, 3), (7, 2)][f],
        OnekoPose::SW => [(5, 3), (6, 1)][f],
        OnekoPose::W => [(4, 2), (4, 3)][f],
        OnekoPose::NW => [(1, 0), (1, 1)][f],
    }
}

fn dir_pose(dx: f32, dy: f32) -> OnekoPose {
    let dist = (dx * dx + dy * dy).sqrt().max(1.0);
    let nx = dx / dist;
    let ny = dy / dist;
    match (ny < -0.45, ny > 0.45, nx < -0.45, nx > 0.45) {
        (true, _, true, _) => OnekoPose::NW,
        (true, _, _, true) => OnekoPose::NE,
        (true, _, _, _) => OnekoPose::N,
        (_, true, true, _) => OnekoPose::SW,
        (_, true, _, true) => OnekoPose::SE,
        (_, true, _, _) => OnekoPose::S,
        (_, _, true, _) => OnekoPose::W,
        (_, _, _, true) => OnekoPose::E,
        _ => OnekoPose::Idle,
    }
}

struct SpriteAtlas {
    pbgra: Vec<u8>,
    width: u32,
    height: u32,
    cols: usize,
    rows: usize,
    is_oneko: bool,
}

impl SpriteAtlas {
    fn from_png(bytes: &[u8]) -> Option<Self> {
        let (width, height, pbgra) = crate::render::image::decode_pixels(bytes, 2048).ok()?;
        if width < 8 || height < 4 {
            return None;
        }
        let is_oneko = (width * 2 == height * 4) || (width / 8 == height / 4 && height <= 256);
        let rows = if is_oneko { 4 } else { 9 };
        Some(Self { pbgra, width, height, cols: 8, rows, is_oneko })
    }

    fn load_for(skin_id: &str) -> Option<Self> {
        // External override wins if user dropped a custom PNG at `data\pets\active.png`.
        if skin_id == "custom"
            && let Ok(bytes) = std::fs::read(pets_dir().join("active.png"))
            && let Some(a) = Self::from_png(&bytes)
        {
            return Some(a);
        }
        let chosen = BUILTIN_PETS.iter().find(|p| p.id == skin_id).unwrap_or(&BUILTIN_PETS[0]);
        Self::from_png(chosen.bytes)
    }

    fn blit_cell(&self, dst: &mut [u8], dst_w: usize, dst_h: usize, col: usize, row: usize) {
        let cw = (self.width as usize) / self.cols;
        let ch = (self.height as usize) / self.rows;
        if cw == 0 || ch == 0 {
            return;
        }
        let ox = col.min(self.cols - 1) * cw;
        let oy = row.min(self.rows - 1) * ch;
        let sw = self.width as usize;
        // Crisp nearest-neighbor sampling preserves authentic pixel-art sharpness!
        for y in 0..dst_h {
            let sy = oy + (y * ch) / dst_h;
            for x in 0..dst_w {
                let sx = ox + (x * cw) / dst_w;
                let si = (sy * sw + sx) * 4;
                let di = (y * dst_w + x) * 4;
                dst[di..di + 4].copy_from_slice(&self.pbgra[si..si + 4]);
            }
        }
    }
}

pub fn pets_dir() -> PathBuf {
    data_dir().join("pets")
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum BubbleKind {
    Heart,
    Zzz,
    Bang,
    Dot,
}

#[derive(Debug, Clone, Copy)]
struct Bubble {
    kind: BubbleKind,
    x_off: f32,
    life: u8, // 0..max_life
    max_life: u8,
}

fn stamp_bubble(buf: &mut [u8], side: usize, b: &Bubble) {
    // Crisp 5x5 / 7x5 pixel-art bitmaps matching Oneko aesthetic (premultiplied BGRA).
    let (pattern, color): (&[&str], [u8; 4]) = match b.kind {
        BubbleKind::Heart => (
            &[
                ".X.X.",
                "XXXXX",
                "XXXXX",
                ".XXX.",
                "..X..",
            ],
            [0x8A, 0x4F, 0xFF, 0xFF], // vibrant coral-pink (B, G, R, A)
        ),
        BubbleKind::Zzz => (
            &[
                "XXXX.",
                "..X..",
                ".X...",
                "XXXX.",
                ".....",
            ],
            [0xFF, 0xD2, 0x90, 0xFF], // soft sky lavender
        ),
        BubbleKind::Bang => (
            &[
                "..X..",
                "..X..",
                "..X..",
                ".....",
                "..X..",
            ],
            [0x24, 0xC8, 0xFF, 0xFF], // bright gold
        ),
        BubbleKind::Dot => (
            &[
                ".....",
                "X.X.X",
                "X.X.X",
                ".....",
                ".....",
            ],
            [0xF8, 0xCA, 0x38, 0xFF], // cyan thinking dots
        ),
    };
    let progress = b.life as f32 / b.max_life.max(1) as f32;
    let alpha_k = if progress > 0.7 { (1.0 - progress) / 0.3 } else { 1.0 }.clamp(0.0, 1.0);
    let scale = (side / 32).max(2);
    let bw = 5 * scale;
    let base_x = ((side as f32 / 2.0) + b.x_off - bw as f32 / 2.0).round() as isize;
    let base_y = (6.0 - progress * 12.0).round() as isize;
    let a_out = (255.0 * alpha_k).round() as u8;
    let prem = |c: u8| ((c as u16 * a_out as u16) / 255) as u8;
    let px_col = [prem(color[0]), prem(color[1]), prem(color[2]), a_out];

    for (ry, row) in pattern.iter().enumerate() {
        for (rx, ch) in row.bytes().enumerate() {
            if ch != b'X' {
                continue;
            }
            for sy in 0..scale {
                for sx in 0..scale {
                    let tx = base_x + (rx * scale + sx) as isize;
                    let ty = base_y + (ry * scale + sy) as isize;
                    if tx >= 0 && ty >= 0 && (tx as usize) < side && (ty as usize) < side {
                        let di = (ty as usize * side + tx as usize) * 4;
                        buf[di..di + 4].copy_from_slice(&px_col);
                    }
                }
            }
        }
    }
}

struct PetRuntime {
    hwnd: HWND,
    owner: isize,
    state: PetState,
    pose: OnekoPose,
    behavior: PetBehavior,
    skin_id: String,
    roam_dir: f32,
    pos_x: f32,
    pos_y: f32,
    vel_x: f32,
    vel_y: f32,
    size_px: i32,
    hidden_fs: bool,
    idle_ticks: u32,
    happy_until: u64,
    tick: u32,
    frame: usize,
    dragging: bool,
    drag_off: (i32, i32),
    last_drag_pt: Option<(i32, i32)>,
    last_drag_ms: u64,
    prev_lbtn: bool,
    drag_start: Option<(i32, i32)>,
    hop_y: f32,
    hop_vel: f32,
    // Petting detection (cursor rubbing back & forth over pet head)
    rub_last_x: i32,
    rub_dir: i8,
    rub_flips: u8,
    rub_window_ms: u64,
    bubbles: Vec<Bubble>,
    last_draw: (i32, i32, u8, usize),
    atlas: Option<SpriteAtlas>,
    buf: Vec<u8>,
}

thread_local! {
    static PET: RefCell<Option<PetRuntime>> = const { RefCell::new(None) };
}
static PET_HWND: AtomicIsize = AtomicIsize::new(0);
static REGISTER: Once = Once::new();

fn register_class() {
    REGISTER.call_once(|| unsafe {
        let inst = GetModuleHandleW(None).unwrap_or_default();
        let wc = WNDCLASSEXW {
            cbSize: size_of::<WNDCLASSEXW>() as u32,
            lpfnWndProc: Some(wndproc),
            hInstance: inst.into(),
            hCursor: LoadCursorW(None, IDC_HAND).unwrap_or_default(),
            lpszClassName: CLASS,
            ..Default::default()
        };
        RegisterClassExW(&wc);
    });
}

/// Renders a crisp `idle` thumbnail of bundled pet `skin_id` for the Settings preview gallery.
pub fn decode_idle_thumbnail(skin_id: &str) -> Option<(u32, u32, Vec<u8>)> {
    let atlas = SpriteAtlas::load_for(skin_id)?;
    let (col, row) = oneko_cell(OnekoPose::Idle, 0);
    let side = 64usize;
    let mut buf = vec![0u8; side * side * 4];
    atlas.blit_cell(&mut buf, side, side, col, row);
    Some((side as u32, side as u32, buf))
}

fn work_area() -> RECT {
    let mut r = RECT { left: 0, top: 0, right: 1280, bottom: 720 };
    unsafe {
        let _ = SystemParametersInfoW(SPI_GETWORKAREA, 0, Some((&mut r as *mut RECT).cast()), Default::default());
    }
    r
}

/// Multi-monitor safe work area for the monitor containing `pt`.
fn work_area_at(pt: POINT) -> RECT {
    unsafe {
        let hm = MonitorFromPoint(pt, MONITOR_DEFAULTTONEAREST);
        let mut mi = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
        if GetMonitorInfoW(hm, &mut mi).as_bool() {
            return mi.rcWork;
        }
    }
    work_area()
}

/// Union rectangle spanning ALL connected monitors so the pet crosses seams smoothly without clipping.
fn virtual_screen() -> RECT {
    unsafe {
        let left = GetSystemMetrics(SM_XVIRTUALSCREEN);
        let top = GetSystemMetrics(SM_YVIRTUALSCREEN);
        let w = GetSystemMetrics(SM_CXVIRTUALSCREEN);
        let h = GetSystemMetrics(SM_CYVIRTUALSCREEN);
        if w > 0 && h > 0 {
            return RECT { left, top, right: left + w, bottom: top + h };
        }
    }
    work_area()
}

fn keep_topmost(hwnd: HWND) {
    unsafe {
        let _ = SetWindowPos(hwnd, Some(HWND_TOPMOST), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
    }
}

pub fn ensure_started(owner: HWND, _accent: Rgba) {
    if PET_HWND.load(Ordering::Relaxed) != 0 {
        return;
    }
    register_class();
    let wa = work_area();
    let init_px = 96;
    let x = wa.right - init_px - 36;
    let y = wa.bottom - init_px - 12;
    let inst = unsafe { GetModuleHandleW(None).unwrap_or_default() };
    let Ok(hwnd) = (unsafe {
        CreateWindowExW(
            WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
            CLASS,
            w!("FiNotch Pet"),
            WS_POPUP,
            x,
            y,
            init_px,
            init_px,
            None,
            None,
            Some(inst.into()),
            None,
        )
    }) else {
        return;
    };
    let dpi = unsafe { GetDpiForWindow(hwnd) };
    let size_px = pet_px_for_dpi(if dpi == 0 { 96 } else { dpi });
    PET_HWND.store(hwnd.0 as isize, Ordering::Relaxed);
    let rt = PetRuntime {
        hwnd,
        owner: owner.0 as isize,
        state: PetState::Idle,
        pose: OnekoPose::Idle,
        behavior: PetBehavior::Follow,
        skin_id: "calico".into(),
        roam_dir: 1.0,
        pos_x: (wa.right - size_px - 36) as f32,
        pos_y: (wa.bottom - size_px - 12) as f32,
        vel_x: 0.0,
        vel_y: 0.0,
        size_px,
        hidden_fs: false,
        idle_ticks: 0,
        happy_until: 0,
        tick: 0,
        frame: 0,
        dragging: false,
        drag_off: (0, 0),
        last_drag_pt: None,
        last_drag_ms: 0,
        prev_lbtn: false,
        drag_start: None,
        hop_y: 0.0,
        hop_vel: 0.0,
        rub_last_x: 0,
        rub_dir: 0,
        rub_flips: 0,
        rub_window_ms: 0,
        bubbles: Vec::new(),
        last_draw: (i32::MIN, i32::MIN, 255, usize::MAX),
        atlas: SpriteAtlas::load_for("calico"),
        buf: vec![0u8; (size_px * size_px * 4) as usize],
    };
    PET.with(|slot| {
        if let Ok(mut g) = slot.try_borrow_mut() {
            *g = Some(rt);
        }
    });
    render_now();
    unsafe {
        let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
        SetTimer(Some(hwnd), TIMER_FRAME, FRAME_MS, None);
    }
}

pub fn stop() {
    let raw = PET_HWND.swap(0, Ordering::Relaxed);
    if raw == 0 {
        return;
    }
    let hwnd = HWND(raw as *mut _);
    unsafe {
        let _ = KillTimer(Some(hwnd), TIMER_FRAME);
        let _ = DestroyWindow(hwnd);
    }
    PET.with(|slot| {
        if let Ok(mut g) = slot.try_borrow_mut() {
            *g = None;
        }
    });
}

pub fn trigger_reaction(kind: &'static str) {
    if PET_HWND.load(Ordering::Relaxed) == 0 {
        return;
    }
    let now_ms = unsafe { GetTickCount64() };
    PET.with(|slot| {
        if let Ok(mut g) = slot.try_borrow_mut()
            && let Some(rt) = g.as_mut()
        {
            match kind {
                "happy" => {
                    rt.pose = OnekoPose::ScratchSelf;
                    rt.happy_until = now_ms + 1600;
                    if rt.hop_y >= -0.1 {
                        rt.hop_vel = -5.5;
                    }
                    rt.bubbles.push(Bubble { kind: BubbleKind::Heart, x_off: 0.0, life: 0, max_life: 32 });
                }
                "think" => {
                    rt.pose = OnekoPose::Alert;
                    rt.bubbles.push(Bubble { kind: BubbleKind::Dot, x_off: 0.0, life: 0, max_life: 28 });
                }
                "alert" => {
                    rt.pose = OnekoPose::Alert;
                    rt.happy_until = now_ms + 1200;
                    if rt.hop_y >= -0.1 {
                        rt.hop_vel = -4.5;
                    }
                    rt.bubbles.push(Bubble { kind: BubbleKind::Bang, x_off: 0.0, life: 0, max_life: 26 });
                }
                _ => {}
            }
            rt.last_draw = (i32::MIN, i32::MIN, 255, usize::MAX);
        }
    });
}

pub fn set_state(state: PetState, hold_ms: u64) {
    if PET_HWND.load(Ordering::Relaxed) == 0 {
        return;
    }
    PET.with(|slot| {
        if let Ok(mut g) = slot.try_borrow_mut()
            && let Some(rt) = g.as_mut()
        {
            rt.state = state;
            rt.pose = match state {
                PetState::Waving | PetState::Jumping | PetState::Review => OnekoPose::Alert,
                PetState::Running | PetState::Waiting => OnekoPose::ScratchSelf,
                PetState::Failed => OnekoPose::Tired,
                PetState::RunningLeft => OnekoPose::W,
                PetState::RunningRight => OnekoPose::E,
                PetState::Idle => OnekoPose::Idle,
            };
            if hold_ms > 0 {
                rt.happy_until = unsafe { GetTickCount64() }.saturating_add(hold_ms);
            }
        }
    });
    render_now();
}

pub fn apply_config(behavior: &str, coat: &str) {
    let b = match behavior.trim().to_ascii_lowercase().as_str() {
        "roam" => PetBehavior::Roam,
        "stay" => PetBehavior::Stay,
        "sleep" => PetBehavior::Sleep,
        _ => PetBehavior::Follow,
    };
    let skin = normalize_skin(coat);
    PET.with(|slot| {
        if let Ok(mut g) = slot.try_borrow_mut()
            && let Some(rt) = g.as_mut()
        {
            rt.behavior = b;
            if b == PetBehavior::Sleep {
                rt.pose = OnekoPose::Sleeping;
            } else if rt.pose == OnekoPose::Sleeping {
                rt.pose = OnekoPose::Idle;
                rt.idle_ticks = 0;
            }
            if rt.skin_id != skin {
                rt.skin_id = skin.to_string();
                rt.atlas = SpriteAtlas::load_for(skin);
            }
        }
    });
    if PET_HWND.load(Ordering::Relaxed) != 0 {
        render_now();
    }
}

fn normalize_skin(raw: &str) -> &'static str {
    let s = raw.trim().to_ascii_lowercase();
    match s.as_str() {
        "glass" | "calico" => "calico",
        "white" | "oneko" | "classic" => "oneko",
        "black" => "black",
        "orange" | "oren" | "tora" | "tabby" => "tora",
        "catppuccin" => "catppuccin",
        "gray" | "grey" => "gray",
        "silver" => "silver",
        "sakura" => "sakura",
        "maia" => "maia",
        "vaporwave" => "vaporwave",
        "fox" => "fox",
        "bunny" => "bunny",
        "dog" => "dog",
        "custom" => "custom",
        _ => "calico",
    }
}

fn render_now() {
    // Snapshot frame data under try_borrow_mut and DROP the RefCell BEFORE calling
    // UpdateLayeredWindow (which can synchronously dispatch WM_DPICHANGED on dual monitors!).
    let job = PET.with(|slot| {
        let Ok(mut guard) = slot.try_borrow_mut() else { return None };
        let rt = guard.as_mut()?;
        if rt.hidden_fs {
            return None;
        }
        let side = rt.size_px;
        let px = rt.pos_x.round() as i32;
        let py = (rt.pos_y + rt.hop_y).round() as i32;
        let sig = (px, py, rt.pose as u8, rt.frame ^ ((side as usize) << 16) ^ ((rt.bubbles.len() & 0xF) << 24));
        if sig == rt.last_draw && rt.bubbles.is_empty() {
            return None;
        }
        rt.last_draw = sig;
        let need_len = (side * side * 4) as usize;
        if rt.buf.len() != need_len {
            rt.buf.resize(need_len, 0);
        }
        if let Some(atlas) = &rt.atlas {
            let (col, row) = if atlas.is_oneko {
                oneko_cell(rt.pose, rt.frame)
            } else {
                (rt.frame % rt.state.frame_count(), rt.state.row())
            };
            atlas.blit_cell(&mut rt.buf, side as usize, side as usize, col, row);
        } else {
            rt.buf.fill(0);
        }
        for b in &rt.bubbles {
            stamp_bubble(&mut rt.buf, side as usize, b);
        }
        Some((rt.hwnd, side, px, py, rt.buf.clone()))
    });
    let Some((hwnd, side, px, py, pixels)) = job else { return };
    unsafe {
        let mem_dc = CreateCompatibleDC(None);
        let bmi = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: side,
                biHeight: -side,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut bits: *mut core::ffi::c_void = std::ptr::null_mut();
        let Ok(bmp) = CreateDIBSection(Some(mem_dc), &bmi, DIB_RGB_COLORS, &mut bits, None, 0) else {
            let _ = DeleteDC(mem_dc);
            return;
        };
        if !bits.is_null() {
            std::ptr::copy_nonoverlapping(pixels.as_ptr(), bits.cast::<u8>(), pixels.len());
        }
        let old = SelectObject(mem_dc, bmp.into());
        let dst = POINT { x: px, y: py };
        let src = POINT { x: 0, y: 0 };
        let sz = SIZE { cx: side, cy: side };
        let blend = BLENDFUNCTION { BlendOp: AC_SRC_OVER as u8, BlendFlags: 0, SourceConstantAlpha: 255, AlphaFormat: AC_SRC_ALPHA as u8 };
        let _ = UpdateLayeredWindow(hwnd, None, Some(&dst), Some(&sz), Some(mem_dc), Some(&src), COLORREF(0), Some(&blend), ULW_ALPHA);
        SelectObject(mem_dc, old);
        let _ = DeleteObject(bmp.into());
        let _ = DeleteDC(mem_dc);
    }
}

fn show_menu(hwnd: HWND) {
    unsafe {
        let Ok(menu) = CreatePopupMenu() else { return };
        let _ = AppendMenuW(menu, MF_STRING, MENU_MODE_FOLLOW as usize, w!("Mode: Follow cursor"));
        let _ = AppendMenuW(menu, MF_STRING, MENU_MODE_ROAM as usize, w!("Mode: Roam"));
        let _ = AppendMenuW(menu, MF_STRING, MENU_MODE_STAY as usize, w!("Mode: Stay"));
        let _ = AppendMenuW(menu, MF_STRING, MENU_MODE_SLEEP as usize, w!("Mode: Sleep"));
        let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null());
        for (i, pet) in BUILTIN_PETS.iter().enumerate() {
            let wide: Vec<u16> = pet.label.encode_utf16().chain(std::iter::once(0)).collect();
            let _ = AppendMenuW(menu, MF_STRING, (MENU_COAT_BASE as usize) + i, PCWSTR(wide.as_ptr()));
        }
        let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null());
        let _ = AppendMenuW(menu, MF_STRING, MENU_RETURN as usize, w!("Return cat to notch"));
        let _ = AppendMenuW(menu, MF_STRING, MENU_FOLDER as usize, w!("Open pets folder (data\\pets)"));
        let _ = AppendMenuW(menu, MF_STRING, MENU_HIDE as usize, w!("Hide cat"));
        let mut pt = POINT::default();
        let _ = GetCursorPos(&mut pt);
        let cmd = TrackPopupMenu(menu, TPM_RIGHTBUTTON | TPM_RETURNCMD, pt.x, pt.y, Some(0), hwnd, None).0 as u32;
        let _ = DestroyMenu(menu);
        match cmd {
            MENU_MODE_FOLLOW => {
                let _ = crate::settings::edit::save_key("island", "pet_behavior", "\"follow\"");
                apply_config("follow", &current_skin());
            }
            MENU_MODE_ROAM => {
                let _ = crate::settings::edit::save_key("island", "pet_behavior", "\"roam\"");
                apply_config("roam", &current_skin());
            }
            MENU_MODE_STAY => {
                let _ = crate::settings::edit::save_key("island", "pet_behavior", "\"stay\"");
                apply_config("stay", &current_skin());
            }
            MENU_MODE_SLEEP => {
                let _ = crate::settings::edit::save_key("island", "pet_behavior", "\"sleep\"");
                apply_config("sleep", &current_skin());
            }
            c if c >= MENU_COAT_BASE && ((c - MENU_COAT_BASE) as usize) < BUILTIN_PETS.len() => {
                let id = BUILTIN_PETS[(c - MENU_COAT_BASE) as usize].id;
                let _ = crate::settings::edit::save_key("island", "pet_coat", &format!("\"{id}\""));
                apply_config(&current_behavior(), id);
            }
            MENU_RETURN => {
                let _ = crate::settings::edit::save_key("island", "pip_mode", "\"smart\"");
                notify_owner();
                stop();
            }
            MENU_FOLDER => {
                let dir = pets_dir();
                let _ = std::fs::create_dir_all(&dir);
                crate::controls::system::open(&dir.to_string_lossy());
            }
            MENU_HIDE => {
                let _ = crate::settings::edit::save_key("island", "pip_mode", "\"off\"");
                notify_owner();
                stop();
            }
            _ => {}
        }
    }
}

fn current_skin() -> String {
    PET.with(|slot| slot.try_borrow().ok().and_then(|g| g.as_ref().map(|r| r.skin_id.clone())).unwrap_or_else(|| "calico".into()))
}
fn current_behavior() -> String {
    PET.with(|slot| {
        slot.try_borrow().ok().and_then(|g| {
            g.as_ref().map(|r| match r.behavior {
                PetBehavior::Follow => "follow",
                PetBehavior::Roam => "roam",
                PetBehavior::Stay => "stay",
                PetBehavior::Sleep => "sleep",
            })
        }).unwrap_or("follow").into()
    })
}

fn notify_owner() {
    let owner = PET.with(|slot| slot.try_borrow().ok().and_then(|g| g.as_ref().map(|r| r.owner)));
    if let Some(raw) = owner {
        unsafe {
            let _ = PostMessageW(Some(HWND(raw as *mut _)), WM_APP_SHOW, WPARAM(0), LPARAM(0));
        }
    }
}

unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_TIMER if wp.0 == TIMER_FRAME => {
            // Check fullscreen BEFORE borrowing PET so ShowWindow never re-enters RefCell.
            let show_change: Option<bool>;
            let need_top: bool;
            let fs_now = foreground_is_fullscreen(hwnd);
            let mut pt = POINT::default();
            unsafe { let _ = GetCursorPos(&mut pt); }
            let lbtn = unsafe { (GetAsyncKeyState(VK_LBUTTON.0 as i32) as u16) & 0x8000 != 0 };
            let now_ms = unsafe { GetTickCount64() };
            let out = PET.with(|slot| {
                let Ok(mut guard) = slot.try_borrow_mut() else { return (None, false) };
                let Some(rt) = guard.as_mut() else { return (None, false) };
                rt.tick = rt.tick.wrapping_add(1);
                let mut sc = None;
                if rt.tick % 16 == 0 && fs_now != rt.hidden_fs {
                    rt.hidden_fs = fs_now;
                    sc = Some(!fs_now);
                    if !fs_now {
                        rt.last_draw = (i32::MIN, i32::MIN, 255, usize::MAX);
                    }
                }
                if rt.hidden_fs {
                    return (sc, false);
                }
                let step_anim = rt.tick % ANIM_DIV == 0;
                if step_anim {
                    rt.frame = rt.frame.wrapping_add(1);
                }
                if rt.happy_until > 0 && now_ms >= rt.happy_until {
                    rt.happy_until = 0;
                    rt.state = PetState::Idle;
                    rt.pose = OnekoPose::Idle;
                }
                if rt.hop_y < -0.1 || rt.hop_vel.abs() > 0.1 {
                    rt.hop_y += rt.hop_vel;
                    rt.hop_vel += 1.35;
                    if rt.hop_y >= 0.0 {
                        rt.hop_y = 0.0;
                        rt.hop_vel = 0.0;
                    }
                }
                if rt.dragging {
                    return (sc, false);
                }

                // Advance & prune floating pixel bubbles.
                for b in &mut rt.bubbles {
                    b.life = b.life.saturating_add(1);
                }
                rt.bubbles.retain(|b| b.life < b.max_life);
                if rt.pose == OnekoPose::Sleeping && rt.tick % 48 == 0 && rt.bubbles.len() < 2 {
                    rt.bubbles.push(Bubble { kind: BubbleKind::Zzz, x_off: 10.0, life: 0, max_life: 44 });
                }

                // Petting detection: rub cursor horizontally back & forth over pet!
                let side_f = rt.size_px as f32;
                let over_pet = pt.x as f32 >= rt.pos_x
                    && pt.x as f32 <= rt.pos_x + side_f
                    && pt.y as f32 >= rt.pos_y
                    && pt.y as f32 <= rt.pos_y + side_f;
                if over_pet && !lbtn {
                    let dx_rub = pt.x - rt.rub_last_x;
                    if dx_rub.abs() >= 5 {
                        let d: i8 = if dx_rub > 0 { 1 } else { -1 };
                        if rt.rub_dir != 0 && d != rt.rub_dir {
                            if now_ms.saturating_sub(rt.rub_window_ms) > 1200 {
                                rt.rub_flips = 1;
                                rt.rub_window_ms = now_ms;
                            } else {
                                rt.rub_flips = rt.rub_flips.saturating_add(1);
                            }
                            if rt.rub_flips >= 3 {
                                rt.rub_flips = 0;
                                rt.happy_until = now_ms + 1400;
                                rt.pose = OnekoPose::ScratchSelf;
                                if rt.hop_y >= -0.1 {
                                    rt.hop_vel = -4.2;
                                }
                                if rt.bubbles.len() < 3 {
                                    rt.bubbles.push(Bubble { kind: BubbleKind::Heart, x_off: ((rt.tick % 16) as f32) - 8.0, life: 0, max_life: 30 });
                                }
                            }
                        }
                        rt.rub_dir = d;
                        rt.rub_last_x = pt.x;
                    }
                } else if !over_pet {
                    rt.rub_flips = 0;
                    rt.rub_dir = 0;
                }

                // Physics throw flight with gravity + soft wall/floor bounce!
                if rt.vel_x.abs() > 0.35 || rt.vel_y.abs() > 0.35 {
                    let wa = work_area_at(POINT { x: rt.pos_x as i32, y: rt.pos_y as i32 });
                    let max_x = (wa.right - rt.size_px) as f32;
                    let max_y = (wa.bottom - rt.size_px) as f32;
                    rt.pos_x += rt.vel_x;
                    rt.pos_y += rt.vel_y;
                    rt.vel_y += 1.05; // soft gravity
                    if rt.pos_x < wa.left as f32 {
                        rt.pos_x = wa.left as f32;
                        rt.vel_x = -rt.vel_x * 0.58;
                    } else if rt.pos_x > max_x {
                        rt.pos_x = max_x;
                        rt.vel_x = -rt.vel_x * 0.58;
                    }
                    if rt.pos_y < wa.top as f32 {
                        rt.pos_y = wa.top as f32;
                        rt.vel_y = -rt.vel_y * 0.52;
                    } else if rt.pos_y > max_y {
                        rt.pos_y = max_y;
                        rt.vel_y = -rt.vel_y * 0.55;
                        rt.vel_x *= 0.78;
                        if rt.vel_y.abs() < 2.2 {
                            rt.vel_y = 0.0;
                            rt.vel_x = 0.0;
                            rt.happy_until = now_ms + 700;
                            rt.pose = OnekoPose::ScratchSelf;
                            rt.bubbles.push(Bubble { kind: BubbleKind::Heart, x_off: 0.0, life: 0, max_life: 24 });
                        }
                    }
                    rt.pose = OnekoPose::Alert;
                    return (sc, rt.tick % 90 == 0);
                }

                let mut dragging_os = false;
                if lbtn && !rt.prev_lbtn {
                    rt.drag_start = Some((pt.x, pt.y));
                    if rt.hop_y >= -0.1 && rt.behavior != PetBehavior::Sleep {
                        rt.hop_vel = -6.0;
                    }
                    rt.idle_ticks = 0;
                    rt.happy_until = now_ms + 360;
                    rt.pose = OnekoPose::Alert;
                } else if lbtn {
                    if let Some((sx, sy)) = rt.drag_start
                        && ((pt.x - sx).abs() > 14 || (pt.y - sy).abs() > 14)
                    {
                        dragging_os = true;
                        rt.idle_ticks = 0;
                        rt.pose = OnekoPose::Alert;
                    }
                } else if rt.prev_lbtn
                    && let Some((sx, sy)) = rt.drag_start.take()
                    && ((pt.x - sx).abs() > 14 || (pt.y - sy).abs() > 14)
                {
                    rt.hop_vel = -4.5;
                    rt.happy_until = now_ms + 900;
                    rt.pose = OnekoPose::ScratchSelf;
                }
                rt.prev_lbtn = lbtn;

                let side = rt.size_px;
                match rt.behavior {
                    PetBehavior::Follow => {
                        let wa = work_area_at(pt);
                        let max_x = (wa.right - side) as f32;
                        let max_y = (wa.bottom - side) as f32;
                        let tx = (pt.x as f32 + 18.0).clamp(wa.left as f32, max_x);
                        let ty = (pt.y as f32 + 18.0).clamp(wa.top as f32, max_y);
                        let dx = tx - rt.pos_x;
                        let dy = ty - rt.pos_y;
                        let dist = (dx * dx + dy * dy).sqrt();
                        if dist > 2600.0 {
                            rt.pos_x = tx;
                            rt.pos_y = ty;
                        } else if dist > 16.0 {
                            let rate = if dragging_os { 0.28 } else { 0.16 };
                            let step = (dist * rate).clamp(1.0, if dragging_os { 28.0 } else { 18.0 });
                            rt.pos_x += (dx / dist) * step;
                            rt.pos_y += (dy / dist) * step;
                            if rt.happy_until == 0 && !dragging_os {
                                rt.pose = if rt.idle_ticks > 16 { OnekoPose::Alert } else { dir_pose(dx, dy) };
                            }
                            rt.idle_ticks = 0;
                        } else if step_anim && rt.happy_until == 0 {
                            rt.idle_ticks = rt.idle_ticks.saturating_add(1);
                            rt.pose = match rt.idle_ticks {
                                0..=24 => OnekoPose::Idle,
                                25..=38 => OnekoPose::ScratchSelf,
                                39..=50 => OnekoPose::Tired,
                                _ => OnekoPose::Sleeping,
                            };
                        }
                    }
                    PetBehavior::Roam => {
                        let wa = work_area();
                        let max_x = (wa.right - side) as f32;
                        let max_y = (wa.bottom - side) as f32;
                        let nx = rt.pos_x + rt.roam_dir * 2.0;
                        if nx <= wa.left as f32 {
                            rt.roam_dir = 1.0;
                        } else if nx >= max_x {
                            rt.roam_dir = -1.0;
                        }
                        rt.pos_x = nx.clamp(wa.left as f32, max_x);
                        rt.pos_y = max_y - 4.0;
                        if rt.happy_until == 0 {
                            rt.pose = if rt.roam_dir < 0.0 { OnekoPose::W } else { OnekoPose::E };
                        }
                    }
                    PetBehavior::Stay => {
                        if step_anim && rt.happy_until == 0 {
                            rt.idle_ticks = rt.idle_ticks.saturating_add(1);
                            rt.pose = if rt.idle_ticks > 30 && rt.idle_ticks % 28 < 10 { OnekoPose::ScratchSelf } else { OnekoPose::Idle };
                        }
                    }
                    PetBehavior::Sleep => {
                        rt.pose = OnekoPose::Sleeping;
                    }
                }
                (sc, rt.tick % 90 == 0)
            });
            show_change = out.0;
            need_top = out.1;
            if let Some(show) = show_change {
                unsafe { let _ = ShowWindow(hwnd, if show { SW_SHOWNOACTIVATE } else { SW_HIDE }); }
            }
            render_now();
            if need_top {
                keep_topmost(hwnd);
            }
            LRESULT(0)
        }
        WM_LBUTTONDOWN => {
            let mut pt = POINT::default();
            let mut wr = RECT::default();
            unsafe {
                let _ = GetCursorPos(&mut pt);
                let _ = GetWindowRect(hwnd, &mut wr);
                SetCapture(hwnd);
            }
            PET.with(|slot| {
                if let Ok(mut g) = slot.try_borrow_mut()
                    && let Some(rt) = g.as_mut()
                {
                    rt.dragging = true;
                    rt.vel_x = 0.0;
                    rt.vel_y = 0.0;
                    rt.drag_off = (pt.x - wr.left, pt.y - wr.top);
                    rt.last_drag_pt = Some((pt.x, pt.y));
                    rt.last_drag_ms = unsafe { GetTickCount64() };
                    rt.pose = OnekoPose::Alert;
                }
            });
            render_now();
            LRESULT(0)
        }
        WM_DPICHANGED => {
            // Do NOT clamp pos_x/pos_y to a single monitor here — clamping mid-crossing
            // traps the pet half-clipped at the dual-monitor seam! Just mark dirty for next tick.
            PET.with(|slot| {
                if let Ok(mut g) = slot.try_borrow_mut()
                    && let Some(rt) = g.as_mut()
                {
                    rt.last_draw = (i32::MIN, i32::MIN, 255, usize::MAX);
                }
            });
            LRESULT(0)
        }
        WM_DISPLAYCHANGE => {
            // Clamp only to the FULL multi-monitor virtual desktop (handles unplugged monitors cleanly).
            PET.with(|slot| {
                if let Ok(mut g) = slot.try_borrow_mut()
                    && let Some(rt) = g.as_mut()
                {
                    let vs = virtual_screen();
                    rt.pos_x = rt.pos_x.clamp(vs.left as f32, (vs.right - rt.size_px).max(vs.left) as f32);
                    rt.pos_y = rt.pos_y.clamp(vs.top as f32, (vs.bottom - rt.size_px).max(vs.top) as f32);
                    rt.last_draw = (i32::MIN, i32::MIN, 255, usize::MAX);
                }
            });
            LRESULT(0)
        }
        WM_MOUSEMOVE => {
            let pos = PET.with(|slot| {
                let guard = slot.try_borrow().ok()?;
                let rt = guard.as_ref()?;
                if !rt.dragging {
                    return None;
                }
                let mut pt = POINT::default();
                unsafe { let _ = GetCursorPos(&mut pt); }
                let wa = work_area_at(pt);
                let nx = (pt.x - rt.drag_off.0).clamp(wa.left, wa.right - rt.size_px);
                let ny = (pt.y - rt.drag_off.1).clamp(wa.top, wa.bottom - rt.size_px);
                Some((nx, ny))
            });
            if let Some((nx, ny)) = pos {
                let now_ms = unsafe { GetTickCount64() };
                PET.with(|slot| {
                    if let Ok(mut g) = slot.try_borrow_mut()
                        && let Some(rt) = g.as_mut()
                    {
                        if let Some((lx, ly)) = rt.last_drag_pt {
                            let dt = now_ms.saturating_sub(rt.last_drag_ms).max(8) as f32 / 24.0;
                            rt.vel_x = ((nx + rt.drag_off.0 - lx) as f32 / dt).clamp(-26.0, 26.0);
                            rt.vel_y = ((ny + rt.drag_off.1 - ly) as f32 / dt).clamp(-22.0, 22.0);
                        }
                        rt.last_drag_pt = Some((nx + rt.drag_off.0, ny + rt.drag_off.1));
                        rt.last_drag_ms = now_ms;
                        rt.pos_x = nx as f32;
                        rt.pos_y = ny as f32;
                    }
                });
                unsafe {
                    let _ = SetWindowPos(hwnd, None, nx, ny, 0, 0, SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE);
                }
            }
            LRESULT(0)
        }
        WM_LBUTTONUP => {
            unsafe { let _ = ReleaseCapture(); }
            let now_ms = unsafe { GetTickCount64() };
            PET.with(|slot| {
                if let Ok(mut g) = slot.try_borrow_mut()
                    && let Some(rt) = g.as_mut()
                {
                    rt.dragging = false;
                    // Ignore stale velocity if user paused before releasing.
                    if now_ms.saturating_sub(rt.last_drag_ms) > 120 || (rt.vel_x.abs() < 4.5 && rt.vel_y.abs() < 4.5) {
                        rt.vel_x = 0.0;
                        rt.vel_y = 0.0;
                        rt.pose = OnekoPose::Idle;
                    } else {
                        rt.pose = OnekoPose::Alert;
                        rt.bubbles.push(Bubble { kind: BubbleKind::Bang, x_off: 0.0, life: 0, max_life: 22 });
                    }
                    rt.last_drag_pt = None;
                }
            });
            LRESULT(0)
        }
        WM_LBUTTONDBLCLK => {
            trigger_reaction("happy");
            LRESULT(0)
        }
        WM_RBUTTONUP => {
            show_menu(hwnd);
            LRESULT(0)
        }
        _ => unsafe { DefWindowProcW(hwnd, msg, wp, lp) },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pet_states_cover_all_nine_codex_rows() {
        assert_eq!(PetState::Idle.row(), 0);
        assert_eq!(PetState::Running.row(), 7);
        assert_eq!(PetState::Review.row(), 8);
        assert!(PetState::Idle.frame_count() <= 8);
    }

    #[test]
    fn bundled_oneko_sheets_are_valid_pngs() {
        assert_eq!(BUILTIN_PETS.len(), 13);
        for p in BUILTIN_PETS {
            assert!(p.bytes.starts_with(b"\x89PNG"), "{} must be valid PNG", p.id);
        }
    }

    #[test]
    fn eight_direction_pose_mapping() {
        assert_eq!(dir_pose(0.0, -50.0), OnekoPose::N);
        assert_eq!(dir_pose(50.0, -50.0), OnekoPose::NE);
        assert_eq!(dir_pose(50.0, 0.0), OnekoPose::E);
        assert_eq!(dir_pose(-50.0, 50.0), OnekoPose::SW);
    }

    #[test]
    fn pet_scales_cleanly_across_dpis() {
        assert_eq!(pet_px_for_dpi(96), 64);
        assert_eq!(pet_px_for_dpi(120), 80);
        assert_eq!(pet_px_for_dpi(144), 96);
        assert_eq!(pet_px_for_dpi(192), 128);
        assert_eq!(pet_px_for_dpi(288), 128);
    }

    #[test]
    fn stamp_bubble_draws_non_empty_pixels() {
        let mut buf = vec![0u8; 64 * 64 * 4];
        stamp_bubble(&mut buf, 64, &Bubble { kind: BubbleKind::Heart, x_off: 0.0, life: 0, max_life: 24 });
        assert!(buf.chunks_exact(4).any(|px| px[3] > 0));
    }
}
