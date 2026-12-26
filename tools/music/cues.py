#!/usr/bin/env python3
"""Two short sounds over the music: an arrival chime and an alarm. Writes assets/music/chime.ogg and alarm.ogg."""
import subprocess, wave
from pathlib import Path
import numpy as np

R = 44100
OUT = Path(__file__).resolve().parent.parent.parent / "assets/music"


def bell(f, at, long, total, k=1.0):
    t = np.arange(int(total * R)) / R - at
    on = t >= 0
    t = np.clip(t, 0, None)
    v = sum(a * np.sin(2 * np.pi * f * m * t) * np.exp(-t * d / long) for m, a, d in ((1, 1.0, 3), (2.0, 0.35, 5), (2.76, 0.18, 8), (5.4, 0.06, 14)))
    return k * v * on * np.clip(t / 0.006, 0, 1)


def echo(x, gap=0.17, k=0.32, n=4):
    y = x.copy()
    for i in range(1, n + 1):
        d = int(gap * i * R)
        y[d:] += x[:-d] * k ** i
    return y


def save(name, x):
    x = x / np.abs(x).max() * 0.6
    x *= np.clip((len(x) - np.arange(len(x))) / (0.2 * R), 0, 1)
    path = OUT / f"{name}.wav"
    with wave.open(str(path), "wb") as w:
        w.setparams((1, 2, R, 0, "NONE", ""))
        w.writeframes((x * 32767).astype("<i2").tobytes())
    subprocess.run(["ffmpeg", "-y", "-loglevel", "error", "-i", str(path), "-c:a", "libvorbis", "-q:a", "4", str(OUT / f"{name}.ogg")], check=True)
    path.unlink()


save("chime", echo(bell(659.3, 0.0, 1.2, 2.4) + bell(987.8, 0.16, 1.4, 2.4, 0.9) + bell(1318.5, 0.34, 1.6, 2.4, 0.6)))
t = np.arange(int(1.5 * R)) / R
f = np.where(t % 0.5 < 0.25, 620.0, 466.0)
s = np.tanh(2.2 * np.sin(2 * np.pi * np.cumsum(f) / R)) * np.clip((t % 0.25) / 0.01, 0, 1) * np.clip((0.25 - t % 0.25) / 0.04, 0, 1) * (t < 1.0)
save("alarm", echo(np.convolve(s, np.ones(14) / 14, "same"), 0.11, 0.28, 3))
