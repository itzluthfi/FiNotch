"""Generate Indonesian launch voiceover using Gemini TTS (gemini-3.8-flash-tts)
via the official v1beta Interactions REST endpoint (zero extra SDK upgrade needed)
and mix it with E:/FiNotch/scripts/_soundtrack.wav + E:/FiNotch/dist/finotch-showcase-v2.mp4.

Usage (PowerShell):
    $env:GEMINI_API_KEY = "AIza..."
    python E:\FiNotch\scripts\generate_gemini_tts.py
"""

import base64
import json
import os
import subprocess
import sys
import urllib.error
import urllib.request
from pathlib import Path

SCRIPT_TEXT = (
    "Kenalkan FiNotch. Dynamic Island dan glass dock modern untuk Windows 10 dan 11. "
    "Hanya 3,46 megabyte, ditulis murni dengan Rust tanpa WebView, super ringan dan gratis selamanya. "
    "Arahkan kursor ke tepi atas, notch langsung terbuka mulus. "
    "Atur musik dengan lirik tersinkron, ketik pengingat bahasa alami, atau tarik file langsung ke rak. "
    "Dilengkapi Pomodoro 25-5-15, jadwal shalat offline Kemenag RI, dan tracker minum harian. "
    "Fitur unik yang jarang ada: OCR offline, color picker HEX, konverter file lokal, dan Task Manager dengan grafik NPU. "
    "Dan satu-satunya notch dengan server MCP lokal untuk Antigravity, Claude Code, dan Cursor. "
    "Semua bisa dikustom penuh lewat halaman Settings kaca buram modern, termasuk preset Dock dan bahasa Indonesia. "
    "FiNotch. Gratis, open-source MIT. Unduh sekarang di GitHub itzluthfi."
)

VIDEO_IN = Path(r"E:\FiNotch\dist\finotch-showcase-v2.mp4")
MUSIC_IN = Path(r"E:\FiNotch\scripts\_soundtrack.wav")
VOICE_OUT = Path(r"E:\FiNotch\scripts\_voice_gemini.wav")
FINAL_OUT = Path(r"E:\FiNotch\dist\finotch-showcase-tts.mp4")


def extract_audio_b64(data: dict) -> str | None:
    if isinstance(data.get("output_audio"), dict) and data["output_audio"].get("data"):
        return data["output_audio"]["data"]
    for step in data.get("steps", []):
        if step.get("type") == "model_output":
            for part in step.get("content", []):
                if part.get("type") == "audio" and part.get("data"):
                    return part["data"]
    return None


def main():
    api_key = os.environ.get("GEMINI_API_KEY")
    if not api_key:
        print("ERROR: Set $env:GEMINI_API_KEY first before running this script.")
        sys.exit(1)

    voice = os.environ.get("GEMINI_TTS_VOICE", "Charon")
    print(f"Generating Gemini TTS (gemini-3.8-flash-tts, voice={voice})...")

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
                        "text": SCRIPT_TEXT,
                        "annotations": [
                            {
                                "type": "speech_metadata",
                                "style": "confident, warm, modern tech product keynote narrator in natural Indonesian",
                            }
                        ],
                    }
                ],
            }
        ],
        "response_format": {"type": "audio", "mime_type": "audio/wav"},
        "generation_config": {
            "speech_config": [{"voice": voice}],
        },
    }

    req = urllib.request.Request(
        url,
        data=json.dumps(payload).encode("utf-8"),
        headers={
            "Content-Type": "application/json",
            "x-goog-api-key": api_key,
        },
        method="POST",
    )

    try:
        with urllib.request.urlopen(req, timeout=90) as resp:
            body = json.loads(resp.read().decode("utf-8"))
    except urllib.error.HTTPError as e:
        err_text = e.read().decode("utf-8", errors="ignore")
        print(f"HTTP {e.code}: {err_text}")
        sys.exit(1)

    b64 = extract_audio_b64(body)
    if not b64:
        print("ERROR: No audio returned. Keys:", list(body.keys()))
        sys.exit(1)

    raw = base64.b64decode(b64)
    VOICE_OUT.write_bytes(raw)
    print(f"Saved voiceover: {VOICE_OUT} ({len(raw) / 1024:.1f} KB)")

    # Probe voiceover duration and tempo-fit gently only if slightly longer than 39s
    probe = subprocess.run(
        ["ffprobe", "-v", "error", "-show_entries", "format=duration", "-of", "default=noprint_wrappers=1:nokey=1", str(VOICE_OUT)],
        capture_output=True, text=True, check=True,
    )
    vo_dur = float(probe.stdout.strip())
    print(f"Voiceover duration: {vo_dur:.2f}s")
    atempo = max(1.0, min(1.38, vo_dur / 38.2)) if vo_dur > 38.8 else 1.0
    vo_chain = f"atempo={atempo:.3f}," if atempo > 1.0 else ""

    cmd = [
        "ffmpeg", "-y",
        "-i", str(VIDEO_IN),
        "-i", str(MUSIC_IN),
        "-i", str(VOICE_OUT),
        "-filter_complex",
        f"[1:a]volume=0.34[bg];[2:a]{vo_chain}adelay=450|450,volume=1.22[vo];[bg][vo]amix=inputs=2:duration=first:dropout_transition=2,loudnorm[aout]",
        "-map", "0:v", "-map", "[aout]",
        "-c:v", "copy", "-c:a", "aac", "-b:a", "192k", "-shortest",
        "-movflags", "+faststart",
        str(FINAL_OUT),
    ]
    subprocess.run(cmd, check=True)
    print(f"OK: {FINAL_OUT} ({FINAL_OUT.stat().st_size / (1024*1024):.2f} MB)")


if __name__ == "__main__":
    main()
