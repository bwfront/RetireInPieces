"""The pigeon above the town, and the machines and buses in it."""

import numpy as np

from instruments import bell, struck
from kit import RATE, TAU, band, clock, count, curve, dice, drive, echo, fall, high, hiss, low, phase, put, sweep


def dropping_fall():
    """Runs exactly as long as a dropping takes to come down."""
    seconds = 1.5
    t = clock(seconds)
    share = t / seconds
    pitch = 2300.0 * (420.0 / 2300.0) ** (share**1.15) * (1.0 + 0.006 * np.sin(TAU * 7.0 * t))
    whistle = sweep(pitch) + 0.18 * sweep(2.0 * pitch) + 0.06 * sweep(3.0 * pitch)
    volume = np.minimum(t / 0.08, 1.0) * (0.35 + 0.65 * share**1.3)
    air = hiss(dice("dropping_fall"), seconds, 250.0, 1400.0) * share**2.5
    return volume * whistle * 0.5 + 0.3 * air


def dropping_land():
    random = dice("dropping_land")
    seconds = 1.7
    out = np.zeros(count(seconds))
    put(out, drive(sweep(34.0 + 95.0 * np.exp(-clock(0.7) / 0.045)) * fall(0.7, 0.17), 2.0), 0.0, 1.0)
    slap = hiss(random, 0.4, 250.0, 2600.0) * fall(0.4, 0.035)
    put(out, drive(2.0 * slap, 1.5), 0.0, 1.0)
    # The squelch: noise that opens and closes like a wet mouth.
    t = clock(0.75)
    for bottom, top, moment, width in ((180, 480, 0.1, 0.09), (400, 900, 0.17, 0.07), (800, 1700, 0.23, 0.06), (300, 700, 0.36, 0.1)):
        gate = 0.55 + 0.45 * np.sin(TAU * (31.0 - 22.0 * t) * t)
        put(out, hiss(random, 0.75, bottom, top) * gate * np.exp(-(((t - moment) / width) ** 2)), 0.0, 0.85)
    # Bubbles and drops: each one is a short tone that rises.
    for _ in range(46):
        at = 0.05 + 1.25 * random.random() ** 1.7
        length = random.uniform(0.025, 0.08)
        pitch = random.uniform(220.0, 950.0) * (1.0 + random.uniform(0.3, 1.2) * clock(length) / length)
        put(out, sweep(pitch) * np.sin(np.pi * clock(length) / length) ** 1.5, at, 0.34 * (1.5 - at) * random.uniform(0.3, 1.0))
    return low(echo(out, random, 0.6, 0.15, 1400.0), 6000.0)


def _coo(random, seconds, pitch, volume):
    """The tone of a pigeon, but the pigeon is as tall as the church."""
    loud, tone = curve(seconds, *volume), curve(seconds, *pitch)
    t = clock(seconds)
    gurgle = 0.5 + 0.5 * np.sin(TAU * np.cumsum(17.0 + 3.0 * np.sin(TAU * 1.3 * t)) / RATE)
    throat = 0.45 + 0.55 * gurgle**1.5
    turns = phase(tone * (1.0 + 0.012 * gurgle))
    voice = sum(weight * np.sin(TAU * n * turns + n) for n, weight in ((0.5, 0.75), (1, 1.0), (1.5, 0.3), (2, 0.55), (3, 0.45), (4, 0.34), (5, 0.24), (6, 0.17), (7, 0.12), (8, 0.08)))
    breath = hiss(random, seconds, 160.0, 900.0) * 0.35
    return drive((voice * throat + breath * gurgle) * loud * 0.8, 1.8)


def pigeon_coo():
    """Coo, COOO, rroo. Windows rattle."""
    random = dice("pigeon_coo")
    out = np.zeros(count(3.0))
    put(out, _coo(random, 0.55, ((0.0, 92.0), (0.2, 112.0), (0.55, 98.0)), ((0.0, 0.0), (0.12, 0.7), (0.4, 0.6), (0.55, 0.0))), 0.0)
    put(out, _coo(random, 1.25, ((0.0, 104.0), (0.35, 148.0), (0.8, 132.0), (1.25, 96.0)), ((0.0, 0.0), (0.2, 1.0), (0.85, 0.95), (1.25, 0.0))), 0.6)
    put(out, _coo(random, 0.95, ((0.0, 100.0), (0.25, 108.0), (0.95, 68.0)), ((0.0, 0.0), (0.12, 0.8), (0.5, 0.65), (0.95, 0.0))), 1.95)
    return echo(out, random, 1.6, 0.4, 800.0)


def _engine(seconds, rate, random, uneven, decay):
    """Combustion pulses. The loop holds a whole number of them, each a little different."""
    turns = clock(seconds) * rate
    strength = 1.0 + uneven * random.uniform(-1.0, 1.0, round(seconds * rate))
    part = turns % 1.0
    return strength[np.minimum(turns.astype(int), len(strength) - 1)] * np.minimum(part / 0.04, 1.0) * np.exp(-part / decay)


def leaf_blower():
    """Two seconds of Saturday morning."""
    random = dice("leaf_blower")
    seconds = 2.0
    t = clock(seconds)
    # The hand on the trigger is never still. Whole cycles only, so that it loops.
    waver = 0.5 * np.sin(TAU * 0.5 * t) + 0.3 * np.sin(TAU * 1.5 * t + 1.0) + 0.2 * np.sin(TAU * 4.0 * t)
    turns = 112.0 * t + 0.55 * waver
    buzz = sum(np.sin(TAU * n * turns + 0.9 * n * n) / n**0.6 for n in range(1, 24))
    whine = np.sin(TAU * 9.0 * turns) + 0.7 * np.sin(TAU * 14.0 * turns)
    air = hiss(random, seconds, 500.0, 3200.0, loop=True)
    return low(0.3 * buzz + 0.35 * whine + 0.8 * air * (1.0 + 0.2 * waver), 3800.0, loop=True)


def bus_engine():
    """An old diesel that waits for you and does not like it."""
    random = dice("bus_engine")
    seconds = 2.0
    t = clock(seconds)
    knock = _engine(seconds, 27.0, random, 0.3, 0.22)
    body = low(knock, 150.0, loop=True) * 1.0 + band(knock, 150.0, 700.0, loop=True) * 3.0
    rattle = hiss(random, seconds, 700.0, 2600.0, loop=True) * _engine(seconds, 27.0, random, 0.6, 0.12)
    hum = 0.12 * np.sin(TAU * 54.0 * t) + 0.08 * np.sin(TAU * 81.0 * t)
    return drive(high(body, 35.0, loop=True) + 0.8 * rattle + hum, 1.3)


def bus_horn():
    """Two notes that were in tune in 1987."""
    seconds = 1.05
    t = clock(seconds)
    env = np.minimum(t / 0.025, 1.0) * np.clip((seconds - t) / 0.09, 0.0, 1.0)
    pressure = 1.0 - 0.05 * np.exp(-t / 0.04) - 0.04 * np.clip((t - 0.9) / 0.15, 0.0, 1.0)
    out = np.zeros(len(t))
    for pitch in (311.0, 392.6):
        turns = phase(pitch * pressure)
        out += sum(np.sin(TAU * n * turns + n * n) / n**0.55 for n in range(1, 13))
    return echo(low(drive(0.22 * out * env, 1.6), 3000.0), dice("bus_horn"), 0.8, 0.16, 1200.0)


def queue_gong():
    """Ding, dong: the next number, please. It is not yours."""
    random = dice("queue_gong")
    out = np.zeros(count(1.9))
    # Out of a loudspeaker that has hung on the wall since 1974.
    for at, note, volume in ((0.0, "A5", 1.0), (0.48, "F5", 1.0)):
        put(out, bell(note, 1.35, 0.42), at, volume)
        put(out, bell(note.replace("5", "4"), 1.35, 0.5), at, 0.35)
    buzz = 0.02 * sum(np.sin(TAU * 50.0 * n * clock(1.9)) / n for n in (2, 4, 6)) * np.clip((1.9 - clock(1.9)) / 0.2, 0.0, 1.0)
    put(out, hiss(random, 0.03, 500.0, 2500.0) * fall(0.03, 0.004), 0.0, 0.3)
    return echo(band(drive(0.8 * out + buzz, 1.4), 260.0, 4200.0), random, 0.9, 0.18, 1800.0)


GLASS = ((1.0, 1.0, 1.0), (2.32, 0.55, 0.6), (4.25, 0.3, 0.4), (6.6, 0.12, 0.25))


def bottles_clink(number):
    """Eight cents each. It adds up to a pension if you live long enough, which nobody wants."""
    random = dice(f"bottles_clink_{number}")
    seconds = 0.62
    out = np.zeros(count(seconds))
    base = (1480.0, 1720.0, 1330.0)[number - 1]
    for at, ratio, volume in ((0.0, 1.0, 1.0), (0.055, 1.19, 0.8), (0.13, 0.84, 0.7), (0.17, 1.42, 0.4), (0.27, 1.06, 0.35)):
        at += random.uniform(0.0, 0.015)
        put(out, struck(base * ratio, 0.35, random.uniform(0.05, 0.09), GLASS), at, volume)
        # The bottle itself is hollow.
        put(out, struck(base * ratio * 0.27, 0.12, 0.02), at, 0.4 * volume)
        put(out, hiss(random, 0.02, 2000.0, 6000.0) * fall(0.02, 0.002), at, 0.35 * volume)
    return low(out, 9000.0)
