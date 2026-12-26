"""Models that move: every part knows which limb it belongs to and where that limb turns.

The horde shader (godot/shaders/horde.gdshader) reads this from two UV maps: limb and x, then y and z
of the joint, in Godot's axes. Untagged parts belong to the body.
"""

from contextlib import contextmanager

from kit import Model
from mathutils import Vector

# The numbers are the same as in the shader.
BODY, LEG_LEFT, LEG_RIGHT, WHEEL, WING_LEFT, WING_RIGHT, WEAPON, ROTOR, HEAD, SPEAKER, TAIL, ARM_LEFT, ARM_RIGHT = range(13)
LEGS = {-1: LEG_LEFT, 1: LEG_RIGHT}
WINGS = {-1: WING_LEFT, 1: WING_RIGHT}
ARMS = {-1: ARM_LEFT, 1: ARM_RIGHT}


class Puppet(Model):
    def __init__(self, name, seed=1):
        super().__init__(name, seed)
        for layer in ("limb", "joint"):
            self.mesh.loops.layers.uv.new(layer)
        self.tag = (BODY, Vector((0, 0, 0)))

    @contextmanager
    def limb(self, number, joint):
        """Everything built inside moves with this limb, which turns around the joint."""
        previous = self.tag
        self.tag = (number, self.base @ Vector(joint))
        yield self
        self.tag = previous

    def _add(self, part, color, matrix, smooth=False, closed=True):
        number, joint = self.tag
        # The exporter turns V upside down, so it is stored upside down.
        values = {"limb": (number, 1 - joint.x), "joint": (joint.z, 1 + joint.y)}
        for name, value in values.items():
            layer = part.loops.layers.uv.new(name)
            for face in part.faces:
                for loop in face.loops:
                    loop[layer].uv = value
        super()._add(part, color, matrix, smooth, closed)
