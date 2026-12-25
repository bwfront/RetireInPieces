"""Pensioners, and the people who call them."""

import numpy as np

from instruments import additive, hertz, speak, struck
from kit import TAU, band, clock, count, dice, drive, echo, fall, hiss, low, put, shape


def hurt(number):
    random = dice(f"hurt_{number}")
    if number == 1:  # "Ouh!"
        voice = speak(
            random, 0.46,
            ((0.0, 150.0), (0.06, 205.0), (0.46, 92.0)),
            ((0.0, "a"), (0.08, "o"), (0.4, "u")),
            ((0.0, 0.0), (0.025, 1.0), (0.18, 0.7), (0.44, 0.0)),
            0.16, 0.8,
        )
    elif number == 2:  # "Argh."
        voice = speak(
            random, 0.52,
            ((0.0, 118.0), (0.05, 165.0), (0.25, 128.0), (0.52, 78.0)),
            ((0.0, "@"), (0.07, "a"), (0.3, "a"), (0.5, "@")),
            ((0.0, 0.0), (0.02, 1.0), (0.25, 0.75), (0.5, 0.0)),
            0.24, 1.0,
        )
    else:  # "Uff!", with the air going out of him
        voice = speak(
            random, 0.5,
            ((0.0, 138.0), (0.04, 172.0), (0.3, 105.0)),
            ((0.0, "@"), (0.05, "u"), (0.5, "u")),
            ((0.0, 0.0), (0.02, 1.0), (0.15, 0.6), (0.22, 0.0)),
            0.12, 0.7,
        )
        puff = hiss(random, 0.24, 700.0, 2600.0) * np.sin(np.pi * clock(0.24) / 0.24) ** 0.7
        put(voice, puff, 0.17, 0.3)
    return low(echo(drive(voice * 1.6, 1.6), random, 0.2, 0.08), 5500.0)


def death():
    """Wah, wah, wah, waaah."""
    out = np.zeros(count(2.35))
    for index, (note, at, seconds) in enumerate(
        (("Bb3", 0.0, 0.27), ("A3", 0.33, 0.27), ("Ab3", 0.66, 0.27), ("G3", 0.99, 1.15))
    ):
        last = index == 3
        t = clock(seconds)
        env = np.minimum(t / 0.02, 1.0) * np.clip((seconds - t) / (0.5 if last else 0.06), 0.0, 1.0)
        shake = 1.0 + 0.022 * np.sin(TAU * 6.0 * t) * np.clip((t - 0.1) / 0.25, 0.0, 1.0) * last
        slide = 2.0 ** (-(3.5 * np.clip((t - 0.65) / 0.5, 0.0, 1.0) ** 2) / 12.0) if last else 1.0
        tone = additive(hertz(note) * shake * slide, [1.0 / n**0.75 for n in range(1, 17)], env, 0.05)
        # The plunger opens and closes the bell of the trombone.
        hand = np.sin(np.pi * np.minimum(t / 0.27, 1.0)) if not last else 0.55 + 0.45 * np.sin(TAU * 3.0 * t - 1.2)
        closed, opened = low(tone, 520.0), shape(low(tone, 2600.0), ("peak", 1150.0, 1.2, 7.0))
        put(out, closed * (1.0 - hand) + opened * hand, at)
    return echo(out, dice("death"), 0.6, 0.14)


def arrive():
    """Next, please."""
    out = np.zeros(count(1.5))
    bell = ((1.0, 1.0, 1.0), (1.004, 0.7, 0.9), (2.74, 0.42, 0.45), (5.3, 0.16, 0.2))
    put(out, struck(1975.0, 1.4, 0.36, bell), 0.012)
    put(out, struck(700.0, 0.06, 0.008), 0.0, 0.5)
    return echo(out, dice("arrive"), 0.7, 0.1)


SCAMS = (
    # Eager: "Hello Grandma, guess who this is!"
    (148.0, ("a", "o", "o", "a", "i", "u", "i", "i"), (1.0, 1.25, 0.95, 1.05, 1.3, 1.1, 1.2, 1.6), 0.15),
    # Official: "This is the police speaking."
    (104.0, ("i", "i", "@", "o", "i", "e", "i", "@"), (1.1, 1.0, 1.0, 1.25, 1.1, 1.0, 0.92, 0.8), 0.17),
    # Urgent: "Quick, quick, you need to transfer the money!"
    (172.0, ("i", "i", "u", "a", "e", "o", "a", "@", "i", "a"), (1.2, 1.25, 1.0, 1.3, 1.05, 1.2, 1.0, 1.1, 1.35, 0.9), 0.112),
)


def scammer_voice(number):
    """Nobody understands a word, but everybody knows what he wants."""
    random = dice(f"scammer_voice_{number}")
    base, vowels, melody, pace = SCAMS[number - 1]
    seconds = pace * len(vowels) + 0.12
    pitch, path, volume = [], [], [(0.0, 0.0)]
    hisses = np.zeros(count(seconds))
    for index, (vowel, height) in enumerate(zip(vowels, melody)):
        start = 0.03 + index * pace
        pitch += [(start, base * height * 0.96), (start + pace * 0.6, base * height)]
        path += [(start + pace * 0.15, vowel), (start + pace * 0.7, vowel)]
        volume += [(start + 0.03, random.uniform(0.75, 1.0)), (start + pace * 0.72, 0.8), (start + pace * 0.94, 0.08)]
        if index % 3 != 1:
            put(hisses, hiss(random, 0.04, 1700.0, 3300.0) * fall(0.04, 0.014), start - 0.012, 0.35)
    volume.append((seconds, 0.0))
    voice = speak(random, seconds, pitch, path, volume, 0.08, 0.25) + hisses
    # A bad line: narrow, distorted, and heard through somebody else's ear.
    line = shape(voice, ("high", 420.0, 0.9), ("peak", 1500.0, 1.0, 6.0))
    line = low(drive(line * 2.0, 3.0), 2700.0)
    crackle = np.where(random.random(len(line)) > 0.9985, random.uniform(-1.0, 1.0, len(line)), 0.0)
    return line + 0.5 * band(crackle, 500.0, 2700.0)


def phone_ring():
    """A telephone from the years when nobody wanted your credit card number."""
    out = np.zeros(count(1.75))
    gongs = (((1.0, 1.0, 1.0), (2.32, 0.5, 0.6), (4.25, 0.2, 0.35)), (1040.0, 1290.0))
    random = dice("phone_ring")
    for strike in range(26):
        at = 0.005 + strike * 0.0415 + random.uniform(-0.001, 0.001)
        put(out, struck(gongs[1][strike % 2], 0.7, 0.17, gongs[0]), max(at, 0.0), random.uniform(0.85, 1.0))
        put(out, hiss(random, 0.02, 1500.0, 4500.0) * fall(0.02, 0.002), max(at, 0.0), 0.5)
    return low(echo(out, random, 0.4, 0.1), 6500.0)
