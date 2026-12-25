"""Weapons for the pensioners of `people.py`, and what comes out of them.

Every weapon_* model has the origin of the pensioner who carries it: placed on the same spot, it
sits in the hands. The barrel points along -Y at a height of 0.95 and ends 1.4 to 1.5 in front.
"""

import math

from characters import WEAPON, ammo_belt, minigun_barrels, minigun_housing
from kit import Model


def pipe(m, start, end, radius, wall, color, seg=16, inside="rubber"):
    """An open tube along -Y on the axis x = z = 0, dark inside. `start` is the closed end."""
    with m.at((0, start, 0), (math.pi / 2, 0, 0)):
        length = start - end
        m.turned([(radius, 0), (radius, length), (radius - wall, length, inside), (radius - wall, length - 0.12)],
                 (0, 0, 0), color, seg=seg)


def firework(m, loc, length, body, tip, stick=0.0):
    """A New Year's rocket along -Y with its nose in front, starting at `loc`."""
    with m.at(loc):
        nose = length * 0.32
        m.rod((0, 0, 0), (0, nose - length, 0), length * 0.13, body, seg=10)
        m.rod((0, nose - length, 0), (0, -length, 0), length * 0.18, tip, 0.0, seg=10)
        for share in (0.2, 0.42):
            m.rod((0, -length * share, 0), (0, -length * (share + 0.09), 0), length * 0.137, "white", seg=10)
        if stick:
            m.rod((0.0, -length * 0.4, -length * 0.15), (0.0, stick, -length * 0.15), 0.012, "straw", seg=5)


def weapon_minigun():
    m = Model("weapon_minigun")
    with m.at(WEAPON):
        minigun_housing(m)
    ammo_belt(m)
    # They turn while the gun spins up.
    with m.part("barrels", WEAPON):
        minigun_barrels(m)
    return m


def weapon_shotgun():
    """Grandpa's double-barreled hunting gun. The deer never stood a chance, the neighbors barely."""
    m = Model("weapon_shotgun")
    with m.at(WEAPON):
        for side in (-1, 1):
            x = side * 0.068
            with m.at((x, 0, 0.03)):
                pipe(m, -0.08, -1.02, 0.066, 0.02, "gunmetal", 12)
                m.rod((0, -0.94, 0), (0, -0.99, 0), 0.078, "metal", seg=12)
            # Hammers like the ears of a dog.
            m.rod((x, 0.0, 0.08), (x, 0.07, 0.17), 0.018, "metal", seg=5)
            m.ball(0.028, (x, 0.07, 0.17), "metal", sub=1)
            # Spare shells.
            for i in range(4):
                y = -0.16 - i * 0.085
                m.rod((side * 0.15, y, -0.03), (side * 0.15, y, 0.09), 0.034, "red", seg=8)
                m.rod((side * 0.15, y, 0.09), (side * 0.15, y, 0.125), 0.036, "brass", seg=8)
            m.box((0.03, 0.36, 0.06), (side * 0.165, -0.29, 0.02), "timber", bevel=0.01)
        m.box((0.24, 0.22, 0.17), (0, 0.0, 0.0), "brass", bevel=0.03)
        m.box((0.23, 0.5, 0.09), (0, -0.36, -0.06), "wood", bevel=0.03)
        m.box((0.03, 0.9, 0.025), (0, -0.55, 0.09), "metal", bevel=0.0)
        m.ball(0.022, (0, -0.98, 0.115), "mail", sub=1)
        # The stock, sawn off so that it fits onto the rollator.
        m.prism([(-0.1, 0.06), (0.24, 0.02), (0.3, -0.13), (0.22, -0.16), (-0.1, -0.07)], 0.12, (0, 0.17, 0), "wood", (0, 0, math.pi / 2), 0.02)
        m.box((0.13, 0.03, 0.17), (0, 0.46, -0.06), "red", (-0.35, 0, 0), 0.01)
        m.rod((0, 0.05, -0.09), (0, 0.05, -0.17), 0.02, "gunmetal", seg=5)
    return m


def weapon_fireworks():
    """A drainpipe, a lighter, and the leftovers of forty New Year's Eves."""
    m = Model("weapon_fireworks", seed=5)
    with m.at(WEAPON):
        pipe(m, 0.16, -0.78, 0.15, 0.025, "metal")
        for y in (0.13, -0.3, -0.7):
            m.rod((0, y, 0), (0, y - 0.07, 0), 0.172, "gunmetal", seg=16, bevel=0.01)
        for y in (-0.06, -0.5):
            m.rod((0, y, 0), (0, y - 0.09, 0), 0.158, "mail", seg=16)
        # The bend that used to lead into the gutter.
        m.cable([(0, 0.1, 0), (0, 0.24, 0.0), (0, 0.31, -0.07), (0, 0.33, -0.2)], 0.13, "metal", seg=12)
        firework(m, (0, -0.52, 0), 0.58, "red", "mail")
        for x, z, body, tip, y in ((-0.14, 0.19, "bus_blue", "red", -0.02), (0.0, 0.25, "cross", "mail", -0.12), (0.14, 0.19, "hoodie", "bus_blue", 0.02)):
            firework(m, (x, y, z), 0.52, body, tip, 0.3)
        m.box((0.44, 0.07, 0.03), (0, -0.24, 0.32), "rubber", bevel=0.01)
        for side in (-1, 1):
            m.box((0.03, 0.07, 0.2), (side * 0.215, -0.24, 0.22), "rubber", bevel=0.01)
        # The lighter, always on.
        m.box((0.05, 0.08, 0.13), (0.2, 0.1, 0.02), "red", bevel=0.012)
        m.ball(0.04, (0.2, 0.1, 0.13), "flash", (0.8, 0.8, 1.7), sub=1)
    return m


def ball(m, radius, loc, color, turn=0.0):
    """A bowling ball with three finger holes that look up and to the front."""
    with m.at(loc, (0.5, 0, turn)):
        m.ball(radius, (0, 0, 0), color, sub=3 if radius > 0.3 else 2)
        for x, y in ((-0.16, -0.12), (0.16, -0.12), (0.0, 0.26)):
            z = math.sqrt(1 - x * x - y * y)
            m.rod([radius * 0.9 * v for v in (x, y, z)], [radius * 1.015 * v for v in (x, y, z)], radius * 0.12, "rubber", seg=8)


def weapon_bowling():
    """Pipes of a walking frame, a pressure cooker, and sixteen pounds of league experience."""
    m = Model("weapon_bowling", seed=6)
    with m.at(WEAPON):
        pipe(m, -0.06, -0.98, 0.265, 0.03, "slipper", 18)
        for y in (-0.12, -0.55, -0.9):
            m.rod((0, y, 0), (0, y - 0.06, 0), 0.288, "metal", seg=18, bevel=0.01)
        # The pressure cooker at the back.
        m.rod((0, 0.13, 0), (0, -0.08, 0), 0.24, "metal", 0.28, seg=18, bevel=0.03)
        m.rod((0, 0.17, 0), (0, 0.13, 0), 0.1, "rubber", seg=10)
        with m.at((0.2, 0.05, 0.2), (0.4, 0.5, 0)):
            m.rod((0, 0, -0.06), (0, 0, 0.05), 0.075, "white", seg=12)
            m.box((0.015, 0.075, 0.012), (0, 0.02, 0.056), "red", (0, 0, 0.7), 0.0)
        ball(m, 0.225, (0, -0.86, 0), "neck_purple")
        # The frame around it still has its handles and one tennis ball.
        for side in (-1, 1):
            m.tube([(side * 0.2, 0.1, 0.24), (side * 0.2, -0.72, 0.24)], 0.026, "metal")
            m.rod((side * 0.2, 0.18, 0.24), (side * 0.2, 0.02, 0.24), 0.04, "rubber", seg=8)
        m.ball(0.06, (0.2, -0.76, 0.24), "cabbage", sub=1)
        m.rod((-0.2, -0.72, 0.24), (0.2, -0.72, 0.24), 0.026, "metal", seg=6)
        # The next ones wait on top.
        ball(m, 0.185, (0, -0.52, 0.42), "bus_blue", 0.6)
        ball(m, 0.185, (0, -0.15, 0.42), "carrot", -0.4)
    return m


def weapon_washer():
    """For driveways, garden walls, and now this."""
    m = Model("weapon_washer", seed=7)
    with m.at(WEAPON):
        m.box((0.36, 0.46, 0.32), (0, 0.0, 0.0), "mail", bevel=0.06, taper=0.88)
        m.box((0.38, 0.14, 0.34), (0, 0.06, 0.0), "rubber", bevel=0.03, taper=0.9)
        m.box((0.24, 0.05, 0.14), (0, -0.235, 0.0), "rubber", bevel=0.01)
        # Holy water, thirty liters of it.
        m.rod((-0.17, -0.02, 0.27), (0.17, -0.02, 0.27), 0.155, "bus_blue", seg=14, bevel=0.03)
        for x in (-0.09, 0.09):
            m.rod((x - 0.02, -0.02, 0.27), (x + 0.02, -0.02, 0.27), 0.163, "white", seg=14)
        m.rod((0.0, -0.02, 0.41), (0.0, -0.02, 0.47), 0.05, "red", seg=8)
        # Hose in a loop, trigger, and the lance.
        m.cable([(0.16, 0.08, -0.04), (0.33, 0.06, 0.02), (0.36, -0.14, 0.12), (0.27, -0.3, 0.14), (0.13, -0.36, 0.06), (0.03, -0.42, 0.02)], 0.032, "rubber", seg=7)
        m.box((0.1, 0.3, 0.12), (0, -0.46, 0.0), "rubber", bevel=0.025)
        m.box((0.06, 0.09, 0.14), (0, -0.4, -0.1), "mail", (0.3, 0, 0), 0.015)
        m.rod((0, -0.58, 0), (0, -0.96, 0), 0.032, "metal", seg=8)
        m.rod((0, -0.66, 0), (0, -0.8, 0), 0.05, "mail", seg=8, bevel=0.01)
        m.rod((0, -0.92, 0), (0, -1.0, 0), 0.05, "rubber", 0.075, seg=10)
        m.rod((0, -1.0, 0), (0, -1.05, 0), 0.075, "red", seg=10, bevel=0.01)
        m.rod((0, -1.05, 0), (0, -1.06, 0), 0.035, "jet", seg=8)
        m.box((0.05, 0.06, 0.13), (0, -0.88, 0.05), "rubber", bevel=0.012)
    return m


def bowling_ball():
    m = Model("bowling_ball")
    ball(m, 0.35, (0, 0, 0), "neck_purple")
    # A stripe, so that everyone can see it roll.
    m.turned([(0.33, -0.05), (0.353, -0.04), (0.353, 0.04), (0.33, 0.05)], (0, 0, 0), "mail", seg=20, rot=(0, math.pi / 2, 0))
    return m


def rocket():
    """Centered on its middle, flying along -Y, with a burning tail."""
    m = Model("rocket")
    firework(m, (0, 0.2, 0), 0.62, "red", "mail", 0.42)
    m.rod((0, 0.2, 0), (0, 0.42, 0), 0.085, "flash", 0.0, seg=6)
    m.rod((0, 0.2, 0), (0, 0.3, 0), 0.05, "flash_core", 0.0, seg=6)
    return m


def water():
    """A piece of the jet, as long as the gap to the next one."""
    m = Model("water", seed=8)
    m.cable([(0, 0, 0), (0, -0.25, 0), (0, -0.75, 0), (0, -1.15, 0), (0, -1.3, 0)], [0.025, 0.07, 0.1, 0.085, 0.02], "jet", seg=7)
    m.cable([(0, -0.35, 0.07), (0, -0.7, 0.085), (0, -1.05, 0.075)], [0.02, 0.05, 0.02], "white", seg=5)
    for _ in range(7):
        angle = m.random.uniform(0, math.tau)
        reach = m.random.uniform(0.11, 0.2)
        m.ball(m.random.uniform(0.02, 0.045), (reach * math.cos(angle), m.random.uniform(-1.2, -0.1), reach * math.sin(angle)), "jet", (1, 1.8, 1), sub=1)
    return m


ALL = [weapon_minigun, weapon_shotgun, weapon_fireworks, weapon_bowling, weapon_washer, bowling_ball, rocket, water]
