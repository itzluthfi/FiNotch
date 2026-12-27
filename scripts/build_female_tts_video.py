"""Builds the final luxury keynote FiNotch launch trailer (1080p @ 30fps):
- Calm, poised, premium female Indonesian Gemini 3.8 Flash TTS (voice: Sulafat) at 100% natural 1.0x pace.
- Per-scene smooth timeline stretching so EVERY spoken line lands cleanly inside its matching visual scene
  (zero rushing, zero overlap, zero leaked PixelPerch frame).
- Synthesized ambient chord-pad soundtrack + frame-accurate whoosh/click/chime SFX matching the final duration.
- Subtle B-roll Ken Burns camera drift + diagonal glass-sheen light-leak transitions + vignette + unsharp.
- Crisp real-time word-by-word kinetic ASS subtitles (cyan #2BE4EA active word) in the safe top-center lane.
- Clean v1.0.0 corner badge masking the legacy baked-in v1.4.0 watermark.
"""

import base64
import json
import os
import re
import subprocess
import sys
import time
import urllib.error
import urllib.request
import wave
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw, ImageFilter

# Import pure-numpy synth helpers from build_soundtrack.py
sys.path.insert(0, str(Path(__file__).parent))
import build_soundtrack as synth  # noqa: E402

VIDEO_IN = Path(r"E:\FiNotch\scripts\_clean_cut.mp4")
SEG_DIR = Path(r"E:\FiNotch\scripts\_vo_segs")
MUSIC_OUT = Path(r"E:\FiNotch\scripts\_soundtrack_ext.wav")
ASS_OUT = Path(r"E:\FiNotch\scripts\_subs.ass")
FLARE_PNG = Path(r"E:\FiNotch\scripts\_flare.png")
FINAL_OUT = Path(r"E:\FiNotch\dist\finotch-showcase-tts.mp4")

# Scene boundaries in _clean_cut.mp4 (37.60s total, PixelPerch already removed cleanly at 13.15s)
# Format: (src_start, src_end, lead_pad, tail_pad, spoken_text, display_text, highlight_words)
SCENES = [
    (
        0.00,
        3.85,
        0.35,
        0.55,
        "Kenalkan FiNotch. Tepi atas Windows, yang kini terasa lebih hidup.",
        "Kenalkan FiNotch. Tepi atas Windows, yang kini lebih hidup.",
        {"finotch", "hidup"},
    ),
    (
        3.85,
        8.85,
        0.25,
        0.35,
        "Hanya tiga koma empat megabyte, murni Rust, tanpa WebView.",
        "Hanya 3,46 MB, murni Rust, tanpa WebView.",
        {"3,46", "mb", "rust"},
    ),
    (
        8.85,
        13.15,
        0.25,
        0.35,
        "Tarik file ke rak, lalu rasakan Dock kaca yang halus.",
        "Tarik file ke rak, dan rasakan Dock kaca yang halus.",
        {"rak", "dock", "kaca"},
    ),
    (
        13.15,
        17.95,
        0.25,
        0.35,
        "Musik, lirik, jadwal shalat, dan fokus dalam satu pulau.",
        "Musik, lirik, jadwal shalat, dan fokus dalam satu pulau.",
        {"shalat", "fokus", "musik"},
    ),
    (
        17.95,
        23.95,
        0.25,
        0.35,
        "OCR offline, konverter lokal, dan Task Manager dengan grafik NPU.",
        "OCR offline, konverter lokal, dan TaskMgr + NPU.",
        {"ocr", "offline", "npu"},
    ),
    (
        23.95,
        29.05,
        0.25,
        0.35,
        "Server MCP lokal, siap terhubung ke agen AI favoritmu.",
        "Server MCP lokal, siap terhubung ke agen AI favoritmu.",
        {"mcp", "lokal", "ai"},
    ),
    (
        29.05,
        33.25,
        0.25,
        0.35,
        "Pengaturan penuh, ringan, dengan gaya kaca yang konsisten.",
        "Pengaturan penuh, ringan, dengan gaya kaca yang konsisten.",
        {"ringan", "kaca", "konsisten"},
    ),
    (
        33.25,
        37.60,
        0.25,
        1.45,
        "Gratis selamanya. Unduh FiNotch di GitHub itzluthfi.",
        "Gratis selamanya. Unduh FiNotch di GitHub itzluthfi.",
        {"gratis", "finotch", "itzluthfi"},
    ),
]


def generate_flare_png(path: Path) -> None:
    """Create a sleek translucent cyan/white diagonal glass-sheen streak."""
    w, h = 900, 1080
    img = Image.new("RGBA", (w, h), (0, 0, 0, 0))
    draw = ImageDraw.Draw(img)
    draw.polygon([(220, 0), (540, 0), (260, h), (-40, h)], fill=(43, 228, 234, 42))
    draw.polygon([(340, 0), (430, 0), (160, h), (70, h)], fill=(235, 252, 255, 58))
    img = img.filter(ImageFilter.GaussianBlur(radius=68))
    img.save(path)


def probe_duration(path: Path) -> float:
    out = subprocess.run(
        ["ffprobe", "-v", "error", "-show_entries", "format=duration", "-of", "default=noprint_wrappers=1:nokey=1", str(path)],
        capture_output=True, text=True, check=True,
    )
    return float(out.stdout.strip())


def trim_silence_bounds(wav_path: Path, thresh: float = 0.012) -> tuple[float, float, float]:
    with wave.open(str(wav_path), "rb") as wf:
        sr = wf.getframerate()
        nch = wf.getnchannels()
        raw = wf.readframes(wf.getnframes())
    data = np.frombuffer(raw, dtype=np.int16).astype(np.float32) / 32768.0
    if nch > 1:
        data = data.reshape(-1, nch).mean(axis=1)
    total = len(data) / sr
    if len(data) == 0:
        return 0.0, total, total
    win = max(1, int(sr * 0.02))
    energy = np.sqrt(np.convolve(data * data, np.ones(win) / win, mode="same"))
    idx = np.where(energy > thresh)[0]
    if len(idx) == 0:
        return 0.0, total, total
    return max(0.0, idx[0] / sr - 0.03), min(total, idx[-1] / sr + 0.05), total


def trim_wav_silence(in_wav: Path, out_wav: Path) -> float:
    """Trim only leading/trailing dead air — preserves 100% natural 1.0x pacing."""
    s, e, _ = trim_silence_bounds(in_wav)
    fade_out_st = max(0.01, e - s - 0.04)
    subprocess.run(
        [
            "ffmpeg", "-y", "-loglevel", "error",
            "-i", str(in_wav),
            "-ss", f"{s:.3f}", "-to", f"{e:.3f}",
            "-af", f"afade=t=in:st=0:d=0.025,afade=t=out:st={fade_out_st:.3f}:d=0.04",
            "-ar", "24000", "-ac", "1",
            str(out_wav),
        ],
        check=True,
    )
    return probe_duration(out_wav)


def tts_segment(api_key: str, voice: str, text: str, out_wav: Path) -> float:
    """Fetch Gemini 3.8 Flash TTS with automatic 429 rate-limit backoff."""
    raw_wav = out_wav.with_suffix(".raw.wav")
    url = "https://generativelanguage.googleapis.com/v1beta/interactions"
    payload = {
        "model": "gemini-3.8-flash-tts",
        "store": False,
        "input": [
            {
                "type": "user_input",
                "content": [
                    {
                        "type": "text",
                        "text": text,
                        "annotations": [
                            {
                                "type": "speech_metadata",
                                "style": (
                                    "calm, poised, elegant, warm premium female brand narrator "
                                    "speaking natural Indonesian at a graceful measured pace, like an Apple keynote"
                                ),
                            }
                        ],
                    }
                ],
            }
        ],
        "response_format": {"type": "audio", "mime_type": "audio/wav"},
        "generation_config": {"speech_config": [{"voice": voice}]},
    }
    data_bytes = json.dumps(payload).encode("utf-8")

    last_err = None
    for attempt in range(5):
        req = urllib.request.Request(
            url,
            data=data_bytes,
            headers={"Content-Type": "application/json", "x-goog-api-key": api_key},
            method="POST",
        )
        try:
            with urllib.request.urlopen(req, timeout=90) as resp:
                body = json.loads(resp.read().decode("utf-8"))
            break
        except urllib.error.HTTPError as e:
            last_err = e
            if e.code in (429, 500, 503) and attempt < 4:
                wait = 22 + attempt * 15
                print(f"    Rate limit / {e.code}, waiting {wait}s before retry {attempt + 2}/5...", flush=True)
                time.sleep(wait)
            else:
                raise
    else:
        raise last_err

    b64 = None
    if isinstance(body.get("output_audio"), dict):
        b64 = body["output_audio"].get("data")
    if not b64:
        for step in body.get("steps", []):
            if step.get("type") == "model_output":
                for part in step.get("content", []):
                    if part.get("type") == "audio" and part.get("data"):
                        b64 = part["data"]
                        break
    if not b64:
        raise RuntimeError(f"No audio returned for segment: {text}")
    raw_wav.write_bytes(base64.b64decode(b64))
    return trim_wav_silence(raw_wav, out_wav)


def synthesize_synced_soundtrack(total_dur: float, transitions: list[float], out_wav: Path) -> None:
    """Synthesize a custom-length ambient soundtrack synced to exact scene cuts."""
    sr = synth.SR
    n = int(sr * total_dur)
    synth.N = n  # align synth module buffer bound

    l = np.zeros(n, dtype=np.float32)
    r = np.zeros(n, dtype=np.float32)

    chords = [
        [53, 60, 64, 67, 72],  # Fmaj7
        [52, 59, 62, 67, 71],  # Em7
        [50, 57, 60, 64, 69],  # Dm9
        [48, 55, 59, 64, 67],  # Cmaj7
    ]
    pos = 0.0
    idx = 0
    while pos < total_dur:
        d = min(4.8, total_dur - pos)
        synth.add_pad(l, r, pos, d, chords[idx % len(chords)], amp=0.052)
        pos += 4.0
        idx += 1

    # Gentle heartbeat pulse across feature showcase
    pulse_start = transitions[0] if transitions else 4.0
    pulse_end = transitions[-1] - 0.5 if len(transitions) > 1 else max(4.0, total_dur - 4.0)
    synth.add_soft_pulse(l, r, bpm=90.0, start_s=pulse_start, end_s=pulse_end, amp=0.055)

    # Glass whooshes synced to every real transition
    synth.add_whoosh(l, r, 0.35, dur_s=0.68, amp=0.12)
    for tc in transitions:
        synth.add_whoosh(l, r, tc, dur_s=0.74, amp=0.13)

    # Soft tactile click slightly after each scene lands
    for tc in transitions[:-1]:
        synth.add_click(l, r, tc + 0.55, freq=1380.0, amp=0.05)

    # Signature keynote chimes on Intro logo, MCP server reveal, and Outro logo
    synth.add_chime(l, r, 0.40, (72, 76, 83), amp=0.058)
    if len(transitions) >= 5:
        synth.add_chime(l, r, transitions[4] + 0.30, (74, 79, 86), amp=0.060)
    if transitions:
        synth.add_chime(l, r, transitions[-1] + 0.35, (72, 79, 83, 88), amp=0.062)

    fade_in = np.minimum(np.arange(n, dtype=np.float32) / (0.65 * sr), 1.0)
    fade_out = np.minimum(np.arange(n, dtype=np.float32)[::-1] / (2.0 * sr), 1.0)
    env = np.clip(np.minimum(fade_in, fade_out), 0.0, 1.0)
    l = np.tanh(l * env * 1.45) * 0.88
    r = np.tanh(r * env * 1.45) * 0.88

    stereo = np.stack([l, r], axis=1)
    pcm = np.int16(np.clip(stereo, -1.0, 1.0) * 32767)
    with wave.open(str(out_wav), "wb") as wf:
        wf.setnchannels(2)
        wf.setsampwidth(2)
        wf.setframerate(sr)
        wf.writeframes(pcm.tobytes())


def fmt_ass_time(sec: float) -> str:
    sec = max(0.0, sec)
    h = int(sec // 3600)
    m = int((sec % 3600) // 60)
    s = sec % 60
    return f"{h}:{m:02d}:{s:05.2f}"


def clean_tok(w: str) -> str:
    return re.sub(r"[^a-zA-Z0-9,]+", "", w).lower()


def word_weights(words: list[str]) -> list[float]:
    weights = []
    for w in words:
        base = max(2.2, len(re.sub(r"[^a-zA-Z0-9]", "", w)) * 0.85)
        if w.endswith((".", "!", "?")):
            base += 2.6
        elif w.endswith(","):
            base += 1.4
        weights.append(base)
    return weights


def write_ass(
    timeline: list[tuple[float, float, str, set[str]]],
    vid_dur: float,
) -> None:
    header = """[Script Info]
ScriptType: v4.00+
PlayResX: 1920
PlayResY: 1080
WrapStyle: 0
ScaledBorderAndShadow: yes

[V4+ Styles]
Format: Name, Fontname, Fontsize, PrimaryColour, SecondaryColour, OutlineColour, BackColour, Bold, Italic, Underline, StrikeOut, ScaleX, ScaleY, Spacing, Angle, BorderStyle, Outline, Shadow, Alignment, MarginL, MarginR, MarginV, Encoding
Style: Sub,Segoe UI,31,&H00FFFFFF,&H00EAE42B,&HAA080B10,&HCA0A0D14,1,0,0,0,100,100,0.2,0,3,11,0,8,90,90,22,1
Style: Badge,Segoe UI,18,&H28DCE3EE,&H28DCE3EE,&H00000000,&H00000000,0,0,0,0,100,100,0.2,0,1,0,0,9,0,0,0,1

[Events]
Format: Layer, Start, End, Style, Name, MarginL, MarginR, MarginV, Effect, Text
"""
    lines = []
    end_all = fmt_ass_time(vid_dur)
    lines.append(
        f"Dialogue: 3,0:00:00.00,{end_all},Badge,,0,0,0,,"
        rf"{{\pos(1878,32)\fs18}}{{\1c&HEAE42B&}}● {{\1c&HCBD5E1&}}FiNotch v1.0.0 · @itzluthfi"
    )

    for start, end, text, highlights in timeline:
        words = text.split()
        weights = word_weights(words)
        total_w = sum(weights)
        dur = max(0.3, end - start)

        t_cur = start
        for idx, (w, wt) in enumerate(zip(words, weights)):
            w_dur = dur * (wt / total_w)
            w_start = t_cur
            w_end = end if idx == len(words) - 1 else t_cur + w_dur
            t_cur = w_end

            disp_end = min(vid_dur - 0.05, w_end + (0.18 if idx == len(words) - 1 else 0.0))
            parts = []
            for j, tok in enumerate(words):
                is_key = clean_tok(tok) in highlights
                if j == idx:
                    parts.append(rf"{{\1c&HEAE42B&}}{tok}{{\1c&HFFFFFF&}}")
                elif j < idx:
                    col = r"&HF5F9FF&" if not is_key else r"&HEEFBFF&"
                    parts.append(rf"{{\1c{col}}}{tok}")
                else:
                    parts.append(rf"{{\1c&H8E99A8&\1a&H38&}}{tok}{{\1a&H00&}}")

            fad = r"{\fad(120,0)}" if idx == 0 else (r"{\fad(0,220)}" if idx == len(words) - 1 else "")
            lines.append(
                f"Dialogue: 1,{fmt_ass_time(w_start)},{fmt_ass_time(disp_end)},Sub,,0,0,0,,{fad}{' '.join(parts)}"
            )

    ASS_OUT.write_text(header + "\n".join(lines) + "\n", encoding="utf-8")


def main():
    api_key = os.environ.get("GEMINI_API_KEY")
    if not api_key:
        print("ERROR: Set $env:GEMINI_API_KEY first.")
        sys.exit(1)

    voice = os.environ.get("GEMINI_TTS_VOICE", "Sulafat")
    SEG_DIR.mkdir(parents=True, exist_ok=True)
    generate_flare_png(FLARE_PNG)

    print(f"Preparing {len(SCENES)} calm 1.0x {voice} segments...", flush=True)
    scene_plans = []
    out_cursor = 0.0
    transitions = []

    for idx, (s0, s1, lead_pad, tail_pad, spoken, display, highlights) in enumerate(SCENES):
        wav = SEG_DIR / f"seg_{idx}.wav"
        if wav.exists() and wav.stat().st_size > 10000:
            vo_dur = probe_duration(wav)
            src_tag = "cached"
        else:
            vo_dur = tts_segment(api_key, voice, spoken, wav)
            src_tag = "fetched"

        src_dur = s1 - s0
        out_dur = max(src_dur, lead_pad + vo_dur + tail_pad)
        stretch = out_dur / src_dur
        out_start = out_cursor
        out_end = out_start + out_dur
        vo_start = out_start + lead_pad
        vo_end = vo_start + vo_dur
        if idx > 0:
            transitions.append(out_start)
        print(
            f"  [{idx}] {src_tag:7s} vo={vo_dur:.2f}s | out={out_start:5.2f}s->{out_end:5.2f}s "
            f"(dur={out_dur:.2f}s, slow={stretch:.2f}x): {spoken}",
            flush=True,
        )
        scene_plans.append((s0, s1, stretch, out_start, out_end, wav, vo_start, vo_end, display, highlights))
        out_cursor = out_end

    total_dur = out_cursor
    print(f"Final keynote duration: {total_dur:.2f}s (transitions: {[round(x, 2) for x in transitions]})", flush=True)

    synthesize_synced_soundtrack(total_dur, transitions, MUSIC_OUT)
    timeline = [(vo_s, vo_e, disp, hl) for (*_, vo_s, vo_e, disp, hl) in scene_plans]
    write_ass(timeline, total_dur)

    # Build FFmpeg filter graph:
    # 0: _clean_cut.mp4 | 1: _soundtrack_ext.wav | 2: _flare.png | 3..N: cached/fetched 1.0x Sulafat WAVs
    inputs = [
        "-i", str(VIDEO_IN),
        "-i", str(MUSIC_OUT),
        "-loop", "1", "-t", f"{total_dur:.2f}", "-i", str(FLARE_PNG),
    ]
    filter_parts = []

    # Per-scene smooth time stretch + concat (keeps every UI card synced dead-on to its spoken sentence)
    v_seg_labels = []
    for i, (s0, s1, stretch, out_s, out_e, *_rest) in enumerate(scene_plans):
        lbl = f"sv{i}"
        filter_parts.append(
            f"[0:v]trim={s0:.3f}:{s1:.3f},setpts=(PTS-STARTPTS)*{stretch:.4f},fps=30[{lbl}]"
        )
        v_seg_labels.append(f"[{lbl}]")
    filter_parts.append(f"{''.join(v_seg_labels)}concat=n={len(v_seg_labels)}:v=1:a=0[vcat]")

    # Scene-synced B-roll Ken Burns drift (gentle optical zoom + Music left->right pan)
    t_bounds = [p[4] for p in scene_plans]  # out_end for each scene
    def zoom_clause(i):
        ts = scene_plans[i][3]
        te = scene_plans[i][4]
        d = max(0.1, te - ts)
        if i == 0:
            return f"1.0+0.038*((t-{ts:.3f})/{d:.3f})"
        if i in (1, 2):
            return "1.0"  # live animated recording — keep sharp & full frame
        if i == 3:
            return f"1.022+0.048*((t-{ts:.3f})/{d:.3f})"
        if i == 4:
            return f"1.015+0.045*((t-{ts:.3f})/{d:.3f})"
        if i == 5:
            return f"1.025+0.040*((t-{ts:.3f})/{d:.3f})"
        if i == 6:
            return f"1.0+0.038*((t-{ts:.3f})/{d:.3f})"
        return f"1.028-0.028*((t-{ts:.3f})/{d:.3f})"

    zoom_expr = zoom_clause(len(scene_plans) - 1)
    for i in range(len(scene_plans) - 2, -1, -1):
        zoom_expr = f"if(lt(t,{t_bounds[i]:.3f}),{zoom_clause(i)},{zoom_expr})"

    ms, me = scene_plans[3][3], scene_plans[3][4]
    pan_x = f"if(between(t,{ms:.3f},{me:.3f}),(iw-ow)*(0.20+0.60*((t-{ms:.3f})/{me - ms:.3f})),(iw-ow)/2)"

    # Glass-sheen diagonal flare sweep across every scene cut
    x_sweep = "-1000"
    enable_parts = []
    for tc in transitions:
        t0, t1 = tc - 0.38, tc + 0.38
        enable_parts.append(f"between(t,{t0:.3f},{t1:.3f})")
        x_sweep = f"if(between(t,{t0:.3f},{t1:.3f}),-900+2820*((t-{t0:.3f})/0.76),{x_sweep})"
    enable_expr = "+".join(enable_parts)

    ass_esc = str(ASS_OUT).replace("\\", "/").replace(":", r"\:")
    filter_parts.append(
        f"[vcat]drawbox=x=1635:y=24:w=265:h=40:color=#000202@1:t=fill,"
        f"scale=w='trunc(iw*({zoom_expr})/2)*2':h='trunc(ih*({zoom_expr})/2)*2':eval=frame,"
        f"crop=1920:1080:x='{pan_x}':y='(ih-oh)/2',"
        f"unsharp=3:3:0.32,vignette=PI/6.5[vbase]"
    )
    filter_parts.append("[2:v]format=rgba[fl]")
    filter_parts.append(
        f"[vbase][fl]overlay=x='{x_sweep}':y=0:enable='{enable_expr}':format=auto,"
        f"subtitles='{ass_esc}'[vout]"
    )

    # Audio mix: ducked ambient soundtrack + natural 1.0x Sulafat segments + loudnorm
    filter_parts.append(f"[1:a]atrim=0:{total_dur:.3f},volume=0.28[bg]")
    vo_labels = []
    for i, (*_, wav, vo_s, _vo_e, _disp, _hl) in enumerate(scene_plans):
        inputs.extend(["-i", str(wav)])
        delay_ms = int(vo_s * 1000)
        lbl = f"va{i}"
        filter_parts.append(f"[{i+3}:a]adelay={delay_ms}|{delay_ms},volume=1.22[{lbl}]")
        vo_labels.append(f"[{lbl}]")
    filter_parts.append(
        f"{''.join(vo_labels)}amix=inputs={len(vo_labels)}:normalize=0[vo_all];"
        f"[bg][vo_all]amix=inputs=2:duration=first:dropout_transition=2,loudnorm=I=-15:TP=-1.5:LRA=9[aout]"
    )

    cmd = [
        "ffmpeg", "-y", *inputs,
        "-filter_complex", ";".join(filter_parts),
        "-map", "[vout]", "-map", "[aout]",
        "-c:v", "libx264", "-preset", "medium", "-crf", "17", "-pix_fmt", "yuv420p",
        "-c:a", "aac", "-b:a", "192k",
        "-t", f"{total_dur:.3f}", "-movflags", "+faststart",
        str(FINAL_OUT),
    ]
    subprocess.run(cmd, check=True)
    print(f"OK: {FINAL_OUT} ({FINAL_OUT.stat().st_size / (1024*1024):.2f} MB, {total_dur:.2f}s)", flush=True)


if __name__ == "__main__":
    main()
