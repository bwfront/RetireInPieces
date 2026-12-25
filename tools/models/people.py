"""The playable pensioners: six bodies made of parts that `figure/` in game-godot moves.

Every part is a node of its own whose origin is the joint it turns around. At rest, a pensioner
stands straight with hanging arms, feet on the ground around the origin, and faces -Y. The parts are
`hips`, `torso`, `head`, `hat`, and `teeth`; `left_` and `right_` with `arm`, `forearm`, `hand`,
`thigh`, `shin`, `foot`, and `shoe`; a `bag` that dangles from the hips; and for some a `cart` with
`wheel1` and so on. Limbs hang down from their joint. Left is the pensioner's left, which is +X.
"""

import math

from characters import rollator_frame, rollator_wheel
from kit import Model

ANKLE = 0.09
SIDES = (("left", 1), ("right", -1))


class Person:
    """Where the joints of one body are. All lengths in meters."""

    def __init__(self, name, leg=0.54, trunk=0.46, shoulder=0.27, stance=0.115, arm=0.57, seed=1):
        self.m = Model(name, seed)
        self.leg, self.trunk, self.shoulder, self.stance, self.arm = leg, trunk, shoulder, stance, arm
        self.waist = ANKLE + leg + 0.12
        self.neck = (0, -0.02, self.waist + trunk + 0.07)

    def hips(self):
        return self.m.part("hips", (0, 0, ANKLE + self.leg + 0.05))

    def torso(self):
        """The shoulders are `trunk` above the origin."""
        return self.m.part("torso", (0, 0, self.waist))

    def head(self):
        """The middle of the head is 0.22 above the origin."""
        return self.m.part("head", self.neck)

    def hat(self):
        """The origin is the middle of the head."""
        return self.m.part("hat", (0, self.neck[1], self.neck[2] + 0.22))

    def bag(self, x, y):
        return self.m.part("bag", (x, y, self.waist + 0.04))

    def legs(self, upper, lower, thick=(0.105, 0.08, 0.06)):
        half = self.leg / 2
        for name, side in SIDES:
            x = side * self.stance
            with self.m.part(f"{name}_thigh", (x, 0, ANKLE + self.leg)) as m:
                m.ball(thick[0], (0, 0, 0), upper)
                m.rod((0, 0, 0), (0, 0, -half), thick[0], upper, thick[1])
            with self.m.part(f"{name}_shin", (x, 0, ANKLE + half)) as m:
                m.ball(thick[1], (0, 0, 0), lower)
                m.rod((0, 0, 0), (0, 0, -half), thick[1], lower, thick[2])
            with self.m.part(f"{name}_foot", (x, 0, ANKLE)) as m:
                # A sock with a hole for the big toe, for the moment when the shoe is gone.
                m.ball(0.062, (0, 0, -0.01), "cream")
                m.ball(0.06, (0, -0.08, -0.04), "cream", (0.9, 1.6, 0.7))
                m.ball(0.026, (-side * 0.02, -0.165, -0.035), "skin", sub=1)

    def shoes(self, build):
        for name, side in SIDES:
            with self.m.part(f"{name}_shoe", (side * self.stance, 0, ANKLE)) as m:
                build(m, side)

    def arms(self, sleeve, cuff, glove="skin", thick=(0.105, 0.085, 0.062)):
        half = self.arm / 2
        top = self.waist + self.trunk
        for name, side in SIDES:
            x = side * self.shoulder
            with self.m.part(f"{name}_arm", (x, 0, top)) as m:
                m.ball(thick[0], (0, 0, 0), sleeve)
                m.rod((0, 0, 0), (0, 0, -half), thick[0] * 0.95, sleeve, thick[1])
            with self.m.part(f"{name}_forearm", (x, 0, top - half)) as m:
                m.ball(thick[1], (0, 0, 0), cuff)
                m.rod((0, 0, 0), (0, 0, -half), thick[1], cuff, thick[2])
                if cuff != "skin":
                    m.rod((0, 0, -half + 0.045), (0, 0, -half), thick[2] * 1.2, sleeve, seg=8)
            with self.m.part(f"{name}_hand", (x, 0, top - self.arm)) as m:
                # A fist around something along Y, thumb in front.
                m.ball(0.068, (0, 0, -0.045), glove, (0.85, 1.05, 1.05))
                for i in range(4):
                    y = -0.052 + i * 0.034
                    m.ball(0.026, (-side * 0.035, y, -0.09), glove, (1.3, 0.8, 1.0), sub=1)
                m.rod((-side * 0.03, -0.03, -0.03), (-side * 0.075, -0.07, -0.05), 0.022, glove, 0.02, seg=6)

    def teeth(self):
        """They stay in until the very end."""
        with self.m.part("teeth", (0, self.neck[1] - 0.12, self.neck[2] + 0.1)) as m:
            for z, color in ((0.018, "gum"), (-0.018, "gum")):
                m.ball(0.05, (0, 0, z), color, (1.1, 0.8, 0.4))
            for i in range(5):
                x = -0.036 + i * 0.018
                y = -0.04 + abs(i - 2) * 0.006
                for z in (0.009, -0.009):
                    m.box((0.015, 0.012, 0.016), (x, y, z), "white", bevel=0.0)


def face(m, glasses="gunmetal", brows="hair", nose=1.0, skin="skin"):
    """Around the middle of the head. Big enough to read from a camera high above."""
    m.ball(0.225, (0, 0, 0), skin, (0.95, 1.0, 1.08))
    m.ball(0.135, (0, -0.11, -0.13), skin, (1.15, 0.9, 0.8))
    m.ball(0.075 * nose, (0, -0.245, -0.02), "skin_red", (0.9, 1.1, 1.0))
    m.rod((-0.045, -0.225, -0.13), (0.045, -0.225, -0.13), 0.012, "roof_dark", seg=5)
    for side in (-1, 1):
        m.ball(0.062, (side * 0.22, 0.01, -0.01), "skin_red", (0.5, 0.9, 1.3), sub=1)
        m.ball(0.042, (side * 0.09, -0.2, 0.06), "white", sub=1)
        m.ball(0.02, (side * 0.088, -0.242, 0.06), "rubber", sub=1)
        if brows:
            m.box((0.12, 0.045, 0.04), (side * 0.095, -0.235, 0.15), brows, (0, side * 0.3, 0), 0.01)
        if glasses:
            m.ring((side * 0.095, -0.24, 0.06), 0.075, 0.012, glasses, seg=10)
            m.rod((side * 0.168, -0.235, 0.065), (side * 0.225, 0.02, 0.055), 0.009, glasses, seg=5)
    if glasses:
        m.rod((-0.022, -0.25, 0.065), (0.022, -0.25, 0.065), 0.009, glasses, seg=5)
    # The neck.
    m.rod((0, 0.02, -0.1), (0, 0.03, -0.27), 0.085, skin)


def moustache(m, color, wide=1.0, lift=0.35):
    for side in (-1, 1):
        m.ball(0.08, (side * 0.07 * wide, -0.23, -0.09), color, (1.25 * wide, 0.6, 0.5), rot=(0, side * lift, 0))


def slipper(color, bobble="white"):
    def build(m, side):
        m.box((0.18, 0.35, 0.035), (0, -0.06, -0.072), "cream", bevel=0.01)
        m.ball(0.108, (0, -0.11, -0.02), color, (0.85, 1.35, 0.72))
        m.ball(0.04, (0, -0.21, 0.05), bobble, sub=1)

    return build


def trunk_box(m, color, wide=0.52, deep=0.36, belly=0.23, tall=0.52, taper=0.9):
    m.box((wide, deep, tall), (0, 0, tall / 2 - 0.03), color, bevel=0.085, taper=taper)
    if belly:
        m.ball(belly, (0, -0.075, 0.14), color, (1.08, 0.88, 0.95))


def person_caretaker():
    """Horst. Has the keys to everything and trusts nobody with them."""
    p = Person("person_caretaker")
    m = p.m
    with p.hips():
        m.ball(0.225, (0, 0, 0.02), "trousers", (1.08, 0.92, 0.72))
        m.rod((0, 0, 0.09), (0, 0, 0.14), 0.232, "timber", seg=12)
        m.box((0.08, 0.03, 0.06), (0, -0.23, 0.115), "brass", bevel=0.01)
    with p.torso():
        trunk_box(m, "cardigan")
        m.prism([(-0.11, 0.5), (0.11, 0.5), (0, 0.22)], 0.03, (0, -0.172, 0), "white")
        for z in (0.03, 0.12, 0.21):
            m.ball(0.022, (0, -0.278 + abs(z - 0.13) * 0.25, z), "brass", sub=1)
        for side in (-1, 1):
            m.prism([(0, 0), (side * 0.09, 0.035), (side * 0.09, -0.035)], 0.035, (0, -0.2, 0.48), "red")
            # Patches on the elbows were not enough.
            m.box((0.15, 0.02, 0.13), (side * 0.16, -0.185, 0.1), "wood", (0, 0, side * 0.25), 0.008)
        # The spanner that has fixed every heating system of the street, badly.
        m.rod((0.17, -0.205, 0.05), (0.17, -0.21, 0.26), 0.018, "metal", seg=6)
        m.ring((0.17, -0.21, 0.29), 0.034, 0.014, "metal", seg=8)
        m.box((0.05, 0.02, 0.07), (-0.15, -0.185, 0.37), "red", bevel=0.0)
        m.rod((-0.15, -0.18, 0.31), (-0.15, -0.205, 0.31), 0.038, "brass", seg=8)
    p.arms("cardigan", "cardigan")
    p.legs("trousers", "trousers")
    p.shoes(slipper("slipper"))
    with p.head():
        with m.at((0, 0, 0.22)):
            face(m)
            moustache(m, "hair")
            for side in (-1, 1):
                m.ball(0.09, (side * 0.185, 0.08, 0.02), "hair", (0.7, 1.2, 1.2), sub=1)
            m.ball(0.14, (0, 0.14, 0.0), "hair", (1.2, 0.7, 1.0))
            m.rod((0.06, -0.225, -0.14), (0.14, -0.37, -0.155), 0.014, "white", seg=6)
            m.ball(0.019, (0.14, -0.375, -0.155), "headlight", sub=1)
    with p.hat():
        m.ball(0.25, (0, 0.0, 0.18), "cap", (1.04, 1.14, 0.44))
        m.box((0.34, 0.2, 0.028), (0, -0.28, 0.15), "cap", (0.2, 0, 0), 0.012)
        m.ball(0.03, (0, 0.0, 0.29), "mail", sub=1)
        m.box((0.13, 0.02, 0.06), (0, -0.262, 0.2), "mail", (-0.3, 0, 0), 0.005)
    p.teeth()
    with p.bag(-0.27, 0.0):
        # The key ring.
        m.rod((0, 0, 0.03), (0, 0, -0.06), 0.012, "metal", seg=5)
        m.ring((0, 0, -0.12), 0.06, 0.012, "brass", axis="X", seg=10)
        for i in range(6):
            swing = (i - 2.5) * 0.3
            foot = (0.012 * (i % 3 - 1), 0.19 * math.sin(swing), -0.14 - 0.15 * math.cos(swing))
            m.rod((0, 0.05 * math.sin(swing), -0.17), foot, 0.013, ("brass", "metal")[i % 2], seg=4)
    with m.part("cart"):
        rollator_frame(m)
    for i, (x, y) in enumerate(((-0.3, -0.62), (0.3, -0.62), (-0.3, 0.0), (0.3, 0.0)), 1):
        with m.part(f"wheel{i}", (x, y, 0.13)):
            rollator_wheel(m)
    return m


def person_grandma():
    """Erna. Three wars, four husbands, one handbag."""
    p = Person("person_grandma", leg=0.48, trunk=0.42, shoulder=0.25, stance=0.105, seed=2)
    m = p.m
    with p.hips():
        m.rod((0, 0, -0.34), (0, 0, 0.14), 0.36, "skirt", 0.2, seg=14, bevel=0.03)
        m.rod((0, 0, -0.33), (0, 0, -0.28), 0.372, "cardigan_oma", 0.36, seg=14)
        # The apron with flowers.
        m.prism([(-0.13, 0.12), (0.13, 0.12), (0.18, -0.24), (-0.18, -0.24)], 0.03, (0, -0.265, 0), "white", (-0.33, 0, 0), 0.01)
        for x, z in ((-0.08, 0.03), (0.07, -0.02), (-0.05, -0.12), (0.09, -0.15)):
            m.ball(0.022, (x, -0.255 + z * 0.33, z), "geranium", (1, 0.5, 1), sub=1)
    with p.torso():
        trunk_box(m, "cardigan_oma", 0.5, 0.35, 0.0, 0.48, 0.86)
        m.ball(0.21, (0, -0.08, 0.24), "cardigan_oma", (1.18, 0.82, 0.72))
        for i in range(9):
            angle = math.pi * i / 8
            m.ball(0.03, (0.14 * math.cos(angle), -0.195 - 0.03 * math.sin(angle), 0.45 - 0.11 * math.sin(angle)), "white", sub=1)
        # A knitted scarf against the draught, seen from above.
        m.ring((0, 0.0, 0.45), 0.13, 0.045, "gum", axis="Z", seg=12)
        # The strap of the handbag.
        m.cable([(-0.2, -0.13, 0.46), (-0.08, -0.265, 0.3), (0.12, -0.25, 0.1), (0.24, -0.06, 0.02), (0.25, 0.04, 0.02)], 0.02, "timber", seg=5)
        m.cable([(-0.2, -0.13, 0.46), (-0.19, 0.05, 0.49), (-0.08, 0.18, 0.34), (0.12, 0.19, 0.12), (0.25, 0.04, 0.02)], 0.02, "timber", seg=5)
    p.arms("cardigan_oma", "cardigan_oma")
    p.legs("skin", "skin", (0.085, 0.07, 0.055))
    p.shoes(slipper("cardigan_oma", "gum"))
    with p.head():
        with m.at((0, 0, 0.22)):
            face(m, "roof", None)
            m.ball(0.24, (0, 0.055, 0.08), "hair", (1.05, 1.0, 1.0), jitter=0.05)
            m.box((0.12, 0.025, 0.03), (0, -0.23, -0.13), "geranium", bevel=0.01)
            for side in (-1, 1):
                m.ball(0.028, (side * 0.23, -0.01, -0.085), "white", sub=1)
                m.ball(0.085, (side * 0.19, -0.06, 0.12), "hair", sub=1, jitter=0.05)
    with p.hat():
        # The bun, with two knitting needles.
        m.ball(0.145, (0, 0.1, 0.31), "hair", jitter=0.06)
        m.rod((-0.27, 0.16, 0.28), (0.25, 0.08, 0.38), 0.014, "red", seg=5)
        m.rod((0.25, 0.18, 0.27), (-0.24, 0.05, 0.39), 0.014, "mail", seg=5)
        for x, y, z, color in ((0.25, 0.08, 0.38, "red"), (-0.24, 0.05, 0.39, "mail")):
            m.ball(0.028, (x, y, z), color, sub=1)
    p.teeth()
    with p.bag(0.3, 0.05):
        # With grenades.
        m.ring((0, 0, -0.05), 0.095, 0.014, "brass", axis="X", seg=10)
        m.box((0.17, 0.36, 0.24), (0.02, 0, -0.21), "red", bevel=0.035, taper=0.8)
        m.box((0.18, 0.08, 0.05), (0.02, 0, -0.11), "brass", bevel=0.012)
        for y in (-0.08, 0.08):
            m.ball(0.052, (0.02, y, -0.07), "army", (0.9, 0.9, 1.15), sub=1)
    return m


def boot(m, side):
    m.box((0.17, 0.34, 0.04), (0, -0.055, -0.07), "rubber", bevel=0.01)
    m.ball(0.1, (0, -0.1, -0.02), "shutter", (0.85, 1.35, 0.8))
    m.rod((0, 0, -0.04), (0, 0, 0.2), 0.085, "shutter", 0.105, seg=10)
    m.rod((0, 0, 0.18), (0, 0, 0.215), 0.112, "mail", seg=10)


def person_gardener():
    """Knows where everything is buried."""
    p = Person("person_gardener", leg=0.6, trunk=0.44, shoulder=0.25, arm=0.6, seed=3)
    m = p.m
    with p.hips():
        m.ball(0.19, (0, 0, 0.02), "denim", (1.1, 0.95, 0.8))
        m.box((0.36, 0.03, 0.36), (0, -0.19, -0.09), "bottle", (-0.12, 0, 0), 0.012)
        m.box((0.24, 0.03, 0.12), (0, -0.215, -0.08), "shutter", (-0.12, 0, 0), 0.01)
        m.box((0.4, 0.34, 0.05), (0, 0, 0.1), "bottle", bevel=0.02)
    with p.torso():
        trunk_box(m, "white", 0.47, 0.31, 0.17, 0.5)
        # Red checks, best before 1974.
        for x in (-0.14, 0.14):
            m.box((0.05, 0.325, 0.48), (x, 0, 0.22), "red", bevel=0.0, taper=0.92)
        for z in (0.12, 0.36):
            m.box((0.48, 0.32, 0.05), (0, 0, z), "red", bevel=0.0)
        m.box((0.32, 0.03, 0.36), (0, -0.19, 0.14), "bottle", bevel=0.012)
        m.box((0.18, 0.02, 0.1), (0, -0.21, 0.2), "shutter", bevel=0.008)
        for side in (-1, 1):
            m.box((0.055, 0.36, 0.03), (side * 0.13, -0.01, 0.48), "bottle", bevel=0.008)
            m.box((0.055, 0.03, 0.4), (side * 0.13, 0.17, 0.28), "bottle", bevel=0.008)
        # A carrot for later.
        m.rod((0.04, -0.23, 0.2), (0.06, -0.235, 0.34), 0.02, "carrot", 0.03, seg=6)
        for i in range(3):
            m.rod((0.06, -0.235, 0.33), (0.03 + i * 0.035, -0.23, 0.42), 0.01, "leaf", 0.004, seg=4)
    p.arms("red", "white", "mail")
    p.legs("denim", "denim", (0.095, 0.075, 0.06))
    p.shoes(boot)
    with p.head():
        with m.at((0, 0, 0.22)):
            face(m, None, "hair", 1.15)
            # A beard like a hedge.
            m.ball(0.17, (0, -0.1, -0.17), "hair", (1.15, 0.85, 0.95), jitter=0.08)
            for side in (-1, 1):
                m.ball(0.1, (side * 0.17, -0.01, -0.09), "hair", (0.7, 1.0, 1.2), sub=1, jitter=0.08)
            moustache(m, "hair", 0.9, 0.5)
            m.ball(0.15, (0, 0.13, 0.0), "hair", (1.2, 0.7, 1.0))
            m.rod((-0.05, -0.23, -0.12), (-0.2, -0.36, -0.08), 0.007, "straw", seg=4)
    with p.hat():
        m.turned([(0.47, 0.13), (0.45, 0.155), (0.235, 0.16), (0.21, 0.31), (0.15, 0.36), (0, 0.365)], (0, 0, 0), "straw", seg=18, rot=(0.06, 0, 0))
        m.turned([(0.245, 0.165), (0.236, 0.225)], (0, 0, 0), "red", seg=18, rot=(0.06, 0, 0))
        m.ball(0.05, (0.19, -0.13, 0.22), "mail", sub=1)
        for i in range(6):
            angle = i * math.tau / 6
            m.ball(0.035, (0.2 + 0.05 * math.cos(angle), -0.145 + 0.03 * math.sin(angle), 0.22 + 0.055 * math.sin(angle)), "white", sub=1)
    p.teeth()
    with p.bag(0.29, 0.02):
        # A watering can. Nobody asks what is in it.
        m.rod((0, 0, 0.0), (0, 0, -0.1), 0.012, "timber", seg=5)
        m.rod((0, 0, -0.33), (0, 0, -0.14), 0.12, "metal", 0.105, seg=12, bevel=0.012)
        m.ring((0, 0, -0.13), 0.085, 0.014, "metal", seg=10)
        m.rod((0, -0.1, -0.28), (0, -0.3, -0.08), 0.022, "metal", seg=6)
        m.rod((0, -0.28, -0.1), (0, -0.33, -0.05), 0.03, "metal", 0.055, seg=8)
    return m


def cross(m, loc, size, rot=(0, 0, 0), color="red"):
    with m.at(loc, rot):
        m.box((size, 0.014, size / 3), (0, 0, 0), color, bevel=0.0)
        m.box((size / 3, 0.0142, size), (0, 0, 0), color, bevel=0.0)


def person_nurse():
    """Retired for eleven years. The ward still calls."""
    p = Person("person_nurse", leg=0.52, trunk=0.45, shoulder=0.275, seed=4)
    m = p.m
    with p.hips():
        m.rod((0, 0, -0.27), (0, 0, 0.14), 0.32, "white", 0.22, seg=14, bevel=0.03)
        m.rod((0, 0, -0.26), (0, 0, -0.22), 0.332, "geranium", 0.322, seg=14)
        m.rod((0, 0, 0.08), (0, 0, 0.145), 0.243, "geranium", 0.232, seg=14)
    with p.torso():
        trunk_box(m, "white", 0.52, 0.36, 0.0, 0.51, 0.88)
        m.ball(0.225, (0, -0.08, 0.24), "white", (1.16, 0.85, 0.75))
        # The cape, with a cross that can be seen from a helicopter.
        m.rod((0, 0.03, 0.27), (0, 0.02, 0.5), 0.35, "geranium", 0.17, seg=14, bevel=0.02)
        cross(m, (0, 0.262, 0.37), 0.2, (-0.67, 0, 0), "white")
        # The watch that hangs upside down, and the stethoscope.
        m.rod((-0.15, -0.265, 0.22), (-0.15, -0.28, 0.22), 0.04, "gold", seg=10)
        m.rod((-0.15, -0.28, 0.22), (-0.15, -0.285, 0.22), 0.03, "white", seg=10)
        m.cable([(-0.12, 0.08, 0.51), (-0.15, -0.12, 0.48), (-0.09, -0.29, 0.34), (0.0, -0.31, 0.22), (0.09, -0.29, 0.34), (0.15, -0.12, 0.48), (0.12, 0.08, 0.51)], 0.018, "rubber", seg=6)
        m.cable([(0.0, -0.31, 0.22), (0.01, -0.3, 0.12), (0.05, -0.27, 0.05)], 0.018, "rubber", seg=6)
        m.rod((0.05, -0.26, 0.04), (0.05, -0.3, 0.04), 0.045, "metal", seg=10)
    p.arms("white", "skin", "pill_blue")
    p.legs("cream", "cream", (0.09, 0.075, 0.058))

    def clog(m, side):
        m.box((0.17, 0.33, 0.05), (0, -0.055, -0.065), "white", bevel=0.012)
        m.ball(0.1, (0, -0.11, -0.02), "white", (0.88, 1.2, 0.72))
        m.box((0.17, 0.05, 0.03), (0, -0.05, 0.03), "geranium", bevel=0.01)

    p.shoes(clog)
    with p.head():
        with m.at((0, 0, 0.22)):
            face(m, "bus_blue", "ash")
            m.ball(0.24, (0, 0.06, 0.07), "ash", (1.06, 1.0, 1.0), jitter=0.03)
            m.ball(0.12, (0, 0.24, 0.0), "ash", jitter=0.04)
            m.box((0.11, 0.025, 0.028), (0, -0.23, -0.13), "geranium", bevel=0.01)
            # A thermometer, for enemies.
            m.rod((0.03, -0.235, -0.13), (0.13, -0.36, -0.15), 0.011, "white", seg=5)
            m.ball(0.015, (0.13, -0.362, -0.15), "red", sub=1)
    with p.hat():
        m.prism([(-0.2, 0.17), (0.2, 0.17), (0.27, 0.36), (0.1, 0.32), (0, 0.38), (-0.1, 0.32), (-0.27, 0.36)], 0.24, (0, 0.03, 0), "white", bevel=0.02)
        cross(m, (0, -0.1, 0.27), 0.12)
        # The same cross again for the camera above.
        cross(m, (0, 0.03, 0.352), 0.17, (math.pi / 2, 0, 0))
    p.teeth()
    with p.bag(-0.29, 0.02):
        # The first-aid box.
        m.rod((0, 0, 0.02), (0, 0, -0.08), 0.014, "timber", seg=5)
        m.box((0.13, 0.3, 0.2), (0, 0, -0.18), "white", bevel=0.02)
        cross(m, (-0.068, 0, -0.18), 0.13, (0, 0, math.pi / 2))
    with m.part("cart"):
        # The drip stand. It is attached, so it comes along.
        for i in range(5):
            angle = i * math.tau / 5
            m.rod((0, 0, 0.12), (0.25 * math.cos(angle), 0.25 * math.sin(angle), 0.07), 0.022, "metal", seg=6)
            m.ball(0.045, (0.25 * math.cos(angle), 0.25 * math.sin(angle), 0.045), "rubber", sub=1)
        m.rod((0, 0, 0.08), (0, 0, 1.86), 0.02, "metal", seg=8)
        m.ball(0.05, (0, 0, 0.13), "gunmetal", sub=1)
        m.rod((-0.2, 0, 1.84), (0.2, 0, 1.84), 0.016, "metal", seg=6)
        for side, color in ((-1, "red"), (1, "pill_blue")):
            m.rod((side * 0.19, 0, 1.84), (side * 0.19, 0, 1.76), 0.012, "metal", seg=5)
            m.box((0.19, 0.08, 0.27), (side * 0.19, 0, 1.6), color, bevel=0.03)
            m.box((0.11, 0.085, 0.09), (side * 0.19, 0, 1.64), "white", bevel=0.005)
            m.rod((side * 0.19, 0, 1.48), (side * 0.19, 0, 1.41), 0.02, "white", seg=6)
        m.box((0.13, 0.1, 0.16), (0, -0.05, 1.05), "bus_blue", bevel=0.02)
        m.box((0.09, 0.02, 0.06), (0, -0.1, 1.08), "glow", bevel=0.0)
    return m


def person_officer():
    """Block warden. Has written down everything since 1961."""
    p = Person("person_officer", leg=0.58, trunk=0.5, shoulder=0.285, arm=0.6, seed=5)
    m = p.m
    with p.hips():
        m.ball(0.215, (0, 0, 0.0), "feather_dark", (1.1, 0.9, 0.7))
        m.rod((0, 0, -0.12), (0, 0, 0.13), 0.285, "feather_dark", 0.225, seg=12, bevel=0.02)
        m.rod((0, 0, 0.07), (0, 0, 0.135), 0.245, "rubber", 0.235, seg=12)
        m.box((0.1, 0.03, 0.08), (0, -0.24, 0.1), "gold", bevel=0.012)
    with p.torso():
        m.box((0.56, 0.36, 0.56), (0, 0, 0.25), "feather_dark", bevel=0.085, taper=1.02)
        m.ball(0.22, (0, -0.075, 0.33), "feather_dark", (1.2, 0.75, 0.85))
        # The sash of the shooting club, front and back.
        for y in (-0.225, 0.19):
            m.box((0.12, 0.05, 0.64), (0, y, 0.25), "red", (0, 0.72, 0), 0.01)
            m.box((0.03, 0.055, 0.64), (0, y, 0.25), "gold", (0, 0.72, 0), 0.0)
        # Epaulettes for the view from above.
        for side in (-1, 1):
            m.box((0.17, 0.22, 0.045), (side * 0.235, 0, 0.525), "gold", (0, side * 0.12, 0), 0.015)
            for i in range(5):
                m.rod((side * 0.325, -0.08 + i * 0.04, 0.51), (side * 0.35, -0.08 + i * 0.04, 0.43), 0.014, "gold", seg=4)
        m.rod((0, 0.0, 0.5), (0, 0.0, 0.57), 0.13, "red", 0.115, seg=10)
        # Medals for reporting the neighbors.
        for i, color in enumerate(("red", "mail", "bus_blue")):
            x = 0.09 + i * 0.065
            m.box((0.045, 0.02, 0.06), (x, -0.245, 0.4), color, bevel=0.0)
            m.rod((x, -0.24, 0.345), (x, -0.262, 0.345), 0.03, "gold", seg=8)
    p.arms("feather_dark", "feather_dark", "white")
    p.legs("feather_dark", "rubber", (0.115, 0.078, 0.07))

    def jackboot(m, side):
        m.box((0.16, 0.34, 0.045), (0, -0.06, -0.068), "timber", bevel=0.01)
        m.ball(0.098, (0, -0.11, -0.02), "rubber", (0.82, 1.4, 0.76))
        m.rod((0, 0, -0.04), (0, 0, 0.12), 0.08, "rubber", 0.088, seg=10)

    p.shoes(jackboot)
    with p.head():
        with m.at((0, 0, 0.22)):
            face(m, None, "ash", 1.05)
            # A moustache with its own rank.
            moustache(m, "ash", 1.0, 0.1)
            for side in (-1, 1):
                m.cable([(side * 0.12, -0.23, -0.1), (side * 0.21, -0.24, -0.08), (side * 0.27, -0.23, 0.0), (side * 0.25, -0.22, 0.06)], [0.035, 0.028, 0.02, 0.006], "ash", seg=6)
            m.ring((-0.095, -0.245, 0.06), 0.072, 0.014, "gold", seg=10)
            m.cable([(-0.16, -0.24, 0.04), (-0.21, -0.2, -0.12), (-0.18, -0.12, -0.26)], 0.006, "gold", seg=4)
            m.cable([(-0.225, 0.0, 0.05), (-0.2, -0.1, -0.16), (0, -0.16, -0.25), (0.2, -0.1, -0.16), (0.225, 0.0, 0.05)], 0.014, "timber", seg=5)
    with p.hat():
        # Grandfather's helmet, polished every Sunday.
        m.turned([(0.31, 0.08), (0.3, 0.11), (0.262, 0.13), (0.25, 0.22), (0.19, 0.31), (0.09, 0.355), (0, 0.365)], (0, 0, 0), "gunmetal", seg=16, rot=(0.05, 0, 0))
        m.turned([(0.262, 0.125, "gold"), (0.262, 0.15)], (0, 0, 0), "gold", seg=16, rot=(0.05, 0, 0))
        m.rod((0, -0.02, 0.35), (0, -0.02, 0.39), 0.075, "gold", 0.05, seg=10)
        m.rod((0, -0.02, 0.38), (0, -0.02, 0.6), 0.036, "gold", 0.004, seg=8)
        for i in range(8):
            angle = i * math.tau / 8
            m.rod((0, -0.245, 0.22), (0.085 * math.cos(angle), -0.262, 0.22 + 0.085 * math.sin(angle)), 0.022, "gold", 0.006, seg=4)
        m.ball(0.035, (0, -0.262, 0.22), "red", (1, 0.5, 1), sub=1)
    p.teeth()
    with p.bag(0.3, 0.05):
        # The sabre. Only for cake.
        m.rod((0, -0.08, 0.02), (0, -0.05, -0.1), 0.012, "timber", seg=5)
        m.cable([(0, -0.14, 0.02), (0, 0.04, -0.12), (0, 0.24, -0.3), (0, 0.42, -0.5)], 0.028, "gunmetal", seg=6)
        m.rod((0, -0.14, 0.02), (0, -0.28, 0.12), 0.022, "gold", seg=6)
        m.ring((0, -0.21, 0.08), 0.055, 0.013, "gold", axis="X", seg=8)
        m.ball(0.032, (0, 0.42, -0.5), "gold", sub=1)
    return m


def person_bowler():
    """Captain of the club "Gutter Ball 78". The hair is real, according to the hair."""
    p = Person("person_bowler", leg=0.5, trunk=0.46, shoulder=0.29, stance=0.125, seed=6)
    m = p.m
    with p.hips():
        m.ball(0.25, (0, 0, 0.03), "cream", (1.12, 0.98, 0.7))
        m.rod((0, 0, 0.1), (0, 0, 0.15), 0.262, "white", seg=12)
    with p.torso():
        trunk_box(m, "bus_blue", 0.56, 0.4, 0.0, 0.52, 0.86)
        # A belly that has won against every diet.
        m.ball(0.3, (0, -0.1, 0.12), "bus_blue", (1.0, 0.9, 0.85))
        m.box((0.15, 0.03, 0.46), (0, 0.195, 0.23), "mail", bevel=0.008)
        for x in (-0.1, 0.1):
            m.box((0.16, 0.05, 0.1), (x, -0.15, 0.475), "mail", (0.7, 0, x * 3), 0.012)
        for side in (-1, 1):
            m.box((0.05, 0.36, 0.05), (side * 0.2, 0, 0.485), "mail", (0, side * 0.3, 0), 0.01)
        # Pin and ball on the back, for everyone who follows.
        m.ball(0.07, (0, 0.215, 0.3), "neck_purple", (1, 0.45, 1))
        m.turned([(0.03, 0), (0.042, 0.05), (0.018, 0.11), (0.026, 0.14), (0, 0.165)], (0, 0.222, 0.06), "white", seg=8)
        for z in (0.0, 0.12, 0.24):
            m.ball(0.022, (0, -0.372 + abs(z - 0.12) * 0.5, z), "white", sub=1)
        # A gold chain, of course.
        m.cable([(-0.12, -0.12, 0.49), (-0.07, -0.245, 0.4), (0, -0.275, 0.35), (0.07, -0.245, 0.4), (0.12, -0.12, 0.49)], 0.014, "gold", seg=5)
        m.ball(0.032, (0, -0.285, 0.33), "gold", sub=1)
    p.arms("bus_blue", "skin", thick=(0.12, 0.085, 0.062))
    # The wrist guard belongs to the right hand.
    with m.more("right_forearm"):
        m.rod((0, 0, -0.13), (0, 0, -0.285), 0.088, "rubber", 0.075, seg=10, bevel=0.01)
        for z in (-0.16, -0.23):
            m.rod((0, 0, z), (0, 0, z - 0.03), 0.09, "red", seg=10)
    p.legs("cream", "cream", (0.115, 0.085, 0.065))

    def bowling_shoe(m, side):
        m.box((0.17, 0.34, 0.035), (0, -0.06, -0.072), "white", bevel=0.01)
        m.ball(0.1, (0, -0.11, -0.02), "red" if side > 0 else "bus_blue", (0.85, 1.35, 0.72))
        m.ball(0.08, (0, 0.03, -0.01), "bus_blue" if side > 0 else "red", (0.95, 1.0, 0.95), sub=1)
        for y in (-0.05, -0.1):
            m.box((0.11, 0.02, 0.015), (0, y, 0.053), "white", bevel=0.0)

    p.shoes(bowling_shoe)
    with p.head():
        with m.at((0, 0, 0.22)):
            face(m, "gold", "carrot", 1.1)
            for side in (-1, 1):
                # Sideburns are real.
                m.box((0.04, 0.09, 0.15), (side * 0.215, -0.08, -0.06), "carrot", bevel=0.012)
            m.box((0.05, 0.02, 0.02), (0.06, 0.02, 0.243), "cream", (0, 0, 0.7), 0.0)
            m.box((0.05, 0.02, 0.02), (0.06, 0.02, 0.243), "cream", (0, 0, -0.7), 0.0)
    with p.hat():
        # The hair is not.
        m.ball(0.29, (0, 0.05, 0.2), "carrot", (1.12, 1.1, 0.85), jitter=0.05)
        m.ball(0.17, (0, -0.17, 0.29), "carrot", (1.35, 0.9, 0.8), rot=(0.3, 0, 0), jitter=0.05)
        m.ball(0.2, (0, 0.18, 0.05), "carrot", (1.2, 0.8, 1.1), jitter=0.05)
        for side in (-1, 1):
            m.ball(0.14, (side * 0.22, 0.05, 0.12), "carrot", (0.8, 1.2, 1.2), jitter=0.06)
        m.box((0.045, 0.34, 0.02), (0.06, 0.02, 0.435), "straw", (0.0, 0, 0.12), 0.008)
    p.teeth()
    with p.bag(0.32, 0.02):
        m.rod((0, 0, 0.02), (0, 0, -0.07), 0.014, "timber", seg=5)
        m.ball(0.15, (0.02, 0, -0.2), "neck_purple", (0.85, 1.15, 0.95))
        m.box((0.262, 0.05, 0.28), (0.02, 0, -0.2), "cream", bevel=0.02)
    return m


def parachute():
    """The state pays for one bed sheet per pensioner. The origin is where the straps meet."""
    m = Model("parachute", seed=9)
    seg, colors = 12, ("white", "red")
    rings = [(1.25, 1.55), (1.16, 1.9), (0.82, 2.2), (0.4, 2.36)]
    faces = []

    def corner(ring, k):
        radius, height = rings[ring]
        angle = k * math.tau / seg
        sag = 0.12 if ring == 0 and k % 2 else 0.0
        return (radius * math.cos(angle), radius * math.sin(angle), height + sag)

    for k in range(seg):
        color = colors[k % 2]
        for ring in range(len(rings) - 1):
            quad = [corner(ring, k), corner(ring, k + 1), corner(ring + 1, k + 1), corner(ring + 1, k)]
            faces.append((quad, color))
            faces.append((quad[::-1], color))
        top = [corner(3, k), corner(3, k + 1), (0, 0, 2.42)]
        faces.append((top, "mail"))
        faces.append((top[::-1], "mail"))
    m.surface(faces)
    for k in range(0, seg, 2):
        m.rod((0, 0, 0), corner(0, k), 0.012, "timber", seg=4)
    return m


def soul():
    """What is left when the pension stops. Around its middle."""
    m = Model("soul", seed=10)
    m.turned([(0.0, -0.62), (0.05, -0.5), (0.17, -0.3), (0.26, -0.05), (0.27, 0.15), (0.2, 0.3), (0, 0.36)], (0, 0, 0), "smoke", seg=12)
    m.ball(0.25, (0, -0.02, 0.48), "smoke", (0.95, 0.95, 1.0))
    m.ball(0.07, (0, -0.27, 0.46), "smoke", sub=1)
    for side in (-1, 1):
        m.box((0.1, 0.03, 0.025), (side * 0.1, -0.235, 0.53), "timber", (0, side * 0.3, 0), 0.0)
        m.cable([(side * 0.22, -0.02, 0.2), (side * 0.38, -0.14, 0.12), (side * 0.2, -0.32, 0.16), (side * 0.03, -0.35, 0.2)], [0.08, 0.075, 0.065, 0.05], "smoke", seg=7)
        for i in range(4):
            angle = 0.75 - i * 0.42
            reach = 0.62 - i * 0.07
            tip = (side * reach * math.cos(angle), 0.25, 0.2 + reach * math.sin(angle))
            m.rod((side * 0.1, 0.2, 0.18), tip, 0.09, "smoke", 0.03, seg=6)
    m.cable([(-0.08, -0.245, 0.36), (0, -0.26, 0.385), (0.08, -0.245, 0.36)], 0.012, "timber", seg=4)
    m.ring((0, 0, 0.85), 0.2, 0.035, "glow", axis="Z", seg=14)
    return m


ALL = [person_caretaker, person_grandma, person_gardener, person_nurse, person_officer, person_bowler, parachute, soul]
