//! The Settings window: a normal app window with Windows 11 acrylic glass,
//! a sidebar of pages with coloured icons, and rows of switches, choices
//! and sliders grouped into glass cards. Every change is
//! written straight into config.toml, which the island already watches, so
//! it applies live.

use std::cell::Cell;
use std::ops::Range;
use std::time::{Duration, Instant};

use windows::Foundation::Numerics::Vector2;
use windows::UI::Composition::Desktop::DesktopWindowTarget;
use windows::UI::Composition::{CompositionDrawingSurface, CompositionStretch, SpriteVisual};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows::Win32::Graphics::Dwm::{
    DWMSBT_MAINWINDOW, DWMWA_CAPTION_COLOR, DWMWA_SYSTEMBACKDROP_TYPE, DWMWA_TEXT_COLOR, DWMWA_USE_IMMERSIVE_DARK_MODE,
    DwmExtendFrameIntoClientArea,
    DwmSetWindowAttribute,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::WinRT::Composition::ICompositorDesktopInterop;
use windows::Win32::UI::Controls::MARGINS;
use windows::Win32::UI::HiDpi::GetDpiForWindow;
use windows::Win32::UI::Input::KeyboardAndMouse::{ReleaseCapture, SetCapture, TME_LEAVE, TRACKMOUSEEVENT, TrackMouseEvent};
use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::{
    CS_HREDRAW, CS_VREDRAW, KillTimer, SetTimer, WM_TIMER, HWND_NOTOPMOST, HWND_TOPMOST, SWP_NOMOVE, SWP_NOSIZE, CW_USEDEFAULT, CreateWindowExW, DefWindowProcW, DestroyWindow, GWLP_USERDATA, GetClientRect,
    GetSystemMetrics, GetWindowLongPtrW, HICON, IDC_ARROW, IMAGE_ICON, IsIconic, LR_DEFAULTCOLOR, LoadCursorW, LoadIconW, LoadImageW, MINMAXINFO,
    SM_CXSMICON, SM_CYSMICON, RegisterClassExW, SW_RESTORE, SW_SHOWNORMAL,
    SWP_NOACTIVATE, SWP_NOZORDER, SetForegroundWindow, SetWindowLongPtrW, SetWindowPos, SetWindowTextW, ShowWindow, WM_ACTIVATE, WM_CAPTURECHANGED,
    WM_CHAR, WM_CLOSE, WM_DPICHANGED, WM_GETMINMAXINFO, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MOUSEMOVE, WM_MOUSEWHEEL, WM_NCDESTROY,
    WM_SIZE, WNDCLASSEXW, WS_EX_NOREDIRECTIONBITMAP, WS_OVERLAPPEDWINDOW,
};
use windows::core::{BOOL, HSTRING, Interface, PCWSTR, Result, w};

use super::apps::{self, AppsHit};
use super::calendars::{self, CalHit, PROVIDERS};
use super::edit::{SaveError, toml_array, toml_string};
use super::files::{FilesHit, FilesState};
use crate::calendar::feeds::{self, Check};
use super::model::{Control, Page, Row, cards, chosen_language, languages, needs, pages, slider_toml, slider_value, toggle_panel};
use super::widgets::{self, INSET, Look, Pointer, R_CARD, R_CONTROL, WHITE, faint, ink, lit};
use crate::backup;
use crate::config::{self, Config, Rgba, Theme};
use crate::i18n::{tr, trf};
use crate::layout::RectF;
use crate::log;
use crate::render::device::RenderDevice;
use crate::update::Status;
use crate::ui::painter::{Align, Painter, TextCache, TextStyle, draw_on};
use crate::ui::touch;

const CLASS: PCWSTR = w!("FiNotchSettings");
const START_W: f32 = 940.0;
const START_H: f32 = 660.0;
const MIN_W: f32 = 780.0;
const MIN_H: f32 = 520.0;
const SIDEBAR_W: f32 = 236.0;
const PAD: f32 = 32.0;
/// Where the page's title and the line under it sit.
const TITLE_Y: f32 = 26.0;
const SUBTITLE_Y: f32 = 64.0;
/// The colour of what went wrong.
const TROUBLE: Rgba = Rgba(0xFF, 0x8A, 0x8A, 0xFF);
/// Where the page's cards start to show (they scroll under the title).
const TOP: f32 = 104.0;
/// Pages get no wider than this, however wide the window.
const CONTENT_MAX_W: f32 = 1400.0;
/// Between two cards.
const CARD_GAP: f32 = 18.0;
/// Room left under the last card when scrolled to the end.
const BOTTOM_ROOM: f32 = 28.0;
const WHEEL_STEP: f32 = 60.0;
/// The sidebar's pages: where the first is, how far apart, how tall.
const NAV_TOP: f32 = 76.0;
const NAV_STEP: f32 = 34.0;
const NAV_H: f32 = 31.0;
/// From the window's side to a sidebar line.
const NAV_X: f32 = 8.0;
/// A sidebar line's icon, and the accent bar of the chosen one.
const NAV_ICON: f32 = 16.0;
const NAV_BAR_W: f32 = 3.0;
const NAV_BAR_H: f32 = 16.0;
/// The Support link's gap from the sidebar's foot, and its heart's colour.
const SUPPORT_FOOT: f32 = 16.0;
const SUPPORT_PINK: Rgba = Rgba(0xE0, 0x4F, 0x8A, 0xFF);
/// The island preview at the top of Appearance.
const PREVIEW_H: f32 = 122.0;
/// Windows' message when the pointer leaves the window.
const WM_MOUSELEAVE: u32 = 0x02A3;
/// Set in a mouse message's wparam while the left button is down.
const MK_LBUTTON: usize = 0x0001;

thread_local! {
    /// The open window, so the tray brings it forward instead of opening a second.
    static OPEN: Cell<isize> = const { Cell::new(0) };
}

#[derive(Clone, Debug)]
enum Hit {
    Nav(usize),
    Toggle(&'static str, &'static str, bool),
    Choice(&'static str, &'static str, &'static str),
    Language(&'static str),
    Slider(usize, RectF),
    Panel(&'static str, bool),
    Theme(String),
    Unmute(String),
    /// Keep the clipboard copies of this app again.
    Unskip(String),
    OpenData,
    OpenConfig,
    /// Save a backup, choose one, put the chosen one in place, or not.
    Export,
    ChooseBackup,
    Restore,
    ForgetBackup,
    Project,
    Support,
    CloseQris,
    Channel,
    CheckUpdate,
    InstallUpdate,
    Cal(CalHit),
    Apps(AppsHit),
    AiPreset(usize),
    AiModelChip(&'static str),
    AiFocus(AiField),
    AiSaveUrlModel,
    AiPasteUrl,
    AiPasteModel,
    AiAddKey,
    AiPasteKey,
    AiSelectKey(usize),
    AiRemoveKey(usize),
    AiTestKey(usize),
    AiGetFreeKey,
    AiClearKey,
    AiTest,
    McpCopy,
    PetSkin(&'static str),
    Files(FilesHit),
    Info(&'static str),
}

fn row_info(row: &Row) -> Option<&'static str> {
    let (t, k) = match row.control {
        Control::Toggle { table, key, .. }
        | Control::Choice { table, key, .. }
        | Control::Slider { table, key, .. } => (table, key),
        _ => return None,
    };
    match (t, k) {
        ("island", "reserve") => Some("Membuat strip kosong ~40 px di sepanjang tepi atas layar agar browser & aplikasi maximized berhenti di bawah notch. Matikan jika browser terasa ada celah kosong di atas (lalu buka ulang aplikasi)."),
        ("island", "solid") => Some("Menutup efek kaca transparan saat pill diam agar warna jendela di belakangnya tidak tembus ke pill."),
        ("music", "tint") => Some("Warna pill otomatis berubah mengikuti sampul album saat lagu/YouTube diputar. Matikan jika ingin warna pill selalu konsisten."),
        ("island", "edge_highlight") => Some("Menambahkan garis tepi kaca tipis 1 px supaya notch tetap kontras di atas wallpaper gelap."),
        ("island", "donut_theme") => Some("Tema menu radial Ctrl+Drag saat konversi file. Bisa diganti cepat dengan menekan Tab atau klik kanan saat Donut terbuka."),
        ("taskbar", "under") => Some("Saat mati, jendela maximized berhenti di samping/atas dock supaya tidak tertutup dock."),
        ("taskbar", "autohide") => Some("Matikan jika ingin dock selalu muncul. Saat aktif, arahkan kursor ke tepi layar (area 6 px) untuk memunculkannya."),
        ("island", "pip_mode") => Some("Smart: muncul otomatis saat tidak mengganggu. Floating Pet: kucing pixel hidup di desktop (bisa di-drag, lempar, dan dielus untuk hati)."),
        _ => None,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum AiField {
    Url,
    Model,
    Key,
}

/// Looks again while a calendar link is being checked.
const TIMER_CHECK: usize = 1;
/// Looks again while the apps on this PC are being read.
const TIMER_APPS: usize = 2;
const CHECK_MS: u32 = 250;
/// Redraws a switch while it slides.
const TIMER_SLIDE: usize = 3;
/// Looks again while Windows' dialog for a backup is up.
const TIMER_BACKUP: usize = 4;
/// Animates scanning/cleaning progress on the File & Disk page (0 ms when idle).
const TIMER_FILES: usize = 5;
const FILES_FRAME_MS: u32 = 33;
const SLIDE_FRAME_MS: u32 = 15;

struct Win {
    hwnd: HWND,
    dev: RenderDevice,
    _target: DesktopWindowTarget,
    content: SpriteVisual,
    surface: CompositionDrawingSurface,
    text: TextCache,
    view: View,
    hits: Vec<(RectF, Hit)>,
    /// A finger down: where, its last height, and whether it has dragged.
    finger: Option<((f32, f32), f32, bool)>,
    /// Windows will say when the mouse leaves.
    tracking: bool,
    scale: f32,
    /// The title bar and Mica are light.
    light: bool,
}

/// What the window shows, and everything needed to draw it.
struct View {
    pages: Vec<Page>,
    page: usize,
    cfg: Config,
    scroll: f32,
    /// Slider being dragged: (row index, track, value shown).
    drag: Option<(usize, RectF, f32)>,
    /// Whose steps "Your calendars" shows.
    provider: usize,
    /// What the last Paste link found wrong.
    apps_said: Option<&'static str>,
    ai_status: Option<String>,
    /// Why the last change wasn't saved, until one is.
    unsaved: Option<String>,
    /// The mouse, for what lights up under it.
    ptr: Pointer,
    /// The client area in DIPs.
    size: (f32, f32),
    /// The switch flipped last: its table, key, the side it went to, and when.
    flip: Option<(&'static str, &'static str, bool, Instant)>,
    /// In-app QRIS support modal state and lazily decoded embedded image.
    show_qris: bool,
    qris_bmp: Option<windows::Win32::Graphics::Direct2D::ID2D1Bitmap1>,
    /// Lazy-loaded `Oneko` pet preview thumbnails (empty until `Cursor Cat` page opens).
    pet_thumbs: Vec<(&'static str, Option<windows::Win32::Graphics::Direct2D::ID2D1Bitmap1>)>,
    /// Editable AI form state & focus.
    ai_focus: Option<AiField>,
    ai_url_buf: String,
    ai_model_buf: String,
    ai_key_buf: String,
    /// Native File Explorer, Disk Cleaner & Analyzer state.
    files: FilesState,
    /// Pinned contextual `(i)` info popover text (toggled on click, also previews on hover).
    info_open: Option<(&'static str, RectF)>,
    /// Per-key test results (`key_index -> (ok, short_label)`).
    ai_key_status: Vec<(usize, bool, String)>,
}

/// Opens the Settings window, or brings it forward if it is already open.
pub fn open(dev: &RenderDevice) {
    open_page(dev, None);
}

/// Opens the Settings window straight to a specific page (e.g. `"AI"`).
pub fn open_page(dev: &RenderDevice, page_title: Option<&str>) {
    let open = OPEN.with(|o| o.get());
    if open != 0 {
        let h = HWND(open as *mut _);
        if let Some(title) = page_title
            && let Some(w) = state(h)
            && let Some(idx) = w.view.pages.iter().position(|p| p.title == title)
        {
            w.view.page = idx;
            w.view.scroll = 0.0;
            if title == "Cursor Pet" {
                w.ensure_pet_thumbs();
            }
            if title == "File & Disk" {
                w.view.files.ensure_tab_loaded();
                if w.view.files.is_busy() {
                    unsafe {
                        SetTimer(Some(h), TIMER_FILES, FILES_FRAME_MS, None);
                    }
                }
            }
            w.redraw();
        }
        unsafe {
            if IsIconic(h).as_bool() {
                let _ = ShowWindow(h, SW_RESTORE);
            }
            raise(h);
        }
        return;
    }
    if let Err(e) = create(dev) {
        log::debug(&format!("settings window failed: {e}"));
        return;
    }
    if let Some(title) = page_title
        && let Some(w) = state(HWND(OPEN.get() as *mut _))
        && let Some(idx) = w.view.pages.iter().position(|p| p.title == title)
    {
        w.view.page = idx;
        w.view.scroll = 0.0;
        if title == "File & Disk" {
            w.view.files.ensure_tab_loaded();
            if w.view.files.is_busy() {
                unsafe {
                    SetTimer(Some(w.hwnd), TIMER_FILES, FILES_FRAME_MS, None);
                }
            }
        }
        w.redraw();
    }
}

/// Something it shows has changed elsewhere.
pub fn refresh() {
    if let Some(w) = state(HWND(OPEN.get() as *mut _)) {
        w.redraw();
    }
}

/// The settings themselves mean something else now.
pub fn reread() {
    if let Some(w) = state(HWND(OPEN.get() as *mut _)) {
        w.view.cfg = read_config();
        w.retitle();
        w.redraw();
    }
}

fn create(dev: &RenderDevice) -> Result<()> {
    unsafe {
        let instance = GetModuleHandleW(None)?;
        let wc = WNDCLASSEXW {
            cbSize: size_of::<WNDCLASSEXW>() as u32,
            style: CS_HREDRAW | CS_VREDRAW,
            lpfnWndProc: Some(wndproc),
            hInstance: instance.into(),
            hCursor: LoadCursorW(None, IDC_ARROW)?,
            // The app icon (resource 1) on the title bar and taskbar button.
            hIcon: LoadIconW(Some(instance.into()), PCWSTR(1 as _)).unwrap_or_default(),
            hIconSm: LoadImageW(Some(instance.into()), PCWSTR(1 as _), IMAGE_ICON, GetSystemMetrics(SM_CXSMICON), GetSystemMetrics(SM_CYSMICON), LR_DEFAULTCOLOR)
                .map(|h| HICON(h.0))
                .unwrap_or_default(),
            lpszClassName: CLASS,
            ..Default::default()
        };
        RegisterClassExW(&wc);
        let hwnd = CreateWindowExW(
            WS_EX_NOREDIRECTIONBITMAP,
            CLASS,
            &HSTRING::from(tr("FiNotch Settings")),
            WS_OVERLAPPEDWINDOW,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            START_W as i32,
            START_H as i32,
            None,
            None,
            Some(instance.into()),
            None,
        )?;
        let scale = GetDpiForWindow(hwnd) as f32 / 96.0;
        let _ = SetWindowPos(hwnd, None, 0, 0, (START_W * scale) as i32, (START_H * scale) as i32, SWP_NOZORDER | SWP_NOACTIVATE | SWP_NOMOVE);
        glass(hwnd, false);
        let win = Win::new(hwnd, dev.clone(), scale)?;
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, Box::into_raw(Box::new(win)) as isize);
        OPEN.with(|o| o.set(hwnd.0 as isize));
        let _ = ShowWindow(hwnd, SW_SHOWNORMAL);
        raise(hwnd);
        if let Some(w) = state(hwnd) {
            w.layout();
        }
    }
    Ok(())
}

/// Brings the window to the front. Windows may refuse focus to a process
/// the user isn't using, so it is also lifted in the z-order directly.
pub fn raise(h: HWND) {
    unsafe {
        let _ = SetWindowPos(h, Some(HWND_TOPMOST), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE);
        let _ = SetWindowPos(h, Some(HWND_NOTOPMOST), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE);
        let _ = SetForegroundWindow(h);
    }
}

/// The title bar and its title: Windows' own, so the Mica behind the window
/// runs up through it as in Windows' Settings.
const CAPTION: u32 = 0xFFFF_FFFF;
const CAPTION_TEXT: u32 = 0xFFFF_FFFF;

/// The window's colour where Windows shows no Mica (transparency off).
const SOLID: Rgba = Rgba(0x20, 0x20, 0x20, 0xFF);
const SOLID_LIGHT: Rgba = Rgba(0xF3, 0xF3, 0xF3, 0xFF);
/// `TROUBLE` on a light window.
const TROUBLE_LIGHT: Rgba = Rgba(0xC4, 0x2B, 0x1C, 0xFF);

/// Dark or light title bar and Windows 11's Mica behind the whole window.
pub fn glass(hwnd: HWND, light: bool) {
    unsafe {
        let dark = BOOL::from(!light);
        let _ = DwmSetWindowAttribute(hwnd, DWMWA_USE_IMMERSIVE_DARK_MODE, (&dark as *const BOOL).cast(), size_of::<BOOL>() as u32);
        // Older Windows 11 builds ignore these and keep the dark title bar.
        for (attr, color) in [(DWMWA_CAPTION_COLOR, CAPTION), (DWMWA_TEXT_COLOR, CAPTION_TEXT)] {
            let _ = DwmSetWindowAttribute(hwnd, attr, (&color as *const u32).cast(), size_of::<u32>() as u32);
        }
        if !crate::winver::is_11() {
            // No Mica: the window paints its own background.
            return;
        }
        let kind = DWMSBT_MAINWINDOW;
        let _ = DwmSetWindowAttribute(hwnd, DWMWA_SYSTEMBACKDROP_TYPE, &kind as *const _ as *const std::ffi::c_void, size_of_val(&kind) as u32);
        let m = MARGINS { cxLeftWidth: -1, cxRightWidth: -1, cyTopHeight: -1, cyBottomHeight: -1 };
        let _ = DwmExtendFrameIntoClientArea(hwnd, &m);
    }
}

fn state(hwnd: HWND) -> Option<&'static mut Win> {
    let p = unsafe { GetWindowLongPtrW(hwnd, GWLP_USERDATA) } as *mut Win;
    // SAFETY: set from Box::into_raw in `create`, cleared in WM_NCDESTROY; only
    // this window's procedure (one UI thread) touches it.
    unsafe { p.as_mut() }
}

extern "system" fn wndproc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if msg == WM_NCDESTROY {
        let p = unsafe { SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0) } as *mut Win;
        if !p.is_null() {
            drop(unsafe { Box::from_raw(p) });
        }
        OPEN.with(|o| o.set(0));
        return unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) };
    }
    if msg == WM_GETMINMAXINFO {
        let scale = unsafe { GetDpiForWindow(hwnd) } as f32 / 96.0;
        let info = unsafe { &mut *(lparam.0 as *mut MINMAXINFO) };
        info.ptMinTrackSize.x = (MIN_W * scale) as i32;
        info.ptMinTrackSize.y = (MIN_H * scale) as i32;
        return LRESULT(0);
    }
    match state(hwnd) {
        Some(w) => w.handle(msg, wparam, lparam).unwrap_or_else(|| unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }),
        None => unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) },
    }
}

impl Win {
    fn new(hwnd: HWND, dev: RenderDevice, scale: f32) -> Result<Win> {
        // What an earlier window was told is no news; a dialog still up is.
        backup::forget();
        if backup::state() == backup::State::Choosing {
            unsafe {
                SetTimer(Some(hwnd), TIMER_BACKUP, CHECK_MS, None);
            }
        }
        let c = &dev.compositor;
        let interop: ICompositorDesktopInterop = c.cast()?;
        let target = unsafe { interop.CreateDesktopWindowTarget(hwnd, false)? };
        let root = c.CreateContainerVisual()?;
        root.SetRelativeSizeAdjustment(Vector2 { x: 1.0, y: 1.0 })?;
        target.SetRoot(&root)?;
        let content = c.CreateSpriteVisual()?;
        root.Children()?.InsertAtTop(&content)?;
        let surface = dev.create_surface(1.0, 1.0)?;
        Ok(Win {
            hwnd,
            dev,
            _target: target,
            content,
            surface,
            text: TextCache::default(),
            view: {
                let cfg = read_config();
                let ai_url_buf = cfg.ai.chat.endpoint.clone();
                let ai_model_buf = cfg.ai.chat.model.clone();
                View { pages: pages(), page: 0, cfg, scroll: 0.0, drag: None, provider: 0, apps_said: None, ai_status: None, unsaved: None, ptr: Pointer::default(), size: (0.0, 0.0), flip: None, show_qris: false, qris_bmp: None, pet_thumbs: Vec::new(), ai_focus: None, ai_url_buf, ai_model_buf, ai_key_buf: String::new(), files: FilesState::default(), info_open: None, ai_key_status: Vec::new() }
            },
            hits: Vec::new(),
            finger: None,
            tracking: false,
            scale,
            light: false,
        })
    }

    fn handle(&mut self, msg: u32, wparam: WPARAM, lparam: LPARAM) -> Option<LRESULT> {
        match msg {
            WM_SIZE => self.layout(),
            WM_DPICHANGED => {
                self.scale = (wparam.0 & 0xFFFF) as f32 / 96.0;
                let r = unsafe { &*(lparam.0 as *const RECT) };
                unsafe {
                    let _ = SetWindowPos(self.hwnd, None, r.left, r.top, r.right - r.left, r.bottom - r.top, SWP_NOZORDER | SWP_NOACTIVATE);
                }
                self.layout();
            }
            WM_ACTIVATE => {
                // Pick up edits made in the file or the island meanwhile.
                self.view.cfg = read_config();
                self.redraw();
                return None;
            }
            WM_LBUTTONDOWN => {
                let at = self.dip(lparam);
                // A finger lost on the way never lifted: start afresh.
                self.finger = None;
                self.view.ptr = Pointer { at: Some(at), down: true };
                // A finger may be scrolling: its tap counts when it lifts.
                if touch::from_finger() && !matches!(self.hit_at(at), Some(Hit::Slider(..))) {
                    self.finger = Some((at, at.1, false));
                    unsafe {
                        SetCapture(self.hwnd);
                    }
                    self.redraw();
                } else {
                    self.on_down(at);
                }
            }
            WM_MOUSEMOVE if self.finger.is_some() => {
                let (x, y) = self.dip(lparam);
                if let Some(((sx, sy), last, moved)) = self.finger.as_mut() {
                    *moved = *moved || touch::is_drag(x - *sx, y - *sy);
                    if *moved {
                        // The page follows the finger, and nothing stays pressed.
                        self.view.scroll -= y - *last;
                        *last = y;
                        self.view.ptr = Pointer::default();
                        self.redraw();
                    }
                }
            }
            WM_LBUTTONUP if self.finger.is_some() => {
                // Taken first: letting go of the mouse sends WM_CAPTURECHANGED
                // straight away, and that clears it.
                let finger = self.finger.take();
                unsafe {
                    let _ = ReleaseCapture();
                }
                self.view.ptr = Pointer::default();
                match finger {
                    Some((at, _, false)) => self.on_down(at),
                    _ => self.redraw(),
                }
            }
            // Taken away (Alt+Tab, a dialog): no button-up follows.
            WM_CAPTURECHANGED => {
                self.finger = None;
                if self.view.drag.is_some() {
                    self.on_drag_end();
                }
            }
            WM_MOUSEMOVE if self.view.drag.is_some() => self.on_drag(self.dip(lparam).0),
            WM_LBUTTONUP if self.view.drag.is_some() => self.on_drag_end(),
            WM_MOUSEMOVE => self.on_hover(self.dip(lparam), wparam.0 & MK_LBUTTON != 0),
            WM_LBUTTONUP => {
                if self.view.ptr.down {
                    self.view.ptr.down = false;
                    self.redraw();
                }
            }
            WM_MOUSELEAVE => self.on_leave(),
            WM_MOUSEWHEEL => {
                let delta = ((wparam.0 >> 16) & 0xFFFF) as i16 as f32;
                self.view.scroll -= delta / 120.0 * WHEEL_STEP;
                self.redraw();
            }
            WM_TIMER if wparam.0 == TIMER_APPS => {
                if !apps::looking() {
                    unsafe {
                        let _ = KillTimer(Some(self.hwnd), TIMER_APPS);
                    }
                }
                self.redraw();
            }
            WM_TIMER if wparam.0 == TIMER_SLIDE => {
                let done = self.view.flip.is_none_or(|(.., at)| at.elapsed() >= Duration::from_millis(widgets::SWITCH_MS));
                if done {
                    self.view.flip = None;
                    unsafe {
                        let _ = KillTimer(Some(self.hwnd), TIMER_SLIDE);
                    }
                }
                self.redraw();
            }
            WM_TIMER if wparam.0 == TIMER_CHECK => {
                if feeds::check() != Check::Checking {
                    unsafe {
                        let _ = KillTimer(Some(self.hwnd), TIMER_CHECK);
                    }
                }
                self.redraw();
            }
            WM_TIMER if wparam.0 == TIMER_BACKUP => {
                if backup::state() != backup::State::Choosing {
                    unsafe {
                        let _ = KillTimer(Some(self.hwnd), TIMER_BACKUP);
                    }
                }
                self.redraw();
            }
            WM_TIMER if wparam.0 == TIMER_FILES => {
                if !self.view.files.is_busy() {
                    unsafe {
                        let _ = KillTimer(Some(self.hwnd), TIMER_FILES);
                    }
                }
                self.redraw();
            }
            WM_CHAR if self.view.ai_focus.is_some() => {
                let ch = char::from_u32(wparam.0 as u32).unwrap_or('\0');
                self.on_ai_char(ch);
            }
            WM_CHAR if self.view.files.search_focused => {
                let ch = char::from_u32(wparam.0 as u32).unwrap_or('\0');
                if self.view.files.on_char(ch) {
                    if self.view.files.is_busy() {
                        unsafe {
                            SetTimer(Some(self.hwnd), TIMER_FILES, FILES_FRAME_MS, None);
                        }
                    }
                    self.redraw();
                }
            }
            WM_CLOSE => unsafe {
                let _ = DestroyWindow(self.hwnd);
            },
            _ => return None,
        }
        Some(LRESULT(0))
    }

    fn dip(&self, lparam: LPARAM) -> (f32, f32) {
        let x = (lparam.0 & 0xFFFF) as i16 as f32;
        let y = ((lparam.0 >> 16) & 0xFFFF) as i16 as f32;
        let x = x / self.scale;
        // Mirrored as the drawing is.
        (if crate::i18n::rtl() { self.view.size.0 - x } else { x }, y / self.scale)
    }

    /// The mouse moved: redraws only when it is over something else now.
    fn on_hover(&mut self, at: (f32, f32), down: bool) {
        if touch::from_finger() {
            return;
        }
        self.track_leave();
        let was = (under(&self.hits, self.view.ptr.at), self.view.ptr.down);
        self.view.ptr = Pointer { at: Some(at), down };
        if (under(&self.hits, self.view.ptr.at), down) != was {
            self.redraw();
        }
    }

    fn on_leave(&mut self) {
        self.tracking = false;
        let was = under(&self.hits, self.view.ptr.at);
        self.view.ptr = Pointer::default();
        if was.is_some() {
            self.redraw();
        }
    }

    /// Asks Windows for WM_MOUSELEAVE, once each time the mouse comes in.
    fn track_leave(&mut self) {
        if self.tracking {
            return;
        }
        let mut t = TRACKMOUSEEVENT { cbSize: size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE, hwndTrack: self.hwnd, dwHoverTime: 0 };
        self.tracking = unsafe { TrackMouseEvent(&mut t).is_ok() };
    }

    /// Matches the drawing surface to the client area and redraws.
    fn layout(&mut self) {
        let mut r = RECT::default();
        unsafe {
            let _ = GetClientRect(self.hwnd, &mut r);
        }
        let (pw, ph) = ((r.right - r.left).max(1) as f32, (r.bottom - r.top).max(1) as f32);
        if (pw, ph) != (self.view.size.0 * self.scale, self.view.size.1 * self.scale) || self.view.size.0 == 0.0 {
            if let Err(e) = self.resize(pw, ph) {
                log::debug(&format!("settings resize failed: {e}"));
                return;
            }
            self.view.size = (pw / self.scale, ph / self.scale);
        }
        self.redraw();
    }

    fn resize(&mut self, pw: f32, ph: f32) -> Result<()> {
        self.surface = self.dev.create_surface(pw, ph)?;
        let brush = self.dev.compositor.CreateSurfaceBrushWithSurface(&self.surface)?;
        brush.SetStretch(CompositionStretch::None)?;
        brush.SetHorizontalAlignmentRatio(0.0)?;
        brush.SetVerticalAlignmentRatio(0.0)?;
        self.content.SetBrush(&brush)?;
        self.content.SetSize(Vector2 { x: pw, y: ph })
    }

    /// Slides the switch for `table`.`key` over to `on`.
    fn start_slide(&mut self, table: &'static str, key: &'static str, on: bool) {
        self.view.flip = Some((table, key, on, Instant::now()));
        unsafe {
            SetTimer(Some(self.hwnd), TIMER_SLIDE, SLIDE_FRAME_MS, None);
        }
    }

    fn redraw(&mut self) {
        // A theme with dark words is a light one, and the window follows it.
        let active = self.view.cfg.active_theme();
        let accent = active.accent;
        let light = is_light_theme(active);
        if light != self.light {
            self.light = light;
            glass(self.hwnd, light);
        }
        widgets::set_light(light);
        let theme = Theme { text: ink(), subtext: faint(0x9E), accent: widgets::window_accent(accent), ..Theme::default() };
        let mut hits = Vec::new();
        let surface = self.surface.clone();
        let dwrite = self.dev.dwrite.clone();
        self.view.clamp_scroll();
        let blur = crate::render::blur_behind();
        let view = &self.view;
        let dev = &self.dev;
        let res = draw_on(&surface, &dwrite, &self.text, &theme, self.scale, |p| view.draw(p, Some(dev), !blur, &mut hits));
        if let Err(e) = res {
            log::debug(&format!("settings draw failed: {e}"));
        }
        // The setup's window shares the controls and is always dark.
        widgets::set_light(false);
        self.hits = hits;
    }

    /// What is under (`x`, `y`): the topmost hit.
    fn hit_at(&self, (x, y): (f32, f32)) -> Option<Hit> {
        self.hits.iter().rev().find(|(r, _)| x >= r.x && x <= r.x + r.w && y >= r.y && y <= r.y + r.h).map(|(_, h)| h.clone())
    }

    fn on_ai_char(&mut self, ch: char) {
        let Some(field) = self.view.ai_focus else { return };
        let target = match field {
            AiField::Url => &mut self.view.ai_url_buf,
            AiField::Model => &mut self.view.ai_model_buf,
            AiField::Key => &mut self.view.ai_key_buf,
        };
        match ch {
            '\u{1b}' => self.view.ai_focus = None,
            '\r' | '\n' => {
                match field {
                    AiField::Url | AiField::Model => {
                        let url = self.view.ai_url_buf.trim().to_string();
                        let model = self.view.ai_model_buf.trim().to_string();
                        self.write_all("ai.chat", &[("endpoint", &toml_string(&url)), ("model", &toml_string(&model))]);
                        self.view.ai_status = Some("URL & Model saved.".into());
                        self.view.ai_focus = None;
                    }
                    AiField::Key => {
                        let key = self.view.ai_key_buf.trim().to_string();
                        if !key.is_empty() {
                            match crate::ai::chat::add_key(&key) {
                                Ok(n) => {
                                    self.view.ai_key_buf.clear();
                                    self.view.ai_status = Some(format!("● Key saved ({n} keys in pool)"));
                                }
                                Err(e) => self.view.ai_status = Some(e),
                            }
                        }
                        self.view.ai_focus = None;
                    }
                }
            }
            '\u{8}' => { target.pop(); }
            '\u{16}' => {
                if let Some(t) = crate::clipboard::watch::read_text(self.hwnd) {
                    let clean = t.trim();
                    if field == AiField::Key {
                        *target = clean.to_string();
                    } else {
                        *target = clean.to_string();
                    }
                }
            }
            c if !c.is_control() && target.chars().count() < 260 => target.push(c),
            _ => return,
        }
        self.redraw();
    }

    fn ensure_pet_thumbs(&mut self) {
        if !self.view.pet_thumbs.is_empty() {
            return;
        }
        for pet in crate::pet::BUILTIN_PETS {
            let bmp = crate::pet::decode_idle_thumbnail(pet.id)
                .and_then(|(w, h, px)| crate::render::image::upload_pbgra(&self.dev, w, h, &px).ok());
            self.view.pet_thumbs.push((pet.id, bmp));
        }
    }

    fn on_down(&mut self, (x, y): (f32, f32)) {
        let Some(hit) = self.hit_at((x, y)) else {
            let mut changed = self.view.ai_focus.take().is_some();
            if self.view.info_open.take().is_some() {
                changed = true;
            }
            if self.view.files.search_focused {
                self.view.files.search_focused = false;
                changed = true;
            }
            if changed {
                self.redraw();
            }
            return;
        };
        if !matches!(hit, Hit::Info(_)) {
            self.view.info_open = None;
        }
        if !matches!(hit, Hit::AiFocus(_)) {
            self.view.ai_focus = None;
        }
        if !matches!(hit, Hit::Files(FilesHit::FocusSearch)) {
            self.view.files.search_focused = false;
        }
        match hit {
            Hit::Nav(i) => {
                self.view.page = i;
                self.view.scroll = 0.0;
                self.view.apps_said = None;
                if self.view.pages[i].rows.iter().any(|r| matches!(r.control, Control::PetSkins)) {
                    self.ensure_pet_thumbs();
                }
                if self.view.pages[i].rows.iter().any(|r| matches!(r.control, Control::FilesDisk)) {
                    self.view.files.ensure_tab_loaded();
                    if self.view.files.is_busy() {
                        unsafe {
                            SetTimer(Some(self.hwnd), TIMER_FILES, FILES_FRAME_MS, None);
                        }
                    }
                }
                if self.view.pages[i].rows.iter().any(|r| matches!(r.control, Control::AiAdd)) {
                    // What was installed since is found too.
                    apps::look_again();
                    unsafe {
                        SetTimer(Some(self.hwnd), TIMER_APPS, CHECK_MS, None);
                    }
                }
            }
            Hit::Toggle(t, k, on) => {
                self.start_slide(t, k, on);
                let value = on.to_string();
                match needs(t, k, on) {
                    Some(other) => self.write_all(t, &[(k, &value), (other, "true")]),
                    None => self.write(t, k, &value),
                }
            }
            Hit::Choice(t, k, v) => self.write(t, k, &toml_string(v)),
            Hit::Panel(name, on) => {
                let list = toggle_panel(&self.view.cfg.panels, name, on);
                if list.is_empty() {
                    // At least one tab stays.
                    self.redraw();
                    return;
                }
                self.start_slide("panels", name, on);
                self.write_all("", &[("panels", &toml_array(&list)), ("panels_version", &config::PANELS_VERSION.to_string())]);
            }
            Hit::Theme(name) => self.write("", "theme", &toml_string(&name)),
            Hit::Language(code) => self.write("general", "language", &toml_string(code)),
            Hit::Unmute(app) => {
                let list: Vec<String> = self.view.cfg.notifications.muted_apps.iter().filter(|a| **a != app).cloned().collect();
                self.write("notifications", "muted_apps", &toml_array(&list));
            }
            Hit::Unskip(app) => {
                let list: Vec<String> = self.view.cfg.clipboard.skip_apps.iter().filter(|a| **a != app).cloned().collect();
                self.write("clipboard", "skip_apps", &toml_array(&list));
            }
            Hit::OpenData => shell_open(&config::data_dir().to_string_lossy()),
            Hit::OpenConfig => shell_open(&config::config_path().to_string_lossy()),
            Hit::Export | Hit::ChooseBackup => {
                if matches!(hit, Hit::Export) { backup::export() } else { backup::choose() }
                unsafe {
                    SetTimer(Some(self.hwnd), TIMER_BACKUP, CHECK_MS, None);
                }
            }
            Hit::Restore => {
                if backup::restore() {
                    crate::update::ask_restart();
                }
            }
            Hit::ForgetBackup => backup::forget(),
            Hit::Project => shell_open(crate::update::PAGE),
            Hit::Support => {
                if self.view.qris_bmp.is_none() {
                    if let Ok(art) = crate::render::image::decode_art(&self.dev, crate::update::QRIS_BYTES, 1200) {
                        self.view.qris_bmp = Some(art.bitmap);
                    }
                }
                self.view.show_qris = true;
            }
            Hit::CloseQris => {
                self.view.show_qris = false;
            }
            Hit::Channel => shell_open(crate::update::CHANNEL),
            Hit::CheckUpdate => crate::update::check_now(),
            Hit::InstallUpdate => crate::update::ask_install(),
            Hit::Slider(i, track) => {
                unsafe {
                    SetCapture(self.hwnd);
                }
                self.view.drag = Some((i, track, 0.0));
                self.on_drag(x);
                return;
            }
            Hit::Cal(h) => self.on_calendar(h),
            Hit::Apps(h) => self.on_apps(h),
            Hit::AiPreset(i) => {
                self.view.ai_status = None;
                if let Some(pr) = crate::ai::chat::PRESETS.get(i) {
                    self.view.ai_url_buf = pr.endpoint.into();
                    self.view.ai_model_buf = pr.default_model.into();
                    self.write_all(
                        "ai.chat",
                        &[
                            ("preset", &toml_string(pr.id)),
                            ("endpoint", &toml_string(pr.endpoint)),
                            ("model", &toml_string(pr.default_model)),
                        ],
                    );
                }
            }
            Hit::AiModelChip(m) => {
                self.view.ai_model_buf = m.to_string();
                self.view.ai_status = None;
                self.write("ai.chat", "model", &toml_string(m));
            }
            Hit::AiFocus(f) => {
                self.view.ai_focus = Some(f);
            }
            Hit::AiSaveUrlModel => {
                let url = self.view.ai_url_buf.trim().to_string();
                let model = self.view.ai_model_buf.trim().to_string();
                if url.is_empty() || model.is_empty() {
                    self.view.ai_status = Some("URL and Model cannot be empty.".into());
                } else {
                    self.write_all("ai.chat", &[("endpoint", &toml_string(&url)), ("model", &toml_string(&model))]);
                    self.view.ai_status = Some("● URL & Model saved.".into());
                }
            }
            Hit::AiPasteUrl => {
                let text = crate::clipboard::watch::read_text(self.hwnd).unwrap_or_default();
                let url = text.trim();
                if url.starts_with("http://") || url.starts_with("https://") {
                    self.view.ai_url_buf = url.to_string();
                    self.write("ai.chat", "endpoint", &toml_string(url));
                    self.view.ai_status = Some("● URL updated.".into());
                } else {
                    self.view.ai_status = Some(tr("Clipboard has no http(s) URL.").into());
                }
            }
            Hit::AiPasteModel => {
                let text = crate::clipboard::watch::read_text(self.hwnd).unwrap_or_default();
                let model = text.trim();
                if !model.is_empty() {
                    self.view.ai_model_buf = model.to_string();
                    self.write("ai.chat", "model", &toml_string(model));
                    self.view.ai_status = Some("● Model updated.".into());
                }
            }
            Hit::AiAddKey => {
                let key = self.view.ai_key_buf.trim().to_string();
                if key.is_empty() {
                    self.view.ai_status = Some("Type or paste an API key first.".into());
                } else {
                    match crate::ai::chat::add_key(&key) {
                        Ok(n) => {
                            self.view.ai_key_buf.clear();
                            self.view.ai_status = Some(format!("● Key saved ({n} keys in pool)"));
                        }
                        Err(e) => self.view.ai_status = Some(e),
                    }
                }
            }
            Hit::AiPasteKey => {
                let text = crate::clipboard::watch::read_text(self.hwnd).unwrap_or_default();
                let trimmed = text.trim();
                if trimmed.is_empty() {
                    self.view.ai_status = Some(tr("Clipboard is empty.").into());
                } else {
                    match crate::ai::chat::add_key(trimmed) {
                        Ok(n) => {
                            self.view.ai_key_buf.clear();
                            self.view.ai_status = Some(format!("● Key added ({n} keys in pool)"));
                        }
                        Err(e) => self.view.ai_status = Some(e),
                    }
                }
            }
            Hit::AiSelectKey(idx) => {
                crate::ai::chat::set_active_key(idx);
                self.view.ai_status = Some(format!("● Key #{} set as active.", idx + 1));
            }
            Hit::AiRemoveKey(idx) => {
                let _ = crate::ai::chat::remove_key(idx);
                self.view.ai_status = Some("Key removed.".into());
            }
            Hit::AiTestKey(idx) => {
                let ep = self.view.ai_url_buf.trim().to_string();
                let model = self.view.ai_model_buf.trim().to_string();
                let res = crate::ai::chat::test_single_key(&ep, &model, idx);
                self.view.ai_key_status.retain(|(i, _, _)| *i != idx);
                match res {
                    Ok(ms) => {
                        self.view.ai_key_status.push((idx, true, format!("✓ {ms}ms")));
                        self.view.ai_status = Some(format!("● Key #{} OK ({ms} ms)", idx + 1));
                    }
                    Err(e) => {
                        let short = if e.contains("429") || e.to_ascii_lowercase().contains("quota") { "429" } else if e.contains("401") || e.to_ascii_lowercase().contains("invalid") { "401" } else { "ERR" };
                        self.view.ai_key_status.push((idx, false, format!("✕ {short}")));
                        self.view.ai_status = Some(format!("Key #{} gagal: {e}", idx + 1));
                    }
                }
            }
            Hit::AiGetFreeKey => shell_open("https://aistudio.google.com/apikey"),
            Hit::AiClearKey => {
                let _ = crate::ai::chat::save_key("");
                self.view.ai_key_buf.clear();
                self.view.ai_status = Some(tr("API key cleared.").into());
            }
            Hit::AiTest => {
                let ep = self.view.ai_url_buf.trim().to_string();
                let model = self.view.ai_model_buf.trim().to_string();
                let (keys, _) = crate::ai::chat::load_keys();
                let need_key = crate::ai::chat::PRESETS.iter().find(|p| p.id == self.view.cfg.ai.chat.preset).is_none_or(|p| p.needs_key);
                self.view.apps_said = None;
                if need_key && keys.is_empty() {
                    self.view.ai_status = Some(format!("{}: {}", tr("Connection failed.").trim_end_matches('.'), tr("No API key")));
                } else {
                    self.view.ai_status = Some(match crate::ai::chat::test_connection_rotating(&ep, &model) {
                        Ok((ms, key_num, rotated)) => {
                            if rotated {
                                format!("● {} ({ms} ms · rotated → Key #{key_num})", tr("Connection OK."))
                            } else if key_num > 0 {
                                format!("● {} ({ms} ms · Key #{key_num})", tr("Connection OK."))
                            } else {
                                format!("● {} ({ms} ms)", tr("Connection OK."))
                            }
                        }
                        Err(e) => format!("{}: {}", tr("Connection failed.").trim_end_matches('.'), e),
                    });
                }
            }
            Hit::McpCopy => {
                let port = self.view.cfg.mcp.port;
                let token = crate::mcp::ensure_token(port);
                let json = crate::mcp::client_config_json(port, &token);
                crate::tools::ocr::copy_to_clipboard(&json);
                self.view.ai_status = Some(format!("● {}", tr("MCP JSON copied.")));
            }
            Hit::PetSkin(id) => {
                self.write("island", "pet_coat", &toml_string(id));
            }
            Hit::Files(fh) => {
                let start_timer = self.view.files.handle(fh, self.hwnd);
                if start_timer || self.view.files.is_busy() {
                    unsafe {
                        SetTimer(Some(self.hwnd), TIMER_FILES, FILES_FRAME_MS, None);
                    }
                }
            }
            Hit::Info(text) => {
                let anchor = self.hits.iter().rev().find(|(_, h)| matches!(h, Hit::Info(t) if *t == text)).map(|(r, _)| *r);
                self.view.info_open = match (self.view.info_open, anchor) {
                    (Some((cur, _)), _) if cur == text => None,
                    (_, Some(r)) => Some((text, r)),
                    _ => None,
                };
            }
        }
        self.redraw();
    }

    fn on_apps(&mut self, h: AppsHit) {
        let cfg = &self.view.cfg;
        let add = |w: &mut Self, new: config::AiApp| match apps::apps_after_adding(&w.view.cfg, new) {
            Some(list) => {
                w.write("ai", "apps", &crate::ai::apps_toml(&list));
                w.view.apps_said = None;
            }
            None => w.view.apps_said = Some(k!("It is in the AI tab already.")),
        };
        match h {
            AppsHit::Show(id, show) => {
                if let Some(list) = apps::hidden_after(cfg, id, show) {
                    self.write("ai", "hidden", &toml_array(&list));
                }
            }
            AppsHit::Remove(i) => {
                let list: Vec<config::AiApp> = cfg.ai.apps.iter().enumerate().filter(|(j, _)| *j != i).map(|(_, a)| a.clone()).collect();
                self.write("ai", "apps", &crate::ai::apps_toml(&list));
            }
            AppsHit::Add(new) => add(self, new),
            AppsHit::Paste => {
                // Only on a press: the clipboard is read once and not kept.
                let text = crate::clipboard::watch::read_text(self.hwnd).unwrap_or_default();
                match crate::ai::from_paste(&text) {
                    Some(new) => add(self, new),
                    None => self.view.apps_said = Some(k!("The clipboard has no link or program path.")),
                }
            }
            AppsHit::Player(id) => self.write("music", "player", &toml_string(&id)),
        }
    }

    fn on_calendar(&mut self, h: CalHit) {
        match h {
            CalHit::Provider(i) => self.view.provider = i,
            CalHit::Open(i) => shell_open(PROVIDERS[i.min(PROVIDERS.len() - 1)].page),
            CalHit::Paste => {
                // Only on a press: the clipboard is read once and not kept.
                let text = crate::clipboard::watch::read_text(self.hwnd).unwrap_or_default();
                feeds::add(&text);
                unsafe {
                    SetTimer(Some(self.hwnd), TIMER_CHECK, CHECK_MS, None);
                }
            }
            CalHit::Remove(i) => feeds::remove(i),
        }
    }

    fn on_drag(&mut self, x: f32) {
        let Some((i, track, _)) = self.view.drag else { return };
        let Some((_, _, min, max, step)) = self.view.slider_of(i) else { return };
        let v = slider_value((x - track.x) / track.w, min, max, step);
        self.view.drag = Some((i, track, v));
        self.redraw();
    }

    fn on_drag_end(&mut self) {
        // Taken before letting go, which runs WM_CAPTURECHANGED at once.
        let drag = self.view.drag.take();
        unsafe {
            let _ = ReleaseCapture();
        }
        // A finger leaves nothing under it to light up.
        self.view.ptr = if touch::from_finger() { Pointer::default() } else { Pointer { down: false, ..self.view.ptr } };
        let Some((i, _, v)) = drag else { return };
        if let Some((t, k, _, _, step)) = self.view.slider_of(i) {
            self.write(t, k, &slider_toml(v, step));
        }
        self.redraw();
    }

    /// Sets one key in config.toml (the island reloads it by itself).
    fn write(&mut self, table: &str, key: &str, value: &str) {
        self.write_all(table, &[(key, value)]);
    }

    /// The title bar, in the current language.
    fn retitle(&self) {
        unsafe {
            let _ = SetWindowTextW(self.hwnd, &HSTRING::from(tr("FiNotch Settings")));
        }
    }

    fn write_all(&mut self, table: &str, keys: &[(&str, &str)]) {
        match super::edit::save_keys(table, keys) {
            Ok(c) => {
                // The words change at once; the island follows when it reads the file.
                if crate::i18n::apply(&c.general.language) {
                    self.retitle();
                }
                self.view.cfg = c;
                self.view.unsaved = None;
            }
            Err(e) => {
                log::debug(&format!("settings: {e}"));
                self.view.unsaved = Some(why_unsaved(&e));
            }
        }
    }
}

impl View {
    /// The whole window; `backdrop` when Windows paints no glass behind it.
    fn draw(&self, p: &mut Painter, dev: Option<&RenderDevice>, backdrop: bool, hits: &mut Vec<(RectF, Hit)>) {
        let (w, h) = self.size;
        if crate::i18n::rtl() {
            p.mirror(w);
        }
        if backdrop {
            p.round_rect(RectF { x: 0.0, y: 0.0, w, h }, 0.0, if widgets::is_light() { SOLID_LIGHT } else { SOLID });
        }
        self.draw_sidebar(p, h, hits);
        self.draw_page(p, dev, RectF { x: SIDEBAR_W, y: 0.0, w: w - SIDEBAR_W, h }, hits);
        // Show frosted contextual info popover on hover or click of any `(i)` icon.
        let hover_info = self.ptr.at.and_then(|(mx, my)| {
            hits.iter().rev().find_map(|(r, h)| match h {
                Hit::Info(t) if mx >= r.x && mx <= r.x + r.w && my >= r.y && my <= r.y + r.h => Some((*t, *r)),
                _ => None,
            })
        });
        if let Some((text, anchor)) = hover_info.or(self.info_open) {
            self.draw_info_popover(p, w, h, anchor, text);
        }
        if self.show_qris {
            self.draw_qris_modal(p, w, h, hits);
        }
    }

    /// Sleek frosted-glass popover card explaining a setting in plain language.
    fn draw_info_popover(&self, p: &mut Painter, w: f32, h: f32, anchor: RectF, text: &str) {
        let pop_w = 320.0f32.min(w - 40.0);
        let lines = wrap_status_lines(text, 44, 6);
        let pop_h = lines.len() as f32 * 16.5 + 22.0;
        let mut px = anchor.x - 16.0;
        if px + pop_w > w - 16.0 {
            px = (w - pop_w - 16.0).max(16.0);
        }
        let py = if anchor.y + anchor.h + 8.0 + pop_h <= h - 12.0 {
            anchor.y + anchor.h + 8.0
        } else {
            (anchor.y - pop_h - 8.0).max(12.0)
        };
        let card = RectF { x: px, y: py, w: pop_w, h: pop_h };
        p.round_rect(RectF { y: card.y + 3.0, ..card }, 12.0, Rgba(0, 0, 0, 0x52));
        p.round_rect(card, 12.0, Rgba(0x16, 0x19, 0x22, 0xF5));
        p.round_rect_stroke(card, 12.0, 1.1, Rgba(p.theme.accent.0, p.theme.accent.1, p.theme.accent.2, 0x55));
        let st = TextStyle { size: 11.5, color: Rgba(0xF1, 0xF5, 0xF9, 0xFF), ..TextStyle::default() };
        for (li, line) in lines.iter().enumerate() {
            p.text(line, RectF { x: card.x + 12.0, y: card.y + 10.0 + li as f32 * 16.5, w: card.w - 24.0, h: 16.5 }, &st);
        }
    }

    /// Clean in-app frosted-glass modal rendering the embedded QRIS image from memory.
    fn draw_qris_modal(&self, p: &mut Painter, w: f32, h: f32, hits: &mut Vec<(RectF, Hit)>) {
        let full = RectF { x: 0.0, y: 0.0, w, h };
        p.round_rect(full, 0.0, Rgba(0x0A, 0x0B, 0x0E, 0xB8));
        hits.push((full, Hit::CloseQris));

        let card_h = (h - 56.0).clamp(320.0, 560.0);
        let card_w = (card_h * 0.78).min(w - 48.0);
        let card = RectF { x: (w - card_w) / 2.0, y: (h - card_h) / 2.0, w: card_w, h: card_h };
        p.round_rect(card, 20.0, Rgba(0x1C, 0x1E, 0x24, 0xF5));
        p.round_rect_stroke(card, 20.0, 1.25, Rgba(0xFF, 0xFF, 0xFF, 0x2E));

        let title_st = TextStyle { size: 15.0, weight: 600, color: WHITE, align: Align::Center, ..TextStyle::default() };
        p.text(tr("Support FiNotch"), RectF { x: card.x + 16.0, y: card.y + 16.0, w: card.w - 32.0, h: 22.0 }, &title_st);

        let close_r = RectF { x: card.x + card.w - 38.0, y: card.y + 12.0, w: 26.0, h: 26.0 };
        p.round_rect(close_r, 13.0, Rgba(0xFF, 0xFF, 0xFF, 0x18));
        p.icon('\u{E711}', close_r, 11.0, WHITE);
        hits.push((close_r, Hit::CloseQris));

        let img_pad = 18.0;
        let img_box = RectF {
            x: card.x + img_pad,
            y: card.y + 48.0,
            w: card.w - 2.0 * img_pad,
            h: card.h - 90.0,
        };
        p.round_rect(img_box, 12.0, Rgba(0xFF, 0xFF, 0xFF, 0xFF));
        if let Some(bmp) = &self.qris_bmp {
            p.image(bmp, img_box.inset(6.0), 8.0);
        }

        let sub_st = TextStyle { size: 11.5, color: Rgba(0xFF, 0xFF, 0xFF, 0xB8), align: Align::Center, ..TextStyle::default() };
        p.text("Luthfi Shidqi Habibulloh · QRIS", RectF { x: card.x + 12.0, y: card.y + card.h - 32.0, w: card.w - 24.0, h: 18.0 }, &sub_st);
    }

    fn draw_sidebar(&self, p: &mut Painter, h: f32, hits: &mut Vec<(RectF, Hit)>) {
        draw_brand(p);
        for (i, page) in self.pages.iter().enumerate() {
            let r = RectF { x: NAV_X, y: NAV_TOP + i as f32 * NAV_STEP, w: SIDEBAR_W - 2.0 * NAV_X, h: NAV_H };
            self.draw_nav(p, r, page, i == self.page);
            hits.push((r, Hit::Nav(i)));
        }
        if let Some(r) = support_spot(h, self.pages.len()) {
            self.draw_support(p, r);
            hits.push((r, Hit::Support));
        }
    }

    /// The sidebar's Support link: a heart and its words, lit on hover.
    fn draw_support(&self, p: &mut Painter, r: RectF) {
        nav_item(p, r, self.ptr.look(r), false, SUPPORT_PINK, '\u{EB52}', tr("Support FiNotch"));
    }

    /// One page in the sidebar: its icon in its colour and its name, on a
    /// lighter layer with the accent's bar beside it when chosen.
    fn draw_nav(&self, p: &mut Painter, r: RectF, page: &Page, on: bool) {
        nav_item(p, r, self.ptr.look(r), on, page.colour, page.glyph, tr(page.title));
    }

    fn row_height(&self, r: &Row) -> f32 {
        if matches!(r.control, Control::FilesDisk) {
            self.files.height()
        } else {
            row_height(r, self.content_w(), &self.cfg)
        }
    }

    /// How wide the page's cards are.
    fn content_w(&self) -> f32 {
        (self.size.0 - SIDEBAR_W - 2.0 * PAD).min(CONTENT_MAX_W)
    }

    /// The preview's height and the gap under it, on the page that has one
    /// (the one with the themes).
    fn preview_room(page: &Page) -> f32 {
        if page.rows.iter().any(|r| matches!(r.control, Control::Themes)) { PREVIEW_H + CARD_GAP } else { 0.0 }
    }

    /// How tall each row of the page is.
    fn row_heights(&self) -> Vec<f32> {
        self.pages[self.page].rows.iter().map(|r| self.row_height(r)).collect()
    }

    /// Keeps the page's scroll within its content.
    fn clamp_scroll(&mut self) {
        let page = &self.pages[self.page];
        let (_, rows) = stack(&self.row_heights(), &cards(&page.rows));
        let total = Self::preview_room(page) + rows;
        let view_h = self.size.1 - TOP;
        self.scroll = self.scroll.clamp(0.0, (total - view_h + BOTTOM_ROOM).max(0.0));
    }

    fn draw_page(&self, p: &mut Painter, dev: Option<&RenderDevice>, area: RectF, hits: &mut Vec<(RectF, Hit)>) {
        let page = &self.pages[self.page];
        let (x, w) = (area.x + PAD, self.content_w());
        draw_head(p, page, self.unsaved.as_deref(), x, w);
        let view = RectF { x: area.x, y: TOP, w: area.w, h: area.h - TOP };
        if self.scroll > 0.0 {
            // A fine line where the cards slide under the title.
            widgets::hairline(p, area.x, TOP - 1.0, area.w);
        }
        p.push_clip(view);
        let mut y = TOP - self.scroll;
        if Self::preview_room(page) > 0.0 {
            self.draw_preview(p, RectF { x, y, w, h: PREVIEW_H });
            y += Self::preview_room(page);
        }
        let heights = self.row_heights();
        let groups = cards(&page.rows);
        let (ys, _) = stack(&heights, &groups);
        let shows = |r: RectF| r.y + r.h > view.y && r.y < view.y + view.h;
        for g in groups {
            let last = g.end - 1;
            for i in g.clone() {
                let r = RectF { x, y: y + ys[i], w, h: heights[i] };
                if !shows(r) {
                    continue;
                }
                // Each setting on a card of its own, a little apart.
                let c = row_card(r, i == g.start, i == last);
                widgets::card(p, c);
                if page.rows[i].control.flips() {
                    widgets::card_lit(p, c, self.ptr.look(r));
                }
                self.draw_row(p, dev, r, i, &page.rows[i], hits);
                if let Some(info) = row_info(&page.rows[i]) {
                    let room = self.control_w(p, &page.rows[i]);
                    let has_desc = !page.rows[i].desc.is_empty();
                    let top = if page.rows[i].control.is_block() || has_desc { r.y + 12.0 } else { r.y + (r.h - 20.0) / 2.0 };
                    let label_st = TextStyle { size: 14.0, ..TextStyle::default() };
                    let lw = p.text_width(tr(page.rows[i].label), &label_st).ceil();
                    let max_x = r.x + r.w - INSET - if room > 0.0 { room + 36.0 } else { 22.0 };
                    let ix = (r.x + INSET + lw + 8.0).min(max_x);
                    let ir = RectF { x: ix, y: top + 2.0, w: 16.0, h: 16.0 };
                    let hot = self.ptr.look(ir) != Look::Idle || self.info_open.is_some_and(|(t, _)| t == info);
                    p.circle(ir.x + 8.0, ir.y + 8.0, 8.0, if hot { Rgba(p.theme.accent.0, p.theme.accent.1, p.theme.accent.2, 0x38) } else { faint(0x1C) });
                    p.text("i", ir, &TextStyle { size: 10.5, weight: 700, align: Align::Center, color: if hot { p.theme.accent } else { faint(0xB8) }, ..TextStyle::default() });
                    hits.push((ir, Hit::Info(info)));
                }
            }
        }
        p.pop_clip();
        hits.retain(|(r, h)| matches!(h, Hit::Nav(_)) || shows(*r));
    }

    /// The island as it will look: closed and open, in the current theme.
    fn draw_preview(&self, p: &mut Painter, r: RectF) {
        widgets::card(p, r);
        let theme = self.cfg.active_theme();
        let isl = &self.cfg.island;
        let fill = Rgba(theme.tint.0, theme.tint.1, theme.tint.2, theme.tint.3.max(0xC0));
        let cw = isl.collapsed_w.min(r.w / 2.0 - 40.0);
        let closed = RectF { x: r.x + r.w * 0.25 - cw / 2.0, y: r.y + r.h / 2.0 - isl.collapsed_h / 2.0, w: cw, h: isl.collapsed_h };
        p.round_rect(closed, isl.radius_collapsed.min(closed.h / 2.0), fill);
        p.circle(closed.x + closed.w - 18.0, closed.y + closed.h / 2.0, 3.5, theme.accent);
        let k = (r.h - 24.0) / isl.expanded_h;
        let open = RectF { w: isl.expanded_w * k, h: isl.expanded_h * k, x: r.x + r.w * 0.72 - isl.expanded_w * k / 2.0, y: r.y + 12.0 };
        p.round_rect(open, isl.radius_expanded * k, fill);
        let st = TextStyle { size: 11.0, align: Align::Center, ..TextStyle::default() };
        p.text(&format!("{} · {} · {}", tr("Music"), tr("Tasks"), tr("Clipboard")), RectF { y: open.y + 8.0, h: 16.0, ..open }, &TextStyle { color: theme.text, ..st });
        p.progress(RectF { x: open.x + 16.0, y: open.y + open.h - 22.0, w: open.w - 32.0, h: 4.0 }, 0.4, theme.accent);
    }

    /// How wide a row's control is, so its words stop short of it.
    fn control_w(&self, p: &Painter, row: &Row) -> f32 {
        match &row.control {
            Control::Toggle { .. } | Control::Panel(_) => {
                let st = TextStyle { size: 14.0, ..TextStyle::default() };
                let words = p.text_width(tr("On"), &st).max(p.text_width(tr("Off"), &st)).ceil();
                widgets::SWITCH_W + widgets::SWITCH_WORDS_GAP + words
            }
            Control::Choice { options, .. } if choice_wraps(options, self.content_w()) => 0.0,
            Control::Choice { options, .. } => widgets::segments_width(p, &labels(options)),
            Control::Slider { .. } => SLIDER_W + VALUE_W,
            _ => 0.0,
        }
    }

    /// How far on the switch for `table`.`key` is drawn, from 0 to 1: `on`,
    /// unless it was just flipped there and is still sliding.
    fn slid(&self, table: &str, key: &str, on: bool) -> f32 {
        let settled = if on { 1.0 } else { 0.0 };
        match self.flip {
            Some((t, k, to, at)) if t == table && k == key && to == on => {
                let s = widgets::slide(at.elapsed().as_millis() as u64);
                if on { s } else { 1.0 - s }
            }
            _ => settled,
        }
    }

    fn draw_row(&self, p: &mut Painter, dev: Option<&RenderDevice>, r: RectF, i: usize, row: &Row, hits: &mut Vec<(RectF, Hit)>) {
        // A switch's whole card is pressed to flip it, so the whole card lights up.
        let look = if row.control.flips() { self.ptr.look(r) } else { Look::Idle };
        self.draw_label(p, r, row);
        let cy = r.y + r.h / 2.0;
        let right = r.x + r.w - INSET;
        match &row.control {
            Control::Toggle { table, key, get } => {
                let on = get(&self.cfg);
                widgets::switch_at(p, right, cy, self.slid(table, key, on), look);
                widgets::switch_words(p, right, cy, tr(if on { "On" } else { "Off" }));
                hits.push((r, Hit::Toggle(table, key, !on)));
            }
            Control::Panel(name) => {
                let on = self.cfg.panels.iter().any(|p| p == name);
                widgets::switch_at(p, right, cy, self.slid("panels", name, on), look);
                widgets::switch_words(p, right, cy, tr(if on { "On" } else { "Off" }));
                hits.push((r, Hit::Panel(name, !on)));
            }
            Control::Choice { table, key, options, get } => {
                let names = labels(options);
                let cur = get(&self.cfg);
                let chosen = options.iter().position(|(v, _)| *v == cur);
                if choice_wraps(options, r.w) {
                    // Responsive multi-line chip layout below the label (zero text overlap!).
                    let mut x = r.x + INSET;
                    let mut y = r.y + if row.desc.is_empty() { 44.0 } else { 58.0 };
                    let chip_h = 28.0;
                    let gap = 6.0;
                    let st = TextStyle { size: 12.0, weight: 600, align: Align::Center, ..TextStyle::default() };
                    for (idx, ((val, _), name)) in options.iter().zip(names.iter()).enumerate() {
                        let cw = p.text_width(name, &st).ceil() + 22.0;
                        if x > r.x + INSET && x + cw > r.x + r.w - INSET {
                            x = r.x + INSET;
                            y += chip_h + gap;
                        }
                        let cr = RectF { x, y, w: cw, h: chip_h };
                        let on = chosen == Some(idx);
                        let bg = if on {
                            Rgba(p.theme.accent.0, p.theme.accent.1, p.theme.accent.2, 0x34)
                        } else {
                            lit(0x14, self.ptr.look(cr))
                        };
                        p.round_rect(cr, 8.0, bg);
                        if on {
                            p.round_rect_stroke(cr, 8.0, 1.0, Rgba(p.theme.accent.0, p.theme.accent.1, p.theme.accent.2, 0x80));
                        }
                        p.text(name, cr, &TextStyle { color: if on { p.theme.accent } else { ink() }, ..st });
                        hits.push((cr, Hit::Choice(table, key, val)));
                        x += cw + gap;
                    }
                } else {
                    let x = right - widgets::segments_width(p, &names);
                    let segs = widgets::segments(p, &self.ptr, x, cy, &names, chosen);
                    hits.extend(segs.into_iter().zip(options.iter()).map(|(s, (v, _))| (s, Hit::Choice(table, key, v))));
                }
            }
            Control::PetSkins => {
                let active_id = self.cfg.island.pet_coat.trim().to_ascii_lowercase();
                let active_norm = match active_id.as_str() {
                    "glass" | "" => "calico",
                    "white" | "classic" => "oneko",
                    "orange" | "oren" | "tabby" => "tora",
                    "grey" => "gray",
                    other => other,
                };
                let tile_w = 88.0;
                let tile_h = 84.0;
                let gap = 8.0;
                let cols = ((r.w - 2.0 * INSET + gap) / (tile_w + gap)).max(1.0) as usize;
                let top = r.y + 58.0;
                let label_st = TextStyle { size: 11.0, weight: 600, align: Align::Center, ellipsis: true, ..TextStyle::default() };
                for (i, pet) in crate::pet::BUILTIN_PETS.iter().enumerate() {
                    let x = r.x + INSET + (i % cols) as f32 * (tile_w + gap);
                    let y = top + (i / cols) as f32 * (tile_h + gap);
                    let tr_r = RectF { x, y, w: tile_w, h: tile_h };
                    let on = active_norm == pet.id;
                    p.round_rect(tr_r, 12.0, if on { Rgba(p.theme.accent.0, p.theme.accent.1, p.theme.accent.2, 0x26) } else { faint(0x10) });
                    if on {
                        p.round_rect_stroke(tr_r, 12.0, 1.5, p.theme.accent);
                    }
                    let img_r = RectF { x: x + (tile_w - 48.0) / 2.0, y: y + 8.0, w: 48.0, h: 48.0 };
                    if let Some((_, Some(bmp))) = self.pet_thumbs.iter().find(|(id, _)| *id == pet.id) {
                        p.scaled_image(bmp, img_r);
                    } else {
                        p.round_rect(img_r, 8.0, faint(0x14));
                    }
                    p.text(pet.label, RectF { x: x + 4.0, y: y + 60.0, w: tile_w - 8.0, h: 18.0 }, &TextStyle { color: if on { p.theme.accent } else { ink() }, ..label_st });
                    hits.push((tr_r, Hit::PetSkin(pet.id)));
                }
            }
            Control::Slider { .. } => self.draw_slider(p, right, cy, i, row, hits),
            Control::Themes => self.draw_themes(p, r, hits),
            Control::Muted => {
                let hint = tr("None. Use the bell-off button on a notification to mute its app.");
                self.draw_chips(p, r, &self.cfg.notifications.muted_apps, hint, Hit::Unmute, hits);
            }
            Control::Skipped => {
                let hint = tr("None. Use the button on a clipboard item to skip its app.");
                self.draw_chips(p, r, &self.cfg.clipboard.skip_apps, hint, Hit::Unskip, hits);
            }
            Control::DataFolder => draw_data(p, &self.ptr, r, hits),
            Control::Backup => draw_backup(p, &self.ptr, r, &backup::state(), hits),
            Control::Updates => draw_updates(p, &self.ptr, r, &crate::update::status(), hits),
            Control::Language => self.draw_languages(p, r, hits),
            Control::Calendars => {
                let mut cal = Vec::new();
                calendars::draw(p, &self.ptr, r, self.provider, &mut cal);
                hits.extend(cal.into_iter().map(|(r, h)| (r, Hit::Cal(h))));
            }
            Control::FilesDisk => {
                let mut fh = Vec::new();
                self.files.draw(p, dev, &self.ptr, r, &mut fh);
                hits.extend(fh.into_iter().map(|(r, h)| (r, Hit::Files(h))));
            }
            Control::AiAssistants | Control::AiAdd | Control::Player => {
                let mut got = Vec::new();
                match row.control {
                    Control::AiAssistants => apps::draw_assistants(p, &self.ptr, r, &self.cfg, &mut got),
                    Control::AiAdd => apps::draw_add(p, &self.ptr, r, &self.cfg, self.apps_said.map(tr), &mut got),
                    _ => apps::draw_player(p, &self.ptr, r, &self.cfg, &mut got),
                }
                hits.extend(got.into_iter().map(|(r, h)| (r, Hit::Apps(h))));
            }
            Control::AiChat => {
                let ink = ink();
                let faint = |a: u8| Rgba(ink.0, ink.1, ink.2, a);
                let green = Rgba(0x22, 0xC5, 0x5E, 0xFF);
                let amber = Rgba(0xF5, 0x9E, 0x0B, 0xFF);
                let muted = Rgba(0x6B, 0x72, 0x80, 0xFF);
                let mut x = r.x + INSET;
                let mut y = r.y + 56.0;
                let chip_h = 26.0;
                let gap = 6.0;
                let chip_st = TextStyle { size: 11.5, weight: 600, align: Align::Center, ..TextStyle::default() };
                for (i, pr) in crate::ai::chat::PRESETS.iter().enumerate() {
                    let cw = p.text_width(pr.name, &chip_st).ceil() + 20.0;
                    if x + cw > r.x + r.w - INSET {
                        x = r.x + INSET;
                        y += chip_h + gap;
                    }
                    let cr = RectF { x, y, w: cw, h: chip_h };
                    let active = self.cfg.ai.chat.preset == pr.id;
                    p.round_rect(cr, 8.0, if active { Rgba(p.theme.accent.0, p.theme.accent.1, p.theme.accent.2, 0x30) } else { faint(0x12) });
                    p.text(pr.name, cr, &TextStyle { color: if active { p.theme.accent } else { ink }, ..chip_st });
                    hits.push((cr, Hit::AiPreset(i)));
                    x += cw + gap;
                }
                y += chip_h + 14.0;
                let full_w = r.w - 2.0 * INSET;
                let field_label = TextStyle { size: 11.0, weight: 600, color: faint(0xA8), ..TextStyle::default() };
                let btn_st = TextStyle { size: 11.0, weight: 600, color: ink, align: Align::Center, ..TextStyle::default() };
                let val_st = TextStyle { size: 11.5, color: ink, ellipsis: true, mono: true, ..TextStyle::default() };

                // 1) Endpoint URL input row
                p.text("Endpoint URL (auto-filled per preset)", RectF { x: r.x + INSET, y, w: full_w, h: 16.0 }, &field_label);
                y += 18.0;
                let url_w = full_w - 64.0;
                let url_box = RectF { x: r.x + INSET, y, w: url_w, h: 28.0 };
                let url_focused = self.ai_focus == Some(AiField::Url);
                p.round_rect(url_box, 7.0, faint(if url_focused { 0x22 } else { 0x12 }));
                if url_focused {
                    p.round_rect_stroke(url_box, 7.0, 1.0, p.theme.accent);
                }
                let url_disp = if url_focused { format!("{}|", self.ai_url_buf) } else { self.ai_url_buf.clone() };
                p.text(&url_disp, RectF { x: url_box.x + 10.0, y: url_box.y, w: url_box.w - 18.0, h: url_box.h }, &val_st);
                hits.push((url_box, Hit::AiFocus(AiField::Url)));
                let url_paste = RectF { x: url_box.x + url_box.w + 6.0, y, w: 58.0, h: 28.0 };
                p.round_rect(url_paste, 7.0, faint(0x18));
                p.text(tr("Paste"), url_paste, &btn_st);
                hits.push((url_paste, Hit::AiPasteUrl));
                y += 36.0;

                // 2) Model input row
                p.text("Model", RectF { x: r.x + INSET, y, w: full_w, h: 16.0 }, &field_label);
                y += 18.0;
                let mod_w = full_w - 126.0;
                let mod_box = RectF { x: r.x + INSET, y, w: mod_w, h: 28.0 };
                let mod_focused = self.ai_focus == Some(AiField::Model);
                p.round_rect(mod_box, 7.0, faint(if mod_focused { 0x22 } else { 0x12 }));
                if mod_focused {
                    p.round_rect_stroke(mod_box, 7.0, 1.0, p.theme.accent);
                }
                let mod_disp = if mod_focused { format!("{}|", self.ai_model_buf) } else { self.ai_model_buf.clone() };
                p.text(&mod_disp, RectF { x: mod_box.x + 10.0, y: mod_box.y, w: mod_box.w - 18.0, h: mod_box.h }, &val_st);
                hits.push((mod_box, Hit::AiFocus(AiField::Model)));
                let mod_paste = RectF { x: mod_box.x + mod_box.w + 6.0, y, w: 56.0, h: 28.0 };
                p.round_rect(mod_paste, 7.0, faint(0x18));
                p.text(tr("Paste"), mod_paste, &btn_st);
                hits.push((mod_paste, Hit::AiPasteModel));
                let save_btn = RectF { x: mod_paste.x + mod_paste.w + 6.0, y, w: 58.0, h: 28.0 };
                p.round_rect(save_btn, 7.0, Rgba(p.theme.accent.0, p.theme.accent.1, p.theme.accent.2, 0x2E));
                p.text(tr("Save"), save_btn, &TextStyle { color: p.theme.accent, ..btn_st });
                hits.push((save_btn, Hit::AiSaveUrlModel));
                y += 32.0;

                // Quick 1-click active Gemini model chips so users never hit deprecated model errors.
                if self.cfg.ai.chat.preset == "gemini" {
                    let mut mx = r.x + INSET;
                    let mc_st = TextStyle { size: 10.5, weight: 600, align: Align::Center, ..TextStyle::default() };
                    for m in ["gemini-flash-latest", "gemini-3.5-flash-lite", "gemini-3.8-flash"] {
                        let mw = p.text_width(m, &mc_st).ceil() + 18.0;
                        if mx + mw > r.x + r.w - INSET {
                            break;
                        }
                        let mr = RectF { x: mx, y, w: mw, h: 20.0 };
                        let active_m = self.ai_model_buf.trim() == m;
                        p.round_rect(mr, 10.0, if active_m { Rgba(p.theme.accent.0, p.theme.accent.1, p.theme.accent.2, 0x2A) } else { faint(0x10) });
                        p.text(m, mr, &TextStyle { color: if active_m { p.theme.accent } else { faint(0xB8) }, ..mc_st });
                        hits.push((mr, Hit::AiModelChip(m)));
                        mx += mw + 6.0;
                    }
                    y += 26.0;
                } else {
                    y += 4.0;
                }

                // 3) API Key Pool (Auto-Rotate on Quota / 429)
                p.text("API Keys (DPAPI · Auto-rotate on quota/429)", RectF { x: r.x + INSET, y, w: full_w, h: 16.0 }, &field_label);
                y += 18.0;
                let key_w = full_w - 134.0;
                let key_box = RectF { x: r.x + INSET, y, w: key_w, h: 28.0 };
                let key_focused = self.ai_focus == Some(AiField::Key);
                p.round_rect(key_box, 7.0, faint(if key_focused { 0x22 } else { 0x12 }));
                if key_focused {
                    p.round_rect_stroke(key_box, 7.0, 1.0, p.theme.accent);
                }
                let key_disp = if self.ai_key_buf.is_empty() {
                    if key_focused { "|".into() } else { "Paste or type API key…".into() }
                } else {
                    let masked = crate::ai::chat::mask_key(&self.ai_key_buf);
                    if key_focused { format!("{masked}|") } else { masked }
                };
                p.text(
                    &key_disp,
                    RectF { x: key_box.x + 10.0, y: key_box.y, w: key_box.w - 18.0, h: key_box.h },
                    &TextStyle { color: if self.ai_key_buf.is_empty() && !key_focused { faint(0x68) } else { ink }, ..val_st },
                );
                hits.push((key_box, Hit::AiFocus(AiField::Key)));
                let add_btn = RectF { x: key_box.x + key_box.w + 6.0, y, w: 62.0, h: 28.0 };
                p.round_rect(add_btn, 7.0, Rgba(green.0, green.1, green.2, 0x2A));
                p.text("+ Add", add_btn, &TextStyle { color: green, ..btn_st });
                hits.push((add_btn, Hit::AiAddKey));
                let paste_key = RectF { x: add_btn.x + add_btn.w + 6.0, y, w: 60.0, h: 28.0 };
                p.round_rect(paste_key, 7.0, faint(0x18));
                p.text(tr("Paste"), paste_key, &btn_st);
                hits.push((paste_key, Hit::AiPasteKey));
                y += 34.0;

                // Saved masked keys list with independent per-key `Tes` button + live badge!
                let (keys, active_idx) = crate::ai::chat::load_keys();
                for (ki, raw_k) in keys.iter().enumerate() {
                    let is_act = ki == active_idx;
                    let kr = RectF { x: r.x + INSET, y, w: full_w, h: 24.0 };
                    p.round_rect(kr, 6.0, if is_act { Rgba(green.0, green.1, green.2, 0x18) } else { faint(0x0E) });
                    p.circle(kr.x + 10.0, kr.y + 12.0, 3.0, if is_act { green } else { muted });
                    let tag = if is_act { format!("Key #{}  {}  (Active)", ki + 1, crate::ai::chat::mask_key(raw_k)) } else { format!("Key #{}  {}", ki + 1, crate::ai::chat::mask_key(raw_k)) };
                    let rm = RectF { x: kr.x + kr.w - 22.0, y: kr.y + 3.0, w: 18.0, h: 18.0 };
                    let test_b = RectF { x: rm.x - 42.0, y: kr.y + 3.0, w: 38.0, h: 18.0 };
                    let mut text_end = test_b.x - 6.0;
                    if let Some((_, ok, st_lbl)) = self.ai_key_status.iter().find(|(i, _, _)| *i == ki) {
                        let st_c = if *ok { green } else { Rgba(0xFF, 0x7A, 0x7A, 0xFF) };
                        let st_r = RectF { x: test_b.x - 64.0, y: kr.y + 3.0, w: 60.0, h: 18.0 };
                        p.round_rect(st_r, 5.0, Rgba(st_c.0, st_c.1, st_c.2, 0x22));
                        p.text(st_lbl, st_r, &TextStyle { size: 9.5, weight: 700, align: Align::Center, color: st_c, ..TextStyle::default() });
                        text_end = st_r.x - 6.0;
                    }
                    let sel = RectF { x: kr.x, y: kr.y, w: (text_end - kr.x).max(60.0), h: kr.h };
                    p.text(&tag, RectF { x: kr.x + 20.0, y: kr.y, w: (text_end - kr.x - 20.0).max(40.0), h: kr.h }, &TextStyle { size: 11.0, mono: true, color: ink, ellipsis: true, ..TextStyle::default() });
                    hits.push((sel, Hit::AiSelectKey(ki)));
                    p.round_rect(test_b, 5.0, faint(0x1A));
                    p.text("Tes", test_b, &TextStyle { size: 9.8, weight: 700, align: Align::Center, color: ink, ..TextStyle::default() });
                    hits.push((test_b, Hit::AiTestKey(ki)));
                    p.text("×", rm, &TextStyle { size: 13.0, weight: 700, align: Align::Center, color: faint(0xA8), ..TextStyle::default() });
                    hits.push((rm, Hit::AiRemoveKey(ki)));
                    y += 28.0;
                }
                y += 6.0;

                // Action buttons
                let mut bx = r.x + INSET;
                for (label, hit) in [
                    (tr("Test connection"), Hit::AiTest),
                    ("Ambil Key Gratis", Hit::AiGetFreeKey),
                    (tr("Copy MCP"), Hit::McpCopy),
                    (tr("Clear key"), Hit::AiClearKey),
                ] {
                    let bw = p.text_width(label, &btn_st).ceil() + 24.0;
                    if bx + bw > r.x + r.w - INSET {
                        bx = r.x + INSET;
                        y += 32.0;
                    }
                    let br = RectF { x: bx, y, w: bw, h: 28.0 };
                    p.round_rect(br, 8.0, faint(0x16));
                    p.text(label, br, &btn_st);
                    hits.push((br, hit));
                    bx += bw + 8.0;
                }

                // Dual live green/amber status pills
                let active_preset = crate::ai::chat::PRESETS.iter().find(|pr| pr.id == self.cfg.ai.chat.preset);
                let preset_name = active_preset.map_or("Custom", |pr| pr.name);
                let needs_key = active_preset.is_none_or(|pr| pr.needs_key);
                let ai_ready = !needs_key || !keys.is_empty();
                let ai_pill = if !keys.is_empty() {
                    format!("AI: {preset_name} · {} key{}", keys.len(), if keys.len() == 1 { "" } else { "s" })
                } else if !needs_key {
                    format!("AI: {preset_name} · {}", tr("On"))
                } else {
                    format!("AI: {preset_name} · {}", tr("No API key"))
                };
                let mcp_pill = format!("MCP: :{} · {}", self.cfg.mcp.port, if self.cfg.mcp.enabled { tr("On") } else { tr("Off") });
                let mut px = r.x + INSET;
                let py = y + 34.0;
                let pill_st = TextStyle { size: 10.5, weight: 600, ..TextStyle::default() };
                for (text, dot_c) in [
                    (ai_pill, if ai_ready { green } else { amber }),
                    (mcp_pill, if self.cfg.mcp.enabled { green } else { muted }),
                ] {
                    let pw = p.text_width(&text, &pill_st).ceil() + 26.0;
                    let pr = RectF { x: px, y: py, w: pw, h: 20.0 };
                    p.round_rect(pr, 10.0, Rgba(dot_c.0, dot_c.1, dot_c.2, 0x20));
                    p.round_rect_stroke(pr, 10.0, 1.0, Rgba(dot_c.0, dot_c.1, dot_c.2, 0x45));
                    p.circle(pr.x + 9.0, pr.y + 10.0, 3.2, dot_c);
                    p.text(&text, RectF { x: pr.x + 17.0, y: pr.y, w: pr.w - 22.0, h: pr.h }, &TextStyle { color: ink, ..pill_st });
                    px += pw + 8.0;
                }
                // Compact persisted AI Usage Stats strip
                let stats = crate::ai::chat::load_stats();
                let stats_r = RectF { x: r.x + INSET, y: py + 26.0, w: full_w, h: 28.0 };
                p.round_rect(stats_r, 8.0, faint(0x0D));
                let stats_txt = if stats.requests == 0 {
                    "Statistik AI: belum ada panggilan · gunakan Tes atau chat di Ask FiNotch".into()
                } else {
                    let tot_tok = stats.est_tokens_in + stats.est_tokens_out;
                    format!("{} req · ~{} tok · {} ms terakhir · {} rotasi · {}", stats.requests, tot_tok, stats.last_latency_ms, stats.rotations, stats.last_model)
                };
                p.text(&stats_txt, RectF { x: stats_r.x + 10.0, y: stats_r.y, w: stats_r.w - 20.0, h: stats_r.h }, &TextStyle { size: 10.5, mono: true, color: faint(0xB8), ellipsis: true, ..TextStyle::default() });
                let status_y = py + 60.0;
                if let Some(msg) = self.ai_status.as_deref().or_else(|| self.apps_said.map(tr)) {
                    let ok = msg.starts_with('●');
                    let coral = Rgba(0xFF, 0x7A, 0x7A, 0xFF);
                    let fg = if ok { green } else { coral };
                    let wrapped = wrap_status_lines(msg, ((full_w - 20.0) / 6.2).max(36.0) as usize, 3);
                    let bh = wrapped.len() as f32 * 16.0 + 14.0;
                    let box_r = RectF { x: r.x + INSET, y: status_y, w: full_w, h: bh };
                    p.round_rect(box_r, 8.0, Rgba(fg.0, fg.1, fg.2, 0x1A));
                    p.round_rect_stroke(box_r, 8.0, 1.0, Rgba(fg.0, fg.1, fg.2, 0x42));
                    let st = TextStyle { size: 11.0, color: fg, ellipsis: true, ..TextStyle::default() };
                    for (li, line) in wrapped.iter().enumerate() {
                        p.text(line, RectF { x: box_r.x + 10.0, y: box_r.y + 7.0 + li as f32 * 16.0, w: box_r.w - 20.0, h: 16.0 }, &st);
                    }
                }
            }
        }
    }

    /// The row's name, and what it does under it; a block's sit at its top.
    fn draw_label(&self, p: &mut Painter, r: RectF, row: &Row) {
        let room = self.control_w(p, row);
        let w = r.w - 2.0 * INSET - if room > 0.0 { room + 16.0 } else { 0.0 };
        let has_desc = !row.desc.is_empty();
        let top = if row.control.is_block() || has_desc { r.y + 12.0 } else { r.y + (r.h - 20.0) / 2.0 };
        let label = TextStyle { size: 14.0, color: ink(), ..TextStyle::default() };
        p.text(tr(row.label), RectF { x: r.x + INSET, y: top, w, h: 20.0 }, &label);
        if has_desc {
            let d = TextStyle { size: 12.0, color: faint(0xA8), ..TextStyle::default() };
            p.text(tr(row.desc), RectF { x: r.x + INSET, y: top + 21.0, w, h: 18.0 }, &d);
        }
    }

    fn draw_slider(&self, p: &mut Painter, right: f32, cy: f32, i: usize, row: &Row, hits: &mut Vec<(RectF, Hit)>) {
        let Control::Slider { min, max, step, unit, get, .. } = &row.control else { return };
        let dragged = matches!(self.drag, Some((di, _, _)) if di == i);
        let v = match self.drag {
            Some((di, _, dv)) if di == i => dv,
            _ => get(&self.cfg),
        };
        let track = RectF { x: right - SLIDER_W, y: cy - 10.0, w: SLIDER_W, h: 20.0 };
        let hit = RectF { x: track.x - 10.0, y: cy - 14.0, w: track.w + 20.0, h: 28.0 };
        let look = if dragged { Look::Pressed } else { self.ptr.look(hit) };
        widgets::slider(p, track, (v - min) / (max - min), look);
        let st = TextStyle { size: 12.0, color: faint(0xC8), align: Align::Right, mono: true, ..TextStyle::default() };
        p.text(&format!("{}{unit}", slider_toml(v, *step)), RectF { x: track.x - VALUE_W, y: cy - 9.0, w: VALUE_W - 16.0, h: 18.0 }, &st);
        hits.push((hit, Hit::Slider(i, track)));
    }

    fn draw_themes(&self, p: &mut Painter, r: RectF, hits: &mut Vec<(RectF, Hit)>) {
        let in_row = themes_in_row(r.w);
        for (i, name) in self.cfg.theme_names().into_iter().enumerate() {
            let Some(t) = self.cfg.themes.get(name) else { continue };
            let x = r.x + INSET + (i % in_row) as f32 * (SWATCH_W + SWATCH_GAP);
            let card = RectF { x, y: r.y + 60.0 + (i / in_row) as f32 * SWATCH_STEP, w: SWATCH_W, h: 62.0 };
            let look = self.ptr.look(card);
            let ring = RectF { x: card.x - 3.5, y: card.y - 3.5, w: card.w + 7.0, h: card.h + 7.0 };
            if *name == self.cfg.theme {
                p.round_rect_stroke(ring, R_CARD + 2.0, 2.0, p.theme.accent);
            } else if look != Look::Idle {
                p.round_rect_stroke(ring, R_CARD + 2.0, 1.5, lit(0x40, look));
            }
            // On a light window a see-through card would show grey.
            let fill = Rgba(t.tint.0, t.tint.1, t.tint.2, if widgets::is_light() { 0xFF } else { t.tint.3.max(0xD0) });
            p.round_rect(card, R_CARD - 1.0, fill);
            p.sheen(card, R_CARD - 1.0, WHITE, 0x14);
            p.round_rect_stroke(card, R_CARD - 1.0, 1.0, faint(0x18));
            p.round_rect(RectF { x: card.x + 14.0, y: card.y + 14.0, w: 44.0, h: 10.0 }, 5.0, Rgba(t.text.0, t.text.1, t.text.2, 0xE0));
            p.circle(card.x + card.w - 18.0, card.y + 19.0, 5.0, t.accent);
            let st = TextStyle { size: 12.0, weight: 600, color: t.text, ..TextStyle::default() };
            p.text(&theme_name(name), RectF { x: card.x + 14.0, y: card.y + 34.0, w: card.w - 20.0, h: 18.0 }, &st);
            if look == Look::Pressed {
                p.round_rect(card, R_CARD - 1.0, Rgba(0, 0, 0, 0x30));
            }
            hits.push((card, Hit::Theme(name.to_string())));
        }
    }

    /// Every language as a chip; "Same as Windows" says which one that is.
    fn draw_languages(&self, p: &mut Painter, r: RectF, hits: &mut Vec<(RectF, Hit)>) {
        let in_row = languages_in_row(r.w);
        // The chips share the card's width.
        let w = (r.w - 2.0 * INSET - (in_row - 1) as f32 * LANG_GAP) / in_row as f32;
        let chosen = chosen_language(&self.cfg.general.language);
        for (i, (code, name)) in languages().into_iter().enumerate() {
            let x = r.x + INSET + (i % in_row) as f32 * (w + LANG_GAP);
            let chip = RectF { x, y: r.y + LANG_TOP + (i / in_row) as f32 * LANG_STEP, w, h: LANG_H };
            let system = code == crate::i18n::SYSTEM;
            let sub = system.then(|| crate::i18n::windows_lang().native_name());
            widgets::chip(p, &self.ptr, chip, if system { tr(name) } else { name }, sub, code == chosen);
            hits.push((chip, Hit::Language(code)));
        }
    }

    /// A list of apps as chips, each with × to take it off; `hint` when empty.
    fn draw_chips(&self, p: &mut Painter, r: RectF, list: &[String], hint: &str, off: fn(String) -> Hit, hits: &mut Vec<(RectF, Hit)>) {
        let y = r.y + 58.0;
        if list.is_empty() {
            let st = TextStyle { size: 12.0, color: faint(0x80), ..TextStyle::default() };
            p.text(hint, RectF { x: r.x + INSET, y, w: r.w - 2.0 * INSET, h: 20.0 }, &st);
            return;
        }
        let st = TextStyle { size: 12.0, color: ink(), ..TextStyle::default() };
        let mut x = r.x + INSET;
        for app in list {
            let w = p.text_width(app, &st).ceil() + 40.0;
            let chip = RectF { x, y, w, h: 28.0 };
            p.round_rect(chip, R_CONTROL, faint(0x14));
            p.round_rect_stroke(chip, R_CONTROL, 1.0, faint(0x14));
            p.text(app, RectF { x: chip.x + 12.0, w: chip.w - 34.0, ..chip }, &st);
            let x_btn = RectF { x: chip.x + chip.w - 26.0, w: 24.0, ..chip };
            widgets::cross(p, &self.ptr, x_btn, 9.0);
            hits.push((x_btn, off(app.clone())));
            x += w + 8.0;
        }
    }

    fn slider_of(&self, i: usize) -> Option<(&'static str, &'static str, f32, f32, f32)> {
        match self.pages[self.page].rows.get(i)?.control {
            Control::Slider { table, key, min, max, step, .. } => Some((table, key, min, max, step)),
            _ => None,
        }
    }
}

/// A tiny island as the logo, the app's name and "Settings".
/// Where the Support link sits: at the sidebar's foot, when that is
/// clear of the pages above it; otherwise only the About card has it.
fn support_spot(h: f32, pages: usize) -> Option<RectF> {
    let y = h - SUPPORT_FOOT - NAV_H;
    let below_pages = NAV_TOP + pages as f32 * NAV_STEP;
    (y >= below_pages).then_some(RectF { x: NAV_X, y, w: SIDEBAR_W - 2.0 * NAV_X, h: NAV_H })
}

/// A sidebar line, as Windows' navigation draws it: lit under the pointer;
/// when chosen, on a lighter layer with a short accent bar at its start.
fn nav_item(p: &mut Painter, r: RectF, look: Look, on: bool, colour: Rgba, glyph: char, name: &str) {
    let fill = match (on, look) {
        (true, Look::Pressed) | (false, Look::Hover) => 0x0A,
        (true, _) => 0x0F,
        (false, Look::Pressed) => 0x06,
        (false, Look::Idle) => 0x00,
    };
    if fill > 0 {
        p.round_rect(r, R_CONTROL, faint(fill));
    }
    if on {
        let bar = RectF { x: r.x, y: r.y + (r.h - NAV_BAR_H) / 2.0, w: NAV_BAR_W, h: NAV_BAR_H };
        p.round_rect(bar, NAV_BAR_W / 2.0, p.theme.accent);
    }
    if name == tr("AI") {
        // Draw FiNotch's exact glass cat-head Pip icon matching the notch top bar!
        let t = p.theme.clone();
        crate::ui::pip::draw_pip(p, r.x + 12.0, r.y + (r.h - 14.0) / 2.0, 1.0, crate::ui::pip::PipMood::Idle, &t, true);
    } else {
        p.icon(glyph, RectF { x: r.x + 14.0, w: NAV_ICON, ..r }, NAV_ICON, colour);
    }
    let st = TextStyle { size: 14.0, color: ink(), ..TextStyle::default() };
    p.text(name, RectF { x: r.x + 44.0, w: r.w - 50.0, ..r }, &st);
}

/// The app's name over "Settings", beside FiNotch's horned smoked-glass Pip icon.
fn draw_brand(p: &mut Painter) {
    let badge = RectF { x: 18.0, y: 24.0, w: 30.0, h: 30.0 };
    let theme = p.theme.clone();
    crate::ui::pip::draw_pip_badge(p, badge, &theme);
    let title = TextStyle { size: 14.5, weight: 600, color: ink(), ..TextStyle::default() };
    p.text("FiNotch", RectF { x: 58.0, y: 21.0, w: 160.0, h: 20.0 }, &title);
    let sub = TextStyle { size: 12.0, color: faint(0xA8), ..TextStyle::default() };
    p.text(tr("Settings"), RectF { x: 58.0, y: 40.0, w: 160.0, h: 16.0 }, &sub);
}

/// The page's title, large as Windows' Settings has it, with its one line under it.
/// What the window says when a change couldn't be saved.
fn why_unsaved(e: &SaveError) -> String {
    match e {
        SaveError::Disk(_) => trf("Not saved. FiNotch can't write to its folder: {}", &[&config::data_dir().display()]),
        SaveError::Refused(_) => tr("Not saved. There is a mistake in config.toml.").into(),
    }
}

/// The page's title and what it is about, or `trouble` in its place.
fn draw_head(p: &mut Painter, page: &Page, trouble: Option<&str>, x: f32, w: f32) {
    let title = TextStyle { size: 28.0, weight: 600, color: ink(), ..TextStyle::default() };
    p.text(tr(page.title), RectF { x, y: TITLE_Y, w, h: 38.0 }, &title);
    let sub = TextStyle { size: 13.0, color: match trouble {
        Some(_) if widgets::is_light() => TROUBLE_LIGHT,
        Some(_) => TROUBLE,
        None => faint(0xA8),
    }, ..TextStyle::default() };
    p.text(trouble.unwrap_or(tr(page.subtitle)), RectF { x, y: SUBTITLE_Y, w, h: 20.0 }, &sub);
}

/// Between two settings' cards in a group.
const ROW_GAP: f32 = 4.0;

/// A row's card: its rect, a little in from the next row on each side it has one.
fn row_card(r: RectF, first: bool, last: bool) -> RectF {
    let top = if first { 0.0 } else { ROW_GAP / 2.0 };
    let bottom = if last { 0.0 } else { ROW_GAP / 2.0 };
    RectF { y: r.y + top, h: r.h - top - bottom, ..r }
}

/// A row: without a description, and with one.
const ROW_H: f32 = 50.0;
const ROW_DESC_H: f32 = 64.0;

/// A slider's track, and the room for its value to its left.
const SLIDER_W: f32 = 220.0;
const VALUE_W: f32 = 80.0;

/// Theme cards.
const SWATCH_W: f32 = 104.0;
const SWATCH_GAP: f32 = 14.0;
const SWATCH_STEP: f32 = 76.0;

/// Language chips: from the row's top to the first, their least width and
/// their height, and the step from one line of them to the next.
const LANG_TOP: f32 = 60.0;
const LANG_W: f32 = 130.0;
const LANG_H: f32 = 42.0;
const LANG_GAP: f32 = 10.0;
const LANG_STEP: f32 = LANG_H + LANG_GAP;

fn languages_in_row(w: f32) -> usize {
    ((w - 2.0 * INSET + LANG_GAP) / (LANG_W + LANG_GAP)).max(1.0) as usize
}

/// The language row's height in a card this wide.
fn language_height(w: f32) -> f32 {
    LANG_TOP + languages().len().div_ceil(languages_in_row(w)) as f32 * LANG_STEP - LANG_GAP + 20.0
}

/// How many fit side by side in a row this wide.
fn themes_in_row(w: f32) -> usize {
    ((w - 2.0 * INSET + SWATCH_GAP) / (SWATCH_W + SWATCH_GAP)).max(1.0) as usize
}

fn wrap_status_lines(text: &str, max_chars: usize, max_lines: usize) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut words = text.split_whitespace().peekable();
    while let Some(word) = words.next() {
        if !cur.is_empty() && cur.chars().count() + 1 + word.chars().count() > max_chars {
            out.push(std::mem::take(&mut cur));
            if out.len() == max_lines {
                if let Some(last) = out.last_mut() {
                    if !last.ends_with('…') {
                        last.push('…');
                    }
                }
                return out;
            }
        }
        if !cur.is_empty() {
            cur.push(' ');
        }
        cur.push_str(word);
        if words.peek().is_none() && out.len() < max_lines {
            out.push(std::mem::take(&mut cur));
        }
    }
    if out.is_empty() {
        out.push(String::new());
    }
    out
}

fn choice_wraps(options: &[(&str, &str)], w: f32) -> bool {
    options.len() >= 5 || (options.len() >= 4 && w < 620.0)
}

fn choice_wrapped_height(options: &[(&str, &str)], w: f32, has_desc: bool) -> f32 {
    let usable = (w - 2.0 * INSET).max(120.0);
    let mut x = 0.0f32;
    let mut rows = 1usize;
    for (_, label) in options {
        let cw = tr(label).chars().count() as f32 * 7.2 + 28.0;
        if x > 0.0 && x + cw > usable {
            x = 0.0;
            rows += 1;
        }
        x += cw + 6.0;
    }
    (if has_desc { 58.0 } else { 44.0 }) + rows as f32 * 34.0 + 10.0
}

fn row_height(r: &Row, w: f32, cfg: &Config) -> f32 {
    match r.control {
        Control::Themes => 66.0 + cfg.themes.len().div_ceil(themes_in_row(w)) as f32 * SWATCH_STEP,
        Control::Choice { options, .. } if choice_wraps(options, w) => choice_wrapped_height(options, w, !r.desc.is_empty()),
        Control::PetSkins => {
            let cols = ((w - 2.0 * INSET + 8.0) / 96.0).max(1.0) as usize;
            let rows = crate::pet::BUILTIN_PETS.len().div_ceil(cols);
            64.0 + rows as f32 * 92.0 + 12.0
        }
        Control::AiAssistants => apps::assistants_height(cfg, w),
        Control::AiAdd => apps::add_height(cfg, w),
        Control::AiChat => {
            let key_rows = crate::ai::chat::load_keys().0.len();
            let chip_extra = if cfg.ai.chat.preset == "gemini" { 26.0 } else { 0.0 };
            438.0 + chip_extra + key_rows as f32 * 28.0
        }
        Control::Player => apps::player_height(cfg, w),
        Control::Muted | Control::Skipped => 100.0,
        Control::DataFolder => 150.0,
        Control::Backup => if backup_words(&backup::state()).is_some() { 134.0 } else { 108.0 },
        Control::Updates => {
            let rows = button_rows(&update_buttons(&crate::update::status()).map(|(label, _)| label), w - 2.0 * INSET).last().map_or(0, |last| *last);
            112.0 + rows as f32 * BUTTON_ROW
        }
        Control::Calendars => calendars::height(feeds::feeds().len()),
        Control::Language => language_height(w),
        _ if r.desc.is_empty() => ROW_H,
        _ => ROW_DESC_H,
    }
}

/// The words of a choice's options, in the current language.
fn labels(options: &[(&'static str, &'static str)]) -> Vec<&'static str> {
    options.iter().map(|(_, l)| tr(l)).collect()
}

/// With Windows' transparency off there is no acrylic: paint a deep
/// background with soft colour glows so the frosted cards still read as glass.
pub fn aurora(p: &mut Painter, w: f32, h: f32) {
    p.round_rect(RectF { x: 0.0, y: 0.0, w, h }, 0.0, Rgba(0x0E, 0x0E, 0x14, 0xFF));
    let a = p.theme.accent;
    for (cx, cy, r, c) in [
        (w * 0.85, h * 0.10, h * 0.70, Rgba(a.0, a.1, a.2, 0x40)),
        (w * 0.30, h * 1.00, h * 0.80, Rgba(0x8A, 0x3F, 0xFC, 0x55)),
        (w * 0.02, h * 0.15, h * 0.45, Rgba(0xFF, 0x3D, 0x9A, 0x38)),
    ] {
        p.glow(cx, cy, r, c);
    }
}

fn draw_data(p: &mut Painter, ptr: &Pointer, r: RectF, hits: &mut Vec<(RectF, Hit)>) {
    let mono = TextStyle { size: 12.0, color: faint(0xD8), mono: true, ..TextStyle::default() };
    let dir = config::data_dir();
    p.text(&dir.to_string_lossy(), RectF { x: r.x + INSET, y: r.y + 58.0, w: r.w - 2.0 * INSET, h: 18.0 }, &mono);
    draw_buttons(p, ptr, r.x + INSET, r.y + 86.0, [(tr("Open data folder"), Hit::OpenData), (tr("Open config file"), Hit::OpenConfig)], hits);
    let ident = if crate::notifications::listener::has_package_identity() { tr("Notifications: set up") } else { tr("Notifications: not set up yet: see the Notifications tab") };
    let st = TextStyle { size: 11.5, color: faint(0x88), ..TextStyle::default() };
    p.text(ident, RectF { x: r.x + INSET, y: r.y + 124.0, w: r.w - 2.0 * INSET, h: 18.0 }, &st);
}

fn draw_buttons<const N: usize>(p: &mut Painter, ptr: &Pointer, mut x: f32, y: f32, all: [(&str, Hit); N], hits: &mut Vec<(RectF, Hit)>) {
    for (label, hit) in all {
        let b = widgets::button(p, ptr, x, y, label);
        hits.push((b, hit));
        x += b.w + 10.0;
    }
}

fn backup_words(s: &backup::State) -> Option<&'static str> {
    use backup::State;
    match s {
        State::Idle | State::Choosing => None,
        State::Saved => Some(tr("Saved. Anyone who has the file can read the notes in it.")),
        State::Ready => Some(tr("This replaces your settings, notes, tasks and reminders.")),
        State::Trouble(t) => Some(tr(t)),
    }
}

fn draw_backup(p: &mut Painter, ptr: &Pointer, r: RectF, s: &backup::State, hits: &mut Vec<(RectF, Hit)>) {
    let buttons = match s {
        backup::State::Ready => [(tr("Restore and restart"), Hit::Restore), (tr("Cancel"), Hit::ForgetBackup)],
        _ => [(tr("Export"), Hit::Export), (tr("Restore"), Hit::ChooseBackup)],
    };
    draw_buttons(p, ptr, r.x + INSET, r.y + 62.0, buttons, hits);
    if let Some(words) = backup_words(s) {
        let st = TextStyle { size: 12.0, color: faint(0xD8), ..TextStyle::default() };
        p.text(words, RectF { x: r.x + INSET, y: r.y + 104.0, w: r.w - 2.0 * INSET, h: 18.0 }, &st);
    }
}

/// Where things stand (if there is anything to say), and what the button is for.
fn update_words(s: &Status) -> (Option<String>, &'static str, Hit) {
    let check = |words: &str| ((!words.is_empty()).then(|| words.to_string()), tr("Check for updates"), Hit::CheckUpdate);
    match s {
        Status::Unknown if crate::store::STORE => check(tr("Updates come from the Microsoft Store")),
        Status::Unknown => check(""),
        Status::Looking => check(tr("Looking…")),
        Status::Latest => check(tr("This is the newest")),
        Status::Trouble => check(tr("GitHub couldn't be asked")),
        Status::Ready(o) => (Some(trf("{} is ready", &[&o.version])), tr("Install and restart"), Hit::InstallUpdate),
    }
}

fn draw_updates(p: &mut Painter, ptr: &Pointer, r: RectF, status: &Status, hits: &mut Vec<(RectF, Hit)>) {
    let (words, ..) = update_words(status);
    let st = TextStyle { size: 12.0, color: faint(0xD8), ..TextStyle::default() };
    let version = trf("Version {}", &[&env!("CARGO_PKG_VERSION")]);
    let line = match words {
        Some(w) => format!("{version} · {w}"),
        None => version,
    };
    p.text(&line, RectF { x: r.x + INSET, y: r.y + 40.0, w: r.w - 2.0 * INSET, h: 18.0 }, &st);
    let all = update_buttons(status);
    let rows = button_rows(&all.each_ref().map(|(label, _)| *label), r.w - 2.0 * INSET);
    let mut x = r.x + INSET;
    for (i, (label, hit)) in all.into_iter().enumerate() {
        if i > 0 && rows[i] != rows[i - 1] {
            x = r.x + INSET;
        }
        let b = widgets::button(p, ptr, x, r.y + 68.0 + rows[i] as f32 * BUTTON_ROW, label);
        hits.push((b, hit));
        x += b.w + BUTTON_GAP;
    }
}

const BUTTON_GAP: f32 = 10.0;
/// From one line of buttons to the next.
const BUTTON_ROW: f32 = 40.0;

/// The buttons under the version.
fn update_buttons(status: &Status) -> [(&'static str, Hit); 4] {
    let (_, label, hit) = update_words(status);
    [(label, hit), (tr("Project page"), Hit::Project), ("YouTube", Hit::Channel), (tr("Support FiNotch"), Hit::Support)]
}

/// Which line each button goes on in a card `w` wide. The widths are
/// estimates on the large side, so none reaches past the card.
fn button_rows(labels: &[&str], w: f32) -> Vec<usize> {
    let width = |s: &str| 40.0 + s.chars().map(|c| if c as u32 >= 0x2E80 { 13.5 } else { 7.5 }).sum::<f32>();
    let (mut x, mut row) = (0.0, 0);
    labels
        .iter()
        .map(|s| {
            let b = width(s);
            if x > 0.0 && x + b > w {
                (x, row) = (0.0, row + 1);
            }
            x += b + BUTTON_GAP;
            row
        })
        .collect()
}

/// What a theme card says: the built-in ones in the current language,
/// one of the user's own as it is named.
fn theme_name(name: &str) -> String {
    let builtin = match name {
        config::WALLPAPER_THEME => k!("Wallpaper"),
        "glass" => k!("Glass"),
        "mono" => k!("Mono"),
        "black" => k!("Black"),
        "graphite" => k!("Graphite"),
        "light" => k!("Light"),
        "ocean" => k!("Ocean"),
        "forest" => k!("Forest"),
        "sunset" => k!("Sunset"),
        "rose" => k!("Rose"),
        "violet" => k!("Violet"),
        _ => return capitalise(name),
    };
    tr(builtin).to_string()
}

fn capitalise(s: &str) -> String {
    let mut c = s.chars();
    c.next().map(|f| f.to_uppercase().chain(c).collect()).unwrap_or_default()
}

fn is_light_theme(t: &Theme) -> bool {
    let Rgba(r, g, b, _) = t.text;
    u32::from(r) * 3 + u32::from(g) * 6 + u32::from(b) < 1280
}

fn read_config() -> Config {
    let text = std::fs::read_to_string(config::config_path()).unwrap_or_default();
    config::parse(&text).unwrap_or_default()
}

fn shell_open(path: &str) {
    unsafe {
        ShellExecuteW(None, w!("open"), &HSTRING::from(path), None, None, SW_SHOWNORMAL);
    }
}

/// Where each row starts below the top of the page's content, and how tall
/// it all is: the rows of a card touch, and cards stand `CARD_GAP` apart.
fn stack(heights: &[f32], cards: &[Range<usize>]) -> (Vec<f32>, f32) {
    let mut ys = vec![0.0; heights.len()];
    let mut y = 0.0;
    for (k, card) in cards.iter().enumerate() {
        if k > 0 {
            y += CARD_GAP;
        }
        for i in card.clone() {
            ys[i] = y;
            y += heights[i];
        }
    }
    (ys, y)
}

/// The place of the topmost thing under the pointer, if any.
fn under(hits: &[(RectF, Hit)], at: Option<(f32, f32)>) -> Option<RectF> {
    let (x, y) = at?;
    hits.iter().rev().map(|(r, _)| *r).find(|r| x >= r.x && x <= r.x + r.w && y >= r.y && y <= r.y + r.h)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The window at its first size, less the title bar.
    const W: f32 = START_W;
    const H: f32 = START_H - 32.0;

    fn view(title: &str, ptr: Pointer) -> View {
        let pages = pages();
        let page = pages.iter().position(|p| p.title == title).expect("page");
        let mut v = View { pages, page, cfg: Config::default(), scroll: 0.0, drag: None, provider: 0, apps_said: None, ai_status: None, unsaved: None, ptr, size: (W, H), flip: None, show_qris: false, qris_bmp: None, pet_thumbs: Vec::new(), ai_focus: None, ai_url_buf: String::new(), ai_model_buf: String::new(), ai_key_buf: String::new(), files: FilesState::default(), info_open: None, ai_key_status: Vec::new() };
        v.clamp_scroll();
        v
    }

    fn drawn(name: &str, v: &View) -> Vec<(RectF, Hit)> {
        let mut hits = Vec::new();
        crate::ui::painter::shot::take(name, W as u32, H as u32, |p| v.draw(p, None, true, &mut hits));
        hits
    }

    #[test]
    fn long_choice_wraps_below_label_without_overlap() {
        let seven = [("", "A"), ("b", "B"), ("c", "C"), ("d", "D"), ("e", "E"), ("f", "F"), ("g", "G")];
        assert!(choice_wraps(&seven, 520.0));
        let h_narrow = choice_wrapped_height(&seven, 280.0, true);
        let h_wide = choice_wrapped_height(&seven, 680.0, true);
        assert!(h_narrow >= h_wide);
        assert!(!choice_wraps(&[("a", "A"), ("b", "B")], 600.0));
    }

    #[test]
    fn support_sits_at_the_sidebar_foot_only_when_it_fits_under_the_pages() {
        let n = pages().len();
        let r = support_spot(H, n).expect("room at the first size");
        assert!(r.y >= NAV_TOP + n as f32 * NAV_STEP, "under the last page");
        assert!(r.y + r.h <= H, "inside the window");
        assert_eq!(support_spot(NAV_TOP + n as f32 * NAV_STEP, n), None, "no room, no link");
    }

    #[test]
    fn every_page_draws_inside_the_window() {
        for page in pages() {
            let hits = drawn("settings-any", &view(page.title, Pointer::default()));
            assert!(hits.iter().any(|(_, h)| !matches!(h, Hit::Nav(_))), "{}", page.title);
            for (r, h) in &hits {
                assert!(r.x >= 0.0 && r.x + r.w <= W && r.y + r.h > 0.0, "{}: {h:?} at {r:?}", page.title);
            }
        }
    }

    #[test]
    fn a_change_that_was_not_saved_says_why() {
        assert!(why_unsaved(&SaveError::Disk("denied".into())).contains("folder"));
        assert!(why_unsaved(&SaveError::Refused("bad".into())).contains("config.toml"));
        let mut v = view("General", Pointer::default());
        v.unsaved = Some("Not saved. PixelPerch can't write to its folder: C:\\Program Files\\PixelPerch\\data".into());
        crate::ui::painter::shot::take("settings-unsaved", 900, 300, |p| v.draw(p, None, true, &mut Vec::new()));
    }

    #[test]
    fn a_flipped_switch_slides_from_its_old_side() {
        let mut v = view("General", Pointer::default());
        v.flip = Some(("general", "start_with_windows", true, Instant::now()));
        assert!(v.slid("general", "start_with_windows", true) < 0.2, "just flipped: still near off");
        assert_eq!(v.slid("general", "other", true), 1.0, "other switches stay put");
        assert_eq!(v.slid("general", "start_with_windows", false), 0.0, "the change did not take: no slide");
        v.flip = Some(("general", "start_with_windows", false, Instant::now() - Duration::from_secs(1)));
        assert_eq!(v.slid("general", "start_with_windows", false), 0.0, "settled off");
    }

    #[test]
    fn a_switch_flips_from_anywhere_on_its_row() {
        let hits = drawn("settings-general", &view("General", Pointer::default()));
        let (r, _) = hits.iter().find(|(_, h)| matches!(h, Hit::Toggle("general", "start_with_windows", _))).expect("switch row");
        assert!(r.w > W - SIDEBAR_W - 2.0 * PAD - 1.0 && r.h >= ROW_H, "{r:?}");
    }

    /// Run with NP_SHOTS set to look at them.
    /// Long and non-Latin text in the Settings window. Run alone with NP_SHOTS
    /// set: it changes the app's language while it draws.
    #[test]
    #[ignore]
    fn picture_settings_languages() {
        use crate::i18n::{Lang, set};
        for (lang, name) in [(Lang::Ja, "ja"), (Lang::Hi, "hi"), (Lang::De, "de"), (Lang::Ru, "ru"), (Lang::ZhCn, "zh"), (Lang::Ko, "ko"), (Lang::Es, "es"), (Lang::He, "he")] {
            set(lang);
            drawn(&format!("settings-taskbar-{name}"), &view("Taskbar", Pointer::default()));
        }
        set(Lang::En);
    }

    /// Run alone with NP_SHOTS set: it changes the app's language.
    #[test]
    #[ignore = "pictures to look at"]
    fn picture_settings_hebrew() {
        use crate::i18n::{Lang, set};
        set(Lang::He);
        for (theme, light) in [("dark", false), ("light", true)] {
            widgets::set_light(light);
            for (title, name) in [("Appearance", "appearance"), ("General", "general")] {
                let mut v = view(title, Pointer::default());
                if light {
                    v.cfg = config::parse("theme = \"light\"").expect("config");
                }
                let mut hits = Vec::new();
                let accent = widgets::window_accent(v.cfg.active_theme().accent);
                crate::ui::painter::shot::take(&format!("settings-he-{theme}-{name}"), W as u32, H as u32, |p| {
                    let t = Theme { text: ink(), subtext: faint(0x9E), accent, ..Theme::default() };
                    let t: &'static Theme = Box::leak(Box::new(t));
                    p.theme = t;
                    v.draw(p, None, true, &mut hits);
                });
            }
        }
        widgets::set_light(false);
        set(Lang::En);
    }

    #[test]
    #[ignore = "pictures to look at"]
    fn picture_settings_about() {
        drawn("settings-about", &view("Data & about", Pointer::default()));
        backup::pretend_chosen(&std::env::temp_dir().join("no-such-folder"));
        crate::i18n::set(crate::i18n::Lang::De);
        let mut narrow = view("Data & about", Pointer::default());
        narrow.size = (MIN_W, MIN_H - 32.0);
        crate::ui::painter::shot::take("settings-backup-narrow", MIN_W as u32, (MIN_H - 32.0) as u32, |p| narrow.draw(p, None, true, &mut Vec::new()));
        crate::i18n::set(crate::i18n::Lang::En);
        backup::forget();
    }

    #[test]
    #[ignore = "pictures to look at"]
    fn picture_settings_ai() {
        let mut v = view("AI", Pointer::default());
        v.cfg.ai.hidden = vec!["poe".into(), "kimi".into()];
        v.cfg.ai.apps = vec![
            config::AiApp { name: "Claude".into(), target: r"shell:AppsFolder\Claude_pzs8sxrjxfjjc!Claude".into() },
            config::AiApp { name: "Phind".into(), target: "https://www.phind.com/".into() },
        ];
        v.apps_said = Some("The clipboard has no link or program path.");
        drawn("settings-ai", &v);
        v.scroll = f32::MAX;
        v.clamp_scroll();
        drawn("settings-ai-end", &v);
        let mut m = view("Music", Pointer::default());
        m.cfg.music.player = "Spotify.exe".into();
        drawn("settings-music", &m);
    }

    #[test]
    #[ignore = "pictures to look at"]
    fn picture_settings() {
        let at = |x: f32, y: f32| Pointer { at: Some((x, y)), down: false };
        drawn("settings-general", &view("General", at(600.0, 140.0)));
        let mut language = view("General", at(560.0, 560.0));
        language.scroll = f32::MAX;
        language.clamp_scroll();
        drawn("settings-language", &language);
        drawn("settings-appearance", &view("Appearance", at(120.0, 98.0)));
        drawn("settings-taskbar", &view("Taskbar", Pointer { at: Some((697.0, 282.0)), down: true }));
        drawn("settings-tabs", &view("Tabs", at(780.0, 190.0)));
        drawn("settings-data", &view("Data & about", at(330.0, 205.0)));
        drawn("settings-calendar", &view("Calendar", Pointer::default()));
        let mut narrow = view("Taskbar", at(330.0, 210.0));
        narrow.size = (MIN_W, MIN_H - 32.0);
        let mut hits = Vec::new();
        crate::ui::painter::shot::take("settings-narrow", MIN_W as u32, (MIN_H - 32.0) as u32, |p| narrow.draw(p, None, true, &mut hits));
    }

    #[test]
    fn buttons_that_dont_fit_go_on_the_next_line() {
        let labels = ["Check for updates", "Project page", "YouTube", "Support FiNotch"];
        assert_eq!(button_rows(&labels, 900.0), [0, 0, 0, 0]);
        assert_eq!(button_rows(&labels, 460.0), [0, 0, 0, 1]);
        assert_eq!(button_rows(&labels, 10.0), [0, 1, 2, 3], "one a line at worst, never an empty line");
    }

    #[test]
    fn rows_of_a_card_touch_and_cards_stand_apart() {
        let (ys, total) = stack(&[50.0, 64.0, 50.0, 120.0], &[0..2, 2..3, 3..4]);
        assert_eq!(ys, [0.0, 50.0, 114.0 + CARD_GAP, 164.0 + 2.0 * CARD_GAP]);
        assert_eq!(total, 284.0 + 2.0 * CARD_GAP);
        assert_eq!(stack(&[], &[]), (vec![], 0.0));
    }

    #[test]
    fn the_pointer_is_over_the_topmost_thing() {
        let a = RectF { x: 0.0, y: 0.0, w: 100.0, h: 40.0 };
        let b = RectF { x: 60.0, y: 10.0, w: 20.0, h: 20.0 };
        let hits = [(a, Hit::Nav(0)), (b, Hit::OpenData)];
        assert_eq!(under(&hits, Some((70.0, 20.0))), Some(b));
        assert_eq!(under(&hits, Some((10.0, 20.0))), Some(a));
        assert_eq!(under(&hits, Some((10.0, 50.0))), None);
        assert_eq!(under(&hits, None), None);
    }
}
