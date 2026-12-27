#!/usr/bin/env python3
"""People seen from above, nose up. Pictures of each: standing and two steps <who>_<0|1|3>, and the poses <who>_<sit|talk|work|lie>.
folk.py [who ...]"""
from deckkit import *

SKIN = ("#c58f6c", "#8a5a3c", "#e0b595", "#5d3b28")


def body(m, step, coat, dark, skin, arm=None, wide=1.0, metal=False):
    """Legs, arms that swing against them, shoulders. step -1..1 tells which leg is forward."""
    if isinstance(step, str): return posed(m, step, coat, dark, skin, arm, wide, metal)
    o = 0.04; arm = arm or coat; gl = 0.5 if metal else 0.05
    for s in (-1, 1):
        k = s * step; m.tube([(s * 0.12, o + 0.04), (s * 0.13, o + 0.02 - 0.17 * k), (s * 0.13, o + 0.04 - 0.28 * k)], 0.085, [0.18, 0.15, 0.05], dark, rad2=0.070, dirt=0.3, gloss=gl); m.box(s * 0.13, o + 0.00 - 0.34 * k, 0.062, 0.105, 0.09, "#1c1c1e", r=0.05, bev=0.04, dirt=0.4)
        k = -k; m.tube([(s * 0.27, o + 0.02), (s * 0.365, o + 0.01 - 0.07 * k), (s * 0.345, o - 0.09 - 0.16 * k)], 0.085, [0.42, 0.34, 0.30], arm, rad2=0.060, dirt=0.15, gloss=gl); m.disc(s * 0.342, o - 0.13 - 0.17 * k, 0.050, 0.34, skin, bev=0.04, gloss=gl)
    m.box(0, o + 0.03, 0.27 * wide, 0.135, 0.50, coat, r=0.12, bev=0.11, dirt=0.15, gloss=gl)


def posed(m, pose, coat, dark, skin, arm=None, wide=1.0, metal=False):
    """Legs and arms of somebody who sits, speaks with their hands, works at a desk or lies on their back. The head stays in the middle."""
    o = 0.04; arm = arm or coat; gl = 0.5 if metal else 0.05; shoe = "#1c1c1e"
    leg = lambda s, pts, z: m.tube(pts, 0.090, z, dark, rad2=0.074, dirt=0.25, gloss=gl)
    def limb(pts, z=(0.44, 0.42, 0.40)): m.tube(pts, 0.085, list(z), arm, rad2=0.060, dirt=0.15, gloss=gl); m.disc(*pts[-1], 0.052, z[-1] + 0.02, skin, bev=0.04, gloss=gl)
    if pose == "lie":
        for s in (-1, 1): leg(s, [(s * 0.09, 0.50), (s * 0.11, 0.70), (s * 0.12, 0.88)], [0.20, 0.17, 0.14]); m.box(s * 0.13, 0.93, 0.060, 0.045, 0.17, shoe, r=0.04, bev=0.04); limb([(s * 0.27, 0.13), (s * 0.31, 0.32), (s * 0.19, 0.46)], (0.24, 0.22, 0.30))
        m.box(0, 0.30, 0.245 * wide, 0.25, 0.27, coat, r=0.10, bev=0.10, dirt=0.15, gloss=gl); return
    for s in (-1, 1):
        if pose == "sit": leg(s, [(s * 0.13, o), (s * 0.155, o - 0.20), (s * 0.150, o - 0.36)], [0.30, 0.31, 0.24]); m.box(s * 0.15, o - 0.44, 0.060, 0.085, 0.10, shoe, r=0.05, bev=0.04, dirt=0.4)
        else: m.box(s * 0.13, o - 0.03 - 0.03 * s, 0.062, 0.105, 0.09, shoe, r=0.05, bev=0.04, dirt=0.4)
    if pose == "sit": [limb([(s * 0.27, o + 0.02), (s * 0.34, o - 0.13), (s * 0.18, o - 0.25)]) for s in (-1, 1)]
    if pose == "work": [limb([(s * 0.27, o), (s * 0.32, o - 0.18), (s * 0.13, o - 0.34)], (0.42, 0.44, 0.46)) for s in (-1, 1)]
    if pose == "talk": limb([(0.27, o), (0.42, o - 0.10), (0.37, o - 0.33)], (0.42, 0.50, 0.60)); limb([(-0.27, o + 0.02), (-0.41, o + 0.02), (-0.24, o - 0.15)], (0.42, 0.38, 0.40))
    m.box(0, o + 0.03, 0.27 * wide, 0.135, 0.50, coat, r=0.12, bev=0.11, dirt=0.15, gloss=gl)


def hair(m, col, kind):
    o = -0.005; m.dome(0, o, 0.140, 0.52, 0.20, col, dirt=0.05, gloss=0.25)
    if kind == 1: m.box(0, o + 0.13, 0.09, 0.10, 0.62, col, r=0.07, bev=0.06, dirt=0.05)
    if kind == 2: m.dome(0, o + 0.15, 0.075, 0.58, 0.10, col, dirt=0.05)
    m.H += (0.004 * m.nz(5, 12, 40, 0.5, (90, 5)) * (m.H > 0.55)).astype(F)


def face(m, skin): m.dome(0, -0.045, 0.125, 0.50, 0.17, skin, dirt=0.05); m.dome(0, -0.165, 0.022, 0.52, 0.06, skin, dirt=0.0)


def cape(m, col, step, trim):
    pts = [(-0.24, 0.05), (0.24, 0.05), (0.30 + 0.02 * step, 0.44), (0.10 + 0.03 * step, 0.52), (-0.10 + 0.03 * step, 0.50), (-0.30 + 0.02 * step, 0.44)]
    m.poly(pts, 0.46, trim, bev=0.05, dirt=0.1); m.poly(move(pts, 0, 0.008, 0, 0.93), 0.47, col, bev=0.05, dirt=0.15)


def human(m, i, step):
    skin = SKIN[i % 4]; coat, dark, h, kind = (("#2f4a58", "#22272b", "#2b1c12", 0), ("#a8602c", "#3a3d40", "#5a3a1e", 1), ("#6f7a5a", "#2e2a26", "#161311", 2), ("#c9cccb", "#4a4f55", "#8a5a2c", 0))[i]
    if i == 3 and not isinstance(step, str): cape(m, "#1f3b46", step, TEAL)
    body(m, step, coat, dark, skin); face(m, skin); hair(m, h, kind)
    for s in (-1, 1): m.box(s * 0.215, 0.05, 0.035, 0.075, 0.545, (TEAL, "#3a3d40", "#c9b06a", TEAL)[i], bev=0.012)
    if i == 1: m.box(0, 0.05, 0.15, 0.03, 0.55, "#d8d4c4", bev=0.01); m.lamp(0.16, 0.11, 0.018, "#fff4d8", 0.7, 2.5)


def augmented(m, i, step):
    skin = SKIN[(i + 1) % 4]; coat, dark, h, kind = (("#6b4a30", "#2c211a", "#1c1410", 0), ("#d5c8ab", "#4a3a2c", "#e8e0cc", 1), ("#3f3a34", "#201c19", "#5a3a1e", 0), ("#8a6236", "#2c211a", "#1c1410", 2))[i]
    if i == 3 and not isinstance(step, str): cape(m, "#4a2f1c", step, AMBER)
    body(m, step, coat, dark, skin, "#8d8272" if i != 1 else None, 1.0, i == 2); face(m, skin); hair(m, h, kind)
    m.box(0.085, -0.02, 0.055, 0.085, 0.70, "#a89a82", r=0.04, bev=0.03, gloss=0.7, dirt=0.05); m.lamp(0.10, -0.06, 0.020, AMBER, 1.0, 2.4); m.tube([(0.10, 0.05), (0.06, 0.13), (0.02, 0.17)], 0.012, 0.62, AMBER)
    for s in (-1, 1): m.lamp(s * 0.20, 0.06, 0.014, AMBER, 0.8, 2.4)


def synthetic(m, i, step):
    coat, dark = (("#4b4f59", "#1b1d22"), ("#b9bcc6", "#2a2c33"), ("#2b2d35", "#14151a"), ("#6a6f80", "#1b1d22"))[i]
    if i == 3 and not isinstance(step, str): cape(m, "#191a22", step, VIOLET)
    body(m, step, coat, dark, "#70747f", dark, 1.02, True); m.box(0, 0.05, 0.10, 0.10, 0.54, "#17181d", r=0.02, bev=0.02, gloss=0.6); m.lamp(0, 0.05, 0.030, VIOLET, 1.0, 2.4)
    m.poly(ngon(0, -0.02, 0.145, 6, 0.5236), 0.66, coat, bev=0.05, gloss=0.6, dirt=0.05); m.poly(ngon(0, -0.02, 0.085, 6, 0.5236), 0.69, dark, bev=0.02, gloss=0.8, dirt=0.0); m.box(0, -0.125, 0.075, 0.014, 0.66, BLACK, bev=0.004); [m.lamp(s * 0.035, -0.128, 0.016, VIOLET, 1.0, 2.2) for s in (-1, 0, 1)]
    for s in (-1, 1): m.disc(s * 0.27, 0.06, 0.075, 0.53, dark, bev=0.03, gloss=0.6)


def one(kind, i):
    def f():
        for n, step in enumerate((0.0, 0.75, 0.0, -0.75, 0.0)):
            if n in (2, 4): continue
            shot(kind, i, step, str(n))
        for pose in ("sit", "talk", "work", "lie"): shot(kind, i, pose, pose)
    return f


def shot(kind, i, step, name):
    m = Model(96, 5, 60 + i)
    kind(m, i, step)
    m.weather(edge=0.12, low=0.2, streak=0.04); m.finish(f"{kind.__name__}{i + 1}_{name}", elev=58, expo=0.74, reach=0.6, shadow_=False)


if __name__ == "__main__":
    run({f"{k.__name__}{i + 1}": one(k, i) for k in (human, augmented, synthetic) for i in range(4)})
