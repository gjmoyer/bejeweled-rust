#!/usr/bin/env python3
"""Builds the synthetic reverb impulse and the low cinematic impact used under
the announcer. Run once during voice generation; not needed at game runtime."""

import os
import sys
import wave

import numpy as np

SR = 44_100


def write_wav(path: str, audio: np.ndarray) -> None:
    audio = np.asarray(audio, dtype=np.float32)
    if audio.ndim == 1:
        audio = np.stack([audio, audio], axis=1)
    audio = np.clip(audio, -1.0, 1.0)
    data = (audio * 32767.0).astype("<i2")
    with wave.open(path, "wb") as f:
        f.setnchannels(2)
        f.setsampwidth(2)
        f.setframerate(SR)
        f.writeframes(data.tobytes())


def one_pole_lowpass(x: np.ndarray, alpha: float) -> np.ndarray:
    y = np.empty_like(x)
    acc = 0.0
    for i in range(len(x)):
        acc += alpha * (x[i] - acc)
        y[i] = acc
    return y


def make_ir(path: str) -> None:
    dur = 2.5
    n = int(SR * dur)
    t = np.arange(n, dtype=np.float32) / SR
    rng = np.random.default_rng(0xB1A5)
    ir = np.zeros((n, 2), dtype=np.float32)

    # Small pre-delay and a handful of early reflections.
    pre = int(0.016 * SR)
    taps = [
        (0.020, 0.55, -0.35),
        (0.031, 0.40, 0.42),
        (0.045, 0.33, -0.18),
        (0.062, 0.26, 0.55),
        (0.083, 0.20, -0.60),
        (0.112, 0.16, 0.25),
        (0.149, 0.12, -0.30),
        (0.191, 0.10, 0.45),
    ]
    for delay, gain, pan in taps:
        start = pre + int(delay * SR)
        length = int(0.028 * SR)
        if start + length >= n:
            continue
        tt = np.arange(length) / SR
        burst = rng.normal(size=(length, 2)).astype(np.float32)
        burst *= np.exp(-tt * 55.0)[:, None]
        burst = np.stack(
            [
                one_pole_lowpass(burst[:, 0], 0.28),
                one_pole_lowpass(burst[:, 1], 0.28),
            ],
            axis=1,
        )
        gl = np.sqrt((1.0 - pan) * 0.5)
        gr = np.sqrt((1.0 + pan) * 0.5)
        ir[start : start + length, 0] += burst[:, 0] * gain * gl
        ir[start : start + length, 1] += burst[:, 1] * gain * gr

    # Diffuse, dark stereo tail.
    tail = rng.normal(size=(n, 2)).astype(np.float32)
    tail = np.stack(
        [
            one_pole_lowpass(tail[:, 0], 0.22),
            one_pole_lowpass(tail[:, 1], 0.22),
        ],
        axis=1,
    )
    tail *= np.exp(-t * 2.6)[:, None]
    ir += tail * 0.105

    # Give the tail a little low-mid body without making it muddy.
    swell = np.sin(2 * np.pi * 72.0 * t) * np.exp(-t * 3.2) * 0.002
    ir += swell[:, None]

    fade = np.clip((dur - t) / 0.9, 0.0, 1.0)
    ir *= fade[:, None]
    ir /= np.max(np.abs(ir)) + 1e-9
    ir *= 0.8
    write_wav(path, ir)


def make_impact(path: str) -> None:
    dur = 1.9
    n = int(SR * dur)
    t = np.arange(n, dtype=np.float32) / SR
    rng = np.random.default_rng(0x51A7)

    # Pitch-swept sub hit.
    f0, f1, sweep = 105.0, 34.0, 0.55
    tt = np.minimum(t, sweep)
    phase = 2 * np.pi * (f0 * tt - 0.5 * (f0 - f1) / sweep * tt * tt)
    after = t > sweep
    phase += after * 2 * np.pi * f1 * (t - sweep)
    boom = np.sin(phase) * np.exp(-t * 5.4)
    boom += np.sin(phase * 2.01) * np.exp(-t * 7.0) * 0.22

    # Dark low "braam" layer.
    braam = np.zeros_like(t)
    for f, a in [(48.0, 0.45), (72.0, 0.22), (96.0, 0.16), (144.0, 0.08)]:
        braam += np.sin(2 * np.pi * f * t + 0.4) * a
    braam = one_pole_lowpass(braam, 0.045)
    braam *= (1.0 - np.exp(-t * 45.0)) * np.exp(-t * 2.1) * 0.28

    # Metallic transient / snap.
    metal = np.zeros_like(t)
    for f, a in [(176.0, 0.20), (263.0, 0.14), (419.0, 0.08), (633.0, 0.05)]:
        metal += np.sin(2 * np.pi * f * t + 1.7) * a
    metal *= np.exp(-t * 18.0)

    noise = rng.normal(size=(n, 2)).astype(np.float32)
    noise = np.stack(
        [
            one_pole_lowpass(noise[:, 0], 0.35),
            one_pole_lowpass(noise[:, 1], 0.35),
        ],
        axis=1,
    )
    noise *= np.exp(-t * 28.0)[:, None] * 0.35

    mono = boom * 0.85 + braam + metal * 0.55
    mono = np.tanh(mono * 1.35) * 0.9
    out = np.stack([mono, mono], axis=1) * 0.8 + noise
    out /= np.max(np.abs(out)) + 1e-9
    out *= 0.92
    fade = np.clip((dur - t) / 0.7, 0.0, 1.0)
    out *= fade[:, None]
    write_wav(path, out)


def main() -> None:
    if len(sys.argv) != 2:
        raise SystemExit("usage: voice_design.py OUTPUT_DIR")
    out_dir = sys.argv[1]
    os.makedirs(out_dir, exist_ok=True)
    make_ir(os.path.join(out_dir, "announcer_ir.wav"))
    make_impact(os.path.join(out_dir, "announcer_impact.wav"))


if __name__ == "__main__":
    main()
