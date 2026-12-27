pub mod device;
pub mod image;
pub mod island;
pub mod lost;
pub mod shoulder;

use windows::Win32::System::Registry::{HKEY_CURRENT_USER, RRF_RT_REG_DWORD, RegGetValueW};
use windows::core::w;

use crate::config::Rgba;

/// Tint opacity for glass when Windows draws no blur behind it.
const GLASS_NO_BLUR_ALPHA: u8 = 0xAC;

/// Windows' "Transparency effects" switch (Settings > Personalisation >
/// Colours). When it is off, Windows draws every blur as a flat colour.
pub fn transparency_enabled() -> bool {
    let mut v = 1u32;
    let mut len = size_of::<u32>() as u32;
    let r = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            w!(r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize"),
            w!("EnableTransparency"),
            RRF_RT_REG_DWORD,
            None,
            Some((&mut v as *mut u32).cast()),
            Some(&mut len),
        )
    };
    r.is_err() || v != 0
}

/// Applies real behind-window Acrylic blur (`SetWindowCompositionAttribute`,
/// `ACCENT_ENABLE_ACRYLICBLURBEHIND`) so live open app windows blur cleanly
/// through the Glass Dock on Windows 10 & Windows 11 (including Build 26300+).
/// Passing `None` disables the accent policy.
pub fn apply_acrylic_blur(hwnd_raw: isize, tint: Option<Rgba>) {
    use windows::Win32::Foundation::HWND;
    use windows::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress};
    use windows::core::s;

    #[repr(C)]
    struct AccentPolicy {
        state: i32,
        flags: u32,
        gradient_color: u32,
        animation_id: i32,
    }
    #[repr(C)]
    struct WinCompAttrData {
        attribute: i32,
        data: *mut core::ffi::c_void,
        size: usize,
    }
    type SetWinCompAttrFn = unsafe extern "system" fn(HWND, *mut WinCompAttrData) -> i32;

    if hwnd_raw == 0 {
        return;
    }
    unsafe {
        let Ok(user32) = GetModuleHandleW(w!("user32.dll")) else { return };
        let Some(proc_addr) = GetProcAddress(user32, s!("SetWindowCompositionAttribute")) else { return };
        let set_attr: SetWinCompAttrFn = core::mem::transmute(proc_addr);
        let mut policy = match tint {
            Some(c) => {
                // ABGR packed color; clamp alpha low enough so frosted blur reads clearly.
                let a = u32::from(c.3.clamp(0x28, 0xCC));
                let abgr = (a << 24) | (u32::from(c.2) << 16) | (u32::from(c.1) << 8) | u32::from(c.0);
                AccentPolicy { state: 4, flags: 2, gradient_color: abgr, animation_id: 0 }
            }
            None => AccentPolicy { state: 0, flags: 0, gradient_color: 0, animation_id: 0 },
        };
        let mut data = WinCompAttrData {
            attribute: 19, // WCA_ACCENT_POLICY
            data: (&mut policy as *mut AccentPolicy).cast(),
            size: size_of::<AccentPolicy>(),
        };
        let _ = set_attr(HWND(hwnd_raw as *mut _), &mut data);
    }
}

/// Whether Windows blurs what is behind a window of ours. It takes the
/// transparency effects and Windows 11, which draws that blur; Windows 10
/// draws none, whatever its settings say.
pub fn blur_behind() -> bool {
    blur_behind_on(transparency_enabled(), crate::winver::build())
}

fn blur_behind_on(transparency: bool, build: u32) -> bool {
    transparency && build >= crate::winver::WINDOWS_11
}

/// The glass tint to use. With Windows' transparency effects off there is no
/// blur behind it, nor on Windows 10, so the tint gets denser to keep text
/// readable, unless the user chose how dense it is.
pub fn glass_tint(tint: Rgba, as_is: bool) -> Rgba {
    if as_is { tint } else { Rgba(tint.0, tint.1, tint.2, tint.3.max(GLASS_NO_BLUR_ALPHA)) }
}

/// How far the island's tint leans towards the music's colour.
const MUSIC_MIX: f32 = 0.45;

/// The island's tint while music plays: leaning towards the music's colour,
/// just as see-through as `base`.
pub fn music_tint(base: Rgba, music: Rgba) -> Rgba {
    let mix = |a: u8, b: u8| (a as f32 + (b as f32 - a as f32) * MUSIC_MIX).round() as u8;
    Rgba(mix(base.0, music.0), mix(base.1, music.1), mix(base.2, music.2), base.3)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_windows_11_blurs_and_only_with_transparency_on() {
        assert!(blur_behind_on(true, 22000) && blur_behind_on(true, 26100));
        assert!(!blur_behind_on(true, 19044), "Windows 10 draws no blur behind a window of ours, whatever its settings say");
        assert!(!blur_behind_on(false, 22631));
    }

    #[test]
    fn music_leans_the_tint_towards_its_colour_and_keeps_the_glass() {
        let base = Rgba(0x10, 0x10, 0x10, 0x99);
        let red = Rgba(0xF0, 0x20, 0x20, 0xFF);
        let t = music_tint(base, red);
        assert_eq!(t.3, base.3, "as see-through as before");
        assert!(t.0 > base.0 && t.0 < red.0 && t.1 > base.1 && t.1 < red.1 && t.2 > base.2 && t.2 < red.2, "{t:?}");
        // Red stays the strongest.
        assert!(t.0 > t.1 && t.0 > t.2);
        // White music (no picture) gives a light grey, never pure white.
        let w = music_tint(base, Rgba(0xFF, 0xFF, 0xFF, 0xFF));
        assert!(w.0 < 0xA0 && w.0 == w.1 && w.1 == w.2, "{w:?}");
    }

    #[test]
    fn tint_gets_denser_without_blur() {
        let t = Rgba(0x1C, 0x1C, 0x1E, 0x99);
        assert_eq!(glass_tint(t, true), t);
        assert_eq!(glass_tint(t, false), Rgba(0x1C, 0x1C, 0x1E, GLASS_NO_BLUR_ALPHA));
        assert_eq!(glass_tint(Rgba(1, 2, 3, 0xFF), false).3, 0xFF);
    }
}
pub mod picture;
