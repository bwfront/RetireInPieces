"""Places with a task: the pension office, the bottle bank, and the charging station."""

import math

from callcenter import broken_wall, office_window, rubble
from characters import scooter_parts
from kit import Model
from objects import sunset
from places import skeleton

SEGMENTS = {
    "0": "abcdef", "1": "bc", "2": "abged", "3": "abgcd", "4": "fgbc", "5": "afgcd", "6": "afgedc", "7": "abc", "8": "abcdefg", "9": "abcdfg", "-": "g",
}


def digits(m, text, size, color, dark="hair_dark"):
    """A number made of light bars on the plane y = 0, facing -Y, centered. `size` is its height."""
    wide, thick, half = size * 0.5, size * 0.11, size / 2
    places = {
        "a": (0, half, True), "g": (0, 0, True), "d": (0, -half, True),
        "f": (-wide / 2, half / 2, False), "b": (wide / 2, half / 2, False),
        "e": (-wide / 2, -half / 2, False), "c": (wide / 2, -half / 2, False),
    }
    for index, letter in enumerate(text):
        middle = (index - (len(text) - 1) / 2) * size * 0.78
        for name, (x, z, flat) in places.items():
            lit = name in SEGMENTS[letter]
            if not lit and dark is None:
                continue
            bar = (wide - thick * 0.6, 0.05, thick) if flat else (thick, 0.05, half - thick * 0.6)
            m.box(bar, (middle + x, -0.03 if lit else 0.0, z), color if lit else dark, bevel=0.0)


def stamp(m):
    """The most powerful weapon of the state, standing on the origin, one unit tall."""
    m.box((0.62, 0.34, 0.06), (0, 0, 0.03), "red", bevel=0.01)
    m.box((0.66, 0.38, 0.16), (0, 0, 0.14), "timber", bevel=0.03)
    m.turned([(0.17, 0.2), (0.1, 0.28), (0.075, 0.45), (0.1, 0.62), (0.17, 0.74), (0.19, 0.85), (0.15, 0.95), (0, 1.0)], (0, 0, 0), "wood", seg=14)
    m.turned([(0.18, 0.22), (0.18, 0.27)], (0, 0, 0), "brass", seg=14)


def paper(m, size, loc, turn):
    """A form on the ground plane: white, with lines and a red box that says no."""
    with m.at(loc, (0, 0, turn), size):
        m.box((0.7, 1.0, 0.03), (0, 0, 0), "white", bevel=0.0)
        for i in range(6):
            m.box((0.52, 0.03, 0.02), (0, 0.36 - i * 0.085, 0.012), "gunmetal", bevel=0.0)
        m.box((0.2, 0.1, 0.02), (-0.18, 0.44, 0.014), "bus_blue", bevel=0.0)
        for turn_x in (-0.6, 0.6):
            m.box((0.36, 0.05, 0.02), (0.0, -0.3, 0.016), "red", (0, 0, turn_x), 0.0)


def flag(m, x, y, base, tall):
    m.rod((x, y, base), (x, y, base + tall), 0.06, "white", seg=8)
    m.ball(0.13, (x, y, base + tall + 0.08), "gold", sub=1)
    for i, color in enumerate(("rubber", "red", "mail")):
        for k in range(4):
            m.box((0.52, 0.04, 0.42), (x + 0.3 + k * 0.5, y + 0.09 * math.sin(k * 1.7), base + tall - 0.3 - i * 0.42 - k * 0.05), color,
                  (0, 0.08, 0.28 * math.cos(k * 1.7)), 0.0)


def barred_window(m, x, z, lit, blind):
    office_window(m, x, z, lit, blind)
    for i in range(5):
        m.rod((x - 0.6 + i * 0.3, -0.17, z - 0.62), (x - 0.6 + i * 0.3, -0.17, z + 0.62), 0.022, "gunmetal", seg=4)
    for side in (-1, 1):
        m.rod((x - 0.72, -0.17, z + side * 0.5), (x + 0.72, -0.17, z + side * 0.5), 0.022, "gunmetal", seg=4)


def files(m, loc, rows, color="cream"):
    """A pile of applications that nobody will ever read."""
    x, y, z = loc
    for i in range(rows):
        shade = m.random.choice((color, "white", "slipper", "bus_blue", "army"))
        m.box((0.42, 0.55, 0.1), (x + m.random.uniform(-0.05, 0.05), y + m.random.uniform(-0.05, 0.05), z + 0.05 + i * 0.1), shade,
              (0, 0, m.random.uniform(-0.25, 0.25)), 0.0)


def pension_office():
    m = Model("pension_office", 61)
    width, depth, height = 15.0, 11.0, 6.9
    front = -depth / 2
    m.box((width, depth, height), (0, 0, height / 2), "panel", bevel=0.0)
    m.box((width + 0.12, depth + 0.12, 0.6), (0, 0, 0.3), "concrete_dark", bevel=0.04)
    for z in (2.5, 4.7):
        m.box((width + 0.14, depth + 0.14, 0.2), (0, 0, z), "concrete", bevel=0.03)
    lights = ("glass_lit", "glass", None, None)
    for turn, away, span, columns in ((0, depth, width, 6), (2, depth, width, 6), (1, width, depth, 4), (3, width, depth, 4)):
        with m.at(rot=(0, 0, turn * math.pi / 2)):
            with m.at((0, -away / 2, 0)):
                for i in range(columns + 1):
                    x = -span / 2 + span * i / columns
                    m.box((0.36, 0.3, height), (x, -0.02, height / 2), "concrete", bevel=0.03)
                for floor, z in enumerate((1.5, 3.65, 5.8)):
                    for i in range(columns):
                        if turn == 0 and i in (2, 3) and floor < 2:
                            continue
                        x = -span / 2 + span * (i + 0.5) / columns
                        maker = barred_window if floor == 0 else office_window
                        maker(m, x, z, m.random.choice(lights), m.random.choice((0, 2, 5, 7)))
    office_entrance(m, front)
    # Roof: tar, a parapet, and the program that pays for all this.
    m.box((width - 0.3, depth - 0.3, 0.1), (0, 0, height), "ash", bevel=0.0)
    for side in (-1, 1):
        m.box((width + 0.3, 0.42, 0.65), (0, side * (depth / 2 - 0.08), height + 0.2), "concrete", bevel=0.05)
        m.box((0.42, depth - 0.3, 0.65), (side * (width / 2 - 0.08), 0, height + 0.2), "concrete", bevel=0.05)
    paper(m, 5.6, (-1.7, 0.7, height + 0.09), 0.14)
    paper(m, 2.6, (-5.2, -2.2, height + 0.1), -0.35)
    paper(m, 2.6, (4.6, 2.9, height + 0.1), 0.5)
    with m.at((-2.2, 1.9, height + 0.12), (0.12, 0.2, 0.3), 4.2):
        stamp(m)
    # Now serving: number four. You are number 97 312.
    with m.at((4.1, -2.2, height)):
        for x in (-1.9, 1.9):
            m.rod((x, 0.3, 0), (x, 0.3, 1.3), 0.1, "gunmetal", seg=6)
            m.rod((x, 1.5, 0), (x, 0.4, 1.7), 0.07, "gunmetal", seg=6)
        with m.at((0, 0, 1.75), (-0.5, 0, 0)):
            m.box((5.0, 0.35, 2.3), (0, 0.18, 0), "rubber", bevel=0.06)
            m.box((5.2, 0.2, 2.5), (0, 0.24, 0), "concrete_dark", bevel=0.05)
            digits(m, "00004", 1.2, "headlight")
    flag(m, -6.7, front + 0.5, height + 0.3, 3.6)
    for x, y in ((5.9, 3.9), (2.2, 4.1)):
        m.box((1.0, 0.9, 0.7), (x, y, height + 0.4), "white", bevel=0.05)
        m.rod((x, y, height + 0.74), (x, y, height + 0.77), 0.32, "gunmetal", seg=12)
    return m


def office_entrance(m, front):
    """The portal: opening hours from never to never."""
    for x in (-2.45, 2.45):
        m.box((0.5, 0.75, 4.5), (x, front - 0.1, 2.25), "concrete", bevel=0.05)
    m.box((5.9, 1.05, 0.55), (0, front - 0.2, 4.6), "concrete", bevel=0.06)
    m.box((4.5, 0.12, 4.0), (0, front - 0.03, 2.2), "gunmetal", bevel=0.0)
    m.box((4.7, 0.9, 0.16), (0, front - 0.3, 0.08), "stone", bevel=0.02)
    for side in (-1, 1):
        m.box((0.95, 0.1, 2.2), (side * 0.5, front - 0.12, 1.25), "timber", bevel=0.02)
        m.box((0.6, 0.05, 0.9), (side * 0.5, front - 0.18, 1.7), "glass", bevel=0.0)
        m.rod((side * 0.12, front - 0.24, 1.0), (side * 0.12, front - 0.24, 1.45), 0.03, "brass", seg=5)
    # The chain and the sign with a red bar: closed.
    m.cable([(-0.8, front - 0.28, 1.35), (-0.3, front - 0.32, 1.12), (0.3, front - 0.32, 1.12), (0.8, front - 0.28, 1.35)], 0.035, "metal", seg=5)
    m.rod((0, front - 0.32, 1.0), (0, front - 0.37, 1.0), 0.3, "red", seg=16)
    m.box((0.42, 0.03, 0.11), (0, front - 0.385, 1.0), "white", bevel=0.0)
    with m.at((0, front - 0.12, 3.25), (0.12, 0, 0)):
        m.rod((0, 0.05, 0), (0, -0.05, 0), 0.82, "mail", seg=24)
        with m.at((0, -0.07, -0.12)):
            sunset(m, 0.68, depth=0.05)
    # Those who came first.
    with m.at((-1.7, front - 0.1, 0.12)):
        m.box((0.9, 0.42, 0.07), (0, 0.0, 0.47), "wood", bevel=0.01)
        for x in (-0.36, 0.36):
            m.box((0.05, 0.36, 0.45), (x, 0.0, 0.22), "gunmetal", bevel=0.0)
        skeleton(m)
    # Ticket machine with everything it has printed since 1974.
    with m.at((1.72, front - 0.2, 0.1)):
        m.box((0.5, 0.42, 1.3), (0, 0, 0.65), "red", bevel=0.05)
        m.box((0.36, 0.04, 0.3), (0, -0.22, 0.98), "white", bevel=0.0)
        m.cable([(0, -0.22, 0.7), (0.02, -0.42, 0.62), (-0.05, -0.5, 0.3), (0.1, -0.52, 0.05), (-0.2, -0.62, 0.04), (0.2, -0.72, 0.05), (-0.3, -0.8, 0.04)], 0.055, "white", seg=4)
    for x, rows in ((-4.3, 9), (-3.7, 6), (3.6, 12), (4.2, 7), (4.75, 4)):
        files(m, (x, front - 0.36, 0.0), rows)


def bottles(m, count, spread, loc=(0, 0, 0)):
    """Empties that did not fit in or would have cost a deposit."""
    for _ in range(count):
        x, y = loc[0] + m.random.uniform(-1, 1) * spread[0], loc[1] + m.random.uniform(-1, 1) * spread[1]
        bottle(m, (x, y, loc[2]), m.random.choice(("bottle", "bottle_brown", "neon", "bottle")), m.random.uniform(0.85, 1.2))


def bottle(m, loc, color, size=1.0, rot=(0, 0, 0)):
    with m.at(loc, rot, size):
        m.turned([(0.075, 0), (0.075, 0.24), (0.028, 0.33), (0.028, 0.42), (0.036, 0.42), (0.036, 0.45)], (0, 0, 0), color, seg=8)
        m.rod((0, 0, 0.08), (0, 0, 0.19), 0.079, "white", seg=8)


def bag(m, loc, size, color):
    """An open carrier bag full of deposit bottles: this month's pension."""
    with m.at(loc, (0, 0, m.random.uniform(-0.4, 0.4)), size):
        m.turned([(0.25, 0), (0.33, 0.12), (0.32, 0.34), (0.27, 0.5), (0.25, 0.44, "rubber")], (0, 0, 0), color, seg=9)
        m.rod((0, 0, 0.1), (0, 0, 0.12), 0.331, color, seg=9)
        for i in range(5):
            angle = i * math.tau / 5
            bottle(m, (0.13 * math.cos(angle), 0.13 * math.sin(angle), 0.26), ("bottle", "bottle_brown", "bottle", "neon", "bottle_brown")[i],
                   1.0, (0.3 * math.sin(-angle), 0.3 * math.cos(angle), 0))
        for side in (-1, 1):
            m.cable([(side * 0.2, 0.1, 0.48), (side * 0.3, 0.05, 0.7), (side * 0.3, -0.05, 0.7), (side * 0.2, -0.1, 0.48)], 0.022, color, seg=4)


def bottle_bank():
    m = Model("bottle_bank", 62)
    m.box((4.8, 2.0, 0.08), (0, 0, 0.04), "concrete_dark", bevel=0.02)
    for x, color, dark, lean in ((-1.58, "white", "concrete", 0.0), (0.0, "bottle", "shutter", 0.03), (1.58, "bottle_brown", "timber", -0.05)):
        with m.at((x, 0.2, 0.06), (0, lean, 0)):
            m.turned([(0.7, 0), (0.76, 0.12), (0.76, 0.95, color), (0.7, 1.28), (0.54, 1.56), (0.3, 1.72), (0, 1.77)], (0, 0, 0), color, seg=16)
            m.turned([(0.79, 0.1), (0.79, 0.26)], (0, 0, 0), dark, seg=16)
            # Holes in front and behind, too small for what people bring.
            for turn in (0, math.pi):
                with m.at(rot=(0, 0, turn)):
                    for side in (-1, 1):
                        with m.at((side * 0.29, -0.6, 1.22), (-0.5, 0, side * 0.45)):
                            m.rod((0, 0.06, 0), (0, -0.06, 0), 0.19, "gunmetal", seg=12)
                            m.rod((0, -0.05, 0), (0, -0.075, 0), 0.135, "rubber", seg=12)
            m.box((0.5, 0.04, 0.34), (0, -0.765, 0.66), "mail", bevel=0.01)
            bottle_sign(m, (0, -0.8, 0.52), color if color != "white" else "bus_blue")
            m.ring((0, 0, 1.86), 0.13, 0.03, "metal", seg=10)
    # One of them has been used as a goal for years.
    m.box((0.5, 0.03, 0.28), (1.62, -0.6, 0.35), "roof_dark", (0.0, 0.2, 0.05), 0.0)
    bag(m, (-0.8, -0.68, 0.08), 1.05, "mail")
    bag(m, (0.78, -0.72, 0.08), 0.95, "bus_blue")
    bag(m, (2.12, -0.62, 0.08), 0.85, "white")
    bag(m, (-2.14, -0.66, 0.08), 0.8, "hoodie")
    bottles(m, 9, (2.1, 0.12), (0, -0.88, 0.08))
    for _ in range(9):
        at = (m.random.uniform(-2.2, 2.2), m.random.uniform(-0.95, -0.6), 0.12)
        m.box((0.1, 0.07, 0.03), at, m.random.choice(("bottle", "neon", "bottle_brown")), (0.2, 0.2, m.random.uniform(0, 3)), 0.0)
    bottle(m, (0.15, -0.8, 0.13), "bottle", 1.1, (0, math.pi / 2, 0.4))
    return m


def bottle_sign(m, loc, color):
    x, y, z = loc
    m.prism([(-0.055, 0), (0.055, 0), (0.055, 0.15), (0.02, 0.2), (0.02, 0.27), (-0.02, 0.27), (-0.02, 0.2), (-0.055, 0.15)], 0.03, (x, y, z), color)


def bolt(m, size, depth, color):
    """A flash of electricity in the XZ plane."""
    outline = [(-0.05, 0.5), (0.28, 0.5), (0.1, 0.12), (0.32, 0.12), (-0.16, -0.5), (-0.02, -0.06), (-0.26, -0.06)]
    m.prism([(x * size, z * size) for x, z in outline], depth, (0, 0, 0), color)


def dock(m, x, light, tall=1.05):
    m.box((0.2, 0.22, tall), (x, 0.52, 0.08 + tall / 2), "gunmetal", bevel=0.03)
    m.box((0.22, 0.24, 0.12), (x, 0.52, 0.02 + tall), light, bevel=0.02)


def charging_station():
    m = Model("charging_station", 63)
    m.box((4.4, 1.8, 0.1), (0, 0, 0.05), "concrete", bevel=0.02)
    for x in (-1.45, 0.0, 1.45):
        m.box((0.06, 1.3, 0.02), (x + 0.72, -0.1, 0.105), "scooter", bevel=0.0)
    # The back wall glows, because sleep is for people.
    m.box((4.4, 0.24, 1.75), (0, 0.76, 0.95), "gunmetal", bevel=0.04)
    m.box((4.1, 0.05, 0.12), (0, 0.63, 1.62), "neon", bevel=0.0)
    m.box((4.1, 0.05, 0.2), (0, 0.63, 1.35), "scooter", bevel=0.0)
    m.box((4.5, 0.66, 0.1), (0, 0.62, 2.0), "scooter", (-0.16, 0, 0), 0.03)
    m.box((4.3, 0.46, 0.03), (0, 0.6, 2.06), "skirt", (-0.16, 0, 0), 0.0)
    for i in range(1, 8):
        m.box((0.03, 0.46, 0.02), (-2.15 + i * 0.5375, 0.6, 2.08), "white", (-0.16, 0, 0), 0.0)
    for x, light in ((-1.45, "cross"), (0.0, "cross"), (1.45, "headlight")):
        dock(m, x, light)
        m.cable([(x + 0.1, 0.42, 0.8), (x + 0.32, 0.25, 0.45), (x + 0.2, 0.05, 0.28), (x + 0.02, -0.02, 0.42)], 0.03, "mail", seg=5)
    for x, turn, lean in ((-1.45, 0.06, 0.05), (0.0, -0.1, -0.06), (1.45, 0.12, 0.08)):
        with m.at((x, -0.1, 0.1), (0, lean, turn), 1.12):
            scooter_parts(m)
    # The bolt on its pole can be seen from the whole street.
    m.rod((0, 0.78, 1.8), (0, 0.78, 2.7), 0.07, "gunmetal", seg=8)
    with m.at((0, 0.72, 3.2), (0.0, 0, 0)):
        with m.at(rot=(-0.4, 0, 0)):
            m.rod((0, 0.06, 0), (0, -0.05, 0), 0.68, "scooter", seg=20)
            m.rod((0, -0.05, 0), (0, -0.07, 0), 0.58, "rubber", seg=20)
            with m.at((0, -0.09, 0)):
                bolt(m, 1.0, 0.06, "glow")
    return m


def scorched_scooter(m):
    m.box((0.24, 0.78, 0.09), (0, 0.1, 0.16), "char", (0.0, 0.1, 0), 0.02)
    m.rod((0, -0.42, 0.16), (0.12, -0.3, 0.98), 0.055, "char", seg=6)
    m.rod((-0.2, -0.32, 0.92), (0.42, -0.26, 1.08), 0.03, "gunmetal", seg=5)
    m.box((0.32, 0.13, 0.24), (0.1, -0.33, 0.9), "scooter", (0, 0.3, 0), 0.03)
    for y in (-0.42, 0.55):
        m.rod((-0.03, y, 0.1), (0.03, y, 0.1), 0.1, "rubber", seg=7)


def charging_ruin():
    m = Model("charging_ruin", 64)
    m.box((4.4, 1.8, 0.08), (0, 0, 0.04), "char", bevel=0.02)
    with m.at((0, 0.74, 0)):
        broken_wall(m, 4.4, 0.35, 1.25)
    for x, lean, tall in ((-1.45, 0.4, 0.8), (0.0, -0.25, 0.6), (1.45, 0.7, 0.9)):
        with m.at((x, 0.3, 0.05), (0.3, lean, 0)):
            m.box((0.2, 0.22, tall), (0, 0, tall / 2), "gunmetal", bevel=0.03)
            m.box((0.16, 0.18, 0.1), (0, 0, tall), "char", bevel=0.02)
            m.cable([(0.08, -0.1, tall * 0.8), (0.35, -0.25, tall * 0.9), (0.45, -0.4, tall * 0.4)], 0.028, "mail", seg=4)
    for loc, rot in (((-1.3, -0.35, 0.18), (0.1, 1.35, 0.7)), ((0.35, -0.3, 0.25), (-0.5, 0.35, 2.2)), ((1.5, -0.35, 0.2), (0.0, -1.3, -0.5))):
        with m.at(loc, rot):
            scorched_scooter(m)
    # The canopy and the bolt came down last.
    m.box((2.2, 0.62, 0.08), (-1.0, 0.45, 0.85), "scooter", (0.5, 0.35, 0.15), 0.03)
    m.box((1.4, 0.6, 0.08), (1.35, 0.25, 0.5), "char", (-0.4, -0.3, -0.3), 0.03)
    with m.at((0.55, 0.1, 0.72), (-0.95, 0.5, 0.2)):
        m.rod((0, 0.06, 0), (0, -0.05, 0), 0.68, "scooter", seg=20)
        m.rod((0, -0.05, 0), (0, -0.07, 0), 0.58, "char", seg=20)
        with m.at((0, -0.09, 0)):
            bolt(m, 1.0, 0.06, "mail")
    rubble(m, 34, (2.0, 0.75), (0.08, 0.35), (0.12, 0.42), ("concrete", "concrete_dark", "ash", "char", "gunmetal", "scooter"))
    for _ in range(16):
        m.ball(m.random.uniform(0.06, 0.15), (m.random.uniform(-1.9, 1.9), m.random.uniform(-0.75, 0.6), m.random.uniform(0.12, 0.45)),
               m.random.choice(("fire", "fire", "flash")), sub=1, jitter=0.25)
    return m


ALL = [pension_office, bottle_bank, charging_station, charging_ruin]
