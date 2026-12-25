"""Weapons, hits, and everything that breaks."""

import numpy as np

from instruments import struck
from kit import RATE, TAU, band, clock, count, dice, drive, echo, fall, hiss, low, noise, put, sweep

METAL = ((1.0, 1.0, 1.0), (1.58, 0.7, 0.8), (2.24, 0.5, 0.65), (2.92, 0.35, 0.5), (4.1, 0.2, 0.35))


def minigun_spin():
    """One second of the motor at full speed. Whole frequencies only, so that it loops."""
    t = clock(1.0)
    random = dice("minigun_spin")
    wobble = 0.12 * np.sin(TAU * 3.0 * t) + 0.05 * np.sin(TAU * 20.0 * t)
    whirr = sum(np.sin(TAU * 105.0 * n * t + n * wobble + n * n) / n**0.9 for n in range(1, 15))
    whine = np.sin(TAU * 840.0 * t + 5.0 * wobble) + 0.4 * np.sin(TAU * 1260.0 * t + 7.0 * wobble)
    # Six barrels pass by, and one of them is a little bent.
    barrels = 1.0 + 0.35 * np.sin(TAU * 20.0 * t) + 0.15 * np.sin(TAU * 40.0 * t + 1.0)
    air = hiss(random, 1.0, 300.0, 2200.0, loop=True)
    return low(whirr * barrels + 0.35 * whine + 1.1 * air * barrels, 2600.0, loop=True)


def minigun_shot(number):
    """Short, because twenty of them follow each other every second. The punch sits below 200 Hz
    and around 700 Hz; there is little above 4 kHz, where it would get tiring."""
    random = dice(f"minigun_shot_{number}")
    seconds = 0.19
    t = clock(seconds)
    tune = (1.0, 0.94, 1.05)[number - 1]
    thump = sweep(tune * (74.0 + 170.0 * np.exp(-t / 0.012))) * fall(seconds, 0.024)
    knock = hiss(random, seconds, 300.0, 1500.0) * fall(seconds, 0.016)
    crack = hiss(random, seconds, 1400.0, 4200.0) * fall(seconds, 0.006)
    street = hiss(random, seconds, 120.0, 700.0) * fall(seconds, 0.05)
    bolt = struck(1130.0 * tune, seconds, 0.012, METAL)
    body = drive(0.85 * thump + 2.3 * knock + 0.4 * street, 2.0)
    return low(body + 1.7 * crack + 0.1 * bolt, 6500.0)


def hit_metal(number):
    random = dice(f"hit_metal_{number}")
    seconds = 0.24
    pitch = (760.0, 930.0, 640.0)[number - 1]
    ring = struck(pitch, seconds, 0.045, METAL) + 0.5 * struck(pitch * 1.31, seconds, 0.03, METAL)
    click = hiss(random, seconds, 1200.0, 5000.0) * fall(seconds, 0.004)
    dent = sweep(150.0 + 120.0 * np.exp(-clock(seconds) / 0.01)) * fall(seconds, 0.025)
    return low(0.5 * ring + 1.1 * click + 0.8 * dent, 6000.0)


def wreck(number):
    """Crunch, parts on the pavement, and the last words of a rental scooter."""
    random = dice(f"wreck_{number}")
    seconds = 1.05
    out = np.zeros(count(seconds))
    crunch = hiss(random, 0.3, 180.0, 2600.0) * fall(0.3, 0.05) * (1.0 + 0.8 * np.sign(noise(random, 0.3)))
    put(out, drive(crunch, 2.0), 0.0, 0.9)
    put(out, sweep(55.0 + 90.0 * np.exp(-clock(0.25) / 0.03)) * fall(0.25, 0.07), 0.0, 1.1)
    for index in range(9):
        at = 0.04 + 0.75 * (index / 9.0) ** 1.4 + random.uniform(0.0, 0.05)
        part = struck(random.uniform(380.0, 1500.0), 0.2, random.uniform(0.02, 0.055), METAL)
        put(out, part, at, 0.34 * (1.0 - at) ** 1.3)
        put(out, hiss(random, 0.05, 900.0, 4500.0) * fall(0.05, 0.006), at, 0.4 * (1.0 - at))
    t = clock(0.5)
    first, last = ((1150.0, 260.0), (880.0, 150.0), (1320.0, 420.0))[number - 1]
    beep = sweep(last + (first - last) * np.exp(-t / 0.16)) * np.exp(-t / 0.2) * np.minimum(t / 0.01, 1.0) * np.minimum((0.5 - t) / 0.1, 1.0)
    put(out, low(np.tanh(4.0 * beep), 3000.0), 0.3, 0.11)
    return low(echo(out, random, 0.35, 0.12), 7000.0)


def explosion(number):
    random = dice(f"explosion_{number}")
    seconds = 2.4
    t = clock(seconds)
    deep = (1.0, 0.86)[number - 1]
    boom = sweep(deep * (31.0 + 85.0 * np.exp(-t / 0.09))) * fall(seconds, 0.42)
    # The fireball: the higher the band, the sooner it is gone.
    fire = np.zeros(len(t))
    for bottom, top, decay, volume in (
        (45.0, 140.0, 0.6, 1.1),
        (140.0, 420.0, 0.38, 1.5),
        (420.0, 1300.0, 0.22, 1.7),
        (1300.0, 4500.0, 0.09, 1.3),
    ):
        fire += volume * hiss(random, seconds, bottom, top) * fall(seconds, decay)
    out = drive(1.2 * boom + fire, 2.0)
    for _ in range(26):
        at = random.uniform(0.35, 1.7)
        pebble = hiss(random, 0.05, 500.0, 3500.0) * fall(0.05, random.uniform(0.003, 0.01))
        put(out, pebble, at, 0.16 * (1.9 - at) * random.uniform(0.3, 1.0))
    return echo(out, random, 1.1, 0.22, 900.0)


def dash():
    """The bicycle bell means: out of the way. The whoosh means: too late."""
    random = dice("dash")
    out = np.zeros(count(0.85))
    gong = ((1.0, 1.0, 1.0), (1.007, 0.8, 1.0), (2.41, 0.4, 0.5), (3.9, 0.15, 0.3))
    for start in (0.0, 0.17):
        for strike in range(4):
            put(out, struck(2150.0, 0.45, 0.09, gong), start + strike * 0.031, 0.13 + 0.03 * strike)
    t = clock(0.6)
    air = np.zeros(len(t))
    for index, center in enumerate((300.0, 520.0, 900.0, 1500.0)):
        # It passes by: the higher the band, the later and shorter its moment.
        moment = np.exp(-(((t - 0.2 - 0.05 * index) / (0.13 - 0.015 * index)) ** 2))
        air += hiss(random, 0.6, center * 0.75, center * 1.35) * moment * (1.0 - 0.15 * index)
    put(out, air, 0.0, 1.1)
    put(out, low(noise(random, 0.5), 220.0) * np.sin(np.pi * clock(0.5) / 0.5) ** 2, 0.03, 1.2)
    return out


def crate_open():
    random = dice("crate_open")
    out = np.zeros(count(0.95))
    # The lid creaks: a stick-slip rattle that speeds up.
    t = clock(0.42)
    rate = 38.0 + 150.0 * (t / 0.42) ** 1.6
    pulses = np.diff(np.floor(np.cumsum(rate) / RATE), prepend=0.0)
    creak = band(pulses, 420.0, 900.0) + 0.7 * band(pulses, 1150.0, 1900.0)
    put(out, creak * np.sin(np.pi * t / 0.42) ** 0.6 * 9.0, 0.0, 0.8)
    # Then the nails give up.
    for at, volume in ((0.4, 1.0), (0.445, 0.6), (0.52, 0.4)):
        put(out, hiss(random, 0.12, 350.0, 3200.0) * fall(0.12, 0.012), at, 1.3 * volume)
    put(out, sweep(95.0 + 80.0 * np.exp(-clock(0.25) / 0.02)) * fall(0.25, 0.055), 0.4, 1.0)
    put(out, struck(310.0, 0.3, 0.04, METAL), 0.56, 0.35)
    return echo(out, random, 0.3, 0.12)


def bomb_tick():
    """One second of a kitchen alarm clock: tick, tock."""
    out = np.zeros(count(1.0))
    random = dice("bomb_tick")
    for at, pitch, volume in ((0.02, 1900.0, 1.0), (0.52, 1420.0, 0.85)):
        put(out, struck(pitch, 0.12, 0.012, METAL), at, 0.6 * volume)
        put(out, struck(pitch * 0.31, 0.12, 0.02), at + 0.004, 0.7 * volume)
        put(out, hiss(random, 0.03, 1500.0, 5500.0) * fall(0.03, 0.003), at, 0.7 * volume)
        put(out, struck(pitch * 1.1, 0.08, 0.008, METAL), at + 0.045, 0.2 * volume)
    return out


def phone_throw():
    """A whole telephone flies past, with its cord behind it."""
    random = dice("phone_throw")
    seconds = 0.7
    t = clock(seconds)
    turns = 0.55 + 0.45 * np.sin(TAU * 9.0 * t)
    air = hiss(random, seconds, 350.0, 1500.0) * turns * np.sin(np.pi * np.minimum(t / 0.6, 1.0)) ** 1.5
    cord = sweep(210.0 + 90.0 * np.sin(TAU * 17.0 * t) * np.exp(-t / 0.2) + 120.0 * t) * fall(seconds, 0.16)
    clang = struck(1290.0, seconds, 0.12) + struck(1630.0, seconds, 0.1)
    return low(0.9 * air + 0.45 * drive(cord, 2.0) + 0.16 * clang, 7000.0)


# --- The other weapons ---


def shotgun_shot(number):
    """Both barrels at once, and then the shells fall on the pavement."""
    random = dice(f"shotgun_shot_{number}")
    seconds = 0.85
    t = clock(seconds)
    deep = (1.0, 0.92, 1.07)[number - 1]
    out = np.zeros(count(seconds))
    for late, volume in ((0.0, 1.0), (0.011, 0.75)):
        boom = sweep(deep * (48.0 + 150.0 * np.exp(-t / 0.018))) * fall(seconds, 0.085)
        blast = hiss(random, seconds, 220.0, 1500.0) * fall(seconds, 0.045)
        crack = hiss(random, seconds, 1400.0, 5200.0) * fall(seconds, 0.012)
        put(out, drive(1.2 * boom + 2.4 * blast + 1.5 * crack, 2.2), late, volume)
    put(out, hiss(random, 0.6, 120.0, 800.0) * fall(0.6, 0.14), 0.01, 0.6)
    for at, pitch in ((0.36, 2100.0), (0.44, 2350.0), (0.52, 1980.0)):
        put(out, struck(pitch * deep, 0.12, 0.02, METAL), at + random.uniform(0.0, 0.03), 0.07)
    return low(echo(out, random, 0.4, 0.14, 1500.0)[: count(seconds)], 7000.0)


def fireworks_launch(number):
    """Thump, hiss, and a whistle that promises trouble."""
    random = dice(f"fireworks_launch_{number}")
    seconds = 0.8
    t = clock(seconds)
    tune = (1.0, 1.12, 0.9)[number - 1]
    out = np.zeros(count(seconds))
    put(out, drive(sweep(70.0 + 160.0 * np.exp(-clock(0.25) / 0.015)) * fall(0.25, 0.05), 2.0), 0.0, 0.9)
    put(out, hiss(random, 0.15, 400.0, 3000.0) * fall(0.15, 0.015), 0.0, 1.2)
    rush = hiss(random, seconds, 900.0, 4200.0) * np.minimum(t / 0.05, 1.0) * np.exp(-t / 0.28)
    put(out, rush * (1.0 + 0.4 * np.sin(TAU * 38.0 * t)), 0.0, 0.55)
    share = t / seconds
    pitch = tune * (780.0 + 1500.0 * share**0.7) * (1.0 + 0.012 * np.sin(TAU * 23.0 * t))
    whistle = (sweep(pitch) + 0.25 * sweep(2.0 * pitch)) * np.sin(np.pi * np.minimum(share * 1.05, 1.0)) ** 1.3
    put(out, whistle, 0.0, 0.3)
    return low(out, 7000.0)


def bowling_shot(number):
    """The pressure cooker lets go: a deep thunk with a short hollow ring."""
    random = dice(f"bowling_shot_{number}")
    seconds = 0.7
    t = clock(seconds)
    tune = (1.0, 0.93, 1.06)[number - 1]
    thunk = sweep(tune * (52.0 + 130.0 * np.exp(-t / 0.025))) * fall(seconds, 0.12)
    # An open tube as long as the barrel of the cannon.
    tube = struck(172.0 * tune, seconds, 0.09, ((1.0, 1.0, 1.0), (2.02, 0.5, 0.7), (3.05, 0.3, 0.5), (4.1, 0.12, 0.4)))
    puff = hiss(random, seconds, 150.0, 1100.0) * fall(seconds, 0.05)
    steam = hiss(random, seconds, 1800.0, 5000.0) * np.minimum(t / 0.06, 1.0) * np.exp(-t / 0.13)
    clack = hiss(random, seconds, 700.0, 2600.0) * fall(seconds, 0.006)
    return low(drive(1.05 * thunk + 1.2 * tube + 1.1 * puff + 1.2 * clack, 1.7) + 0.13 * steam, 5500.0)


PIN = ((1.0, 1.0, 1.0), (1.63, 0.6, 0.7), (2.71, 0.35, 0.5), (4.2, 0.12, 0.3))


def bowling_strike(number):
    """The ball arrives, and the pins find out."""
    random = dice(f"bowling_strike_{number}")
    seconds = 0.88
    out = np.zeros(count(seconds))
    put(out, sweep(75.0 + 120.0 * np.exp(-clock(0.25) / 0.015)) * fall(0.25, 0.05), 0.0, 1.0)
    for index in range(17):
        at = 0.0 if index < 3 else 0.62 * random.random() ** 1.8
        volume = 0.75 * (1.0 - at) ** 2 * random.uniform(0.5, 1.0)
        pin = struck(random.uniform(620.0, 1150.0), 0.22, random.uniform(0.02, 0.045), PIN)
        put(out, pin, at + random.uniform(0.0, 0.012), volume)
        put(out, hiss(random, 0.04, 900.0, 4500.0) * fall(0.04, 0.004), at, 0.6 * volume)
    return low(echo(out, random, 0.35, 0.16)[: count(seconds)], 6500.0)


def washer_loop():
    """One second of eight horsepower against a garden wall."""
    random = dice("washer_loop")
    seconds = 1.0
    t = clock(seconds)
    pump = 1.0 + 0.16 * np.sin(TAU * 24.0 * t) + 0.08 * np.sin(TAU * 48.0 * t + 0.7)
    jet = hiss(random, seconds, 1100.0, 5200.0, loop=True) + 0.9 * hiss(random, seconds, 350.0, 1300.0, loop=True)
    motor = sum(np.sin(TAU * 96.0 * n * t + n * n) / n**1.1 for n in range(1, 10))
    return low(jet * pump + 0.28 * motor, 6000.0, loop=True)
