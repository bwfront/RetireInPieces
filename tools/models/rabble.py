"""More enemies: everybody a pensioner has ever complained about, and what they leave lying around.

Limbs are moved by a shader, see puppet.py. Seen from above, everyone needs one big shape and one
color that nobody else has.
"""

import math

from foes import fist, sneaker
from puppet import ARMS, HEAD, LEGS, ROTOR, SPEAKER, TAIL, WEAPON, WHEEL, WINGS, Puppet


def legs(m, color, shoes, hip=0.8, width=0.14, thick=0.1):
    """Two legs that walk. `shoes` is a color, or None for sneakers."""
    for side in (-1, 1):
        with m.limb(LEGS[side], (side * width, 0.0, hip)):
            m.rod((side * width * 1.1, 0.0, 0.12), (side * width, 0.0, hip), thick * 0.85, color, thick * 1.15, seg=8)
            if shoes:
                m.box((0.17, 0.36, 0.12), (side * width * 1.1, -0.07, 0.06), shoes, bevel=0.04)
            else:
                sneaker(m, side * width * 1.1, -0.02, 0.0)


def arm(m, side, points, sleeve, hand=True, thick=0.08):
    """An arm along shoulder, elbow, and hand."""
    shoulder, elbow, wrist = points
    m.ball(thick * 1.25, shoulder, sleeve)
    m.rod(shoulder, elbow, thick * 1.1, sleeve, thick, seg=8)
    m.ball(thick, elbow, sleeve)
    m.rod(elbow, wrist, thick, sleeve, thick * 0.85, seg=8)
    if hand:
        fist(m, wrist, 1.0)


def swinging_arm(m, side, sleeve, shoulder=(0.27, 0.0, 1.28), thick=0.08):
    x, y, z = shoulder
    with m.limb(ARMS[side], (side * x, y, z)):
        arm(m, side, ((side * x, y, z), (side * (x + 0.1), 0.04, z - 0.27), (side * (x + 0.06), -0.12, z - 0.48)), sleeve, thick=thick)


def head(m, z=1.6, size=1.0, hair="hair_dark", angry=True):
    """A plain, angry head. Hats and hair come on top."""
    with m.at((0, -0.02, z), scale=size):
        m.ball(0.2, (0, 0, 0), "skin", (0.95, 1.0, 1.08))
        m.ball(0.045, (0, -0.21, -0.02), "skin_red", sub=1)
        for side in (-1, 1):
            m.ball(0.045, (side * 0.08, -0.17, 0.045), "white", sub=1)
            m.ball(0.024, (side * 0.075, -0.21, 0.04), "rubber", sub=1)
            m.box((0.11, 0.04, 0.03), (side * 0.08, -0.195, 0.105), hair, (0, side * (-0.4 if angry else 0.25), 0), 0.0)
        m.box((0.11, 0.03, 0.025), (0, -0.185, -0.095), "rubber", bevel=0.0)


def city_pigeon():
    """Not the big one. Her friends."""
    m = Puppet("city_pigeon", 71)
    m.ball(0.2, (0, 0.02, 0.0), "feather", (0.8, 1.35, 0.8))
    m.ball(0.14, (0, -0.2, 0.03), "neck_purple", (0.9, 0.9, 1.0))
    m.box((0.16, 0.26, 0.03), (0, 0.36, 0.02), "feather_dark", (0.12, 0, 0), 0.0, taper=0.8)
    with m.limb(HEAD, (0, -0.24, 0.08)):
        m.rod((0, -0.22, 0.05), (0, -0.33, 0.17), 0.09, "neck_green", 0.07, seg=8)
        m.ball(0.105, (0, -0.36, 0.2), "feather_dark", sub=2)
        m.rod((0, -0.43, 0.19), (0, -0.55, 0.15), 0.035, "mail", 0.005, seg=5)
        for side in (-1, 1):
            m.ball(0.036, (side * 0.085, -0.4, 0.225), "eye", sub=1)
    for side in (-1, 1):
        with m.limb(WINGS[side], (side * 0.1, 0, 0.07)):
            # Wings are flat, wide, and have the two dark bars.
            for length, width, y, color in ((0.62, 0.3, -0.04, "feather_light"), (0.56, 0.12, 0.14, "feather_dark"), (0.42, 0.08, 0.23, "white")):
                m.box((length, width, 0.03), (side * (0.1 + length / 2), y, 0.08), color, (0, 0, side * 0.12), 0.0)
        m.rod((side * 0.05, 0.12, -0.12), (side * 0.05, 0.2, -0.2), 0.015, "claw", seg=4)
    return m


def mower():
    """Works all day, sleeps in a little house, and has seen you walk on the lawn."""
    m = Puppet("mower", 72)
    for x, y, size in ((-0.42, 0.34, 0.2), (0.42, 0.34, 0.2), (-0.3, -0.42, 0.11), (0.3, -0.42, 0.11)):
        with m.limb(WHEEL, (x, y, size)):
            m.rod((x - 0.07, y, size), (x + 0.07, y, size), size, "rubber", seg=12, bevel=0.02)
            for turn in range(2):
                m.box((0.16, size * 1.5, 0.05), (x, y, size), "mail", (turn * math.pi / 2, 0, 0), 0.0)
    m.box((0.78, 1.05, 0.2), (0, 0.04, 0.24), "gunmetal", bevel=0.08)
    m.box((0.72, 0.9, 0.24), (0, 0.1, 0.42), "red", bevel=0.1, taper=0.72)
    m.box((0.2, 0.62, 0.03), (0, 0.14, 0.55), "white", bevel=0.0)
    m.rod((0.17, 0.36, 0.5), (0.17, 0.36, 0.6), 0.07, "headlight", seg=8)
    # The steel hood: everything from the front bounces off.
    for i in range(5):
        angle = (i - 2) * 0.42
        m.box((0.3, 0.09, 0.42), (0.56 * math.sin(angle), 0.02 - 0.62 * math.cos(angle), 0.34), "metal", (-0.3, 0, angle), 0.02)
    for side in (-1, 1):
        m.ball(0.075, (side * 0.16, -0.64, 0.5), "eye", (1.2, 0.6, 0.8), sub=1)
    # The blade looks out, because the safety cover is optional.
    with m.limb(ROTOR, (0, -0.62, 0.09)):
        for turn in range(3):
            m.box((0.88, 0.1, 0.025), (0, -0.62, 0.09), "metal" if turn else "white", (0, 0, turn * math.pi / 3), 0.0)
    return m


def dog():
    """He has never done that before."""
    m = Puppet("dog", 73)
    m.ball(0.25, (0, -0.2, 0.56), "cardigan", (0.85, 1.1, 0.95))
    m.rod((0, -0.2, 0.57), (0, 0.42, 0.55), 0.22, "cardigan", 0.17, seg=10)
    m.box((0.34, 0.62, 0.14), (0, 0.12, 0.7), "hair_dark", bevel=0.06)
    m.ball(0.17, (0, 0.42, 0.55), "cardigan")
    for side, y, limb in ((-1, -0.28, 0), (1, 0.42, 0), (1, -0.28, 1), (-1, 0.42, 1)):
        with m.limb(LEGS[-1 if limb else 1], (side * 0.13, y, 0.5)):
            m.rod((side * 0.14, y, 0.52), (side * 0.15, y - 0.03, 0.05), 0.085, "cardigan", 0.05, seg=7)
            m.ball(0.075, (side * 0.15, y - 0.06, 0.05), "hair_dark", (1, 1.4, 0.7), sub=1)
    with m.limb(TAIL, (0, 0.55, 0.62)):
        m.cable([(0, 0.52, 0.6), (0, 0.72, 0.72), (0, 0.84, 0.9)], [0.07, 0.06, 0.02], "hair_dark", seg=6)
    m.rod((0, -0.34, 0.74), (0, -0.4, 0.66), 0.19, "red", seg=12)
    m.ball(0.05, (0, -0.52, 0.58), "gold", sub=1)
    with m.limb(HEAD, (0, -0.36, 0.72)):
        m.ball(0.2, (0, -0.48, 0.86), "cardigan", (0.95, 1.0, 0.92))
        m.box((0.18, 0.3, 0.13), (0, -0.7, 0.82), "hair_dark", bevel=0.04, taper=0.85)
        m.box((0.15, 0.24, 0.05), (0, -0.67, 0.7), "claw", (0.3, 0, 0), 0.02)
        m.ball(0.05, (0, -0.86, 0.87), "rubber", sub=1)
        for side in (-1, 1):
            m.rod((side * 0.13, -0.42, 0.98), (side * 0.18, -0.38, 1.2), 0.08, "hair_dark", 0.0, seg=5)
            m.ball(0.038, (side * 0.09, -0.63, 0.94), "eye", sub=1)
            for y in (-0.76, -0.83):
                m.rod((side * 0.06, y, 0.78), (side * 0.06, y, 0.7), 0.018, "white", 0.0, seg=4)
    # The leash. Nobody holds it.
    m.cable([(0, -0.3, 0.86), (0.16, 0.1, 0.8), (0.26, 0.5, 0.4), (0.24, 0.9, 0.05), (0.3, 1.15, 0.03)], 0.022, "red", seg=5)
    return m


def skater():
    """The pavement belongs to everyone. Mostly to him."""
    m = Puppet("skater", 74)
    m.box((0.3, 0.86, 0.045), (0, 0, 0.17), "gum", bevel=0.02)
    for y, tilt in ((-0.48, -0.4), (0.48, 0.4)):
        m.box((0.29, 0.22, 0.045), (0, y, 0.205), "gum", (tilt, 0, 0), 0.02)
        for side in (-1, 1):
            with m.limb(WHEEL, (side * 0.12, y * 0.66, 0.075)):
                m.rod((side * 0.12 - 0.04, y * 0.66, 0.075), (side * 0.12 + 0.04, y * 0.66, 0.075), 0.075, "mail", seg=8)
    m.box((0.27, 0.8, 0.012), (0, 0, 0.197), "rubber", bevel=0.0)
    # He stands sideways, in a crouch. That is why he does not see you.
    with m.at((0, 0, 0.2), (0, 0, 1.15)):
        for side, x in ((-1, -0.22), (1, 0.22)):
            m.box((0.15, 0.32, 0.12), (x * 1.15, -0.04, 0.06), "white", bevel=0.04)
            m.rod((x * 1.15, 0, 0.1), (x * 1.25, -0.12, 0.38), 0.09, "trousers", 0.11, seg=8)
            m.rod((x * 1.25, -0.12, 0.38), (x * 0.45, 0.08, 0.62), 0.11, "trousers", 0.13, seg=8)
        with m.at((0, 0.05, 0.62), (0.32, 0, 0)):
            m.box((0.42, 0.3, 0.5), (0, 0, 0.24), "pill_blue", bevel=0.09, taper=1.08)
            m.ball(0.17, (0, 0.13, 0.5), "bus_blue", (1.2, 0.9, 0.7))
            m.box((0.2, 0.02, 0.2), (0, 0.155, 0.24), "white", bevel=0.0)
            for side in (-1, 1):
                with m.limb(ARMS[side], (side * 0.24, 0, 0.42)):
                    arm(m, side, ((side * 0.24, 0, 0.42), (side * 0.5, 0.02, 0.4), (side * 0.72, -0.06, 0.52)), "pill_blue")
        with m.limb(HEAD, (0, -0.1, 1.1)):
            with m.at((0, -0.12, 1.24), (0, 0, -0.5)):
                head(m, 0.0, 0.95)
                m.ball(0.2, (0, 0.02, 0.06), "red", (1.0, 1.05, 0.9))
                m.box((0.24, 0.2, 0.03), (0, 0.24, 0.05), "red", (-0.2, 0, 0), 0.01)
    return m


def box_tape(m, size, color="cream"):
    """A carton with tape and a label, standing on its origin."""
    w, d, h = size
    m.box(size, (0, 0, h / 2), "plank", bevel=0.015)
    m.box((w * 0.2, d * 1.01, h * 1.015), (0, 0, h / 2), color, bevel=0.0)
    m.box((w * 0.3, d * 0.36, 0.012), (w * 0.28, -d * 0.18, h * 1.006), "white", bevel=0.0)


def courier():
    """He rang once. Quietly. From the car."""
    m = Puppet("courier", 75)
    legs(m, "trousers", "rubber")
    m.ball(0.19, (0, 0.0, 0.8), "trousers", (1.05, 0.85, 0.6))
    m.box((0.46, 0.32, 0.56), (0, 0, 1.08), "mail", bevel=0.09, taper=1.08)
    m.box((0.47, 0.33, 0.09), (0, 0, 1.0), "red", bevel=0.02)
    m.box((0.26, 0.03, 0.12), (0, 0.17, 1.2), "red", bevel=0.0)
    m.rod((0, 0, 1.3), (0, -0.01, 1.46), 0.075, "skin", seg=8)
    with m.limb(WEAPON, (0, 0, 1.26)):
        for side in (-1, 1):
            arm(m, side, ((side * 0.27, 0, 1.28), (side * 0.37, -0.18, 1.08), (side * 0.27, -0.42, 1.08)), "mail")
        with m.at((0, -0.5, 1.0), (0, 0, 0.08)):
            box_tape(m, (0.52, 0.4, 0.36))
            with m.at((0.03, 0.02, 0.36), (0, 0, -0.2)):
                box_tape(m, (0.34, 0.28, 0.2), "red")
    with m.limb(HEAD, (0, 0, 1.46)):
        head(m, 1.6)
        m.ball(0.205, (0, 0.01, 1.67), "mail", (1.0, 1.05, 0.75))
        m.box((0.28, 0.24, 0.03), (0, -0.24, 1.68), "red", (0.12, 0, 0), 0.01)
    return m


def drone():
    """Delivers within thirty minutes, or through the roof."""
    m = Puppet("drone", 76)
    m.ball(0.3, (0, 0, 0), "white", (1.0, 1.15, 0.55))
    m.box((0.36, 0.5, 0.08), (0, 0.02, 0.14), "bus_blue", bevel=0.04)
    m.ball(0.12, (0, -0.28, -0.03), "eye", (1.3, 0.7, 0.9))
    m.box((0.34, 0.1, 0.05), (0, -0.3, 0.1), "gunmetal", (0.3, 0, 0), 0.01)
    for x in (-1, 1):
        for y in (-1, 1):
            hub = (x * 0.5, y * 0.5, 0.12)
            m.rod((x * 0.18, y * 0.18, 0.04), hub, 0.045, "gunmetal", seg=6)
            m.rod((hub[0], hub[1], 0.04), (hub[0], hub[1], 0.2), 0.06, "gunmetal", seg=8)
            m.ball(0.045, (hub[0], hub[1], 0.0), "headlight" if y < 0 else "cross", sub=1)
            with m.limb(ROTOR, (hub[0], hub[1], 0.2)):
                m.box((0.66, 0.07, 0.015), (hub[0], hub[1], 0.21), "rubber", (0, 0, 0.4), 0.0)
                m.box((0.66, 0.07, 0.015), (hub[0], hub[1], 0.21), "metal", (0, 0, 0.4 + math.pi / 2), 0.0)
    # The cargo hangs below and swings.
    with m.limb(WEAPON, (0, 0, -0.1)):
        for side in (-1, 1):
            m.rod((side * 0.12, 0, -0.1), (side * 0.2, 0, -0.34), 0.012, "rubber", seg=4)
        with m.at((0, 0, -0.62)):
            box_tape(m, (0.56, 0.4, 0.28), "bus_blue")
    return m


def boombox():
    """Everybody likes his music. He is sure of it."""
    m = Puppet("boombox", 77)
    legs(m, "rubber", None, thick=0.12)
    m.ball(0.2, (0, 0, 0.8), "rubber", (1.05, 0.85, 0.6))
    m.box((0.5, 0.34, 0.58), (0, 0, 1.08), "cardigan_oma", bevel=0.1, taper=1.05)
    m.box((0.51, 0.35, 0.05), (0, 0, 1.14), "cross", bevel=0.0)
    m.ball(0.19, (0, 0.13, 1.36), "cardigan_oma", (1.25, 0.95, 0.72))
    m.rod((0, 0, 1.3), (0, -0.01, 1.46), 0.075, "skin", seg=8)
    swinging_arm(m, 1, "cardigan_oma")
    # The loudspeaker on his shoulder is larger than he is.
    arm(m, -1, ((-0.28, 0, 1.28), (-0.52, -0.12, 1.2), (-0.5, -0.3, 1.5)), "cardigan_oma")
    with m.at((-0.12, 0.26, 2.1), (0.18, 0.0, 0.0)):
        m.box((1.3, 0.46, 0.6), (0, 0, 0), "gunmetal", bevel=0.05)
        m.box((1.34, 0.34, 0.08), (0, 0, 0.3), "neon", bevel=0.02)
        m.cable([(-0.5, 0, 0.32), (-0.48, 0, 0.46), (0.48, 0, 0.46), (0.5, 0, 0.32)], 0.035, "metal", seg=6)
        for side in (-1, 1):
            with m.limb(SPEAKER, (side * 0.38, -0.24, 0)):
                m.rod((side * 0.38, -0.2, 0), (side * 0.38, -0.27, 0), 0.25, "metal", seg=16)
                m.rod((side * 0.38, -0.25, 0), (side * 0.38, -0.285, 0), 0.21, "hoodie", seg=16)
                m.ball(0.09, (side * 0.38, -0.28, 0), "neon", (1, 0.6, 1), sub=1)
                m.rod((side * 0.38, 0.2, 0), (side * 0.38, 0.26, 0), 0.2, "hoodie", seg=14)
    with m.limb(HEAD, (0, 0, 1.46)):
        head(m, 1.6, angry=False)
        m.ball(0.2, (0, 0.03, 1.66), "cross", (1.02, 1.05, 0.8))
        m.box((0.32, 0.05, 0.08), (0, -0.2, 1.65), "rubber", bevel=0.02)
    return m


def salesman():
    """He asks whether he may come in. He brings the door himself."""
    m = Puppet("salesman", 78)
    legs(m, "skirt", "timber")
    m.ball(0.2, (0, 0.05, 0.8), "skirt", (1.05, 0.85, 0.6))
    m.box((0.5, 0.32, 0.6), (0, 0.05, 1.08), "skirt", bevel=0.08, taper=1.1)
    m.box((0.18, 0.03, 0.44), (0, -0.12, 1.12), "white", bevel=0.0)
    m.box((0.07, 0.03, 0.4), (0, -0.14, 1.1), "red", bevel=0.0)
    m.rod((0, 0.03, 1.32), (0, 0.03, 1.48), 0.075, "skin", seg=8)
    # The sample case with everything nobody needs.
    with m.limb(ARMS[1], (0.29, 0.06, 1.3)):
        arm(m, 1, ((0.29, 0.06, 1.3), (0.38, 0.12, 1.02), (0.38, 0.1, 0.8)), "skirt")
        m.box((0.16, 0.6, 0.4), (0.4, 0.1, 0.5), "wood", bevel=0.03)
        m.box((0.17, 0.08, 0.41), (0.4, -0.08, 0.5), "gold", bevel=0.0)
        m.box((0.17, 0.08, 0.41), (0.4, 0.28, 0.5), "gold", bevel=0.0)
    arm(m, -1, ((-0.29, 0.06, 1.3), (-0.4, -0.16, 1.14), (-0.2, -0.4, 1.12)), "skirt")
    with m.limb(HEAD, (0, 0.03, 1.48)):
        head(m, 1.63, angry=False)
        m.ball(0.19, (0, 0.06, 1.7), "hair", (1.0, 1.0, 0.7))
        m.rod((0, 0.01, 1.74), (0, 0.01, 1.77), 0.31, "skirt", seg=16)
        m.rod((0, 0.01, 1.77), (0, 0.01, 1.95), 0.2, "skirt", 0.17, seg=14, bevel=0.02)
        m.rod((0, 0.01, 1.78), (0, 0.01, 1.83), 0.205, "red", seg=14)
    # The door: red, solid, with a letter box, a bell, and a doormat.
    with m.at((0, -0.52, 0.12), (0.06, 0, 0)):
        m.box((1.16, 0.12, 1.92), (0, 0, 0.96), "white", bevel=0.02)
        m.box((1.0, 0.15, 1.8), (0, -0.01, 0.93), "slipper", bevel=0.02)
        for z, h in ((0.45, 0.6), (1.36, 0.62)):
            for side in (-1, 1):
                m.box((0.36, 0.17, h), (side * 0.23, -0.01, z), "red", bevel=0.02)
        m.box((0.34, 0.18, 0.09), (0, -0.015, 0.92), "brass", bevel=0.01)
        m.ball(0.065, (0.41, -0.12, 0.92), "gold")
        m.rod((0, -0.09, 1.72), (0, -0.12, 1.72), 0.07, "gold", seg=10)
    return m


def suv():
    """Two and a half tons, one child, one cello."""
    m = Puppet("suv", 79)
    for x in (-0.92, 0.92):
        for y in (-1.25, 1.2):
            with m.limb(WHEEL, (x, y, 0.42)):
                m.rod((x - 0.16, y, 0.42), (x + 0.16, y, 0.42), 0.42, "rubber", seg=14, bevel=0.03)
                for turn in range(3):
                    m.box((0.34, 0.6, 0.1), (x, y, 0.42), "metal", (turn * math.pi / 3, 0, 0), 0.0)
    m.box((1.96, 3.9, 0.62), (0, 0, 0.82), "char", bevel=0.14)
    m.box((2.06, 3.3, 0.16), (0, 0, 0.58), "gunmetal", bevel=0.04)
    m.box((1.8, 1.2, 0.3), (0, -1.2, 1.16), "char", (0.08, 0, 0), 0.1)
    m.box((0.24, 1.22, 0.32), (0, -1.2, 1.18), "gold", (0.08, 0, 0), 0.02)
    # The cabin, and somebody on the phone behind the windscreen.
    m.box((1.74, 2.2, 0.72), (0, 0.62, 1.48), "glass", bevel=0.12, taper=0.84)
    m.box((1.5, 1.9, 0.12), (0, 0.66, 1.86), "char", bevel=0.05)
    for side in (-1, 1):
        m.box((0.06, 1.8, 0.07), (side * 0.6, 0.66, 1.98), "metal", bevel=0.02)
        m.box((0.12, 0.2, 0.5), (side * 0.83, 0.3, 1.46), "char", bevel=0.02)
        m.box((0.3, 0.14, 0.2), (side * 1.06, -0.42, 1.3), "char", bevel=0.04)
    m.box((0.9, 0.5, 0.22), (0.1, 0.9, 2.03), "wood", (0, 0, 0.1), 0.05)
    # The face: a grille with teeth and angry eyes.
    m.box((1.84, 0.16, 0.6), (0, -1.96, 0.86), "gunmetal", bevel=0.04)
    for i in range(7):
        m.box((0.1, 0.12, 0.4), ((i - 3) * 0.17, -2.03, 0.82), "metal", bevel=0.02, taper=0.7)
    for side in (-1, 1):
        m.box((0.44, 0.12, 0.17), (side * 0.72, -2.03, 1.04), "headlight", (0, side * 0.3, 0), 0.03)
        m.box((0.5, 0.18, 0.09), (side * 0.72, -2.0, 1.17), "char", (0, side * 0.3, 0), 0.02)
        m.box((0.3, 0.08, 0.14), (side * 0.75, 1.97, 0.98), "red", bevel=0.02)
        m.rod((side * 0.5, 1.9, 0.46), (side * 0.5, 2.05, 0.46), 0.08, "metal", seg=8)
    m.box((2.0, 0.3, 0.2), (0, -1.98, 0.46), "metal", bevel=0.05)
    m.box((0.5, 0.03, 0.12), (0, -2.14, 0.46), "white", bevel=0.0)
    # Baby on board.
    m.box((0.4, 0.03, 0.34), (0.45, 1.68, 1.5), "mail", (0, math.pi / 4, 0), 0.0)
    return m


def receptionist():
    """Do you have an appointment? Then you will have to wait."""
    m = Puppet("receptionist", 80)
    legs(m, "white", "white", thick=0.09)
    m.ball(0.22, (0, 0.06, 0.82), "white", (1.05, 0.85, 0.6))
    m.box((0.44, 0.3, 0.6), (0, 0.06, 1.08), "white", bevel=0.09, taper=1.0)
    m.box((0.46, 0.1, 0.62), (0, 0.18, 1.06), "neon", bevel=0.04)
    m.rod((0, 0.04, 1.3), (0, 0.04, 1.46), 0.07, "skin", seg=8)
    with m.limb(WEAPON, (0.25, 0.04, 1.28)):
        arm(m, 1, ((0.25, 0.04, 1.28), (0.44, -0.06, 1.42), (0.4, -0.24, 1.72)), "white")
        m.box((0.16, 0.05, 0.18), (0.4, -0.27, 1.85), "skin", bevel=0.03)
    arm(m, -1, ((-0.25, 0.04, 1.28), (-0.4, -0.16, 1.12), (-0.24, -0.4, 1.12)), "white")
    with m.limb(HEAD, (0, 0.04, 1.46)):
        head(m, 1.6)
        m.ball(0.22, (0, 0.06, 1.67), "geranium", (1.05, 1.0, 0.9))
        m.ball(0.13, (0, 0.12, 1.9), "geranium")
        for side in (-1, 1):
            m.ring((side * 0.08, -0.21, 1.645), 0.06, 0.012, "gold", seg=8)
    # Her counter comes along. It heals, because it is in the way.
    with m.at((0, -0.62, 0)):
        for side in (-1, 1):
            for y in (-0.16, 0.16):
                with m.limb(WHEEL, (side * 0.56, y, 0.08)):
                    m.rod((side * 0.56 - 0.03, y, 0.08), (side * 0.56 + 0.03, y, 0.08), 0.08, "rubber", seg=8)
        m.box((1.36, 0.44, 0.8), (0, 0, 0.54), "panel", bevel=0.04)
        m.box((1.5, 0.56, 0.08), (0, 0, 0.97), "wood", bevel=0.02)
        m.box((0.46, 0.03, 0.15), (0, -0.235, 0.56), "cross", bevel=0.0)
        m.box((0.15, 0.03, 0.46), (0, -0.236, 0.56), "cross", bevel=0.0)
        # A pile of referrals, a bell, and a telephone that rings and rings.
        for i in range(4):
            m.box((0.24, 0.3, 0.03), (-0.5, 0, 1.03 + i * 0.03), "white" if i % 2 else "blue", (0, 0, i * 0.2), 0.0)
        m.ball(0.075, (0.12, -0.08, 1.02), "gold", (1, 1, 0.8), sub=2)
        m.box((0.24, 0.2, 0.08), (0.46, 0, 1.05), "slipper", bevel=0.02)
        m.rod((0.34, 0, 1.12), (0.58, 0, 1.12), 0.035, "slipper", seg=6)
    # A cross above everything, to be seen from far away.
    with m.limb(ROTOR, (0, 0.06, 2.35)):
        m.box((0.54, 0.12, 0.18), (0, 0.06, 2.35), "cross", bevel=0.02)
        m.box((0.18, 0.12, 0.54), (0, 0.06, 2.35), "cross", bevel=0.02)
    return m


def parcel():
    """Has been lying here since Tuesday. Ticks."""
    m = Puppet("parcel", 81)
    box_tape(m, (0.8, 0.62, 0.5), "red")
    m.box((0.1, 0.632, 0.51), (0, 0, 0.255), "mail", bevel=0.0)
    m.box((0.3, 0.04, 0.2), (0.2, -0.31, 0.27), "white", (0, 0.1, 0), 0.0)
    m.ball(0.09, (-0.22, 0.08, 0.53), "headlight", (1, 1, 0.8))
    m.cable([(-0.22, 0.1, 0.52), (-0.32, 0.2, 0.6), (-0.41, 0.2, 0.4)], 0.018, "rubber", seg=5)
    return m


def flatpack():
    """One wardrobe. Two screws are missing."""
    m = Puppet("flatpack", 82)
    m.box((1.3, 0.62, 0.24), (0, 0, 0.12), "plank", bevel=0.015)
    for x in (-0.42, 0.42):
        m.box((0.09, 0.64, 0.255), (x, 0, 0.12), "bus_blue", bevel=0.0)
    m.box((0.44, 0.3, 0.012), (0, 0, 0.243), "mail", bevel=0.0)
    m.box((0.05, 0.22, 0.02), (0.06, 0, 0.25), "gunmetal", (0, 0, 0.5), 0.0)
    m.box((0.14, 0.05, 0.02), (0.01, 0.1, 0.25), "gunmetal", (0, 0, 0.5), 0.0)
    return m


def bottle_bag():
    """A week of deposit bottles."""
    m = Puppet("bottle_bag", 83)
    m.box((0.62, 0.42, 0.5), (0, 0, 0.25), "bus_blue", bevel=0.09, taper=1.15)
    m.box((0.64, 0.05, 0.12), (0, -0.22, 0.3), "white", bevel=0.0)
    for i, (x, y, lean) in enumerate(((-0.2, 0.05, -0.25), (0.0, -0.06, 0.05), (0.2, 0.06, 0.3), (-0.08, 0.12, -0.1), (0.12, -0.1, 0.2))):
        with m.at((x, y, 0.42), (0, lean, 0)):
            color = "bottle" if i % 2 else "bottle_brown"
            m.rod((0, 0, 0), (0, 0, 0.2), 0.08, color, seg=8)
            m.rod((0, 0, 0.2), (0, 0, 0.36), 0.075, color, 0.03, seg=8)
            m.rod((0, 0, 0.35), (0, 0, 0.39), 0.036, "gold", seg=6)
    for y in (-0.16, 0.16):
        m.cable([(-0.2, y, 0.5), (-0.14, y, 0.82), (0.14, y, 0.82), (0.2, y, 0.5)], 0.025, "white", seg=5)
    return m


def coffin():
    """What a giant leaves behind. Somebody has furnished it nicely."""
    m = Puppet("coffin", 91)
    m.box((0.95, 1.9, 0.42), (0, 0, 0.24), "wood", bevel=0.1, taper=1.12)
    m.box((1.12, 2.08, 0.1), (0, 0, 0.5), "brass", bevel=0.03)
    m.box((1.0, 1.94, 0.24), (0, 0, 0.64), "timber", bevel=0.1, taper=0.72)
    m.box((0.14, 1.1, 0.07), (0, 0, 0.78), "lamp", bevel=0.0)
    m.box((0.52, 0.14, 0.07), (0, -0.22, 0.78), "lamp", bevel=0.0)
    for side in (-1, 1):
        for y in (-0.55, 0.0, 0.55):
            m.cable([(side * 0.52, y - 0.14, 0.32), (side * 0.62, y, 0.3), (side * 0.52, y + 0.14, 0.32)], 0.035, "brass", seg=5)
    return m


ALL = [
    city_pigeon, mower, dog, skater, courier, drone, boombox, salesman, suv, receptionist,
    parcel, flatpack, bottle_bag, coffin,
]
