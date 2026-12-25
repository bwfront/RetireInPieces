"""What the dead leave behind: pension points in three sizes, and the magnet that collects them."""

import math

from kit import Model


def point_small():
    """A coin. The pension fund pays in small change."""
    m = Model("point_small", 61)
    m.rod((0, -0.05, 0.3), (0, 0.05, 0.3), 0.26, "gold", seg=14, bevel=0.02)
    m.rod((0, -0.065, 0.3), (0, 0.065, 0.3), 0.17, "glow", seg=10)
    return m


def point_big():
    """A bundle of notes with a paper band."""
    m = Model("point_big", 62)
    with m.at((0, 0, 0.34), (0, 0.3, 0)):
        m.box((0.7, 0.24, 0.36), (0, 0, 0), "jet", bevel=0.03)
        m.box((0.18, 0.27, 0.39), (0, 0, 0), "white", bevel=0.01)
        m.rod((0, -0.15, 0), (0, 0.15, 0), 0.08, "glow", seg=10)
    return m


def point_huge():
    """A piggy bank that somebody has saved for thirty years."""
    m = Model("point_huge", 63)
    m.ball(0.42, (0, 0, 0.52), "wave", (1.25, 1.0, 0.95))
    m.rod((0.45, 0, 0.55), (0.62, 0, 0.55), 0.15, "wave", seg=10, bevel=0.02)
    for side in (-1, 1):
        m.rod((0.63, side * 0.06, 0.56), (0.64, side * 0.06, 0.56), 0.03, "hoodie_dark", seg=6)
        m.ball(0.045, (0.45, side * 0.2, 0.7), "eye", sub=1)
        m.box((0.1, 0.05, 0.16), (0.24, side * 0.24, 0.94), "wave", bevel=0.01)
        for along in (-0.26, 0.26):
            m.rod((along, side * 0.2, 0.0), (along, side * 0.2, 0.25), 0.09, "hoodie", seg=8)
    m.rod((0, -0.03, 1.02), (0, 0.03, 1.02), 0.15, "glow", seg=12)
    return m


def magnet():
    """A horseshoe from the shop for things nobody needs."""
    m = Model("magnet", 64)
    bend = [(0.34 * math.cos(a), 0, 0.62 - 0.34 * math.sin(a)) for a in (i * math.pi / 8 for i in range(9))]
    m.cable([(0.34, 0, 0.9), *bend, (-0.34, 0, 0.9)], 0.13, "red", seg=8)
    for side in (-1, 1):
        m.rod((side * 0.34, 0, 0.9), (side * 0.34, 0, 1.14), 0.14, "white", seg=8, bevel=0.02)
        m.cable([(side * 0.34, 0, 1.22), (side * 0.26, 0, 1.36), (side * 0.38, 0, 1.44), (side * 0.3, 0, 1.6)], 0.035, "zap", seg=4)
    return m


ALL = (point_small, point_big, point_huge, magnet)
