#!/usr/bin/env python3
"""Source guards that the compiler and Clippy cannot express (see AGENTS.md).

Each `check_*` function takes the repository root and returns a list of error messages.
There are no exemption lists: fix the code instead of the guard.
"""

import json
import re
import struct
import subprocess
import sys
import tomllib
from pathlib import Path

MAX_LINES = 800
MAX_INLINE_TEST_LINES = 100
MAX_SCENE_BYTES = 512 * 1024
MAX_ASSET_BYTES = 20 * 1024 * 1024
MAX_ASSETS_TOTAL_BYTES = 1024 * 1024 * 1024
MAX_TEXTURE_SIZE = 2048

# Workspace crates and external crates each crate may use. A new edge is an architecture
# decision: change it together with AGENTS.md §1.
ALLOWED_DEPENDENCIES = {
    "game-data": {"serde", "toml", "thiserror"},
    "game-sim": {"game-data", "thiserror"},
    "game-net": {"game-sim", "serde", "thiserror"},
    "game-bots": {"game-data", "game-sim", "thiserror"},
    "game-godot": {"game-data", "game-sim", "game-net", "godot", "thiserror"},
}
ALLOWED_DEV_DEPENDENCIES = {"proptest"}

UNSAFE_FILE = "crates/game-godot/src/lib.rs"
ASSET_LICENSES = {"CC0-1.0", "CC-BY-3.0", "CC-BY-4.0", "MIT", "OFL-1.1", "own"}
ASSET_SIDECARS = {".import", ".uid"}

# The first language is the source; every other one must be complete.
LANGUAGES = ("en", "de")
TEXT_KEY = re.compile(r"[a-z][a-z0-9_]*(?:\.[a-z0-9_]+)+")
PLACEHOLDER = re.compile(r"\{(\w+)\}")
SCENE_TEXT = re.compile(
    r'^(?:text|title|tooltip_text|placeholder_text|dialog_text|ok_button_text|cancel_button_text)'
    r' = "((?:\\.|[^"\\])*)"',
    re.M,
)
RUST_TEXT = re.compile(r'\btr(?:_n)?\(\s*"((?:\\.|[^"\\])*)"')

COMMENT_OR_STRING = re.compile(
    r'//[^\n]*|/\*.*?\*/|r(#*)".*?"\1|"(?:\\.|[^"\\])*"|\'(?:\\.[^\']*|[^\'\\])\'', re.S
)
NUMBER = re.compile(r"(?<![\w.])(\d[\d_]*(?:\.\d[\d_]*)?(?:[eE][+-]?\d+)?)(?:_?[iuf](?:8|16|32|64|128|size))?(?!\w)")
NEUTRAL_NUMBERS = {0.0, 0.5, 1.0, 2.0}
NOT_BALANCE = re.compile(r"//\s*not-balance:\s*\S+")


def rust_files(root):
    return sorted((root / "crates").rglob("*.rs"))


def is_test_file(path):
    return path.name == "tests.rs" or "tests" in path.parts


def code_only(text):
    """Blanks comments and literals but keeps line breaks, so line numbers stay correct."""
    return COMMENT_OR_STRING.sub(lambda match: re.sub(r"[^\n]", " ", match.group()), text)


def inline_test_ranges(code):
    """Yields (first, last) line numbers of inline `#[cfg(test)] mod … { … }` blocks."""
    for match in re.finditer(r"#\[cfg\(test\)\]\s*(?:#\[[^\]]*\]\s*)*(?:pub\s+)?mod\s+\w+\s*\{", code):
        depth, end = 1, match.end()
        while depth and end < len(code):
            depth += {"{": 1, "}": -1}.get(code[end], 0)
            end += 1
        yield code.count("\n", 0, match.start()) + 1, code.count("\n", 0, end) + 1


def check_file_sizes(root):
    errors = []
    for path in rust_files(root):
        text = path.read_text(encoding="utf-8")
        name = path.relative_to(root).as_posix()
        lines = len(text.splitlines())
        if lines > MAX_LINES:
            errors.append(f"{name}: {lines} lines (max {MAX_LINES}). Split it into modules.")
        for first, last in inline_test_ranges(code_only(text)):
            if last - first > MAX_INLINE_TEST_LINES:
                errors.append(f"{name}:{first}: inline tests too long. Move them to a tests.rs file.")
    return errors


def check_shortcuts(root):
    errors = []
    for path in rust_files(root):
        name = path.relative_to(root).as_posix()
        code = code_only(path.read_text(encoding="utf-8"))
        if re.search(r"#!?\[\s*(?:cfg_attr\([^\]]*)?allow\s*\(", code):
            errors.append(f"{name}: #[allow] is forbidden.")
        unsafe = len(re.findall(r"\bunsafe\b", code))
        if unsafe > (1 if name == UNSAFE_FILE else 0):
            errors.append(f"{name}: unsafe is only allowed for the Godot entry point.")
    for manifest in sorted((root / "crates").glob("*/Cargo.toml")):
        if tomllib.loads(manifest.read_text(encoding="utf-8")).get("lints") != {"workspace": True}:
            errors.append(f"{manifest.relative_to(root).as_posix()}: must use the workspace lints.")
    return errors


def check_balance_numbers(root):
    """Damage, health, drop rates and the like belong in `data/`, not in the simulation code."""
    errors = []
    for path in sorted((root / "crates/game-sim/src").rglob("*.rs")):
        if is_test_file(path.relative_to(root)):
            continue
        text = path.read_text(encoding="utf-8")
        code = code_only(text)
        tests = list(inline_test_ranges(code))
        for number, (line, original) in enumerate(zip(code.splitlines(), text.splitlines()), 1):
            if NOT_BALANCE.search(original) or any(a <= number <= b for a, b in tests):
                continue
            for match in NUMBER.finditer(line):
                if float(match.group(1).replace("_", "")) not in NEUTRAL_NUMBERS:
                    name = path.relative_to(root).as_posix()
                    errors.append(
                        f"{name}:{number}: number {match.group(1)} in the simulation. Move it to "
                        "data/, or add `// not-balance: <reason>` when it is not a game value."
                    )
    return errors


def dependency_errors(metadata):
    errors = []
    for package in metadata["packages"]:
        name = package["name"]
        if name not in ALLOWED_DEPENDENCIES:
            errors.append(f"{name}: unknown crate. Add its boundary to scripts/guard.py and AGENTS.md.")
            continue
        for dependency in package["dependencies"]:
            allowed = ALLOWED_DEPENDENCIES[name]
            if dependency["kind"] == "dev":
                allowed = allowed | ALLOWED_DEV_DEPENDENCIES
            if dependency["name"] not in allowed:
                errors.append(f"{name}: must not depend on {dependency['name']}.")
    return errors


def check_dependencies(root):
    command = ["cargo", "metadata", "--no-deps", "--format-version=1", "--locked"]
    output = subprocess.run(command, cwd=root, check=True, stdout=subprocess.PIPE).stdout
    return dependency_errors(json.loads(output))


def check_godot(root):
    """Game logic lives in Rust, so the Godot project holds no scripts."""
    errors = []
    for path in sorted((root / "godot").rglob("*")):
        relative = path.relative_to(root)
        if ".godot" in relative.parts or not path.is_file():
            continue
        name = relative.as_posix()
        if path.suffix in {".gd", ".cs"}:
            errors.append(f"{name}: no Godot scripts. Write the logic in Rust.")
        if path.suffix in {".tscn", ".tres"}:
            if path.stat().st_size > MAX_SCENE_BYTES:
                errors.append(f"{name}: scene too large. Split it, or save its data as assets.")
            if 'type="GDScript"' in path.read_text(encoding="utf-8"):
                errors.append(f"{name}: contains an embedded GDScript.")
    return errors


def png_size(path):
    with path.open("rb") as file:
        header = file.read(24)
    if len(header) < 24 or header[:8] != b"\x89PNG\r\n\x1a\n":
        return None
    return struct.unpack(">II", header[16:24])


def check_assets(root):
    errors, total = [], 0
    folder = root / "godot/assets"
    entries = tomllib.loads((folder / "licenses.toml").read_text(encoding="utf-8")).get("asset", [])
    listed = set()
    for entry in entries:
        path = entry.get("path", "")
        if path in listed:
            errors.append(f"licenses.toml: {path} is listed twice.")
        listed.add(path)
        if not all(str(entry.get(key, "")).strip() for key in ("path", "source", "author")):
            errors.append(f"licenses.toml: {path or 'entry'} needs path, source, and author.")
        if entry.get("license") not in ASSET_LICENSES:
            errors.append(f"licenses.toml: {path} has a license that is not allowed.")
    found = set()
    for path in sorted(folder.rglob("*")):
        if not path.is_file() or path.name == "licenses.toml" or path.suffix in ASSET_SIDECARS:
            continue
        name = path.relative_to(folder).as_posix()
        found.add(name)
        size = path.stat().st_size
        total += size
        if name not in listed:
            errors.append(f"godot/assets/{name}: no entry in licenses.toml.")
        if size > MAX_ASSET_BYTES:
            errors.append(f"godot/assets/{name}: larger than {MAX_ASSET_BYTES // 1024**2} MiB.")
        if path.suffix.lower() == ".png":
            dimensions = png_size(path)
            if dimensions is None:
                errors.append(f"godot/assets/{name}: not a valid PNG.")
            elif max(dimensions) > MAX_TEXTURE_SIZE:
                errors.append(f"godot/assets/{name}: larger than {MAX_TEXTURE_SIZE} px.")
    errors += [f"licenses.toml: {name} does not exist." for name in sorted(listed - found)]
    if total > MAX_ASSETS_TOTAL_BYTES:
        errors.append(f"godot/assets: larger than {MAX_ASSETS_TOTAL_BYTES // 1024**2} MiB in total.")
    return errors


def read_po(path):
    """Maps each key to its list of texts (several for plurals). Raises ValueError on bad input."""
    entries, key, texts, target = {}, None, [], None

    def store():
        if key is not None:
            if key in entries:
                raise ValueError(f"{key} is defined twice")
            entries[key] = texts

    for number, raw in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
        line = raw.strip()
        if not line or line.startswith("#"):
            continue
        match = re.fullmatch(r'(?:(msgid_plural|msgid|msgstr(?:\[\d+\])?)\s+)?("(?:\\.|[^"\\])*")', line)
        if match is None:
            raise ValueError(f"line {number} is not valid")
        keyword, value = match.group(1), json.loads(match.group(2))
        if keyword == "msgid":
            store()
            key, texts, target = value, [], "key"
        elif keyword == "msgid_plural":
            target = "plural"
        elif keyword:
            texts.append(value)
            target = "text"
        elif target == "key":
            key += value
        elif target == "text":
            texts[-1] += value
    store()
    entries.pop("", None)
    return entries


def used_text_keys(root):
    """Yields (file, key) for every text shown by a scene or looked up with `tr` in Rust."""
    for path in sorted((root / "godot").rglob("*.tscn")):
        for match in SCENE_TEXT.finditer(path.read_text(encoding="utf-8")):
            yield path.relative_to(root).as_posix(), match.group(1)
    for path in sorted((root / "crates/game-godot").rglob("*.rs")):
        for match in RUST_TEXT.finditer(path.read_text(encoding="utf-8")):
            yield path.relative_to(root).as_posix(), match.group(1)


def check_translations(root):
    errors, languages = [], {}
    for language in LANGUAGES:
        path = root / f"godot/translations/{language}.po"
        try:
            languages[language] = read_po(path)
        except (OSError, ValueError) as error:
            errors.append(f"{language}.po: {error}.")
    if errors:
        return errors
    source = languages[LANGUAGES[0]]
    for language, entries in languages.items():
        errors += [f"{language}.po: {key} is missing." for key in sorted(source.keys() - entries.keys())]
        errors += [f"{language}.po: {key} is not in {LANGUAGES[0]}.po." for key in sorted(entries.keys() - source.keys())]
        for key, texts in sorted(entries.items()):
            if not TEXT_KEY.fullmatch(key):
                errors.append(f"{language}.po: {key!r} is not a key like menu.start_run.")
            if not texts or not all(text.strip() for text in texts):
                errors.append(f"{language}.po: {key} has an empty text.")
            used = {name for text in texts for name in PLACEHOLDER.findall(text)}
            expected = {name for text in source.get(key, texts) for name in PLACEHOLDER.findall(text)}
            if used != expected:
                errors.append(f"{language}.po: {key} has other placeholders than {LANGUAGES[0]}.po.")
    for name, key in used_text_keys(root):
        if key and key not in source:
            errors.append(f"{name}: {key!r} is not a key in {LANGUAGES[0]}.po. Never hard-code text.")
    return errors


CHECKS = [
    check_translations,
    check_file_sizes,
    check_shortcuts,
    check_balance_numbers,
    check_dependencies,
    check_godot,
    check_assets,
]


def main():
    root = Path(__file__).resolve().parents[1]
    errors = [error for check in CHECKS for error in check(root)]
    for error in errors:
        print(f"ERROR: {error}", file=sys.stderr)
    if errors:
        return 1
    print("Source guards passed.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
