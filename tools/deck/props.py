#!/usr/bin/env python3
"""Furniture and machines. props.py [name ...]   The number in SIZE is the width of the canvas in metres."""
from deckkit import *


def M(seed, size=192): return Model(size, 4, seed)


def counter():                                   # 4 m: shop desk, seller stands above it
    m = M(1, 256); m.box(0, 0.10, 0.88, 0.20, 0.30, GREY, r=0.04, bev=0.02); m.box(0, 0.10, 0.84, 0.165, 0.325, WHITE, r=0.03, bev=0.010, gloss=0.4, dirt=0.2)
    m.box(0, 0.285, 0.80, 0.010, 0.30, TEAL, bev=0.004); [m.lamp(-0.76 + i * 0.08, 0.292, 0.012, TEAL, 0.6, 3) for i in range(20)]
    for s in (-1, 1): m.box(s * 0.80, -0.20, 0.085, 0.24, 0.30, GREY, r=0.03, bev=0.02); m.box(s * 0.80, -0.20, 0.06, 0.21, 0.32, PALE, r=0.02, bev=0.01)
    screen(m, -0.42, 0.06, 0.15, 0.085, 0.36, TEAL, seed=1); screen(m, 0.12, 0.05, 0.10, 0.07, 0.36, AMBER, 0.15, seed=2)
    for i in range(5): m.box(0.46 + (i % 3) * 0.10, 0.03 + (i // 3) * 0.11, 0.036, 0.036, 0.37 + 0.03 * (i % 2), (ORANGE, "#4c6b74", PALE, "#7a7a52", "#8a3f35")[i], a=0.2 * i, bev=0.008)
    for s in (-1, 1): m.disc(s * 0.80, -0.27, 0.04, 0.36, "#7c5a36", bev=0.02); m.box(s * 0.80, -0.12, 0.035, 0.05, 0.38, "#3f5f68", bev=0.01)
    done(m, "counter")


def terminal():                                  # 1.6 m
    m = M(2, 160); m.box(0, 0, 0.52, 0.34, 0.20, GREY, r=0.08, bev=0.05); m.box(0, 0.03, 0.44, 0.24, 0.36, PALE, r=0.05, bev=0.03, gloss=0.3)
    screen(m, 0, -0.05, 0.33, 0.12, 0.42, TEAL, seed=3); [m.box(-0.28 + i * 0.08, 0.17, 0.028, 0.022, 0.40, BLACK, bev=0.006) for i in range(8)]; m.lamp(0.36, 0.17, 0.018, AMBER, 0.9, 3)
    done(m, "terminal")


def holotable():                                 # 3.4 m
    m = M(3, 256); m.disc(0, 0, 0.62, 0.14, DARK, bev=0.03); m.poly(ngon(0, 0, 0.60, 12, 0.13), 0.28, GREY, bev=0.03, gloss=0.2); m.disc(0, 0, 0.50, 0.30, PALE, bev=0.015); m.disc(0, 0, 0.42, 0.29, BLACK, bev=0.0, gloss=0.9, under=True)
    d = np.hypot(m.X, m.Y); th = np.arctan2(m.Y, m.X); on = d < 0.41
    e = 0.10 + 0.5 * np.exp(-((d - 0.36) / 0.008) ** 2) + 0.35 * np.exp(-((d - 0.22) / 0.006) ** 2) + 0.20 * (np.abs(np.sin(th * 6)) < 0.03) + 0.9 * np.exp(-(d / 0.05) ** 2)
    m.E += C(BLUE) * (on * e * 0.8).astype(F)
    for x, y in ngon(0, 0, 0.545, 6, 0.52): screen(m, x, y, 0.055, 0.03, 0.33, TEAL, math.atan2(y, x) + 1.5708, seed=int(100 * x) + 90)
    done(m, "holotable")


def crate1():                                    # 1.5 m
    m = M(4, 128); m.box(0, 0, 0.66, 0.66, 0.55, "#7c8386", r=0.05, bev=0.05); m.box(0, 0, 0.50, 0.50, 0.57, "#8d9497", r=0.03, bev=0.02)
    for s in (-1, 1): m.box(s * 0.30, 0, 0.05, 0.66, 0.60, ORANGE, bev=0.02); m.box(0, s * 0.60, 0.16, 0.035, 0.62, DARK, bev=0.02)
    screen(m, 0, 0.05, 0.10, 0.06, 0.60, AMBER, seed=5); done(m, "crate1", 0.6)


def crate2():                                    # 3 m: a stack
    m = M(5, 192)
    for x, y, a, z, c in ((-0.42, -0.38, 0.02, 0.32, "#6c7a63"), (0.30, -0.42, -0.04, 0.30, "#7d8588"), (-0.40, 0.36, -0.03, 0.30, "#8a6a42"), (0.34, 0.34, 0.12, 0.28, "#5c6d78"), (-0.12, -0.10, 0.35, 0.60, "#8d9294")):
        m.box(x, y, 0.32, 0.32, z, c, a=a, r=0.03, bev=0.025); m.box(x, y, 0.235, 0.235, z + 0.012, c, a=a, r=0.02, bev=0.012)
        for t in (-0.17, 0.17): p = move([(t, 0)], x, y, a)[0]; m.box(*p, 0.022, 0.325, z + 0.022, DARK, a=a, bev=0.008)
        p = move([(0.0, 0.10)], x, y, a)[0]; m.lamp(*p, 0.016, TEAL, 0.8, 2.5)
    done(m, "crate2", 0.6)


def container():                                 # 6.5 m, painted by the game
    m = M(6, 256); m.box(0, 0, 0.90, 0.36, 0.40, "#b9bcbc", r=0.015, bev=0.015)
    for i in range(24): m.box(-0.83 + i * 0.0722, 0, 0.018, 0.31, 0.415, "#c4c6c6", bev=0.010)
    for s in (-1, 1): m.box(s * 0.885, 0, 0.022, 0.365, 0.43, "#8c8f90", bev=0.01); m.box(0, s * 0.345, 0.90, 0.020, 0.43, "#8c8f90", bev=0.01)
    for x in (-0.885, 0.885):
        for y in (-0.34, 0.34): m.box(x, y, 0.035, 0.035, 0.445, DARK, bev=0.008)
    done(m, "container", 0.8, 0.4)


def barrels():                                   # 2.2 m
    m = M(7, 160)
    for i, (x, y) in enumerate(((-0.42, -0.36), (0.26, -0.46), (-0.10, 0.12), (0.52, 0.16), (-0.54, 0.46), (0.16, 0.60))):
        c = ("#a5702f", "#51686f", "#a5702f", "#6f7678", "#51686f", "#a5702f")[i]; m.disc(x, y, 0.27, 0.50, c, bev=0.03, gloss=0.3); m.disc(x, y, 0.225, 0.485, c, bev=0.0, under=True); m.disc(x + 0.10, y - 0.05, 0.045, 0.51, DARK, bev=0.015); m.disc(x - 0.10, y + 0.08, 0.03, 0.505, PALE, bev=0.01)
    done(m, "barrels", 0.7)


def bench():                                     # 3.6 m: workbench
    m = M(8, 256); m.box(0, 0, 0.90, 0.30, 0.26, DARK, r=0.02, bev=0.02); m.box(0, 0, 0.87, 0.27, 0.29, "#7e6a4d", r=0.015, bev=0.01, dirt=0.8); m.box(0, -0.24, 0.87, 0.04, 0.44, GREY, bev=0.015)
    for i in range(9): m.box(-0.78 + i * 0.12, -0.235, 0.012 + 0.006 * (i % 3), 0.026, 0.47, (PALE, ORANGE, WHITE)[i % 3], bev=0.004)
    m.box(-0.52, 0.05, 0.16, 0.10, 0.38, GREY, a=0.1, r=0.02, bev=0.02); m.disc(-0.52, 0.05, 0.07, 0.42, PALE, bev=0.02); m.disc(-0.52, 0.05, 0.035, 0.40, BLACK, bev=0, under=True); m.lamp(-0.52, 0.05, 0.025, BLUE, 0.8, 2.5)
    m.tube([(0.10, -0.18), (0.16, 0.0), (0.02, 0.13)], 0.028, [0.40, 0.50, 0.42], ORANGE); m.disc(0.16, 0.0, 0.045, 0.56, DARK, bev=0.02); m.lamp(0.02, 0.13, 0.020, "#fff0c8", 1.0, 3)
    for i in range(7): m.tube([(0.36 + 0.05 * i, 0.00 + 0.02 * (i % 2)), (0.38 + 0.05 * i, 0.17)], 0.009, 0.31, (WHITE, "#8a3f35", PALE)[i % 3])
    screen(m, 0.76, -0.06, 0.09, 0.07, 0.36, TEAL, -0.1, seed=8); done(m, "bench", 0.7)


def rack():                                      # 3.2 m: modules on display
    m = M(9, 224); m.box(0, 0, 0.90, 0.28, 0.40, DARK, r=0.02, bev=0.02)
    for i in range(5):
        x = -0.70 + i * 0.35; m.box(x, 0, 0.15, 0.225, 0.46, (PALE, "#8a6a42", GREY, WHITE, "#56707a")[i], r=0.03, bev=0.025, gloss=0.3); m.disc(x, -0.05, 0.075, 0.49, DARK, bev=0.015); m.disc(x, -0.05, 0.05, 0.47, BLACK, bev=0, under=True)
        c = (TEAL, AMBER, BLUE, VIOLET, GREEN)[i]; m.lamp(x, -0.05, 0.035, c, 0.9, 2.6); [m.box(x - 0.08 + 0.04 * n, 0.14, 0.010, 0.045, 0.485, BLACK, bev=0.003) for n in range(5)]
    done(m, "rack")


def engine():                                    # 4.4 m: thruster on a stand
    m = M(10, 256)
    for x in (-0.45, 0.30): m.box(x, 0, 0.06, 0.52, 0.12, ORANGE, bev=0.02); [m.box(x, s * 0.48, 0.10, 0.06, 0.09, DARK, bev=0.015) for s in (-1, 1)]
    m.tube([(-0.72, 0), (0.18, 0)], 0.30, 0.18, PALE, dirt=0.4, gloss=0.4)
    for x in (-0.68, -0.50, -0.30, -0.10, 0.10): m.tube([(x, 0), (x + 0.035, 0)], 0.325, 0.18, GREY, gloss=0.4)
    m.tube([(0.18, 0), (0.42, 0), (0.80, 0)], 0.20, 0.16, "#54504c", rad2=0.42, gloss=0.5); [m.tube([(x, 0), (x + 0.012, 0)], 0.24 + 0.42 * (x - 0.2), 0.165, "#7d7268", gloss=0.5) for x in np.arange(0.24, 0.78, 0.07)]
    for y in (-0.20, 0.0, 0.18): m.tube([(-0.66, y), (-0.30, y * 1.25), (0.16, y * 0.8)], 0.020, 0.46 - abs(y) * 0.5, ("#a85f30", WHITE, "#3c6a78")[int(y * 5) % 3])
    m.lamp(-0.40, 0.05, 0.022, TEAL, 0.9, 3); done(m, "engine", 0.6)


def sofa():                                      # 2.8 m
    m = M(11, 160); c = "#46616b"; m.box(0, -0.05, 0.86, 0.42, 0.18, "#2b3a40", r=0.10, bev=0.08); m.box(0, -0.38, 0.84, 0.14, 0.42, c, r=0.10, bev=0.09, dirt=0.2)
    for s in (-1, 1): m.box(s * 0.80, -0.06, 0.10, 0.38, 0.34, c, r=0.08, bev=0.07, dirt=0.2); m.box(s * 0.36, 0.02, 0.33, 0.29, 0.25, "#54727d", r=0.08, bev=0.07, dirt=0.2)
    m.box(-0.48, -0.17, 0.13, 0.10, 0.36, ORANGE, a=0.4, r=0.05, bev=0.05, dirt=0.1); done(m, "sofa", 0.2, 0.12)


def table():                                     # 3.2 m: round table with stools
    m = M(12, 224)
    for x, y in ngon(0, 0, 0.74, 5, 0.4): m.disc(x, y, 0.165, 0.18, "#5b4030", bev=0.05, dirt=0.3); m.disc(x, y, 0.13, 0.19, "#8a5a3a", bev=0.04, dirt=0.2)
    m.disc(0, 0, 0.44, 0.32, DARK, bev=0.02); m.disc(0, 0, 0.42, 0.33, WOOD, bev=0.012, gloss=0.5, dirt=0.2); m.disc(0, 0, 0.10, 0.34, BLACK, bev=0.01); m.lamp(0, 0, 0.055, AMBER, 0.8, 2.6)
    for x, y, c in ((-0.22, 0.10, WHITE), (0.20, 0.16, "#8a3f35"), (0.10, -0.24, WHITE), (-0.14, -0.20, "#3c6a78")): m.disc(x, y, 0.045, 0.40, c, bev=0.01); m.disc(x, y, 0.032, 0.385, "#2a1a10", bev=0, under=True)
    done(m, "table", 0.2)


def bar():                                       # 6 m
    m = M(13, 320); m.box(0, 0.16, 0.92, 0.12, 0.24, "#3a261a", r=0.03, bev=0.02); m.box(0, 0.16, 0.90, 0.095, 0.26, WOOD, r=0.02, bev=0.012, gloss=0.7, dirt=0.15); m.box(0, 0.268, 0.90, 0.008, 0.22, AMBER, bev=0.003)
    [m.lamp(-0.87 + i * 0.058, 0.272, 0.009, AMBER, 0.6, 3) for i in range(31)]; m.box(0, -0.30, 0.90, 0.085, 0.36, DARK, r=0.01, bev=0.015); r = m.r
    for i in range(44): m.disc(-0.86 + i * 0.040, -0.30 + r.uniform(-0.03, 0.03), 0.013, 0.42 + r.uniform(0, 0.05), ("#3f6b4c", "#8a5a2a", "#9fb4b8", "#6b2f3a", "#33506b")[r.integers(0, 5)], bev=0.006, gloss=1.0, dirt=0.05)
    for i in range(7): x = -0.78 + i * 0.26; m.disc(x, 0.42, 0.062, 0.17, "#5b4030", bev=0.02); m.disc(x, 0.42, 0.050, 0.18, "#7d3b30", bev=0.02, dirt=0.2)
    for x in (-0.6, -0.2, 0.31, 0.66): m.disc(x, 0.17, 0.016, 0.31, "#b9c9cc", bev=0.004, gloss=0.8)
    done(m, "bar", 0.25)


def bed():                                       # 2.6 m
    m = M(14, 160); m.box(0, 0, 0.44, 0.88, 0.16, GREY, r=0.06, bev=0.04); m.box(0, 0.03, 0.38, 0.80, 0.25, "#b7b9b4", r=0.07, bev=0.07, dirt=0.1); m.box(0, 0.26, 0.39, 0.56, 0.28, "#465c68", r=0.08, bev=0.06, dirt=0.15); m.box(0, -0.24, 0.39, 0.06, 0.29, "#6d8793", r=0.04, bev=0.03, dirt=0.1); m.box(0, -0.60, 0.26, 0.14, 0.33, WHITE, r=0.08, bev=0.08, dirt=0.05)
    m.H += (0.004 * m.nz(3, 3, 14, 1.0) * (m.M > 0.5)).astype(F); m.lamp(0.36, -0.80, 0.022, AMBER, 0.9, 3); done(m, "bed", 0.15, 0.1)


def plant(name, seed, n, L):                     # 1.6 and 2.4 m
    def f():
        m = M(seed, 160); m.poly(ngon(0, 0, 0.36, 8, 0.39), 0.24, WHITE, bev=0.05, dirt=0.2); m.disc(0, 0, 0.27, 0.21, "#2a2019", bev=0, under=True)
        for ring_, (q, z) in enumerate(((1.0, 0.26), (0.75, 0.36), (0.48, 0.46))):
            for i in range(n): a = i * math.tau / n + ring_ * 0.6 + m.r.uniform(-0.2, 0.2); leaf(m, 0.05 * math.cos(a), 0.05 * math.sin(a), a, L * q * m.r.uniform(0.85, 1.1), 0.085 * q + 0.02, z, z + 0.10, "#1f4a2e", "#5f9a52", bend=m.r.uniform(-0.5, 0.5))
        done(m, name, 0.1, 0.05)
    return f


def desk():                                      # 2.8 m
    m = M(17, 192); m.box(0, 0.42, 0.20, 0.19, 0.20, DARK, r=0.09, bev=0.05); m.box(0, 0.57, 0.19, 0.05, 0.36, "#2f3f46", r=0.04, bev=0.04)
    m.poly([(-0.88, -0.44), (0.88, -0.44), (0.88, 0.20), (0.46, 0.20), (0.34, 0.0), (-0.34, 0.0), (-0.46, 0.20), (-0.88, 0.20)], 0.28, PALE, bev=0.02, gloss=0.3, dirt=0.2)
    screen(m, 0, -0.28, 0.26, 0.07, 0.40, TEAL, seed=11); screen(m, -0.62, -0.18, 0.13, 0.08, 0.38, BLUE, 0.4, seed=12); m.box(0.60, -0.10, 0.10, 0.13, 0.30, WHITE, a=0.2, bev=0.004); m.box(0.66, -0.14, 0.10, 0.13, 0.305, "#d8d4c4", a=-0.1, bev=0.004); m.disc(0.42, -0.30, 0.04, 0.36, ORANGE, bev=0.01); m.disc(0.42, -0.30, 0.028, 0.34, "#241509", bev=0, under=True)
    done(m, "desk", 0.2)


def server():                                    # 3 m
    m = M(18, 192)
    for i in range(4):
        x = -0.66 + i * 0.44; m.box(x, 0, 0.19, 0.42, 0.62, DARK, r=0.02, bev=0.025, gloss=0.3); m.box(x, -0.02, 0.15, 0.34, 0.63, "#22262a", bev=0.01); [m.box(x, -0.30 + n * 0.07, 0.13, 0.012, 0.640, "#4d5458", bev=0.003) for n in range(9)]
        for n in range(9): m.lamp(x - 0.10 + 0.05 * m.r.integers(0, 5), -0.265 + n * 0.07, 0.010, (TEAL, GREEN, AMBER)[m.r.integers(0, 3)], 0.9, 2.4)
    done(m, "server")


def loader():                                    # 5 m: forklift
    m = M(19, 256)
    for x in (-0.38, 0.30):
        for s in (-1, 1): m.box(x, s * 0.33, 0.13, 0.065, 0.20, "#202223", r=0.03, bev=0.04, dirt=0.8)
    m.box(-0.06, 0, 0.52, 0.30, 0.34, "#b9862c", r=0.05, bev=0.05, dirt=0.6); m.box(-0.40, 0, 0.16, 0.27, 0.42, DARK, r=0.04, bev=0.04); [m.box(-0.50 + i * 0.05, 0, 0.012, 0.20, 0.44, "#6a6d6e", bev=0.004) for i in range(5)]
    m.box(0.04, 0, 0.20, 0.22, 0.30, BLACK, bev=0.0, under=False); m.box(0.02, 0, 0.13, 0.12, 0.37, "#3a4a50", r=0.04, bev=0.04)
    for s in (-1, 1): m.tube([(-0.20, s * 0.24), (0.26, s * 0.24)], 0.018, 0.66, DARK); m.box(0.72, s * 0.15, 0.24, 0.035, 0.05, "#8f9496", bev=0.01); m.box(0.46, s * 0.17, 0.035, 0.05, 0.60, GREY, bev=0.012); m.lamp(0.44, s * 0.27, 0.022, "#fff4d8", 1.0, 3)
    m.tube([(-0.20, -0.24), (-0.20, 0.24)], 0.018, 0.66, DARK); m.lamp(-0.20, 0, 0.026, AMBER, 1.0, 3.5); done(m, "loader", 0.8, 0.4)


def pump():                                      # 2.4 m
    m = M(20, 160); m.box(-0.10, -0.10, 0.44, 0.44, 0.44, "#a5702f", r=0.05, bev=0.05, dirt=0.6); m.disc(-0.10, -0.10, 0.25, 0.52, GREY, bev=0.04, gloss=0.3); m.disc(-0.10, -0.10, 0.10, 0.56, DARK, bev=0.02)
    pts = [(0.28 + 0.06 * math.cos(t * 1.1) + t * 0.05, 0.20 + 0.32 * math.sin(t)) for t in np.linspace(0, 6.6, 40)]; m.tube(pts, 0.045, 0.06, "#1d1f20", dirt=0.5); m.tube([(0.10, 0.12), (0.28, 0.20)], 0.05, [0.4, 0.08], "#1d1f20")
    screen(m, -0.32, 0.22, 0.10, 0.06, 0.48, AMBER, seed=13); done(m, "pump", 0.8)


def pillar():                                    # 1.8 m
    m = M(21, 128); m.poly(ngon(0, 0, 0.80, 8, 0.3927), 0.30, DARK, bev=0.05); m.poly(ngon(0, 0, 0.62, 8, 0.3927), 0.90, PALE, bev=0.06, gloss=0.2); m.poly(ngon(0, 0, 0.40, 8, 0.3927), 0.92, GREY, bev=0.03)
    [m.lamp(x, y, 0.035, TEAL, 0.9, 2.6) for x, y in ngon(0, 0, 0.71, 4, 0.785)]; done(m, "pillar", reach=0.4)


def helm():                                      # 6.5 m: consoles of the bridge
    m = M(22, 320)
    for r0, r1, z, c in ((0.58, 0.90, 0.20, DARK), (0.62, 0.86, 0.26, PALE)):
        a = np.linspace(-2.75, -0.39, 26); m.poly([(r1 * math.cos(t), 0.42 + r1 * math.sin(t)) for t in a] + [(r0 * math.cos(t), 0.42 + r0 * math.sin(t)) for t in a[::-1]], z, c, bev=0.02, gloss=0.3, dirt=0.2)
    for i, t in enumerate(np.linspace(-2.55, -0.59, 7)): screen(m, 0.74 * math.cos(t), 0.42 + 0.74 * math.sin(t), 0.095, 0.065, 0.31, (TEAL, BLUE, TEAL, AMBER, TEAL, BLUE, TEAL)[i], t + 1.5708, seed=20 + i)
    m.box(0, 0.42, 0.17, 0.16, 0.12, GREY, r=0.06, bev=0.03)
    for x, y in ((0, 0.42), (-0.40, 0.18), (0.40, 0.18)): m.disc(x, y, 0.10, 0.18, DARK, bev=0.04); m.box(x, y + 0.075, 0.085, 0.030, 0.30, "#41545c", r=0.03, bev=0.03)
    done(m, "helm", 0.2)


def medbed():                                    # 3 m
    m = M(23, 192); m.box(0, 0, 0.34, 0.84, 0.22, WHITE, r=0.12, bev=0.06, dirt=0.05); m.box(0, 0.04, 0.27, 0.70, 0.27, "#a9d0d2", r=0.10, bev=0.06, dirt=0.05); m.box(0, -0.56, 0.18, 0.10, 0.31, WHITE, r=0.06, bev=0.05, dirt=0.02)
    m.tube([(-0.52, -0.20), (-0.20, -0.30), (0.30, -0.24)], 0.035, [0.4, 0.62, 0.56], WHITE, dirt=0.05); m.disc(0.30, -0.24, 0.11, 0.62, PALE, bev=0.03); m.lamp(0.30, -0.24, 0.05, "#dffcff", 1.0, 3); m.box(-0.62, -0.18, 0.13, 0.24, 0.42, PALE, r=0.04, bev=0.03, dirt=0.1); screen(m, -0.62, -0.18, 0.08, 0.16, 0.46, GREEN, seed=31)
    done(m, "medbed", 0.05, 0.05)


def reactor():                                   # 7 m
    m = M(24, 320); m.poly(ngon(0, 0, 0.92, 12, 0.13), 0.10, DARK, bev=0.02); m.disc(0, 0, 0.74, 0.34, GREY, inner=0.36, bev=0.08, gloss=0.3)
    for i in range(12):
        a = i * math.tau / 12; m.box(0.55 * math.cos(a), 0.55 * math.sin(a), 0.21, 0.050, 0.44, PALE, a=a, bev=0.03, gloss=0.3); m.box(0.80 * math.cos(a), 0.80 * math.sin(a), 0.06, 0.09, 0.24, ORANGE if i % 3 == 0 else GREY, a=a, bev=0.02); m.lamp(0.70 * math.cos(a), 0.70 * math.sin(a), 0.014, TEAL, 0.9, 3)
    m.disc(0, 0, 0.34, 0.12, BLACK, bev=0); d = np.hypot(m.X, m.Y); m.E += C("#58b8ff") * (1.5 * np.exp(-(d / 0.15) ** 2) + 0.7 * np.exp(-((d - 0.27) / 0.035) ** 2) + 0.18 * np.exp(-(d / 0.5) ** 2)).astype(F) * (d < 0.9)
    done(m, "reactor")


def board():                                     # 3 m: notices floating over a projector
    m = M(25, 192); m.box(0, 0.30, 0.80, 0.14, 0.20, DARK, r=0.05, bev=0.04); m.box(0, 0.30, 0.74, 0.08, 0.23, GREY, r=0.03, bev=0.02); m.box(0, 0.30, 0.70, 0.02, 0.235, AMBER, bev=0.0)
    for i in range(4): screen(m, -0.555 + i * 0.37, -0.10, 0.155, 0.24, 0.42, (AMBER, TEAL, AMBER, VIOLET)[i], 0.0, 0.5, 40 + i)
    done(m, "board")


def stall():                                     # 4 m: food and cloth under a canopy
    m = M(26, 256); m.box(0, 0.24, 0.86, 0.30, 0.24, "#5a4634", r=0.02, bev=0.02); r = m.r
    for i in range(6):
        x = -0.70 + i * 0.28; m.box(x, 0.34, 0.12, 0.15, 0.27, "#3b2c20", bev=0.01); c = ("#b8482e", "#c98a2c", "#5f8a3c", "#8c3f68", "#c9b06a", "#4a7f7a")[i]
        for _ in range(26): m.dome(x + r.uniform(-0.085, 0.085), 0.34 + r.uniform(-0.11, 0.11), 0.034, 0.27, 0.05, c, gloss=0.4, dirt=0.1)
    for i in range(12): m.box(-0.825 + i * 0.15, -0.28, 0.075, 0.38, 0.62 - 0.02 * (i % 2), ("#a5522d", "#cfc5ae")[i % 2], bev=0.02, dirt=0.3)
    done(m, "stall", 0.3, 0.1)


def clamp():                                     # 5 m: arm that holds a ship
    m = M(27, 224); m.box(0, 0.62, 0.46, 0.26, 0.26, DARK, r=0.04, bev=0.04); m.box(0, 0.62, 0.36, 0.17, 0.34, "#b9862c", r=0.04, bev=0.04, dirt=0.6)
    for s in (-1, 1): m.tube([(s * 0.18, 0.50), (s * 0.24, 0.05), (s * 0.14, -0.50)], 0.065, [0.40, 0.62, 0.44], GREY, dirt=0.5, gloss=0.3); m.disc(s * 0.24, 0.05, 0.10, 0.72, "#b9862c", bev=0.03); m.box(s * 0.14, -0.62, 0.075, 0.16, 0.42, DARK, bev=0.03)
    m.tube([(0, 0.5), (0, -0.25)], 0.035, 0.44, WHITE, gloss=0.6); m.lamp(0, 0.62, 0.035, AMBER, 1.0, 3); done(m, "clamp", 0.8, 0.4)


def fountain():                                  # 5 m: water in the middle of a square
    m = M(27, 176); m.disc(0, 0, 0.94, 0.10, PALE, bev=0.03, dirt=0.3); m.disc(0, 0, 0.86, 0.16, WHITE, bev=0.05, inner=0.70, dirt=0.15); m.disc(0, 0, 0.71, 0.05, "#14485a", bev=0, gloss=0.9, under=True, dirt=0.0)
    d = np.hypot(m.X, m.Y); w = (d < 0.70) * (0.5 + 0.5 * np.sin(d * 58)) * np.clip(1.1 - d * 1.2, 0, 1); m.E += C("#4fc6d8") * (0.16 * w).astype(F); m.H += (0.010 * w).astype(F)
    m.disc(0, 0, 0.24, 0.24, WHITE, bev=0.05); m.disc(0, 0, 0.15, 0.26, "#2a7f95", bev=0.02, gloss=1.0, dirt=0); m.dome(0, 0, 0.07, 0.26, 0.14, "#bfeaf2", gloss=1.0, dirt=0)
    for i in range(12): a = i * math.tau / 12; m.lamp(0.78 * math.cos(a), 0.78 * math.sin(a), 0.018, TEAL, 0.9, 2.6); m.groove([(0.72 * math.cos(a + 0.26), 0.72 * math.sin(a + 0.26)), (0.93 * math.cos(a + 0.26), 0.93 * math.sin(a + 0.26))], 0.012, 0.02, 0.5)
    done(m, "fountain", 0.2, 0.15)


def tree():                                      # 4.4 m: tree in a round bench with six places
    m = M(28, 176); m.disc(0, 0, 0.92, 0.17, WOOD, bev=0.05, inner=0.66, dirt=0.2)
    for i in range(6): a = i * math.tau / 6 + 0.5236; m.groove([(0.66 * math.cos(a), 0.66 * math.sin(a)), (0.92 * math.cos(a), 0.92 * math.sin(a))], 0.020, 0.03, 0.6)
    m.disc(0, 0, 0.64, 0.26, WHITE, bev=0.04, dirt=0.15); m.disc(0, 0, 0.56, 0.23, "#2a2019", bev=0, under=True)
    for k in range(120):
        a, q = m.r.uniform(0, math.tau), 0.60 * math.sqrt(m.r.random()); x, y = q * math.cos(a), q * math.sin(a); z = 0.42 + 0.34 * (1 - q / 0.62)
        leaf(m, x, y, m.r.uniform(0, math.tau), 0.20 * m.r.uniform(0.8, 1.2), 0.055, z, z + 0.04, "#23502f", ("#5f9a52", "#74a84f", "#4d8a56")[k % 3], bend=m.r.uniform(-0.5, 0.5))
    done(m, "tree", 0.1, 0.05)


def tram():                                      # 8 m: car that runs through the spokes, nose up
    m = M(29, 224); hull = [(-0.20, -0.90), (0.20, -0.90), (0.33, -0.72), (0.35, 0.72), (0.22, 0.90), (-0.22, 0.90), (-0.35, 0.72), (-0.33, -0.72)]
    m.poly(hull, 0.30, WHITE, bev=0.10, gloss=0.4, dirt=0.15); m.poly([(-0.20, -0.80), (0.20, -0.80), (0.26, -0.62), (-0.26, -0.62)], 0.34, "#10222a", bev=0.03, gloss=1.0, dirt=0)
    for i in range(4): y = -0.42 + i * 0.30; m.box(0, y, 0.22, 0.115, 0.34, "#17303a", r=0.04, bev=0.02, gloss=1.0, dirt=0)
    for s in (-1, 1): m.box(s * 0.30, 0.03, 0.022, 0.62, 0.33, TEAL, bev=0.01, dirt=0.1); m.lamp(s * 0.14, -0.86, 0.030, "#eaf8ff", 1.0, 2.8); m.lamp(s * 0.14, 0.86, 0.022, RED, 0.9, 2.6)
    done(m, "tram", 0.15, 0.15)


def board_():                                    # 1.6 m: hover board of the long corridors, nose up
    m = M(30, 80); m.box(0, 0, 0.30, 0.80, 0.10, DARK, r=0.28, bev=0.05, gloss=0.4); m.box(0, 0, 0.21, 0.66, 0.12, GREY, r=0.18, bev=0.02)
    for s in (-1, 1): m.lamp(0, s * 0.70, 0.06, TEAL, 1.0, 2.2); m.box(s * 0.26, 0, 0.015, 0.45, 0.13, TEAL, bev=0.005)
    done(m, "hover", 0.2, 0.2)


ALL = {f.__name__: f for f in (counter, terminal, holotable, crate1, crate2, container, barrels, bench, rack, engine, sofa, table, bar, bed, desk, server, loader, pump, pillar, helm, medbed, reactor, board, stall, clamp, fountain, tree, tram)}
ALL["hover"] = board_
ALL |= {"plant1": plant("plant1", 15, 9, 0.62), "plant2": plant("plant2", 16, 13, 0.92)}
if __name__ == "__main__":
    run(ALL)
