"""What makes the notes and the voices: brass, reeds, bells, drums, and pensioners."""

import numpy as np

from kit import RATE, TAU, clock, count, curve, dice, drive, fall, high, hiss, low, noise, phase, resonate, sweep

NAMES = {"C": 0, "D": 2, "E": 4, "F": 5, "G": 7, "A": 9, "B": 11}


def hertz(note):
    """The frequency of a note such as "Bb3" or "F#4"."""
    shift = note.count("#") - note.count("b")
    return 440.0 * 2.0 ** ((NAMES[note[0]] + shift + 12 * (int(note[-1]) + 1) - 69) / 12.0)


def envelope(seconds, attack, hold, release):
    """Rises, sinks slowly to `hold`, and is silent after `seconds` plus the release."""
    t = clock(seconds + release)
    body = np.minimum(t / attack, 1.0) * (hold + (1.0 - hold) * np.exp(-t / 0.18))
    return body * np.clip((seconds + release - t) / release, 0.0, 1.0) ** 1.5


def additive(frequency, weights, env, dull):
    """Harmonics that die first when the note gets softer, as in real brass and reeds."""
    turns, out = phase(frequency), np.zeros(len(env))
    top = float(np.max(frequency))
    for number, weight in enumerate(weights, 1):
        if weight and number * top < 15000.0:
            tone = np.sin(TAU * number * turns + 1.7 * number * number)
            out += weight * env ** (1.0 + dull * number) * tone
    return out


def vibrato(seconds, rate, depth, delay=0.15):
    t = clock(seconds)
    return 1.0 + depth * np.clip((t - delay) / 0.2, 0.0, 1.0) * np.sin(TAU * rate * t)


def tuba(note, seconds, punch=0.0):
    env = envelope(seconds, 0.018, 0.55 - 0.2 * punch, 0.07)
    t = np.arange(len(env)) / RATE
    frequency = hertz(note) * (1.0 - 0.03 * np.exp(-t / 0.02))
    weights = [0.75, 1.0, 0.72, 0.5, 0.34, 0.22, 0.14, 0.09, 0.06, 0.04]
    blat = additive(frequency, weights, env, 0.16 - 0.08 * punch)
    return blat + 0.05 * hiss(dice(note), len(env) / RATE, 150, 900)[: len(env)] * np.exp(-t / 0.03)


def brass(note, seconds, bright=0.5, wobble=0.004):
    env = envelope(seconds, 0.022, 0.75, 0.06)
    t = np.arange(len(env)) / RATE
    frequency = hertz(note) * (1.0 - 0.025 * np.exp(-t / 0.025)) * vibrato(len(env) / RATE, 5.6, wobble)
    weights = [1.0 / n ** (1.25 - 0.55 * bright) for n in range(1, 19)]
    return 0.5 * additive(frequency, weights, env, 0.14 * (1.2 - bright))


def reeds(note, seconds, spread=0.004, breath=0.15):
    """An accordion voice: three reeds that do not quite agree."""
    env = envelope(seconds, 0.03, 0.85, 0.05)
    t = np.arange(len(env)) / RATE
    env = env * (1.0 + breath * 0.3 * np.sin(TAU * 5.1 * t))
    weights = [1.0, 0.62, 0.55, 0.36, 0.3, 0.2, 0.16, 0.11, 0.08, 0.05]
    out = np.zeros(len(env))
    for detune in (-spread, 0.0, spread * 1.1):
        out += additive(np.full(len(env), hertz(note) * (1.0 + detune)), weights, env, 0.03)
    return out / 3.0


def clarinet(note, seconds, slide=0.0, wild=0.0):
    env = envelope(seconds, 0.028, 0.8, 0.05)
    t = np.arange(len(env)) / RATE
    frequency = hertz(note) * vibrato(len(env) / RATE, 5.2 + 1.3 * wild, 0.004 + 0.007 * wild)
    frequency = frequency * 2.0 ** (-slide * np.exp(-t / 0.045) / 12.0)
    weights = [1.0, 0.04 + 0.2 * wild, 0.52, 0.06 + 0.15 * wild, 0.3, 0.07, 0.17, 0.05, 0.08, 0.03, 0.04]
    air = hiss(dice(note), len(env) / RATE, 900, 4000)[: len(env)]
    return 0.8 * additive(frequency, weights, env, 0.07) + 0.012 * env * air


BELL = ((1.0, 1.0, 1.0), (2.76, 0.45, 0.5), (5.4, 0.22, 0.28), (8.93, 0.08, 0.15))


def struck(frequency, seconds, decay, partials=BELL):
    """Something hit that rings: partials are (frequency ratio, volume, share of the decay)."""
    out = np.zeros(count(seconds))
    t = clock(seconds)
    for ratio, volume, share in partials:
        if frequency * ratio < 16000.0:
            out += volume * np.sin(TAU * frequency * ratio * t) * fall(seconds, decay * share)
    return out


def bell(note, seconds=1.2, decay=0.35):
    return struck(hertz(note), seconds, decay)


def kick(seconds=0.3):
    t = clock(seconds)
    return sweep(48.0 + 110.0 * np.exp(-t / 0.022)) * fall(seconds, 0.09)


def snare(random, seconds=0.22, decay=0.05):
    rattle = hiss(random, seconds, 900, 6500) * fall(seconds, decay)
    return 0.8 * rattle + 0.5 * sweep(180.0 + 60.0 * np.exp(-clock(seconds) / 0.01)) * fall(seconds, 0.035)


def cymbal(random, seconds, decay):
    return high(low(noise(random, seconds), 9000.0), 3500.0) * fall(seconds, decay)


def woodblock(frequency, seconds=0.12):
    return struck(frequency, seconds, 0.022, ((1.0, 1.0, 1.0), (1.72, 0.5, 0.7), (2.9, 0.2, 0.4)))


# --- Voices: a pulse from the throat, shaped by the resonances of the mouth. ---

VOWELS = {
    "a": (690.0, 1130.0, 2450.0, 3300.0),
    "o": (440.0, 800.0, 2350.0, 3200.0),
    "u": (330.0, 740.0, 2250.0, 3200.0),
    "e": (470.0, 1720.0, 2450.0, 3400.0),
    "i": (310.0, 2050.0, 2800.0, 3500.0),
    "@": (520.0, 1280.0, 2400.0, 3300.0),
    "m": (260.0, 950.0, 2100.0, 3000.0),
}
WIDTHS = (85.0, 110.0, 160.0, 240.0)
STRENGTHS = (1.0, -0.62, 0.3, -0.14)


def _wander(random, size, step):
    """Slow random movement between -1 and 1."""
    points = random.uniform(-1.0, 1.0, size // step + 2)
    return np.interp(np.arange(size), np.arange(len(points)) * step, points)


def throat(random, pitch, rough):
    """The buzz of old vocal cords: no two pulses are alike."""
    turns = phase(pitch * (1.0 + 0.02 * _wander(random, len(pitch), 900) + 0.012 * rough * _wander(random, len(pitch), 250)))
    part = turns % 1.0
    flow = np.where(part < 0.42, 0.5 - 0.5 * np.cos(np.pi * part / 0.42), np.cos(np.pi / 2 * (part - 0.42) / 0.16))
    flow = np.where(part < 0.58, flow, 0.0)
    strength = random.uniform(1.0 - 0.5 * rough, 1.0, int(turns[-1]) + 2)
    return np.diff(flow * strength[turns.astype(int)], prepend=0.0) * 12.0


def mouth(source, vowels):
    """Moves through (time, vowel) points."""
    seconds = len(source) / RATE
    out = np.zeros(len(source))
    for index, (width, strength) in enumerate(zip(WIDTHS, STRENGTHS)):
        path = curve(seconds, *((at, VOWELS[vowel][index]) for at, vowel in vowels))[: len(source)]
        out += strength * resonate(source, path, width)
    return out


def speak(random, seconds, pitch, vowels, volume, breath=0.1, rough=0.5):
    """`pitch` and `volume` are (time, value) points, `vowels` are (time, vowel) points."""
    loud = curve(seconds, *volume)
    source = throat(random, curve(seconds, *pitch), rough) * loud
    source += breath * loud * high(noise(random, seconds), 700.0)
    return mouth(source, vowels)


def shout(random, seconds=0.32):
    """A few old men who shout "Hey!" because the band told them to."""
    out = np.zeros(count(seconds))
    for _ in range(4):
        base, late = random.uniform(150.0, 215.0), random.uniform(0.0, 0.025)
        pitch = ((0.0, base), (0.1, base * 1.25), (seconds, base * 0.8))
        volume = ((late, 0.0), (late + 0.03, 1.0), (0.16, 0.8), (seconds, 0.0))
        out += speak(random, seconds, pitch, ((0.0, "e"), (0.12, "e"), (seconds, "i")), volume, 0.25, 0.6)
    return drive(out / 4.0, 1.5)
