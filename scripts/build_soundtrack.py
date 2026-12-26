"""Synthesizes a clean 40s ambient tech-product soundtrack + synced UI SFX WAV.

Zero copyright issues, zero external files — pure numpy synthesis:
- Warm analog-style chord pad (Fmaj7 -> Em7 -> Dm9 -> Cmaj7)
- Soft minimalist pulse & stereo shimmer
- Subtle glass whooshes, crisp clicks, and chime SFX synced to trailer beats
"""

import wave
from pathlib import Path

import numpy as np

SR = 48000
DUR = 40.0
N = int(SR * DUR)
OUT_WAV = Path(r"E:\FiNotch\scripts\_soundtrack.wav")


def midi_to_hz(m: float) -> float:
    return 440.0 * (2.0 ** ((m - 69.0) / 12.0))


def add_pad(buf_l, buf_r, start_s, dur_s, notes, amp=0.055):
    i0 = int(start_s * SR)
    length = min(int(dur_s * SR), N - i0)
    if length <= 0:
        return
    t = np.arange(length, dtype=np.float32) / SR
    # Smooth swell envelope
    env = np.minimum(t / 0.85, 1.0) * np.minimum((dur_s - t) / 1.1, 1.0)
    env = np.clip(env, 0.0, 1.0) ** 1.3
    sig_l = np.zeros(length, dtype=np.float32)
    sig_r = np.zeros(length, dtype=np.float32)
    for k, m in enumerate(notes):
        f = midi_to_hz(m)
        det = 1.0 + (0.0022 if k % 2 == 0 else -0.0022)
        wave_a = np.sin(2 * np.pi * f * t) + 0.25 * np.sin(2 * np.pi * f * 2 * t)
        wave_b = np.sin(2 * np.pi * (f * det) * t) + 0.18 * np.sin(2 * np.pi * (f * det) * 2 * t)
        sig_l += wave_a
        sig_r += wave_b
    norm = max(len(notes), 1)
    buf_l[i0:i0 + length] += (sig_l / norm) * env * amp
    buf_r[i0:i0 + length] += (sig_r / norm) * env * amp


def add_whoosh(buf_l, buf_r, center_s, dur_s=0.65, amp=0.09):
    rng = np.random.default_rng(int(center_s * 1000) + 7)
    length = int(dur_s * SR)
    i0 = max(0, int((center_s - dur_s / 2) * SR))
    length = min(length, N - i0)
    if length <= 0:
        return
    t = np.linspace(0, 1, length, dtype=np.float32)
    env = np.clip(np.sin(np.pi * t), 0.0, 1.0) ** 2.2
    noise = rng.standard_normal(length).astype(np.float32)
    # Simple moving-average smoothing creates soft airy whoosh
    win = 48
    smooth = np.convolve(noise, np.ones(win, dtype=np.float32) / win, mode="same")
    smooth2 = np.convolve(smooth, np.ones(24, dtype=np.float32) / 24, mode="same")
    pan = np.linspace(0.35, 0.75, length, dtype=np.float32)
    buf_l[i0:i0 + length] += smooth2 * env * amp * (1.0 - pan) * 2.0
    buf_r[i0:i0 + length] += smooth2 * env * amp * pan * 2.0


def add_click(buf_l, buf_r, at_s, freq=1450.0, amp=0.075):
    i0 = int(at_s * SR)
    length = min(int(0.055 * SR), N - i0)
    if length <= 0:
        return
    t = np.arange(length, dtype=np.float32) / SR
    sig = np.sin(2 * np.pi * freq * t * np.exp(-t * 18.0)) * np.exp(-t * 85.0) * amp
    buf_l[i0:i0 + length] += sig
    buf_r[i0:i0 + length] += sig


def add_chime(buf_l, buf_r, at_s, notes=(76, 83, 88), amp=0.065):
    for idx, m in enumerate(notes):
        i0 = int((at_s + idx * 0.06) * SR)
        length = min(int(1.6 * SR), N - i0)
        if length <= 0:
            continue
        t = np.arange(length, dtype=np.float32) / SR
        f = midi_to_hz(m)
        env = np.minimum(t / 0.012, 1.0) * np.exp(-t * 3.1)
        sig = (np.sin(2 * np.pi * f * t) + 0.22 * np.sin(2 * np.pi * f * 2 * t)) * env * amp
        buf_l[i0:i0 + length] += sig * (0.9 if idx % 2 == 0 else 0.7)
        buf_r[i0:i0 + length] += sig * (0.7 if idx % 2 == 0 else 0.9)


def add_soft_pulse(buf_l, buf_r, bpm=92.0, start_s=3.5, end_s=35.5, amp=0.055):
    step = 60.0 / bpm
    beat = start_s
    while beat < end_s:
        i0 = int(beat * SR)
        length = min(int(0.18 * SR), N - i0)
        if length > 0:
            t = np.arange(length, dtype=np.float32) / SR
            f = 72.0 * np.exp(-t * 14.0) + 38.0
            kick = np.sin(2 * np.pi * np.cumsum(f) / SR) * np.exp(-t * 16.0) * amp
            buf_l[i0:i0 + length] += kick
            buf_r[i0:i0 + length] += kick
        beat += step


def main():
    l = np.zeros(N, dtype=np.float32)
    r = np.zeros(N, dtype=np.float32)

    # Lush minimalist chord bed (Fmaj7 -> Em7 -> Dm9 -> Cmaj7, 4s each)
    chords = [
        [53, 60, 64, 67, 72],  # Fmaj7
        [52, 59, 62, 67, 71],  # Em7
        [50, 57, 60, 64, 69],  # Dm9
        [48, 55, 59, 64, 67],  # Cmaj7
    ]
    pos = 0.0
    idx = 0
    while pos < DUR:
        d = min(4.6, DUR - pos)
        add_pad(l, r, pos, d, chords[idx % len(chords)], amp=0.052)
        pos += 4.0
        idx += 1

    # Gentle heartbeat pulse during feature showcase
    add_soft_pulse(l, r, bpm=92.0, start_s=4.0, end_s=35.0, amp=0.06)

    # Synced glass whooshes at scene transitions
    for ts in [0.4, 4.0, 15.2, 20.2, 26.2, 31.2, 35.4]:
        add_whoosh(l, r, ts, dur_s=0.72, amp=0.14)

    # Crisp tactile clicks synced to notch open / tab switch / card focus
    for tc in [1.1, 4.8, 7.6, 11.4, 15.8, 17.6, 20.9, 22.7, 24.4, 27.0, 32.0]:
        add_click(l, r, tc, freq=1380.0, amp=0.06)

    # Bright signature chimes on intro logo, MCP toast, and outro logo
    add_chime(l, r, 0.55, (72, 76, 83), amp=0.058)
    add_chime(l, r, 28.4, (74, 79, 86), amp=0.062)
    add_chime(l, r, 35.8, (72, 79, 83, 88), amp=0.06)

    # Master fade in/out + gentle soft clip
    fade_in = np.minimum(np.arange(N, dtype=np.float32) / (0.6 * SR), 1.0)
    fade_out = np.minimum(np.arange(N, dtype=np.float32)[::-1] / (1.8 * SR), 1.0)
    env = np.clip(np.minimum(fade_in, fade_out), 0.0, 1.0)
    l = np.tanh(l * env * 1.45) * 0.88
    r = np.tanh(r * env * 1.45) * 0.88

    stereo = np.stack([l, r], axis=1)
    pcm = np.int16(np.clip(stereo, -1.0, 1.0) * 32767)
    with wave.open(str(OUT_WAV), "wb") as wf:
        wf.setnchannels(2)
        wf.setsampwidth(2)
        wf.setframerate(SR)
        wf.writeframes(pcm.tobytes())
    print(f"OK: {OUT_WAV} ({OUT_WAV.stat().st_size / (1024*1024):.2f} MB)")


if __name__ == "__main__":
    main()
