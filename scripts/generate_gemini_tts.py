"""Generate Indonesian launch voiceover using Gemini TTS (gemini-3.8-flash-tts)
and mix it with E:/FiNotch/scripts/_soundtrack.wav + E:/FiNotch/dist/finotch-showcase-v2.mp4.

Usage (PowerShell):
    $env:GEMINI_API_KEY = "AIza..."
    python E:\FiNotch\scripts\generate_gemini_tts.py
"""

import base64
import os
import subprocess
import sys
from pathlib import Path

from google import genai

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


def main():
    api_key = os.environ.get("GEMINI_API_KEY")
    if not api_key:
        print("ERROR: Set $env:GEMINI_API_KEY first before running this script.")
        sys.exit(1)

    client = genai.Client(api_key=api_key, http_options={"api_version": "v1beta"})
    voice = os.environ.get("GEMINI_TTS_VOICE", "Kore")
    print(f"Generating Gemini TTS (gemini-3.8-flash-tts, voice={voice})...")

    interaction = client.interactions.create(
        model="gemini-3.8-flash-tts",
        input=[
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
        generation_config={
            "response_modalities": ["audio"],
            "speech_config": {"voice_config": {"prebuilt_voice_config": {"voice_name": voice}}},
        },
        store=False,
    )

    audio = interaction.output_audio
    if not audio or not audio.data:
        print("ERROR: Gemini TTS returned no audio payload.")
        sys.exit(1)

    raw = base64.b64decode(audio.data) if isinstance(audio.data, str) else bytes(audio.data)
    VOICE_OUT.write_bytes(raw)
    print(f"Saved voiceover: {VOICE_OUT} ({len(raw) / 1024:.1f} KB)")

    # Mix voiceover loudly & cleanly over ducked music bed into final MP4
    cmd = [
        "ffmpeg", "-y",
        "-i", str(VIDEO_IN),
        "-i", str(MUSIC_IN),
        "-i", str(VOICE_OUT),
        "-filter_complex",
        "[1:a]volume=0.38[bg];[2:a]adelay=500|500,volume=1.18[vo];[bg][vo]amix=inputs=2:duration=first:dropout_transition=2,loudnorm[aout]",
        "-map", "0:v", "-map", "[aout]",
        "-c:v", "copy", "-c:a", "aac", "-b:a", "192k", "-shortest",
        "-movflags", "+faststart",
        str(FINAL_OUT),
    ]
    subprocess.run(cmd, check=True)
    print(f"OK: {FINAL_OUT} ({FINAL_OUT.stat().st_size / (1024*1024):.2f} MB)")


if __name__ == "__main__":
    main()
