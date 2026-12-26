"""FiNotch v2 Launch Trailer — 40s 1080p@30fps Cinema Film with:
- Real animated demo footage (all 315 frames from docs/pictures/film.webp)
- Real Direct2D screenshots (music, widgets, tools, ai, taskmgr, shelf, dock, desktop)
- Authentic FiNotch Settings window showcase (matching real FiNotchSettings layout)
- Live animated MCP Server JSON-RPC -> Dynamic Island notification pill
- Kinetic word-by-word blur-to-sharp editorial typography + drifting B-roll bokeh
- Muxed 48kHz stereo ambient soundtrack + synced glass whoosh / click / chime SFX
"""

import subprocess
from pathlib import Path

from playwright.sync_api import sync_playwright

ROOT = Path(r"E:\FiNotch")
PICS = ROOT / "docs" / "pictures"
BRAND = ROOT / "docs" / "brand"
FILM_DIR = ROOT / "scripts" / "_film_frames"
SOUNDTRACK = ROOT / "scripts" / "_soundtrack.wav"
OUT_MP4 = ROOT / "dist" / "finotch-showcase-v2.mp4"

W, H = 1920, 1080
FPS = 30
DURATION = 40.0
FRAMES = int(FPS * DURATION)


def build_html() -> str:
    uri = lambda p: p.resolve().as_uri()
    film_base = FILM_DIR.resolve().as_uri()
    return f"""<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="UTF-8" />
<style>
  * {{ box-sizing: border-box; margin: 0; padding: 0; }}
  html, body {{
    width: 1280px; height: 720px; overflow: hidden;
    background: #07080c;
    font-family: "Segoe UI Variable Display", "Segoe UI Variable Text", "Segoe UI", system-ui, sans-serif;
    color: #f4f6fa;
    -webkit-font-smoothing: antialiased;
  }}

  /* Atmospheric drifting B-roll background */
  .bg-orb {{
    position: fixed; border-radius: 50%; filter: blur(95px); pointer-events: none;
    will-change: transform;
  }}
  .orb1 {{ width: 520px; height: 520px; background: rgba(168, 104, 178, 0.28); left: -80px; top: -100px; }}
  .orb2 {{ width: 560px; height: 560px; background: rgba(43, 228, 234, 0.20); right: -100px; bottom: -120px; }}
  .orb3 {{ width: 380px; height: 380px; background: rgba(255, 168, 118, 0.16); left: 42%; top: 58%; }}
  .grid-bg {{
    position: fixed; inset: -40px; pointer-events: none; opacity: 0.08;
    background-image:
      linear-gradient(rgba(255,255,255,0.22) 1px, transparent 1px),
      linear-gradient(90deg, rgba(255,255,255,0.22) 1px, transparent 1px);
    background-size: 64px 64px;
    mask-image: radial-gradient(ellipse at center, #000 18%, transparent 72%);
  }}
  .vignette {{
    position: fixed; inset: 0; pointer-events: none;
    background: radial-gradient(ellipse at center, transparent 40%, rgba(3,4,7,0.78) 100%);
  }}
  .letterbox-top, .letterbox-bot {{
    position: fixed; left: 0; right: 0; height: 2px; z-index: 90;
    background: linear-gradient(90deg, transparent, rgba(43,228,234,0.35), transparent);
    opacity: 0.55;
  }}
  .letterbox-top {{ top: 0; }}
  .letterbox-bot {{ bottom: 0; }}

  /* Scene wrapper */
  .scene {{
    position: fixed; inset: 0;
    display: flex; align-items: center; justify-content: center;
    perspective: 1700px;
    opacity: 0; pointer-events: none;
  }}

  /* Kinetic word-by-word typography */
  .k-block {{
    position: fixed; left: 0; right: 0; z-index: 60;
    text-align: center; pointer-events: none;
  }}
  .k-block.bottom {{ bottom: 32px; }}
  .k-block.top {{ top: 34px; }}
  .k-eyebrow {{
    font-size: 11px; letter-spacing: 0.24em; text-transform: uppercase;
    color: #2be4ea; font-weight: 700; margin-bottom: 6px;
  }}
  .k-line {{
    font-size: 32px; font-weight: 700; letter-spacing: -0.03em; line-height: 1.12;
    color: #f6f8fc;
    text-shadow: 0 8px 28px rgba(0,0,0,0.65);
  }}
  .k-word {{
    display: inline-block; margin: 0 0.16em;
    transition: none;
    will-change: transform, opacity, filter;
  }}
  .k-word.accent {{ color: #2be4ea; }}
  .k-word.serif {{ font-family: Georgia, "Times New Roman", serif; font-style: italic; font-weight: 400; color: rgba(246,248,252,0.88); }}
  .k-sub {{
    font-size: 13.5px; color: rgba(244,246,250,0.68); margin-top: 6px;
    letter-spacing: -0.005em;
  }}

  /* Real glass frame */
  .frame {{
    position: relative;
    border-radius: 26px;
    overflow: hidden;
    background: rgba(18, 20, 26, 0.72);
    box-shadow:
      0 40px 100px rgba(0, 0, 0, 0.72),
      0 0 0 1px rgba(255, 255, 255, 0.16),
      inset 0 1px 0 rgba(255, 255, 255, 0.25);
    transform-style: preserve-3d;
  }}
  .frame img {{ display: block; width: 100%; height: auto; }}
  .frame::after {{
    content: ""; position: absolute; inset: 0; pointer-events: none;
    background: linear-gradient(125deg, rgba(255,255,255,0.11) 0%, transparent 32%, transparent 72%, rgba(255,255,255,0.04) 100%);
  }}

  /* Intro & Outro lockup */
  .brand-lock {{
    display: flex; flex-direction: column; align-items: center; gap: 18px; text-align: center;
  }}
  .brand-icon {{
    width: 110px; height: 110px; border-radius: 26px;
    box-shadow: 0 28px 80px rgba(0,0,0,0.68), 0 0 0 1px rgba(255,255,255,0.15);
  }}
  .brand-word {{
    font-size: 74px; letter-spacing: -0.045em; line-height: 1;
  }}
  .brand-word .fi {{ font-weight: 300; color: rgba(244,246,250,0.82); }}
  .brand-word .no {{ font-weight: 700; }}
  .brand-word .dot {{
    display: inline-block; width: 11px; height: 11px; border-radius: 50%;
    background: #2be4ea; margin-left: 6px;
    box-shadow: 0 0 22px rgba(43,228,234,0.85);
  }}
  .spec-row {{ display: flex; gap: 10px; margin-top: 4px; }}
  .spec-row span {{
    padding: 6px 14px; border-radius: 999px; font-size: 12.5px; font-weight: 600;
    background: rgba(255,255,255,0.06); border: 1px solid rgba(255,255,255,0.13);
    color: rgba(244,246,250,0.9);
  }}

  /* Dual panel (Music + Widgets) */
  .dual {{
    display: flex; align-items: center; justify-content: center; gap: 24px;
    transform-style: preserve-3d;
    margin-bottom: 58px;
  }}
  .dual .frame {{ width: 540px; border-radius: 22px; }}

  /* Fanned 3D trio (Tools / TaskMgr / Shelf) */
  .fan {{
    position: relative; width: 1100px; height: 390px;
    display: flex; align-items: center; justify-content: center;
    transform-style: preserve-3d;
    margin-bottom: 62px;
  }}
  .fan .frame {{ position: absolute; width: 650px; border-radius: 24px; }}

  /* MCP Live Bridge scene */
  .mcp-stage {{
    display: grid; grid-template-columns: 1.05fr 0.95fr; gap: 26px;
    align-items: center; width: 1020px; margin-bottom: 64px;
  }}
  .term-card {{
    border-radius: 22px; overflow: hidden;
    background: rgba(14, 16, 22, 0.92);
    border: 1px solid rgba(255,255,255,0.15);
    box-shadow: 0 36px 90px rgba(0,0,0,0.7);
  }}
  .term-bar {{
    padding: 10px 14px; display: flex; align-items: center; gap: 7px;
    border-bottom: 1px solid rgba(255,255,255,0.08);
    font-size: 11.5px; color: rgba(244,246,250,0.58);
  }}
  .term-bar i {{ width: 9px; height: 9px; border-radius: 50%; background: rgba(255,255,255,0.2); }}
  .term-body {{
    padding: 18px 20px; font-family: "Cascadia Mono", Consolas, monospace;
    font-size: 12.5px; line-height: 1.6; color: #dbe6f3; white-space: pre;
    min-height: 196px;
  }}
  .mcp-toast {{
    margin-top: 14px;
    padding: 12px 16px; border-radius: 16px;
    background: rgba(26, 29, 36, 0.94);
    border: 1px solid rgba(43, 228, 234, 0.45);
    box-shadow: 0 18px 46px rgba(0,0,0,0.55);
    display: flex; align-items: center; gap: 12px;
  }}
  .mcp-dot {{
    width: 10px; height: 10px; border-radius: 50%; background: #2be4ea;
    box-shadow: 0 0 14px rgba(43,228,234,0.85);
  }}
  .mcp-prog {{
    height: 4px; border-radius: 99px; background: rgba(255,255,255,0.14);
    margin-top: 6px; overflow: hidden; width: 100%;
  }}
  .mcp-prog i {{ display: block; height: 100%; background: #2be4ea; width: 0%; }}

  /* Settings showcase + Dock */
  .settings-dock {{
    display: flex; flex-direction: column; align-items: center; gap: 18px;
    margin-bottom: 92px;
  }}
  .settings-mock {{
    width: 820px; height: 344px; border-radius: 20px; overflow: hidden;
    display: grid; grid-template-columns: 206px 1fr;
    background: rgba(24, 26, 32, 0.90);
    border: 1px solid rgba(255,255,255,0.16);
    box-shadow: 0 38px 96px rgba(0,0,0,0.72);
  }}
  .set-side {{
    padding: 16px 12px; background: rgba(16, 18, 22, 0.72);
    border-right: 1px solid rgba(255,255,255,0.08);
    display: flex; flex-direction: column; gap: 4px;
  }}
  .set-brand {{
    display: flex; align-items: center; gap: 9px; padding: 4px 6px 14px;
  }}
  .set-brand img {{ width: 26px; height: 26px; border-radius: 7px; }}
  .set-brand strong {{ font-size: 13.5px; display: block; line-height: 1.1; }}
  .set-brand small {{ font-size: 10.5px; color: rgba(244,246,250,0.56); }}
  .set-nav {{
    padding: 7px 10px; border-radius: 8px; font-size: 12px; color: rgba(244,246,250,0.72);
    display: flex; align-items: center; gap: 8px;
  }}
  .set-nav.on {{
    background: rgba(255,255,255,0.09); color: #fff; font-weight: 600;
    box-shadow: inset 3px 0 0 #2be4ea;
  }}
  .set-main {{ padding: 20px 26px; display: flex; flex-direction: column; gap: 10px; }}
  .set-main h3 {{ font-size: 20px; font-weight: 650; }}
  .set-card {{
    background: rgba(255,255,255,0.055); border: 1px solid rgba(255,255,255,0.08);
    border-radius: 12px; padding: 11px 14px;
    display: flex; justify-content: space-between; align-items: center;
    font-size: 12.5px;
  }}
  .set-card small {{ display: block; font-size: 10.5px; color: rgba(244,246,250,0.54); }}
  .tog {{
    width: 34px; height: 18px; border-radius: 99px; background: rgba(255,255,255,0.18);
    position: relative;
  }}
  .tog.on {{ background: #2be4ea; }}
  .tog::after {{
    content: ""; position: absolute; top: 3px; left: 3px; width: 12px; height: 12px;
    border-radius: 50%; background: #fff;
  }}
  .tog.on::after {{ left: 19px; background: #0b0e12; }}
  .preset-pills {{ display: flex; gap: 5px; }}
  .preset-pills span {{
    font-size: 10.5px; padding: 3px 8px; border-radius: 99px;
    background: rgba(255,255,255,0.08); color: rgba(244,246,250,0.72);
  }}
  .preset-pills span.on {{ background: #2be4ea; color: #0c0f14; font-weight: 700; }}

  /* Progress hairline */
  .progress-bar {{
    position: fixed; left: 0; bottom: 0; height: 3px; width: 0%; z-index: 95;
    background: linear-gradient(90deg, #2be4ea, #c98bdb);
  }}
  .watermark {{
    position: fixed; top: 22px; right: 28px; z-index: 80;
    display: flex; align-items: center; gap: 7px;
    font-size: 12px; font-weight: 600; color: rgba(244,246,250,0.52);
  }}
  .watermark i {{ width: 6px; height: 6px; border-radius: 50%; background: #2be4ea; }}
</style>
</head>
<body>
  <div class="bg-orb orb1" id="orb1"></div>
  <div class="bg-orb orb2" id="orb2"></div>
  <div class="bg-orb orb3" id="orb3"></div>
  <div class="grid-bg"></div>
  <div class="vignette"></div>
  <div class="letterbox-top"></div>
  <div class="letterbox-bot"></div>
  <div class="watermark"><i></i><span>FiNotch v1.4.0 · @itzluthfi</span></div>
  <div class="progress-bar" id="pbar"></div>

  <!-- S0: 0.0 -> 4.0s INTRO -->
  <div class="scene" id="s0">
    <div class="brand-lock">
      <img class="brand-icon" src="{uri(BRAND / 'finotch-icon.png')}" alt="FiNotch" />
      <div class="brand-word"><span class="fi">Fi</span><span class="no">Notch</span><span class="dot"></span></div>
      <div style="font-size:19px;color:rgba(244,246,250,0.72);letter-spacing:-0.01em;">Dynamic Island &amp; Glass Dock for Windows 10 &amp; 11</div>
      <div class="spec-row">
        <span>3.46 MB Rust</span><span>~23.8 MB RAM</span><span>Zero WebView</span><span>Free &amp; MIT</span>
      </div>
    </div>
  </div>

  <!-- S1: 3.8 -> 15.6s REAL ANIMATED DEMO (film.webp 315 frames) -->
  <div class="scene" id="s1">
    <div class="frame" id="filmFrame" style="width: 900px; margin-bottom: 66px;">
      <img id="filmImg" src="{film_base}/0000.jpg" alt="Real animated FiNotch demo" />
    </div>
  </div>

  <!-- S2: 15.2 -> 20.6s DUAL PANEL: MUSIC + WIDGETS -->
  <div class="scene" id="s2">
    <div class="dual">
      <div class="frame" id="dMusic"><img src="{uri(PICS / 'music.png')}" alt="Music" /></div>
      <div class="frame" id="dWidgets"><img src="{uri(PICS / 'widgets.png')}" alt="Widgets" /></div>
    </div>
  </div>

  <!-- S3: 20.2 -> 26.6s FANNED 3D UNIQUE TOOLS (OCR / TaskMgr+NPU / File Shelf) -->
  <div class="scene" id="s3">
    <div class="fan">
      <div class="frame" id="fanL"><img src="{uri(PICS / 'tools.png')}" alt="Tools" /></div>
      <div class="frame" id="fanC"><img src="{uri(PICS / 'taskmgr.png')}" alt="Task Manager" /></div>
      <div class="frame" id="fanR"><img src="{uri(PICS / 'shelf.png')}" alt="File Shelf" /></div>
    </div>
  </div>

  <!-- S4: 26.2 -> 31.6s UNIQUE: LOCAL MCP SERVER + AI HUB -->
  <div class="scene" id="s4">
    <div class="mcp-stage">
      <div>
        <div class="term-card">
          <div class="term-bar"><i></i><i></i><i></i><span>127.0.0.1:47321/mcp · JSON-RPC 2.0</span></div>
          <div class="term-body" id="mcpTerm"></div>
        </div>
        <div class="mcp-toast" id="mcpToast">
          <span class="mcp-dot"></span>
          <div style="flex:1;">
            <div style="font-size:12.5px;font-weight:650;" id="mcpToastTitle">FiNotch · Live MCP Activity</div>
            <div style="font-size:11px;color:rgba(244,246,250,0.68);" id="mcpToastSub">Waiting for agent…</div>
            <div class="mcp-prog"><i id="mcpProgFill"></i></div>
          </div>
        </div>
      </div>
      <div class="frame" id="mcpAi"><img src="{uri(PICS / 'ai.png')}" alt="AI Hub" /></div>
    </div>
  </div>

  <!-- S5: 31.2 -> 35.8s NATIVE SETTINGS + GLASS DOCK (NO OVERLAP!) -->
  <div class="scene" id="s5">
    <div class="settings-dock">
      <div class="settings-mock" id="setMock">
        <div class="set-side">
          <div class="set-brand">
            <img src="{uri(BRAND / 'finotch-icon.png')}" alt="FiNotch" />
            <div><strong>FiNotch</strong><small>Pengaturan</small></div>
          </div>
          <div class="set-nav">Umum</div>
          <div class="set-nav">Tampilan</div>
          <div class="set-nav on">Taskbar / Dock</div>
          <div class="set-nav">Tab &amp; Pintasan</div>
          <div class="set-nav">AI &amp; MCP</div>
          <div class="set-nav" style="margin-top:auto;color:#f182ab;">♥ Dukung FiNotch</div>
        </div>
        <div class="set-main">
          <h3>Taskbar &amp; Kustomisasi</h3>
          <div class="set-card">
            <div><strong>Preset gaya dock</strong><small>Ganti tampilan langsung tanpa restart</small></div>
            <div class="preset-pills" id="setPresets">
              <span class="on">Glass</span><span>Minimal</span><span>Notch</span><span>Windows</span>
            </div>
          </div>
          <div class="set-card">
            <div><strong>Edge highlight &amp; Dock border</strong><small>Sorotan tepi kaca buram 1px tipis</small></div>
            <div class="tog on"></div>
          </div>
          <div class="set-card">
            <div><strong>Local MCP Server</strong><small>127.0.0.1 JSON-RPC bridge · 8 tools untuk AI agent</small></div>
            <div class="tog on"></div>
          </div>
          <div class="set-card">
            <div><strong>Support via QRIS In-App</strong><small>Render langsung di memori — tanpa buka file lokal</small></div>
            <span style="font-size:11px;color:#2be4ea;font-weight:600;">Tersemat ✓</span>
          </div>
        </div>
      </div>
      <div class="frame" id="s5Dock" style="width: 680px; border-radius: 18px;">
        <img src="{uri(PICS / 'dock.png')}" alt="Glass Dock" />
      </div>
    </div>
  </div>

  <!-- S6: 35.4 -> 40.0s OUTRO -->
  <div class="scene" id="s6">
    <div class="brand-lock">
      <img class="brand-icon" src="{uri(BRAND / 'finotch-icon.png')}" alt="FiNotch" style="width:96px;height:96px;" />
      <div class="brand-word" style="font-size:66px;"><span class="fi">Fi</span><span class="no">Notch</span><span class="dot"></span></div>
      <div style="font-size:18px;color:rgba(244,246,250,0.78);">github.com/itzluthfi/FiNotch</div>
      <div class="spec-row">
        <span>@itzluthfi</span><span>TikTok · Instagram · GitHub</span><span>Free &amp; MIT Forever</span>
      </div>
    </div>
  </div>

  <!-- Kinetic editorial caption block (positioned cleanly clear of every frame!) -->
  <div class="k-block bottom" id="kBlock">
    <div class="k-eyebrow" id="kEye"></div>
    <div class="k-line" id="kLine"></div>
    <div class="k-sub" id="kSub"></div>
  </div>

  <script>
    const FILM_BASE = "{film_base}";
    const ss = (t) => {{ t = Math.max(0, Math.min(1, t)); return t * t * (3 - 2 * t); }};
    const lerp = (a, b, t) => a + (b - a) * ss(t);
    const win = (s, a, b, f = 0.45) => Math.min(ss((s - a) / f), ss((b - s) / f));

    const MCP_CODE = `POST /mcp HTTP/1.1
Authorization: Bearer ••••••••

{{
  "jsonrpc": "2.0",
  "method": "tools/call",
  "params": {{
    "name": "notch_progress",
    "arguments": {{
      "label": "cargo build --release",
      "percent": 100,
      "done": true
    }}
  }}
}}`;

    const CAPS = [
      [4.0, 15.0, "LIVE INTERACTION", [["Hover.", ""], ["Type.", "serif"], ["Drop.", "accent"], ["Glide.", ""]], "Rekaman asli animasi Direct2D: buka notch, pengingat, rak file & dock"],
      [15.4, 20.1, "DAILY ESSENTIALS", [["Music,", ""], ["Lyrics", "serif"], ["&", ""], ["Focus", "accent"]], "Pomodoro 25/5/15 · Stopwatch · Jadwal Shalat Kemenag RI · Water +250 ml"],
      [20.4, 26.1, "UNIQUE POWER TOOLS", [["OCR,", "accent"], ["TaskMgr+NPU", ""], ["&", ""], ["Shelf", "serif"]], "Offline Windows.Media.Ocr · HEX Picker · Konverter PDF/Media/Office"],
      [26.4, 31.1, "ONLY ON FINOTCH", [["Built-in", ""], ["Local", "serif"], ["MCP Server", "accent"]], "8 tools JSON-RPC untuk Antigravity, Claude Code & Cursor"],
      [31.4, 35.3, "FULL CUSTOMIZATION", [["Native", ""], ["Settings", "serif"], ["&", ""], ["Glass Dock", "accent"]], "Fix ikon live Antigravity (WM_SETICON) & PWA Edge (_pin_ ↔ _crx_)"]
    ];

    window.renderAt = (s) => {{
      // Progress hairline
      document.getElementById('pbar').style.width = ((s / 40.0) * 100).toFixed(2) + '%';

      // Drifting B-roll orbs
      document.getElementById('orb1').style.transform = `translate(${{Math.sin(s*0.38)*70}}px, ${{Math.cos(s*0.29)*45}}px)`;
      document.getElementById('orb2').style.transform = `translate(${{Math.cos(s*0.34)*65}}px, ${{Math.sin(s*0.25)*50}}px)`;
      document.getElementById('orb3').style.transform = `translate(${{Math.sin(s*0.42)*55}}px, ${{Math.cos(s*0.31)*38}}px)`;

      // S0 Intro (0 -> 4.0)
      const s0 = document.getElementById('s0');
      s0.style.opacity = win(s, -0.1, 4.0, 0.55);
      s0.style.transform = `scale(${{lerp(0.92, 1.03, s/4.0)}}) translateY(${{lerp(16, -8, s/4.0)}}px)`;

      // S1 Real animated film.webp frames (3.8 -> 15.6)
      const s1 = document.getElementById('s1');
      s1.style.opacity = win(s, 3.8, 15.6, 0.45);
      if (s >= 3.7 && s <= 15.7) {{
        const p1 = Math.max(0, Math.min(1, (s - 3.9) / 11.4));
        const idx = Math.min(314, Math.floor(p1 * 314));
        document.getElementById('filmImg').src = `${{FILM_BASE}}/${{String(idx).padStart(4, '0')}}.jpg`;
        document.getElementById('filmFrame').style.transform =
          `rotateX(${{lerp(7, 1.5, p1)}}deg) rotateY(${{Math.sin(p1 * Math.PI * 2) * 3.5}}deg) scale(${{lerp(0.93, 1.01, ss(p1*1.4))}})`;
      }}

      // S2 Dual panel Music + Widgets (15.2 -> 20.6)
      const s2 = document.getElementById('s2');
      s2.style.opacity = win(s, 15.2, 20.6, 0.45);
      const t2 = (s - 15.2) / 5.4;
      document.getElementById('dMusic').style.transform = `rotateY(10deg) translateY(${{lerp(24, -10, t2)}}px) scale(${{lerp(0.92, 1.0, t2)}})`;
      document.getElementById('dWidgets').style.transform = `rotateY(-10deg) translateY(${{lerp(-18, 10, t2)}}px) scale(${{lerp(0.92, 1.0, t2)}})`;

      // S3 Fanned 3D trio (20.2 -> 26.6)
      const s3 = document.getElementById('s3');
      s3.style.opacity = win(s, 20.2, 26.6, 0.45);
      const t3 = (s - 20.2) / 6.4;
      const foc = t3 < 0.34 ? 0 : (t3 < 0.68 ? 1 : 2);
      const sp = lerp(215, 255, t3);
      const fl = document.getElementById('fanL');
      const fc = document.getElementById('fanC');
      const fr = document.getElementById('fanR');
      fl.style.transform = `translate3d(${{-sp}}px, 8px, ${{foc===0?50:-60}}px) rotateY(15deg) scale(${{foc===0?0.94:0.78}})`;
      fc.style.transform = `translate3d(0px, -6px, ${{foc===1?55:-50}}px) scale(${{foc===1?0.96:0.80}})`;
      fr.style.transform = `translate3d(${{sp}}px, 8px, ${{foc===2?50:-60}}px) rotateY(-15deg) scale(${{foc===2?0.94:0.78}})`;
      fl.style.filter = foc===0 ? 'none' : 'blur(2.5px) brightness(0.7)';
      fc.style.filter = foc===1 ? 'none' : 'blur(2.5px) brightness(0.7)';
      fr.style.filter = foc===2 ? 'none' : 'blur(2.5px) brightness(0.7)';
      fl.style.zIndex = foc===0 ? 3 : 1;
      fc.style.zIndex = foc===1 ? 3 : 2;
      fr.style.zIndex = foc===2 ? 3 : 1;

      // S4 MCP Live typing + toast progress (26.2 -> 31.6)
      const s4 = document.getElementById('s4');
      s4.style.opacity = win(s, 26.2, 31.6, 0.45);
      const t4 = Math.max(0, Math.min(1, (s - 26.5) / 2.2));
      const chars = Math.floor(t4 * MCP_CODE.length);
      document.getElementById('mcpTerm').textContent = MCP_CODE.slice(0, chars);
      const prog = Math.max(0, Math.min(100, Math.round(((s - 27.2) / 1.4) * 100)));
      document.getElementById('mcpProgFill').style.width = prog + '%';
      document.getElementById('mcpToastSub').textContent = prog >= 100
        ? 'cargo build --release · 3.46 MB ✓'
        : `cargo build --release · ${{prog}}%`;
      document.getElementById('mcpAi').style.transform = `rotateY(-8deg) scale(${{lerp(0.93, 1.0, (s-26.2)/5.4)}})`;

      // S5 Settings + Dock (31.2 -> 35.8)
      const s5 = document.getElementById('s5');
      s5.style.opacity = win(s, 31.2, 35.8, 0.45);
      const t5 = (s - 31.2) / 4.6;
      const pIdx = Math.min(3, Math.floor(t5 * 4));
      document.querySelectorAll('#setPresets span').forEach((el, i) => el.classList.toggle('on', i === pIdx));
      document.getElementById('setMock').style.transform = `rotateX(${{lerp(6, 1, t5)}}deg) scale(${{lerp(0.94, 0.99, t5)}})`;
      document.getElementById('s5Dock').style.transform = `translateY(${{lerp(18, 0, t5)}}px)`;

      // S6 Outro (35.4 -> 40.0)
      const s6 = document.getElementById('s6');
      s6.style.opacity = win(s, 35.4, 40.4, 0.55);
      s6.style.transform = `scale(${{lerp(0.93, 1.0, (s-35.4)/4.6)}})`;

      // Kinetic word-by-word blur-to-sharp captions
      const kBlock = document.getElementById('kBlock');
      let hit = null;
      for (const c of CAPS) {{ if (s >= c[0] && s <= c[1]) {{ hit = c; break; }} }}
      if (!hit) {{
        kBlock.style.opacity = 0;
      }} else {{
        const [a, b, eye, words, sub] = hit;
        kBlock.style.opacity = win(s, a, b, 0.35);
        document.getElementById('kEye').textContent = eye;
        document.getElementById('kSub').textContent = sub;
        const line = document.getElementById('kLine');
        line.innerHTML = words.map(([w, cls], i) => {{
          const wt = ss((s - (a + i * 0.14)) / 0.28);
          const blur = ((1 - wt) * 7).toFixed(2);
          const ty = ((1 - wt) * 14).toFixed(1);
          return `<span class="k-word ${{cls}}" style="opacity:${{wt.toFixed(3)}};filter:blur(${{blur}}px);transform:translateY(${{ty}}px)">${{w}}</span>`;
        }}).join('');
      }}
    }};
    window.renderAt(0);
  </script>
</body>
</html>
"""


def main() -> None:
    OUT_MP4.parent.mkdir(parents=True, exist_ok=True)
    html_path = ROOT / "scripts" / "_trailer_v2.html"
    html_path.write_text(build_html(), encoding="utf-8")

    cmd = [
        "ffmpeg", "-y",
        "-f", "image2pipe", "-vcodec", "png", "-r", str(FPS), "-i", "-",
        "-i", str(SOUNDTRACK),
        "-c:v", "libx264", "-preset", "medium", "-crf", "17",
        "-pix_fmt", "yuv420p",
        "-c:a", "aac", "-b:a", "192k",
        "-shortest", "-movflags", "+faststart",
        str(OUT_MP4),
    ]
    proc = subprocess.Popen(cmd, stdin=subprocess.PIPE, stdout=subprocess.DEVNULL, stderr=subprocess.PIPE)

    try:
        with sync_playwright() as pw:
            browser = pw.chromium.launch(headless=True)
            page = browser.new_page(viewport={"width": 1280, "height": 720}, device_scale_factor=1.5)
            page.goto(html_path.as_uri(), wait_until="load")
            page.wait_for_timeout(400)

            for i in range(FRAMES):
                sec = i / FPS
                page.evaluate(f"window.renderAt({sec:.4f})")
                png = page.screenshot(type="png")
                assert proc.stdin is not None
                proc.stdin.write(png)

            browser.close()
    finally:
        html_path.unlink(missing_ok=True)

    assert proc.stdin is not None
    proc.stdin.close()
    _, err = proc.communicate()
    if proc.returncode != 0:
        raise RuntimeError(f"ffmpeg failed: {err.decode(errors='ignore')}")
    print(f"OK: {OUT_MP4} ({OUT_MP4.stat().st_size / (1024*1024):.2f} MB)")


if __name__ == "__main__":
    main()
