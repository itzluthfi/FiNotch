"""Cinematic 1080p FiNotch showcase video renderer.

Inspired by firmanjp/ui-video-showcase: films the real FiNotch interactive web
sandbox (web/index.html) frame-by-frame with Playwright, smooth 3D perspective
tilt, camera zoom/pan choreography, and zero temp frame files (piped directly
into ffmpeg -> E:/FiNotch/dist/finotch-showcase.mp4).
"""

import math
import subprocess
from pathlib import Path

from playwright.sync_api import sync_playwright

ROOT = Path(r"E:\FiNotch")
WEB_FILE = (ROOT / "web" / "index.html").resolve()
OUT_MP4 = ROOT / "dist" / "finotch-showcase.mp4"

W, H = 1920, 1080
FPS = 30
DURATION = 16.0
FRAMES = int(FPS * DURATION)


def smoothstep(t: float) -> float:
    t = max(0.0, min(1.0, t))
    return t * t * (3.0 - 2.0 * t)


def lerp(a: float, b: float, t: float) -> float:
    return a + (b - a) * smoothstep(t)


def camera_at(sec: float) -> tuple[float, float, float, float, float]:
    """Returns (scale, rot_x_deg, rot_y_deg, pan_x_px, pan_y_px)."""
    if sec < 1.8:
        t = sec / 1.8
        return (lerp(0.96, 1.04, t), lerp(8.0, 4.5, t), lerp(-5.0, -2.0, t), 0.0, lerp(18.0, -10.0, t))
    if sec < 3.4:
        t = (sec - 1.8) / 1.6
        return (lerp(1.04, 1.38, t), lerp(4.5, 2.0, t), lerp(-2.0, 1.5, t), 0.0, lerp(-10.0, 32.0, t))
    if sec < 6.4:
        t = (sec - 3.4) / 3.0
        return (lerp(1.38, 1.48, t), lerp(2.0, 1.0, t), lerp(1.5, -1.5, t), lerp(0.0, -12.0, t), lerp(32.0, 44.0, t))
    if sec < 9.4:
        t = (sec - 6.4) / 3.0
        return (lerp(1.48, 1.44, t), lerp(1.0, 2.5, t), lerp(-1.5, 2.0, t), lerp(-12.0, 14.0, t), lerp(44.0, 36.0, t))
    if sec < 12.6:
        t = (sec - 9.4) / 3.2
        return (lerp(1.44, 1.18, t), lerp(2.5, 5.0, t), lerp(2.0, -2.0, t), lerp(14.0, 0.0, t), lerp(36.0, -18.0, t))
    t = (sec - 12.6) / (DURATION - 12.6)
    return (lerp(1.18, 0.98, t), lerp(5.0, 0.0, t), lerp(-2.0, 0.0, t), 0.0, lerp(-18.0, 0.0, t))


def caption_at(sec: float) -> tuple[str, str, float]:
    beats = [
        (0.2, 2.6, "FiNotch", "3.46 MB native Rust · Zero WebView"),
        (2.8, 5.2, "Music + Synced Lyrics", "Smooth Windows.UI.Composition island"),
        (5.4, 8.2, "Pomodoro · Prayer · Water", "Offline Kemenag RI + 25/5/15 timer"),
        (8.4, 10.8, "Offline OCR & HEX Picker", "Built-in Windows.Media.Ocr"),
        (11.0, 13.4, "Local MCP Server", "8 tools for Antigravity, Claude & Cursor"),
        (13.6, 15.8, "Free & MIT Open-Source", "@itzluthfi · GitHub · TikTok · Instagram"),
    ]
    for a, b, title, sub in beats:
        if a <= sec <= b:
            fade_in = smoothstep((sec - a) / 0.35)
            fade_out = smoothstep((b - sec) / 0.35)
            return title, sub, min(fade_in, fade_out)
    return "", "", 0.0


def main() -> None:
    OUT_MP4.parent.mkdir(parents=True, exist_ok=True)
    ffmpeg_cmd = [
        "ffmpeg", "-y",
        "-f", "image2pipe", "-vcodec", "png", "-r", str(FPS), "-i", "-",
        "-c:v", "libx264", "-preset", "medium", "-crf", "18",
        "-pix_fmt", "yuv420p", "-movflags", "+faststart",
        str(OUT_MP4),
    ]
    proc = subprocess.Popen(ffmpeg_cmd, stdin=subprocess.PIPE, stdout=subprocess.DEVNULL, stderr=subprocess.PIPE)

    # Timed UI actions matching the camera tour
    events = {
        int(1.8 * FPS): lambda p: p.click("#islandToggle"),
        int(5.1 * FPS): lambda p: p.click('[data-tab="widgets"]'),
        int(5.9 * FPS): lambda p: p.click("#waterBtn"),
        int(6.5 * FPS): lambda p: p.click("#pomoStart"),
        int(7.2 * FPS): lambda p: p.click("#waterBtn"),
        int(8.2 * FPS): lambda p: p.click('[data-tab="tools"]'),
        int(8.9 * FPS): lambda p: p.click("#simOcr"),
        int(9.7 * FPS): lambda p: p.click("#simHex"),
        int(10.8 * FPS): lambda p: p.click('[data-tab="ai"]'),
        int(11.6 * FPS): lambda p: p.click("#simMcp"),
        int(12.8 * FPS): lambda p: (p.click('[data-notch-shape="floating"]'), p.click("#edgeToggle")),
        int(13.5 * FPS): lambda p: p.click('[data-dock-preset="minimal"]'),
        int(14.3 * FPS): lambda p: p.click('[data-dock-preset="glass"]'),
        int(14.9 * FPS): lambda p: p.click("#islandClose"),
    }

    with sync_playwright() as pw:
        browser = pw.chromium.launch(headless=True)
        page = browser.new_page(viewport={"width": 1280, "height": 720}, device_scale_factor=1.5)
        page.goto(WEB_FILE.as_uri(), wait_until="load")
        page.wait_for_timeout(300)

        # Hide page clutter and center the interactive sandbox inside a clean cinema viewport
        page.evaluate("""() => {
            document.documentElement.style.scrollBehavior = 'auto';
            document.body.style.overflow = 'hidden';
            document.body.style.background = '#090b0e';
            const nav = document.querySelector('.nav');
            if (nav) nav.style.display = 'none';
            const heroCopy = document.querySelector('.hero-copy');
            if (heroCopy) heroCopy.style.display = 'none';
            document.querySelectorAll('main > section:not(.hero), footer, .modal-backdrop').forEach(el => el.style.display = 'none');
            const hero = document.querySelector('.hero');
            hero.style.padding = '36px 24px 0';
            hero.style.minHeight = '720px';
            hero.style.display = 'grid';
            hero.style.placeItems = 'center';
            hero.style.perspective = '1400px';
            const wrap = document.getElementById('sandbox');
            wrap.style.margin = '0 auto';
            wrap.style.width = '100%';
            wrap.style.maxWidth = '960px';
            wrap.style.transformStyle = 'preserve-3d';
            wrap.style.willChange = 'transform';
            const tb = document.querySelector('.stage-toolbar');
            if (tb) tb.style.opacity = '0.78';
            const hint = document.querySelector('.stage-hint');
            if (hint) hint.style.display = 'none';

            // Cinema bottom-left caption overlay
            const cap = document.createElement('div');
            cap.id = 'cinemaCap';
            cap.style.cssText = 'position:fixed;left:48px;bottom:34px;z-index:999;pointer-events:none;font-family:Segoe UI Variable Text,Segoe UI,sans-serif;';
            cap.innerHTML = '<div id="capT" style="font-size:28px;font-weight:700;letter-spacing:-0.03em;color:#f2f4f8;"></div><div id="capS" style="font-size:14px;color:rgba(242,244,248,0.68);margin-top:2px;"></div>';
            document.body.appendChild(cap);

            // Minimal FiNotch corner badge
            const badge = document.createElement('div');
            badge.style.cssText = 'position:fixed;right:48px;bottom:38px;z-index:999;pointer-events:none;font-family:Segoe UI Variable Text,Segoe UI,sans-serif;font-size:13px;color:rgba(242,244,248,0.58);display:flex;align-items:center;gap:8px;';
            badge.innerHTML = '<span style="width:7px;height:7px;border-radius:50%;background:#2be4ea;display:inline-block;"></span><span>@itzluthfi · FiNotch v1.4.0</span>';
            document.body.appendChild(badge);
        }""")

        for frame in range(FRAMES):
            sec = frame / FPS
            if frame in events:
                events[frame](page)

            sc, rx, ry, px, py = camera_at(sec)
            title, sub, alpha = caption_at(sec)
            page.evaluate(
                """([sc, rx, ry, px, py, title, sub, alpha]) => {
                    const wrap = document.getElementById('sandbox');
                    wrap.style.transform = `translate3d(${px.toFixed(1)}px, ${py.toFixed(1)}px, 0) rotateX(${rx.toFixed(2)}deg) rotateY(${ry.toFixed(2)}deg) scale(${sc.toFixed(3)})`;
                    const cap = document.getElementById('cinemaCap');
                    cap.style.opacity = alpha.toFixed(3);
                    document.getElementById('capT').textContent = title;
                    document.getElementById('capS').textContent = sub;
                }""",
                [sc, rx, ry, px, py, title, sub, alpha],
            )
            png = page.screenshot(type="png")
            assert proc.stdin is not None
            proc.stdin.write(png)

        browser.close()

    assert proc.stdin is not None
    proc.stdin.close()
    _, err = proc.communicate()
    if proc.returncode != 0:
        raise RuntimeError(f"ffmpeg failed: {err.decode(errors='ignore')}")
    print(f"OK: {OUT_MP4} ({OUT_MP4.stat().st_size / (1024*1024):.2f} MB)")


if __name__ == "__main__":
    main()
