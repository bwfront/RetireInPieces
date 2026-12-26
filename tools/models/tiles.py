"""Ground tiles of the town map: 20 x 20 m, joined edge to edge.

Everything repeats at the borders: lawn, road, sidewalks, and cobbles continue on the next tile.
"""

import math

from kit import Model

HALF = 10.0
ROAD = 4.0
WALK = 7.1
# Heights stay below 0.03, so nobody sinks into a sidewalk.
ASPHALT, PATCH, MARKING, BED, STONE = 0.005, 0.008, 0.011, 0.012, 0.026
# Curb stone and three slabs, as shares of the sidewalk's width.
LANES = (0.0, 0.075, 0.383, 0.692, 1.0)
DASHES = (-7.5, -2.5, 2.5, 7.5)


def flat(points, z, color):
    """A horizontal face from corners in counterclockwise order."""
    return [(x, y, z) for x, y in points], color


def mix(a, b, t):
    return (a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t)


def unit(start, end):
    length = math.dist(start, end)
    return ((end[0] - start[0]) / length, (end[1] - start[1]) / length)


def polar(center, radius, angle):
    return (center[0] + radius * math.cos(angle), center[1] + radius * math.sin(angle))


def ground(name, seed, color="grass", exits=()):
    """The base plate. Its sides reach down, so not even a sliver of sky shows between two tiles."""
    m = Model(name, seed)
    faces = [flat([(-HALF, -HALF), (HALF, -HALF), (HALF, HALF), (-HALF, HALF)], 0.0, color)]
    for side in range(4):
        with_road = "SENW"[side] in exits
        cuts = (-HALF, -ROAD, ROAD, HALF) if with_road else (-HALF, HALF)
        turn = side * math.pi / 2
        c, s = round(math.cos(turn)), round(math.sin(turn))
        for index, (a, b) in enumerate(zip(cuts, cuts[1:])):
            corners = [(a, -HALF, -0.3), (b, -HALF, -0.3), (b, -HALF, 0.0), (a, -HALF, 0.0)]
            shade = "asphalt" if with_road and index == 1 else color
            faces.append(([(x * c - y * s, x * s + y * c, z) for x, y, z in corners], shade))
    m.surface(faces)
    return m


def slab(corners, z, color, gap=0.018, bevel=0.03):
    """A stone with beveled edges and no underside: five faces."""
    count = len(corners)

    def shrink(amount):
        result = []
        for before, here, after in zip(corners[-1:] + corners[:-1], corners, corners[1:] + corners[:1]):
            u, v = unit(here, before), unit(here, after)
            sine = abs(u[0] * v[1] - u[1] * v[0])
            result.append(tuple(h + (p + q) * amount / sine for h, p, q in zip(here, u, v)))
        return result

    low = [(x, y, BED) for x, y in shrink(gap)]
    top = [(x, y, z) for x, y in shrink(gap + bevel)]
    faces = [(top, color)]
    for i in range(count):
        n = (i + 1) % count
        faces.append(([low[i], low[n], top[n], top[i]], color))
    return faces


def sidewalk(m, sections):
    """Curb and slabs between cross-sections of (curb point, lawn point).

    The sections run so that the lawn is on the right-hand side of the walking direction.
    """
    faces = []
    for (curb, lawn), (next_curb, next_lawn) in zip(sections, sections[1:]):
        faces.append(flat([curb, lawn, next_lawn, next_curb], BED, "joint"))
        for lane, (a, b) in enumerate(zip(LANES, LANES[1:])):
            corners = [mix(curb, lawn, a), mix(curb, lawn, b), mix(next_curb, next_lawn, b), mix(next_curb, next_lawn, a)]
            color = "stone" if lane == 0 else "paving" if m.random.random() < 0.78 else "paving_dark"
            faces += slab(corners, STONE - m.random.uniform(0.0, 0.004), color)
    m.surface(faces)


def straight(start, end, side=1):
    """Sections along a road in Y direction; `side` is the side of the road."""
    count = round(abs(end - start))
    rows = [start + (end - start) * i / count for i in range(count + 1)]
    return [((side * ROAD, y), (side * WALK, y)) for y in rows]


def turned_sections(sections, angle):
    c, s = math.cos(angle), math.sin(angle)
    return [tuple((x * c - y * s, x * s + y * c) for x, y in section) for section in sections]


def block_corner():
    """Sidewalk around the block in the north-east of a crossing, from the +X arm to the +Y arm."""
    arm = [((10 - i, ROAD), (10 - i, WALK)) for i in range(2)]
    # The curb runs in a wide arc, the lawn keeps a small one.
    pivot = (8.0, 8.0)
    arc = [(polar(pivot, 4.0, a), polar(pivot, 0.9, a))
           for a in (math.radians(270 - 90 * i / 7) for i in range(8))]
    out = [((ROAD, 9 + i), (WALK, 9 + i)) for i in range(2)]
    return arm + arc + out


def tufts(m, count, free, size=(0.10, 0.26)):
    """Grass blades wherever `free(x, y)` says there is lawn."""
    placed = 0
    while placed < count:
        x, y = m.random.uniform(-9.7, 9.7), m.random.uniform(-9.7, 9.7)
        if not free(x, y):
            continue
        placed += 1
        for _ in range(2):
            dx, dy = m.random.uniform(-0.09, 0.09), m.random.uniform(-0.09, 0.09)
            tall = m.random.uniform(*size)
            m.rod((x + dx, y + dy, -0.02), (x + dx * 2.2, y + dy * 2.2, tall), 0.05, "grass_dark", 0.0, seg=3)


def meadow(m, spots, free, reach=(0.9, 1.9)):
    """Irregular patches of lighter and darker lawn."""
    faces = []
    for index in range(spots):
        for _ in range(60):
            x, y = m.random.uniform(-8, 8), m.random.uniform(-8, 8)
            size = m.random.uniform(*reach)
            edge = [polar((x, y), size, i * math.tau / 8) for i in range(8)]
            if all(free(*p) and max(abs(p[0]), abs(p[1])) < 9.8 for p in edge):
                break
        else:
            continue
        points = [polar((x, y), size * m.random.uniform(0.86, 1.0), i * math.tau / 14) for i in range(14)]
        faces.append(flat(points, 0.003 + index * 0.0004, "grass_light" if index % 3 else "grass_deep"))
    if faces:
        m.surface(faces)


def daisies(m, count, free, colors=("white", "mail", "white", "geranium")):
    for _ in range(count):
        for _ in range(60):
            x, y = m.random.uniform(-9.2, 9.2), m.random.uniform(-9.2, 9.2)
            if free(x, y):
                break
        else:
            continue
        color = m.random.choice(colors)
        for _ in range(m.random.randint(2, 4)):
            px, py, z = x + m.random.uniform(-0.3, 0.3), y + m.random.uniform(-0.3, 0.3), m.random.uniform(0.1, 0.19)
            m.rod((px, py, -0.01), (px, py, z), 0.012, "hedge", seg=3)
            m.rod((px, py, z), (px, py, z + 0.03), 0.065, color, 0.05, seg=6)
            m.rod((px, py, z + 0.03), (px, py, z + 0.05), 0.025, "mail" if color != "mail" else "wood", seg=4)


def dash(x, y, angle=0.0, size=(0.16, 2.3), z=MARKING, color="white"):
    c, s = math.cos(angle), math.sin(angle)
    corners = [(a * size[0] / 2, b * size[1] / 2) for a, b in ((-1, -1), (1, -1), (1, 1), (-1, 1))]
    return flat([(x + a * c - b * s, y + a * s + b * c) for a, b in corners], z, color)


def repairs(m, spots):
    """Asphalt patches from forty years of saving money."""
    m.surface([dash(x, y, m.random.uniform(-0.15, 0.15), (m.random.uniform(0.6, 1.5), m.random.uniform(0.6, 1.7)),
                    PATCH + i * 0.0004, "asphalt_dark") for i, (x, y) in enumerate(spots)])


def manhole(m, x, y):
    ring = [polar((x, y), 0.42, i * math.tau / 14) for i in range(14)]
    lid = [polar((x, y), 0.34, i * math.tau / 14) for i in range(14)]
    bars = [dash(x, y + (i - 1.5) * 0.14, size=(0.4, 0.05), z=0.016, color="concrete_dark") for i in range(4)]
    m.surface([flat(ring, 0.010, "concrete_dark"), flat(lid, 0.013, "gunmetal"), *bars])


def drain(m, x, y):
    m.surface([dash(x, y, size=(0.36, 0.56), z=0.010, color="gunmetal")]
              + [dash(x, y + (i - 2) * 0.1, size=(0.28, 0.04), z=0.013, color="stone") for i in range(5)])


def zebra(angle):
    c, s = round(math.cos(angle)), round(math.sin(angle))
    faces = []
    for i in range(7):
        x = -3.24 + i * 1.08
        corners = [(x - 0.27, -9.5), (x + 0.27, -9.5), (x + 0.27, -7.3), (x - 0.27, -7.3)]
        faces.append(flat([(a * c - b * s, a * s + b * c) for a, b in corners], MARKING, "white"))
    return faces


def asphalt(m, points):
    m.surface([flat(points, ASPHALT, "asphalt")])


def beside(x, y):
    return abs(x) > WALK + 0.35


def tile_road():
    m = ground("tile_road", 31, exits="SN")
    asphalt(m, [(-ROAD, -HALF), (ROAD, -HALF), (ROAD, HALF), (-ROAD, HALF)])
    sidewalk(m, straight(-HALF, HALF))
    sidewalk(m, straight(HALF, -HALF, -1))
    m.surface([dash(0, y) for y in DASHES])
    repairs(m, [(-2.2, -6.1), (1.9, 1.4), (-1.6, 5.2)])
    manhole(m, 1.7, -3.9)
    drain(m, 3.75, 6.0)
    drain(m, -3.75, -1.0)
    tufts(m, 62, beside)
    daisies(m, 5, beside)
    return m


def tile_cross():
    m = ground("tile_cross", 32, exits="SENW")
    corner = block_corner()
    outline = []
    for quarter in range(4):
        outline += [curb for curb, _ in turned_sections(corner, quarter * math.pi / 2)]
        sidewalk(m, turned_sections(corner, quarter * math.pi / 2))
    asphalt(m, outline)
    m.surface([face for quarter in range(4) for face in zebra(quarter * math.pi / 2)])
    repairs(m, [(-2.6, 1.8), (1.5, -3.0), (3.1, 2.7)])
    manhole(m, -0.9, -1.1)
    free = lambda x, y: abs(x) > 7.5 and abs(y) > 7.5  # noqa: E731
    tufts(m, 32, free)
    daisies(m, 4, free)
    return m


def tile_tee():
    m = ground("tile_tee", 33, exits="SEN")
    north, south = block_corner(), turned_sections(block_corner(), -math.pi / 2)
    west = straight(HALF, -HALF, -1)
    for sections in (north, south, west):
        sidewalk(m, sections)
    asphalt(m, [curb for sections in (south, north, (west[0], west[-1])) for curb, _ in sections])
    m.surface(zebra(math.pi / 2) + [dash(0, y) for y in DASHES])
    repairs(m, [(-2.3, 3.2), (2.4, -1.2), (6.0, 1.9)])
    manhole(m, 1.6, 2.1)
    drain(m, -3.75, -5.0)
    free = lambda x, y: x < -7.45 or (x > 7.5 and abs(y) > 7.5)  # noqa: E731
    tufts(m, 46, free)
    daisies(m, 5, free)
    return m


def tile_corner():
    m = ground("tile_corner", 34, exits="SE")
    pivot = (HALF, -HALF)

    def arc(radius, count):
        return [polar(pivot, radius, math.radians(180 - 90 * i / count)) for i in range(count + 1)]

    asphalt(m, arc(6.0, 10) + arc(14.0, 24)[::-1])
    outer = list(zip(arc(14.0, 24), arc(17.1, 24)))
    sidewalk(m, outer[::-1])
    sidewalk(m, list(zip(arc(6.0, 10), arc(2.9, 10))))
    marks = []
    for i in range(3):
        for part in range(3):
            angle = math.radians(180 - 15 - i * 30 + (part - 1) * 4.4)
            marks.append(dash(*polar(pivot, 10, angle), angle, (0.16, 0.8)))
    m.surface(marks)
    repairs(m, [polar(pivot, 12.1, 2.7), polar(pivot, 7.6, 2.2), polar(pivot, 12.4, 1.9)])
    manhole(m, *polar(pivot, 8.2, 2.75))
    free = lambda x, y: not 2.6 < math.hypot(x - 10, y + 10) < 17.45  # noqa: E731
    tufts(m, 58, free)
    meadow(m, 3, free)
    daisies(m, 7, free)
    return m


def tile_end():
    """Turning circle. Somebody did not make it across; the police have been and gone."""
    m = ground("tile_end", 35, exits="S")
    middle = (0.0, 0.4)
    inner, outer = 6.2, 9.3
    curb_y, lawn_y = middle[1] - math.sqrt(inner**2 - ROAD**2), middle[1] - math.sqrt(outer**2 - WALK**2)
    sections = straight(-HALF, -7.0)
    for i in range(1, 3):
        sections.append(((ROAD, -7 + (curb_y + 7) * i / 2), (WALK, -7 + (lawn_y + 7) * i / 2)))
    low = (math.asin((curb_y - middle[1]) / inner), math.asin((lawn_y - middle[1]) / outer))
    for i in range(1, 16):
        curb, lawn = (a + (math.pi / 2 - a) * i / 15 for a in low)
        sections.append((polar(middle, inner, curb), polar(middle, outer, lawn)))
    mirrored = [((-a[0], a[1]), (-b[0], b[1])) for a, b in sections][::-1]
    sidewalk(m, sections)
    sidewalk(m, mirrored)
    asphalt(m, [curb for curb, _ in sections] + [curb for curb, _ in mirrored[1:]])
    m.surface([dash(0, -7.5)])
    repairs(m, [(-2.0, -5.4), (3.3, 2.6)])
    manhole(m, 2.6, -2.6)
    chalk(m, (-1.0, 1.0), 0.5)

    def free(x, y):
        return abs(x) > 7.5 and math.hypot(x - middle[0], y - middle[1]) > 9.65

    tufts(m, 44, free)
    daisies(m, 6, free)
    return m


def chalk(m, loc, angle):
    """The outline of a pensioner with a walking stick."""
    half = [(0.0, 1.28), (0.2, 1.2), (0.26, 1.0), (0.15, 0.8), (0.4, 0.68), (0.85, 0.95), (1.0, 0.8), (0.48, 0.38),
            (0.36, -0.1), (0.5, -0.95), (0.62, -1.12), (0.3, -1.12), (0.0, -0.3)]
    half = [(x * 0.75, y * 0.75) for x, y in half]
    outline = half + [(-x * (0.9 if y > 0.4 else 1.15), y) for x, y in half[-2:0:-1]]
    stick = [(0.86, 0.7), (0.94, 0.82), (1.04, 0.74), (1.12, -0.66)]
    c, s = math.cos(angle), math.sin(angle)
    faces = []
    for points, closed in ((outline, True), (stick, False)):
        for a, b in zip(points, points[1:] + points[:1] if closed else points[1:]):
            dx, dy = b[0] - a[0], b[1] - a[1]
            x, y = (a[0] + b[0]) / 2, (a[1] + b[1]) / 2
            faces.append(dash(loc[0] + x * c - y * s, loc[1] + x * s + y * c, angle + math.atan2(dy, dx) - math.pi / 2,
                              (0.075, math.hypot(dx, dy) + 0.05)))
    m.surface(faces)


def tile_grass():
    m = ground("tile_grass", 36)
    everywhere = lambda x, y: True  # noqa: E731
    meadow(m, 7, everywhere, (1.2, 2.8))
    tufts(m, 130, everywhere)
    daisies(m, 16, everywhere)
    for _ in range(3):  # Molehills.
        x, y = m.random.uniform(-7, 7), m.random.uniform(-7, 7)
        m.rod((x, y, -0.02), (x, y, 0.16), 0.32, "soil", 0.1, seg=7)
    return m


def clipped(points):
    """Cuts a polygon at the borders of the tile."""
    for axis in (0, 1):
        for sign in (-1, 1):
            result = []
            for a, b in zip(points, points[1:] + points[:1]):
                inside_a, inside_b = a[axis] * sign <= HALF, b[axis] * sign <= HALF
                if inside_a:
                    result.append(a)
                if inside_a != inside_b:
                    result.append(mix(a, b, (HALF * sign - a[axis]) / (b[axis] - a[axis])))
            points = result
            if len(points) < 3:
                return []
    return points


def tile_plaza():
    """Cobbles in the arcs of a German market square. The pattern continues on the next tile."""
    m = ground("tile_plaza", 37, "joint")
    columns, across, rows = 8, 7, 48
    width, step = 2 * HALF / columns, 2 * HALF / rows
    shades = ("cobble", "cobble", "cobble", "cobble_warm", "cobble_warm", "cobble_dark")
    pattern = {(c, r, k): m.random.choice(shades) for c in range(columns) for r in range(rows) for k in range(across + 1)}
    faces = []

    def arch(t):
        return 0.42 * (1 - (2 * t - 1) ** 2)

    for c in range(columns):
        for r in range(-2, rows + 1):
            # Every other row is shifted by half a stone.
            cuts = [k / across for k in range(across + 1)]
            if r % 2:
                cuts = [0.0, *((k + 0.5) / across for k in range(across)), 1.0]
            for k, (a, b) in enumerate(zip(cuts, cuts[1:])):
                left, right = -HALF + (c + a) * width, -HALF + (c + b) * width
                y = -HALF + r * step
                gap = 0.022
                corners = [(left + gap, y + arch(a) + gap), (right - gap, y + arch(b) + gap),
                           (right - gap, y + arch(b) + step - gap), (left + gap, y + arch(a) + step - gap)]
                points = clipped(corners)
                if points:
                    faces.append(flat(points, 0.02, pattern[c, r % rows, k]))
    m.surface(faces)
    return m


ALL = [tile_road, tile_cross, tile_tee, tile_corner, tile_end, tile_grass, tile_plaza]
