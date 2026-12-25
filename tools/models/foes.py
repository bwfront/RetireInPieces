"""Enemies: garden equipment with opinions, and people who are not your grandson.

Each one is a single mesh whose limbs are moved by a shader (see puppet.py). Colors and silhouettes
must differ from the turquoise scooter. More of them are in rabble.py.
"""

import math

from objects import receiver
from puppet import BODY, HEAD, LEGS, WEAPON, WHEEL, Puppet


def eye(m, loc, size, side):
    """A bloodshot eye below an angry brow, on a head that faces -Y."""
    x, y, z = loc
    m.ball(size, loc, "white", (1, 0.6, 1))
    m.ball(size * 0.6, (x - side * size * 0.15, y - size * 0.36, z - size * 0.1), "red", (1, 0.6, 1))
    m.ball(size * 0.3, (x - side * size * 0.18, y - size * 0.66, z - size * 0.12), "rubber", (1, 0.6, 1), sub=1)
    m.box((size * 2.3, size * 0.9, size * 0.55), (x, y - size * 0.35, z + size * 0.85), "gunmetal", (0, side * -0.45, 0), size * 0.12)


def leaf_blower():
    """Seven o'clock on a Sunday morning, on legs."""
    m = Puppet("leaf_blower", 61)
    # Stubby legs in rubber boots.
    for side, step in ((-1, -0.1), (1, 0.12)):
        with m.limb(LEGS[side], (side * 0.2, 0.06, 0.55)):
            m.rod((side * 0.2, 0.06, 0.5), (side * 0.25, 0.04 + step, 0.16), 0.1, "gunmetal", 0.085, seg=8)
            m.box((0.24, 0.42, 0.12), (side * 0.26, step, 0.06), "rubber", bevel=0.04)
            m.ball(0.13, (side * 0.26, step - 0.08, 0.13), "rubber", (0.95, 1.3, 0.8), sub=2)
    # Motor housing with vents and a starter.
    m.box((0.72, 0.66, 0.66), (0, 0.02, 0.8), "blower", bevel=0.14, taper=0.9)
    m.box((0.76, 0.5, 0.14), (0, 0.02, 0.56), "gunmetal", bevel=0.04)
    for side in (-1, 1):
        m.rod((side * 0.32, 0.04, 0.82), (side * 0.4, 0.04, 0.82), 0.21, "gunmetal", seg=14, bevel=0.02)
        for i in range(5):
            angle = i * math.tau / 5
            m.box((0.02, 0.05, 0.15), (side * 0.405, 0.04 + 0.1 * math.sin(angle), 0.82 + 0.1 * math.cos(angle)), "metal", (-angle, 0, 0), 0.0)
        # Little fists on hose arms.
        m.cable([(side * 0.34, -0.1, 0.98), (side * 0.54, -0.14, 0.92), (side * 0.56, -0.34, 1.0)], 0.05, "rubber", seg=6)
        m.ball(0.1, (side * 0.56, -0.4, 1.02), "blower")
        eye(m, (side * 0.16, -0.27, 1.13), 0.13, side)
    # Fuel tank on its back like a rucksack, half full.
    m.box((0.6, 0.34, 0.56), (0, 0.5, 0.88), "white", bevel=0.09)
    m.box((0.62, 0.36, 0.2), (0, 0.5, 0.68), "curtain", bevel=0.05)
    m.rod((0.14, 0.5, 1.14), (0.14, 0.5, 1.24), 0.09, "red", seg=10, bevel=0.015)
    for side in (-1, 1):
        m.cable([(side * 0.24, 0.62, 1.16), (side * 0.28, 0.3, 1.24), (side * 0.3, 0.0, 1.14)], 0.035, "rubber", seg=5)
    # Carrying handle and exhaust.
    m.cable([(0, 0.24, 1.1), (0, 0.22, 1.32), (0, 0.02, 1.38), (0, -0.12, 1.32), (0, -0.14, 1.12)], 0.05, "rubber", seg=6)
    m.cable([(-0.2, 0.3, 1.05), (-0.24, 0.34, 1.32), (-0.3, 0.44, 1.38)], 0.05, "metal", seg=7)
    for x, y, z, size in ((-0.36, 0.52, 1.44, 0.1), (-0.44, 0.62, 1.52, 0.075)):
        m.ball(size, (x, y, z), "smoke_dark", sub=2, jitter=0.1)
    with m.limb(WEAPON, (0, -0.2, 0.84)):
        # The nozzle: a corrugated trunk that ends in a mouth.
        path = [(0, -0.26, 0.82), (0, -0.44, 0.78), (0, -0.6, 0.7), (0, -0.74, 0.62)]
        m.cable(path, 0.15, "gunmetal", seg=12)
        for (x, y, z), (_, y2, z2) in zip(path, path[1:]):
            for t in (0.25, 0.75):
                cy, cz = y + (y2 - y) * t, z + (z2 - z) * t
                m.rod((0, cy + 0.025, cz + 0.01), (0, cy - 0.025, cz - 0.01), 0.18, "rubber", seg=12, bevel=0.012)
        m.rod((0, -0.7, 0.64), (0, -1.02, 0.5), 0.17, "blower", 0.25, seg=14)
        m.rod((0, -1.0, 0.509), (0, -1.06, 0.482), 0.275, "gunmetal", 0.285, seg=14, bevel=0.015)
        m.rod((0, -1.05, 0.487), (0, -1.066, 0.48), 0.21, "rubber", seg=14)
    return m


def sneaker(m, x, y, turn=0.0, size=1.0):
    with m.at((x, y, 0), (0, 0, turn), size):
        m.box((0.16, 0.4, 0.05), (0, -0.05, 0.025), "red", bevel=0.012)
        m.box((0.15, 0.36, 0.1), (0, -0.04, 0.09), "white", bevel=0.03)
        m.ball(0.085, (0, -0.16, 0.1), "white", (0.9, 1.1, 0.75))
        m.box((0.13, 0.16, 0.12), (0, 0.06, 0.17), "white", bevel=0.03)
        m.box((0.156, 0.14, 0.035), (0, 0.0, 0.1), "hoodie", (0.5, 0, 0), 0.0)
        for i in range(3):
            m.box((0.1, 0.018, 0.015), (0, -0.05 - i * 0.045, 0.145 - i * 0.004), "red", bevel=0.0)


def fist(m, loc, size=1.0, ringed=False):
    with m.at(loc, scale=size):
        m.ball(0.075, (0, 0, 0), "skin", (1, 1, 0.95))
        m.box((0.13, 0.06, 0.1), (0, -0.045, 0.0), "skin", bevel=0.025)
        if ringed:
            for i in range(3):
                m.box((0.03, 0.03, 0.035), (-0.042 + i * 0.042, -0.08, 0.02), "gold", bevel=0.008)


def face(m):
    """A smug head of radius 0.2 at the origin."""
    m.ball(0.2, (0, 0, 0), "skin", (0.95, 1.0, 1.12), sub=3)
    m.box((0.2, 0.16, 0.12), (0, -0.09, -0.15), "skin", bevel=0.045)
    m.rod((0, -0.17, 0.04), (0.012, -0.265, -0.035), 0.022, "skin_red", 0.038, seg=6)
    for side in (-1, 1):
        m.ball(0.045, (side * 0.192, 0.01, -0.01), "skin_red", (0.5, 0.9, 1.3), sub=1)


def grin(m):
    outline = [(-0.075, -0.008), (0.035, -0.032), (0.1, 0.045), (0.085, 0.06), (0.03, 0.018), (-0.072, 0.012)]
    m.prism(outline, 0.02, (0, -0.172, -0.125), "rubber", (0.1, 0, 0))
    m.prism([(x * 0.86 + 0.002, z * 0.62) for x, z in outline], 0.02, (0, -0.177, -0.123), "white", (0.1, 0, 0))
    m.box((0.02, 0.022, 0.022), (0.03, -0.18, -0.128), "gold", (0, -0.5, 0), 0.0)


def headset(m, arc="gunmetal"):
    band = [(0.215 * math.cos(math.pi * i / 10), 0.02, 0.02 + 0.265 * math.sin(math.pi * i / 10)) for i in range(11)]
    m.cable(band, 0.022, arc, seg=6)
    for side in (-1, 1):
        m.rod((side * 0.18, 0.015, 0.0), (side * 0.25, 0.015, 0.0), 0.085, arc, seg=12, bevel=0.015)
        m.rod((side * 0.25, 0.015, 0.0), (side * 0.262, 0.015, 0.0), 0.05, "mail", seg=10)
    m.cable([(-0.23, 0.0, -0.03), (-0.23, -0.12, -0.13), (-0.12, -0.24, -0.16)], 0.012, arc, seg=5)
    m.ball(0.026, (-0.1, -0.25, -0.155), "gunmetal", (1.3, 1, 1), sub=2)


def scammer():
    """Hello Grandma, guess who this is."""
    m = Puppet("scammer", 62)
    # Contrapposto: one hip out, very sure of himself.
    for side, y, turn in ((-1, 0.06, -0.35), (1, -0.08, 0.25)):
        with m.limb(LEGS[side], (side * 0.1, 0.02, 0.8)):
            sneaker(m, side * 0.17, y, turn)
            m.rod((side * 0.16, y + 0.05, 0.18), (side * 0.14, y * 0.7, 0.46), 0.085, "denim", 0.095, seg=8)
            m.rod((side * 0.14, y * 0.7, 0.44), (side * 0.1, 0.02, 0.78), 0.1, "denim", 0.12, seg=8)
            m.rod((side * 0.16, y + 0.05, 0.17), (side * 0.16, y + 0.05, 0.22), 0.1, "denim", seg=8)
    m.ball(0.2, (0, 0.02, 0.8), "denim", (1.05, 0.85, 0.6))
    with m.at((0, 0.02, 0.8), (0.06, 0.04, 0)):
        m.box((0.46, 0.32, 0.56), (0, 0, 0.29), "hoodie", bevel=0.09, taper=1.08)
        m.box((0.45, 0.33, 0.1), (0, 0, 0.03), "hoodie_dark", bevel=0.03)
        m.box((0.3, 0.05, 0.17), (0, -0.16, 0.17), "hoodie_dark", bevel=0.02, taper=0.8)
        # The hood hangs down his back, big enough to read from above.
        m.ball(0.2, (0, 0.14, 0.58), "hoodie_dark", (1.25, 0.95, 0.72))
        m.ball(0.14, (0, 0.13, 0.66), "char", (1.25, 0.9, 0.5))
        m.rod((0, 0, 0.52), (0, -0.01, 0.68), 0.075, "skin", seg=8)
        for side in (-1, 1):
            m.cable([(side * 0.07, -0.13, 0.56), (side * 0.08, -0.185, 0.45), (side * 0.07, -0.19, 0.32)], 0.012, "white", seg=5)
        # Name tag: "your grandson".
        m.box((0.12, 0.02, 0.07), (0.12, -0.175, 0.42), "white", (0, 0.1, 0), 0.0)
    # Right hand up with the phone, left hand counting money.
    with m.limb(WEAPON, (-0.25, 0.0, 1.27)):
        m.ball(0.105, (-0.25, 0.0, 1.27), "hoodie")
        m.rod((-0.25, 0, 1.27), (-0.47, -0.04, 1.36), 0.09, "hoodie", 0.08)
        m.ball(0.082, (-0.47, -0.04, 1.36), "hoodie")
        m.rod((-0.47, -0.04, 1.36), (-0.47, -0.14, 1.64), 0.08, "hoodie", 0.07)
        m.rod((-0.47, -0.14, 1.62), (-0.47, -0.155, 1.67), 0.078, "hoodie_dark", seg=10)
        fist(m, (-0.47, -0.165, 1.73))
        with m.at((-0.47, -0.2, 1.74), (-0.5, 0.35, 0.25), 0.52):
            with m.at((0, 0, -0.18)):
                receiver(m, seg=10)
    m.ball(0.105, (0.25, 0.0, 1.27), "hoodie")
    m.rod((0.25, 0, 1.27), (0.42, -0.02, 1.03), 0.09, "hoodie", 0.08)
    m.ball(0.082, (0.42, -0.02, 1.03), "hoodie")
    m.rod((0.42, -0.02, 1.03), (0.27, -0.32, 1.08), 0.08, "hoodie", 0.07)
    m.rod((0.285, -0.29, 1.075), (0.262, -0.335, 1.082), 0.078, "hoodie_dark", seg=10)
    fist(m, (0.25, -0.37, 1.09))
    money(m, (0.24, -0.43, 1.15), 5)
    with m.limb(HEAD, (0, 0, 1.5)):
        with m.at((0.0, -0.05, 1.62), (0.05, -0.1, -0.1)):
            face(m)
            grin(m)
            for side in (-1, 1):
                m.ball(0.042, (side * 0.08, -0.172, 0.05), "white", sub=2)
                m.ball(0.021, (side * 0.08 + 0.012, -0.21, 0.046), "rubber", sub=1)
                # Heavy lids, one brow up.
                m.box((0.095, 0.05, 0.03), (side * 0.08, -0.19, 0.082 + (0.012 if side > 0 else 0)), "skin_red", bevel=0.008)
                m.box((0.11, 0.035, 0.028), (side * 0.082, -0.195, 0.125 + (0.045 if side > 0 else 0)), "hair_dark", (0, -0.2 if side > 0 else -0.12, 0), 0.008)
            # Slicked-back hair, shaved sides.
            m.ball(0.195, (0, 0.045, 0.09), "hair_dark", (0.92, 1.05, 0.92))
            for i in range(5):
                x = (i - 2) * 0.062
                m.rod((x, -0.13, 0.19 - abs(i - 2) * 0.012), (x * 0.7, 0.17, 0.2), 0.042, "hair_dark", 0.03, seg=6)
            headset(m)
    return m


def money(m, loc, count):
    """A fan of banknotes."""
    with m.at(loc, (-0.35, 0, 0)):
        for i in range(count):
            lean = (i - (count - 1) / 2) * 0.27
            with m.at((0, -0.006 * i, 0), (0, lean, 0)):
                m.box((0.1, 0.008, 0.24), (0, 0, 0.1), "cabbage", bevel=0.0)
                m.box((0.05, 0.012, 0.09), (0, 0, 0.13), "leaf", bevel=0.0)


def scammer_boss():
    """He has four hundred grandmothers."""
    m = Puppet("scammer_boss", 63)
    for side, y, turn in ((-1, 0.0, -0.4), (1, -0.02, 0.4)):
        with m.limb(LEGS[side], (side * 0.2, 0.05, 1.06)):
            sneaker(m, side * 0.36, y, turn, 1.6)
            m.rod((side * 0.34, y + 0.06, 0.28), (side * 0.3, y + 0.04, 0.62), 0.17, "hoodie_dark", 0.19, seg=10)
            m.rod((side * 0.3, y + 0.04, 0.6), (side * 0.2, 0.05, 1.06), 0.2, "hoodie_dark", 0.27, seg=10)
            m.rod((side * 0.34, y + 0.06, 0.26), (side * 0.34, y + 0.06, 0.33), 0.185, "white", seg=10)
            m.box((0.03, 0.09, 0.42), (side * 0.485, y + 0.05, 0.6), "white", (0, side * -0.12, 0), 0.0)
    m.ball(0.42, (0, 0.05, 1.08), "hoodie_dark", (1.1, 0.9, 0.62))
    # Tracksuit jacket, open, because it no longer closes.
    with m.at((0, 0.04, 1.1), (0.08, 0, 0)):
        m.ball(0.52, (0, -0.14, 0.3), "white", (1.0, 0.78, 0.9), sub=3)
        m.box((1.06, 0.6, 0.86), (0, 0.1, 0.44), "hoodie", bevel=0.16, taper=1.06)
        m.box((0.98, 0.56, 0.14), (0, 0.1, 0.04), "hoodie_dark", bevel=0.05)
        for side in (-1, 1):
            m.box((0.26, 0.18, 0.74), (side * 0.38, -0.25, 0.46), "hoodie", (0, 0, side * 0.45), 0.06)
            m.box((0.04, 0.05, 0.7), (side * 0.27, -0.345, 0.46), "gold", (0, side * 0.08, side * 0.4), 0.0)
        # Fur collar, visible from every camera.
        for i in range(13):
            angle = -0.35 + i * (math.pi + 0.7) / 12
            m.ball(0.135, (0.37 * math.cos(angle), 0.06 + 0.3 * math.sin(angle), 0.89), "cream", (1.1, 1.1, 1.05), sub=1, jitter=0.12)
        m.rod((0, 0, 0.8), (0, -0.03, 0.99), 0.17, "skin", seg=10)
        # Gold chain with a medallion: a receiver, naturally.
        chain = [(0.29 * math.cos(a), -0.2 - 0.4 * math.sin(a) ** 0.8, 0.86 - 0.4 * math.sin(a)) for a in (math.pi * i / 12 for i in range(13))]
        for point in chain:
            m.ball(0.054, point, "gold", sub=1)
        m.rod((0, -0.565, 0.4), (0, -0.62, 0.385), 0.15, "gold", seg=16, bevel=0.012)
        with m.at((0, -0.635, 0.36), (0.1, 0, 0), 0.24):
            receiver(m, seg=8, holes=False)
    # Both arms up: one line for Grandma, one for her bank.
    for side in (-1, 1):
        shoulder, elbow, hand = (side * 0.56, 0.1, 1.88), (side * 0.88, -0.04, 1.62), (side * 0.72, -0.36, 1.98)
        # One line after the other: the right arm throws.
        with m.limb(WEAPON if side < 0 else BODY, shoulder):
            m.ball(0.25, shoulder, "hoodie", (1, 1, 0.95))
            m.rod(shoulder, elbow, 0.21, "hoodie", 0.18, seg=10)
            m.ball(0.185, elbow, "hoodie")
            m.rod(elbow, hand, 0.18, "hoodie", 0.14, seg=10)
            m.rod([h + (e - h) * 0.12 for h, e in zip(hand, elbow)], [h - (e - h) * 0.03 for h, e in zip(hand, elbow)], 0.155, "white", seg=10)
            m.rod((side * 0.6, 0.1, 2.12), (side * 0.94, -0.02, 1.8), 0.035, "white", seg=5)
            fist(m, (side * 0.7, -0.41, 2.06), 1.75, ringed=True)
            with m.at((side * 0.7, -0.47, 2.09), (-0.45, side * 1.0, side * -0.35), 0.62):
                with m.at((0, 0, -0.18)):
                    receiver(m, "red" if side < 0 else "gold", "slipper" if side < 0 else "wood")
    with m.at((0, -0.12, 2.32), (0.06, 0, 0.05), 1.28):
        face(m)
        grin(m)
        m.ball(0.11, (0, -0.1, -0.2), "skin", (1.5, 0.95, 0.7))
        # Sunglasses, also at night.
        for side in (-1, 1):
            m.box((0.155, 0.04, 0.1), (side * 0.087, -0.195, 0.05), "rubber", (0, side * 0.1, side * 0.12), 0.02)
            m.box((0.05, 0.012, 0.02), (side * 0.087 - 0.03, -0.222, 0.072), "white", (0, -0.6, 0), 0.0)
            m.box((0.02, 0.2, 0.025), (side * 0.185, -0.09, 0.06), "gold", bevel=0.0)
        m.box((0.05, 0.03, 0.025), (0, -0.21, 0.07), "gold", bevel=0.0)
        m.box((0.3, 0.05, 0.03), (0, -0.19, 0.115), "gold", bevel=0.01)
        # Bald on top, ponytail at the back, a cigar for the horizon.
        m.ball(0.2, (0, 0.06, 0.0), "hair_dark", (1.02, 0.95, 0.85))
        m.ball(0.05, (0, 0.25, 0.08), "gold", sub=1)
        m.cable([(0, 0.24, 0.08), (0, 0.33, 0.04), (0, 0.36, -0.1), (0, 0.33, -0.22)], [0.055, 0.065, 0.055, 0.012], "hair_dark", seg=7)
        m.rod((0.06, -0.2, -0.1), (0.13, -0.33, -0.09), 0.022, "timber", seg=7)
        m.ball(0.024, (0.135, -0.34, -0.09), "headlight", sub=1)
    return m


def scooter():
    """A rental scooter that has had enough."""
    m = Puppet("scooter")
    for y in (-0.42, 0.55):
        with m.limb(WHEEL, (0, y, 0.13)):
            m.rod((-0.035, y, 0.13), (0.035, y, 0.13), 0.13, "rubber", seg=10, bevel=0.01)
            for turn in range(3):
                m.box((0.08, 0.05, 0.2), (0, y, 0.13), "white" if turn == 0 else "scooter", (turn * math.pi / 3, 0, 0), 0.0)
    m.box((0.26, 0.78, 0.1), (0, 0.1, 0.17), "scooter", bevel=0.02)
    m.box((0.2, 0.62, 0.02), (0, 0.12, 0.225), "rubber", bevel=0.0)
    m.box((0.14, 0.2, 0.05), (0, 0.6, 0.3), "scooter", (-0.35, 0, 0), 0.01)
    m.ball(0.04, (0, 0.71, 0.32), "headlight", sub=1)
    # Everything that steers.
    with m.limb(HEAD, (0, -0.36, 0.3)):
        m.rod((0, -0.42, 0.16), (0, -0.24, 1.08), 0.055, "scooter", seg=8)
        m.rod((-0.32, -0.24, 1.1), (0.32, -0.24, 1.1), 0.03, "gunmetal", seg=6)
        m.box((0.36, 0.13, 0.26), (0, -0.29, 0.97), "scooter", bevel=0.03)
        for side in (-1, 1):
            m.rod((side * 0.18, -0.24, 1.1), (side * 0.36, -0.24, 1.1), 0.045, "rubber", seg=6)
            m.ball(0.075, (side * 0.085, -0.36, 0.97), "headlight", sub=1)
            m.box((0.13, 0.05, 0.035), (side * 0.08, -0.38, 1.055), "gunmetal", (0, side * 0.45, 0), 0.008)
        # Teeth on the front mudguard.
        m.box((0.14, 0.24, 0.05), (0, -0.48, 0.3), "scooter", (0.35, 0, 0), 0.01)
        for i in range(4):
            x = -0.045 + i * 0.03
            m.rod((x, -0.59, 0.28), (x, -0.6, 0.2), 0.016, "white", 0.0, seg=4)
    return m


ALL = [scooter, leaf_blower, scammer, scammer_boss]
