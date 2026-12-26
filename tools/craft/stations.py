"""Stations. python3 stations.py [name ...]"""
import math
import random
import sys

from kit import *

T = math.tau
WHITE, LIGHT, GREY, MID, DARK = "#d6dadb", "#b1b8bc", "#878f96", "#666e75", "#3f464d"
WARM, COOL, AMBER, RED, GREEN, TEAL = "#ffe0a0", "#cfeaff", "#ffb552", "#ff4538", "#58ff9a", "#61e0d6"


def pol(r, a):
    return r * math.cos(a), r * math.sin(a)


def port(k, z, col=LIGHT, accent=AMBER):
    """Docking port, radius 0.12: collar, dark shaft, landing deck and guide lights."""
    k.plate(circ(0, 0, 0.185), GREY, 0.03, 0.02, z=z, gloss=0.45)
    k.plate(ring(0, 0, 0.170, 0.115), col, 0.035, 0.016, z=z + 0.02, gloss=0.5)
    for i in range(12):
        a = i * T / 12
        k.groove(lines([[pol(0.12, a), pol(0.172, a)]]), 0.006, 0.006, 0.6)
        if i % 3 == 0:
            k.fill(sector(0.146, 0.166, a + 0.10, a + T / 12 - 0.10), accent)
    k.plate(circ(0, 0, 0.120), "#14191f", 0, 0, z=z - 0.10, wear=0, gloss=0.1)
    k.plate(ring(0, 0, 0.114, 0.092), "#39424a", 0.01, 0.006, z=z - 0.09, wear=0)
    k.plate(circ(0, 0, 0.088), "#232b32", 0.004, 0.004, z=z - 0.12, wear=0)
    # deck markings: circle and approach bar
    k.glow(lambda c: (circ(0, 0, 0.052)(c), c.set_source_rgba(*hexc(accent), 0.9), c.set_line_width(0.008), c.stroke(),
                      c.rectangle(-0.005, -0.038, 0.010, 0.076), c.rectangle(-0.030, -0.005, 0.060, 0.010), c.fill()), 0.9)

    def rim(c):
        c.set_line_width(0.007)
        circ(0, 0, 0.104)(c)
        c.set_source_rgba(*hexc(TEAL), 0.55)
        c.stroke()
        for i in range(24):
            x, y = pol(0.104, i * T / 24)
            circ(x, y, 0.0065)(c)
            c.set_source_rgb(*hexc("#eafffb"))
            c.fill()
    k.glow(rim, 1.0)
    for i in range(4):
        k.lamp(*pol(0.143, i * T / 4 + T / 8), 0.010, GREEN if i < 2 else RED, 3.5)


def windows(k, places, w, h, rnd, lit=0.6, col=WARM, dark="#1b232b", halo=0.0):
    """places: (x, y, rot). Small recessed panes, some of them lit."""
    pts = list(places)
    on = [rnd.random() < lit for _ in pts]
    lv = [rnd.uniform(0.45, 1.0) for _ in pts]
    cold = [rnd.random() < 0.18 for _ in pts]

    def pane(c, p, gx=0.0):
        c.save()
        c.translate(p[0], p[1])
        c.rotate(p[2])
        c.rectangle(-w / 2 - gx, -h / 2 - gx, w + 2 * gx, h + 2 * gx)
        c.restore()
    k.groove(lambda c: [pane(c, p, 0.0015) for p in pts], depth=0.004, dark=0.75, stroke=False)
    k.paint(lambda c: (c.set_source_rgb(*hexc(dark)), [pane(c, p) for p in pts], c.fill()))

    def fn(c):
        for p, o, l, f in zip(pts, on, lv, cold):
            if not o:
                continue
            if halo:
                pane(c, p, halo)
                c.set_source_rgba(*hexc(col), 0.14 * l)
                c.fill()
            pane(c, p)
            c.set_source_rgba(*hexc(COOL if f else col), l)
            c.fill()
    k.glow(fn, 1.0)


def solar(k, x, y, w, h, nx, ny, z=0.0, rot=0.0, blanket=1, frame="#b7a072"):
    """Photovoltaic wing with cells, gold frame and a sheen."""
    with k.at(x, y, rot):
        k.plate(rrect(0, 0, w + 0.012, h + 0.012, 0.004), frame, 0.010, 0.004, z=z, gloss=0.6)
        gap = 0.014 if blanket > 1 else 0
        bw = (w - gap * (blanket - 1)) / blanket
        for b in range(blanket):
            bx = -w / 2 + bw / 2 + b * (bw + gap)
            k.plate(rrect(bx, 0, bw, h), "#16254a", 0.002, 0.002, gloss=0.75, wear=0.15)
            t = k.rng.random((nx, ny))

            def cells(c):
                cw, ch = bw / nx, h / ny
                for i in range(nx):
                    for j in range(ny):
                        v = t[i, j]
                        c.rectangle(bx - bw / 2 + i * cw + cw * 0.05, -h / 2 + j * ch + ch * 0.05, cw * 0.90, ch * 0.90)
                        c.set_source_rgb(0.10 + 0.05 * v, 0.19 + 0.09 * v, 0.40 + 0.14 * v)
                        c.fill()
                g = cairo.LinearGradient(-w / 2, -h / 2, w / 2, h / 2)
                g.add_color_stop_rgba(0.0, 0.55, 0.75, 1, 0.30)
                g.add_color_stop_rgba(0.35, 0.55, 0.75, 1, 0.04)
                g.add_color_stop_rgba(0.52, 0.55, 0.75, 1, 0.0)
                g.add_color_stop_rgba(0.60, 0.6, 0.8, 1, 0.22)
                g.add_color_stop_rgba(0.68, 0.55, 0.75, 1, 0.0)
                g.add_color_stop_rgba(1.0, 0, 0, 0.05, 0.25)
                c.set_source(g)
                c.rectangle(bx - bw / 2, -h / 2, bw, h)
                c.fill()
            k.paint(cells)


def truss(k, x0, y0, x1, y1, w, z=0.0, col="#9aa1a6", cell=None):
    """Open lattice girder: transparent between the members."""
    L = math.hypot(x1 - x0, y1 - y0)
    with k.at(x0, y0, math.atan2(y1 - y0, x1 - x0)):
        n = max(int(round(L / (cell or w * 0.9))), 1)
        d = L / n
        zig = [[(i * d, -w / 2), ((i + 1) * d, w / 2)] for i in range(n)] + [[(i * d, w / 2), ((i + 1) * d, -w / 2)] for i in range(n)]
        k.plate(lines(zig), "#6f777d", 0.02, 0.006, z=z, stroke=w * 0.10)
        k.plate(lines([[(i * d, -w / 2), (i * d, w / 2)] for i in range(n + 1)]), col, 0.03, 0.006, z=z, stroke=w * 0.13)
        k.plate(lines([[(0, -w / 2), (L, -w / 2)], [(0, w / 2), (L, w / 2)]]), col, 0.04, 0.008, z=z, stroke=w * 0.16, gloss=0.5)


def pipe(k, pts, w, col, z=None, h=None, r=0.03, collars=()):
    """Rounded tube along a polyline."""
    def draw(c):
        c.move_to(*pts[0])
        for a, b, d in zip(pts, pts[1:], pts[2:]):
            la, lb = math.hypot(a[0] - b[0], a[1] - b[1]), math.hypot(d[0] - b[0], d[1] - b[1])
            t = min(r, la / 2, lb / 2)
            c.line_to(b[0] + (a[0] - b[0]) / la * t, b[1] + (a[1] - b[1]) / la * t)
            c.curve_to(*b, *b, b[0] + (d[0] - b[0]) / lb * t, b[1] + (d[1] - b[1]) / lb * t)
        c.line_to(*pts[-1])
    k.plate(draw, col, h or w * 0.8, w * 0.75, z=z, stroke=w, gloss=0.55, cap=cairo.LINE_CAP_ROUND)
    for a, b in zip(pts, pts[1:]):
        L = math.hypot(b[0] - a[0], b[1] - a[1])
        if L > 0.09:
            for f in (0.22, 0.78):
                x, y = a[0] + (b[0] - a[0]) * f, a[1] + (b[1] - a[1]) * f
                with k.at(x, y, math.atan2(b[1] - a[1], b[0] - a[0])):
                    k.plate(rrect(0, 0, w * 0.35, w * 1.35, w * 0.1), "#a9b0b4", w * 0.12, w * 0.1, gloss=0.6)


def tube(k, x, y, w, L, col=WHITE, rot=0.0, z=0.0, h=None, bands=3, r=0.02, seed=1, panels=True):
    """Pressurised module along local y."""
    with k.at(x, y, rot):
        p = rrect(0, 0, w, L, r)
        k.plate(p, col, h or w * 0.5, prof=cyl(0, w * 0.52), z=z, gloss=0.45)
        if panels:
            k.panels(p, (-w / 2, -L / 2, w / 2, L / 2), w * 0.55, seed, dark=0.32, width=0.004)
        for i in range(bands):
            yy = -L / 2 + L * (i + 0.5) / bands if bands > 1 else 0
            k.plate(rrect(0, yy, w * 1.05, 0.014, 0.003), "#929a9f", 0.008, 0.004, gloss=0.6)
        for s in (-1, 1):
            k.plate(rrect(0, s * (L / 2 - 0.008), w * 0.94, 0.022, 0.005), "#7a8288", 0.006, 0.005, gloss=0.6)


# ---------------------------------------------------------------- wheel habitat
def st_ring(k):
    rnd = random.Random(3)
    n = 6
    # solar petals between the spokes
    for i in range(n):
        a = (i + 0.5) * T / n
        with k.at(rot=a + T / 4):
            truss(k, 0, -0.20, 0, -0.58, 0.035, 0.0)
            solar(k, -0.082, -0.44, 0.115, 0.22, 4, 8, 0.02)
            solar(k, 0.082, -0.44, 0.115, 0.22, 4, 8, 0.02)
    # tension cables
    k.plate(lines([[pol(0.25, i * T / n + s * 0.12), pol(0.78, i * T / n + s * 0.42)] for i in range(n) for s in (-1, 1)]),
            "#79828a", 0.01, 0.002, z=0.02, stroke=0.006)
    # spokes
    for i in range(n):
        with k.at(rot=i * T / n + T / 4):
            tube(k, 0, -0.52, 0.085, 0.60, LIGHT, z=0.03, bands=4, seed=2, r=0.004)
            for sx in (-1, 1):
                k.plate(rrect(sx * 0.055, -0.52, 0.020, 0.56, 0.004), "#6f787f", 0.03, prof=cyl(sx * 0.055, 0.011), z=0.03, gloss=0.6)
            windows(k, [(0.0, -0.32 - 0.032 * j, 0) for j in range(13) if j % 5 != 2], 0.022, 0.012, rnd, 0.75)
            k.plate(rrect(0, -0.728, 0.17, 0.085, 0.02), GREY, 0.07, 0.03, z=0.05)
            k.vent(0, -0.728, 0.09, 0.03, 3)
    # torus
    R, w = 0.868, 0.112
    k.plate(ring(0, 0, R + w, R - w), LIGHT, 0.125, prof=torus(R, w * 1.02, 0.12), z=0.03, gloss=0.4)
    k.fill(ring(0, 0, R + w, R + w * 0.42), GREY)
    k.fill(ring(0, 0, R + w * 0.50, R + w * 0.42), "#e2902f")
    m = 48
    for i in range(m):
        a0, a1 = i * T / m, (i + 1) * T / m
        t = rnd.uniform(-1, 1)
        k.fill(sector(R - w, R + w, a0, a1), "#ffffff" if t > 0 else "#000000", abs(t) * (0.05 if t > 0 else 0.16))
    k.groove(lines([[pol(R - w, i * T / m), pol(R + w, i * T / m)] for i in range(m)]), 0.0045, 0.004, 0.45)
    for rr in (R + w * 0.42, R - w * 0.05, R - w * 0.62):
        k.groove(circ(0, 0, rr), 0.0045, 0.004, 0.5)
    # radiators on the outer flank
    for i in range(24):
        a = (i + 0.5) * T / 24
        with k.at(rot=a + T / 4):
            if i % 4 != 1:
                k.radiator(rrect(0, -R - w * 0.70, 0.13, 0.036, 0.004), (-0.065, -R - w * 0.9, 0.065, -R - w * 0.5), 9, "#c3c9cc", 0.004, fins="x")
            else:
                k.vent(0, -R - w * 0.70, 0.10, 0.028, 3)
    # glazed park strip: green gardens under a glass roof
    g0, g1 = R - w * 0.60, R - w * 0.07
    glass = ring(0, 0, g1, g0)
    k.plate(glass, "#16302b", -0.008, 0.004, wear=0, gloss=0.9)

    def park(c):
        for i in range(520):
            a, r = rnd.random() * T, rnd.uniform(g0 + 0.004, g1 - 0.004)
            x, y = pol(r, a)
            s = rnd.uniform(0.004, 0.013)
            col = rnd.choice(["#3f7a3c", "#5c9a49", "#2f6337", "#7fae57", "#3a6f63", "#c9b26a"])
            circ(x, y, s)(c)
            c.set_source_rgba(*hexc(col), 0.85)
            c.fill()
        for i in range(24):  # ponds
            a = rnd.random() * T
            sector(g0 + 0.012, g1 - 0.014, a, a + rnd.uniform(0.02, 0.06))(c)
            c.set_source_rgba(*hexc("#3f8fae"), 0.8)
            c.fill()
    k.paint(park, clip=glass)
    k.glow(lambda c: (glass(c), c.set_source_rgba(0.45, 0.62, 0.32, 0.10), c.fill()))
    k.plate(lines([[pol(g0, i * T / 96), pol(g1, i * T / 96)] for i in range(96)]), "#aab2b6", 0.005, 0, stroke=0.0045)
    k.plate(circ(0, 0, (g0 + g1) / 2), "#aab2b6", 0.005, 0, stroke=0.0045)
    # window rows
    windows(k, [(*pol(R + w * 0.20, a), a) for a in (j * T / 288 for j in range(288)) if (int(a / T * 288) % 12) not in (0, 11)], 0.020, 0.0095, rnd, 0.66, halo=0.004)
    windows(k, [(*pol(R - w * 0.78, a), a) for a in (j * T / 240 for j in range(240)) if (int(a / T * 240) % 10) not in (0,)], 0.013, 0.010, rnd, 0.6, halo=0.003)
    # bulkhead collars
    for i in range(12):
        a = i * T / 12
        big = i % 2 == 0
        with k.at(rot=a + T / 4):
            ww = 0.11 if big else 0.035
            c0 = rrect(0, -R, ww, 2 * w + 0.014, 0.012)
            k.plate(c0, WHITE if big else GREY, 0.018, 0.012, gloss=0.45)
            if big:
                k.panels(c0, (-0.06, -R - w, 0.06, -R + w), 0.07, 5, dark=0.35, width=0.0045)
                k.fill(rrect(0, -R + 0.052, 0.12, 0.012), "#e2902f", clip=c0)
                k.plate(rrect(0, -R - 0.02, 0.05, 0.05, 0.012), "#8a9298", 0.015, 0.01)
                k.lamp(0, -R - w * 0.80, 0.0085, RED, 4)
    # hub
    for i in range(n):
        with k.at(rot=i * T / n + T / 4):
            k.plate(rrect(0, -0.245, 0.14, 0.09, 0.015), "#969ea4", 0.09, 0.02, z=0.04)
            windows(k, [(x, -0.262, 0) for x in (-0.045, -0.015, 0.015, 0.045)], 0.018, 0.011, rnd, 0.8)
    k.plate(circ(0, 0, 0.245), LIGHT, 0.12, 0.05, z=0.05, gloss=0.4)
    for i in range(18):
        k.groove(lines([[pol(0.17, i * T / 18), pol(0.245, i * T / 18)]]), 0.004, 0.004, 0.45)
    k.fill(ring(0, 0, 0.236, 0.226), "#e2902f")
    windows(k, [(*pol(0.206, (j + 0.5) * T / 54), (j + 0.5) * T / 54) for j in range(54) if j % 3], 0.015, 0.013, rnd, 0.75, halo=0.003)
    port(k, 0.20)


# ---------------------------------------------------------------- trade port seen along its axis
def st_cylinder(k):
    rnd = random.Random(8)
    # four broad radiator vanes at 45 degrees
    for i in range(4):
        with k.at(rot=i * T / 4 + T / 8):
            v = poly([(-0.17, -0.55), (0.17, -0.55), (0.265, -0.93), (0.235, -0.975), (-0.235, -0.975), (-0.265, -0.93)], 0.01)
            k.plate(v, "#4a5259", 0.03, 0.01, z=0.0)
            for s in (-1, 1):
                p = poly([(s * 0.018, -0.60), (s * 0.158, -0.60), (s * 0.238, -0.92), (s * 0.018, -0.92)], 0.004)
                k.radiator(p, (min(0, s * 0.3), -0.92, max(0, s * 0.3), -0.60), 15, "#d0c9bd", 0.010)
                # heat fades outward
                def hot(c, p=p):
                    g = cairo.LinearGradient(0, -0.58, 0, -0.92)
                    g.add_color_stop_rgba(0, 0.80, 0.26, 0.10, 0.75)
                    g.add_color_stop_rgba(0.5, 0.62, 0.30, 0.20, 0.35)
                    g.add_color_stop_rgba(1, 0.5, 0.4, 0.4, 0)
                    c.set_source(g)
                    p(c)
                    c.fill()
                k.paint(hot)
                k.glow(lambda c: hot(c), 0.10)
            tube(k, 0, -0.76, 0.034, 0.42, GREY, z=0.03, bands=5, r=0.004, panels=False)
            k.plate(rrect(0, -0.955, 0.46, 0.034, 0.008), GREY, 0.03, 0.01)
            for x in (-0.215, 0.215):
                k.lamp(x, -0.955, 0.010, RED, 4)
    # cargo gantries on the axes
    for i in range(4):
        with k.at(rot=i * T / 4):
            for s in (-1, 1):
                truss(k, s * 0.075, -0.60, s * 0.075, -0.83, 0.040, 0.01)
            k.plate(rrect(0, -0.835, 0.24, 0.035, 0.006), "#d79a2b", 0.05, 0.01, z=0.01)
            for r in range(3):
                for cx in range(2):
                    col = rnd.choice(["#4c8f8d", "#a9553a", "#d79a2b", "#8f979c", "#3c6288"])
                    p = rrect(-0.026 + cx * 0.052, -0.705 - r * 0.045, 0.047, 0.040, 0.004)
                    k.plate(p, col, 0.045, 0.008, z=0.02)
                    k.groove(lines([[(-0.026 + cx * 0.052 + d, -0.73 - r * 0.045), (-0.026 + cx * 0.052 + d, -0.68 - r * 0.045)] for d in (-0.012, 0, 0.012)]), 0.004, 0.004, 0.3, clip=p)
            k.lamp(-0.105, -0.835, 0.009, GREEN, 4)
            k.lamp(0.105, -0.835, 0.009, GREEN, 4)
    # drum: 24-sided stepped end cap
    k.plate(ngon(0, 0, 0.665, 24, T / 48), "#596168", 0.06, 0.012, z=0.0)
    k.plate(ngon(0, 0, 0.645, 24, T / 48), GREY, 0.10, 0.03, z=0.03)
    for i in range(24):
        a = i * T / 24
        t = rnd.uniform(-1, 1)
        k.fill(sector(0.50, 0.66, a, a + T / 24), "#ffffff" if t > 0 else "#000000", abs(t) * (0.07 if t > 0 else 0.22), clip=ngon(0, 0, 0.645, 24, T / 48))
    k.groove(lines([[pol(0.50, i * T / 24), pol(0.65, i * T / 24)] for i in range(24)]), 0.005, 0.005, 0.5)
    k.groove(circ(0, 0, 0.60), 0.005, 0.005, 0.5)
    # city blocks on the outer terrace
    for i in range(24):
        a = (i + 0.5) * T / 24
        with k.at(rot=a + T / 4):
            kind = i % 6
            if kind in (1, 4):  # landing pad
                k.plate(circ(0, -0.555, 0.044), "#4a525a", 0.012, 0.006, gloss=0.2)
                k.stroke(circ(0, -0.555, 0.033), "#e8ddb8", 0.006)
                k.fill(rrect(0, -0.555, 0.007, 0.036), "#e8ddb8")
                k.glow(lambda c: [(circ(*[p + q for p, q in zip(pol(0.040, j * T / 6), (0, -0.555))], 0.0045)(c), c.set_source_rgb(*hexc(TEAL)), c.fill()) for j in range(6)], 1.2)
            else:
                for bx in (-0.038, 0.002, 0.040):
                    for by in (0, 1):
                        if rnd.random() < 0.88:
                            bw, bh = rnd.uniform(0.026, 0.036), rnd.uniform(0.030, 0.046)
                            x, y, hh = bx, -0.532 - by * 0.050, rnd.uniform(0.02, 0.075)
                            k.plate(rrect(x, y, bw, bh, 0.003), rnd.choice([LIGHT, WHITE, "#98a0a6", "#a99f8e"]), hh, 0.005, wear=0.5)
                            windows(k, [(x + dx * bw * 0.27, y + dy * bh * 0.26, 0) for dx in (-1, 0, 1) for dy in (-1, 0, 1)], bw * 0.15, bh * 0.14, rnd, 0.62)
            if i % 2:
                k.lamp(0, -0.632, 0.006, AMBER, 4)
    # second terrace: teal promenade under glass
    k.plate(ngon(0, 0, 0.485, 24, T / 48), LIGHT, 0.10, 0.02, z=0.09)
    k.plate(ring(0, 0, 0.455, 0.385), "#14323a", -0.02, 0.008, gloss=1.0, wear=0)

    def prom(c):
        for i in range(260):
            x, y = pol(rnd.uniform(0.39, 0.45), rnd.random() * T)
            circ(x, y, rnd.uniform(0.002, 0.005))(c)
            c.set_source_rgba(*hexc(rnd.choice([WARM, AMBER, TEAL, "#ffffff", "#ff8a5c"])), rnd.uniform(0.35, 0.95))
            c.fill()
        c.set_source_rgba(*hexc(TEAL), 0.30)
        c.set_line_width(0.010)
        circ(0, 0, 0.42)(c)
        c.stroke()
    k.glow(prom, 0.9)
    k.plate(lines([[pol(0.385, i * T / 48), pol(0.455, i * T / 48)] for i in range(48)]), "#b4bbbf", 0.022, 0.002, stroke=0.007)
    # third terrace with radial ribs and lights
    k.plate(circ(0, 0, 0.365), GREY, 0.09, 0.03, z=0.15)
    for i in range(16):
        a = i * T / 16
        with k.at(rot=a + T / 4):
            k.plate(poly([(-0.016, -0.345), (0.016, -0.345), (0.010, -0.20), (-0.010, -0.20)], 0.003), WHITE, 0.03, 0.008)
        with k.at(rot=a + T / 32 + T / 4):
            if i % 2:
                k.vent(0, -0.285, 0.055, 0.045, 4)
            else:
                k.plate(rrect(0, -0.285, 0.060, 0.050, 0.008), "#a2a9ae", 0.02, 0.008)
                windows(k, [(dx, -0.285 + dy, 0) for dx in (-0.018, 0, 0.018) for dy in (-0.012, 0.012)], 0.011, 0.012, rnd, 0.9)
    k.stroke(circ(0, 0, 0.352), TEAL, 0.012, 0.9)
    k.plate(circ(0, 0, 0.215), LIGHT, 0.05, 0.025, z=0.22)
    port(k, 0.26, LIGHT, TEAL)


# ---------------------------------------------------------------- modular outpost
def st_outpost(k):
    rnd = random.Random(5)
    truss(k, -0.90, -0.0, 0.90, -0.0, 0.085, 0.02, cell=0.075)
    # four array pairs, unequal on purpose: the outpost grew over time
    for sx in (-1, 1):
        for x, L in ((0.84, 0.66), (0.555, 0.58)):
            for sy in (-1, 1):
                if sx > 0 and x < 0.6 and sy > 0:
                    L = 0.36
                yc = sy * (0.13 + L / 2)
                k.plate(rrect(sx * x, yc, 0.016, L + 0.10, 0.004), "#b3a27c", 0.02, prof=cyl(sx * x, 0.009), z=0.0)
                for s in (-1, 1):
                    solar(k, sx * x + s * 0.066, yc, 0.108, L, 3, max(int(L / 0.036), 1), 0.0)
                k.plate(rrect(sx * x, sy * (0.13 + L + 0.012), 0.25, 0.018, 0.004), "#b9bfc2", 0.02, 0.006, z=0.0)
            k.plate(rrect(sx * x, 0, 0.095, 0.13, 0.015), GREY, 0.07, 0.02, z=0.03)
            k.plate(circ(sx * x, 0, 0.034), LIGHT, 0.03, 0.012)
            k.plate(rrect(sx * x, 0.0, 0.020, 0.21, 0.004), "#99a1a6", 0.03, prof=cyl(sx * x, 0.011), z=0.02)
    # white heat radiators hung from the truss
    for sx in (-1, 1):
        for i, x in enumerate((0.245, 0.33, 0.415)):
            y = -0.25 if sx < 0 else 0.25
            k.radiator(rrect(sx * x, y, 0.072, 0.36, 0.004), (sx * x - 0.04, y - 0.18, sx * x + 0.04, y + 0.18), 12, "#dfe2e2", 0.010, z=0.0)
        k.plate(rrect(sx * 0.33, y * 0.28, 0.25, 0.022, 0.004), GREY, 0.03, 0.006, z=0.01)
    # spine of modules
    tube(k, 0, -0.33, 0.150, 0.30, WHITE, z=0.05, bands=3, seed=3)
    tube(k, 0, -0.605, 0.120, 0.20, LIGHT, z=0.05, bands=2, seed=4)
    tube(k, 0, 0.33, 0.150, 0.30, LIGHT, z=0.05, bands=3, seed=5)
    tube(k, 0, 0.60, 0.170, 0.19, "#c9b98f", z=0.05, bands=2, seed=6)  # foil wrapped store
    tube(k, 0.215, -0.265, 0.115, 0.27, WHITE, T / 4, z=0.05, bands=2, seed=7)
    tube(k, -0.225, 0.275, 0.125, 0.29, WHITE, T / 4, z=0.05, bands=3, seed=8)
    tube(k, -0.175, 0.475, 0.090, 0.17, LIGHT, T / 4, z=0.05, bands=1, seed=9)
    for y in (-0.485, 0.49):
        k.plate(circ(0, y, 0.082), GREY, 0.09, prof=dome(0, y, 0.10), z=0.05, gloss=0.5)
        k.groove(circ(0, y, 0.040), 0.005, 0.005)
    k.fill(rrect(0, -0.445, 0.16, 0.016), "#e2902f", clip=rrect(0, -0.33, 0.150, 0.30))
    k.fill(rrect(0, 0.215, 0.16, 0.016), TEAL, clip=rrect(0, 0.33, 0.150, 0.30))
    windows(k, [(dx, y, 0) for y in (-0.385, -0.33, -0.275) for dx in (-0.036, 0.0, 0.036)], 0.018, 0.018, rnd, 0.8, halo=0.004)
    windows(k, [(dx, y, 0) for y in (0.29, 0.38) for dx in (-0.036, 0.0, 0.036)], 0.018, 0.018, rnd, 0.7, halo=0.004)
    windows(k, [(x, y, 0) for y in (-0.283, -0.247) for x in (0.15, 0.185, 0.245, 0.28)], 0.016, 0.014, rnd, 0.7, halo=0.004)
    windows(k, [(x, y, 0) for y in (0.257, 0.293) for x in (-0.14, -0.20, -0.25, -0.31)], 0.016, 0.014, rnd, 0.7, halo=0.004)
    # cupola, docked capsule, robot arm, dish, tanks
    k.plate(circ(0, -0.735, 0.062), GREY, 0.03, 0.012, z=0.05)
    k.canopy(circ(0, -0.735, 0.048), (-0.048, -0.783, 0.048, -0.687), [[(-0.05, -0.735), (0.05, -0.735)], [(0, -0.79), (0, -0.68)]], rim=0.008, h=0.04)
    with k.at(0, 0.76):
        cap = poly([(-0.045, -0.07), (0.045, -0.07), (0.080, 0.05), (0.070, 0.075), (-0.070, 0.075), (-0.080, 0.05)], 0.012)
        k.plate(cap, WHITE, 0.07, prof=cyl(0, 0.085), z=0.03)
        k.panels(cap, (-0.08, -0.07, 0.08, 0.08), 0.07, 4, width=0.004)
        k.plate(rrect(0, 0.09, 0.13, 0.03, 0.006), "#4a525a", 0.05, prof=cyl(0, 0.07), z=0.02)
        windows(k, [(-0.02, -0.01, 0), (0.02, -0.01, 0)], 0.016, 0.02, rnd, 1.0)
    pipe(k, [(0.07, -0.16), (0.17, -0.13), (0.24, -0.45), (0.36, -0.55)], 0.018, "#e5e2d6", z=0.12, h=0.015, r=0.004)
    for x, y in ((0.17, -0.13), (0.24, -0.45)):
        k.plate(circ(x, y, 0.018), "#d79a2b", 0.012, 0.008)
    k.plate(rrect(0.372, -0.558, 0.034, 0.028, 0.004), "#596168", 0.02, 0.006, z=0.12)
    k.plate(rrect(-0.13, -0.50, 0.11, 0.012, 0.002), "#8f979c", 0.02, z=0.04, prof=None)
    k.plate(circ(-0.235, -0.50, 0.082), "#e3e6e6", -0.045, prof=dome(-0.235, -0.50, 0.082), z=0.10, gloss=0.5)
    k.groove(circ(-0.235, -0.50, 0.077), 0.007, -0.006, 0.0)
    k.plate(lambda c: [(c.move_to(-0.235, -0.50), c.line_to(-0.235 + 0.075 * math.cos(a), -0.50 + 0.075 * math.sin(a))) for a in (0.4, 2.5, 4.6)], "#596268", 0.02, 0, stroke=0.007)
    k.plate(circ(-0.235, -0.50, 0.014), "#3d464e", 0.03, 0.006)
    for x in (0.115, 0.175):
        k.plate(circ(x, 0.50, 0.036), "#cfd3d4", 0.05, prof=dome(x, 0.50, 0.037), z=0.05, gloss=0.6)
    k.plate(rrect(0.10, 0.50, 0.06, 0.02), GREY, 0.02, 0.005, z=0.03)
    # central node
    k.plate(ngon(0, 0, 0.225, 8, T / 16, 0.02), "#a4abb0", 0.10, 0.03, z=0.05)
    k.panels(ngon(0, 0, 0.225, 8, T / 16), (-0.23, -0.23, 0.23, 0.23), 0.10, 9, width=0.0045, dark=0.35)
    for i in range(4):
        x, y = pol(0.207, i * T / 4 + T / 8)
        k.lamp(x, y, 0.008, AMBER, 4)
    port(k, 0.15)
    for x, y, col in ((-0.905, 0, RED), (0.905, 0, GREEN), (0.06, 0.66, WARM), (0, -0.545, WARM)):
        k.lamp(x, y, 0.009, col, 4)


# ---------------------------------------------------------------- refinery
def st_refinery(k):
    rnd = random.Random(12)
    rust, yellow, steel = "#8a5a40", "#cf9226", "#727a80"
    # captured ore body held by claws, upper right
    rock = smooth([(0.50, -0.88), (0.57, -0.895), (0.64, -0.95), (0.73, -0.925), (0.80, -0.93), (0.88, -0.84), (0.885, -0.77), (0.95, -0.69),
                   (0.935, -0.60), (0.885, -0.52), (0.92, -0.43), (0.895, -0.345), (0.82, -0.32), (0.775, -0.275), (0.70, -0.315), (0.61, -0.315),
                   (0.55, -0.39), (0.465, -0.42), (0.455, -0.51), (0.41, -0.60), (0.455, -0.68), (0.44, -0.78)], 0.45)
    M, b = k.mask(rock)
    k.plate(rock, "#8d7d70", 0.30, prof=dome(0.69, -0.61, 0.33, 0.40), z=-0.02, gloss=0.08, wear=0.0)
    nz = fbm(k.S, k.S, k.px(0.20), 77, 6)
    k.H[b] += (nz[b] - 0.5) * 0.26 * k.fit[0] * M
    k.C[b] *= (0.35 + 1.3 * nz[b])[..., None]
    for i in range(11):
        x, y, r = rnd.uniform(0.52, 0.86), rnd.uniform(-0.86, -0.36), rnd.uniform(0.015, 0.045)
        k.plate(circ(x, y, r), None, -r * 0.6, prof=dome(x, y, r), clip=rock)
    def ore(c):  # exposed ore: clustered bright flecks
        for cx, cy in ((0.60, -0.74), (0.80, -0.66), (0.72, -0.44), (0.56, -0.54)):
            for _ in range(26):
                x, y = cx + rnd.gauss(0, 0.030), cy + rnd.gauss(0, 0.022)
                ngon(x, y, rnd.uniform(0.003, 0.009), 5, rnd.random() * 6)(c)
                c.set_source_rgba(*hexc(rnd.choice(["#e0a94f", "#b9803a", "#f2d08a"])), rnd.uniform(0.5, 0.95))
                c.fill()
    k.paint(ore, clip=rock, gloss=0.8)
    # solar strip, lower left; keeps the outline lopsided
    truss(k, -0.62, 0.46, -0.62, 0.97, 0.05, 0.0)
    for y in (0.72, 0.90):
        solar(k, -0.765, y, 0.23, 0.13, 7, 4, 0.0)
        solar(k, -0.475, y, 0.23, 0.13, 7, 4, 0.0)
    # deck
    deck = poly([(-0.66, -0.62), (0.18, -0.62), (0.30, -0.50), (0.30, -0.36), (0.66, -0.20), (0.66, 0.44), (0.50, 0.62), (-0.30, 0.62), (-0.42, 0.52), (-0.76, 0.52), (-0.84, 0.42), (-0.84, -0.30), (-0.66, -0.42)], 0.015)
    k.plate(deck, "#5d656b", 0.05, 0.012, z=0.0)
    k.panels(deck, (-0.85, -0.63, 0.67, 0.63), 0.16, 1, tint=0.16, dark=0.5, width=0.005, rivets=0.5)

    def edge(c):
        c.set_line_width(0.030)
        deck(c)
        c.set_source_rgb(*hexc(yellow))
        c.stroke()
        c.set_dash([0.028, 0.028])
        deck(c)
        c.set_source_rgb(*hexc("#22262a"))
        c.stroke()
    k.paint(edge, clip=deck)
    # drill boom and claws
    truss(k, 0.24, -0.24, 0.52, -0.52, 0.085, 0.05)
    k.plate(circ(0.27, -0.27, 0.075), yellow, 0.09, 0.02, z=0.05)
    k.plate(circ(0.27, -0.27, 0.036), steel, 0.03, 0.012)
    with k.at(0.555, -0.555, T / 8):
        k.plate(poly([(-0.045, 0.06), (0.045, 0.06), (0.03, -0.05), (0, -0.09), (-0.03, -0.05)], 0.004), "#a9afb3", 0.10, prof=cyl(0, 0.05), z=0.13, gloss=0.7)
        k.groove(lines([[(-0.05, y), (0.05, y - 0.02)] for y in (0.04, 0.015, -0.01, -0.035)]), 0.006, 0.008, 0.6)
    k.glow(lambda c: (circ(0.61, -0.61, 0.045)(c), c.set_source_rgba(1, 0.55, 0.15, 0.35), c.fill(), circ(0.61, -0.61, 0.018)(c), c.set_source_rgb(1, 0.85, 0.5), c.fill()), 1.0)
    for pts in ([(0.24, -0.44), (0.33, -0.70), (0.45, -0.80), (0.54, -0.79)], [(0.58, -0.13), (0.80, -0.20), (0.86, -0.32), (0.83, -0.40)]):
        pipe(k, pts, 0.044, yellow, z=0.12, h=0.05, r=0.03)
        k.plate(circ(*pts[1], 0.034), steel, 0.02, 0.012)
        k.plate(circ(*pts[0], 0.044), steel, 0.05, 0.014)
        k.plate(circ(*pts[0], 0.020), yellow, 0.012, 0.008)
        k.plate(circ(*pts[-1], 0.030), steel, 0.02, 0.012)
    # tank farm, left: big spheres
    for x, y, r, col in ((-0.60, -0.22, 0.165, "#c8cccb"), (-0.60, 0.13, 0.165, "#c8cccb"), (-0.655, 0.395, 0.095, rust), (-0.47, 0.40, 0.080, "#c8cccb")):
        k.plate(circ(x, y, r * 1.12), "#373e45", 0.02, 0.008)
        for j in range(8):
            px, py = pol(r * 1.05, j * T / 8 + 0.2)
            k.plate(circ(x + px, y + py, r * 0.10), steel, 0.04, 0.006)
        k.plate(circ(x, y, r), col, r * 0.95, prof=dome(x, y, r * 1.01), z=0.06, gloss=0.55, wear=0.6)
        k.groove(circ(x, y, r * 0.70), 0.004, 0.004, 0.3)
        k.groove(lines([[(x + r * 0.2 * math.cos(a), y + r * 0.2 * math.sin(a)), (x + r * math.cos(a), y + r * math.sin(a))] for a in (j * T / 8 for j in range(8))]), 0.004, 0.003, 0.3)
        k.fill(sector(r * 0.44, r * 0.58, 0, T, x, y), yellow if col != rust else "#d8d2c4", 0.9)
        k.plate(circ(x, y, r * 0.17), steel, 0.02, 0.012)
    # process columns seen from above, bottom
    for i, (x, y, r) in enumerate(((-0.20, 0.44, 0.075), (-0.02, 0.47, 0.060), (0.13, 0.46, 0.060), (0.30, 0.43, 0.080), (0.47, 0.42, 0.055))):
        k.plate(circ(x, y, r * 1.25), "#3a4148", 0.03, 0.01)
        k.plate(circ(x, y, r), rnd.choice(["#9aa1a5", "#b3aa9b", rust]), 0.17, 0.02, z=0.05, gloss=0.5)
        k.plate(ring(x, y, r * 0.88, r * 0.62), "#5a6268", 0.012, 0.006)
        k.plate(circ(x, y, r * 0.42), "#1a1410", -0.05, 0.006, wear=0)
        if i in (0, 2, 3):
            k.glow(lambda c: (circ(x, y, r * 0.36)(c), _glow(c, x, y, r * 0.42)), 1.3)
        for j in range(4):
            px, py = pol(r * 0.75, j * T / 4 + 0.6)
            k.lamp(x + px, y + py, 0.0045, AMBER, 3)
    # smelter hall, right
    hall = rrect(0.49, 0.08, 0.27, 0.42, 0.015)
    k.plate(hall, "#8b9297", 0.13, 0.02, z=0.05)
    k.panels(hall, (0.35, -0.14, 0.63, 0.30), 0.11, 3, tint=0.18, width=0.005)
    k.fill(rrect(0.49, 0.265, 0.27, 0.02), yellow, clip=hall)
    for y in (-0.06, 0.05, 0.16):
        k.plate(rrect(0.49, y, 0.21, 0.066, 0.008), "#2a2f34", -0.02, 0.004, wear=0)
        k.glow(lambda c: (rrect(0.49, y, 0.185, 0.040, 0.006)(c), _furnace(c, 0.49, y)), 1.2)
        k.plate(lines([[(x, y - 0.034), (x, y + 0.034)] for x in np.linspace(0.40, 0.58, 8)]), "#5a6268", 0.03, 0.003, stroke=0.009)
    # control block, top
    ctl = rrect(-0.10, -0.47, 0.40, 0.17, 0.015)
    k.plate(ctl, "#a9b0b3", 0.12, 0.02, z=0.05)
    k.panels(ctl, (-0.31, -0.56, 0.11, -0.38), 0.10, 6, tint=0.15, width=0.005)
    windows(k, [(-0.26 + 0.032 * j, y, 0) for j in range(11) for y in (-0.525, -0.495, -0.430)], 0.020, 0.014, rnd, 0.7, halo=0.004)
    k.vent(-0.46, -0.52, 0.18, 0.11, 6)
    k.plate(rrect(0.185, -0.52, 0.11, 0.11, 0.01), rust, 0.10, 0.015, z=0.05)
    k.plate(circ(0.185, -0.52, 0.036), "#2a2f34", 0.03, 0.006)
    k.plate(rrect(-0.27, -0.53, 0.012, 0.012), "#8f979c", 0.2, 0)
    # flare stack
    k.plate(rrect(-0.72, -0.52, 0.05, 0.05, 0.01), steel, 0.04, 0.01, z=0.02)
    pipe(k, [(-0.60, -0.42), (-0.70, -0.52), (-0.80, -0.66)], 0.030, steel, z=0.06, r=0.01)
    k.plate(circ(-0.80, -0.66, 0.028), "#2b2320", 0.02, 0.008)
    k.glow(lambda c: (circ(-0.80, -0.66, 0.028)(c), _glow(c, -0.80, -0.66, 0.030)), 1.5)
    # pipe runs
    for i, (pts, col, w) in enumerate((
            ([(-0.44, -0.24), (-0.24, -0.24), (-0.15, -0.15)], "#b4bbbf", 0.034),
            ([(-0.44, 0.10), (-0.26, 0.10), (-0.17, 0.08)], "#b4bbbf", 0.034),
            ([(-0.44, 0.17), (-0.32, 0.17), (-0.32, 0.30), (-0.20, 0.30), (-0.20, 0.36)], "#4c8f8d", 0.028),
            ([(-0.02, 0.41), (-0.02, 0.29), (0.30, 0.29), (0.30, 0.35)], yellow, 0.028),
            ([(0.13, 0.41), (0.13, 0.34), (0.40, 0.34), (0.47, 0.37)], rust, 0.026),
            ([(0.36, 0.08), (0.27, 0.08), (0.27, -0.0), (0.19, -0.0)], "#b4bbbf", 0.036),
            ([(0.36, 0.16), (0.24, 0.16), (0.17, 0.12)], "#4c8f8d", 0.026),
            ([(-0.10, -0.39), (-0.10, -0.28), (0.0, -0.28), (0.0, -0.18)], "#b4bbbf", 0.030),
            ([(-0.60, -0.40), (-0.42, -0.40), (-0.42, -0.34), (-0.22, -0.34), (-0.22, -0.39)], rust, 0.028),
            ([(0.185, -0.46), (0.185, -0.34), (0.08, -0.34), (0.08, -0.18)], yellow, 0.026),
            ([(-0.47, 0.32), (-0.47, 0.275)], steel, 0.024),
            ([(0.07, 0.52), (0.07, 0.565), (0.44, 0.565), (0.47, 0.47)], "#b4bbbf", 0.026))):
        pipe(k, pts, w, col, z=0.055 + 0.004 * (i % 3))
    # stacked ore containers and a small pad
    for x, y, col in ((-0.13, 0.27, "#a9553a"), (-0.06, 0.27, "#8f979c"), (-0.13, 0.33, "#4c8f8d"), (0.42, -0.21, "#d79a2b"), (0.42, -0.27, "#8f979c")):
        p = rrect(x, y, 0.062, 0.048, 0.005)
        k.plate(p, col, 0.05, 0.008, z=0.05)
        k.groove(lines([[(x + d, y - 0.02), (x + d, y + 0.02)] for d in (-0.018, -0.006, 0.006, 0.018)]), 0.004, 0.004, 0.3, clip=p)
    k.plate(circ(-0.33, -0.05, 0.060), "#3c444b", 0.010, 0.006, z=0.05, gloss=0.2)
    k.stroke(circ(-0.33, -0.05, 0.047), yellow, 0.007)
    k.fill(rrect(-0.33, -0.05, 0.008, 0.05), yellow)
    k.fill(rrect(-0.33, -0.05, 0.05, 0.008), yellow)
    # port housing
    k.plate(ngon(0, 0, 0.225, 12, 0, 0.01), "#8c9398", 0.11, 0.02, z=0.05)

    def hz(c):
        for i in range(0, 48, 2):
            sector(0.198, 0.222, i * T / 48, (i + 1) * T / 48)(c)
        c.set_source_rgb(*hexc(yellow))
        c.fill()
    k.paint(hz)
    port(k, 0.16, "#a9b0b3", AMBER)
    for x, y, col in ((-0.81, 0.40, GREEN), (-0.81, -0.28, RED), (0.635, 0.42, GREEN), (0.635, -0.17, RED), (-0.63, -0.59, WARM), (0.48, 0.595, WARM), (-0.28, 0.60, WARM), (0.16, -0.60, WARM)):
        k.lamp(x, y, 0.009, col, 4.5)


def _glow(c, x, y, r):
    g = cairo.RadialGradient(x, y, 0, x, y, r)
    g.add_color_stop_rgb(0, 1.0, 0.86, 0.55)
    g.add_color_stop_rgb(0.5, 1.0, 0.48, 0.12)
    g.add_color_stop_rgb(1, 0.45, 0.08, 0.02)
    c.set_source(g)
    c.fill()


def _furnace(c, x, y):
    g = cairo.LinearGradient(x - 0.1, y, x + 0.1, y)
    for t, col in ((0, (0.6, 0.13, 0.03)), (0.3, (1, 0.50, 0.12)), (0.5, (1, 0.82, 0.45)), (0.75, (1, 0.45, 0.1)), (1, (0.5, 0.1, 0.03))):
        g.add_color_stop_rgb(t, *col)
    c.set_source(g)
    c.fill()


STATIONS = {
    "ring": (st_ring, dict(wear=0.3, grime=0.18)),
    "cylinder": (st_cylinder, dict(wear=0.35, grime=0.22)),
    "outpost": (st_outpost, dict(wear=0.25, grime=0.12, exposure=1.1)),
    "refinery": (st_refinery, dict(wear=0.7, grime=0.38, exposure=1.15)),
}

if __name__ == "__main__":
    for n in sys.argv[1:] or STATIONS:
        fn, opt = STATIONS[n]
        k, img = fitted(fn, 512, 3, 40 + list(STATIONS).index(n), centred=False, **opt)
        write_png(f"{OUT}/station_{n}.png", img)
