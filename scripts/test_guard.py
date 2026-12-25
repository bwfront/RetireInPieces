#!/usr/bin/env python3
"""Proves that every guard in guard.py rejects what it should and accepts clean code."""

import struct
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
sys.dont_write_bytecode = True

import guard  # noqa: E402

LICENSE = '[[asset]]\npath = "a.png"\nsource = "own work"\nauthor = "us"\nlicense = "{}"\n'


def png(size):
    return b"\x89PNG\r\n\x1a\n" + struct.pack(">I4sII", 13, b"IHDR", size, size)


class GuardTest(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.root = Path(folder.name)
        self.write("godot/assets/licenses.toml", "")

    def write(self, name, content):
        path = self.root / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(content if isinstance(content, bytes) else content.encode())

    def sim(self, content):
        self.write("crates/game-sim/src/lib.rs", content)

    def test_file_size(self):
        self.sim("//\n" * 800)
        self.assertEqual(guard.check_file_sizes(self.root), [])
        self.sim("//\n" * 801)
        self.assertEqual(len(guard.check_file_sizes(self.root)), 1)

    def test_long_inline_tests(self):
        self.sim("#[cfg(test)]\nmod tests {\n" + "// x\n" * 101 + "}\n")
        self.assertEqual(len(guard.check_file_sizes(self.root)), 1)

    def test_allow_and_unsafe(self):
        self.sim('// unsafe #[allow(x)]\nconst A: &str = "unsafe";\n')
        self.assertEqual(guard.check_shortcuts(self.root), [])
        self.sim("#[allow(dead_code)]\nfn a() {}\n")
        self.assertEqual(len(guard.check_shortcuts(self.root)), 1)
        self.sim("unsafe fn a() {}\n")
        self.assertEqual(len(guard.check_shortcuts(self.root)), 1)

    def test_second_unsafe_in_godot_crate(self):
        self.write(guard.UNSAFE_FILE, "unsafe impl A for B {}\n")
        self.assertEqual(guard.check_shortcuts(self.root), [])
        self.write(guard.UNSAFE_FILE, "unsafe impl A for B {}\nunsafe fn c() {}\n")
        self.assertEqual(len(guard.check_shortcuts(self.root)), 1)

    def test_workspace_lints_required(self):
        self.write("crates/game-sim/Cargo.toml", "[lints]\nworkspace = true\n")
        self.assertEqual(guard.check_shortcuts(self.root), [])
        self.write("crates/game-sim/Cargo.toml", "[package]\n")
        self.assertEqual(len(guard.check_shortcuts(self.root)), 1)

    def test_balance_numbers(self):
        for clean in (
            "let a = b * 0.5 + 1.0;",
            "let a: [u8; 2] = b; // 35",
            "let a = pair.0;",
            "let a = 64; // not-balance: size of the grid cache",
            "#[cfg(test)]\nmod tests {\n    const A: i32 = 35;\n}",
        ):
            self.sim(clean + "\n")
            self.assertEqual(guard.check_balance_numbers(self.root), [], clean)
        for bad in ("let damage = 35;", "const HP: f32 = 1_200.0;", "a(7_u32)", "a(3.5f32)"):
            self.sim(bad + "\n")
            self.assertEqual(len(guard.check_balance_numbers(self.root)), 1, bad)

    def test_dependencies(self):
        def errors(name, dependency, kind=None):
            package = {"name": name, "dependencies": [{"name": dependency, "kind": kind}]}
            return len(guard.dependency_errors({"packages": [package]}))

        self.assertEqual(errors("game-sim", "game-data"), 0)
        self.assertEqual(errors("game-sim", "proptest", "dev"), 0)
        self.assertEqual(errors("game-sim", "proptest"), 1)
        self.assertEqual(errors("game-sim", "godot"), 1)
        self.assertEqual(errors("game-new", "game-data"), 1)

    def test_godot_scripts(self):
        self.write("godot/main.tscn", "[gd_scene format=3]\n")
        self.assertEqual(guard.check_godot(self.root), [])
        self.write("godot/opa.gd", "extends Node\n")
        self.write("godot/main.tscn", '[sub_resource type="GDScript" id="1"]\n')
        self.assertEqual(len(guard.check_godot(self.root)), 2)

    def translations(self, english, german):
        self.write("godot/translations/en.po", english)
        self.write("godot/translations/de.po", german)
        return guard.check_translations(self.root)

    def test_translations(self):
        header = 'msgid ""\nmsgstr ""\n"Language: x\\n"\n\n'
        entry = header + 'msgid "a.b"\nmsgstr "{}"\n'
        self.assertEqual(self.translations(entry.format("Hi {name}"), entry.format("Na {name}")), [])
        self.assertEqual(len(self.translations(entry.format("Hi"), header)), 1)
        self.assertEqual(len(self.translations(header, entry.format("Na"))), 1)
        self.assertEqual(len(self.translations(entry.format("Hi"), entry.format(""))), 1)
        self.assertEqual(len(self.translations(entry.format("Hi {name}"), entry.format("Na {nme}"))), 1)
        self.assertEqual(len(self.translations(entry.format("Hi"), entry.format("Na") + 'msgid "a.b"\nmsgstr "x"\n')), 1)

    def test_plural_translations(self):
        plural = 'msgid "a.b"\nmsgid_plural "a.b"\nmsgstr[0] "{}"\nmsgstr[1] "{}"\n'
        self.assertEqual(self.translations(plural.format("x", "y"), plural.format("x", "y")), [])
        self.assertEqual(len(self.translations(plural.format("x", "y"), plural.format("x", ""))), 1)

    def test_hard_coded_text(self):
        entry = 'msgid "a.b"\nmsgstr "x"\n'
        self.write("godot/main.tscn", 'text = "a.b"\n')
        self.write("crates/game-godot/src/lib.rs", 'fn a() { tr("a.b"); }\n')
        self.assertEqual(self.translations(entry, entry), [])
        self.write("godot/main.tscn", 'text = "Start"\n')
        self.write("crates/game-godot/src/lib.rs", 'fn a() { tr("a.c"); }\n')
        self.assertEqual(len(self.translations(entry, entry)), 2)

    def test_assets(self):
        self.write("godot/assets/a.png", png(2048))
        self.assertEqual(len(guard.check_assets(self.root)), 1)
        self.write("godot/assets/licenses.toml", LICENSE.format("CC0-1.0"))
        self.assertEqual(guard.check_assets(self.root), [])
        self.write("godot/assets/licenses.toml", LICENSE.format("CC-BY-NC-4.0"))
        self.assertEqual(len(guard.check_assets(self.root)), 1)
        self.write("godot/assets/licenses.toml", LICENSE.format("CC0-1.0"))
        self.write("godot/assets/a.png", png(4096))
        self.assertEqual(len(guard.check_assets(self.root)), 1)
        (self.root / "godot/assets/a.png").unlink()
        self.assertEqual(len(guard.check_assets(self.root)), 1)


if __name__ == "__main__":
    unittest.main()
