"""Pictures of everything without a 3D model: perks, upgrades, and signs. `build.py` saves them.

Every drawing fills a square of 128 with thick dark lines, like stickers from a pharmacy calendar.
Names: `perk_<id>`, `upgrade_<id>`, and `district_<id>` for the IDs in data/, `sign_<name>` for symbols in texts.
"""

INK, PAPER, OLD, GOLD, RED, ORANGE = "#2A1D18", "#F6F1E4", "#D9CDB4", "#FFC61A", "#C8362C", "#F2702A"
GREEN, BLUE, SKY, BROWN, WOOD, STEEL, DARK = "#5C9A3C", "#2F6FB0", "#9CCBE8", "#7A4A2A", "#B97A45", "#B9BEC6", "#5A5560"
PINK, SKIN, PLUM = "#F29BB0", "#F3C49B", "#7B3F7A"


def d(path, fill="none", stroke=INK, line=6, extra=""):
    return f'<path d="{path}" fill="{fill}" stroke="{stroke}" stroke-width="{line}" stroke-linejoin="round" stroke-linecap="round" {extra}/>'


def o(x, y, radius, fill, line=6, high=None):
    return f'<ellipse cx="{x}" cy="{y}" rx="{radius}" ry="{high or radius}" fill="{fill}" stroke="{INK}" stroke-width="{line}"/>'


def r(x, y, width, height, fill, radius=5, line=6):
    return f'<rect x="{x}" y="{y}" width="{width}" height="{height}" rx="{radius}" fill="{fill}" stroke="{INK}" stroke-width="{line}"/>'


def turn(degrees, body, x=64, y=64):
    return f'<g transform="rotate({degrees} {x} {y})">{body}</g>'


def move(x, y, body, size=1.0):
    return f'<g transform="translate({x} {y}) scale({size})">{body}</g>'


def burst(x, y, size, fill=ORANGE, inner=GOLD):
    """Something explodes. Something always does."""
    star = "M 0 -50 L 11 -21 L 38 -37 L 25 -9 L 52 -2 L 27 12 L 42 38 L 13 25 L 3 52 L -9 26 L -36 40 L -24 13 L -52 4 L -26 -9 L -40 -36 L -12 -22 Z"
    return move(x, y, d(star, fill, line=6 / size) + f'<path d="{star}" transform="scale(0.5)" fill="{inner}"/>', size)


def flame(x, y, size):
    return move(x, y, d("M 0 -34 C 6 -14 26 -8 24 14 C 23 30 10 36 0 36 C -12 36 -24 29 -24 13 C -24 2 -14 -2 -12 -14 C -4 -10 -2 -22 0 -34 Z", ORANGE, line=6 / size) + '<path d="M 0 -4 C 4 6 13 10 12 20 C 11 29 5 32 0 32 C -6 32 -12 28 -12 20 C -12 13 -4 8 0 -4 Z" fill="' + GOLD + '"/>', size)


def cross(x, y, size, fill=RED):
    a, b = size / 3, size
    return d(f"M {x - a} {y - b} H {x + a} V {y - a} H {x + b} V {y + a} H {x + a} V {y + b} H {x - a} V {y + a} H {x - b} V {y - a} H {x - a} Z", fill, line=5)


def heart(x, y, size, fill=RED):
    return move(x, y, d("M 0 36 C -44 8 -40 -30 -18 -30 C -6 -30 0 -20 0 -14 C 0 -20 6 -30 18 -30 C 40 -30 44 8 0 36 Z", fill, line=6 / size), size)


def coin(x, y, size=17):
    return o(x, y, size, GOLD, 5) + d(f"M {x + size * 0.35} {y - size * 0.4} A {size * 0.5} {size * 0.5} 0 1 0 {x + size * 0.35} {y + size * 0.4} M {x - size * 0.75} {y - size * 0.12} H {x + size * 0.1} M {x - size * 0.75} {y + size * 0.2} H {x + size * 0.1}", line=3)


def bottle(x=64, y=64, size=1.0):
    glass = d("M -10 -52 H 10 V -30 C 10 -20 22 -18 22 0 V 44 Q 22 52 14 52 H -14 Q -22 52 -22 44 V 0 C -22 -18 -10 -20 -10 -30 Z", GREEN, line=6 / size)
    shine = d("M -12 0 V 38", stroke="#A8D88A", line=5)
    return move(x, y, glass + shine + r(-22, 6, 44, 26, PAPER, 1, 5) + r(-12, -58, 24, 11, GOLD, 3, 5), size)


def speed(x, y, *lengths):
    return "".join(d(f"M {x} {y + index * 14} H {x + length}", stroke=PAPER, line=12) + d(f"M {x} {y + index * 14} H {x + length}", line=6) for index, length in enumerate(lengths))


def face(x, y, size, hair, dress):
    body = d("M -26 44 C -26 18 26 18 26 44 Z", dress, line=5 / size)
    return move(x, y, body + o(0, 0, 19, SKIN, 5 / size) + d("M -19 0 C -22 -30 22 -30 19 0 C 10 -10 -10 -10 -19 0 Z", hair, line=5 / size), size)


def flask(x, y, tilt=0):
    return turn(tilt, r(44, 34, 40, 78, RED, 8) + d("M 44 58 H 84 M 44 88 H 84", stroke=PAPER, line=6) + r(44, 34, 40, 78, "none", 8) + r(50, 12, 28, 24, STEEL, 5) + d("M 84 52 C 106 50 106 92 84 90", line=8), x, y)


def glasses(lens=SKY, y=64, width=6):
    return d(f"M 6 {y - 12} L 14 {y - 6} M 122 {y - 12} L 114 {y - 6} M 56 {y - 4} C 60 {y - 12} 68 {y - 12} 72 {y - 4}", line=width + 1) + o(35, y, 23, lens, width) + o(93, y, 23, lens, width) + d(f"M 24 {y - 4} L 34 {y - 14} M 82 {y - 4} L 92 {y - 14}", stroke="#FFFFFF", line=5)


def crutch(x, tilt):
    return turn(tilt, d(f"M {x} 26 V 114", line=13) + d(f"M {x} 26 V 114", stroke=STEEL, line=5) + r(x - 15, 14, 30, 14, DARK, 6, 5) + d(f"M {x} 60 H {x + 18}", line=12) + r(x - 6, 108, 12, 12, RED, 3, 4))


def tablet(x, y, tilt, one=RED, two=PAPER, size=1.0):
    return move(x, y, turn(tilt, f'<path d="M 0 -15 H -22 A 15 15 0 0 0 -22 15 H 0 Z" fill="{one}"/><path d="M 0 -15 H 22 A 15 15 0 0 1 22 15 H 0 Z" fill="{two}"/>' + r(-37, -15, 74, 30, "none", 15, 5) + d("M 0 -15 V 15", line=4), 0, 0), size)


def dentures(x=64, y=64, size=1.0):
    gums = d("M -44 -8 C -44 -44 44 -44 44 -8 L 38 -2 H -38 Z", PINK, line=6) + d("M -44 12 C -44 46 44 46 44 12 L 38 6 H -38 Z", PINK, line=6)
    teeth = "".join(r(-37 + index * 15, -20, 14, 19, PAPER, 4, 4) + r(-37 + index * 15, 5, 14, 19, PAPER, 4, 4) for index in range(5))
    return move(x, y, gums + teeth, size)


def gnome(x=64, y=64, size=1.0):
    beard = d("M -27 8 C -30 50 30 50 27 8 Z", PAPER, line=6)
    hat = d("M -32 4 C -24 -24 -6 -40 6 -58 C 10 -34 26 -20 32 4 C 12 -6 -12 -6 -32 4 Z", RED, line=6)
    return move(x, y, d("M -34 56 C -34 20 34 20 34 56 Z", BLUE, line=6) + beard + o(0, 10, 9, "#E8A07A", 5) + hat, size)


def pigeon(x=64, y=64, size=1.0):
    body = d("M -44 26 C -30 30 -26 20 -22 6 C -18 -14 0 -22 14 -16 C 14 -36 40 -38 42 -20 L 54 -14 L 41 -9 C 42 22 20 36 -4 34 C -20 34 -34 36 -44 26 Z", "#9AA3B5", line=6)
    wing = d("M -24 14 C -10 -6 8 -2 12 6 C 4 22 -12 24 -24 14 Z", "#6E7890", line=5)
    return move(x, y, d("M 0 34 V 46 M 12 32 V 46", stroke=ORANGE, line=5) + body + wing + o(31, -20, 4, GOLD, 3), size)


def paper(tilt=0, body="", fill=PAPER):
    return turn(tilt, d("M 28 10 H 82 L 102 30 V 118 H 28 Z", fill) + d("M 82 10 V 30 H 102", OLD, line=5) + body)


PERKS = {
    "goody_bag": d("M 26 40 L 34 118 H 94 L 102 40 Z", RED) + d("M 42 40 L 47 118 M 64 40 V 118 M 86 40 L 81 118", stroke=PAPER, line=9) + d("M 26 40 L 34 118 H 94 L 102 40 Z") + d("M 26 40 L 38 28 L 48 40 L 60 27 L 70 40 L 82 27 L 92 40 L 102 32 V 40 Z", PAPER) + turn(-14, d("M 44 36 V 8", stroke=INK, line=6) + o(44, 14, 13, GOLD, 5)) + tablet(82, 26, 60, BLUE, PAPER, 0.6),
    "second_opinion": d("M 20 60 A 45 45 0 0 1 96 34", line=16) + d("M 20 60 A 45 45 0 0 1 96 34", stroke=GOLD, line=7) + d("M 106 16 L 108 50 L 76 42 Z", GOLD) + d("M 108 68 A 45 45 0 0 1 32 94", line=16) + d("M 108 68 A 45 45 0 0 1 32 94", stroke=GOLD, line=7) + d("M 22 112 L 20 78 L 52 86 Z", GOLD) + cross(64, 64, 20),
    "deposit_slip": turn(-7, d("M 30 10 H 90 V 112 L 80 102 L 70 112 L 60 102 L 50 112 L 40 102 L 30 112 Z", PAPER) + d("M 42 28 H 78 M 42 44 H 70 M 42 60 H 66", stroke="#8C7F70", line=6) + d("M 42 80 H 62", stroke=RED, line=8)) + bottle(92, 78, 0.78),
    "senior_ticket": turn(-14, d("M 8 40 H 120 V 56 A 9 9 0 0 0 120 74 V 90 H 8 V 74 A 9 9 0 0 0 8 56 Z", GOLD) + d("M 88 42 V 88", line=4, extra='stroke-dasharray="6 9"') + r(22, 50, 54, 26, RED, 6, 5) + d("M 28 56 H 70 V 64 H 28 Z", SKY, line=3) + o(35, 78, 6, DARK, 4) + o(63, 78, 6, DARK, 4)) + speed(78, 98, 34, 20),
    "death_benefit": turn(12, d("M 46 8 H 82 L 100 42 L 84 120 H 44 L 28 42 Z", WOOD) + d("M 50 18 H 78 L 90 43 L 77 111 H 51 L 38 43 Z", "none", stroke=BROWN, line=5) + d("M 64 34 V 74 M 50 48 H 78", stroke=GOLD, line=8)) + coin(94, 92, 22) + coin(66, 106, 16),
    "large_family": face(30, 54, 0.95, "#D8D3CC", BLUE) + face(98, 54, 0.95, "#D8D3CC", PLUM) + face(64, 40, 1.12, "#EFEAE2", RED) + face(44, 92, 0.72, BROWN, GREEN) + face(84, 92, 0.72, ORANGE, GOLD),
    "rollator": speed(4, 48, 24, 34, 18) + d("M 46 98 L 58 38 H 92 L 104 98 M 52 72 H 98 M 92 38 C 92 26 104 24 112 26", line=15) + d("M 46 98 L 58 38 H 92 L 104 98 M 52 72 H 98 M 92 38 C 92 26 104 24 112 26", stroke=STEEL, line=6) + r(58, 58, 34, 18, RED, 4, 5) + o(46, 104, 13, DARK) + o(104, 104, 13, DARK) + flame(20, 100, 0.48) + o(46, 104, 4, STEEL, 0) + o(104, 104, 4, STEEL, 0),
    "pigeon_feeder": pigeon(60, 66, 1.0) + heart(102, 24, 0.5) + "".join(o(x, y, 4, WOOD, 3) for x, y in ((26, 116), (44, 119), (92, 117), (108, 112), (74, 121))),
    "attic_find": d("M 8 66 L 64 12 L 120 66 L 108 76 V 116 H 20 V 76 Z", OLD) + d("M 8 66 L 64 12 L 120 66 L 110 77 L 64 34 L 18 77 Z", RED) + turn(-24, r(30, 82, 56, 13, DARK, 4, 5) + d("M 82 82 L 108 80 V 104 L 84 95 Z", WOOD, line=5)) + d("M 94 42 V 20 H 106 V 54", WOOD, line=5),
    "elbows": d("M 16 104 L 78 82 L 30 34", line=47) + d("M 16 104 L 78 82 L 44 48", stroke=BLUE, line=35) + d("M 38 42 L 28 32", stroke=SKIN, line=35) + d("M 28 60 L 54 38", line=5) + o(74, 80, 11, BROWN, 4) + burst(102, 86, 0.48, RED),
    "bar_stool": d("M 34 50 L 92 116 M 94 50 L 36 116", line=16) + d("M 34 50 L 92 116 M 94 50 L 36 116", stroke=WOOD, line=7) + d("M 20 38 C 40 56 88 56 108 38 L 102 28 H 26 Z", GREEN) + d("M 44 34 L 42 47 M 64 34 V 51 M 84 34 L 86 47", stroke=PAPER, line=7) + d("M 20 38 C 40 56 88 56 108 38 L 102 28 H 26 Z"),
    "grand_entrance": d("M 12 52 C 14 4 114 4 116 52 C 104 42 90 42 82 52 C 74 42 54 42 46 52 C 38 42 24 42 12 52 Z", RED) + d("M 46 52 C 44 28 54 16 64 16 C 74 16 84 28 82 52 C 74 42 54 42 46 52 Z", PAPER, line=5) + d("M 14 52 L 58 82 M 46 52 L 61 82 M 82 52 L 67 82 M 114 52 L 70 82", line=4) + burst(64, 102, 0.42) + o(64, 86, 10, SKIN, 5),
    "nearsighted": glasses("#C9E4F2", 58, 7) + "".join(o(35, 58, radius, "none", 3.5) + o(93, 58, radius, "none", 3.5) for radius in (7, 14)) + d("M 40 104 H 88", line=6, extra='stroke-dasharray="2 12"') + d("M 52 92 C 58 86 70 86 76 92", line=5),
    "gnome_sitter": gnome(48, 68, 0.95) + gnome(92, 84, 0.66),
    "thermos": flask(64, 64, 12) + d("M 22 48 C 14 38 30 34 22 22 M 36 40 C 30 32 42 28 36 18", stroke=PAPER, line=6),
    "living_will": paper(-5, d("M 40 44 H 88 M 40 100 H 66", stroke="#8C7F70", line=6) + d("M 34 74 H 50 L 57 56 L 68 94 L 76 74 H 96", stroke=RED, line=7)) + move(96, 96, d("M 0 -22 C 12 -22 20 -12 20 -2 C 20 6 16 10 12 12 V 22 H -12 V 12 C -16 10 -20 6 -20 -2 C -20 -12 -12 -22 0 -22 Z", PAPER, line=5) + o(-7, 0, 5, INK, 0) + o(7, 0, 5, INK, 0) + d("M -4 14 V 21 M 4 14 V 21", line=4)),
    "family_silver": turn(-18, d("M 64 116 V 52", line=14) + d("M 64 116 V 52", stroke=STEEL, line=6) + d("M 48 10 V 38 C 48 58 80 58 80 38 V 10 M 64 10 V 40", line=13) + d("M 48 10 V 38 C 48 58 80 58 80 38 V 10 M 64 10 V 40", stroke=STEEL, line=5)) + turn(22, d("M 64 118 V 58", line=14) + d("M 64 118 V 58", stroke=STEEL, line=6) + o(64, 32, 18, STEEL, 6, 25)) + d("M 104 78 V 98 M 94 88 H 114", stroke=GOLD, line=6),
    "assortment": o(64, 84, 54, BLUE, 6, 34) + o(64, 74, 54, STEEL, 6, 34) + o(64, 74, 43, PAPER, 5, 25) + o(44, 66, 17, WOOD, 5, 13) + o(80, 62, 17, "#E8C08A", 5, 13) + o(80, 62, 6, RED, 4, 4) + r(52, 74, 32, 19, "#D99A5B", 3, 5) + "".join(o(x, y, 2.6, BROWN, 0) for x, y in ((38, 62), (48, 70), (50, 61), (60, 80), (68, 86), (76, 80))),
    "hypertension": o(64, 66, 52, PAPER) + "".join(f'<path d="M {64 + 40 * a} {66 + 40 * b} A 40 40 0 0 1 {64 + 40 * c} {66 + 40 * e}" fill="none" stroke="{color}" stroke-width="13"/>' for a, b, c, e, color in ((-0.87, 0.5, -0.5, -0.87, GREEN), (-0.5, -0.87, 0.5, -0.87, GOLD), (0.5, -0.87, 0.87, 0.5, RED))) + d("M 64 66 L 96 52", line=9) + o(64, 66, 9, INK, 0) + heart(64, 98, 0.4) + d("M 112 8 L 104 22 H 116 L 106 38", stroke=RED, line=6),
    "right_of_withdrawal": d("M 14 52 L 64 34 L 114 52 V 100 L 64 122 L 14 100 Z", WOOD) + d("M 14 52 L 64 70 L 114 52 M 64 70 V 122", line=6) + d("M 38 43 L 88 61 V 78 L 76 73 V 57", GOLD, line=5) + d("M 30 28 C 40 6 84 4 98 26", line=15) + d("M 30 28 C 40 6 84 4 98 26", stroke=RED, line=7) + d("M 16 14 L 24 42 L 48 28 Z", RED, line=5),
    "vitamin_shots": turn(45, r(46, 34, 36, 58, SKY, 6) + r(46, 62, 36, 30, ORANGE, 4) + r(38, 24, 52, 12, STEEL, 4) + d("M 64 24 V 6 M 50 6 H 78", line=8) + d("M 64 92 V 122", line=7) + d("M 46 48 H 58 M 46 62 H 58", line=4)),
    "second_breakfast": o(64, 78, 52, PAPER, 6, 34) + o(64, 78, 37, OLD, 3, 23) + d("M 34 78 C 30 58 52 52 60 60 C 72 50 96 60 92 78 C 90 92 40 94 34 78 Z", "#FFFFFF", line=5) + o(62, 73, 12, GOLD, 4) + d("M 40 38 C 34 28 46 24 40 12 M 64 36 C 58 26 70 22 64 10 M 88 38 C 82 28 94 24 88 12", stroke=STEEL, line=6),
    "wool_vest": d("M 34 14 L 14 34 L 26 56 V 114 H 102 V 56 L 114 34 L 94 14 C 90 40 72 58 64 62 C 56 58 38 40 34 14 Z", RED) + d("M 64 62 V 114", line=5) + d("M 32 74 L 40 66 L 48 74 L 56 66 M 72 66 L 80 74 L 88 66 L 96 74 M 32 96 L 40 88 L 48 96 L 56 88 M 72 88 L 80 96 L 88 88 L 96 96", stroke=GOLD, line=5) + "".join(o(64, y, 4, PAPER, 3) for y in (74, 90, 106)),
    "strong_coffee": d("M 26 46 H 92 V 84 C 92 108 80 116 59 116 C 38 116 26 108 26 84 Z", PAPER) + d("M 92 56 C 120 52 118 92 90 90", line=8) + o(59, 46, 33, BROWN, 6, 11) + d("M 62 60 L 44 88 H 58 L 52 108 L 78 78 H 62 L 72 60 Z", GOLD, line=5) + d("M 44 28 C 38 20 50 16 44 6 M 72 28 C 66 20 78 16 72 6", stroke=STEEL, line=6),
    "chicken_soup": d("M 10 58 H 118 C 116 96 92 114 64 114 C 36 114 12 96 10 58 Z", BLUE) + o(64, 58, 54, GOLD, 6, 17) + o(46, 57, 9, ORANGE, 4, 5) + o(80, 61, 9, ORANGE, 4, 5) + d("M 56 52 C 62 46 68 58 74 50", stroke=PAPER, line=5) + d("M 46 34 C 40 24 52 20 46 8 M 82 34 C 76 24 88 20 82 8", stroke=STEEL, line=6) + heart(64, 90, 0.5),
    "wide_gestures": o(64, 32, 20, SKIN) + d("M 40 116 V 74 C 40 58 88 58 88 74 V 116 Z", GREEN) + d("M 44 72 L 10 48 M 84 72 L 118 48", line=17) + d("M 44 72 L 10 48 M 84 72 L 118 48", stroke=GREEN, line=7) + d("M 30 20 C 18 24 12 28 8 36 M 98 20 C 110 24 116 28 120 36", stroke=ORANGE, line=6) + d("M 56 38 C 60 44 68 44 72 38", line=4),
    "tailwind": d("M 8 44 H 78 C 104 44 100 14 80 18 C 72 20 72 30 78 32 M 8 66 H 104 C 128 66 124 98 104 94 C 96 92 96 82 102 80 M 8 88 H 62 C 82 88 80 114 64 112 C 56 110 56 102 62 100", line=15) + d("M 8 44 H 78 C 104 44 100 14 80 18 C 72 20 72 30 78 32 M 8 66 H 104 C 128 66 124 98 104 94 C 96 92 96 82 102 80 M 8 88 H 62 C 82 88 80 114 64 112 C 56 110 56 102 62 100", stroke=SKY, line=7),
    "good_eye": d("M 6 64 C 30 24 98 24 122 64 C 98 104 30 104 6 64 Z", "#FFFFFF", line=7) + o(64, 64, 25, BLUE) + o(64, 64, 11, INK, 0) + o(72, 55, 5, PAPER, 0) + d("M 64 6 V 28 M 64 100 V 122 M 64 64 H 64", stroke=RED, line=8),
    "magnet_bracelet": o(64, 64, 50, "none", 24) + d("M 64 14 A 50 50 0 0 1 114 64 A 50 50 0 0 1 64 114", stroke=RED, line=13) + d("M 64 14 A 50 50 0 0 0 14 64 A 50 50 0 0 0 64 114", stroke=BLUE, line=13) + coin(64, 64, 19) + d("M 64 34 V 38 M 34 64 H 38 M 90 64 H 94 M 64 90 V 94", line=6),
    "contribution_years": r(12, 20, 104, 96, PAPER, 8) + r(12, 20, 104, 26, RED, 8) + d("M 36 10 V 30 M 92 10 V 30", line=9) + "".join(d(f"M {x} {y} l 5 6 l 10 -13", stroke=GREEN, line=5) for x in (24, 54, 84) for y in (66, 94)),
    "lottery_ticket": turn(-10, r(8, 30, 112, 70, GOLD, 6) + d("M 34 30 V 100", line=4, extra='stroke-dasharray="7 9"') + "".join(o(x, y, 8, PAPER, 4) for x in (54, 77, 100) for y in (50, 80)) + d("M 70 43 L 84 57 M 84 43 L 70 57 M 93 73 L 107 87 M 107 73 L 93 87", stroke=RED, line=5) + d("M 21 46 V 84", stroke=RED, line=8)),
    "deep_pockets": d("M 18 22 H 110 V 62 C 110 98 90 118 64 118 C 38 118 18 98 18 62 Z", BLUE) + d("M 26 34 H 102", stroke=GOLD, line=4, extra='stroke-dasharray="7 7"') + d("M 28 62 C 30 90 44 108 64 108 C 84 108 98 90 100 62", stroke=GOLD, line=4, extra='stroke-dasharray="7 7"') + bottle(48, 24, 0.55) + coin(82, 18, 13),
}

UPGRADES = {
    "dentures": dentures(),
    "hearing_aid": d("M 44 112 C 26 104 34 84 30 68 C 14 20 58 4 80 20 C 106 38 92 70 76 80 C 66 88 72 108 44 112 Z", SKIN) + d("M 44 58 C 42 36 74 32 76 50 C 78 64 58 62 60 78", line=6) + d("M 96 24 C 108 36 108 64 94 76 M 109 14 C 126 36 124 70 106 90", stroke=RED, line=7) + o(52, 66, 11, GOLD, 5),
    "beta_blockers": tablet(48, 44, -32, RED, PAPER) + tablet(82, 80, 24, BLUE, GOLD) + o(34, 96, 17, PAPER, 5) + d("M 24 96 H 44", line=4) + speed(92, 20, 26, 18),
    "support_stockings": d("M 38 8 H 76 L 72 70 C 74 84 98 86 112 98 C 118 112 104 118 92 118 H 54 C 36 118 34 104 36 86 Z", "#E8C9A8") + d("M 38 8 H 76 L 75 26 H 38 Z", RED) + d("M 37 44 L 74 38 M 37 60 L 73 54 M 36 78 L 72 71", stroke=WOOD, line=5) + d("M 38 8 H 76 L 72 70 C 74 84 98 86 112 98 C 118 112 104 118 92 118 H 54 C 36 118 34 104 36 86 Z") + speed(4, 60, 20, 14, 22),
    "prune_juice": d("M 32 26 H 88 L 82 116 H 38 Z", "#DCEBF2") + d("M 35 52 H 85 L 82 116 H 38 Z", PLUM) + d("M 32 26 H 88 L 82 116 H 38 Z") + d("M 64 52 L 82 6 H 98", stroke=RED, line=8) + burst(94, 88, 0.55),
    "pacemaker": heart(60, 62, 1.35) + d("M 10 66 H 42 L 52 44 L 66 92 L 76 66 H 106", stroke=INK, line=13) + d("M 10 66 H 42 L 52 44 L 66 92 L 76 66 H 106", stroke=GOLD, line=6) + d("M 112 10 L 98 34 H 114 L 102 56", stroke=GOLD, line=7),
    "liver_sausage": turn(-24, d("M 18 64 C 18 40 34 38 64 38 C 94 38 110 40 110 64 C 110 88 94 90 64 90 C 34 90 18 88 18 64 Z", "#B8694A") + r(44, 38, 36, 52, PAPER, 2, 5) + d("M 18 64 L 4 54 V 74 Z M 110 64 L 124 54 V 74 Z", RED, line=5) + d("M 52 56 H 72 M 52 70 H 66", stroke=RED, line=5)) + d("M 34 24 C 26 16 40 12 34 2 M 52 22 C 44 14 58 10 52 0", stroke=GREEN, line=5),
    "second_barrel": "".join(r(20, y, 92, 15, STEEL, 3, 5) for y in (26, 44, 78, 96)) + r(8, 22, 42, 40, DARK, 6) + r(8, 74, 42, 40, DARK, 6) + r(88, 20, 13, 44, RED, 3, 5) + r(88, 72, 13, 44, RED, 3, 5),
    "stairlift_motor": d("M 6 116 H 38 V 94 H 68 V 72 H 98 V 50 H 122", line=7) + turn(-36, r(26, 62, 76, 9, STEEL, 3, 4)) + r(40, 12, 14, 52, RED, 5) + r(40, 46, 44, 16, RED, 5) + r(52, 62, 24, 17, DARK, 4, 5) + speed(4, 28, 24, 16, 24),
    "angora_underwear": d("M 16 26 H 112 L 116 58 C 92 60 80 78 76 108 H 52 C 48 78 36 60 12 58 Z", PINK) + d("M 16 26 H 112 L 114 40 H 14 Z", PAPER) + d("M 24 54 L 30 62 M 92 66 L 100 58 M 56 60 L 64 68 L 72 60 M 58 86 L 64 92 L 70 86", stroke=PAPER, line=5),
    "denture_cream": turn(-38, d("M 26 36 L 34 98 H 94 L 102 36 Z", PAPER) + d("M 29 58 H 99 L 96 80 H 32 Z", BLUE, line=5) + r(28, 24, 72, 14, STEEL, 2, 5) + r(52, 98, 24, 18, RED, 3, 5)) + d("M 100 92 C 118 92 118 108 106 110 C 122 120 92 126 88 114", PINK, line=5),
    "reading_glasses": glasses(GOLD) + d("M 64 100 V 118 M 55 109 H 73", stroke=RED, line=7),
    "herbal_tea": d("M 18 48 H 92 V 82 C 92 104 78 112 56 112 C 32 112 18 104 18 82 Z", PAPER) + d("M 92 58 C 118 54 118 92 90 90", line=9) + o(55, 50, 37, "#8DB05A", 6, 10) + d("M 60 52 L 74 74", line=3) + d("M 66 72 H 84 V 92 H 66 Z", GREEN, line=4) + d("M 38 34 C 28 24 46 18 38 6 M 62 34 C 52 24 70 18 62 6", stroke=PAPER, line=6),
    "gunpowder": d("M 32 34 C 24 60 24 80 32 110 H 96 C 104 80 104 60 96 34 Z", WOOD) + d("M 27 54 H 101 M 27 90 H 101", line=13) + d("M 27 54 H 101 M 27 90 H 101", stroke=STEEL, line=5) + o(64, 34, 32, "#4A3A30", 6, 11) + d("M 64 34 C 66 14 84 26 92 14", line=6) + burst(98, 14, 0.27) + o(64, 72, 11, INK, 0) + d("M 58 72 H 70 M 64 66 V 78", stroke=RED, line=4),
    "rubbing_alcohol": r(36, 42, 56, 76, "#8FC0A0", 9) + r(36, 62, 56, 34, PAPER, 1, 5) + r(52, 24, 24, 20, DARK, 3) + cross(64, 79, 12) + flame(96, 40, 0.8),
    "heating_blanket": d("M 14 34 C 34 22 50 44 68 32 C 86 22 100 36 114 28 V 98 C 98 108 84 94 66 104 C 48 112 30 96 14 106 Z", ORANGE) + d("M 28 50 H 98 V 64 H 30 V 80 H 100", stroke=GOLD, line=7) + d("M 100 92 C 120 96 104 118 122 118", line=6) + d("M 36 18 V 6 M 62 16 V 4 M 88 16 V 4", stroke=RED, line=6),
    "garden_gnome": gnome(64, 68, 1.05),
    "crutches": crutch(44, -20) + crutch(84, 20),
    "blood_pressure": r(12, 56, 62, 42, BLUE, 8) + d("M 28 56 V 98 M 58 56 V 98", stroke=SKY, line=5) + d("M 74 76 C 94 80 82 48 92 46", line=6) + o(92, 32, 26, PAPER) + d("M 92 32 L 108 20", stroke=RED, line=7) + d("M 72 32 A 20 20 0 0 1 84 14", stroke=GREEN, line=6) + d("M 30 98 C 24 118 50 122 46 98", RED, line=5),
    "life_insurance": paper(-6, d("M 40 30 H 72 M 40 46 H 88", stroke="#8C7F70", line=6)) + burst(70, 86, 0.75) + d("M 60 78 L 80 98 M 80 78 L 60 98", line=7),
    "mothballs": o(42, 84, 26, PAPER) + o(88, 92, 20, PAPER) + o(78, 48, 23, PAPER) + d("M 32 78 C 34 70 42 68 46 70 M 68 42 C 72 34 80 34 84 36 M 80 88 C 82 82 88 80 92 82", stroke=SKY, line=5) + d("M 8 48 L 26 20 L 44 40 L 58 10", line=5, extra='stroke-dasharray="3 10"'),
    "flypaper": d("M 48 8 H 80 V 96 C 80 114 48 118 48 98 Z", GOLD) + r(44, 4, 40, 18, RED, 5) + "".join(turn(tilt, o(x, y, 8, DARK, 4, 6) + o(x - 5, y - 8, 6, SKY, 3, 4) + o(x + 6, y - 8, 6, SKY, 3, 4), x, y) for x, y, tilt in ((60, 44, -30), (70, 68, 40), (58, 90, 10))),
    "regulars_table": o(64, 60, 56, WOOD, 6, 22) + d("M 54 80 L 48 118 H 80 L 74 80", BROWN) + r(54, 14, 26, 40, GOLD, 4) + d("M 80 24 C 96 22 96 44 80 42", line=6) + d("M 50 16 C 50 2 62 6 66 6 C 76 0 86 8 82 18 C 72 24 60 24 50 16 Z", PAPER, line=5) + r(16, 50, 30, 16, PAPER, 2, 4) + d("M 22 58 H 40", stroke=RED, line=4),
    "handbag_pockets": d("M 40 50 C 38 8 90 8 88 50", line=9) + d("M 18 50 H 110 L 116 112 H 12 Z", BROWN) + d("M 18 50 H 110 L 104 74 H 24 Z", WOOD) + r(56, 66, 16, 16, GOLD, 3, 5) + r(22, 84, 26, 22, WOOD, 3, 5) + r(80, 84, 26, 22, WOOD, 3, 5),
    "espresso": d("M 22 62 H 84 C 84 92 74 104 53 104 C 32 104 22 92 22 62 Z", PAPER) + d("M 84 70 C 106 66 106 92 80 90", line=8) + o(53, 62, 31, BROWN, 6, 8) + o(56, 112, 46, PAPER, 5, 7) + d("M 40 46 C 30 36 48 30 40 16 M 62 46 C 52 36 70 30 62 16", stroke=PAPER, line=6) + d("M 112 10 L 96 34 H 112 L 98 58", stroke=GOLD, line=8),
    "rear_mirror": d("M 64 78 V 118", line=13) + d("M 64 78 V 118", stroke=STEEL, line=5) + r(10, 24, 108, 56, DARK, 24) + r(19, 33, 90, 38, SKY, 17, 4) + o(78, 53, 11, RED, 4) + d("M 58 48 L 44 53 L 58 60 M 46 53 H 66", line=5),
    "thick_glasses": o(34, 64, 31, SKY, 9) + o(94, 64, 31, SKY, 9) + o(34, 64, 17, PAPER, 4) + o(94, 64, 17, PAPER, 4) + o(34, 64, 8, INK, 0) + o(94, 64, 8, INK, 0),
    "full_pot": flask(56, 58, 40) + d("M 84 116 C 74 104 98 98 104 106 C 120 100 124 116 112 120 H 88 Z", ORANGE, line=5) + o(26, 104, 7, ORANGE, 4) + o(44, 116, 5, ORANGE, 4),
    "bingo": r(14, 14, 100, 100, PAPER, 6) + r(14, 14, 100, 24, RED, 6) + d("M 14 64 H 114 M 14 89 H 114 M 47 38 V 114 M 81 38 V 114", line=5) + "".join(o(x, y, 9, GOLD, 4) for x, y in ((31, 51), (64, 76), (97, 101), (97, 51), (31, 101))) + d("M 24 44 L 106 108", stroke=RED, line=7),
    "thin_nerves": o(64, 60, 40, SKIN) + d("M 44 50 L 56 56 M 84 50 L 72 56", line=6) + d("M 46 82 L 54 74 L 62 82 L 70 74 L 80 82", line=6) + o(50, 63, 4, INK, 0) + o(78, 63, 4, INK, 0) + d("M 30 28 L 20 6 M 52 20 L 50 2 M 78 20 L 82 2 M 98 30 L 110 10", stroke=RED, line=7) + d("M 100 80 L 122 74 L 108 92 L 124 100", stroke=GOLD, line=7),
    "firelighter": d("M 12 82 L 64 62 L 116 82 L 64 104 Z", PAPER) + d("M 12 82 V 98 L 64 121 L 116 98 V 82 L 64 104 Z", OLD) + flame(64, 44, 1.05) + flame(98, 66, 0.55) + flame(30, 66, 0.5),
    "guide_dog": d("M 30 40 C 20 20 6 30 8 58 C 14 70 26 66 30 58 Z M 98 40 C 108 20 122 30 120 58 C 114 70 102 66 98 58 Z", BROWN) + o(64, 60, 38, "#E3B46E", 6, 40) + o(64, 80, 21, PAPER, 5, 17) + o(64, 72, 9, INK, 0, 6) + d("M 64 78 V 88 M 54 91 C 58 96 70 96 74 91", line=5) + r(30, 42, 30, 17, INK, 6, 3) + r(68, 42, 30, 17, INK, 6, 3) + d("M 58 48 H 70", line=6) + d("M 60 100 C 58 118 72 118 70 98 Z", PINK, line=4),
    "twin_pack": r(10, 40, 50, 72, BLUE, 4) + r(68, 40, 50, 72, BLUE, 4) + r(10, 62, 50, 26, PAPER, 1, 4) + r(68, 62, 50, 26, PAPER, 1, 4) + r(4, 26, 120, 18, RED, 4) + d("M 35 68 V 82 M 28 75 H 42 M 93 68 V 82 M 86 75 H 100", stroke=RED, line=6),
    "heating_pad": r(16, 26, 84, 76, PINK, 16) + d("M 30 46 H 86 M 30 64 H 86 M 30 82 H 86", stroke=PAPER, line=5) + d("M 100 84 C 118 84 104 112 122 114", line=6) + d("M 70 8 L 46 60 H 68 L 50 120 L 96 48 H 72 L 90 8 Z", GOLD),
    "crematorium": d("M 22 116 V 56 L 64 34 L 106 56 V 116 Z", OLD) + d("M 14 60 L 64 32 L 114 60", line=9) + d("M 78 40 V 8 H 96 V 50", RED) + d("M 46 116 V 84 A 18 18 0 0 1 82 84 V 116 Z", DARK) + flame(64, 98, 0.45) + d("M 88 4 C 104 -4 112 8 124 2", stroke=PAPER, line=7),
    "clerical_error": paper(-5, d("M 40 40 H 86 M 40 56 H 76", stroke="#8C7F70", line=6)) + heart(66, 88, 0.85) + d("M 66 68 L 58 86 L 74 90 L 64 110", stroke=PAPER, line=5),
    "inheritance": d("M 64 118 V 82 M 64 82 L 26 46 M 64 82 L 102 46 M 64 82 V 38", line=15) + d("M 64 118 V 82 M 64 82 L 26 46 M 64 82 L 102 46 M 64 82 V 38", stroke=GOLD, line=6) + o(24, 36, 17, RED) + o(104, 36, 17, RED) + o(64, 26, 18, RED) + o(64, 106, 14, GOLD),
    "shopping_trolley": d("M 6 18 H 24 L 40 82 H 104", line=8) + d("M 28 32 H 118 L 106 72 H 38 Z", SKY) + d("M 50 32 L 56 72 M 72 32 V 72 M 95 32 L 89 72 M 33 52 H 112", line=4) + o(50, 102, 12, STEEL) + o(94, 102, 12, STEEL) + coin(62, 22, 15) + coin(88, 20, 15),
    "loyalty_stamps": r(10, 22, 108, 84, PAPER, 8) + d("M 10 48 H 118", line=5) + d("M 22 35 H 74", stroke=RED, line=7) + "".join(o(x, y, 10, GOLD if n < 5 else OLD, 4) for n, (x, y) in enumerate((x, y) for y in (64, 90) for x in (28, 52, 76, 100))) + "".join(d(f"M {x - 5} {y} l 4 5 l 7 -9", stroke=RED, line=4) for x, y in ((28, 64), (52, 64), (76, 64), (100, 64), (28, 90))),
}

SIGNS = {
    "bottle": bottle(64, 67, 1.1),
    "lock": d("M 40 60 V 40 C 40 8 88 8 88 40 V 60", line=20) + d("M 40 60 V 40 C 40 8 88 8 88 40 V 60", stroke=STEEL, line=9) + r(24, 56, 80, 62, GOLD, 10, 7) + o(64, 82, 9, INK, 0) + d("M 64 84 V 100", line=9),
    "news": move(64, 64, d("M 0 -58 L 15 -40 L 38 -44 L 39 -20 L 58 -8 L 45 12 L 50 35 L 27 39 L 15 58 L -5 46 L -27 54 L -34 32 L -56 22 L -46 1 L -56 -20 L -34 -28 L -27 -50 L -6 -42 Z", RED, line=7) + d("M 0 -26 V 8", stroke=PAPER, line=15) + o(0, 27, 8, PAPER, 0)),
    "slot": r(22, 18, 84, 96, PAPER, 12, 8) + r(44, 8, 40, 20, STEEL, 7, 7) + d("M 64 46 V 96 M 39 71 H 89", stroke=INK, line=25) + d("M 64 46 V 96 M 39 71 H 89", stroke=GOLD, line=13),
    "grave": d("M 26 104 V 52 C 26 2 102 2 102 52 V 104 Z", STEEL, line=8) + d("M 64 30 V 74 M 47 45 H 81", line=11) + d("M 10 106 C 30 92 98 92 118 106 Z", GREEN, line=8),
    "level": r(14, 72, 30, 42, GREEN, 6, 8) + r(49, 44, 30, 70, GOLD, 6, 8) + r(84, 14, 30, 100, RED, 6, 8),
    "record": d("M 32 26 C 4 24 10 66 42 62 M 96 26 C 124 24 118 66 86 62", line=9) + d("M 30 14 H 98 C 98 62 88 78 64 80 C 40 78 30 62 30 14 Z", GOLD, line=8) + d("M 64 80 V 98", line=15) + r(38, 96, 52, 18, RED, 5, 8),
    "rank": d("M 42 8 L 58 58 L 36 66 L 18 12 Z M 86 8 L 70 58 L 92 66 L 110 12 Z", RED, line=7) + o(64, 80, 36, GOLD, 8) + d("M 64 58 L 70 73 L 86 74 L 74 84 L 78 100 L 64 91 L 50 100 L 54 84 L 42 74 L 58 73 Z", PAPER, line=5),
    "life": heart(64, 62, 1.45),
    "kill": d("M 64 10 C 22 10 12 40 18 66 C 20 78 32 80 34 88 V 108 H 94 V 88 C 96 80 108 78 110 66 C 116 40 106 10 64 10 Z", PAPER, line=8) + o(44, 54, 13, INK, 0) + o(84, 54, 13, INK, 0) + d("M 64 70 L 57 82 H 71 Z", INK, line=3) + d("M 52 92 V 108 M 64 92 V 108 M 76 92 V 108", line=5),
}

DISTRICTS = {
    "suburb": o(98, 30, 17, GOLD, 5) + d("M 26 60 V 112 H 90 V 60", PAPER) + d("M 14 64 L 58 24 L 102 64 Z", RED) + r(50, 82, 20, 30, WOOD, 3, 5) + r(34, 70, 14, 14, SKY, 2, 4) + r(74, 70, 12, 14, SKY, 2, 4) + r(88, 90, 34, 24, GREEN, 8, 5) + d("M 4 114 H 124", line=8),
    "allotments": r(14, 56, 58, 56, WOOD, 3) + d("M 6 60 L 43 28 L 80 60 Z", GREEN) + r(34, 76, 20, 36, BROWN, 2, 5) + d("M 100 112 V 76", line=7) + o(100, 58, 17, GOLD, 5) + o(100, 58, 7, BROWN, 3) + d("M 100 94 C 112 84 122 88 122 88 C 120 100 108 102 100 100 Z", GREEN, line=4) + d("M 58 28 V 6 L 82 14 L 58 22", RED, line=5) + d("M 4 114 H 124", line=8),
    "estate": r(12, 14, 46, 100, STEEL, 3) + r(66, 36, 50, 78, OLD, 3) + "".join(r(x, y, 12, 11, GOLD if (x + y) % 3 else DARK, 1, 3) for x in (19, 39) for y in (24, 43, 62, 81)) + "".join(r(x, y, 13, 11, SKY if (x + y) % 3 else GOLD, 1, 3) for x in (74, 95) for y in (47, 66, 85)) + d("M 4 114 H 124", line=8),
    "cemetery": o(94, 32, 20, PAPER, 5) + move(46, 72, d("M -30 40 V -10 C -30 -56 30 -56 30 -10 V 40 Z", STEEL) + d("M 0 -30 V 12 M -14 -15 H 14", line=8)) + move(96, 86, d("M -18 26 V -6 C -18 -32 18 -32 18 -6 V 26 Z", OLD) + d("M -8 -8 H 8 M -8 4 H 8", line=4)) + d("M 4 114 C 30 100 98 100 124 114 Z", GREEN),
}

GOODS = {
    **{f"perk_{name}": body for name, body in PERKS.items()},
    **{f"upgrade_{name}": body for name, body in UPGRADES.items()},
    **{f"sign_{name}": body for name, body in SIGNS.items()},
    **{f"district_{name}": body for name, body in DISTRICTS.items()},
}
