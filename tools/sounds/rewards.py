"""What it sounds like to get something. Heard thousands of times, so short, and in F like the music."""

import numpy as np

from instruments import bell, brass, cymbal, kick, reeds, shout, snare, struck, tuba, woodblock
from kit import clock, count, curve, dice, echo, fall, hiss, low, put, sweep


def point():
    """A coin. The game plays it higher and higher while the player collects."""
    out = np.zeros(count(0.16))
    put(out, bell("C6", 0.15, 0.035), 0.0, 1.0)
    put(out, bell("G6", 0.13, 0.03), 0.018, 0.5)
    put(out, struck(2600.0, 0.03, 0.004), 0.0, 0.25)
    return low(out, 9000.0)


def magnet():
    """Every coin in town gets up at the same time."""
    random = dice("magnet")
    out = np.zeros(count(1.2))
    t = clock(0.8)
    rise = 180.0 * 2.0 ** (2.6 * (t / 0.8) ** 1.6)
    put(out, sweep(rise) * curve(0.8, (0.0, 0.0), (0.1, 0.6), (0.7, 1.0), (0.8, 0.0)), 0.0, 0.5)
    put(out, sweep(rise * 1.5) * curve(0.8, (0.0, 0.0), (0.5, 0.5), (0.8, 0.0)), 0.0, 0.25)
    for index in range(16):
        note = ("F5", "A5", "C6", "F6")[index % 4]
        put(out, bell(note, 0.3, 0.06), 0.15 + index * 0.045, 0.12 + index * 0.03)
    return echo(out, random, 0.5, 0.12)


def level_up():
    """The slow motion begins: a drum, a breath, and everything goes up."""
    random = dice("level_up")
    out = np.zeros(count(1.7))
    put(out, kick(), 0.0, 1.2)
    put(out, cymbal(random, 1.4, 0.45), 0.0, 0.4)
    t = clock(0.5)
    put(out, hiss(random, 0.5, 500.0, 6500.0) * (t / 0.5) * fall(0.5, 0.5), 0.0, 0.3)
    for index, note in enumerate(("F4", "A4", "C5", "F5", "A5", "C6", "F6")):
        put(out, bell(note, 0.7, 0.2), 0.02 + index * 0.038, 0.6)
    for note in ("F4", "A4", "C5", "F5"):
        put(out, brass(note, 0.5, 0.8), 0.27, 0.36)
    put(out, tuba("F2", 0.5, 0.7), 0.27, 0.8)
    put(out, kick(), 0.27, 1.0)
    return echo(out, random, 0.8, 0.14)


def card_pick():
    """The card slams onto the desk, and it is stamped."""
    random = dice("card_pick")
    out = np.zeros(count(0.85))
    put(out, sweep(90.0 + 190.0 * np.exp(-clock(0.25) / 0.012)) * fall(0.25, 0.05), 0.0, 1.2)
    put(out, hiss(random, 0.12, 300.0, 5000.0) * fall(0.12, 0.012), 0.0, 0.9)
    for note, at in (("F5", 0.03), ("C6", 0.07), ("F6", 0.11)):
        put(out, bell(note, 0.6, 0.16), at, 0.7)
    for note in ("F4", "A4", "C5"):
        put(out, brass(note, 0.16, 0.85), 0.03, 0.34)
    return echo(out, random, 0.4, 0.1)


def evolve():
    """A super weapon. The band has waited forty years for this."""
    random = dice("evolve")
    out = np.zeros(count(3.0))
    t = clock(0.9)
    put(out, sweep(38.0 + 130.0 * np.exp(-t / 0.05)) * fall(0.9, 0.3), 0.0, 1.5)
    put(out, hiss(random, 0.8, 80.0, 2800.0) * fall(0.8, 0.16), 0.0, 0.9)
    put(out, cymbal(random, 2.2, 0.8), 0.0, 0.5)
    for index in range(7):
        put(out, snare(random), 0.12 + index * 0.055, 0.14 + index * 0.05)
    for at, length, notes in (
        (0.14, 0.13, ("F4", "A4", "C5")),
        (0.32, 0.13, ("A4", "C5", "F5")),
        (0.5, 1.4, ("C5", "F5", "A5", "C6")),
    ):
        for note in notes:
            put(out, brass(note, length, 0.95), at, 0.5)
    for at, note, length in ((0.14, "F2", 0.15), (0.32, "C2", 0.15), (0.5, "F1", 1.3), (0.5, "F2", 1.3)):
        put(out, tuba(note, length, 0.8), at, 0.9)
    put(out, kick(), 0.5, 1.4)
    for index, note in enumerate(("F5", "A5", "C6", "F6", "A6")):
        put(out, bell(note, 1.6, 0.5), 0.55 + index * 0.07, 0.4)
    put(out, shout(random), 0.62, 0.8)
    return echo(out, random, 1.1, 0.18)


def combo():
    """Two strokes on the bicycle bell. The game plays them higher for longer streaks."""
    out = np.zeros(count(0.7))
    put(out, woodblock(900.0), 0.0, 0.6)
    for at, note in ((0.0, "F5"), (0.075, "A5"), (0.15, "C6")):
        put(out, bell(note, 0.5, 0.12), at, 0.8)
    for note in ("F4", "C5"):
        put(out, reeds(note, 0.14), 0.15, 0.4)
    return low(out, 8000.0)
