"""Checks the built sounds: uv run --with numpy python -B tools/sounds/measure.py

Prints length, true peak, loudness, DC offset, and how the energy is spread, and fails when
something clips, clicks, or does not loop. Needs ffmpeg.
"""

import subprocess
import sys

import numpy as np

import music
from build import FOLDER, LOOPS, MUSIC
from kit import LOOP_MARGIN, RATE, average_loudness, loudness, true_peak

BANDS = ((20, 120), (120, 500), (500, 2000), (2000, 5000), (5000, 16000))


def read(path):
    channels = int(
        subprocess.run(
            ["ffprobe", "-v", "error", "-show_entries", "stream=channels", "-of", "csv=p=0", str(path)],
            check=True, capture_output=True, text=True,
        ).stdout
    )
    command = ["ffmpeg", "-v", "error", "-i", str(path), "-f", "f32le", "-ar", str(RATE), "-"]
    raw = subprocess.run(command, check=True, capture_output=True).stdout
    return np.frombuffer(raw, "<f4").astype(float).reshape(-1, channels)


def spread(signal):
    """Share of the energy per band, in percent."""
    power = np.abs(np.fft.rfft(signal.mean(axis=1))) ** 2
    pitch = np.fft.rfftfreq(len(signal), 1.0 / RATE)
    parts = [power[(pitch >= low) & (pitch < high)].sum() for low, high in BANDS]
    return [100.0 * part / sum(parts) for part in parts]


def seam(signal):
    """The bend at the loop point compared to the strongest bends elsewhere. Around 1 or less
    means that nobody can hear it."""
    around = np.concatenate([signal[-200:], signal[:200]])
    bend = np.abs(np.diff(around, 2, axis=0)).max(axis=1)[190:208].max()
    return bend / np.quantile(np.abs(np.diff(signal, 2, axis=0)).max(axis=1), 0.999)


def main():
    loops = {maker.__name__ for maker, _ in LOOPS}
    songs = {maker.__name__ for maker, _ in MUSIC}
    problems = []
    print(f"{'name':18}{'sec':>6}{'peak':>7}{'LUFS':>7}{'DC':>9}{'start':>7}{'end':>7}{'seam':>6}  energy % in {BANDS}")
    for path in sorted(p for p in FOLDER.iterdir() if p.suffix in {".wav", ".ogg"}):
        name, signal = path.stem, read(path)
        peak, offset = true_peak(signal), np.abs(signal.mean(axis=0)).max()
        start, end, joint = 0.0, 0.0, 0.0
        if name in songs:
            signal = music.as_played(signal)
        if name in loops:
            signal = signal[:-LOOP_MARGIN]
        if name in loops | songs:
            volume, joint = average_loudness(signal), seam(signal)
        else:
            volume = loudness(signal)
            start, end = np.abs(signal[:3]).max(), np.abs(signal[-3:]).max()
        shares = " ".join(f"{share:3.0f}" for share in spread(signal))
        print(
            f"{name:18}{len(signal) / RATE:6.2f}{peak:7.1f}{volume:7.1f}{offset:9.5f}{start:7.3f}{end:7.3f}{joint:6.2f}  {shares}"
        )
        # Ogg Vorbis may overshoot the ceiling a little.
        if peak > -0.2:
            problems.append(f"{name}: peak {peak:.1f} dB")
        if offset > 0.002:
            problems.append(f"{name}: DC offset {offset:.4f}")
        if max(start, end) > 0.02:
            problems.append(f"{name}: starts or ends with a click")
        if joint > 1.5:
            problems.append(f"{name}: clicks at the loop point ({joint:.1f})")
    for problem in problems:
        print(f"ERROR: {problem}", file=sys.stderr)
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
