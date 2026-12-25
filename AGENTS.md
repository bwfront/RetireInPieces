# AGENTS.md — Retire in Pieces

Rules for every change. Agents write all code here, so what matters is enforced by
`./scripts/check.sh`, not only written down.

## The game
English title: **Retire in Pieces**. German title: **Frühableben**. In the game, the government
program is called Operation Sunset (German: Operation Abendrot).

The pension fund is empty, so the state sends pensioners to war against giant monsters. Dying is
officially the plan: a dead pensioner bequeaths their gear to the next one.

- Online co-op shooter seen from above, in 3D. Balanced for every player count from 1 to 6.
- Runs are roguelite: loot and upgrades during the run, inheritance as permanent progression.
  Permanent progression adds options, not raw power: friends who play rarely must keep up.
- Controller first, manual aiming. Runs on Windows and Linux.
- Dark, absurd, ironic humor that comes from the mechanics, not only from lines of text.
- Graphics are a core requirement, not late polish.
- English first, German from the start.

## 1. Architecture
Rust holds all logic. Godot only shows it.

| Crate | Purpose | May use |
|---|---|---|
| `game-data` | typed, validated balance data from `data/` | – |
| `game-sim` | the whole simulation, no graphics, I/O, clocks, or threads | `game-data` |
| `game-net` | protocol and replication; the host decides | `game-sim` |
| `game-bots` | headless runs for balance and budgets | `game-data`, `game-sim` |
| `game-godot` | presentation, sound, menus, input | all but `game-bots`, plus `godot` |

- `scripts/guard.py` enforces this table and the external crates. A new edge is an architecture
  decision: ask the user, then change both places.
- The simulation is deterministic: same seed and same inputs give the same run.
  `crates/game-sim/clippy.toml` bans what breaks that.
- No GDScript and no C#. Only `game-godot` knows Godot.
- Godot (`mise.toml`), Rust (`rust-toolchain.toml`), and `godot` (`Cargo.toml`) are pinned.
  Upgrade them on purpose, never as a side effect.

## 2. No shortcuts
- No `unwrap`, `expect`, `panic!`, `todo!`, `unimplemented!`, `dbg!`, `println!`, or `slice[i]`.
- No `#[allow]`. A truly unavoidable exception is `#[expect(lint, reason = "…")]`.
- No `unsafe`, except the one Godot entry point in `crates/game-godot/src/lib.rs`.
- Never weaken a lint, guard, budget, or test to get a change through. Ask the user.

## 3. Structure
- At most 800 lines per Rust file and 100 lines per inline test module; longer tests go into
  `tests.rs`. There is no exemption list.
- Game values (damage, health, drop rates, speeds) live in `data/`. In `game-sim`, only 0, 0.5, 1,
  and 2 are allowed as numbers. For a number that is no game value, add `// not-balance: <reason>`.
- A new weapon, enemy, or upgrade should be mostly data. If it needs a special case in unrelated
  code, fix the system first.

## 4. Assets
- Every file in `godot/assets/` has an entry in `licenses.toml` with source, author, and license.
- Textures are at most 2048 px, files at most 20 MiB.
- Models are code: `tools/models/build.py` generates every `.glb` with Blender (command in the
  file). Change the script, never the `.glb`. All colors come from `PALETTE` in `kit.py`.
- `tools/scenes/build_look.py` generates the look study in `godot/scenes/look/`.

## 5. Languages
- Never hard-code text that players see. Use a key like `menu.start_run` in scenes and `tr("…")`,
  and add it to every file in `godot/translations/` in the same change. English is the source.
- `game-data`, `game-sim`, and `game-net` hold IDs, never player-facing text.
- Translate the joke, not the words. German may use a different joke when that one is funnier.
- Use `{name}` placeholders and plural forms instead of gluing sentences together. Leave room in
  the UI: German is often much longer.
- Code, comments, commits, and docs are in English.

## 6. Tests
- Logic ships with tests in the same change. Tests check behavior, not the implementation.
- A fixed bug gets a test that fails without the fix.

## 7. Done means
1. `./scripts/check.sh` ends with `CHECKS PASSED.`
2. New logic has tests.
3. Visible changes were looked at in the running game, not only compiled.

## 8. Guards that come with the code they check
Add each one in the same change as the first code it applies to:
- **Data:** every file in `data/` loads and passes validation (first data file).
- **Replay:** the same seed and inputs give the same state hash (first simulation step).
- **Bots:** runs with 1 to 6 players stay inside the agreed win rate and duration (first full run).
- **Budgets:** time per tick and bytes per second with a full horde (first horde, first replication).
- **Look:** fixed color palette and model scale (once the user has approved the first scene).
