"""Luxury 1080p cinema showcase reel using REAL FiNotch Direct2D screenshots.

Renders an Apple-keynote style 3D product film (1920x1080 @ 30fps, 18s)
directly from E:/FiNotch/docs/pictures/*.png + docs/brand/* with soft ambient
dusk lighting, glass reflections, depth-of-field card transitions, and zero
temporary PNG files (piped straight into ffmpeg).
"""

import subprocess
from pathlib import Path

from playwright.sync_api import sync_playwright

ROOT = Path(r"E:\FiNotch")
PICS = ROOT / "docs" / "pictures"
BRAND = ROOT / "docs" / "brand"
OUT_MP4 = ROOT / "dist" / "finotch-showcase.mp4"

W, H = 1920, 1080
FPS = 30
DURATION = 18.0
FRAMES = int(FPS * DURATION)


def build_stage_html() -> str:
    uri = lambda p: p.resolve().as_uri()
    return f"""<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="UTF-8" />
<style>
  * {{ box-sizing: border-box; margin: 0; padding: 0; }}
  html, body {{
    width: 1280px; height: 720px; overflow: hidden;
    background: #08090d;
    font-family: "Segoe UI Variable Display", "Segoe UI Variable Text", "Segoe UI", system-ui, sans-serif;
    color: #f4f6fa;
    -webkit-font-smoothing: antialiased;
  }}
  .ambient {{
    position: fixed; inset: -180px;
    background:
      radial-gradient(640px 420px at var(--ax, 28%) var(--ay, 26%), rgba(176, 118, 178, 0.24), transparent 70%),
      radial-gradient(680px 440px at var(--bx, 76%) var(--by, 70%), rgba(43, 228, 234, 0.16), transparent 70%),
      radial-gradient(500px 360px at 50% 90%, rgba(255, 175, 130, 0.12), transparent 70%);
    filter: blur(24px);
    pointer-events: none;
  }}
  .vignette {{
    position: fixed; inset: 0;
    background: radial-gradient(ellipse at center, transparent 42%, rgba(4, 5, 8, 0.72) 100%);
    pointer-events: none;
  }}
  .grain {{
    position: fixed; inset: 0; opacity: 0.035; pointer-events: none;
    background-image: radial-gradient(#ffffff 0.7px, transparent 0.7px);
    background-size: 6px 6px;
  }}

  .scene {{
    position: fixed; inset: 0;
    display: grid; place-items: center;
    perspective: 1800px;
    opacity: 0;
    pointer-events: none;
  }}

  /* Intro & Outro lockup */
  .brand-lock {{
    display: flex; flex-direction: column; align-items: center; gap: 20px;
    text-align: center;
  }}
  .brand-icon {{
    width: 112px; height: 112px;
    border-radius: 26px;
    box-shadow: 0 28px 80px rgba(0, 0, 0, 0.65), 0 0 0 1px rgba(255,255,255,0.14);
  }}
  .brand-title {{
    font-size: 68px; letter-spacing: -0.04em; line-height: 1;
  }}
  .brand-title .fi {{ font-weight: 300; color: rgba(244,246,250,0.8); }}
  .brand-title .no {{ font-weight: 700; color: #fff; }}
  .brand-title .dot {{
    display: inline-block; width: 10px; height: 10px; border-radius: 50%;
    background: #2be4ea; margin-left: 6px; vertical-align: baseline;
    box-shadow: 0 0 18px rgba(43,228,234,0.8);
  }}
  .brand-sub {{
    font-size: 18px; color: rgba(244,246,250,0.68); letter-spacing: -0.01em;
  }}
  .spec-pills {{
    display: flex; gap: 10px; margin-top: 6px;
  }}
  .spec-pills span {{
    padding: 6px 14px; border-radius: 999px; font-size: 12.5px; font-weight: 600;
    background: rgba(255,255,255,0.06); border: 1px solid rgba(255,255,255,0.12);
    color: rgba(244,246,250,0.88);
  }}

  /* Authentic Direct2D screenshot frame */
  .frame {{
    position: relative;
    border-radius: 28px;
    overflow: hidden;
    background: rgba(20, 22, 28, 0.55);
    box-shadow:
      0 42px 110px rgba(0, 0, 0, 0.72),
      0 0 0 1px rgba(255, 255, 255, 0.16),
      inset 0 1px 0 rgba(255, 255, 255, 0.25);
    transform-style: preserve-3d;
  }}
  .frame img {{
    display: block; width: 100%; height: auto;
  }}
  .frame::after {{
    content: "";
    position: absolute; inset: 0;
    background: linear-gradient(125deg, rgba(255,255,255,0.11) 0%, transparent 32%, transparent 72%, rgba(255,255,255,0.05) 100%);
    pointer-events: none;
  }}

  /* Fanned 3-card showcase */
  .fan {{
    position: relative; width: 1080px; height: 420px;
    display: flex; align-items: center; justify-content: center;
    transform-style: preserve-3d;
  }}
  .fan .frame {{
    position: absolute;
    width: 680px;
    border-radius: 24px;
  }}

  /* Dock hero stack */
  .desk-stack {{
    position: relative;
    width: 960px;
    display: flex; flex-direction: column; align-items: center; gap: 22px;
  }}
  .desk-stack .frame.desk {{ width: 920px; border-radius: 24px; }}
  .desk-stack .frame.dock {{
    width: 780px; border-radius: 22px;
    box-shadow: 0 28px 70px rgba(0,0,0,0.75), 0 0 0 1px rgba(255,255,255,0.18);
  }}

  /* Editorial bottom caption */
  .cap {{
    position: fixed; left: 0; right: 0; bottom: 38px;
    text-align: center;
    opacity: 0; pointer-events: none;
  }}
  .cap h2 {{
    font-size: 28px; font-weight: 650; letter-spacing: -0.025em;
    color: #fff; text-shadow: 0 6px 24px rgba(0,0,0,0.55);
  }}
  .cap p {{
    font-size: 14px; color: rgba(244,246,250,0.68); margin-top: 4px;
  }}
</style>
</head>
<body>
  <div class="ambient" id="ambient"></div>
  <div class="vignette"></div>
  <div class="grain"></div>

  <!-- SCENE 0: Brand Intro -->
  <div class="scene" id="s0">
    <div class="brand-lock">
      <img class="brand-icon" src="{uri(BRAND / 'finotch-icon.png')}" alt="FiNotch" />
      <div class="brand-title"><span class="fi">Fi</span><span class="no">Notch</span><span class="dot"></span></div>
      <div class="brand-sub">Your top edge, effortlessly alive.</div>
      <div class="spec-pills">
        <span>3.46 MB Rust</span><span>~23.8 MB RAM</span><span>Windows 10 &amp; 11</span><span>Free &amp; MIT</span>
      </div>
    </div>
  </div>

  <!-- SCENE 1: Real Music Island -->
  <div class="scene" id="s1">
    <div class="frame" id="fMusic" style="width: 820px;">
      <img src="{uri(PICS / 'music.png')}" alt="Music" />
    </div>
  </div>

  <!-- SCENE 2: Real Widgets Island -->
  <div class="scene" id="s2">
    <div class="frame" id="fWidgets" style="width: 820px;">
      <img src="{uri(PICS / 'widgets.png')}" alt="Widgets" />
    </div>
  </div>

  <!-- SCENE 3: Fanned Trio (Tools · AI · Controls) -->
  <div class="scene" id="s3">
    <div class="fan">
      <div class="frame" id="fanL"><img src="{uri(PICS / 'tools.png')}" alt="Tools" /></div>
      <div class="frame" id="fanC"><img src="{uri(PICS / 'ai.png')}" alt="AI" /></div>
      <div class="frame" id="fanR"><img src="{uri(PICS / 'controls.png')}" alt="Controls" /></div>
    </div>
  </div>

  <!-- SCENE 4: Desktop + Real Glass Dock -->
  <div class="scene" id="s4">
    <div class="desk-stack">
      <div class="frame desk" id="fDesk"><img src="{uri(PICS / 'desktop.png')}" alt="Desktop" /></div>
      <div class="frame dock" id="fDock"><img src="{uri(PICS / 'dock.png')}" alt="Dock" /></div>
    </div>
  </div>

  <!-- SCENE 5: Outro -->
  <div class="scene" id="s5">
    <div class="brand-lock">
      <img class="brand-icon" src="{uri(BRAND / 'finotch-icon.png')}" alt="FiNotch" style="width:92px;height:92px;" />
      <div class="brand-title" style="font-size:58px;"><span class="fi">Fi</span><span class="no">Notch</span><span class="dot"></span></div>
      <div class="brand-sub">github.com/itzluthfi/FiNotch</div>
      <div class="spec-pills">
        <span>@itzluthfi</span><span>TikTok · Instagram · GitHub</span><span>Free &amp; MIT</span>
      </div>
    </div>
  </div>

  <div class="cap" id="cap">
    <h2 id="capH"></h2>
    <p id="capP"></p>
  </div>

  <script>
    const ss = (t) => {{
      t = Math.max(0, Math.min(1, t));
      return t * t * (3 - 2 * t);
    }};
    const lerp = (a, b, t) => a + (b - a) * ss(t);
    const win = (s, a, b, fade = 0.42) => Math.min(ss((s - a) / fade), ss((b - s) / fade));

    window.renderAt = (s) => {{
      // Subtle atmospheric drift
      const amb = document.getElementById('ambient');
      amb.style.setProperty('--ax', (28 + Math.sin(s * 0.45) * 14) + '%');
      amb.style.setProperty('--ay', (26 + Math.cos(s * 0.35) * 10) + '%');
      amb.style.setProperty('--bx', (74 + Math.cos(s * 0.4) * 12) + '%');
      amb.style.setProperty('--by', (68 + Math.sin(s * 0.3) * 10) + '%');

      // Scene 0: Intro (0.0 -> 3.0)
      const s0 = document.getElementById('s0');
      const o0 = win(s, -0.1, 3.0, 0.5);
      s0.style.opacity = o0;
      s0.style.transform = `translateY(${{lerp(18, -10, s/3)}}px) scale(${{lerp(0.94, 1.03, s/3)}})`;

      // Scene 1: Real Music Island (2.7 -> 6.2)
      const s1 = document.getElementById('s1');
      const o1 = win(s, 2.7, 6.2, 0.45);
      s1.style.opacity = o1;
      const t1 = (s - 2.7) / 3.5;
      document.getElementById('fMusic').style.transform =
        `rotateX(${{lerp(10, 2, t1)}}deg) rotateY(${{lerp(-9, 6, t1)}}deg) scale(${{lerp(0.90, 1.03, t1)}}) translateY(${{lerp(24, -18, t1)}}px)`;

      // Scene 2: Real Widgets Island (5.9 -> 9.4)
      const s2 = document.getElementById('s2');
      const o2 = win(s, 5.9, 9.4, 0.45);
      s2.style.opacity = o2;
      const t2 = (s - 5.9) / 3.5;
      document.getElementById('fWidgets').style.transform =
        `rotateX(${{lerp(8, 1.5, t2)}}deg) rotateY(${{lerp(8, -5, t2)}}deg) scale(${{lerp(0.90, 1.03, t2)}}) translateY(${{lerp(20, -16, t2)}}px)`;

      // Scene 3: Fanned trio with depth-of-field rack (9.1 -> 12.8)
      const s3 = document.getElementById('s3');
      const o3 = win(s, 9.1, 12.8, 0.45);
      s3.style.opacity = o3;
      const t3 = (s - 9.1) / 3.7;
      const focusIdx = t3 < 0.35 ? 0 : (t3 < 0.7 ? 1 : 2);
      const fanL = document.getElementById('fanL');
      const fanC = document.getElementById('fanC');
      const fanR = document.getElementById('fanR');
      const spread = lerp(190, 250, t3);
      fanL.style.transform = `translate3d(${{-spread}}px, 12px, ${{focusIdx===0?40:-60}}px) rotateY(14deg) scale(${{focusIdx===0?0.94:0.80}})`;
      fanC.style.transform = `translate3d(0px, -6px, ${{focusIdx===1?50:-40}}px) rotateY(${{lerp(-4,4,t3)}}deg) scale(${{focusIdx===1?0.96:0.82}})`;
      fanR.style.transform = `translate3d(${{spread}}px, 12px, ${{focusIdx===2?40:-60}}px) rotateY(-14deg) scale(${{focusIdx===2?0.94:0.80}})`;
      fanL.style.filter = focusIdx===0 ? 'blur(0px)' : 'blur(2.5px) brightness(0.72)';
      fanC.style.filter = focusIdx===1 ? 'blur(0px)' : 'blur(2.5px) brightness(0.72)';
      fanR.style.filter = focusIdx===2 ? 'blur(0px)' : 'blur(2.5px) brightness(0.72)';
      fanL.style.zIndex = focusIdx===0 ? 3 : 1;
      fanC.style.zIndex = focusIdx===1 ? 3 : 2;
      fanR.style.zIndex = focusIdx===2 ? 3 : 1;

      // Scene 4: Full desktop + real glass dock (12.5 -> 15.8)
      const s4 = document.getElementById('s4');
      const o4 = win(s, 12.5, 15.8, 0.45);
      s4.style.opacity = o4;
      const t4 = (s - 12.5) / 3.3;
      document.getElementById('fDesk').style.transform = `rotateX(${{lerp(11, 2, t4)}}deg) scale(${{lerp(0.88, 0.96, t4)}}) translateY(${{lerp(10, -24, t4)}}px)`;
      document.getElementById('fDock').style.transform = `translateY(${{lerp(42, -16, t4)}}px) scale(${{lerp(0.92, 1.04, t4)}})`;

      // Scene 5: Outro (15.4 -> 18.0)
      const s5 = document.getElementById('s5');
      const o5 = win(s, 15.4, 18.4, 0.5);
      s5.style.opacity = o5;
      s5.style.transform = `scale(${{lerp(0.94, 1.0, (s-15.4)/2.6)}})`;

      // Editorial captions
      const caps = [
        [2.9, 6.0, "Music & Synced Lyrics", "Authentic Direct2D glass with live wavy seek bar & source badges"],
        [6.1, 9.2, "Widgets · Prayer · Pomodoro · Water", "Open-Meteo weather, drives, offline Kemenag RI & 25/5/15 focus"],
        [9.3, 12.6, "Offline OCR · AI Hub · Local MCP", "8 zero-dependency JSON-RPC tools for Antigravity, Claude & Cursor"],
        [12.7, 15.6, "Glass Dock for Windows 10 & 11", "Live WM_SETICON icons, Edge/Chrome PWA badges & instant presets"],
      ];
      let ch = "", cp = "", co = 0;
      for (const [a, b, h, p] of caps) {{
        if (s >= a && s <= b) {{ ch = h; cp = p; co = win(s, a, b, 0.35); }}
      }}
      const cap = document.getElementById('cap');
      cap.style.opacity = co;
      document.getElementById('capH').textContent = ch;
      document.getElementById('capP').textContent = cp;
    }};
    window.renderAt(0);
  </script>
</body>
</html>
"""


def main() -> None:
    OUT_MP4.parent.mkdir(parents=True, exist_ok=True)
    stage_html = ROOT / "scripts" / "_luxury_stage.html"
    stage_html.write_text(build_stage_html(), encoding="utf-8")

    ffmpeg_cmd = [
        "ffmpeg", "-y",
        "-f", "image2pipe", "-vcodec", "png", "-r", str(FPS), "-i", "-",
        "-c:v", "libx264", "-preset", "medium", "-crf", "17",
        "-pix_fmt", "yuv420p", "-movflags", "+faststart",
        str(OUT_MP4),
    ]
    proc = subprocess.Popen(ffmpeg_cmd, stdin=subprocess.PIPE, stdout=subprocess.DEVNULL, stderr=subprocess.PIPE)

    try:
        with sync_playwright() as pw:
            browser = pw.chromium.launch(headless=True)
            page = browser.new_page(viewport={"width": 1280, "height": 720}, device_scale_factor=1.5)
            page.goto(stage_html.as_uri(), wait_until="load")
            page.wait_for_timeout(400)

            for i in range(FRAMES):
                sec = i / FPS
                page.evaluate(f"window.renderAt({sec:.4f})")
                png = page.screenshot(type="png")
                assert proc.stdin is not None
                proc.stdin.write(png)

            browser.close()
    finally:
        stage_html.unlink(missing_ok=True)

    assert proc.stdin is not None
    proc.stdin.close()
    _, err = proc.communicate()
    if proc.returncode != 0:
        raise RuntimeError(f"ffmpeg failed: {err.decode(errors='ignore')}")
    print(f"OK: {OUT_MP4} ({OUT_MP4.stat().st_size / (1024*1024):.2f} MB)")


if __name__ == "__main__":
    main()
