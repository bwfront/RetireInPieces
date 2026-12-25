"""The second thing in the pocket, and small pieces that weapons leave in the air and on the ground."""

import math

from kit import Model
from objects import wheel


def gadget_handbag():
    """Crocodile, brass clasp, and a brick from 1961."""
    m = Model("gadget_handbag", seed=41)
    m.box((0.62, 0.3, 0.44), (0, 0, 0.24), "slipper", bevel=0.07, taper=0.8)
    m.box((0.5, 0.33, 0.1), (0, 0, 0.42), "hoodie_dark", bevel=0.03)
    for side in (-1, 1):
        m.ball(0.055, (side * 0.045, -0.17, 0.42), "brass", sub=2)
        handle = [(-0.18, side * 0.1, 0.45), (-0.15, side * 0.1, 0.7), (0, side * 0.1, 0.8), (0.15, side * 0.1, 0.7), (0.18, side * 0.1, 0.45)]
        m.cable(handle, 0.032, "timber", seg=7)
    # The fuse is the string of a tea bag.
    m.cable([(0.2, 0, 0.44), (0.3, 0.02, 0.6), (0.36, -0.03, 0.72)], 0.016, "white", seg=5)
    m.ball(0.08, (0.37, -0.03, 0.76), "flash", sub=1)
    m.box((0.12, 0.03, 0.14), (-0.27, -0.15, 0.2), "mail", bevel=0.01)
    return m


def folding_chair(m, loc, yaw, color):
    with m.at(loc, (0, 0, yaw)):
        for side in (-1, 1):
            m.rod((side * 0.3, -0.28, 0), (side * 0.3, 0.22, 0.95), 0.03, "metal", seg=6)
            m.rod((side * 0.3, 0.3, 0), (side * 0.3, -0.2, 0.52), 0.03, "metal", seg=6)
        m.box((0.6, 0.5, 0.05), (0, 0.0, 0.5), color, bevel=0.015)
        m.box((0.6, 0.05, 0.42), (0, 0.21, 0.78), "white", (-0.45, 0, 0), 0.015)
        m.box((0.61, 0.055, 0.12), (0, 0.21, 0.78), color, (-0.45, 0, 0), 0.01)


def gadget_folding_chairs():
    """Seven meters of reserved seats. The towels came first."""
    m = Model("gadget_folding_chairs", seed=42)
    colors = ("bus_blue", "red", "mail", "shutter")
    for i in range(9):
        x = (i - 4) * 0.78
        folding_chair(m, (x, m.random.uniform(-0.1, 0.1), 0), m.random.uniform(-0.12, 0.12), colors[i % 4])
        if i % 2 == 0:
            m.box((0.5, 0.42, 0.03), (x, 0.0, 0.545), "white" if i % 4 else "geranium", (0, 0, 0.05), 0.01)
    # Barrier tape, because order must prevail.
    for i in range(18):
        x = (i - 8.5) * 0.4
        m.box((0.4, 0.02, 0.09), (x, -0.36, 0.86 + 0.03 * math.sin(i)), "red" if i % 2 else "white", bevel=0.0)
    for side in (-1, 1):
        m.rod((side * 3.62, -0.36, 0), (side * 3.62, -0.36, 1.05), 0.04, "gunmetal", seg=7)
        m.rod((side * 3.62, -0.36, 0), (side * 3.62, -0.36, 0.06), 0.18, "gunmetal", seg=12)
    return m


def gadget_egg_liqueur():
    """Homemade. The cork holds back a whole weekend."""
    m = Model("gadget_egg_liqueur", seed=43)
    m.turned([(0.0, 0), (0.24, 0), (0.25, 0.05), (0.25, 0.5), (0.1, 0.66), (0.085, 0.86), (0.11, 0.88), (0.11, 0.93)], (0, 0, 0), "mail", seg=16)
    m.rod((0, 0, 0.92), (0, 0, 1.03), 0.075, "wood", seg=10)
    m.rod((0, 0, 0.17), (0, 0, 0.42), 0.256, "white", seg=16)
    m.ball(0.1, (0, -0.24, 0.3), "carrot", (0.85, 0.2, 1.1), sub=2)
    for i in range(3):
        angle = i * math.tau / 3 + 0.6
        x, y = 0.5 * math.cos(angle), 0.5 * math.sin(angle)
        m.rod((x, y, 0), (x, y, 0.03), 0.09, "glass", seg=10)
        m.rod((x, y, 0.03), (x, y, 0.13), 0.02, "glass", seg=6)
        m.rod((x, y, 0.13), (x, y, 0.29), 0.06, "mail", 0.12, seg=10)
    return m


def gadget_pill_dispenser():
    """Monday to Sunday, and all seven lids are beeping."""
    m = Model("gadget_pill_dispenser", seed=44)
    m.box((1.12, 0.42, 0.18), (0, 0, 0.1), "white", bevel=0.04)
    colors = ("red", "carrot", "mail", "budgie", "budgie_blue", "neck_purple", "geranium")
    for i, color in enumerate(colors):
        x = (i - 3) * 0.15
        m.box((0.13, 0.34, 0.03), (x, 0.1, 0.27), color, (0.9, 0, 0), 0.01)
        m.box((0.12, 0.3, 0.02), (x, -0.02, 0.19), "glass_lit", bevel=0.0)
        m.ball(0.045, (x, -0.06, 0.22), color, (1, 1.5, 1), sub=1)
    m.rod((0, 0.17, 0.15), (0, 0.17, 0.62), 0.03, "gunmetal", seg=6)
    m.ball(0.13, (0, 0.17, 0.7), "headlight", (1, 1, 0.8), sub=2)
    for side in (-1, 1):
        m.rod((side * 0.5, -0.05, 0.2), (side * 0.72, -0.12, 0.42), 0.06, "gunmetal", 0.15, seg=10)
    return m


def gadget_cuckoo_clock():
    """The Black Forest strikes back, always at the full hour."""
    m = Model("gadget_cuckoo_clock", seed=45)
    m.box((0.62, 0.34, 0.62), (0, 0, 0.36), "timber", bevel=0.03)
    for side in (-1, 1):
        m.box((0.56, 0.46, 0.07), (side * 0.2, 0, 0.8), "roof", (0, side * 0.75, 0), 0.02)
        m.ball(0.09, (side * 0.32, -0.2, 0.6), "leaf", (1.2, 0.5, 1), sub=1)
        m.ball(0.08, (side * 0.3, -0.2, 0.14), "leaf", (1.4, 0.5, 0.8), sub=1)
    m.rod((0, -0.16, 0.36), (0, -0.2, 0.36), 0.2, "cream", seg=20)
    for i in range(12):
        angle = i * math.tau / 12
        m.box((0.02, 0.02, 0.045), (0.16 * math.sin(angle), -0.205, 0.36 + 0.16 * math.cos(angle)), "rubber", (0, angle, 0), 0.0)
    m.box((0.028, 0.02, 0.17), (0, -0.215, 0.43), "rubber", bevel=0.0)
    m.box((0.12, 0.02, 0.028), (0.05, -0.215, 0.36), "rubber", bevel=0.0)
    # The cuckoo is out.
    m.box((0.2, 0.04, 0.2), (0, -0.17, 0.7), "rubber", bevel=0.01)
    m.rod((0, -0.17, 0.68), (0, -0.42, 0.68), 0.02, "brass", seg=5)
    m.ball(0.1, (0, -0.46, 0.76), "budgie_blue", (0.9, 1.2, 1), sub=2)
    m.rod((0, -0.56, 0.78), (0, -0.7, 0.77), 0.04, "mail", 0.0, seg=6)
    for x in (-0.14, 0.14):
        m.rod((x, -0.05, 0.05), (x, -0.05, 0.0), 0.05, "leaf_warm", 0.03, seg=6)
    return m


def gadget_emergency_button():
    """Worn around the neck, pressed in earnest for the first time."""
    m = Model("gadget_emergency_button", seed=46)
    m.rod((0, 0, 0), (0, 0, 0.12), 0.4, "white", seg=22, bevel=0.03)
    m.rod((0, 0, 0.12), (0, 0, 0.25), 0.27, "red", seg=20, bevel=0.05)
    m.ball(0.1, (0, 0, 0.25), "headlight", (1.6, 1.6, 0.5), sub=2)
    m.cable([(-0.36, 0.1, 0.06), (-0.55, 0.4, 0.03), (0, 0.75, 0.03), (0.55, 0.4, 0.03), (0.36, 0.1, 0.06)], 0.03, "bus_blue", seg=6)
    # An X on the ground shows where the ambulance is needed.
    m.box((0.5, 1.9, 0.03), (0, 0, 0.0), "red", (0, 0, 0.78), 0.0)
    m.box((1.9, 0.5, 0.03), (0, 0, 0.004), "red", (0, 0, 0.78), 0.0)
    return m


def ambulance():
    """Drives along -Y. The brakes have been optimized away."""
    m = Model("ambulance", seed=47)
    m.box((1.95, 4.3, 0.5), (0, 0, 0.62), "white", bevel=0.1)
    m.box((1.9, 2.9, 1.35), (0, 0.65, 1.5), "white", bevel=0.12)
    m.box((1.8, 1.0, 0.85), (0, -1.2, 1.2), "white", bevel=0.14, taper=0.86)
    m.box((1.5, 0.12, 0.55), (0, -1.68, 1.3), "glass", (-0.3, 0, 0), 0.03)
    m.box((1.98, 4.32, 0.17), (0, 0, 0.72), "red", bevel=0.02)
    for side in (-1, 1):
        m.box((0.04, 0.6, 0.4), (side * 0.88, -1.15, 1.35), "glass", bevel=0.01)
        m.box((0.03, 0.22, 0.8), (side * 0.96, 0.7, 1.55), "cross", bevel=0.0)
        m.box((0.03, 0.8, 0.22), (side * 0.96, 0.7, 1.55), "cross", bevel=0.0)
        m.ball(0.15, (side * 0.65, -2.12, 0.7), "lamp", (1.2, 0.5, 0.9), sub=2)
        m.box((0.38, 0.5, 0.2), (side * 0.5, -0.5, 2.3), "zap", bevel=0.05)
        for y in (-1.35, 1.35):
            wheel(m, side * 0.92, y, side)
    # The roof tells the camera what is coming.
    m.box((0.36, 1.4, 0.03), (0, 0.95, 2.19), "cross", bevel=0.0)
    m.box((1.4, 0.36, 0.03), (0, 0.95, 2.2), "cross", bevel=0.0)
    m.box((1.7, 0.16, 0.24), (0, -2.18, 0.45), "gunmetal", bevel=0.04)
    # Someone is still on the stretcher at the back.
    m.box((0.7, 0.9, 0.08), (0, 2.45, 0.95), "metal", bevel=0.02)
    m.box((0.6, 0.85, 0.16), (0, 2.45, 1.05), "blue", bevel=0.05)
    return m


# --- In the air and on the ground ---


def shell_brass():
    m = Model("shell_brass")
    m.rod((0, 0.09, 0), (0, -0.1, 0), 0.034, "brass", seg=7)
    return m


def shell_red():
    m = Model("shell_red")
    m.rod((0, 0.05, 0), (0, -0.16, 0), 0.055, "red", seg=8)
    m.rod((0, 0.1, 0), (0, 0.04, 0), 0.06, "brass", seg=8)
    return m


def spark():
    """A star of thin needles: something hard was hit."""
    m = Model("spark", seed=48)
    m.ball(0.09, (0, 0, 0), "flash_core", sub=1)
    for i in range(9):
        angle = i * math.tau / 9
        reach = m.random.uniform(0.35, 0.75)
        m.rod((0, 0, 0), (reach * math.cos(angle), reach * math.sin(angle), m.random.uniform(-0.1, 0.35)), 0.035, "flash", 0.0, seg=4)
    return m


def zap():
    """Lightning, one meter along -Y. It is stretched to the length it needs."""
    m = Model("zap", seed=49)
    for width, color in ((0.05, "zap"), (0.022, "flash_core")):
        points = [(0, 0, 0)]
        for i, (x, z) in enumerate(((0.13, 0.05), (-0.1, -0.03), (0.12, 0.06), (-0.12, 0.0))):
            points.append((x, -0.2 * (i + 1), z))
        points.append((0, -1, 0))
        m.tube(points, width, color, seg=5)
    return m


def crescent(name, color, inner, outer, half, steps=18):
    """A flat arc in front of the origin with pointed ends, for swings and sound."""
    m = Model(name)
    outline = []
    for i in range(steps + 1):
        angle = -half + 2 * half * i / steps
        outline.append((outer * math.sin(angle), outer * math.cos(angle)))
    for i in range(steps - 1, 0, -1):
        angle = -half + 2 * half * i / steps
        thick = (outer - inner) * math.sin(math.pi * i / steps) ** 0.7
        outline.append(((outer - thick) * math.sin(angle), (outer - thick) * math.cos(angle)))
    # The outline lies in the XZ plane; turned like this, it opens towards -Y.
    m.prism(outline, 0.05, (0, 0, 0), color, (math.pi / 2, 0, 0))
    return m


def swoosh():
    """One meter in radius and half a circle wide."""
    return crescent("swoosh", "smoke", 0.62, 1.0, math.pi * 0.5)


def wave():
    return crescent("wave", "wave", 0.88, 1.0, math.pi * 0.17, 12)


def drop():
    m = Model("drop", seed=50)
    m.ball(0.11, (0, 0, 0), "soup", (1, 1.3, 1), sub=1)
    return m


def splash():
    m = Model("splash", seed=51)
    m.ball(0.1, (0, 0, 0), "jet", (1, 1.4, 1), sub=1)
    return m


def bubbles():
    """Foam that nobody wants to touch, one meter across."""
    m = Model("bubbles", seed=52)
    for _ in range(16):
        angle, reach = m.random.uniform(0, math.tau), m.random.uniform(0, 0.4)
        m.ball(m.random.uniform(0.09, 0.22), (reach * math.cos(angle), reach * math.sin(angle), m.random.uniform(0.0, 0.3)), m.random.choice(("foam", "white")), sub=1)
    return m


def plume():
    """A single feather. Someone tried hard."""
    m = Model("plume", seed=53)
    m.ball(0.09, (0, 0, 0), "budgie", (1, 2.4, 0.18), sub=1)
    m.rod((0, 0.28, 0), (0, -0.2, 0.01), 0.012, "white", seg=4)
    return m


def ember():
    m = Model("ember", seed=54)
    m.ball(0.16, (0, 0, 0), "fire", (1, 1, 1.5), jitter=0.15, sub=1)
    m.ball(0.09, (0, 0, -0.02), "flash", (1, 1, 1.5), sub=1)
    return m


def tooth():
    m = Model("tooth", seed=55)
    m.box((0.1, 0.08, 0.13), (0, 0, 0), "white", bevel=0.02, taper=0.8)
    return m


def puddle():
    """Hot soup, one meter in radius, with things in it."""
    m = Model("puddle", seed=56)
    for color, size, height in (("soup_dark", 1.0, 0.0), ("soup", 0.86, 0.025)):
        phases = [m.random.uniform(0, math.tau) for _ in range(3)]
        outline = []
        for i in range(36):
            angle = i * math.tau / 36
            wobble = sum(math.sin(angle * k + p) * w for k, p, w in zip((3, 5, 7), phases, (0.06, 0.05, 0.03)))
            reach = size * (0.95 + wobble)
            outline.append((reach * math.cos(angle), reach * math.sin(angle)))
        m.prism(outline, 0.04, (0, 0, height), color, (math.pi / 2, 0, 0))
    for i in range(14):
        angle, reach = i * 2.4, 0.16 + 0.045 * i
        color = ("carrot", "cabbage", "cream", "red", "white")[i % 5]
        m.ball(m.random.uniform(0.05, 0.085), (reach * math.cos(angle), reach * math.sin(angle), 0.05), color, (1, 1, 0.5), sub=1)
    return m


ALL = [
    gadget_handbag, gadget_folding_chairs, gadget_egg_liqueur, gadget_pill_dispenser, gadget_cuckoo_clock,
    gadget_emergency_button, ambulance, shell_brass, shell_red, spark, zap, swoosh, wave, drop, splash,
    bubbles, plume, ember, tooth, puddle,
]
