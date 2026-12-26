//! Offline OCR powered by Windows' built-in `Windows.Media.Ocr.OcrEngine`.
//! Zero extra binary size, zero network calls — runs on a `capture::Shot`.

use windows::Graphics::Imaging::{BitmapAlphaMode, BitmapPixelFormat, SoftwareBitmap};
use windows::Media::Ocr::OcrEngine;
use windows::Storage::Streams::Buffer;
use windows::core::{Error, Result};

use super::capture::Shot;

/// Extracts text from a captured BGRA screenshot using the user's installed
/// Windows OCR language packs.
pub fn recognize(shot: &Shot) -> Result<String> {
    let (w, h) = (shot.at.width(), shot.at.height());
    if w <= 0 || h <= 0 {
        return Err(Error::empty());
    }
    let engine = OcrEngine::TryCreateFromUserProfileLanguages()?;
    let buffer = Buffer::Create(shot.px.len() as u32)?;
    let bytes = buffer.SetLength(shot.px.len() as u32);
    bytes?;
    // Copy BGRA bytes into the WinRT buffer safely via SoftwareBitmap::CopyFromBuffer.
    let writer = windows::Storage::Streams::DataWriter::new()?;
    writer.WriteBytes(&shot.px)?;
    let ibuf = writer.DetachBuffer()?;
    let bitmap = SoftwareBitmap::CreateCopyWithAlphaFromBuffer(
        &ibuf,
        BitmapPixelFormat::Bgra8,
        w,
        h,
        BitmapAlphaMode::Premultiplied,
    )?;
    let result = engine.RecognizeAsync(&bitmap)?.join()?;
    let mut lines = Vec::new();
    for line in result.Lines()? {
        let text = line.Text()?.to_string_lossy();
        if !text.trim().is_empty() {
            lines.push(text);
        }
    }
    Ok(lines.join("\n"))
}

/// Cleans OCR output for clipboard pasting (normalizes CRLF/trailing spaces).
pub fn normalize_text(raw: &str) -> String {
    raw.lines()
        .map(str::trim_end)
        .filter(|l| !l.trim().is_empty())
        .collect::<Vec<_>>()
        .join("\r\n")
}

/// Copies UTF-8 text to the Windows clipboard using `CF_UNICODETEXT`.
pub fn copy_to_clipboard(text: &str) -> bool {
    use windows::Win32::Foundation::{HANDLE, HGLOBAL};
    use windows::Win32::System::DataExchange::{CloseClipboard, EmptyClipboard, OpenClipboard, SetClipboardData};
    use windows::Win32::System::Memory::{GMEM_MOVEABLE, GlobalAlloc, GlobalLock, GlobalUnlock};
    const CF_UNICODETEXT: u32 = 13;

    let wide: Vec<u16> = text.encode_utf16().chain(std::iter::once(0)).collect();
    let bytes = wide.len() * 2;
    unsafe {
        if OpenClipboard(None).is_err() {
            return false;
        }
        let _ = EmptyClipboard();
        let Ok(mem) = GlobalAlloc(GMEM_MOVEABLE, bytes) else {
            let _ = CloseClipboard();
            return false;
        };
        let ptr = GlobalLock(mem) as *mut u16;
        if ptr.is_null() {
            let _ = CloseClipboard();
            return false;
        }
        std::ptr::copy_nonoverlapping(wide.as_ptr(), ptr, wide.len());
        let _ = GlobalUnlock(mem);
        let ok = SetClipboardData(CF_UNICODETEXT, Some(HANDLE(mem.0))).is_ok();
        let _ = CloseClipboard();
        let _ = HGLOBAL(mem.0);
        ok
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalize_trims_blank_lines_and_uses_crlf() {
        assert_eq!(normalize_text("Hello   \n\n  World \n"), "Hello\r\n  World");
        assert_eq!(normalize_text("   \n\t\n"), "");
    }
}
