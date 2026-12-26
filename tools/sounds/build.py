"""Builds the sounds: uv run --with numpy python -B tools/sounds/build.py [name …]

Without names it builds everything. The results go to godot/assets/sounds/ and are committed. All
of it is calculated here, nothing is recorded or downloaded, and every build gives the same files.
Needs ffmpeg for Ogg Vorbis. `measure.py` checks the results.
"""

import sys
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path

import arsenal
import combat
import foes
import jingles
import music
import people
import rewards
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
    (rewards.point, -24.0, 0),
    (rewards.magnet, -17.0, 0),
    (rewards.level_up, -14.0, 0),
    (rewards.card_pick, -14.0, 0),
    (rewards.evolve, -12.0, 0),
    (rewards.combo, -18.0, 0),
    (arsenal.stick_swing, -17.0, 3),
    (arsenal.stick_hit, -15.0, 3),
    (arsenal.teeth_shot, -16.0, 3),
    (arsenal.teeth_bite, -19.0, 3),
    (arsenal.soup_shot, -15.0, 2),
    (arsenal.soup_splat, -16.0, 2),
    (arsenal.slipper_throw, -17.0, 2),
    (arsenal.slipper_slap, -17.0, 2),
    (arsenal.slipper_catch, -20.0, 0),
    (arsenal.tablet_drop, -19.0, 2),
    (arsenal.needle_shot, -15.0, 3),
    (arsenal.needle_pin, -17.0, 0),
    (arsenal.budgie_shot, -17.0, 3),
    (arsenal.remote_zap, -16.0, 3),
    (arsenal.feedback_shot, -14.0, 2),
    (arsenal.stairlift_shot, -12.0, 2),
    (arsenal.gadget_throw, -18.0, 0),
    (arsenal.gadget_ready, -22.0, 0),
    (arsenal.chairs_unfold, -16.0, 0),
    (arsenal.cork_pop, -17.0, 0),
    (arsenal.pill_alarm, -18.0, 0),
    (arsenal.cuckoo, -16.0, 0),
    (arsenal.siren, -14.0, 0),
    (arsenal.bingo, -15.0, 0),
    (arsenal.refusal, -15.0, 0),
    (arsenal.bat_back, -15.0, 0),
    (jingles.ui_back, -22.0, 0),
    (jingles.ui_refuse, -20.0, 0),
)
LOOPS = (
    (combat.minigun_spin, -20.0),
    (combat.bomb_tick, -24.0),
    (combat.washer_loop, -20.0),
    (town.leaf_blower, -20.0),
    (town.bus_engine, -20.0),
    (foes.boombox_loop, -18.0),
    (foes.drone_loop, -20.0),
    (arsenal.flame_loop, -19.0),
    (arsenal.charge_loop, -22.0),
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
