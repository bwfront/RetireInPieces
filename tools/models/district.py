"""More of the town: where the pensioners lived, prayed, ended, and never played."""

import math

from callcenter import dish
from kit import Model
from places import gable_roof, gable_wall, skeleton
from town import window


def laundry(m, start, end, count, size=1.0, poles=False):
    """Underwear of a generation that does not throw anything away, hanging on a line along X."""
    (x0, y0, z0), (x1, y1, z1) = start, end
    if poles:
        for x, y, z in (start, end):
            m.rod((x, y, z - 1.7 * size), (x, y, z + 0.05), 0.05, "gunmetal", seg=6)
            m.rod((x, y - 0.4, z), (x, y + 0.4, z), 0.035, "gunmetal", seg=5)
    m.rod(start, end, 0.015, "white", seg=4)
    shirt = [(-0.2, -0.75), (0.2, -0.75), (0.2, -0.25), (0.36, -0.36), (0.44, -0.18), (0.2, 0), (-0.2, 0), (-0.44, -0.18), (-0.36, -0.36), (-0.2, -0.25)]
    pants = [(-0.3, 0), (0.3, 0), (0.34, -0.55), (0.06, -0.55), (0, -0.28), (-0.06, -0.55), (-0.34, -0.55)]
    towel = [(-0.27, 0), (0.27, 0), (0.27, -0.85), (-0.27, -0.85)]
    for i in range(count):
        t = (i + 0.5) / count
        outline = (pants, shirt, towel)[i % 3]
        color = m.random.choice(("white", "white", "pink", "blue", "red", "cream", "mail"))
        m.prism([(x * size, z * size) for x, z in outline], 0.03, (x0 + (x1 - x0) * t, y0 + (y1 - y0) * t, z0 + (z1 - z0) * t), color,
                (m.random.uniform(-0.12, 0.12), 0, m.random.uniform(-0.15, 0.15)))


def balcony(m, x, z, color, kind):
    """On a facade at y = 0 facing -Y; `z` is its floor."""
    m.box((2.9, 0.95, 0.16), (x, -0.45, z), "concrete", bevel=0.02)
    m.box((2.6, 0.06, 1.95), (x, -0.02, z + 1.1), "gunmetal", bevel=0.0)
    m.box((1.2, 0.05, 1.75), (x - 0.6, -0.05, z + 1.05), "glass_lit" if m.random.random() < 0.35 else "glass", bevel=0.0)
    m.box((1.1, 0.05, 1.2), (x + 0.65, -0.05, z + 1.3), "curtain" if m.random.random() < 0.4 else "glass", bevel=0.0)
    m.box((2.9, 0.08, 0.8), (x, -0.88, z + 0.5), color, bevel=0.02)
    m.box((3.0, 0.16, 0.08), (x, -0.88, z + 0.94), "white", bevel=0.02)
    for side in (-1, 1):
        m.box((0.08, 0.85, 0.85), (x + side * 1.42, -0.45, z + 0.5), "concrete", bevel=0.0)
    if kind == "dish":
        with m.at((x + 0.9, -0.85, z + 0.95)):
            dish(m, (0, 0, 0), 0.62, -0.2, "white" if x < 0 else "metal", 0.95)
    elif kind == "laundry":
        laundry(m, (x - 1.35, -0.96, z + 1.5), (x + 1.35, -0.96, z + 1.5), 4, 0.85)
        for side in (-1, 1):
            m.rod((x + side * 1.35, -0.92, z + 0.95), (x + side * 1.35, -0.96, z + 1.55), 0.02, "metal", seg=4)
    elif kind == "flowers":
        m.box((2.4, 0.24, 0.2), (x, -1.0, z + 0.88), "roof", bevel=0.02)
        for i in range(8):
            m.ball(0.16, (x - 1.05 + i * 0.3, -1.02, z + 1.06), ("geranium", "leaf", "mail", "leaf")[i % 4], sub=1, jitter=0.15)
    else:
        # A cushion, to report parking violations in comfort.
        m.box((0.9, 0.3, 0.16), (x - 0.5, -0.88, z + 1.05), "slipper", bevel=0.05)
        m.ball(0.17, (x - 0.5, -0.8, z + 1.42), "skin", (0.95, 1, 1.1), sub=1)
        m.ball(0.18, (x - 0.5, -0.74, z + 1.5), "hair", (1.05, 1, 0.9), sub=1)


def apartment():
    m = Model("apartment", 71)
    width, depth, floors, tall = 13.0, 9.0, 4, 2.45
    low = 0.5
    height = low + floors * tall
    front = -depth / 2
    m.box((width, depth, height), (0, 0, height / 2), "panel", bevel=0.0)
    m.box((width + 0.1, depth + 0.1, low), (0, 0, low / 2), "concrete_dark", bevel=0.03)
    # Joints between the panels, and the weather of forty years.
    for floor in range(1, floors):
        m.box((width + 0.03, depth + 0.03, 0.07), (0, 0, low + floor * tall), "stain", bevel=0.0)
    for turn, away, span, columns in ((0, depth, width, 4), (2, depth, width, 4), (1, width, depth, 3), (3, width, depth, 3)):
        with m.at(rot=(0, 0, turn * math.pi / 2)):
            with m.at((0, -away / 2, 0)):
                for i in range(1, columns):
                    m.box((0.07, 0.03, height - low), (-span / 2 + span * i / columns, 0, (height + low) / 2), "stain", bevel=0.0)
                if turn == 0:
                    continue
                for floor in range(floors):
                    for i in range(columns):
                        if turn != 2 and i == 1:
                            continue
                        window(m, -span / 2 + span * (i + 0.5) / columns, low + (floor + 0.52) * tall, ("curtain", "blue")[turn % 2], m.random.random() < 0.25, False)
    paint = ("curtain", "blue", "roof", "yellow", "curtain", "cardigan_oma", "blue", "roof")
    kinds = ("spy", "dish", "laundry", "flowers", "dish", "laundry", "flowers", "dish")
    with m.at((0, front, 0)):
        for floor in range(floors):
            z = low + floor * tall
            for k, x in enumerate((-4.6, 4.6)):
                index = floor * 2 + k
                if floor == 0:
                    window(m, x - 0.85, z + 1.25, "curtain", k == 0)
                    window(m, x + 1.45, z + 1.25, "curtain", False)
                else:
                    balcony(m, x, z, paint[index], kinds[index])
            if floor:
                window(m, -1.95, z + 1.3, "blue", floor == 2, False)
                window(m, 1.95, z + 1.3, "blue", floor == 1, False)
        # The stairwell in the middle, with a lift that is out of order.
        m.box((1.9, 0.2, height + 0.5), (0, -0.06, (height + 0.5) / 2), "roof", bevel=0.03)
        for floor in range(1, floors):
            for i in range(3):
                m.box((1.3, 0.06, 0.55), (0, -0.18, low + floor * tall + 0.4 + i * 0.68), "glass_lit" if (floor + i) % 3 == 0 else "glass", bevel=0.0)
        m.box((1.5, 0.1, 2.2), (0, -0.16, 1.25), "gunmetal", bevel=0.02)
        m.box((1.1, 0.06, 1.7), (0, -0.23, 1.25), "glass_lit", bevel=0.0)
        m.box((2.6, 1.0, 0.16), (0, -0.5, 2.6), "concrete", (0.06, 0, 0), 0.03)
        m.box((2.2, 0.9, 0.16), (0, -0.42, 0.08), "stone", bevel=0.02)
        m.box((0.7, 0.1, 0.9), (1.4, -0.08, 1.5), "metal", bevel=0.01)
        for i in range(8):
            m.box((0.24, 0.03, 0.07), (1.25 + (i % 2) * 0.3, -0.14, 1.2 + (i // 2) * 0.18), "white", bevel=0.0)
    apartment_roof(m, width, depth, height)
    return m


def apartment_roof(m, width, depth, height):
    m.box((width - 0.3, depth - 0.3, 0.1), (0, 0, height), "ash", bevel=0.0)
    for side in (-1, 1):
        m.box((width + 0.2, 0.34, 0.5), (0, side * (depth / 2 - 0.08), height + 0.15), "concrete", bevel=0.04)
        m.box((0.34, depth - 0.3, 0.5), (side * (width / 2 - 0.08), 0, height + 0.15), "concrete", bevel=0.04)
    for x, y, size in ((-3.6, 2.6, 2.0), (4.2, 1.4, 1.6), (1.0, -2.6, 1.4)):
        m.box((size, size * 0.8, 0.02), (x, y, height + 0.055), "gunmetal", (0, 0, 0.1), 0.0)
    m.box((2.6, 2.4, 1.3), (0.2, 2.4, height + 0.65), "panel", bevel=0.04)
    m.box((2.8, 2.6, 0.14), (0.2, 2.4, height + 1.32), "concrete_dark", bevel=0.03)
    m.box((0.8, 0.06, 1.05), (0.2, 1.17, height + 0.56), "roof", bevel=0.0)
    laundry(m, (-5.7, -1.1, height + 1.35), (-1.0, -1.1, height + 1.35), 7, 1.0, True)
    laundry(m, (-5.7, 0.6, height + 1.35), (-1.0, 0.6, height + 1.35), 6, 1.0, True)
    dish(m, (4.8, 2.9, height), 1.0, 0.5, "white", 0.8)
    dish(m, (3.2, 3.2, height), 0.7, -0.4, "metal", 0.8)
    # Tenant number four sunbathes. Since May.
    with m.at((3.4, -1.7, height + 0.05), (0, 0, 0.35)):
        m.box((0.8, 1.9, 0.06), (0, 0.1, 0.36), "bus_blue", bevel=0.01)
        for i in range(4):
            m.box((0.81, 0.18, 0.07), (0, -0.62 + i * 0.46, 0.36), "white", bevel=0.0)
        for x in (-0.36, 0.36):
            m.rod((x, -0.8, 0.0), (x, 1.0, 0.36), 0.025, "metal", seg=4)
            m.rod((x, 1.0, 0.0), (x, -0.8, 0.36), 0.025, "metal", seg=4)
        with m.at((0, 0.35, -0.1)):
            skeleton(m)
    m.rod((-5.8, 3.6, height), (-5.8, 3.6, height + 1.3), 0.045, "metal", seg=5)
    for i in range(4):
        m.rod((-6.4 + i * 0.1, 3.6, height + 0.6 + i * 0.2), (-5.2 - i * 0.1, 3.6, height + 0.6 + i * 0.2), 0.025, "metal", seg=4)


def arched(m, x, z, width, tall, color, frame="stone", depth=0.1):
    """A window with a round top on the plane y = 0, facing -Y."""
    def outline(w, h):
        r = w / 2
        return [(-r, 0), (r, 0)] + [(r * math.cos(math.pi * i / 6), h - r + r * math.sin(math.pi * i / 6)) for i in range(7)]

    m.prism(outline(width + 0.24, tall + 0.2), depth, (x, -depth / 2 + 0.02, z - 0.1), frame)
    m.prism(outline(width, tall), depth, (x, -depth / 2 - 0.02, z), color)
    m.box((0.05, 0.04, tall - 0.1), (x, -depth - 0.03, z + tall / 2), "gunmetal", bevel=0.0)


def chapel():
    """The gable is the front. The ridge runs along Y."""
    m = Model("chapel", 72)
    width, depth, height, rise = 6.0, 9.0, 3.3, 3.0
    with m.at(rot=(0, 0, math.pi / 2)):
        m.box((depth, width, height), (0, 0, height / 2), "white", bevel=0.0)
        m.box((depth + 0.1, width + 0.1, 0.5), (0, 0, 0.25), "stone", bevel=0.04)
        gable_wall(m, depth, width, height, rise, "white")
        gable_roof(m, depth, width, height, rise, ("skirt", "feather_dark"), 8, 9, 0.4, "gunmetal")
        for side in (0, math.pi):
            with m.at(rot=(0, 0, side)):
                with m.at((0, -width / 2, 0)):
                    for x in (-2.7, 0.0, 2.7):
                        arched(m, x, 1.0, 0.75, 1.8, "glass_lit" if x else "blue")
                    for x in (-1.35, 1.35):
                        m.box((0.4, 0.5, height - 0.5), (x, -0.1, (height - 0.5) / 2), "stone", bevel=0.05, taper=0.8)
    front = -depth / 2
    with m.at((0, front, 0)):
        m.box((2.4, 0.3, 3.0), (0, -0.05, 1.5), "stone", bevel=0.05)
        arched(m, 0.0, 0.15, 1.7, 2.55, "timber", "stone", 0.24)
        for side in (-1, 1):
            m.ball(0.06, (side * 0.16, -0.3, 1.2), "brass", sub=1)
            m.box((0.05, 0.04, 0.5), (side * 0.5, -0.29, 1.8), "gold", bevel=0.0)
            m.box((0.26, 0.04, 0.05), (side * 0.5, -0.29, 1.92), "gold", bevel=0.0)
            m.box((0.55, 0.5, 2.9), (side * 2.7, 0.0, 1.45), "stone", bevel=0.05, taper=0.85)
        m.box((2.6, 0.8, 0.16), (0, -0.4, 0.08), "stone", bevel=0.03)
        m.rod((0, 0.1, 4.05), (0, -0.08, 4.05), 0.62, "stone", seg=18)
        m.rod((0, -0.06, 4.05), (0, -0.12, 4.05), 0.48, "glass_lit", seg=18)
        for i in range(4):
            m.box((0.05, 0.04, 0.96), (0, -0.14, 4.05), "stone", (0, i * math.pi / 4, 0), 0.0)
    # The bell tower rides on the ridge; it has never been this busy.
    with m.at((0, front + 1.5, height + rise - 0.5)):
        m.box((1.7, 1.7, 1.3), (0, 0, 0.5), "white", bevel=0.03)
        m.box((1.85, 1.85, 0.14), (0, 0, 1.18), "stone", bevel=0.03)
        for x in (-0.68, 0.68):
            for y in (-0.68, 0.68):
                m.box((0.26, 0.26, 1.1), (x, y, 1.75), "white", bevel=0.02)
        m.turned([(0.42, 1.38), (0.36, 1.5), (0.26, 1.9), (0.16, 2.05), (0, 2.1)], (0, 0, 0), "gold", seg=14)
        m.ball(0.1, (0, 0, 1.36), "gunmetal", sub=1)
        m.box((1.85, 1.85, 0.14), (0, 0, 2.33), "stone", bevel=0.03)
        m.rod((0, 0, 2.38), (0, 0, 4.4), 1.32, "roof_dark", 0.04, seg=4)
        m.box((0.1, 0.1, 1.0), (0, 0, 4.75), "gold", bevel=0.0)
        m.box((0.6, 0.1, 0.1), (0, 0, 4.9), "gold", bevel=0.0)
    # Wreaths by the door, bought in bulk.
    for i, (x, y, z, tilt) in enumerate(((-1.75, -0.3, 0.55, -0.25), (1.75, -0.3, 0.55, -0.25), (2.05, -0.55, 0.4, -0.5))):
        with m.at((x, front + y, z), (tilt, 0, 0)):
            for k in range(10):
                angle = k * math.tau / 10
                m.ball(0.15, (0.36 * math.cos(angle), 0, 0.36 * math.sin(angle)), ("hedge", "leaf", "geranium" if i % 2 else "mail")[k % 3], sub=1, jitter=0.15)
            m.box((0.12, 0.03, 0.6), (0.12, -0.12, -0.4), "white", (0, 0.2, 0), 0.0)
    return m


def candle(m, loc, size=1.0):
    with m.at(loc, scale=size):
        m.rod((0, 0, 0), (0, 0, 0.2), 0.08, "red", seg=8)
        m.rod((0, 0, 0.2), (0, 0, 0.24), 0.09, "gold", 0.05, seg=8)
        m.ball(0.055, (0, 0, 0.31), "flash", (0.8, 0.8, 1.7), sub=1)


def grave(m, shape, color, fresh):
    """One plot of 1.0 x 1.9 with its stone at the back, facing -Y."""
    m.box((1.05, 1.75, 0.12), (0, 0, 0.06), "stone", bevel=0.03)
    m.box((0.85, 1.55, 0.14), (0, 0, 0.09), "soil" if fresh else "grass_dark", bevel=0.02)
    if shape == "round":
        half = [(-0.4, 0), (0.4, 0)] + [(0.4 * math.cos(math.pi * i / 8), 0.62 + 0.4 * math.sin(math.pi * i / 8)) for i in range(9)]
        m.prism(half, 0.2, (0, 0.72, 0.08), color, bevel=0.03)
    elif shape == "cross":
        m.box((0.18, 0.16, 1.15), (0, 0.72, 0.6), color, bevel=0.03)
        m.box((0.7, 0.16, 0.18), (0, 0.72, 0.82), color, bevel=0.03)
    else:
        m.box((0.9, 0.22, 0.7), (0, 0.72, 0.4), color, (0.12, 0, 0), 0.04)
    if shape != "cross":
        for i, wide in enumerate((0.44, 0.3)):
            m.box((wide, 0.03, 0.05), (0, 0.6, 0.62 - i * 0.14), "gold", (0.12 if shape == "slab" else 0, 0, 0), 0.0)
    for _ in range(6 if fresh else 4):
        m.ball(m.random.uniform(0.07, 0.12), (m.random.uniform(-0.3, 0.3), m.random.uniform(-0.6, 0.4), 0.2),
               m.random.choice(("geranium", "mail", "white", "leaf", "pink")), sub=1, jitter=0.15)


def gravestones():
    m = Model("gravestones", 73)
    plots = (
        (-2.35, 1.0, "round", "stone", False), (-0.95, 1.05, "cross", "white", True), (0.5, 0.95, "slab", "concrete_dark", False), (2.0, 1.05, "round", "feather_dark", False),
        (-2.2, -1.05, "slab", "feather_dark", True), (0.75, -1.05, "round", "concrete", True), (2.25, -1.0, "cross", "timber", True),
    )
    for x, y, shape, color, fresh in plots:
        with m.at((x, y, 0), (0, m.random.uniform(-0.05, 0.05), m.random.uniform(-0.09, 0.09))):
            grave(m, shape, color, fresh)
            candle(m, (m.random.uniform(-0.25, 0.25), -0.6, 0.15), 1.25)
    # Reserved: the pit is already open, and somebody has claimed it with a towel.
    with m.at((-0.75, -1.05, 0), (0, 0, 0.05)):
        m.box((0.95, 1.7, 0.04), (0, 0, 0.02), "rubber", bevel=0.0)
        for _ in range(16):
            side = m.random.choice((-1, 1))
            m.ball(m.random.uniform(0.12, 0.22), (side * m.random.uniform(0.5, 0.66), m.random.uniform(-0.8, 0.8), 0.06), "soil", sub=1, jitter=0.2)
        m.box((1.35, 0.5, 0.05), (0, -0.35, 0.17), "bus_blue", (0, 0, 0.12), 0.0)
        for i in (-1, 1):
            m.box((1.36, 0.1, 0.055), (0, -0.35 + i * 0.14, 0.17), "white", (0, 0, 0.12), 0.0)
        m.rod((0.45, 0.75, 0.0), (0.38, 0.85, 1.15), 0.03, "wood", seg=5)
        m.box((0.2, 0.05, 0.28), (0.45, 0.74, 0.12), "metal", bevel=0.01)
    return m


def playground():
    m = Model("playground", 74)
    m.box((5.9, 4.9, 0.05), (0, 0, 0.025), "sand", bevel=0.0)
    for side in (-1, 1):
        m.box((6.0, 0.18, 0.18), (0, side * 2.41, 0.09), "wood", bevel=0.03)
        m.box((0.18, 4.7, 0.18), (side * 2.91, 0, 0.09), "wood", bevel=0.03)
    # Slide.
    with m.at((-1.85, 0.4, 0)):
        for x in (-0.38, 0.38):
            m.rod((x, 1.65, 0.05), (x, 0.95, 1.95), 0.045, "bus_blue", seg=6)
            m.rod((x, 0.35, 0.05), (x, 0.4, 1.95), 0.045, "bus_blue", seg=6)
            m.tube([(x, 1.0, 1.9), (x, 0.95, 2.45), (x, 0.35, 2.45), (x, 0.3, 1.95)], 0.04, "bus_blue", seg=6)
        for i in range(6):
            t = (i + 0.6) / 6.5
            m.rod((-0.38, 1.65 - 0.7 * t, 0.05 + 1.9 * t), (0.38, 1.65 - 0.7 * t, 0.05 + 1.9 * t), 0.035, "mail", seg=5)
        m.box((0.85, 0.7, 0.08), (0, 0.65, 1.92), "mail", bevel=0.02)
        path = [(0.3, 1.94), (-0.1, 1.7), (-1.35, 0.62), (-1.8, 0.36), (-2.15, 0.32)]
        for (y0, z0), (y1, z1) in zip(path, path[1:]):
            size, tilt = math.hypot(y1 - y0, z1 - z0) + 0.05, math.atan2(z0 - z1, y0 - y1)
            place = (0, (y0 + y1) / 2, (z0 + z1) / 2)
            m.box((0.66, size, 0.05), place, "red", (tilt, 0, 0), 0.0)
            for x in (-0.36, 0.36):
                m.box((0.08, size, 0.24), (x, place[1], place[2] + 0.08), "red", (tilt, 0, 0), 0.0)
    # Swing: one seat is taken.
    with m.at((1.35, 0.7, 0)):
        for x in (-1.35, 1.35):
            for y in (-0.75, 0.75):
                m.rod((x, y, 0.0), (x, 0, 2.5), 0.06, "roof", seg=6)
        m.rod((-1.5, 0, 2.5), (1.5, 0, 2.5), 0.07, "roof", seg=8)
        for x in (-0.95, -0.35):
            m.rod((x, 0, 2.5), (x, -0.12, 0.55), 0.018, "gunmetal", seg=4)
        m.box((0.72, 0.32, 0.06), (-0.65, -0.12, 0.52), "mail", bevel=0.02)
        with m.at((-0.65, -0.1, 0.05)):
            skeleton(m)
        m.rod((0.4, 0, 2.5), (0.45, 0.05, 0.75), 0.018, "gunmetal", seg=4)
        m.rod((1.0, 0, 2.5), (0.95, 0.0, 1.5), 0.018, "gunmetal", seg=4)
        m.box((0.7, 0.3, 0.06), (0.52, 0.05, 0.45), "mail", (0, 1.15, 0), 0.02)
    # A rocking pigeon. Someone must have liked them once.
    with m.at((1.55, -1.5, 0.0), (0, 0, 0.6)):
        for i in range(5):
            m.ring((0, 0, 0.1 + i * 0.075), 0.15, 0.024, "gunmetal", "Z", seg=10)
        m.ball(0.42, (0, 0, 0.78), "feather", (0.62, 1.25, 0.72))
        m.box((0.36, 0.5, 0.05), (0, 0.62, 0.86), "feather_dark", (0.3, 0, 0), 0.02)
        m.rod((0, -0.35, 0.9), (0, -0.5, 1.2), 0.15, "neck_green", 0.12, seg=8)
        m.ball(0.17, (0, -0.52, 1.28), "feather_dark")
        m.rod((0, -0.66, 1.28), (0, -0.84, 1.23), 0.05, "beak", 0.01, seg=6)
        m.rod((-0.3, -0.42, 1.12), (0.3, -0.42, 1.12), 0.03, "red", seg=6)
        for side in (-1, 1):
            m.ball(0.045, (side * 0.13, -0.6, 1.34), "eye", sub=1)
    # Weeds, a forgotten bucket, and tracks of scooters.
    for _ in range(9):
        x, y = m.random.uniform(-2.7, 2.7), m.random.choice((-1, 1)) * m.random.uniform(1.8, 2.25)
        m.ball(m.random.uniform(0.12, 0.24), (x, y, 0.08), m.random.choice(("leaf", "grass_dark", "hedge")), (1, 1, 0.8), sub=1, jitter=0.2)
    m.turned([(0.11, 0), (0.16, 0.26), (0.13, 0.26, "sand"), (0, 0.28)], (0.15, -1.9, 0.05), "red", seg=10)
    m.turned([(0.18, 0), (0.13, 0.2), (0, 0.22)], (-0.4, -1.95, 0.05), "sand", seg=10)
    return m


ALL = [apartment, chapel, gravestones, playground]
