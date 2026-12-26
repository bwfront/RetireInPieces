"""Things to find, carry, throw, and ride: the bus, loot, the bomb, and telephones."""

import math

from kit import Model


def receiver(m, body="red", inlay="slipper", seg=10, holes=True):
    """An old telephone receiver of length 1 along X. The back arches up, both ends point down."""
    path = [(-0.4, 0, 0.03), (-0.33, 0, 0.13), (-0.2, 0, 0.19), (0, 0, 0.215), (0.2, 0, 0.19), (0.33, 0, 0.13), (0.4, 0, 0.03)]
    m.cable(path, [0.09, 0.085, 0.068, 0.062, 0.068, 0.085, 0.09], body, seg=8)
    for side in (-1, 1):
        with m.at((side * 0.385, 0, 0.0), (0, side * 0.2, 0)):
            m.turned([(0.06, 0.09), (0.125, 0.045), (0.145, -0.03), (0.145, -0.075), (0.12, -0.1, inlay), (0.09, -0.085)],
                     (0, 0, 0), body, seg=seg)
            if holes:
                for i in range(5):
                    angle = i * math.tau / 5
                    m.rod((0.052 * math.cos(angle), 0.052 * math.sin(angle), -0.08),
                          (0.052 * math.cos(angle), 0.052 * math.sin(angle), -0.092), 0.014, "rubber", seg=5)


def curl(start, end, turns, radius, steps=7, sag=0.0):
    """Points of a curly cord between two points; it may sag in the middle."""
    count = turns * steps
    points = []
    along = [e - s for s, e in zip(start, end)]
    flat = math.hypot(along[0], along[1]) or 1.0
    across = (-along[1] / flat, along[0] / flat)
    for i in range(count + 1):
        t, angle = i / count, i * math.tau / steps
        x, y, z = (s + a * t for s, a in zip(start, along))
        wide = radius * math.cos(angle)
        points.append((x + across[0] * wide, y + across[1] * wide,
                       z + radius * math.sin(angle) - sag * 4 * t * (1 - t)))
    return points


def sunset(m, size, color="roof", rays=7, depth=0.03):
    """The emblem of Operation Sunset on a plane that faces -Y: half a sun above the horizon."""
    half = [(size * 0.55 * math.cos(math.pi * i / 10), size * 0.55 * math.sin(math.pi * i / 10)) for i in range(11)]
    m.prism(half, depth, (0, 0, 0), color)
    for i in range(rays):
        angle = math.pi * (i + 0.5) / rays
        m.box((size * 0.28, depth, size * 0.07), (size * 0.8 * math.cos(angle), 0, size * 0.8 * math.sin(angle)),
              color, (0, -angle, 0), 0.0)
    m.box((size * 2.0, depth, size * 0.09), (0, 0, -size * 0.1), color, bevel=0.0)


def phone():
    m = Model("phone", 41)
    with m.at((0, 0, 0.045), (0, 0, math.pi / 2), 0.35):
        receiver(m)
    # The cord was torn out in anger.
    cord = curl((0.02, -0.15, 0.03), (0.09, 0.16, 0.03), 7, 0.017)
    m.cable([(0, -0.165, 0.045), *cord, (0.075, 0.2, 0.02)], 0.0065, "rubber", seg=4)
    return m


def crate_body(m):
    m.box((0.94, 0.94, 0.78), (0, 0, 0.44), "army", bevel=0.02)
    for x in (-1, 1):
        for y in (-1, 1):
            m.box((0.13, 0.13, 0.84), (x * 0.43, y * 0.43, 0.43), "cap", bevel=0.02)
        m.box((0.76, 0.1, 0.05), (0, x * 0.3, 0.025), "timber", bevel=0.01)
        # Handles, because the state thinks of everything but wheels.
        m.box((0.04, 0.34, 0.06), (x * 0.49, 0, 0.6), "rubber", bevel=0.015)
    for turn in range(4):
        with m.at(rot=(0, 0, turn * math.pi / 2)):
            for z in (0.1, 0.78):
                m.box((0.76, 0.05, 0.11), (0, -0.47, z), "cap", bevel=0.015)
            m.box((0.15, 0.02, 0.8), (0, -0.503, 0.44), "red", bevel=0.0)
    with m.at((0, -0.515, 0.42)):
        m.rod((0, 0.02, 0), (0, -0.012, 0), 0.23, "white", seg=18)
        with m.at((0, -0.02, -0.05)):
            sunset(m, 0.19, depth=0.02)


def bow(m, color="red"):
    for side in (-1, 1):
        with m.at(rot=(0, 0, 0.35)):
            loop = [(0, 0, 0.02), (side * 0.12, -0.03, 0.15), (side * 0.27, 0, 0.17), (side * 0.32, 0.02, 0.08), (side * 0.2, 0.02, 0.02), (0, 0, 0.03)]
            for a, b in zip(loop, loop[1:]):
                size, middle = math.dist(a, b), [(p + q) / 2 for p, q in zip(a, b)]
                tilt = -math.atan2(b[2] - a[2], b[0] - a[0])
                m.box((size + 0.02, 0.15, 0.025), middle, color, (0, tilt, 0), 0.006)
            m.box((0.34, 0.12, 0.02), (side * 0.2, -0.2, 0.012), color, (0, 0, side * -0.9), 0.0)
    m.ball(0.065, (0, 0, 0.05), color, (1.1, 1.1, 0.8))


def lid(m):
    """Lid with its underside at z = 0."""
    m.box((1.02, 1.02, 0.09), (0, 0, 0.045), "army", bevel=0.02)
    for side in (-1, 1):
        m.box((0.1, 1.05, 0.06), (side * 0.46, 0, 0.08), "cap", bevel=0.015)
    m.box((0.15, 1.04, 0.02), (0, 0, 0.095), "red", bevel=0.0)
    m.box((1.04, 0.15, 0.02), (0, 0, 0.097), "red", bevel=0.0)
    with m.at((0, 0, 0.1)):
        bow(m)


def crate():
    m = Model("crate", 42)
    crate_body(m)
    with m.at((0, 0, 0.83)):
        lid(m)
    return m


def crate_open():
    m = Model("crate_open", 42)
    crate_body(m)
    # The inside is a shallow well of light and straw.
    m.box((0.8, 0.8, 0.02), (0, 0, 0.836), "timber", bevel=0.0)
    m.box((0.72, 0.72, 0.02), (0, 0, 0.845), "glow", bevel=0.0)
    for turn in range(4):
        with m.at(rot=(0, 0, turn * math.pi / 2)):
            m.box((0.94, 0.08, 0.05), (0, -0.43, 0.855), "cap", bevel=0.012)
    for _ in range(46):
        angle, x = m.random.uniform(0, math.tau), m.random.uniform(-0.3, 0.3)
        y = m.random.choice((-1, 1)) * m.random.uniform(0.16, 0.36)
        x, y = (x, y) if m.random.random() < 0.5 else (y, x)
        dx, dy = 0.13 * math.cos(angle), 0.13 * math.sin(angle)
        m.rod((x - dx, y - dy, 0.86), (x + dx, y + dy, m.random.uniform(0.87, 0.98)), 0.012, "straw", seg=3)
    with m.at((0, 0.55, 0.79), (-1.32, 0, 0)):
        with m.at((0, 0.3, 0)):
            lid(m)
    return m


def dentures(m):
    """Upper and lower teeth, wide open, about 0.2 across, facing -Y."""
    for up in (-1, 1):
        with m.at((0, 0, up * 0.035), (up * -0.32, 0, 0)):
            arch = [(0.085 * math.cos(a), -0.1 * math.sin(a), 0) for a in (math.pi * i / 8 for i in range(9))]
            m.cable([(x, y, up * 0.022) for x, y, _ in arch], 0.026, "gum", seg=6)
            for x, y, _ in arch[1:-1]:
                m.box((0.03, 0.03, 0.045), (x * 1.04, y * 1.04, up * -0.008), "white", bevel=0.006)


def bomb():
    m = Model("bomb", 43)
    # Grandmother's doily keeps the floor clean.
    m.rod((0, 0, 0), (0, 0, 0.015), 0.36, "white", seg=20)
    for i in range(20):
        angle = i * math.tau / 20
        m.rod((0.37 * math.cos(angle), 0.37 * math.sin(angle), 0), (0.37 * math.cos(angle), 0.37 * math.sin(angle), 0.013), 0.05, "white", seg=8)
    spots = [(0, 0)] + [(0.125 * math.cos(i * math.tau / 6), 0.125 * math.sin(i * math.tau / 6)) for i in range(6)]
    for index, (x, y) in enumerate(spots):
        top = 0.56 + 0.03 * (index % 3)
        m.rod((x, y + 0.1, 0.02), (x, y + 0.1, top), 0.062, "red", seg=10, bevel=0.012)
        m.rod((x, y + 0.1, top), (x, y + 0.1, top + 0.015), 0.045, "cream", seg=8)
        m.cable([(x, y + 0.1, top), (x * 0.8, y * 0.8 + 0.1, top + 0.08), (0, 0.06, 0.7)], 0.009, "white", seg=4)
    for z in (0.15, 0.43):
        m.rod((0, 0.1, z), (0, 0.1, z + 0.075), 0.196, "mail", seg=14)
    # Alarm clock in front, two minutes to twelve.
    with m.at((-0.09, -0.17, 0.27), (-0.35, 0, -0.1)):
        m.rod((0, 0.07, 0), (0, -0.05, 0), 0.175, "brass", seg=18, bevel=0.015)
        m.rod((0, -0.045, 0), (0, -0.06, 0), 0.145, "white", seg=18)
        m.box((0.02, 0.012, 0.11), (-0.008, -0.065, 0.05), "rubber", (0, -0.14, 0), 0.0)
        m.box((0.026, 0.012, 0.08), (-0.006, -0.068, 0.035), "rubber", (0, -0.05, 0), 0.0)
        for i in range(12):
            angle = i * math.tau / 12
            m.box((0.012, 0.01, 0.03), (0.12 * math.sin(angle), -0.062, 0.12 * math.cos(angle)), "red" if i == 0 else "gunmetal", (0, angle, 0), 0.0)
        for side in (-1, 1):
            m.rod((side * 0.08, 0.01, 0.15), (side * 0.1, 0.01, 0.2), 0.012, "gunmetal", seg=5)
            m.ball(0.075, (side * 0.105, 0.01, 0.215), "brass", (1, 1, 0.75), rot=(0, side * 0.5, 0))
            m.rod((side * 0.09, 0, -0.13), (side * 0.14, 0, -0.24), 0.02, "brass", seg=6)
        m.rod((0, 0.01, 0.17), (0, 0.01, 0.27), 0.01, "gunmetal", seg=5)
        m.ball(0.026, (0, 0.01, 0.28), "gunmetal", sub=1)
    # The dentures are the detonator.
    with m.at((0.21, -0.14, 0.015)):
        m.turned([(0.09, 0), (0.125, 0.25), (0.112, 0.25), (0.108, 0.2, "water")], (0, 0, 0), "glass", seg=14)
        with m.at((0, 0.0, 0.29), (-0.5, 0.15, 0.1), 1.15):
            dentures(m)
    for color, x, bend in (("bus_blue", -0.16, -0.27), ("mail", 0.02, 0.1), ("leaf", 0.12, 0.3)):
        m.cable([(x * 0.6, -0.12, 0.42), (bend * 0.7, -0.12, 0.47), (bend, -0.08, 0.56), (bend, 0.0, 0.64), (bend * 0.7, 0.06, 0.69), (0, 0.08, 0.68)], 0.011, color, seg=5)
    m.ball(0.04, (0, 0.07, 0.7), "headlight", sub=1)
    return m


def urn():
    """Everything that remains: golden, glowing, still wearing cap and glasses."""
    m = Model("urn", 44)
    m.turned([(0.15, 0.0), (0.16, 0.04), (0.09, 0.075), (0.08, 0.1), (0.18, 0.17), (0.235, 0.28), (0.24, 0.35),
              (0.235, 0.36, "glow"), (0.205, 0.41, "gold"), (0.16, 0.45), (0.115, 0.475), (0.125, 0.49, "glow"), (0.125, 0.525)],
             (0, 0, 0), "gold", seg=18)
    m.turned([(0.145, 0.525), (0.15, 0.545), (0.11, 0.59), (0.05, 0.615), (0, 0.62)], (0, 0, 0), "gold", seg=18)
    for side in (-1, 1):
        m.cable([(side * 0.22, 0, 0.27), (side * 0.31, 0, 0.29), (side * 0.345, 0, 0.36), (side * 0.32, 0, 0.44), (side * 0.25, 0, 0.47),
                 (side * 0.15, 0, 0.44)], 0.02, "gold", seg=6)
        m.ring((side * 0.075, -0.245, 0.31), 0.056, 0.01, "gunmetal", seg=10)
        m.rod((side * 0.075, -0.2, 0.31), (side * 0.075, -0.244, 0.31), 0.05, "glow", seg=10)
        m.rod((side * 0.13, -0.24, 0.32), (side * 0.225, -0.09, 0.32), 0.008, "gunmetal", seg=4)
        m.ball(0.06, (side * 0.05, -0.235, 0.215), "hair", (1.25, 0.5, 0.5), rot=(0, side * 0.35, 0))
    m.rod((-0.022, -0.252, 0.32), (0.022, -0.252, 0.32), 0.008, "gunmetal", seg=4)
    with m.at((0.03, 0.02, 0.615), (-0.05, 0.22, 0.2), 0.8):
        m.ball(0.165, (0, 0.01, 0.0), "cap", (1.02, 1.12, 0.45))
        m.box((0.23, 0.13, 0.02), (0, -0.18, -0.02), "cap", (0.2, 0, 0), 0.008)
        m.ball(0.02, (0, 0.01, 0.075), "cap", sub=1)
    return m


def capsule(m, loc, rot, left, right, size=1.0):
    with m.at(loc, rot, size):
        m.turned([(0, -0.1), (0.034, -0.086), (0.046, -0.055), (0.046, 0.0)], (0, 0, 0), left, seg=10)
        m.turned([(0.049, 0.0), (0.049, 0.055), (0.036, 0.09), (0, 0.105)], (0, 0, 0), right, seg=10)


def pills():
    """A first-aid kit with a cross above it that nobody can mistake for anything else."""
    m = Model("pills", 45)
    m.box((0.62, 0.3, 0.4), (0, 0, 0.2), "white", bevel=0.05)
    m.box((0.64, 0.32, 0.05), (0, 0, 0.27), "pill_blue", bevel=0.01)
    m.box((0.24, 0.06, 0.06), (0, 0, 0.44), "gunmetal", bevel=0.015)
    for size in ((0.46, 0.13, 0.15), (0.15, 0.13, 0.46)):
        m.box(size, (0, 0.05, 0.86), "cross", (-1.0, 0, 0), 0.02)
    for size in ((0.2, 0.02, 0.07), (0.07, 0.02, 0.2)):
        m.box(size, (0, -0.155, 0.13), "cross", bevel=0.0)
    return m


def magnet():
    """A horseshoe that pulls every coin in town. It stands on its bend."""
    m = Model("magnet", 46)
    steps = [math.pi * (1 + index / 8) for index in range(9)]
    bend = [(0.32 * math.cos(angle), 0, 0.5 + 0.32 * math.sin(angle)) for angle in steps]
    for start, end in zip(bend, bend[1:]):
        m.rod(start, end, 0.13, "cross", seg=10, bevel=0.0)
    for side in (-0.32, 0.32):
        m.rod((side, 0, 0.5), (side, 0, 0.72), 0.13, "cross", seg=10, bevel=0.0)
        m.rod((side, 0, 0.72), (side, 0, 0.94), 0.135, "white", seg=10, bevel=0.02)
    return m


def wheel(m, x, y, side, cap=True):
    m.rod((x - 0.13, y, 0.48), (x + 0.13, y, 0.48), 0.48, "rubber", seg=18, bevel=0.05)
    outer = x + side * 0.135
    m.rod((outer - 0.02, y, 0.48), (outer + 0.02, y, 0.48), 0.28, "metal" if cap else "roof_dark", seg=12, bevel=0.015)
    m.rod((outer, y, 0.48), (outer + side * 0.05, y, 0.48), 0.09, "gunmetal", seg=8)


def suitcase(m, size, loc, color, turn=0.0):
    with m.at(loc, (0, 0, turn)):
        m.box(size, (0, 0, size[2] / 2), color, bevel=0.05)
        for side in (-1, 1):
            m.box((0.07, size[1] + 0.02, size[2] + 0.02), (side * size[0] * 0.28, 0, size[2] / 2), "timber", bevel=0.0)


def coffin(m):
    """The roof box. Practical: it only ever has to be used once."""
    outline = [(-0.24, -1.05), (0.24, -1.05), (0.42, 0.45), (0.26, 1.05), (-0.26, 1.05), (-0.42, 0.45)]
    m.prism(outline, 0.4, (0, 0, 0.2), "wood", (-math.pi / 2, 0, 0), 0.03)
    m.prism([(x * 0.86, z * 0.93) for x, z in outline], 0.12, (0, 0, 0.44), "plank", (-math.pi / 2, 0, 0), 0.03)
    m.box((0.08, 0.9, 0.03), (0, 0.0, 0.51), "gold", bevel=0.008)
    m.box((0.42, 0.08, 0.03), (0, -0.2, 0.512), "gold", bevel=0.008)
    for side in (-1, 1):
        for y in (-0.5, 0.35):
            m.rod((side * 0.4, y - 0.12, 0.2), (side * 0.4, y + 0.12, 0.2), 0.025, "gold", seg=6)


def stairlift(m):
    """Folded out at the front door, on the right-hand side of the bus. Boarding takes until Thursday."""
    m.tube([(-1.42, -4.05, 0.12), (-1.42, -4.05, 0.3), (-1.42, -4.62, 1.35)], 0.045, "metal")
    m.box((0.1, 0.3, 0.26), (-1.42, -4.22, 0.62), "gunmetal", bevel=0.03)
    with m.at((-1.66, -4.22, 0.0)):
        m.box((0.42, 0.44, 0.1), (0, 0, 0.72), "red", bevel=0.035)
        m.box((0.42, 0.1, 0.52), (0, 0.2, 1.02), "red", (-0.12, 0, 0), 0.035)
        for side in (-1, 1):
            m.box((0.06, 0.34, 0.05), (side * 0.22, 0.02, 0.94), "rubber", bevel=0.015)
        m.box((0.36, 0.26, 0.04), (0, -0.26, 0.26), "metal", bevel=0.01)
        m.rod((0, -0.16, 0.7), (0, -0.24, 0.28), 0.03, "metal", seg=6)


def bus():
    m = Model("bus", 46)
    width, length = 2.74, 10.9
    m.box((width - 0.1, length - 0.2, 0.3), (0, 0, 0.42), "gunmetal", bevel=0.04)
    m.box((width, length, 1.12), (0, 0, 1.08), "bus", bevel=0.12)
    m.box((width - 0.1, length - 0.1, 1.2), (0, 0, 2.08), "glass", bevel=0.05, taper=0.985)
    m.box((width, length - 0.14, 0.46), (0, 0.04, 2.8), "bus", bevel=0.14, taper=0.95)
    m.box((width + 0.02, length + 0.02, 0.2), (0, 0, 1.3), "bus_blue", bevel=0.0)
    m.box((width + 0.016, length + 0.016, 0.07), (0, 0, 1.12), "curtain", bevel=0.0)
    # Pillars and curtains, neatly gathered.
    for side in (-1, 1):
        for i in range(8):
            y = -3.75 + i * 1.29
            m.box((0.08, 0.16, 1.0), (side * 1.3, y, 2.1), "bus", (0, side * -0.03, 0), 0.0)
            if i == 7:
                continue
            for shift, swing in ((0.17, 0.12), (1.12, -0.12)):
                m.box((0.05, 0.24, 0.84), (side * 1.31, y + shift, 2.16), "curtain", (swing, side * -0.03, 0), 0.02)
            m.box((0.05, 1.14, 0.14), (side * 1.315, y + 0.645, 2.5), "slipper", bevel=0.02)
        for y in (-3.05, 2.75, 3.95):
            m.box((0.05, 1.1, 0.66), (side * 1.355, y, 0.74), "gunmetal", bevel=0.02)
            # One hubcap retired early.
            wheel(m, side * 1.21, y, side, not (side > 0 and y == 2.75))
        # Luggage doors.
        for y in (-1.35, -0.05, 1.25):
            m.box((0.03, 1.14, 0.44), (side * 1.37, y, 0.8), "bus", bevel=0.01)
            m.box((0.03, 0.2, 0.04), (side * 1.39, y, 0.92), "gunmetal", bevel=0.0)
        m.tube([(side * 1.2, -5.35, 2.72), (side * 1.52, -5.62, 2.72), (side * 1.54, -5.62, 2.5)], 0.035, "gunmetal", seg=6)
        m.box((0.24, 0.08, 0.44), (side * 1.54, -5.62, 2.28), "gunmetal", bevel=0.03)
        for y, color, z in ((-5.45, "lamp", 0.86), (5.45, "red", 0.95)):
            m.rod((side * 0.98, y, z), (side * 0.98, y * 1.008, z), 0.17, color, seg=12)
    # Front: windshield, wipers, and a friendly grille.
    m.box((0.07, 0.08, 1.0), (0, -5.38, 2.08), "bus", (-0.03, 0, 0), 0.0)
    for x in (-0.85, 0.4):
        m.rod((x, -5.42, 1.6), (x + 0.45, -5.41, 2.05), 0.018, "rubber", seg=4)
    for x in (-1.27, 1.27):
        for y in (-5.32, 5.32):
            m.box((0.17, 0.17, 1.06), (x, y, 2.1), "bus", bevel=0.03)
    m.box((1.36, 0.06, 0.3), (0, -5.46, 0.86), "gunmetal", bevel=0.02)
    for i in range(4):
        m.box((1.26, 0.05, 0.03), (0, -5.49, 0.76 + i * 0.07), "metal", bevel=0.0)
    m.box((2.66, 0.18, 0.2), (0, -5.44, 0.46), "metal", bevel=0.05)
    m.box((2.66, 0.18, 0.2), (0.03, 5.44, 0.46), "metal", (0, 0.045, 0), 0.05)
    # Two curtains in the rear window, closed since the incident.
    for x in (-0.52, 0.52):
        m.box((0.9, 0.05, 0.86), (x, 5.4, 2.14), "curtain", bevel=0.02)
    # Front door on the right-hand side, seen in the direction of travel.
    m.box((0.05, 0.95, 1.95), (-1.36, -4.62, 1.42), "bus_blue", bevel=0.02)
    for y in (-4.85, -4.39):
        m.box((0.05, 0.36, 1.3), (-1.38, y, 1.66), "glass", bevel=0.02)
    stairlift(m)
    # Roof, front to back: the sun sets, then come air conditioning, coffin, and luggage.
    with m.at((0, -3.7, 3.045), (-math.pi / 2, 0, 0)):
        m.rod((0, 0.0, 0.2), (0, -0.015, 0.2), 1.12, "mail", seg=24)
        with m.at((0, -0.025, 0.0)):
            sunset(m, 0.95, depth=0.03)
    m.box((1.5, 1.0, 0.24), (0, -1.75, 3.12), "white", bevel=0.06, taper=0.92)
    for i in range(5):
        m.box((1.1, 0.06, 0.03), (0, -2.05 + i * 0.15, 3.245), "gunmetal", bevel=0.0)
    for side in (-1, 1):
        m.tube([(side * 1.12, -0.85, 3.2), (side * 1.12, 4.95, 3.2)], 0.03, "metal", seg=6)
        for y in (-0.85, 1.1, 3.0, 4.95):
            m.rod((side * 1.12, y, 2.98), (side * 1.12, y, 3.2), 0.025, "metal", seg=5)
    for i in range(6):
        y = -0.85 + i * 1.16
        m.rod((-1.12, y, 3.1), (1.12, y, 3.1), 0.025, "metal", seg=5)
    with m.at((-0.55, 0.62, 3.1), (0, 0, 0.03), 1.0):
        coffin(m)
    suitcase(m, (0.75, 1.0, 0.34), (0.55, 0.1, 3.1), "slipper", 0.08)
    suitcase(m, (0.8, 0.7, 0.3), (0.52, 1.25, 3.1), "mail", -0.1)
    suitcase(m, (0.9, 0.62, 0.36), (-0.5, 2.3, 3.1), "shutter", 0.12)
    suitcase(m, (0.72, 0.95, 0.3), (0.5, 2.4, 3.1), "cardigan_oma", 0.05)
    suitcase(m, (0.5, 0.42, 0.26), (0.5, 2.35, 3.4), "cream", 0.4)
    rollator_flat(m, (-0.45, 3.5, 3.14))
    suitcase(m, (0.8, 0.6, 0.32), (0.55, 3.45, 3.1), "wood", -0.15)
    suitcase(m, (0.95, 0.62, 0.3), (0.1, 4.45, 3.1), "skirt", 0.04)
    # Years of service: rust, tape, and a dent nobody admits to.
    for x, y, z, size in ((1.372, -4.4, 0.75, (0.02, 0.5, 0.2)), (1.372, 4.95, 0.8, (0.02, 0.36, 0.28)), (-1.372, 5.0, 0.72, (0.02, 0.5, 0.16))):
        m.box(size, (x, y, z), "roof_dark", (0.15, 0, 0), 0.0)
    for turn in (-0.7, 0.7):
        m.box((0.02, 0.5, 0.09), (1.395, -0.05, 0.82), "stain", (turn, 0, 0), 0.0)
    return m


def rollator_flat(m, loc):
    """A folded walking frame, strapped to the roof with its wheels up."""
    with m.at(loc):
        for side in (-1, 1):
            m.tube([(side * 0.3, -0.45, 0.05), (side * 0.3, 0.45, 0.05), (side * 0.3, 0.6, 0.2)], 0.03, "metal", seg=6)
            m.rod((side * 0.3, 0.6, 0.2), (side * 0.3, 0.68, 0.34), 0.045, "rubber", seg=6)
            for y in (-0.42, 0.1):
                m.rod((side * 0.3 - 0.03, y, 0.22), (side * 0.3 + 0.03, y, 0.22), 0.14, "rubber", seg=12)
        for y in (-0.3, 0.3):
            m.rod((-0.3, y, 0.06), (0.3, y, 0.06), 0.025, "metal", seg=6)


def bus_stop():
    """A shelter where people have waited for a very long time. The front (-Y) faces the road."""
    m = Model("bus_stop", 47)
    m.box((4.4, 1.7, 0.08), (0, 0, 0.04), "concrete", bevel=0.02)
    for x in (-2.0, 2.0):
        for y in (-0.6, 0.7):
            m.rod((x, y, 0.05), (x, y, 2.35), 0.05, "gunmetal", seg=6)
        m.box((0.04, 1.2, 1.5), (x, 0.05, 1.25), "glass", bevel=0.0)
    m.box((4.0, 0.04, 1.5), (0, 0.7, 1.25), "glass", bevel=0.0)
    m.box((4.6, 1.9, 0.12), (0, 0, 2.42), "roof", (0.06, 0, 0), 0.03)
    m.box((2.6, 0.42, 0.08), (-0.4, 0.38, 0.55), "wood", bevel=0.02)
    for x in (-1.5, 0.7):
        m.box((0.08, 0.36, 0.5), (x, 0.38, 0.28), "gunmetal", bevel=0.01)
    # The last one who trusted the timetable.
    with m.at((-0.9, 0.3, 0.6)):
        m.ball(0.17, (0, 0, 0.78), "white", (0.9, 1, 1.05))
        for side in (-1, 1):
            m.ball(0.045, (side * 0.065, -0.145, 0.8), "rubber", sub=1)
            m.rod((side * 0.09, 0, 0.05), (side * 0.1, -0.42, 0.06), 0.035, "white", seg=6)
            m.rod((side * 0.1, -0.42, 0.06), (side * 0.1, -0.44, -0.45), 0.03, "white", seg=6)
            m.rod((side * 0.2, 0, 0.52), (side * 0.12, -0.35, 0.14), 0.028, "white", seg=6)
        m.rod((0, 0, 0.0), (0, 0, 0.62), 0.035, "white", seg=6)
        for z in (0.28, 0.38, 0.48):
            m.box((0.34, 0.2, 0.045), (0, 0, z), "white", bevel=0.02)
        m.ball(0.17, (0, 0.01, 0.88), "cap", (1.05, 1.15, 0.5))
    # The sign: a sunset instead of a letter, readable from above.
    m.rod((2.75, -0.5, 0), (2.75, -0.5, 3.5), 0.06, "gunmetal", seg=8)
    with m.at((2.75, -0.5, 3.6), (0.5, 0, 0)):
        m.rod((0, 0.05, 0), (0, -0.03, 0), 0.62, "cross", seg=20)
        m.rod((0, -0.03, 0), (0, -0.06, 0), 0.52, "mail", seg=20)
        for x in (-0.17, 0.17):
            m.box((0.11, 0.05, 0.6), (x, -0.08, 0), "cross", bevel=0.01)
        m.box((0.3, 0.05, 0.11), (0, -0.08, 0), "cross", bevel=0.01)
    return m


ALL = [bus_stop, bus, crate, crate_open, bomb, urn, pills, magnet, phone]
