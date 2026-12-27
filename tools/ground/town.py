#!/usr/bin/env python3
"""Vehicles, houses and the gate of a land station, seen from above. town.py [name ...]"""
from places import *            # noqa: F401,F403

GLASS = "#10181c"
AMBER = "#ffb552"


def bike():                                      # 4.4 m
    m = Model(128, 8, 401)
    for y in (-0.60, 0.56): m.disc(0, y, 0.235, 0.16, "#2b2d30", bev=0.05, inner=0.15); m.disc(0, y, 0.15, 0.10, "#17191b", bev=0, under=True); m.lamp(0, y, 0.10, TEAL, 0.45, 1.6)
    m.poly([(-0.07, -0.86), (0.07, -0.86), (0.13, -0.30), (0.15, 0.20), (0.09, 0.80), (-0.09, 0.80), (-0.15, 0.20), (-0.13, -0.30)], 0.32, "#b7683a", bev=0.07, gloss=0.5, dirt=0.3)
    m.box(0, 0.24, 0.075, 0.24, 0.40, "#26282b", r=0.05, bev=0.04); m.tube([(-0.26, -0.22), (0, -0.32), (0.26, -0.22)], 0.028, 0.44, "#8d8f92", gloss=0.6); m.poly([(-0.10, -0.52), (0.10, -0.52), (0.13, -0.38), (-0.13, -0.38)], 0.42, GLASS, bev=0.02, gloss=1.0)
    m.lamp(0, -0.84, 0.035, "#e8f6ff", 0.9, 2.4); m.lamp(0, 0.80, 0.03, "#ff4030", 0.8, 2.4)
    for s in (-1, 1): m.box(s * 0.16, 0.50, 0.035, 0.16, 0.24, "#6d7073", r=0.02, bev=0.03, gloss=0.4)
    m.weather(edge=0.35, low=0.4, streak=0.1); m.finish("bike", elev=52, expo=0.68)


def crawler():                                   # 9 m
    m = Model(192, 6, 402)
    for s in (-1, 1):
        m.box(s * 0.50, 0.02, 0.145, 0.80, 0.24, "#242526", r=0.08, bev=0.06, dirt=0.9)
        for i in range(-16, 17): m.box(s * 0.50, 0.02 + i * 0.047, 0.140, 0.010, 0.252, "#48494a", bev=0.006, dirt=0.9)
        m.box(s * 0.37, 0.02, 0.05, 0.72, 0.34, "#6b6f60", bev=0.03, dirt=0.7)
    m.poly([(-0.34, -0.72), (0.34, -0.72), (0.37, -0.50), (0.37, 0.76), (-0.37, 0.76), (-0.37, -0.50)], 0.42, "#80856f", bev=0.06, dirt=0.5); m.box(0, -0.62, 0.24, 0.05, 0.44, GLASS, r=0.02, bev=0.02, gloss=1.0)
    m.disc(0, -0.06, 0.255, 0.56, "#747966", bev=0.05, dirt=0.4); m.tube([(0, -0.20), (0, -0.92)], 0.062, 0.62, "#5c6052", rad2=0.050, gloss=0.4); m.disc(0, -0.92, 0.075, 0.66, "#33352f", bev=0.03); m.disc(0, -0.04, 0.12, 0.62, "#56594b", bev=0.04); m.lamp(0, -0.04, 0.035, "#ff70e8", 0.8, 3)
    solar(m, 0.0, 0.50, 0.26, 0.17, 0.0, 0.45, 6, 3)
    for s in (-1, 1): m.box(s * 0.29, 0.20, 0.05, 0.10, 0.47, "#a85f30", bev=0.02); m.lamp(s * 0.27, -0.73, 0.030, "#e8f6ff", 0.8, 2.4); m.lamp(s * 0.30, 0.76, 0.022, "#ff4030", 0.7, 2.4)
    m.weather(edge=0.4, low=0.6, streak=0.2); m.finish("crawler", elev=52, expo=0.66)


def skiff():                                     # 7.5 m
    m = Model(160, 6, 403)
    hull = [(-0.20, -0.86), (0.20, -0.86), (0.46, -0.50), (0.50, 0.60), (0.36, 0.80), (-0.36, 0.80), (-0.50, 0.60), (-0.46, -0.50)]
    m.poly(hull, 0.18, "#2c2e30", r=0.05, bev=0.10, dirt=0.7); m.poly(move(hull, 0, 0, 0, 0.84), 0.32, "#c4c2b8", bev=0.05, gloss=0.3, dirt=0.3); m.poly([(-0.20, -0.52), (0.20, -0.52), (0.26, -0.24), (-0.26, -0.24)], 0.42, GLASS, bev=0.04, gloss=1.0)
    m.box(0, 0.06, 0.25, 0.28, 0.42, "#a9a79c", r=0.05, bev=0.05); m.box(0, 0.06, 0.05, 0.27, 0.45, "#3b6f86", bev=0.02)
    for s in (-1, 1):
        m.disc(s * 0.26, 0.58, 0.20, 0.44, "#7d7f80", bev=0.04, inner=0.155, gloss=0.4); m.disc(s * 0.26, 0.58, 0.155, 0.30, "#191b1c", bev=0, under=True)
        for i in range(5): a = i * 1.2566 + s * 0.3; m.tube([(s * 0.26, 0.58), (s * 0.26 + 0.14 * math.cos(a), 0.58 + 0.14 * math.sin(a))], 0.020, 0.34, "#5b5e60")
        m.disc(s * 0.26, 0.58, 0.04, 0.42, "#8d8f90", bev=0.02); m.lamp(s * 0.16, -0.76, 0.025, "#e8f6ff", 0.8, 2.4); m.lamp(s * 0.40, 0.72, 0.020, "#ff4030", 0.7, 2.4)
    m.weather(edge=0.3, low=0.4, streak=0.1); m.finish("skiff", elev=52, expo=0.68)


def clutter(m, x, y, hw, hh, z, n):
    """Machines on a flat roof."""
    for i in range(n):
        p = x + m.r.uniform(-hw, hw) * 0.8, y + m.r.uniform(-hh, hh) * 0.8; k = m.r.integers(0, 4)
        if k == 0: m.disc(*p, 0.026, z + 0.03, "#8b8d8c", bev=0.006); m.disc(*p, 0.018, z + 0.02, "#26282a", bev=0, under=True)
        elif k == 1: m.box(*p, 0.040, 0.024, z + 0.03, "#9a9b97", bev=0.006); [m.box(p[0] - 0.024 + j * 0.016, p[1], 0.004, 0.019, z + 0.034, "#4b4d4e", bev=0.002) for j in range(4)]
        elif k == 2: m.tube([p, (p[0] + m.r.uniform(-0.08, 0.08), p[1])], 0.008, z + 0.015, "#777a7b", gloss=0.4)
        else: m.box(*p, 0.022, 0.022, z + 0.05, "#6b6e6e", bev=0.005)


def base(m, col="#4f5254"): m.box(0, 0, 0.64, 0.64, 0.014, col, r=0.02, bev=0.004, dirt=0.8)


def house1():                                    # tower with stepped roofs
    m = Model(384, 3, 411); base(m)
    for hw, z, c in ((0.59, 0.20, "#7e8385"), (0.46, 0.34, "#8f9496"), (0.30, 0.50, "#a3a8a9")): m.box(0, 0, hw, hw, z, c, r=0.02, bev=0.012, dirt=0.5); m.groove([(-hw * 0.9, -hw * 0.9), (hw * 0.9, -hw * 0.9), (hw * 0.9, hw * 0.9), (-hw * 0.9, hw * 0.9)], 0.010, 0.01, 0.5, True)
    clutter(m, 0, 0.52, 0.50, 0.05, 0.20, 9); clutter(m, 0, -0.38, 0.38, 0.05, 0.34, 7); m.disc(0, 0, 0.16, 0.54, "#c9ccca", bev=0.01); m.groove(ngon(0, 0, 0.12, 24), 0.012, 0.004, 0.6, True)
    for i in range(20):
        for s in (-1, 1): m.lamp(s * 0.592, -0.55 + i * 0.058, 0.008, "#ffd9a0", 0.6 * (m.r.random() > 0.4), 2)
    m.lamp(0.27, 0.27, 0.012, "#ff4030", 1.0, 3); m.weather(edge=0.3, low=0.5, streak=0.15); m.finish("house1", elev=50, expo=0.62)


def house2():                                    # halls with sheds
    m = Model(384, 3, 412); base(m, "#56544e")
    for i in range(3):
        y = -0.41 + i * 0.41; m.box(-0.10, y, 0.48, 0.17, 0.20, ("#8a6a52", "#6f7f84", "#8a6a52")[i], bev=0.01, dirt=0.8)
        for j in range(12): m.box(-0.54 + j * 0.080, y, 0.012, 0.165, 0.215, "#a7a49c", bev=0.005, dirt=0.7)
        m.box(-0.10, y, 0.48, 0.016, 0.24, "#555a5c", bev=0.01); [m.lamp(-0.42 + j * 0.21, y + 0.09, 0.022, "#ffd9a0", 0.35, 2) for j in range(4)]
    for y in (-0.44, -0.20, 0.06): m.disc(0.52, y, 0.095, 0.30, "#b2b2aa", bev=0.02, gloss=0.3); m.disc(0.52, y, 0.06, 0.31, "#8c8c86", bev=0.01)
    crates(m, 0.50, 0.42, 16, 0.12); m.tube([(0.52, -0.44), (0.52, 0.06)], 0.016, 0.33, "#777a7b", gloss=0.4); m.weather(edge=0.35, low=0.6, streak=0.25); m.finish("house2", elev=50, expo=0.62)


def house3():                                    # homes around a garden
    m = Model(384, 3, 413); base(m, "#5a5c58"); m.box(0, 0, 0.26, 0.26, 0.018, "#2f4a2a", bev=0.004, dirt=0.3)
    for x, y, hw, hh in ((-0.44, 0, 0.16, 0.60), (0.44, 0, 0.16, 0.60), (0, -0.45, 0.29, 0.15), (0, 0.45, 0.29, 0.15)): m.box(x, y, hw, hh, 0.24, "#a89a86", r=0.01, bev=0.010, dirt=0.5); m.box(x, y, hw * 0.86, hh * 0.92, 0.235, "#8d8172", bev=0.004, under=True)
    for i in range(6): solar(m, -0.44, -0.46 + i * 0.18, 0.10, 0.06, 0, 0.255, 4, 2)
    clutter(m, 0.44, 0, 0.12, 0.5, 0.24, 9)
    for i in range(26): p = m.r.uniform(-0.23, 0.23, 2); m.dome(*p, m.r.uniform(0.025, 0.055), 0.03, 0.07, ("#3f6a34", "#52803e", "#2f5530")[i % 3], dirt=0.1)
    for i in range(12): m.lamp(-0.27, -0.24 + i * 0.042, 0.008, "#ffd9a0", 0.7 * (i % 3 > 0), 2)
    m.weather(edge=0.25, low=0.4, streak=0.12); m.finish("house3", elev=50, expo=0.64)


def house4():                                    # dome and round halls
    m = Model(384, 3, 414); base(m, "#4d5054"); m.disc(0, 0, 0.58, 0.12, "#8e9294", bev=0.02, dirt=0.5); m.disc(0, 0, 0.46, 0.18, "#a2a6a7", bev=0.02); m.dome(0, 0, 0.36, 0.16, 0.24, "#2c4650", gloss=1.0, dirt=0.1)
    for i in range(12): a = i * 0.5236; m.tube([(0.36 * math.cos(a), 0.36 * math.sin(a)), (0.18 * math.cos(a), 0.18 * math.sin(a)), (0, 0)], 0.008, [0.18, 0.37, 0.41], "#c8cbca"); m.lamp(0.52 * math.cos(a), 0.52 * math.sin(a), 0.012, TEAL, 0.8, 3)
    for s in (-1, 1): m.disc(s * 0.50, s * 0.50, 0.11, 0.17, "#93989a", bev=0.02); m.box(s * 0.50, -s * 0.50, 0.10, 0.10, 0.14, "#7d8285", bev=0.01)
    d = np.hypot(m.X, m.Y); m.E += C("#ffcf90") * (0.10 * np.clip(1 - d / 0.34, 0, 1)).astype(F); m.weather(edge=0.3, low=0.4, streak=0.1); m.finish("house4", elev=50, expo=0.62)


def gate():                                      # land station, 26 m canvas, door towards the pad (down)
    m = Model(512, 2, 415); m.box(0, 0.02, 0.70, 0.68, 0.012, "#4a4d50", r=0.03, bev=0.004, dirt=0.8); m.box(0, -0.10, 0.68, 0.52, 0.22, "#868b8d", r=0.05, bev=0.02, dirt=0.5); m.box(0, -0.14, 0.56, 0.38, 0.30, "#9da2a3", r=0.05, bev=0.02, dirt=0.4)
    m.disc(-0.26, -0.18, 0.21, 0.40, "#b0b4b4", bev=0.02); m.dome(-0.26, -0.18, 0.16, 0.38, 0.10, "#24414c", gloss=1.0, dirt=0.05); m.box(0.26, -0.18, 0.19, 0.20, 0.36, "#8d9293", r=0.02, bev=0.02); solar(m, 0.26, -0.18, 0.16, 0.16, 0.0, 0.37, 5, 5)
    m.disc(0.52, -0.46, 0.08, 0.60, "#a7abab", bev=0.02); m.disc(0.52, -0.46, 0.04, 0.70, "#6d7173", bev=0.01); m.lamp(0.52, -0.46, 0.018, "#ff4030", 1.0, 4)
    m.box(0, 0.40, 0.26, 0.13, 0.26, "#5d6264", r=0.02, bev=0.02); m.box(0, 0.525, 0.20, 0.016, 0.24, "#15181a", bev=0.004)
    for i in range(9): m.lamp(-0.18 + i * 0.045, 0.545, 0.012, "#ffcf80", 1.0, 3)
    for s in (-1, 1): m.box(s * 0.31, 0.46, 0.035, 0.10, 0.34, ORANGE, bev=0.02); [m.lamp(s * 0.31, 0.38 + j * 0.05, 0.010, TEAL, 0.9, 3) for j in range(4)]
    for i in range(6): m.box(-0.15 + i * 0.06, 0.62, 0.014, 0.05, 0.016, "#c9a83c", a=0.5, bev=0.002)
    clutter(m, 0, -0.55, 0.55, 0.04, 0.22, 12); m.weather(edge=0.3, low=0.5, streak=0.15); m.finish("gate", elev=50, expo=0.64)


def windows(m, pts, z, n, col="#ffd9a0"):
    """Lit windows along the outline of a building."""
    for (ax, ay), (bx, by) in zip(pts, pts[1:] + pts[:1]):
        for i in range(n): t = (i + 0.5) / n; m.lamp(ax + (bx - ax) * t, ay + (by - ay) * t, 0.008, col, 0.6 * (m.r.random() > 0.35), 2)


def shaped(name, seed, outlines, tint, extra=None, ground="#4c4f51", glass=None):
    """A building whose roof steps back inside its own outline: `outlines` = (points, height) from the lowest up."""
    def f():
        m = Model(384, 3, seed); lo = outlines[0][0]; m.poly(move(lo, 0, 0, 0, 1.06), 0.014, ground, r=0.02, bev=0.004, dirt=0.8)
        for k, (pts, z) in enumerate(outlines):
            m.poly(pts, z, tint[k % len(tint)], bev=0.012, dirt=0.5); m.groove(move(pts, 0, 0, 0, 0.95), 0.010, 0.010, 0.5, True); windows(m, move(pts, 0, 0, 0, 1.004), z, 9)
        if extra: extra(m)
        m.weather(edge=0.3, low=0.45, streak=0.14); m.finish(name, elev=50, expo=0.62)
    return f


def ring_house():                                # homes in a circle around a park
    m = Model(384, 3, 425); m.disc(0, 0, 0.63, 0.014, "#4f5254", bev=0.004, dirt=0.8); m.disc(0, 0, 0.34, 0.020, "#2f4a2a", bev=0.004, dirt=0.3); m.disc(0, 0, 0.60, 0.26, "#9a8f80", inner=0.36, bev=0.012, dirt=0.5); m.disc(0, 0, 0.54, 0.32, "#b3a894", inner=0.43, bev=0.012, dirt=0.4)
    for i in range(16):
        a = i * math.tau / 16; m.groove([(0.36 * math.cos(a), 0.36 * math.sin(a)), (0.60 * math.cos(a), 0.60 * math.sin(a))], 0.008, 0.010, 0.5)
        if i % 2: solar(m, 0.485 * math.cos(a + 0.2), 0.485 * math.sin(a + 0.2), 0.035, 0.050, a + 0.2, 0.33, 2, 3)
    for i in range(48): a = i * math.tau / 48; [m.lamp(q * math.cos(a), q * math.sin(a), 0.008, "#ffd9a0", 0.6 * (m.r.random() > 0.35), 2) for q in (0.602, 0.358)]
    for i in range(40): a, q = m.r.uniform(0, math.tau), 0.30 * math.sqrt(m.r.random()); m.dome(q * math.cos(a), q * math.sin(a), m.r.uniform(0.025, 0.055), 0.03, 0.07, ("#3f6a34", "#52803e", "#2f5530")[i % 3], dirt=0.1)
    m.disc(0, 0, 0.07, 0.03, "#2a7f95", bev=0.01, gloss=1.0); m.weather(edge=0.25, low=0.4, streak=0.12); m.finish("house5", elev=50, expo=0.64)


def arc(r0, r1, a0, a1, n=20): return [(r1 * math.cos(a0 + (a1 - a0) * i / n), r1 * math.sin(a0 + (a1 - a0) * i / n)) for i in range(n + 1)] + [(r0 * math.cos(a1 - (a1 - a0) * i / n), r0 * math.sin(a1 - (a1 - a0) * i / n)) for i in range(n + 1)]
def star(n, r1, r0, a=0.0): return [((r1 if i % 2 == 0 else r0) * math.cos(a + i * math.pi / n), (r1 if i % 2 == 0 else r0) * math.sin(a + i * math.pi / n)) for i in range(2 * n)]
def cross(l, w): return [(-w, -l), (w, -l), (w, -w), (l, -w), (l, w), (w, w), (w, l), (-w, l), (-w, w), (-l, w), (-l, -w), (-w, -w)]


def roof(*spots):
    def f(m):
        for x, y, hw, hh, z, n in spots: clutter(m, x, y, hw, hh, z, n)
    return f


def spire(m):
    m.disc(0, 0, 0.13, 0.62, "#c9ccca", bev=0.02); m.dome(0, 0, 0.09, 0.62, 0.10, "#24414c", gloss=1.0, dirt=0.05); m.lamp(0, 0, 0.016, "#ff4030", 1.0, 4); clutter(m, 0, 0, 0.3, 0.3, 0.36, 10)


def court(m):
    m.dome(-0.16, 0.0, 0.15, 0.03, 0.10, "#24414c", gloss=1.0, dirt=0.05); clutter(m, 0.42, 0.0, 0.06, 0.22, 0.30, 8)
    for i in range(14): a, q = m.r.uniform(0, math.tau), m.r.uniform(0.20, 0.32); m.dome(-0.16 + q * math.cos(a), q * math.sin(a), 0.035, 0.03, 0.06, "#3f6a34", dirt=0.1)


ELL = [(-0.60, -0.60), (-0.16, -0.60), (-0.16, 0.14), (0.60, 0.14), (0.60, 0.58), (-0.60, 0.58)]
SHAPES = dict(
    house5=ring_house,
    house6=shaped("house6", 426, [(ngon(0, 0, 0.62, 6), 0.20), (ngon(0, 0, 0.46, 6, 0.5236), 0.36), (ngon(0, 0, 0.28, 6), 0.52)], ("#6f7f88", "#8796a0", "#a4b2ba"), spire),
    house7=shaped("house7", 427, [(ELL, 0.24), ([(-0.56, -0.56), (-0.20, -0.56), (-0.20, -0.10), (-0.56, -0.10)], 0.42)], ("#94735a", "#a88a70"), roof((-0.38, 0.30, 0.18, 0.2, 0.24, 9), (0.3, 0.36, 0.25, 0.16, 0.24, 10))),
    house8=shaped("house8", 428, [(arc(0.34, 0.62, -2.2, 2.2), 0.28), (arc(0.42, 0.55, -1.7, 1.7), 0.38)], ("#8b9092", "#a9aeaf"), court),
    house9=shaped("house9", 429, [(cross(0.61, 0.20), 0.26), (cross(0.40, 0.13), 0.42)], ("#7a7f74", "#949a8c"), spire),
    house10=shaped("house10", 430, [(star(5, 0.63, 0.34, -1.5708), 0.22), (star(5, 0.44, 0.24, -1.5708), 0.38)], ("#7b6f8a", "#9a8fa8"), spire),
    house11=shaped("house11", 431, [(ngon(0, 0, 0.62, 3, -1.5708), 0.26), (ngon(0, 0, 0.40, 3, -1.5708), 0.44)], ("#80868a", "#a0a6a9"), roof((0, 0.0, 0.14, 0.14, 0.44, 7))),
    house12=shaped("house12", 432, [([(0.62 * math.cos(a) * (1 + 0.10 * math.cos(3 * a)), 0.46 * math.sin(a)) for a in np.linspace(0, math.tau, 40, endpoint=False)], 0.22), ([(0.44 * math.cos(a), 0.30 * math.sin(a)) for a in np.linspace(0, math.tau, 40, endpoint=False)], 0.36)], ("#b3ab98", "#cfc8b6"), roof((0, 0, 0.24, 0.14, 0.36, 12))),
)


def glow_line(m, pts, z, col, k=0.8, w=0.007, closed=True):
    """A tube of light along a roof edge."""
    q = pts + pts[:1] if closed else pts
    for (ax, ay), (bx, by) in zip(q, q[1:]):
        n = max(2, int(math.hypot(bx - ax, by - ay) / 0.011))
        for i in range(n): t = i / n; m.lamp(ax + (bx - ax) * t, ay + (by - ay) * t, w, col, k * 0.55, 3)


def house13():                                   # glass tower with lines of light and a pad for flying cars
    m = Model(384, 3, 441); base(m, "#3c4247"); a = [(-0.60, -0.42), (-0.42, -0.60), (0.60, -0.60), (0.60, 0.42), (0.42, 0.60), (-0.60, 0.60)]
    m.poly(a, 0.30, "#39505f", bev=0.012, gloss=0.8, dirt=0.15); b = move(a, 0, 0, 0, 0.78); m.poly(b, 0.46, "#5b7383", bev=0.014, gloss=0.6, dirt=0.15)
    for i in range(9): m.groove([(-0.56 + i * 0.14, -0.58), (-0.56 + i * 0.14, 0.58)], 0.007, 0.006, 0.35)
    glow_line(m, move(a, 0, 0, 0, 0.985), 0.3, TEAL); glow_line(m, move(b, 0, 0, 0, 0.97), 0.46, "#ff5ac8")
    m.disc(-0.04, -0.04, 0.29, 0.50, "#242a2f", bev=0.01); m.groove(ngon(-0.04, -0.04, 0.24, 28), 0.014, 0.0, -1.6, True); m.box(-0.04, -0.04, 0.012, 0.09, 0.505, "#d8dde0", bev=0.0); m.box(-0.10, -0.04, 0.012, 0.09, 0.505, "#d8dde0", bev=0.0) ; m.box(-0.07, -0.04, 0.03, 0.010, 0.506, "#d8dde0", bev=0.0)
    for i in range(12): t = i * 0.5236; m.lamp(-0.04 + 0.275 * math.cos(t), -0.04 + 0.275 * math.sin(t), 0.012, AMBER if i % 2 else TEAL, 0.9, 3)
    clutter(m, 0.36, 0.10, 0.06, 0.2, 0.46, 7); m.weather(edge=0.25, low=0.3, streak=0.08); m.finish("house13", elev=50, expo=0.64)


def house14():                                   # terraces full of trees around a glass roof
    m = Model(384, 3, 442); base(m, "#4b514d")
    for k, (q, z, c) in enumerate(((0.61, 0.16, "#c3c8c4"), (0.47, 0.30, "#d2d6d2"), (0.33, 0.44, "#dfe2de"))):
        pts = ngon(0, 0, q, 48, 0, 1, 1); m.poly(pts, z, c, bev=0.014, dirt=0.25); glow_line(m, ngon(0, 0, q * 0.985, 40), z, "#ffdba0" if k else TEAL, 0.6)
        for i in range(70):
            t, r = m.r.uniform(0, math.tau), q - m.r.uniform(0.045, 0.105); m.dome(r * math.cos(t), r * math.sin(t), m.r.uniform(0.022, 0.042), z + 0.004, 0.05, ("#3f7a34", "#5a9642", "#2f6134", "#79a846")[i % 4], dirt=0.05)
    m.dome(0, 0, 0.21, 0.44, 0.14, "#2a5564", gloss=1.0, dirt=0.05)
    for i in range(8): t = i * math.tau / 8; m.tube([(0.21 * math.cos(t), 0.21 * math.sin(t)), (0.10 * math.cos(t), 0.10 * math.sin(t)), (0, 0)], 0.007, [0.45, 0.56, 0.59], "#e4e8e8")
    m.weather(edge=0.2, low=0.25, streak=0.06); m.finish("house14", elev=50, expo=0.62)


def house15():                                   # factory: halls, stacks and tanks
    m = Model(384, 3, 443); base(m, "#464a4c")
    m.box(-0.18, -0.10, 0.42, 0.50, 0.24, "#7b8386", bev=0.012, dirt=0.6)
    for i in range(7): y = -0.53 + i * 0.143; m.box(-0.18, y, 0.40, 0.030, 0.29, "#30434d", bev=0.012, gloss=0.9, dirt=0.2); m.box(-0.18, y + 0.045, 0.40, 0.020, 0.27, "#9aa1a3", bev=0.006, dirt=0.4); [m.lamp(-0.54 + j * 0.12, y, 0.012, "#ffc27a", 0.5, 2.5) for j in range(7)]
    for x, y in ((0.46, -0.44), (0.46, -0.14), (0.46, 0.16)): m.disc(x, y, 0.115, 0.42, "#c2c7c8", bev=0.02, gloss=0.4); m.disc(x, y, 0.070, 0.44, "#1a1d1f", bev=0.0, under=True); m.lamp(x, y, 0.035, "#ff8a3a", 0.6, 2.2); m.disc(x, y, 0.125, 0.20, "#b8642c", bev=0.01)
    m.tube([(0.46, -0.44), (0.46, 0.16)], 0.022, 0.24, "#8b9295", gloss=0.5); m.tube([(0.24, 0.30), (0.46, 0.30), (0.46, 0.16)], 0.026, 0.22, "#b8642c", gloss=0.4)
    m.box(-0.06, 0.52, 0.54, 0.075, 0.13, "#5d6467", bev=0.01); [m.box(-0.50 + i * 0.13, 0.52, 0.045, 0.055, 0.17, ("#a85a30", "#3f6f86", "#8d8a5a")[i % 3], bev=0.008) for i in range(8)]
    glow_line(m, [(-0.60, -0.60), (0.24, -0.60), (0.24, 0.40), (-0.60, 0.40)], 0.24, AMBER, 0.5); clutter(m, 0.50, 0.44, 0.06, 0.1, 0.02, 5); m.weather(edge=0.35, low=0.5, streak=0.18); m.finish("house15", elev=50, expo=0.62)


def house16():                                   # farm hall: glass roofs over violet light
    m = Model(384, 3, 444); base(m, "#474d49")
    for i in range(4):
        x = -0.45 + i * 0.30; m.box(x, -0.04, 0.125, 0.55, 0.16, "#d4d9d8", bev=0.01, dirt=0.3); m.box(x, -0.04, 0.110, 0.53, 0.19, "#40283f", bev=0.05, gloss=0.9, dirt=0.1)
        for j in range(12): m.box(x, -0.52 + j * 0.088, 0.115, 0.006, 0.20, "#e2e6e6", bev=0.002)
        w = m.win(x - 0.11, -0.57, x + 0.11, 0.49); m.E[(slice(None),) + w] += (C("#ff5ad8") * (0.22 + 0.16 * (m.fine[w] > 0))).astype(F) + (C("#4ac05a") * (0.10 * (np.abs(m.X[w] - x) % 0.05 < 0.022))).astype(F)
    m.box(0, 0.56, 0.58, 0.045, 0.14, "#8b9290", bev=0.01); [m.lamp(-0.52 + i * 0.08, 0.60, 0.010, TEAL, 0.8, 3) for i in range(14)]
    m.weather(edge=0.2, low=0.3, streak=0.08); m.finish("house16", elev=50, expo=0.62)


if __name__ == "__main__":
    run({f.__name__: f for f in (bike, crawler, skiff, house1, house2, house3, house4, house13, house14, house15, house16, gate)} | SHAPES)
