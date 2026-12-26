#!/usr/bin/env python3
"""Vehicles, houses and the gate of a land station, seen from above. town.py [name ...]"""
from places import *            # noqa: F401,F403

GLASS = "#10181c"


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


if __name__ == "__main__":
    run({f.__name__: f for f in (bike, crawler, skiff, house1, house2, house3, house4, gate)})
