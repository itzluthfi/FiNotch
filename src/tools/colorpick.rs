//! Screen colour picker (Chrome EyeDropper-style live magnifying loupe ring)
//! and CSS colour format helpers. Zero extra crates, zero WebView.

use std::sync::atomic::{AtomicIsize, Ordering};
use std::sync::{Mutex, Once};

use windows::Win32::Foundation::{COLORREF, HWND, LPARAM, LRESULT, POINT, SIZE, WPARAM};
use windows::Win32::Graphics::Gdi::{
    AC_SRC_ALPHA, AC_SRC_OVER, BI_RGB, BITMAPINFO, BITMAPINFOHEADER, BLENDFUNCTION,
    CreateCompatibleDC, CreateDIBSection, DIB_RGB_COLORS, DeleteDC, DeleteObject, GetDC,
    GetPixel, ReleaseDC, SelectObject,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Input::KeyboardAndMouse::VK_ESCAPE;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, GetCursorPos, GetSystemMetrics, IDC_CROSS,
    KillTimer, LWA_ALPHA, LoadCursorW, RegisterClassExW, SM_CXVIRTUALSCREEN, SM_CYVIRTUALSCREEN,
    SM_XVIRTUALSCREEN, SM_YVIRTUALSCREEN, SW_HIDE, SW_SHOW, SW_SHOWNOACTIVATE,
    SetForegroundWindow, SetLayeredWindowAttributes, SetTimer, ShowWindow, ULW_ALPHA,
    UpdateLayeredWindow, WM_KEYDOWN, WM_LBUTTONDOWN, WM_RBUTTONUP, WM_TIMER, WNDCLASSEXW,
    WS_EX_LAYERED, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_EX_TRANSPARENT, WS_POPUP,
};
use windows::core::{PCWSTR, w};

use crate::events::{AppEvent, EventSender};
use crate::mcp::McpCommand;

const PICKER_CLASS: PCWSTR = w!("FiNotchColorPick");
const LOUPE_CLASS: PCWSTR = w!("FiNotchColorLoupe");
const LOUPE_SIDE: i32 = 128;
const GRID_CELLS: i32 = 9; // 9x9 magnified pixel grid
const CELL_PX: i32 = 10; // 90x90 grid inside 128x128 loupe
const TIMER_LOUPE: usize = 1;

static PICKER_HWND: AtomicIsize = AtomicIsize::new(0);
static LOUPE_HWND: AtomicIsize = AtomicIsize::new(0);
static PICKER_TX: Mutex<Option<EventSender>> = Mutex::new(None);
static REGISTER_PICKER: Once = Once::new();

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Rgb {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Rgb {
    pub fn hex(self) -> String {
        format!("#{:02X}{:02X}{:02X}", self.r, self.g, self.b)
    }

    pub fn css_rgb(self) -> String {
        format!("rgb({}, {}, {})", self.r, self.g, self.b)
    }

    pub fn css_hsl(self) -> String {
        let (r, g, b) = (f32::from(self.r) / 255.0, f32::from(self.g) / 255.0, f32::from(self.b) / 255.0);
        let max = r.max(g).max(b);
        let min = r.min(g).min(b);
        let d = max - min;
        let l = (max + min) / 2.0;
        let s = if d == 0.0 {
            0.0
        } else {
            d / (1.0 - (2.0 * l - 1.0).abs())
        };
        let h = if d == 0.0 {
            0.0
        } else if (max - r).abs() < f32::EPSILON {
            60.0 * (((g - b) / d).rem_euclid(6.0))
        } else if (max - g).abs() < f32::EPSILON {
            60.0 * ((b - r) / d + 2.0)
        } else {
            60.0 * ((r - g) / d + 4.0)
        };
        format!("hsl({}, {}%, {}%)", h.round() as u16 % 360, (s * 100.0).round() as u8, (l * 100.0).round() as u8)
    }
}

/// Samples the pixel currently under the pointer across the desktop.
pub fn sample_cursor() -> Option<Rgb> {
    unsafe {
        let mut pt = POINT::default();
        GetCursorPos(&mut pt).ok()?;
        let dc = GetDC(None);
        if dc.is_invalid() {
            return None;
        }
        let color = GetPixel(dc, pt.x, pt.y);
        ReleaseDC(None, dc);
        if color.0 == u32::MAX {
            return None;
        }
        Some(Rgb {
            r: (color.0 & 0xFF) as u8,
            g: ((color.0 >> 8) & 0xFF) as u8,
            b: ((color.0 >> 16) & 0xFF) as u8,
        })
    }
}

fn colorref_rgb(c: u32) -> (u8, u8, u8) {
    ((c & 0xFF) as u8, ((c >> 8) & 0xFF) as u8, ((c >> 16) & 0xFF) as u8)
}

fn draw_loupe() {
    let raw = LOUPE_HWND.load(Ordering::Relaxed);
    if raw == 0 {
        return;
    }
    let hwnd = HWND(raw as *mut _);
    unsafe {
        let mut pt = POINT::default();
        if GetCursorPos(&mut pt).is_err() {
            return;
        }
        let dc = GetDC(None);
        if dc.is_invalid() {
            return;
        }
        // Sample 9x9 patch centered at cursor.
        let half = GRID_CELLS / 2;
        let mut patch = [[(24u8, 24u8, 28u8); GRID_CELLS as usize]; GRID_CELLS as usize];
        for dy in -half..=half {
            for dx in -half..=half {
                let c = GetPixel(dc, pt.x + dx, pt.y + dy);
                if c.0 != u32::MAX {
                    patch[(dy + half) as usize][(dx + half) as usize] = colorref_rgb(c.0);
                }
            }
        }
        ReleaseDC(None, dc);

        let center = patch[half as usize][half as usize];
        let side = LOUPE_SIDE as usize;
        let mut buf = vec![0u8; side * side * 4];
        let cx = side as f32 / 2.0;
        let cy = side as f32 / 2.0;
        let outer_r = 52.0f32;
        let ring_r = 46.0f32;
        let grid_origin = (side as i32 - GRID_CELLS * CELL_PX) / 2;

        // Render circular magnifying loupe + live color outer ring + center target box.
        for y in 0..side {
            for x in 0..side {
                let dx = x as f32 + 0.5 - cx;
                let dy = y as f32 + 0.5 - cy;
                let dist = (dx * dx + dy * dy).sqrt();
                let di = (y * side + x) * 4;
                if dist <= ring_r {
                    // Magnified pixel grid cell
                    let gx = (x as i32 - grid_origin).div_euclid(CELL_PX).clamp(0, GRID_CELLS - 1) as usize;
                    let gy = (y as i32 - grid_origin).div_euclid(CELL_PX).clamp(0, GRID_CELLS - 1) as usize;
                    let lx = (x as i32 - grid_origin).rem_euclid(CELL_PX);
                    let ly = (y as i32 - grid_origin).rem_euclid(CELL_PX);
                    let is_center = gx == half as usize && gy == half as usize;
                    let (mut r, mut g, mut b) = patch[gy][gx];
                    // Crisp subtle grid lines
                    if lx == 0 || ly == 0 {
                        r = r.saturating_add(14);
                        g = g.saturating_add(14);
                        b = b.saturating_add(14);
                    }
                    // Highlight center target pixel box
                    if is_center && (lx <= 1 || lx >= CELL_PX - 2 || ly <= 1 || ly >= CELL_PX - 2) {
                        let lum = 0.299 * center.0 as f32 + 0.587 * center.1 as f32 + 0.114 * center.2 as f32;
                        if lum > 140.0 {
                            (r, g, b) = (0x10, 0x12, 0x18);
                        } else {
                            (r, g, b) = (0xFF, 0xFF, 0xFF);
                        }
                    }
                    buf[di] = b;
                    buf[di + 1] = g;
                    buf[di + 2] = r;
                    buf[di + 3] = 0xFF;
                } else if dist <= outer_r {
                    // Live picked-color bezel ring with thin crisp inner/outer contrast rim
                    if dist <= ring_r + 1.4 || dist >= outer_r - 1.3 {
                        buf[di] = 0xFF;
                        buf[di + 1] = 0xFF;
                        buf[di + 2] = 0xFF;
                        buf[di + 3] = 0xF0;
                    } else {
                        buf[di] = center.2;
                        buf[di + 1] = center.1;
                        buf[di + 2] = center.0;
                        buf[di + 3] = 0xFF;
                    }
                } else if dist <= outer_r + 4.0 {
                    // Soft ambient shadow
                    let a = ((1.0 - (dist - outer_r) / 4.0) * 90.0).round() as u8;
                    buf[di] = 0;
                    buf[di + 1] = 0;
                    buf[di + 2] = 0;
                    buf[di + 3] = a;
                }
            }
        }

        // Draw crisp bottom hex badge directly inside the lower margin of the loupe.
        let hex_str = Rgb { r: center.0, g: center.1, b: center.2 }.hex();
        let pill_x = (side as i32 - 74) / 2;
        let pill_y = side as i32 - 22;
        for py in pill_y..pill_y + 18 {
            for px in pill_x..pill_x + 74 {
                if px >= 0 && py >= 0 && (px as usize) < side && (py as usize) < side {
                    let di = (py as usize * side + px as usize) * 4;
                    buf[di] = 0x1E;
                    buf[di + 1] = 0x18;
                    buf[di + 2] = 0x14;
                    buf[di + 3] = 0xEB;
                }
            }
        }
        stamp_hex_text(&mut buf, side, pill_x + 7, pill_y + 5, &hex_str);

        // Smart edge-aware position right beside cursor (never hides the pixel under cursor!).
        let vx = GetSystemMetrics(SM_XVIRTUALSCREEN);
        let vy = GetSystemMetrics(SM_YVIRTUALSCREEN);
        let vw = GetSystemMetrics(SM_CXVIRTUALSCREEN);
        let vh = GetSystemMetrics(SM_CYVIRTUALSCREEN);
        let mut lx = pt.x + 22;
        let mut ly = pt.y + 22;
        if lx + LOUPE_SIDE > vx + vw - 4 {
            lx = pt.x - LOUPE_SIDE - 18;
        }
        if ly + LOUPE_SIDE > vy + vh - 4 {
            ly = pt.y - LOUPE_SIDE - 18;
        }

        let mem_dc = CreateCompatibleDC(None);
        let bmi = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: LOUPE_SIDE,
                biHeight: -LOUPE_SIDE,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut bits: *mut core::ffi::c_void = std::ptr::null_mut();
        if let Ok(bmp) = CreateDIBSection(Some(mem_dc), &bmi, DIB_RGB_COLORS, &mut bits, None, 0) {
            if !bits.is_null() {
                std::ptr::copy_nonoverlapping(buf.as_ptr(), bits.cast::<u8>(), buf.len());
            }
            let old = SelectObject(mem_dc, bmp.into());
            let dst = POINT { x: lx, y: ly };
            let src = POINT { x: 0, y: 0 };
            let sz = SIZE { cx: LOUPE_SIDE, cy: LOUPE_SIDE };
            let blend = BLENDFUNCTION { BlendOp: AC_SRC_OVER as u8, BlendFlags: 0, SourceConstantAlpha: 255, AlphaFormat: AC_SRC_ALPHA as u8 };
            let _ = UpdateLayeredWindow(hwnd, None, Some(&dst), Some(&sz), Some(mem_dc), Some(&src), COLORREF(0), Some(&blend), ULW_ALPHA);
            let _ = SelectObject(mem_dc, old);
            let _ = DeleteObject(bmp.into());
        }
        let _ = DeleteDC(mem_dc);
    }
}

/// Tiny crisp 5x7 pixel font for `#0123456789ABCDEF` inside the live loupe pill.
fn glyph_rows(ch: char) -> [u8; 7] {
    match ch {
        '#' => [0b01010, 0b11111, 0b01010, 0b01010, 0b11111, 0b01010, 0],
        '0' => [0b01110, 0b10001, 0b10011, 0b10101, 0b11001, 0b10001, 0b01110],
        '1' => [0b00100, 0b01100, 0b00100, 0b00100, 0b00100, 0b00100, 0b01110],
        '2' => [0b01110, 0b10001, 0b00001, 0b00110, 0b01000, 0b10000, 0b11111],
        '3' => [0b11110, 0b00001, 0b00001, 0b01110, 0b00001, 0b00001, 0b11110],
        '4' => [0b00010, 0b00110, 0b01010, 0b10010, 0b11111, 0b00010, 0b00010],
        '5' => [0b11111, 0b10000, 0b11110, 0b00001, 0b00001, 0b10001, 0b01110],
        '6' => [0b01110, 0b10000, 0b11110, 0b10001, 0b10001, 0b10001, 0b01110],
        '7' => [0b11111, 0b00001, 0b00010, 0b00100, 0b01000, 0b01000, 0b01000],
        '8' => [0b01110, 0b10001, 0b10001, 0b01110, 0b10001, 0b10001, 0b01110],
        '9' => [0b01110, 0b10001, 0b10001, 0b01111, 0b00001, 0b00001, 0b01110],
        'A' => [0b01110, 0b10001, 0b10001, 0b11111, 0b10001, 0b10001, 0b10001],
        'B' => [0b11110, 0b10001, 0b10001, 0b11110, 0b10001, 0b10001, 0b11110],
        'C' => [0b01110, 0b10001, 0b10000, 0b10000, 0b10000, 0b10001, 0b01110],
        'D' => [0b11110, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b11110],
        'E' => [0b11111, 0b10000, 0b10000, 0b11110, 0b10000, 0b10000, 0b11111],
        'F' => [0b11111, 0b10000, 0b10000, 0b11110, 0b10000, 0b10000, 0b10000],
        _ => [0; 7],
    }
}

fn stamp_hex_text(buf: &mut [u8], side: usize, x0: i32, y0: i32, text: &str) {
    let mut x = x0;
    for ch in text.chars() {
        let rows = glyph_rows(ch);
        for (ry, bits) in rows.iter().enumerate() {
            for rx in 0..5 {
                if (bits >> (4 - rx)) & 1 == 1 {
                    let tx = x + rx;
                    let ty = y0 + ry as i32;
                    if tx >= 0 && ty >= 0 && (tx as usize) < side && (ty as usize) < side {
                        let di = (ty as usize * side + tx as usize) * 4;
                        buf[di] = 0xFF;
                        buf[di + 1] = 0xFA;
                        buf[di + 2] = 0xF8;
                        buf[di + 3] = 0xFF;
                    }
                }
            }
        }
        x += 8;
    }
}

pub fn close_interactive() {
    let lraw = LOUPE_HWND.swap(0, Ordering::Relaxed);
    if lraw != 0 {
        let lh = HWND(lraw as *mut _);
        unsafe {
            let _ = KillTimer(Some(lh), TIMER_LOUPE);
            let _ = DestroyWindow(lh);
        }
    }
    let raw = PICKER_HWND.swap(0, Ordering::Relaxed);
    if raw != 0 {
        unsafe {
            let _ = DestroyWindow(HWND(raw as *mut _));
        }
    }
}

/// Opens a Chrome EyeDropper-style live magnifying loupe ring + crosshair overlay.
/// Left-click picks & copies `#RRGGBB`; Esc or right-click cancels.
pub fn start_interactive(tx: EventSender) {
    close_interactive();
    REGISTER_PICKER.call_once(|| unsafe {
        let inst = GetModuleHandleW(None).unwrap_or_default();
        let wc = WNDCLASSEXW {
            cbSize: size_of::<WNDCLASSEXW>() as u32,
            lpfnWndProc: Some(picker_wndproc),
            hInstance: inst.into(),
            hCursor: LoadCursorW(None, IDC_CROSS).unwrap_or_default(),
            lpszClassName: PICKER_CLASS,
            ..Default::default()
        };
        RegisterClassExW(&wc);
        let lwc = WNDCLASSEXW {
            cbSize: size_of::<WNDCLASSEXW>() as u32,
            lpfnWndProc: Some(loupe_wndproc),
            hInstance: inst.into(),
            lpszClassName: LOUPE_CLASS,
            ..Default::default()
        };
        RegisterClassExW(&lwc);
    });
    if let Ok(mut g) = PICKER_TX.lock() {
        *g = Some(tx);
    }
    unsafe {
        let (x, y) = (GetSystemMetrics(SM_XVIRTUALSCREEN), GetSystemMetrics(SM_YVIRTUALSCREEN));
        let (w, h) = (GetSystemMetrics(SM_CXVIRTUALSCREEN).max(1), GetSystemMetrics(SM_CYVIRTUALSCREEN).max(1));
        let inst = GetModuleHandleW(None).unwrap_or_default();
        let Ok(hwnd) = CreateWindowExW(
            WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_LAYERED,
            PICKER_CLASS,
            w!("FiNotch Color Picker"),
            WS_POPUP,
            x,
            y,
            w,
            h,
            None,
            None,
            Some(inst.into()),
            None,
        ) else {
            return;
        };
        let _ = SetLayeredWindowAttributes(hwnd, COLORREF(0), 1, LWA_ALPHA);
        PICKER_HWND.store(hwnd.0 as isize, Ordering::Relaxed);
        let _ = ShowWindow(hwnd, SW_SHOW);
        let _ = SetForegroundWindow(hwnd);

        // Live click-through magnifying loupe ring floating beside cursor.
        if let Ok(lh) = CreateWindowExW(
            WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_NOACTIVATE,
            LOUPE_CLASS,
            w!("FiNotch Loupe"),
            WS_POPUP,
            0,
            0,
            LOUPE_SIDE,
            LOUPE_SIDE,
            None,
            None,
            Some(inst.into()),
            None,
        ) {
            LOUPE_HWND.store(lh.0 as isize, Ordering::Relaxed);
            draw_loupe();
            let _ = ShowWindow(lh, SW_SHOWNOACTIVATE);
            SetTimer(Some(lh), TIMER_LOUPE, 16, None);
        }
    }
}

unsafe extern "system" fn loupe_wndproc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_TIMER if wp.0 == TIMER_LOUPE => {
            draw_loupe();
            LRESULT(0)
        }
        _ => unsafe { DefWindowProcW(hwnd, msg, wp, lp) },
    }
}

unsafe extern "system" fn picker_wndproc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_LBUTTONDOWN => {
            let lraw = LOUPE_HWND.load(Ordering::Relaxed);
            if lraw != 0 {
                let _ = unsafe { ShowWindow(HWND(lraw as *mut _), SW_HIDE) };
            }
            let _ = unsafe { ShowWindow(hwnd, SW_HIDE) };
            let rgb = sample_cursor();
            close_interactive();
            if let Some(rgb) = rgb {
                let hex = rgb.hex();
                super::ocr::copy_to_clipboard(&hex);
                if let Ok(mut g) = PICKER_TX.lock()
                    && let Some(tx) = g.take()
                {
                    tx.send(AppEvent::Mcp(McpCommand::Notify {
                        title: format!("Warna {hex} ✓"),
                        body: format!("Disalin · {} · {}", rgb.css_rgb(), rgb.css_hsl()),
                    }));
                }
            }
            LRESULT(0)
        }
        WM_RBUTTONUP | WM_KEYDOWN if msg == WM_RBUTTONUP || wp.0 == VK_ESCAPE.0 as usize => {
            close_interactive();
            if let Ok(mut g) = PICKER_TX.lock() {
                let _ = g.take();
            }
            LRESULT(0)
        }
        _ => unsafe { DefWindowProcW(hwnd, msg, wp, lp) },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_hex_rgb_and_hsl() {
        let accent = Rgb { r: 0x2B, g: 0xE4, b: 0xEA };
        assert_eq!(accent.hex(), "#2BE4EA");
        assert_eq!(accent.css_rgb(), "rgb(43, 228, 234)");
        assert_eq!(accent.css_hsl(), "hsl(182, 82%, 54%)");
        assert_eq!(Rgb { r: 0, g: 0, b: 0 }.css_hsl(), "hsl(0, 0%, 0%)");
        assert_eq!(Rgb { r: 255, g: 255, b: 255 }.css_hsl(), "hsl(0, 0%, 100%)");
    }

    #[test]
    fn loupe_hex_text_stamps_visible_pixels() {
        let mut buf = vec![0u8; 128 * 128 * 4];
        stamp_hex_text(&mut buf, 128, 10, 10, "#2BE4EA");
        assert!(buf.chunks_exact(4).any(|px| px[3] == 0xFF));
    }
}
