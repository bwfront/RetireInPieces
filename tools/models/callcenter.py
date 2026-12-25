"""The main target: the office block of the grandchild scam, before and after."""

import math

from kit import Model
from objects import curl, receiver


def dish(m, loc, size, yaw, color="white", tilt=0.75):
    """A satellite dish that listens to other people's savings."""
    x, y, z = loc
    m.rod(loc, (x, y, z + size * 0.9), size * 0.07, "gunmetal", seg=6)
    with m.at((x, y, z + size * 0.95), (0, 0, yaw)):
        with m.at(rot=(tilt, 0, 0)):
            m.turned([(size * 0.18, 0), (size * 0.62, size * 0.1), (size, size * 0.34), (size * 0.95, size * 0.36),
                      (size * 0.58, size * 0.15), (0, size * 0.07)], (0, 0, 0), color, seg=14)
            for i in range(3):
                angle = i * math.tau / 3 + 0.5
                m.rod((size * 0.8 * math.cos(angle), size * 0.8 * math.sin(angle), size * 0.27), (0, 0, size * 0.85), size * 0.025, "gunmetal", seg=4)
            m.ball(size * 0.11, (0, 0, size * 0.85), "red", sub=1)


def office_window(m, x, z, lit, blind):
    """On a facade at y = 0 facing -Y. Behind some of them somebody is your grandson."""
    m.box((1.56, 0.1, 1.3), (x, -0.03, z), "concrete_dark", bevel=0.0)
    m.box((1.36, 0.06, 1.1), (x, -0.07, z), lit or "glass", bevel=0.0)
    m.box((0.05, 0.05, 1.1), (x + 0.25, -0.1, z), "white", bevel=0.0)
    m.box((1.7, 0.2, 0.08), (x, -0.08, z - 0.68), "stain", bevel=0.0)
    if blind == "caller":
        m.rod((x - 0.2, -0.1, z + 0.1), (x - 0.2, -0.125, z + 0.1), 0.17, "char", seg=10)
        m.box((0.56, 0.02, 0.42), (x - 0.2, -0.11, z - 0.34), "char", bevel=0.0)
        m.box((0.08, 0.05, 0.16), (x - 0.38, -0.12, z + 0.1), "red", bevel=0.0)
    elif blind:
        for i in range(blind):
            m.box((1.34, 0.03, 0.09), (x, -0.115, z + 0.48 - i * 0.14), "cream", (0, 0.13 if i == blind - 1 else 0.0, 0), 0.0)
    if m.random.random() < 0.55:
        m.box((m.random.uniform(0.15, 0.5), 0.02, 0.62), (x + m.random.uniform(-0.6, 0.6), -0.005, z - 1.02), "stain", bevel=0.0)


def piggy_bank(m):
    """Emblem above the entrance: a golden piggy bank, already cracked open."""
    m.ball(0.55, (0, 0, 0), "gold", (1.25, 0.7, 0.95))
    m.rod((-0.62, 0, 0.0), (-0.84, 0, -0.02), 0.2, "gold", seg=10, bevel=0.03)
    for z in (-0.05, 0.05):
        m.rod((-0.84, z * 1.2, -0.02), (-0.86, z * 1.2, -0.02), 0.035, "rubber", seg=6)
    for x in (-0.38, 0.34):
        m.rod((x, -0.12, -0.35), (x, -0.12, -0.66), 0.13, "gold", seg=8)
    m.rod((-0.4, -0.2, 0.38), (-0.46, -0.26, 0.64), 0.13, "gold", 0.02, seg=5)
    m.ball(0.05, (-0.52, -0.27, 0.18), "rubber", sub=1)
    m.box((0.36, 0.1, 0.05), (0.05, -0.08, 0.52), "rubber", bevel=0.0)
    for a, b in (((0.1, -0.36, 0.3), (0.26, -0.39, 0.06)), ((0.26, -0.39, 0.06), (0.1, -0.4, -0.08)), ((0.1, -0.4, -0.08), (0.24, -0.36, -0.3))):
        m.rod(a, b, 0.03, "rubber", seg=4)


def callcenter():
    m = Model("callcenter", 51)
    width, depth, height = 16.0, 12.0, 7.0
    m.box((width, depth, height), (0, 0, height / 2), "concrete", bevel=0.0)
    m.box((width + 0.1, depth + 0.1, 0.45), (0, 0, 0.22), "concrete_dark", bevel=0.04)
    for z in (2.42, 4.72):
        m.box((width + 0.12, depth + 0.12, 0.18), (0, 0, z), "stain", bevel=0.03)
    # Roof: tar, a parapet, and patches.
    m.box((width - 0.3, depth - 0.3, 0.1), (0, 0, height), "ash", bevel=0.0)
    for side in (-1, 1):
        m.box((width + 0.24, 0.36, 0.6), (0, side * (depth / 2 - 0.08), height + 0.2), "concrete", bevel=0.05)
        m.box((0.36, depth - 0.3, 0.6), (side * (width / 2 - 0.08), 0, height + 0.2), "concrete", bevel=0.05)
    for _ in range(9):
        m.box((m.random.uniform(0.8, 2.4), m.random.uniform(0.8, 2.0), 0.02),
              (m.random.uniform(-6.4, 6.4), m.random.uniform(-4.4, 4.4), height + 0.05), m.random.choice(("concrete_dark", "gunmetal")),
              (0, 0, m.random.uniform(-0.2, 0.2)), 0.0)
    lights = ("glass_lit", "neon", "neon", None, None)
    for turn, long, columns in ((0, depth, 7), (2, depth, 7), (1, width, 5), (3, width, 5)):
        span = width if turn % 2 == 0 else depth
        with m.at(rot=(0, 0, turn * math.pi / 2)):
            with m.at((0, -long / 2, 0)):
                for floor, z in enumerate((1.45, 3.6, 5.9)):
                    for i in range(columns):
                        x = -span / 2 + span * (i + 0.5) / columns
                        if turn == 0 and floor == 0 and i == columns // 2:
                            continue
                        lit = m.random.choice(lights)
                        blind = "caller" if lit and m.random.random() < 0.55 else m.random.choice((0, 0, 2, 3, 5))
                        office_window(m, x, z, lit, blind)
                for i in range(columns + 1):
                    x = -span / 2 + span * i / columns
                    if 0 < i < columns:
                        m.box((0.22, 0.16, height - 0.6), (x, -0.02, height / 2 + 0.1), "concrete", bevel=0.0)
    entrance(m, -depth / 2)
    for x, z in ((-5.75, 2.75), (3.5, 5.0), (5.75, 2.75)):
        air_conditioner(m, (x, -6.16, z))
    for y in (-2.4, 2.5):
        with m.at((8.16, y, 2.75), (0, 0, math.pi / 2)):
            air_conditioner(m, (0, 0, 0))
    callcenter_roof(m, height + 0.05)
    # Wiring, installed by a nephew.
    for x, end, start in ((-6.9, 0.3, (-6.7, -1.2)), (6.85, 0.35, (6.9, 0.9)), (-2.35, 2.8, (-1.1, -0.6))):
        middle = ((x + start[0]) / 2 + 0.25, (start[1] - 5.4) / 2, height + 0.12)
        m.cable([(*start, height + 0.15), middle, (x, -5.45, height + 0.15), (x, -5.72, height + 0.54), (x, -6.12, height + 0.54),
                 (x, -6.24, height + 0.3), (x + 0.12, -6.24, 5.4), (x - 0.1, -6.24, 3.2), (x, -6.22, end)], 0.05, "rubber", seg=5)
    for start, end in (((-6.6, -6.26, 6.6), (-1.3, -6.26, 6.75)), ((1.6, -6.26, 4.5), (6.85, -6.26, 4.6)), ((-1.3, -6.26, 6.75), (6.6, -6.26, 6.7))):
        m.cable([(s + (e - s) * t, -6.26, zs - math.sin(math.pi * t) * 0.5)
                 for t in (0, 0.2, 0.4, 0.6, 0.8, 1) for s, e, zs in ((start[0], end[0], start[2] + (end[2] - start[2]) * t),)],
                0.035, "rubber", seg=4)
    return m


def entrance(m, y):
    m.box((2.2, 0.16, 2.2), (0, y - 0.03, 1.15), "gunmetal", bevel=0.02)
    for side in (-1, 1):
        m.box((0.92, 0.08, 1.9), (side * 0.5, y - 0.12, 1.1), "roof_dark", bevel=0.02)
        m.box((0.5, 0.04, 0.6), (side * 0.5, y - 0.17, 1.55), "glass_lit", bevel=0.0)
        m.rod((side * 0.14, y - 0.22, 0.9), (side * 0.14, y - 0.22, 1.35), 0.025, "metal", seg=5)
    m.box((2.9, 0.62, 0.14), (0, y - 0.3, 2.42), "concrete_dark", (0.05, 0.05, 0), 0.03)
    with m.at((0, y - 0.42, 3.35), (0.3, 0.08, 0), 1.15):
        piggy_bank(m)


def air_conditioner(m, loc):
    x, y, z = loc
    m.box((0.95, 0.4, 0.62), loc, "white", bevel=0.03)
    m.rod((x - 0.15, y - 0.2, z), (x - 0.15, y - 0.22, z), 0.23, "gunmetal", seg=12)
    m.box((0.16, 0.02, 0.5), (x + 0.1, y + 0.17, z - 0.52), "roof_dark", bevel=0.0)


def callcenter_roof(m, z):
    """The giant receiver, dishes, and what the bosses bought from other people's savings."""
    lean = -0.95
    with m.at((0.2, 0.2, z + 2.0), (lean, 0.05, 0), 9.4):
        receiver(m, seg=16)
    # Steel frame below the receiver.
    for x in (-3.4, 3.8):
        for dx in (-0.8, 0.8):
            m.rod((x + dx, 1.9, z), (x + dx * 0.4, 0.3, z + 1.9), 0.1, "gunmetal", seg=6)
        m.rod((x - 0.9, 1.3, z + 0.7), (x + 0.9, 1.3, z + 0.7), 0.07, "gunmetal", seg=6)
    for x in (-1.3, 1.7):
        m.rod((x, 2.5, z), (x, 1.7, z + 2.5), 0.1, "gunmetal", seg=6)
    m.cable([(4.6, -0.4, z + 0.6), *curl((5.0, -1.0, z + 0.32), (6.1, -4.6, z + 0.32), 9, 0.32, 8), (6.5, -5.2, z + 0.05)], 0.11, "slipper", seg=6)
    dish(m, (-6.6, 4.4, z), 1.25, 0.5)
    dish(m, (6.5, 4.3, z), 1.45, -0.45)
    dish(m, (-6.7, -1.2, z), 0.8, 0.9, "stain")
    dish(m, (6.9, 0.9, z), 0.75, -0.2)
    dish(m, (1.0, 4.7, z), 0.9, 0.15, "stain")
    # Stair house and antenna with a warning light.
    m.box((2.2, 1.7, 1.3), (-3.6, 4.5, z + 0.65), "concrete", bevel=0.05)
    m.box((2.4, 1.9, 0.14), (-3.6, 4.5, z + 1.35), "concrete_dark", bevel=0.03)
    m.box((0.8, 0.06, 1.0), (-3.6, 3.63, z + 0.55), "roof_dark", bevel=0.0)
    m.rod((3.9, 4.9, z), (3.9, 4.9, z + 3.6), 0.06, "gunmetal", seg=6)
    for i in range(4):
        m.rod((3.3 + i * 0.08, 4.9, z + 2.1 + i * 0.4), (4.5 - i * 0.08, 4.9, z + 2.1 + i * 0.4), 0.03, "metal", seg=4)
    m.ball(0.13, (3.9, 4.9, z + 3.65), "headlight", sub=2)
    cash(m, (3.0, -3.6, z), 3)
    # Paddling pool with a view, a parasol, and cash to dry off with.
    with m.at((-4.7, -3.7, z)):
        m.turned([(1.25, 0), (1.33, 0.2), (1.25, 0.4), (1.1, 0.4), (1.05, 0.3, "water")], (0, 0, 0), "pill_blue", seg=18)
        m.ball(0.2, (0.3, 0.2, 0.4), "mail", (1.2, 1, 0.8))
        m.ball(0.13, (0.15, 0.14, 0.6), "mail", sub=2)
        m.rod((0.06, 0.1, 0.6), (-0.04, 0.05, 0.59), 0.05, "carrot", 0.02, seg=5)
        m.box((0.75, 1.7, 0.12), (2.15, 0.1, 0.32), "geranium", bevel=0.03)
        m.box((0.75, 0.7, 0.1), (2.15, 1.0, 0.6), "geranium", (0.75, 0, 0), 0.03)
        for _ in range(9):
            m.box((0.26, 0.13, 0.03), (m.random.uniform(1.0, 2.9), m.random.uniform(-1.4, -0.9), 0.03), "cabbage",
                  (0, 0, m.random.uniform(0, 3)), 0.0)


def cash(m, loc, layers):
    """A pallet of bundled banknotes, dried in the sun."""
    with m.at(loc):
        m.box((1.7, 1.3, 0.14), (0, 0, 0.09), "wood", bevel=0.02)
        for layer in range(layers):
            for i in range(4):
                for k in range(3):
                    if layer == layers - 1 and (i + k) % 3 == 0:
                        continue
                    spot = (-0.6 + i * 0.4, -0.4 + k * 0.4, 0.28 + layer * 0.24)
                    m.box((0.37, 0.36, 0.22), spot, "cabbage", (0, 0, m.random.uniform(-0.08, 0.08)), 0.0)
                    m.box((0.1, 0.375, 0.235), spot, "white", bevel=0.0)


def broken_wall(m, length, low, high, step=0.8):
    """A blown-up wall along X, centered, with a burnt core that sticks out of the concrete."""
    count = max(3, round(length / step))
    tops = [m.random.uniform(low, high) for _ in range(count + 1)]
    for color, thick, grow in (("char", 0.24, 0.4), ("concrete", 0.4, 0.0)):
        for i in range(count):
            left, right = -length / 2 + length * i / count, -length / 2 + length * (i + 1) / count
            a, b = tops[i] + grow * m.random.random(), tops[i + 1] + grow * m.random.random()
            middle = (left + right) / 2 + m.random.uniform(-0.15, 0.15)
            m.prism([(left, 0), (right, 0), (right, b), (middle, (a + b) / 2 + m.random.uniform(-0.3, 0.12)), (left, a)], thick, (0, 0, 0),
                    m.random.choice(("concrete", "stain", "concrete_dark")) if color == "concrete" else color)


def rubble(m, count, spread, heights, sizes, colors):
    for _ in range(count):
        x, y = m.random.uniform(-spread[0], spread[0]), m.random.uniform(-spread[1], spread[1])
        size = m.random.uniform(*sizes)
        pile = max(0.0, 1 - math.hypot(x / spread[0], y / spread[1]))
        m.box((size, size * m.random.uniform(0.5, 0.9), size * m.random.uniform(0.25, 0.5)),
              (x, y, heights[0] + heights[1] * pile * m.random.random()), m.random.choice(colors),
              [m.random.uniform(-0.6, 0.6) for _ in range(3)], 0.04)


def receiver_half(m, side):
    """One half of the giant receiver with its torn end at x = 0."""
    path = [(side * 0.02, 0, 0.215), (side * 0.2, 0, 0.19), (side * 0.33, 0, 0.13), (side * 0.4, 0, 0.03)]
    # Soot everywhere, most of it at the torn end.
    def burnt(index):
        return m.random.choice(("char", "roof_dark", "red") if index < 8 else ("red", "red", "red", "roof_dark"))

    path.insert(1, (side * 0.09, 0, 0.21))
    m.cable(path, [0.062, 0.064, 0.068, 0.085, 0.09], burnt, seg=8)
    m.rod((side * 0.03, 0, 0.215), (side * 0.012, 0, 0.215), 0.05, "char", seg=8)
    for i in range(8):
        angle = i * math.tau / 8 + 0.2
        root = (side * 0.03, 0.055 * math.cos(angle), 0.215 + 0.055 * math.sin(angle))
        m.rod(root, (-side * m.random.uniform(0.0, 0.05), root[1] * 1.15, root[2] + m.random.uniform(-0.01, 0.01)), 0.022, m.random.choice(("red", "char")), 0.0, seg=4)
    with m.at((side * 0.385, 0, 0.0), (0, side * 0.2, 0)):
        m.turned([(0.06, 0.09), (0.125, 0.045), (0.145, -0.03), (0.145, -0.075), (0.12, -0.1, "char"), (0.09, -0.085)], (0, 0, 0), "red", seg=16)


def callcenter_ruin():
    m = Model("callcenter_ruin", 52)
    m.box((15.9, 11.9, 0.1), (0, 0, 0.05), "char", bevel=0.0)
    for turn, length, away in ((0, 16.0, 5.8), (2, 16.0, 5.8), (1, 11.6, 7.8), (3, 11.6, 7.8)):
        with m.at(rot=(0, 0, turn * math.pi / 2)):
            with m.at((0, -away, 0)):
                broken_wall(m, length, 0.6, 1.8)
                m.box((length, 0.5, 0.45), (0, 0.0, 0.22), "concrete_dark", bevel=0.04)
                for i in range(int(length / 2.3) + 1):
                    x = -length / 2 + 0.25 + (length - 0.5) * i / int(length / 2.3)
                    m.box((0.36, 0.46, 1), (x, 0, 0.5), "concrete_dark", bevel=0.03)
                    tall = m.random.uniform(1.3, 2.2)
                    m.box((0.34, 0.44, tall), (x, 0, tall / 2), "concrete", (0, 0, 0), 0.04)
                    m.box((0.3, 0.4, 0.2), (x, 0, tall + 0.02), "char", (0.2, 0.15, 0.1), 0.04)
                    for k in range(2):
                        lean = m.random.uniform(-0.25, 0.25)
                        m.cable([(x + k * 0.14 - 0.07, 0, tall), (x + k * 0.14 - 0.05, 0.05, tall + 0.25), (x + lean, lean, tall + 0.45)], 0.022, "roof_dark", seg=4)
    shades = ("concrete", "concrete_dark", "stain", "ash", "ash", "char")
    rubble(m, 84, (7.2, 5.2), (0.2, 1.4), (0.4, 1.5), shades)
    rubble(m, 38, (7.4, 5.4), (0.15, 0.5), (0.2, 0.45), (*shades, "roof_dark"))
    # Ceilings that came down.
    for x, y, z, size, rot in ((-4.8, 2.8, 1.0, (4.4, 3.2), (0.32, 0.2, 0.2)), (4.9, 3.2, 0.95, (4.2, 2.8), (0.3, -0.28, -0.15)),
                               (5.3, -3.0, 0.75, (3.2, 2.6), (-0.3, -0.25, 0.3)), (-5.6, -2.9, 0.7, (2.8, 2.8), (-0.25, 0.3, 0.1))):
        m.box((*size, 0.28), (x, y, z), "stain", rot, 0.05)
        with m.at((x, y, z), rot):
            m.surface([([(1.1 * math.cos(a) * r, 0.9 * math.sin(a) * r, 0.146) for a, r in
                         ((i * math.tau / 9, m.random.uniform(0.9, 1.4)) for i in range(9))], "char")])
            for i in range(4):
                m.rod((size[0] / 2, (i - 1.5) * 0.6, 0), (size[0] / 2 + m.random.uniform(0.3, 0.7), (i - 1.5) * 0.65, m.random.uniform(-0.1, 0.2)), 0.025, "roof_dark", seg=4)
    # The receiver, hung up for good.
    with m.at((-0.9, 0.9, 1.42), (-1.5, 0.03, 0.25), 8.6):
        with m.at((0, 0, -0.1)):
            receiver_half(m, -1)
    with m.at((1.2, -1.5, 1.4), (-1.52, -0.03, -0.4), 8.6):
        with m.at((0, 0, -0.1)):
            receiver_half(m, 1)
    m.cable([(4.4, -2.9, 0.9), *curl((4.8, -3.6, 0.8), (1.0, -4.9, 0.5), 7, 0.28, 8)], 0.1, "slipper", seg=6)
    with m.at((-3.9, -4.0, 0.5), (0.7, 0.5, 0)):
        dish(m, (0, 0, 0), 1.0, 0.4, "ash")
    # One desk survived. The line is still busy.
    with m.at((-1.4, -4.3, 0.35), (0.06, -0.08, 0.25)):
        m.box((1.5, 0.8, 0.08), (0, 0, 0.75), "plank", bevel=0.02)
        for x in (-0.65, 0.65):
            m.box((0.08, 0.7, 0.75), (x, 0, 0.37), "gunmetal", bevel=0.0)
        m.box((0.4, 0.34, 0.14), (-0.25, 0, 0.86), "red", bevel=0.04)
        with m.at((0.2, -0.05, 0.86), (0, 0, 0.5), 0.5):
            receiver(m, seg=8, holes=False)
    for _ in range(26):
        x, y = m.random.uniform(-6.8, 6.8), m.random.uniform(-4.8, 4.8)
        m.ball(m.random.uniform(0.1, 0.26), (x, y, m.random.uniform(0.25, 0.6)), m.random.choice(("fire", "fire", "flash")), sub=1, jitter=0.25)
    return m


ALL = [callcenter, callcenter_ruin]
