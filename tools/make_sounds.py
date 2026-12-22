#!/usr/bin/env python3
"""Makes the sounds added by the Rust version.

Usage: python3 -m pip install numpy soundfile, then python3 tools/make_sounds.py
"""

from pathlib import Path

import numpy as np
import soundfile

SOUND = Path(__file__).resolve().parent.parent / "sound"
RATE = 44100
rng = np.random.default_rng(1)


def seconds(duration):
    return np.arange(int(duration * RATE)) / RATE


def note(frequency, duration, decay, start=0.0, total=None):
    """A soft bell: a sine and two quieter overtones."""
    t = seconds(duration)
    wave = sum(np.sin(2 * np.pi * frequency * k * t) * level for k, level in ((1, 1.0), (2, 0.35), (3, 0.12)))
    wave = wave * np.exp(-t * decay) * np.minimum(t / 0.004, 1)
    out = np.zeros(int((total or start + duration) * RATE))
    first = int(start * RATE)
    out[first : first + len(wave)] = wave[: len(out) - first]
    return out


def low_pass(wave, cutoffs):
    out, level = np.empty_like(wave), 0.0
    for i, amount in enumerate(1 - np.exp(-2 * np.pi * cutoffs / RATE)):
        level += amount * (wave[i] - level)
        out[i] = level
    return out


def explosion():
    t = seconds(0.55)
    noise = low_pass(rng.normal(size=len(t)), 5200 * np.exp(-t * 7) + 180)
    thump = np.sin(2 * np.pi * np.cumsum(150 * np.exp(-t * 9) + 38) / RATE)
    return noise / np.abs(noise).max() * np.exp(-t * 7) + 0.8 * thump * np.exp(-t * 8)


def near_miss():
    return note(1318.5, 0.22, 20, 0, 0.3) * 0.7 + note(1975.5, 0.22, 20, 0.055, 0.3)


def zone():
    return sum(note(f, 1.3, 3.2, i * 0.11, 1.8) for i, f in enumerate((293.66, 440.0, 587.33, 880.0)))


def unlock():
    return sum(note(f, 0.7, 6, i * 0.085, 1.1) for i, f in enumerate((523.25, 659.25, 783.99, 1046.5, 1318.5)))


def click():
    """The click of the original, without its two seconds of silence."""
    wave, rate = soundfile.read(SOUND / "mouse_click.wav", always_2d=True)
    loud = np.where(np.abs(wave).max(axis=1) > 0.004)[0]
    return wave[max(loud[0] - 200, 0) : loud[-1] + 400], rate


def save(name, wave, peak=None, rate=RATE):
    if peak:
        wave = wave / np.abs(wave).max() * peak
    path = SOUND / f"{name}.ogg"
    soundfile.write(path, wave, rate, format="OGG", subtype="VORBIS")
    print(f"{path.name}  {len(wave) / rate:.2f} s  {path.stat().st_size // 1024} KB")


save("explosion", explosion(), 0.5)
save("near_miss", near_miss(), 0.28)
save("zone", zone(), 0.4)
save("unlock", unlock(), 0.4)
wave, rate = click()
save("mouse_click", wave, rate=rate)
