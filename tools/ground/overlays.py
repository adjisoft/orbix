#!/usr/bin/env python3
"""Tiling liquid surfaces and drifting overlays, 512 px with alpha. overlays.py [name ...]"""
from groundlib import *

N = 1024


def out(name, rgb, a, k=2):
    put(name, shrink(np.broadcast_to(rgb, (3, N, N)).astype(F), k), shrink(a.astype(F), k))


def sea(seed, k0, amp):
    """Small wind waves with pointed crests: many trains around one direction."""
    h = 0; r = np.random.default_rng(seed)
    for i in range(7):
        k = k0 * 1.55 ** i
        if k > 170:
            break
        ph, am = waves(N, seed * 20 + i, 38 + r.normal(0, 38), k, 0.34, 1, 0.9)
        h = h + amp / k ** 1.05 * np.minimum(am, 1.6) * (0.5 + 0.5 * np.cos(ph)) ** 1.4
    return h


def mirror(h, px):
    """Dusk sky seen in the water, straight from above: bright towards the sunset, dark elsewhere."""
    gx, gy = slope(h, px)
    t = -(gx * SUN[0] + gy * SUN[1])              # slopes that look towards the sun
    inv = 1 / np.sqrt(1 + gx * gx + gy * gy)
    refl = 0.10 + 0.30 * sat(t, -0.05, 0.5) ** 1.4 + 0.35 * (1 - inv)
    return refl, sat(t, 0.40, 0.72) ** 3


def water():
    h = sea(5, 11, 0.26) + 0.0012 * noise(N, 401, 40, 200, 0.9)
    refl, glint = mirror(h, 20 / N)
    v = refl * (1 + 0.22 * np.tanh(noise(N, 402, 3, 12, 1.0))) + 0.55 * glint
    a = np.clip(0.86 + 0.25 * v, 0, 0.98)
    out("water", srgb(v * 0.55)[None], a)


def shore():
    h = sea(6, 13, 0.16) + 0.0010 * noise(N, 411, 40, 220, 0.9)
    refl, glint = mirror(h, 20 / N)
    # foam: stretched films full of holes
    u, v = 0.012 * noise(N, 412, 3, 9, 1.6), 0.012 * noise(N, 413, 3, 9, 1.6)
    e, *_ = cells(N, 26, 414, 0.95, u, v); e2, *_ = cells(N, 74, 415, 0.95, u, v)
    film_ = np.exp(-(e / 0.0030) ** 1.2) * 0.8 + 0.45 * np.exp(-(e2 / 0.0016) ** 1.2)
    foam = np.clip(film_ * sat(noise(N, 416, 3, 40, 1.1), 0.1, 1.7) * (0.75 + 0.25 * np.tanh(noise(N, 417, 60, 300, 0.4))), 0, 1)
    val = refl * 0.75 + 0.45 * glint
    a = np.clip(0.42 + 0.5 * val + 0.55 * foam, 0, 0.92)
    out("shore", srgb(mix(val * 0.6, 0.50, np.clip(foam * 1.4, 0, 1)))[None], a)


def fog():
    u, v = 0.035 * noise(N, 421, 2, 9, 1.3), 0.035 * noise(N, 422, 2, 9, 1.3)
    f = warp(noise(N, 423, 2, 60, 2.1, (20, 1.6)), u, v) + 0.45 * warp(noise(N, 424, 5, 90, 2.0, (20, 2)), v, u)
    a = 0.58 * smooth(-1.6, 3.4, f) ** 1.7
    c = 0.90 + 0.06 * np.tanh(f)
    out("fog", np.stack([c * 0.97, c * 0.985, c]), a)


def cloud():
    f = warp(noise(N, 431, 1, 14, 2.0), 0.03 * noise(N, 432, 2, 8, 1.3), 0.03 * noise(N, 433, 2, 8, 1.3))
    out("cloud", np.zeros((3, 1, 1), F), blur(0.55 * smooth(-0.2, 1.7, f), 6))


def flakes():
    r = np.random.default_rng(441); ink = Ink(N)
    gust = shrink(sat(noise(N, 442, 3, 30, 1.1, (32, 3)), -1.0, 1.8), 8)
    xs, ys = scatter(r, 1.0, 5200, np.clip(gust, 0.02, 1) ** 1.5)
    for x, y in zip(xs, ys):
        q = r.random() ** 3; L = 0.004 + 0.045 * r.random() ** 2; a = math.radians(32 + r.normal(0, 4)); b = r.normal(0, 0.10)
        p = [(x, y)]
        for _ in range(5):
            x += math.cos(a) * L / 5; y += math.sin(a) * L / 5; a += b / 5; p.append((x, y))
        o = 0.10 + 0.5 * r.random() * (0.4 + q)
        ink.line(p, 0.0011 + 0.0016 * q, (0, 0, 0, o * 0.55)); ink.line(p[1:4], 0.0011 + 0.0012 * q, (0, 0, 0, o * 0.6))
    veil = sat(noise(N, 443, 3, 90, 1.2, (32, 7)), 0.3, 3.2) * 0.30
    a = np.clip(blur(ink.get(), 0.9) + veil, 0, 0.9)
    out("flakes", np.array([0.95, 0.94, 0.92], F)[:, None, None], a)


TABLE = {"water": water, "shore": shore, "fog": fog, "cloud": cloud, "flakes": flakes}
if __name__ == "__main__":
    run(TABLE)
