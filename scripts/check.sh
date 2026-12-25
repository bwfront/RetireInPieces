#!/usr/bin/env bash
# Runs every check. Only a final "CHECKS PASSED." means green.
# Steps that do not wait for Cargo's build lock run next to the Cargo steps.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."

export CARGO_BUILD_WARNINGS=deny
windows=x86_64-pc-windows-gnu
logs="$(mktemp -d)"
trap 'rm -rf "$logs"' EXIT

sources() {
    python3 scripts/test_guard.py
    python3 -B scripts/guard.py
    cargo fmt --all -- --check
}

dependencies() {
    cargo deny --locked --log-level error check
}

rust() {
    cargo clippy --locked --workspace --all-targets -- -D warnings
    # The friends' platform: type-checks everything for Windows without a Windows linker.
    cargo clippy --locked --workspace --all-targets --target "$windows" -- -D warnings
    RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --no-deps --document-private-items
    # Crates without tests are fine as long as they hold no logic.
    cargo nextest run --locked --workspace --no-fail-fast --no-tests=pass
    cargo build --locked --workspace
    godot_project
}

# Starts the project for real: a broken scene, asset, or Rust extension only shows up here.
godot_project() {
    local output
    output="$(
        timeout 120 mise exec -- godot --headless --path godot --import 2>&1
        timeout 60 mise exec -- godot --headless --path godot --quit-after 5 2>&1
    )" || { echo "$output"; echo "ERROR: Godot failed to start." >&2; return 1; }
    if grep -E '^(SCRIPT |USER )?ERROR:' <<<"$output"; then
        echo "$output"
        echo "ERROR: Godot reported errors." >&2
        return 1
    fi
    if ! grep -q 'godot-rust' <<<"$output"; then
        echo "$output"
        echo "ERROR: Godot did not load the Rust extension." >&2
        return 1
    fi
}

names=(sources dependencies rust)
pids=()
for name in "${names[@]}"; do
    # A fresh shell keeps `set -e` active inside the step.
    (set -euo pipefail; "$name") >"$logs/$name" 2>&1 &
    pids+=("$!")
done

failed=0
for index in "${!names[@]}"; do
    status=0
    wait "${pids[$index]}" || status=$?
    echo "==> ${names[$index]}"
    cat "$logs/${names[$index]}"
    if [ "$status" -ne 0 ]; then
        echo "FAILED: ${names[$index]}" >&2
        failed=1
    fi
done
[ "$failed" -eq 0 ] || exit 1
echo "CHECKS PASSED."
