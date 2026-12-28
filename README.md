<div align="center">

<img src="docs/brand/finotch-wordmark.svg" width="460" alt="FiNotch wordmark">

**Transparent Glass Dynamic Island notch, glass dock, Ask FiNotch AI, offline OCR, prayer times, and local MCP bridge for Windows 10 & 11.**  
*One tiny native Rust binary (`3.81 MB`). Zero WebView. Zero telemetry. 100% Free & MIT Open-Source.*

[![Version](https://img.shields.io/badge/version-2.1.3-F5F7FA?style=flat-square&labelColor=14161B)](https://github.com/itzluthfi/FiNotch/releases/tag/v2.1.3)
[![License: MIT](https://img.shields.io/badge/license-MIT-F5F7FA?style=flat-square&labelColor=14161B)](LICENSE)
![Platform](https://img.shields.io/badge/Windows-10%20%7C%2011%20(x64)-E5E7EB?style=flat-square&labelColor=14161B)
![Size](https://img.shields.io/badge/binary-3.81%20MB-F5F7FA?style=flat-square&labelColor=14161B)
![Tests](https://img.shields.io/badge/tests-1%2C236%20passed-F5F7FA?style=flat-square&labelColor=14161B)

[**Download v2.1.3**](https://github.com/itzluthfi/FiNotch/releases/tag/v2.1.3) · [**Watch Launch Film (1080p)**](docs/pictures/finotch-showcase-v3.mp4) · [**Live Web Demo**](https://itzluthfi.github.io/FiNotch/) · [**Features**](#features) · [**MCP Server**](#local-mcp-server-for-ai-agents) · [**Support**](#support-finotch)

<br>

<img src="docs/pictures/film.webp" width="840" alt="FiNotch v1.4.0 Launch Film — Glass White 3D preview">

<sub>🎬 **[Play Full 72s Launch Film (`finotch-showcase-v3.mp4`, 1080p · 17.12 MB)](docs/pictures/finotch-showcase-v3.mp4)** — 11 exact-synced scenes: **4-Edge Glass Dock**, **13 Real Oneko Cursor Cats**, **Ask FiNotch v1.7.0 (`Thinking` Pip + `Stop`/`Salin` + 6 chips)**, 3D perspective, tactile foley SFX &amp; consistent Indonesian female voiceover (`gemini-3.8-flash-tts` `Sulafat`)</sub>

</div>

---

## What's New in v2.1.3

- **Dual-Monitor Seam Crossing Fix (`pet/mod.rs`)** — `WM_DPICHANGED` no longer clamps the floating pet back onto its old monitor while gliding across a seam; `WM_DISPLAYCHANGE` now clamps to the full multi-monitor `virtual_screen()` union rectangle (`SM_XVIRTUALSCREEN..SM_CYVIRTUALSCREEN`).

## Earlier Highlights (v2.1.2)

- **Smooth `30 FPS` Sine-Wave Thinking Bubble (No Duplicate `Pip`)** — removed the duplicate `Pip` inside the thinking bubble (keeping one calm, still `Pip` beside the input bar), replaced choppy `160 ms` stepping with smooth `33 ms` continuous sine-wave dots + breathing rim, and styled error bubbles cleanly in coral without a redundant `Salin` button.
- **Smart Key Matching + 1-Click Active Key Selection (`Settings → AI`)** — click any saved key row (`Key #1` / `Key #2`) to mark it `(Active)` immediately. FiNotch now automatically prioritizes `AIza…` keys for Google Gemini and non-`AIza…` keys (`sk-…`) for 9Router/OpenAI/Groq/OpenRouter endpoints.
- **Gemini `503` Auto-Fallback & Honest Reply Diagnostics** — automatically retries `gemini-3.5-flash-lite` on temporary Gemini high-demand/overload errors, and surfaces a 120-character snippet on unexpected provider responses instead of a vague `"Empty reply"`.

## Earlier Highlights (v2.1.0)

- **True `Filee`-Style `Ctrl + Drag` Radial Donut Right at Your File (`+4.5 KB`!)** — hold **`Ctrl`** and drag any file directly inside **File Explorer or Desktop** (`> 22 px`) and the frosted-glass **Direct2D Radial Donut Converter** pops open **right at your cursor** (no dragging up to the notch!). Includes **native OLE `IDropTarget`**, **180 ms spring pop-in animation**, **1 px specular glass rim**, smooth widening active wedge (`46 → 52 px`), center filename preview, and zero global hooks / zero clipboard touch.

## Earlier Highlights (v2.0.0)

- **`Ctrl + Drop` Radial Donut File Converter (`src/tools/donut.rs`, inspired by [`KnifeLemon/Filee`](https://github.com/KnifeLemon/Filee))** — hold **`Ctrl`** and drop files onto the FiNotch island to open a crisp frosted-glass **Direct2D radial pie** right at your cursor with compatible formats from `tools::convert` (PNG/JPG/PDF/BMP/TIFF/MP4/MP3/Word/Text/Excel/CSV). Click any slice to convert offline next to the original — zero global Explorer hooks, zero .NET runtime.
- **Visual 1-Click `Scan` & `Clean %TEMP%` Inside `Widgets → Drives`** — compact async pill in the **Drives** header scans safe Windows caches & Recycle Bin (`junk::scan()`), then cleans unlocked files inside user `%TEMP%` with one click (`✓ MB` badge).
- **100% `RefCell` Crash-Proof Hardening (`pet/mod.rs`)** — converted every remaining `.borrow()` / `.borrow_mut()` in the floating pet engine to `try_borrow()` / `try_borrow_mut()` so zero re-entrant panics can abort FiNotch across dual monitors.
- **Clearer Taskbar "Always Show" & "No Overlap" Descriptions** (`id.txt`) — clearly explains `Auto-hide = Off` (always visible) and `Windows go under the dock = Off` (maximized apps stop cleanly beside the dock).

## Earlier Highlights (v1.9.3)

- **Dual-Monitor `0xc0000409` Crash & Mixed-DPI Freeze Fix (`pet/mod.rs`)** — switched all `wndproc` / `render_now` access to `try_borrow_mut()` and moved `ShowWindow` / `UpdateLayeredWindow` strictly **outside** the `RefCell` borrow so synchronous `WM_DPICHANGED` across dual monitors can never panic or abort the app. Eliminated mixed-DPI seam resize ping-pong (`FRAME_MS = 24 ms` smooth ~42 FPS).
- **Screen Time Multi-Segment Donut Chart (`screentime/panel.rs`)** — added a crisp anti-aliased Direct2D donut ring showing top 4 apps + remaining share with the top app percentage centered inside the ring.

## Earlier Highlights (v1.9.2)

- **Fullscreen Auto-Hide + Mixed-DPI Scaling for `Cursor Pet` (`+3 KB`)** — automatically hides the floating pet and pauses mouse polling during borderless fullscreen games/videos, scales sprite size cleanly per monitor DPI (`64..=128 px`), and clamps instantly inside `work_area_at` on `WM_DISPLAYCHANGE | WM_DPICHANGED`.
- **Non-Blocking Lazy Warm-Up for `{bat_health}`** — added `health::ensure_warm_async()` so putting `{bat_health}` in `idle_template` populates automatically in the background without freezing the UI thread.
- **Unclipped Indonesian Subtitle Polish** — tightened `Kursor Peliharaan` subtitle so nothing truncates with `...`.

## Earlier Highlights (v1.9.1)

- **Renamed `Cursor Cat` → `Cursor Pet` (`Kursor Peliharaan`)** across Settings and all `15` locales (since the bundled pack includes **Fox**, **Bunny**, and **Dog** alongside the 10 cats).

## Earlier Highlights (v1.9.0)

- **Silky 60 FPS Decoupled `Oneko` Cursor Pet + Click/Drag Reactions (`+7 KB`, 0 WebView2!)** — upgraded [`src/pet/mod.rs`](src/pet/mod.rs) from `120 ms` (`~8.3 FPS`) jumps to **`16 ms` (`60 FPS`) smooth exponential glide** while keeping classic `~112 ms` paw cadence and skipping `UpdateLayeredWindow` whenever pixels/pose/frame haven't changed. Added zero-hook `GetAsyncKeyState(VK_LBUTTON)` reactions: **click** → playful hop + `Alert`, **drag / text selection** → faster curious chase, **release** → bounce + `Scratch`.
- **Full Disk `free / total GB` Readout** — [`src/widgets/drives.rs`](src/widgets/drives.rs) and `cek pc` now display exact `free / total GB` across all fixed drives (`C:`, `D:`, `E:`, etc.).
- **Safe Junk Cache Scanner & `%TEMP%` Cleaner (`sampah` / `bersihkan temp`)** — added [`src/controls/junk.rs`](src/controls/junk.rs) for read-only scanning of `%TEMP%`, `Windows\Temp`, Windows Update cache, and **Recycle Bin** (`SHQueryRecycleBinW`), plus explicit **`bersihkan temp`** that deletes only unlocked files inside user `%TEMP%` (never touches Desktop/Documents/Downloads).

## Earlier Highlights (v1.8.0)

- **Native Battery Health & SSD/Disk Health (`+14 KB`, 0 Admin Needed)** — added lazy-cached [`src/controls/health.rs`](src/controls/health.rs) (`10-min` TTL, 0 extra idle RAM/threads). Reads real **Battery Health** (`FullChargeCapacity / DesignCapacity` + cycle count) via `powercfg /batteryreport /xml` and **all physical SSD/HDD drives** via native COM WMI (`MSFT_PhysicalDisk`), gracefully enriching with **temperature °C & wear %** (`MSFT_StorageReliabilityCounter`) when run as Administrator.
- **`Health` Quick Chip + `cek pc` Drive Summary** — type **`health`**, **`kesehatan`**, **`ssd`**, or **`cek baterai`** (or tap the new **`Health`** chip in **Ask FiNotch**); runs asynchronously with the live animated **Thinking `Pip`**. `cek pc` now also lists free space across all fixed drives and cached battery health.
- **Optional Idle Bar Tokens (`{bat_health}`, `{disk_c}`)** — customize `[island] idle_template` in `config.toml` with live battery health and `C:` free space.

## Earlier Highlights (v1.7.0)

- **Live Animated `Thinking` Bubble + `Stop` & `Salin` Buttons** — fixed `update_tick()` never waking `TIMER_TICK` after pressing **Enter** or **Send**; added an animated Thinking bubble with mini bouncing `Pip`, 3-dot wave, live elapsed timer (`Gemini sedang berpikir… 2.4s`), pulsing accent rim, real clickable **`Stop`** cancel button, `Salin`/`✓` copy pill on the latest reply, newline-preserving bubble wrapping, and synced `PIP_AI_THINKING` animation to the closed top notch.
- **6 Quick-Action Chips (`Ask FiNotch`)** — one-click **`Ringkas`**, **`Perbaiki`**, **`Translate EN`**, **`Cek PC`**, **`Sholat`**, and **`Timer 25m`** pills inside the empty chat view.
- **Expanded Persistent Local & Clipboard AI Commands (`+15 KB`!)** — `tugas`/`todo_add`, `catat`/`note_append`, and MCP `shelf_add` now **actually persist** into `data\todos.json`, `data\notes.json`, and `data\shelf.json` (auto-reloaded when opening Todo/Notes tabs). Added `list tugas`, `list catatan`, `cek pc` (live CPU/RAM/battery), instant calculator (`15*4800`, `hitung ...`), `mute`/`unmute`, `mute mic`/`unmute mic`, `kunci pc`, `bantuan`, and clipboard-aware **`ringkas`**, **`perbaiki`**, **`jelaskan`**, and **`tr:<code>`** (auto-reads clipboard if no trailing text is typed).

## Earlier Highlights (v1.6.1)

- **Active Gemini Model Default (`gemini-flash-latest`)** — updated the built-in Gemini preset away from deprecated `gemini-2.5-flash` (which Google blocks for new API keys) to **`gemini-flash-latest`**.
- **1-Click Gemini Model Chips** — added quick selectable pills right under **Model** inside **Settings → AI** (`gemini-flash-latest`, `gemini-3.5-flash-lite`, `gemini-3.8-flash`).
- **Clean Wrapped AI Status Box** — replaced the clipped single-line error text with a rounded, tinted multi-line diagnostic card (up to 3 wrapped lines with `…` overflow handling) and expanded card height so status messages never cut off at the bottom.

## Earlier Highlights (v1.6.0)

- **Real Editable AI Form + Multi-Key DPAPI Pool with Auto-Rotation** — replaced clipboard-only AI buttons with real interactive **`Endpoint URL`**, **`Model`**, and **`API Keys`** fields inside **Settings → AI** (clicking `Gemini`, `Ollama`, `OpenRouter`, `Groq`, `OpenAI`, or `9Router / Custom` auto-fills the URL & model). Add multiple Google AI Studio / OpenAI / 9Router keys; FiNotch automatically rotates to the next key on HTTP `429` / `403` / `401` / quota exhaustion in both `Ask FiNotch` and `Test connection`.
- **Visual 13-Skin `Oneko` Preview Gallery + Cursor Icon** — **Settings → Cursor Cat** now displays lazy-decoded pixel-art thumbnails for all 13 bundled pets (click to swap live!), uses a crisp cursor pointer glyph (`\u{E8B0}`) instead of a star, and fixes `Follow cursor` multi-monitor tracking & `HWND_TOPMOST` atomic `UpdateLayeredWindow` positioning.
- **Responsive Wrapping `Control::Choice` Rows** — long choice rows (`Taskbar → Latar belakang`, `Format bar idle`, etc.) now wrap cleanly onto multi-line chip strips below their labels with zero overlap at any window width.
- **Smooth 2D Cursor-Gaze `Pip` + Glass-Cat `AI` Tab Icon** — top-notch `Pip` tracks your cursor smoothly in 2D (`gx, gy`) on a lightweight `180ms` check while preserving periodic `45s` idle RAM trimming, and the expanded notch `AI` tab now displays our glass-cat `Pip` mascot instead of a generic robot glyph.

## Earlier Highlights (v1.5.0)

- **13 Real Open-Source `Oneko` Cursor Pets (`~174 KB` total, 0 WebView2!)** — replaced the procedural SDF cat with **13 crisp, classic `256×128` (`8×4`) animated sprite sheets** (`calico`, `oneko`, `black`, `tora`, `catppuccin`, `gray`, `silver`, `sakura`, `maia`, `vaporwave`, `fox`, `bunny`, `dog`) with **true 8-direction cursor chase (`N/NE/E/SE/S/SW/W/NW`)**, alert, scratch, tired, and sleeping `Zzz` animations using nearest-neighbor scaling. Only the 1 active pet is decoded into memory. *(Artist credits: Masayuki Koba / [`adryd325/oneko.js`](https://github.com/adryd325/oneko.js), [`oneko-swift`](https://github.com/oneko-swift/oneko-swift), [`k01e-01/catppuccineko`](https://github.com/k01e-01/catppuccineko), [`kyrie25/spicetify-oneko`](https://github.com/kyrie25/spicetify-oneko), and `tallypaws/oneko_db`; see [`res/pets/LICENSE-oneko-swift.txt`](res/pets/LICENSE-oneko-swift.txt)).*
- **Idle Notch 3-Bar Living Pulse + Ultra-Low RAM (`8.4 MB` Working Set!)** — matched the desktop idle notch to our web hero with a subtle 3-bar living pulse beside `Pip` (accent glow on MCP/timer activity), periodic `45s` `TIMER_REST` working-set trimming, `1400ms` calm `PIP_INTERVAL_MS`, and zero-heap stack polygon arrays in `draw_pip()`. Live measured idle Working Set dropped from **`37.33 MB` → `8.4 MB` (`-77.5%`)**!
- **Complete 18-Card Web Showcase** — expanded [FiNotch Web](https://itzluthfi.github.io/FiNotch/) `#features` gallery with **Full 13-Tab Settings**, **Oneko Pet Pack**, **Green AI + MCP Badges**, **Independent Taskbar Colors**, and **60-city Kemenag RI prayer times**.

## Earlier Highlights (v1.4.5)

- **Live Green Active Connection Badges (AI + MCP Simultaneously)** — **Settings → AI** and the **`Tanya FiNotch`** header now show clear color-coded pills (`●` green = active, amber = key missing, gray = off). Both your **LLM provider** (e.g. `Gemini`, `9Router`, `Ollama`) and **Local MCP Server (`:47321`)** run independently and can both show active green together.
- **Gemini Array Error Parsing & Cleaner Diagnostics** — `extract_reply()` now parses Google Gemini's `[{"error":{"message":"..."}}]` array responses cleanly instead of saying `Empty reply`, and `Test connection` checks for missing keys upfront without double punctuation.
- **Web Night → Dawn Pip Story Bridge** — replaced the abrupt `"↻ Scroll to restart"` banner with a quiet sleeping-to-awake glass-cat bridge & exact `0.0 px` pixel-aligned hero wraparound on [FiNotch Web](https://itzluthfi.github.io/FiNotch/).

## Earlier Highlights (v1.4.4)

- **Independent Taskbar Background (`[taskbar] bg`)** — give the bottom dock its own colour/transparency inside **Settings → Taskbar → Background** (`Same as island`, `Clear glass`, `Dark glass`, `Light glass`, `Solid black`, `Ocean`, `Plum`, or any `#RRGGBB[AA]` hex in `config.toml`) without changing the top island.
- **Dedicated `Cursor Cat` Settings Tab** — manage **Cat companion** (`Smart` / `In notch` / `Floating Cat` / `Off`), **Floating cat mode** (`Follow cursor` / `Roam` / `Stay` / `Sleep`), and **5 built-in coats** (`Glass` / `Black` / `White` / `Orange` / `Tuxedo`) from one sidebar page, all persisted in `config.toml`.
- **Clearer `Test connection` Button & Live Diagnostics** — renamed `Test` → **`Test connection`** (`Tes koneksi`) inside **Settings → AI**, now displaying live round-trip latency (`ms`) or the exact error message returned by your AI provider.

## Earlier Highlights (v1.4.3)

- **Rock-Solid Composition Glass Dock (Fixes Win11 26H2 Invisible Dock & Black Ghost Box)** — replaced flaky `SetWindowCompositionAttribute(ACCENT_ENABLE_ACRYLICBLURBEHIND)` toggling on `WS_EX_NOREDIRECTIONBITMAP` dock windows with native `Windows.UI.Composition` translucent frosted glass (`alpha 0xAE–0xD8`), so the rounded dock body and shoulders stay crisp over both bright white pages and dark wallpapers with zero black rectangles and zero dropped backdrops.

## Earlier Highlights (v1.4.2)

- **Living Glass-Cat `Pip` (Cat Ears, Whiskers, Gaze Tracking & Micro-Expressions)** — clarified `Pip` as FiNotch's sleek smoked-glass **cat** mascot (`inner-ear tint`, subtle whiskers on medium/large sizes, `w` cat smile). Now truly alive on the idle top notch with **real-time cursor gaze (`LookLeft` / `LookRight`)**, **Blink**, **Wink (`^ •`)**, **Happy (`^ ^`)**, **Thinking**, **Alert**, and **Sleepy (`- -`)**.
- **Customizable Idle Bar Templates (`idle_template`)** — pick presets inside **Settings → Appearance → Idle bar format** (`Clock`, `Clock · CPU · RAM`, `CPU · RAM`, `Clock · Prayer`, `Clock · Battery`, `Time only`) **or** set any freeform string in `config.toml` (`[island] idle_template = "{time} · CPU {cpu} · RAM {ram_gb} · {bat}"`). Tokens: `{time}`, `{date}`, `{cpu}`, `{ram}`, `{ram_gb}`, `{bat}`, `{prayer}`, `{timer}`.
- **Upgraded Floating Cat Cursor Pet (Pure Rust, Zero WebView2)** — inspired conceptually by desktop cat pets (`peraja/CatCursorPet` & MIT `crafter-station/petdex`), right-click **`Floating Cat`** to switch behavior (**`Follow cursor`**, **`Roam`**, **`Stay`**, **`Sleep`**) and **5 cat coats** (**Glass**, **Black**, **White**, **Orange / Oren**, **Tuxedo**), while preserving custom `data\pets\active.png` (`8×9`) sprite sheets.

## Earlier Highlights (v1.4.1)

- **Shared Glass-Cat `Pip` Companion (`src/ui/pip.rs`)** — one consistent cat-eared smoked-glass mascot matching `res/finotch.ico` and the web landing page, used across the **idle top notch**, **Settings sidebar badge**, and **`Ask FiNotch` (`Tanya`)**.
- **Always-Visible Idle Notch `Pip` + Rich Expressions** — widened default `IDLE_WIDTH` (`148 → 176` DIP) so `Pip` stays visible alongside `HH:MM DD/MM/YYYY`, with **Blink**, **Happy `^ ^`**, **Thinking** (scanning accent eyes), **Alert**, and **Sleepy `- -`** moods.
- **Taskbar Ghost Black Box Fix** — disabled OS `ACCENT_ENABLE_ACRYLICBLURBEHIND` before removing `SetWindowRgn` clip and immediately on `put_away()` / `Place::Tucked` / `Place::Gone`, plus restored `clip(Some(dock))` in `jump_to()`. Zero lingering dark rectangles during hide/swell transitions.
- **`Ask FiNotch` (`Tanya`) Companion & 1-Click `Setup AI`** — live expressive `Pip` in welcome & chat input views, quick provider/status pill (`Gemini · Atur kunci` / `9Router · MCP`) opening **Settings → AI** directly, automatic OpenAI-compatible base URL normalization (`http://host:port` → `/v1/chat/completions`), and a **`Copy MCP`** JSON button inside Settings.

## Earlier Highlights (v1.4.0)

- **Hybrid Floating `Pip` Companion (`+9.7 KB` EXE · `0 MB` Extra Idle RAM!)** — added [`src/pet/mod.rs`](src/pet/mod.rs) with a **lazy-loaded** borderless layered companion window (only allocated when **Settings → Appearance → Pip companion → `Floating Pet`** is enabled; default stays `Smart` with **0 windows, 0 timers, and 0 extra RAM**).
- **9-State Codex / `petdex.dev` Engine (MIT)** — adapted from [`crafter-station/petdex`](https://github.com/crafter-station/petdex) (`Idle`, `RunningRight`, `RunningLeft`, `Waving`, `Jumping`, `Failed`, `Waiting`, `Running`, `Review`), wired directly to FiNotch's **Local MCP Server** (`notch_progress`, `notch_notify`, `timer_start`).
- **Built-In `0 KB` `Pip` Vector + Custom `data\pets\active.png` Skins** — zero copyrighted sprites bundled; drop any editable **`8×9` `petdex.dev` PNG spritesheet** into `data\pets\active.png` to swap characters live **without rebuilding**.
- **Drag Anywhere + Right-Click Menu** — left-drag Pip anywhere inside the work area; right-click for **Return Pip to notch**, **Open pets folder (`data\pets`)**, or **Hide Pip**; double-click to show FiNotch.

## Earlier Highlights (v1.3.0)

- **Quick Translate in `Ask FiNotch`** — type `tr:en selamat pagi`, `tr:id good morning`, or `tr:ja terima kasih` (supports `id`, `en`, `ja`, `ko`, `zh`, `ar`, `es`, `fr`, `de`) using your configured BYOK AI provider.
- **One-Click AI `Test` Button** — verify `Ollama`, `Gemini`, `OpenRouter`, `Groq`, `OpenAI`, or `9Router` endpoints directly inside **Settings → AI → AI provider & key**.
- **60 Offline Indonesian Prayer Cities (All 38 Provinces)** — expanded offline Kemenag RI database from 38 → 60 cities/regencies spanning `WIB / WITA / WIT` (Aceh to Merauke & Wamena).
- **Hardened WhatsApp Web / PWA Tab Matching** — rejects unrelated `docs`/`blog`/`help`/`support`/`download` browser tabs while keeping `(171) WhatsApp - Personal - Microsoft Edge` and `WhatsApp Web` mapped accurately to the pinned WhatsApp button.
- **Clean Internal Rebrand** — renamed `res/pixelperch.ico` → `res/finotch.ico` and updated `res/app.rc`.

## Earlier Highlights (v1.2.1)

- **Real Behind-Window Acrylic Blur for Glass Dock** — added Win10/Win11 `SetWindowCompositionAttribute` (`ACCENT_ENABLE_ACRYLICBLURBEHIND`) + rounded `CreateRoundRectRgn` clipping and tuned default frosted glass alpha (`0x57`), so live open windows (`Chrome`, `Edge`, `WhatsApp Web`) visibly blur cleanly through the Dock on **Windows 11 Build 26300 (26H2)**.
- **WhatsApp Web (Edge/Chrome Tab) Active Dot Fix** — added browser PWA display-name title fallback (`"(171) WhatsApp - Personal - Microsoft Edge"` → lights up the pinned **WhatsApp** icon cleanly while keeping `"New Tab - Microsoft Edge"` on **Edge**).
- **macOS-Style Dock Launch Bounce** — clicking a closed pinned icon bounces it smoothly with damped spring physics until its window opens (zero idle CPU when settled).
- **Full Glass-Eared `Pip` v2 + 4 Expressive Modes (`Smart / In notch / Off`)** — upgraded idle Pip from eyes-only to the full frosted glass-eared silhouette with blinking, happy `^ ^` smiles, and pulsing working eyes wired to **Local MCP** (`notch_progress` / `notch_notify` / `timer_start`), plus a new **Settings → Appearance → Pip companion** selector synced across all **14 locales**.
- **Timer-ID Collision Fix** — moved `TIMER_PIP` (`17→20`) and `TIMER_PIP_OPEN` (`18→21`) away from `TIMER_GPU` (`17`) and `TIMER_LYRIC` (`18`).

## Earlier Highlights (v1.2.0)

- **Living `FiNotch Pip` on Desktop Idle Notch** — when the notch is resting, our vector companion Pip gently blinks beside the clock (`4.2s` interval, `150ms` blink) with zero CPU overhead when expanded or hidden.
- **Single Clear Settings Gear Icon** — eliminated the duplicate gear icon on the top notch bar: top-left gear (`\u{E713}`) opens full resizable `FiNotchSettings`, while the **Quick Controls** tab now uses a distinct sliders icon (`\u{E9E9}`).
- **Idle Working Set RAM Trim (`-74%` Task Manager Footprint)** — calls `SetProcessWorkingSetSize` inside `TIMER_REST` (15s after resting & releasing Direct2D surfaces), dropping live idle **Working Set from `81.4 MB` → `20.2–21.1 MB`** while keeping wake-up instant and smooth.
- **38 Offline Indonesian Prayer Cities (`WIB / WITA / WIT`)** — expanded offline Kemenag RI database from 8 to 38 major cities/regencies across Sumatra, Jawa, Bali, Nusa Tenggara, Kalimantan, Sulawesi, Maluku & Papua, with flexible substring lookup (e.g. `"Solo"` → `"Surakarta"`).
- **Clean Unified Trailer v3 Audio** — rebuilt all 9 scenes on untouched `gemini-3.8-flash-tts` `Sulafat` recordings with generous trailing silence tails (zero clipped endings, zero voice shift).

## Earlier Highlights (v1.1.0)

- **Transparent Glass White Default Theme** — clean frosted monochrome glass (`rgba(22, 24, 28, 0.43)`) with crisp white accent (`#F5F7FA`) and 1 px frosted **Edge Highlight** *(classic `cyan` remains available in Settings → Appearance)*.
- **Ask FiNotch (`[Apps | Ask]`)** — inline chat & zero-key local commands inside the AI tab (`timer 10 menit`, `pomodoro`, `volume 40%`, `tugas ...`, `catat ...`, `sholat`, `pengaturan`, `screenshot`, `buka ...`).
- **BYOK AI Provider & DPAPI Key UI** — configure **`Ollama`**, **`Gemini`**, **`OpenRouter`**, **`Groq`**, **`OpenAI`**, or **`9Router / Custom`** right inside **Settings → AI** using clipboard **Paste key / Paste URL / Paste model**. Keys are encrypted with **Windows DPAPI** in `ai_key.json` (never plaintext in `config.toml`).
- **Search Drive Filter (`[All | C: | D: | E:]`) + Indonesian Keywords** — scope file search to a specific drive (`SCOPE='file:X:/'`) and search Windows settings in Bahasa Indonesia (`mode gelap`, `resolusi`, `wallpaper`, `hapus aplikasi`, `hemat baterai`, etc.).
- **One-Click Full Settings from the Notch** — new gear button in the top-left gutter of the expanded notch opens the full resizable/maximizable `FiNotchSettings` window directly.
- **Live Dock Styling** — `style_preset`, `border`, and `show_dividers` now render live on the Glass Dock.
- **Trailer v3 Keynote Pipeline** — added [`scripts/render_trailer_v3.py`](scripts/render_trailer_v3.py) (Playwright + CSS 3D + DoF + spring physics + tactile foley) and [`scripts/build_female_tts_video.py`](scripts/build_female_tts_video.py) (Gemini 3.8 Flash TTS `Sulafat`).

---

## Video Showcase & Live Preview

| Preview | What You See |
|---|---|
| **Search Drive Filter & TaskMgr+NPU**<br><img src="docs/pictures/preview-v3-search.png" width="380" alt="Search Drive Filter and Task Manager NPU"> | Depth-of-field showcase of **Task Manager (+NPU)**, offline `Windows.Media.Ocr`, local converter, and quick Search **`[All \| C: \| D: \| E:]`** filter without Bing/WebView2. |
| **Ask FiNotch + 9Router / Gemini + MCP**<br><img src="docs/pictures/preview-v3-ask.png" width="380" alt="Ask FiNotch AI Chat and MCP Bridge"> | Inline **`Ask FiNotch`** panel running local commands (`timer 10 menit`), BYOK providers (**Ollama / Gemini / OpenRouter / Groq / OpenAI / 9Router** with DPAPI keys), and **`127.0.0.1:47321/mcp`**. |
| **Native Full-Size Settings (Glass White)**<br><img src="docs/pictures/preview-v3-settings.png" width="380" alt="FiNotch Glass White Settings"> | 1-click from the top-left notch gear — resizable Mica/Acrylic Settings for **Ask FiNotch**, **DPAPI API key**, **Transparent Glass theme**, **15 languages**, and **Local MCP Server**. |
| **Real Footprint: 10× Lighter**<br><img src="docs/pictures/preview-v3-proof.png" width="380" alt="FiNotch vs Electron footprint"> | Pure Rust + Direct2D + Windows Composition (**`3.49 MB` binary · `~13.9–25.1 MB` Private RAM idle**) vs typical Electron utilities (`~320 MB RAM · 140+ MB`). |

- **[Full 72s Launch Film — `finotch-showcase-v3.mp4` (`17.12 MB`, 1080p)](docs/pictures/finotch-showcase-v3.mp4)**
- **[Trailer v3 Source Script (`render_trailer_v3.py`)](scripts/render_trailer_v3.py)** · **[VO Generator (`gen_vo_v3.py`)](scripts/gen_vo_v3.py)**
- **[Interactive Web Landing Page (`web/`)](https://itzluthfi.github.io/FiNotch/)** *(auto-deployed via GitHub Pages; also Vercel-ready)*

---

## Performance & Footprint

Measured directly on **Windows 11 x64** (`finotch.exe` release build with LTO + strip, zero Electron / zero WebView2):

| Metric | Measured Value |
|---|---|
| **Release Binary (`finotch.exe`)** | **3.53 MB** *(includes 15 languages, 60 ID prayer cities, Pip v2 + lazy Floating Pet engine, Acrylic Dock blur, Quick Translate & QRIS)* |
| **Working Set (idle / active redraw)** | **~0.5–34.9 MB** *(trims to `~0.5 MB` after 15s idle via `SetProcessWorkingSetSize`; ~35 MB during live redraw; watchdog `~11.7 MB`)* |
| **Private Memory (idle / active, Pet off)** | **25.5 – 34.8 MB** *(watchdog `2.1 MB`; **0 MB** overhead while Floating Pet is off)* |
| **File Search (`SystemIndex` COM, warm)** | **164 ms for 40 files across all indexed drives** *(vs 450–995 ms recursive PowerShell scan on 2 folders; zero Bing/WebView2)* |
| **Unit & Integration Tests** | **1,217 passed · 0 failed** *(including 14/14 locales, `pet` 9-state & vector BGRA tests, Quick Translate & PWA matching)* |
| **Account / Telemetry / Ads** | **None (0 network calls unless you enable weather, lyrics, calendar, or BYOK AI)** |

---

## Features

Built on a clean, modular **Rust + Direct2D + Windows.UI.Composition** engine (forked & heavily upgraded from PixelPerch under MIT):

| | |
|---|---|
| **Music & Synced Lyrics**<br>Media controls, seek bar, per-player switcher, and LRCLIB synced lyrics directly on the closed pill.<br><img src="docs/pictures/music.png" width="380" alt="Music"> | **Widgets · Focus Timer · Prayer · Water**<br>Weather, drives, **Countdown / Pomodoro (25-5-15) / Stopwatch**, offline **Kemenag RI prayer times**, and daily **Water Intake (+250 ml)**.<br><img src="docs/pictures/widgets.png" width="380" alt="Widgets"> |
| **Tools · Offline OCR · Color Picker**<br>Area/window screenshot, file converter (PDF/Audio/Video/Office), **offline `Windows.Media.Ocr`**, and **HEX / RGB / HSL eyedropper**.<br><img src="docs/pictures/tools.png" width="380" alt="Tools"> | **AI Hub · Ask FiNotch · Local MCP**<br>Quick launcher, inline **`[Apps \| Ask]`** chat + local commands, **DPAPI-sealed BYOK client** (Ollama, Gemini, OpenRouter, Groq, OpenAI, 9Router), and opt-in **127.0.0.1 MCP bridge**.<br><img src="docs/pictures/ai.png" width="380" alt="AI"> |
| **Search, Drive Filter & Quick Calc**<br>Instant apps, Windows tools, files filtered by drive (`[All \| C: \| D: \| E:]`), Indonesian settings keywords, and quick math.<br><img src="docs/pictures/search.png" width="380" alt="Search"> | **Calendar & Natural Reminders**<br>Read-only Google Calendar / Outlook / Todoist `.ics` sync (no OAuth needed) + natural reminders (`call mum 6pm`).<br><img src="docs/pictures/calendar.png" width="380" alt="Calendar"> |
| **File Shelf & Unlimited Clipboard**<br>Drag-and-drop staging shelf (Copy/Move) + DPAPI-encrypted password-manager-aware clipboard history.<br><img src="docs/pictures/shelf.png" width="380" alt="File shelf"> | **Task Manager (+ NPU) & Screen Time**<br>Live CPU / RAM / GPU / NPU charts, End Task, and strictly local 14-day app usage tracking.<br><img src="docs/pictures/taskmgr.png" width="380" alt="Task Manager"> |
| **Quick Controls & Notifications**<br>Wi-Fi, Bluetooth, Night Light, per-app volume mixer, display projection, and mirrored Windows notifications.<br><img src="docs/pictures/controls.png" width="380" alt="Quick Controls"> | **Glass Dock (Taskbar Replacement)**<br>Multi-monitor dock with hover zoom, unread badges, jump lists, live **WM_SETICON** icons, Edge/Chrome PWA matching, border & divider toggles, and style presets.<br><img src="docs/pictures/dock.png" width="380" alt="Glass dock"> |

### Plus
- **15 Languages** — includes **Bahasa Indonesia (`id`)**, English, Deutsch, Español, Français, हिन्दी, 日本語, 한국어, Português (Brasil), Русский, Türkçe, Tiếng Việt, 简体中文, 繁體中文, and עברית (RTL).
- **File Preview (Quick Look)** — select any file in Explorer or Desktop and press `Space`.
- **In-App Support Modal** — renders embedded QRIS directly in memory without opening external viewers.
- **No Conflict With PixelPerch** — isolated mutex (`Local\FiNotch.Personal.SingleInstance`) and window classes (`FiNotchOverlay`, `FiNotchBar`, `FiNotchSettings`).

---

## Optional: Full Windows "Glass Rice" Stack

FiNotch pairs cleanly with lightweight tools to match the frosted glass aesthetic across the rest of Windows:

```powershell
# Uniform Mica/Acrylic transparency in File Explorer, Notepad, CMD
winget install --id MicaForEveryone.MicaForEveryone

# Optional (requires UAC): clean Start Menu, Explorer styler, smoother window animations
winget install --id RamenSoftware.Windhawk
```

*(Quick launch tip: register a Start Menu shortcut pointing to `finotch.exe` — or `App Paths\finotch.exe` — to launch from Windows Search or `Win+R → finotch`.)*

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
| `Alt + Space` | Search (apps, files by drive, calc, settings) |
| `Ctrl + Print Screen` | Area / window screenshot |
| `Space` *(in Explorer / Desktop)* | Quick Look file preview |
| `Win + 1` – `Win + 9` | Focus pinned dock apps |

---

## FiNotch vs Alternatives

| Feature | FiNotch | PixelPerch | Poni | Aya Notch | Nusa |
|---|:---:|:---:|:---:|:---:|:---:|
| **Open-Source (MIT)** | ✅ | ✅ | ❌ | ❌ | ❌ |
| **Native Rust (~3.5 MB, no WebView)** | ✅ | ✅ | ❌ | ✅ | ✅ |
| **Glass Dock (Free)** | ✅ | ✅ | ✅ | Pro | ❌ |
| **Ask FiNotch + 9Router / BYOK (DPAPI)** | ✅ | ❌ | ❌ | Pro | Pro |
| **Offline OCR & HEX Picker** | ✅ | ❌ | ❌ | Pro (HEX) | ✅ (OCR) |
| **Pomodoro / Stopwatch / Water / Prayer** | ✅ | Timer only | Partial | ✅ | ✅ |
| **Local MCP Server** | ✅ | ❌ | ❌ | ❌ | ❌ |
| **Bahasa Indonesia** | ✅ | ❌ | ✅ | ✅ | ✅ |
| **File Convert / TaskMgr (+NPU)** | ✅ | ✅ | Partial | Pro | ❌ |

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

[MIT](LICENSE) · Based on the open-source MIT foundation of [PixelPerch](https://github.com/Rover1218/PixelPerch), with Floating Pet state model inspired by MIT-licensed [petdex](https://github.com/crafter-station/petdex).
