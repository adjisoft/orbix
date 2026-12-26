#!/usr/bin/env python3
"""Stones, craters, crystals, vents, plants, bones and scrap: 256 px each with a shadow. nature.py [name ...]"""
from model import *


def rock_at(m, cx, cy, rad, seed, flat=0.62, long=1.4, layers=0.0, sink=0.10, rough=1.0, tone=(0.30, 0.44)):
    """A detailed stone: planes, chipped edges, cracks, optional bedding. Neutral grey."""
    r = np.random.default_rng(seed); n = m.n
    w1 = noise(n, seed + 1, 3, 20, 2.0) * 0.016 * rad / 0.55; w2 = noise(n, seed + 2, 3, 20, 2.0) * 0.016 * rad / 0.55
    dx, dy = m.X - cx + w1, m.Y - cy + w2
    h = stone(r, dx, dy, rad, 0.045, flat, long)
    h2 = stone(r, dx - rad * r.uniform(-0.3, 0.3), dy - rad * r.uniform(-0.3, 0.3), rad * 0.72, 0.03, flat * 1.25, long)
    h = np.maximum(h, h2)
    q = noise(n, seed + 3, 4, 90, 1.9)
    h = h + rough * (0.25 + 0.75 * sat(h, 0.0, 0.3)) * (0.017 * q - 0.010 * np.abs(noise(n, seed + 4, 5, 30, 1.8)) + 0.0022 * noise(n, seed + 11, 40, 160, 0.8))
    if layers:
        t = (h + 0.25 * dx / rad + 0.02 * q) * layers
        h = h + 0.05 * (np.floor(t) + smooth(0.0, 0.3, t % 1.0) - t)
    e, *_ = cells(n, 7, seed + 5, 0.95, w1 * 0.6 + 0.01 * noise(n, seed + 6, 8, 60, 1), w2 * 0.6)
    split = np.exp(-(e / 0.0022) ** 1.4) * sat(noise(n, seed + 7, 2, 9, 1), 0.2, 1.3)
    z = (h - sink) * rad - split * 0.030 * rad
    on = z > np.maximum(m.H, 0)
    col = mix(F(tone[0]), F(tone[1]), sat(noise(n, seed + 8, 3, 80, 1.1), -1.5, 1.5)) * (1 - 0.5 * split)
    col = col * (1 + 0.35 * sat(noise(n, seed + 9, 20, 120, 0.6), 1.2, 2.2)) * (1 + 0.07 * m.fine)
    m.H = np.where(on, z, m.H).astype(F); m.A = np.where(on, np.stack([col * 1.01, col, col * 0.985]), m.A).astype(F)
    m.M = np.maximum(m.M, smooth(0, 0.010, z)); m.G = np.where(on, F(0.10), m.G)


def rocks(kind):
    def f():
        m = Model(256, 4, 100 + kind)
        c = -0.12
        if kind == 1: rock_at(m, c, c, 0.56, 1010, 0.60)
        if kind == 2: rock_at(m, c, c, 0.58, 1021, 0.42, 1.9, layers=7)
        if kind == 3: rock_at(m, -0.24, -0.10, 0.46, 1030, 0.66); rock_at(m, 0.30, 0.24, 0.24, 1035, 0.6); rock_at(m, 0.14, -0.42, 0.13, 1036, 0.7)
        if kind == 4: rock_at(m, c, c, 0.52, 1046, 0.78, 1.25, rough=1.6, tone=(0.24, 0.38))
        if kind == 5: rock_at(m, c, c, 0.62, 1052, 0.28, 1.5, layers=11, rough=0.6, tone=(0.34, 0.46))
        if kind == 6:
            r = np.random.default_rng(1060)
            for i in range(13):
                a = r.uniform(0, 6.28); d = r.uniform(0.1, 0.58); rock_at(m, c + math.cos(a) * d, c + math.sin(a) * d, r.uniform(0.10, 0.27), 1061 + i * 10, 0.6)
        d = np.hypot(m.X + 0.12, m.Y + 0.12)
        m.stones(70, 0.012, 0.045, np.exp(-((d - 0.55) / 0.16) ** 2), ("#8a8885", "#b0aeaa"))
        m.finish(f"rock{kind}", sat_=0.35, expo=0.62)
    return f


def boulders(kind):
    def f():
        m = Model(256, 4, 120 + kind); c = -0.16
        if kind == 1: rock_at(m, c, c, 0.66, 1210, 0.62, 1.2, rough=1.1)
        if kind == 2: rock_at(m, c, c, 0.64, 1227, 0.58, 1.35, layers=9, rough=1.0, tone=(0.26, 0.42))
        if kind == 3: rock_at(m, -0.34, -0.20, 0.50, 1233, 0.70, 1.3); rock_at(m, 0.12, -0.02, 0.44, 1239, 0.60, 1.4, tone=(0.28, 0.42)); rock_at(m, -0.08, 0.36, 0.20, 1244)
        d = np.hypot(m.X + 0.16, m.Y + 0.16)
        m.stones(160, 0.010, 0.060, np.exp(-((d - 0.62) / 0.15) ** 2), ("#8a8885", "#b0aeaa"))
        m.finish(f"boulder{kind}", sat_=0.35, expo=0.62)
    return f


def craters_(kind):
    """Relief only: darkens and lightens the soil below."""
    def f():
        n = 1024; px = 2 / n; r = np.random.default_rng(1300 + kind)
        h = np.zeros((n, n), F); fresh = (0.95, 0.55, 0.8)[kind - 1]; R0 = (0.44, 0.50, 0.40)[kind - 1]
        crater(h, n / 2, n / 2, R0 / px, px, fresh, r)
        g = (np.arange(n, dtype=F) + 0.5) * F(px) - 1; X, Y = np.meshgrid(g, g); d = np.hypot(X, Y)
        near = 1 - smooth(R0 * 1.05, R0 * 2.1, d)
        h += (0.007 * noise(n, 1310 + kind, 5, 90, 1.8) + 0.0012 * noise(n, 1320 + kind, 40, 200, 0.8)) * near
        if kind == 3:                            # a second and a third hit, slumped terraces
            crater(h, n * 0.66, n * 0.40, 0.15 / px, px, 0.9, r); crater(h, n * 0.36, n * 0.68, 0.10 / px, px, 0.7, r)
            h += 0.0045 * near * np.sin(d * 46 + 3.0 * noise(n, 1330, 2, 9, 1.4)) * (1 - smooth(R0 * 0.8, R0, d))
        dens = near * smooth(R0 * 0.75, R0 * 1.0, d) + 0.35 * (d < R0 * 0.4)
        h = Stones(h, px).add(1340 + kind, 900, 0.006, 0.040, 2.0, np.clip(shrink(dens, 4), 0, 1), flat=0.7).h
        one = np.full((3, 1, 1), 0.25, F)
        s = luma(light(h, one, px, elev=22, levels=9, radii=(6, 16, 40, 100))) / luma(light(np.zeros_like(h), one, px, elev=22, levels=3))
        s = 1 + (s - 1) * near ** 0.7
        dark = np.clip(1 - s, 0, 1) ** 0.9 * 0.88; bright = np.clip(s - 1, 0, 1.6) * 0.42
        out = smooth(R0 * 0.98, R0 * 1.10, d) * (dark > bright)
        a = np.maximum(dark, bright); rgb = np.where(bright > dark, C("#fff0d8"), C("#0a0c12"))
        cut(f"crater{kind}", np.broadcast_to(rgb, (3, n, n)).astype(F), a * (1 - out), 4)
        v = shrink((a * out * border(n, px, 0.1)).astype(F), 4); put(f"crater{kind}_shadow", np.zeros((3,) + v.shape, F), v)
    return f


def shard(m, x, y, a, L, W, z0, z1, c0, c1, r):
    """Crystal prism from (x, y) towards a: rises from z0 to z1, pointed, with flat faces."""
    ca, sa = math.cos(a), math.sin(a)
    w = m.win(min(x, x + ca * L), min(y, y + sa * L), max(x, x + ca * L), max(y, y + sa * L), W * 1.2)
    dx, dy = m.X[w] - x, m.Y[w] - y; u = dx * ca + dy * sa; v = (-dx * sa + dy * ca) / W
    sk = r.uniform(-0.3, 0.3); tip = r.uniform(0.9, 1.6)
    roof = np.minimum.reduce([np.full_like(u, 0.62), (1 - v) * 0.95 + sk * 0.4, (1 + v) * 0.95 - sk * 0.4, ((L - u) / W - 1.5 * np.abs(v - 0.3 * sk)) / tip + 0.12 * v, (L - u) / W / tip * 1.2 - 0.2 * v])
    t = np.clip(u / L, 0, 1)
    on = (roof > 0) & (u > -W * 0.5)
    z = np.where(on, z0 + (z1 - z0) * t + roof * W, -1).astype(F)
    cloudy = 0.8 + 0.25 * m.grime[w] + 0.10 * np.sin(u / W * 9 + r.uniform(0, 6)) * r.random()
    col = (mix(C(c0), C(c1), t ** 1.3) * cloudy).astype(F)
    m.lay(w, -np.where(on, np.minimum(roof * W, 0.05), -0.05), z, col, bev=0, gloss=1.0, dirt=0.05)
    m.E[(slice(None),) + w] += np.where(m.H[w] == z, C(c1) * 0.10 * t ** 2, 0).astype(F)


def crystals(kind):
    def f():
        m = Model(256, 4, 140 + kind); r = m.r; cx = cy = -0.10
        rock_at(m, cx, cy, 0.42, 1400 + kind * 10, 0.22, 1.3, rough=1.3, tone=(0.10, 0.17))
        c0, c1 = (("#25414a", "#a9c8cc"), ("#38323f", "#a59db0"), ("#453d34", "#aca391"))[kind - 1]
        num, L0, W0 = ((26, 0.62, 0.070), (17, 0.82, 0.100), (70, 0.42, 0.036))[kind - 1]
        for i in range(num):
            a = r.uniform(0, 6.283) if kind != 2 else i * 2.4 + r.uniform(-0.3, 0.3); q = (i + 1) / num
            L = L0 * r.uniform(0.6, 1.0) * (1.05 - 0.65 * q); d = r.uniform(0, 0.10) if kind != 3 else r.uniform(0, 0.38) * (1 - 0.3 * q)
            b = r.uniform(0, 6.283); lift = L * (0.35 + 0.9 * q)
            shard(m, cx + math.cos(b) * d, cy + math.sin(b) * d, a, L, W0 * r.uniform(0.6, 1.15), 0.05 + 0.06 * q, 0.05 + lift * 0.55, c0, c1, r)
        d = np.hypot(m.X - cx, m.Y - cy)
        m.stones(120, 0.010, 0.035, np.exp(-((d - 0.42) / 0.14) ** 2) * (m.G < 0.6), ("#4b4850", "#77727a"))
        m.finish(f"crystal{kind}", expo=0.72, reach=0.8)
    return f


def vent(kind):
    def f():
        m = Model(256, 4, 160 + kind); X, Y = m.X + 0.08, m.Y + 0.08
        d = np.hypot(X, Y) * (1 + 0.09 * m.nz(1, 1, 6, 1.0)); th = np.arctan2(Y, X)
        R0 = 0.70; mouth = (0.17, 0.12)[kind - 1]
        flute = 0.5 + 0.5 * np.cos(th * (13, 9)[kind - 1] + 2.0 * m.nz(2, 2, 10, 1.1) + d * 5)
        cone = np.clip(1 - d / R0, 0, 1) ** 1.35 * 0.46 + 0.050 * flute * sat(1 - d / R0, 0, 0.4) + 0.007 * m.nz(3, 5, 110, 1.8) * sat(1 - d / R0, 0, 0.25)
        pits = [(0, 0, mouth)] if kind == 1 else [(-0.02, 0.0, mouth), (0.26, 0.17, 0.075), (-0.20, 0.27, 0.06), (-0.27, -0.16, 0.05)]
        deep = np.zeros_like(d)
        for x, y, q in pits:
            e = np.hypot(X - x, Y - y) * (1 + 0.14 * m.nz(4, 3, 20, 1.0)) / q
            cone += 0.30 * q * np.exp(-((e - 1.25) / 0.35) ** 2)
            hole = 1 - smooth(0.75, 1.1, e); deep = np.maximum(deep, 1 - smooth(0.55, 1.05, e)); cone = cone - 1.4 * q * hole
        m.H = np.maximum(cone, 0.0005).astype(F); m.M = 1 - smooth(R0 * 0.55, R0 * 1.02, d + 0.09 * m.nz(5, 3, 40, 1.7))
        soot = np.exp(-(d / 0.36) ** 2)
        m.A = mix(C("#4e4640"), C("#2a2624"), np.clip(soot * 1.1 + 0.25 * m.grime, 0, 1)) * (1 + 0.12 * m.fine)
        crust = sat(m.nz(6, 4, 90, 1.6) + 1.1 * np.exp(-((d - 0.32) / 0.12) ** 2), 0.8, 2.2)
        m.A = mix(m.A, C(("#8f865a", "#9a8f88")[kind - 1]), 0.60 * crust) * (1 - 0.94 * deep)
        if kind == 1:
            m.E += C("#ff5a18") * (0.10 * deep ** 3 * sat(m.nz(7, 5, 40, 1), 0.2, 1.8))
        m.stones(80, 0.008, 0.045, sat(1 - d / 0.8) * (deep < 0.1) * 0.8, ("#2f2b29", "#5e5650"))
        m.finish(f"vent{kind}", expo=0.62, reach=0.6)
    return f


def leaf(m, x, y, a, L, W, z0, z1, c0, c1, bend=0.0, rib=True, n=9, cup=0.35, gloss=0.35, point=0.8):
    """Blade of a plant: tapered strip that rises and bows; two halves folded along the middle."""
    pts = []; u = a
    for i in range(n + 1):
        t = i / n; pts.append((x, y, W * math.sin(math.pi * min(1, t * 0.92 + 0.08) ** point) ** 0.8 if t < 1 else 0.001, t)); x += math.cos(u) * L / n; y += math.sin(u) * L / n; u += bend / n
    left, right = [], []
    for i, (qx, qy, hw, t) in enumerate(pts):
        q = pts[min(n, i + 1)]; p = pts[max(0, i - 1)]; b = math.atan2(q[1] - p[1], q[0] - p[0])
        left.append((qx - math.sin(b) * hw, qy + math.cos(b) * hw)); right.append((qx + math.sin(b) * hw, qy - math.cos(b) * hw))
    out = left + right[::-1]; xs, ys = [p[0] for p in out], [p[1] for p in out]
    w = m.win(min(xs), min(ys), max(xs), max(ys), 0.01); sd = m.poly_sd(out, w)
    X, Y = m.X[w], m.Y[w]; best = np.full(X.shape, 9, F); T = best * 0
    for p, q in zip(pts, pts[1:]):
        ex, ey = q[0] - p[0], q[1] - p[1]; t = np.clip(((X - p[0]) * ex + (Y - p[1]) * ey) / (ex * ex + ey * ey + 1e-12), 0, 1)
        d = np.hypot(X - p[0] - ex * t, Y - p[1] - ey * t); near = d < best; best = np.where(near, d, best); T = np.where(near, p[3] + t / n, T)
    z = z0 + (z1 - z0) * np.sin(T * 1.9) + cup * best
    veins = 0.9 + 0.1 * np.sin(best / W * 14 - T * 40)
    col = mix(C(c0), C(c1), sat(T + 0.25 * m.grime[w])) * veins * (1 + 0.55 * (rib * np.exp(-(best / (0.10 * W)) ** 2)))
    m.lay(w, sd, z.astype(F), col.astype(F), bev=0.006, gloss=gloss, dirt=0.25)


def flora(kind):
    def f():
        m = Model(256, 4, 180 + kind); r = m.r; cx = cy = -0.08; X, Y = m.X - cx, m.Y - cy
        if kind == 1:                            # fans around a stem, golden angle
            for i in range(34):
                q = i / 34; a = i * 2.39996 + r.normal(0, 0.08); L = 0.74 * (1 - 0.72 * q)
                leaf(m, cx + math.cos(a) * 0.04, cy + math.sin(a) * 0.04, a, L * r.uniform(0.85, 1.05), 0.115 * (1 - 0.45 * q), 0.03 + 0.30 * q, 0.10 + 0.34 * q, "#262f2e", ("#5c6f69", "#6b7079")[i % 5 == 0], r.normal(0, 0.35), point=1.7)
            m.disc(cx, cy, 0.035, 0.47, "#8a6f7e", bev=0.02, dirt=0.1)
        if kind == 2:                            # spiral arms set with beads
            for arm in range(5):
                a0 = arm * 2 * math.pi / 5; p = []
                for i in range(60):
                    t = i / 59; rr = 0.05 + 0.70 * t; a = a0 + 3.6 * t ** 0.8; p.append((cx + rr * math.cos(a), cy + rr * math.sin(a), t))
                m.tube([(u, v) for u, v, _ in p], 0.060, [0.20 * (1 - t) + 0.02 for *_, t in p], "#3b3547", rad2=0.012, gloss=0.4, dirt=0.2)
                for u, v, t in p[4::3]:
                    b = math.atan2(v - cy, u - cx)
                    for side in (-1, 1):
                        leaf(m, u, v, b + side + 0.9, 0.17 * (1 - 0.75 * t), 0.028 * (1 - 0.5 * t), 0.20 * (1 - t) + 0.05, 0.22 * (1 - t) + 0.05, "#4a3f5c", "#8a7a9a", side * 0.7, n=4)
                    m.dome(u, v, 0.022 * (1 - 0.5 * t), 0.20 * (1 - t) + 0.07, 0.02, "#a79c93", gloss=0.6, dirt=0.05)
        if kind == 3:                            # polyps with mouths
            for i in range(46):
                a = i * 2.39996; d = 0.105 * math.sqrt(i) * r.uniform(0.9, 1.08); q = (0.125 - 0.0014 * i) * r.uniform(0.75, 1.15)
                x, y = cx + d * math.cos(a), cy + d * math.sin(a); z = 0.16 * math.exp(-(d / 0.45) ** 2)
                m.dome(x, y, q, z, q * 1.15, mix(C("#6d5a5e"), C("#94766f"), F(r.random())), gloss=0.55, dirt=0.15)
                w = m.win(x - q, y - q, x + q, y + q); e = np.hypot(m.X[w] - x, m.Y[w] - y) / q; t = np.arctan2(m.Y[w] - y, m.X[w] - x)
                own = np.abs(m.H[w] - z - q * 1.15 * np.sqrt(np.clip(1 - e * e, 0, 1))) < 0.004
                hole = (1 - smooth(0.26, 0.40, e * (1 + 0.10 * np.cos(t * 9)))) * own; m.H[w] -= (hole * q * 0.7).astype(F)
                m.A[(slice(None),) + w] *= ((1 - 0.8 * hole) * (1 + own * (0.6 * np.exp(-((e - 0.45) / 0.08) ** 2) + 0.12 * np.cos(t * 18)))).astype(F)
                m.lamp(x, y, q * 0.13, "#5fd0b8", 0.08, 1.5)
        if kind == 4:                            # thorns
            for i in range(110):
                q = i / 110; a = i * 2.39996 + r.normal(0, 0.15); L = (0.80 * (1 - 0.75 * q)) * r.uniform(0.7, 1.05); s0 = 0.05 * (1 - q)
                x, y = cx + s0 * math.cos(a), cy + s0 * math.sin(a); b = a + r.normal(0, 0.12)
                m.tube([(x, y), (x + L * 0.5 * math.cos(b), y + L * 0.5 * math.sin(b)), (x + L * math.cos(b + 0.08), y + L * math.sin(b + 0.08))], 0.024, [0.03 + 0.12 * q, 0.10 + 0.32 * q, 0.10 + 0.46 * q],
                       mix(C("#41382f"), C("#7b5f4c"), F(r.random())) if i % 4 else C("#8f8270"), rad2=0.002, gloss=0.35, dirt=0.15)
        if kind == 5:                            # mat with growth rings
            field = np.full_like(X, -9)
            for _ in range(15):
                a = r.uniform(0, 6.283); d = r.uniform(0, 0.42); q = r.uniform(0.14, 0.30)
                field = np.logaddexp(field / 0.04, (q - np.hypot(X - d * math.cos(a), Y - d * math.sin(a))) / 0.04) * 0.04
            field += 0.035 * m.nz(1, 4, 40, 1.5) + 0.006 * m.nz(2, 20, 90, 0.9)
            wav = np.sin(field * 75 + 1.4 * m.nz(3, 3, 14, 1)); lob = m.nz(4, 14, 60, 0.8)
            z = 0.045 * np.sqrt(np.clip(field / 0.08, 0, 1)) + 0.010 * wav * sat(field, 0, 0.05) + 0.006 * lob * sat(field, 0, 0.05)
            col = ramp(sat(field, 0, 0.40) + 0.10 * m.grime, [(0, "#8fa39a"), (0.10, "#5e7c78"), (0.35, "#3f5a5c"), (0.6, "#574a64"), (0.85, "#7d6e62"), (1, "#5f5448")]) * (1 + 0.18 * wav)
            m.lay((slice(None), slice(None)), -field, np.maximum(z, 0.002).astype(F), col.astype(F), bev=0, gloss=0.2, dirt=0.2)
            for _ in range(60):
                a = r.uniform(0, 6.283); d = 0.5 * math.sqrt(r.random()); x, y = cx + d * math.cos(a), cy + d * math.sin(a); q = r.uniform(0.010, 0.024)
                if field[int((y + 1) / m.px), int((x + 1) / m.px)] > 0.06:
                    m.disc(x, y, q, 0.085, "#a08a76", bev=0.008); m.disc(x, y, q * 0.6, 0.080, "#3a2e34", bev=0, under=True)
        if kind == 6:                            # crown of a tree: clumps of leaves in storeys
            for k in range(3):
                num, dist, q0 = ((13, 0.56, 0.21), (9, 0.33, 0.20), (5, 0.12, 0.17))[k]
                for i in range(num):
                    a = i * 6.283 / num + r.uniform(-0.25, 0.25) + k; d = dist * r.uniform(0.75, 1.1); q = q0 * r.uniform(0.75, 1.1)
                    x, y = cx + d * math.cos(a), cy + d * math.sin(a); zc = 0.10 + 0.10 * k
                    m.dome(x, y, q * 0.62, zc - 0.04, q * 0.4, "#16211d", dirt=0)
                    for _ in range(190):
                        b = r.uniform(0, 6.283); s = q * math.sqrt(r.random()); h = zc + q * 0.75 * math.sqrt(max(0, 1 - (s / q) ** 2))
                        c = mix(C("#263b32"), C("#61766a"), F(np.clip(0.15 + 0.6 * h / 0.45 + r.normal(0, 0.18), 0, 1))) if r.random() > 0.07 else C("#6b5672")
                        shape = [(-0.036, 0), (-0.012, -0.013), (0.018, -0.011), (0.040, 0), (0.018, 0.011), (-0.012, 0.013)]
                        m.poly(move(shape, x + s * math.cos(b), y + s * math.sin(b), b + r.normal(0, 0.5), r.uniform(0.45, 0.85)), h, c, bev=0.006, gloss=0.35, dirt=0.05)
        m.weather(edge=0.15, low=0.25)
        m.finish(f"flora{kind}", sat_=0.62, expo=0.66, reach=(0.75, 0.8, 0.9, 0.6, 1, 1.0)[kind - 1], wrapk=0.2)
    return f


def bones1():
    m = Model(256, 4, 200); r = m.r; c = "#a59a88"
    sp = [(-0.86 + 1.55 * t, -0.02 + 0.13 * math.sin(3.0 * t + 0.4)) for t in np.linspace(0, 1, 24)]
    for i in range(3, 20):
        x, y = sp[i]; q = math.sin(math.pi * (i - 1.5) / 20); L = 0.60 * q
        for s in (-1, 1):
            if r.random() < 0.13: continue
            a = s * 1.45 + 0.10; p = [(x, y)]; z = [0.10]; k = r.uniform(0.55, 1.0) if r.random() < 0.3 else 1
            for j in range(1, 9):
                a += s * 0.09; p.append((p[-1][0] + math.cos(a) * L * k / 8, p[-1][1] + math.sin(a) * L * k / 8)); z.append(0.10 + 0.16 * q * math.sin(math.pi * j / 8 * k * 0.95))
            m.tube(p, 0.024, z, c, rad2=0.011, dirt=0.7)
    for i, (x, y) in enumerate(sp):
        q = 0.050 * (0.55 + 0.6 * math.sin(math.pi * min(1, (i + 2) / 25)))
        m.box(x, y, 0.024, q, 0.13, c, a=0.2 * math.cos(i * 0.13), r=0.012, bev=0.018, dirt=0.7); m.box(x, y, 0.012, q * 0.35, 0.18, c, r=0.006, bev=0.01, dirt=0.7)
    m.poly([(0.66, -0.02), (0.72, -0.10), (0.82, -0.11), (0.93, -0.03), (0.95, 0.04), (0.85, 0.11), (0.73, 0.12), (0.66, 0.08)], 0.17, c, bev=0.06, dirt=0.7)
    for y in (-0.045, 0.065): m.disc(0.80, y, 0.022, 0.06, "#241f1b", bev=0, under=True)
    m.H += (0.003 * m.nz(1, 10, 100, 1.4) * (m.M > 0)).astype(F); m.A *= 1 + 0.12 * m.nz(2, 8, 80, 1.0)
    m.bury(0.055 + 0.050 * m.nz(3, 2, 14, 1.2), 0.02)
    m.weather(edge=0.35, low=0.8); m.finish("bones1", expo=0.60)


def scorch(m, cx, cy, rad, seed, k=0.6, sx=1.0, sy=1.0, a=0.0):
    """Burnt soil around a wreck: a dark film without height. Call last, returns the alpha to use."""
    x, y = rot(m.X - cx, m.Y - cy, a); d = np.hypot(x / sx, y / sy) / rad
    s = k * (1 - smooth(0.15, 1.0, d + 0.20 * m.nz(seed, 3, 50, 1.2)))
    out = m.M + (1 - m.M) * s
    m.A = mix(C("#191614") * (1 + 0.2 * m.fine), m.A, (m.M > 0.5).astype(F)).astype(F)
    return out


def scrap(m, pts, z, col, r, tilt=0.12, dent=0.02):
    """Torn, bent plate."""
    a = r.uniform(0, 6.283); cx = sum(p[0] for p in pts) / len(pts); cy = sum(p[1] for p in pts) / len(pts)
    b = m.nz(int(r.integers(50, 900)), 2, 9, 1.2)
    xs, ys = [p[0] for p in pts], [p[1] for p in pts]; w = m.win(min(xs), min(ys), max(xs), max(ys))
    zz = z + tilt * ((m.X[w] - cx) * math.cos(a) + (m.Y[w] - cy) * math.sin(a)) + dent * b[w]
    m.lay(w, m.poly_sd(pts, w), np.maximum(zz, 0.01).astype(F), col, bev=0.004, gloss=0.35, dirt=0.7)


def jag(r, cx, cy, rad, n, a=0.0, sx=1.0, sy=1.0, wild=0.35):
    q = [rad * r.uniform(1 - wild, 1 + wild * 0.4) for _ in range(n)]
    return move([(q[i] * sx * math.cos(i * 6.283 / n), q[i] * sy * math.sin(i * 6.283 / n)) for i in range(n)], cx, cy, a)


def pod1():
    m = Model(256, 4, 210); r = m.r; cx = cy = -0.12
    for i in range(7):
        a = r.uniform(0, 6.283); d = r.uniform(0.45, 0.72); scrap(m, jag(r, cx + d * math.cos(a), cy + d * math.sin(a), r.uniform(0.05, 0.11), 6, a), 0.03, "#8a857c", r)
    berm = np.hypot(m.X - cx, m.Y - cy); berm = np.exp(-((berm - 0.47) / 0.085) ** 2) * (0.6 + 0.4 * m.nz(1, 2, 20, 1.1))
    m.H = np.maximum(m.H, 0.11 * berm).astype(F); soil = smooth(0.15, 0.6, berm); m.A = np.where(m.M < 0.5, C("#5d5247") * (1 + 0.15 * m.fine), m.A).astype(F); m.M = np.maximum(m.M, soil); m.T += 0.3 * soil
    m.disc(cx, cy, 0.44, 0.17, "#2b2826", bev=0.05, dirt=0.4)
    w = m.win(cx - 0.42, cy - 0.42, cx + 0.42, cy + 0.42); d = np.hypot(m.X[w] - cx, m.Y[w] - cy)
    m.lay(w, d - 0.405, 0.19 + 0.36 * np.clip(1 - d / 0.405, 0, 1) ** 0.8, "#a9a399", bev=0.02, gloss=0.25, dirt=0.8)
    for i in range(8):
        a = i * math.pi / 4 + 0.2; m.groove([(cx + 0.17 * math.cos(a), cy + 0.17 * math.sin(a)), (cx + 0.39 * math.cos(a), cy + 0.39 * math.sin(a))], 0.010, 0.010)
        b = a + math.pi / 8; m.box(cx + 0.33 * math.cos(b), cy + 0.33 * math.sin(b), 0.028, 0.045, 0.295, ("#6d6a64", "#8c4f2c")[i % 4 == 0], a=b, bev=0.006, dirt=0.6)
    m.disc(cx, cy, 0.165, 0.46, "#77736b", bev=0.02, dirt=0.6); m.disc(cx, cy, 0.125, 0.40, "#1a1918", bev=0, under=True); m.disc(cx, cy, 0.05, 0.43, "#55524d", bev=0.01)
    burn = sat(m.nz(5, 2, 12, 1.2, (35, 3)) + 0.9 * (m.X - cx + m.Y - cy), 0.2, 1.5) * (np.hypot(m.X - cx, m.Y - cy) < 0.42); m.A = mix(m.A, C("#26211e"), 0.7 * burn)
    m.poly([(cx + 0.30, cy - 0.30), (cx + 0.44, cy - 0.46), (cx + 0.60, cy - 0.34), (cx + 0.45, cy - 0.17)], lambda x, y: 0.12 + 0.10 * (x - cx - 0.3), "#99938a", bev=0.006, gloss=0.3, dirt=0.7)
    m.stones(120, 0.008, 0.035, sat(berm, 0, 1), ("#4f463d", "#7a6e60"))
    m.lamp(cx + 0.21, cy + 0.02, 0.012, "#ff7a30", 0.9)
    m.weather(edge=0.45, low=0.7); a = scorch(m, cx + 0.05, cy + 0.05, 0.82, 9, 0.55); m.finish("pod1", alpha=a)


def debris(kind):
    def f():
        m = Model(256, 4, 220 + kind); r = m.r; cx = cy = -0.06
        for i in range(26 if kind == 1 else 16):
            a = r.uniform(0, 6.283); d = 0.68 * math.sqrt(r.random()); q = r.uniform(0.03, 0.10)
            scrap(m, jag(r, cx + d * math.cos(a), cy + d * math.sin(a), q, int(r.integers(4, 8)), a, 1, r.uniform(0.4, 1)), r.uniform(0.02, 0.06), ("#7f7b74", "#5a5753", "#9a958b", "#6e4a38")[r.integers(0, 4)], r, 0.35)
        if kind == 1:                            # rib cage of a hull section
            for i in range(6):
                t = -0.42 + i * 0.15; p = [(cx + t + 0.05 * math.sin(s * 3), cy + s) for s in np.linspace(-0.40 + 0.04 * i, 0.34 - 0.05 * (i % 3), 9)]
                m.tube(p, 0.016, [0.05 + 0.20 * math.sin(math.pi * j / 8) for j in range(9)], "#6b6862", dirt=0.6, gloss=0.3)
            for y in (-0.22, 0.0, 0.2): m.tube([(cx - 0.50, cy + y), (cx + 0.40, cy + y + 0.06)], 0.012, 0.20 - abs(y) * 0.35, "#57544f", dirt=0.6, gloss=0.3)
            scrap(m, [(cx - 0.50, cy - 0.44), (cx - 0.05, cy - 0.40), (cx - 0.10, cy - 0.20), (cx + 0.02, cy - 0.05), (cx - 0.28, cy + 0.03), (cx - 0.46, cy - 0.12)], 0.25, "#a19c92", r, 0.25)
            scrap(m, [(cx + 0.12, cy + 0.08), (cx + 0.44, cy + 0.02), (cx + 0.50, cy + 0.30), (cx + 0.24, cy + 0.36)], 0.20, "#8d887f", r, 0.3)
        else:                                    # an engine bell and a burst tank
            for i in range(9): m.disc(cx - 0.24, cy - 0.16, 0.31 - i * 0.022, 0.05 + i * 0.030, mix(C("#403c3a"), C("#7c746c"), F((i % 2) * 0.5 + 0.2)), bev=0.012, gloss=0.45, dirt=0.4)
            m.disc(cx - 0.24, cy - 0.16, 0.115, 0.12, "#14110f", bev=0.0, under=True); m.disc(cx - 0.24, cy - 0.16, 0.05, 0.16, "#4a4541", bev=0.02)
            m.tube([(cx + 0.18, cy + 0.36), (cx + 0.44, cy + 0.02)], 0.13, 0.08, "#9b958a", gloss=0.35, dirt=0.7)
            for t in (0.2, 0.5, 0.8): m.tube([(cx + 0.18 + 0.26 * t - 0.105, cy + 0.36 - 0.34 * t - 0.08), (cx + 0.18 + 0.26 * t + 0.105, cy + 0.36 - 0.34 * t + 0.08)], 0.010, 0.20, "#4f4b46", dirt=0.5)
            w = m.win(cx + 0.2, cy, cx + 0.5, cy + 0.3); e = np.hypot(m.X[w] - cx - 0.35, m.Y[w] - cy - 0.13) + 0.02 * m.nz(6, 5, 40, 0.8)[w]; hole = 1 - smooth(0.055, 0.075, e); m.H[w] -= (0.12 * hole).astype(F); m.A[(slice(None),) + w] *= (1 - 0.9 * hole).astype(F)
            for i in range(5):
                a = r.uniform(0, 6.283); p = [(cx - 0.1 + 0.2 * i / 5, cy + 0.2)]
                for _ in range(10): a += r.normal(0, 0.5); p.append((p[-1][0] + 0.05 * math.cos(a), p[-1][1] + 0.05 * math.sin(a)))
                m.tube(p, 0.009, 0.03, ("#2e2b29", "#7a3b26")[i % 2], dirt=0.5)
        m.stones(80, 0.008, 0.030, np.clip(1 - np.hypot(m.X, m.Y), 0, 1), ("#4c4640", "#78716a"))
        m.weather(edge=0.5, low=0.7); a = scorch(m, cx, cy, 0.80, 9, 0.42); m.finish(f"debris{kind}", alpha=a)
    return f


TABLE = {}
for _i in range(1, 7): TABLE[f"rock{_i}"] = rocks(_i)
for _i in range(1, 4): TABLE[f"boulder{_i}"] = boulders(_i); TABLE[f"crater{_i}"] = craters_(_i); TABLE[f"crystal{_i}"] = crystals(_i)
for _i in (1, 2): TABLE[f"vent{_i}"] = vent(_i); TABLE[f"debris{_i}"] = debris(_i)
for _i in range(1, 7): TABLE[f"flora{_i}"] = flora(_i)
TABLE["bones1"] = bones1; TABLE["pod1"] = pod1
if __name__ == "__main__":
    run(TABLE)
