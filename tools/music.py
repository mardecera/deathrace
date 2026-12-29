"""Deathrace: original four-channel miniature soundtrack and arcade SFX."""
import math
import random
import wave
from array import array
from pathlib import Path
import sys

ROOT = Path(__file__).resolve().parents[1] / "assets" / "audio"
ROOT.mkdir(parents=True, exist_ok=True)
RATE = 22050
TAU = math.tau


def write(name, samples):
    pcm = array("h", (round(31000 * math.tanh(v)) for v in samples))
    if sys.byteorder != "little":
        pcm.byteswap()
    with wave.open(str(ROOT / (name + ".wav")), "wb") as out:
        out.setparams((1, 2, RATE, 0, "NONE", "PCM"))
        out.writeframes(pcm.tobytes())


def hz(note):
    return 440 * 2 ** ((note - 69) / 12)


def pulse(p, width=.4):
    return (p % 1 < width) - width


def track(name, tempo, roots, riff):
    rng = random.Random(34)
    step = round(RATE * 15 / tempo)
    for bar, root in enumerate(roots):
        for beat in range(16):
            bass = hz(root + (12 if beat in (3, 10, 15) else 0))
            melody = riff[(beat + (bar % 2) * 8) % len(riff)]
            lead = hz(root + 24 + melody)
            for i in range(step):
                t, u = i / RATE, i / step
                edge = min(1, i / 45, (step - i) / 70)
                v = .55 * pulse(bass * t) * (1 - .75 * u)
                v += .15 * math.sin(TAU * bass * t)
                if melody >= 0:
                    v += .33 * pulse(lead * t, .27) * (1 - u) ** 1.5
                    v += .09 * math.sin(TAU * lead * t * 1.005)
                if beat % 4 == 0:
                    v += .6 * math.sin(TAU * (90 - 170 * t) * t) * math.exp(-24*t)
                noise = rng.uniform(-1, 1)
                if beat in (4, 12):
                    v += noise * .38 * (1 - u) ** 3
                if beat % 2 or tempo > 130:
                    v += noise * .2 * (1 - u) ** 12
                yield edge * v


def effect(name, duration, voice):
    count = int(RATE * duration)
    rng = random.Random(77)
    write(name, (voice(i / RATE, i / count, rng.uniform(-1, 1))
                 * min(1, i / 30, (count - i) / 170) for i in range(count)))


def chime(notes):
    return lambda t, u, n: pulse(hz(notes[int(u * len(notes))]) * t) * .75


write("menu", track("menu", 112, [38, 34, 41, 36] * 2,
                    [7, -1, 12, -1, 14, 12, 7, -1, 12, -1, 7, 5, 7, -1, 14, -1]))
write("race", track("race", 152, [40, 40, 36, 38, 40, 43, 38, 35],
                    [0, 7, 12, -1, 7, 14, 12, 7, -1, 7, 12, 19, 14, 12, 7, -1]))
write("engine", (.4 * math.sin(TAU * 60 * i / RATE) + .22 * pulse(120 * i / RATE)
                 + .12 * pulse(180 * i / RATE, .2) for i in range(RATE)))
effect("brake", .31, lambda t, u, n: (.35*n + .4*pulse((935-310*u)*t))*(1-u))
effect("crash", .49, lambda t, u, n: (1.3*n + math.sin(TAU*(120-59*u)*t))*(1-u)**2)
effect("fuel", .26, chime([69, 76, 81]))
effect("finish", .85, chime([62, 66, 69, 74, 78, 81, 81, 81]))
effect("select", .075, chime([74, 81]))
