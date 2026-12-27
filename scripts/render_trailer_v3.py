"""Renders FiNotch Trailer v3 (1920x1080 @ 30fps) with MATHEMATICALLY EXACT
audio-visual sync driven directly by scripts/_vo_v3/manifest.json:

- 9 distinct scenes, 9 matched 1.0x Sulafat female Indonesian voice clips.
- ZERO overlapping narration, ZERO truncated words, ZERO silent un-narrated scenes.
- Scene lengths = lead_pad + exact_wav_duration + tail_pad.
- All transitions, cursor clicks, typing animations, drive filter clicks, proof bars,
  subtitles, and tactile foley SFX are computed directly from those exact timestamps!
- Aesthetic: Pure transparent smoked glass + crisp white (#F5F7FA) accent, zero PixelPerch.
"""

import base64
import json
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
VO_DIR = ROOT / "scripts" / "_vo_v3"
MANIFEST = VO_DIR / "manifest.json"
AUDIO_OUT = ROOT / "scripts" / "_v3_audio.wav"
FINAL_OUT = ROOT / "dist" / "finotch-showcase-v3.mp4"

W, H, FPS = 1920, 1080, 30

# Each scene maps 1-to-1 to a real generated Sulafat clip in manifest.json.
# (scene_id, wav_file, lead_pad, tail_pad, min_dur)
SCENE_SPECS = [
    ("s0", "v3_0.wav", 0.35, 0.65, 5.0),      # Hero Reveal
    ("s1", "v3_1.wav", 0.30, 0.60, 5.2),      # Glass White 3D Desktop Reveal
    ("s2", "v3_2.wav", 0.30, 0.60, 4.9),      # Shelf + Glass Dock Z-stack
    ("s2b", "v4_dock.wav", 0.30, 0.65, 7.2),  # 4-Edge Glass Dock + Independent Colors
    ("s2c", "v4_cats.wav", 0.30, 0.65, 6.0),  # 13 Real Oneko Cursor Cats
    ("s3", "v3_3.wav", 0.30, 0.60, 5.8),      # 6-Panel B-roll Montage -> Split Music/Widgets
    ("s4", "v3_4.wav", 0.30, 0.60, 6.2),      # OCR + TaskMgr+NPU + Search Drive Filter
    ("s5", "v4_ask.wav", 0.30, 0.65, 7.8),    # Ask FiNotch v1.7.0 Thinking Pip + Stop/Salin + 6 Chips
    ("s6", "v3_6.wav", 0.30, 0.60, 5.5),      # Full-Size Settings (15 languages)
    ("s7a", "v3_proof.wav", 0.30, 0.70, 4.6), # 10x Lighter Proof Bars
    ("s7b", "v3_7.wav", 0.30, 1.35, 5.6),     # Iconic Outro CTA
]


def img_uri(path: Path) -> str:
    b64 = base64.b64encode(path.read_bytes()).decode("ascii")
    mime = "image/png" if path.suffix.lower() == ".png" else "image/webp"
    return f"data:{mime};base64,{b64}"


def probe_dur(p: Path) -> float:
    return float(
        subprocess.run(
            ["ffprobe", "-v", "error", "-show_entries", "format=duration", "-of", "default=noprint_wrappers=1:nokey=1", str(p)],
            capture_output=True, text=True, check=True,
        ).stdout.strip()
    )


def build_timeline() -> tuple[list[dict], float]:
    """Compute exact non-overlapping scene & voice boundaries from real WAV lengths."""
    meta = {}
    if MANIFEST.exists():
        for entry in json.loads(MANIFEST.read_text(encoding="utf-8")):
            meta[entry["file"]] = entry

    scenes = []
    cursor = 0.0
    for sid, fname, lead, tail, min_dur in SCENE_SPECS:
        wav = VO_DIR / fname
        if not wav.exists():
            raise FileNotFoundError(f"Missing voice clip {wav}. Run scripts/gen_vo_v3.py first.")
        dur_vo = probe_dur(wav)
        display = meta.get(fname, {}).get("display", fname)
        scene_dur = max(min_dur, lead + dur_vo + tail)
        s0 = cursor
        s1 = s0 + scene_dur
        vo_s = s0 + lead
        vo_e = vo_s + dur_vo

        words = display.split()
        weights = [max(2.0, len(re.sub(r"[^a-zA-Z0-9,]", "", w)) * 0.85) + (2.0 if w.endswith((".", ",")) else 0.0) for w in words]
        total_w = sum(weights)
        wt_cur = vo_s
        wlist = []
        for w, wt in zip(words, weights):
            wd = dur_vo * (wt / total_w)
            wlist.append({"w": w, "s": round(wt_cur, 3), "e": round(wt_cur + wd, 3)})
            wt_cur += wd

        scenes.append({
            "id": sid, "file": fname, "s": round(s0, 3), "e": round(s1, 3),
            "dur": round(scene_dur, 3), "vo_s": round(vo_s, 3), "vo_e": round(vo_e, 3),
            "vo_dur": round(dur_vo, 3), "display": display, "words": wlist,
        })
        cursor = s1
    return scenes, round(cursor, 3)


def synthesize_audio(scenes: list[dict], total_dur: float, out_wav: Path) -> None:
    sr = 48000
    n = int(sr * total_dur)
    l = np.zeros(n, dtype=np.float32)
    r = np.zeros(n, dtype=np.float32)

    def hz(m):
        return 440.0 * (2.0 ** ((m - 69.0) / 12.0))

    def pad(s0, dur, notes, amp=0.040):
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
        norm_v = max(1, len(notes))
        l[i0:i0 + length] += (sl / norm_v) * env * amp
        r[i0:i0 + length] += (sr_buf / norm_v) * env * amp

    def sub_thud(at_s, amp=0.115):
        i0 = int(at_s * sr)
        length = min(int(0.32 * sr), n - i0)
        if length <= 0:
            return
        t = np.arange(length, dtype=np.float32) / sr
        f = 78.0 * np.exp(-t * 14.0) + 34.0
        sig = np.sin(2 * np.pi * np.cumsum(f) / sr) * np.exp(-t * 11.5) * amp
        l[i0:i0 + length] += sig
        r[i0:i0 + length] += sig

    def tick(at_s, freq=1750.0, amp=0.050):
        i0 = int(at_s * sr)
        length = min(int(0.036 * sr), n - i0)
        if length <= 0:
            return
        t = np.arange(length, dtype=np.float32) / sr
        sig = np.sin(2 * np.pi * freq * t * np.exp(-t * 24.0)) * np.exp(-t * 120.0) * amp
        l[i0:i0 + length] += sig
        r[i0:i0 + length] += sig

    def whoosh(center_s, dur_s=0.68, amp=0.105):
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

    def chime(at_s, notes=(72, 79, 83), amp=0.048):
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

    # Ambient chords with gentle negative-space breath right before Outro
    outro_s = scenes[-1]["s"]
    chords = [[48, 55, 59, 62, 67], [45, 52, 55, 59, 64], [53, 57, 60, 64, 69], [55, 59, 62, 64, 71]]
    pos = 0.0
    idx = 0
    while pos < outro_s - 0.55:
        pad(pos, min(5.2, outro_s - 0.4 - pos), chords[idx % len(chords)], amp=0.042)
        pos += 4.6
        idx += 1
    pad(outro_s, total_dur - outro_s, [48, 55, 60, 64, 71], amp=0.05)

    # Synced transition whooshes & lock-in thuds
    for sc in scenes[1:]:
        whoosh(sc["s"], 0.70, 0.115)
        sub_thud(sc["s"] + 0.18, 0.11)

    # Rapid montage clicks during first 58% of s3
    s3 = scenes[3]
    step = (s3["dur"] * 0.58) / 6.0
    for k in range(6):
        tick(s3["s"] + 0.15 + k * step, 1480.0 + k * 85.0, 0.046)

    # Cursor clicks & Ask FiNotch keystrokes synced dynamically to each scene!
    tick(scenes[1]["s"] + 1.15, 1950.0, 0.065)  # notch open
    s4 = scenes[4]
    tick(s4["s"] + s4["dur"] * 0.58, 1950.0, 0.065)  # drive E: click
    s5 = scenes[5]
    type_start = s5["s"] + s5["dur"] * 0.25
    for k in range(11):
        tick(type_start + k * 0.075, 2250.0, 0.025)
    chime(s5["s"] + s5["dur"] * 0.56, (74, 79, 86), 0.046)  # Ask FiNotch reply

    # Intro & Outro chimes
    chime(0.25, (72, 76, 83), 0.048)
    chime(outro_s + 0.15, (72, 79, 83, 88), 0.055)

    fi = np.minimum(np.arange(n, dtype=np.float32) / (0.45 * sr), 1.0)
    fo = np.minimum(np.arange(n, dtype=np.float32)[::-1] / (1.8 * sr), 1.0)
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

    inputs = ["-i", str(bed_wav)]
    fparts = ["[0:a]volume=0.80[bed]"]
    vlabels = []
    for i, sc in enumerate(scenes):
        inputs.extend(["-i", str(VO_DIR / sc["file"])])
        ms = int(sc["vo_s"] * 1000)
        lbl = f"v{i}"
        fparts.append(f"[{i+1}:a]adelay={ms}|{ms},volume=1.35[{lbl}]")
        vlabels.append(f"[{lbl}]")
    fparts.append(
        f"{''.join(vlabels)}amix=inputs={len(vlabels)}:normalize=0[vo];"
        f"[bed][vo]amix=inputs=2:duration=first:dropout_transition=2,loudnorm=I=-15:TP=-1.5:LRA=9[aout]"
    )
    subprocess.run(
        ["ffmpeg", "-y", "-loglevel", "error", *inputs, "-filter_complex", ";".join(fparts), "-map", "[aout]", "-ar", "48000", "-ac", "2", str(out_wav)],
        check=True,
    )
    bed_wav.unlink(missing_ok=True)


def build_html(scenes: list[dict], total_dur: float) -> str:
    names = [
        "music.png", "ai.png", "calendar.png", "clipboard.png",
        "notes.png", "controls.png", "widgets.png", "wallpapers.png",
        "tools.png", "shelf.png", "taskmgr.png", "screentime.png",
        "dock.png", "desktop.png",
    ]
    data = {n: img_uri(PICS / n) for n in names}
    data["icon"] = img_uri(BRAND / "finotch-icon.png")
    data["qris"] = img_uri(ROOT / "res" / "qris.png")
    for pfile in (ROOT / "res" / "pets").glob("*.png"):
        data["pet_" + pfile.stem] = img_uri(pfile)
    assets_json = json.dumps(data)
    scenes_json = json.dumps(scenes, ensure_ascii=False)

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
border:1px solid rgba(255,255,255,.18);background:rgba(20,22,28,.55);
box-shadow:0 48px 120px rgba(0,0,0,.78),0 1px 0 rgba(255,255,255,.22) inset}}
.glass-card img{{display:block;width:100%;height:auto}}
.sheen{{position:absolute;inset:0;pointer-events:none;
background:linear-gradient(118deg,rgba(255,255,255,.14) 0%,transparent 32%,transparent 68%,rgba(255,255,255,.05) 100%)}}
.sub-pill{{position:absolute;top:28px;left:50%;transform:translateX(-50%);
padding:10px 26px;border-radius:999px;background:rgba(16,18,24,.76);
border:1px solid rgba(255,255,255,.15);backdrop-filter:blur(18px);
font-size:25px;font-weight:600;letter-spacing:-.2px;white-space:nowrap;
box-shadow:0 16px 40px rgba(0,0,0,.5);z-index:80;opacity:0}}
.sub-pill .w-cur{{color:#fff;text-shadow:0 0 18px rgba(255,255,255,.6)}}
.sub-pill .w-done{{color:#dce2eb}}
.sub-pill .w-next{{color:rgba(180,188,200,.42)}}
.badge-tr{{position:absolute;top:34px;right:42px;z-index:75;font-size:16px;
color:rgba(235,240,248,.68);letter-spacing:.3px;display:flex;align-items:center;gap:8px}}
.badge-tr i{{display:inline-block;width:7px;height:7px;border-radius:50%;background:#f5f7fa;box-shadow:0 0 10px rgba(255,255,255,.7)}}
.cap-bottom{{position:absolute;bottom:48px;left:0;right:0;text-align:center;z-index:60;opacity:0}}
.cap-kicker{{font-size:14px;font-weight:700;letter-spacing:4.5px;color:rgba(245,247,250,.56);text-transform:uppercase;margin-bottom:8px}}
.cap-title{{font-size:50px;font-weight:700;letter-spacing:-1.4px;color:#fff}}
.cap-title em{{font-family:Georgia,'Times New Roman',serif;font-style:italic;font-weight:400;color:rgba(245,247,250,.72)}}
.cap-sub{{font-size:20px;color:rgba(220,226,236,.62);margin-top:8px}}
.pill-row{{display:flex;gap:14px;justify-content:center;margin-top:26px}}
.chip{{padding:10px 20px;border-radius:999px;font-size:16px;font-weight:600;
background:rgba(255,255,255,.07);border:1px solid rgba(255,255,255,.16);color:#f5f7fa}}
.cursor{{position:absolute;width:30px;height:30px;z-index:90;pointer-events:none;opacity:0;
filter:drop-shadow(0 6px 14px rgba(0,0,0,.65))}}
.ripple{{position:absolute;width:54px;height:54px;border-radius:50%;
border:2px solid rgba(255,255,255,.85);transform:translate(-50%,-50%) scale(0);opacity:0;z-index:88;pointer-events:none}}
.prog{{position:absolute;left:0;bottom:0;height:3px;background:linear-gradient(90deg,rgba(255,255,255,.25),#ffffff);z-index:95}}
.drive-bar{{display:flex;align-items:center;gap:10px;padding:12px 18px;border-radius:999px;
background:rgba(20,22,28,.86);border:1px solid rgba(255,255,255,.18);
box-shadow:0 24px 60px rgba(0,0,0,.65);backdrop-filter:blur(20px)}}
.d-chip{{width:52px;text-align:center;padding:7px 0;border-radius:10px;font-size:16px;font-weight:700;
background:rgba(255,255,255,.08);color:rgba(240,244,248,.68);border:1px solid rgba(255,255,255,.1)}}
.d-chip.on{{background:rgba(255,255,255,.94);color:#0d0f14;box-shadow:0 0 22px rgba(255,255,255,.35)}}
.ask-win{{width:640px;padding:24px 26px;border-radius:24px;background:rgba(18,20,26,.82);
border:1px solid rgba(255,255,255,.2);box-shadow:0 44px 100px rgba(0,0,0,.78);backdrop-filter:blur(24px)}}
.ask-tabs{{display:flex;gap:8px;margin-bottom:16px}}
.a-tab{{padding:6px 16px;border-radius:10px;font-size:14px;font-weight:700;background:rgba(255,255,255,.07);color:rgba(240,244,248,.62)}}
.a-tab.on{{background:rgba(255,255,255,.92);color:#0e1015}}
.bubble-u{{margin-left:auto;max-width:72%;padding:12px 16px;border-radius:14px;background:rgba(255,255,255,.18);
border:1px solid rgba(255,255,255,.22);font-size:16px;font-weight:600;color:#fff;margin-bottom:10px}}
.bubble-a{{max-width:88%;padding:12px 16px;border-radius:14px;background:rgba(255,255,255,.07);
border:1px solid rgba(255,255,255,.12);font-size:15px;color:rgba(240,244,248,.92);line-height:1.45;margin-bottom:16px}}
.ask-input{{padding:12px 18px;border-radius:999px;background:rgba(255,255,255,.08);
border:1px solid rgba(255,255,255,.24);display:flex;justify-content:space-between;align-items:center;font-size:15px}}
.prov-row{{display:flex;flex-wrap:wrap;gap:6px;margin-top:14px;justify-content:space-between}}
.prov{{font-size:11.5px;font-weight:600;padding:5px 10px;border-radius:8px;white-space:nowrap;
background:rgba(255,255,255,.07);color:rgba(230,234,242,.8);border:1px solid rgba(255,255,255,.12)}}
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
.bar-row{{width:760px;margin:16px auto;text-align:left}}
.bar-lbl{{display:flex;justify-content:space-between;font-size:19px;margin-bottom:8px;font-weight:600}}
.bar-trk{{height:18px;border-radius:999px;background:rgba(255,255,255,.08);overflow:hidden}}
.bar-fill{{height:100%;border-radius:999px}}
</style></head><body>
<div id="stage">
  <div class="grain"></div>
  <div class="beam" id="beam"></div>
  <div class="badge-tr"><i></i>FiNotch v1.7.0 · @itzluthfi</div>
  <div class="sub-pill" id="sub"></div>

  <!-- s0: Clean Hero Reveal straight from frame 1 -->
  <div class="scene" id="s0">
    <div id="s0-hero" style="text-align:center">
      <img id="icon0" style="width:136px;height:136px;border-radius:32px;margin-bottom:26px;
        box-shadow:0 28px 80px rgba(0,0,0,.75),0 0 0 1px rgba(255,255,255,.22)">
      <div style="font-size:112px;font-weight:800;letter-spacing:-4px;line-height:1">
        <span style="font-weight:200;color:rgba(245,247,250,.85)">Fi</span>Notch<span style="opacity:.45">.</span>
      </div>
      <div style="font-size:26px;color:rgba(225,230,240,.68);margin-top:16px;letter-spacing:-.3px">
        Transparent Glass Dynamic Island &amp; Dock for Windows
      </div>
      <div class="pill-row">
        <span class="chip">3.76 MB Rust</span>
        <span class="chip">~26 MB RAM</span>
        <span class="chip">Zero WebView</span>
        <span class="chip">Free &amp; MIT</span>
      </div>
    </div>
  </div>

  <!-- s1: 3D Tilt-to-Flat Desktop Reveal -->
  <div class="scene" id="s1">
    <div id="s1-card" class="glass-card" style="width:1180px">
      <img id="img-desktop"><div class="sheen"></div>
    </div>
  </div>

  <!-- s2: Z-Stack Shelf + Dock -->
  <div class="scene" id="s2">
    <div id="s2-shelf" class="glass-card" style="width:760px;position:absolute">
      <img id="img-shelf"><div class="sheen"></div>
    </div>
    <div id="s2-dock" class="glass-card" style="width:940px;position:absolute;bottom:205px;border-radius:20px">
      <img id="img-dock"><div class="sheen"></div>
    </div>
  </div>

  <!-- s2b: 4-Edge Glass Dock (Bottom / Right / Top / Left) + Independent Glass Colors -->
  <div class="scene" id="s2b">
    <div id="s2b-monitor" style="position:relative;width:1120px;height:560px;border-radius:26px;overflow:hidden;
      border:1px solid rgba(255,255,255,.2);box-shadow:0 44px 120px rgba(0,0,0,.8);
      background:radial-gradient(ellipse at 35% 30%,rgba(66,78,108,.48),rgba(14,17,24,.96) 65%)">
      <div style="position:absolute;inset:0;background:linear-gradient(125deg,rgba(255,255,255,.06),transparent 45%,rgba(140,180,255,.06))"></div>
      <div style="position:absolute;top:0;left:50%;transform:translateX(-50%);padding:8px 26px;
        border-radius:0 0 18px 18px;background:rgba(12,14,18,.92);border:1px solid rgba(255,255,255,.16);
        border-top:0;font-size:15px;font-weight:700;letter-spacing:.3px">FiNotch · 21:55</div>
      <div id="s2b-label" style="position:absolute;left:50%;top:50%;transform:translate(-50%,-50%);text-align:center">
        <div style="font-size:13px;letter-spacing:3px;text-transform:uppercase;color:rgba(240,244,248,.58);margin-bottom:8px">Taskbar Posisi Bebas</div>
        <div id="s2b-edge-txt" style="font-size:66px;font-weight:800;letter-spacing:-2px">BOTTOM</div>
        <div id="s2b-swatches" style="display:flex;gap:10px;justify-content:center;margin-top:16px">
          <span style="padding:6px 14px;border-radius:999px;font-size:13px;font-weight:600;border:1px solid rgba(255,255,255,.2);background:rgba(255,255,255,.14)">Clear</span>
          <span style="padding:6px 14px;border-radius:999px;font-size:13px;font-weight:600;border:1px solid rgba(255,255,255,.2);background:rgba(14,16,21,.88)">Dark</span>
          <span style="padding:6px 14px;border-radius:999px;font-size:13px;font-weight:600;border:1px solid rgba(255,255,255,.35);background:rgba(240,244,248,.88);color:#111">Light</span>
          <span style="padding:6px 14px;border-radius:999px;font-size:13px;font-weight:600;border:1px solid rgba(255,255,255,.18);background:#000">OLED</span>
          <span style="padding:6px 14px;border-radius:999px;font-size:13px;font-weight:600;border:1px solid rgba(125,200,255,.4);background:rgba(14,44,70,.85)">Ocean</span>
          <span style="padding:6px 14px;border-radius:999px;font-size:13px;font-weight:600;border:1px solid rgba(215,160,240,.4);background:rgba(54,27,58,.85)">Plum</span>
        </div>
      </div>
      <div id="s2b-dock" style="position:absolute;display:flex;gap:12px;padding:12px 18px;border-radius:20px;
        border:1px solid rgba(255,255,255,.28);backdrop-filter:blur(22px);box-shadow:0 20px 60px rgba(0,0,0,.65);
        align-items:center;justify-content:center;background:rgba(255,255,255,.14)">
        <span style="width:36px;height:36px;border-radius:10px;background:#2ea8f2"></span>
        <span style="width:36px;height:36px;border-radius:10px;background:#f7d06b"></span>
        <span style="width:36px;height:36px;border-radius:10px;background:#ea4335"></span>
        <span style="width:36px;height:36px;border-radius:10px;background:#25d366"></span>
        <span style="width:36px;height:36px;border-radius:10px;background:#23a9f2"></span>
        <span style="width:36px;height:36px;border-radius:10px;background:#f5f7fa"></span>
      </div>
    </div>
  </div>

  <!-- s2c: 13 Real Open-Source Oneko Cursor Cats -->
  <div class="scene" id="s2c">
    <div style="text-align:center;width:1280px">
      <div style="font-size:13px;letter-spacing:3px;text-transform:uppercase;color:rgba(240,244,248,.6);margin-bottom:10px">Pure Rust · 174 KB Total · 0 WebView2</div>
      <div style="font-size:56px;font-weight:800;letter-spacing:-1.8px;margin-bottom:28px">13 Kucing Oneko Asli.</div>
      <div id="s2c-grid" style="display:flex;flex-wrap:wrap;justify-content:center;gap:14px;max-width:1100px;margin:0 auto"></div>
      <div id="s2c-runner" style="position:absolute;width:96px;height:96px;image-rendering:pixelated;
        background-size:768px 384px;background-repeat:no-repeat;pointer-events:none;
        filter:drop-shadow(0 18px 32px rgba(0,0,0,.78))"></div>
    </div>
  </div>

  <!-- s3: Rapid 6-Panel Montage -> 3D Split Music/Widgets -->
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

  <!-- s4: OCR -> TaskMgr+NPU + Search Drive Filter + REAL Measured Benchmark -->
  <div class="scene" id="s4">
    <div id="s4-tools" class="glass-card" style="width:660px;position:absolute;opacity:0">
      <img id="img-tools"><div class="sheen"></div>
    </div>
    <div id="s4-task" class="glass-card" style="width:760px;position:absolute;opacity:0">
      <img id="img-taskmgr"><div class="sheen"></div>
    </div>
    <div id="s4-bench" style="position:absolute;top:128px;right:205px;opacity:0;
      padding:14px 20px;border-radius:16px;background:rgba(16,18,24,.88);
      border:1px solid rgba(255,255,255,.22);backdrop-filter:blur(20px);
      box-shadow:0 24px 60px rgba(0,0,0,.7);text-align:left;width:300px">
      <div style="font-size:11px;font-weight:700;letter-spacing:2px;color:rgba(240,244,248,.6);text-transform:uppercase;margin-bottom:6px">Measured on Windows 11</div>
      <div style="display:flex;justify-content:space-between;align-items:baseline;margin-bottom:4px">
        <span style="font-size:14px;font-weight:600;color:#fff">FiNotch (Rust COM)</span>
        <span style="font-size:20px;font-weight:800;color:#fff">164 ms</span>
      </div>
      <div style="height:6px;border-radius:99px;background:rgba(255,255,255,.1);margin-bottom:9px"><div style="width:28%;height:100%;border-radius:99px;background:#f5f7fa"></div></div>
      <div style="display:flex;justify-content:space-between;align-items:baseline;margin-bottom:4px;opacity:.68">
        <span style="font-size:13px">Windows Scan (2 folders)</span>
        <span style="font-size:15px;font-weight:700">450–995 ms</span>
      </div>
      <div style="height:6px;border-radius:99px;background:rgba(255,255,255,.1)"><div style="width:94%;height:100%;border-radius:99px;background:rgba(255,255,255,.35)"></div></div>
    </div>
    <div id="s4-search" class="drive-bar" style="position:absolute;bottom:228px;opacity:0">
      <span style="font-size:17px;color:rgba(240,244,248,.68);padding:0 12px">Alt+Space · Search (No Bing)</span>
      <span class="d-chip" id="dc-all">All</span>
      <span class="d-chip" id="dc-c">C:</span>
      <span class="d-chip" id="dc-d">D:</span>
      <span class="d-chip on" id="dc-e">E:</span>
    </div>
  </div>

  <!-- s5: Ask FiNotch v1.7.0 (Thinking Pip + Stop/Salin + 6 Chips + Gemini/9Router + MCP) -->
  <div class="scene" id="s5">
    <div id="s5-ask" class="ask-win" style="position:absolute;left:195px;width:680px">
      <div class="ask-tabs">
        <span class="a-tab">Apps</span>
        <span class="a-tab on">Ask FiNotch v1.7</span>
        <span style="margin-left:auto;font-size:12px;color:#22c55e;font-weight:700;align-self:center;padding:4px 10px;border-radius:999px;background:rgba(34,197,94,.16);border:1px solid rgba(34,197,94,.4)">● Gemini + MCP</span>
      </div>
      <div style="display:flex;gap:7px;flex-wrap:wrap;margin-bottom:14px">
        <span class="prov" style="color:#fff;border-color:rgba(255,255,255,.32);background:rgba(255,255,255,.1)">Ringkas</span>
        <span class="prov" style="color:#fff;border-color:rgba(255,255,255,.32);background:rgba(255,255,255,.1)">Perbaiki</span>
        <span class="prov" style="color:#fff;border-color:rgba(255,255,255,.32);background:rgba(255,255,255,.1)">Translate EN</span>
        <span class="prov">Cek PC</span><span class="prov">Sholat</span><span class="prov">Timer 25m</span>
      </div>
      <div class="bubble-u" id="u-msg" style="opacity:0">ringkas catatan rapat ini</div>
      <div id="t-msg" style="opacity:0;display:flex;align-items:center;gap:10px;padding:10px 14px;border-radius:12px;
        background:rgba(245,247,250,.10);border:1px solid rgba(245,247,250,.32);margin-bottom:10px;font-size:14px;font-weight:600">
        <span id="t-dots" style="display:inline-flex;gap:5px"><i style="width:7px;height:7px;border-radius:50%;background:#fff"></i><i style="width:7px;height:7px;border-radius:50%;background:#fff"></i><i style="width:7px;height:7px;border-radius:50%;background:#fff"></i></span>
        <span id="t-label">Pip sedang berpikir… 0.0s</span>
      </div>
      <div class="bubble-a" id="a-msg" style="opacity:0;position:relative">
        <span style="position:absolute;right:12px;top:10px;font-size:11px;font-weight:700;padding:3px 10px;border-radius:999px;background:rgba(34,197,94,.22);color:#22c55e">Salin ✓</span>
        <b>• Rilis FiNotch v1.7.0 selesai &amp; aktif</b><br>
        <span style="color:rgba(215,222,232,.78);font-size:13px">• To-Do &amp; Catatan kini tersimpan permanen<br>• Auto-rotate multi-key DPAPI · 127.0.0.1:47321</span>
      </div>
      <div class="ask-input">
        <span id="ask-typed" style="color:#fff"></span>
        <span id="ask-btn" style="font-size:12px;font-weight:700;padding:5px 14px;border-radius:999px;background:#f5f7fa;color:#0d0f14">Send</span>
      </div>
      <div class="prov-row">
        <span class="prov">Ollama</span><span class="prov">Gemini</span><span class="prov">OpenRouter</span>
        <span class="prov">Groq</span><span class="prov">OpenAI</span><span class="prov">9Router</span>
        <span class="prov" style="border-color:rgba(255,255,255,.35);color:#fff">DPAPI Pool</span>
      </div>
    </div>
    <div id="s5-ai" class="glass-card" style="width:710px;position:absolute;right:175px">
      <img id="img-ai"><div class="sheen"></div>
    </div>
  </div>

  <!-- s6: Full-Size Native Settings (15 Languages) -->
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
        <div class="set-item">15 Languages</div>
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

  <!-- s7a: 10x Lighter Proof (own narrated scene!) -->
  <div class="scene" id="s7a">
    <div style="text-align:center">
      <div style="font-size:14px;letter-spacing:4px;color:rgba(235,240,248,.55);text-transform:uppercase;margin-bottom:14px">Efisiensi Nyata di Windows 11</div>
      <div style="font-size:68px;font-weight:800;letter-spacing:-2px;margin-bottom:36px">10× Lebih Ringan.</div>
      <div class="bar-row">
        <div class="bar-lbl"><span>FiNotch (Pure Rust · Direct2D)</span><span>~26 MB RAM · 3.76 MB</span></div>
        <div class="bar-trk"><div id="bar-fi" class="bar-fill" style="width:0%;background:#f5f7fa"></div></div>
      </div>
      <div class="bar-row" style="opacity:.65">
        <div class="bar-lbl"><span>Typical Electron Utility</span><span>~320 MB RAM · 140+ MB</span></div>
        <div class="bar-trk"><div id="bar-el" class="bar-fill" style="width:0%;background:rgba(255,255,255,.32)"></div></div>
      </div>
    </div>
  </div>

  <!-- s7b: Iconic Outro CTA + Star on GitHub + QRIS Support -->
  <div class="scene" id="s7b">
    <div id="s7-outro" style="display:flex;align-items:center;justify-content:center;gap:64px">
      <div style="text-align:center">
        <img id="icon7" style="width:116px;height:116px;border-radius:28px;margin-bottom:20px;
          box-shadow:0 28px 80px rgba(0,0,0,.78),0 0 0 1px rgba(255,255,255,.22)">
        <div style="font-size:90px;font-weight:800;letter-spacing:-3.5px;line-height:1">
          <span style="font-weight:200;color:rgba(245,247,250,.85)">Fi</span>Notch<span style="opacity:.4">.</span>
        </div>
        <div style="font-size:24px;color:rgba(225,230,240,.82);margin-top:14px">github.com/itzluthfi/FiNotch</div>
        <div class="pill-row" style="margin-top:20px">
          <span class="chip" style="background:rgba(255,255,255,.94);color:#0d0f14;font-weight:700">★ Star on GitHub</span>
          <span class="chip">@itzluthfi</span>
          <span class="chip">Free &amp; MIT</span>
        </div>
        <div style="font-size:16px;color:rgba(220,226,236,.6);margin-top:16px">TikTok · Instagram · GitHub</div>
      </div>
      <div style="padding:20px 22px;border-radius:24px;background:rgba(255,255,255,.06);
        border:1px solid rgba(255,255,255,.2);backdrop-filter:blur(22px);
        box-shadow:0 36px 90px rgba(0,0,0,.72);text-align:center">
        <img id="img-qris" style="width:186px;height:auto;border-radius:14px;display:block;margin:0 auto 12px;background:#fff;padding:6px">
        <div style="font-size:15px;font-weight:700;color:#fff">Support via QRIS</div>
        <div style="font-size:12px;color:rgba(220,226,236,.62);margin-top:3px">GoPay · OVO · DANA · ShopeePay</div>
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
const S = {scenes_json};
const TOTAL = {total_dur};
const byId = Object.fromEntries(S.map(x => [x.id, x]));
for (const k of ['desktop','shelf','dock','music','widgets','tools','taskmgr','ai']) {{
  const el = document.getElementById('img-' + k);
  if (el) el.src = A[k + '.png'];
}}
['icon0','icon6','icon7'].forEach(id => document.getElementById(id).src = A.icon);
document.getElementById('img-qris').src = A.qris;
const MONTAGE = ['calendar.png','clipboard.png','notes.png','screentime.png','controls.png','wallpapers.png'];
const PET_LIST = [
  ['calico','Calico'],['oneko','Classic'],['black','Black'],['tora-x11','Tabby'],
  ['catppuccin','Catppuccin'],['gray','Gray'],['silver','Silver'],['sakura','Sakura'],
  ['maia','Maia'],['vaporwave','Vaporwave'],['fox','Fox'],['bunny','Bunny'],['dog','Dog'],
];
const pGrid = document.getElementById('s2c-grid');
for (const [id, lbl] of PET_LIST) {{
  const d = document.createElement('div');
  d.style.cssText = 'display:flex;align-items:center;gap:10px;padding:10px 16px 10px 10px;border-radius:14px;background:rgba(255,255,255,.06);border:1px solid rgba(255,255,255,.16);backdrop-filter:blur(14px)';
  d.innerHTML = `<span style="width:48px;height:48px;display:inline-block;image-rendering:pixelated;background:url('${{A['pet_'+id]}}') -144px -144px / 384px 192px no-repeat"></span><b style="font-size:16px">${{lbl}}</b>`;
  pGrid.appendChild(d);
}}
document.getElementById('s2c-runner').style.backgroundImage = `url('${{A['pet_calico']}}')`;

const clamp = (v,a,b)=>Math.max(a,Math.min(b,v));
const norm = (t,a,b)=>clamp((t-a)/(b-a),0,1);
const easeOut = x => 1 - Math.pow(1 - x, 3);
const easeInOut = x => x < .5 ? 4*x*x*x : 1 - Math.pow(-2*x+2,3)/2;
const spring = x => x<=0?0:x>=1?1:1 - Math.exp(-6.2*x)*Math.cos(x*9.5);
const lerp = (a,b,x)=>a+(b-a)*x;

const CAPS = {{
  s1: ['NATIVE DIRECT2D','Tampilan <em>Glass White</em>.','Ringan tanpa WebView · Transparan halus · Edge highlight 1px'],
  s2: ['SHELF &amp; GLASS DOCK','Tarik. <em>Lepas.</em> Meluncur.','Rak file sementara &amp; Dock kaca dengan animasi pegas'],
  s2b: ['4-EDGE GLASS DOCK','Taruh di <em>Mana Saja</em>.','Bawah, Kanan, Atas, atau Kiri · Warna kaca independen tanpa ikut island'],
  s2c: ['ONEKO CURSOR CATS','13 Kucing <em>Oneko</em> Asli.','Kejar kursor 8 arah &amp; tidur saat diam · Pure Rust 174 KB'],
  s3: ['ALL-IN-ONE HUB','15 Tab. <em>Satu</em> Pulau.','Musik, lirik, kalender, clipboard, catatan, shalat, timer &amp; kontrol'],
  s4: ['POWER UTILITIES','OCR, TaskMgr+NPU &amp; <em>Filter Disk</em>.','Offline OCR · Konverter lokal · Search cepat [All | C: | D: | E:]'],
  s5: ['ASK FINOTCH v1.7.0','Animasi <em>Thinking</em> &amp; 6 Aksi Cepat.','Mini Pip · Stop · Salin · Simpan To-Do/Catatan · Multi-key DPAPI · MCP'],
  s6: ['FULL CUSTOMIZATION','Pengaturan <em>Penuh</em> di Notch.','Klik gerigi kiri atas · 15 bahasa · Kustomisasi tanpa restart'],
}};

const $ = id => document.getElementById(id);
function showScene(sc, t, first=false) {{
  const el = $(sc.id);
  const fin = first ? 1 : norm(t, sc.s - 0.15, sc.s + 0.35);
  const fout = 1 - norm(t, sc.e - 0.35, sc.e + 0.15);
  const op = (t >= sc.s - 0.18 && t <= sc.e + 0.18) ? Math.min(fin, fout) : 0;
  el.style.opacity = op.toFixed(3);
  return op;
}}

window.__seek = function(t) {{
  $('prog').style.width = ((t / TOTAL) * 100).toFixed(2) + '%';

  // Diagonal white glass-sheen sweep at every real scene cut
  let bOp = 0, bX = -500;
  for (const sc of S.slice(1)) {{
    if (Math.abs(t - sc.s) < 0.40) {{
      const p = norm(t, sc.s - 0.40, sc.s + 0.40);
      bX = lerp(-460, 2060, easeInOut(p));
      bOp = Math.sin(p * Math.PI) * 0.92;
    }}
  }}
  $('beam').style.left = bX + 'px';
  $('beam').style.opacity = bOp.toFixed(3);

  // s0 Hero Reveal from frame 1
  const s0 = byId.s0; showScene(s0, t, true);
  const h0 = spring(norm(t, 0.0, 1.15));
  $('s0-hero').style.transform = `translateY(${{lerp(18, 0, h0).toFixed(1)}}px) scale(${{lerp(0.95, 1.0, h0).toFixed(3)}})`;

  // s1 3D Tilt-to-Flat Desktop Reveal + subtle macro zoom toward notch
  const s1 = byId.s1; showScene(s1, t);
  const p1 = easeOut(norm(t, s1.s, s1.s + 1.9));
  const zm1 = easeInOut(norm(t, s1.s + 2.2, s1.e - 0.3));
  $('s1-card').style.transform = `translateY(${{lerp(0, 28, zm1).toFixed(1)}}px) rotateX(${{lerp(18, 0, p1).toFixed(2)}}deg) rotateY(${{lerp(-14, 2, p1).toFixed(2)}}deg) scale(${{lerp(0.86, 1.0, p1) + 0.08 * zm1}})`;

  // s2 Z-Stack Shelf + Dock macro focus glide
  const s2 = byId.s2; showScene(s2, t);
  const p2 = spring(norm(t, s2.s, s2.s + 1.3));
  const pan2 = norm(t, s2.s, s2.e);
  const focusDock = easeInOut(norm(t, s2.s + s2.dur * 0.52, s2.s + s2.dur * 0.85));
  $('s2-shelf').style.filter = `blur(${{(focusDock * 4.5).toFixed(1)}}px)`;
  $('s2-shelf').style.opacity = lerp(1, 0.55, focusDock).toFixed(3);
  $('s2-shelf').style.transform = `translate3d(${{lerp(-40, 18, pan2).toFixed(1)}}px, ${{lerp(40, -118, p2).toFixed(1)}}px, 40px) rotateX(${{lerp(14, 3, p2).toFixed(2)}}deg) rotateY(${{lerp(10, -3, p2).toFixed(2)}}deg) scale(${{lerp(0.90, 1.08, p2 * (1 - focusDock*0.6)).toFixed(3)}})`;
  $('s2-dock').style.transform = `translate3d(${{lerp(35, -18, pan2).toFixed(1)}}px, ${{lerp(90, -14, p2) - 24 * focusDock}}px, 90px) scale(${{(lerp(0.88, 1.02, p2) + 0.14 * focusDock).toFixed(3)}})`;

  // s2b 4-Edge Glass Dock + Independent Glass Colors
  const s2b = byId.s2b; showScene(s2b, t);
  const dPhase = Math.floor(clamp((t - s2b.s) / (s2b.dur * 0.92), 0, 0.999) * 4);
  const dockEl = $('s2b-dock');
  const edges = ['BOTTOM', 'RIGHT', 'TOP', 'LEFT'];
  const colors = ['rgba(255,255,255,.15)', 'rgba(14,44,70,.85)', 'rgba(240,244,248,.84)', 'rgba(54,27,58,.86)'];
  $('s2b-edge-txt').textContent = edges[dPhase];
  dockEl.style.background = colors[dPhase];
  if (dPhase === 0) {{ dockEl.style.cssText = `position:absolute;display:flex;flex-direction:row;gap:12px;padding:12px 18px;border-radius:20px;border:1px solid rgba(255,255,255,.28);backdrop-filter:blur(22px);left:50%;bottom:24px;top:auto;right:auto;transform:translateX(-50%);background:${{colors[dPhase]}}`; }}
  else if (dPhase === 1) {{ dockEl.style.cssText = `position:absolute;display:flex;flex-direction:column;gap:12px;padding:16px 12px;border-radius:20px;border:1px solid rgba(125,200,255,.45);backdrop-filter:blur(22px);right:24px;top:50%;left:auto;bottom:auto;transform:translateY(-50%);background:${{colors[dPhase]}}`; }}
  else if (dPhase === 2) {{ dockEl.style.cssText = `position:absolute;display:flex;flex-direction:row;gap:12px;padding:12px 18px;border-radius:20px;border:1px solid rgba(255,255,255,.55);backdrop-filter:blur(22px);left:50%;top:56px;bottom:auto;right:auto;transform:translateX(-50%);background:${{colors[dPhase]}}`; }}
  else {{ dockEl.style.cssText = `position:absolute;display:flex;flex-direction:column;gap:12px;padding:16px 12px;border-radius:20px;border:1px solid rgba(215,160,240,.45);backdrop-filter:blur(22px);left:24px;top:50%;right:auto;bottom:auto;transform:translateY(-50%);background:${{colors[dPhase]}}`; }}

  // s2c 13 Real Oneko Cursor Cats + Live Calico Chase
  const s2c = byId.s2c; showScene(s2c, t);
  const cp = norm(t, s2c.s, s2c.e);
  const runner = $('s2c-runner');
  const rx = lerp(220, 1520, easeInOut(clamp(cp * 1.15, 0, 1)));
  const ry = 690 + Math.sin(cp * Math.PI * 3) * 32;
  const fIdx = Math.floor(t * 7) % 2;
  runner.style.left = rx.toFixed(1) + 'px';
  runner.style.top = ry.toFixed(1) + 'px';
  runner.style.backgroundPosition = cp > 0.8 ? `${{-2 * 96}}px ${{-fIdx * 96}}px` : `${{-3 * 96}}px ${{-fIdx * 96}}px`;

  // s3 Rapid 6-Panel Montage -> Split Music & Widgets
  const s3 = byId.s3; showScene(s3, t);
  const s3Split = s3.s + s3.dur * 0.58;
  if (t < s3Split) {{
    const span = s3Split - s3.s;
    const mIdx = clamp(Math.floor(((t - s3.s) / span) * MONTAGE.length), 0, MONTAGE.length - 1);
    const loc = ((t - s3.s) / (span / MONTAGE.length)) % 1;
    const ms = spring(Math.min(1, loc * 1.45));
    $('img-montage').src = A[MONTAGE[mIdx]];
    $('s3-montage').style.opacity = '1';
    $('s3-montage').style.transform = `scale(${{lerp(0.92, 1.04, ms).toFixed(3)}}) rotateY(${{lerp(mIdx%2===0?-8:8, 0, ms).toFixed(2)}}deg)`;
    $('s3-left').style.opacity = '0'; $('s3-right').style.opacity = '0';
  }} else {{
    $('s3-montage').style.opacity = '0';
    const sp = spring(norm(t, s3Split, s3Split + 0.9));
    $('s3-left').style.opacity = sp.toFixed(3); $('s3-right').style.opacity = sp.toFixed(3);
    $('s3-left').style.transform = `translateX(${{lerp(-420, -345, sp).toFixed(1)}}px) translateY(-28px) rotateY(10deg) scale(${{lerp(0.88, 1.0, sp).toFixed(3)}})`;
    $('s3-right').style.transform = `translateX(${{lerp(420, 345, sp).toFixed(1)}}px) translateY(-28px) rotateY(-10deg) scale(${{lerp(0.88, 1.0, sp).toFixed(3)}})`;
  }}

  // s4 OCR -> TaskMgr+NPU + Search Drive Filter [All | C: | D: | E:]
  const s4 = byId.s4; showScene(s4, t);
  const p4a = spring(norm(t, s4.s, s4.s + 0.9));
  const fTask = easeInOut(norm(t, s4.s + s4.dur * 0.34, s4.s + s4.dur * 0.48));
  $('s4-tools').style.opacity = lerp(1, 0.35, fTask).toFixed(3);
  $('s4-tools').style.filter = `blur(${{(fTask*7).toFixed(1)}}px)`;
  $('s4-tools').style.transform = `translateX(${{lerp(-480, -390, p4a).toFixed(1)}}px) translateY(-60px) rotateY(11deg) scale(${{lerp(0.95, 0.84, fTask).toFixed(3)}})`;
  $('s4-task').style.opacity = norm(t, s4.s + 0.25, s4.s + 1.1).toFixed(3);
  $('s4-task').style.transform = `translateX(${{lerp(360, 120, fTask).toFixed(1)}}px) translateY(-65px) rotateY(${{lerp(-11, 0, fTask).toFixed(2)}}deg) scale(${{lerp(0.9, 1.03, fTask).toFixed(3)}})`;
  const sb = spring(norm(t, s4.s + s4.dur * 0.42, s4.s + s4.dur * 0.54));
  const zmS = easeInOut(norm(t, s4.s + s4.dur * 0.58, s4.s + s4.dur * 0.88));
  $('s4-search').style.opacity = sb.toFixed(3);
  $('s4-search').style.transform = `translateY(${{lerp(30, 0, sb).toFixed(1)}}px) scale(${{(1 + 0.08 * zmS).toFixed(3)}})`;
  const bn = spring(norm(t, s4.s + s4.dur * 0.46, s4.s + s4.dur * 0.60));
  $('s4-bench').style.opacity = bn.toFixed(3);
  $('s4-bench').style.transform = `translateY(${{lerp(24, 0, bn).toFixed(1)}}px) scale(${{lerp(0.92, 1.0, bn).toFixed(3)}})`;
  const clickE = s4.s + s4.dur * 0.58;
  $('dc-all').className = 'd-chip' + (t < clickE ? ' on' : '');
  $('dc-e').className = 'd-chip' + (t >= clickE ? ' on' : '');

  // s5 Ask FiNotch + Gemini/9Router + Local MCP + macro push-in
  const s5 = byId.s5; showScene(s5, t);
  const p5 = spring(norm(t, s5.s, s5.s + 1.1));
  const zm5 = easeInOut(norm(t, s5.s + s5.dur * 0.40, s5.s + s5.dur * 0.86));
  $('s5-ask').style.transform = `translate(${{(36 * zm5).toFixed(1)}}px, ${{lerp(36, -34, p5).toFixed(1)}}px) rotateY(${{lerp(12, 2, p5).toFixed(2)}}deg) scale(${{(1 + 0.09 * zm5).toFixed(3)}})`;
  $('s5-ai').style.transform = `translateY(${{lerp(60, -34, p5).toFixed(1)}}px) rotateY(${{lerp(-18, -10, p5).toFixed(2)}}deg) scale(${{(0.92 - 0.06 * zm5).toFixed(3)}})`;
  $('s5-ai').style.filter = `blur(${{(1.5 + 3.5 * zm5).toFixed(1)}}px)`;
  const cmd = 'ringkas catatan rapat ini';
  const type0 = s5.s + 0.55, type1 = type0 + 1.05;
  const think0 = type1 + 0.35, think1 = think0 + 2.40;
  const typedLen = Math.floor(clamp((t - type0) / (type1 - type0), 0, 1) * cmd.length);
  $('ask-typed').textContent = t < type1 + 0.30 ? (cmd.slice(0, typedLen) + (Math.floor(t*4)%2===0?'|':'')) : 'Tanya atau ketik perintah…';
  $('u-msg').style.opacity = norm(t, type1 + 0.25, type1 + 0.45).toFixed(3);
  const isThinking = t >= think0 && t < think1;
  $('t-msg').style.opacity = isThinking ? '1' : '0';
  if (isThinking) {{
    const sec = (t - think0).toFixed(1);
    $('t-label').textContent = `Pip sedang berpikir… ${{sec}}s`;
    const ph = Math.floor((t - think0) * 5) % 3;
    [...$('t-dots').children].forEach((dot, i) => {{ dot.style.opacity = i === ph ? '1' : '0.35'; dot.style.transform = i === ph ? 'translateY(-3px)' : 'none'; }});
    $('ask-btn').textContent = 'Stop';
    $('ask-btn').style.background = 'rgba(255,122,122,.28)';
    $('ask-btn').style.color = '#ff8a8a';
  }} else {{
    $('ask-btn').textContent = 'Send';
    $('ask-btn').style.background = '#f5f7fa';
    $('ask-btn').style.color = '#0d0f14';
  }}
  $('a-msg').style.opacity = norm(t, think1, think1 + 0.40).toFixed(3);

  // s6 Settings macro zoom on controls
  const s6 = byId.s6; showScene(s6, t);
  const p6 = spring(norm(t, s6.s, s6.s + 1.2));
  const zm6 = easeInOut(norm(t, s6.s + s6.dur * 0.42, s6.s + s6.dur * 0.88));
  $('s6-win').style.transform = `translateY(${{lerp(30, -32, p6).toFixed(1)}}px) rotateX(${{lerp(14, 0, p6).toFixed(2)}}deg) rotateY(${{lerp(-10, 0, p6).toFixed(2)}}deg) scale(${{(lerp(0.9, 1.0, p6) + 0.08 * zm6).toFixed(3)}})`;

  // s7a 10x Lighter Proof (dedicated narration!)
  const s7a = byId.s7a; showScene(s7a, t);
  const bf = easeOut(norm(t, s7a.s + 0.3, s7a.s + 1.8));
  $('bar-fi').style.width = (8 * bf).toFixed(1) + '%';
  $('bar-el').style.width = (92 * bf).toFixed(1) + '%';

  // s7b Outro CTA
  const s7b = byId.s7b; showScene(s7b, t);
  const ot = spring(norm(t, s7b.s, s7b.s + 1.1));
  $('s7-outro').style.transform = `translateY(${{lerp(24, 0, ot).toFixed(1)}}px) scale(${{lerp(0.94, 1.0, ot).toFixed(3)}})`;

  // Bottom editorial caption
  let capOn = false;
  for (const [sid, vals] of Object.entries(CAPS)) {{
    const sc = byId[sid];
    if (t >= sc.s + 0.1 && t <= sc.e - 0.1) {{
      const op = Math.min(norm(t, sc.s + 0.1, sc.s + 0.45), 1 - norm(t, sc.e - 0.45, sc.e - 0.1));
      $('cap').style.opacity = op.toFixed(3);
      $('cap').style.transform = `translateY(${{lerp(14, 0, easeOut(norm(t, sc.s+0.1, sc.s+0.5))).toFixed(1)}}px)`;
      $('ck').innerHTML = vals[0]; $('ct').innerHTML = vals[1]; $('cs').innerHTML = vals[2];
      capOn = true; break;
    }}
  }}
  if (!capOn) $('cap').style.opacity = '0';

  // Human-like curved cursor + centered click ripples synced to exact scene times!
  let cx = -100, cy = -100, cop = 0, clickT = -1;
  const c1 = s1.s + 1.15;
  if (t >= s1.s + 0.45 && t <= c1 + 0.65) {{
    const x = easeInOut(norm(t, s1.s + 0.45, c1)); cx = lerp(1260, 960, x); cy = lerp(560, 218, x); cop = 1; clickT = c1;
  }} else if (t >= clickE - 0.65 && t <= clickE + 0.65) {{
    const x = easeInOut(norm(t, clickE - 0.65, clickE)); cx = lerp(860, 1135, x); cy = lerp(710, 818, x); cop = 1; clickT = clickE;
  }}
  const press = (clickT > 0 && Math.abs(t - clickT) < 0.12) ? 0.86 : 1;
  $('cur').style.opacity = cop;
  $('cur').style.transform = `translate(${{cx.toFixed(1)}}px, ${{cy.toFixed(1)}}px) scale(${{press}})`;
  if (clickT > 0 && t >= clickT && t <= clickT + 0.55) {{
    const rp = norm(t, clickT, clickT + 0.55);
    $('rip').style.left = (cx + 5) + 'px'; $('rip').style.top = (cy + 4) + 'px';
    $('rip').style.opacity = (1 - rp).toFixed(3);
    $('rip').style.transform = `translate(-50%,-50%) scale(${{lerp(0.2, 2.1, easeOut(rp)).toFixed(2)}})`;
  }} else $('rip').style.opacity = '0';

  // Real-time word-by-word kinetic subtitle pill (Glass White theme, zero overlap!)
  const active = S.find(x => t >= x.vo_s && t <= x.vo_e + 0.30);
  if (active) {{
    const op = Math.min(norm(t, active.vo_s, active.vo_s + 0.12), 1 - norm(t, active.vo_e + 0.10, active.vo_e + 0.30));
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
    scenes, total_dur = build_timeline()
    print(f"Dynamic timeline built: {len(scenes)} exact-synced scenes, total {total_dur:.2f}s (ZERO overlap!):", flush=True)
    for sc in scenes:
        print(f"  {sc['id']:3s} [{sc['s']:5.2f}s -> {sc['e']:5.2f}s] vo=[{sc['vo_s']:5.2f}s..{sc['vo_e']:5.2f}s] ({sc['vo_dur']:.2f}s): {sc['display']}", flush=True)

    synthesize_audio(scenes, total_dur, AUDIO_OUT)
    html_path = ROOT / "scripts" / "_trailer_v3.html"
    html_path.write_text(build_html(scenes, total_dur), encoding="utf-8")

    total_frames = int(round(total_dur * FPS))
    print(f"Rendering {total_frames} frames ({W}x{H} @ {FPS}fps) -> {FINAL_OUT}...", flush=True)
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
            ff.stdin.write(page.screenshot(type="jpeg", quality=92))
            if fi % 210 == 0:
                print(f"    frame {fi}/{total_frames} ({t:.1f}s)", flush=True)
        browser.close()
    ff.stdin.close()
    rc = ff.wait()
    if rc != 0:
        sys.exit(rc)
    html_path.unlink(missing_ok=True)
    print(f"OK: {FINAL_OUT} ({FINAL_OUT.stat().st_size / (1024*1024):.2f} MB, {total_dur:.2f}s)", flush=True)


if __name__ == "__main__":
    main()
