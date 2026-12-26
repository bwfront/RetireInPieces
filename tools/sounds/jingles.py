"""Short tunes and the sounds of the menu. All of it is in F, like the music."""

import numpy as np

from instruments import bell, brass, clarinet, cymbal, kick, reeds, shout, snare, struck, tuba, woodblock
from kit import clock, count, curve, dice, echo, fall, hiss, low, put, sweep


def pickup():
    out = np.zeros(count(0.5))
    put(out, bell("C6", 0.4, 0.07), 0.0, 0.8)
    put(out, bell("F6", 0.42, 0.11), 0.065, 1.0)
    put(out, woodblock(700.0), 0.0, 0.5)
    return low(out, 7000.0)


def upgrade():
    """The state has approved your application."""
    out = np.zeros(count(1.35))
    for index, note in enumerate(("F5", "A5", "C6", "F6")):
        put(out, bell(note, 0.8, 0.22), index * 0.085, 0.75)
    for note in ("F4", "A4", "C5"):
        put(out, reeds(note, 0.42), 0.34, 0.42)
    put(out, tuba("F2", 0.3), 0.34, 0.6)
    put(out, bell("A6", 0.9, 0.2), 0.36, 0.3)
    return echo(out, dice("upgrade"), 0.6, 0.1)


def objective_done():
    out = np.zeros(count(1.75))
    for at, length, notes in (
        (0.0, 0.09, ("C4", "F4", "A4")),
        (0.14, 0.09, ("C4", "F4", "A4")),
        (0.28, 0.16, ("F4", "A4", "C5")),
        (0.5, 0.85, ("A4", "C5", "F5")),
    ):
        for note in notes:
            put(out, brass(note, length, 0.7), at, 0.5)
    put(out, tuba("F2", 0.75, 0.6), 0.5, 0.8)
    put(out, cymbal(dice("objective_done"), 1.0, 0.25), 0.5, 0.22)
    return echo(out, dice("objective_done room"), 0.8, 0.16)


def run_won():
    """You are alive. The pension fund is disappointed, the band is not."""
    random = dice("run_won")
    beat = 0.25
    out = np.zeros(count(17 * beat))
    tune = (("C5", 1), ("C5", 0.5), ("D5", 0.5), ("C5", 1), ("A4", 1), ("Bb4", 1), ("D5", 1), ("E5", 1), ("G5", 1), ("F5", 1), ("C5", 0.5), ("C5", 0.5), ("F5", 4))
    at = 0.0
    for note, length in tune:
        put(out, brass(note, length * beat * 0.82, 0.75), at * beat, 0.75)
        put(out, clarinet(note.replace("5", "6").replace("4", "5"), length * beat * 0.82, wild=0.5), at * beat, 0.3)
        at += length
    chords = ("F", "F", "Bb", "C", "F")
    voicing = {"F": ("F2", "C2", ("A3", "C4", "F4")), "Bb": ("Bb2", "F2", ("Bb3", "D4", "F4")), "C": ("C2", "G2", ("G3", "Bb3", "E4"))}
    for bar, chord in enumerate(chords[:4]):
        for half, root in enumerate(voicing[chord][:2]):
            start = bar * 2 + half
            put(out, tuba(root, beat * 0.45, 0.7), start * beat, 0.9)
            put(out, kick(), start * beat, 0.7)
            put(out, snare(random), (start + 0.5) * beat, 0.35)
            for note in voicing[chord][2]:
                put(out, reeds(note, beat * 0.3), (start + 0.5) * beat, 0.4)
    for note in ("F2", "C3"):
        put(out, tuba(note, 0.9, 0.6), 10 * beat, 0.7)
    for note in ("A3", "C4", "F4", "A4"):
        put(out, reeds(note, 0.95), 10 * beat, 0.4)
    put(out, kick(), 10 * beat, 0.8)
    put(out, cymbal(random, 1.6, 0.45), 10 * beat, 0.3)
    put(out, shout(random), 14 * beat, 1.1)
    return echo(out, random, 0.9, 0.16)


def run_lost():
    """A funeral march, until the accordion runs out of air."""
    random = dice("run_lost")
    out = np.zeros(count(4.6))
    for at, length, note, bass in (
        (0.0, 0.5, "F4", "F2"),
        (0.6, 0.32, "F4", None),
        (0.95, 0.15, "F4", None),
        (1.2, 0.5, "F4", "C2"),
        (1.8, 0.32, "Ab4", "F2"),
        (2.15, 0.15, "G4", None),
        (2.4, 0.32, "G4", "C2"),
        (2.75, 0.15, "F4", None),
        (3.0, 0.9, "F4", "F1"),
    ):
        put(out, low(brass(note, length, 0.25, 0.006), 1500.0), at, 0.8)
        if bass:
            put(out, tuba(bass, 0.4), at, 0.9)
            put(out, low(kick(), 200.0), at, 0.6)
    t = clock(1.5)
    pitch = curve(1.5, (0.0, 1.0), (0.45, 1.0), (1.5, 0.62))
    air = curve(1.5, (0.0, 0.0), (0.05, 1.0), (0.6, 0.8), (1.5, 0.0))
    for base in (174.6, 207.7, 261.6):
        sag = sweep(base * pitch) + 0.6 * sweep(2.01 * base * pitch) + 0.45 * sweep(3.0 * base * pitch) + 0.2 * sweep(5.0 * base * pitch)
        put(out, sag * air * (1.0 + 0.25 * np.sin(40.0 * t * pitch)), 3.0, 0.22)
    put(out, hiss(random, 0.9, 400.0, 1800.0) * np.sin(np.pi * clock(0.9) / 0.9) ** 2, 3.6, 0.12)
    return echo(out, random, 1.2, 0.2, 1500.0)


def ui_move():
    return low(woodblock(880.0, 0.09), 5000.0)


def ui_accept():
    """A rubber stamp. Everything here needs one."""
    random = dice("ui_accept")
    out = np.zeros(count(0.32))
    put(out, hiss(random, 0.05, 500.0, 3000.0) * fall(0.05, 0.004), 0.0, 0.5)
    put(out, struck(420.0, 0.1, 0.012), 0.0, 0.4)
    put(out, sweep(105.0 + 130.0 * np.exp(-clock(0.2) / 0.012)) * fall(0.2, 0.035), 0.065, 1.0)
    put(out, hiss(random, 0.1, 300.0, 2400.0) * fall(0.1, 0.009), 0.065, 0.9)
    return out


def ui_back():
    """The form goes back into the drawer."""
    random = dice("ui_back")
    out = np.zeros(count(0.24))
    put(out, hiss(random, 0.14, 900.0, 5200.0) * np.sin(np.pi * clock(0.14) / 0.14) ** 2, 0.0, 0.5)
    put(out, woodblock(520.0, 0.09), 0.1, 0.9)
    return low(out, 5000.0)


def ui_refuse():
    """The counter is closed."""
    out = np.zeros(count(0.34))
    for at in (0.0, 0.13):
        put(out, reeds("F2", 0.1), at, 0.8)
        put(out, reeds("Gb2", 0.1), at, 0.6)
    return low(out, 1800.0)


def travel():
    """The coach trip continues: the band plays the pensioners onto the bus."""
    random = dice("travel")
    beat = 0.21
    out = np.zeros(count(3.1))
    at = 0.0
    for note, length in (("C5", 1), ("F5", 1), ("A5", 1), ("G5", 0.5), ("A5", 0.5), ("Bb5", 1), ("G5", 1), ("E5", 1), ("F5", 2)):
        put(out, clarinet(note, length * beat * 0.8, 0.5, 0.4), at * beat, 0.8)
        put(out, reeds(note.replace("5", "4"), length * beat * 0.8), at * beat, 0.4)
        at += length
    chords = (("F2", ("A3", "C4", "F4")), ("C2", ("A3", "C4", "F4")), ("G2", ("Bb3", "D4", "G4")), ("C2", ("Bb3", "C4", "E4")))
    for bar, (root, notes) in enumerate(chords):
        put(out, tuba(root, beat * 0.6, 0.6), bar * 2 * beat, 0.9)
        put(out, kick(), bar * 2 * beat, 0.5)
        put(out, snare(random), (bar * 2 + 1) * beat, 0.25)
        for note in notes:
            put(out, reeds(note, beat * 0.3), (bar * 2 + 1) * beat, 0.35)
    put(out, tuba("F2", beat * 1.2, 0.6), 8 * beat, 0.9)
    for note in ("A3", "C4", "F4"):
        put(out, brass(note, beat * 1.3, 0.5), 8 * beat, 0.35)
    # The bicycle bell of the last one to get on.
    for strike in (0.0, 0.09):
        put(out, struck(2150.0, 0.5, 0.1, ((1.0, 1.0, 1.0), (1.007, 0.8, 1.0), (2.41, 0.4, 0.5))), 10.4 * beat + strike, 0.22)
    return echo(out, random, 0.7, 0.13)
