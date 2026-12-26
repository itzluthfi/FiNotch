<div align="center">

<img src="docs/brand/finotch-wordmark.svg" width="460" alt="FiNotch wordmark">

**Interactive Dynamic Island notch, glass dock, offline OCR, prayer times, and local MCP bridge for Windows 10 & 11.**  
*One tiny native Rust binary. Zero WebView. Zero telemetry. 100% Free & MIT Open-Source.*

[![Version](https://img.shields.io/badge/version-1.0.0-2BE4EA?style=flat-square&labelColor=14161B)](https://github.com/itzluthfi/FiNotch/releases)
[![License: MIT](https://img.shields.io/badge/license-MIT-F2F4F8?style=flat-square&labelColor=14161B)](LICENSE)
![Platform](https://img.shields.io/badge/Windows-10%20%7C%2011%20(x64%20%2F%20ARM64)-2BE4EA?style=flat-square&labelColor=14161B)
![Size](https://img.shields.io/badge/binary-3.46%20MB-F2F4F8?style=flat-square&labelColor=14161B)

[**Download v1.0.0**](https://github.com/itzluthfi/FiNotch/releases/tag/v1.0.0) · [**Live Web Demo**](https://itzluthfi.github.io/FiNotch/) · [**Features**](#features) · [**MCP Server**](#local-mcp-server-for-ai-agents) · [**Shortcuts**](#keyboard-shortcuts) · [**Support**](#support-finotch)

<br>

<img src="docs/pictures/film.webp" width="820" alt="FiNotch opening with music, natural-language reminders, file shelf, and glass dock">

<sub>🎬 **Full 40s Launch Film (1080p + Ambient Soundtrack &amp; SFX):** generated via <code>scripts/render_trailer_v2.py</code> → <code>dist/finotch-showcase-v2.mp4</code> (add Gemini TTS via <code>scripts/generate_gemini_tts.py</code>) · 🌐 **Interactive Live Demo:** <a href="web/index.html"><code>web/index.html</code></a> (Vercel-ready)</sub>

</div>

---

## Video Showcase & Live Preview

| Preview | What You See |
|---|---|
| **Music, Lyrics & Focus**<br><img src="docs/pictures/preview-dual.png" width="380" alt="FiNotch Music and Widgets"> | Real Direct2D Music island (wavy seek bar, synced lyrics) + Widgets (Open-Meteo weather, drives, **Pomodoro 25/5/15**, **Stopwatch**, **offline Kemenag RI prayer times**, **Water +250 ml**). |
| **Unique Power Tools (3D Deck)**<br><img src="docs/pictures/preview-tools.png" width="380" alt="FiNotch Tools, Task Manager, and File Shelf"> | **Offline `Windows.Media.Ocr`**, **HEX/RGB/HSL eyedropper**, local file converter (PDF/Media/Office), **Task Manager (+NPU)**, and drag-and-drop **File Shelf** (Copy/Move). |
| **Built-in Local MCP Server**<br><img src="docs/pictures/preview-mcp.png" width="380" alt="FiNotch Local MCP Server"> | Live authenticated `127.0.0.1` JSON-RPC 2.0 demo sending `notch_progress` straight to a FiNotch live toast (**8 tools** for Antigravity, Claude Code & Cursor). |
| **Native Settings & Glass Dock**<br><img src="docs/pictures/preview-settings.png" width="380" alt="FiNotch Settings and Glass Dock"> | Resizable Mica/Acrylic Settings window (`Style preset`, `Edge highlight`, `Dock border`, `MCP toggle`, **In-App QRIS Support**) + **Glass Dock** with live `WM_SETICON` & Edge PWA fixes. |

- **[Full 40s Kinetic Launch Film (1080p, Ambient Music + SFX)](scripts/render_trailer_v2.py)** → `dist/finotch-showcase-v2.mp4` (`11.44 MB`)
- **[Gemini TTS Narrator Script](scripts/generate_gemini_tts.py)** → drop in `$env:GEMINI_API_KEY` for natural Indonesian voiceover (`gemini-3.8-flash-tts`)
- **[Interactive Web Sandbox (`web/`)](https://itzluthfi.github.io/FiNotch/)** → auto-deployed via **GitHub Pages** (and Vercel-ready)

---

## Performance & Footprint

Measured directly on **Windows 11 x64** (`finotch.exe` release build with LTO + strip, zero Electron / zero WebView2):

| Metric | Measured Value |
|---|---|
| **Release Binary (`finotch.exe`)** | **3.46 MB** *(includes embedded 15-language pack, C1 icon, and QRIS support asset)* |
| **Private Memory (idle at launch)** | **~23.8 MB** *(returns Direct2D surfaces 15s after closing the island)* |
| **Working Set (right after launch)** | **~72.8 MB** *(includes Windows DWM/Direct2D/Composition driver caches)* |
| **Unit & Integration Tests** | **1,212 passed · 0 failed** |
| **Account / Telemetry / Ads** | **None (0 network calls unless you enable weather, lyrics, or calendar)** |

> *Note: Working set varies by GPU driver, display scaling, and active tabs. On idle with closed island, FiNotch does zero per-frame work.*

---

## Features

Built on a clean, modular **Rust + Direct2D + Windows.UI.Composition** engine (forked & heavily upgraded from PixelPerch under MIT):

| | |
|---|---|
| **Music & Synced Lyrics**<br>Media controls, seek bar, per-player switcher, and LRCLIB synced lyrics directly on the closed pill.<br><img src="docs/pictures/music.png" width="380" alt="Music"> | **Widgets · Focus Timer · Prayer · Water**<br>Weather, drives, **Countdown / Pomodoro (25-5-15) / Stopwatch**, offline **Kemenag RI prayer times**, and daily **Water Intake (+250 ml)**.<br><img src="docs/pictures/widgets.png" width="380" alt="Widgets"> |
| **Tools · Offline OCR · Color Picker**<br>Area/window screenshot, file converter (PDF/Audio/Video/Office), **offline `Windows.Media.Ocr`**, and **HEX / RGB / HSL eyedropper**.<br><img src="docs/pictures/tools.png" width="380" alt="Tools"> | **AI Hub & Local MCP Server**<br>Quick launcher, **DPAPI-sealed BYOK OpenAI-compatible client** (Ollama, Gemini, OpenRouter, Groq, OpenAI), local command parser, and opt-in **127.0.0.1 MCP JSON-RPC bridge**.<br><img src="docs/pictures/ai.png" width="380" alt="AI"> |
| **Search & Quick Calc**<br>Apps, Windows tools, files, recent history, and quick math.<br><img src="docs/pictures/search.png" width="380" alt="Search"> | **Calendar & Natural Reminders**<br>Read-only Google Calendar / Outlook / Todoist `.ics` sync (no OAuth needed) + natural reminders (`call mum 6pm`).<br><img src="docs/pictures/calendar.png" width="380" alt="Calendar"> |
| **File Shelf & Unlimited Clipboard**<br>Drag-and-drop staging shelf (Copy/Move) + DPAPI-encrypted password-manager-aware clipboard history.<br><img src="docs/pictures/shelf.png" width="380" alt="File shelf"> | **Task Manager (+ NPU) & Screen Time**<br>Live CPU / RAM / GPU / NPU charts, End Task, and strictly local 14-day app usage tracking.<br><img src="docs/pictures/taskmgr.png" width="380" alt="Task Manager"> |
| **Quick Controls & Notifications**<br>Wi-Fi, Bluetooth, Night Light, per-app volume mixer, display projection, and mirrored Windows notifications.<br><img src="docs/pictures/controls.png" width="380" alt="Quick Controls"> | **Glass Dock (Taskbar Replacement)**<br>Multi-monitor dock with hover zoom, unread badges, jump lists, browser profiles, live **WM_SETICON** icons, Edge/Chrome PWA matching (`_pin_` ↔ `_crx_`), and style presets.<br><img src="docs/pictures/dock.png" width="380" alt="Glass dock"> |

### Plus
- **15 Languages** — includes **Bahasa Indonesia (`id`)**, English, Deutsch, Español, Français, हिन्दी, 日本語, 한국어, Português (Brasil), Русский, Türkçe, Tiếng Việt, 简体中文, 繁體中文, and עברית (RTL).
- **Native Resizable Settings** — full Mica/Acrylic window with live-applying toggles for `Edge highlight`, `Style preset` (`Notch / Glass / Minimal / Windows / Floating`), `Dock border`, `Show dividers`, and `Local MCP server`.
- **File Preview (Quick Look)** — select any file in Explorer or Desktop and press `Space`.
- **In-App Support Modal** — renders embedded QRIS directly in memory without opening external viewers.
- **No Conflict With PixelPerch** — isolated mutex (`Local\FiNotch.Personal.SingleInstance`) and window classes (`FiNotchOverlay`, `FiNotchBar`, `FiNotchSettings`).

---

## Local MCP Server for AI Agents

FiNotch includes a zero-dependency **HTTP JSON-RPC 2.0 MCP server** bound strictly to `127.0.0.1` (disabled by default — zero thread & RAM overhead when off).

Enable it via **Settings → AI → Local MCP server** or in `data\config.toml`:

```toml
[mcp]
enabled = true
port = 47321
```

A cryptographic Bearer token is generated automatically in `data\mcp.json`. Example client config (Antigravity, Claude Code, Cursor, Codex):

```json
{
  "mcpServers": {
    "finotch": {
      "url": "http://127.0.0.1:47321/mcp",
      "headers": {
        "Authorization": "Bearer <token-from-data/mcp.json>"
      }
    }
  }
}
```

**Exposed tools:** `notch_notify`, `notch_progress`, `notch_clear_progress`, `todo_add`, `note_append`, `clipboard_set`, `shelf_add`, `timer_start`.

---

## Keyboard Shortcuts

Designed to avoid colliding with Windows 11, VS Code, Chrome, or Antigravity:

| Shortcut | Action |
|---|---|
| `Alt + \`` *(configurable)* | Open / close FiNotch |
| `Alt + Space` *(or `Win + Alt + Space`)* | Search |
| `Ctrl + Print Screen` | Area / window screenshot |
| `Space` *(in Explorer / Desktop)* | Quick Look file preview |
| `Win + 1` – `Win + 9` | Focus pinned dock apps |

---

## FiNotch vs Alternatives

| Feature | FiNotch | PixelPerch | Poni | Aya Notch | Nusa |
|---|:---:|:---:|:---:|:---:|:---:|
| **Open-Source (MIT)** | ✅ | ✅ | ❌ | ❌ | ❌ |
| **Native Rust (~3 MB, no WebView)** | ✅ | ✅ | ❌ | ✅ | ✅ |
| **Glass Dock (Free)** | ✅ | ✅ | ✅ | Pro | ❌ |
| **Offline OCR & HEX Picker** | ✅ | ❌ | ❌ | Pro (HEX) | ✅ (OCR) |
| **Pomodoro / Stopwatch / Water / Prayer** | ✅ | Timer only | Partial | ✅ | ✅ |
| **Local MCP Server** | ✅ | ❌ | ❌ | ❌ | ❌ |
| **Bahasa Indonesia** | ✅ | ❌ | ✅ | ✅ | ✅ |
| **File Convert / TaskMgr (+NPU)** | ✅ | ✅ | Partial | Pro | ❌ |

---

## Interactive Web Landing Page (Vercel)

A modern, framework-free interactive landing page lives in [`web/`](web/) featuring a **live clickable FiNotch Dynamic Island + Dock simulator**, interactive Pomodoro/Water/Prayer/MCP/Controls tabs, feature gallery, shortcut matrix, and QRIS modal.

Deploy to Vercel in one click:
- Set **Root Directory** to `web`
- Framework Preset: **Other** (static HTML/CSS/JS, zero build step)

## Promo Video

Generate the README demo GIF/WebP and shareable MP4 (`dist/film.mp4`) using the built-in script:

```powershell
python scripts/film.py   # requires Pillow, numpy, and ffmpeg
```

---

## Build From Source

Requires [Rust](https://rustup.rs) with MSVC C++ Build Tools:

```powershell
git clone https://github.com/itzluthfi/FiNotch.git
cd FiNotch
cargo test --quiet -- --skip every_rule_gives_what_the_rrule_crate_gives
cargo build --release
```

Output: `target\release\finotch.exe`.

---

## Support FiNotch

FiNotch is **free forever, no ads, no accounts**. If it helps your daily workflow, you can support development directly via QRIS (GoPay, OVO, DANA, ShopeePay, mobile banking):

<div align="center">
  <img src="res/qris.png" width="240" alt="QRIS Support — Luthfi Shidqi Habibulloh">
</div>

---

## Creator

Made by **Luthfi Shidqi Habibulloh** (**@itzluthfi**)

- GitHub: [@itzluthfi](https://github.com/itzluthfi)
- TikTok: [@itzluthfi](https://www.tiktok.com/@itzluthfi)
- Instagram: [@itzluthfi](https://www.instagram.com/itzluthfi)

## License

[MIT](LICENSE) · Based on the open-source MIT foundation of [PixelPerch](https://github.com/Rover1218/PixelPerch).
