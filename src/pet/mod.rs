//! Optional Floating `FiNotch Pip` Companion (Hybrid lazy engine).
//!
//! - When `island.pip_mode != PipMode::Floating`, zero windows, zero threads,
//!   zero timers, and zero bitmaps are allocated (`~0 MB` extra idle RAM).
//! - Built-in companion is FiNotch's original glass-eared `Pip` vector (`0 KB`).
//! - External optional `petdex.dev` / Codex `8×9` sprite sheets can be dropped
//!   at `data\pets\active.png` (loaded only when Floating mode turns on).
//!
//! Animation state model and physics thresholds adapted from the MIT-licensed
//! `crafter-station/petdex` crate (`petdex-core` / `petdex-windows`).

use std::cell::RefCell;
use std::path::PathBuf;
use std::sync::Once;
use std::sync::atomic::{AtomicIsize, Ordering};

use windows::Win32::Foundation::{COLORREF, HWND, LPARAM, LRESULT, POINT, RECT, SIZE, WPARAM};
use windows::Win32::Graphics::Gdi::{
    AC_SRC_ALPHA, AC_SRC_OVER, BI_RGB, BITMAPINFO, BITMAPINFOHEADER, BLENDFUNCTION, CreateCompatibleDC,
    CreateDIBSection, DIB_RGB_COLORS, DeleteDC, DeleteObject, SelectObject,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::SystemInformation::GetTickCount64;
use windows::Win32::UI::Input::KeyboardAndMouse::{ReleaseCapture, SetCapture};
use windows::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreatePopupMenu, CreateWindowExW, DefWindowProcW, DestroyMenu, DestroyWindow,
    GetCursorPos, GetWindowRect, IDC_HAND, KillTimer, LoadCursorW, MF_STRING, PostMessageW,
    RegisterClassExW, SW_SHOWNOACTIVATE, SWP_NOACTIVATE, SWP_NOSIZE, SWP_NOZORDER, SetTimer,
    SetWindowPos, ShowWindow, SystemParametersInfoW, TPM_RETURNCMD, TPM_RIGHTBUTTON, TrackPopupMenu,
    ULW_ALPHA, UpdateLayeredWindow, WM_LBUTTONDBLCLK, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MOUSEMOVE,
    WM_RBUTTONUP, WM_TIMER, WNDCLASSEXW, WS_EX_LAYERED, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW,
    WS_EX_TOPMOST, WS_POPUP, SPI_GETWORKAREA,
};
use windows::core::{PCWSTR, w};

use crate::config::{Rgba, data_dir};
use crate::events::WM_APP_SHOW;

pub const CLASS: PCWSTR = w!("FiNotchPet");
const PET_SIZE: i32 = 96;
const TIMER_FRAME: usize = 1;
const FRAME_MS: u32 = 80;

const MENU_RETURN: u32 = 1;
const MENU_FOLDER: u32 = 2;
const MENU_HIDE: u32 = 3;
const MENU_MODE_FOLLOW: u32 = 10;
const MENU_MODE_ROAM: u32 = 11;
const MENU_MODE_STAY: u32 = 12;
const MENU_MODE_SLEEP: u32 = 13;
const MENU_COAT_GLASS: u32 = 20;
const MENU_COAT_BLACK: u32 = 21;
const MENU_COAT_WHITE: u32 = 22;
const MENU_COAT_ORANGE: u32 = 23;
const MENU_COAT_TUXEDO: u32 = 24;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PetBehavior {
    #[default]
    Follow,
    Roam,
    Stay,
    Sleep,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CatCoat {
    #[default]
    Glass,
    Black,
    White,
    Orange,
    Tuxedo,
}

impl CatCoat {
    fn palette(self, accent: Rgba) -> ((u8, u8, u8, u8), (u8, u8, u8, u8), (u8, u8, u8)) {
        match self {
            CatCoat::Glass => ((24, 26, 32, 224), (240, 244, 250, 175), (245, 247, 250)),
            CatCoat::Black => ((16, 17, 20, 248), (110, 114, 124, 180), (accent.0, accent.1, accent.2)),
            CatCoat::White => ((244, 245, 248, 246), (170, 176, 188, 190), (28, 32, 40)),
            CatCoat::Orange => ((232, 146, 70, 246), (255, 214, 168, 200), (36, 26, 20)),
            CatCoat::Tuxedo => ((20, 22, 28, 246), (245, 247, 250, 220), (245, 247, 250)),
        }
    }
}

/// 9-row Codex / `petdex.dev` animation states (MIT `crafter-station/petdex`).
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

/// Decoded premultiplied-BGRA sprite sheet (`8×9` standard Codex / `petdex.dev` atlas).
struct SpriteAtlas {
    pbgra: Vec<u8>,
    width: u32,
    height: u32,
    cols: usize,
    rows: usize,
}

impl SpriteAtlas {
    fn load_optional() -> Option<Self> {
        let path = pets_dir().join("active.png");
        let bytes = std::fs::read(path).ok()?;
        let (width, height, pbgra) = crate::render::image::decode_pixels(&bytes, 2048).ok()?;
        if width < 8 || height < 9 {
            return None;
        }
        Some(Self { pbgra, width, height, cols: 8, rows: 9 })
    }

    fn blit_frame(&self, dst: &mut [u8], dst_w: usize, dst_h: usize, state: PetState, frame: usize) {
        let row = state.row().min(self.rows - 1);
        let col = (frame % state.frame_count()).min(self.cols - 1);
        let cw = (self.width as usize) / self.cols;
        let ch = (self.height as usize) / self.rows;
        if cw == 0 || ch == 0 {
            return;
        }
        let ox = col * cw;
        let oy = row * ch;
        let sw = self.width as usize;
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

/// Renders FiNotch's original glass-cat `Pip` vector directly into premultiplied BGRA (`0 KB` asset).
fn draw_pip_bgra(buf: &mut [u8], w: i32, h: i32, state: PetState, frame: usize, accent: Rgba, coat: CatCoat, sleeping: bool) {
    buf.fill(0);
    let wf = w as f32;
    let hf = h as f32;
    let bob = if sleeping {
        (frame as f32 * 0.08).sin() * 0.8
    } else {
        match state {
            PetState::Jumping => -5.0 * ((frame as f32) * 0.9).sin().abs(),
            PetState::Running | PetState::RunningLeft | PetState::RunningRight => -2.8 * ((frame as f32) * 1.4).sin().abs(),
            _ => (frame as f32 * 0.14).sin() * 1.6,
        }
    };
    let happy = !sleeping && matches!(state, PetState::Waving | PetState::Review | PetState::Jumping);
    let working = !sleeping && matches!(state, PetState::Running | PetState::Waiting);
    let blink = !sleeping && state == PetState::Idle && (frame % 44 >= 42);
    let gaze: f32 = match state {
        PetState::RunningLeft => -3.5,
        PetState::RunningRight => 3.5,
        _ => 0.0,
    };
    let ((fr, fg, fb, fa), (rr, rg, rb, ra), default_eye) = coat.palette(accent);

    let set_px = |buf: &mut [u8], x: i32, y: i32, r: u8, g: u8, b: u8, a: u8| {
        if x < 0 || y < 0 || x >= w || y >= h || a == 0 {
            return;
        }
        let i = ((y * w + x) * 4) as usize;
        let sa = a as u32;
        let da = buf[i + 3] as u32;
        let inv = 255 - sa;
        let pb = ((b as u32 * sa) / 255) + (buf[i] as u32 * inv) / 255;
        let pg = ((g as u32 * sa) / 255) + (buf[i + 1] as u32 * inv) / 255;
        let pr = ((r as u32 * sa) / 255) + (buf[i + 2] as u32 * inv) / 255;
        let oa = sa + (da * inv) / 255;
        buf[i] = pb.min(255) as u8;
        buf[i + 1] = pg.min(255) as u8;
        buf[i + 2] = pr.min(255) as u8;
        buf[i + 3] = oa.min(255) as u8;
    };

    // Soft rounded glass body + rounded cat ears (signed distance approximation).
    let cx = wf * 0.5;
    let cy = hf * 0.54 + bob;
    for y in 0..h {
        for x in 0..w {
            let px = x as f32 + 0.5;
            let py = y as f32 + 0.5;
            // Shadow ellipse beneath Pip
            let sdx = (px - cx) / 24.0;
            let sdy = (py - (hf * 0.84)) / 5.5;
            let sd = sdx * sdx + sdy * sdy;
            if sd < 1.0 {
                let sa = ((1.0 - sd) * 72.0) as u8;
                set_px(buf, x, y, 0, 0, 0, sa);
            }
            // Body ellipse
            let bx = (px - cx) / 29.0;
            let by = (py - cy) / 23.0;
            let body_d = (bx * bx + by * by).sqrt();
            // Left ear triangle-rounded cone
            let le_x = (px - (cx - 17.0)) / 9.5;
            let le_y = (py - (cy - 19.0)) / 12.5;
            let le_d = (le_x * le_x + le_y * le_y).sqrt() + (py - (cy - 30.0)).max(0.0) * 0.01;
            // Right ear
            let re_x = (px - (cx + 17.0)) / 9.5;
            let re_y = (py - (cy - 19.0)) / 12.5;
            let re_d = (re_x * re_x + re_y * re_y).sqrt() + (py - (cy - 30.0)).max(0.0) * 0.01;
            let d = body_d.min(le_d).min(re_d);
            if d < 1.0 {
                let rim = d > 0.90;
                if rim {
                    set_px(buf, x, y, rr, rg, rb, ra);
                } else if coat == CatCoat::Tuxedo && py > cy + 6.0 && (px - cx).abs() < 11.0 {
                    set_px(buf, x, y, 245, 247, 250, 245);
                } else {
                    set_px(buf, x, y, fr, fg, fb, fa);
                }
            }
        }
    }

    // Eyes & tiny cat mouth
    let (er, eg, eb) = if working { (accent.0, accent.1, accent.2) } else { default_eye };
    let eye_lx = cx - 10.5 + gaze;
    let eye_rx = cx + 10.5 + gaze;
    let eye_y = cy - 2.0;

    if sleeping {
        for x in ((eye_lx - 4.0) as i32)..=((eye_lx + 4.0) as i32) {
            set_px(buf, x, eye_y as i32 + 2, er, eg, eb, 210);
            set_px(buf, x, eye_y as i32 + 3, er, eg, eb, 210);
        }
        for x in ((eye_rx - 4.0) as i32)..=((eye_rx + 4.0) as i32) {
            set_px(buf, x, eye_y as i32 + 2, er, eg, eb, 210);
            set_px(buf, x, eye_y as i32 + 3, er, eg, eb, 210);
        }
    } else if happy {
        // Expressive `^ ^` eyes
        for off in -5..=5 {
            let fx = off as f32;
            let dy = -5.5 + fx.abs() * 1.1;
            for t in 0..3 {
                set_px(buf, (eye_lx + fx) as i32, (eye_y + dy + t as f32) as i32, er, eg, eb, 255);
                set_px(buf, (eye_rx + fx) as i32, (eye_y + dy + t as f32) as i32, er, eg, eb, 255);
            }
        }
    } else if state == PetState::Failed {
        // `x x` eyes
        for off in -4..=4 {
            set_px(buf, (eye_lx + off as f32) as i32, (eye_y + off as f32) as i32, 255, 110, 110, 255);
            set_px(buf, (eye_lx + off as f32) as i32, (eye_y - off as f32) as i32, 255, 110, 110, 255);
            set_px(buf, (eye_rx + off as f32) as i32, (eye_y + off as f32) as i32, 255, 110, 110, 255);
            set_px(buf, (eye_rx + off as f32) as i32, (eye_y - off as f32) as i32, 255, 110, 110, 255);
        }
    } else {
        let eh = if blink { 1.6 } else { 7.0 };
        for y in ((eye_y - eh) as i32)..=((eye_y + eh) as i32) {
            for x in ((eye_lx - 3.2) as i32)..=((eye_lx + 3.2) as i32) {
                set_px(buf, x, y, er, eg, eb, 255);
            }
            for x in ((eye_rx - 3.2) as i32)..=((eye_rx + 3.2) as i32) {
                set_px(buf, x, y, er, eg, eb, 255);
            }
        }
    }
    // Tiny horizontal pill mouth
    let my = (cy + 10.5) as i32;
    for y in my..=(my + 2) {
        for x in ((cx - 5.0) as i32)..=((cx + 5.0) as i32) {
            set_px(buf, x, y, er, eg, eb, 180);
        }
    }
}

struct PetRuntime {
    hwnd: HWND,
    owner: isize,
    state: PetState,
    behavior: PetBehavior,
    coat: CatCoat,
    roam_dir: f32,
    pos_x: f32,
    pos_y: f32,
    happy_until: u64,
    frame: usize,
    dragging: bool,
    drag_off: (i32, i32),
    accent: Rgba,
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

fn work_area() -> RECT {
    let mut r = RECT { left: 0, top: 0, right: 1280, bottom: 720 };
    unsafe {
        let _ = SystemParametersInfoW(SPI_GETWORKAREA, 0, Some((&mut r as *mut RECT).cast()), Default::default());
    }
    r
}

pub fn ensure_started(owner: HWND, accent: Rgba) {
    if PET_HWND.load(Ordering::Relaxed) != 0 {
        return;
    }
    register_class();
    let wa = work_area();
    let x = wa.right - PET_SIZE - 28;
    let y = wa.bottom - PET_SIZE - 12;
    let inst = unsafe { GetModuleHandleW(None).unwrap_or_default() };
    let Ok(hwnd) = (unsafe {
        CreateWindowExW(
            WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
            CLASS,
            w!("FiNotch Pip"),
            WS_POPUP,
            x,
            y,
            PET_SIZE,
            PET_SIZE,
            None,
            None,
            Some(inst.into()),
            None,
        )
    }) else {
        return;
    };
    PET_HWND.store(hwnd.0 as isize, Ordering::Relaxed);
    let rt = PetRuntime {
        hwnd,
        owner: owner.0 as isize,
        state: PetState::Idle,
        behavior: PetBehavior::Follow,
        coat: CatCoat::Glass,
        roam_dir: 1.0,
        pos_x: x as f32,
        pos_y: y as f32,
        happy_until: 0,
        frame: 0,
        dragging: false,
        drag_off: (0, 0),
        accent,
        atlas: SpriteAtlas::load_optional(),
        buf: vec![0u8; (PET_SIZE * PET_SIZE * 4) as usize],
    };
    PET.with(|slot| *slot.borrow_mut() = Some(rt));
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
    PET.with(|slot| *slot.borrow_mut() = None);
}

pub fn set_state(state: PetState, hold_ms: u64) {
    if PET_HWND.load(Ordering::Relaxed) == 0 {
        return;
    }
    PET.with(|slot| {
        if let Some(rt) = slot.borrow_mut().as_mut() {
            rt.state = state;
            if hold_ms > 0 {
                rt.happy_until = unsafe { GetTickCount64() }.saturating_add(hold_ms);
            }
        }
    });
    render_now();
}

fn render_now() {
    PET.with(|slot| {
        let mut guard = slot.borrow_mut();
        let Some(rt) = guard.as_mut() else { return };
        if let Some(atlas) = &rt.atlas {
            atlas.blit_frame(&mut rt.buf, PET_SIZE as usize, PET_SIZE as usize, rt.state, rt.frame);
        } else {
            let sleeping = rt.behavior == PetBehavior::Sleep;
            draw_pip_bgra(&mut rt.buf, PET_SIZE, PET_SIZE, rt.state, rt.frame, rt.accent, rt.coat, sleeping);
        }
        unsafe {
            let mem_dc = CreateCompatibleDC(None);
            let bmi = BITMAPINFO {
                bmiHeader: BITMAPINFOHEADER {
                    biSize: size_of::<BITMAPINFOHEADER>() as u32,
                    biWidth: PET_SIZE,
                    biHeight: -PET_SIZE, // top-down DIB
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
                std::ptr::copy_nonoverlapping(rt.buf.as_ptr(), bits.cast::<u8>(), rt.buf.len());
            }
            let old = SelectObject(mem_dc, bmp.into());
            let mut win_r = RECT::default();
            let _ = GetWindowRect(rt.hwnd, &mut win_r);
            let dst = POINT { x: win_r.left, y: win_r.top };
            let src = POINT { x: 0, y: 0 };
            let sz = SIZE { cx: PET_SIZE, cy: PET_SIZE };
            let blend = BLENDFUNCTION { BlendOp: AC_SRC_OVER as u8, BlendFlags: 0, SourceConstantAlpha: 255, AlphaFormat: AC_SRC_ALPHA as u8 };
            let _ = UpdateLayeredWindow(rt.hwnd, None, Some(&dst), Some(&sz), Some(mem_dc), Some(&src), COLORREF(0), Some(&blend), ULW_ALPHA);
            SelectObject(mem_dc, old);
            let _ = DeleteObject(bmp.into());
            let _ = DeleteDC(mem_dc);
        }
    });
}

fn show_menu(hwnd: HWND) {
    unsafe {
        let Ok(menu) = CreatePopupMenu() else { return };
        let _ = AppendMenuW(menu, MF_STRING, MENU_MODE_FOLLOW as usize, w!("Mode: Follow cursor"));
        let _ = AppendMenuW(menu, MF_STRING, MENU_MODE_ROAM as usize, w!("Mode: Roam"));
        let _ = AppendMenuW(menu, MF_STRING, MENU_MODE_STAY as usize, w!("Mode: Stay"));
        let _ = AppendMenuW(menu, MF_STRING, MENU_MODE_SLEEP as usize, w!("Mode: Sleep"));
        let _ = AppendMenuW(menu, windows::Win32::UI::WindowsAndMessaging::MF_SEPARATOR, 0, PCWSTR::null());
        let _ = AppendMenuW(menu, MF_STRING, MENU_COAT_GLASS as usize, w!("Coat: Glass"));
        let _ = AppendMenuW(menu, MF_STRING, MENU_COAT_BLACK as usize, w!("Coat: Black"));
        let _ = AppendMenuW(menu, MF_STRING, MENU_COAT_WHITE as usize, w!("Coat: White"));
        let _ = AppendMenuW(menu, MF_STRING, MENU_COAT_ORANGE as usize, w!("Coat: Orange (Oren)"));
        let _ = AppendMenuW(menu, MF_STRING, MENU_COAT_TUXEDO as usize, w!("Coat: Tuxedo"));
        let _ = AppendMenuW(menu, windows::Win32::UI::WindowsAndMessaging::MF_SEPARATOR, 0, PCWSTR::null());
        let _ = AppendMenuW(menu, MF_STRING, MENU_RETURN as usize, w!("Return cat to notch"));
        let _ = AppendMenuW(menu, MF_STRING, MENU_FOLDER as usize, w!("Open pets folder (data\\pets)"));
        let _ = AppendMenuW(menu, MF_STRING, MENU_HIDE as usize, w!("Hide cat"));
        let mut pt = POINT::default();
        let _ = GetCursorPos(&mut pt);
        let cmd = TrackPopupMenu(menu, TPM_RIGHTBUTTON | TPM_RETURNCMD, pt.x, pt.y, Some(0), hwnd, None).0 as u32;
        let _ = DestroyMenu(menu);
        match cmd {
            MENU_MODE_FOLLOW => set_behavior(PetBehavior::Follow),
            MENU_MODE_ROAM => set_behavior(PetBehavior::Roam),
            MENU_MODE_STAY => set_behavior(PetBehavior::Stay),
            MENU_MODE_SLEEP => set_behavior(PetBehavior::Sleep),
            MENU_COAT_GLASS => set_coat(CatCoat::Glass),
            MENU_COAT_BLACK => set_coat(CatCoat::Black),
            MENU_COAT_WHITE => set_coat(CatCoat::White),
            MENU_COAT_ORANGE => set_coat(CatCoat::Orange),
            MENU_COAT_TUXEDO => set_coat(CatCoat::Tuxedo),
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

pub fn apply_config(behavior: &str, coat: &str) {
    let b = match behavior.trim().to_ascii_lowercase().as_str() {
        "roam" => PetBehavior::Roam,
        "stay" => PetBehavior::Stay,
        "sleep" => PetBehavior::Sleep,
        _ => PetBehavior::Follow,
    };
    let c = match coat.trim().to_ascii_lowercase().as_str() {
        "black" => CatCoat::Black,
        "white" => CatCoat::White,
        "orange" | "oren" => CatCoat::Orange,
        "tuxedo" => CatCoat::Tuxedo,
        _ => CatCoat::Glass,
    };
    PET.with(|slot| {
        if let Some(rt) = slot.borrow_mut().as_mut() {
            rt.behavior = b;
            rt.coat = c;
            if b != PetBehavior::Sleep && matches!(rt.state, PetState::Idle | PetState::RunningLeft | PetState::RunningRight) {
                rt.state = PetState::Idle;
            }
        }
    });
    if PET_HWND.load(Ordering::Relaxed) != 0 {
        render_now();
    }
}

fn set_behavior(b: PetBehavior) {
    PET.with(|slot| {
        if let Some(rt) = slot.borrow_mut().as_mut() {
            rt.behavior = b;
            if b != PetBehavior::Sleep {
                rt.state = PetState::Idle;
            }
        }
    });
    render_now();
}

fn set_coat(c: CatCoat) {
    PET.with(|slot| {
        if let Some(rt) = slot.borrow_mut().as_mut() {
            rt.coat = c;
        }
    });
    render_now();
}

fn notify_owner() {
    PET.with(|slot| {
        if let Some(rt) = slot.borrow().as_ref() {
            unsafe {
                let _ = PostMessageW(Some(HWND(rt.owner as *mut _)), WM_APP_SHOW, WPARAM(0), LPARAM(0));
            }
        }
    });
}

unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_TIMER if wp.0 == TIMER_FRAME => {
            let move_to = PET.with(|slot| {
                let mut guard = slot.borrow_mut();
                let rt = guard.as_mut()?;
                rt.frame = rt.frame.wrapping_add(1);
                if rt.happy_until > 0 && unsafe { GetTickCount64() } >= rt.happy_until {
                    rt.happy_until = 0;
                    rt.state = PetState::Idle;
                }
                if rt.dragging {
                    return None;
                }
                let wa = work_area();
                let max_x = (wa.right - PET_SIZE) as f32;
                let max_y = (wa.bottom - PET_SIZE) as f32;
                match rt.behavior {
                    PetBehavior::Follow => {
                        let mut pt = POINT::default();
                        unsafe { let _ = GetCursorPos(&mut pt); }
                        let tx = (pt.x as f32 - PET_SIZE as f32 * 0.5).clamp(wa.left as f32, max_x);
                        let ty = (pt.y as f32 - PET_SIZE as f32 * 0.5 + 48.0).clamp(wa.top as f32, max_y);
                        let dx = tx - rt.pos_x;
                        let dy = ty - rt.pos_y;
                        let dist = (dx * dx + dy * dy).sqrt();
                        if dist > 42.0 {
                            let step = (dist * 0.14).clamp(1.8, 13.0);
                            rt.pos_x = (rt.pos_x + (dx / dist) * step).clamp(wa.left as f32, max_x);
                            rt.pos_y = (rt.pos_y + (dy / dist) * step).clamp(wa.top as f32, max_y);
                            if rt.happy_until == 0 {
                                rt.state = if dx < -2.0 { PetState::RunningLeft } else { PetState::RunningRight };
                            }
                            return Some((rt.pos_x.round() as i32, rt.pos_y.round() as i32));
                        } else if rt.happy_until == 0 {
                            rt.state = PetState::Idle;
                        }
                    }
                    PetBehavior::Roam => {
                        let nx = rt.pos_x + rt.roam_dir * 2.2;
                        if nx <= wa.left as f32 {
                            rt.roam_dir = 1.0;
                        } else if nx >= max_x {
                            rt.roam_dir = -1.0;
                        }
                        rt.pos_x = nx.clamp(wa.left as f32, max_x);
                        rt.pos_y = max_y - 10.0;
                        if rt.happy_until == 0 {
                            rt.state = if rt.roam_dir < 0.0 { PetState::RunningLeft } else { PetState::RunningRight };
                        }
                        return Some((rt.pos_x.round() as i32, rt.pos_y.round() as i32));
                    }
                    PetBehavior::Stay | PetBehavior::Sleep => {}
                }
                None
            });
            if let Some((nx, ny)) = move_to {
                unsafe {
                    let _ = SetWindowPos(hwnd, None, nx, ny, 0, 0, SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE);
                }
            }
            render_now();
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
                if let Some(rt) = slot.borrow_mut().as_mut() {
                    rt.dragging = true;
                    rt.drag_off = (pt.x - wr.left, pt.y - wr.top);
                    rt.state = PetState::Jumping;
                }
            });
            LRESULT(0)
        }
        WM_MOUSEMOVE => {
            let pos = PET.with(|slot| {
                let guard = slot.borrow();
                let rt = guard.as_ref()?;
                if !rt.dragging {
                    return None;
                }
                let mut pt = POINT::default();
                unsafe { let _ = GetCursorPos(&mut pt); }
                let wa = work_area();
                let nx = (pt.x - rt.drag_off.0).clamp(wa.left, wa.right - PET_SIZE);
                let ny = (pt.y - rt.drag_off.1).clamp(wa.top, wa.bottom - PET_SIZE);
                Some((nx, ny))
            });
            if let Some((nx, ny)) = pos {
                PET.with(|slot| {
                    if let Some(rt) = slot.borrow_mut().as_mut() {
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
            PET.with(|slot| {
                if let Some(rt) = slot.borrow_mut().as_mut() {
                    rt.dragging = false;
                    rt.state = PetState::Idle;
                }
            });
            LRESULT(0)
        }
        WM_LBUTTONDBLCLK => {
            notify_owner();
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
    fn builtin_pip_vector_renders_transparent_bgra() {
        let mut buf = vec![0u8; (PET_SIZE * PET_SIZE * 4) as usize];
        draw_pip_bgra(&mut buf, PET_SIZE, PET_SIZE, PetState::Waving, 0, Rgba(245, 247, 250, 255), CatCoat::Glass, false);
        assert_eq!(buf[3], 0, "top-left corner must remain fully transparent");
        let opaque = buf.chunks_exact(4).filter(|px| px[3] > 180).count();
        assert!(opaque > 800, "expected solid Pip cat silhouette pixels, got {opaque}");
    }
}
