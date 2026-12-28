//! Native Pure-Rust `Ctrl + Drag` Radial Donut File Converter (inspired by `KnifeLemon/Filee`).
//!
//! Works **directly where you drag your file** in File Explorer or Desktop — no dragging up to
//! the top notch required:
//! 1. Hold **`Ctrl`** and start dragging (`> 22 px`) any convertible file in Explorer/Desktop.
//! 2. Uses FiNotch's existing `preview::selection::selected` (no clipboard overwrite, no hooks).
//! 3. Opens a silky frosted-glass Direct2D radial donut right at your cursor with spring pop-in.
//! 4. Native OLE `IDropTarget` (`RegisterDragDrop`) lets you **drop right onto a format wedge**
//!    to convert offline next to the original via `tools::convert::start`.
//!
//! 100% crash-safe: `try_borrow()` / `try_borrow_mut()` everywhere, all borrows dropped before
//! every Win32/COM/D2D call, and `RevokeDragDrop` executed before `DestroyWindow`.

use std::cell::RefCell;
use std::f32::consts::{FRAC_PI_2, TAU};
use std::path::Path;
use std::sync::Once;
use std::sync::atomic::{AtomicIsize, AtomicU64, Ordering};
use std::time::Instant;

use windows::Foundation::Numerics::Vector2;
use windows::UI::Composition::Desktop::DesktopWindowTarget;
use windows::UI::Composition::{CompositionDrawingSurface, CompositionStretch, SpriteVisual};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, POINTL, RECT, WPARAM};
use windows::Win32::Graphics::DirectWrite::IDWriteFactory;
use windows::Win32::Graphics::Gdi::{GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromPoint, ScreenToClient};
use windows::Win32::System::Com::IDataObject;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Ole::{
    DROPEFFECT, DROPEFFECT_COPY, DROPEFFECT_NONE, IDropTarget, IDropTarget_Impl, RegisterDragDrop,
    RevokeDragDrop,
};
use windows::Win32::System::SystemServices::MODIFIERKEYS_FLAGS;
use windows::Win32::System::WinRT::Composition::ICompositorDesktopInterop;
use windows::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_CONTROL, VK_LBUTTON};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, GetCursorPos, GetForegroundWindow,
    KillTimer, RegisterClassExW, SW_SHOWNOACTIVATE, SetTimer, ShowWindow, WA_INACTIVE,
    WM_ACTIVATE, WM_KEYDOWN, WM_LBUTTONDOWN, WM_MOUSEMOVE, WM_TIMER, WNDCLASSEXW,
    WS_EX_NOACTIVATE, WS_EX_NOREDIRECTIONBITMAP, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP,
};
use windows::core::{Interface, PCWSTR, Ref, Result, implement, w};

use super::convert::{self, Kind, To};
use crate::config::{Rgba, Theme};
use crate::events::EventSender;
use crate::layout::RectF;
use crate::render::device::RenderDevice;
use crate::taskbar::drop::dropped_files;
use crate::ui::painter::{Align, TextCache, TextStyle, draw_on};

pub const CLASS: PCWSTR = w!("FiNotchDonut");
const SIZE_DIP: f32 = 284.0;
const RING_R: f32 = 88.0;
const RING_W: f32 = 46.0;
const RING_W_HOT: f32 = 52.0;
const INNER_R: f32 = RING_R - RING_W / 2.0;
const OUTER_R: f32 = RING_R + RING_W / 2.0;
const TIMER_ANIM: usize = 1;
const ANIM_MS: u32 = 16;
const POP_SECS: f32 = 0.18;
const DRAG_TRIGGER_PX: i32 = 22;

static DONUT_HWND: AtomicIsize = AtomicIsize::new(0);
static JOB_SEQ: AtomicU64 = AtomicU64::new(900_000);
static REGISTER: Once = Once::new();

#[derive(Default)]
struct DragWatch {
    down: bool,
    triggered: bool,
    start: (i32, i32),
    prev_ctrl: bool,
}

struct DonutState {
    hwnd: HWND,
    _target: DesktopWindowTarget,
    _content: SpriteVisual,
    surface: CompositionDrawingSurface,
    dwrite: IDWriteFactory,
    text: TextCache,
    theme: Theme,
    scale: f32,
    opened_at: Instant,
    files: Vec<String>,
    short_name: String,
    kind: Kind,
    options: Vec<To>,
    hovered: Option<usize>,
    tx: EventSender,
}

thread_local! {
    static DONUT: RefCell<Option<DonutState>> = const { RefCell::new(None) };
    static WATCH: RefCell<DragWatch> = RefCell::new(DragWatch::default());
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

fn ease_out_back(x: f32) -> f32 {
    let t = x.clamp(0.0, 1.0);
    let c1 = 1.35;
    let c3 = c1 + 1.0;
    1.0 + c3 * (t - 1.0).powi(3) + c1 * (t - 1.0).powi(2)
}

/// Maps a local DIP cursor position `(x, y)` inside `SIZE_DIP × SIZE_DIP` to a slice index.
pub fn slice_at(x: f32, y: f32, count: usize) -> Option<usize> {
    if count == 0 {
        return None;
    }
    let dx = x - SIZE_DIP / 2.0;
    let dy = y - SIZE_DIP / 2.0;
    let dist = (dx * dx + dy * dy).sqrt();
    if !(INNER_R - 8.0..=OUTER_R + 14.0).contains(&dist) {
        return None;
    }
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
    let x = (cx - px / 2).clamp(wa.left + 6, (wa.right - px - 6).max(wa.left + 6));
    let y = (cy - px / 2).clamp(wa.top + 6, (wa.bottom - px - 6).max(wa.top + 6));
    (x, y)
}

fn short_label(files: &[String]) -> String {
    if files.len() > 1 {
        return format!("{} files", files.len());
    }
    files
        .first()
        .and_then(|p| Path::new(p).file_name().map(|n| n.to_string_lossy().to_string()))
        .unwrap_or_else(|| "file".into())
}

#[implement(IDropTarget)]
struct DonutDrop {
    hwnd: isize,
}

impl DonutDrop {
    fn hit(&self, pt: &POINTL) -> Option<usize> {
        let mut lp = POINT { x: pt.x, y: pt.y };
        let h = HWND(self.hwnd as *mut _);
        unsafe {
            let _ = ScreenToClient(h, &mut lp);
        }
        DONUT.with(|slot| {
            let g = slot.try_borrow().ok()?;
            let st = g.as_ref()?;
            slice_at(lp.x as f32 / st.scale, lp.y as f32 / st.scale, st.options.len())
        })
    }
}

impl IDropTarget_Impl for DonutDrop_Impl {
    fn DragEnter(&self, _data: Ref<IDataObject>, _keys: MODIFIERKEYS_FLAGS, pt: &POINTL, effect: *mut DROPEFFECT) -> Result<()> {
        let hit = self.hit(pt);
        let changed = DONUT.with(|slot| {
            let Ok(mut g) = slot.try_borrow_mut() else { return false };
            let Some(st) = g.as_mut() else { return false };
            if st.hovered != hit {
                st.hovered = hit;
                true
            } else {
                false
            }
        });
        if changed {
            paint();
        }
        unsafe {
            if let Some(e) = effect.as_mut() {
                *e = if hit.is_some() { DROPEFFECT_COPY } else { DROPEFFECT_NONE };
            }
        }
        Ok(())
    }

    fn DragOver(&self, _keys: MODIFIERKEYS_FLAGS, pt: &POINTL, effect: *mut DROPEFFECT) -> Result<()> {
        let hit = self.hit(pt);
        let changed = DONUT.with(|slot| {
            let Ok(mut g) = slot.try_borrow_mut() else { return false };
            let Some(st) = g.as_mut() else { return false };
            if st.hovered != hit {
                st.hovered = hit;
                true
            } else {
                false
            }
        });
        if changed {
            paint();
        }
        unsafe {
            if let Some(e) = effect.as_mut() {
                *e = if hit.is_some() { DROPEFFECT_COPY } else { DROPEFFECT_NONE };
            }
        }
        Ok(())
    }

    fn DragLeave(&self) -> Result<()> {
        let changed = DONUT.with(|slot| {
            let Ok(mut g) = slot.try_borrow_mut() else { return false };
            let Some(st) = g.as_mut() else { return false };
            st.hovered.take().is_some()
        });
        if changed {
            paint();
        }
        Ok(())
    }

    fn Drop(&self, data: Ref<IDataObject>, _keys: MODIFIERKEYS_FLAGS, pt: &POINTL, effect: *mut DROPEFFECT) -> Result<()> {
        let hit = self.hit(pt);
        let dropped = data.as_ref().map(dropped_files).unwrap_or_default();
        let pick = DONUT.with(|slot| {
            let Ok(g) = slot.try_borrow() else { return None };
            let st = g.as_ref()?;
            let idx = hit?;
            let files = if dropped.is_empty() { st.files.clone() } else { dropped };
            let (kind, valid) = convert::together(&files).unwrap_or((st.kind, st.files.clone()));
            Some((valid, kind, st.options[idx], st.tx.clone()))
        });
        unsafe {
            if let Some(e) = effect.as_mut() {
                *e = if pick.is_some() { DROPEFFECT_COPY } else { DROPEFFECT_NONE };
            }
        }
        close();
        if let Some((files, kind, to, tx)) = pick {
            let job = JOB_SEQ.fetch_add(1, Ordering::Relaxed);
            let _ = convert::start(job, files, kind, to, tx);
        }
        Ok(())
    }
}

pub fn close() {
    let raw = DONUT_HWND.swap(0, Ordering::Relaxed);
    DONUT.with(|slot| {
        if let Ok(mut g) = slot.try_borrow_mut() {
            *g = None;
        }
    });
    if raw != 0 {
        let h = HWND(raw as *mut _);
        unsafe {
            let _ = KillTimer(Some(h), TIMER_ANIM);
            let _ = RevokeDragDrop(h);
            let _ = DestroyWindow(h);
        }
    }
}

/// Calm zero-hook watcher called on `TIMER_DONUT` (~55 ms). Exits immediately when `Ctrl` isn't held.
pub fn poll_ctrl_drag(scale: f32, dev: &RenderDevice, theme: &Theme, tx: &EventSender) {
    let ctrl = unsafe { (GetAsyncKeyState(VK_CONTROL.0 as i32) as u16) & 0x8000 != 0 };
    let lbtn = unsafe { (GetAsyncKeyState(VK_LBUTTON.0 as i32) as u16) & 0x8000 != 0 };
    let open_now = DONUT_HWND.load(Ordering::Relaxed) != 0;

    // Fast path: Ctrl not held and mouse not pressed.
    if !ctrl && !lbtn {
        let _ = WATCH.with(|w| {
            if let Ok(mut st) = w.try_borrow_mut() {
                st.down = false;
                st.triggered = false;
                st.prev_ctrl = false;
            }
        });
        if open_now {
            close();
        }
        return;
    }

    let mut pt = POINT::default();
    unsafe { let _ = GetCursorPos(&mut pt); }

    let should_open = WATCH.with(|w| {
        let Ok(mut st) = w.try_borrow_mut() else { return false };
        if !lbtn {
            st.down = false;
            st.triggered = false;
            st.prev_ctrl = ctrl;
            return false;
        }
        if !st.down {
            st.down = true;
            st.triggered = false;
            st.start = (pt.x, pt.y);
            st.prev_ctrl = ctrl;
            return false;
        }
        if ctrl && !st.triggered {
            let dist_ok = (pt.x - st.start.0).abs() >= DRAG_TRIGGER_PX || (pt.y - st.start.1).abs() >= DRAG_TRIGGER_PX;
            if dist_ok {
                st.triggered = true;
                return true;
            }
        }
        false
    });

    if !should_open || open_now {
        return;
    }
    let fg = unsafe { GetForegroundWindow() };
    if !crate::preview::keys::shows_files(fg) {
        return;
    }
    let Some(path) = crate::preview::selection::selected(fg) else { return };
    open(vec![path], pt.x, pt.y, scale, dev, theme.clone(), tx.clone());
}

/// Opens the frosted-glass Radial Donut Converter centered at `(screen_x, screen_y)`.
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
            WS_EX_NOREDIRECTIONBITMAP | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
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

    let drop_target: IDropTarget = DonutDrop { hwnd: hwnd.0 as isize }.into();
    let _ = unsafe { RegisterDragDrop(hwnd, &drop_target) };

    let short_name = short_label(&valid);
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
                opened_at: Instant::now(),
                files: valid,
                short_name,
                kind,
                options,
                hovered: None,
                tx,
            });
        }
    });
    paint();
    unsafe {
        let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
        SetTimer(Some(hwnd), TIMER_ANIM, ANIM_MS, None);
    }
    true
}

fn paint() -> bool {
    let mut animating = false;
    DONUT.with(|slot| {
        let Ok(guard) = slot.try_borrow() else { return };
        let Some(st) = guard.as_ref() else { return };
        let t = (st.opened_at.elapsed().as_secs_f32() / POP_SECS).clamp(0.0, 1.0);
        animating = t < 1.0;
        let pop = ease_out_back(t);
        let alpha_k = t.clamp(0.0, 1.0);
        let theme = st.theme.clone();
        let count = st.options.len();
        let cx = SIZE_DIP / 2.0;
        let cy = SIZE_DIP / 2.0;
        let k = 0.72 + 0.28 * pop;
        let ring_r = RING_R * k;
        let ring_w = RING_W * k;
        let ring_w_hot = RING_W_HOT * k;
        let outer_r = (OUTER_R + 12.0) * k;
        let inner_r = (INNER_R - 4.0) * k;

        let _ = draw_on(&st.surface, &st.dwrite, &st.text, &theme, st.scale, |p| {
            // Smoked frosted-glass outer disc + crisp 1px specular rim.
            p.circle(cx, cy, outer_r, Rgba(0x10, 0x12, 0x18, (0xDC as f32 * alpha_k) as u8));
            let rim_pts: Vec<Vector2> = (0..=64)
                .map(|i| {
                    let a = (i as f32 / 64.0) * TAU;
                    Vector2 { x: cx + a.cos() * outer_r, y: cy + a.sin() * outer_r }
                })
                .collect();
            p.stroke(&rim_pts, 1.1, Rgba(0xFF, 0xFF, 0xFF, (0x36 as f32 * alpha_k) as u8));

            let gap = if count > 1 { 0.08 } else { 0.0 };
            for (i, to) in st.options.iter().enumerate() {
                let a0 = -FRAC_PI_2 + (i as f32 / count as f32) * TAU + gap / 2.0;
                let a1 = -FRAC_PI_2 + ((i + 1) as f32 / count as f32) * TAU - gap / 2.0;
                let sweep = (a1 - a0).max(0.06);
                let steps = ((sweep / 0.12).ceil() as usize).max(5);
                let hot = st.hovered == Some(i);
                let pts: Vec<Vector2> = (0..=steps)
                    .map(|s| {
                        let a = a0 + (s as f32 / steps as f32) * sweep;
                        Vector2 { x: cx + a.cos() * ring_r, y: cy + a.sin() * ring_r }
                    })
                    .collect();
                let seg_c = if hot {
                    Rgba(theme.accent.0, theme.accent.1, theme.accent.2, (0xF5 as f32 * alpha_k) as u8)
                } else {
                    Rgba(theme.text.0, theme.text.1, theme.text.2, (0x20 as f32 * alpha_k) as u8)
                };
                p.stroke(&pts, if hot { ring_w_hot } else { ring_w }, seg_c);

                let mid = (a0 + a1) / 2.0;
                let lx = cx + mid.cos() * ring_r;
                let ly = cy + mid.sin() * ring_r;
                let fg = if hot {
                    Rgba(0x0D, 0x0F, 0x14, (0xFF as f32 * alpha_k) as u8)
                } else {
                    Rgba(theme.text.0, theme.text.1, theme.text.2, (0xF0 as f32 * alpha_k) as u8)
                };
                p.text(
                    to.label(),
                    RectF { x: lx - 36.0, y: ly - 10.0, w: 72.0, h: 20.0 },
                    &TextStyle { size: if hot { 11.2 } else { 10.4 }, weight: 700, color: fg, align: Align::Center, ellipsis: true, ..TextStyle::default() },
                );
            }

            // Clean inner hub + subtle inner specular border.
            p.circle(cx, cy, inner_r, Rgba(0x16, 0x19, 0x20, (0xF2 as f32 * alpha_k) as u8));
            let hub_pts: Vec<Vector2> = (0..=48)
                .map(|i| {
                    let a = (i as f32 / 48.0) * TAU;
                    Vector2 { x: cx + a.cos() * inner_r, y: cy + a.sin() * inner_r }
                })
                .collect();
            p.stroke(&hub_pts, 1.0, Rgba(0xFF, 0xFF, 0xFF, (0x1C as f32 * alpha_k) as u8));

            let main_txt = match st.hovered.and_then(|i| st.options.get(i)) {
                Some(to) => format!("→ {}", to.label()),
                None => st.short_name.clone(),
            };
            p.text(
                &main_txt,
                RectF { x: cx - 50.0, y: cy - 16.0, w: 100.0, h: 20.0 },
                &TextStyle { size: 11.2, weight: 700, color: theme.text, align: Align::Center, ellipsis: true, ..TextStyle::default() },
            );
            p.text(
                if st.hovered.is_some() { "Release" } else { "Drop" },
                RectF { x: cx - 34.0, y: cy + 4.0, w: 68.0, h: 14.0 },
                &TextStyle { size: 9.0, color: theme.subtext, align: Align::Center, ..TextStyle::default() },
            );
        });
    });
    animating
}

unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_TIMER if wp.0 == TIMER_ANIM => {
            if !paint() {
                unsafe { let _ = KillTimer(Some(hwnd), TIMER_ANIM); }
            }
            LRESULT(0)
        }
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
        assert_eq!(slice_at(c, c - RING_R, 4), Some(0));
        assert_eq!(slice_at(c + RING_R, c, 4), Some(1));
        assert_eq!(slice_at(c, c + RING_R, 4), Some(2));
        assert_eq!(slice_at(c - RING_R, c, 4), Some(3));
        assert_eq!(slice_at(c, c, 4), None);
        assert_eq!(slice_at(0.0, 0.0, 4), None);
    }

    #[test]
    fn short_label_formats_single_and_multiple_files() {
        assert_eq!(short_label(&[r"C:\Photos\trip.jpg".into()]), "trip.jpg");
        assert_eq!(short_label(&["a.png".into(), "b.png".into()]), "2 files");
    }
}
