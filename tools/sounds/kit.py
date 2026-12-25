"""Signal processing and output shared by all sounds. Everything is a mono float array at RATE,
except where a function says stereo (shape: samples, 2)."""

import struct
import subprocess
import zlib

import numpy as np

RATE = 44100
TAU = 2.0 * np.pi
CEILING_DB = -1.0
# Looping WAV files go on a little past the loop, because Godot looks ahead between samples.
LOOP_MARGIN = 64


def db(value):
    return 10.0 ** (value / 20.0)


def dice(name):
    """Random numbers that are the same in every build."""
    return np.random.default_rng(zlib.crc32(name.encode()))


def count(seconds):
    return round(seconds * RATE)


def clock(seconds):
    return np.arange(count(seconds)) / RATE


def noise(random, seconds):
    return random.standard_normal(count(seconds))


def curve(seconds, *points):
    """A line through (time, value) points."""
    times, values = zip(*points)
    return np.interp(clock(seconds), times, values)


def phase(frequency):
    """The phase in turns of a tone whose frequency (Hz per sample) changes."""
    return np.concatenate([[0.0], np.cumsum(frequency)[:-1]]) / RATE


def sweep(frequency):
    return np.sin(TAU * phase(frequency))


def fall(seconds, decay):
    """An exponential decay with an attack of one millisecond."""
    t = clock(seconds)
    return np.minimum(t / 0.001, 1.0) * np.exp(-t / decay)


def drive(signal, amount):
    """Saturation: louder and warmer without higher peaks."""
    return np.tanh(signal * amount) / np.tanh(amount)


# --- Filters: exact responses of the usual second-order filters, applied in the spectrum. ---


def _response(kind, frequency, q, size, gain=0.0):
    w0 = TAU * min(frequency, RATE * 0.49) / RATE
    alpha, c = np.sin(w0) / (2.0 * q), np.cos(w0)
    a = np.array([1.0 + alpha, -2.0 * c, 1.0 - alpha])
    if kind == "low":
        b = np.array([(1.0 - c) / 2.0, 1.0 - c, (1.0 - c) / 2.0])
    elif kind == "high":
        b = np.array([(1.0 + c) / 2.0, -1.0 - c, (1.0 + c) / 2.0])
    elif kind == "band":
        b = np.array([alpha, 0.0, -alpha])
    else:
        root = 10.0 ** (gain / 40.0)
        if kind == "peak":
            b = np.array([1.0 + alpha * root, -2.0 * c, 1.0 - alpha * root])
            a = np.array([1.0 + alpha / root, -2.0 * c, 1.0 - alpha / root])
        else:  # high shelf
            s = 2.0 * np.sqrt(root) * alpha
            b = root * np.array(
                [root + 1 + (root - 1) * c + s, -2 * (root - 1 + (root + 1) * c), root + 1 + (root - 1) * c - s]
            )
            a = np.array([root + 1 - (root - 1) * c + s, 2 * (root - 1 - (root + 1) * c), root + 1 - (root - 1) * c - s])
    z = np.exp(-1j * TAU * np.arange(size // 2 + 1) / size)
    return (b[0] + b[1] * z + b[2] * z * z) / (a[0] + a[1] * z + a[2] * z * z)


def shape(signal, *filters, loop=False):
    """Applies filters (kind, frequency, q[, gain]). Loops are filtered as if they had always run."""
    size = len(signal) if loop else 2 ** int(np.ceil(np.log2(len(signal) + RATE)))
    spectrum = np.fft.rfft(signal, size)
    for kind, frequency, q, *gain in filters:
        spectrum = spectrum * _response(kind, frequency, q, size, *gain)
    return np.fft.irfft(spectrum, size)[: len(signal)]


def low(signal, frequency, loop=False):
    return shape(signal, ("low", frequency, 0.54), ("low", frequency, 1.31), loop=loop)


def high(signal, frequency, loop=False):
    return shape(signal, ("high", frequency, 0.707), loop=loop)


def band(signal, bottom, top, loop=False):
    return high(low(signal, top, loop), bottom, loop)


def hiss(random, seconds, bottom, top, loop=False):
    """Noise between two frequencies, always equally strong, with peaks around 1."""
    signal = band(noise(random, seconds), bottom, top, loop)
    return signal * 0.33 / np.sqrt(np.mean(signal**2))


def resonate(signal, frequency, width):
    """A resonance that moves: `frequency` and `width` in Hz per sample. Peak gain is 1."""
    r = np.exp(-np.pi * np.broadcast_to(width, signal.shape) / RATE)
    turn = TAU * np.broadcast_to(frequency, signal.shape) / RATE
    a1, a2 = 2.0 * r * np.cos(turn), r * r
    x = signal * (1.0 - r) * np.sqrt(1.0 - 2.0 * r * np.cos(2.0 * turn) + r * r)
    out, y1, y2 = [], 0.0, 0.0
    for sample, one, two in zip(x.tolist(), a1.tolist(), a2.tolist()):
        y1, y2 = sample + one * y1 - two * y2, y1
        out.append(y1)
    return np.array(out)


def convolve(signal, response):
    size = 2 ** int(np.ceil(np.log2(len(signal) + len(response))))
    out = np.fft.irfft(np.fft.rfft(signal, size) * np.fft.rfft(response, size), size)
    return out[: len(signal) + len(response) - 1]


def room(random, seconds, dark=2500.0):
    """The echo of a room or a street, as an impulse response with an energy of 1."""
    t = clock(seconds)
    tail = random.standard_normal(len(t)) * np.exp(-6.9 * t / seconds)
    tail = low(tail, dark)
    return tail / np.sqrt(np.sum(tail**2))


def echo(signal, random, seconds, share, dark=2500.0):
    """Adds the echo. The result is longer than the input."""
    wet = convolve(signal, room(random, seconds, dark)) * share
    wet[: len(signal)] += signal
    return wet


def put(track, signal, at, gain=1.0):
    """Mixes a sound into a track. What does not fit is cut off."""
    start = count(at)
    end = min(len(track), start + len(signal))
    if end > start:
        track[start:end] += signal[: end - start] * gain


# --- Loudness and output ---


def _k_weighted(signal, loop=False):
    return shape(signal, ("shelf", 1681.97, 0.7072, 4.0), ("high", 38.135, 0.5003), loop=loop)


def loudness(signal, window=0.4):
    """The loudest moment in LUFS (ITU BS.1770 weighting, 400 ms). Shorter sounds count as if
    followed by silence, because that is how loud they seem."""
    channels = signal.reshape(len(signal), -1).T
    size = count(window)
    power = np.zeros(max(len(signal), size))
    for channel in channels:
        power[: len(signal)] += _k_weighted(channel) ** 2
    sums = np.concatenate([[0.0], np.cumsum(power)])
    return -0.691 + 10.0 * np.log10(np.max(sums[size:] - sums[:-size]) / size + 1e-12)


def average_loudness(signal):
    """Loudness over the whole sound, for loops."""
    channels = signal.reshape(len(signal), -1).T
    power = sum(np.mean(_k_weighted(channel, loop=True) ** 2) for channel in channels)
    return -0.691 + 10.0 * np.log10(power + 1e-12)


def true_peak(signal):
    """The highest value between the samples too (4x oversampling), in dB."""
    highest = 0.0
    for channel in signal.reshape(len(signal), -1).T:
        spectrum = np.fft.rfft(channel)
        fine = np.fft.irfft(spectrum, len(channel) * 4) * 4.0
        highest = max(highest, float(np.max(np.abs(fine))))
    return 20.0 * np.log10(highest + 1e-12)


def limit(signal, loop=False):
    """Keeps peaks below the ceiling by turning the volume down around them for a moment."""
    ceiling, reach = db(CEILING_DB - 0.3), 88
    peaks = np.max(np.abs(signal.reshape(len(signal), -1)), axis=1)
    wanted = np.minimum(1.0, ceiling / np.maximum(peaks, 1e-9))
    mode = "wrap" if loop else "edge"
    padded = np.pad(wanted, 2 * reach, mode=mode)
    lowest = np.lib.stride_tricks.sliding_window_view(padded, 2 * reach + 1).min(axis=1)
    window = np.hanning(2 * reach + 3)[1:-1]
    gain = np.convolve(lowest, window / window.sum(), mode="valid")
    return signal * (gain[:, None] if signal.ndim == 2 else gain)


def edges(signal, start, end):
    """Fades the first and last moment, so nothing clicks."""
    signal = signal.copy()
    for size, piece in ((count(start), slice(None)), (count(end), slice(None, None, -1))):
        ramp = 0.5 - 0.5 * np.cos(np.pi * np.arange(size) / size)
        view = signal[piece]
        view[:size] *= ramp[:, None] if signal.ndim == 2 else ramp
    return signal


def master(signal, target, loop=False):
    """Brings a sound to its loudness without clipping, DC offset, or clicks."""
    measure = average_loudness if loop else loudness
    if signal.ndim == 1:
        signal = high(signal, 25.0, loop)
    signal = signal - np.mean(signal, axis=0)
    if not loop:
        signal = edges(signal, 0.0006, min(0.03, len(signal) / RATE / 5.0))
    for _ in range(4):  # Limiting costs loudness, so approach the target.
        signal = signal * db(np.clip(target - measure(signal), -60.0, 60.0))
        signal = limit(signal, loop)
    return signal


def _samples(signal, random):
    """16-bit samples with dither, which hides rounding noise in quiet endings."""
    dither = random.random(signal.shape) - random.random(signal.shape)
    return np.clip(np.round(signal * 32767.0 + dither * 0.5), -32768, 32767).astype("<i2")


def write_wav(path, signal, loop=False):
    end = len(signal)
    if loop:
        signal = np.concatenate([signal, signal[:LOOP_MARGIN]])
    data = _samples(signal, dice(path.name)).tobytes()
    chunks = [(b"fmt ", struct.pack("<HHIIHH", 1, 1, RATE, RATE * 2, 2, 16)), (b"data", data)]
    if loop:
        # One forward loop. Godot reads this on import, and counts the end as the first sample after it.
        chunks.append((b"smpl", struct.pack("<15I", 0, 0, 0, 60, 0, 0, 0, 1, 0, 0, 0, 0, end, 0, 0)))
    body = b"".join(name + struct.pack("<I", len(content)) + content for name, content in chunks)
    path.write_bytes(b"RIFF" + struct.pack("<I", len(body) + 4) + b"WAVE" + body)


def write_ogg(path, signal, quality):
    channels = 1 if signal.ndim == 1 else signal.shape[1]
    command = f"ffmpeg -v error -y -f f32le -ar {RATE} -ac {channels} -i - -c:a libvorbis -q:a {quality}"
    # Without these, every build would get another random stream number.
    fixed = "-map_metadata -1 -fflags +bitexact -flags:a +bitexact -serial_offset 1"
    subprocess.run([*command.split(), *fixed.split(), str(path)], input=signal.astype("<f4").tobytes(), check=True)
