"""Small objects, 128 px. python3 objects.py [name ...]"""
import random
import sys

from kit import *
from stations import solar, truss, pol

T = math.tau


def cargo(k):
    p = poly([(-0.42, -0.98), (0.42, -0.98), (0.56, -0.84), (0.56, 0.84), (0.42, 0.98), (-0.42, 0.98), (-0.56, 0.84), (-0.56, -0.84)], 0.04)
    k.plate(p, "#b9c0c4", 0.50, prof=cyl(0, 0.585, 0.15), z=0, gloss=0.5)
    k.fill(rrect(0, 0, 1.2, 1.10), "#d98a2b", clip=p)
    # pressed ribs on the drum
    for x in (-0.36, -0.12, 0.12, 0.36):
        for y in (-0.33, 0.33):
            k.plate(rrect(x, y, 0.11, 0.36, 0.04), "#d98a2b", 0.05, 0.03, vary=0)
    for y in (-0.62, 0.0, 0.62):
        k.plate(rrect(0, y, 1.16, 0.13, 0.02), "#69727a", 0.06, 0.03, gloss=0.6)
    for y in (-0.62, 0.62):
        for x in (-0.44, -0.15, 0.15, 0.44):
            k.plate(circ(x, y, 0.035), "#c5cbce", 0.03, 0.02)
    k.groove(lines([[(-0.6, y), (0.6, y)] for y in (-0.84, 0.84)]), 0.03, 0.02, 0.5, clip=p)
    # handles, label panel, status lamps
    for y in (-0.91, 0.91):
        k.plate(rrect(0, y, 0.34, 0.07, 0.02), "#3b434a", 0.05, 0.02)
    k.plate(rrect(0, 0, 0.44, 0.27, 0.03), "#2c343a", 0.04, 0.025)
    k.fill(rrect(0.0, 0.0, 0.34, 0.17, 0.02), "#113a3a")
    k.glow(lambda c: (c.set_source_rgb(*hexc("#61e0d6")), [c.rectangle(-0.14, -0.055 + 0.045 * i, w, 0.022) for i, w in enumerate((0.26, 0.17, 0.22))], c.fill()), 0.9)
    k.lamp(-0.42, 0.0, 0.045, "#61e0d6", 3.5, 1.2)
    k.lamp(0.42, 0.0, 0.045, "#61e0d6", 3.5, 1.2)


def beacon(k):
    for i in range(3):
        with k.at(rot=i * T / 3):
            k.plate(rrect(0, 0.36, 0.06, 0.30), "#9aa2a8", 0.06, prof=cyl(0, 0.035), z=0)
            v = poly([(-0.17, 0.42), (0.17, 0.42), (0.25, 0.93), (-0.25, 0.93)], 0.02)
            k.plate(v, "#c4a767", 0.03, 0.012, z=0)

            def cells(c):
                for r in range(5):
                    for q in range(4):
                        y0, y1 = 0.445 + r * 0.095, 0.445 + r * 0.095 + 0.080
                        w0, w1 = 0.15 + (y0 - 0.42) * 0.157, 0.15 + (y1 - 0.42) * 0.157
                        a, b = (q - 2) / 2 + 0.03, (q - 1) / 2 - 0.03
                        poly([(a * w0, y0), (b * w0, y0), (b * w1, y1), (a * w1, y1)])(c)
                        s = 0.03 * ((q * 7 + r * 3) % 4)
                        c.set_source_rgb(0.12 + s, 0.22 + s, 0.46 + s)
                        c.fill()
            k.paint(cells, gloss=0.8)
        with k.at(rot=i * T / 3 + T / 6):
            k.plate(rrect(0, 0.46, 0.028, 0.44), "#b9c0c4", 0.04, prof=cyl(0, 0.016), z=0, gloss=0.6)
            k.lamp(0, 0.68, 0.040, "#ff4538", 3.5)
    k.plate(ngon(0, 0, 0.335, 6, 0, 0.03), "#d3d7d8", 0.20, 0.07, z=0.02, gloss=0.5)
    k.groove(lines([[pol(0.2, i * T / 6), pol(0.34, i * T / 6)] for i in range(6)]), 0.016, 0.014, 0.55)
    for i in range(6):
        k.fill(sector(0.25, 0.285, i * T / 6 + 0.15, (i + 1) * T / 6 - 0.15), "#d98a2b" if i % 2 else "#59626a")
    k.plate(circ(0, 0, 0.20), "#59626a", 0.05, 0.03, gloss=0.6)
    k.plate(circ(0, 0, 0.15), "#7a4a10", 0.09, prof=dome(0, 0, 0.16), gloss=1.0, wear=0)

    def lens(c):
        g = cairo.RadialGradient(-0.03, -0.03, 0, 0, 0, 0.32)
        for t, r, gg, b, a in ((0, 1, 1, 0.92, 1), (0.18, 1, 0.85, 0.5, 1), (0.42, 1, 0.62, 0.2, 0.85), (0.5, 1, 0.6, 0.2, 0.4), (1, 1, 0.6, 0.2, 0)):
            g.add_color_stop_rgba(t, r, gg, b, a)
        c.set_source(g)
        circ(0, 0, 0.32)(c)
        c.fill()
    k.glow(lens, 1.1)


def satellite(k):
    k.plate(rrect(0, 0.10, 1.90, 0.05), "#a9b0b5", 0.05, prof=cyl(0, 9), z=0.0)
    for s in (-1, 1):
        solar(k, s * 0.66, 0.10, 0.62, 0.50, 6, 5, 0.0, blanket=2)
        k.plate(rrect(s * 0.66, 0.10, 0.66, 0.035), "#c3c9cc", 0.03, 0.01)
    # foil body
    body = rrect(0, 0.14, 0.44, 0.74, 0.03)
    k.plate(body, "#d09a35", 0.24, 0.05, z=0.02, gloss=0.8, wear=0.2)
    M, b = k.mask(body)
    k.H[b] += (fbm(k.S, k.S, k.px(0.16), 9, 4)[b] - 0.5) * 0.09 * k.fit[0] * M  # crinkled insulation
    k.groove(lines([[(-0.3, 0.14), (0.3, 0.14)]]), 0.014, 0.012, 0.4, clip=body)
    k.plate(rrect(0, 0.36, 0.28, 0.17, 0.02), "#cfd4d6", 0.03, 0.015)
    k.vent(0, 0.36, 0.20, 0.09, 3)
    k.plate(rrect(0, 0.56, 0.16, 0.14, 0.02), "#5c656c", 0.08, prof=cyl(0, 0.085), z=0.05)
    k.plate(poly([(-0.055, 0.62), (0.055, 0.62), (0.10, 0.74), (-0.10, 0.74)]), "#8a8f94", 0.06, prof=cyl(0, 0.10), z=0.04, gloss=0.7)
    # dish
    k.plate(rrect(0, -0.28, 0.07, 0.24), "#6b747b", 0.05, 0.01, z=0.08)
    k.plate(circ(0, -0.52, 0.30), "#e4e7e7", -0.16, prof=dome(0, -0.52, 0.305), z=0.28, gloss=0.5)
    k.plate(circ(0, -0.52, 0.29), "#b4bbbf", 0.02, 0.01, stroke=0.025)
    k.groove(circ(0, -0.52, 0.17), 0.012, 0.008, 0.25)
    k.plate(lambda c: [(c.move_to(0, -0.52), c.line_to(0.28 * math.cos(a), -0.52 + 0.28 * math.sin(a))) for a in (0.52, 2.62, 4.71)], "#515b63", 0.06, 0, stroke=0.024)
    k.plate(circ(0, -0.52, 0.055), "#38424a", 0.10, 0.03, gloss=0.6)
    k.lamp(-0.14, 0.045, 0.034, "#ff4538", 3.5)
    k.lamp(0.14, 0.045, 0.034, "#61e0d6", 3.5)


def wreck(k):
    rnd = random.Random(4)
    with k.at(0, 0, 0.45):
        # torn inner structure
        inner = poly([(-0.48, -0.62), (-0.10, -0.93), (0.16, -0.60), (0.22, -0.30), (0.52, -0.24), (0.40, 0.02), (0.60, 0.28), (0.30, 0.42),
                      (0.34, 0.74), (0.04, 0.66), (-0.12, 0.90), (-0.30, 0.62), (-0.55, 0.56), (-0.60, -0.10)], 0.01)
        k.plate(inner, "#3a3f45", 0.05, 0.02, z=0)
        for i in range(8):  # bare ribs
            y = -0.55 + i * 0.165
            k.plate(rrect(0.05, y, 0.90 + rnd.uniform(-0.15, 0.15), 0.040, 0.008), "#878e94", 0.07, 0.014, z=0.02, clip=inner)
        for x in (-0.05, 0.22):
            k.plate(rrect(x, 0, 0.05, 1.7), "#767e85", 0.09, 0.015, z=0.02, clip=inner)
        for pts in ([(0.10, -0.40), (0.30, -0.30), (0.47, -0.36), (0.62, -0.28)], [(0.12, 0.45), (0.34, 0.50), (0.46, 0.64)], [(0.05, 0.50), (0.02, 0.78), (0.10, 0.95)]):
            k.plate(smooth(pts, closed=False), rnd.choice(["#a9553a", "#c0923a", "#4c8f8d"]), 0.04, 0.012, z=0.05, stroke=0.032, cap=cairo.LINE_CAP_ROUND)
        # surviving skin with a jagged edge
        skin = poly([(-0.50, -0.60), (-0.12, -0.90), (-0.02, -0.62), (-0.12, -0.44), (0.06, -0.30), (-0.04, -0.12), (0.16, 0.02), (0.02, 0.16),
                     (0.12, 0.34), (-0.10, 0.40), (-0.06, 0.60), (-0.22, 0.56), (-0.30, 0.60), (-0.54, 0.54), (-0.60, -0.10)], 0.006)
        k.plate(skin, "#c3c7c8", 0.10, 0.05, z=0.10, gloss=0.4)
        k.panels(skin, (-0.62, -0.92, 0.2, 0.62), 0.30, 2, tint=0.2, dark=0.5, width=0.018, depth=0.008, rivets=0.3)
        k.fill(poly([(-0.62, -0.30), (0.20, -0.30), (0.20, -0.14), (-0.62, -0.14)]), "#c2572c", clip=skin)
        k.fill(rrect(-0.2, -0.08, 0.9, 0.035), "#c2572c", clip=skin)
        k.vent(-0.34, 0.18, 0.24, 0.22, 4)
        k.plate(circ(-0.33, -0.48, 0.065), "#14191f", -0.05, 0.01, wear=0)
        # scorching along the tear

        def burn(c):
            for x, y, r in ((0.02, -0.55, 0.30), (0.08, -0.15, 0.27), (0.14, 0.22, 0.30), (-0.08, 0.55, 0.28)):
                g = cairo.RadialGradient(x, y, 0, x, y, r)
                g.add_color_stop_rgba(0, 0.05, 0.04, 0.04, 0.85)
                g.add_color_stop_rgba(0.5, 0.08, 0.06, 0.05, 0.45)
                g.add_color_stop_rgba(1, 0.1, 0.07, 0.05, 0)
                c.set_source(g)
                circ(x, y, r)(c)
                c.fill()
        k.paint(burn, clip=skin)
        k.stroke(lines([[(-0.02, -0.62), (-0.12, -0.44), (0.06, -0.30), (-0.04, -0.12), (0.16, 0.02), (0.02, 0.16), (0.12, 0.34), (-0.10, 0.40)]]), "#d8d4cc", 0.018, 0.8)
        for x, y, r in ((0.27, -0.12, 0.05), (0.20, 0.30, 0.035)):
            def ember(c):
                g = cairo.RadialGradient(x, y, 0, x, y, r * 2.4)
                g.add_color_stop_rgba(0, 1, 0.75, 0.35, 1)
                g.add_color_stop_rgba(0.3, 1, 0.4, 0.1, 0.7)
                g.add_color_stop_rgba(1, 0.8, 0.15, 0.02, 0)
                c.set_source(g)
                circ(x, y, r * 2.4)(c)
                c.fill()
            k.glow(ember, 0.9)
    k.plate(poly([(0.72, -0.62), (0.86, -0.70), (0.88, -0.52), (0.78, -0.46)]), "#a4aaad", 0.05, 0.02, z=0.0)
    k.plate(poly([(0.62, 0.70), (0.72, 0.66), (0.76, 0.78), (0.66, 0.80)]), "#c2572c", 0.05, 0.02, z=0.0)


OBJECTS = {"cargo": (cargo, dict(wear=0.8, grime=0.35)), "beacon": (beacon, dict(wear=0.3, grime=0.15)),
           "satellite": (satellite, dict(wear=0.2, grime=0.1)), "wreck": (wreck, dict(wear=0.6, grime=0.45, exposure=1.2))}

if __name__ == "__main__":
    for i, n in enumerate(OBJECTS):
        if len(sys.argv) < 2 or n in sys.argv[1:]:
            fn, opt = OBJECTS[n]
            k, img = fitted(fn, 128, 8, 70 + i, centred=n in ("cargo", "wreck"), **opt)
            write_png(f"{OUT}/{n}.png", img)
