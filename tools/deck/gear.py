#!/usr/bin/env python3
"""Machines of the ship rooms, weapons and armour. gear.py [name ...]   Weapons point up and lie in the right hand;
armour is a layer that the game draws over a person, so it has the canvas of folk.py (2.4 m)."""
from deckkit import *


def M(seed, size=192): return Model(size, 4, seed)


def emitter():                                   # 3 m: shield coil
    m = M(41, 224); m.poly(ngon(0, 0, 0.84, 8, 0.3927), 0.16, DARK, bev=0.05); m.poly(ngon(0, 0, 0.74, 8, 0.3927), 0.24, GREY, bev=0.03, gloss=0.2)
    for i in range(8):
        x, y = ngon(0, 0, 0.60, 8, 0)[i]; m.disc(x, y, 0.13, 0.44, "#8a5f3a", bev=0.04, gloss=0.5); m.disc(x, y, 0.07, 0.48, PALE, bev=0.02, gloss=0.4); m.lamp(x, y, 0.022, BLUE, 0.9, 3)
    m.disc(0, 0, 0.42, 0.34, PALE, bev=0.03, gloss=0.4); m.disc(0, 0, 0.34, 0.30, BLACK, bev=0.0, under=True); m.dome(0, 0, 0.26, 0.30, 0.34, "#26455f", gloss=1.0, dirt=0.05)
    d = np.hypot(m.X, m.Y); m.E += C(BLUE) * (0.55 * np.exp(-((d - 0.30) / 0.02) ** 2) + 0.5 * np.exp(-(d / 0.12) ** 2)).astype(F)
    done(m, "emitter")


def breech():                                    # 3.4 m: inner end of a gun, barrel towards the wall
    m = M(42, 256); m.box(0, 0.10, 0.44, 0.62, 0.20, DARK, r=0.05, bev=0.04); m.box(0, 0.08, 0.34, 0.50, 0.34, "#6d7070", r=0.05, bev=0.05, dirt=0.6)
    m.tube([(0, 0.40), (0, -0.88)], 0.150, 0.42, "#8b9091", rad2=0.105, gloss=0.6, dirt=0.4); m.disc(0, 0.44, 0.20, 0.60, PALE, bev=0.05, gloss=0.4); m.disc(0, 0.44, 0.10, 0.62, DARK, bev=0.02)
    for y in (-0.62, -0.36, -0.10): m.box(0, y, 0.185, 0.045, 0.62, ORANGE if y == -0.36 else GREY, bev=0.03, gloss=0.3)
    for s in (-1, 1):
        m.box(s * 0.36, 0.30, 0.05, 0.28, 0.46, PALE, r=0.02, bev=0.02); m.tube([(s * 0.36, 0.05), (s * 0.30, -0.30), (s * 0.14, -0.42)], 0.030, [0.40, 0.44, 0.56], "#8a3f35")
        for i in range(3): m.lamp(s * 0.36, 0.14 + i * 0.13, 0.018, AMBER, 0.9, 3)
    screen(m, 0, 0.70, 0.18, 0.05, 0.28, AMBER, seed=8); done(m, "breech", 0.7, 0.35)


def scrubber():                                  # 2.6 m: air and water
    m = M(43, 224); m.box(0, 0, 0.86, 0.62, 0.18, DARK, r=0.05, bev=0.04)
    for i in range(3):
        x = -0.54 + i * 0.54; m.disc(x, -0.18, 0.23, 0.52, "#9aa5a2", bev=0.05, gloss=0.4); m.disc(x, -0.18, 0.16, 0.50, "#1e3a33", bev=0, gloss=0.9, under=True)
        d = np.hypot(m.X - x, m.Y + 0.18); m.E += C(GREEN) * (0.30 * (d < 0.15) * (0.6 + 0.4 * np.sin(m.X * 60 + i))).astype(F)
        for a in range(3): p = (x + 0.15 * math.cos(a * 2.094 + i), -0.18 + 0.15 * math.sin(a * 2.094 + i)); m.tube([(x, -0.18), p], 0.018, 0.54, PALE)
    m.tube([(-0.78, 0.30), (0.78, 0.30)], 0.075, 0.34, "#7c8a86", gloss=0.4); m.tube([(-0.78, 0.48), (0.78, 0.48)], 0.05, 0.28, "#8a5f3a", gloss=0.4)
    for x in (-0.40, 0.14, 0.62): m.disc(x, 0.30, 0.095, 0.45, GREY, bev=0.03); m.box(x, 0.48, 0.03, 0.075, 0.36, PALE, bev=0.02)
    m.lamp(0.80, 0.02, 0.022, GREEN, 0.9, 3); done(m, "scrubber")


def locker():                                    # 2.6 m: suits behind glass
    m = M(44, 224); m.box(0, 0, 0.90, 0.34, 0.50, GREY, r=0.03, bev=0.03)
    for i in range(3):
        x = -0.58 + i * 0.58; m.box(x, 0.03, 0.255, 0.26, 0.54, PALE, r=0.02, bev=0.015); m.box(x, 0.05, 0.20, 0.20, 0.50, "#12191c", bev=0, gloss=1.0, under=True)
        m.dome(x, 0.05, 0.10, 0.46, 0.10, WHITE, gloss=0.4); m.box(x, 0.05, 0.16, 0.07, 0.49, (ORANGE, "#5a7a84", ORANGE)[i], r=0.05, bev=0.03); m.dome(x, 0.03, 0.08, 0.50, 0.08, "#c9b06a", gloss=1.0)
        m.box(x, 0.30, 0.20, 0.018, 0.55, TEAL, bev=0.005); m.lamp(x + 0.18, 0.30, 0.016, TEAL, 0.7, 3)
    done(m, "locker")


def core():                                      # 4.4 m: reactor of a small ship
    m = M(45, 288); m.disc(0, 0, 0.88, 0.12, DARK, bev=0.05); m.disc(0, 0, 0.76, 0.22, "#53585b", bev=0.04)
    for i in range(6):
        a = i * math.pi / 3 + 0.26; x, y = 0.60 * math.cos(a), 0.60 * math.sin(a); m.box(x, y, 0.13, 0.17, 0.42, PALE, a=a + 1.5708, r=0.03, bev=0.04, gloss=0.2); m.box(x, y, 0.06, 0.12, 0.46, ORANGE if i % 2 else GREY, a=a + 1.5708, bev=0.02)
        m.tube([(x * 0.85, y * 0.85), (x * 0.5, y * 0.5)], 0.045, [0.40, 0.46], "#8a5f3a", gloss=0.5)
    m.disc(0, 0, 0.36, 0.44, PALE, bev=0.04, gloss=0.4, inner=0.25); m.disc(0, 0, 0.25, 0.20, BLACK, bev=0, under=True)
    d = np.hypot(m.X, m.Y); m.E += C("#58b8ff") * (1.3 * np.exp(-(d / 0.12) ** 2) + 0.5 * np.exp(-((d - 0.22) / 0.03) ** 2)).astype(F); done(m, "core")


def small(name, seed, draw_):                    # weapons, 1.6 m
    def f():
        m = Model(80, 6, seed); draw_(m); m.weather(edge=0.2, low=0.1, streak=0.02); m.finish(name, elev=58, expo=0.80, reach=0.4, shadow_=False)
    return f


def sword(m):
    m.poly([(-0.045, 0.34), (0.045, 0.34), (0.040, -0.80), (0.0, -0.94), (-0.040, -0.80)], 0.30, "#dfe5e8", bev=0.03, gloss=1.0, dirt=0.0); m.groove([(0, 0.30), (0, -0.70)], 0.018, 0.02, 0.4)
    m.box(0, 0.38, 0.17, 0.035, 0.34, "#a88a4a", r=0.02, bev=0.02, gloss=0.6); m.tube([(0, 0.42), (0, 0.68)], 0.040, 0.30, "#3a2a22"); m.disc(0, 0.71, 0.050, 0.34, "#a88a4a", bev=0.03, gloss=0.6)


def saber(m):                                    # the blade is light and drawn by the game
    m.tube([(0, 0.30), (0, 0.76)], 0.055, 0.30, "#b9bec2", gloss=0.9, dirt=0.0); m.disc(0, 0.28, 0.070, 0.36, "#4a4f55", bev=0.03, gloss=0.6)
    for y in (0.46, 0.54, 0.62): m.box(0, y, 0.062, 0.020, 0.37, "#22262a", bev=0.01)
    m.lamp(0.0, 0.38, 0.020, TEAL, 1.0, 2.5)


def pistol(m):
    m.box(0, 0.12, 0.070, 0.26, 0.32, "#3e444a", r=0.02, bev=0.03, gloss=0.4); m.tube([(0, -0.10), (0, -0.30)], 0.040, 0.32, "#8b9296", gloss=0.8); m.box(0, 0.30, 0.055, 0.10, 0.36, "#22262a", bev=0.02)
    m.box(0, 0.06, 0.025, 0.13, 0.38, TEAL, bev=0.01); m.lamp(0, 0.02, 0.025, TEAL, 1.0, 3)


def rifle(m):
    m.box(0, 0.10, 0.075, 0.42, 0.32, "#4a5157", r=0.02, bev=0.03, gloss=0.4); m.tube([(0, -0.28), (0, -0.82)], 0.036, 0.33, "#8b9296", gloss=0.8); m.box(0, 0.62, 0.060, 0.15, 0.30, "#22262a", r=0.02, bev=0.03)
    m.box(0, -0.30, 0.060, 0.12, 0.36, "#a8602c", bev=0.02); m.box(0, 0.16, 0.030, 0.20, 0.40, "#15181a", bev=0.02); m.box(-0.10, 0.14, 0.035, 0.10, 0.30, "#6f7a5a", bev=0.02); m.lamp(0, -0.02, 0.022, BLUE, 1.0, 3)


def caster(m):
    m.box(0, 0.14, 0.13, 0.46, 0.38, "#565b52", r=0.03, bev=0.05, gloss=0.3); m.tube([(0, -0.26), (0, -0.76)], 0.105, 0.36, "#767c80", gloss=0.7); m.disc(0, -0.78, 0.115, 0.44, "#33383c", bev=0.03, inner=0.05)
    for y in (-0.62, -0.48, -0.34): m.box(0, y, 0.125, 0.022, 0.49, "#a070c8", bev=0.01)
    m.disc(0.0, 0.18, 0.090, 0.50, "#2b2d35", bev=0.02); m.lamp(0, 0.18, 0.055, "#ff70e8", 0.9, 2.5); m.box(0, 0.64, 0.08, 0.08, 0.34, "#22262a", bev=0.02)


def armour(name, seed, draw_):
    def f():
        m = Model(96, 5, seed); draw_(m, 0.04); m.weather(edge=0.3, low=0.2, streak=0.05); m.finish(name, elev=58, expo=0.76, reach=0.4, shadow_=False)
    return f


def vest(m, o):
    m.poly([(-0.20, o - 0.07), (0.20, o - 0.07), (0.235, o + 0.05), (0.18, o + 0.17), (-0.18, o + 0.17), (-0.235, o + 0.05)], 0.545, "#3c4a44", r=0.02, bev=0.05, dirt=0.2); m.box(0, o + 0.12, 0.10, 0.05, 0.60, "#58665c", bev=0.03)
    for s in (-1, 1): m.box(s * 0.13, o + 0.03, 0.020, 0.10, 0.575, "#1f2623", bev=0.01)


def combat(m, o):
    vest(m, o); m.box(0, o + 0.13, 0.135, 0.075, 0.64, "#7c8588", r=0.03, bev=0.04, gloss=0.3); m.lamp(0, o + 0.13, 0.022, TEAL, 1.0, 3)
    for s in (-1, 1): m.disc(s * 0.285, o + 0.02, 0.115, 0.58, "#8d9699", bev=0.06, gloss=0.3); m.box(s * 0.285, o + 0.02, 0.075, 0.022, 0.62, ORANGE, bev=0.01)


def powered(m, o):
    m.box(0, o + 0.10, 0.27, 0.15, 0.62, "#59636a", r=0.07, bev=0.07, gloss=0.4); m.box(0, o + 0.17, 0.17, 0.09, 0.70, "#8b9499", r=0.03, bev=0.04, gloss=0.4)
    for s in (-1, 1):
        m.disc(s * 0.32, o + 0.02, 0.165, 0.64, "#9aa4a8", bev=0.09, gloss=0.5); m.box(s * 0.32, o + 0.02, 0.11, 0.030, 0.69, "#b9862c", bev=0.01); m.disc(s * 0.10, o + 0.19, 0.045, 0.74, DARK, bev=0.02); m.lamp(s * 0.10, o + 0.19, 0.030, BLUE, 1.0, 3)
        m.tube([(s * 0.37, o - 0.02), (s * 0.36, o - 0.16)], 0.080, [0.52, 0.42], "#7c868b", gloss=0.4)


ALL = {f.__name__: f for f in (emitter, breech, scrubber, locker, core)}
ALL |= {f"arm_{f.__name__}": small(f"arm_{f.__name__}", 50 + i, f) for i, f in enumerate((sword, saber, pistol, rifle, caster))}
ALL |= {f"wear_{f.__name__}": armour(f"wear_{f.__name__}", 60 + i, f) for i, f in enumerate((vest, combat, powered))}
if __name__ == "__main__":
    run(ALL)
