"""Writes chirp.wav: 4 seconds of 16-bit mono at 8 kHz that make a clear spectrogram.

0-2 s a tone sweeping from 200 Hz to 3.5 kHz, 2-3 s a chord of 440 Hz and 1 kHz with
overtones, 3-3.5 s a burst of noise, then a quiet tone at 2.5 kHz.

Run: python make_chirp.py
"""

import math
import random
import struct
import wave
from pathlib import Path

RATE = 8000


def sample(t, rng):
    if t < 2.0:
        # Phase of a linear sweep: the integral of its frequency.
        start, end = 200.0, 3500.0
        phase = 2 * math.pi * (start * t + (end - start) * t * t / 4.0)
        return 0.8 * math.sin(phase)
    if t < 3.0:
        return sum(
            0.3 / k * math.sin(2 * math.pi * f * k * t) for f in (440.0, 1000.0) for k in (1, 2, 3)
        )
    if t < 3.5:
        return rng.uniform(-0.5, 0.5)
    return 0.05 * math.sin(2 * math.pi * 2500.0 * t)


def main():
    rng = random.Random(7)
    frames = b"".join(
        struct.pack("<h", round(32767 * sample(n / RATE, rng))) for n in range(4 * RATE)
    )
    out = Path(__file__).with_name("chirp.wav")
    with wave.open(str(out), "wb") as file:
        file.setnchannels(1)
        file.setsampwidth(2)
        file.setframerate(RATE)
        file.writeframes(frames)
    print(f"{out.name}: {out.stat().st_size} bytes")


main()
