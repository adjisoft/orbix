"""Ships. python3 ships.py [name ...]"""
import json
import math
import sys

from kit import *

WHITE, LIGHT, GREY, DARK = "#dfe2e1", "#b9bfc3", "#868e95", "#454c53"
RED, GREEN, WARM = "#ff3b30", "#4dff88", "#fff0c8"


def sparrow(k):
    orange = "#f0802a"
    # lower frame, visible around the armour
    frame = sym([(0, -0.98), (0.07, -0.97), (0.20, -0.52), (0.33, -0.20), (0.80, 0.42), (0.86, 0.50), (0.86, 0.80), (0.74, 0.83),
                 (0.56, 0.70), (0.44, 0.72), (0.40, 0.84), (0, 0.84)], 0.03)
    k.plate(frame, "#5f676e", 0.03, 0.012, z=0)
    k.panels(frame, (0, -1, 0.9, 0.9), 0.13, 1, mirror=True, dark=0.5)
    k.both(lambda: k.nozzle(0.235, 1.0, 0.27, 0.24, z=0.0))

    def wing():
        w = poly([(0.24, -0.26), (0.345, -0.15), (0.79, 0.45), (0.79, 0.74), (0.56, 0.62), (0.30, 0.64)], 0.02)
        k.plate(w, WHITE, 0.035, 0.03, z=0.03)
        k.panels(w, (0.2, -0.3, 0.9, 0.8), 0.24, 3, rivets=0.4, dark=0.3)
        # orange outer panel
        tip = poly([(0.60, 0.215), (0.79, 0.465), (0.79, 0.735), (0.60, 0.635)], 0.012)
        k.fill(tip, orange)
        k.groove(lines([[(0.60, 0.18), (0.60, 0.7)]]), 0.010, 0.006, 0.6, clip=w)
        k.fill(poly([(0.555, 0.15), (0.58, 0.19), (0.58, 0.66), (0.555, 0.65)]), orange, 0.9, clip=w)
        # flap
        k.groove(lines([[(0.33, 0.52), (0.79, 0.60)], [(0.45, 0.54), (0.45, 0.68)]]), 0.010, 0.006, 0.6, clip=w)
        # wing pod
        k.plate(rrect(0.84, 0.50, 0.075, 0.46, 0.035), LIGHT, 0.05, prof=cyl(0.84, 0.04), z=0.03, gloss=0.4)
        k.fill(rrect(0.84, 0.33, 0.09, 0.05), orange, clip=rrect(0.84, 0.50, 0.075, 0.46, 0.035))
        k.plate(rrect(0.84, 0.23, 0.022, 0.13, 0.008), "#3a4047", 0.02, prof=cyl(0.84, 0.012), z=0.04, gloss=0.6)
        k.lamp(0.84, 0.70, 0.014, RED if k.m.xx < 0 else GREEN)
        k.vent(0.40, 0.26, 0.10, 0.17, 5)
    k.both(wing)

    def nacelle():
        body = poly([(0.10, 0.02), (0.31, 0.02), (0.375, 0.16), (0.375, 0.72), (0.34, 0.84), (0.13, 0.84), (0.10, 0.72)], 0.03)
        k.plate(body, LIGHT, 0.12, prof=cyl(0.2375, 0.155, 0.35), z=0.04, gloss=0.35)
        k.panels(body, (0.08, 0, 0.4, 0.86), 0.2, 5, tint=0.13, dark=0.3)
        k.fill(rrect(0.2375, 0.66, 0.3, 0.035), orange, clip=body)
        k.fill(rrect(0.2375, 0.71, 0.3, 0.016), orange, clip=body)
        # intake
        k.plate(poly([(0.13, 0.05), (0.295, 0.05), (0.335, 0.15), (0.13, 0.15)], 0.015), "#101418", -0.05, 0.01, wear=0)
        k.vent(0.2375, 0.45, 0.13, 0.22, 7)
    k.both(nacelle)

    body = sym([(0, -0.95), (0.045, -0.94), (0.145, -0.52), (0.205, -0.18), (0.175, 0.30), (0.12, 0.78), (0, 0.80)], 0.03)
    k.plate(body, WHITE, 0.15, 0.17, z=0.055, gloss=0.45)
    k.panels(body, (0, -1, 0.24, 0.8), 0.26, 7, mirror=True, rivets=0.35, dark=0.3)
    k.fill(sym([(0, -0.99), (0.10, -0.99), (0.10, -0.80), (0, -0.775)]), orange, clip=body)
    k.groove(lines([[(-0.2, -0.775), (0.2, -0.775)]]), 0.010, 0.006, 0.6, clip=body)
    k.fill(rrect(0, 0.22, 0.07, 0.72), orange, clip=body)
    k.both(lambda: k.fill(rrect(0.052, 0.22, 0.012, 0.72), orange, clip=body))
    glass = sym([(0, -0.66), (0.045, -0.63), (0.088, -0.40), (0.082, -0.24), (0.05, -0.17), (0, -0.165)], 0.03)
    k.canopy(glass, (-0.09, -0.66, 0.09, -0.16), [[(-0.1, -0.46), (0.1, -0.46)], [(-0.1, -0.30), (0.1, -0.30)]])
    k.plate(rrect(0, 0.0, 0.11, 0.13, 0.025), LIGHT, 0.014, 0.014)
    k.groove(circ(0, 0, 0.034), 0.010, 0.006)
    k.vent(0, 0.50, 0.075, 0.12, 4)
    k.lamp(0, 0.30, 0.013, WARM)
    k.both(lambda: (k.rcs(0.108, -0.70, 1.3, 0.020), k.rcs(0.52, 0.02, 0.95, 0.024)))


def mule(k):
    ochre, teal, rust = "#d79a2b", "#4c8f8d", "#a9553a"
    # spine and crossbars
    k.plate(rrect(0, 0.08, 0.20, 1.5, 0.02), "#565e65", 0.06, 0.02, z=0)
    for y in (-0.40, -0.02, 0.36):
        k.plate(rrect(0, y, 1.22, 0.07, 0.01), "#4b5359", 0.05, 0.02, z=0)
        k.groove(lines([[(x, y - 0.03), (x + 0.05, y + 0.03)] for x in np.arange(-0.60, 0.6, 0.05)]), 0.010, 0.02, 0.4,
                 clip=rrect(0, y, 1.22, 0.07))
    k.both(lambda: k.nozzle(0.47, 1.0, 0.21, 0.19, z=0.02))
    k.both(lambda: k.nozzle(0.165, 0.985, 0.25, 0.21, z=0.02))

    def pod(x, y, w, h, col, sd):
        p = rrect(x, y, w, h, 0.035)
        k.plate(p, col, 0.13, 0.035, z=0.02, gloss=0.3)
        k.groove(lines([[(x - w / 2, yy), (x + w / 2, yy)] for yy in np.linspace(y - h / 2 + 0.075, y + h / 2 - 0.075, 7)]),
                 0.016, 0.010, 0.22, clip=rrect(x, y, w - 0.07, h - 0.09))
        for sy in (-1, 1):
            k.plate(rrect(x, y + sy * (h / 2 - 0.03), w + 0.012, 0.030, 0.008), "#7e868c", 0.010, 0.006, gloss=0.5)
        k.plate(rrect(x, y, 0.045, h - 0.04, 0.008), "#7e868c", 0.010, 0.006, gloss=0.5)
        k.paint(lambda c: (c.set_source_rgba(1, 1, 1, 0.75), c.rectangle(x + 0.055, y - 0.07, 0.075, 0.05), c.fill(),
                           c.set_source_rgba(0, 0, 0, 0.5), c.rectangle(x + 0.055, y + 0.0, 0.03, 0.03), c.fill()))
    cols = [[ochre, rust, teal], [teal, ochre, "#b8bdbf"]]
    for sx, row in zip((1, -1), cols):
        for i, col in enumerate(row):
            pod(sx * 0.335, -0.21 + 0.38 * i, 0.40, 0.335, col, i)

    def side():
        # engine block with radiators
        e = poly([(0.02, 0.70), (0.60, 0.70), (0.63, 0.74), (0.63, 0.84), (0.57, 0.90), (0.02, 0.90)], 0.02)
        k.plate(e, "#8d949a", 0.17, 0.05, z=0.03)
        k.panels(e, (0, 0.68, 0.65, 0.92), 0.15, 2, tint=0.12)
        k.vent(0.47, 0.79, 0.17, 0.10, 4)
        k.vent(0.19, 0.79, 0.17, 0.10, 4)
        k.plate(rrect(0.60, 0.15, 0.045, 1.14, 0.015), "#9aa2a8", 0.10, 0.015, z=0.04)
        for y in (-0.40, -0.02, 0.36):
            k.plate(rrect(0.60, y, 0.07, 0.09, 0.012), "#c98d22", 0.02, 0.012)
        k.rcs(0.605, 0.17, 1.57, 0.028)
        k.lamp(0.605, 0.74, 0.016, RED if k.m.xx < 0 else GREEN)
    k.both(side)
    # spine tube on top
    k.plate(rrect(0, 0.17, 0.13, 1.12, 0.03), "#a5acb1", 0.12, prof=cyl(0, 0.07, 0.2), z=0.06)
    k.panels(rrect(0, 0.17, 0.13, 1.12, 0.03), (-0.07, -0.4, 0.07, 0.75), 0.11, 4)
    for y in (-0.02, 0.36):
        k.plate(rrect(0, y, 0.16, 0.06, 0.01), "#c98d22", 0.015, 0.01)
    k.plate(circ(0, 0.80, 0.075), "#c3c8cb", 0.05, prof=dome(0, 0.80, 0.075))
    # cab
    cab = sym([(0, -0.98), (0.24, -0.98), (0.40, -0.86), (0.45, -0.62), (0.45, -0.50), (0.38, -0.43), (0, -0.43)], 0.03)
    k.plate(cab, "#c2c7c9", 0.20, 0.09, z=0.03, gloss=0.4)
    k.panels(cab, (0, -1, 0.46, -0.42), 0.2, 6, mirror=True, rivets=0.4)
    stripe = rrect(0, -0.475, 1.0, 0.055)

    def hazard(c):
        c.set_source_rgb(*hexc("#e2a62c"))
        c.rectangle(-0.5, -0.51, 1.0, 0.06)
        c.fill()
        c.set_source_rgb(*hexc("#23272b"))
        for i in range(-12, 13):
            x = i * 0.08
            poly([(x, -0.51), (x + 0.04, -0.51), (x + 0.0, -0.45), (x - 0.04, -0.45)])(c)
        c.fill()
    k.paint(hazard, clip=lambda c: (cab(c), c.clip(), stripe(c)))
    k.fill(sym([(0, -0.72), (0.44, -0.72), (0.45, -0.66), (0, -0.66)]), ochre, clip=cab)
    glass = sym([(0, -0.935), (0.215, -0.935), (0.335, -0.845), (0.345, -0.79), (0.19, -0.80), (0, -0.805)], 0.018)
    k.canopy(glass, (-0.35, -0.935, 0.35, -0.79), [[(x, -1), (x * 1.08, -0.7)] for x in (-0.21, -0.07, 0.07, 0.21)], rim=0.017)
    k.plate(rrect(0.0, -0.585, 0.17, 0.10, 0.02), "#9aa1a6", 0.02, 0.014)
    k.groove(circ(0, -0.585, 0.034), 0.009, 0.006)
    k.both(lambda: (k.vent(0.26, -0.585, 0.12, 0.08, 3), k.rcs(0.435, -0.72, 1.4, 0.026), k.lamp(0.15, -0.965, 0.014, WARM)))


def kestrel(k):
    blue, deep = "#2f6fd0", "#1d3f7d"
    k.both(lambda: k.nozzle(0.135, 0.97, 0.21, 0.24, z=0.02, glow="#9fc8ff"))
    k.both(lambda: k.nozzle(0.90, 0.70, 0.085, 0.10, z=0.02, glow="#9fc8ff"))

    def wing():
        under = poly([(0.10, -0.12), (0.30, 0.06), (0.88, 0.36), (0.88, 0.60), (0.58, 0.60), (0.40, 0.78), (0.10, 0.80)], 0.015)
        k.plate(under, "#596169", 0.03, 0.012, z=0)
        w = poly([(0.10, -0.16), (0.27, 0.04), (0.86, 0.34), (0.86, 0.55), (0.55, 0.55), (0.36, 0.71), (0.10, 0.72)], 0.015)
        k.plate(w, WHITE, 0.04, 0.03, z=0.025)
        k.panels(w, (0.08, -0.2, 0.9, 0.75), 0.24, 2, rivets=0.4, dark=0.3)
        k.fill(poly([(0.40, 0.0), (0.56, 0.1), (0.56, 0.7), (0.40, 0.7)]), blue, clip=w)
        k.fill(poly([(0.60, 0.1), (0.625, 0.1), (0.625, 0.7), (0.60, 0.7)]), blue, clip=w)
        k.fill(poly([(0.80, 0.2), (0.9, 0.2), (0.9, 0.7), (0.80, 0.7)]), deep, clip=w)
        k.groove(lines([[(0.12, 0.58), (0.36, 0.57), (0.50, 0.47), (0.86, 0.47)]]), 0.010, 0.006, 0.6, clip=w)
        # long gun pod
        k.plate(rrect(0.90, 0.02, 0.030, 0.42, 0.008), "#3b4249", 0.03, prof=cyl(0.90, 0.015), z=0.03, gloss=0.7)
        pod = poly([(0.875, 0.12), (0.925, 0.12), (0.955, 0.24), (0.955, 0.58), (0.93, 0.63), (0.87, 0.63), (0.845, 0.58), (0.845, 0.24)], 0.02)
        k.plate(pod, LIGHT, 0.06, prof=cyl(0.90, 0.056), z=0.03, gloss=0.5)
        k.fill(rrect(0.90, 0.33, 0.12, 0.07), blue, clip=pod)
        k.lamp(0.90, 0.53, 0.013, RED if k.m.xx < 0 else GREEN)
        k.vent(0.30, 0.32, 0.12, 0.15, 5)
        # slanted fin
        fin = poly([(0.285, 0.40), (0.325, 0.47), (0.355, 0.86), (0.325, 0.90), (0.285, 0.74)], 0.008)
        k.plate(fin, blue, 0.05, 0.02, z=0.12)
        k.fill(rrect(0.33, 0.84, 0.1, 0.05), "#e8ecee", clip=fin)
        # canard
        cn = poly([(0.08, -0.56), (0.27, -0.42), (0.27, -0.36), (0.08, -0.40)], 0.008)
        k.plate(cn, blue, 0.03, 0.012, z=0.03)
    k.both(wing)

    def intake():
        b = poly([(0.06, -0.20), (0.20, -0.15), (0.245, 0.0), (0.245, 0.68), (0.215, 0.78), (0.06, 0.78)], 0.02)
        k.plate(b, LIGHT, 0.10, prof=cyl(0.14, 0.107, 0.4), z=0.05)
        k.panels(b, (0.05, -0.2, 0.26, 0.8), 0.2, 4, dark=0.3)
        k.plate(poly([(0.09, -0.175), (0.195, -0.135), (0.225, -0.05), (0.09, -0.05)], 0.01), "#101418", -0.05, 0.008, wear=0)
        k.vent(0.155, 0.60, 0.11, 0.16, 5)
    k.both(intake)
    body = sym([(0, -0.985), (0.022, -0.98), (0.075, -0.74), (0.125, -0.45), (0.135, -0.10), (0.095, 0.50), (0.05, 0.80), (0, 0.80)], 0.03)
    k.plate(body, WHITE, 0.13, 0.12, z=0.07, gloss=0.5)
    k.panels(body, (0, -1, 0.15, 0.8), 0.24, 7, mirror=True, dark=0.3)
    k.fill(sym([(0, -1), (0.1, -1), (0.1, -0.78), (0, -0.73)]), deep, clip=body)
    k.fill(sym([(0.0, 0.0), (0.035, 0.05), (0.035, 0.9), (0, 0.9)]), blue, clip=body)
    k.both(lambda: k.fill(poly([(0.095, -0.70), (0.13, -0.5), (0.14, 0.05), (0.105, 0.05), (0.10, -0.45), (0.07, -0.72)]), blue, clip=body))
    glass = sym([(0, -0.62), (0.035, -0.59), (0.068, -0.40), (0.062, -0.22), (0.03, -0.13), (0, -0.125)], 0.02)
    k.canopy(glass, (-0.07, -0.62, 0.07, -0.12), [[(-0.1, -0.42), (0.1, -0.42)]], rim=0.018)
    # light bar
    k.plate(rrect(0, 0.10, 0.27, 0.055, 0.015), "#2a3036", 0.03, 0.01, z=0.20)
    k.both(lambda: [k.lamp(x, 0.10, 0.017, "#ff3044" if k.m.xx < 0 else "#3f8cff", 4.0, 1.4) for x in (0.045, 0.095)])
    k.plate(rrect(0, 0.33, 0.07, 0.11, 0.015), LIGHT, 0.012, 0.01)
    k.both(lambda: k.rcs(0.076, -0.755, 1.35, 0.017))


def fang(k):
    red, dark, black = "#9c2a25", "#6d1c1d", "#2c2f34"
    bare, patch = "#8d9196", "#7f8478"
    k.nozzle(0.30, 0.95, 0.28, 0.24, z=0.02, glow="#ffb070")
    k.nozzle(-0.30, 0.95, 0.28, 0.24, z=0.02, glow="#ffb070")
    k.nozzle(-0.60, 0.80, 0.16, 0.16, z=0.02, glow="#ffb070")

    def arm(sx, damaged):
        with k.at(sx=sx):
            outer = [(0.16, 0.30), (0.62, -0.02), (0.60, -0.38), (0.40, -0.88), (0.36, -0.98), (0.47, -0.92), (0.72, -0.55), (0.86, -0.08),
                     (0.82, 0.34), (0.62, 0.62), (0.48, 0.74), (0.16, 0.74)]
            if damaged:  # the left horn lost its point and was capped with a plate
                outer = [(0.16, 0.30), (0.62, -0.02), (0.60, -0.38), (0.50, -0.66), (0.61, -0.72), (0.72, -0.55), (0.86, -0.08),
                         (0.82, 0.34), (0.62, 0.62), (0.48, 0.74), (0.16, 0.74)]
            a = poly(outer, 0.03)
            k.plate(a, black, 0.03, 0.012, z=0)
            top = poly([(0.18, 0.30), (0.645, 0.02), (0.635, -0.38), (0.52 if damaged else 0.42, -0.67 if damaged else -0.88),
                        (0.60 if damaged else 0.46, -0.70 if damaged else -0.89), (0.70, -0.54), (0.835, -0.08), (0.795, 0.32), (0.60, 0.59), (0.47, 0.70), (0.18, 0.70)], 0.02)
            k.plate(top, red, 0.10, 0.075, z=0.02, gloss=0.35)
            k.panels(top, (0.15, -0.95, 0.88, 0.75), 0.25, 3 + damaged, tint=0.2, dark=0.45, rivets=0.5)
            # overlapping armour scales on the outside
            for i, (y, x0, x1) in enumerate([(0.36, 0.56, 0.80), (0.12, 0.62, 0.86), (-0.12, 0.655, 0.85), (-0.36, 0.63, 0.79)]):
                sc = poly([(x0, y - 0.10), (x1 - 0.02, y - 0.16), (x1, y + 0.05), (x0 + 0.02, y + 0.09)], 0.015)
                col = bare if damaged and i == 1 else (dark if i % 2 else red)
                k.plate(sc, col, 0.035, 0.02, gloss=0.45, clip=a)
            if damaged:
                p = poly([(0.485, -0.61), (0.60, -0.745), (0.70, -0.60), (0.655, -0.50), (0.60, -0.49)], 0.012)
                k.plate(p, patch, 0.03, 0.014, gloss=0.5)
                k.groove(group(*[circ(x, y, 0.010) for x, y in ((0.515, -0.61), (0.595, -0.70), (0.67, -0.60), (0.61, -0.52))]), depth=0.006, stroke=False)
                q = poly([(0.23, 0.38), (0.42, 0.27), (0.46, 0.50), (0.25, 0.55)], 0.01)
                k.plate(q, bare, 0.016, 0.01, gloss=0.55)
                k.groove(group(*[circ(x, y, 0.009) for x, y in ((0.26, 0.40), (0.40, 0.31), (0.43, 0.48), (0.27, 0.52))]), depth=0.006, stroke=False)
                k.groove(lines([[(0.44, 0.30), (0.49, 0.36), (0.47, 0.41), (0.52, 0.47)]]), 0.012, 0.01, 0.8)
            else:
                k.vent(0.36, 0.42, 0.17, 0.16, 5, -0.25)
                # gun along the inside of the horn
                k.plate(rrect(0.592, -0.40, 0.034, 0.40, 0.006), "#7c848b", 0.03, prof=cyl(0.592, 0.017), z=0.08, gloss=0.7)
                k.plate(rrect(0.61, -0.16, 0.10, 0.24, 0.015), "#6b737a", 0.05, 0.02, z=0.08)
                k.fill(poly([(0.40, -0.95), (0.55, -0.95), (0.62, -0.72), (0.44, -0.72)]), "#d8d2c4", clip=top)
    arm(1, 0)
    arm(-1, 1)
    # bolted-on engine on the left
    k.plate(rrect(-0.60, 0.54, 0.17, 0.28, 0.03), patch, 0.12, prof=cyl(-0.60, 0.09, 0.2), z=0.04)
    for y in (0.46, 0.60):
        k.plate(rrect(-0.60, y, 0.19, 0.03, 0.006), "#c0923a", 0.012, 0.006, gloss=0.6)
    for sx in (1, -1):
        with k.at(sx=sx):
            n = poly([(0.15, 0.34), (0.43, 0.34), (0.46, 0.42), (0.45, 0.74), (0.15, 0.76)], 0.03)
            if sx > 0:
                k.vent(0.30, 0.66, 0.22, 0.07, 3)
            else:
                k.radiator(rrect(0.30, 0.655, 0.24, 0.10, 0.012), (0.18, 0.605, 0.42, 0.705), 9, "#8b7f73", fins="x")
            k.fill(rrect(0.30, 0.735, 0.30, 0.02), "#17191c", 0.6, clip=n)
    # body, a short blunt skull shape
    body = sym([(0, -0.42), (0.07, -0.41), (0.165, -0.22), (0.21, 0.10), (0.20, 0.60), (0.13, 0.80), (0, 0.80)], 0.03)
    k.plate(body, dark, 0.16, 0.12, z=0.05, gloss=0.35)
    k.panels(body, (0, -0.45, 0.22, 0.8), 0.22, 9, mirror=True, tint=0.2, dark=0.45, rivets=0.5)
    k.fill(sym([(0, -0.5), (0.06, -0.5), (0.05, -0.31), (0, -0.28)]), "#d8d2c4", clip=body)
    k.both(lambda: k.plate(poly([(0.10, 0.20), (0.185, 0.14), (0.185, 0.50), (0.10, 0.56)], 0.012), red, 0.03, 0.016))
    glass = sym([(0, -0.23), (0.05, -0.20), (0.095, 0.0), (0.075, 0.085), (0, 0.10)], 0.02)
    k.canopy(glass, (-0.095, -0.23, 0.095, 0.10), [[(-0.1, -0.06), (0.1, -0.06)], [(0, -0.3), (0, -0.06)]], sky="#ffd08a", tint="#2a1408")
    k.vent(0, 0.36, 0.10, 0.18, 5)
    # war marks
    k.paint(lambda c: [(poly([(x, -0.33 + i * 0.001), (x + 0.03, -0.35), (x + 0.075, -0.17), (x + 0.045, -0.15)])(c), c.set_source_rgba(0.85, 0.82, 0.76, 0.85), c.fill())
                       for i, x in enumerate((0.68, 0.73))])
    k.lamp(0.80, 0.16, 0.014, RED)
    k.lamp(-0.80, 0.16, 0.014, RED)
    k.rcs(0.25, 0.27, -0.55, 0.024)
    k.rcs(-0.25, 0.27, 0.55, 0.024)
    k.plate(rrect(0.13, 0.62, 0.014, 0.30, 0.004), "#6e757b", 0.03, z=0.16, prof=cyl(0.13, 0.007))


def heron(k):
    teal, deep = "#2f9f9a", "#1c5f63"
    k.both(lambda: k.nozzle(0.115, 0.985, 0.175, 0.20, z=0.03, glow="#7fffe8"))
    k.both(lambda: k.nozzle(0.415, 0.80, 0.125, 0.15, z=0.02, glow="#7fffe8"))

    def wing():
        # long gull wing swept back, trailing radiator feathers
        spar = smooth([(0.10, 0.02), (0.34, -0.10), (0.60, -0.02), (0.82, 0.24), (0.93, 0.58), (0.945, 0.80), (0.90, 0.82), (0.82, 0.60), (0.66, 0.40), (0.42, 0.42), (0.12, 0.50)], 0.9)
        for f, box in ((poly([(0.52, 0.30), (0.665, 0.30), (0.695, 0.64), (0.52, 0.60)], 0.012), (0.5, 0.30, 0.7, 0.64)),
                       (poly([(0.685, 0.30), (0.83, 0.42), (0.865, 0.68), (0.715, 0.645)], 0.012), (0.68, 0.30, 0.9, 0.68))):
            k.radiator(f, box, 13, "#a3adb2", 0.014, z=0.0)
        k.stroke(lines([[(0.50, 0.585), (0.70, 0.628), (0.90, 0.676)]]), teal, 0.03, clip=group(
            poly([(0.52, 0.30), (0.665, 0.30), (0.695, 0.64), (0.52, 0.60)]), poly([(0.685, 0.30), (0.83, 0.42), (0.865, 0.68), (0.715, 0.645)])))
        k.plate(spar, WHITE, 0.055, 0.05, z=0.025, gloss=0.45)
        k.panels(spar, (0.1, -0.1, 0.96, 0.84), 0.25, 2, dark=0.3)
        lead = smooth([(0.10, 0.02), (0.34, -0.10), (0.60, -0.02), (0.82, 0.24), (0.93, 0.58), (0.945, 0.80)], 0.9, closed=False)
        k.stroke(lead, teal, 0.085, clip=spar)
        k.stroke(smooth([(0.10, 0.10), (0.34, -0.02), (0.56, 0.05), (0.76, 0.28), (0.87, 0.58), (0.89, 0.80)], 0.9, closed=False), teal, 0.012, clip=spar)
        k.lamp(0.915, 0.74, 0.013, RED if k.m.xx < 0 else GREEN)
        # drop tank with engine
        tank = smooth([(0.415, -0.06), (0.465, 0.02), (0.49, 0.22), (0.485, 0.46), (0.46, 0.66), (0.415, 0.70), (0.37, 0.66), (0.345, 0.46), (0.34, 0.22), (0.365, 0.02)])
        k.plate(tank, WHITE, 0.10, prof=cyl(0.415, 0.077), z=0.05, gloss=0.55)
        for y in (0.10, 0.30, 0.50):
            k.plate(rrect(0.415, y, 0.17, 0.022, 0.004), "#8f989d", 0.008, 0.006, clip=tank)
        k.fill(rrect(0.415, 0.0, 0.2, 0.11), teal, clip=tank)
    k.both(wing)
    # neck and body
    neck = sym([(0, -0.985), (0.012, -0.98), (0.016, -0.86), (0, -0.86)])
    k.plate(neck, "#8b949a", 0.03, prof=cyl(0, 0.018), z=0.08, gloss=0.6)
    body = symsmooth([(0, -0.885), (0.034, -0.86), (0.068, -0.74), (0.096, -0.56), (0.116, -0.36), (0.140, -0.16), (0.180, 0.06), (0.212, 0.30), (0.20, 0.56), (0.17, 0.78), (0.10, 0.84), (0, 0.85)])
    k.plate(body, WHITE, 0.16, 0.13, z=0.055, gloss=0.5)
    k.panels(body, (0, -0.9, 0.23, 0.86), 0.25, 7, mirror=True, dark=0.3, rivets=0.25)
    k.both(lambda: k.stroke(smooth([(0.074, -0.62), (0.094, -0.48), (0.110, -0.30), (0.134, -0.12), (0.168, 0.08), (0.194, 0.30), (0.18, 0.56), (0.15, 0.78)], closed=False), teal, 0.030, clip=body))
    k.fill(rrect(0, -0.845, 0.3, 0.085), teal, clip=body)
    k.both(lambda: k.vent(0.115, 0.70, 0.08, 0.10, 4))
    glass = symsmooth([(0, -0.765), (0.040, -0.73), (0.056, -0.64), (0.045, -0.555), (0, -0.53)])
    k.canopy(glass, (-0.056, -0.765, 0.056, -0.53), [[(-0.1, -0.68), (0.1, -0.68)], [(-0.1, -0.60), (0.1, -0.60)]], rim=0.017)
    # observation dome and sensor dish
    k.plate(circ(0, 0.10, 0.115), "#7d868c", 0.018, 0.010, gloss=0.5)
    k.canopy(circ(0, 0.10, 0.088), (-0.088, 0.012, 0.088, 0.188), [[(0, 0), (0, 0.2)], [(-0.1, 0.10), (0.1, 0.10)]], rim=0.012, h=0.07)
    k.plate(circ(0, 0.42, 0.125), "#c9cfd1", -0.05, prof=dome(0, 0.42, 0.125), gloss=0.5)
    k.groove(circ(0, 0.42, 0.118), 0.012, -0.01, 0.0)
    k.groove(circ(0, 0.42, 0.07), 0.006, 0.003, 0.35)
    k.plate(lambda c: [(c.move_to(0, 0.42), c.line_to(0.115 * math.cos(a), 0.42 + 0.115 * math.sin(a))) for a in (0.5, 2.6, 4.7)], "#596268", 0.03, 0, stroke=0.010)
    k.plate(circ(0, 0.42, 0.024), deep, 0.05, 0.014, gloss=0.7)
    k.lamp(0, -0.34, 0.012, WARM)
    k.lamp(0, 0.70, 0.014, "#7fffe8")
    k.both(lambda: (k.rcs(0.108, -0.45, 1.45, 0.017), k.rcs(0.19, 0.0, 1.0, 0.020)))
    k.both(lambda: k.glow(lambda c: [(circ(0.075 + 0.007 * i, -0.24 + 0.05 * i, 0.0075)(c), c.set_source_rgb(*hexc("#ffe2a0")), c.fill()) for i in range(4)], 0.9))


SHIPS = {
    "sparrow": (sparrow, dict(wear=0.5, grime=0.22)),
    "mule": (mule, dict(wear=0.7, grime=0.34)),
    "kestrel": (kestrel, dict(wear=0.35, grime=0.15)),
    "fang": (fang, dict(wear=0.9, grime=0.42, exposure=1.25)),
    "heron": (heron, dict(wear=0.3, grime=0.12)),
}


def make(name, size=256, ss=4):
    fn, opt = SHIPS[name]
    return fitted(fn, size, ss, 7 + list(SHIPS).index(name), **opt)


if __name__ == "__main__":
    engines = {}
    for n in sys.argv[1:] or SHIPS:
        k, img = make(n)
        write_png(f"{OUT}/ship_{n}.png", img)
        engines[f"ship_{n}"] = [[round(v, 4) for v in e] for e in sorted(k.nozzles)]
    if len(engines) == len(SHIPS):
        rows = ",\n".join(f'  "{n}": {json.dumps(e)}' for n, e in engines.items())
        open(f"{OUT}/engines.json", "w").write("{\n" + rows + "\n}\n")
