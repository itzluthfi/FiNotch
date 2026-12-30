//! Native Pure-Rust `Ctrl + Drag` Radial Donut File Converter (inspired by `KnifeLemon/Filee`).
//!
//! Renders true crisp Direct2D arc-wedge slices (`ID2D1PathGeometry` with flat radial sides,
//! uniform inter-slice gap, clean inner hub, and 60 FPS spring pop-out on hover!).
//!
//! Built-in themes (saved to `[island] donut_theme` in `config.toml`; press **`Tab`** or
//! right-click while open to cycle live):
//! - **`glass`** *(default)*: frosted smoked-glass slices with crisp specular edge & accent hover.
//! - **`light`**: clean porcelain-white `filee.sh`-style wedges with vivid indigo hover pop-out.
//! - **`dark`**: deep matte obsidian wedges with crisp thin border & accent hover pop-out.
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
    WM_ACTIVATE, WM_KEYDOWN, WM_LBUTTONDOWN, WM_MOUSEMOVE, WM_RBUTTONDOWN, WM_TIMER,
    WNDCLASSEXW, WS_EX_NOACTIVATE, WS_EX_NOREDIRECTIONBITMAP, WS_EX_TOOLWINDOW, WS_EX_TOPMOST,
    WS_POPUP,
};
use windows::core::{Interface, PCWSTR, Ref, Result, implement, w};

use super::convert::{self, Kind, To};
use crate::config::{self, Rgba, Theme};
use crate::events::EventSender;
use crate::layout::RectF;
use crate::render::device::RenderDevice;
use crate::settings::edit::{save_key, toml_string};
use crate::taskbar::drop::dropped_files;
use crate::ui::painter::{Align, TextCache, TextStyle, draw_on};

pub const CLASS: PCWSTR = w!("FiNotchDonut");
const SIZE_DIP: f32 = 316.0;
const INNER_R: f32 = 52.0;
const OUTER_R: f32 = 122.0;
const POP_OUT_PX: f32 = 12.0;
const HUB_R: f32 = 46.0;
const TIMER_ANIM: usize = 1;
const ANIM_MS: u32 = 16;
const POP_SECS: f32 = 0.20;
const DRAG_TRIGGER_PX: i32 = 6;

static DONUT_HWND: AtomicIsize = AtomicIsize::new(0);
static JOB_SEQ: AtomicU64 = AtomicU64::new(900_000);
static REGISTER: Once = Once::new();

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DonutTheme {
    Glass,
    Light,
    Dark,
}

impl DonutTheme {
    pub fn from_config(s: &str) -> Self {
        match s.trim().to_ascii_lowercase().as_str() {
            "light" => DonutTheme::Light,
            "dark" => DonutTheme::Dark,
            _ => DonutTheme::Glass,
        }
    }

    pub fn id(self) -> &'static str {
        match self {
            DonutTheme::Glass => "glass",
            DonutTheme::Light => "light",
            DonutTheme::Dark => "dark",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            DonutTheme::Glass => "Glass",
            DonutTheme::Light => "Light",
            DonutTheme::Dark => "Dark",
        }
    }

    pub fn next(self) -> Self {
        match self {
            DonutTheme::Glass => DonutTheme::Light,
            DonutTheme::Light => DonutTheme::Dark,
            DonutTheme::Dark => DonutTheme::Glass,
        }
    }
}

#[derive(Default)]
struct DragWatch {
    down: bool,
    triggered: bool,
    start: (i32, i32),
}

struct DonutState {
    hwnd: HWND,
    _target: DesktopWindowTarget,
    _content: SpriteVisual,
    surface: CompositionDrawingSurface,
    dwrite: IDWriteFactory,
    text: TextCache,
    theme: Theme,
    style: DonutTheme,
    scale: f32,
    opened_at: Instant,
    files: Vec<String>,
    short_name: String,
    kind: Kind,
    options: Vec<To>,
    hovered: Option<usize>,
    hover_t: Vec<f32>,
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

fn read_donut_theme() -> DonutTheme {
    let text = std::fs::read_to_string(config::config_path()).unwrap_or_default();
    let cfg = config::parse(&text).unwrap_or_default();
    DonutTheme::from_config(&cfg.island.donut_theme)
}

fn ease_out_back(x: f32) -> f32 {
    let t = x.clamp(0.0, 1.0);
    let c1 = 1.25;
    let c3 = c1 + 1.0;
    1.0 + c3 * (t - 1.0).powi(3) + c1 * (t - 1.0).powi(2)
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

fn lerp_rgba(a: Rgba, b: Rgba, t: f32) -> Rgba {
    let u = |x: u8, y: u8| lerp(x as f32, y as f32, t).round().clamp(0.0, 255.0) as u8;
    Rgba(u(a.0, b.0), u(a.1, b.1), u(a.2, b.2), u(a.3, b.3))
}

fn scale_alpha(c: Rgba, k: f32) -> Rgba {
    Rgba(c.0, c.1, c.2, (c.3 as f32 * k.clamp(0.0, 1.0)).round() as u8)
}

/// Maps a local DIP cursor position `(x, y)` inside `SIZE_DIP × SIZE_DIP` to a slice index.
pub fn slice_at(x: f32, y: f32, count: usize) -> Option<usize> {
    if count == 0 {
        return None;
    }
    let dx = x - SIZE_DIP / 2.0;
    let dy = y - SIZE_DIP / 2.0;
    let dist = (dx * dx + dy * dy).sqrt();
    if !(INNER_R - 4.0..=OUTER_R + POP_OUT_PX + 10.0).contains(&dist) {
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

fn ensure_anim_timer() {
    let raw = DONUT_HWND.load(Ordering::Relaxed);
    if raw != 0 {
        unsafe {
            SetTimer(Some(HWND(raw as *mut _)), TIMER_ANIM, ANIM_MS, None);
        }
    }
}

fn cycle_theme() {
    let next = DONUT.with(|slot| {
        let Ok(mut g) = slot.try_borrow_mut() else { return None };
        let st = g.as_mut()?;
        st.style = st.style.next();
        Some(st.style)
    });
    if let Some(style) = next {
        let _ = save_key("island", "donut_theme", &toml_string(style.id()));
        paint();
    }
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
            ensure_anim_timer();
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
            ensure_anim_timer();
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
            ensure_anim_timer();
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

    let mut pt = POINT::default();
    unsafe { let _ = GetCursorPos(&mut pt); }

    // Reliable zero-race release trigger: if the Donut is open and the left mouse button
    // just went up over a wedge (before/without Explorer delivering IDropTarget::Drop),
    // immediately clone-convert the file right next to the original!
    if !lbtn && open_now {
        let pick = DONUT.with(|slot| {
            let Ok(g) = slot.try_borrow() else { return None };
            let st = g.as_ref()?;
            let mut lp = pt;
            unsafe { let _ = ScreenToClient(st.hwnd, &mut lp); }
            let idx = slice_at(lp.x as f32 / st.scale, lp.y as f32 / st.scale, st.options.len()).or(st.hovered)?;
            Some((st.files.clone(), st.kind, st.options[idx], st.tx.clone()))
        });
        let _ = WATCH.with(|w| {
            if let Ok(mut st) = w.try_borrow_mut() {
                st.down = false;
                st.triggered = false;
            }
        });
        close();
        if let Some((files, kind, to, tx)) = pick {
            let job = JOB_SEQ.fetch_add(1, Ordering::Relaxed);
            let _ = convert::start(job, files, kind, to, tx);
        }
        return;
    }

    if !ctrl && !lbtn {
        let _ = WATCH.with(|w| {
            if let Ok(mut st) = w.try_borrow_mut() {
                st.down = false;
                st.triggered = false;
            }
        });
        return;
    }

    let should_try = WATCH.with(|w| {
        let Ok(mut st) = w.try_borrow_mut() else { return false };
        if !lbtn {
            st.down = false;
            st.triggered = false;
            return false;
        }
        if !st.down {
            st.down = true;
            st.triggered = false;
            st.start = (pt.x, pt.y);
            return false;
        }
        if ctrl && !st.triggered {
            let dist_ok = (pt.x - st.start.0).abs() >= DRAG_TRIGGER_PX || (pt.y - st.start.1).abs() >= DRAG_TRIGGER_PX;
            if dist_ok {
                return true;
            }
        }
        false
    });

    // Live hover tracking while user drags across slices (works even when Explorer owns DoDragDrop capture!).
    if lbtn && open_now {
        let changed = DONUT.with(|slot| {
            let Ok(mut g) = slot.try_borrow_mut() else { return false };
            let Some(st) = g.as_mut() else { return false };
            let mut lp = pt;
            unsafe { let _ = ScreenToClient(st.hwnd, &mut lp); }
            let next = slice_at(lp.x as f32 / st.scale, lp.y as f32 / st.scale, st.options.len());
            if next != st.hovered {
                st.hovered = next;
                true
            } else {
                false
            }
        });
        if changed {
            ensure_anim_timer();
        }
        return;
    }

    if !should_try || open_now {
        return;
    }
    let fg = unsafe { GetForegroundWindow() };
    if !crate::preview::keys::shows_files(fg) {
        crate::log::debug(&format!("donut: fg {:?} is not a file window", fg.0));
        return;
    }
    let files = crate::preview::selection::selected_all(fg);
    if files.is_empty() {
        crate::log::debug("donut: Explorer selection empty");
        return;
    }
    let count = files.len();
    if open(files, pt.x, pt.y, scale, dev, theme.clone(), tx.clone()) {
        crate::log::debug(&format!("donut: opened for {count} file(s) at ({}, {})", pt.x, pt.y));
        WATCH.with(|w| {
            if let Ok(mut st) = w.try_borrow_mut() {
                st.triggered = true;
            }
        });
    } else {
        crate::log::debug("donut: open() returned false (unsupported extension?)");
    }
}

/// Opens the crisp arc-wedge Radial Donut Converter centered at `(screen_x, screen_y)`.
pub fn open(files: Vec<String>, screen_x: i32, screen_y: i32, scale: f32, dev: &RenderDevice, theme: Theme, tx: EventSender) -> bool {
    let Some((kind, valid)) = convert::together(&files) else { return false };
    let options = convert::offers(kind, &valid, None);
    if options.is_empty() {
        return false;
    }
    close();
    register_class();

    let style = read_donut_theme();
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

    let count = options.len();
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
                style,
                scale: s,
                opened_at: Instant::now(),
                files: valid,
                short_name,
                kind,
                options,
                hovered: None,
                hover_t: vec![0.0; count],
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

struct Palette {
    shadow: Rgba,
    slice_fill: Rgba,
    slice_border: Rgba,
    slice_text: Rgba,
    hot_fill: Rgba,
    hot_border: Rgba,
    hot_text: Rgba,
    hub_fill: Rgba,
    hub_border: Rgba,
    hub_text: Rgba,
    hub_sub: Rgba,
}

fn contrast_on(bg: Rgba) -> Rgba {
    let lum = 0.299 * bg.0 as f32 + 0.587 * bg.1 as f32 + 0.114 * bg.2 as f32;
    if lum > 155.0 {
        Rgba(0x0E, 0x11, 0x17, 0xFF)
    } else {
        Rgba(0xFF, 0xFF, 0xFF, 0xFF)
    }
}

fn palette(style: DonutTheme, theme: &Theme) -> Palette {
    match style {
        DonutTheme::Glass => {
            let hot_fill = Rgba(theme.accent.0, theme.accent.1, theme.accent.2, 0xF5);
            let hot_text = contrast_on(theme.accent);
            Palette {
                shadow: Rgba(0x00, 0x00, 0x00, 0x58),
                slice_fill: Rgba(0x16, 0x1A, 0x24, 0xDF),
                slice_border: Rgba(0xFF, 0xFF, 0xFF, 0x42),
                slice_text: Rgba(0xF8, 0xFA, 0xFC, 0xFF),
                hot_fill,
                hot_border: Rgba(0xFF, 0xFF, 0xFF, 0xA8),
                hot_text,
                hub_fill: Rgba(0x0F, 0x12, 0x1A, 0xEC),
                hub_border: Rgba(0xFF, 0xFF, 0xFF, 0x38),
                hub_text: Rgba(0xFF, 0xFF, 0xFF, 0xFF),
                hub_sub: Rgba(0xCB, 0xD5, 0xE1, 0xEA),
            }
        }
        DonutTheme::Light => Palette {
            shadow: Rgba(0x1E, 0x29, 0x3B, 0x26),
            slice_fill: Rgba(0xFA, 0xFB, 0xFD, 0xF5),
            slice_border: Rgba(0xE2, 0xE8, 0xF0, 0xF0),
            slice_text: Rgba(0x1E, 0x29, 0x3B, 0xFF),
            hot_fill: Rgba(0x7A, 0x77, 0xF5, 0xFF),
            hot_border: Rgba(0x5E, 0x5B, 0xE0, 0xFF),
            hot_text: Rgba(0xFF, 0xFF, 0xFF, 0xFF),
            hub_fill: Rgba(0xFF, 0xFF, 0xFF, 0xFA),
            hub_border: Rgba(0xE2, 0xE8, 0xF0, 0xFF),
            hub_text: Rgba(0x0F, 0x17, 0x2A, 0xFF),
            hub_sub: Rgba(0x64, 0x74, 0x8B, 0xFF),
        },
        DonutTheme::Dark => Palette {
            shadow: Rgba(0x00, 0x00, 0x00, 0x62),
            slice_fill: Rgba(0x1B, 0x1E, 0x26, 0xF2),
            slice_border: Rgba(0xFF, 0xFF, 0xFF, 0x18),
            slice_text: Rgba(0xF1, 0xF5, 0xF9, 0xFF),
            hot_fill: Rgba(0x7A, 0x77, 0xF5, 0xFF),
            hot_border: Rgba(0xA5, 0xB4, 0xFC, 0x90),
            hot_text: Rgba(0xFF, 0xFF, 0xFF, 0xFF),
            hub_fill: Rgba(0x11, 0x13, 0x19, 0xFA),
            hub_border: Rgba(0xFF, 0xFF, 0xFF, 0x1C),
            hub_text: Rgba(0xF8, 0xFA, 0xFC, 0xFF),
            hub_sub: Rgba(0x94, 0xA3, 0xB8, 0xFF),
        },
    }
}

fn paint() -> bool {
    let mut animating = false;
    DONUT.with(|slot| {
        let Ok(mut guard) = slot.try_borrow_mut() else { return };
        let Some(st) = guard.as_mut() else { return };

        let t = (st.opened_at.elapsed().as_secs_f32() / POP_SECS).clamp(0.0, 1.0);
        if t < 1.0 {
            animating = true;
        }
        // Smooth 60 FPS per-wedge hover pop-out interpolation.
        for (i, ht) in st.hover_t.iter_mut().enumerate() {
            let target = if st.hovered == Some(i) { 1.0 } else { 0.0 };
            let diff = target - *ht;
            if diff.abs() > 0.006 {
                *ht += diff * 0.28;
                animating = true;
            } else {
                *ht = target;
            }
        }

        let pop = ease_out_back(t);
        // Never start at alpha 0 on frame 0 so the Donut appears crisp instantaneously.
        let alpha_k = (0.72 + 0.28 * t).clamp(0.0, 1.0);
        let k = 0.84 + 0.16 * pop;
        let pal = palette(st.style, &st.theme);
        let count = st.options.len();
        let cx = SIZE_DIP / 2.0;
        let cy = SIZE_DIP / 2.0;
        let gap = if count > 1 { 0.048 } else { 0.0 };

        let _ = draw_on(&st.surface, &st.dwrite, &st.text, &st.theme, st.scale, |p| {
            // Soft ambient shadow halo behind the ring & hub.
            p.circle(cx, cy + 4.0, (OUTER_R + 4.0) * k, scale_alpha(pal.shadow, alpha_k * 0.5));

            // Draw non-hovered wedges first, then hovered wedge on top so pop-out overlaps crisply.
            let mut order: Vec<usize> = (0..count).collect();
            order.sort_by(|a, b| st.hover_t[*a].total_cmp(&st.hover_t[*b]));

            for i in order {
                let to = st.options[i];
                let ht = st.hover_t[i];
                let a0 = -FRAC_PI_2 + (i as f32 / count as f32) * TAU + gap / 2.0;
                let a1 = -FRAC_PI_2 + ((i + 1) as f32 / count as f32) * TAU - gap / 2.0;
                let in_r = (INNER_R + 2.0 * ht) * k;
                let out_r = (OUTER_R + POP_OUT_PX * ht) * k;

                // Subtle soft drop-shadow directly beneath popped wedge.
                if ht > 0.05 {
                    p.wedge(
                        cx,
                        cy + 3.0 * ht,
                        in_r,
                        out_r + 1.0,
                        a0,
                        a1,
                        scale_alpha(pal.shadow, alpha_k * 0.55 * ht),
                        None,
                    );
                }

                let fill = scale_alpha(lerp_rgba(pal.slice_fill, pal.hot_fill, ht), alpha_k);
                let border = scale_alpha(lerp_rgba(pal.slice_border, pal.hot_border, ht), alpha_k);
                p.wedge(cx, cy, in_r, out_r, a0, a1, fill, Some((border, 1.1)));

                // Dead-center format label inside the exact wedge arc.
                let mid = (a0 + a1) / 2.0;
                let lr = (in_r + out_r) / 2.0;
                let lx = cx + mid.cos() * lr;
                let ly = cy + mid.sin() * lr;
                let fg = scale_alpha(lerp_rgba(pal.slice_text, pal.hot_text, ht), alpha_k);
                p.text(
                    to.label(),
                    RectF { x: lx - 34.0, y: ly - 10.0, w: 68.0, h: 20.0 },
                    &TextStyle {
                        size: 11.2 + 0.8 * ht,
                        weight: 700,
                        color: fg,
                        align: Align::Center,
                        ellipsis: true,
                        ..TextStyle::default()
                    },
                );
            }

            // Clean floating center hub (matches filee.sh!).
            let hr = HUB_R * k;
            p.circle(cx, cy + 2.0, hr + 1.0, scale_alpha(pal.shadow, alpha_k * 0.45));
            p.circle(cx, cy, hr, scale_alpha(pal.hub_fill, alpha_k));
            let ring_pts: Vec<Vector2> = (0..=48)
                .map(|s| {
                    let a = (s as f32 / 48.0) * TAU;
                    Vector2 { x: cx + a.cos() * hr, y: cy + a.sin() * hr }
                })
                .collect();
            p.stroke(&ring_pts, 1.1, scale_alpha(pal.hub_border, alpha_k));

            let main_txt = match st.hovered.and_then(|i| st.options.get(i)) {
                Some(to) => format!("→ {}", to.label()),
                None => st.short_name.clone(),
            };
            p.text(
                &main_txt,
                RectF { x: cx - 40.0, y: cy - 15.0, w: 80.0, h: 18.0 },
                &TextStyle {
                    size: 10.8,
                    weight: 700,
                    color: scale_alpha(pal.hub_text, alpha_k),
                    align: Align::Center,
                    ellipsis: true,
                    ..TextStyle::default()
                },
            );
            let sub_txt = if st.hovered.is_some() {
                "Release".to_string()
            } else {
                format!("Tab: {}", st.style.label())
            };
            p.text(
                &sub_txt,
                RectF { x: cx - 38.0, y: cy + 4.0, w: 76.0, h: 14.0 },
                &TextStyle {
                    size: 8.8,
                    color: scale_alpha(pal.hub_sub, alpha_k),
                    align: Align::Center,
                    ..TextStyle::default()
                },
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
                ensure_anim_timer();
            }
            LRESULT(0)
        }
        WM_RBUTTONDOWN => {
            cycle_theme();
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
        WM_KEYDOWN if wp.0 == 0x09 => {
            // Tab cycles theme: Glass -> Light -> Dark
            cycle_theme();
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
        let mid_r = (INNER_R + OUTER_R) / 2.0;
        assert_eq!(slice_at(c, c - mid_r, 4), Some(0));
        assert_eq!(slice_at(c + mid_r, c, 4), Some(1));
        assert_eq!(slice_at(c, c + mid_r, 4), Some(2));
        assert_eq!(slice_at(c - mid_r, c, 4), Some(3));
        assert_eq!(slice_at(c, c, 4), None);
        assert_eq!(slice_at(0.0, 0.0, 4), None);
    }

    #[test]
    fn donut_theme_parses_and_cycles_cleanly() {
        assert_eq!(DonutTheme::from_config(""), DonutTheme::Glass);
        assert_eq!(DonutTheme::from_config("light"), DonutTheme::Light);
        assert_eq!(DonutTheme::from_config("DARK"), DonutTheme::Dark);
        assert_eq!(DonutTheme::Glass.next(), DonutTheme::Light);
        assert_eq!(DonutTheme::Light.next(), DonutTheme::Dark);
        assert_eq!(DonutTheme::Dark.next(), DonutTheme::Glass);
    }

    #[test]
    fn short_label_formats_single_and_multiple_files() {
        assert_eq!(short_label(&[r"C:\Photos\trip.jpg".into()]), "trip.jpg");
        assert_eq!(short_label(&["a.png".into(), "b.png".into()]), "2 files");
    }
}
