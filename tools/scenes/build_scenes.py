#!/usr/bin/env python3
"""Writes the game scene (light, camera, HUD) and the look study: one street in three moods.

The town itself is not in the game scene. The game builds it from data/town.toml.

    python3 tools/scenes/build_scenes.py

The scenes go to godot/scenes/game/ and godot/scenes/look/. Positions are (x, forward) in meters: the players stand at
(0, 0) and look forward, which is -Z in Godot. Yaw 0 faces the players, 180 faces the monsters.
"""

import math
import random
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "godot/scenes"
random.seed(12)


def number(value):
    return f"{value:.4f}".rstrip("0").rstrip(".").replace("-0", "0") if abs(value) < 5e-5 else f"{value:.4f}"


def multiply(a, b):
    return [[sum(a[i][k] * b[k][j] for k in range(3)) for j in range(3)] for i in range(3)]


def rotation(yaw=0.0, pitch=0.0, roll=0.0):
    (cy, sy), (cx, sx), (cz, sz) = ((math.cos(math.radians(a)), math.sin(math.radians(a))) for a in (yaw, pitch, roll))
    turn = [[cy, 0, sy], [0, 1, 0], [-sy, 0, cy]]
    tilt = [[1, 0, 0], [0, cx, -sx], [0, sx, cx]]
    lean = [[cz, -sz, 0], [sz, cz, 0], [0, 0, 1]]
    return multiply(multiply(turn, tilt), lean)


def transform(basis, origin, scale=1.0):
    values = [value * scale for row in basis for value in row] + list(origin)
    return f"Transform3D({', '.join(number(value) for value in values)})"


def looking(origin, target):
    """A transform whose -Z axis points from origin to target."""
    def unit(v):
        length = math.sqrt(sum(c * c for c in v))
        return [c / length for c in v]

    def cross(a, b):
        return [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]

    back = unit([o - t for o, t in zip(origin, target)])
    right = unit(cross([0, 1, 0], back))
    up = cross(back, right)
    return transform([[right[i], up[i], back[i]] for i in range(3)], origin)


class Scene:
    def __init__(self, folder, name, kind="Node3D"):
        self.folder, self.name, self.kind = folder, name, kind
        self.externals, self.subs, self.nodes, self.count = {}, [], [], {}
        self.fonts = {}

    def unique(self, name):
        self.count[name] = self.count.get(name, 0) + 1
        return f"{name}{self.count[name]}"

    def instance(self, path, name, placement, parent="."):
        key = self.externals.setdefault(path, f"e{len(self.externals) + 1}")
        name = self.unique(name)
        self.nodes.append(f'[node name="{name}" parent="{parent}" instance=ExtResource("{key}")]\ntransform = {placement}\n')
        return name

    def font(self, path):
        self.fonts.setdefault(path, f"f{len(self.fonts) + 1}")
        return f'ExtResource("{self.fonts[path]}")'

    def put(self, model, x, forward, yaw=0.0, up=0.0, scale=1.0, pitch=0.0, roll=0.0):
        placement = transform(rotation(yaw, pitch, roll), (x, up, -forward), scale)
        return self.instance(f"res://assets/models/{model}.glb", model, placement)

    def node(self, kind, name, properties, parent="."):
        lines = "".join(f"{key} = {value}\n" for key, value in properties.items())
        self.nodes.append(f'[node name="{self.unique(name)}" type="{kind}" parent="{parent}"]\n{lines}')

    def hud(self, name, kind, properties, parent):
        """A node the game looks up by its exact name."""
        lines = "".join(f"{key} = {value}\n" for key, value in properties.items())
        self.nodes.append(f'[node name="{name}" type="{kind}" parent="{parent}"]\n{lines}')

    def sub(self, kind, properties):
        key = f"s{len(self.subs) + 1}"
        lines = "".join(f"{name} = {value}\n" for name, value in properties.items())
        self.subs.append(f'[sub_resource type="{kind}" id="{key}"]\n{lines}')
        return f'SubResource("{key}")'

    def save(self):
        parts = ["[gd_scene format=3]\n"]
        parts += [f'[ext_resource type="PackedScene" path="{path}" id="{key}"]' for path, key in self.externals.items()]
        parts += [f'[ext_resource type="FontFile" path="{path}" id="{key}"]' for path, key in self.fonts.items()]
        parts += ["", *self.subs, f'[node name="{self.name}" type="{self.kind}"]\n', *self.nodes]
        folder = OUT / self.folder
        folder.mkdir(parents=True, exist_ok=True)
        (folder / f"{self.name}.tscn").write_text("\n".join(parts), encoding="utf-8")


def color(hex_color):
    return f"Color({', '.join(number(int(hex_color[i : i + 2], 16) / 255) for i in (0, 2, 4))}, 1)"


PIGEON = 94
CORNERS = ("top_left", "top_right", "bottom_left", "bottom_right")
LAMPS = [(side * 6.6, forward) for forward in (-14, 1, 22, 40) for side in (-1, 1)]


def town(s):
    for forward in (40, 200):
        s.put("street", 0, forward)
    s.put("hills", 0, 60)
    s.put("church", 34, 128, -25, scale=1.25)
    houses = ["house_a", "house_b", "house_c", "house_d"]
    for side in (-1, 1):
        for row, distance in enumerate((14.0, 31.0, 48.0)):
            for i in range(-3, 14):
                forward = i * 12.5 + (3 if side > 0 else 0) + row * 4
                # The pigeon already dealt with these.
                if abs(forward - PIGEON) < (22 if row == 0 else 15 if row == 1 else 0):
                    if row == 0:
                        s.put("debris", side * random.uniform(11, 16), forward, random.uniform(0, 360), scale=random.uniform(1.7, 2.6))
                    continue
                house = houses[(i * 3 + row + (side > 0)) % 4]
                s.put(house, side * (distance + random.uniform(-0.4, 0.4)), forward, -90 * side + random.uniform(-2, 2))
                if row:
                    s.put(random.choice(("tree_green", "tree_gold")), side * (distance - 8), forward + 6, random.uniform(0, 360), scale=random.uniform(0.9, 1.4))
        for i in range(-3, 5):
            start = i * 12.5 + (3 if side > 0 else 0)
            for k, offset in enumerate((-4.6, -1.6 - 1.4, 3.0, 6.0)):
                model = "fence" if (i + (side > 0)) % 2 else "hedge"
                s.put(model, side * 7.75, start + offset + (0 if k < 2 else 0.2), 90 * -side)
            # The poster stands here instead of a tree.
            if (side, i) != (1, 0):
                s.put(random.choice(("tree_green", "tree_gold", "tree_green")), side * 9.6, start + 6.2, random.uniform(0, 360), scale=random.uniform(0.75, 1.0))
            for _ in range(2):
                s.put("gnome", side * random.uniform(8.4, 9.2), start + random.uniform(2, 4.8), -90 * side + random.uniform(-40, 40))
    for x, forward in LAMPS:
        s.put("lamp", x, forward, 0 if x > 0 else 180)
    s.put("bench", -6.5, 9, 90)
    s.put("bench", 6.5, -5, -90)
    s.put("mailbox", 6.4, 14.5, -90)
    s.put("car", 3.0, 17, 184)
    s.put("car", -2.95, -9, 2)
    s.put("car", -1.4, 60, 130, up=1.45, roll=168, pitch=8)


def boss(s):
    s.put("pigeon", 0, PIGEON)
    for x, forward in ((-6, PIGEON - 7), (6, PIGEON + 4)):
        s.put("crater", x, forward, random.uniform(0, 360))
        for _ in range(7):
            angle = random.uniform(0, math.tau)
            s.put(random.choice(("puff_light", "puff_light", "puff_dark")), x + 9 * math.cos(angle), forward + 8 * math.sin(angle), random.uniform(0, 360), scale=random.uniform(1.0, 2.1))


def fight(s):
    s.put("opa", -0.7, 0, 180)
    s.put("oma", 1.5, 0.3, 194)
    s.put("flash", -0.7, 1.4, 180, up=0.95, scale=1.5)
    for reach, turn, pitch in ((3.4, 0, 0), (7, 1.2, -0.6), (11, -1.4, 0.5), (16, 0.5, 0.2), (22, -0.8, 1.0), (29, 1.0, 1.4)):
        angle = math.radians(turn)
        s.put("tracer", -0.7 - reach * math.sin(angle), reach * math.cos(angle), 180 + turn, up=0.95 + reach * math.sin(math.radians(pitch)), pitch=-pitch)
    for i in range(26):
        forward = 8.5 + i * 1.15 + random.uniform(-0.5, 0.5)
        x = random.uniform(-3.4, 3.4)
        if abs(x - 3.0) < 1.4 and 14 < forward < 20:
            x -= 3
        s.put("scooter", x, forward, random.uniform(-14, 14), roll=random.uniform(-9, 9), scale=1.55)
    for x, forward, yaw in ((-1.6, 6.8, 40), (1.0, 7.6, 150), (2.6, 9.4, 260)):
        s.put("scooter", x, forward, yaw, up=0.25, roll=86, scale=1.55)
    s.put("blast", -0.4, 12.4)
    s.put("blast", 1.8, 33, 80, scale=1.5)
    s.put("puff_light", 1.1, 7.8, scale=0.28, up=0.1)
    for x, forward, scale in ((-2.6, 3.4, 1.0), (2.3, -3.2, 0.7), (0.6, 24, 1.5), (-3.0, 15, 1.1), (5.2, 6.4, 0.6)):
        s.put("splat", x, forward, random.uniform(0, 360), scale=scale, up=0.16 if abs(x) > 4 else 0.0)
    s.node("OmniLight3D", "MuzzleLight", {
        "transform": transform(rotation(), (-0.7, 1.3, -1.9)), "light_color": color("FFB648"),
        "light_energy": "3.0", "omni_range": "7.0",
    })
    s.node("OmniLight3D", "BlastLight", {
        "transform": transform(rotation(), (-0.4, 1.6, -11.6)), "light_color": color("FF9A3C"),
        "light_energy": "2.5", "omni_range": "8.0",
    })


def posters(s):
    for x, forward, yaw in ((8.2, 9.4, -42), (-9.0, 27.0, 50)):
        name = s.put("billboard", x, forward, yaw)
        for key, height, size, tint in (("poster.thanks_for_leaving", 1.86, 44, "8F2F25"), ("poster.program", 1.48, 21, "4A4A52")):
            s.node("Label3D", "Text", {
                "transform": transform(rotation(), (0, height, 0.1)), "pixel_size": "0.0075",
                "modulate": color(tint), "text": f'"{key}"', "font_size": size, "outline_size": 0,
                "shaded": "true", "double_sided": "false", "width": "530.0", "autowrap_mode": 3,
            }, parent=name)


CAMERAS = {
    "Hero": ((1.1, 1.15, 5.6), (-1.0, 14.5, -40), 62),
    "Play": ((0, 14.5, 9.5), (0, 0, -5.5), 42),
    "Boss": ((0, 46, 58), (0, 24, -50), 50),
    "Portrait": ((2.7, 1.45, -3.3), (0.35, 1.05, 0.1), 40),
}

MOODS = {
    "evening": {
        "sun": ("FFBE78", 2.7, (0.46, -0.44, -0.72)), "top": "3E86C9", "horizon": "FFC48C", "ground": "FFC48C",
        "ambient": 1.0, "fog": ("FFCFA3", 0.0007, 0.1), "exposure": 1.15, "saturation": 1.28, "lamps": 1.2,
    },
    "noon": {
        "sun": ("FFF4DF", 2.5, (0.45, -0.80, -0.25)), "top": "3F8FDB", "horizon": "CDE7F5", "ground": "B7C7A5",
        "ambient": 1.1, "fog": ("D6EAF5", 0.0006, 0.05), "exposure": 1.1, "saturation": 1.25, "lamps": 0.0,
    },
    "night": {
        "sun": ("9DBBFF", 0.9, (0.50, -0.62, 0.45)), "top": "0B1230", "horizon": "2B3560", "ground": "141826",
        "ambient": 0.9, "fog": ("3A4A80", 0.0014, 0.1), "exposure": 1.4, "saturation": 1.1, "lamps": 5.0,
    },
}


def light(s, look):
    sky_material = s.sub("ProceduralSkyMaterial", {
        "sky_top_color": color(look["top"]), "sky_horizon_color": color(look["horizon"]), "sky_curve": "0.12",
        "ground_bottom_color": color(look["ground"]), "ground_horizon_color": color(look["horizon"]),
        "sun_angle_max": "12.0", "sun_curve": "0.08",
    })
    sky = s.sub("Sky", {"sky_material": sky_material})
    fog, density, scatter = look["fog"]
    environment = s.sub("Environment", {
        "background_mode": 2, "sky": sky, "ambient_light_source": 3, "ambient_light_energy": look["ambient"],
        "tonemap_mode": 4, "tonemap_exposure": look["exposure"], "tonemap_white": "6.0",
        "ssao_enabled": "true", "ssao_radius": "1.6", "ssao_intensity": "2.4", "ssil_enabled": "true",
        "sdfgi_enabled": "true", "sdfgi_use_occlusion": "true", "sdfgi_energy": "1.0",
        "glow_enabled": "true", "glow_intensity": "0.45", "glow_bloom": "0.0", "glow_hdr_threshold": "1.4",
        "fog_enabled": "true", "fog_light_color": color(fog), "fog_density": density,
        "fog_sun_scatter": scatter, "fog_sky_affect": "0.05",
        "adjustment_enabled": "true", "adjustment_saturation": look["saturation"], "adjustment_contrast": "1.05",
    })
    s.node("WorldEnvironment", "Environment", {"environment": environment})
    tint, energy, direction = look["sun"]
    s.node("DirectionalLight3D", "Sun", {
        "transform": looking((0, 0, 0), direction), "light_color": color(tint), "light_energy": energy,
        "light_angular_distance": "0.6", "shadow_enabled": "true", "shadow_bias": "0.04",
        "directional_shadow_max_distance": "190.0", "directional_shadow_blend_splits": "true",
    })
    if look["lamps"]:
        for x, forward in LAMPS:
            s.node("OmniLight3D", "LampLight", {
                "transform": transform(rotation(), (x, 3.6, -forward)), "light_color": color("FFC978"),
                "light_energy": look["lamps"], "omni_range": "11.0",
            })


def mood(name, look):
    s = Scene("look", f"look_{name}")
    s.instance("res://scenes/look/street.tscn", "Street", transform(rotation(), (0, 0, 0)))
    light(s, look)
    for camera, (origin, target, fov) in CAMERAS.items():
        s.node("Camera3D", camera, {
            "transform": looking(origin, target), "current": "true" if camera == "Hero" else "false",
            "fov": float(fov), "far": "900.0",
        })
    s.save()


SLAB = "res://assets/fonts/AlfaSlabOne-Regular.ttf"


def label(s, name, size, tint, anchors, offsets, align=0, parent="Hud", text='""', valign=1, icons=False, slab=False):
    """With `icons`, the text can show buttons as pictures. With `slab`, it is a headline."""
    left, top, right, bottom = anchors
    font, tint_name, size_name = ("normal_font", "default_color", "normal_font_size") if icons else ("font", "font_color", "font_size")
    fonts = {f"theme_override_fonts/{font}": s.font(SLAB)} if slab else {}
    s.hud(name, "RichTextLabel" if icons else "Label", {
        "anchor_left": left, "anchor_top": top, "anchor_right": right, "anchor_bottom": bottom,
        "offset_left": offsets[0], "offset_top": offsets[1], "offset_right": offsets[2], "offset_bottom": offsets[3],
        "mouse_filter": 2, f"theme_override_colors/{tint_name}": color(tint),
        "theme_override_colors/font_outline_color": color("2A1D18"), "theme_override_constants/outline_size": max(5, size // 5),
        f"theme_override_font_sizes/{size_name}": size, **fonts, "text": text, "horizontal_alignment": align,
        "vertical_alignment": valign, "autowrap_mode": 3,
    }, parent)


def bar(s, name, tint, anchors, offsets):
    left, top, right, bottom = anchors
    corners = {f"corner_radius_{corner}": 8 for corner in CORNERS}
    back = s.sub("StyleBoxFlat", {"bg_color": color("2A1D18"), **corners})
    fill = s.sub("StyleBoxFlat", {"bg_color": color(tint), **corners})
    s.hud(name, "ProgressBar", {
        "anchor_left": left, "anchor_top": top, "anchor_right": right, "anchor_bottom": bottom,
        "offset_left": offsets[0], "offset_top": offsets[1], "offset_right": offsets[2], "offset_bottom": offsets[3],
        "theme_override_styles/background": back, "theme_override_styles/fill": fill, "value": 100, "show_percentage": "false",
    }, "Hud")


def game():
    """Light, camera, and HUD. The Game class in Rust fills them with life."""
    s = Scene("game", "game", "Game")
    # Brighter shadows than in the look study: enemies must stay visible.
    light(s, MOODS["evening"] | {"ambient": 1.35, "lamps": 0.0})
    # Higher than in the look study: the player must see what comes from behind.
    views = {"Hero": CAMERAS["Hero"], "Play": ((0, 21.5, 11.6), (0, 0, 0.3), 50)}
    for camera, (origin, target, _) in views.items():
        s.node("Marker3D", camera, {"transform": looking(origin, target)})
    s.node("Camera3D", "Camera", {"transform": looking(*CAMERAS["Hero"][:2]), "current": "true", "fov": 50.0, "far": "900.0"})
    s.nodes.append('[node name="Hud" type="CanvasLayer" parent="."]\n')
    s.hud("Markers", "Control", {"anchor_right": 1, "anchor_bottom": 1, "mouse_filter": 2}, "Hud")
    paper, gold = "F6F1E4", "FFC61A"
    label(s, "SavedCaption", 22, paper, (0, 0, 0, 0), (40, 22, 700, 54), text='"hud.saved_caption"')
    label(s, "Saved", 46, gold, (0, 0, 0, 0), (40, 48, 700, 110), slab=True)
    label(s, "Reserves", 26, paper, (0, 0, 0, 0), (40, 112, 700, 184))
    label(s, "Upgrades", 20, paper, (0, 0, 0, 1), (40, 200, 480, -180), valign=0)
    label(s, "Objective", 34, gold, (0.5, 0, 1, 0), (0, 22, -40, 74), 2, slab=True)
    label(s, "Bus", 24, paper, (0.5, 0, 1, 0), (0, 76, -40, 112), 2)
    label(s, "Condition", 22, "FF8A6B", (0.5, 0, 1, 0), (0, 112, -40, 180), 2, valign=0)
    label(s, "Name", 30, paper, (0, 1, 0, 1), (40, -122, 700, -76))
    label(s, "Banner", 40, paper, (0, 0.12, 1, 0.32), (260, 0, -260, 0), 1, icons=True, slab=True)
    label(s, "Prompt", 30, paper, (0.2, 1, 0.8, 1), (0, -194, 0, -134), 1, icons=True)
    label(s, "Controls", 24, paper, (0.5, 1, 1, 1), (0, -136, -40, -30), 2, icons=True)
    bar(s, "Health", "E0344E", (0, 1, 0, 1), (40, -66, 400, -38))
    bar(s, "Progress", "FFC61A", (0.5, 1, 0.5, 1), (-190, -130, 190, -106))
    s.hud("End", "ColorRect", {
        "anchor_right": 1, "anchor_bottom": 1, "color": "Color(0.09, 0.05, 0.08, 0.78)", "visible": "false",
    }, "Hud")
    label(s, "Title", 84, gold, (0, 0.14, 1, 0.34), (120, 0, -120, 0), 1, parent="Hud/End", slab=True)
    label(s, "Text", 34, paper, (0.15, 0.36, 0.85, 0.8), (0, 0, 0, 0), 1, parent="Hud/End")
    label(s, "Again", 28, gold, (0, 0.84, 1, 0.92), (0, 0, 0, 0), 1, parent="Hud/End", icons=True)
    s.save()


def main():
    game()
    street = Scene("look", "street")
    town(street)
    boss(street)
    fight(street)
    posters(street)
    street.save()
    for name, look in MOODS.items():
        mood(name, look)


if __name__ == "__main__":
    main()
