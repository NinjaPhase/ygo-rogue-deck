"""Synthesize the Fusion Summon sound to assets/sound/fusion.wav.

It follows the duel's Fusion cue (ui/src/fx.rs, 2.6 s): a rising swirl
while the materials spiral in (to ~1.4 s), a boom where they meet, then a
bright chord shimmering out as the Fusion Monster is revealed and fades.

    python tools/sounds/fusion.py [out.wav]
"""

import sys
import wave
from pathlib import Path

import numpy as np

RATE = 44100
LEN = 2.6
MEET = 1.35  # the burst, as the cue's t = 0.52


def env(t, a, b):
    """0 before a, rising to 1 at b."""
    return np.clip((t - a) / (b - a), 0.0, 1.0)


def main():
    out = Path(sys.argv[1]) if len(sys.argv) > 1 else Path(__file__).resolve().parents[2] / "assets" / "sound" / "fusion.wav"
    rng = np.random.default_rng(7)
    t = np.arange(int(RATE * LEN)) / RATE

    # The swirl: a tone rising 180 -> 900 Hz, wobbling faster as it closes
    # in, over noise swept the same way.
    pre = t < MEET
    f = 180 + 720 * env(t, 0.1, MEET) ** 2
    phase = 2 * np.pi * np.cumsum(f) / RATE
    wobble = 0.6 + 0.4 * np.sin(2 * np.pi * np.cumsum(3 + 14 * env(t, 0.1, MEET)) / RATE)
    tone = np.sin(phase) * 0.5 + np.sin(2 * phase) * 0.2
    noise = rng.standard_normal(t.size)
    # A crude band: noise run through a one-pole low-pass whose cutoff
    # rises with the tone.
    swept = np.empty_like(noise)
    acc = 0.0
    for i, x in enumerate(noise):
        k = min(1.0, f[i] * 2.5 / RATE * 2 * np.pi)
        acc += k * (x - acc)
        swept[i] = acc
    swirl = (tone * wobble + swept * 0.8) * env(t, 0.0, 0.25) * (0.25 + 0.75 * env(t, 0.2, MEET)) * pre
    # A short fade into the burst so it doesn't click.
    swirl *= 1 - env(t, MEET - 0.03, MEET)

    # The boom: a falling low sine and a noise crack, both dying away.
    d = np.clip(t - MEET, 0, None)
    hit = t >= MEET
    boom = np.sin(2 * np.pi * (90 * d - 25 * d * d)) * np.exp(-d * 5) * hit
    crack = rng.standard_normal(t.size) * np.exp(-d * 28) * hit * 0.6

    # The reveal: a major chord with a little detune, shimmering out.
    chord = np.zeros_like(t)
    for fq in (523.25, 659.25, 783.99, 1046.5):
        for det in (-1.5, 1.5):
            chord += np.sin(2 * np.pi * (fq + det) * d)
    chord *= np.exp(-d * 1.6) * (0.75 + 0.25 * np.sin(2 * np.pi * 7 * d)) * hit * env(t, MEET, MEET + 0.04) / 8

    mix = swirl * 0.55 + boom * 0.9 + crack + chord * 0.7
    # The tail fades to silence by the end.
    mix *= 1 - env(t, LEN - 0.3, LEN)
    mix /= max(1e-9, np.abs(mix).max()) / 0.85
    data = (mix * 32767).astype("<i2")
    with wave.open(str(out), "wb") as w:
        w.setnchannels(1)
        w.setsampwidth(2)
        w.setframerate(RATE)
        w.writeframes(data.tobytes())
    print(f"{out}  {out.stat().st_size // 1024} KB")


if __name__ == "__main__":
    main()
