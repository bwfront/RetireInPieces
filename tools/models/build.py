"""Builds the models: blender -b --factory-startup --python-exit-code 1 --python tools/models/build.py [-- name …]

Without names it builds everything. The results go to godot/assets/models/ and are committed.
"""

import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
sys.dont_write_bytecode = True

import bpy  # noqa: E402

import characters  # noqa: E402
import town  # noqa: E402


def main():
    names = set(sys.argv[sys.argv.index("--") + 1 :]) if "--" in sys.argv else set()
    makers = {maker.__name__: maker for maker in characters.ALL + town.ALL}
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
