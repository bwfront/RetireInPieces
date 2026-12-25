"""Builds the models: blender -b --factory-startup --python-exit-code 1 --python tools/models/build.py [-- name …]

Without names it builds everything. The results go to godot/assets/models/ and are committed.
"""

import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
sys.dont_write_bytecode = True

import bpy  # noqa: E402

import arsenal  # noqa: E402
import callcenter  # noqa: E402
import characters  # noqa: E402
import district  # noqa: E402
import foes  # noqa: E402
import gadgets  # noqa: E402
import missions  # noqa: E402
import objects  # noqa: E402
import pension  # noqa: E402
import people  # noqa: E402
import places  # noqa: E402
import tiles  # noqa: E402
import town  # noqa: E402
import weapons  # noqa: E402


def main():
    names = set(sys.argv[sys.argv.index("--") + 1 :]) if "--" in sys.argv else set()
    modules = (characters, people, town, tiles, callcenter, places, objects, foes, missions, district, weapons, arsenal, gadgets, pension)
    makers = {maker.__name__: maker for module in modules for maker in module.ALL}
    unknown = names - makers.keys()
    if unknown:
        raise SystemExit(f"Unknown models: {', '.join(sorted(unknown))}")
    bpy.ops.wm.read_factory_settings(use_empty=True)
    folder = HERE.parents[1] / "godot/assets/models"
    folder.mkdir(parents=True, exist_ok=True)
    for name, maker in makers.items():
        if not names or name in names:
            maker().export(folder)


main()
