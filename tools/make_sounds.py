#!/usr/bin/env python3
"""Makes the sounds added by the Rust version.

Usage: python3 -m pip install numpy soundfile, then python3 tools/make_sounds.py [name...]
"""

import sys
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
        # No click at the end.
        wave = wave * np.minimum(np.arange(len(wave), 0, -1) / (0.02 * RATE), 1)
    path = SOUND / f"{name}.ogg"
    soundfile.write(path, wave, rate, format="OGG", subtype="VORBIS")
    print(f"{path.name}  {len(wave) / rate:.2f} s  {path.stat().st_size // 1024} KB")


def noise(duration, cutoffs):
    """Wind and friction: noise without its highest part."""
    wave = low_pass(rng.normal(size=int(duration * RATE)), cutoffs)
    return wave / np.abs(wave).max()


def sweep(frequencies):
    """A tone that changes, given its frequency at each instant."""
    return np.sin(2 * np.pi * np.cumsum(frequencies) / RATE)


def slide():
    t = seconds(0.34)
    return (noise(0.34, 900 + 3800 * np.exp(-t * 9)) - 0.4 * noise(0.34, 0 * t + 500)) * np.minimum(t / 0.02, 1) * np.exp(-t * 9)


def roar():
    """A small dinosaur doing its best."""
    t = seconds(1.05)
    pitch = 118 + 95 * np.exp(-((t - 0.22) / 0.17) ** 2) - 45 * t
    phase = 2 * np.pi * np.cumsum(pitch * (1 + 0.035 * np.sin(2 * np.pi * 27 * t))) / RATE
    voice = sum(np.sin(phase * k) * level for k, level in ((0.5, 0.6), (1, 1.0), (2, 0.8), (3, 0.65), (4, 0.4), (5, 0.3), (7, 0.15)))
    rasp = 1 + 0.55 * np.sin(2 * np.pi * 34 * t + 2 * np.sin(2 * np.pi * 7 * t))
    breath = noise(1.05, 2600 * np.exp(-t * 1.6) + 300)
    return np.tanh((voice * rasp * 0.8 + breath * 1.1) * 0.9) * np.minimum(t / 0.05, 1) * np.exp(-np.maximum(t - 0.4, 0) * 5.5)


def shield():
    return sum(note(f, 0.6, 7, i * 0.05, 0.8) for i, f in enumerate((440.0, 554.37, 659.25, 880.0)))


def glass(count, low, high, duration, decay):
    """Many small pieces ringing at random."""
    return sum(note(rng.uniform(low, high), 0.3, rng.uniform(14, 34), rng.uniform(0, 1) ** 2 * (duration - 0.3), duration) * rng.uniform(0.3, 1) for _ in range(count)) * np.exp(-seconds(duration) * decay)


def shield_break():
    t = seconds(0.6)
    return glass(26, 1500, 4800, 0.6, 3) * 0.35 + noise(0.6, 5000 * np.exp(-t * 14) + 200) * np.exp(-t * 16)


def clock():
    """Two ticks, then time slows down."""
    ticks = sum(note(f, 0.08, 60, start, 0.95) for f, start in ((1900, 0), (1500, 0.14), (1900, 0.3), (1500, 0.52)))
    t = seconds(0.95)
    return ticks + 0.35 * sweep(620 * np.exp(-t * 1.3)) * np.minimum(t / 0.1, 1) * np.exp(-t * 3)


def amber():
    return note(1567.98, 0.16, 26, 0, 0.24) * 0.8 + note(2349.32, 0.18, 24, 0.035, 0.24)


def bounce():
    t = seconds(0.42)
    return (sweep(170 + 420 * t + 60 * np.sin(2 * np.pi * 17 * t) * np.exp(-t * 5)) + 0.4 * sweep(340 + 840 * t)) * np.minimum(t / 0.006, 1) * np.exp(-t * 7.5)


def crack():
    t = seconds(0.5)
    clicks = sum(note(rng.uniform(900, 2600), 0.05, 90, start, 0.5) for start in (0, 0.03, 0.075, 0.16, 0.2, 0.31))
    return clicks * 0.6 + noise(0.5, 3400 * np.exp(-t * 20) + 260) * np.exp(-t * 17)


def alarm():
    t = seconds(1.5)
    tone = np.where((t * 4).astype(int) % 2 == 0, 466.16, 349.23)
    phase = 2 * np.pi * np.cumsum(tone) / RATE
    siren = np.tanh(2.2 * np.sin(phase)) * 0.6 + 0.3 * np.sin(phase * 2)
    gate = np.minimum((t * 4 % 1) / 0.04, 1) * np.minimum((1 - t * 4 % 1) / 0.12, 1)
    return low_pass(siren * gate, 0 * t + 2400) * np.minimum((1.5 - t) / 0.4, 1) + 0.5 * sweep(0 * t + 58.27) * np.exp(-t * 1.5)


def plasma():
    t = seconds(0.34)
    return (sweep(1250 * np.exp(-t * 9) + 130 + 45 * np.sin(2 * np.pi * 60 * t)) + 0.3 * noise(0.34, 0 * t + 3000)) * np.minimum(t / 0.004, 1) * np.exp(-t * 11)


def boss_hit():
    """Something solid on a big empty machine."""
    t = seconds(0.45)
    metal = sum(np.sin(2 * np.pi * f * t) * np.exp(-t * d) * a for f, d, a in ((196, 9, 1.0), (431, 12, 0.7), (767, 17, 0.5), (1210, 25, 0.35), (1874, 34, 0.25)))
    return metal + noise(0.45, 4500 * np.exp(-t * 30) + 200) * np.exp(-t * 40)


def victory():
    melody = ((587.33, 0), (739.99, 0.13), (880.0, 0.26), (1174.66, 0.42), (880.0, 0.62), (1174.66, 0.75))
    tune = sum(note(f, 0.95, 4.2, start, 2.0) for f, start in melody)
    chord = sum(note(f, 1.25, 2.4, 0.75, 2.0) * 0.5 for f in (293.66, 440.0, 739.99))
    return tune + chord


# Each sound, and how loud its loudest instant is.
SOUNDS = {
    "explosion": (explosion, 0.5),
    "near_miss": (near_miss, 0.28),
    "zone": (zone, 0.4),
    "unlock": (unlock, 0.4),
    "slide": (slide, 0.3),
    "roar": (roar, 0.6),
    "shield": (shield, 0.32),
    "shield_break": (shield_break, 0.42),
    "clock": (clock, 0.34),
    "amber": (amber, 0.2),
    "bounce": (bounce, 0.36),
    "crack": (crack, 0.42),
    "alarm": (alarm, 0.38),
    "plasma": (plasma, 0.3),
    "boss_hit": (boss_hit, 0.4),
    "victory": (victory, 0.42),
}

if __name__ == "__main__":
    for name in sys.argv[1:] or [*SOUNDS, "mouse_click"]:
        if name == "mouse_click":
            wave, rate = click()
            save(name, wave, rate=rate)
        else:
            make, peak = SOUNDS[name]
            save(name, make(), peak)
