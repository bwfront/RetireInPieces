#!/usr/bin/env bash
# Builds the game and starts it. Extra arguments go to Godot, for example: --language de
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."
cargo build --locked --workspace
[ -d godot/.godot/imported ] || mise exec -- godot --headless --path godot --import
exec mise exec -- godot --path godot "$@"
