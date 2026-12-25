"""The second armory: household goods, gadgets, and what they do to people."""

import numpy as np

from combat import METAL
from instruments import struck
from kit import TAU, band, clock, count, dice, drive, echo, fall, hiss, low, noise, put, sweep

WOOD = ((1.0, 1.0, 1.0), (2.6, 0.5, 0.5), (4.9, 0.2, 0.3))
CLOCK = ((1.0, 1.0, 1.0), (2.76, 0.5, 0.6), (5.4, 0.25, 0.4))


def whoosh(random, seconds, bottom, top, middle=0.4, width=0.2):
    """Air that something heavy pushes aside."""
    share = clock(seconds) / seconds
    out = np.zeros(count(seconds))
    for index in range(3):
        center = bottom * (top / bottom) ** (index / 2.0)
        moment = np.exp(-(((share - middle - 0.05 * index) / width) ** 2))
        out += hiss(random, seconds, center * 0.7, center * 1.4) * moment
    return out


def thud(seconds, deep, punch, decay):
    return sweep(deep + punch * np.exp(-clock(seconds) / 0.015)) * fall(seconds, decay)


def stick_swing(number):
    """Oak through air. The neighborhood youth knows this sound."""
    random = dice(f"stick_swing_{number}")
    tune = (1.0, 1.14, 0.9)[number - 1]
    out = 1.6 * whoosh(random, 0.34, 420.0 * tune, 1900.0 * tune, 0.38, 0.17)
    return out + 0.8 * whoosh(random, 0.34, 130.0, 420.0, 0.4, 0.2)


def stick_hit(number):
    random = dice(f"stick_hit_{number}")
    seconds = 0.4
    tune = (1.0, 0.9, 1.1)[number - 1]
    out = np.zeros(count(seconds))
    put(out, drive(1.4 * thud(seconds, 62.0 * tune, 150.0, 0.06), 2.0), 0.0)
    put(out, struck(520.0 * tune, seconds, 0.035, WOOD), 0.0, 1.1)
    put(out, hiss(random, 0.1, 500.0, 3200.0) * fall(0.1, 0.012), 0.0, 1.3)
    return low(out, 5500.0)


def teeth_shot(number):
    """A pop, and a set of teeth that cannot wait."""
    random = dice(f"teeth_shot_{number}")
    seconds = 0.36
    tune = (1.0, 1.1, 0.92)[number - 1]
    out = np.zeros(count(seconds))
    t = clock(0.14)
    put(out, sweep(tune * (190.0 + 420.0 * np.exp(-t / 0.02))) * fall(0.14, 0.03), 0.0, 1.3)
    put(out, hiss(random, 0.08, 300.0, 2200.0) * fall(0.08, 0.012), 0.0, 1.2)
    for step in range(3):
        clack = struck(1500.0 * tune * (1.0 + 0.07 * step), 0.07, 0.008, WOOD)
        put(out, clack, 0.1 + 0.075 * step, 0.6 - 0.13 * step)
    return low(out, 6000.0)


def teeth_bite(number):
    random = dice(f"teeth_bite_{number}")
    out = np.zeros(count(0.2))
    tune = (1.0, 1.16, 0.88)[number - 1]
    for at, volume in ((0.0, 1.0), (0.045, 0.7)):
        put(out, struck(1250.0 * tune, 0.12, 0.012, WOOD), at, volume)
        put(out, hiss(random, 0.05, 700.0, 4200.0) * fall(0.05, 0.006), at, volume)
    put(out, thud(0.15, 110.0, 160.0, 0.03), 0.0, 0.8)
    return low(out, 6000.0)


def soup_shot(number):
    """A pot lid, a gulp, and lunch is on its way."""
    random = dice(f"soup_shot_{number}")
    seconds = 0.5
    t = clock(seconds)
    tune = (1.0, 0.9)[number - 1]
    gulp = sweep(tune * (95.0 + 210.0 * (t / 0.12) * np.exp(-t / 0.09))) * fall(seconds, 0.09)
    lid = struck(640.0 * tune, seconds, 0.09, METAL)
    wet = hiss(random, seconds, 250.0, 1300.0) * fall(seconds, 0.05) * (1.0 + 0.6 * np.sin(TAU * 31.0 * t))
    return low(drive(1.8 * gulp + 1.2 * wet, 1.8) + 0.25 * lid, 5000.0)


def soup_splat(number):
    random = dice(f"soup_splat_{number}")
    seconds = 0.75
    out = np.zeros(count(seconds))
    put(out, drive(hiss(random, 0.3, 160.0, 1600.0) * fall(0.3, 0.05), 2.0), 0.0, 1.2)
    put(out, thud(0.3, 70.0, 130.0, 0.05), 0.0, 1.1)
    for _ in range(12):
        t = clock(0.06)
        blob = sweep(random.uniform(250.0, 700.0) * (1.0 + 2.5 * t / 0.06)) * np.sin(np.pi * t / 0.06)
        put(out, blob, random.uniform(0.04, 0.5), random.uniform(0.1, 0.35))
    sizzle = hiss(random, seconds, 2500.0, 6500.0) * np.exp(-clock(seconds) / 0.25)
    return low(out + 0.3 * sizzle, 7000.0)


def slipper_throw(number):
    """Felt, spinning."""
    random = dice(f"slipper_throw_{number}")
    seconds = 0.55
    t = clock(seconds)
    flutter = 0.45 + 0.55 * np.abs(np.sin(TAU * (6.5 + number) * t))
    air = whoosh(random, seconds, 300.0, 1500.0, 0.4, 0.3) * flutter
    return 1.5 * air + 0.5 * thud(seconds, 90.0, 120.0, 0.03)


def slipper_slap(number):
    random = dice(f"slipper_slap_{number}")
    seconds = 0.26
    slap = hiss(random, seconds, 500.0, 3800.0) * fall(seconds, 0.016)
    felt = hiss(random, seconds, 150.0, 800.0) * fall(seconds, 0.04)
    return low(drive(2.0 * slap + 1.3 * felt + thud(seconds, 100.0, 170.0, 0.03), 1.6), 6000.0)


def slipper_catch():
    random = dice("slipper_catch")
    out = np.zeros(count(0.3))
    put(out, hiss(random, 0.12, 200.0, 1400.0) * fall(0.12, 0.02), 0.0, 1.2)
    put(out, struck(880.0, 0.26, 0.05), 0.02, 0.25)
    put(out, struck(1320.0, 0.24, 0.05), 0.06, 0.25)
    return out


def tablet_drop(number):
    """A tablet falls into the glass, and the glass is the street."""
    random = dice(f"tablet_drop_{number}")
    out = np.zeros(count(0.5))
    put(out, struck((1800.0, 2050.0)[number - 1], 0.12, 0.014, WOOD), 0.02, 0.7)
    put(out, thud(0.12, 150.0, 240.0, 0.02), 0.0, 0.8)
    fizz = hiss(random, 0.45, 3000.0, 8000.0) * np.sin(np.pi * clock(0.45) / 0.45)
    put(out, fizz, 0.04, 0.35)
    return out


def needle_shot(number):
    """The string sings, the wool does not."""
    random = dice(f"needle_shot_{number}")
    seconds = 0.4
    t = clock(seconds)
    tune = (1.0, 1.08, 0.93)[number - 1]
    string = drive(sweep(tune * (176.0 + 60.0 * np.exp(-t / 0.03))) * fall(seconds, 0.09), 3.0)
    snap = hiss(random, seconds, 900.0, 5000.0) * fall(seconds, 0.007)
    needle = struck(2900.0 * tune, seconds, 0.05, METAL)
    return low(0.9 * string + 1.8 * snap + 0.2 * needle + 0.8 * whoosh(random, seconds, 900.0, 2600.0, 0.2, 0.14), 7000.0)


def needle_pin():
    """Into wood, and it keeps humming."""
    random = dice("needle_pin")
    seconds = 0.6
    t = clock(seconds)
    hum = np.sin(TAU * 210.0 * t) * np.sin(TAU * 27.0 * t) * np.exp(-t / 0.14)
    knock = struck(430.0, seconds, 0.03, WOOD) + thud(seconds, 95.0, 130.0, 0.04)
    return low(1.2 * knock + 0.9 * hum + 1.2 * hiss(random, seconds, 800.0, 3500.0) * fall(seconds, 0.006), 5000.0)


def budgie_shot(number):
    """Three angry birds and one open door."""
    random = dice(f"budgie_shot_{number}")
    seconds = 0.5
    out = np.zeros(count(seconds))
    for bird in range(3):
        at = 0.05 * bird + random.uniform(0.0, 0.03)
        base = random.uniform(2300.0, 3300.0)
        for syllable in range(2):
            t = clock(0.075)
            share = t / 0.075
            tone = sweep(base * (1.0 + 0.35 * np.sin(np.pi * share * (1.0 + syllable))) + 260.0 * np.sin(TAU * 95.0 * t))
            put(out, tone * np.sin(np.pi * share) ** 0.7, at + 0.1 * syllable, 0.3)
    flaps = hiss(random, seconds, 300.0, 1600.0) * np.maximum(np.sin(TAU * 19.0 * clock(seconds)), 0.0) * np.exp(-clock(seconds) / 0.2)
    put(out, flaps, 0.0, 1.3)
    put(out, thud(0.15, 120.0, 160.0, 0.03), 0.0, 0.9)
    return low(out, 7000.0)


def remote_zap(number):
    """The picture tube of 1974 says goodbye."""
    random = dice(f"remote_zap_{number}")
    seconds = 0.38
    t = clock(seconds)
    tune = (1.0, 1.12, 0.9)[number - 1]
    fallen = sweep(tune * (240.0 + 2600.0 * np.exp(-t / 0.045))) * fall(seconds, 0.09)
    mains = np.sign(np.sin(TAU * 100.0 * t)) * fall(seconds, 0.1)
    crackle = hiss(random, seconds, 1500.0, 6500.0) * (random.random(len(t)) < 0.03) * np.exp(-t / 0.1)
    click = hiss(random, seconds, 800.0, 3000.0) * fall(seconds, 0.004)
    return low(0.9 * drive(fallen, 2.5) + 0.35 * low(mains, 1800.0) + 6.0 * crackle + click, 7000.0)


def flame_loop():
    """One second of pure oxygen, for medical use only."""
    random = dice("flame_loop")
    t = clock(1.0)
    roar = hiss(random, 1.0, 70.0, 420.0, loop=True) * (1.0 + 0.3 * np.sin(TAU * 7.0 * t) + 0.2 * np.sin(TAU * 11.0 * t + 1.0))
    rush = hiss(random, 1.0, 500.0, 2600.0, loop=True) * (1.0 + 0.25 * np.sin(TAU * 13.0 * t))
    return low(1.6 * roar + 0.8 * rush, 4200.0, loop=True)


def feedback_shot(number):
    """The hearing aid hears itself, and then everybody does."""
    random = dice(f"feedback_shot_{number}")
    seconds = 0.95
    t = clock(seconds)
    tune = (1.0, 0.89)[number - 1]
    howl = tune * 1180.0 * (1.0 + 0.012 * np.sin(TAU * 13.0 * t))
    scream = sum(sweep(howl * n) / n for n in (1, 2, 3)) * np.minimum(t / 0.015, 1.0) * np.exp(-t / 0.2)
    boom = thud(seconds, 46.0, 190.0, 0.16)
    air = hiss(random, seconds, 150.0, 1400.0) * fall(seconds, 0.09)
    return low(echo(drive(0.8 * scream + 1.9 * boom + 1.5 * air, 1.8), random, 0.5, 0.15)[: count(seconds)], 5200.0)


def charge_loop():
    """One second under current: motor, magnets, and a promise."""
    random = dice("charge_loop")
    t = clock(1.0)
    whine = sum(np.sin(TAU * 220.0 * n * t + 0.5 * n * np.sin(TAU * 8.0 * t)) / n for n in range(1, 8))
    pulse = 1.0 + 0.5 * np.sin(TAU * 16.0 * t)
    return low(whine * pulse + 0.6 * hiss(random, 1.0, 1200.0, 3500.0, loop=True) * pulse, 4000.0, loop=True)


def stairlift_shot(number):
    """From the ground floor to the horizon."""
    random = dice(f"stairlift_shot_{number}")
    seconds = 1.3
    t = clock(seconds)
    tune = (1.0, 0.92)[number - 1]
    crack = hiss(random, seconds, 700.0, 6000.0) * fall(seconds, 0.02)
    boom = sweep(tune * (38.0 + 260.0 * np.exp(-t / 0.03))) * fall(seconds, 0.22)
    rail = struck(410.0 * tune, seconds, 0.3, METAL) + struck(617.0 * tune, seconds, 0.24, METAL)
    gone = sweep(tune * (300.0 + 2400.0 * np.exp(-t / 0.12))) * np.exp(-t / 0.16)
    return low(echo(drive(2.0 * boom + 2.2 * crack + 0.9 * gone, 2.0) + 0.3 * rail, random, 0.9, 0.18), 6500.0)


# --- Gadgets ---


def gadget_throw():
    random = dice("gadget_throw")
    return 1.4 * whoosh(random, 0.42, 220.0, 1100.0, 0.4, 0.25) + 0.4 * thud(0.42, 100.0, 80.0, 0.03)


def gadget_ready():
    out = np.zeros(count(0.4))
    put(out, struck(1046.0, 0.36, 0.1, CLOCK), 0.0, 0.5)
    put(out, struck(1568.0, 0.3, 0.1, CLOCK), 0.08, 0.5)
    return out


def chairs_unfold():
    """Nine chairs, one claim."""
    random = dice("chairs_unfold")
    out = np.zeros(count(0.95))
    for index in range(9):
        at = 0.075 * index + random.uniform(0.0, 0.02)
        put(out, struck(random.uniform(480.0, 900.0), 0.16, 0.03, METAL), at, 0.45)
        put(out, hiss(random, 0.08, 400.0, 2600.0) * fall(0.08, 0.012), at, 1.0)
        put(out, thud(0.12, 120.0, 90.0, 0.025), at, 0.6)
    return low(out, 6000.0)


def cork_pop():
    """A cork, a gurgle, and glasses that meet."""
    random = dice("cork_pop")
    out = np.zeros(count(1.1))
    t = clock(0.1)
    put(out, sweep(260.0 + 900.0 * t / 0.1) * fall(0.1, 0.03), 0.0, 1.4)
    put(out, hiss(random, 0.06, 400.0, 3000.0) * fall(0.06, 0.008), 0.0, 1.0)
    for index in range(6):
        t = clock(0.09)
        blob = sweep((330.0 + 45.0 * index) * (1.0 + 0.8 * t / 0.09)) * np.sin(np.pi * t / 0.09)
        put(out, blob, 0.14 + 0.085 * index, 0.5)
    for at, pitch in ((0.66, 2093.0), (0.72, 2637.0), (0.76, 3136.0)):
        put(out, struck(pitch, 0.35, 0.12, CLOCK), at, 0.35)
    return out


def pill_alarm():
    """Beep, beep, beep: it is Tuesday, noon, blue."""
    random = dice("pill_alarm")
    out = np.zeros(count(1.5))
    for index in range(9):
        t = clock(0.075)
        beep = np.sign(np.sin(TAU * 2350.0 * t)) * np.minimum(t / 0.003, 1.0) * np.minimum((0.075 - t) / 0.01, 1.0)
        put(out, low(beep, 5000.0), 0.1 + 0.125 * index + 0.15 * (index // 3), 0.45)
    for _ in range(24):
        rattle = struck(random.uniform(1700.0, 3400.0), 0.05, 0.008, WOOD)
        put(out, rattle, random.uniform(0.0, 0.5), random.uniform(0.15, 0.4))
    return out


def cuckoo():
    """Every hour on the hour, and now."""
    random = dice("cuckoo")
    out = np.zeros(count(1.3))
    put(out, struck(330.0, 1.2, 0.35, CLOCK), 0.0, 0.8)
    for index in range(2):
        for at, pitch, seconds in ((0.1, 784.0, 0.16), (0.32, 622.0, 0.24)):
            t = clock(seconds)
            shape = np.minimum(t / 0.02, 1.0) * np.minimum((seconds - t) / 0.05, 1.0)
            flute = np.sin(TAU * pitch * t) + 0.18 * np.sin(TAU * 2.0 * pitch * t) + 0.25 * hiss(random, seconds, pitch, 2.0 * pitch)
            put(out, flute * shape, at + 0.56 * index, 0.8)
    return low(out, 6000.0)


def siren():
    """High, low, high, and through the middle."""
    random = dice("siren")
    seconds = 2.2
    t = clock(seconds)
    tone = np.where((t / 0.42) % 2.0 < 1.0, 585.0, 440.0) * (1.0 + 0.05 * (1.0 - t / seconds))
    horn = sum(np.sin(TAU * np.cumsum(tone) / 44100.0 * n) / n for n in range(1, 9))
    near = np.exp(-(((t - 1.15) / 0.7) ** 2))
    engine = drive(sum(np.sin(TAU * (62.0 + 10.0 * t) * n * t) / n for n in range(1, 7)), 1.5)
    tires = hiss(random, seconds, 200.0, 1200.0)
    return low((0.7 * horn + 0.9 * engine + 0.7 * tires) * (0.15 + near), 5000.0)


def bingo():
    """Someone at table four stands up."""
    out = np.zeros(count(1.4))
    for index, pitch in enumerate((784.0, 988.0, 1175.0, 1568.0, 1568.0, 1568.0)):
        put(out, struck(pitch, 0.7, 0.22, CLOCK), 0.075 * index, 0.55)
        put(out, struck(pitch * 0.5, 0.5, 0.12), 0.075 * index, 0.5)
    random = dice("bingo")
    for _ in range(18):
        put(out, struck(random.uniform(900.0, 1800.0), 0.06, 0.01, WOOD), random.uniform(0.0, 0.7), 0.25)
    return echo(out, random, 0.5, 0.15)


def refusal():
    """The heart stops, thinks about it, and goes on."""
    random = dice("refusal")
    out = np.zeros(count(1.4))
    t = clock(0.5)
    put(out, np.sin(TAU * 990.0 * t) * np.minimum(t / 0.01, 1.0) * np.minimum((0.5 - t) / 0.02, 1.0), 0.0, 0.5)
    put(out, drive(thud(0.5, 48.0, 220.0, 0.16) + hiss(random, 0.5, 300.0, 4000.0) * fall(0.5, 0.04), 2.0), 0.5, 1.6)
    for at in (0.82, 1.0, 1.18):
        t = clock(0.09)
        put(out, np.sin(TAU * 1320.0 * t) * np.sin(np.pi * t / 0.09), at, 0.6)
    return out


def bat_back():
    """Return to sender."""
    random = dice("bat_back")
    out = np.zeros(count(0.6))
    put(out, struck(700.0, 0.4, 0.05, WOOD), 0.0, 1.2)
    put(out, struck(1290.0, 0.5, 0.14, METAL), 0.0, 0.5)
    put(out, thud(0.2, 90.0, 200.0, 0.05), 0.0, 1.2)
    put(out, whoosh(random, 0.45, 500.0, 2200.0, 0.3, 0.2), 0.05, 0.9)
    return band(out, 40.0, 7000.0) + 0.02 * low(noise(random, 0.6), 400.0) * fall(0.6, 0.1)
