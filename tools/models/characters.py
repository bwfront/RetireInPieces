"""Pensioners, their weapons, and the monsters."""

import math

from kit import Model

# Where the weapons sit in the hands. The muzzle is about one meter in front of it.
WEAPON = (0, -0.38, 0.95)


def head(m, loc, tilt=0.0):
    """A big head with a big nose: faces must read from a camera high above."""
    with m.at(loc, (tilt, 0, 0)):
        m.ball(0.2, (0, 0, 0), "skin", (0.95, 1.0, 1.1))
        m.ball(0.12, (0, -0.1, -0.12), "skin", (1.15, 0.9, 0.8))
        m.ball(0.065, (0, -0.215, -0.02), "skin_red", (0.9, 1.1, 1.0))
        for side in (-1, 1):
            m.ball(0.055, (side * 0.195, 0.01, -0.01), "skin_red", (0.5, 0.9, 1.3), sub=1)
            m.ball(0.036, (side * 0.082, -0.182, 0.055), "white", sub=1)
            m.ball(0.017, (side * 0.08, -0.217, 0.055), "rubber", sub=1)
            m.ring((side * 0.085, -0.215, 0.055), 0.068, 0.01, "gunmetal", seg=10)
            m.rod((side * 0.15, -0.21, 0.06), (side * 0.2, 0.02, 0.05), 0.008, "gunmetal", seg=5)
        m.rod((-0.02, -0.225, 0.06), (0.02, -0.225, 0.06), 0.008, "gunmetal", seg=5)


def arm(m, side, color, shoulder, elbow, hand):
    def mirrored(point):
        return (point[0] * side, point[1], point[2])

    m.ball(0.105, mirrored(shoulder), color)
    m.rod(mirrored(shoulder), mirrored(elbow), 0.095, color, 0.08)
    m.ball(0.08, mirrored(elbow), color)
    m.rod(mirrored(elbow), mirrored(hand), 0.08, color, 0.06)
    m.ball(0.066, mirrored(hand), "skin")


def slippers(m, y, spread=0.13):
    for side in (-1, 1):
        m.box((0.17, 0.33, 0.035), (side * spread, y - 0.05, 0.02), "cream", bevel=0.01)
        m.ball(0.1, (side * spread, y - 0.1, 0.07), "slipper", (0.85, 1.35, 0.7))
        m.ball(0.035, (side * spread, y - 0.2, 0.135), "white", sub=1)


def minigun_housing(m):
    m.rod((0, 0.2, 0), (0, -0.2, 0), 0.14, "gunmetal", seg=12, bevel=0.02)
    m.rod((0, 0.28, 0), (0, 0.2, 0), 0.09, "red", seg=12, bevel=0.01)
    m.box((0.12, 0.26, 0.1), (0, 0.02, 0.16), "army")


def minigun_barrels(m):
    """Around the Y axis."""
    for i in range(6):
        angle = i * math.tau / 6
        x, z = 0.075 * math.cos(angle), 0.075 * math.sin(angle)
        m.rod((x, -0.18, z), (x, -0.95, z), 0.024, "metal", seg=6)
        m.rod((x, -0.95, z), (x, -1.0, z), 0.032, "gunmetal", seg=6)
    for y in (-0.42, -0.85):
        m.rod((0, y, 0), (0, y - 0.04, 0), 0.12, "gunmetal", seg=12, bevel=0.01)


def minigun(m):
    """Barrels along -Y, centered on the housing."""
    minigun_housing(m)
    minigun_barrels(m)


def ammo_belt(m):
    """From the basket of the rollator to the minigun above it."""
    for i in range(9):
        t = i / 8
        angle = math.pi * t
        x, z = 0.17 + 0.09 * math.sin(angle), 0.67 + 0.26 * t
        m.box((0.05, 0.12, 0.022), (x, -0.36, z), "brass", (0, angle - math.pi / 2, 0), bevel=0.006)


def rollator_wheel(m):
    """Around its axle."""
    m.rod((-0.03, 0, 0), (0.03, 0, 0), 0.13, "rubber", seg=14, bevel=0.015)
    m.rod((-0.037, 0, 0), (0.037, 0, 0), 0.06, "brass", seg=8)


def rollator_frame(m):
    for side in (-1, 1):
        x = side * 0.3
        m.tube([(x, 0.1, 0.99), (x, -0.08, 0.99), (x, -0.2, 0.86), (x, -0.62, 0.14)], 0.022, "metal")
        m.tube([(x, -0.2, 0.86), (x, 0.0, 0.14)], 0.022, "metal")
        m.tube([(x, -0.06, 0.4), (x, -0.47, 0.4)], 0.018, "metal")
        m.rod((x, 0.12, 0.99), (x, -0.04, 0.99), 0.034, "rubber", seg=8, bevel=0.008)
        m.rod((x, 0.06, 0.94), (x, -0.08, 0.95), 0.01, "red", seg=5)
    for y, z in ((-0.2, 0.86), (-0.47, 0.4), (-0.06, 0.4)):
        m.rod((-0.3, y, z), (0.3, y, z), 0.018, "metal", seg=6)
    # Shopping basket full of ammunition.
    m.box((0.48, 0.34, 0.24), (0, -0.3, 0.52), "army", bevel=0.02)
    m.box((0.5, 0.36, 0.05), (0, -0.3, 0.65), "gunmetal", bevel=0.01)
    m.box((0.2, 0.01, 0.12), (0, -0.475, 0.52), "mail", bevel=0.0)
    m.rod((0, -0.34, 0.64), (0, -0.34, 0.86), 0.05, "gunmetal", seg=8)
    # Bicycle bell and safety flag: rules are rules.
    m.ball(0.04, (-0.3, -0.13, 1.02), "brass", sub=1)
    m.rod((0.3, -0.02, 0.4), (0.33, 0.12, 1.95), 0.008, "white", seg=5)
    m.prism([(0, 0), (0.34, 0.1), (0, 0.2)], 0.012, (0.33, 0.115, 1.74), "red")


def rollator(m, armed=True):
    rollator_frame(m)
    for x in (-0.3, 0.3):
        for y in (-0.62, 0.0):
            with m.at((x, y, 0.13)):
                rollator_wheel(m)
    if armed:
        with m.at(WEAPON):
            minigun(m)
        ammo_belt(m)


def grandfather(name, armed):
    m = Model(name)
    rollator(m, armed)
    slippers(m, 0.42)
    for side in (-1, 1):
        m.rod((side * 0.13, 0.42, 0.08), (side * 0.12, 0.42, 0.74), 0.085, "trousers", 0.13)
    m.ball(0.23, (0, 0.4, 0.78), "trousers", (1.05, 0.9, 0.7))
    with m.at((0, 0.42, 0.8), (0.3, 0, 0)):
        m.box((0.52, 0.36, 0.56), (0, 0, 0.28), "cardigan", bevel=0.08, taper=0.88)
        m.ball(0.23, (0, -0.07, 0.17), "cardigan", (1.05, 0.85, 0.95))
        m.prism([(-0.1, 0.56), (0.1, 0.56), (0, 0.27)], 0.03, (0, -0.165, 0), "white")
        for z in (0.06, 0.15, 0.24):
            m.ball(0.02, (0, -0.265 + abs(z - 0.15) * 0.12, z), "brass", sub=1)
        for side in (-1, 1):
            m.prism([(0, 0), (side * 0.08, 0.03), (side * 0.08, -0.03)], 0.03, (0, -0.19, 0.53), "red")
        # A medal for forty-five years of contributions.
        m.box((0.05, 0.02, 0.07), (0.15, -0.17, 0.42), "red", bevel=0.0)
        m.rod((0.15, -0.165, 0.36), (0.15, -0.19, 0.36), 0.035, "brass", seg=8)
        m.rod((0, 0, 0.5), (0, -0.02, 0.66), 0.08, "skin")
    for side in (-1, 1):
        arm(m, side, "cardigan", (0.27, 0.27, 1.27), (0.42, 0.24, 1.02), (0.3, 0.05, 1.02))
    head(m, (0, 0.12, 1.55), 0.1)
    with m.at((0, 0.12, 1.55), (0.1, 0, 0)):
        for side in (-1, 1):
            m.ball(0.075, (side * 0.065, -0.2, -0.085), "hair", (1.2, 0.6, 0.55), rot=(0, side * 0.35, 0))
            m.box((0.11, 0.04, 0.035), (side * 0.085, -0.215, 0.14), "hair", (0, side * 0.35, 0), 0.01)
            m.ball(0.08, (side * 0.165, 0.07, 0.02), "hair", (0.7, 1.2, 1.2), sub=1)
        m.ball(0.12, (0, 0.13, 0.0), "hair", (1.2, 0.7, 1.0))
        m.ball(0.225, (0, 0.0, 0.17), "cap", (1.02, 1.12, 0.42))
        m.box((0.3, 0.16, 0.025), (0, -0.25, 0.14), "cap", (0.2, 0, 0), 0.01)
        m.ball(0.025, (0, 0.0, 0.265), "cap", sub=1)
        m.rod((0.06, -0.2, -0.125), (0.13, -0.33, -0.14), 0.013, "white", seg=6)
        m.ball(0.017, (0.13, -0.335, -0.14), "headlight", sub=1)
    return m


def opa():
    return grandfather("opa", True)


def opa_bare():
    """The rollator is ready for any weapon of weapons.py."""
    return grandfather("opa_bare", False)


def grandmother_body(m):
    slippers(m, 0.0, 0.11)
    for side in (-1, 1):
        m.rod((side * 0.11, 0.0, 0.08), (side * 0.1, 0.0, 0.5), 0.06, "skin")
    m.rod((0, 0, 0.3), (0, 0, 0.88), 0.34, "skirt", 0.2, seg=12, bevel=0.03)
    with m.at((0, 0, 0.8), (0.18, 0, 0)):
        m.box((0.48, 0.34, 0.5), (0, 0, 0.25), "cardigan_oma", bevel=0.08, taper=0.85)
        m.ball(0.2, (0, -0.07, 0.28), "cardigan_oma", (1.15, 0.8, 0.7))
        for i in range(7):
            angle = math.pi * (i / 6)
            m.ball(0.026, (0.12 * math.cos(angle), -0.19, 0.5 - 0.09 * math.sin(angle)), "white", sub=1)
        m.rod((0, 0, 0.45), (0, -0.01, 0.6), 0.07, "skin")


def grandmother_head(m):
    head(m, (0, -0.1, 1.5))
    with m.at((0, -0.1, 1.5)):
        m.ball(0.215, (0, 0.05, 0.07), "hair", (1.05, 1.0, 1.0), jitter=0.05)
        m.ball(0.11, (0, 0.1, 0.29), "hair", jitter=0.05)
        m.rod((-0.17, 0.12, 0.27), (0.17, 0.08, 0.33), 0.01, "red", seg=5)
        m.box((0.1, 0.02, 0.025), (0, -0.2, -0.12), "red", bevel=0.008)


def handbag(m):
    """With grenades."""
    m.box((0.3, 0.14, 0.2), (0.36, 0.08, 0.66), "red", bevel=0.03, taper=0.8)
    m.ring((0.36, 0.08, 0.79), 0.09, 0.012, "brass", seg=10)
    for x in (0.3, 0.41):
        m.ball(0.05, (x, 0.08, 0.78), "army", (0.9, 0.9, 1.15), sub=1)


def oma():
    m = Model("oma")
    grandmother_body(m)
    arm(m, -1, "cardigan_oma", (0.25, -0.08, 1.2), (0.36, -0.12, 0.95), (0.16, -0.42, 1.02))
    arm(m, 1, "cardigan_oma", (0.25, -0.08, 1.2), (0.38, -0.02, 0.95), (0.2, -0.2, 0.96))
    grandmother_head(m)
    # A crutch that fires in both barrels.
    with m.at((0.04, -0.42, 1.02), (0.0, 0, -0.12)):
        for x in (-0.035, 0.035):
            m.rod((x, 0.1, 0), (x, -0.72, 0), 0.032, "gunmetal", seg=8)
        m.box((0.13, 0.4, 0.07), (0, 0.2, -0.03), "wood", bevel=0.02)
        m.rod((0, 0.36, -0.03), (0, 0.62, -0.06), 0.028, "metal", seg=8)
        m.ring((0, 0.68, -0.06), 0.08, 0.022, "metal", seg=8)
        m.rod((0, 0.05, -0.05), (0, 0.05, -0.18), 0.025, "rubber", seg=6)
    handbag(m)
    return m


def oma_bare():
    """Both hands are ready for any weapon of weapons.py."""
    m = Model("oma_bare")
    # She stands further back, because the weapons are bigger than her crutch.
    with m.at((0, 0.3, 0)):
        grandmother_body(m)
        grandmother_head(m)
        handbag(m)
    arm(m, -1, "cardigan_oma", (0.25, 0.22, 1.2), (0.4, 0.0, 0.95), (0.14, -0.42, 0.88))
    arm(m, 1, "cardigan_oma", (0.25, 0.22, 1.2), (0.42, 0.22, 0.94), (0.16, -0.12, 0.92))
    # The strap of the handbag she no longer needs both hands for.
    m.cable([(-0.12, -0.3, 0.98), (-0.2, -0.02, 1.16), (-0.17, 0.12, 1.33), (-0.05, 0.36, 1.3), (0.16, 0.42, 1.0)], 0.026, "timber", seg=6)
    return m


def flash():
    m = Model("flash", seed=4)
    m.rod((0, 0, 0), (0, -0.75, 0), 0.13, "flash", 0.0, seg=6)
    m.rod((0, 0, 0), (0, -0.4, 0), 0.09, "flash_core", 0.0, seg=6)
    for i in range(6):
        angle = i * math.tau / 6 + 0.3
        reach = m.random.uniform(0.2, 0.36)
        tip = (reach * math.cos(angle), -0.22, reach * math.sin(angle))
        m.rod((0, 0, 0), tip, 0.05, "flash", 0.0, seg=5)
    return m


def tracer():
    m = Model("tracer")
    m.rod((0, 0, 0), (0, -1.6, 0), 0.02, "flash_core", 0.035, seg=5)
    return m


def scooter_parts(m):
    m.box((0.26, 0.78, 0.1), (0, 0.1, 0.16), "scooter", bevel=0.02)
    m.box((0.2, 0.62, 0.02), (0, 0.12, 0.215), "rubber", bevel=0.0)
    for y in (-0.42, 0.55):
        m.rod((-0.03, y, 0.12), (0.03, y, 0.12), 0.12, "rubber", seg=12, bevel=0.01)
        m.rod((-0.036, y, 0.12), (0.036, y, 0.12), 0.05, "scooter", seg=8)
    m.rod((0, -0.42, 0.16), (0, -0.24, 1.08), 0.055, "scooter", seg=8)
    m.rod((-0.32, -0.24, 1.1), (0.32, -0.24, 1.1), 0.03, "gunmetal", seg=6)
    for side in (-1, 1):
        m.rod((side * 0.18, -0.24, 1.1), (side * 0.36, -0.24, 1.1), 0.045, "rubber", seg=6)
        m.ball(0.075, (side * 0.085, -0.36, 0.97), "headlight", sub=1)
        m.box((0.13, 0.05, 0.035), (side * 0.08, -0.38, 1.055), "gunmetal", (0, side * 0.45, 0), 0.008)
    m.box((0.36, 0.13, 0.26), (0, -0.29, 0.97), "scooter", bevel=0.03)
    # Teeth on the front mudguard.
    m.box((0.12, 0.2, 0.05), (0, -0.47, 0.29), "scooter", (0.35, 0, 0), 0.01)
    for i in range(4):
        x = -0.045 + i * 0.03
        m.rod((x, -0.57, 0.27), (x, -0.58, 0.2), 0.015, "white", 0.0, seg=4)


def scooter():
    """Horde enemy: a rental scooter that has had enough."""
    m = Model("scooter")
    scooter_parts(m)
    return m


def feather(m, root, yaw, pitch, length, width, color):
    with m.at(root, (0, pitch, yaw)):
        half = width / 2
        outline = [(0, -half * 0.5), (length * 0.3, -half), (length * 0.88, -half * 0.8),
                   (length, 0), (length * 0.88, half * 0.8), (length * 0.3, half), (0, half * 0.5)]
        m.prism(outline, 0.45, (0, 0, 0), color, (math.pi / 2, 0, 0), bevel=0.12)


def wing(m, side):
    """Raised wing: three layers of feathers along a bent arm."""
    joints = [(9.0, -7.0, 37.0), (22.0, -10.0, 49.0), (37.0, -5.0, 57.0), (47.0, 3.0, 60.0)]

    def along(t):
        scaled = min(t, 0.9999) * (len(joints) - 1)
        i = int(scaled)
        a, b, k = joints[i], joints[i + 1], scaled - i
        return [a[n] + (b[n] - a[n]) * k for n in range(3)]

    layers = (
        (17, 23.0, 5.4, 0.0, lambda t: "feather_dark"),
        (15, 15.5, 5.2, 0.7, lambda t: "feather" if t > 0.5 else "feather_light"),
        (13, 8.5, 5.4, 1.4, lambda t: "feather_light"),
    )
    with m.at(scale=(side, 1, 1)):
        for count, length, width, lift, color in layers:
            for i in range(count):
                t = i / (count - 1)
                x, y, z = along(t)
                # Feathers point backwards near the body and outwards at the tip.
                yaw = math.radians(95 - 78 * t**1.3)
                reach = length * (0.8 + 0.5 * t) * (1 + m.random.uniform(-0.04, 0.04))
                pitch = math.radians(14 - 30 * t)
                feather(m, (x, y, z + lift - i * 0.02), yaw, pitch, reach, width, color(t))
        for i, (a, b) in enumerate(zip(joints, joints[1:])):
            thick = 3.0 - i * 0.7
            m.rod(a, b, thick, "feather_light", thick - 0.7, seg=8)
            m.ball(thick - 0.6, b, "feather_light", sub=1)


def pigeon():
    """The first boss: about 60 meters tall, facing -Y, feet at the origin."""
    m = Model("pigeon", seed=7)
    shimmer = ("neck_green", "neck_green", "neck_purple", "feather_dark")
    violet = ("neck_purple", "neck_purple", "neck_green", "feather")
    grey = ("feather", "feather", "feather_light")
    spots = m.loft([
        (25, 23.5, 3.0, 1.6, "feather"), (19, 25.0, 6.5, 4.5, "feather"),
        (12, 27.0, 10.0, 8.2, grey), (4, 28.6, 12.4, 11.2, grey),
        (-4, 30.5, 12.8, 12.2, grey), (-11, 34.0, 11.6, 11.4, grey),
        (-16.5, 38.5, 9.3, 9.2, violet), (-20.5, 42.6, 7.4, 7.4, shimmer),
        (-23.5, 46.4, 6.1, 6.2, shimmer), (-26, 49.6, 5.6, 5.8, "feather_dark"),
    ], seg=18, jitter=0.02)
    for point, normal, tangent, color in spots:
        if -24 < point.y < 16:
            size = 3.4 if point.y > -14 else 2.5
            shade = color if m.random.random() < 0.8 else "feather_light"
            m.plume(point + normal * 0.05, normal, tangent, size * m.random.uniform(0.9, 1.25), size, shade)
    # The head looks down at its food.
    with m.at((0, -29.5, 51.5), (0.62, 0, 0)):
        m.ball(6.6, (0, 0, 0), "feather_dark", (0.95, 1.12, 0.95), jitter=0.015)
        m.rod((0, -5.4, 0.4), (0, -13.0, -1.2), 2.5, "beak", 0.3, seg=8)
        m.rod((0, -13.0, -1.2), (0, -14.0, -2.8), 0.6, "beak", 0.1, seg=6)
        m.rod((0, -4.8, -2.2), (0, -10.6, -6.4), 1.9, "beak", 0.3, seg=8)
        m.rod((0, -4.9, -1.2), (0, -9.4, -4.0), 1.0, "claw", 0.4, seg=6)
        for side in (-1, 1):
            m.ball(1.7, (side * 1.15, -6.6, 1.9), "white", (0.9, 1.4, 0.8), sub=1)
            m.ball(2.5, (side * 4.0, -4.6, 2.1), "white", (0.85, 0.7, 1), rot=(0, 0, side * 0.75))
            m.ball(2.0, (side * 4.35, -5.2, 2.0), "eye", (0.85, 0.6, 1), rot=(0, 0, side * 0.75))
            m.ball(0.85, (side * 4.75, -6.15, 1.8), "rubber", (0.9, 0.6, 1), rot=(0, 0, side * 0.75))
            m.box((5.0, 2.2, 1.3), (side * 3.7, -5.9, 4.0), "feather_dark", (0.0, side * -0.45, side * 0.6), 0.35)
        # A tuft that has seen better days.
        for i in range(4):
            m.rod(((i - 1.5) * 0.9, 1.0, 5.6), ((i - 1.5) * 1.9, 3.5, 9.0 - abs(i - 1.5)), 0.7, "feather", 0.1, seg=5)
    for i in range(9):
        spread = (i - 4) / 4
        feather(m, (spread * 2.4, 22, 24.2 - abs(spread) * 0.6), math.pi / 2 - spread * 0.55, 0.12,
                19 - abs(spread) * 2, 4.4, "feather_dark" if i % 2 else "feather")
    for side in (-1, 1):
        wing(m, side)
        # The left leg steps forward onto the street.
        y = -7.0 if side < 0 else 4.0
        x = side * 6.0
        m.ball(5.2, (x, 0 + y * 0.3, 20.5), "feather_light", (0.9, 1.05, 1.35), jitter=0.03)
        m.rod((x, y * 0.4, 15.5), (x, y + 1.0, 8.5), 2.1, "claw", 1.6, seg=8)
        m.ball(1.85, (x, y + 1.0, 8.5), "claw", sub=1)
        m.rod((x, y + 1.0, 8.5), (x, y, 1.4), 1.5, "claw", 1.4, seg=8)
        for angle, reach in ((-0.6, 7.5), (0.0, 9.0), (0.6, 7.5), (math.pi, 5.0)):
            dx, dy = math.sin(angle), -math.cos(angle)
            knuckle = (x + dx * reach * 0.55, y + dy * reach * 0.55, 1.5)
            tip = (x + dx * reach, y + dy * reach, 0.8)
            m.rod((x, y, 1.5), knuckle, 1.35, "claw", 1.2, seg=8)
            m.ball(1.3, knuckle, "claw", sub=1)
            m.rod(knuckle, tip, 1.15, "claw", 0.8, seg=8)
            m.rod(tip, (x + dx * (reach + 2.2), y + dy * (reach + 2.2), 0.05), 0.75, "beak", 0.05, seg=6)
    return m


ALL = [opa, opa_bare, oma, oma_bare, flash, tracer, scooter, pigeon]
