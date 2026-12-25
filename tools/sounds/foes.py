"""Dogs, drones, loud music, and everything else the neighborhood sends."""

import numpy as np

from instruments import additive, hertz, kick, snare, speak, struck
from kit import TAU, band, clock, count, curve, dice, drive, echo, fall, hiss, low, noise, put, sweep

STEEL = ((1.0, 1.0, 1.0), (1.47, 0.8, 0.9), (2.09, 0.6, 0.7), (2.56, 0.5, 0.6), (3.77, 0.3, 0.4), (5.1, 0.15, 0.3))


def armor_clang(number):
    """The shot was good. The door is better."""
    random = dice(f"armor_clang_{number}")
    pitch = (520.0, 610.0, 455.0)[number - 1]
    seconds = 0.4
    out = 0.8 * struck(pitch, seconds, 0.09, STEEL) + 0.4 * struck(pitch * 2.7, seconds, 0.05, STEEL)
    out += 1.2 * hiss(random, seconds, 1500.0, 6000.0) * fall(seconds, 0.004)
    # The bullet leaves, a little insulted.
    t = clock(seconds)
    out += 0.3 * sweep(2600.0 - 3800.0 * t) * np.exp(-(((t - 0.09) / 0.06) ** 2))
    return low(out, 7500.0)


def dog_bark(number):
    random = dice(f"dog_bark_{number}")
    out = np.zeros(count(0.62))
    base = (330.0, 270.0)[number - 1]
    for at, loud in ((0.0, 0.8), (0.27, 1.0)):
        voice = speak(
            random, 0.24,
            ((0.0, base * 0.8), (0.04, base * 1.5), (0.24, base * 0.6)),
            ((0.0, "u"), (0.05, "a"), (0.16, "a"), (0.24, "o")),
            ((0.0, 0.0), (0.015, 1.0), (0.1, 0.8), (0.23, 0.0)),
            0.5, 1.6,
        )
        put(out, drive(voice * 2.6, 2.5), at, loud)
        put(out, hiss(random, 0.12, 300.0, 1800.0) * fall(0.12, 0.03), at, 0.5 * loud)
    return low(echo(out, random, 0.3, 0.1), 6000.0)


def dog_whimper():
    """He runs home. Nothing happened to him."""
    out = np.zeros(count(1.1))
    for at, top, seconds in ((0.0, 1150.0, 0.26), (0.3, 1250.0, 0.24), (0.58, 980.0, 0.42)):
        t = clock(seconds)
        pitch = top * (0.72 + 0.28 * np.sin(np.pi * (t / seconds) ** 0.7)) * (1.0 + 0.02 * np.sin(TAU * 26.0 * t))
        put(out, additive(pitch, [1.0, 0.35, 0.2, 0.08], np.sin(np.pi * t / seconds) ** 0.8, 0.1), at, 0.8)
    return echo(out, dice("dog_whimper"), 0.35, 0.12)


def tire_squeal():
    """Two and a half tons take aim."""
    random = dice("tire_squeal")
    seconds = 1.1
    t = clock(seconds)
    slip = 1.0 + 0.03 * np.sin(TAU * 33.0 * t) + 0.02 * np.sin(TAU * 71.0 * t)
    squeal = additive((820.0 + 260.0 * (t / seconds) ** 2) * slip, [1.0, 0.7, 0.5, 0.35, 0.2, 0.12], np.minimum(t / 0.1, 1.0), 0.05)
    engine = drive(additive(70.0 + 130.0 * (t / seconds) ** 1.5, [1.0, 0.9, 0.8, 0.6, 0.5, 0.4, 0.3, 0.2], np.minimum(t / 0.05, 1.0), 0.02), 2.0)
    out = 0.32 * squeal + 0.8 * engine + 0.25 * hiss(random, seconds, 900.0, 3500.0)
    return low(out * np.clip((seconds - t) / 0.15, 0.0, 1.0), 6000.0)


def car_crash():
    """The house was there first."""
    random = dice("car_crash")
    out = np.zeros(count(1.9))
    put(out, drive(1.6 * sweep(42.0 + 110.0 * np.exp(-clock(0.6) / 0.03)) * fall(0.6, 0.14), 2.0), 0.0, 1.1)
    put(out, drive(2.0 * hiss(random, 0.5, 200.0, 3200.0) * fall(0.5, 0.08), 2.0), 0.0, 0.9)
    for _ in range(26):
        at = 0.02 + 1.1 * random.random() ** 1.8
        put(out, struck(random.uniform(300.0, 3400.0), 0.25, random.uniform(0.02, 0.09), STEEL), at, 0.2 * (1.3 - at))
    # The hubcap needs a while.
    for index in range(9):
        put(out, struck(930.0, 0.2, 0.05, STEEL), 0.75 + 0.75 * (1.0 - 0.8**index), 0.22 * 0.85**index)
    return low(echo(out, random, 0.6, 0.14), 7000.0)


def parcel_land():
    random = dice("parcel_land")
    out = np.zeros(count(0.4))
    put(out, drive(sweep(75.0 + 90.0 * np.exp(-clock(0.3) / 0.02)) * fall(0.3, 0.06), 1.8), 0.0, 1.0)
    put(out, hiss(random, 0.25, 250.0, 1500.0) * fall(0.25, 0.03), 0.0, 0.8)
    put(out, hiss(random, 0.1, 500.0, 2500.0) * fall(0.1, 0.02), 0.11, 0.35)
    return out


def parcel_beep():
    """Three beeps, and then you should not be here anymore."""
    out = np.zeros(count(0.6))
    for index, at in enumerate((0.0, 0.2, 0.36)):
        t = clock(0.11)
        beep = np.tanh(3.0 * np.sin(TAU * (1500.0 + 180.0 * index) * t)) * np.minimum(t / 0.004, 1.0) * np.minimum((0.11 - t) / 0.02, 1.0)
        put(out, low(beep, 5000.0), at, 0.7)
    return out


def feathers(number):
    """A pigeon less."""
    random = dice(f"feathers_{number}")
    out = np.zeros(count(0.42))
    for index in range(5):
        put(out, hiss(random, 0.07, 350.0, 2400.0) * np.sin(np.pi * clock(0.07) / 0.07), index * 0.055, 1.0 - index * 0.17)
    t = clock(0.16)
    pitch = (560.0, 640.0)[number - 1]
    coo = additive(pitch * (1.0 + 0.5 * np.exp(-t / 0.04)), [1.0, 0.4, 0.2], np.sin(np.pi * t / 0.16), 0.05)
    put(out, coo * (0.6 + 0.4 * np.sin(TAU * 38.0 * t)), 0.0, 0.6)
    return low(out, 5000.0)


FAREWELLS = (("@", "u", 165.0), ("a", "o", 200.0), ("o", "@", 140.0), ("e", "a", 225.0))


def topple(number):
    """Somebody lies down on the pavement and thinks about it."""
    random = dice(f"topple_{number}")
    first, last, base = FAREWELLS[number - 1]
    out = np.zeros(count(0.85))
    voice = speak(
        random, 0.4,
        ((0.0, base), (0.05, base * 1.35), (0.4, base * 0.62)),
        ((0.0, first), (0.12, first), (0.38, last)),
        ((0.0, 0.0), (0.02, 1.0), (0.2, 0.7), (0.4, 0.0)),
        0.2, 0.7,
    )
    put(out, drive(voice * 1.6, 1.6), 0.0, 0.9)
    put(out, sweep(60.0 + 70.0 * np.exp(-clock(0.2) / 0.02)) * fall(0.2, 0.05), 0.36, 1.0)
    put(out, hiss(random, 0.15, 250.0, 1600.0) * fall(0.15, 0.025), 0.36, 0.6)
    return low(out, 5500.0)


def wave_horn():
    """The whole neighborhood has read the group chat."""
    random = dice("wave_horn")
    seconds = 2.3
    out = np.zeros(count(seconds))
    t = clock(1.7)
    rise = np.minimum(t / 0.25, 1.0) * np.clip((1.7 - t) / 0.5, 0.0, 1.0)
    for note, late in (("D3", 0.0), ("Ab3", 0.02), ("D4", 0.05)):
        pitch = hertz(note) * (0.94 + 0.06 * np.minimum(t / 0.35, 1.0))
        put(out, additive(pitch, [1.0 / n**0.8 for n in range(1, 15)], rise, 0.08), late, 0.3)
    crowd = np.zeros(count(2.0))
    for _ in range(9):
        base = random.uniform(120.0, 260.0)
        voice = speak(
            random, 1.2, ((0.0, base), (0.4, base * 1.3), (1.2, base * 0.8)), ((0.0, "o"), (0.5, "a"), (1.2, "o")),
            ((0.0, 0.0), (0.3, 1.0), (0.8, 0.8), (1.2, 0.0)), 0.3, 0.8,
        )
        put(crowd, voice, random.uniform(0.0, 0.5), 0.2)
    put(out, crowd, 0.15, 1.0)
    return low(echo(drive(out, 1.4), random, 0.9, 0.25, 1500.0), 4500.0)


def boombox_loop():
    """Two seconds of the only song he has. Heard through the loudspeaker, not through the wall."""
    random = dice("boombox_loop")
    seconds, beat = 2.0, 0.5
    out = np.zeros(count(seconds))
    for index in range(4):
        put(out, kick(0.3), index * beat, 1.0)
        put(out, hiss(random, 0.05, 4000.0, 9000.0) * fall(0.05, 0.012), index * beat + beat / 2, 0.35)
        if index % 2:
            put(out, snare(random, 0.18), index * beat, 0.55)
    for index, note in enumerate(("F1", "F1", "Ab1", "F1", "F1", "Db2", "C2", "Ab1")):
        t = clock(0.24)
        bass = additive(np.full(len(t), hertz(note) * 2.0), [1.0, 0.7, 0.5, 0.35, 0.2], np.minimum(t / 0.008, 1.0) * np.exp(-t / 0.13), 0.1)
        put(out, bass, index * beat / 2, 0.5)
    return low(drive(out, 2.2), 5200.0, loop=True)


def drone_loop():
    """One second of four rotors that do not agree."""
    t = clock(1.0)
    out = np.zeros(len(t))
    for index, base in enumerate((168.0, 173.0, 179.0, 186.0)):
        out += sum(np.sin(TAU * base * n * t + index + n * n) / n for n in range(1, 12))
    air = hiss(dice("drone_loop"), 1.0, 500.0, 2600.0, loop=True)
    return low(0.3 * out + 0.6 * air * (1.0 + 0.4 * np.sin(TAU * 11.0 * t)), 4200.0, loop=True)
