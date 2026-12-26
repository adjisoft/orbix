#!/usr/bin/env python3
"""Floors and walls, 512 px for 8 x 8 m, without seams. floors.py [name ...]"""
from deckkit import *


def blank(seed, col, z=0.02):
    m = Model(512, 2, seed); m.H += F(z); m.M[:] = 1; m.A = (C(col) * np.ones_like(m.A)).astype(F); m.T[:] = 0.5
    return m


def plates(m, rows, tones, seam=0.010, bolts=True, z=0.02):
    """Rows of plates of different length; plates never cross the edge of the tile in height, and wrap in width."""
    r = m.r; y = -1.0; h = 2.0 / rows
    for i in range(rows):
        cuts = np.sort(r.choice(np.arange(8), r.integers(2, 5), replace=False)) * 0.25 - 1
        for j, x in enumerate(cuts):
            x1 = cuts[(j + 1) % len(cuts)] + (2 if j == len(cuts) - 1 else 0); c = C(tones[r.integers(0, len(tones))]) * r.uniform(0.86, 1.12); g = r.uniform(0.15, 0.4)
            for o in (0, -2):
                cx, hw = (x + x1) / 2 + o, (x1 - x) / 2
                if cx + hw < -1 or cx - hw > 1: continue
                m.box(cx, y + h / 2, hw - seam / 2, h / 2 - seam / 2, z + 0.012, c.astype(F), r=0.012, bev=0.007, gloss=g, dirt=0.6)
                if bolts:
                    for sx in (-1, 1):
                        for sy in (-1, 1): m.disc(cx + sx * (hw - 0.035), y + h / 2 + sy * (h / 2 - 0.035), 0.008, z + 0.016, "#777b7d", bev=0.004, dirt=0.7)
        y += h


def wear(m, dirt="#3b3833", k=0.5, scratch=0.25):
    a = sat(m.nz(21, 2, 40, 1.2), 0.2, 1.8); b = ridged(m.n, m.seed + 5, 9, 3, 0.5, 3.0, (18, 9)); s = sat(b, 0.55, 0.95)
    m.A = mix(m.A, C(dirt), k * a * (0.4 + 0.6 * sat((blur(m.H, 6) - m.H) / (6 * m.px), 0, 0.4))); m.A = m.A * (1 + scratch * s) * (1 + 0.04 * m.fine); m.G = np.clip(m.G * (1 - 0.6 * a) + 0.12 * s, 0, 1)


def floor_human():
    m = blank(41, DARK); plates(m, 4, ("#8b9194", "#7d8487", "#979c9d", "#727a7e")); wear(m)
    tile(m, "floor_human", 0.17)


def floor_augmented():
    m = blank(42, "#2c2119"); n = m.n
    b, d, v, _, _ = cells(n, 6, 3, 0.55, 0.012 * m.nz(1, 1, 5), 0.012 * m.nz(2, 1, 5)); on = smooth(0.006, 0.016, b)
    m.H += (0.018 * on + 0.010 * np.sqrt(np.clip(b / 0.08, 0, 1)) * on).astype(F); m.A = mix(m.A, mix(C("#6d5038"), C("#a08a68"), v), on); m.G = (0.35 * on).astype(F)
    wear(m, "#2b2018", 0.45, 0.12)
    vein = np.exp(-(b / 0.0035) ** 2) * sat(m.nz(9, 1, 6, 1), 0.2, 1.2)
    tile(m, "floor_augmented", 0.14, C("#ff9c40") * (0.55 * vein + 0.10 * blur(vein.astype(F), 9)).astype(F))


def floor_synthetic():
    m = blank(43, "#07080a"); r = m.r; glow = np.zeros_like(m.E)
    for i in range(8):
        for j in range(8):
            x, y = -0.875 + i * 0.25, -0.875 + j * 0.25; q = r.random()
            m.box(x, y, 0.121, 0.121, 0.030 + 0.004 * (q > 0.7), C("#3b3e47") * F(r.uniform(0.7, 1.15)), r=0.002, bev=0.004, gloss=0.55, dirt=0.2)
            if q > 0.86: m.box(x, y, 0.07, 0.07, 0.026, "#1b1d24", r=0.002, bev=0.004, gloss=0.8, under=False); m.disc(x, y, 0.045, 0.036, "#30333c", bev=0.01, gloss=0.6)
    X = np.abs(((m.X + 1) / 0.5) % 1 - 0.0); on = np.exp(-((np.minimum(X, 1 - X)) * 0.5 / 0.004) ** 2) * (np.abs(m.Y - 0.5) < 0.25) + np.exp(-((m.Y - 0.25) / 0.004) ** 2) + np.exp(-((m.Y - 0.75) / 0.004) ** 2)
    glow += C("#8a5cff") * (0.42 * np.clip(on, 0, 1) + 0.10 * blur(np.clip(on, 0, 1).astype(F), 10)).astype(F)
    wear(m, "#101116", 0.2, 0.10); tile(m, "floor_synthetic", 0.085, glow)


def floor_hangar():
    m = blank(44, "#4a4e50"); plates(m, 2, ("#5b6063", "#666b6d", "#54595c"), 0.014, True)
    for i in range(16):                           # tread bars in two plates, a drain between them
        for j in range(5): m.box(-0.94 + i * 0.125, -0.86 + j * 0.18, 0.036, 0.007, 0.040, "#7c8082", a=0.7854 * (1 if (i + j) % 2 else -1), bev=0.004, dirt=0.5)
    m.box(0, 0.5, 1.2, 0.055, 0.045, "#3f4345", bev=0.006)
    for i in range(40): m.box(-0.975 + i * 0.05, 0.5, 0.012, 0.042, 0.046, "#0d0f10", bev=0.0, under=False)
    oil = sat(m.nz(31, 1.5, 14, 1.2), 1.0, 1.7); wear(m, "#26241f", 0.75, 0.35); m.A = m.A * (1 - 0.6 * oil); m.G = np.clip(m.G + 0.5 * oil, 0, 1)
    tile(m, "floor_hangar", 0.13)


def floor_lounge():
    m = blank(45, "#1f140d"); r = m.r; w = 0.125
    for i in range(16):
        x = -1 + (i + 0.5) * w; y = -1 - r.random()
        while y < 1.0:
            L = 0.7
            for o in (0, 2):
                m.box(x, y + L / 2 + o, w / 2 - 0.003, L / 2 - 0.003, 0.030, C("#7d5636") * F(r.uniform(0.72, 1.12)), r=0.003, bev=0.004, gloss=0.35, dirt=0.3)
            y += L
            if y > 1 - 1e-6: break
    grain = noise(m.n, 77, 20, 200, 0.7, (90, 14)); m.A = m.A * (1 + 0.14 * grain).astype(F); wear(m, "#2a1c12", 0.35, 0.08)
    tile(m, "floor_lounge", 0.13, even=0.8)


def wall():
    m = blank(46, "#2a2e31")
    for i in range(8):
        for j in range(8):
            x, y = -0.875 + i * 0.25, -0.875 + j * 0.25
            m.box(x, y, 0.118, 0.118, 0.035, C("#565c60") * F(m.r.uniform(0.85, 1.12)), r=0.01, bev=0.012, gloss=0.3, dirt=0.5)
            if (i * 3 + j) % 5 == 0: [m.box(x, y - 0.06 + n * 0.03, 0.08, 0.007, 0.030, "#15181a", bev=0) for n in range(5)]
            elif (i + j * 2) % 7 == 0: m.tube([(x - 0.125, y), (x + 0.125, y)], 0.016, 0.040, "#7a6040")
    wear(m, "#22211f", 0.5, 0.2); tile(m, "wall", 0.10)


if __name__ == "__main__":
    run({f.__name__: f for f in (floor_human, floor_augmented, floor_synthetic, floor_hangar, floor_lounge, wall)})
