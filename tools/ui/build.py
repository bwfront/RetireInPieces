#!/usr/bin/env python3
"""Draws the button icons, the logos, and the pictures of goods: uv run --with fonttools python -B tools/ui/build.py

The results go to godot/assets/ui/ and are committed. Everything is drawn here as SVG and turned into
PNG by rsvg-convert, so nothing is downloaded. Only the letters come from the fonts in godot/assets/fonts/.
Which icon stands for which button is decided in crates/game-godot/src/ui/icons.rs.
"""

import subprocess
import sys
from pathlib import Path

from fontTools.pens.boundsPen import BoundsPen
from fontTools.pens.svgPathPen import SVGPathPen
from fontTools.ttLib import TTFont

from goods import GOODS

ASSETS = Path(__file__).resolve().parents[2] / "godot/assets"
OUT = ASSETS / "ui"
INK, PAPER, GOLD, RED = "#2A1D18", "#F6F1E4", "#FFC61A", "#C8362C"
BODY, CAP, SHINE = "#3A3036", "#5A4C54", "#8A7A82"

SLAB = TTFont(ASSETS / "fonts/AlfaSlabOne-Regular.ttf")
TEXT = TTFont(ASSETS / "fonts/BarlowSemiCondensed-SemiBold.ttf")

# Every icon is this high. Wide keys are wider.
SIZE = 128


def glyphs(font, text):
    """Outlines, advances, and bounds of each letter, in font units with y upwards."""
    shapes, names = font.getGlyphSet(), font.getBestCmap()
    for letter in text:
        glyph = shapes[names[ord(letter)]]
        pen, box = SVGPathPen(shapes), BoundsPen(shapes)
        glyph.draw(pen)
        glyph.draw(box)
        yield pen.getCommands(), glyph.width, box.bounds or (0, 0, 0, 0)


def lettering(font, text, x, y, height, style, widest=None):
    """Text with its middle at (x, y). `height` is the height of its capital letters."""
    scale = height / font["OS/2"].sCapHeight
    letters = list(glyphs(font, text))
    width = sum(advance for _, advance, _ in letters) * scale
    if widest and width > widest:
        scale *= widest / width
        width = widest
        height = font["OS/2"].sCapHeight * scale
    left, parts = x - width / 2, []
    for path, advance, _ in letters:
        parts.append(f'<path transform="translate({left:.2f} {y + height / 2:.2f}) scale({scale:.5f} {-scale:.5f})" d="{path}"/>')
        left += advance * scale
    return f"<g {style}>{''.join(parts)}</g>"


def svg(width, height, body, defs=""):
    return f'<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}" viewBox="0 0 {width} {height}"><defs>{defs}</defs>{body}</svg>'


def save(name, picture, zoom=1):
    OUT.mkdir(parents=True, exist_ok=True)
    command = ["rsvg-convert", "-z", str(zoom), "-o", OUT / f"{name}.png"]
    subprocess.run(command, input=picture.encode(), check=True)


def box(x, y, width, height, radius, fill, stroke=INK, line=6):
    return f'<rect x="{x}" y="{y}" width="{width}" height="{height}" rx="{radius}" fill="{fill}" stroke="{stroke}" stroke-width="{line}"/>'


def disc(radius, fill, stroke=INK, line=6, x=64, y=64):
    return f'<circle cx="{x}" cy="{y}" r="{radius}" fill="{fill}" stroke="{stroke}" stroke-width="{line}"/>'


def white(font, text, x=64, y=64, height=52, widest=None):
    return lettering(font, text, x, y, height, f'fill="{PAPER}"', widest)


# --- Controllers ---------------------------------------------------------------------------------


def face(color, letter):
    ring = disc(54, color) + '<path d="M 24 46 A 44 44 0 0 1 104 46" fill="none" stroke="#FFFFFF" stroke-opacity="0.35" stroke-width="7" stroke-linecap="round"/>'
    return ring + lettering(SLAB, letter, 64, 66, 54, f'fill="#FFFFFF" stroke="{INK}" stroke-width="90" paint-order="stroke" stroke-linejoin="round"')


def shape(color, drawing):
    return disc(54, BODY) + f'<g fill="none" stroke="{color}" stroke-width="11" stroke-linejoin="round" stroke-linecap="round">{drawing}</g>'


def stick(letter):
    arrows = "".join(f'<path transform="rotate({turn} 64 64)" d="M 64 3 L 76 17 L 52 17 Z" fill="{PAPER}" stroke="{INK}" stroke-width="4" stroke-linejoin="round"/>' for turn in (0, 90, 180, 270))
    return arrows + disc(43, BODY) + disc(31, CAP, SHINE, 5) + white(SLAB, letter, y=65, height=33)


def shoulder(text):
    return f'<path d="M 8 88 L 8 62 Q 10 36 40 36 L 88 36 Q 118 36 120 62 L 120 88 Q 120 96 112 96 L 16 96 Q 8 96 8 88 Z" fill="{CAP}" stroke="{INK}" stroke-width="6"/>' + white(TEXT, text, y=68, height=38)


def trigger(text):
    return f'<path d="M 20 108 L 14 58 Q 14 12 58 10 L 72 10 Q 114 12 114 58 L 108 108 Q 107 118 97 118 L 31 118 Q 21 118 20 108 Z" fill="{CAP}" stroke="{INK}" stroke-width="6"/>' + white(TEXT, text, y=72, height=44)


def cross(lit):
    """The directional pad. `lit` are the sides that matter: n, e, s, w."""
    arms = "M 45 10 L 83 10 Q 87 10 87 14 L 87 41 L 114 41 Q 118 41 118 45 L 118 83 Q 118 87 114 87 L 87 87 L 87 114 Q 87 118 83 118 L 45 118 Q 41 118 41 114 L 41 87 L 14 87 Q 10 87 10 83 L 10 45 Q 10 41 14 41 L 41 41 L 41 14 Q 41 10 45 10 Z"
    picture = f'<path d="{arms}" fill="{BODY}" stroke="{INK}" stroke-width="6" stroke-linejoin="round"/>'
    for side, turn in (("n", 0), ("e", 90), ("s", 180), ("w", 270)):
        color = PAPER if side in lit else "#6E6068"
        picture += f'<path transform="rotate({turn} 64 64)" d="M 64 18 L 78 37 L 50 37 Z" fill="{color}"/>'
    return picture


def system(drawing):
    return box(17, 32, 94, 64, 32, CAP) + f'<g fill="none" stroke="{PAPER}" stroke-width="8" stroke-linecap="round">{drawing}</g>'


# --- Keyboard and mouse --------------------------------------------------------------------------


def key(width, content):
    return box(8, 10, width - 16, 110, 20, "#B9AC98") + box(8, 6, width - 16, 98, 20, PAPER) + content


def letters(text, width=SIZE):
    return key(width, lettering(TEXT, text, width / 2, 56, 54, f'fill="{INK}"', width - 44))


def drawn(path, width=SIZE):
    return key(width, f'<path d="{path}" fill="none" stroke="{INK}" stroke-width="10" stroke-linecap="round" stroke-linejoin="round"/>')


def arrow_keys(lit):
    picture = ""
    for side, x, y, turn in (("n", 44, 20, 0), ("w", 3, 64, 270), ("s", 44, 64, 180), ("e", 85, 64, 90)):
        paper, ink = (PAPER, INK) if side in lit else ("#CFC6B4", "#9A8F80")
        middle = (x + 20, y + 20)
        picture += box(x, y, 40, 41, 9, paper, line=5)
        picture += f'<path transform="translate({middle[0]} {middle[1]}) rotate({turn})" d="M 0 -10 L 11 8 L -11 8 Z" fill="{ink}"/>'
    return picture


def mouse(part=None):
    shell = f'<path d="M 26 52 Q 26 8 64 8 Q 102 8 102 52 L 102 78 Q 102 120 64 120 Q 26 120 26 78 Z" fill="{PAPER}" stroke="{INK}" stroke-width="6"/>'
    left = f'<path d="M 29 54 L 29 50 Q 31 12 61 11 L 61 54 Z" fill="{RED}"/>'
    sides = {"left": left, "right": f'<g transform="translate(128 0) scale(-1 1)">{left}</g>'}
    lines = f'<path d="M 26 56 L 102 56 M 64 8 L 64 56" stroke="{INK}" stroke-width="6"/>' + box(56, 24, 16, 24, 8, INK if part != "wheel" else RED, line=4)
    moves = "".join(f'<path transform="rotate({turn} 64 64)" d="M 64 0 L 74 12 L 54 12 Z" fill="{PAPER}" stroke="{INK}" stroke-width="4"/>' for turn in (90, 270)) if part is None else ""
    return shell + sides.get(part, "") + lines + moves


ICONS = {
    "xbox_a": face("#5DB53A", "A"), "xbox_b": face("#DB3A3A", "B"), "xbox_x": face("#2F7BE0", "X"), "xbox_y": face("#F0A818", "Y"),
    "xbox_lb": shoulder("LB"), "xbox_rb": shoulder("RB"), "xbox_lt": trigger("LT"), "xbox_rt": trigger("RT"),
    "xbox_menu": system('<path d="M 46 52 H 82 M 46 64 H 82 M 46 76 H 82"/>'),
    "xbox_view": system('<path d="M 44 50 H 70 V 68 H 44 Z M 60 60 H 84 V 78 H 60 Z" stroke-width="6"/>'),
    "ps_cross": shape("#8FB4F0", '<path d="M 44 44 L 84 84 M 84 44 L 44 84"/>'),
    "ps_circle": shape("#FF6B6B", '<circle cx="64" cy="64" r="24"/>'),
    "ps_square": shape("#F09AD0", '<path d="M 43 43 H 85 V 85 H 43 Z"/>'),
    "ps_triangle": shape("#5FD8B0", '<path d="M 64 36 L 90 80 L 38 80 Z"/>'),
    "ps_l1": shoulder("L1"), "ps_r1": shoulder("R1"), "ps_l2": trigger("L2"), "ps_r2": trigger("R2"),
    "ps_options": system('<path d="M 46 52 H 82 M 46 64 H 82 M 46 76 H 82"/>'),
    "ps_create": system('<path d="M 64 76 V 52 M 46 74 L 40 54 M 82 74 L 88 54"/>'),
    "stick_l": stick("L"), "stick_r": stick("R"),
    "dpad": cross("nesw"), "dpad_sides": cross("ew"), "dpad_heights": cross("ns"),
    "arrows": arrow_keys("nesw"), "arrows_sides": arrow_keys("ew"), "arrows_heights": arrow_keys("ns"),
    "mouse": mouse(), "mouse_left": mouse("left"), "mouse_right": mouse("right"), "mouse_wheel": mouse("wheel"),
    "key_escape": letters("Esc"),
    "key_enter": drawn("M 90 34 V 60 H 40 M 56 42 L 38 60 L 56 78"),
    "key_tab": drawn("M 34 56 H 82 M 66 38 L 84 56 L 66 74 M 96 36 V 76"),
    "key_shift": drawn("M 64 28 L 94 58 H 78 V 82 H 50 V 58 H 34 Z"),
    **{f"key_{letter.lower()}": letters(letter) for letter in "ABCDEFGIMQRSTVWXYZ1234"},
}
WIDE = {"key_space": (232, drawn("M 52 50 V 70 H 180 V 50", 232))}


# --- Logos ---------------------------------------------------------------------------------------

LOGO = (1240, 700)


def rays(x, y, inner, outer, count=17):
    """The rising sun of the ministry. Or is it setting?"""
    import math

    parts = []
    for index in range(count):
        middle = math.pi * (index + 0.5) / count
        half = math.pi / count * 0.27
        points = [(inner, middle - half * 0.6), (outer, middle - half), (outer, middle + half), (inner, middle + half * 0.6)]
        corners = " ".join(f"{x - radius * math.cos(angle):.1f},{y - radius * math.sin(angle):.1f}" for radius, angle in points)
        parts.append(f'<polygon points="{corners}"/>')
    return "".join(parts)


def line(text, y, width, gap, wobble):
    """Centered letters that dance on the line."""
    parts, letters = [], list(glyphs(SLAB, text))
    scale = (width - gap * (len(letters) - 1)) / sum(advance for _, advance, _ in letters)
    height = SLAB["OS/2"].sCapHeight * scale
    x = (LOGO[0] - width) / 2
    for index, (path, advance, _) in enumerate(letters):
        lift, turn = wobble[index % len(wobble)]
        middle = x + advance * scale / 2
        if path:
            parts.append(f'<g transform="rotate({turn} {middle:.1f} {y - height / 2:.1f}) translate({x:.1f} {y + lift:.1f}) scale({scale:.5f} {-scale:.5f})"><path d="{path}"/></g>')
        x += advance * scale + gap
    return "".join(parts)


def logo(lines):
    """`lines` are (text, baseline, width, gap). A cut goes through the last one: retired in pieces."""
    width, height = LOGO
    wobble = [(0, -2.0), (5, 1.4), (-4, -0.8), (3, 2.0), (-2, -1.6)]
    letters = "".join(line(*entry, wobble[index:] + wobble[:index]) for index, entry in enumerate(lines))
    units = SLAB["OS/2"].sCapHeight / 200
    cut = "M -60 566 L 300 530 L 345 556 L 640 506 L 690 534 L 960 484 L 1000 506 L 1300 462"
    defs = f"""
    <linearGradient id="dusk" gradientUnits="userSpaceOnUse" x1="0" y1="0" x2="0" y2="{SLAB['OS/2'].sCapHeight}">
      <stop offset="0" stop-color="#E8442E"/><stop offset="0.45" stop-color="#FF8A2A"/><stop offset="1" stop-color="#FFD23A"/></linearGradient>
    <radialGradient id="sun" cx="0.5" cy="1" r="1"><stop offset="0" stop-color="#FFE27A"/><stop offset="1" stop-color="#F2702A"/></radialGradient>
    <clipPath id="over"><path d="{cut} L 1300 -60 L -60 -60 Z"/></clipPath>
    <clipPath id="under"><path d="{cut} L 1300 800 L -60 800 Z"/></clipPath>
    <g id="letters" stroke-linejoin="round">{letters}</g>"""
    word = f"""
      <use href="#letters" transform="translate(8 14)" fill="{INK}" stroke="{INK}" stroke-width="{44 * units:.0f}"/>
      <use href="#letters" fill="{INK}" stroke="{INK}" stroke-width="{44 * units:.0f}"/>
      <use href="#letters" fill="{PAPER}" stroke="{PAPER}" stroke-width="{20 * units:.0f}"/>
      <use href="#letters" fill="url(#dusk)"/>"""
    sun = f"""
      <g fill="#F2702A" stroke="{INK}" stroke-width="9" stroke-linejoin="round">{rays(620, 400, 262, 385)}</g>
      <path d="M 383 360 A 240 240 0 0 1 857 360 Z" fill="url(#sun)" stroke="{INK}" stroke-width="10"/>"""
    halves = f'<g transform="translate(-13 -5) rotate(-0.7 620 350)"><g clip-path="url(#over)">{word}</g></g><g transform="translate(13 9) rotate(0.6 620 350)"><g clip-path="url(#under)">{word}</g></g>'
    return svg(width, height, sun + halves, defs)


LOGOS = {
    "logo_en": [("RETIRE", 385, 900, 5), ("IN PIECES", 600, 1130, 2)],
    "logo_de": [("FRÜH", 390, 660, 6), ("ABLEBEN", 618, 1110, 3)],
}


# Damage numbers are made of these, one cell each. crates/game-godot/src/numbers.rs knows the order.
DIGITS, CELL = "0123456789k", 80


def digits():
    style = f'fill="#FFFFFF" stroke="{INK}" stroke-width="210" paint-order="stroke" stroke-linejoin="round"'
    letters = (lettering(SLAB, letter, CELL * (index + 0.5), 50, 62, style) for index, letter in enumerate(DIGITS))
    return svg(CELL * len(DIGITS), 100, "".join(letters))


def main():
    wanted = set(sys.argv[1:])
    pictures = {name: svg(SIZE, SIZE, body) for name, body in ICONS.items()}
    pictures |= {name: svg(width, SIZE, body) for name, (width, body) in WIDE.items()}
    pictures |= {name: logo(lines) for name, lines in LOGOS.items()}
    pictures |= {name: svg(SIZE, SIZE, body) for name, body in GOODS.items()}
    pictures["digits"] = digits()
    unknown = wanted - pictures.keys()
    if unknown:
        raise SystemExit(f"Unknown pictures: {', '.join(sorted(unknown))}")
    for name, picture in pictures.items():
        if not wanted or name in wanted:
            # Goods are also shown large.
            save(name, picture, 2 if name in GOODS else 1)


if __name__ == "__main__":
    main()
