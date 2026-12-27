"""Generates 8 concise, screen-matched, calm 1.0x Indonesian female Gemini 3.8
Flash TTS (voice: Sulafat) clips for FiNotch Trailer v3 into scripts/_vo_v3/.
Uses automatic 429 retry/backoff and trims only leading/trailing dead air.
"""

import base64
import json
import os
import subprocess
import sys
import time
import urllib.error
import urllib.request
import wave
from pathlib import Path

import numpy as np

OUT_DIR = Path(r"E:\FiNotch\scripts\_vo_v3")

LINES = [
    ("v3_0.wav", "Kenalkan FiNotch. Dynamic Island ringan untuk Windows.", "Kenalkan FiNotch. Dynamic Island ringan untuk Windows."),
    ("v3_1.wav", "Tema kaca putih transparan, hanya tiga koma lima megabyte.", "Tema kaca putih transparan, hanya 3,49 MB."),
    ("v3_2.wav", "Tarik file ke rak, lalu rasakan Dock kaca yang halus.", "Tarik file ke rak, lalu rasakan Dock kaca yang halus."),
    ("v3_3.wav", "Musik, lirik, jadwal shalat, dan fokus dalam satu pulau.", "Musik, lirik, jadwal shalat, dan fokus dalam satu pulau."),
    ("v3_4.wav", "OCR offline, Task Manager NPU, dan filter pencarian per disk.", "OCR offline, TaskMgr NPU, dan filter pencarian per disk."),
    ("v3_5.wav", "Ask FiNotch, mendukung Gemini, Sembilan Router, dan server MCP lokal.", "Ask FiNotch: Gemini, 9Router, dan server MCP lokal."),
    ("v3_6.wav", "Pengaturan penuh dari ikon gerigi di notch, dalam lima belas bahasa.", "Pengaturan penuh dari gerigi di notch · 15 bahasa."),
    ("v3_proof.wav", "Sepuluh kali lebih ringan dari aplikasi Electron biasa.", "10× lebih ringan dari aplikasi Electron biasa."),
    ("v3_7.wav", "Gratis selamanya, lisensi MIT. Unduh di GitHub itzluthfi.", "Gratis selamanya, MIT. Unduh di GitHub itzluthfi."),
]


def probe_dur(p: Path) -> float:
    return float(
        subprocess.run(
            ["ffprobe", "-v", "error", "-show_entries", "format=duration", "-of", "default=noprint_wrappers=1:nokey=1", str(p)],
            capture_output=True, text=True, check=True,
        ).stdout.strip()
    )


def trim_silence(in_wav: Path, out_wav: Path, thresh: float = 0.011) -> float:
    with wave.open(str(in_wav), "rb") as wf:
        sr = wf.getframerate()
        nch = wf.getnchannels()
        raw = wf.readframes(wf.getnframes())
    data = np.frombuffer(raw, dtype=np.int16).astype(np.float32) / 32768.0
    if nch > 1:
        data = data.reshape(-1, nch).mean(axis=1)
    win = max(1, int(sr * 0.02))
    env = np.sqrt(np.convolve(data * data, np.ones(win) / win, mode="same"))
    idx = np.where(env > thresh)[0]
    s = max(0.0, idx[0] / sr - 0.03) if len(idx) else 0.0
    e = min(len(data) / sr, idx[-1] / sr + 0.08) if len(idx) else len(data) / sr
    fade_out_st = max(0.01, e - s - 0.05)
    subprocess.run(
        [
            "ffmpeg", "-y", "-loglevel", "error", "-i", str(in_wav),
            "-ss", f"{s:.3f}", "-to", f"{e:.3f}",
            "-af", f"afade=t=in:st=0:d=0.025,afade=t=out:st={fade_out_st:.3f}:d=0.05",
            "-ar", "24000", "-ac", "1", str(out_wav),
        ],
        check=True,
    )
    return probe_dur(out_wav)


def fetch_tts(api_key: str, voice: str, text: str, out_wav: Path) -> float:
    raw_wav = out_wav.with_suffix(".raw.wav")
    url = "https://generativelanguage.googleapis.com/v1beta/interactions"
    payload = {
        "model": "gemini-3.8-flash-tts",
        "store": False,
        "input": [{
            "type": "user_input",
            "content": [{
                "type": "text",
                "text": text,
                "annotations": [{
                    "type": "speech_metadata",
                    "style": "calm, poised, elegant, warm premium female brand narrator speaking clear natural Indonesian at a graceful measured pace, like an Apple keynote",
                }],
            }],
        }],
        "response_format": {"type": "audio", "mime_type": "audio/wav"},
        "generation_config": {"speech_config": [{"voice": voice}]},
    }
    data_bytes = json.dumps(payload).encode("utf-8")
    for attempt in range(6):
        req = urllib.request.Request(
            url, data=data_bytes,
            headers={"Content-Type": "application/json", "x-goog-api-key": api_key},
            method="POST",
        )
        try:
            with urllib.request.urlopen(req, timeout=90) as resp:
                body = json.loads(resp.read().decode("utf-8"))
            break
        except urllib.error.HTTPError as e:
            if e.code in (429, 500, 503) and attempt < 5:
                wait = 24 + attempt * 14
                print(f"  Rate limit ({e.code}), waiting {wait}s...", flush=True)
                time.sleep(wait)
            else:
                raise
    b64 = body.get("output_audio", {}).get("data") if isinstance(body.get("output_audio"), dict) else None
    if not b64:
        for step in body.get("steps", []):
            if step.get("type") == "model_output":
                for part in step.get("content", []):
                    if part.get("type") == "audio" and part.get("data"):
                        b64 = part["data"]
                        break
    if not b64:
        raise RuntimeError(f"No audio for: {text}")
    raw_wav.write_bytes(base64.b64decode(b64))
    dur = trim_silence(raw_wav, out_wav)
    raw_wav.unlink(missing_ok=True)
    return dur


def main():
    api_key = os.environ.get("GEMINI_API_KEY")
    if not api_key:
        print("Set $env:GEMINI_API_KEY first.")
        sys.exit(1)
    voice = os.environ.get("GEMINI_TTS_VOICE", "Sulafat")
    OUT_DIR.mkdir(parents=True, exist_ok=True)
    manifest = []
    for fname, spoken, display in LINES:
        out = OUT_DIR / fname
        if out.exists() and out.stat().st_size > 12000:
            dur = probe_dur(out)
            tag = "cached"
        else:
            dur = fetch_tts(api_key, voice, spoken, out)
            tag = "fetched"
            # Gentle spacing avoids free-tier 429 burst
            time.sleep(1.5)
        print(f"  [{tag:7s}] {fname}: {dur:.2f}s | {display}", flush=True)
        manifest.append({"file": fname, "dur": round(dur, 3), "spoken": spoken, "display": display})
    (OUT_DIR / "manifest.json").write_text(json.dumps(manifest, indent=2, ensure_ascii=False), encoding="utf-8")
    print("OK manifest saved:", OUT_DIR / "manifest.json", flush=True)


if __name__ == "__main__":
    main()
