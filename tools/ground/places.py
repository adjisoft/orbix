#!/usr/bin/env python3
"""Ruins, wrecks, outposts (512 px) and the player's gear (rover, suit, landers, drone). places.py [name ...]"""
from model import *
from nature import jag, scorch, scrap, rock_at

TEAL, AMBER, VIOLET, MAGENTA = "#61e0d6", "#ffb552", "#a070ff", "#e040a8"
STONE = ("#5c5954", "#807b74")


# ---------------------------------------------------------------- ruins
def wall(m, a, b, thick, high, r, gap=0.12, block=0.075, k=1.0):
    """Row of worn blocks from a to b: some have sunk, some are gone."""
    L = math.dist(a, b); n = max(1, round(L / block)); t = math.atan2(b[1] - a[1], b[0] - a[0]); ph = r.uniform(0, 6)
    for i in range(n):
        if r.random() < gap: continue
        q = (i + 0.5) / n; z = high * (0.62 + 0.38 * math.sin(q * 5 + ph)) * r.uniform(0.75, 1.1); s = r.random()
        m.box(a[0] + (b[0] - a[0]) * q + r.normal(0, 0.002), a[1] + (b[1] - a[1]) * q + r.normal(0, 0.002), L / n / 2 * r.uniform(0.94, 0.99), thick / 2 * r.uniform(0.9, 1.05), max(z, 0.02),
              mix(C(STONE[0]), C(STONE[1]), F(s)) * k, a=t + r.normal(0, 0.02), r=0.006, bev=0.010, dirt=0.6)


def floor(m, pts, z, r, grid_=0.10, col="#5d5a55", skew=0.35):
    """Paving with joints that do not meet at right angles."""
    m.poly(pts, z, col, bev=0.006, dirt=0.8)
    a = r.uniform(0, 3.14)
    for b in (a, a + 1.05 + skew):
        for i in range(-12, 13):
            c = (i * grid_ * math.cos(b + 1.5708), i * grid_ * math.sin(b + 1.5708))
            m.groove([(c[0] - 1.2 * math.cos(b), c[1] - 1.2 * math.sin(b)), (c[0] + 1.2 * math.cos(b), c[1] + 1.2 * math.sin(b))], 0.005, 0.006, 0.35)


def aged(m, name, level, amp, seed, rubble=230, expo=0.60, lights=()):
    """Erosion, rubble, drifted soil; the ground swallows the lower parts."""
    m.H += (m.M > 0.5) * (0.005 * m.nz(seed, 8, 160, 1.6) - 0.008 * sat(m.nz(seed + 1, 20, 90, 0.7), 1.0, 2.5))
    m.H = np.maximum(m.H, 0).astype(F)
    m.stones(rubble, 0.006, 0.030, np.clip(blur(m.M, 0.035 / m.px) * 1.3, 0, 1) * (np.hypot(m.X, m.Y) < 0.9), STONE)
    m.A *= (1 + 0.16 * m.nz(seed + 2, 4, 90, 1.1)).astype(F)
    m.bury(level + amp * m.nz(seed + 3, 2, 16, 1.3) + 0.004 * m.nz(seed + 4, 20, 120, 0.8), 0.016)
    m.weather(dirt="#6a6258", edge=0.40, low=0.8)
    for l in lights: m.lamp(*l)
    m.finish(name, expo=expo)


def ruin1():
    m = Model(512, 2, 301); r = m.r; c = (-0.06, -0.05)
    floor(m, ngon(*c, 0.70, 7, 0.2), 0.035, r, 0.12)
    for k, (R, h) in enumerate(((0.76, 0.12), (0.52, 0.17), (0.27, 0.22))):       # heptagons that turn against each other
        p = ngon(*c, R, 7, 0.2 + k * 0.19)
        for i in range(7):
            if (i + 2 * k) % 7 != 3: wall(m, p[i], p[(i + 1) % 7], 0.055 - 0.006 * k, h, r, 0.10)
    a, b = ngon(*c, 0.76, 7, 0.2), ngon(*c, 0.52, 7, 0.39)
    for i in (0, 2, 3, 5): wall(m, a[i], b[i], 0.035, 0.10, r, 0.2)
    m.disc(*c, 0.13, 0.10, "#3d3b3a", bev=0.02); m.disc(*c, 0.075, 0.0, "#0c0b0c", bev=0, under=True)
    aged(m, "ruin1", 0.045, 0.026, 40)


def ruin2():
    m = Model(512, 2, 302); r = m.r; e1, e2 = (0.235, 0.05), (-0.09, 0.205)       # sheared rooms
    P = lambda i, j: (-0.33 + i * e1[0] + j * e2[0] - 0.02 * i * j, -0.62 + i * e1[1] + j * e2[1] + 0.016 * i * i)
    floor(m, [P(0, 0), P(4, 0), P(4, 5), P(0, 5)], 0.030, r, 0.09)
    for i in range(5):
        for j in range(6):
            if j < 5 and r.random() > (0.12 if i in (0, 4) else 0.42): wall(m, P(i, j), P(i, j + 1), 0.040, 0.14 + 0.05 * (i % 2), r, 0.10)
            if i < 4 and r.random() > (0.12 if j in (0, 5) else 0.42): wall(m, P(i, j), P(i + 1, j), 0.040, 0.13, r, 0.10)
            if r.random() < 0.6: m.poly(ngon(*P(i, j), 0.040, 5, r.uniform(0, 6)), r.uniform(0.12, 0.27), STONE[1], bev=0.012, dirt=0.6)
    aged(m, "ruin2", 0.045, 0.030, 50)


def ruin3():
    m = Model(512, 2, 303); r = m.r; c = (-0.04, -0.04)                          # a spiral of three-sided pillars
    for i in range(48):
        t = i / 47; a = 0.4 + t * 11.2; R = 0.10 + 0.72 * t ** 0.8; x, y = c[0] + R * math.cos(a), c[1] + R * math.sin(a); q = 0.030 + 0.016 * t
        if r.random() < 0.12: continue
        if r.random() < 0.15:                    # toppled
            b = a + r.uniform(-1, 1); m.box(x + 0.06 * math.cos(b), y + 0.06 * math.sin(b), 0.085, q * 0.75, 0.075, STONE[1], a=b, bev=0.02, dirt=0.6); continue
        m.poly(ngon(x, y, q * 1.5, 3, a), 0.05, STONE[0], bev=0.008, dirt=0.7)
        m.poly(ngon(x, y, q, 3, a), r.uniform(0.12, 0.30), mix(C(STONE[0]), C(STONE[1]), F(r.random())), bev=0.010, dirt=0.5)
    path = [(c[0] + (0.10 + 0.72 * t ** 0.8 - 0.075) * math.cos(0.4 + t * 11.2), c[1] + (0.10 + 0.72 * t ** 0.8 - 0.075) * math.sin(0.4 + t * 11.2)) for t in np.linspace(0.08, 1, 120)]
    w = (slice(None), slice(None)); d = np.full_like(m.X, 9)
    for (ax, ay), (bx, by) in zip(path, path[1:]):
        ex, ey = bx - ax, by - ay; t = np.clip(((m.X - ax) * ex + (m.Y - ay) * ey) / (ex * ex + ey * ey), 0, 1); d = np.minimum(d, np.hypot(m.X - ax - ex * t, m.Y - ay - ey * t))
    m.lay(w, d - 0.022, np.full_like(d, 0.048), "#57534e", bev=0.008, dirt=0.8)
    m.poly(ngon(*c, 0.075, 9), 0.09, "#33313a", bev=0.01, gloss=0.4, dirt=0.3)
    aged(m, "ruin3", 0.036, 0.018, 60, 170, lights=[(c[0], c[1], 0.012, MAGENTA, 0.35, 3)])


def ruin4():
    m = Model(512, 2, 304); r = m.r; c = (-0.07, -0.02)                          # nested triangles going down into a shaft
    for k in range(6): m.poly(ngon(*c, 0.86 - k * 0.125, 3, -0.5 + k * 0.13), 0.17 - k * 0.026, mix(C(STONE[0]), C(STONE[1]), F(0.8 - k * 0.13)), bev=0.012, under=k > 0, dirt=0.7)
    m.poly(ngon(*c, 0.17, 3, -0.5 + 6 * 0.13), 0.0, "#08080a", bev=0, under=True)
    for k in range(6):
        p = ngon(*c, 0.80 - k * 0.125, 3, -0.5 + k * 0.13)
        for i in range(3):
            for t in np.linspace(0.08, 0.92, 9 - k):
                x, y = p[i][0] + (p[(i + 1) % 3][0] - p[i][0]) * t, p[i][1] + (p[(i + 1) % 3][1] - p[i][1]) * t; m.groove([(x, y), (x * 0.94 + c[0] * 0.06, y * 0.94 + c[1] * 0.06)], 0.006, 0.008, 0.4)
    for x, y in ngon(*c, 0.78, 3, -0.5): m.poly(ngon(x, y, 0.075, 3, 0.55), 0.29, STONE[1], bev=0.014, dirt=0.5)
    for i in range(6):
        a = r.uniform(0, 6.283); m.box(c[0] + 0.42 * math.cos(a), c[1] + 0.42 * math.sin(a), 0.05, 0.028, 0.19, STONE[1], a=r.uniform(0, 3), bev=0.01)
    aged(m, "ruin4", 0.055, 0.034, 70, 150)


def monolith():
    m = Model(512, 2, 305); c = (-0.30, -0.25); a = 0.31
    d = np.hypot(m.X - c[0], m.Y - c[1])
    for i in range(3): m.poly(ngon(*c, 0.40 - 0.05 * i, 6, a + 0.1, 1.0, 0.72), 0.018 + 0.012 * i, "#4b4846", bev=0.006, dirt=0.9)
    slab = move([(-0.225, -0.062), (0.205, -0.078), (0.225, 0.058), (-0.205, 0.078)], *c, a)
    m.poly(slab, 0.62, "#131217", bev=0.010, gloss=0.75, dirt=0.03)
    for k in (-0.030, 0.0, 0.034):
        q = move([(-0.19, k), (-0.06 + k, k), (-0.03 + k, k + 0.014), (0.19, k + 0.012)], *c, a); m.groove(q, 0.0045, 0.004, 0.5)
        for (x0, y0), (x1, y1) in zip(q, q[1:]):
            for t in np.linspace(0, 1, int(math.dist((x0, y0), (x1, y1)) / 0.004) + 1): m.lamp(x0 + (x1 - x0) * t, y0 + (y1 - y0) * t, 0.0022, MAGENTA, 0.055, 3)
    m.stones(260, 0.005, 0.022, np.exp(-((d - 0.36) / 0.08) ** 2), STONE)
    m.bury(0.012 + 0.012 * m.nz(1, 2, 14, 1.2), 0.012); m.weather(edge=0.3, low=0.6); m.finish("monolith", expo=0.60, edge=0.10)


def obelisk_ring():
    m = Model(512, 2, 306); r = m.r; c = (-0.12, -0.10)
    m.disc(*c, 0.66, 0.030, "#55514c", inner=0.52, bev=0.008, dirt=0.9); m.disc(*c, 0.20, 0.034, "#4b4846", bev=0.008, dirt=0.8)
    for i in range(44):
        a = i * 0.7137; m.groove([(c[0] + 0.535 * math.cos(a), c[1] + 0.535 * math.sin(a)), (c[0] + 0.645 * math.cos(a + 0.05 * (i % 3 - 1)), c[1] + 0.645 * math.sin(a + 0.05 * (i % 3 - 1)))], 0.006, 0.010, 0.5)
    for k in range(3): m.groove(ngon(*c, 0.06 + 0.05 * k, 40), 0.005, 0.010, 0.5, True)
    for i in range(11):
        a = i * 2 * math.pi / 11 + 0.15; x, y = c[0] + 0.59 * math.cos(a), c[1] + 0.59 * math.sin(a)
        if i == 7: m.box(x - 0.09, y + 0.02, 0.15, 0.036, 0.075, STONE[1], a=a + 0.9, bev=0.02, dirt=0.6); continue
        z = r.uniform(0.32, 0.44); lean = (r.normal(0, 0.012), r.normal(0, 0.012))
        for s, q in ((0.056, 0.10), (0.046, z * 0.6), (0.036, z * 0.85), (0.020, z)): m.box(x + lean[0] * q * 6, y + lean[1] * q * 6, s, s * 0.72, q, "#3a3836" if s > 0.03 else "#5b5752", a=a, bev=0.012, gloss=0.15, dirt=0.35)
    aged(m, "obelisk_ring", 0.020, 0.014, 80, 130, lights=[(c[0], c[1], 0.010, MAGENTA, 0.30, 3)])


# ---------------------------------------------------------------- wrecks
def hull(m, pts, zfun, col, seed, tear=0.03, **k):
    """Skin with a torn outline and holes that show dark ribs."""
    xs, ys = [p[0] for p in pts], [p[1] for p in pts]; w = m.win(min(xs), min(ys), max(xs), max(ys), 0.05)
    sd = m.poly_sd(pts, w) + tear * np.maximum(m.nz(seed, 4, 60, 1.0)[w], -0.3) * 0.5
    holes = sat(m.nz(seed + 1, 4, 40, 1.1)[w], 1.35, 1.5)
    z = np.maximum(zfun(m.X[w], m.Y[w]), 0.01) + 0.004 * m.nz(seed + 2, 5, 30, 1)[w]
    m.lay(w, sd + 0.004, (z - 0.05).astype(F), "#1b1918", bev=0.0, dirt=0.3)
    m.lay(w, np.maximum(sd, (holes - 0.5) * 0.05), z.astype(F), col, bev=0.012, **k)
    return w, sd


def wreck1():
    m = Model(512, 2, 311); r = m.r; a = 0.62; o = (-0.05, -0.06)               # a freighter broken in two
    U = lambda x, y: (o[0] + x * math.cos(a) - y * math.sin(a), o[1] + x * math.sin(a) + y * math.cos(a))
    lx = lambda x, y: rot(x - o[0], y - o[1], a)
    d1 = lambda x, y: 0.05 + 0.20 * np.sqrt(np.clip(1 - ((lx(x, y)[1] + 0.01) / 0.20) ** 2, 0, 1)) + 0.10 * (lx(x, y)[0] + 0.4)
    furrow = np.exp(-(rot(m.X - o[0], m.Y - o[1], a)[1] / 0.15) ** 2) * sat(-rot(m.X - o[0], m.Y - o[1], a)[0], 0.3, 0.9)
    hull(m, [U(-0.72, -0.10), U(-0.62, -0.17), U(-0.10, -0.19), U(-0.02, -0.08), U(-0.07, 0.05), U(-0.01, 0.17), U(-0.60, 0.17), U(-0.73, 0.09)], d1, "#8b8880", 10, 0.03, gloss=0.25, dirt=0.8)
    for x in np.arange(-0.03, 0.20, 0.055):       # bare frames where it broke
        m.tube([U(x + 0.012 * math.sin(2 * t), 0.17 * math.sin(t)) for t in np.linspace(-1.5, 1.5, 11)], 0.010, [0.03 + 0.17 * math.cos(t) * r.uniform(0.7, 1) for t in np.linspace(-1.5, 1.5, 11)], "#5b5751", dirt=0.6, gloss=0.3)
    m.tube([U(-0.05, 0.02), U(0.12, 0.03), U(0.22, 0.10)], 0.016, 0.08, "#47433f", dirt=0.6)
    b = 0.35; V = lambda x, y: U(0.42 + x * math.cos(b) - y * math.sin(b), 0.10 + x * math.sin(b) + y * math.cos(b))
    q0 = V(0, 0); d2 = lambda x, y: 0.03 + 0.17 * np.sqrt(np.clip(1 - (rot(x - q0[0], y - q0[1], a + b)[1] / 0.20) ** 2, 0, 1)) - 0.12 * rot(x - q0[0], y - q0[1], a + b)[0]
    hull(m, [V(-0.18, -0.17), V(0.10, -0.15), V(0.28, -0.05), V(0.30, 0.05), V(0.12, 0.15), V(-0.16, 0.16), V(-0.12, 0.02)], d2, "#949087", 20, 0.03, gloss=0.25, dirt=0.8)
    for y in (-0.055, 0.0, 0.055): m.box(*V(0.215, y), 0.014, 0.019, 0.16, "#15181b", a=a + b, gloss=0.9, dirt=0.2)
    for x in np.arange(-0.6, -0.1, 0.11): m.groove([U(x, -0.17), U(x + 0.01, 0.17)], 0.005, 0.006, 0.45)
    for y in (-0.10, -0.03, 0.055): m.groove([U(-0.66, y), U(-0.05, y)], 0.004, 0.005, 0.4)
    for i in range(3): m.box(*U(-0.50 + i * 0.14, -0.065), 0.045, 0.024, 0.28, ("#6b4a34", "#77746c", "#66635d")[i], a=a, bev=0.008, dirt=0.7)
    for s in (-1, 1):                             # engines
        m.tube([U(-0.84, s * 0.115), U(-0.62, s * 0.12)], 0.060, 0.11, "#4c4945", rad2=0.066, gloss=0.35, dirt=0.6)
        m.box(*U(-0.855, s * 0.115), 0.018, 0.045, 0.14, "#161413", a=a, bev=0.004)
    hull(m, [U(-0.48, 0.17), U(-0.20, 0.18), U(-0.30, 0.46), U(-0.44, 0.50)], lambda x, y: 0.10 - 0.12 * (lx(x, y)[1] - 0.17), "#7f7b73", 30, 0.03, gloss=0.25, dirt=0.8)
    for i in range(60):
        t = r.uniform(-0.2, 0.95); x, y = U(t * 0.85, r.normal(0.05, 0.16)); q = r.uniform(0.008, 0.040)
        if math.hypot(x, y) < 0.88: scrap(m, jag(r, x, y, q, int(r.integers(4, 7)), 0, 1, r.uniform(0.4, 1)), 0.02 + 0.3 * q, ("#86827a", "#55514c", "#6b4a38")[r.integers(0, 3)], r, 0.3)
    m.stones(350, 0.005, 0.018, 0.4 * np.clip(blur(m.M, 30) * 1.5, 0, 1), ("#4c4640", "#78716a"))
    m.bury(0.030 + 0.020 * m.nz(5, 2, 12, 1.2), 0.012)
    m.weather(edge=0.45, low=0.7, streak=0.25); al = scorch(m, *U(-0.05, 0.03), 0.80, 9, 0.62, 1.25, 0.55, a)
    m.finish("wreck1", alpha=np.maximum(al, 0.35 * furrow * (np.hypot(m.X, m.Y) < 0.95)), expo=0.60)


def wreck2():
    m = Model(512, 2, 312); r = m.r; c = (-0.10, -0.10)                          # a Meridian disc ship, nose buried, still a little alive
    X, Y = m.X - c[0], m.Y - c[1]; u, v = rot(X, Y, 2.3)
    d = np.hypot(u / 1.12, v / 0.86); th = np.arctan2(v, u)
    edge = 0.60 + 0.012 * m.nz(1, 3, 30, 1.0); bite = np.hypot(u - 0.50, v - 0.34) - 0.24 - 0.05 * m.nz(2, 3, 40, 1.1)
    sd = np.maximum(d - edge, -bite); z = 0.10 + 0.24 * np.sqrt(np.clip(1 - (d / 0.62) ** 2, 0, 1)) - 0.16 * (u + 0.2); w = (slice(None), slice(None))
    m.lay(w, sd - 0.004, np.maximum(z - 0.07, 0.008).astype(F), "#191512", bev=0, dirt=0.3)
    for i in range(26):                           # ribs under the skin, bare in the bite
        a = i * 0.2417; p = [(c[0] + math.cos(2.3) * q * 1.12 * math.cos(a) - math.sin(2.3) * q * 0.86 * math.sin(a), c[1] + math.sin(2.3) * q * 1.12 * math.cos(a) + math.cos(2.3) * q * 0.86 * math.sin(a)) for q in np.linspace(0.2, 0.585, 5)]
        zz = [max(0.02, 0.06 + 0.24 * math.sqrt(1 - (q / 0.62) ** 2) - 0.16 * (q * 1.12 * math.cos(a) + 0.2)) for q in np.linspace(0.2, 0.585, 5)]; m.tube(p, 0.008, zz, "#5a4632", dirt=0.5, gloss=0.4)
    petal = 0.5 + 0.5 * np.cos(th * 11 + 7 * d); holes = sat(m.nz(3, 4, 40, 1.1), 1.35, 1.45) * (d > 0.25)
    skin = mix(C("#4d3d2e"), C("#77654f"), smooth(0.3, 0.7, petal)) * (0.85 + 0.25 * m.grime)
    skin = mix(skin, C("#b0a48e"), smooth(0.40, 0.42, d) * (1 - smooth(0.52, 0.54, d)) * 0.75)
    m.lay(w, np.maximum(sd, (holes - 0.5) * 0.05), np.maximum(z - 0.010 * np.exp(-(petal / 0.10) ** 2), 0.012).astype(F), skin.astype(F), bev=0.014, gloss=0.35, dirt=0.6)
    for q in (0.18, 0.40, 0.53):
        s = np.exp(-((d - q) / 0.004) ** 2) * (sd < 0); m.H -= (0.012 * s).astype(F); m.A *= (1 - 0.6 * s).astype(F)
    w2 = m.win(c[0] - 0.2, c[1] - 0.2, c[0] + 0.2, c[1] + 0.2); e = d[w2]
    m.lay(w2, e - 0.13, (z[w2] + 0.05 * np.sqrt(np.clip(1 - (e / 0.13) ** 2, 0, 1))).astype(F), "#1c1a1a", bev=0.01, gloss=0.9, dirt=0.15)
    for i in range(34):
        a = r.normal(2.75, 0.55); q = r.uniform(0.55, 0.92); x, y = c[0] + q * math.cos(a + 0.2), c[1] + q * math.sin(a + 0.2)
        if max(abs(x), abs(y)) < 0.9: scrap(m, jag(r, x, y, r.uniform(0.010, 0.045), 6, a, 1, r.uniform(0.4, 1)), 0.03, ("#6b5a46", "#a79b86", "#3a3029")[r.integers(0, 3)], r, 0.3)
    m.stones(420, 0.005, 0.022, 0.6 * np.clip(blur(m.M, 24) * 1.4, 0, 1) * (np.hypot(m.X, m.Y) < 0.92), ("#4c4640", "#78716a"))
    m.bury(0.055 + 0.030 * m.nz(5, 2, 12, 1.2), 0.014); m.weather(edge=0.4, low=0.7, streak=0.25)
    for i in range(9):
        a = i * 0.698 + 0.3; x, y = c[0] + math.cos(2.3) * 0.53 * math.cos(a) - math.sin(2.3) * 0.41 * math.sin(a), c[1] + math.sin(2.3) * 0.53 * math.cos(a) + math.cos(2.3) * 0.41 * math.sin(a)
        if i in (1, 2, 6): m.lamp(x, y, 0.007, AMBER, 0.8, 3)
    m.finish("wreck2", alpha=scorch(m, c[0] - 0.05, c[1] + 0.05, 0.92, 9, 0.5))


# ---------------------------------------------------------------- outposts
WHITE, GREY, DARK, ORANGE = "#b4b2ab", "#77767a", "#2d2e31", "#a35a2c"


def solar(m, cx, cy, hw, hh, a, z=0.07, nx=6, ny=3):
    m.box(cx, cy, hw, hh, z, "#8d8d8c", a=a, bev=0.003, dirt=0.4)
    for i in range(nx):
        for j in range(ny):
            p = move([(-hw + (2 * i + 1) * hw / nx, -hh + (2 * j + 1) * hh / ny)], cx, cy, a)[0]
            m.box(*p, hw / nx * 0.90, hh / ny * 0.90, z + 0.003, mix(C("#141a2c"), C("#1e2a44"), F(m.r.random())), a=a, r=0, bev=0.0, gloss=0.9, dirt=0.25)


def habitat(m, x, y, q, col=WHITE, ribs=10, rise=0.75, lights=True):
    m.disc(x, y, q * 1.10, 0.03, "#6a675f", bev=0.012, dirt=0.9); m.dome(x, y, q, 0.03, q * rise, col, gloss=0.2, dirt=0.6)
    for i in range(ribs):
        a = i * 6.2832 / ribs; m.groove([(x + q * 0.24 * math.cos(a), y + q * 0.24 * math.sin(a)), (x + q * 0.97 * math.cos(a), y + q * 0.97 * math.sin(a))], 0.0045, 0.006, 0.45)
    m.groove(ngon(x, y, q * 0.68, 40), 0.004, 0.005, 0.4, True)
    m.disc(x, y, q * 0.24, 0.03 + q * rise + 0.008, GREY, bev=0.008, dirt=0.4); m.disc(x, y, q * 0.15, 0.03 + q * rise + 0.014, "#1c2a2e", bev=0.004, gloss=0.9, dirt=0.1)
    if lights:
        for a in (0.4, 2.5, 4.6): m.lamp(x + q * 0.83 * math.cos(a), y + q * 0.83 * math.sin(a), 0.0055, TEAL, 0.8, 3)


def corridor(m, a, b, q=0.032):
    m.tube([a, b], q, 0.03, "#94938e", dirt=0.6, gloss=0.2); L = math.dist(a, b)
    for t in np.arange(0.03, L, 0.035) / L:
        x, y = a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t; n = ((b[1] - a[1]) / L * q, -(b[0] - a[0]) / L * q); m.groove([(x - n[0], y - n[1]), (x + n[0], y + n[1])], 0.004, 0.005, 0.4)


def crates(m, x, y, n, spread, a=0.0):
    for _ in range(n):
        p = move([(m.r.uniform(-spread, spread), m.r.uniform(-spread, spread))], x, y, a)[0]; m.box(*p, m.r.uniform(0.014, 0.028), 0.014, m.r.uniform(0.03, 0.06), (WHITE, GREY, ORANGE, "#4f5a4e", "#8a8779")[m.r.integers(0, 5)], a=a + m.r.choice([0, 1.5708]) + m.r.normal(0, 0.05), bev=0.003, dirt=0.6)


def tracks(m, pts, k=0.30, gauge=0.022):
    """Wheel marks in the soil, returned as alpha."""
    out = np.zeros_like(m.X); s = 0
    for (ax, ay), (bx, by) in zip(pts, pts[1:]):
        ex, ey = bx - ax, by - ay; L = math.hypot(ex, ey); t = ((m.X - ax) * ex + (m.Y - ay) * ey) / L; d = ((m.X - ax) * ey - (m.Y - ay) * ex) / L
        on = (t > -0.004) & (t < L + 0.004); tread = 0.7 + 0.3 * np.sin((t + s) * 420); s += L
        out = np.maximum(out, on * tread * (1 - smooth(0.005, 0.009, np.abs(np.abs(d) - gauge))))
    return k * out * np.clip(0.75 + 0.3 * m.nz(77, 3, 40, 1), 0, 1) * (np.maximum(np.abs(m.X), np.abs(m.Y)) < 0.96)


def curve_(p, n=30):
    """Smooth path through control points."""
    t = np.linspace(0, len(p) - 1, n); i = np.minimum(t.astype(int), len(p) - 2); f = t - i; P = np.array(p); g = lambda j: P[np.clip(j, 0, len(p) - 1)]
    a, b, c, d = g(i - 1), g(i), g(i + 1), g(i + 2); f = f[:, None]
    return [tuple(v) for v in 0.5 * (2 * b + (c - a) * f + (2 * a - 5 * b + 4 * c - d) * f * f + (3 * b - a - 3 * c + d) * f ** 3)]


def trodden(m, name, marks, k=0.30, **kw):
    """Outposts stand on ground darkened by boots and wheels."""
    near = np.clip(blur(m.M, 0.05 / m.px) * 1.5, 0, 1) * np.clip(0.7 + 0.5 * m.nz(78, 3, 60, 1.1), 0, 1)
    al = m.M + (1 - m.M) * np.clip(k * near + (0 if marks is None else marks), 0, 0.7)
    m.A = mix(C("#2b2621") * np.ones_like(m.A), m.A, (m.M > 0.5).astype(F)).astype(F); m.finish(name, alpha=al, **kw)


def camp():
    m = Model(512, 2, 321)
    A, B, D, E = (-0.28, -0.18), (0.16, -0.34), (0.06, 0.16), (-0.42, 0.24)
    for p, q in ((A, B), (A, D), (B, D), (A, E)): corridor(m, p, q)
    habitat(m, *A, 0.215, ribs=12); habitat(m, *B, 0.145); habitat(m, *D, 0.155); habitat(m, *E, 0.125, "#a7a59c")
    m.box(D[0] + 0.175, D[1] + 0.03, 0.045, 0.040, 0.10, GREY, bev=0.006); m.box(D[0] + 0.222, D[1] + 0.03, 0.010, 0.030, 0.085, ORANGE, bev=0.003)
    for i in range(3): solar(m, 0.52, -0.50 + i * 0.17, 0.155, 0.055, -0.12)
    for i in range(2): solar(m, -0.52 + i * 0.36, -0.62, 0.150, 0.055, 0.06)
    for i in range(3): m.tube([(-0.72 + i * 0.075, -0.12), (-0.72 + i * 0.075, 0.03)], 0.030, 0.035, "#a19f97", dirt=0.6, gloss=0.3)
    m.box(-0.12, 0.44, 0.085, 0.052, 0.10, "#8b8983", a=0.15, bev=0.008); solar(m, -0.12, 0.44, 0.055, 0.032, 0.15, 0.108, 4, 2)
    m.disc(0.46, 0.10, 0.075, 0.10, "#a5a39c", bev=0.02, gloss=0.3); m.disc(0.46, 0.10, 0.058, 0.075, "#7f7e79", bev=0, under=True); m.tube([(0.46, 0.10), (0.485, 0.07)], 0.006, 0.12, DARK)
    m.tube([(0.30, 0.36), (0.33, 0.37)], 0.006, 0.36, GREY); m.disc(0.30, 0.36, 0.018, 0.05, DARK)
    crates(m, 0.20, 0.46, 12, 0.085, 0.2); crates(m, -0.60, 0.42, 7, 0.06, 0.6)
    m.tube(curve_([(-0.52, -0.56), (-0.44, -0.42), (-0.36, -0.36)], 12), 0.006, 0.006, DARK); m.tube(curve_([(0.40, -0.30), (0.34, -0.26), (0.28, -0.32)], 12), 0.006, 0.006, DARK)
    m.lamp(0.30, 0.36, 0.007, "#ff5040", 0.8, 3); m.lamp(D[0] + 0.222, D[1] + 0.03, 0.006, TEAL, 0.8, 3)
    mk = np.maximum(tracks(m, curve_([(0.33, 0.19), (0.42, 0.34), (0.30, 0.62), (0.45, 0.93)], 26)), tracks(m, curve_([(0.33, 0.19), (0.62, 0.30), (0.93, 0.18)], 20)))
    m.weather(edge=0.30, low=0.6); trodden(m, "camp", mk)


def mine():
    m = Model(512, 2, 322); r = m.r; c = (-0.22, -0.16)
    d = np.hypot(m.X - c[0], m.Y - c[1]) + 0.012 * m.nz(1, 3, 30, 1.0)
    berm = np.exp(-((d - 0.36) / 0.055) ** 2); w = (slice(None), slice(None))
    m.lay(w, d - 0.45, (0.11 * berm + 0.009 * m.nz(2, 6, 90, 1.6) * sat(berm, 0, 0.3)).astype(F), mix(C("#4a4037"), C("#665a4d"), sat(m.nz(3, 4, 60, 1), -1, 1)), bev=0, dirt=0.6)
    m.lay(w, d - 0.315, np.zeros_like(d) + F(0.004), "#2a2521", bev=0, under=True, dirt=0.3)
    for q, z in ((0.25, 0.0), (0.18, 0.0)): m.A *= np.where((d < q) & (m.H < 0.02), F(0.62), F(1))
    m.M = np.minimum(m.M, 1 - smooth(0.40, 0.46, d + 0.012 * m.nz(4, 10, 90, 0.8)))
    for a in (0.785, 2.356, 3.927, 5.498):       # derrick
        p, q = (c[0] + 0.30 * math.cos(a), c[1] + 0.30 * math.sin(a)), (c[0] + 0.05 * math.cos(a), c[1] + 0.05 * math.sin(a))
        m.box(*p, 0.030, 0.030, 0.05, GREY, a=a, bev=0.005); m.tube([p, q], 0.013, [0.07, 0.40], "#a5702f", dirt=0.6, gloss=0.2)
    for z, t in ((0.15, 0.24), (0.25, 0.16), (0.34, 0.095)):
        p = ngon(*c, t, 4, 0.785); [m.tube([p[i], p[(i + 1) % 4]], 0.007, z, "#8a5f2c", dirt=0.6) for i in range(4)]
    m.box(*c, 0.055, 0.055, 0.42, GREY, bev=0.008); m.disc(*c, 0.030, 0.44, DARK, bev=0.005); m.disc(*c, 0.014, 0.45, "#8f8d88", bev=0.004)
    a, b = (c[0] + 0.24, c[1] + 0.13), (0.42, 0.30)                              # conveyor to the ore heap
    m.tube([a, b], 0.030, [0.06, 0.20], "#55534f", flat=0.25, dirt=0.6); L = math.dist(a, b)
    for t in np.arange(0.02, L, 0.022) / L: m.disc(a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, 0.013, 0.085 + 0.14 * t, "#6d5540", bev=0.008)
    e = np.hypot(m.X - 0.52, m.Y - 0.38) + 0.010 * m.nz(5, 4, 40, 1); m.lay(w, e - 0.23, (0.20 * np.clip(1 - e / 0.23, 0, 1) + 0.003 * m.nz(6, 20, 120, 1.0)).astype(F), mix(C("#4d3b30"), C("#7a5f4a"), sat(m.nz(7, 10, 120, 0.6), -1, 1)), bev=0, dirt=0.2)
    m.stones(260, 0.005, 0.020, np.clip(1.25 - e / 0.23, 0, 1) * (e < 0.27) + 0.25 * berm, ("#4b3a30", "#8a6d55"), flat=0.7)
    for i in range(3): m.disc(0.44 + 0.135 * i * 0.9, -0.52 + 0.10 * i, 0.075, 0.17, "#a09d95", bev=0.03, gloss=0.3, dirt=0.7); m.disc(0.44 + 0.135 * i * 0.9, -0.52 + 0.10 * i, 0.020, 0.185, DARK, bev=0.004)
    m.tube([(0.44, -0.52), (0.565, -0.42), (0.683, -0.32)], 0.010, 0.17, "#6a6864"); m.tube([(0.44, -0.45), (0.30, -0.36), (0.08, -0.22)], 0.012, 0.02, "#6a6864", dirt=0.6)
    m.box(-0.45, 0.50, 0.15, 0.070, 0.13, WHITE, a=0.08, bev=0.010); m.box(-0.20, 0.55, 0.070, 0.055, 0.10, "#8e8c86", a=0.08, bev=0.008)
    for i in range(5): m.groove(move([(-0.12 + i * 0.06, -0.07), (-0.12 + i * 0.06, 0.07)], -0.45, 0.50, 0.08), 0.004, 0.005, 0.4)
    solar(m, 0.06, 0.70, 0.16, 0.05, 0.05); crates(m, -0.02, 0.46, 9, 0.06, 0.1)
    for p in ngon(*c, 0.055, 4, 0): m.lamp(*p, 0.006, AMBER, 0.9, 3)
    m.lamp(-0.30, 0.50, 0.006, TEAL, 0.9, 3)
    mk = np.maximum(tracks(m, curve_([(0.16, 0.44), (0.05, 0.30), (0.10, 0.10), (0.30, -0.10), (0.62, -0.12), (0.94, -0.02)], 40)), tracks(m, curve_([(0.20, 0.56), (0.32, 0.72), (0.70, 0.76), (0.92, 0.66)], 26)))
    m.weather(edge=0.35, low=0.7); trodden(m, "mine", mk, 0.38)


def lab():
    m = Model(512, 2, 323); c = (-0.14, -0.10); R = 0.175
    cent = [c] + [(c[0] + 1.96 * R * 0.93 * math.cos(a), c[1] + 1.96 * R * 0.93 * math.sin(a)) for a in (-0.52, 0.524, 1.571, 2.618, 4.712)]
    for i, p in enumerate(cent[1:]): corridor(m, c, p, 0.045)
    for i, p in enumerate(cent):
        z = (0.24, 0.15, 0.17, 0.15, 0.19, 0.16)[i]; m.poly(ngon(*p, R, 6, 0), 0.03, "#6a675f", bev=0.012, dirt=0.9); m.poly(ngon(*p, R * 0.90, 6, 0), z, (WHITE, "#a9a8a2")[i % 2], bev=0.030, dirt=0.5, gloss=0.2)
        for q in ngon(*p, R * 0.86, 6, 0): m.groove([(p[0] + (q[0] - p[0]) * 0.55, p[1] + (q[1] - p[1]) * 0.55), q], 0.0045, 0.005, 0.45)
        m.groove(ngon(*p, R * 0.50, 6, 0), 0.0045, 0.005, 0.45, True)
    p = cent[2]; m.poly(ngon(*p, R * 0.70, 6, 0), 0.20, "#26352b", bev=0.02, gloss=1.0, dirt=0.05)          # greenhouse
    for i in range(-3, 4): m.tube([(p[0] - 0.09, p[1] + i * 0.028), (p[0] + 0.09, p[1] + i * 0.028)], 0.004, 0.205, "#8f8f8a")
    for i in range(24): m.lamp(p[0] + m.r.uniform(-0.09, 0.09), p[1] + m.r.uniform(-0.09, 0.09), 0.006, "#7a9a5a", 0.10, 2)
    p = cent[0]; m.disc(*p, 0.095, 0.30, "#a19f98", bev=0.02); m.dome(*p, 0.080, 0.29, 0.06, "#1d2a30", gloss=1.0, dirt=0.05); m.disc(*p, 0.030, 0.36, GREY, bev=0.01)
    p = cent[4]; m.disc(p[0] - 0.01, p[1], 0.105, 0.27, "#b3b1aa", bev=0.02, dirt=0.4)                       # dish
    w = m.win(p[0] - 0.12, p[1] - 0.12, p[0] + 0.12, p[1] + 0.12); e = np.hypot(m.X[w] - p[0] + 0.01, m.Y[w] - p[1]); m.H[w] = np.where(e < 0.095, 0.20 + 0.055 * (e / 0.095) ** 2, m.H[w]).astype(F)
    m.disc(p[0] - 0.01, p[1], 0.014, 0.30, DARK, bev=0.004); [m.tube([(p[0] - 0.01, p[1]), (p[0] - 0.01 + 0.095 * math.cos(a), p[1] + 0.095 * math.sin(a))], 0.0035, [0.30, 0.265], GREY) for a in (0.5, 2.6, 4.7)]
    p = cent[1]; [m.box(p[0] - 0.05 + 0.05 * i, p[1], 0.016, 0.055, 0.175, "#55565a", bev=0.004) for i in range(3)]
    p = cent[3]; m.box(*p, 0.055, 0.055, 0.19, GREY, bev=0.008); m.disc(*p, 0.040, 0.18, DARK, bev=0, under=True); [m.box(*p, 0.038, 0.005, 0.187, "#6b6b6d", a=i * 1.047) for i in range(3)]
    for i in range(7):                            # instruments set out on the ground
        a = 0.25 + i * 0.20; x, y = c[0] + 0.86 * math.cos(a), c[1] + 0.84 * math.sin(a); m.disc(x, y, 0.016, 0.03, WHITE, bev=0.005); m.tube([(x, y), (x + 0.004, y)], 0.004, 0.12, GREY); m.lamp(x, y, 0.004, TEAL, 0.7, 3)
    solar(m, -0.66, 0.44, 0.15, 0.05, 0.5); solar(m, -0.58, 0.58, 0.15, 0.05, 0.5); crates(m, 0.34, -0.55, 8, 0.06, 0.3)
    for i, q in enumerate(cent):
        for a in (0.523, 3.665): m.lamp(q[0] + R * 0.70 * math.cos(a), q[1] + R * 0.70 * math.sin(a), 0.0055, TEAL, 0.8, 3)
    m.weather(edge=0.28, low=0.5, dirt="#77716a"); trodden(m, "lab", tracks(m, curve_([(0.28, -0.46), (0.52, -0.30), (0.62, 0.05), (0.90, 0.20)], 30)))


def pad():
    m = Model(512, 2, 324)
    m.poly(ngon(0, 0, 0.90, 8, 0.3927), 0.030, "#4a4845", bev=0.012, dirt=0.8); m.poly(ngon(0, 0, 0.84, 8, 0.3927), 0.045, "#5f5e5b", bev=0.006, dirt=0.7)
    for i in range(-5, 6):
        for p in ([(i * 0.155, -0.8), (i * 0.155, 0.8)], [(-0.8, i * 0.155), (0.8, i * 0.155)]): m.groove(p, 0.005, 0.005, 0.35)
    v = m.nz(1, 6, 60, 0.6); box = (-0.9, -0.9, 0.9, 0.9)
    ring = lambda q, t: (lambda x, y: np.abs(np.hypot(x, y) - q) - t + 0.006 * np.maximum(v[m.win(*box)], 0.6) - 0.0036)
    m.paint(ring(0.62, 0.016), box, "#b9b4a4", 0.75); m.paint(ring(0.20, 0.010), box, "#b9b4a4", 0.65)
    for a in (0, 1.5708, 3.1416, 4.7124):
        m.paint(lambda x, y, a=a: np.maximum(np.abs(rot(x, y, a)[1]) - 0.012, np.abs(rot(x, y, a)[0] - 0.40) - 0.12) + 0.004 * np.maximum(v[m.win(*box)], 0.6), box, "#b88a3a", 0.75)
    d = np.hypot(m.X, m.Y); th = np.arctan2(m.Y, m.X)
    blast = np.exp(-(d / 0.34) ** 2) * (0.75 + 0.25 * np.tanh(noise(m.n, 9, 2, 30, 1.0) + np.cos(th * 9 + 2 * m.grime))); m.A = mix(m.A, C("#1d1b1a"), np.clip(0.8 * blast, 0, 0.85))
    for i, (x, y) in enumerate(ngon(0, 0, 0.835, 8, 0.3927)): m.box(x, y, 0.030, 0.030, 0.085, GREY, a=0.3927 + i * 0.7854, bev=0.006); m.lamp(x, y, 0.010, TEAL if i % 2 else AMBER, 0.9, 3)
    for i in range(24):
        a = i * 0.2618 + 0.13; m.disc(0.715 * math.cos(a), 0.715 * math.sin(a), 0.009, 0.052, DARK, bev=0.003); m.lamp(0.715 * math.cos(a), 0.715 * math.sin(a), 0.0045, "#d8f0ff", 0.55, 3)
    m.box(0.0, -0.80, 0.10, 0.045, 0.11, WHITE, bev=0.008); m.tube([(0.10, -0.80), (0.28, -0.79), (0.36, -0.70)], 0.012, 0.055, DARK)
    m.H += (0.0009 * m.nz(4, 10, 100, 1.3) * (m.M > 0.5)).astype(F)
    m.weather(edge=0.35, low=0.6, streak=0.22); drift = sat(m.nz(5, 3, 40, 1.4) + 1.5 * (d - 0.75), 0.6, 1.8); m.A = mix(m.A, C("#6f665b"), 0.55 * drift)
    trodden(m, "pad", None, 0.25)


# ---------------------------------------------------------------- the player's gear, nose up
def rover():
    m = Model(128, 8, 331)
    for s in (-1, 1):
        for y in (-0.52, 0.02, 0.54):
            m.box(s * 0.36, y, 0.10, 0.022, 0.12, "#55555a", bev=0.01)
            m.box(s * 0.485, y, 0.085, 0.165, 0.24, "#29282a", r=0.04, bev=0.05, dirt=0.9)
            for i in range(-5, 6): m.box(s * 0.485, y + i * 0.029, 0.078, 0.006, 0.250 - 0.010 * abs(i) ** 1.5, "#4b4a4b", bev=0.004, dirt=0.9)
        m.tube([(s * 0.34, -0.56), (s * 0.34, 0.58)], 0.022, 0.13, "#77767a")
    m.poly([(-0.30, -0.44), (-0.22, -0.72), (0.22, -0.72), (0.30, -0.44), (0.31, 0.62), (0.24, 0.74), (-0.24, 0.74), (-0.31, 0.62)], 0.34, "#b9b7b0", bev=0.09, gloss=0.25, dirt=0.35)
    m.poly([(-0.235, -0.47), (-0.17, -0.655), (0.17, -0.655), (0.235, -0.47), (0.15, -0.40), (-0.15, -0.40)], 0.335, "#10181c", bev=0.03, gloss=1.0, dirt=0.05, under=True)
    m.groove([(0, -0.66), (0, -0.40)], 0.014, -0.012, 0.0); m.box(0, -0.53, 0.008, 0.125, 0.35, "#8e8d88", bev=0.004)
    m.box(0, -0.16, 0.155, 0.150, 0.375, "#a9a7a0", r=0.03, bev=0.02); m.disc(0, -0.16, 0.085, 0.395, "#7b7a78", bev=0.015); m.disc(0, -0.16, 0.055, 0.40, "#4c4d50", bev=0.01)
    solar(m, 0.0, 0.28, 0.215, 0.185, 0.0, 0.37, 6, 4)
    m.box(0, 0.60, 0.20, 0.075, 0.37, "#6a6a6c", bev=0.012); [m.box(0, 0.55 + i * 0.024, 0.18, 0.006, 0.380, "#a3a29c", bev=0.003) for i in range(5)]
    for s in (-1, 1):
        m.box(s * 0.265, -0.10, 0.020, 0.20, 0.33, "#a85f30", bev=0.008); m.box(s * 0.285, 0.30, 0.016, 0.17, 0.30, "#56565a", bev=0.006)
        m.box(s * 0.15, -0.735, 0.045, 0.018, 0.22, "#d5dede", bev=0.006); m.lamp(s * 0.15, -0.735, 0.026, "#e8f6ff", 0.75, 2.2)
        m.lamp(s * 0.20, 0.735, 0.016, "#ff4030", 0.6, 2.2); m.lamp(s * 0.265, -0.33, 0.010, TEAL, 0.9, 2.5)
    m.disc(0.20, 0.00, 0.050, 0.42, "#b9b7b0", bev=0.02); m.disc(0.20, 0.00, 0.032, 0.40, "#8b8a86", bev=0, under=True); m.tube([(-0.20, 0.02), (-0.20, -0.02)], 0.010, 0.50, "#4a4a4c")
    for y in (-0.33, 0.06, 0.50): m.groove([(-0.29, y), (0.29, y)], 0.008, 0.008, 0.4)
    m.weather(edge=0.35, low=0.5, streak=0.15); m.finish("rover", elev=52, expo=0.66)


def suit(name, step):
    """step -1..1: which leg is forward; arms swing against the legs."""
    def f():
        m = Model(64, 8, 335); c = "#b9b6ae"; o = 0.03
        for s in (-1, 1):
            k = s * step; m.tube([(s * 0.125, o + 0.05), (s * 0.135, o + 0.03 - 0.16 * k), (s * 0.135, o + 0.05 - 0.26 * k)], 0.095, [0.20, 0.17, 0.05], c, rad2=0.080, dirt=0.5)
            y = o + 0.03 - 0.32 * k; m.box(s * 0.135, y, 0.075, 0.115, 0.11, "#55534f", r=0.06, bev=0.05, dirt=0.8)
            k = -k; m.tube([(s * 0.29, o + 0.02), (s * 0.385, o + 0.01 - 0.07 * k), (s * 0.355, o - 0.09 - 0.15 * k)], 0.098, [0.42, 0.34, 0.30], c, rad2=0.066, dirt=0.4)
            m.disc(s * 0.350, o - 0.12 - 0.16 * k, 0.062, 0.36, "#5a5752", bev=0.05); m.tube([(s * 0.335, o + 0.015 - 0.03 * k), (s * 0.370, o + 0.012 - 0.05 * k)], 0.092, 0.36, "#a85f30", flat=0.95, dirt=0.4)
        m.box(0, o + 0.03, 0.27, 0.150, 0.50, c, r=0.13, bev=0.12, dirt=0.4)
        m.box(0, o + 0.235, 0.215, 0.135, 0.56, "#a3a19a", r=0.05, bev=0.05, dirt=0.4); m.box(0, o + 0.235, 0.075, 0.095, 0.59, "#6b6a69", r=0.02, bev=0.02)
        for s in (-1, 1): m.box(s * 0.145, o + 0.235, 0.035, 0.100, 0.585, "#85837e", r=0.03, bev=0.025); m.lamp(s * 0.145, o + 0.155, 0.018, TEAL, 0.8, 2)
        m.dome(0, o - 0.055, 0.175, 0.50, 0.20, "#c6c4bd", gloss=0.4, dirt=0.15)
        w = m.win(-0.2, -0.3, 0.2, 0.2); X, Y = m.X[w], m.Y[w] - o + 0.055; d = np.hypot(X, Y); vis = np.maximum(d - 0.155, Y + 0.030 + 0.6 * X * X)
        m.lay(w, vis, (0.505 + 0.20 * np.sqrt(np.clip(1 - (d / 0.175) ** 2, 0, 1))).astype(F), "#2a1f10", bev=0, gloss=1.0, dirt=0.0)
        m.A[(slice(None),) + w] = mix(m.A[(slice(None),) + w], C("#8d6a2e"), 0.6 * np.exp(-((Y + 0.105) / 0.022) ** 2) * (vis < 0) * (np.abs(X) < 0.10))
        m.box(0.165, o - 0.05, 0.020, 0.045, 0.62, "#4c4b4b", bev=0.01); m.lamp(0.165, o - 0.09, 0.014, "#f0f8ff", 0.8, 2)
        m.weather(edge=0.3, low=0.35); m.finish(name, elev=52, expo=0.66, reach=0.72)
    return f


def feet(m, pts, z, col, pad_="#5d5c5b"):
    for x, y, bx, by in pts:
        m.disc(x, y, 0.082, 0.035, pad_, bev=0.02, dirt=0.9); m.disc(x, y, 0.045, 0.060, col, bev=0.02)
        for s in (-1, 1): m.tube([(x, y), (bx - s * by * 0.18, by + s * bx * 0.18)], 0.011, [0.06, z], "#6c6b6a", dirt=0.5)
        m.tube([(x, y), (bx, by)], 0.022, [0.06, z], col, dirt=0.5)


def lander_human():
    m = Model(256, 4, 341)
    feet(m, [(s * 0.60, y, s * 0.30, y * 0.55) for s in (-1, 1) for y in (-0.50, 0.58)], 0.22, "#8f8e8a")
    for s in (-1, 1):
        for y in (-0.16, 0.30): m.tube([(s * 0.36, y - 0.08), (s * 0.36, y + 0.12)], 0.095, 0.17, "#8b8983", gloss=0.3, dirt=0.5); m.box(s * 0.36, y + 0.21, 0.065, 0.025, 0.20, "#232325", bev=0.01); m.box(s * 0.36, y - 0.02, 0.085, 0.010, 0.272, "#a85f30", bev=0.003)
    m.poly([(-0.20, -0.62), (0.20, -0.62), (0.31, -0.40), (0.33, 0.34), (0.22, 0.56), (-0.22, 0.56), (-0.33, 0.34), (-0.31, -0.40)], 0.36, WHITE, bev=0.07, gloss=0.25, dirt=0.35)
    m.poly([(-0.155, -0.60), (0.155, -0.60), (0.235, -0.42), (0.12, -0.36), (-0.12, -0.36), (-0.235, -0.42)], 0.35, "#10191d", bev=0.02, gloss=1.0, dirt=0.05, under=True)
    for x in (-0.075, 0.075): m.box(x, -0.48, 0.006, 0.12, 0.365, "#93928d", bev=0.002)
    m.box(0, -0.05, 0.19, 0.22, 0.40, "#a3a19b", r=0.03, bev=0.02); m.disc(0, -0.05, 0.115, 0.425, "#77767a", bev=0.015); m.disc(0, -0.05, 0.085, 0.43, "#b1afa8", bev=0.012)
    for i in range(8): m.groove([(0, -0.05), (0.083 * math.cos(i * 0.785), -0.05 + 0.083 * math.sin(i * 0.785))], 0.005, 0.006, 0.4)
    m.box(0, 0.36, 0.16, 0.12, 0.39, "#4d4e52", bev=0.012); [m.box(0, 0.28 + i * 0.032, 0.145, 0.009, 0.402, "#8f8e8a", bev=0.004) for i in range(6)]
    for s in (-1, 1):
        solar(m, s * 0.255, 0.05, 0.045, 0.20, 0.0, 0.372, 1, 6); m.lamp(s * 0.285, -0.36, 0.011, TEAL, 0.9, 3); m.lamp(s * 0.20, 0.52, 0.010, TEAL, 0.9, 3); m.groove([(s * 0.20, -0.36), (s * 0.20, 0.50)], 0.005, 0.006, 0.4)
    for y in (-0.31, 0.21): m.groove([(-0.32, y), (0.32, y)], 0.005, 0.006, 0.4)
    m.tube([(0.13, -0.24), (0.14, -0.24)], 0.008, 0.52, DARK); m.disc(-0.13, 0.52, 0.05, 0.40, "#b1afa8", bev=0.02)
    m.weather(edge=0.3, low=0.45); m.finish("lander_human", expo=0.64, reach=0.95)


def lander_augmented():
    m = Model(256, 4, 342)                       # a seed: ivory shells over a bronze frame
    feet(m, [(0, -0.72, 0, -0.35), (-0.62, 0.42, -0.30, 0.20), (0.62, 0.42, 0.30, 0.20)], 0.22, "#6b5038", "#43362a")
    for s in (-1, 1):
        arc = curve_([(s * 0.10, -0.55), (s * 0.40, -0.22), (s * 0.46, 0.18), (s * 0.30, 0.52), (s * 0.14, 0.66)], 18); m.tube(arc, 0.052, 0.16, "#5a4531", rad2=0.030, gloss=0.5, dirt=0.4)
        for k in (4, 7, 10, 13): m.tube([arc[k], (s * 0.10, arc[k][1])], 0.020, [0.17, 0.26], "#4a3928", gloss=0.4, dirt=0.4)
        m.tube([(s * 0.34, 0.26), (s * 0.30, 0.50)], 0.085, 0.14, "#4e3c2b", rad2=0.060, gloss=0.5); m.disc(s * 0.295, 0.555, 0.050, 0.15, "#1a1512", bev=0.012); m.lamp(s * 0.295, 0.555, 0.016, AMBER, 0.6, 2.5)
    X, Y = m.X, m.Y; w = (slice(None), slice(None))
    half = 0.27 * np.sqrt(np.clip(1 - ((Y + 0.02) / 0.62) ** 2, 0, 1)) * (1 + 0.25 * Y); q = np.abs(X) / np.maximum(half, 1e-3); sd = (np.abs(X) - half) * 0.9
    z = 0.14 + 0.28 * np.sqrt(np.clip(1 - q * q, 0, 1)) * np.sqrt(np.clip(1 - ((Y + 0.02) / 0.64) ** 2, 0, 1)); m.lay(w, sd, z.astype(F), "#57432f", bev=0.01, gloss=0.5, dirt=0.3)
    seg = np.modf((Y + 0.35 * np.abs(X) + 1) * 7.0)[0]                          # overlapping shells
    shell = np.maximum(sd + 0.018, 0.030 - np.abs(X) * 1.0); m.lay(w, shell, (z + 0.012 + 0.020 * seg).astype(F), (mix(C("#8b806c"), C("#b9ad97"), sat(seg, 0.0, 0.35)) * (0.92 + 0.12 * m.grime)).astype(F), bev=0.008, gloss=0.25, dirt=0.3)
    for i in range(7):
        y = -0.36 + i * 0.13; m.lamp(0, y, 0.008, AMBER, 0.7, 2.5)
    e = np.hypot(X / 0.085, (Y + 0.44) / 0.105); m.lay(w, (e - 1) * 0.085, (0.33 + 0.06 * np.sqrt(np.clip(1 - e * e, 0, 1))).astype(F), "#1d1410", bev=0, gloss=1.0, dirt=0.05)
    m.weather(edge=0.35, low=0.4); m.finish("lander_augmented", expo=0.66)


def lander_synthetic():
    m = Model(256, 4, 343); B = "#26262b"        # exact triangles, no windows
    for i in range(3):
        a = -1.5708 + i * 2.0944; p = (0.70 * math.cos(a), 0.70 * math.sin(a)); q = (0.25 * math.cos(a), 0.25 * math.sin(a))
        m.poly(ngon(*p, 0.085, 3, a), 0.05, "#1c1c20", bev=0.01, dirt=0.7); m.tube([p, q], 0.020, [0.05, 0.22], "#3c3c43", dirt=0.3, gloss=0.4)
    m.poly(ngon(0, 0, 0.62, 3, 1.5708 + 3.14159), 0.16, "#34343a", bev=0.014, gloss=0.45, dirt=0.25)
    m.poly(ngon(0, 0, 0.50, 6, 0.5236), 0.23, B, bev=0.012, gloss=0.55, dirt=0.2)
    m.poly(ngon(0, 0, 0.60, 3, 1.5708), 0.27, "#1e1e23", bev=0.012, gloss=0.6, dirt=0.15)
    m.poly(ngon(0, 0, 0.44, 3, 1.5708 + 3.14159), 0.33, "#2f2f36", bev=0.012, gloss=0.55, dirt=0.15)
    m.poly(ngon(0, 0, 0.26, 3, 1.5708), 0.39, "#19191d", bev=0.012, gloss=0.7, dirt=0.1); m.poly(ngon(0, 0, 0.12, 3, 1.5708 + 3.14159), 0.42, "#3a3a43", bev=0.01, gloss=0.6, dirt=0.1)
    def line(a, b, k=0.10):
        m.groove([a, b], 0.007, 0.006, 0.7)
        for t in np.linspace(0, 1, int(math.dist(a, b) / 0.007) + 1): m.lamp(a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, 0.0035, VIOLET, k, 3)
    p = ngon(0, 0, 0.35, 3, 1.5708 + 3.14159); [line(p[i], p[(i + 1) % 3]) for i in range(3)]
    for i in range(3):
        a = 1.5708 + i * 2.0944; line((0.42 * math.cos(a), 0.42 * math.sin(a)), (0.54 * math.cos(a), 0.54 * math.sin(a)), 0.14); p = (0.40 * math.cos(a + 1.0472), 0.40 * math.sin(a + 1.0472))
        m.poly(ngon(*p, 0.060, 6, 0.5236), 0.30, "#101013", bev=0.01, gloss=0.4); m.lamp(*p, 0.016, VIOLET, 0.6, 2)
    m.weather(edge=0.40, low=0.25, streak=0.06); m.finish("lander_synthetic", expo=0.80)


def drone():
    m = Model(64, 8, 345)
    for sx in (-1, 1):
        for sy in (-1, 1):
            x, y = sx * 0.46, sy * 0.46; m.tube([(sx * 0.10, sy * 0.10), (x, y)], 0.050, 0.42, "#67676a", rad2=0.036, gloss=0.3)
            m.disc(x, y, 0.27, 0.46, "#8f8e89", inner=0.205, bev=0.03, gloss=0.2, dirt=0.3); m.disc(x, y, 0.205, 0.36, "#1b1b1d", bev=0.0, under=True, dirt=0.2)
            for i in range(3): a = i * 2.094 + sx * 0.5; m.tube([(x, y), (x + 0.19 * math.cos(a), y + 0.19 * math.sin(a))], 0.022, 0.38, "#5b5b5f")
            m.disc(x, y, 0.050, 0.46, "#77767a", bev=0.03)
    m.box(0, 0.02, 0.17, 0.27, 0.54, "#b7b5ad", r=0.08, bev=0.08, gloss=0.25, dirt=0.25); m.box(0, 0.10, 0.09, 0.11, 0.57, "#4d4e52", r=0.02, bev=0.02)
    m.disc(0, -0.17, 0.075, 0.58, "#10191d", bev=0.03, gloss=1.0, dirt=0); m.lamp(0, -0.17, 0.022, TEAL, 0.7, 2); m.lamp(-0.46, -0.46, 0.022, TEAL, 0.8, 2); m.lamp(0.46, -0.46, 0.022, TEAL, 0.8, 2)
    m.lamp(-0.46, 0.46, 0.020, "#ff4030", 0.7, 2); m.lamp(0.46, 0.46, 0.020, "#ff4030", 0.7, 2)
    m.H *= F(0.85); m.weather(edge=0.3, low=0.3); m.finish("drone", elev=52, expo=0.66, reach=0.4, edge=0.12)


TABLE = {"ruin1": ruin1, "ruin2": ruin2, "ruin3": ruin3, "ruin4": ruin4, "monolith": monolith, "obelisk_ring": obelisk_ring, "wreck1": wreck1, "wreck2": wreck2,
         "camp": camp, "mine": mine, "lab": lab, "pad": pad, "rover": rover, "suit": suit("suit", 0.0), "suit_walk1": suit("suit_walk1", 0.95), "suit_walk2": suit("suit_walk2", 0.25),
         "suit_walk3": suit("suit_walk3", -0.95), "suit_walk4": suit("suit_walk4", -0.25), "lander_human": lander_human, "lander_augmented": lander_augmented, "lander_synthetic": lander_synthetic, "drone": drone}
if __name__ == "__main__":
    run(TABLE)
