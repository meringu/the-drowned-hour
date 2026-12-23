"""The game's sound: python3 tools/sound/rain.py -> assets/sound/rain.wav (16 bit, one channel, 22 kHz).

Rain on a roof, a clock ticking under it, and a slow tune on something like a music box. It is one loop of 32 seconds, and
everything that rings past its end is carried round to its start, so the join can't be heard."""
import array, math, os, random, wave

RATE, SECONDS = 22050, 32
N = RATE * SECONDS
OUT = os.path.join(os.path.dirname(__file__), "..", "..", "assets", "sound", "rain.wav")
# (second, note in half steps from A3, loudness): A minor, with a lot of room in it
TUNE = [(0, 0, .8), (2, 7, .6), (4, 12, .7), (6, 10, .5), (8, 3, .7), (10, 7, .5), (12, 8, .6), (16, -2, .8), (18, 5, .6), (20, 10, .7),
        (22, 8, .5), (24, -5, .8), (26, 2, .6), (28, 7, .7), (30, 11, .5)]


def main():
    rng = random.Random(11)
    mix = [0.0] * N
    # rain: noise with its top and bottom taken off, run once round first so the filters meet themselves at the join
    noise = [rng.uniform(-1, 1) for _ in range(N)]
    low = slow = 0.0
    for lap in (0, 1):
        for i in range(N):
            low += 0.35 * (noise[i] - low)
            slow += 0.02 * (low - slow)
            if lap:
                swell = 1 + 0.18 * math.sin(2 * math.pi * 3 * i / N)
                mix[i] = 0.075 * (low - slow) * swell
    for _ in range(SECONDS * 26):  # single drops
        at, pitch, loud = rng.randrange(N), rng.uniform(900, 2600), rng.uniform(.004, .02)
        for k in range(260):
            mix[(at + k) % N] += loud * math.exp(-k / 60) * math.sin(2 * math.pi * pitch * k / RATE)
    for s in range(SECONDS):  # the clock
        for k in range(500):
            mix[(s * RATE + k) % N] += .035 * math.exp(-k / 70) * math.sin(2 * math.pi * (1900 if s % 2 else 1500) * k / RATE)
    for at, note, loud in TUNE:
        f = 220 * 2 ** (note / 12)
        for k in range(RATE * 5):
            t = k / RATE
            v = math.exp(-t * 1.1) * math.sin(2 * math.pi * f * t) + .35 * math.exp(-t * 2.4) * math.sin(2 * math.pi * 3.01 * f * t)
            mix[(at * RATE + k) % N] += .11 * loud * min(1, k / 60) * v
    most = max(map(abs, mix))
    pcm = array.array("h", (int(v / most * 15000) for v in mix))
    os.makedirs(os.path.dirname(OUT), exist_ok=True)
    with wave.open(OUT, "wb") as w:
        w.setnchannels(1), w.setsampwidth(2), w.setframerate(RATE)
        w.writeframes(pcm.tobytes())


if __name__ == "__main__":
    main()
