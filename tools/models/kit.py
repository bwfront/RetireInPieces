"""Building blocks for all models: one palette, a few beveled low-poly shapes, one exporter.

Units are meters. Models face -Y in Blender, which is +Z in Godot.
"""

import math
import random
from contextlib import contextmanager

import bmesh
import bpy
from mathutils import Euler, Matrix, Vector

# name: (sRGB hex, roughness, metallic, emission strength)
PALETTE = {
    "grass": ("8FB65A", 1.0, 0, 0),
    "grass_dark": ("769F48", 1.0, 0, 0),
    "hedge": ("4F8040", 1.0, 0, 0),
    "leaf": ("6FA04A", 1.0, 0, 0),
    "leaf_warm": ("C9A23F", 1.0, 0, 0),
    "asphalt": ("66666F", 0.95, 0, 0),
    "asphalt_dark": ("5A5A63", 0.95, 0, 0),
    "paving": ("CDBFA6", 0.9, 0, 0),
    "paving_dark": ("B5A68E", 0.9, 0, 0),
    "stone": ("A79F93", 0.9, 0, 0),
    "white": ("F6F1E4", 0.8, 0, 0),
    "cream": ("F3E2BC", 0.9, 0, 0),
    "yellow": ("EFC46A", 0.9, 0, 0),
    "pink": ("E9A794", 0.9, 0, 0),
    "blue": ("9FC3CC", 0.9, 0, 0),
    "timber": ("5B3A28", 0.85, 0, 0),
    "wood": ("9A6740", 0.8, 0, 0),
    "roof": ("C0503A", 0.8, 0, 0),
    "roof_alt": ("AC4331", 0.8, 0, 0),
    "roof_dark": ("7D3A33", 0.8, 0, 0),
    "shutter": ("3E7C66", 0.7, 0, 0),
    "glass": ("7FB2C4", 0.15, 0.1, 0),
    "glass_lit": ("FFD58A", 0.4, 0, 1.2),
    "geranium": ("E0344E", 0.8, 0, 0),
    "skin": ("F0B795", 0.7, 0, 0),
    "skin_red": ("E08C76", 0.7, 0, 0),
    "hair": ("F1EEE6", 0.9, 0, 0),
    "cardigan": ("C98F45", 0.95, 0, 0),
    "cardigan_oma": ("9B62A8", 0.95, 0, 0),
    "skirt": ("4F5B8C", 0.95, 0, 0),
    "trousers": ("6F6552", 0.95, 0, 0),
    "slipper": ("A8323E", 0.95, 0, 0),
    "cap": ("5E6650", 0.95, 0, 0),
    "metal": ("B9BFC4", 0.35, 0.8, 0),
    "gunmetal": ("3B3F47", 0.4, 0.7, 0),
    "army": ("66753F", 0.8, 0, 0),
    "brass": ("E0AC42", 0.3, 0.8, 0),
    "rubber": ("2B2B30", 0.9, 0, 0),
    "red": ("D8392F", 0.6, 0, 0),
    "mail": ("FFC61A", 0.6, 0, 0),
    "scooter": ("1FE0B0", 0.5, 0, 0),
    "feather": ("8798B5", 0.85, 0, 0),
    "feather_light": ("B4C2D8", 0.85, 0, 0),
    "feather_dark": ("4A5670", 0.85, 0, 0),
    "neck_green": ("3E9C80", 0.35, 0.4, 0),
    "neck_purple": ("8B5B9E", 0.35, 0.4, 0),
    "beak": ("4A4550", 0.5, 0, 0),
    "claw": ("DB6A78", 0.7, 0, 0),
    "eye": ("FF5A0A", 0.3, 0, 1.4),
    "lamp": ("FFE3A3", 0.4, 0, 3.0),
    "flash": ("FFC247", 1.0, 0, 4.0),
    "flash_core": ("FFF3C4", 1.0, 0, 8.0),
    "headlight": ("FF4A3A", 0.4, 0, 5.0),
    "smoke": ("F4E8DA", 1.0, 0, 0.12),
    "smoke_dark": ("C4B5AB", 1.0, 0, 0.05),
    "fire": ("FF6A14", 1.0, 0, 1.6),
    "hill": ("9DB87A", 1.0, 0, 0),
    # Town map: ground, places, and pickups.
    "grass_light": ("95BC5F", 1.0, 0, 0),
    "grass_deep": ("88AE54", 1.0, 0, 0),
    "joint": ("9A8B77", 1.0, 0, 0),
    "cobble": ("BFB4A3", 0.9, 0, 0),
    "cobble_warm": ("C9B99F", 0.9, 0, 0),
    "cobble_dark": ("B0A494", 0.9, 0, 0),
    "soil": ("6B4A35", 1.0, 0, 0),
    "water": ("6CC4DE", 0.12, 0, 0),
    "concrete": ("BDB8AE", 0.95, 0, 0),
    "concrete_dark": ("8F8B86", 0.95, 0, 0),
    "stain": ("A39C8F", 0.95, 0, 0),
    "char": ("3A3432", 1.0, 0, 0),
    "ash": ("6E655F", 1.0, 0, 0),
    "neon": ("C9F0E4", 0.4, 0, 1.1),
    "cross": ("16B455", 0.5, 0, 0.9),
    "roof_green": ("5F7F52", 0.85, 0, 0),
    "roof_moss": ("547349", 0.85, 0, 0),
    "plank": ("B47B4B", 0.85, 0, 0),
    "plank_dark": ("A06A3F", 0.85, 0, 0),
    "cabbage": ("A9D46E", 0.9, 0, 0),
    "carrot": ("F0872E", 0.8, 0, 0),
    "bus": ("FBEFD2", 0.5, 0, 0),
    "bus_blue": ("3F86D0", 0.5, 0, 0),
    "curtain": ("E8A33D", 0.95, 0, 0),
    "straw": ("E9CF7E", 1.0, 0, 0),
    "gold": ("FFC530", 0.28, 0.65, 0),
    "glow": ("FFE08A", 0.4, 0, 3.5),
    "pill_blue": ("3FA2F0", 0.4, 0, 0),
    "gum": ("F07F93", 0.5, 0, 0),
    "blower": ("FF7614", 0.5, 0, 0),
    "hoodie": ("D6338A", 0.95, 0, 0),
    "hoodie_dark": ("A32269", 0.95, 0, 0),
    "denim": ("44608F", 0.95, 0, 0),
    "hair_dark": ("3B2A26", 0.8, 0, 0),
    "jet": ("9ADDFF", 0.3, 0, 0.9),
    "bottle": ("3FA05A", 0.55, 0, 0),
    "bottle_brown": ("9B5A28", 0.55, 0, 0),
    "panel": ("D8CDB8", 0.95, 0, 0),
    "sand": ("EBD49A", 1.0, 0, 0),
    # What weapons and gadgets leave in the air.
    "zap": ("9BE8FF", 0.4, 0, 5.0),
    "wave": ("FF6FB0", 0.6, 0, 1.6),
    "soup": ("F28A22", 0.35, 0, 0.25),
    "soup_dark": ("C9601A", 0.45, 0, 0.1),
    "foam": ("BDF3F0", 0.8, 0, 0.35),
    "budgie": ("35C46A", 0.8, 0, 0),
    "budgie_blue": ("3FA9F5", 0.8, 0, 0),
}


def linear(hex_color):
    channels = [int(hex_color[i : i + 2], 16) / 255 for i in (0, 2, 4)]
    return [c / 12.92 if c <= 0.04045 else ((c + 0.055) / 1.055) ** 2.4 for c in channels]


def material(name):
    if name in bpy.data.materials:
        return bpy.data.materials[name]
    hex_color, roughness, metallic, emission = PALETTE[name]
    result = bpy.data.materials.new(name)
    result.use_nodes = True
    shader = next(n for n in result.node_tree.nodes if n.type == "BSDF_PRINCIPLED")
    color = (*linear(hex_color), 1.0)
    shader.inputs["Base Color"].default_value = color
    shader.inputs["Roughness"].default_value = roughness
    shader.inputs["Metallic"].default_value = metallic
    if emission:
        shader.inputs["Emission Color"].default_value = color
        shader.inputs["Emission Strength"].default_value = emission
    return result


class Model:
    """Collects shapes into one mesh, or into several named ones that can move on their own."""

    def __init__(self, name, seed=1):
        self.name = name
        self.random = random.Random(seed)
        self.mesh = bmesh.new()
        self.colors = []
        self.base = Matrix.Identity(4)
        self.parts = {}

    @contextmanager
    def at(self, loc=(0, 0, 0), rot=(0, 0, 0), scale=1.0):
        """Everything built inside is placed relative to this transform."""
        size = (scale, scale, scale) if isinstance(scale, (int, float)) else scale
        previous = self.base
        self.base = previous @ Matrix.LocRotScale(Vector(loc), Euler(rot), Vector(size))
        yield self
        self.base = previous

    @contextmanager
    def part(self, name, pivot=(0, 0, 0)):
        """Everything built inside becomes its own node, placed at the pivot and built around it."""
        if name in self.parts:
            raise KeyError(f"{self.name}: there are two parts called {name}")
        self.parts[name] = (Vector(pivot), bmesh.new(), [])
        with self.more(name):
            yield self

    @contextmanager
    def more(self, name):
        """Adds to a part that is already there."""
        previous = self.mesh, self.colors, self.base
        _, self.mesh, self.colors = self.parts[name]
        self.base = Matrix.Identity(4)
        yield self
        self.mesh, self.colors, self.base = previous

    def _slot(self, color):
        if color not in PALETTE:
            raise KeyError(f"{self.name}: {color} is not in the palette")
        if color not in self.colors:
            self.colors.append(color)
        return self.colors.index(color)

    def _add(self, part, color, matrix, smooth=False, closed=True):
        part.transform(self.base @ matrix)
        if closed:
            bmesh.ops.recalc_face_normals(part, faces=part.faces[:])
        for index, face in enumerate(part.faces):
            face.material_index = self._slot(color(index) if callable(color) else color)
            face.smooth = smooth
        mesh = bpy.data.meshes.new("part")
        part.to_mesh(mesh)
        part.free()
        self.mesh.from_mesh(mesh)
        bpy.data.meshes.remove(mesh)

    @staticmethod
    def _bevel(part, width, min_angle=0.6):
        if width <= 0:
            return
        edges = [e for e in part.edges if len(e.link_faces) == 2 and e.calc_face_angle(0) > min_angle]
        bmesh.ops.bevel(part, geom=edges, offset=width, segments=1, affect="EDGES", clamp_overlap=True)

    def box(self, size, loc, color, rot=(0, 0, 0), bevel=0.02, taper=1.0):
        part = bmesh.new()
        bmesh.ops.create_cube(part, size=1)
        for vert in part.verts:
            if vert.co.z > 0:
                vert.co.x *= taper
                vert.co.y *= taper
            vert.co = Vector(a * b for a, b in zip(vert.co, size))
        self._bevel(part, min(bevel, min(size) * 0.45))
        self._add(part, color, Matrix.LocRotScale(Vector(loc), Euler(rot), None))

    def rod(self, start, end, radius, color, end_radius=None, seg=10, bevel=0.0):
        """A cylinder or cone from one point to another."""
        start, end = Vector(start), Vector(end)
        axis = end - start
        part = bmesh.new()
        bmesh.ops.create_cone(
            part, cap_ends=True, segments=seg, depth=axis.length, radius1=radius,
            radius2=radius if end_radius is None else end_radius,
        )
        self._bevel(part, bevel, 1.0)
        turn = axis.to_track_quat("Z", "Y")
        self._add(part, color, Matrix.LocRotScale((start + end) / 2, turn, None))

    def tube(self, points, radius, color, seg=8, closed=False):
        points = [Vector(p) for p in points]
        pairs = list(zip(points, points[1:] + points[:1] if closed else points[1:]))
        for start, end in pairs:
            self.rod(start, end, radius, color, seg=seg)
            self.ball(radius, end, color, sub=1)

    def ring(self, center, radius, thickness, color, axis="Y", seg=12):
        points = []
        for i in range(seg):
            a, b = (radius * f(i * math.tau / seg) for f in (math.cos, math.sin))
            offset = {"X": (0, a, b), "Y": (a, 0, b), "Z": (a, b, 0)}[axis]
            points.append(Vector(center) + Vector(offset))
        self.tube(points, thickness, color, seg=5, closed=True)

    def ball(self, radius, loc, color, scale=(1, 1, 1), sub=2, rot=(0, 0, 0), jitter=0.0):
        part = bmesh.new()
        bmesh.ops.create_icosphere(part, subdivisions=sub, radius=radius)
        for vert in part.verts:
            vert.co *= 1 + self.random.uniform(-jitter, jitter)
        self._add(part, color, Matrix.LocRotScale(Vector(loc), Euler(rot), Vector(scale)))

    def prism(self, outline, depth, loc, color, rot=(0, 0, 0), bevel=0.0):
        """Extrudes an outline in the XZ plane along Y, centered on `loc`."""
        part = bmesh.new()
        front = [part.verts.new((x, -depth / 2, z)) for x, z in outline]
        back = [part.verts.new((x, depth / 2, z)) for x, z in outline]
        part.faces.new(front)
        part.faces.new(reversed(back))
        for i in range(len(outline)):
            j = (i + 1) % len(outline)
            part.faces.new((front[i], front[j], back[j], back[i]))
        self._bevel(part, bevel)
        self._add(part, color, Matrix.LocRotScale(Vector(loc), Euler(rot), None))

    def surface(self, polygons):
        """Loose faces exactly as given: (corners, color), counterclockwise seen from the front."""
        part, colors = bmesh.new(), []
        for corners, color in polygons:
            part.faces.new([part.verts.new(corner) for corner in corners])
            colors.append(color)
        self._add(part, lambda index: colors[index], Matrix.Identity(4), closed=False)

    def turned(self, profile, loc, color, seg=16, rot=(0, 0, 0)):
        """Spins a profile of (radius, z) or (radius, z, color from here on) around the Z axis."""
        part, colors, loops = bmesh.new(), [], []
        for radius, z, *_ in profile:
            if radius <= 0:
                loops.append([part.verts.new((0, 0, z))] * seg)
                continue
            angles = [i * math.tau / seg for i in range(seg)]
            loops.append([part.verts.new((radius * math.cos(a), radius * math.sin(a), z)) for a in angles])
        shade = color
        for step, lower, upper in zip(profile, loops, loops[1:]):
            shade = step[2] if len(step) > 2 else shade
            for k in range(seg):
                n = (k + 1) % seg
                corners = list(dict.fromkeys((lower[k], lower[n], upper[n], upper[k])))
                part.faces.new(corners)
                colors.append(shade)
        first, last = (step[2] if len(step) > 2 else other for step, other in ((profile[0], color), (profile[-1], shade)))
        for loop, end in ((loops[0], first), (loops[-1], last)):
            if loop[0] is not loop[1]:
                part.faces.new(loop)
                colors.append(end)
        self._add(part, lambda index: colors[index], Matrix.LocRotScale(Vector(loc), Euler(rot), None))

    def cable(self, points, radius, color, seg=6):
        """One smooth skin along a path; the radius may be a list with one value per point."""
        points = [Vector(p) for p in points]
        radii = radius if isinstance(radius, (list, tuple)) else [radius] * len(points)
        part, loops, side = bmesh.new(), [], None
        for i, (point, size) in enumerate(zip(points, radii)):
            along = (points[min(i + 1, len(points) - 1)] - points[max(i - 1, 0)]).normalized()
            if side is None:
                side = along.orthogonal()
            side = (side - along * side.dot(along)).normalized()
            up = along.cross(side)
            angles = [k * math.tau / seg for k in range(seg)]
            loops.append([part.verts.new(point + (side * math.cos(a) + up * math.sin(a)) * size) for a in angles])
        for lower, upper in zip(loops, loops[1:]):
            for k in range(seg):
                n = (k + 1) % seg
                part.faces.new((lower[k], lower[n], upper[n], upper[k]))
        part.faces.new(loops[0])
        part.faces.new(loops[-1])
        self._add(part, color, Matrix.Identity(4))

    def loft(self, rings, seg=16, jitter=0.0):
        """Skins rings of (y, z, half width, half height, color) along a side profile.

        A color may be a tuple to pick from at random. Returns (point, normal, tangent, color)
        for every face, to attach details to.
        """
        centers = [Vector((0, y, z)) for y, z, *_ in rings]
        part, loops, colors, spots = bmesh.new(), [], [], []
        for i, (_, _, wide, high, _) in enumerate(rings):
            tangent = (centers[min(i + 1, len(rings) - 1)] - centers[max(i - 1, 0)]).normalized()
            up = tangent.cross(Vector((1, 0, 0))).normalized()
            loop = []
            for k in range(seg):
                angle = (k + 0.5 * (i % 2)) * math.tau / seg
                grow = 1 + self.random.uniform(-jitter, jitter)
                offset = Vector((1, 0, 0)) * wide * math.cos(angle) + up * high * math.sin(angle)
                loop.append(part.verts.new(centers[i] + offset * grow))
            loops.append(loop)
        for i, (lower, upper) in enumerate(zip(loops, loops[1:])):
            for k in range(seg):
                n = (k + 1) % seg
                if i % 2 == 0:
                    faces = ((lower[k], lower[n], upper[k]), (lower[n], upper[n], upper[k]))
                else:
                    faces = ((lower[k], lower[n], upper[n]), (lower[k], upper[n], upper[k]))
                for face in faces:
                    built = part.faces.new(face)
                    choice = rings[i][4]
                    colors.append(choice if isinstance(choice, str) else self.random.choice(choice))
                    middle = built.calc_center_median()
                    axis = (centers[i + 1] - centers[i]).normalized()
                    outward = middle - (centers[i] + centers[i + 1]) / 2
                    outward = (outward - axis * outward.dot(axis)).normalized()
                    spots.append((middle, outward, axis, colors[-1]))
        for loop, ring in ((loops[0], rings[0]), (loops[-1], rings[-1])):
            part.faces.new(loop)
            colors.append(ring[4] if isinstance(ring[4], str) else ring[4][0])
        self._add(part, lambda index: colors[index], Matrix.Identity(4))
        return spots

    def plume(self, point, normal, tangent, length, width, color):
        """A small feather lying on a surface, pointing against the tangent."""
        along = -tangent
        side = along.cross(normal).normalized()
        turn = Matrix((along, normal, side)).transposed().to_4x4()
        lift = Matrix.Rotation(0.16, 4, "Z")
        outline = [(0, -width * 0.4), (length * 0.6, -width * 0.5), (length, 0), (length * 0.6, width * 0.5), (0, width * 0.4)]
        part = bmesh.new()
        front = [part.verts.new((x, 0.0, z)) for x, z in outline]
        back = [part.verts.new((x, 0.28, z)) for x, z in outline]
        part.faces.new(front)
        part.faces.new(reversed(back))
        for i in range(len(outline)):
            j = (i + 1) % len(outline)
            part.faces.new((front[i], front[j], back[j], back[i]))
        self._add(part, color, Matrix.Translation(point) @ turn @ lift)

    @staticmethod
    def _thing(name, shapes, colors, pivot):
        mesh = bpy.data.meshes.new(name)
        shapes.to_mesh(mesh)
        shapes.free()
        for color in colors:
            mesh.materials.append(material(color))
        thing = bpy.data.objects.new(name, mesh)
        thing.location = pivot
        bpy.context.scene.collection.objects.link(thing)
        return thing

    def export(self, folder):
        things = []
        if self.mesh.verts or not self.parts:
            things.append(self._thing(self.name, self.mesh, self.colors, Vector()))
        for name, (pivot, shapes, colors) in self.parts.items():
            things.append(self._thing(name, shapes, colors, pivot))
        bpy.ops.object.select_all(action="DESELECT")
        for thing in things:
            thing.select_set(True)
        bpy.context.view_layer.objects.active = things[0]
        bpy.ops.export_scene.gltf(
            filepath=str(folder / f"{self.name}.glb"), export_format="GLB", use_selection=True,
            export_yup=True, export_apply=True, export_animations=False,
        )
        corners = [thing.location + vert.co for thing in things for vert in thing.data.vertices]
        spans = (max(c[axis] for c in corners) - min(c[axis] for c in corners) for axis in range(3))
        size = " x ".join(f"{span:.1f}" for span in spans)
        faces = sum(len(thing.data.polygons) for thing in things)
        print(f"MODEL {self.name}: {faces} faces, {size} m, {len(things)} nodes")
        for thing in things:
            bpy.data.objects.remove(thing)
