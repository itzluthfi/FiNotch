"""Renders FiNotch Trailer v3 (1920x1080 @ 30fps, ~48s) using Playwright headless
Chromium + HTML/CSS 3D perspective + spring physics + Z-axis parallax + DoF blur +
human-like curved cursor & click ripples + live morphing UI + tactile foley audio
+ cached 1.0x Sulafat female Gemini TTS voiceover.

Aesthetic: Pure transparent smoked glass + crisp white (#F5F7FA) accent — zero cyan
default, zero PixelPerch, 100% real FiNotch Direct2D screenshots from docs/pictures/.
"""

import base64
import json
import os
import re
import subprocess
import sys
import wave
from pathlib import Path

import numpy as np
from playwright.sync_api import sync_playwright

ROOT = Path(r"E:\FiNotch")
PICS = ROOT / "docs" / "pictures"
BRAND = ROOT / "docs" / "brand"
SEG_DIR = ROOT / "scripts" / "_vo_segs"
AUDIO_OUT = ROOT / "scripts" / "_v3_audio.wav"
FINAL_OUT = ROOT / "dist" / "finotch-showcase-v3.mp4"

W, H, FPS = 1920, 1080, 30
TOTAL_DUR = 48.0

# Scene starts (sec) synced to cached 1.0x Sulafat voice clips
VO_PLAN = [
    (1.25, "seg_0.wav", "Kenalkan FiNotch. Tepi atas Windows, yang kini lebih hidup."),
    (6.20, "seg_1.wav", "Hanya 3,49 MB, murni Rust, tanpa WebView."),
    (11.65, "seg_2.wav", "Tarik file ke rak, lalu rasakan Dock kaca yang halus."),
    (17.10, "seg_3.wav", "Musik, lirik, jadwal shalat, dan fokus dalam satu pulau."),
    (23.15, "seg_4.wav", "OCR offline, konverter lokal, dan TaskMgr dengan grafik NPU."),
    (30.10, "seg_5.wav", "Server MCP lokal, siap terhubung ke agen AI favoritmu."),
    (36.05, "seg_6.wav", "Pengaturan penuh, ringan, dengan gaya kaca yang konsisten."),
    (42.20, "seg_7.wav", "Gratis selamanya. Unduh FiNotch di GitHub itzluthfi."),
]


def img_uri(path: Path) -> str:
    b64 = base64.b64encode(path.read_bytes()).decode("ascii")
    mime = "image/png" if path.suffix.lower() == ".png" else "image/webp"
    return f"data:{mime};base64,{b64}"


def probe_dur(p: Path) -> float:
    out = subprocess.run(
        ["ffprobe", "-v", "error", "-show_entries", "format=duration", "-of", "default=noprint_wrappers=1:nokey=1", str(p)],
        capture_output=True, text=True, check=True,
    )
    return float(out.stdout.strip())


def build_subtitle_timeline() -> list[dict]:
    items = []
    for start, fname, text in VO_PLAN:
        wav = SEG_DIR / fname
        dur = probe_dur(wav) if wav.exists() else 4.2
        words = text.split()
        weights = [max(2.0, len(re.sub(r"[^a-zA-Z0-9,]", "", w)) * 0.85) + (2.2 if w.endswith((".", ",")) else 0.0) for w in words]
        total_w = sum(weights)
        t = start
        wlist = []
        for w, wt in zip(words, weights):
            wd = dur * (wt / total_w)
            wlist.append({"w": w, "s": round(t, 3), "e": round(t + wd, 3)})
            t += wd
        items.append({"s": round(start, 3), "e": round(start + dur + 0.28, 3), "words": wlist})
    return items


def synthesize_audio(out_wav: Path) -> None:
    """Lush ambient bed + tactile foley SFX (thuds, ticks, whooshes) + cached 1.0x Sulafat voice."""
    sr = 48000
    n = int(sr * TOTAL_DUR)
    l = np.zeros(n, dtype=np.float32)
    r = np.zeros(n, dtype=np.float32)

    def hz(m):
        return 440.0 * (2.0 ** ((m - 69.0) / 12.0))

    def pad(s0, dur, notes, amp=0.042):
        i0 = int(s0 * sr)
        length = min(int(dur * sr), n - i0)
        if length <= 0:
            return
        t = np.arange(length, dtype=np.float32) / sr
        env = np.clip(np.minimum(t / 0.9, 1.0) * np.minimum((dur - t) / 1.2, 1.0), 0.0, 1.0) ** 1.35
        sl = np.zeros(length, dtype=np.float32)
        sr_buf = np.zeros(length, dtype=np.float32)
        for k, m in enumerate(notes):
            f = hz(m)
            d = 1.0 + (0.002 if k % 2 == 0 else -0.002)
            sl += np.sin(2 * np.pi * f * t) + 0.22 * np.sin(2 * np.pi * 2 * f * t)
            sr_buf += np.sin(2 * np.pi * f * d * t) + 0.18 * np.sin(2 * np.pi * 2 * f * d * t)
        norm = max(1, len(notes))
        l[i0:i0 + length] += (sl / norm) * env * amp
        r[i0:i0 + length] += (sr_buf / norm) * env * amp

    def sub_thud(at_s, amp=0.14):
        i0 = int(at_s * sr)
        length = min(int(0.32 * sr), n - i0)
        if length <= 0:
            return
        t = np.arange(length, dtype=np.float32) / sr
        f = 78.0 * np.exp(-t * 14.0) + 34.0
        sig = np.sin(2 * np.pi * np.cumsum(f) / sr) * np.exp(-t * 11.5) * amp
        l[i0:i0 + length] += sig
        r[i0:i0 + length] += sig

    def tick(at_s, freq=1750.0, amp=0.052):
        i0 = int(at_s * sr)
        length = min(int(0.036 * sr), n - i0)
        if length <= 0:
            return
        t = np.arange(length, dtype=np.float32) / sr
        sig = np.sin(2 * np.pi * freq * t * np.exp(-t * 24.0)) * np.exp(-t * 120.0) * amp
        l[i0:i0 + length] += sig
        r[i0:i0 + length] += sig

    def whoosh(center_s, dur_s=0.68, amp=0.11):
        rng = np.random.default_rng(int(center_s * 1000) + 3)
        length = int(dur_s * sr)
        i0 = max(0, int((center_s - dur_s / 2) * sr))
        length = min(length, n - i0)
        if length <= 0:
            return
        t = np.linspace(0.0, 1.0, length, dtype=np.float32)
        env = np.clip(np.sin(np.pi * t), 0.0, 1.0) ** 2.3
        noise = rng.standard_normal(length).astype(np.float32)
        sm = np.convolve(np.convolve(noise, np.ones(48, np.float32) / 48, "same"), np.ones(22, np.float32) / 22, "same")
        pan = np.linspace(0.3, 0.7, length, np.float32)
        l[i0:i0 + length] += sm * env * amp * (1.0 - pan) * 2.0
        r[i0:i0 + length] += sm * env * amp * pan * 2.0

    def chime(at_s, notes=(72, 79, 83), amp=0.05):
        for k, m in enumerate(notes):
            i0 = int((at_s + k * 0.065) * sr)
            length = min(int(1.6 * sr), n - i0)
            if length <= 0:
                continue
            t = np.arange(length, dtype=np.float32) / sr
            f = hz(m)
            sig = (np.sin(2 * np.pi * f * t) + 0.18 * np.sin(2 * np.pi * 2 * f * t)) * np.minimum(t / 0.015, 1.0) * np.exp(-t * 3.0) * amp
            l[i0:i0 + length] += sig * (0.85 if k % 2 == 0 else 0.72)
            r[i0:i0 + length] += sig * (0.72 if k % 2 == 0 else 0.85)

    # Monochrome calm chord bed (with negative space breath at 40.8..41.8s before Outro!)
    chords = [[48, 55, 59, 62, 67], [45, 52, 55, 59, 64], [53, 57, 60, 64, 69], [55, 59, 62, 64, 71]]
    pos = 0.0
    idx = 0
    while pos < 40.6:
        pad(pos, min(5.2, 40.8 - pos), chords[idx % len(chords)], amp=0.044)
        pos += 4.6
        idx += 1
    pad(41.8, TOTAL_DUR - 41.8, [48, 55, 60, 64, 71], amp=0.05)

    # Scene transition whooshes & deep tactile lock-in thuds
    for tc in [1.75, 5.2, 10.6, 16.0, 22.0, 29.0, 35.0, 41.1]:
        whoosh(tc, 0.72, 0.12)
        sub_thud(tc + 0.18, 0.12)

    # Rapid montage mechanical clicks (16.0..20.5s)
    for k in range(6):
        tick(16.2 + k * 0.72, 1480.0 + k * 90.0, 0.048)

    # Human cursor clicks: notch open, drive filter E:, Ask FiNotch typing, Settings gear
    for tc in [6.35, 13.0, 26.25, 30.8, 36.45]:
        tick(tc, 1950.0, 0.068)
    for k in range(11):
        tick(31.2 + k * 0.085, 2250.0, 0.026)

    # Signature subtle chimes
    chime(1.85, (72, 76, 83), 0.048)
    chime(33.2, (74, 79, 86), 0.046)
    chime(41.85, (72, 79, 83, 88), 0.058)

    # Master fade + bed level
    fi = np.minimum(np.arange(n, dtype=np.float32) / (0.55 * sr), 1.0)
    fo = np.minimum(np.arange(n, dtype=np.float32)[::-1] / (2.0 * sr), 1.0)
    env = np.clip(np.minimum(fi, fo), 0.0, 1.0)
    l = np.tanh(l * env * 1.45) * 0.62
    r = np.tanh(r * env * 1.45) * 0.62

    bed_wav = out_wav.with_suffix(".bed.wav")
    stereo = np.stack([l, r], axis=1)
    pcm = np.int16(np.clip(stereo, -1.0, 1.0) * 32767)
    with wave.open(str(bed_wav), "wb") as wf:
        wf.setnchannels(2)
        wf.setsampwidth(2)
        wf.setframerate(sr)
        wf.writeframes(pcm.tobytes())

    # Mix cached 1.0x Sulafat voice segments on top with loudnorm
    inputs = ["-i", str(bed_wav)]
    fparts = ["[0:a]volume=0.85[bed]"]
    vlabels = []
    for i, (start, fname, _) in enumerate(VO_PLAN):
        wav = SEG_DIR / fname
        if not wav.exists():
            continue
        inputs.extend(["-i", str(wav)])
        ms = int(start * 1000)
        lbl = f"v{i}"
        fparts.append(f"[{i+1}:a]adelay={ms}|{ms},volume=1.32[{lbl}]")
        vlabels.append(f"[{lbl}]")
    fparts.append(f"{''.join(vlabels)}amix=inputs={len(vlabels)}:normalize=0[vo];[bed][vo]amix=inputs=2:duration=first:dropout_transition=2,loudnorm=I=-15:TP=-1.5:LRA=9[aout]")
    subprocess.run(
        ["ffmpeg", "-y", "-loglevel", "error", *inputs, "-filter_complex", ";".join(fparts), "-map", "[aout]", "-ar", "48000", "-ac", "2", str(out_wav)],
        check=True,
    )
    bed_wav.unlink(missing_ok=True)


def build_html(subs: list[dict]) -> str:
    names = [
        "music.png", "search.png", "ai.png", "calendar.png", "clipboard.png",
        "notes.png", "notifications.png", "controls.png", "widgets.png",
        "wallpapers.png", "tools.png", "shelf.png", "taskmgr.png",
        "screentime.png", "dock.png", "closed.png", "desktop.png",
    ]
    data = {n: img_uri(PICS / n) for n in names}
    data["icon"] = img_uri(BRAND / "finotch-icon.png")
    assets_json = json.dumps(data)
    subs_json = json.dumps(subs)

    return f"""<!DOCTYPE html>
<html lang="id"><head><meta charset="utf-8"><style>
*{{box-sizing:border-box;margin:0;padding:0}}
html,body{{width:1920px;height:1080px;overflow:hidden;background:#08090c;color:#f5f7fa;
font-family:'Segoe UI Variable Display','Segoe UI',system-ui,sans-serif;-webkit-font-smoothing:antialiased}}
#stage{{position:relative;width:1920px;height:1080px;overflow:hidden;
background:radial-gradient(ellipse 80% 65% at 50% 42%,#1a1d24 0%,#0c0e13 55%,#050608 100%)}}
.grain{{position:absolute;inset:0;pointer-events:none;opacity:.04;
background-image:radial-gradient(#fff 1px,transparent 0);background-size:3px 3px}}
.vignette{{position:absolute;inset:0;pointer-events:none;
background:radial-gradient(ellipse 75% 70% at 50% 50%,transparent 48%,rgba(0,0,0,.68) 100%)}}
.beam{{position:absolute;top:-20%;width:440px;height:140%;pointer-events:none;
background:linear-gradient(90deg,transparent,rgba(255,255,255,.075),transparent);
transform:skewX(-18deg);filter:blur(34px);opacity:0}}
.scene{{position:absolute;inset:0;display:flex;align-items:center;justify-content:center;
perspective:1800px;opacity:0;pointer-events:none}}
.glass-card{{border-radius:26px;overflow:hidden;position:relative;
border:1px solid rgba(255,255,255,.18);
background:rgba(20,22,28,.55);
box-shadow:0 48px 120px rgba(0,0,0,.78),0 1px 0 rgba(255,255,255,.22) inset}}
.glass-card img{{display:block;width:100%;height:auto}}
.sheen{{position:absolute;inset:0;pointer-events:none;
background:linear-gradient(118deg,rgba(255,255,255,.14) 0%,transparent 32%,transparent 68%,rgba(255,255,255,.05) 100%)}}
.sub-pill{{position:absolute;top:28px;left:50%;transform:translateX(-50%);
padding:10px 26px;border-radius:999px;background:rgba(16,18,24,.72);
border:1px solid rgba(255,255,255,.14);backdrop-filter:blur(18px);
font-size:26px;font-weight:600;letter-spacing:-.2px;white-space:nowrap;
box-shadow:0 16px 40px rgba(0,0,0,.5);z-index:80;opacity:0}}
.sub-pill .w-cur{{color:#ffffff;text-shadow:0 0 18px rgba(255,255,255,.55)}}
.sub-pill .w-done{{color:#d7dde6}}
.sub-pill .w-next{{color:rgba(180,188,200,.42)}}
.badge-tr{{position:absolute;top:34px;right:42px;z-index:75;font-size:16px;
color:rgba(235,240,248,.68);letter-spacing:.3px;display:flex;align-items:center;gap:8px}}
.badge-tr i{{display:inline-block;width:7px;height:7px;border-radius:50%;background:#f5f7fa;box-shadow:0 0 10px rgba(255,255,255,.7)}}
.cap-bottom{{position:absolute;bottom:48px;left:0;right:0;text-align:center;z-index:60;opacity:0}}
.cap-kicker{{font-size:14px;font-weight:700;letter-spacing:4.5px;color:rgba(245,247,250,.56);text-transform:uppercase;margin-bottom:8px}}
.cap-title{{font-size:52px;font-weight:700;letter-spacing:-1.4px;color:#fff}}
.cap-title em{{font-family:Georgia,'Times New Roman',serif;font-style:italic;font-weight:400;color:rgba(245,247,250,.72)}}
.cap-sub{{font-size:20px;color:rgba(220,226,236,.62);margin-top:8px}}
.pill-row{{display:flex;gap:14px;justify-content:center;margin-top:26px}}
.chip{{padding:10px 20px;border-radius:999px;font-size:16px;font-weight:600;
background:rgba(255,255,255,.07);border:1px solid rgba(255,255,255,.16);color:#f5f7fa}}
.cursor{{position:absolute;width:30px;height:30px;z-index:90;pointer-events:none;opacity:0;
filter:drop-shadow(0 6px 14px rgba(0,0,0,.65))}}
.ripple{{position:absolute;width:54px;height:54px;border-radius:50%;
border:2px solid rgba(255,255,255,.85);transform:translate(-50%,-50%) scale(0);opacity:0;z-index:88;pointer-events:none}}
/* Progress bar bottom */
.prog{{position:absolute;left:0;bottom:0;height:3px;background:linear-gradient(90deg,rgba(255,255,255,.25),#ffffff);z-index:95}}
/* Scene 0 chaos strip */
.chaos-card{{width:660px;padding:34px 40px;border-radius:22px;background:rgba(30,30,34,.55);
border:1px solid rgba(255,255,255,.1);text-align:center}}
.chaos-tag{{font-size:15px;letter-spacing:3px;color:rgba(255,140,140,.85);text-transform:uppercase;margin-bottom:12px}}
.chaos-num{{font-size:84px;font-weight:800;letter-spacing:-3px;color:#fff}}
.chaos-sub{{font-size:20px;color:rgba(220,224,230,.6);margin-top:8px}}
/* Scene 4 drive chips */
.drive-bar{{display:flex;align-items:center;gap:10px;padding:12px 16px;border-radius:999px;
background:rgba(20,22,28,.82);border:1px solid rgba(255,255,255,.18);
box-shadow:0 24px 60px rgba(0,0,0,.65);backdrop-filter:blur(20px)}}
.d-chip{{padding:7px 15px;border-radius:10px;font-size:16px;font-weight:700;
background:rgba(255,255,255,.08);color:rgba(240,244,248,.68);border:1px solid rgba(255,255,255,.1)}}
.d-chip.on{{background:rgba(255,255,255,.94);color:#0d0f14;box-shadow:0 0 22px rgba(255,255,255,.35)}}
/* Scene 5 Ask FiNotch mock */
.ask-win{{width:610px;padding:22px 24px;border-radius:24px;background:rgba(18,20,26,.78);
border:1px solid rgba(255,255,255,.2);box-shadow:0 44px 100px rgba(0,0,0,.78);backdrop-filter:blur(24px)}}
.ask-tabs{{display:flex;gap:8px;margin-bottom:16px}}
.a-tab{{padding:6px 16px;border-radius:10px;font-size:14px;font-weight:700;background:rgba(255,255,255,.07);color:rgba(240,244,248,.62)}}
.a-tab.on{{background:rgba(255,255,255,.92);color:#0e1015}}
.bubble-u{{margin-left:auto;max-width:72%;padding:12px 16px;border-radius:14px;background:rgba(255,255,255,.18);
border:1px solid rgba(255,255,255,.22);font-size:16px;font-weight:600;color:#fff;margin-bottom:10px}}
.bubble-a{{max-width:86%;padding:12px 16px;border-radius:14px;background:rgba(255,255,255,.07);
border:1px solid rgba(255,255,255,.12);font-size:15px;color:rgba(240,244,248,.9);line-height:1.45;margin-bottom:16px}}
.ask-input{{padding:12px 18px;border-radius:999px;background:rgba(255,255,255,.08);
border:1px solid rgba(255,255,255,.24);display:flex;justify-content:space-between;align-items:center;font-size:15px}}
.prov-row{{display:flex;flex-wrap:wrap;gap:7px;margin-top:14px}}
.prov{{font-size:12px;font-weight:600;padding:5px 11px;border-radius:8px;background:rgba(255,255,255,.07);color:rgba(230,234,242,.78);border:1px solid rgba(255,255,255,.12)}}
/* Scene 6 settings */
.set-win{{width:980px;border-radius:22px;overflow:hidden;display:flex;
background:rgba(16,18,24,.84);border:1px solid rgba(255,255,255,.2);
box-shadow:0 50px 130px rgba(0,0,0,.85);backdrop-filter:blur(26px)}}
.set-side{{width:225px;padding:24px 18px;background:rgba(255,255,255,.035);border-right:1px solid rgba(255,255,255,.09)}}
.set-item{{padding:10px 14px;border-radius:10px;font-size:15px;color:rgba(225,230,240,.66);margin-bottom:5px}}
.set-item.on{{background:rgba(255,255,255,.12);color:#fff;font-weight:700;border-left:3px solid #fff}}
.set-main{{flex:1;padding:28px 34px}}
.set-card{{padding:16px 20px;border-radius:14px;background:rgba(255,255,255,.05);
border:1px solid rgba(255,255,255,.1);display:flex;justify-content:space-between;align-items:center;margin-bottom:12px}}
.sw{{width:44px;height:24px;border-radius:999px;background:#f5f7fa;position:relative}}
.sw::after{{content:'';position:absolute;right:3px;top:3px;width:18px;height:18px;border-radius:50%;background:#0e1015}}
/* Scene 7 proof bars */
.bar-row{{width:720px;margin:14px auto;text-align:left}}
.bar-lbl{{display:flex;justify-content:space-between;font-size:18px;margin-bottom:7px;font-weight:600}}
.bar-trk{{height:16px;border-radius:999px;background:rgba(255,255,255,.08);overflow:hidden}}
.bar-fill{{height:100%;border-radius:999px}}
</style></head><body>
<div id="stage">
  <div class="grain"></div>
  <div class="beam" id="beam"></div>
  <div class="badge-tr"><i></i>FiNotch v1.0.0 · @itzluthfi</div>
  <div class="sub-pill" id="sub"></div>

  <!-- Scene 0: Problem -> Hero Reveal -->
  <div class="scene" id="s0">
    <div id="s0-chaos" class="chaos-card" style="position:absolute">
      <div class="chaos-tag">Legacy Desktop Apps</div>
      <div class="chaos-num">~320 MB</div>
      <div class="chaos-sub">Electron · WebView2 · Iklan Pencarian · Start Menu Lambat</div>
    </div>
    <div id="s0-hero" style="text-align:center;position:absolute;opacity:0">
      <img id="icon0" style="width:136px;height:136px;border-radius:32px;margin-bottom:26px;
        box-shadow:0 28px 80px rgba(0,0,0,.75),0 0 0 1px rgba(255,255,255,.22)">
      <div style="font-size:112px;font-weight:800;letter-spacing:-4px;line-height:1">
        <span style="font-weight:200;color:rgba(245,247,250,.85)">Fi</span>Notch<span style="opacity:.45">.</span>
      </div>
      <div style="font-size:26px;color:rgba(225,230,240,.68);margin-top:16px;letter-spacing:-.3px">
        Transparent Glass Dynamic Island &amp; Dock for Windows
      </div>
      <div class="pill-row">
        <span class="chip">3.49 MB Rust</span>
        <span class="chip">~25 MB RAM</span>
        <span class="chip">Zero WebView</span>
        <span class="chip">Free &amp; MIT</span>
      </div>
    </div>
  </div>

  <!-- Scene 1: 3D Tilt-to-Flat Desktop Reveal -->
  <div class="scene" id="s1">
    <div id="s1-card" class="glass-card" style="width:1180px">
      <img id="img-desktop"><div class="sheen"></div>
    </div>
  </div>

  <!-- Scene 2: Z-Stack Shelf + Glass Dock -->
  <div class="scene" id="s2">
    <div id="s2-shelf" class="glass-card" style="width:760px;position:absolute">
      <img id="img-shelf"><div class="sheen"></div>
    </div>
    <div id="s2-dock" class="glass-card" style="width:940px;position:absolute;bottom:205px;border-radius:20px">
      <img id="img-dock"><div class="sheen"></div>
    </div>
  </div>

  <!-- Scene 3: Rapid B-Roll Montage -> Music & Widgets 3D Split -->
  <div class="scene" id="s3">
    <div id="s3-montage" class="glass-card" style="width:820px;position:absolute">
      <img id="img-montage"><div class="sheen"></div>
    </div>
    <div id="s3-left" class="glass-card" style="width:650px;position:absolute;opacity:0">
      <img id="img-music"><div class="sheen"></div>
    </div>
    <div id="s3-right" class="glass-card" style="width:650px;position:absolute;opacity:0">
      <img id="img-widgets"><div class="sheen"></div>
    </div>
  </div>

  <!-- Scene 4: Search Drive Filter + OCR Tools + TaskMgr+NPU -->
  <div class="scene" id="s4">
    <div id="s4-tools" class="glass-card" style="width:660px;position:absolute;opacity:0">
      <img id="img-tools"><div class="sheen"></div>
    </div>
    <div id="s4-task" class="glass-card" style="width:760px;position:absolute;opacity:0">
      <img id="img-taskmgr"><div class="sheen"></div>
    </div>
    <div id="s4-search" class="drive-bar" style="position:absolute;bottom:228px;opacity:0">
      <span style="font-size:17px;color:rgba(240,244,248,.62);padding:0 12px">Alt+Space · Cari cepat tanpa Bing</span>
      <span class="d-chip" id="dc-all">All</span>
      <span class="d-chip" id="dc-c">C:</span>
      <span class="d-chip" id="dc-d">D:</span>
      <span class="d-chip on" id="dc-e">E:</span>
    </div>
  </div>

  <!-- Scene 5: Ask FiNotch + 9Router/Gemini DPAPI + Local MCP -->
  <div class="scene" id="s5">
    <div id="s5-ask" class="ask-win" style="position:absolute;left:240px">
      <div class="ask-tabs">
        <span class="a-tab">Apps</span>
        <span class="a-tab on">Ask FiNotch</span>
        <span style="margin-left:auto;font-size:12px;color:rgba(220,226,236,.5);align-self:center">127.0.0.1:47321/mcp</span>
      </div>
      <div class="bubble-u" id="u-msg" style="opacity:0">timer 10 menit</div>
      <div class="bubble-a" id="a-msg" style="opacity:0">
        <b>Timer started for 10 min.</b><br>
        <span style="color:rgba(215,222,232,.7);font-size:13px">Tanpa API key · Langsung jalan lokal · MCP 8 tools aktif</span>
      </div>
      <div class="ask-input">
        <span id="ask-typed" style="color:#fff"></span>
        <span style="font-size:12px;font-weight:700;padding:4px 12px;border-radius:999px;background:#f5f7fa;color:#0d0f14">Kirim</span>
      </div>
      <div class="prov-row">
        <span class="prov">Ollama</span><span class="prov">Gemini</span><span class="prov">OpenRouter</span>
        <span class="prov">Groq</span><span class="prov">OpenAI</span><span class="prov">9Router / Custom</span>
        <span class="prov" style="border-color:rgba(255,255,255,.35);color:#fff">DPAPI Key</span>
      </div>
    </div>
    <div id="s5-ai" class="glass-card" style="width:740px;position:absolute;right:200px">
      <img id="img-ai"><div class="sheen"></div>
    </div>
  </div>

  <!-- Scene 6: Full-Size Native Settings (Glass White) -->
  <div class="scene" id="s6">
    <div id="s6-win" class="set-win">
      <div class="set-side">
        <div style="display:flex;align-items:center;gap:10px;margin-bottom:22px">
          <img id="icon6" style="width:30px;height:30px;border-radius:8px">
          <b style="font-size:17px">FiNotch</b>
        </div>
        <div class="set-item">General</div>
        <div class="set-item">Appearance</div>
        <div class="set-item">Taskbar / Dock</div>
        <div class="set-item on">AI &amp; MCP</div>
        <div class="set-item">14 Languages</div>
      </div>
      <div class="set-main">
        <div style="font-size:28px;font-weight:700;margin-bottom:18px;letter-spacing:-.5px">AI Provider &amp; Glass White</div>
        <div class="set-card"><div><b>Ask FiNotch</b><div style="font-size:13px;color:rgba(215,222,232,.55)">Chat inline &amp; perintah lokal instan</div></div><div class="sw"></div></div>
        <div class="set-card"><div><b>AI Provider &amp; Key (DPAPI)</b><div style="font-size:13px;color:rgba(215,222,232,.55)">Gemini · OpenAI · OpenRouter · Ollama · 9Router</div></div><span class="chip" style="padding:5px 14px;font-size:13px">Saved (DPAPI)</span></div>
        <div class="set-card"><div><b>Transparent Glass Theme</b><div style="font-size:13px;color:rgba(215,222,232,.55)">Aksen putih bersih (#F5F7FA) + Edge Highlight 1px</div></div><div class="sw"></div></div>
        <div class="set-card"><div><b>Local MCP Server</b><div style="font-size:13px;color:rgba(215,222,232,.55)">8 JSON-RPC tools untuk Antigravity, Claude &amp; Cursor</div></div><div class="sw"></div></div>
      </div>
    </div>
  </div>

  <!-- Scene 7: Proof Metrics + Iconic Outro -->
  <div class="scene" id="s7">
    <div id="s7-proof" style="position:absolute;text-align:center">
      <div style="font-size:14px;letter-spacing:4px;color:rgba(235,240,248,.55);text-transform:uppercase;margin-bottom:14px">Efisiensi Nyata di Windows 11</div>
      <div style="font-size:66px;font-weight:800;letter-spacing:-2px;margin-bottom:34px">10× Lebih Ringan.</div>
      <div class="bar-row">
        <div class="bar-lbl"><span>FiNotch (Pure Rust · Direct2D)</span><span>~25 MB RAM · 3.49 MB</span></div>
        <div class="bar-trk"><div id="bar-fi" class="bar-fill" style="width:0%;background:#f5f7fa"></div></div>
      </div>
      <div class="bar-row" style="opacity:.65">
        <div class="bar-lbl"><span>Typical Electron Utility</span><span>~320 MB RAM · 140+ MB</span></div>
        <div class="bar-trk"><div id="bar-el" class="bar-fill" style="width:0%;background:rgba(255,255,255,.32)"></div></div>
      </div>
    </div>
    <div id="s7-outro" style="position:absolute;text-align:center;opacity:0">
      <img id="icon7" style="width:120px;height:120px;border-radius:28px;margin-bottom:22px;
        box-shadow:0 28px 80px rgba(0,0,0,.78),0 0 0 1px rgba(255,255,255,.22)">
      <div style="font-size:96px;font-weight:800;letter-spacing:-3.5px;line-height:1">
        <span style="font-weight:200;color:rgba(245,247,250,.85)">Fi</span>Notch<span style="opacity:.4">.</span>
      </div>
      <div style="font-size:26px;color:rgba(225,230,240,.78);margin-top:16px">github.com/itzluthfi/FiNotch</div>
      <div class="pill-row">
        <span class="chip">@itzluthfi</span>
        <span class="chip">TikTok · Instagram · GitHub</span>
        <span class="chip">Free &amp; MIT Forever</span>
      </div>
    </div>
  </div>

  <div class="cap-bottom" id="cap">
    <div class="cap-kicker" id="ck"></div>
    <div class="cap-title" id="ct"></div>
    <div class="cap-sub" id="cs"></div>
  </div>

  <svg class="cursor" id="cur" viewBox="0 0 28 28">
    <path d="M5 3 L5 23 L10.6 18.2 L14.4 25 L17.6 23.3 L13.8 16.6 L20.8 16.2 Z" fill="#fff" stroke="#0b0d12" stroke-width="1.6" stroke-linejoin="round"/>
  </svg>
  <div class="ripple" id="rip"></div>
  <div class="vignette"></div>
  <div class="prog" id="prog"></div>
</div>

<script>
const A = {assets_json};
const SUBS = {subs_json};
const TOTAL = {TOTAL_DUR};
for (const k of ['desktop','shelf','dock','music','widgets','tools','taskmgr','ai']) {{
  const el = document.getElementById('img-' + k);
  if (el) el.src = A[k + '.png'];
}}
['icon0','icon6','icon7'].forEach(id => document.getElementById(id).src = A.icon);
const MONTAGE = ['calendar.png','clipboard.png','notes.png','screentime.png','controls.png','wallpapers.png'];

const clamp = (v,a,b)=>Math.max(a,Math.min(b,v));
const norm = (t,a,b)=>clamp((t-a)/(b-a),0,1);
const easeOut = x => 1 - Math.pow(1 - x, 3);
const easeInOut = x => x < .5 ? 4*x*x*x : 1 - Math.pow(-2*x+2,3)/2;
const spring = x => x<=0?0:x>=1?1:1 - Math.exp(-6.2*x)*Math.cos(x*9.5);
const lerp = (a,b,x)=>a+(b-a)*x;

const CAPS = [
  [5.3,10.3,'NATIVE DIRECT2D','Tampilan <em>Glass White</em>.', 'Ringan tanpa WebView · Transparan halus · Edge highlight 1px'],
  [10.7,15.7,'SHELF &amp; GLASS DOCK','Tarik. <em>Lepas.</em> Meluncur.','Rak file sementara &amp; Dock kaca dengan animasi pegas'],
  [16.1,21.7,'ALL-IN-ONE HUB','15 Tab. <em>Satu</em> Pulau.','Musik, lirik, kalender, clipboard, catatan, shalat, timer &amp; kontrol'],
  [22.1,28.7,'POWER UTILITIES','OCR, TaskMgr+NPU &amp; <em>Filter Disk</em>.','Offline OCR · Konverter lokal · Search cepat [All | C: | D: | E:]'],
  [29.1,34.7,'AI &amp; MCP BRIDGE','<em>Ask FiNotch</em> &amp; Server MCP.','Perintah lokal instan · Gemini / 9Router / Ollama (DPAPI) · 8 tools JSON-RPC'],
  [35.1,40.7,'FULL CUSTOMIZATION','Pengaturan <em>Penuh</em> di Notch.','Klik gerigi kiri atas · 14 bahasa · Kustomisasi tanpa restart'],
];

const $ = id => document.getElementById(id);
function showScene(id, t, s, e) {{
  const el = $(id);
  const fin = norm(t, s, s+0.42), fout = 1 - norm(t, e-0.38, e);
  const op = (t>=s && t<=e) ? Math.min(fin, fout) : 0;
  el.style.opacity = op.toFixed(3);
  return op;
}}

window.__seek = function(t) {{
  $('prog').style.width = ((t / TOTAL) * 100).toFixed(2) + '%';

  // Diagonal white glass-sheen beam across scene transitions
  let bOp = 0, bX = -500;
  for (const tc of [1.75, 5.2, 10.6, 16.0, 22.0, 29.0, 35.0, 41.1]) {{
    if (Math.abs(t - tc) < 0.42) {{
      const p = norm(t, tc-0.42, tc+0.42);
      bX = lerp(-460, 2060, easeInOut(p));
      bOp = Math.sin(p * Math.PI) * 0.95;
    }}
  }}
  $('beam').style.left = bX + 'px';
  $('beam').style.opacity = bOp.toFixed(3);

  // Scene 0: Problem -> Hero Reveal
  showScene('s0', t, 0, 5.45);
  const c0 = norm(t, 0, 0.35), c0out = norm(t, 1.45, 2.0);
  $('s0-chaos').style.opacity = (Math.min(c0, 1-c0out)).toFixed(3);
  $('s0-chaos').style.transform = `scale(${{lerp(1.06, 0.92, c0out).toFixed(3)}})`;
  $('s0-chaos').style.filter = `blur(${{(c0out*16).toFixed(1)}}px)`;
  const h0 = spring(norm(t, 1.78, 2.95));
  $('s0-hero').style.opacity = norm(t, 1.75, 2.25).toFixed(3);
  $('s0-hero').style.transform = `translateY(${{lerp(36, 0, h0).toFixed(1)}}px) scale(${{lerp(0.92, 1.0, h0).toFixed(3)}})`;

  // Scene 1: 3D Tilt-to-Flat Desktop Reveal
  showScene('s1', t, 5.05, 10.85);
  const p1 = easeOut(norm(t, 5.15, 7.35));
  const drift1 = (t - 5.15) * 0.008;
  $('s1-card').style.transform = `rotateX(${{lerp(18, 0, p1).toFixed(2)}}deg) rotateY(${{lerp(-14, 2, p1).toFixed(2)}}deg) scale(${{(lerp(0.86, 0.98, p1) + drift1).toFixed(3)}})`;

  // Scene 2: Z-Stack Shelf + Dock parallax
  showScene('s2', t, 10.45, 16.25);
  const p2 = spring(norm(t, 10.6, 12.1));
  const pan2 = norm(t, 10.6, 16.0);
  $('s2-shelf').style.transform = `translate3d(${{lerp(-40, 18, pan2).toFixed(1)}}px, ${{lerp(40, -110, p2).toFixed(1)}}px, 40px) rotateX(${{lerp(14, 4, p2).toFixed(2)}}deg) rotateY(${{lerp(10, -4, p2).toFixed(2)}}deg) scale(${{lerp(0.88, 1.02, p2).toFixed(3)}})`;
  $('s2-dock').style.transform = `translate3d(${{lerp(35, -18, pan2).toFixed(1)}}px, ${{lerp(90, 0, p2).toFixed(1)}}px, 90px) scale(${{lerp(0.88, 1.02, p2).toFixed(3)}})`;

  // Scene 3: Rapid B-roll Montage -> 3D Split Music/Widgets
  showScene('s3', t, 15.85, 22.25);
  if (t < 19.6) {{
    const mIdx = Math.min(MONTAGE.length - 1, Math.floor(Math.max(0, t - 16.0) / 0.6));
    const local = ((t - 16.0) % 0.6) / 0.6;
    const ms = spring(Math.min(1, local * 1.4));
    $('img-montage').src = A[MONTAGE[mIdx]];
    $('s3-montage').style.opacity = '1';
    $('s3-montage').style.transform = `scale(${{lerp(0.92, 1.04, ms).toFixed(3)}}) rotateY(${{lerp(mIdx%2===0?-8:8, 0, ms).toFixed(2)}}deg)`;
    $('s3-left').style.opacity = '0'; $('s3-right').style.opacity = '0';
  }} else {{
    $('s3-montage').style.opacity = '0';
    const sp = spring(norm(t, 19.6, 20.6));
    $('s3-left').style.opacity = sp.toFixed(3);
    $('s3-right').style.opacity = sp.toFixed(3);
    $('s3-left').style.transform = `translateX(${{lerp(-420, -345, sp).toFixed(1)}}px) translateY(-28px) rotateY(10deg) scale(${{lerp(0.88, 1.0, sp).toFixed(3)}})`;
    $('s3-right').style.transform = `translateX(${{lerp(420, 345, sp).toFixed(1)}}px) translateY(-28px) rotateY(-10deg) scale(${{lerp(0.88, 1.0, sp).toFixed(3)}})`;
  }}

  // Scene 4: OCR -> TaskMgr+NPU + Search Drive Filter
  showScene('s4', t, 21.85, 29.25);
  const p4a = spring(norm(t, 22.0, 23.0));
  const focusTask = easeInOut(norm(t, 24.4, 25.3));
  $('s4-tools').style.opacity = lerp(1, 0.35, focusTask).toFixed(3);
  $('s4-tools').style.filter = `blur(${{(focusTask*7).toFixed(1)}}px)`;
  $('s4-tools').style.transform = `translateX(${{lerp(-480, -390, p4a).toFixed(1)}}px) translateY(-60px) rotateY(11deg) scale(${{lerp(0.95, 0.84, focusTask).toFixed(3)}})`;
  $('s4-task').style.opacity = norm(t, 22.3, 23.2).toFixed(3);
  $('s4-task').style.transform = `translateX(${{lerp(360, 120, focusTask).toFixed(1)}}px) translateY(-65px) rotateY(${{lerp(-11, 0, focusTask).toFixed(2)}}deg) scale(${{lerp(0.9, 1.03, focusTask).toFixed(3)}})`;
  const sb = spring(norm(t, 25.0, 25.8));
  $('s4-search').style.opacity = sb.toFixed(3);
  $('s4-search').style.transform = `translateY(${{lerp(30, 0, sb).toFixed(1)}}px)`;
  const clickedE = t >= 26.25;
  $('dc-all').className = 'd-chip' + (!clickedE ? ' on' : '');
  $('dc-e').className = 'd-chip' + (clickedE ? ' on' : '');

  // Scene 5: Ask FiNotch + 9Router/Gemini + AI Grid
  showScene('s5', t, 28.85, 35.25);
  const p5 = spring(norm(t, 29.0, 30.2));
  $('s5-ask').style.transform = `translateY(${{lerp(36, -34, p5).toFixed(1)}}px) rotateY(${{lerp(12, 4, p5).toFixed(2)}}deg)`;
  $('s5-ai').style.transform = `translateY(${{lerp(60, -34, p5).toFixed(1)}}px) rotateY(${{lerp(-18, -10, p5).toFixed(2)}}deg) scale(0.92)`;
  $('s5-ai').style.filter = 'blur(1.5px)';
  const cmd = 'timer 10 menit';
  const typedLen = Math.floor(clamp((t - 31.1) / 0.95, 0, 1) * cmd.length);
  $('ask-typed').textContent = t < 32.35 ? (cmd.slice(0, typedLen) + (Math.floor(t*4)%2===0?'|':'')) : 'Tanya atau ketik perintah…';
  $('u-msg').style.opacity = norm(t, 32.35, 32.65).toFixed(3);
  $('a-msg').style.opacity = norm(t, 32.85, 33.25).toFixed(3);

  // Scene 6: Native Settings (3D Tilt-to-Flat)
  showScene('s6', t, 34.85, 41.25);
  const p6 = spring(norm(t, 35.0, 36.4));
  $('s6-win').style.transform = `translateY(${{lerp(30, -32, p6).toFixed(1)}}px) rotateX(${{lerp(14, 0, p6).toFixed(2)}}deg) rotateY(${{lerp(-10, 0, p6).toFixed(2)}}deg) scale(${{lerp(0.9, 1.0, p6).toFixed(3)}})`;

  // Scene 7: Proof Bars -> Iconic Outro
  showScene('s7', t, 40.95, 48.0);
  const pfOut = norm(t, 43.8, 44.35);
  $('s7-proof').style.opacity = (1 - pfOut).toFixed(3);
  const bf = easeOut(norm(t, 41.3, 42.6));
  $('bar-fi').style.width = (8 * bf).toFixed(1) + '%';
  $('bar-el').style.width = (92 * bf).toFixed(1) + '%';
  const ot = spring(norm(t, 44.2, 45.2));
  $('s7-outro').style.opacity = norm(t, 44.15, 44.75).toFixed(3);
  $('s7-outro').style.transform = `translateY(${{lerp(28, 0, ot).toFixed(1)}}px) scale(${{lerp(0.94, 1.0, ot).toFixed(3)}})`;

  // Bottom editorial caption
  let capOn = false;
  for (const [s, e, k, ti, su] of CAPS) {{
    if (t >= s && t <= e) {{
      const op = Math.min(norm(t, s, s+0.35), 1 - norm(t, e-0.35, e));
      $('cap').style.opacity = op.toFixed(3);
      $('cap').style.transform = `translateY(${{lerp(14, 0, easeOut(norm(t,s,s+0.4))).toFixed(1)}}px)`;
      $('ck').innerHTML = k; $('ct').innerHTML = ti; $('cs').innerHTML = su;
      capOn = true; break;
    }}
  }}
  if (!capOn) $('cap').style.opacity = '0';

  // Human-like curved cursor + click ripples
  let cx = -100, cy = -100, cop = 0, clickT = -1;
  if (t>=5.6 && t<=7.2) {{ const x=easeInOut(norm(t,5.6,6.3)); cx=lerp(1260,960,x); cy=lerp(560,218,x); cop=1; clickT=6.35; }}
  else if (t>=25.5 && t<=27.0) {{ const x=easeInOut(norm(t,25.5,26.2)); cx=lerp(820,1180,x); cy=lerp(720,828,x); cop=1; clickT=26.25; }}
  else if (t>=30.1 && t<=31.4) {{ const x=easeInOut(norm(t,30.1,30.75)); cx=lerp(700,455,x); cy=lerp(660,590,x); cop=1; clickT=30.8; }}
  const press = (clickT>0 && Math.abs(t-clickT)<0.12) ? 0.86 : 1;
  $('cur').style.opacity = cop;
  $('cur').style.transform = `translate(${{cx.toFixed(1)}}px, ${{cy.toFixed(1)}}px) scale(${{press}})`;
  if (clickT>0 && t>=clickT && t<=clickT+0.55) {{
    const rp = norm(t, clickT, clickT+0.55);
    $('rip').style.left = (cx+4)+'px'; $('rip').style.top = (cy+4)+'px';
    $('rip').style.opacity = (1 - rp).toFixed(3);
    $('rip').style.transform = `translate(-50%,-50%) scale(${{lerp(0.2, 2.2, easeOut(rp)).toFixed(2)}})`;
  }} else $('rip').style.opacity = '0';

  // Real-time word-by-word kinetic subtitle pill (Glass White theme!)
  const active = SUBS.find(s => t >= s.s && t <= s.e);
  if (active) {{
    const op = Math.min(norm(t, active.s, active.s+0.14), 1-norm(t, active.e-0.18, active.e));
    $('sub').style.opacity = op.toFixed(3);
    $('sub').innerHTML = active.words.map(w => {{
      const cls = (t >= w.s && t < w.e) ? 'w-cur' : (t >= w.e ? 'w-done' : 'w-next');
      return `<span class="${{cls}}">${{w.w}}</span>`;
    }}).join(' ');
  }} else $('sub').style.opacity = '0';
}};
window.__seek(0);
</script></body></html>"""


def main():
    print("1/3 Synthesizing ambient bed + tactile foley + cached 1.0x Sulafat voice...", flush=True)
    synthesize_audio(AUDIO_OUT)
    subs = build_subtitle_timeline()
    html_path = ROOT / "scripts" / "_trailer_v3.html"
    html_path.write_text(build_html(subs), encoding="utf-8")

    total_frames = int(TOTAL_DUR * FPS)
    print(f"2/3 Rendering {total_frames} frames ({W}x{H} @ {FPS}fps) via Playwright -> FFmpeg...", flush=True)
    ff = subprocess.Popen(
        [
            "ffmpeg", "-y", "-loglevel", "error",
            "-f", "image2pipe", "-framerate", str(FPS), "-vcodec", "mjpeg", "-i", "-",
            "-i", str(AUDIO_OUT),
            "-c:v", "libx264", "-preset", "medium", "-crf", "17", "-pix_fmt", "yuv420p",
            "-c:a", "aac", "-b:a", "192k", "-shortest", "-movflags", "+faststart",
            str(FINAL_OUT),
        ],
        stdin=subprocess.PIPE,
    )
    assert ff.stdin is not None
    with sync_playwright() as p:
        browser = p.chromium.launch(headless=True)
        page = browser.new_page(viewport={"width": W, "height": H}, device_scale_factor=1)
        page.goto(html_path.as_uri(), wait_until="load")
        page.wait_for_timeout(400)
        for fi in range(total_frames):
            t = fi / FPS
            page.evaluate(f"window.__seek({t:.4f})")
            jpg = page.screenshot(type="jpeg", quality=92)
            ff.stdin.write(jpg)
            if fi % 180 == 0:
                print(f"    frame {fi}/{total_frames} ({t:.1f}s)", flush=True)
        browser.close()
    ff.stdin.close()
    rc = ff.wait()
    if rc != 0:
        sys.exit(rc)
    html_path.unlink(missing_ok=True)
    print(f"3/3 OK: {FINAL_OUT} ({FINAL_OUT.stat().st_size / (1024*1024):.2f} MB, {TOTAL_DUR:.1f}s)", flush=True)


if __name__ == "__main__":
    main()
