//! Native Pure-Rust `Ctrl + Drop` Radial Donut File Converter (inspired by `KnifeLemon/Filee`).
//!
//! - Zero global Explorer hooks and zero external runtimes (.NET / WebView2).
//! - Opens a crisp frosted-glass Direct2D radial pie window right at the drop cursor.
//! - Uses FiNotch's existing offline `tools::convert::{together, offers, start}` engine.
//! - 100% crash-safe: uses `try_borrow_mut()` everywhere and drops all borrows before Win32 calls.

use std::cell::RefCell;
use std::f32::consts::{FRAC_PI_2, TAU};
use std::sync::Once;
use std::sync::atomic::{AtomicIsize, AtomicU64, Ordering};

use windows::Foundation::Numerics::Vector2;
use windows::UI::Composition::Desktop::DesktopWindowTarget;
use windows::UI::Composition::{CompositionDrawingSurface, CompositionStretch, SpriteVisual};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromPoint};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::WinRT::Composition::ICompositorDesktopInterop;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, RegisterClassExW, SW_SHOW, SetForegroundWindow,
    ShowWindow, WA_INACTIVE, WM_ACTIVATE, WM_KEYDOWN, WM_LBUTTONDOWN, WM_MOUSEMOVE, WNDCLASSEXW,
    WS_EX_NOREDIRECTIONBITMAP, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP,
};
use windows::core::{Interface, PCWSTR, w};

use super::convert::{self, Kind, To};
use crate::config::{Rgba, Theme};
use crate::events::EventSender;
use crate::layout::RectF;
use crate::render::device::RenderDevice;
use crate::ui::painter::{Align, TextCache, TextStyle, draw_on};

pub const CLASS: PCWSTR = w!("FiNotchDonut");
const SIZE_DIP: f32 = 248.0;
const RING_R: f32 = 76.0;
const RING_W: f32 = 44.0;
const INNER_R: f32 = RING_R - RING_W / 2.0;
const OUTER_R: f32 = RING_R + RING_W / 2.0;

static DONUT_HWND: AtomicIsize = AtomicIsize::new(0);
static JOB_SEQ: AtomicU64 = AtomicU64::new(900_000);
static REGISTER: Once = Once::new();

struct DonutState {
    hwnd: HWND,
    _target: DesktopWindowTarget,
    _content: SpriteVisual,
    surface: CompositionDrawingSurface,
    dwrite: windows::Win32::Graphics::DirectWrite::IDWriteFactory,
    text: TextCache,
    theme: Theme,
    scale: f32,
    files: Vec<String>,
    kind: Kind,
    options: Vec<To>,
    hovered: Option<usize>,
    tx: EventSender,
}

thread_local! {
    static DONUT: RefCell<Option<DonutState>> = const { RefCell::new(None) };
}

fn register_class() {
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

/// Maps a local DIP cursor position `(x, y)` inside `SIZE_DIP × SIZE_DIP` to a slice index.
pub fn slice_at(x: f32, y: f32, count: usize) -> Option<usize> {
    if count == 0 {
        return None;
    }
    let dx = x - SIZE_DIP / 2.0;
    let dy = y - SIZE_DIP / 2.0;
    let dist = (dx * dx + dy * dy).sqrt();
    if !(INNER_R - 6.0..=OUTER_R + 8.0).contains(&dist) {
        return None;
    }
    // Start at 12 o'clock (-PI/2), clockwise.
    let mut ang = dy.atan2(dx) + FRAC_PI_2;
    if ang < 0.0 {
        ang += TAU;
    }
    let idx = ((ang / TAU) * count as f32).floor() as usize;
    Some(idx.min(count - 1))
}

fn clamp_origin(cx: i32, cy: i32, px: i32) -> (i32, i32) {
    let mut wa = RECT { left: 0, top: 0, right: 1280, bottom: 720 };
    unsafe {
        let hm = MonitorFromPoint(POINT { x: cx, y: cy }, MONITOR_DEFAULTTONEAREST);
        let mut mi = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
        if GetMonitorInfoW(hm, &mut mi).as_bool() {
            wa = mi.rcWork;
        }
    }
    let x = (cx - px / 2).clamp(wa.left + 4, (wa.right - px - 4).max(wa.left + 4));
    let y = (cy - px / 2).clamp(wa.top + 4, (wa.bottom - px - 4).max(wa.top + 4));
    (x, y)
}

pub fn close() {
    let raw = DONUT_HWND.swap(0, Ordering::Relaxed);
    DONUT.with(|slot| {
        if let Ok(mut g) = slot.try_borrow_mut() {
            *g = None;
        }
    });
    if raw != 0 {
        unsafe {
            let _ = DestroyWindow(HWND(raw as *mut _));
        }
    }
}

/// Opens the frosted-glass Radial Donut Converter centered at `(screen_x, screen_y)`.
/// Returns `false` if the dropped files cannot be converted together.
pub fn open(files: Vec<String>, screen_x: i32, screen_y: i32, scale: f32, dev: &RenderDevice, theme: Theme, tx: EventSender) -> bool {
    let Some((kind, valid)) = convert::together(&files) else { return false };
    let options = convert::offers(kind, &valid, None);
    if options.is_empty() {
        return false;
    }
    close();
    register_class();

    let s = scale.clamp(1.0, 2.5);
    let px = (SIZE_DIP * s).round() as i32;
    let (wx, wy) = clamp_origin(screen_x, screen_y, px);
    let inst = unsafe { GetModuleHandleW(None).unwrap_or_default() };
    let Ok(hwnd) = (unsafe {
        CreateWindowExW(
            WS_EX_NOREDIRECTIONBITMAP | WS_EX_TOPMOST | WS_EX_TOOLWINDOW,
            CLASS,
            w!("FiNotch Donut"),
            WS_POPUP,
            wx,
            wy,
            px,
            px,
            None,
            None,
            Some(inst.into()),
            None,
        )
    }) else {
        return false;
    };

    let Ok(interop) = dev.compositor.cast::<ICompositorDesktopInterop>() else {
        unsafe { let _ = DestroyWindow(hwnd); }
        return false;
    };
    let Ok(target) = (unsafe { interop.CreateDesktopWindowTarget(hwnd, false) }) else {
        unsafe { let _ = DestroyWindow(hwnd); }
        return false;
    };
    let Ok(root) = dev.compositor.CreateContainerVisual() else { return false };
    let _ = root.SetRelativeSizeAdjustment(Vector2 { x: 1.0, y: 1.0 });
    let _ = target.SetRoot(&root);
    let Ok(content) = dev.compositor.CreateSpriteVisual() else { return false };
    let _ = content.SetRelativeSizeAdjustment(Vector2 { x: 1.0, y: 1.0 });
    let Ok(surface) = dev.create_surface(px as f32, px as f32) else { return false };
    let Ok(brush) = dev.compositor.CreateSurfaceBrushWithSurface(&surface) else { return false };
    let _ = brush.SetStretch(CompositionStretch::None);
    let _ = content.SetBrush(&brush);
    if let Ok(children) = root.Children() {
        let _ = children.InsertAtTop(&content);
    }

    DONUT_HWND.store(hwnd.0 as isize, Ordering::Relaxed);
    DONUT.with(|slot| {
        if let Ok(mut g) = slot.try_borrow_mut() {
            *g = Some(DonutState {
                hwnd,
                _target: target,
                _content: content,
                surface,
                dwrite: dev.dwrite.clone(),
                text: TextCache::default(),
                theme,
                scale: s,
                files: valid,
                kind,
                options,
                hovered: None,
                tx,
            });
        }
    });
    paint();
    unsafe {
        let _ = ShowWindow(hwnd, SW_SHOW);
        let _ = SetForegroundWindow(hwnd);
    }
    true
}

fn paint() {
    DONUT.with(|slot| {
        let Ok(guard) = slot.try_borrow() else { return };
        let Some(st) = guard.as_ref() else { return };
        let theme = st.theme.clone();
        let count = st.options.len();
        let _ = draw_on(&st.surface, &st.dwrite, &st.text, &theme, st.scale, |p| {
            let cx = SIZE_DIP / 2.0;
            let cy = SIZE_DIP / 2.0;
            // Outer dark smoked glass backing disc.
            p.circle(cx, cy, OUTER_R + 12.0, Rgba(0x12, 0x14, 0x1A, 0xE6));
            p.circle(cx, cy, INNER_R - 4.0, Rgba(0x1A, 0x1D, 0x24, 0xF0));

            let gap = if count > 1 { 0.06 } else { 0.0 };
            for (i, to) in st.options.iter().enumerate() {
                let a0 = -FRAC_PI_2 + (i as f32 / count as f32) * TAU + gap / 2.0;
                let a1 = -FRAC_PI_2 + ((i + 1) as f32 / count as f32) * TAU - gap / 2.0;
                let sweep = (a1 - a0).max(0.05);
                let steps = ((sweep / 0.14).ceil() as usize).max(4);
                let pts: Vec<Vector2> = (0..=steps)
                    .map(|k| {
                        let a = a0 + (k as f32 / steps as f32) * sweep;
                        Vector2 { x: cx + a.cos() * RING_R, y: cy + a.sin() * RING_R }
                    })
                    .collect();
                let hot = st.hovered == Some(i);
                let seg_c = if hot {
                    Rgba(theme.accent.0, theme.accent.1, theme.accent.2, 0xF2)
                } else {
                    Rgba(theme.text.0, theme.text.1, theme.text.2, 0x22)
                };
                p.stroke(&pts, RING_W, seg_c);

                let mid = (a0 + a1) / 2.0;
                let lx = cx + mid.cos() * RING_R;
                let ly = cy + mid.sin() * RING_R;
                let lbl = to.label();
                let fg = if hot { Rgba(0x0D, 0x0F, 0x14, 0xFF) } else { theme.text };
                p.text(
                    lbl,
                    RectF { x: lx - 34.0, y: ly - 10.0, w: 68.0, h: 20.0 },
                    &TextStyle { size: 10.5, weight: 700, color: fg, align: Align::Center, ellipsis: true, ..TextStyle::default() },
                );
            }

            // Center label: file count or hovered target format.
            let center_main = match st.hovered.and_then(|i| st.options.get(i)) {
                Some(to) => format!("→ {}", to.label()),
                None => format!("{} file", st.files.len()),
            };
            p.text(
                &center_main,
                RectF { x: cx - 44.0, y: cy - 15.0, w: 88.0, h: 20.0 },
                &TextStyle { size: 11.5, weight: 700, color: theme.text, align: Align::Center, ..TextStyle::default() },
            );
            p.text(
                "Esc",
                RectF { x: cx - 30.0, y: cy + 4.0, w: 60.0, h: 14.0 },
                &TextStyle { size: 9.0, color: theme.subtext, align: Align::Center, ..TextStyle::default() },
            );
        });
    });
}

unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_MOUSEMOVE => {
            let x = (lp.0 & 0xFFFF) as i16 as f32;
            let y = ((lp.0 >> 16) & 0xFFFF) as i16 as f32;
            let changed = DONUT.with(|slot| {
                let Ok(mut g) = slot.try_borrow_mut() else { return false };
                let Some(st) = g.as_mut() else { return false };
                let next = slice_at(x / st.scale, y / st.scale, st.options.len());
                if next != st.hovered {
                    st.hovered = next;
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
            let pick = DONUT.with(|slot| {
                let Ok(g) = slot.try_borrow() else { return None };
                let st = g.as_ref()?;
                let idx = slice_at(x / st.scale, y / st.scale, st.options.len())?;
                Some((st.files.clone(), st.kind, st.options[idx], st.tx.clone()))
            });
            close();
            if let Some((files, kind, to, tx)) = pick {
                let job = JOB_SEQ.fetch_add(1, Ordering::Relaxed);
                let _ = convert::start(job, files, kind, to, tx);
            }
            LRESULT(0)
        }
        WM_KEYDOWN if wp.0 == 0x1B => {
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
    fn slice_hit_testing_maps_clock_quadrants() {
        let c = SIZE_DIP / 2.0;
        assert_eq!(slice_at(c, c - RING_R, 4), Some(0)); // 12 o'clock
        assert_eq!(slice_at(c + RING_R, c, 4), Some(1)); // 3 o'clock
        assert_eq!(slice_at(c, c + RING_R, 4), Some(2)); // 6 o'clock
        assert_eq!(slice_at(c - RING_R, c, 4), Some(3)); // 9 o'clock
        assert_eq!(slice_at(c, c, 4), None);             // center hole
        assert_eq!(slice_at(0.0, 0.0, 4), None);         // outside ring
    }
}
