//! The file selected in an Explorer window or on the desktop.

use windows::Win32::Foundation::HWND;
use windows::Win32::System::Com::{CLSCTX_LOCAL_SERVER, CoCreateInstance, CoTaskMemFree, IDispatch, IServiceProvider};
use windows::Win32::System::Variant::VARIANT;
use windows::Win32::UI::Shell::{
    CSIDL_DESKTOP, IFolderView, IShellBrowser, IShellItemArray, IShellWindows, IWebBrowserApp, SID_STopLevelBrowser, SIGDN_FILESYSPATH, SVGIO_SELECTION,
    SWC_DESKTOP, SWFO_NEEDDISPATCH, ShellWindows,
};
use windows::Win32::UI::WindowsAndMessaging::{FindWindowExW, IsChild};
use windows::core::{Interface, Result, w};

/// The first selected file or folder in `explorer`, if it has a path.
pub fn selected(explorer: HWND) -> Option<String> {
    selected_all(explorer).into_iter().next()
}

/// All selected files or folders in `explorer` (supports multi-file Ctrl+Drag Donut).
pub fn selected_all(explorer: HWND) -> Vec<String> {
    let view = browser_of(explorer).and_then(|b| unsafe { b.QueryActiveShellView() }?.cast::<IFolderView>());
    let Ok(view) = view.inspect_err(|e| crate::log::debug(&format!("preview: no view: {e}"))) else {
        return Vec::new();
    };
    unsafe {
        let Ok(items): Result<IShellItemArray> = view.Items(SVGIO_SELECTION) else {
            return Vec::new();
        };
        let count = items.GetCount().unwrap_or(0).min(64);
        let mut out = Vec::with_capacity(count as usize);
        for i in 0..count {
            let Ok(item) = items.GetItemAt(i) else { continue };
            let Ok(path) = item.GetDisplayName(SIGDN_FILESYSPATH) else { continue };
            if let Ok(s) = path.to_string() {
                if !s.is_empty() {
                    out.push(s);
                }
            }
            CoTaskMemFree(Some(path.0 as *const _));
        }
        out
    }
}

fn top_browser(window: &IDispatch) -> Result<IShellBrowser> {
    unsafe { window.cast::<IServiceProvider>()?.QueryService(&SID_STopLevelBrowser) }
}

fn browser_of(explorer: HWND) -> Result<IShellBrowser> {
    unsafe {
        let all: IShellWindows = CoCreateInstance(&ShellWindows, None, CLSCTX_LOCAL_SERVER)?;
        // Windows 11 Explorer keeps one IShellWindows entry per tab; match active tab first,
        // and keep the first matching window browser so we never fall back to an empty Desktop!
        let tab = FindWindowExW(Some(explorer), None, w!("ShellTabWindowClass"), None).ok();
        let mut first_match: Option<IShellBrowser> = None;
        for i in 0..all.Count()? {
            let Ok(window) = all.Item(&VARIANT::from(i)) else { continue };
            let same = window.cast::<IWebBrowserApp>().and_then(|b| b.HWND()).is_ok_and(|h| h.0 == explorer.0 as isize);
            if !same {
                continue;
            }
            let Ok(browser) = top_browser(&window) else { continue };
            if let Some(tab_h) = tab {
                if let Ok(bw) = browser.GetWindow() {
                    if bw == tab_h || IsChild(tab_h, bw).as_bool() {
                        return Ok(browser);
                    }
                }
            } else {
                return Ok(browser);
            }
            if first_match.is_none() {
                first_match = Some(browser);
            }
        }
        if let Some(b) = first_match {
            return Ok(b);
        }
        let mut hwnd = 0;
        let desktop = all.FindWindowSW(&VARIANT::from(CSIDL_DESKTOP as i32), &VARIANT::default(), SWC_DESKTOP, &mut hwnd, SWFO_NEEDDISPATCH)?;
        top_browser(&desktop)
    }
}
