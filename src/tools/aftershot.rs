//! Post-selection floating action bar (CleanShot / Shottr style):
//! after dragging a screen area with `Ctrl+PrintScreen` / `Tools -> Area`,
//! lets the user choose **`Simpan`** (PNG screenshot), **`OCR`** (copy text +
//! toast notification), or **`Batal`** (`Esc`) right below the captured region.

use std::cell::RefCell;
use std::sync::Once;
use std::sync::atomic::{AtomicIsize, Ordering};

use windows::Foundation::Numerics::Vector2;
use windows::UI::Composition::Desktop::DesktopWindowTarget;
use windows::UI::Composition::{CompositionDrawingSurface, CompositionStretch, SpriteVisual};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows::Win32::Graphics::DirectWrite::IDWriteFactory;
use windows::Win32::Graphics::Gdi::{GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromPoint};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::WinRT::Composition::ICompositorDesktopInterop;
use windows::Win32::UI::Input::KeyboardAndMouse::VK_ESCAPE;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, SW_SHOW, SetForegroundWindow, WA_INACTIVE,
    WM_ACTIVATE, WM_KEYDOWN, WM_LBUTTONDOWN, WM_MOUSEMOVE, WNDCLASSEXW, WS_EX_NOREDIRECTIONBITMAP,
    WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP, RegisterClassExW, ShowWindow,
};
use windows::core::{Interface, PCWSTR, w};

use super::capture::{self, Shot};
use super::ocr;
use crate::config::{Rgba, Theme};
use crate::events::{AppEvent, EventSender};
use crate::layout::RectF;
use crate::mcp::McpCommand;
use crate::render::device::RenderDevice;
use crate::ui::painter::{Align, TextCache, TextStyle, draw_on};

const CLASS: PCWSTR = w!("FiNotchAfterShot");
const BAR_W: f32 = 264.0;
const BAR_H: f32 = 42.0;

static BAR_HWND: AtomicIsize = AtomicIsize::new(0);
static REGISTER: Once = Once::new();

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Btn {
    Save,
    Ocr,
    Cancel,
}

struct BarState {
    _target: DesktopWindowTarget,
    _content: SpriteVisual,
    surface: CompositionDrawingSurface,
    dwrite: IDWriteFactory,
    text: TextCache,
    theme: Theme,
    scale: f32,
    shot: Option<Shot>,
    tx: EventSender,
    hover: Option<Btn>,
}

thread_local! {
    static BAR: RefCell<Option<BarState>> = const { RefCell::new(None) };
}

fn btn_rects() -> [(Btn, RectF, &'static str); 3] {
    [
        (Btn::Save, RectF { x: 6.0, y: 6.0, w: 94.0, h: 30.0 }, "Simpan"),
        (Btn::Ocr, RectF { x: 106.0, y: 6.0, w: 80.0, h: 30.0 }, "OCR"),
        (Btn::Cancel, RectF { x: 192.0, y: 6.0, w: 66.0, h: 30.0 }, "Batal"),
    ]
}

fn hit_btn(x: f32, y: f32) -> Option<Btn> {
    btn_rects()
        .into_iter()
        .find(|(_, r, _)| x >= r.x && x <= r.x + r.w && y >= r.y && y <= r.y + r.h)
        .map(|(b, _, _)| b)
}

fn register() {
    REGISTER.call_once(|| unsafe {
        let inst = GetModuleHandleW(None).unwrap_or_default();
        let wc = WNDCLASSEXW {
            cbSize: size_of::<WNDCLASSEXW>() as u32,
            lpfnWndProc: Some(wndproc),
            hInstance: inst.into(),
            lpszClassName: CLASS,
            ..Default::default()
        };
        RegisterClassExW(&wc);
    });
}

pub fn close() {
    let raw = BAR_HWND.swap(0, Ordering::Relaxed);
    BAR.with(|s| {
        if let Ok(mut g) = s.try_borrow_mut() {
            *g = None;
        }
    });
    if raw != 0 {
        unsafe {
            let _ = DestroyWindow(HWND(raw as *mut _));
        }
    }
}

/// Shows the floating `Simpan | OCR | Batal` action pill directly below `shot.at`.
pub fn open(shot: Shot, scale: f32, dev: &RenderDevice, theme: Theme, tx: EventSender) {
    close();
    register();
    let s = scale.clamp(1.0, 2.5);
    let pw = (BAR_W * s).round() as i32;
    let ph = (BAR_H * s).round() as i32;
    let mid_x = (shot.at.left + shot.at.right) / 2;
    let mid_y = (shot.at.top + shot.at.bottom) / 2;
    let mut wa = RECT { left: 0, top: 0, right: 1280, bottom: 720 };
    unsafe {
        let hm = MonitorFromPoint(windows::Win32::Foundation::POINT { x: mid_x, y: mid_y }, MONITOR_DEFAULTTONEAREST);
        let mut mi = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
        if GetMonitorInfoW(hm, &mut mi).as_bool() {
            wa = mi.rcWork;
        }
    }
    let wx = (mid_x - pw / 2).clamp(wa.left + 8, (wa.right - pw - 8).max(wa.left + 8));
    let mut wy = shot.at.bottom + 10;
    if wy + ph > wa.bottom - 8 {
        wy = (shot.at.top - ph - 10).max(wa.top + 8);
    }

    let inst = unsafe { GetModuleHandleW(None).unwrap_or_default() };
    let Ok(hwnd) = (unsafe {
        CreateWindowExW(
            WS_EX_NOREDIRECTIONBITMAP | WS_EX_TOPMOST | WS_EX_TOOLWINDOW,
            CLASS,
            w!("FiNotch Area Action"),
            WS_POPUP,
            wx,
            wy,
            pw,
            ph,
            None,
            None,
            Some(inst.into()),
            None,
        )
    }) else {
        capture::save(shot, tx);
        return;
    };

    let Ok(interop) = dev.compositor.cast::<ICompositorDesktopInterop>() else {
        unsafe { let _ = DestroyWindow(hwnd); }
        capture::save(shot, tx);
        return;
    };
    let Ok(target) = (unsafe { interop.CreateDesktopWindowTarget(hwnd, false) }) else {
        unsafe { let _ = DestroyWindow(hwnd); }
        capture::save(shot, tx);
        return;
    };
    let Ok(root) = dev.compositor.CreateContainerVisual() else { return };
    let _ = root.SetRelativeSizeAdjustment(Vector2 { x: 1.0, y: 1.0 });
    let _ = target.SetRoot(&root);
    let Ok(content) = dev.compositor.CreateSpriteVisual() else { return };
    let _ = content.SetRelativeSizeAdjustment(Vector2 { x: 1.0, y: 1.0 });
    let Ok(surface) = dev.create_surface(pw as f32, ph as f32) else { return };
    let Ok(brush) = dev.compositor.CreateSurfaceBrushWithSurface(&surface) else { return };
    let _ = brush.SetStretch(CompositionStretch::None);
    let _ = content.SetBrush(&brush);
    if let Ok(children) = root.Children() {
        let _ = children.InsertAtTop(&content);
    }

    BAR_HWND.store(hwnd.0 as isize, Ordering::Relaxed);
    BAR.with(|slot| {
        if let Ok(mut g) = slot.try_borrow_mut() {
            *g = Some(BarState {
                _target: target,
                _content: content,
                surface,
                dwrite: dev.dwrite.clone(),
                text: TextCache::default(),
                theme,
                scale: s,
                shot: Some(shot),
                tx,
                hover: None,
            });
        }
    });
    paint();
    unsafe {
        let _ = ShowWindow(hwnd, SW_SHOW);
        let _ = SetForegroundWindow(hwnd);
    }
}

fn contrast_on(bg: Rgba) -> Rgba {
    let lum = 0.299 * bg.0 as f32 + 0.587 * bg.1 as f32 + 0.114 * bg.2 as f32;
    if lum > 155.0 { Rgba(0x0E, 0x11, 0x17, 0xFF) } else { Rgba(0xFF, 0xFF, 0xFF, 0xFF) }
}

fn paint() {
    BAR.with(|slot| {
        let Ok(g) = slot.try_borrow() else { return };
        let Some(st) = g.as_ref() else { return };
        let _ = draw_on(&st.surface, &st.dwrite, &st.text, &st.theme, st.scale, |p| {
            let full = RectF { x: 0.0, y: 0.0, w: BAR_W, h: BAR_H };
            p.round_rect(full, 12.0, Rgba(0x14, 0x17, 0x20, 0xF2));
            p.round_rect_stroke(full, 12.0, 1.0, Rgba(0xFF, 0xFF, 0xFF, 0x2C));
            for (kind, r, label) in btn_rects() {
                let hot = st.hover == Some(kind);
                let (bg, fg) = match kind {
                    Btn::Ocr => (
                        if hot { st.theme.accent } else { Rgba(st.theme.accent.0, st.theme.accent.1, st.theme.accent.2, 0xD8) },
                        contrast_on(st.theme.accent),
                    ),
                    Btn::Save => (
                        Rgba(0xFF, 0xFF, 0xFF, if hot { 0x28 } else { 0x16 }),
                        Rgba(0xF8, 0xFA, 0xFC, 0xFF),
                    ),
                    Btn::Cancel => (
                        Rgba(0xFF, 0xFF, 0xFF, if hot { 0x1E } else { 0x0C }),
                        Rgba(0xCB, 0xD5, 0xE1, 0xFF),
                    ),
                };
                p.round_rect(r, 8.0, bg);
                p.text(label, r, &TextStyle { size: 12.0, weight: 700, color: fg, align: Align::Center, ..TextStyle::default() });
            }
        });
    });
}

fn run_ocr(shot: Shot, tx: EventSender) {
    crate::net::spawn("ocr-area", move || {
        let msg = match ocr::recognize(&shot) {
            Ok(raw) => {
                let text = ocr::normalize_text(&raw);
                if text.is_empty() {
                    McpCommand::Notify {
                        title: "OCR".into(),
                        body: "Tidak ada teks terdeteksi di area itu.".into(),
                    }
                } else {
                    ocr::copy_to_clipboard(&text);
                    let preview: String = text.chars().take(90).collect();
                    McpCommand::Notify {
                        title: "OCR disalin ✓".into(),
                        body: preview,
                    }
                }
            }
            Err(e) => McpCommand::Notify {
                title: "OCR gagal".into(),
                body: format!("Cek paket bahasa OCR Windows ({e})"),
            },
        };
        tx.send(AppEvent::Mcp(msg));
    });
}

unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_MOUSEMOVE => {
            let x = (lp.0 & 0xFFFF) as i16 as f32;
            let y = ((lp.0 >> 16) & 0xFFFF) as i16 as f32;
            let changed = BAR.with(|slot| {
                let Ok(mut g) = slot.try_borrow_mut() else { return false };
                let Some(st) = g.as_mut() else { return false };
                let next = hit_btn(x / st.scale, y / st.scale);
                if next != st.hover {
                    st.hover = next;
                    true
                } else {
                    false
                }
            });
            if changed {
                paint();
            }
            LRESULT(0)
        }
        WM_LBUTTONDOWN => {
            let x = (lp.0 & 0xFFFF) as i16 as f32;
            let y = ((lp.0 >> 16) & 0xFFFF) as i16 as f32;
            let action = BAR.with(|slot| {
                let Ok(mut g) = slot.try_borrow_mut() else { return None };
                let st = g.as_mut()?;
                let btn = hit_btn(x / st.scale, y / st.scale)?;
                Some((btn, st.shot.take(), st.tx.clone()))
            });
            close();
            if let Some((btn, Some(shot), tx)) = action {
                match btn {
                    Btn::Save => capture::save(shot, tx),
                    Btn::Ocr => run_ocr(shot, tx),
                    Btn::Cancel => {}
                }
            }
            LRESULT(0)
        }
        WM_KEYDOWN if wp.0 == VK_ESCAPE.0 as usize => {
            close();
            LRESULT(0)
        }
        WM_ACTIVATE if (wp.0 & 0xFFFF) == WA_INACTIVE as usize => {
            close();
            LRESULT(0)
        }
        _ => unsafe { DefWindowProcW(hwnd, msg, wp, lp) },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aftershot_hit_testing_maps_all_three_buttons() {
        assert_eq!(hit_btn(40.0, 20.0), Some(Btn::Save));
        assert_eq!(hit_btn(140.0, 20.0), Some(Btn::Ocr));
        assert_eq!(hit_btn(220.0, 20.0), Some(Btn::Cancel));
        assert_eq!(hit_btn(0.0, 0.0), None);
    }
}
