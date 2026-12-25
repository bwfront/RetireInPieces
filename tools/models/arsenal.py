"""The second armory: everything a household has to offer. See `weapons.py` for the origin."""

import math

from characters import WEAPON
from kit import Model
from weapons import pipe


def grip(m, y=0.05, color="rubber"):
    m.box((0.07, 0.09, 0.2), (0, y, -0.12), color, (0.25, 0, 0), 0.02)


def weapon_walking_stick():
    """Oak, brass, and forty years of being ignored at the crossing."""
    m = Model("weapon_walking_stick", seed=11)
    with m.at((0.12, -0.42, 1.0), (0, 0, -0.35)):
        m.cable([(0, 0.32, 0), (0, -0.3, 0), (0, -1.05, 0.02)], [0.055, 0.06, 0.05], "wood", seg=10)
        # The crook is at the far end: it hits harder.
        hook = [(0, -1.05, 0.02)]
        for i in range(1, 8):
            angle = i * math.pi / 7
            hook.append((0.24 - 0.24 * math.cos(angle), -1.05 - 0.24 * math.sin(angle), 0.02))
        hook.append((0.48, -0.9, 0.02))
        m.cable(hook, 0.075, "timber", seg=10)
        m.rod((0, -0.98, 0.02), (0, -1.07, 0.02), 0.088, "brass", seg=12, bevel=0.01)
        m.rod((0, 0.32, 0), (0, 0.42, 0), 0.075, "rubber", seg=10, bevel=0.02)
        # Badges from every spa town.
        for i, color in enumerate(("red", "mail", "bus_blue", "white", "geranium")):
            y = -0.22 - i * 0.14
            m.box((0.1, 0.09, 0.1), (0, y, 0.025), color, (0, 0, 0.1), 0.02)
    return m


def weapon_teeth():
    """A gumball machine for dentures."""
    m = Model("weapon_teeth", seed=12)
    with m.at(WEAPON):
        pipe(m, -0.12, -1.0, 0.17, 0.028, "gum", 14, "slipper")
        for y in (-0.2, -0.55, -0.9):
            m.rod((0, y, 0), (0, y - 0.07, 0), 0.195, "white", seg=14, bevel=0.012)
        m.box((0.34, 0.36, 0.28), (0, 0.02, 0), "gum", bevel=0.05)
        m.ball(0.29, (0, 0.0, 0.36), "glass", (1, 1, 0.95), sub=3)
        m.rod((0, 0, 0.12), (0, 0, 0.18), 0.24, "brass", seg=16, bevel=0.01)
        m.rod((0, 0, 0.6), (0, 0, 0.68), 0.12, "brass", 0.07, seg=12)
        for i in range(7):
            angle = i * math.tau / 7
            with m.at((0.17 * math.cos(angle), 0.17 * math.sin(angle), 0.42 + 0.08 * (i % 2)), (0.3, 0, angle), 0.6):
                jaw(m, 1.0)
        # The crank.
        m.rod((0.17, 0.02, 0), (0.27, 0.02, 0), 0.05, "metal", seg=8)
        m.box((0.03, 0.05, 0.24), (0.28, 0.02, 0.06), "metal", bevel=0.01)
        m.ball(0.05, (0.31, 0.02, 0.18), "red", sub=1)
    return m


def jaw(m, size, top=True):
    """Half a denture in a horseshoe: gums and big teeth, facing -Y."""
    for i in range(9):
        angle = math.pi * (0.06 + 0.88 * i / 8)
        x, y = 0.2 * size * math.cos(angle), -0.22 * size * math.sin(angle)
        m.ball(0.062 * size, (x, y + 0.02 * size, 0.045 * size if top else -0.045 * size), "gum", (1, 1, 0.75), sub=1)
        m.box((0.066 * size, 0.045 * size, 0.09 * size), (x * 1.04, y * 1.04, -0.02 * size if top else 0.02 * size), "white", (0, 0, angle + math.pi / 2), 0.012)


def teeth():
    """Biting forward, and wide open."""
    m = Model("teeth", seed=13)
    with m.at((0, 0.05, 0.08), (0.42, 0, 0), 1.75):
        jaw(m, 1.0, True)
    with m.at((0, 0.05, -0.08), (-0.42, 0, 0), 1.75):
        jaw(m, 1.0, False)
    for side in (-1, 1):
        m.ball(0.07, (side * 0.32, 0.16, 0), "brass", sub=1)
    return m


def weapon_soup():
    """The canteen's biggest pot, tilted, with a grenade launcher's idea of a ladle."""
    m = Model("weapon_soup", seed=14)
    with m.at(WEAPON):
        pipe(m, -0.28, -0.98, 0.17, 0.025, "metal", 14, "soup")
        m.rod((0, -0.86, 0), (0, -1.0, 0), 0.2, "metal", 0.23, seg=14, bevel=0.01)
        m.rod((0, 0.0, -0.18), (0, 0.0, 0.24), 0.32, "bus_blue", seg=20, bevel=0.03)
        m.rod((0, 0.0, 0.24), (0, 0.0, 0.3), 0.345, "white", seg=20, bevel=0.01)
        m.rod((0, 0.0, 0.27), (0, 0.0, 0.315), 0.3, "soup", seg=20)
        for i in range(9):
            angle, reach = i * 2.4, 0.07 + 0.022 * i
            shade = ("carrot", "cabbage", "white", "red")[i % 4]
            m.ball(0.05, (reach * math.cos(angle), reach * math.sin(angle), 0.325), shade, (1, 1, 0.6), sub=1)
        for side in (-1, 1):
            m.tube([(side * 0.31, -0.1, 0.15), (side * 0.43, -0.08, 0.15), (side * 0.43, 0.08, 0.15), (side * 0.31, 0.1, 0.15)], 0.028, "rubber", seg=6)
        # Flowers on the pot, as on every pot.
        for i in range(8):
            angle = i * math.tau / 8
            m.ball(0.045, (0.325 * math.cos(angle), 0.325 * math.sin(angle), 0.04), "mail" if i % 2 else "white", sub=1)
        # The ladle.
        m.rod((0.16, 0.08, 0.3), (0.32, 0.34, 0.62), 0.025, "metal", seg=6)
    return m


def soup():
    """A dumpling in flight, with everything around it."""
    m = Model("soup", seed=15)
    m.ball(0.24, (0, -0.05, 0), "soup", (0.95, 1.2, 0.95), jitter=0.08)
    m.rod((0, 0.05, 0), (0, 0.62, 0.02), 0.2, "soup", 0.02, seg=9)
    m.ball(0.12, (0.05, -0.2, 0.12), "cream", sub=1)
    for i in range(8):
        shade = ("carrot", "cabbage", "red", "soup_dark")[i % 4]
        m.ball(m.random.uniform(0.04, 0.075), (m.random.uniform(-0.2, 0.2), m.random.uniform(-0.2, 0.55), m.random.uniform(0.0, 0.22)), shade, sub=1)
    return m


def felt_slipper(m, size=1.0):
    """A checked slipper, sole down, toe to -Y."""
    with m.at(scale=size):
        m.ball(0.17, (0, -0.16, 0.0), "rubber", (1.0, 1.35, 0.3), sub=2)
        m.ball(0.14, (0, 0.17, 0.0), "rubber", (1.0, 1.25, 0.32), sub=2)
        m.box((0.24, 0.34, 0.08), (0, 0.0, 0.0), "rubber", bevel=0.02)
        m.ball(0.165, (0, -0.17, 0.08), "slipper", (1.0, 1.25, 0.75), sub=3)
        m.ball(0.12, (0, 0.13, 0.055), "cream", (1.0, 1.7, 0.35), sub=2)
        m.box((0.3, 0.05, 0.025), (0, -0.2, 0.2), "mail", (0.1, 0, 0), 0.01)
        m.box((0.05, 0.3, 0.025), (0, -0.2, 0.2), "mail", (0.1, 0, 0), 0.01)
        m.ball(0.06, (0, -0.06, 0.21), "white", sub=1, jitter=0.15)


def weapon_slipper():
    """One in the hand, a few more on the belt."""
    m = Model("weapon_slipper", seed=16)
    with m.at((0.05, -0.72, 1.02), (-0.25, 0, 0)):
        felt_slipper(m, 1.45)
    m.rod((0.05, -0.42, 0.95), (0.05, -0.62, 0.98), 0.05, "skin", seg=8)
    for side in (-1, 1):
        with m.at((side * 0.36, -0.16, 0.95), (0.9, 0, side * 0.5)):
            felt_slipper(m, 0.75)
    return m


def slipper():
    m = Model("slipper", seed=17)
    felt_slipper(m, 2.1)
    return m


def weapon_mines():
    """A salad spinner that deals out cleaning tablets."""
    m = Model("weapon_mines", seed=18)
    with m.at(WEAPON):
        m.rod((0, 0.02, -0.06), (0, 0.02, 0.16), 0.33, "white", seg=20, bevel=0.03)
        m.rod((0, 0.02, 0.16), (0, 0.02, 0.21), 0.34, "budgie_blue", seg=20, bevel=0.015)
        m.ball(0.26, (0, 0.02, 0.2), "glass", (1, 1, 0.45), sub=3)
        for i in range(8):
            angle = i * math.tau / 8
            with m.at((0.17 * math.cos(angle), 0.02 + 0.17 * math.sin(angle), 0.24), (0.5, 0.3, angle), 0.45):
                wafer(m)
        m.box((0.3, 0.72, 0.13), (0, -0.6, 0.0), "budgie_blue", bevel=0.03)
        m.box((0.2, 0.7, 0.05), (0, -0.62, 0.065), "rubber", bevel=0.01)
        for i in range(3):
            with m.at((0, -0.42 - i * 0.22, 0.12), (0, 0, 0), 0.6):
                wafer(m)
        m.rod((0, 0.02, 0.3), (0, 0.02, 0.37), 0.05, "red", seg=10)
        m.box((0.28, 0.05, 0.03), (0.1, 0.02, 0.38), "red", bevel=0.01)
        m.ball(0.045, (0.23, 0.02, 0.43), "red", sub=1)
    return m


def wafer(m):
    """A fat tablet: half white, half blue."""
    m.rod((0, 0, -0.05), (0, 0, 0.02), 0.2, "white", seg=16, bevel=0.02)
    m.rod((0, 0, 0.02), (0, 0, 0.08), 0.2, "budgie_blue", seg=16, bevel=0.02)


def tablet():
    """A denture-cleaning tablet. It fizzes already, and its light says: stay away."""
    m = Model("tablet", seed=19)
    m.rod((0, 0, -0.1), (0, 0, 0.0), 0.34, "white", seg=18, bevel=0.03)
    m.rod((0, 0, 0.0), (0, 0, 0.1), 0.34, "budgie_blue", seg=18, bevel=0.03)
    m.ball(0.1, (0, 0, 0.11), "headlight", (1, 1, 0.7), sub=2)
    for i in range(9):
        angle = i * math.tau / 9
        m.ball(m.random.uniform(0.05, 0.1), (0.36 * math.cos(angle), 0.36 * math.sin(angle), m.random.uniform(-0.1, 0.05)), "foam", sub=1)
    return m


def yarn(m, radius, loc, color):
    m.ball(radius, loc, color, sub=2)
    for i in range(4):
        with m.at(loc, (i * 0.8, i * 1.3, i * 0.5)):
            m.ring((0, 0, 0), radius * 0.99, radius * 0.07, "white" if i == 0 else color, "Z", 12)


def needle_shape(m, length, radius, color="metal"):
    """Points along -Y, with its knob at the origin."""
    m.rod((0, 0, 0), (0, -length * 0.86, 0), radius, color, seg=8)
    m.rod((0, -length * 0.86, 0), (0, -length, 0), radius, color, 0.0, seg=8)
    m.ball(radius * 2.6, (0, 0.02, 0), "geranium", sub=1)


def weapon_needles():
    """A crossbow for people who can knit without looking."""
    m = Model("weapon_needles", seed=20)
    with m.at(WEAPON):
        m.box((0.12, 0.95, 0.1), (0, -0.38, 0), "wood", bevel=0.025)
        m.box((0.05, 0.9, 0.03), (0, -0.4, 0.06), "timber", bevel=0.008)
        m.prism([(-0.1, 0.05), (0.3, 0.02), (0.34, -0.16), (0.24, -0.17), (-0.1, -0.06)], 0.1, (0, 0.17, 0), "wood", (0, 0, math.pi / 2), 0.02)
        bow = [(-0.62, -0.5, 0.02), (-0.42, -0.72, 0.02), (0, -0.8, 0.02), (0.42, -0.72, 0.02), (0.62, -0.5, 0.02)]
        m.cable(bow, [0.028, 0.045, 0.055, 0.045, 0.028], "cardigan_oma", seg=8)
        for side in (-1, 1):
            m.rod((side * 0.61, -0.5, 0.03), (0, -0.05, 0.08), 0.014, "geranium", seg=5)
            yarn(m, 0.12, (side * 0.2, 0.05, 0.03), "geranium" if side > 0 else "bus_blue")
        with m.at((0, -0.02, 0.1)):
            needle_shape(m, 1.0, 0.026)
        for side in (-1, 1):
            with m.at((side * 0.09, -0.14, 0.09)):
                needle_shape(m, 0.6, 0.018, "brass")
        grip(m)
    return m


def needle():
    """Centered on its tip half, with a thread that flutters behind."""
    m = Model("needle", seed=21)
    with m.at((0, 0.75, 0)):
        needle_shape(m, 1.5, 0.045)
        m.cable([(0, 0.02, 0), (0.09, 0.25, 0.03), (-0.08, 0.5, 0), (0.07, 0.8, 0.03), (0, 1.05, 0)], 0.028, "geranium", seg=5)
    return m


def bird(m, color, belly, spread=0.0):
    """A budgie flying along -Y."""
    m.ball(0.13, (0, 0, 0), color, (0.9, 1.5, 0.9), sub=2)
    m.ball(0.11, (0, -0.02, -0.04), belly, (0.8, 1.35, 0.8), sub=2)
    m.ball(0.105, (0, -0.2, 0.06), "mail", sub=2)
    m.rod((0, -0.28, 0.05), (0, -0.38, 0.02), 0.035, "carrot", 0.0, seg=6)
    for side in (-1, 1):
        m.ball(0.022, (side * 0.06, -0.27, 0.1), "rubber", sub=1)
        with m.at((side * 0.1, 0.0, 0.05), (0, side * -spread, side * 0.25)):
            m.box((0.3, 0.19, 0.03), (side * 0.15, 0.03, 0), color, bevel=0.012)
            m.box((0.17, 0.13, 0.025), (side * 0.33, 0.07, 0), "feather_dark", bevel=0.01)
    m.box((0.08, 0.32, 0.025), (0, 0.32, 0.0), "budgie_blue", (0.1, 0, 0), 0.01)


def weapon_budgies():
    """The cage is open. They have waited years for this."""
    m = Model("weapon_budgies", seed=22)
    with m.at(WEAPON):
        m.rod((0, -0.08, -0.1), (0, -0.08, -0.04), 0.34, "brass", seg=20, bevel=0.015)
        for i in range(12):
            angle = i * math.tau / 12
            x, y = 0.31 * math.cos(angle), -0.08 + 0.31 * math.sin(angle)
            m.rod((x, y, -0.04), (x, y, 0.3), 0.013, "brass", seg=5)
            m.rod((x, y, 0.3), (0, -0.08, 0.56), 0.013, "brass", seg=5)
        m.ring((0, -0.08, 0.3), 0.31, 0.02, "brass", "Z", 16)
        m.ring((0, -0.08, 0.62), 0.07, 0.018, "brass", "X", 10)
        for x, y, z, turn, color in ((-0.12, -0.02, 0.06, 0.5, "budgie"), (0.12, 0.05, 0.1, -0.7, "budgie_blue"), (0.0, -0.2, 0.2, 0.1, "budgie")):
            with m.at((x, y, z), (0, 0, turn), 0.8):
                bird(m, color, "mail", 0.8)
        # The door is a chute with a mirror and a bell.
        for side in (-1, 1):
            m.rod((side * 0.15, -0.38, 0.0), (side * 0.2, -0.98, 0.0), 0.025, "brass", seg=6)
        m.box((0.34, 0.6, 0.03), (0, -0.68, -0.03), "plank", bevel=0.01)
        with m.at((0, -0.82, 0.1)):
            bird(m, "budgie", "mail", 0.3)
    return m


def budgie():
    m = Model("budgie", seed=23)
    with m.at(scale=1.7):
        bird(m, "budgie", "mail", -0.25)
    return m


def weapon_remote():
    """The big one for people who cannot find their glasses."""
    m = Model("weapon_remote", seed=24)
    with m.at(WEAPON):
        m.box((0.32, 1.1, 0.14), (0, -0.42, 0.02), "rubber", bevel=0.04)
        m.box((0.28, 1.04, 0.02), (0, -0.42, 0.095), "gunmetal", bevel=0.01)
        m.rod((0, -0.02, 0.09), (0, -0.02, 0.14), 0.07, "red", seg=12, bevel=0.012)
        colors = ("white", "white", "white", "white", "white", "white", "budgie", "mail", "bus_blue")
        for i, color in enumerate(colors):
            x, y = (i % 3 - 1) * 0.085, -0.2 - (i // 3) * 0.12
            m.box((0.062, 0.075, 0.045), (x, y, 0.11), color, bevel=0.012)
        m.rod((0, -0.66, 0.09), (0, -0.66, 0.13), 0.1, "metal", seg=16, bevel=0.01)
        m.rod((0, -0.66, 0.12), (0, -0.66, 0.15), 0.045, "rubber", seg=12)
        # Tape, because the lid of the batteries is gone.
        m.box((0.335, 0.09, 0.15), (0, 0.04, 0.02), "cream", bevel=0.01)
        for side in (-1, 1):
            m.ball(0.06, (side * 0.08, -0.98, 0.03), "headlight", sub=2)
        # The aerial from the old television.
        for side in (-1, 1):
            m.rod((side * 0.05, -0.86, 0.09), (side * 0.3, -1.02, 0.42), 0.014, "metal", seg=5)
            m.ball(0.035, (side * 0.3, -1.02, 0.42), "zap", sub=1)
    return m


def signal():
    """Three rings of infrared, as everyone imagines them."""
    m = Model("signal", seed=25)
    for y, radius in ((0.35, 0.14), (0.0, 0.24), (-0.4, 0.34)):
        m.ring((0, y, 0), radius, 0.032, "headlight", "Y", 14)
    m.rod((0, 0.5, 0), (0, -0.55, 0), 0.03, "zap", 0.05, seg=6)
    return m


def weapon_flame():
    """No smoking, says the bottle. It never said anything about the others."""
    m = Model("weapon_flame", seed=26)
    with m.at(WEAPON):
        for side in (-1, 1):
            with m.at((side * 0.16, 0.2, 0.08)):
                m.rod((0, 0.24, 0), (0, -0.3, 0), 0.13, "budgie_blue" if side < 0 else "white", seg=14, bevel=0.03)
                m.rod((0, -0.3, 0), (0, -0.38, 0), 0.09, "brass", 0.05, seg=10)
                m.rod((0, 0.05, 0), (0, -0.04, 0), 0.136, "mail", seg=14)
        m.cable([(-0.16, -0.18, 0.08), (-0.14, -0.3, 0.16), (0, -0.36, 0.1), (0, -0.44, 0.02)], 0.028, "rubber", seg=6)
        m.cable([(0.16, -0.18, 0.08), (0.14, -0.3, 0.16), (0, -0.36, 0.1)], 0.028, "rubber", seg=6)
        pipe(m, -0.4, -0.92, 0.07, 0.02, "gunmetal", 12)
        m.rod((0, -0.88, 0), (0, -1.02, 0), 0.075, "brass", 0.15, seg=12)
        m.ball(0.075, (0, -1.0, 0.0), "flash", (0.8, 1.6, 0.8), sub=1)
        # The breathing mask dangles in front.
        m.cable([(0.05, -0.5, 0.05), (0.2, -0.6, 0.12), (0.24, -0.74, 0.08)], 0.018, "glass", seg=5)
        m.ball(0.075, (0.24, -0.78, 0.07), "glass", (1, 0.8, 1), sub=1)
        # A camping stove keeps the pilot light on.
        m.box((0.15, 0.13, 0.08), (0, -0.66, -0.12), "red", bevel=0.015)
        m.box((0.16, 0.26, 0.05), (0, -0.52, 0.1), "slipper", bevel=0.015)
        grip(m, -0.15)
    return m


def flame():
    """A tongue of fire along -Y."""
    m = Model("flame", seed=27)
    m.ball(0.26, (0, -0.15, 0), "fire", (0.9, 1.5, 0.9), jitter=0.12)
    m.ball(0.17, (0, -0.22, 0.05), "flash", (0.9, 1.5, 0.9), jitter=0.1)
    for i in range(5):
        angle = i * math.tau / 5
        start = (0.14 * math.cos(angle), 0.05, 0.14 * math.sin(angle))
        m.rod(start, (start[0] * 1.6, m.random.uniform(0.35, 0.65), start[2] * 1.6), 0.09, "fire", 0.0, seg=5)
    return m


def weapon_feedback():
    """A gramophone horn and the smallest hearing aid in the world. Turned up."""
    m = Model("weapon_feedback", seed=28)
    with m.at(WEAPON):
        with m.at((0, 0, 0.05), (math.pi / 2, 0, 0)):
            # The horn opens towards -Y.
            profile = [(0.05, 0.1), (0.07, 0.35), (0.12, 0.6), (0.24, 0.82), (0.44, 0.98), (0.46, 1.0, "wave"), (0.4, 0.97), (0.2, 0.8), (0.08, 0.6)]
            m.turned(profile, (0, 0, 0), "brass", seg=16)
        for i in range(8):
            angle = i * math.tau / 8
            m.rod((0.07 * math.cos(angle), -0.36, 0.05 + 0.07 * math.sin(angle)), (0.45 * math.cos(angle), -0.985, 0.05 + 0.45 * math.sin(angle)), 0.014, "gold", seg=4)
        # The hearing aid: a skin-colored bean with a wheel.
        m.ball(0.25, (0, 0.06, 0.06), "skin", (0.85, 1.25, 0.95), sub=3)
        m.cable([(0, -0.1, 0.18), (0, 0.02, 0.38), (0, 0.22, 0.36), (0, 0.32, 0.16)], 0.05, "skin_red", seg=8)
        m.rod((0.17, 0.05, 0.1), (0.25, 0.05, 0.1), 0.1, "rubber", seg=14, bevel=0.01)
        m.box((0.02, 0.02, 0.08), (0.255, 0.05, 0.15), "red", bevel=0.0)
        for i, color in enumerate(("budgie", "mail", "headlight")):
            m.ball(0.035, (-0.09 + i * 0.09, 0.02, 0.3), color, sub=1)
        grip(m, 0.1)
    return m


def note():
    """What a scream looks like: a note with sharp edges."""
    m = Model("note", seed=29)
    m.ball(0.16, (0, 0, 0), "wave", (1.2, 0.95, 0.7), sub=2)
    m.rod((0.15, 0, 0), (0.15, 0.62, 0.0), 0.035, "wave", seg=6)
    m.box((0.26, 0.09, 0.06), (0.26, 0.55, 0.0), "wave", (0, 0, -0.5), 0.01)
    return m


def weapon_stairlift():
    """The rail from the stairs, two magnets, and a seat with a belt that nobody will use."""
    m = Model("weapon_stairlift", seed=30)
    with m.at(WEAPON):
        for side in (-1, 1):
            m.box((0.07, 1.5, 0.11), (side * 0.17, -0.3, 0), "metal", bevel=0.015)
            m.box((0.03, 1.5, 0.05), (side * 0.12, -0.3, 0.03), "zap", bevel=0.005)
            for i in range(5):
                m.box((0.11, 0.09, 0.17), (side * 0.18, 0.28 - i * 0.29, 0), "gunmetal", bevel=0.02)
                m.box((0.12, 0.03, 0.18), (side * 0.18, 0.28 - i * 0.29, 0), "mail", bevel=0.005)
            m.box((0.09, 0.05, 0.14), (side * 0.17, -1.06, 0), "red", bevel=0.01)
        m.box((0.5, 0.34, 0.22), (0, 0.34, -0.02), "rubber", bevel=0.04)
        # The next seat, ready to go.
        with m.at((0, 0.02, 0.1), (0, 0, 0), 0.62):
            seat(m)
        m.box((0.14, 0.1, 0.03), (0.17, 0.4, 0.12), "gunmetal", bevel=0.005)
        m.rod((0.14, 0.4, 0.13), (0.14, 0.4, 0.155), 0.022, "cross", seg=8)
        m.rod((0.2, 0.4, 0.13), (0.2, 0.4, 0.155), 0.022, "red", seg=8)
    return m


def seat(m):
    """An upholstered seat with its back to +Y."""
    m.box((0.5, 0.5, 0.13), (0, 0, 0.06), "slipper", bevel=0.05)
    m.box((0.5, 0.13, 0.52), (0, 0.27, 0.32), "slipper", (-0.12, 0, 0), 0.05)
    for side in (-1, 1):
        m.box((0.08, 0.42, 0.07), (side * 0.29, 0.0, 0.27), "timber", bevel=0.02)
        m.rod((side * 0.29, -0.14, 0.05), (side * 0.29, -0.14, 0.26), 0.025, "metal", seg=6)


def stair_seat():
    """An empty seat at 320 kilometers per hour, glowing at the front."""
    m = Model("stair_seat", seed=31)
    with m.at((0, 0.1, -0.2), (0, 0, 0), 1.35):
        seat(m)
        for side in (-1, 1):
            m.rod((side * 0.2, 0.3, 0.0), (side * 0.2, 1.9, 0.0), 0.06, "zap", 0.0, seg=6)
    m.rod((0, -0.35, 0), (0, -0.9, 0), 0.32, "zap", 0.0, seg=10)
    m.rod((0, 0.5, 0.1), (0, 3.4, 0.1), 0.2, "flash", 0.0, seg=8)
    return m


def splinter():
    """What flies off when the stick hits."""
    m = Model("splinter", seed=32)
    m.rod((0, 0.3, 0), (0, -0.4, 0), 0.07, "wood", 0.0, seg=4)
    m.rod((0, 0.3, 0), (0, 0.45, 0), 0.07, "timber", 0.02, seg=4)
    return m


ALL = [
    weapon_walking_stick, weapon_teeth, weapon_soup, weapon_slipper, weapon_mines, weapon_needles,
    weapon_budgies, weapon_remote, weapon_flame, weapon_feedback, weapon_stairlift,
    splinter, teeth, soup, slipper, tablet, needle, budgie, signal, flame, note, stair_seat,
]
