"""The music: one tune in F at 120 beats per minute, played twice.

`music_calm` is the brass band on the town square after the second beer. `music_fight` is the same
band, the same bars, and the same chords, but the band has seen the pigeon. Both have the same
length and stay in step, so the game can fade between them at any moment.
"""

import numpy as np

from instruments import bell, brass, clarinet, cymbal, kick, reeds, shout, snare, tuba, woodblock
from kit import count, dice, drive, room, shape

BEAT = 0.5
BARS = 24
BEATS = BARS * 4
SECONDS = BEATS * BEAT
GODOT_FADE = 256

# Per chord: the two notes of the tuba, and what the accordion plays on the off-beats.
CHORDS = {
    "F": ("F2", "C2", ("A3", "C4", "F4")),
    "Bb": ("Bb2", "F2", ("Bb3", "D4", "F4")),
    "Bbm": ("Bb2", "F2", ("Bb3", "Db4", "F4")),
    "C": ("C2", "G2", ("G3", "Bb3", "E4")),
    "G": ("G2", "D2", ("B3", "D4", "F4")),
    "Gm": ("G2", "D2", ("Bb3", "D4", "G4")),
    "Dm": ("D2", "A2", ("A3", "D4", "F4")),
}
# One entry per half bar.
HARMONY = (
    "F F F F Bb Bb F F C C F F G C F F "
    "Bb Bb F F Gm Gm C C Dm Dm Bbm Bbm F F C C "
    "F F F F Bb Bb F F C C F F G C F F"
).split()

# The tune: note and length in beats, "-" is a rest.
VERSE = (
    "F4 .5 A4 .5 C5 1 A4 .5 C5 .5 F5 1 | E5 .5 F5 .5 D5 1 C5 2 | D5 .5 C#5 .5 D5 1 Bb4 1 D5 1 | "
    "C5 .5 B4 .5 C5 1 A4 2 | G4 .5 A4 .5 Bb4 1 E5 1 D5 1 | C5 .5 D5 .5 C5 1 A4 2 | "
    "B4 .5 A4 .5 G4 1 Bb4 1 E4 1 | F4 1 C5 .5 C5 .5 F4 1 - 1 | "
)
BRIDGE = (
    "D5 1 F5 1 D5 1 Bb4 1 | C5 1 F5 .5 C5 .5 A4 2 | Bb4 .5 C5 .5 D5 1 G5 2 | E5 .5 F5 .5 G5 1 C5 2 | "
    "F5 1 E5 .5 D5 .5 A4 2 | Db5 1 C5 .5 Bb4 .5 F4 2 | A4 .5 C5 .5 F5 1 A5 1 F5 1 | "
    "G5 .5 E5 .5 C5 1 D5 .5 E5 .5 C5 1 | "
)
# A second voice below the tune for the last verse.
SECOND = (
    "C4 .5 F4 .5 A4 1 F4 .5 A4 .5 C5 1 | C5 .5 D5 .5 Bb4 1 A4 2 | Bb4 .5 A4 .5 Bb4 1 F4 1 Bb4 1 | "
    "A4 .5 G#4 .5 A4 1 F4 2 | E4 .5 F4 .5 G4 1 Bb4 1 Bb4 1 | A4 .5 Bb4 .5 A4 1 F4 2 | "
    "G4 .5 F4 .5 D4 1 G4 1 C4 1 | A3 1 A4 .5 A4 .5 A3 1 - 1 | "
)


def tune(text, first_beat):
    """Yields (beat, note, length). Every bar must be full, or the build stops."""
    beat = first_beat
    for number, bar in enumerate(text.strip(" |").split("|"), 1):
        words = bar.split()
        start = beat
        for note, length in zip(words[::2], words[1::2]):
            if note != "-":
                yield beat, note, float(length)
            beat += float(length)
        if beat - start != 4.0:
            raise ValueError(f"bar {number} has {beat - start} beats: {bar}")


def octave(note, steps):
    return note[:-1] + str(int(note[-1]) + steps)


class Band:
    """A stereo recording that ends where it begins: what rings on wraps around to the start."""

    def __init__(self, name):
        self.size = count(SECONDS)
        self.dry = np.zeros((self.size, 2))
        self.wet = np.zeros((self.size, 2))
        self.random = dice(name)
        self.name = name
        self.known = {}

    def play(self, beat, signal, gain, side=0.0, far=0.2, loose=0.006):
        """`side` goes from -1 (left) to 1 (right), `far` is the share of the room."""
        late = self.random.uniform(0.0, loose)
        places = (count(beat * BEAT + late) + np.arange(len(signal))) % self.size
        angle = (side + 1.0) * np.pi / 4.0
        for channel, share in enumerate((np.cos(angle), np.sin(angle))):
            self.dry[places, channel] += signal * gain * share
            self.wet[places, channel] += signal * gain * far * (0.5 + 0.5 * share)

    def note(self, player, *how):
        """Notes repeat all the time, so keep them."""
        key = (player.__name__, how)
        if key not in self.known:
            self.known[key] = player(*how)
        return self.known[key]

    def finish(self, seconds, dark, *tone):
        out = self.dry.copy()
        for channel in range(2):
            response = np.zeros(self.size)
            echoes = room(dice(f"{self.name} room {channel}"), seconds, dark)
            response[: len(echoes)] = echoes
            wet = np.fft.irfft(np.fft.rfft(self.wet[:, channel]) * np.fft.rfft(response), self.size)
            out[:, channel] = shape(out[:, channel] + wet, ("high", 38.0, 0.707), *tone, loop=True)
        return out


def music_calm():
    town = Band("music_calm")
    for half, chord in enumerate(HARMONY):
        beat = half * 2
        root, fifth, voices = CHORDS[chord]
        town.play(beat, town.note(tuba, root if half % 2 == 0 else fifth, 0.36), 0.62, -0.15)
        for note in voices:
            town.play(beat + 1, town.note(reeds, note, 0.17, 0.0045), 0.24, 0.45)
        town.play(beat + 1, 0.5 * snare(town.random, 0.12, 0.025), 0.12, 0.1)
        if half % 8 == 7:
            town.play(beat + 1.5, woodblock(820.0), 0.16, -0.5)
    # The clarinet sings, and slides into the long notes when it gets sentimental.
    for beat, note, length in (*tune(VERSE, 0), *tune(BRIDGE, 32), *tune(VERSE, 64)):
        slide = 0.8 if length >= 2 or note == "Db5" else 0.0
        town.play(beat, town.note(clarinet, note, length * BEAT * 0.88, slide), 0.5, -0.25, 0.3)
    for beat, note, length in tune(SECOND, 64):
        town.play(beat, town.note(reeds, note, length * BEAT * 0.9, 0.006), 0.4, 0.35, 0.3)
    # In the bridge, the accordion holds the chords and the glockenspiel adds sugar.
    for half in range(16, 32, 2):
        for note in CHORDS[HARMONY[half]][2]:
            town.play(half * 2, town.note(reeds, note, 1.85, 0.006), 0.12, 0.5, 0.35)
    for beat, note, length in tune(BRIDGE, 32):
        if beat % 2 == 0 and length >= 0.5:
            town.play(beat, town.note(bell, octave(note, 1), 1.2, 0.3), 0.11, 0.6, 0.4)
    # A cuckoo clock at the end of the first verse and of the last one.
    for bar in (7, 23):
        for beat, note in ((3.0, "C6"), (3.5, "A5")):
            call = town.note(clarinet, note, 0.17)
            town.play(bar * 4 + beat, call, 0.2, -0.7, 0.5)
    return town.finish(1.1, 2600.0, ("peak", 300.0, 0.8, -1.5), ("shelf", 6000.0, 0.7, 2.0))


def _drums(town, bar):
    random = town.random
    for step in range(4):
        beat = bar * 4 + step
        town.play(beat, town.note(kick), 0.8, 0.0, 0.05, 0.002)
        town.play(beat + 0.5, snare(random), 0.34 if step % 2 else 0.27, 0.1, 0.15, 0.003)
        if step % 2 == 1:
            town.play(beat + 0.75, snare(random, 0.12, 0.03), 0.13, 0.1, 0.1, 0.003)
        town.play(beat + 0.5, cymbal(random, 0.09, 0.022), 0.13, -0.4, 0.1, 0.003)
    if bar % 8 == 0:
        town.play(bar * 4, cymbal(random, 1.6, 0.4), 0.26, -0.3, 0.2)
    if bar % 4 == 3:
        # A snare roll that sounds a little like the minigun.
        for step in range(8):
            town.play(bar * 4 + 3 + step / 8.0, snare(random, 0.1, 0.028), 0.12 + 0.025 * step, 0.1, 0.1, 0.002)


def music_fight():
    town = Band("music_fight")
    for bar in range(BARS):
        _drums(town, bar)
    for half, chord in enumerate(HARMONY):
        root, fifth, voices = CHORDS[chord]
        for step in range(2):
            beat = half * 2 + step
            town.play(beat, town.note(tuba, root if step == 0 else fifth, 0.2, 1.0), 0.66, -0.1, 0.12, 0.004)
            # The accordion is out of breath and out of tune.
            for note in voices:
                town.play(beat + 0.5, town.note(reeds, note, 0.11, 0.0085), 0.27, 0.45, 0.15, 0.004)
        following = HARMONY[(half + 1) % len(HARMONY)]
        if following != chord and half % 2 == 1:
            # The tuba stumbles down the stairs into the next chord.
            target = CHORDS[following][0]
            for step, note in enumerate((_neighbour(_neighbour(target)), _neighbour(target))):
                town.play(half * 2 + 1.5 + step * 0.25, town.note(tuba, note, 0.09, 1.0), 0.4, -0.1, 0.12)
    melody = [*tune(VERSE, 0), *tune(BRIDGE, 32), *tune(VERSE, 64)]
    for beat, note, length in melody:
        town.play(beat, town.note(brass, note, length * BEAT * 0.72, 0.62), 0.5, -0.2, 0.25, 0.004)
        # The clarinet has lost its nerves: an octave higher, trembling on every long note.
        high_note = octave(note, 1)
        if length >= 2:
            for step in range(int(length * 4)):
                pair = (high_note, _neighbour(high_note))[step % 2]
                town.play(beat + step / 4.0, town.note(clarinet, pair, 0.115, 0.0, 1.0), 0.17, 0.3, 0.3, 0.003)
        else:
            town.play(beat, town.note(clarinet, high_note, length * BEAT * 0.7, 0.6, 1.0), 0.19, 0.3, 0.3)
    for beat, note, length in tune(SECOND, 64):
        town.play(beat, town.note(brass, note, length * BEAT * 0.72, 0.5), 0.36, 0.35, 0.25)
    # Low brass growls under the bridge.
    for half in range(16, 32):
        for step in (0.0, 0.75, 1.5):
            note = octave(CHORDS[HARMONY[half]][0], 1)
            town.play(half * 2 + step, town.note(brass, note, 0.16, 0.9), 0.3, 0.5, 0.2)
    for bar in (3, 7, 15, 23):
        town.play(bar * 4 + 3, shout(town.random), 0.55, 0.0, 0.4)
    # An alarm bell that nobody turns off.
    for beat in range(28, 32):
        for step in range(4):
            town.play(beat + step / 4.0, town.note(bell, "C7", 0.3, 0.05), 0.045, -0.6, 0.4)
    out = town.finish(0.7, 2800.0, ("peak", 280.0, 0.8, -2.0), ("shelf", 6000.0, 0.7, 1.5))
    return drive(out / np.max(np.abs(out)) * 1.5, 1.2)


def _neighbour(note):
    """The half step above, for trills that hurt a little."""
    order = ("C", "Db", "D", "Eb", "E", "F", "Gb", "G", "Ab", "A", "Bb", "B")
    name = {"C#": "Db", "F#": "Gb", "G#": "Ab"}.get(note[:-1], note[:-1])
    index = order.index(name) + 1
    return order[index % 12] + str(int(note[-1]) + index // 12)


def for_godot(loop):
    """Ogg Vorbis cannot cut exactly at the end, so the file goes on a little past the loop. The game
    jumps back after BEATS beats. Godot then fades the rest out on top of the start, within
    GODOT_FADE samples, so the start has to fade in by the same amount."""
    out = np.concatenate([loop, loop[: count(0.5)]])
    out[:GODOT_FADE] *= np.arange(GODOT_FADE)[:, None] / GODOT_FADE
    return out


def as_played(recording):
    """What Godot plays when the loop repeats: the reverse of `for_godot`."""
    size = count(SECONDS)
    out = recording[:size].copy()
    out[:GODOT_FADE] += recording[size : size + GODOT_FADE] * (1.0 - np.arange(GODOT_FADE)[:, None] / GODOT_FADE)
    return out
