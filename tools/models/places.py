"""Buildings and landmarks of the town map. Walls fill the footprint, only roofs and signs overhang."""

import math

from kit import Model
from objects import dentures
from town import window


def shingle(m, size, loc, color, rot=(0, 0, 0), bevel=0.03):
    """A box without underside, beveled only on top: nine faces instead of twenty-six."""
    x, y, z = size[0] / 2, size[1] / 2, size[2] / 2
    corners = ((-1, -1), (1, -1), (1, 1), (-1, 1))
    foot = [(a * x, b * y, -z) for a, b in corners]
    edge = [(a * x, b * y, z - bevel) for a, b in corners]
    top = [(a * (x - bevel), b * (y - bevel), z) for a, b in corners]
    faces = [(top, color)]
    for i in range(4):
        n = (i + 1) % 4
        faces += [([foot[i], foot[n], edge[n], edge[i]], color), ([edge[i], edge[n], top[n], top[i]], color)]
    with m.at(loc, rot):
        m.surface(faces)


def gable_roof(m, width, depth, height, rise, colors, rows, pieces, eaves=0.45, ridge="roof_dark"):
    """A tiled roof with its ridge along X, so the camera looks onto a whole slope."""
    slope = math.atan2(rise, depth / 2)
    length = math.hypot(rise, depth / 2) + eaves
    row, span = length / rows, width + 0.9
    for side in (-1, 1):
        for i in range(rows):
            along = (i + 0.5) * row
            for k in range(pieces):
                x = -span / 2 + span * (k + 0.5) / pieces
                color = colors[0] if m.random.random() < 0.7 else colors[1]
                shingle(m, (span / pieces - 0.025, row + 0.12, 0.15),
                        (x, side * along * math.cos(slope),
                         height + rise - along * math.sin(slope) + 0.13 + m.random.uniform(-0.015, 0.015)),
                        color, (-side * (slope - 0.08), 0, 0), 0.035)
    m.rod((-span / 2, 0, height + rise + 0.2), (span / 2, 0, height + rise + 0.2), 0.18, ridge, seg=8)
    return slope


def gable_wall(m, width, depth, height, rise, color):
    m.prism([(-depth / 2, 0), (depth / 2, 0), (0, rise)], width, (0, 0, height), color, (0, 0, math.pi / 2))


def on_slope(m, depth, height, rise, x, along, side=-1, lift=0.24):
    """Placement on a roof slope: X runs along the ridge, Y up the slope, Z away from the roof."""
    slope = math.atan2(rise, depth / 2)
    normal = (side * math.sin(slope), math.cos(slope))
    y, z = side * along * math.cos(slope), height + rise - along * math.sin(slope)
    turn = 0 if side < 0 else math.pi
    return m.at((x, y + normal[0] * lift, z + normal[1] * lift), (slope, 0, turn))


def skeleton(m):
    """Sitting, facing -Y, seat at z = 0.5. His number was never called."""
    m.ball(0.13, (0, -0.05, 1.32), "white", (0.95, 1.05, 1.05))
    m.box((0.14, 0.12, 0.08), (0, -0.1, 1.2), "white", bevel=0.02)
    for side in (-1, 1):
        m.ball(0.036, (side * 0.05, -0.165, 1.33), "rubber", sub=1)
        m.cable([(side * 0.2, 0.0, 1.08), (side * 0.27, 0.02, 0.82), (side * 0.14, -0.28, 0.68)], 0.028, "white", seg=5)
        m.cable([(side * 0.09, -0.02, 0.56), (side * 0.11, -0.45, 0.56), (side * 0.11, -0.46, 0.08)], 0.035, "white", seg=5)
        m.box((0.09, 0.2, 0.06), (side * 0.11, -0.52, 0.04), "slipper", bevel=0.015)
    m.rod((0, 0.02, 0.5), (0, 0.0, 1.2), 0.03, "white", seg=6)
    for i in range(4):
        m.box((0.3 - i * 0.03, 0.18, 0.04), (0, 0, 1.08 - i * 0.09), "white", bevel=0.01)
    m.box((0.26, 0.16, 0.1), (0, 0, 0.55), "white", bevel=0.03)
    m.ball(0.14, (0, -0.03, 1.43), "cap", (1.05, 1.15, 0.45))
    m.box((0.12, 0.02, 0.16), (0.14, -0.33, 0.74), "mail", (-0.6, 0, 0), 0.0)


def cross(m, size, depth):
    """Pharmacy cross in the XZ plane, facing -Y."""
    for grow, color, y in ((0.12, "white", 0.0), (0.0, "cross", -0.05)):
        arm = size / 3
        m.box((size + grow, depth, arm + grow), (0, y, 0), color, bevel=0.02)
        m.box((arm + grow, depth + 0.004, size + grow), (0, y, 0), color, bevel=0.02)


def pharmacy():
    m = Model("pharmacy", 53)
    width, depth, height, rise = 10.0, 9.0, 5.5, 3.3
    front = -depth / 2
    # Ground floor with a niche for the entrance, upper floor across the whole footprint.
    m.box((6.3, depth, 2.95), (-1.85, 0, 1.475), "white", bevel=0.0)
    m.box((3.7, depth - 1.3, 2.95), (3.15, 0.65, 1.475), "white", bevel=0.0)
    m.box((0.45, 0.45, 2.95), (4.775, front + 0.225, 1.475), "timber", bevel=0.03)
    m.box((3.5, 1.35, 0.1), (3.2, front + 0.66, 0.05), "stone", bevel=0.0)
    m.box((width, depth, height - 2.9), (0, 0, (height + 2.9) / 2), "cream", bevel=0.0)
    m.box((6.4, depth + 0.14, 0.45), (-1.87, 0, 0.22), "stone", bevel=0.04)
    m.box((0.1, depth - 1.3, 0.45), (5.03, 0.65, 0.22), "stone", bevel=0.0)
    gable_wall(m, width, depth, height, rise, "cream")
    for z, tall in ((2.98, 0.28), (height - 0.1, 0.22)):
        m.box((width + 0.14, depth + 0.14, tall), (0, 0, z), "timber", bevel=0.02)
    for turn, span, away, columns in ((0, width, depth, 4), (2, width, depth, 4), (1, depth, width, 3), (3, depth, width, 3)):
        with m.at(rot=(0, 0, turn * math.pi / 2)):
            with m.at((0, -away / 2, 0)):
                for i in range(columns + 1):
                    x = -span / 2 + 0.1 + (span - 0.2) * i / columns
                    m.box((0.2, 0.12, 2.4), (x, -0.02, 4.25), "timber", bevel=0.0)
                for side in (-1, 1):
                    m.box((0.15, 0.1, 2.3), (side * (span / 2 - 0.36), -0.015, 4.25), "timber", (0, side * 0.2, 0), 0.0)
                for i in range(columns):
                    window(m, -span / 2 + span * (i + 0.5) / columns, 4.3, "shutter", lit=m.random.random() < 0.35, box=False)
                if turn % 2:
                    slope, length = math.atan2(rise, span / 2), math.hypot(rise, span / 2)
                    for side in (-1, 1):
                        m.box((length, 0.12, 0.2), (side * span / 4, -0.02, height + rise / 2 - 0.12), "timber", (0, side * slope, 0), 0.0)
                    m.box((0.2, 0.1, rise), (0, -0.02, height + rise / 2 - 0.2), "timber", bevel=0.0)
                    m.box((1.3, 0.05, 1.3), (0, -0.02, 1.5), "white", bevel=0.0)
                    window(m, 0.0, 1.55, "shutter", box=False)
    for x in (-3.75, -1.25, 1.25, 3.75):
        m.box((1.15, 0.26, 0.2), (x, front - 0.18, 3.5), "wood", bevel=0.02)
        for i in range(6):
            m.ball(0.12, (x - 0.45 + i * 0.18, front - 0.2, 3.65), ("geranium", "leaf")[i % 2], sub=1, jitter=0.15)
    shop_window(m, -2.0, front)
    # Entrance niche: door, and a customer who still believes in the queue.
    with m.at((2.35, front + 1.3, 0)):
        m.box((1.35, 0.12, 2.35), (0, -0.03, 1.25), "white", bevel=0.02)
        m.box((1.1, 0.1, 2.1), (0, -0.08, 1.15), "cross", bevel=0.02)
        m.box((0.75, 0.05, 1.2), (0, -0.14, 1.4), "glass_lit", bevel=0.0)
        m.rod((0.42, -0.18, 0.95), (0.42, -0.18, 1.35), 0.025, "brass", seg=5)
    with m.at((4.02, front + 0.95, 0.1)):
        m.box((0.75, 0.42, 0.06), (0, 0.02, 0.47), "wood", bevel=0.01)
        for x in (-0.3, 0.3):
            m.box((0.05, 0.36, 0.45), (x, 0.02, 0.22), "gunmetal", bevel=0.0)
        skeleton(m)
    gable_roof(m, width, depth, height, rise, ("roof", "roof_alt"), 9, 11)
    for side in (-1, 1):
        with on_slope(m, depth, height, rise, 1.6 * -side, 2.75, side):
            with m.at(rot=(-math.pi / 2, 0, 0)):
                cross(m, 3.1, 0.24)
    # The sign on the corner.
    m.rod((-4.6, front, 3.95), (-4.6, front - 0.95, 3.95), 0.04, "gunmetal", seg=6)
    with m.at((-4.6, front - 0.62, 3.35), (0, 0, math.pi / 2)):
        cross(m, 0.85, 0.16)
        with m.at(rot=(0, 0, math.pi)):
            cross(m, 0.85, 0.16)
    m.box((0.8, 0.8, 1.5), (-3.2, 1.6, height + rise - 0.2), "stone", bevel=0.04)
    m.box((1.0, 1.0, 0.18), (-3.2, 1.6, height + rise + 0.6), "roof_dark", bevel=0.04)
    return m


def shop_window(m, x, front):
    with m.at((x, front, 0)):
        m.box((5.5, 0.3, 2.1), (0, -0.05, 1.5), "shutter", bevel=0.03)
        m.box((5.2, 0.06, 1.75), (0, -0.2, 1.52), "glass_lit", bevel=0.0)
        m.box((5.6, 0.42, 0.12), (0, -0.16, 0.6), "wood", bevel=0.02)
        for i in range(1, 3):
            m.box((0.08, 0.1, 1.75), (-2.6 + 5.2 * i / 3, -0.24, 1.52), "shutter", bevel=0.0)
        # Display: tonic, a golden mortar, and the family pack.
        bottles = ((-2.25, "roof_dark", 0.85), (-1.85, "pill_blue", 0.65), (-1.4, "leaf", 0.95), (1.25, "carrot", 0.7), (1.65, "roof_dark", 0.95), (2.1, "cardigan_oma", 0.75))
        for px, color, tall in bottles:
            m.rod((px, -0.27, 0.66), (px, -0.27, 0.66 + tall * 0.7), 0.15, color, seg=8, bevel=0.02)
            m.rod((px, -0.27, 0.66 + tall * 0.7), (px, -0.27, 0.66 + tall), 0.06, "white", seg=6)
            m.box((0.2, 0.02, 0.2), (px, -0.42, 0.66 + tall * 0.35), "white", bevel=0.0)
        m.turned([(0.2, 0), (0.12, 0.12), (0.24, 0.2), (0.34, 0.62), (0.3, 0.62), (0.2, 0.3)], (0, -0.24, 0.66), "gold", seg=12)
        m.rod((0.05, -0.24, 1.1), (0.4, -0.27, 1.65), 0.06, "gold", 0.09, seg=8)
        # Striped awning.
        for i in range(11):
            m.box((0.5, 1.0, 0.07), (-2.6 + i * 0.52, -0.5, 2.62), "white" if i % 2 else "cross", (0.45, 0, 0), 0.0)
            m.box((0.5, 0.05, 0.2), (-2.6 + i * 0.52, -0.94, 2.33), "white" if i % 2 else "cross", bevel=0.0)


def antler(m, side, thick=0.09):
    beam = [(side * 0.12, 0, 0.1), (side * 0.45, 0, 0.42), (side * 0.95, 0.05, 0.75), (side * 1.25, 0.05, 1.25), (side * 1.2, 0, 1.8)]
    m.cable(beam, [thick, thick, thick * 0.85, thick * 0.7, 0.02], "plank", seg=6)
    for (x, y, z), (tx, tz) in ((beam[1], (0.1, 0.55)), (beam[2], (-0.12, 0.7)), (beam[3], (0.4, 0.5)), (beam[1], (0.5, -0.05))):
        m.rod((x, y, z), (x + side * tx, y - 0.12, z + tz), thick * 0.75, "plank", 0.015, seg=6)


def target(m, radius):
    """Rings on the XY plane. The holes are all around it, which is why the pensioners were drafted."""
    for index, (share, color) in enumerate(((1.0, "timber"), (0.94, "white"), (0.78, "rubber"), (0.6, "white"), (0.42, "red"), (0.2, "mail"))):
        m.rod((0, 0, -0.02), (0, 0, 0.05 + index * 0.02), radius * share, color, seg=24)
    for _ in range(19):
        angle, reach = m.random.uniform(0, math.tau), radius * m.random.uniform(1.06, 1.42)
        x, y = reach * math.cos(angle), reach * math.sin(angle)
        m.rod((x, y, -0.02), (x, y, 0.03), 0.1, "timber", seg=7)
        m.rod((x, y, 0), (x, y, 0.045), 0.06, "rubber", seg=7)
    m.rod((radius * 0.86, 0.12, 0), (radius * 0.86, 0.12, 0.09), 0.07, "timber", seg=7)


def bunting(m, start, end, sag, count, colors=("white", "cross", "white", "red")):
    points = [[s + (e - s) * i / count for s, e in zip(start, end)] for i in range(count + 1)]
    points = [(x, y, z - sag * 4 * (i / count) * (1 - i / count)) for i, (x, y, z) in enumerate(points)]
    m.cable(points, 0.02, "white", seg=3)
    for i, (a, b) in enumerate(zip(points, points[1:])):
        a, b = ([p + (q - p) * t for p, q in zip(a, b)] for t in (0.12, 0.88))
        tip = [(p + q) / 2 for p, q in zip(a, b)]
        tip = (tip[0], tip[1] - 0.1, tip[2] - 0.42)
        color = colors[i % len(colors)]
        m.surface([([a, tip, b], color), ([b, tip, a], color)])


def boards(m, width, height, colors, step=0.5, base=0.0):
    """Vertical boards on the plane y = 0, facing -Y."""
    count = round(width / step)
    for i in range(count):
        shingle(m, (width / count - 0.02, height, 0.1), (-width / 2 + width * (i + 0.5) / count, 0.0, base + height / 2),
                m.random.choice(colors), (math.pi / 2, 0, 0), 0.025)


def lodge_window(m, x, z, lit):
    m.box((1.3, 0.14, 1.15), (x, -0.07, z), "white", bevel=0.02)
    m.box((1.1, 0.06, 0.95), (x, -0.13, z), "glass_lit" if lit else "glass", bevel=0.0)
    m.box((0.06, 0.05, 0.95), (x, -0.17, z), "white", bevel=0.0)
    m.box((1.1, 0.05, 0.06), (x, -0.17, z), "white", bevel=0.0)
    for side in (-1, 1):
        m.box((0.5, 0.08, 1.15), (x + side * 0.92, -0.09, z), "shutter", bevel=0.02)
        m.box((0.18, 0.02, 0.18), (x + side * 0.92, -0.135, z + 0.2), "white", (0, math.pi / 4, 0), 0.0)


def rifle_club():
    m = Model("rifle_club", 54)
    width, depth, height, rise = 12.0, 9.0, 3.5, 3.9
    m.box((width - 0.1, depth - 0.1, height), (0, 0, height / 2), "timber", bevel=0.0)
    gable_wall(m, width - 0.1, depth - 0.1, height, rise, "plank_dark")
    m.box((width + 0.08, depth + 0.08, 0.5), (0, 0, 0.25), "stone", bevel=0.05)
    for turn, span, away in ((0, width, depth), (2, width, depth), (1, depth, width), (3, depth, width)):
        with m.at(rot=(0, 0, turn * math.pi / 2)):
            with m.at((0, -away / 2, 0)):
                boards(m, span, height - 0.5, ("plank", "plank", "plank_dark"), 0.5, 0.5)
                for side in (-1, 1):
                    m.box((0.3, 0.3, height), (side * (span / 2 - 0.12), 0.1, height / 2), "timber", bevel=0.03)
                if turn == 0:
                    for x in (-4.0, 4.0):
                        lodge_window(m, x, 1.95, True)
                elif turn == 2:
                    for x in (-4.0, 0.0, 4.0):
                        lodge_window(m, x, 1.95, False)
                else:
                    lodge_window(m, -2.2, 1.95, False)
                    lodge_window(m, 2.2, 1.95, True)
                    m.box((span, 0.2, 0.24), (0, -0.05, height), "timber", bevel=0.02)
                    with m.at((0, -0.06, height + 1.25), (math.pi / 2, 0, 0)):
                        target(m, 0.8)
    # Double door below a pair of crossed rifles.
    y = -depth / 2
    m.box((2.4, 0.2, 2.5), (0, y - 0.05, 1.45), "timber", bevel=0.03)
    for side in (-1, 1):
        m.box((1.02, 0.1, 2.2), (side * 0.53, y - 0.15, 1.4), "shutter", bevel=0.02)
        m.box((0.7, 0.03, 0.7), (side * 0.53, y - 0.21, 0.95), "roof_moss", (0, math.pi / 4, 0), 0.0)
        m.box((0.5, 0.04, 0.45), (side * 0.53, y - 0.21, 2.0), "glass_lit", bevel=0.0)
        m.ball(0.06, (side * 0.12, y - 0.24, 1.3), "brass", sub=1)
        with m.at((0, y - 0.24, 2.88), (0, side * 1.25, 0)):
            m.box((0.1, 0.08, 1.0), (0, 0, -0.45), "wood", bevel=0.02)
            m.rod((0, 0, 0), (0, 0, 0.75), 0.035, "gunmetal", seg=6)
    m.box((2.8, 0.7, 0.16), (0, y - 0.25, 0.1), "stone", bevel=0.03)
    gable_roof(m, width, depth, height, rise, ("roof_green", "roof_moss"), 9, 12, 0.6, "timber")
    for side in (-1, 1):
        with on_slope(m, depth, height, rise, side * 2.6, 3.0, side, 0.25):
            target(m, 1.75)
    # Trophy on the ridge, big enough to be seen from space.
    with m.at((-2.6, -0.1, height + rise + 0.25), (0.25, 0, 0), 1.25):
        m.prism([(-0.5, 0.75), (0.5, 0.75), (0.42, 0.05), (0, -0.35), (-0.42, 0.05)], 0.14, (0, 0.08, 0.1), "timber", bevel=0.03)
        m.ball(0.2, (0, -0.1, 0.42), "white", (1.0, 0.8, 1.1))
        m.rod((0, -0.14, 0.4), (0, -0.28, 0.0), 0.15, "white", 0.08, seg=8)
        for side in (-1, 1):
            m.ball(0.055, (side * 0.09, -0.25, 0.4), "rubber", sub=1)
            with m.at((0, 0, 0.42)):
                antler(m, side)
    # The wooden bird on its pole has lost half of itself to the annual shooting match.
    top = height + rise + 2.5
    m.rod((4.9, 0.5, height + rise - 0.8), (4.9, 0.5, top), 0.09, "white", seg=8)
    with m.at((4.9, 0.4, top + 0.45), (0.2, 0, 0), 1.2):
        m.prism([(-0.24, -0.4), (0.24, -0.4), (0.3, 0.2), (0.1, 0.5), (-0.1, 0.5), (-0.3, 0.2)], 0.14, (0, 0, 0), "gold", bevel=0.02)
        m.prism([(-0.13, 0), (0.13, 0), (0.12, 0.26), (-0.3, 0.12)], 0.14, (0, 0, 0.48), "gold", bevel=0.02)
        m.prism([(0, 0.25), (0.75, 0.62), (0.95, 0.2), (0.7, 0.15), (0.72, -0.15), (0.45, -0.05), (0.4, -0.3), (0, -0.2)], 0.1, (0.22, 0, 0), "gold", bevel=0.015)
        m.prism([(0, 0.22), (-0.3, 0.38), (-0.22, 0.2), (-0.38, 0.1), (-0.15, 0.02), (-0.25, -0.12), (0, -0.15)], 0.1, (-0.22, 0, 0), "gold", bevel=0.015)
        m.prism([(-0.12, 0), (0.12, 0), (0.3, -0.4), (0.05, -0.3), (-0.2, -0.42)], 0.1, (0, 0, -0.36), "gold", bevel=0.015)
        for x, z in ((0.05, 0.05), (-0.1, 0.25), (0.6, 0.25), (0.1, -0.2)):
            m.rod((x, -0.06, z), (x, -0.09, z), 0.05, "rubber", seg=6)
    crown = height + rise + 2.75
    bunting(m, (4.9, 0.4, top - 0.1), (-1.15, -0.75, crown), 0.7, 11)
    bunting(m, (4.9, 0.4, top - 0.1), (6.2, -5.0, height - 0.15), 0.25, 8)
    bunting(m, (-4.05, -0.75, crown), (-6.2, -5.0, height - 0.15), 0.25, 8)
    bunting(m, (-6.2, -5.02, height - 0.2), (6.2, -5.02, height - 0.2), 0.25, 18)
    return m


def garden_shed():
    m = Model("garden_shed", 55)
    width, height, rise = 5.0, 2.25, 1.25
    # The hut leaves a narrow porch in front, below the same roof.
    m.box((width - 0.1, 3.15, height), (0, 0.4, height / 2), "timber", bevel=0.0)
    m.box((width, 4.0, 0.14), (0, 0, 0.07), "plank_dark", bevel=0.02)
    gable_wall(m, width - 0.1, 3.9, height, rise, "plank_dark")
    paint = ("shutter", "shutter", "neck_green")
    for turn, span, spot in ((0, width, (0, -1.2)), (2, width, (0, -2.0)), (1, 3.2, (0.4, -2.5)), (3, 3.2, (-0.4, -2.5))):
        with m.at(rot=(0, 0, turn * math.pi / 2)):
            with m.at((*spot, 0)):
                boards(m, span, height - 0.14, paint, 0.42, 0.14)
    for x in (-2.38, 2.38):
        m.box((0.16, 0.16, height), (x, -1.88, height / 2), "white", bevel=0.02)
        m.box((0.18, 0.18, height), (x, -1.22, height / 2), "white", bevel=0.02)
    m.box((width, 0.12, 0.18), (0, -1.88, height - 0.02), "white", bevel=0.02)
    # Door with a heart, the last thing many people see.
    m.box((1.0, 0.12, 1.85), (0.15, -1.27, 1.1), "white", bevel=0.02)
    m.box((0.82, 0.08, 1.7), (0.15, -1.33, 1.05), "slipper", bevel=0.01)
    m.prism([(0, -0.16), (0.15, 0.02), (0.13, 0.12), (0.05, 0.13), (0, 0.07), (-0.05, 0.13), (-0.13, 0.12), (-0.15, 0.02)], 0.03,
            (0.15, -1.38, 1.5), "rubber")
    window_box(m, -1.45, -1.27, 1.4)
    with m.at((0, 0, 0)):
        shed_roof(m, width, 4.0, height, rise)
    # Rain barrel at the corner, fed by the gutter.
    with m.at((1.95, -1.62, 0.14)):
        m.turned([(0.3, 0), (0.36, 0.25), (0.38, 0.45), (0.36, 0.7), (0.31, 0.92), (0.27, 0.92), (0.27, 0.86, "water")], (0, 0, 0), "bus_blue", seg=14)
        for z in (0.2, 0.66):
            m.turned([(0.375, z), (0.385, z + 0.06)], (0, 0, 0), "gunmetal", seg=14)
    m.rod((-2.7, -2.38, height - 0.12), (2.7, -2.38, height - 0.2), 0.07, "metal", seg=6)
    m.cable([(1.95, -2.38, height - 0.2), (1.95, -2.2, height - 0.4), (1.95, -1.75, height - 0.75), (1.95, -1.7, 1.15)], 0.055, "metal", seg=6)
    # Spade, rake, and a bench for contemplating the neighbor's hedge.
    m.box((1.5, 0.4, 0.07), (-1.45, -1.62, 0.58), "wood", bevel=0.015)
    for x in (-2.05, -0.85):
        m.box((0.08, 0.36, 0.45), (x, -1.62, 0.34), "gunmetal", bevel=0.0)
    for x, lean in ((1.0, 0.09), (1.22, 0.05)):
        m.rod((x, -1.62, 0.2), (x + lean, -1.38, 1.75), 0.025, "wood", seg=5)
    m.box((0.22, 0.05, 0.3), (1.0, -1.63, 0.32), "metal", (-0.15, 0, 0), 0.015)
    m.box((0.36, 0.06, 0.06), (1.28, -1.37, 1.75), "slipper", (0, 0.05, 0), 0.0)
    for i in range(5):
        m.box((0.03, 0.05, 0.16), (1.13 + i * 0.075, -1.37, 1.84), "slipper", bevel=0.0)
    return m


def window_box(m, x, y, z):
    with m.at((x, y, z)):
        m.box((1.15, 0.12, 0.95), (0, 0, 0), "white", bevel=0.02)
        m.box((0.97, 0.06, 0.77), (0, -0.05, 0), "glass_lit", bevel=0.0)
        m.box((0.06, 0.05, 0.77), (0, -0.09, 0), "white", bevel=0.0)
        for side in (-1, 1):
            m.box((0.3, 0.04, 0.8), (side * 0.36, -0.07, 0), "curtain", (0, side * -0.12, 0), 0.0)


def shed_roof(m, width, depth, height, rise):
    """Tar paper in strips, patched with whatever was left."""
    gable_roof(m, width - 0.2, depth, height, rise, ("bus_blue", "skirt"), 4, 7, 0.4, "gunmetal")
    with on_slope(m, depth, height, rise, -1.3, 1.35, -1, 0.24):
        m.box((0.95, 0.8, 0.05), (0, 0, 0), "plank", (0, 0, 0.12), 0.015)
        for x in (-0.38, 0.38):
            for y in (-0.3, 0.3):
                m.rod((x, y, 0), (x, y, 0.045), 0.035, "metal", seg=5)
    # Stovepipe, and the club's flag: allotment law stands above federal law.
    m.rod((1.35, 0.75, height + 0.4), (1.35, 0.75, height + rise + 0.75), 0.13, "gunmetal", seg=8)
    m.rod((1.35, 0.75, height + rise + 0.73), (1.35, 0.75, height + rise + 0.9), 0.24, "gunmetal", 0.05, seg=8)
    m.rod((-2.3, 0, height + rise), (-2.3, 0, height + rise + 1.7), 0.035, "white", seg=6)
    m.box((0.95, 0.03, 0.55), (-1.8, 0, height + rise + 1.36), "mail", (0, 0.05, 0.12), 0.0)
    m.ball(0.17, (-1.8, 0, height + rise + 1.36), "red", (1, 0.25, 1))


def cabbage(m, loc, size):
    with m.at(loc, (0, 0, m.random.uniform(0, 6)), size):
        m.ball(0.17, (0, 0, 0.15), "cabbage", (1, 1, 0.9), jitter=0.04)
        for ring, (count, lean, reach, color) in enumerate(((5, 0.5, 0.15, "cabbage"), (6, 1.0, 0.2, "leaf"))):
            for i in range(count):
                with m.at((0, 0, 0.06), (0, 0, i * math.tau / count + ring * 0.4)):
                    m.prism([(-0.07, 0), (0.07, 0), (0.13, 0.15), (0.06, 0.26), (-0.06, 0.26), (-0.13, 0.15)], 0.02,
                            (0, -reach * 0.7, 0), color, (lean, 0, 0))


def garden_bed():
    m = Model("garden_bed", 56)
    m.box((3.86, 1.36, 0.3), (0, 0, 0.15), "soil", bevel=0.0)
    for side in (-1, 1):
        m.box((4.0, 0.09, 0.36), (0, side * 0.705, 0.18), "wood", bevel=0.015)
        m.box((0.09, 1.4, 0.36), (side * 1.955, 0, 0.18), "wood", bevel=0.015)
        for y in (-0.7, 0.7):
            m.box((0.13, 0.13, 0.46), (side * 1.935, y * 0.98, 0.23), "timber", bevel=0.015)
    for y in (-0.3, 0.3):
        for i in range(12):
            m.ball(m.random.uniform(0.11, 0.16), (-1.75 + i * 0.32, y + m.random.uniform(-0.05, 0.05), 0.29), "soil", (1.3, 1.1, 0.5), sub=1, jitter=0.15)
    for i, x in enumerate((-1.62, -1.05, -0.48)):
        cabbage(m, (x, -0.31, 0.3), 1.0 + 0.1 * (i % 2))
        cabbage(m, (x + 0.12, 0.31, 0.3), 1.08 - 0.1 * (i % 2))
    # Carrots, and one gardener who refused to stop working.
    for i in range(5):
        x, y = 1.12 + i * 0.16, (-0.36, -0.22)[i % 2]
        m.rod((x, y, 0.26), (x, y, 0.37), 0.045, "carrot", 0.055, seg=6)
        for k in range(3):
            m.rod((x, y, 0.36), (x + (k - 1) * 0.09, y + (k % 2) * 0.06 - 0.03, 0.62), 0.03, "leaf", 0.0, seg=3)
    with m.at((1.45, 0.32, 0.3), (0.12, 0, 0.2)):
        m.rod((0, 0, -0.05), (0, 0, 0.16), 0.05, "skin", seg=7)
        m.box((0.13, 0.06, 0.14), (0, 0, 0.22), "skin", bevel=0.02)
        m.rod((0.035, 0, 0.27), (0.05, 0, 0.42), 0.022, "skin", seg=5)
        for i in range(3):
            m.box((0.07, 0.05, 0.035), (-0.06, -0.045, 0.18 + i * 0.045), "skin_red", bevel=0.01)
        m.rod((0, 0, -0.04), (0, 0, 0.09), 0.075, "cardigan", seg=8)
    # The scarecrow wears what the last tenant left behind.
    with m.at((0.35, 0.1, 0.25), (0, 0.06, 0)):
        m.rod((0, 0, 0), (0, 0, 1.45), 0.045, "timber", seg=6)
        m.rod((-0.72, 0, 1.12), (0.72, 0, 1.16), 0.04, "timber", seg=6)
        m.box((0.46, 0.24, 0.62), (0, 0, 0.92), "cardigan_oma", bevel=0.05, taper=1.15)
        for side in (-1, 1):
            m.rod((side * 0.2, 0, 1.13), (side * 0.6, 0, 1.15), 0.1, "cardigan_oma", 0.12, seg=8)
            for k in range(4):
                m.rod((side * 0.58, 0, 1.15), (side * 0.82, (k - 1.5) * 0.07, 1.08 + (k % 2) * 0.09), 0.018, "straw", seg=3)
            m.box((0.07, 0.02, 0.07), (side * 0.075, -0.19, 1.53), "rubber", (0, 0.78, 0), 0.0)
        m.ball(0.2, (0, 0, 1.5), "straw", (0.95, 0.95, 1.05), jitter=0.02)
        m.box((0.17, 0.02, 0.025), (0, -0.19, 1.41), "rubber", bevel=0.0)
        m.rod((0, 0, 1.58), (0, 0, 1.6), 0.38, "curtain", seg=12)
        m.rod((0, 0, 1.6), (0.03, 0.02, 1.84), 0.2, "curtain", 0.13, seg=10)
        m.rod((0, 0, 1.6), (0, 0, 1.66), 0.21, "red", seg=10)
        m.box((0.06, 0.02, 0.08), (0.13, -0.16, 1.08), "red", bevel=0.0)
        m.rod((0.13, -0.15, 1.02), (0.13, -0.18, 1.02), 0.04, "gold", seg=8)
    return m


def droppings(m, loc, size, runs=2):
    """A blot with a few streaks, on a roughly horizontal spot."""
    x, y, z = loc
    m.rod((x, y, z - size * 0.15), (x, y, z + size * 0.22), size * 1.1, "white", size * 0.7, seg=9)
    for _ in range(runs):
        angle = m.random.uniform(0, math.tau)
        m.ball(size * 0.4, (x + size * 1.3 * math.cos(angle), y + size * 1.3 * math.sin(angle), z - 0.01), "white", (1, 1, 0.3), sub=1)


def statue(m):
    """The mayor's favorite: a pigeon with laurels, chest out. Real pigeons have reviewed it."""
    stone = "feather_light"
    m.ball(0.62, (0, 0.05, 0.98), stone, (0.88, 1.05, 1.05), sub=3, rot=(0.5, 0, 0))
    m.ball(0.5, (0, -0.27, 1.12), "feather", (0.95, 0.85, 1.0), sub=2)
    m.rod((0, -0.25, 1.3), (0, -0.32, 1.85), 0.36, "neck_green", 0.2, seg=10)
    m.ball(0.27, (0, -0.36, 1.98), stone, (0.95, 1.08, 1.0))
    m.rod((0, -0.58, 2.02), (0, -0.92, 1.98), 0.09, "gold", 0.02, seg=6)
    for side in (-1, 1):
        m.ball(0.06, (side * 0.2, -0.5, 2.05), "eye", sub=1)
        m.box((0.16, 0.08, 0.05), (side * 0.17, -0.55, 2.13), "feather_dark", (0, side * 0.4, side * 0.5), 0.01)
        m.rod((side * 0.2, 0, 0.55), (side * 0.22, -0.05, 0.08), 0.07, "claw", seg=6)
        for turn in (-0.5, 0, 0.5):
            m.rod((side * 0.22, -0.05, 0.05), (side * 0.22 + 0.26 * math.sin(turn), -0.05 - 0.26 * math.cos(turn), 0.03), 0.045, "claw", 0.02, seg=5)
        # Wings on the hips.
        for i, color in enumerate(("feather_dark", "feather", "feather_dark")):
            with m.at((side * (0.52 + 0.03 * i), 0.05 + 0.1 * i, 1.3 - 0.13 * i), (-0.75, side * -0.2, 0)):
                m.prism([(-0.17, 0.1), (0.17, 0.1), (0.16, -0.7), (0, -0.98), (-0.16, -0.7)], 0.1, (0, 0, 0), color, (0, 0, math.pi / 2), 0.02)
        for i in range(6):
            angle = 0.35 + i * 0.42
            m.box((0.18, 0.05, 0.09), (side * 0.265 * math.sin(angle), -0.36 - 0.275 * math.cos(angle), 2.14 + 0.03 * (i % 2)), "gold", (0, 0.35 * (-1) ** i, side * angle), 0.015)
    for i in range(3):
        m.box((0.24, 0.8, 0.07), ((i - 1) * 0.17, 0.85, 0.66 - abs(i - 1) * 0.04), "feather_dark", (-0.35, 0, (1 - i) * 0.2), 0.02)
    droppings(m, (0.03, -0.32, 2.25), 0.15, 1)
    droppings(m, (0.16, 0.18, 1.6), 0.2, 2)
    droppings(m, (-0.3, -0.12, 1.55), 0.14, 1)
    droppings(m, (0.05, 0.75, 0.82), 0.12, 1)


def fountain():
    m = Model("fountain", 57)
    m.turned([(2.46, 0), (2.46, 0.12), (2.34, 0.16), (2.34, 0.55), (2.0, 0.55), (2.0, 0.42, "water")], (0, 0, 0), "stone", seg=32)
    for i in range(20):
        with m.at(rot=(0, 0, (i + 0.5) * math.tau / 20)):
            shade = m.random.choice(("paving", "paving", "paving_dark"))
            m.prism([(-0.375, -2.48), (0.375, -2.48), (0.3, -1.96), (-0.3, -1.96)], 0.16, (0, 0, 0.62), shade, (-math.pi / 2, 0, math.pi), 0.025)
    for radius, z in ((1.5, 0.424), (1.05, 0.428)):
        ring = [(math.cos(i * math.tau / 28), math.sin(i * math.tau / 28)) for i in range(28)]
        m.surface([([(a[0] * radius, a[1] * radius, z), (b[0] * radius, b[1] * radius, z), (b[0] * (radius - 0.07), b[1] * (radius - 0.07), z),
                     (a[0] * (radius - 0.07), a[1] * (radius - 0.07), z)][::1], "white") for a, b in zip(ring, ring[1:] + ring[:1])])
    m.turned([(0.62, 0.3), (0.55, 0.7), (0.34, 0.85), (0.3, 1.15), (0.55, 1.3), (1.1, 1.48), (1.16, 1.62), (1.04, 1.62), (0.98, 1.54, "water")],
             (0, 0, 0), "paving_dark", seg=20)
    m.turned([(0.46, 1.4), (0.42, 1.75), (0.56, 1.82), (0.56, 1.95)], (0, 0, 0), "stone", seg=12)
    for i in range(6):
        angle = (i + 0.5) * math.tau / 6
        c, s = math.cos(angle), math.sin(angle)
        path = [(r * c, r * s, z) for r, z in ((1.1, 1.6), (1.25, 1.62), (1.4, 1.45), (1.52, 1.1), (1.6, 0.42))]
        m.cable(path, [0.05, 0.055, 0.05, 0.055, 0.075], "neon", seg=5)
        m.ball(0.17, (1.6 * c, 1.6 * s, 0.43), "white", (1, 1, 0.35), sub=1, jitter=0.15)
    with m.at((0, 0.03, 1.95), scale=1.08):
        statue(m)
    for i in range(11):
        angle, reach = m.random.uniform(0, math.tau), m.random.uniform(2.05, 2.38)
        droppings(m, (reach * math.cos(angle), reach * math.sin(angle), 0.71), m.random.uniform(0.07, 0.15), 1)
    for angle in (0.3, 2.1, 4.0, 5.2):
        droppings(m, (1.1 * math.cos(angle), 1.1 * math.sin(angle), 1.62), 0.11, 1)
    # Coins, and one set of teeth somebody wished on.
    for _ in range(14):
        angle, reach = m.random.uniform(0, math.tau), m.random.uniform(1.65, 1.95)
        m.rod((reach * math.cos(angle), reach * math.sin(angle), 0.42), (reach * math.cos(angle), reach * math.sin(angle), 0.432), 0.045, "gold", seg=6)
    with m.at((0.75, -1.75, 0.47), (-0.6, 0, 0.3), 1.6):
        dentures(m)
    return m


def kiosk():
    m = Model("kiosk", 58)
    width, depth, height = 4.0, 3.0, 2.6
    m.box((width - 0.06, depth - 0.06, height), (0, 0, height / 2), "cream", bevel=0.0)
    m.box((width, depth, 0.3), (0, 0, 0.15), "stone", bevel=0.03)
    for x in (-1.93, 1.93):
        for y in (-1.43, 1.43):
            m.box((0.16, 0.16, height), (x, y, height / 2), "slipper", bevel=0.02)
    for turn, span, away in ((0, width, depth), (1, depth, width), (2, width, depth), (3, depth, width)):
        with m.at(rot=(0, 0, turn * math.pi / 2)):
            with m.at((0, -away / 2, 0)):
                for i in range(round((span - 0.4) / 0.3)):
                    x = -span / 2 + 0.35 + i * 0.3
                    shingle(m, (0.28, 0.75, 0.06), (x, -0.0, 0.68), "red" if i % 2 else "white", (math.pi / 2, 0, 0), 0.015)
                if turn in (1, 3):
                    papers(m, span)
                if turn == 2:
                    m.box((1.0, 0.06, 1.95), (0.9, -0.0, 1.2), "slipper", bevel=0.02)
                m.box((span + 0.1, 0.1, 0.08), (0, -0.0, 1.1), "wood", bevel=0.01)
    counter(m, -depth / 2)
    m.box((width + 0.5, depth + 0.5, 0.16), (0, 0, height + 0.06), "slipper", bevel=0.04)
    m.box((width + 0.3, depth + 0.3, 0.06), (0, 0, height + 0.16), "cream", bevel=0.0)
    for i in range(10):
        color = "white" if i % 2 else "red"
        x = -2.2 + 4.4 * (i + 0.5) / 10
        m.box((0.44, 1.0, 0.06), (x, -1.98, height - 0.12), color, (0.5, 0, 0), 0.0)
        m.box((0.44, 0.04, 0.18), (x, -2.42, height - 0.44), color, bevel=0.0)
    with m.at((0, 0.05, height + 0.2)):
        currywurst(m)
    return m


def papers(m, span):
    """Magazines: puzzles, puzzles, and funeral insurance."""
    m.box((span - 0.6, 0.08, 1.2), (0, -0.0, 1.8), "gunmetal", bevel=0.0)
    colors = ("mail", "geranium", "bus_blue", "white", "leaf", "curtain", "cardigan_oma")
    for row in range(3):
        for i in range(5):
            x = -(span - 1.1) / 2 + (span - 1.1) * i / 4
            with m.at((x, -0.06, 1.42 + row * 0.38), (-0.15, 0, 0)):
                m.box((0.34, 0.03, 0.34), (0, 0, 0), m.random.choice(colors), bevel=0.0)
                m.box((0.2, 0.02, 0.14), (0, -0.012, -0.05), m.random.choice(("white", "skin", "char")), bevel=0.0)


def counter(m, y):
    m.box((2.9, 0.1, 1.2), (0, y - 0.0, 1.75), "glass_lit", bevel=0.0)
    m.box((3.2, 0.5, 0.1), (0, y - 0.12, 1.14), "wood", bevel=0.02)
    for x, color in ((-1.25, "geranium"), (-0.98, "mail"), (-0.71, "leaf")):
        m.rod((x, y - 0.2, 1.19), (x, y - 0.2, 1.42), 0.11, color, seg=8)
        m.rod((x, y - 0.2, 1.42), (x, y - 0.2, 1.47), 0.09, "metal", seg=8)
    m.box((0.4, 0.3, 0.05), (1.0, y - 0.15, 1.22), "white", bevel=0.01)
    # The owner has been asleep since the currency reform.
    m.box((0.62, 0.1, 0.4), (0.1, y - 0.06, 1.4), "blue", bevel=0.03)
    m.ball(0.17, (0.1, y - 0.16, 1.3), "skin", (1.15, 0.9, 0.95))
    m.ball(0.15, (0.1, y - 0.12, 1.39), "hair", (1.2, 0.95, 0.7))
    m.ball(0.05, (0.1, y - 0.31, 1.29), "skin_red", sub=1)


def currywurst(m):
    """National dish, two and a half meters long, with fork."""
    with m.at(rot=(0.16, 0, 0)):
        m.box((2.9, 1.7, 0.1), (0, 0, 0.28), "white", bevel=0.03)
        for side in (-1, 1):
            m.box((3.05, 0.09, 0.42), (0, side * 0.92, 0.42), "white", (side * -0.4, 0, 0), 0.02)
            m.box((0.09, 1.85, 0.42), (side * 1.52, 0, 0.42), "white", (0, side * 0.4, 0), 0.02)
        for i in range(6):
            with m.at((-1.12 + i * 0.44, 0.06 * (-1) ** i, 0.62), (0, 0.42, 0.1)):
                m.rod((-0.16, 0, 0), (0.16, 0, 0), 0.4, "wood", seg=12, bevel=0.05)
                m.rod((0.15, 0, 0), (0.175, 0, 0), 0.33, "skin_red", seg=12)
        for i in range(7):
            x = -1.15 + i * 0.38
            m.ball(0.27, (x, m.random.uniform(-0.16, 0.16), 0.93), "red", (1.2, 1.3, 0.42), jitter=0.12)
        m.ball(0.3, (-0.8, -0.5, 0.62), "red", (1.3, 0.8, 0.5), jitter=0.1)
        m.ball(0.3, (0.7, -0.5, 0.6), "red", (1.2, 0.9, 0.5), jitter=0.1)
        for _ in range(26):
            m.box((0.09, 0.09, 0.04), (m.random.uniform(-1.25, 1.25), m.random.uniform(-0.3, 0.3), m.random.uniform(1.02, 1.08)), "mail",
                  (0, 0, m.random.uniform(0, 1.5)), 0.0)
    with m.at((0.72, 0.12, 0.98), (0.45, 0.35, 0)):
        for x in (-0.14, 0.14):
            m.rod((x, 0, -0.3), (x, 0, 0.35), 0.03, "plank", 0.06, seg=5)
        m.box((0.42, 0.09, 0.24), (0, 0, 0.42), "plank", bevel=0.02)
        m.box((0.26, 0.08, 1.1), (0, 0, 1.0), "plank", bevel=0.02, taper=1.25)
    for x in (-1.0, 1.0):
        m.box((0.12, 1.0, 0.3), (x, 0.1, 0.14), "gunmetal", bevel=0.0)


ALL = [pharmacy, rifle_club, garden_shed, garden_bed, fountain, kiosk]
