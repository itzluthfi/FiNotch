//! Screen colour picker (eyedropper) and CSS colour format helpers.

use windows::Win32::Foundation::POINT;
use windows::Win32::Graphics::Gdi::{GetDC, GetPixel, ReleaseDC};
use windows::Win32::UI::WindowsAndMessaging::GetCursorPos;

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
        // CLR_INVALID is 0xFFFF_FFFF.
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
}
