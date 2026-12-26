"""The idyllic small town: houses, street furniture, plants, and what the monsters leave behind."""

import math

from kit import Model


def flowers(m, width, loc):
    x, y, z = loc
    m.box((width, 0.22, 0.2), loc, "wood", bevel=0.02)
    for i in range(int(width / 0.17)):
        px = x - width / 2 + 0.1 + i * 0.17
        m.ball(0.1, (px, y - 0.02, z + 0.13), "leaf", sub=1, jitter=0.15)
        m.ball(0.075, (px + 0.03, y - 0.08, z + 0.2 + (i % 2) * 0.04), "geranium", sub=1, jitter=0.15)


def window(m, x, z, shutter, lit=False, box=True):
    """A window on a facade at y = 0 that faces -Y."""
    m.box((1.06, 0.12, 1.36), (x, -0.03, z), "white", bevel=0.02)
    m.box((0.86, 0.06, 1.16), (x, -0.08, z), "glass_lit" if lit else "glass", bevel=0.0)
    m.box((0.06, 0.06, 1.16), (x, -0.11, z), "white", bevel=0.0)
    m.box((0.86, 0.06, 0.06), (x, -0.11, z + 0.2), "white", bevel=0.0)
    for side in (-1, 1):
        m.box((0.44, 0.07, 1.36), (x + side * 0.78, -0.06, z), shutter, bevel=0.02)
        for i in range(4):
            m.box((0.32, 0.03, 0.05), (x + side * 0.78, -0.105, z - 0.45 + i * 0.3), "white", bevel=0.0)
    if box:
        flowers(m, 1.1, (x, -0.22, z - 0.78))


def door(m, x, color):
    m.box((1.35, 0.16, 2.35), (x, -0.03, 1.45), "white", bevel=0.03)
    m.box((1.05, 0.1, 2.1), (x, -0.1, 1.4), color, bevel=0.02)
    m.box((0.6, 0.05, 0.5), (x, -0.16, 2.0), "glass_lit", bevel=0.01)
    m.ball(0.05, (x + 0.38, -0.19, 1.35), "brass", sub=1)
    m.box((1.7, 0.9, 0.18), (x, -0.45, 0.24), "stone", bevel=0.03)
    m.box((2.0, 1.4, 0.16), (x, -0.6, 0.08), "stone", bevel=0.03)
    for side in (-1, 1):
        m.box((0.08, 0.9, 0.08), (x + side * 0.85, -0.45, 2.65), "timber", (0.5, 0, 0), 0.01)
    m.box((2.1, 1.1, 0.1), (x, -0.5, 2.85), "roof", (0.35, 0, 0), 0.02)


def facade(m, width, height, columns, timber, shutter, door_color=None):
    """Windows, beams, and an optional door on the plane y = 0, facing -Y."""
    step = width / columns
    centers = [-width / 2 + step * (i + 0.5) for i in range(columns)]
    middle = height * 0.52
    if timber:
        for z in (0.55, middle, height - 0.1):
            m.box((width + 0.1, 0.12, 0.22), (0, -0.02, z), "timber", bevel=0.015)
        for i in range(columns + 1):
            x = -width / 2 + 0.1 + (width - 0.2) * i / columns
            m.box((0.2, 0.12, height - 0.5), (x, -0.02, height / 2 + 0.25), "timber", bevel=0.015)
        for side in (-1, 1):
            x = side * (width / 2 - step * 0.16)
            for low in (0.6, middle):
                m.box((0.16, 0.1, height * 0.44), (x, -0.015, low + height * 0.22), "timber",
                      (0, side * 0.26, 0), 0.01)
    for floor, z in enumerate((height * 0.3, height * 0.79)):
        for i, x in enumerate(centers):
            if door_color and floor == 0 and i == columns // 2:
                door(m, x, door_color)
            else:
                window(m, x, z, shutter, lit=m.random.random() < 0.3, box=floor == 1)


def house(name, seed, width, depth, height, roof_height, plaster, shutter, door_color, roof, timber=True):
    m = Model(name, seed)
    m.box((width, depth, height), (0, 0, height / 2), plaster, bevel=0.0)
    m.box((width + 0.16, depth + 0.16, 0.5), (0, 0, 0.25), "stone", bevel=0.04)
    m.prism([(-width / 2, 0), (width / 2, 0), (0, roof_height)], depth, (0, 0, height), plaster)
    for y, turn in ((-depth / 2, 0), (depth / 2, math.pi)):
        with m.at((0, y, 0), (0, 0, turn)):
            facade(m, width, height, 3, timber, shutter, door_color if turn == 0 else None)
            window(m, 0, height + roof_height * 0.32, shutter, lit=turn == 0)
            if timber:
                slope = math.atan2(roof_height, width / 2)
                length = math.hypot(roof_height, width / 2)
                for side in (-1, 1):
                    m.box((length, 0.12, 0.22), (side * width / 4, -0.02, height + roof_height / 2 - 0.12),
                          "timber", (0, side * slope, 0), 0.01)
                    m.box((0.18, 0.1, roof_height * 0.42),
                          (side * width * 0.24, -0.02, height + roof_height * 0.2), "timber", bevel=0.01)
                m.box((width * 0.42, 0.12, 0.18), (0, -0.02, height + roof_height * 0.6), "timber", bevel=0.01)
    for side in (-1, 1):
        with m.at((side * width / 2, 0, 0), (0, 0, side * math.pi / 2)):
            facade(m, depth, height, 3, timber, shutter)
    # Overlapping rows of tiles give the roof its texture.
    slope = math.atan2(roof_height, width / 2)
    length = math.hypot(roof_height, width / 2) + 0.7
    rows = max(6, int(length / 0.55))
    row = length / rows
    pieces = 9
    span = depth + 1.1
    for side in (-1, 1):
        for i in range(rows):
            along = (i + 0.5) * row
            for k in range(pieces):
                y = -span / 2 + span * (k + 0.5) / pieces
                color = roof if m.random.random() < 0.72 else "roof_alt"
                m.box((row + 0.12, span / pieces - 0.02, 0.13),
                      (side * along * math.cos(slope), y,
                       height + roof_height - along * math.sin(slope) + 0.14 + m.random.uniform(-0.015, 0.015)),
                      color, (0, side * (slope - 0.09), 0), 0.03)
    m.rod((0, -span / 2, height + roof_height + 0.2), (0, span / 2, height + roof_height + 0.2), 0.17, "roof_dark", seg=8)
    x = width * 0.22
    m.box((0.8, 0.8, 2.1), (x, depth * 0.2, height + roof_height * 0.75), "stone", bevel=0.04)
    m.box((1.0, 1.0, 0.2), (x, depth * 0.2, height + roof_height * 0.75 + 1.1), "roof_dark", bevel=0.04)
    return m


def house_a():
    return house("house_a", 1, 8.0, 9.0, 5.6, 4.6, "cream", "shutter", "shutter", "roof")


def house_b():
    return house("house_b", 2, 7.2, 8.4, 6.0, 5.2, "yellow", "red", "wood", "roof")


def house_c():
    return house("house_c", 3, 8.6, 9.0, 5.4, 4.2, "pink", "white", "red", "roof_alt", timber=False)


def house_d():
    return house("house_d", 4, 7.4, 8.8, 6.2, 4.8, "blue", "wood", "shutter", "roof_dark")


def church():
    m = Model("church", 5)
    m.box((9, 18, 9), (0, 9, 4.5), "white", bevel=0.05)
    m.prism([(-5, 0), (5, 0), (0, 6)], 18.8, (0, 9, 9), "roof_dark", bevel=0.05)
    m.box((6, 6, 22), (0, -1, 11), "cream", bevel=0.08)
    m.box((6.5, 6.5, 0.6), (0, -1, 22), "stone", bevel=0.08)
    m.rod((0, -1, 22.2), (0, -1, 34), 4.3, "roof", 0.05, seg=8)
    m.rod((0, -1, 33.5), (0, -1, 36), 0.1, "brass", seg=6)
    m.rod((0, -4.05, 18.5), (0, -4.2, 18.5), 1.7, "white", seg=20)
    m.box((0.18, 0.1, 1.3), (0, -4.25, 19.0), "rubber", bevel=0.0)
    m.box((0.9, 0.1, 0.18), (0.4, -4.25, 18.5), "rubber", bevel=0.0)
    for z in (8.0, 13.0):
        m.box((1.1, 0.2, 2.4), (0, -4.0, z), "glass_lit", bevel=0.02)
    m.box((2.2, 0.3, 3.4), (0, -4.0, 1.7), "wood", bevel=0.05)
    return m


def street():
    """120 meters of road along Y with sidewalks and lawns."""
    m = Model("street", 6)
    m.box((160, 160, 1.0), (0, 0, -0.62), "grass", bevel=0.0)
    m.box((8, 160, 0.2), (0, 0, -0.1), "asphalt", bevel=0.0)
    for i in range(27):
        m.box((0.16, 2.4, 0.01), (0, -78 + i * 6, 0.004), "white", bevel=0.0)
    for _ in range(22):
        m.box((m.random.uniform(0.5, 1.4), m.random.uniform(0.5, 1.6), 0.012),
              (m.random.uniform(-3, 3), m.random.uniform(-76, 76), 0.0), "asphalt_dark",
              (0, 0, m.random.uniform(-0.2, 0.2)), 0.0)
    for side in (-1, 1):
        for i in range(160):
            y = -79.5 + i
            m.box((0.26, 0.97, 0.3), (side * 4.1, y, 0.02), "stone", bevel=0.025)
            for k in range(3):
                color = "paving" if m.random.random() < 0.75 else "paving_dark"
                lift = m.random.uniform(-0.008, 0.008)
                m.box((0.93, 0.96, 0.2), (side * (4.72 + k * 0.96), y, 0.05 + lift), color, bevel=0.02)
        for _ in range(420):
            x, y = m.random.uniform(7.4, 26) * side, m.random.uniform(-78, 78)
            tall = m.random.uniform(0.12, 0.3)
            m.rod((x, y, -0.13), (x + m.random.uniform(-0.1, 0.1), y, -0.1 + tall), 0.07, "grass_dark", 0.0, seg=4)
    return m


def hedge():
    m = Model("hedge", 7)
    m.box((3.0, 0.7, 1.0), (0, 0, 0.45), "hedge", bevel=0.12)
    for _ in range(60):
        x, z = m.random.uniform(-1.42, 1.42), m.random.uniform(0.15, 0.95)
        side = m.random.choice((-1, 1))
        m.ball(0.13, (x, side * 0.3, z), m.random.choice(("hedge", "hedge", "leaf")), sub=1, jitter=0.25)
    for _ in range(30):
        m.ball(0.14, (m.random.uniform(-1.42, 1.42), m.random.uniform(-0.28, 0.28), 0.92), "hedge", sub=1, jitter=0.25)
    return m


def fence():
    m = Model("fence", 8)
    for z in (0.3, 0.72):
        m.box((3.0, 0.05, 0.09), (0, 0.04, z), "white", bevel=0.01)
    for i in range(12):
        x = -1.375 + i * 0.25
        m.prism([(-0.07, 0), (0.07, 0), (0.07, 0.86), (0, 0.98), (-0.07, 0.86)], 0.04, (x, 0, 0), "white", bevel=0.008)
    return m


def tree(name, seed, color):
    m = Model(name, seed)
    m.rod((0, 0, -0.1), (0.1, 0, 2.4), 0.24, "timber", 0.15, seg=8)
    m.rod((0.08, 0, 1.8), (0.9, 0.2, 3.0), 0.1, "timber", 0.05, seg=6)
    m.rod((0.08, 0, 1.9), (-0.7, -0.3, 3.0), 0.1, "timber", 0.05, seg=6)
    for x, y, z, r in ((0, 0, 4.0, 1.5), (0.95, 0.25, 3.4, 1.05), (-0.85, -0.3, 3.3, 1.1),
                       (0.2, -0.8, 3.3, 0.95), (-0.1, 0.8, 3.5, 1.0), (0.1, 0.1, 5.0, 1.0)):
        m.ball(r, (x, y, z), color, (1, 1, 0.9), jitter=0.09)
    return m


def tree_green():
    return tree("tree_green", 9, "leaf")


def tree_gold():
    return tree("tree_gold", 10, "leaf_warm")


def gnome():
    m = Model("gnome", 11)
    m.rod((0, 0, 0), (0, 0, 0.3), 0.14, "blue", 0.1, seg=8, bevel=0.02)
    m.box((0.27, 0.22, 0.04), (0, 0, 0.13), "timber", bevel=0.01)
    m.ball(0.1, (0, 0, 0.38), "skin")
    m.ball(0.09, (0, -0.05, 0.31), "hair", (1, 0.7, 1.3), sub=1)
    m.ball(0.03, (0, -0.1, 0.39), "skin_red", sub=1)
    m.rod((0, 0, 0.42), (0, 0.04, 0.74), 0.12, "red", 0.0, seg=8)
    for side in (-1, 1):
        m.ball(0.06, (side * 0.07, -0.07, 0.03), "timber", (0.8, 1.4, 0.7), sub=1)
        m.rod((side * 0.12, 0, 0.27), (side * 0.13, -0.12, 0.2), 0.035, "blue", seg=6)
    m.rod((0.13, -0.13, 0.0), (0.13, -0.13, 0.5), 0.012, "wood", seg=5)
    m.box((0.1, 0.02, 0.12), (0.13, -0.13, 0.52), "metal", bevel=0.005)
    return m


def lamp():
    m = Model("lamp", 12)
    m.rod((0, 0, 0), (0, 0, 0.5), 0.16, "gunmetal", 0.09, seg=8, bevel=0.02)
    m.rod((0, 0, 0.4), (0, 0, 3.7), 0.055, "gunmetal", seg=8)
    m.rod((0, 0, 3.7), (0, 0, 4.15), 0.13, "lamp", 0.21, seg=6)
    m.rod((0, 0, 4.15), (0, 0, 4.42), 0.28, "gunmetal", 0.04, seg=6)
    flowers(m, 0.7, (0, 0, 2.7))
    return m


def bench():
    m = Model("bench", 13)
    for i in range(3):
        m.box((1.7, 0.13, 0.05), (0, -0.16 + i * 0.16, 0.45), "wood", bevel=0.01)
        m.box((1.7, 0.05, 0.12), (0, 0.27 + i * 0.03, 0.6 + i * 0.16), "wood", (-0.18, 0, 0), 0.01)
    for side in (-1, 1):
        m.box((0.07, 0.5, 0.06), (side * 0.65, 0, 0.4), "gunmetal", bevel=0.01)
        m.box((0.07, 0.06, 0.42), (side * 0.65, -0.18, 0.2), "gunmetal", bevel=0.01)
        m.box((0.07, 0.06, 1.0), (side * 0.65, 0.27, 0.5), "gunmetal", (-0.18, 0, 0), 0.01)
    return m


def mailbox():
    m = Model("mailbox", 14)
    m.box((0.12, 0.12, 0.8), (0, 0, 0.4), "gunmetal", bevel=0.01)
    m.box((0.6, 0.42, 0.75), (0, 0, 1.1), "mail", bevel=0.05)
    m.box((0.42, 0.03, 0.06), (0, -0.215, 1.3), "rubber", bevel=0.0)
    m.box((0.3, 0.02, 0.24), (0, -0.215, 1.03), "white", bevel=0.01)
    return m


def billboard():
    """Government poster: the setting sun and two happy silhouettes. Godot adds the text."""
    m = Model("billboard", 15)
    for side in (-1, 1):
        m.box((0.16, 0.16, 3.6), (side * 1.7, 0.12, 1.8), "timber", bevel=0.02)
    m.box((4.4, 0.14, 2.7), (0, 0, 2.55), "white", bevel=0.03)
    m.box((4.16, 0.03, 1.72), (0, -0.075, 2.92), "yellow", bevel=0.0)
    sun = [(0.72 * math.cos(math.pi * i / 14), 0.72 * math.sin(math.pi * i / 14)) for i in range(15)]
    m.prism(sun, 0.03, (0.9, -0.09, 2.3), "roof")
    for i in range(7):
        angle = math.pi * (i + 0.5) / 7
        m.box((0.42, 0.02, 0.08), (0.9 + 1.02 * math.cos(angle), -0.09, 2.3 + 1.02 * math.sin(angle)),
              "roof", (0, -angle, 0), 0.0)
    m.box((4.16, 0.04, 0.3), (0, -0.09, 2.2), "leaf", bevel=0.0)
    for x, color in ((-1.25, "skirt"), (-0.6, "slipper")):
        m.prism([(-0.26, 0), (0.26, 0), (0.17, 0.62), (-0.17, 0.62)], 0.04, (x, -0.11, 2.2), color)
        m.rod((x, -0.09, 3.0), (x, -0.14, 3.0), 0.2, "skin", seg=14)
        m.prism([(0.21 * math.cos(math.pi * i / 8), 0.21 * math.sin(math.pi * i / 8)) for i in range(9)],
                0.05, (x, -0.125, 3.03), "hair")
        m.box((0.16, 0.03, 0.035), (x, -0.145, 2.9), "red", bevel=0.0)
        m.box((0.09, 0.04, 0.46), (x + 0.3 * (1 if x > -1 else -1), -0.12, 2.92), color,
              (0, 0.35 * (1 if x > -1 else -1), 0), 0.0)
    return m


def car():
    """A spotless beige sedan, driven eleven kilometers a year."""
    m = Model("car", 16)
    m.box((1.75, 4.1, 0.62), (0, 0, 0.62), "cardigan", bevel=0.12)
    m.box((1.55, 2.2, 0.62), (0, 0.2, 1.2), "cardigan", bevel=0.1, taper=0.78)
    m.box((1.6, 1.7, 0.42), (0, 0.2, 1.17), "glass", bevel=0.03, taper=0.84)
    m.box((1.36, 2.24, 0.4), (0, 0.2, 1.15), "glass", bevel=0.03, taper=0.85)
    for x in (-0.8, 0.8):
        for y in (-1.3, 1.3):
            m.rod((x - 0.1, y, 0.33), (x + 0.1, y, 0.33), 0.33, "rubber", seg=14, bevel=0.04)
            m.rod((x - 0.12, y, 0.33), (x + 0.12, y, 0.33), 0.18, "metal", seg=10)
        m.box((0.32, 0.06, 0.18), (x * 0.78, -2.04, 0.7), "white", bevel=0.02)
        m.box((0.32, 0.06, 0.15), (x * 0.78, 2.04, 0.72), "red", bevel=0.02)
    for y in (-2.05, 2.05):
        m.box((1.7, 0.14, 0.14), (0, y, 0.42), "metal", bevel=0.03)
    # Crocheted toilet roll cover on the parcel shelf.
    m.ball(0.12, (0, 1.05, 1.13), "pink", sub=1)
    return m


def splat():
    m = Model("splat", 17)
    for color, size, height in (("white", 1.0, 0.03), ("feather_dark", 0.42, 0.055)):
        phases = [m.random.uniform(0, math.tau) for _ in range(3)]
        outline = []
        for i in range(36):
            angle = i * math.tau / 36
            wobble = sum(math.sin(angle * k + p) * w for k, p, w in zip((3, 5, 8), phases, (0.13, 0.12, 0.09)))
            reach = size * (0.85 + wobble)
            outline.append((reach * math.cos(angle), reach * math.sin(angle)))
        m.prism(outline, 0.04, (0, 0, height), color, (math.pi / 2, 0, 0), 0.012)
    for _ in range(14):
        angle, reach = m.random.uniform(0, math.tau), m.random.uniform(1.05, 1.9)
        m.ball(m.random.uniform(0.05, 0.16), (reach * math.cos(angle), reach * math.sin(angle), 0.02), "white", (1, 1, 0.25))
    return m


def blast():
    """A fireball breaking out of its smoke, about 4 meters across."""
    m = Model("blast", 23)
    for _ in range(9):
        angle, reach = m.random.uniform(0, math.tau), m.random.uniform(0.3, 1.0)
        m.ball(m.random.uniform(0.45, 0.8), (reach * math.cos(angle), reach * math.sin(angle), m.random.uniform(0.4, 1.3)), "fire", jitter=0.06)
    m.ball(0.8, (0, 0, 0.9), "flash", jitter=0.08)
    for _ in range(12):
        angle, reach = m.random.uniform(0, math.tau), m.random.uniform(0.5, 1.3)
        m.ball(m.random.uniform(0.35, 0.75), (reach * math.cos(angle), reach * math.sin(angle), m.random.uniform(1.5, 2.7)), "smoke_dark", jitter=0.06)
    for _ in range(14):
        angle, tilt = m.random.uniform(0, math.tau), m.random.uniform(0.2, 1.2)
        way = (math.cos(angle) * math.cos(tilt), math.sin(angle) * math.cos(tilt), math.sin(tilt))
        start, end = m.random.uniform(1.4, 1.8), m.random.uniform(2.2, 3.4)
        m.rod([start * c for c in way], [end * c for c in way], 0.07, "flash", 0.0, seg=4)
    return m


def crater():
    """Broken road around something very heavy, about 20 meters across."""
    m = Model("crater", 18)
    for _ in range(90):
        angle, reach = m.random.uniform(0, math.tau), m.random.triangular(4.5, 12.5, 6.5)
        size = m.random.uniform(0.5, 2.3) * (1.25 - reach / 16)
        tilt = m.random.uniform(0.15, 0.6)
        color = m.random.choice(("asphalt", "asphalt", "asphalt_dark", "paving", "stone"))
        m.box((size, size * m.random.uniform(0.6, 1.2), m.random.uniform(0.25, 0.5)),
              (reach * math.cos(angle), reach * math.sin(angle), m.random.uniform(0.0, 0.35)), color,
              (tilt * math.sin(angle), -tilt * math.cos(angle), m.random.uniform(0, 3)), 0.05)
    return m


def debris():
    m = Model("debris", 19)
    for _ in range(46):
        angle, reach = m.random.uniform(0, math.tau), m.random.uniform(0, 2.4) ** 1.0
        height = max(0.0, 1.2 - reach * 0.5) * m.random.random()
        size = m.random.uniform(0.2, 0.75)
        turn = [m.random.uniform(-0.8, 0.8) for _ in range(3)]
        color = m.random.choice(("cream", "stone", "roof", "roof_alt", "paving"))
        m.box((size, size * 0.7, size * 0.45), (reach * math.cos(angle), reach * math.sin(angle), height + 0.1), color, turn, 0.03)
    for _ in range(7):
        turn = (m.random.uniform(-0.5, 0.5), m.random.uniform(-0.9, 0.9), m.random.uniform(0, 3))
        m.box((2.3, 0.18, 0.18), (m.random.uniform(-1, 1), m.random.uniform(-1, 1), 0.7), "timber", turn, 0.02)
    return m


def puff(name, seed, color):
    m = Model(name, seed)
    for _ in range(11):
        angle, reach = m.random.uniform(0, math.tau), m.random.uniform(0, 1.5)
        m.ball(m.random.uniform(0.5, 1.15), (reach * math.cos(angle), reach * math.sin(angle), m.random.uniform(0.2, 1.5)), color, jitter=0.05)
    return m


def puff_light():
    return puff("puff_light", 20, "smoke")


def puff_dark():
    return puff("puff_dark", 21, "smoke_dark")


def hills():
    """Around the biggest town with its woods: nothing may reach closer than 340 m."""
    m = Model("hills", 22)
    for i in range(26):
        angle = i * math.tau / 26 + m.random.uniform(-0.1, 0.1)
        reach, size = m.random.uniform(480, 540), m.random.uniform(60, 100)
        m.ball(size, (reach * math.cos(angle), reach * math.sin(angle), -12), m.random.choice(("hill", "grass", "leaf")),
               (1.3, 1.3, m.random.uniform(0.35, 0.6)), sub=3, jitter=0.02)
    m.rod((0, 0, -1.6), (0, 0, -1.2), 600, "hill", seg=48)
    return m


ALL = [
    house_a, house_b, house_c, house_d, church, street, hedge, fence, tree_green, tree_gold, gnome, lamp,
    bench, mailbox, billboard, car, splat, blast, crater, debris, puff_light, puff_dark, hills,
]
