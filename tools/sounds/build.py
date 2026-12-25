"""Builds the sounds: uv run --with numpy python -B tools/sounds/build.py [name …]

Without names it builds everything. The results go to godot/assets/sounds/ and are committed. All
of it is calculated here, nothing is recorded or downloaded, and every build gives the same files.
Needs ffmpeg for Ogg Vorbis. `measure.py` checks the results.
"""

import sys
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path

import combat
import foes
import jingles
import music
import people
import town
from kit import RATE, master, write_ogg, write_wav

FOLDER = Path(__file__).resolve().parents[2] / "godot/assets/sounds"
# Longer sounds become Ogg Vorbis. Loops stay WAV, because they must fit to the sample.
LONGEST_WAV = 0.9

# Maker, loudness in LUFS (one-shots: loudest 400 ms, loops: average), and number of variants.
# How loud a sound is in the game is decided in crates/game-godot/src/sound/.
ONE_SHOTS = (
    (combat.minigun_shot, -18.0, 3),
    (combat.hit_metal, -22.0, 3),
    (combat.wreck, -17.0, 3),
    (combat.explosion, -13.0, 2),
    (combat.dash, -18.0, 0),
    (combat.crate_open, -18.0, 0),
    (combat.phone_throw, -18.0, 0),
    (combat.shotgun_shot, -13.0, 3),
    (combat.fireworks_launch, -16.0, 3),
    (combat.bowling_shot, -14.0, 3),
    (combat.bowling_strike, -16.0, 3),
    (people.hurt, -16.0, 3),
    (people.death, -16.0, 0),
    (people.arrive, -18.0, 0),
    (people.scammer_voice, -18.0, 3),
    (people.phone_ring, -18.0, 0),
    (town.dropping_fall, -18.0, 0),
    (town.dropping_land, -13.0, 0),
    (town.pigeon_coo, -14.0, 0),
    (town.bus_horn, -15.0, 0),
    (town.queue_gong, -16.0, 0),
    (town.bottles_clink, -20.0, 3),
    (jingles.pickup, -20.0, 0),
    (jingles.upgrade, -17.0, 0),
    (jingles.objective_done, -16.0, 0),
    (jingles.run_lost, -16.0, 0),
    (jingles.run_won, -16.0, 0),
    (jingles.travel, -16.0, 0),
    (jingles.ui_move, -26.0, 0),
    (jingles.ui_accept, -20.0, 0),
    (foes.armor_clang, -20.0, 3),
    (foes.dog_bark, -16.0, 2),
    (foes.dog_whimper, -19.0, 0),
    (foes.tire_squeal, -15.0, 0),
    (foes.car_crash, -13.0, 0),
    (foes.parcel_land, -19.0, 0),
    (foes.parcel_beep, -16.0, 0),
    (foes.feathers, -21.0, 2),
    (foes.topple, -18.0, 4),
    (foes.wave_horn, -15.0, 0),
)
LOOPS = (
    (combat.minigun_spin, -20.0),
    (combat.bomb_tick, -24.0),
    (combat.washer_loop, -20.0),
    (town.leaf_blower, -20.0),
    (town.bus_engine, -20.0),
    (foes.boombox_loop, -18.0),
    (foes.drone_loop, -20.0),
)
MUSIC = ((music.music_calm, -18.0), (music.music_fight, -16.0))


def one_shot(maker, target, variant):
    signal = master(maker(variant) if variant else maker(), target)
    name = f"{maker.__name__}_{variant}" if variant else maker.__name__
    if len(signal) > LONGEST_WAV * RATE:
        write_ogg(FOLDER / f"{name}.ogg", signal, 5)
    else:
        write_wav(FOLDER / f"{name}.wav", signal)


def loop(maker, target):
    write_wav(FOLDER / f"{maker.__name__}.wav", master(maker(), target, loop=True), loop=True)


def song(maker, target):
    write_ogg(FOLDER / f"{maker.__name__}.ogg", music.for_godot(master(maker(), target, loop=True)), 5)


def main():
    names = set(sys.argv[1:])
    jobs = [(one_shot, maker, target, n) for maker, target, last in ONE_SHOTS for n in (range(1, last + 1) if last else (0,))]
    jobs += [(loop, *entry) for entry in LOOPS] + [(song, *entry) for entry in MUSIC]
    unknown = names - {job[1].__name__ for job in jobs}
    if unknown:
        raise SystemExit(f"Unknown sounds: {', '.join(sorted(unknown))}")
    FOLDER.mkdir(parents=True, exist_ok=True)
    with ProcessPoolExecutor() as pool:
        running = [pool.submit(*job) for job in jobs if not names or job[1].__name__ in names]
        for job in running:
            job.result()


if __name__ == "__main__":
    main()
