"""Axiom: ships without crews. Black and gunmetal, exact polygons, equal tiles, joints of violet light, not one window."""
import numpy as np

from forge import *

BLACK, COAL, GUN, STEEL, PALE = "#17191d", "#24272d", "#373c44", "#565d67", "#7d858f"
VIOLET, HOT, DEEPV = "#a86cff", "#d9bcff", "#6a3bd0"
MECH = ("#23262b", "#30343b", "#3e444c", "#1b1d21")
FIRE = dict(style="slot", col="#30343b", glow="#b98cff")


def tiles(k, clip, box, cw, ch=None, tone=0.16, tilt=0.03, line=0.45, dark=0.4, shift=True, seed=0, hexa=False):
    """Exact tiling: equal rectangles (every other column shifted by half) or hexagons."""
    x0, y0, x1, y1 = box
    ch = ch or cw * 2
    rng = np.random.default_rng(k.seed * 500 + seed)
    M, b = k.mask(clip)
    if M is None:
        return
    s, c = k._local(b)
    c.set_source_rgb(0.5, 0.5, 0.5)
    c.paint()
    outline = []
    if hexa:
        r = cw / math.sqrt(3)
        nx, ny = int((x1 - x0) / cw / 2) + 2, int((y1 - y0) / (1.5 * r) / 2) + 2
        cx, cy = (x0 + x1) / 2, (y0 + y1) / 2
        cells = [ngon(cx + (i + (j % 2) / 2) * cw, cy + j * 1.5 * r, r, 6, math.pi / 6) for i in range(-nx, nx + 1) for j in range(-ny, ny + 1)]
    else:
        cx, cy = (x0 + x1) / 2, (y0 + y1) / 2
        nx, ny = int((x1 - x0) / cw / 2) + 2, int((y1 - y0) / ch / 2) + 2
        cells = [rrect(cx + i * cw, cy + (j + (i % 2) / 2 * shift) * ch, cw, ch) for i in range(-nx, nx + 1) for j in range(-ny, ny + 1)]
    for p in cells:
        p(c)
        c.set_source_rgb(*rng.random(3))
        c.fill()
    a = (k._get(s)[..., :3].astype(np.float32) / 255 - 0.5) * 2 * M[..., None]
    k.C[b] *= (1 + a[..., 2] * tone)[..., None]
    k.TX[b] += a[..., 1] * tilt
    k.TY[b] += a[..., 0] * tilt
    k.G[b] = np.clip(k.G[b] * (1 + 0.3 * a[..., 1]), 0.03, 1)
    if line:
        k.groove(group(*cells), line * k.P, 0.0010, dark, clip)


def prism(k, pts, h, ch, z=None, col=COAL, cell=None, seed=1, half=True, hexa=False, gloss=0.62, rim=0.6, tone=0.16, line=0.45, long=2.0):
    """Exact block with sharp facets, a bright worked edge and equal tiles."""
    p = sym(pts) if half else poly(pts)
    k.slab(p, col, h, ch, z=z, gloss=gloss, vary=0.01)
    xs, ys = [q[0] for q in pts], [q[1] for q in pts]
    if cell:
        tiles(k, p, (-max(xs) if half else min(xs), min(ys), max(xs), max(ys)), cell, cell * long, tone, seed=seed, hexa=hexa, line=line)
    if rim:
        k.stroke(p, PALE, 2 * rim * k.P, 0.55, p)
    return p


def machine(k, clip, box, n, size=(1.3, 5), z=(0.002, 0.008)):
    k.scatter(clip, box, n, size, z, MECH, tanks=0.0, domes=0.0, gloss=0.6, grid=2.0)


def eye(k, x, y, r, n=6, rot=math.pi / 6):
    k.slab(ngon(x, y, r * 1.35, n, rot), STEEL, r * 0.3, r * 0.2, gloss=0.8)
    k.slab(ngon(x, y, r, n, rot), "#0b0a10", -r * 0.2, r * 0.05, gloss=1.0)
    k.neon(ngon(x, y, r * 0.72, n, rot), VIOLET, max(0.7, r * 0.10 / k.P), 1.0)

    def core(c):
        g = cairo.RadialGradient(x, y, 0, x, y, r * 0.5)
        g.add_color_stop_rgba(0, 1, 0.95, 1, 1)
        g.add_color_stop_rgba(0.35, *hexc(HOT), 0.9)
        g.add_color_stop_rgba(1, *hexc(DEEPV), 0)
        c.set_source(g)
        c.arc(x, y, r * 0.5, 0, math.tau)
        c.fill()
    k.glow(core)


def base(k, x, y, r):
    """Hexagonal seat below a turret ring."""
    with k.true(x, y):
        k.slab(ngon(x, y, r * 1.6, 6, math.pi / 6), GUN, r * 0.12, r * 0.12, gloss=0.6)
        k.stroke(ngon(x, y, r * 1.45, 6, math.pi / 6), VIOLET, 0.6 * k.P, 0.35)
    k.barbette(x, y, r, STEEL)


def drone(k):
    P = k.P
    k.both(lambda: k.engine(0.150, 0.975, 0.20, 0.20, z=0.02, **FIRE))

    def blade():
        # two blades that stand off the core, held by exact struts
        k.plate(lines([[(0.10, -0.18), (0.58, -0.30)], [(0.10, 0.22), (0.58, 0.34)]]), GUN, 0.04, 0.02, z=0.0, stroke=0.060, gloss=0.7)
        k.plate(lines([[(0.10, -0.18), (0.58, -0.30)], [(0.10, 0.22), (0.58, 0.34)]]), STEEL, 0.015, 0.01, stroke=0.018, gloss=0.8)
        b = [(0.50, -0.42), (0.60, -0.80), (0.66, -0.80), (0.80, -0.20), (0.80, 0.28), (0.66, 0.74), (0.58, 0.74), (0.50, 0.42)]
        prism(k, b, 0.11, 0.070, 0.01, COAL, 0.11, 2, half=False, line=0.9)
        k.neon(lines([[(0.655, -0.52), (0.655, 0.48)]]), VIOLET, 1.8)
        for y in (-0.30, 0.0, 0.30):
            k.slab(ngon(0.655, y, 0.055, 6, math.pi / 6), STEEL, 0.02, 0.015, gloss=0.8)
            k.groove(ngon(0.655, y, 0.026, 6, math.pi / 6), depth=0.02, dark=0.8, stroke=False)
        k.city([("dome", x, y, 0.024, 0.024, 0.010, PALE) for x, y in ((0.545, -0.36), (0.545, 0.36), (0.745, -0.18), (0.745, 0.24))], gloss=0.8)
    k.both(blade)
    prism(k, [(0, -0.965), (0.055, -0.93), (0.30, -0.36), (0.30, 0.44), (0.20, 0.80), (0, 0.80)], 0.07, 0.03, 0.02, BLACK, None, rim=1.0)
    prism(k, [(0, -0.78), (0.205, -0.32), (0.205, 0.10), (0, 0.24)], 0.09, 0.085, 0.06, GUN, 0.12, 3, line=0.9, rim=1.0)
    prism(k, [(0, 0.30), (0.225, 0.145), (0.235, 0.40), (0.16, 0.70), (0, 0.70)], 0.07, 0.05, 0.06, COAL, 0.10, 4, line=0.9, rim=1.0)
    k.neon(sym([(0, 0.27), (0.245, 0.10), (0.245, -0.33), (0, -0.85), ]), VIOLET, 1.4, 0.9)
    k.both(lambda: k.ribs(poly([(0.045, 0.45), (0.17, 0.45), (0.135, 0.62), (0.045, 0.62)]), (0.04, 0.45, 0.18, 0.62), 7, STEEL, 0.012))
    eye(k, 0, -0.27, 0.125)
    base(k, 0, 0.36 - 0.34 + 0.02, 0.055)
    k.pipe([(0, -0.94), (0, -1.03)], 0.012, PALE, z=0.04)


def fighter(k):
    P = k.P
    k.both(lambda: k.engine(0.120, 0.955, 0.15, 0.14, z=0.02, **FIRE))

    def wing():
        # chevron of three equal blades, each one step behind the last
        for i, (dx, dy, s) in enumerate(((0.40, 0.44, 0.62), (0.20, 0.20, 0.82), (0.0, 0.0, 1.0))):
            x0 = 0.115 + dx
            q = [(x0, -0.42 + dy), (x0 + 0.022, -0.50 + dy), (x0 + 0.205, 0.30 + dy * 0.72), (x0 + 0.205, 0.42 + dy * 0.62), (x0 + 0.10, 0.60 + dy * 0.45), (x0, 0.62 + dy * 0.42)]
            prism(k, q, 0.05 + 0.012 * i, 0.034, 0.015 + 0.014 * i, (GUN, COAL, GUN)[i], 0.075, 5 + i, half=False, line=0.7, rim=0.8, long=2.4)
            k.neon(lines([[(x0 - 0.004, -0.38 + dy), (x0 - 0.004, 0.60 + dy * 0.45)]]), VIOLET, 1.1, 0.9)
        base(k, 0.405, 0.42, 0.036)
        k.plate(rrect(0.325, -0.16, 0.022, 0.42, 0.0), "#2a2d33", 0.03, 0.008, z=0.01, gloss=0.8)
        k.beads([(0.325, -0.375)], HOT, 0.9)
        k.ribs(poly([(0.150, 0.34), (0.265, 0.34), (0.255, 0.50), (0.150, 0.50)]), (0.14, 0.34, 0.27, 0.50), 8, STEEL, 0.008)
    k.both(wing)
    prism(k, [(0, -0.985), (0.012, -0.985), (0.120, -0.30), (0.120, 0.40), (0.080, 0.82), (0, 0.82)], 0.07, 0.03, 0.02, BLACK, None, rim=0.8)
    prism(k, [(0, -0.93), (0.092, -0.29), (0.092, -0.02), (0, 0.10)], 0.09, 0.075, 0.06, GUN, 0.065, 9, line=0.7, rim=0.8, long=2.4)
    prism(k, [(0, 0.15), (0.092, 0.03), (0.092, 0.40), (0.060, 0.74), (0, 0.74)], 0.075, 0.04, 0.06, COAL, 0.065, 10, line=0.7, rim=0.8)
    k.neon(lines([[(-0.12, -0.05), (0, 0.125), (0.12, -0.05)]]), VIOLET, 1.4, clip=sym([(0, -0.985), (0.012, -0.985), (0.120, -0.30), (0.120, 0.40), (0.080, 0.82), (0, 0.82)]))
    eye(k, 0, -0.24, 0.042)
    k.ribs(rrect(0, 0.48, 0.080, 0.22), (-0.04, 0.37, 0.04, 0.59), 11, STEEL, 0.006)


def sloop(k):
    P = k.P
    k.engine(0, 0.985, 0.17, 0.14, z=0.03, **FIRE)
    k.both(lambda: k.engine(0.340, 0.905, 0.155, 0.13, z=0.02, **FIRE))

    def side():
        # stand-off blade on two struts
        for y in (0.12, 0.50):
            k.plate(lines([[(0.12, y - 0.06), (0.36, y + 0.04)]]), GUN, 0.04, 0.015, z=0.0, stroke=0.075, gloss=0.7)
            k.neon(lines([[(0.15, y - 0.0475), (0.30, y + 0.015)]]), VIOLET, 1.0)
        prism(k, [(0.235, 0.02), (0.330, -0.42), (0.350, -0.42), (0.600, 0.36), (0.600, 0.56), (0.445, 0.80), (0.255, 0.80), (0.235, 0.66)], 0.04, 0.02, 0.0, BLACK, None, half=False, rim=0.8)
        prism(k, [(0.258, 0.03), (0.338, -0.33), (0.405, -0.11), (0.405, 0.74), (0.275, 0.74), (0.258, 0.64)], 0.085, 0.058, 0.03, GUN, 0.07, 3, half=False, line=0.7, rim=0.8, long=2.4)
        prism(k, [(0.424, -0.05), (0.572, 0.375), (0.572, 0.545), (0.445, 0.735), (0.424, 0.735)], 0.055, 0.045, 0.03, COAL, 0.07, 4, half=False, line=0.7, rim=0.8)
        k.neon(lines([[(0.4145, -0.12), (0.4145, 0.76)]]), VIOLET, 1.3)
        k.ribs(rrect(0.335, 0.56, 0.075, 0.20), (0.29, 0.46, 0.38, 0.66), 12, STEEL, 0.008)
        base(k, 0.332, 0.20, 0.036)
    k.both(side)
    prism(k, [(0, -0.985), (0.020, -0.97), (0.180, -0.36), (0.195, 0.18), (0.150, 0.86), (0, 0.86)], 0.07, 0.03, 0.02, BLACK, None, rim=0.8)
    prism(k, [(0, -0.93), (0.130, -0.42), (0.085, -0.30), (0, -0.25)], 0.10, 0.075, 0.06, GUN, 0.07, 5, line=0.7, rim=0.8, long=2.2)
    prism(k, [(0, -0.20), (0.100, -0.265), (0.152, -0.37), (0.168, 0.10), (0.110, 0.20), (0, 0.235)], 0.10, 0.060, 0.06, COAL, 0.07, 6, line=0.7, rim=0.8, hexa=True)
    prism(k, [(0, 0.285), (0.115, 0.248), (0.168, 0.16), (0.128, 0.80), (0, 0.80)], 0.085, 0.045, 0.06, GUN, 0.07, 7, line=0.7, rim=0.8)
    cl = sym([(0, -0.985), (0.020, -0.97), (0.180, -0.36), (0.195, 0.18), (0.150, 0.86), (0, 0.86)])
    k.neon(lines([[(-0.2, -0.40), (-0.092, -0.282), (0, -0.225), (0.092, -0.282), (0.2, -0.40)], [(-0.2, 0.11), (-0.112, 0.224), (0, 0.26), (0.112, 0.224), (0.2, 0.11)]]), VIOLET, 1.5, clip=cl)
    eye(k, 0, -0.03, 0.062)
    k.neon(lines([[(0, -0.82), (0, -0.42)]]), VIOLET, 0.9)
    k.ribs(rrect(0, 0.54, 0.13, 0.30), (-0.07, 0.39, 0.07, 0.69), 16, STEEL, 0.008)


def freighter(k):
    P = k.P
    k.engine(0, 0.985, 0.16, 0.10, z=0.03, **FIRE)
    k.both(lambda: k.engine(0.185, 0.965, 0.13, 0.09, z=0.02, **FIRE))
    # beam with equal hexagonal cells on both sides: a honeycomb that is filled or empty
    prism(k, [(0, -0.75), (0.05, -0.75), (0.05, 0.75), (0, 0.75)], 0.05, 0.008, 0, BLACK, 0.03, 1)
    r = 0.1225
    w = r * math.sqrt(3)
    full = k.rng.random(64)
    n = 0
    for col in (1, 2):
        for row in range(6 if col == 1 else 5):
            y = (row - (2.5 if col == 1 else 2.0)) * 0.2145 - 0.005
            x = 0.058 + r * math.sqrt(3) / 2 * (0.96 if col == 1 else 1.0) + (0 if col == 1 else w * 0.885)
            f = 0.95 if n in (3, 9) else full[n] * 0.8
            n += 1

            def cell():
                k.slab(ngon(x, y, r, 6), BLACK, 0.03, 0.006, z=0.0, gloss=0.5)
                k.stroke(ngon(x, y, r * 0.985, 6), STEEL, 1.6 * P, 0.9)
                if f < 0.82:
                    c = (COAL, GUN, "#2b2a3a", "#40464f")[int(f * 5) % 4]
                    k.slab(ngon(x, y, r * 0.86, 6), c, 0.075, 0.026, z=0.015, gloss=0.6)
                    tiles(k, ngon(x, y, r * 0.86, 6), (x - r, y - r, x + r, y + r), 0.020, 0.040, line=0.5, seed=n)
                    k.slab(ngon(x, y, r * 0.40, 6), STEEL, 0.010, 0.010, gloss=0.7)
                    k.groove(lines([[(x + r * 0.42 * math.cos(a), y + r * 0.42 * math.sin(a)), (x + r * 0.84 * math.cos(a), y + r * 0.84 * math.sin(a))] for a in np.arange(6) * math.tau / 6]), 0.9 * P, 0.004, 0.6)
                    k.neon(ngon(x, y, r * 0.24, 6), VIOLET, 0.8, 0.9)
                else:
                    machine(k, ngon(x, y, r * 0.86, 6), (x - r, y - r, x + r, y + r), 50, (1.3, 4))
            k.both(cell)
    prism(k, [(0, -0.72), (0.032, -0.72), (0.032, 0.72), (0, 0.72)], 0.04, 0.010, 0.05, GUN, 0.02, 2)
    k.neon(lines([[(0, -0.68), (0, 0.68)]]), VIOLET, 1.0)
    prism(k, [(0, 0.70), (0.23, 0.70), (0.285, 0.75), (0.285, 0.85), (0.245, 0.895), (0, 0.895)], 0.04, 0.012, 0, BLACK, None)
    prism(k, [(0, 0.72), (0.085, 0.72), (0.085, 0.875), (0, 0.875)], 0.09, 0.03, 0.03, GUN, 0.03, 3)
    k.both(lambda: (prism(k, [(0.103, 0.72), (0.222, 0.72), (0.264, 0.758), (0.264, 0.842), (0.232, 0.875), (0.103, 0.875)], 0.07, 0.025, 0.03, COAL, 0.03, 4, half=False),
                    k.neon(lines([[(0.094, 0.70), (0.094, 0.89)]]), VIOLET, 1.1), k.ribs(rrect(0.175, 0.80, 0.09, 0.09), (0.13, 0.755, 0.22, 0.845), 11, STEEL, 0.006)))
    prism(k, [(0, -0.985), (0.055, -0.985), (0.175, -0.80), (0.115, -0.69), (0, -0.69)], 0.05, 0.012, 0, BLACK, None)
    prism(k, [(0, -0.965), (0.044, -0.965), (0.152, -0.80), (0.102, -0.71), (0, -0.71)], 0.09, 0.05, 0.03, GUN, 0.032, 5, hexa=True)
    eye(k, 0, -0.825, 0.036)
    k.both(lambda: k.neon(lines([[(0.060, -0.90), (0.120, -0.805), (0.085, -0.735)]]), VIOLET, 0.8))
    base(k, 0, -0.26, 0.028)
    base(k, 0, 0.27, 0.028)


def frigate(k):
    P = k.P
    k.both(lambda: (k.engine(0.058, 0.985, 0.100, 0.080, z=0.02, **FIRE), k.engine(0.205, 0.80, 0.080, 0.075, z=0.02, **FIRE)))

    def fin():
        prism(k, [(0.10, -0.02), (0.275, 0.46), (0.275, 0.70), (0.235, 0.74), (0.165, 0.74), (0.165, 0.60), (0.10, 0.52)], 0.035, 0.010, 0, BLACK, None, half=False)
        prism(k, [(0.125, 0.085), (0.190, 0.262), (0.190, 0.56), (0.125, 0.48)], 0.045, 0.022, 0.025, GUN, 0.030, 2, half=False)
        prism(k, [(0.203, 0.305), (0.262, 0.468), (0.262, 0.685), (0.230, 0.72), (0.203, 0.72)], 0.040, 0.020, 0.025, COAL, 0.030, 3, half=False)
        k.neon(lines([[(0.1965, 0.27), (0.1965, 0.74)]]), VIOLET, 1.0)
        k.ribs(rrect(0.158, 0.405, 0.036, 0.13), (0.14, 0.34, 0.176, 0.47), 14, STEEL, 0.005)
        base(k, 0.232, 0.545, 0.018)
        # forward canard
        prism(k, [(0.055, -0.62), (0.135, -0.42), (0.135, -0.33), (0.09, -0.30)], 0.040, 0.016, 0, COAL, 0.028, 4, half=False)
    k.both(fin)
    prism(k, [(0, -0.985), (0.014, -0.985), (0.088, -0.62), (0.105, -0.30), (0.120, 0.10), (0.120, 0.82), (0.100, 0.905), (0, 0.905)], 0.055, 0.012, 0.01, BLACK, None)
    cuts = [-0.96, -0.56, -0.22, 0.12, 0.46, 0.88]
    W = lambda y: np.interp(y, [-0.96, -0.62, -0.30, 0.10, 0.88], [0.010, 0.074, 0.091, 0.106, 0.100])
    for i, (a, b) in enumerate(zip(cuts[:-1], cuts[1:])):
        d = 0.030
        pts = [(0, a + (0 if i == 0 else d)), (W(a), a + 0.004), (W((a + b) / 2), (a + b) / 2), (W(b), b - 0.010), (0, b - 0.010 + (d if i < 4 else 0))]
        prism(k, pts, 0.070, 0.036, 0.04, GUN if i % 2 == 0 else COAL, 0.026, 10 + i, hexa=(i == 2))
    k.neon(lines([[(-0.13, y - 0.0065), (0, y + 0.0205), (0.13, y - 0.0065)] for y in cuts[1:-1]]), VIOLET, 1.1, clip=sym([(0, -0.985), (0.014, -0.985), (0.088, -0.62), (0.105, -0.30), (0.120, 0.10), (0.120, 0.90), (0, 0.905)]))
    k.neon(lines([[(0, -0.86), (0, -0.66)]]), VIOLET, 0.8)
    eye(k, 0, -0.045, 0.034)
    k.both(lambda: k.array(0.082, 0.18, 0.082, 0.42, 9, 0.016, 0.016, 0.008, STEEL, gloss=0.7))
    k.ribs(rrect(0, 0.80, 0.12, 0.07), (-0.06, 0.765, 0.06, 0.835), 14, STEEL, 0.005, along="x")
    base(k, 0, -0.40, 0.028)
    base(k, 0, 0.31, 0.030)
    k.mounts[:] = k.mounts[3:1:-1] + k.mounts[:2]
    base(k, 0, 0.655, 0.022)
    k.mounts.pop()


def destroyer(k):
    P = k.P
    k.both(lambda: (k.engine(0.135, 0.985, 0.120, 0.070, z=0.02, **FIRE), k.engine(0.030, 0.90, 0.045, 0.05, z=0.01, **FIRE)))
    # two exact blades and the lance that floats between them
    prism(k, [(0, -0.30), (0.05, -0.24), (0.05, 0.84), (0, 0.86)], 0.035, 0.008, 0, BLACK, None)
    machine(k, rrect(0, 0.3, 0.1, 1.0), (-0.05, -0.2, 0.05, 0.84), 260)
    prism(k, [(0, -0.90), (0.010, -0.86), (0.010, -0.24), (0, -0.22)], 0.03, 0.006, 0.02, STEEL, None, gloss=0.85)
    k.neon(lines([[(0, -0.84), (0, -0.10)]]), HOT, 1.2, 1.0)
    for y in np.arange(-0.80, -0.2, 0.075):
        k.slab(rrect(0, y, 0.034, 0.012), STEEL, 0.035, 0.004, z=0.02, gloss=0.8)

    def blade():
        prism(k, [(0.036, -0.86), (0.044, -0.985), (0.056, -0.985), (0.180, -0.30), (0.215, 0.10), (0.215, 0.80), (0.185, 0.92), (0.070, 0.92), (0.048, 0.86), (0.036, 0.10)], 0.045, 0.008, 0, BLACK, None, half=False)
        O = lambda y: np.interp(y, [-0.95, -0.30, 0.10, 0.80, 0.90], [0.056, 0.172, 0.206, 0.206, 0.184])
        cuts = [-0.94, -0.60, -0.30, -0.02, 0.26, 0.54, 0.90]
        for i, (a, b) in enumerate(zip(cuts[:-1], cuts[1:])):
            t = 0.022
            pts = [(0.046, a + t * 1.6), (O(a) - 0.002, a + 0.005), (O((a + b) / 2), (a + b) / 2), (O(b) - 0.002, b - 0.005), (0.046, b - 0.005 + (t * 1.35 if i < 5 else 0))]
            prism(k, pts, 0.060, 0.030, 0.03, (GUN, COAL)[i % 2], 0.022, 10 + i, half=False, hexa=(i == 3))
            if i:
                k.neon(lines([[(0.036, a + 0.032), (0.23, a - 0.003)]]), VIOLET, 0.9, clip=poly([(0.036, -0.86), (0.180, -0.30), (0.215, 0.10), (0.215, 0.80), (0.036, 0.9)]))
        k.ribs(rrect(0.128, 0.74, 0.07, 0.15), (0.09, 0.665, 0.165, 0.815), 20, STEEL, 0.005)
        k.array(0.192, 0.14, 0.192, 0.50, 16, 0.010, 0.014, 0.006, STEEL, gloss=0.7)
        base(k, 0.122, 0.40, 0.026)
        base(k, 0.118, -0.14, 0.024)
        base(k, 0.082, -0.54, 0.017)
    k.both(blade)
    prism(k, [(0, 0.06), (0.030, 0.10), (0.030, 0.22), (0, 0.26)], 0.05, 0.02, 0.05, GUN, None)
    eye(k, 0, 0.16, 0.020)
    k.mounts[:] = [k.mounts[i] for i in (0, 3, 1, 4, 2, 5)]


def cruiser(k):
    P = k.P
    k.engine(0, 0.985, 0.170, 0.060, z=0.03, **FIRE)
    k.both(lambda: k.engine(0.315, 0.800, 0.125, 0.055, z=0.02, **FIRE))
    # crossbars
    for y in (-0.10, 0.18, 0.46):
        prism(k, [(0, y - 0.035), (0.30, y - 0.035), (0.30, y + 0.035), (0, y + 0.035)], 0.030, 0.008, 0, BLACK, None)
        machine(k, rrect(0, y, 0.56, 0.055), (-0.28, y - 0.025, 0.28, y + 0.025), 130)
        k.neon(lines([[(-0.3, y), (0.3, y)]]), VIOLET, 1.0)

    def bar():
        prism(k, [(0.235, -0.40), (0.330, -0.56), (0.395, -0.40), (0.395, 0.66), (0.360, 0.76), (0.270, 0.76), (0.235, 0.66)], 0.045, 0.006, 0, BLACK, None, half=False)
        cuts = [-0.525, -0.27, 0.04, 0.32, 0.60, 0.745]
        for i, (a, b) in enumerate(zip(cuts[:-1], cuts[1:])):
            if i == 0:
                pts = [(0.243, -0.392), (0.328, -0.535), (0.387, -0.392), (0.387, b - 0.004), (0.243, b - 0.004)]
            elif i == 4:
                pts = [(0.243, a + 0.004), (0.387, a + 0.004), (0.387, 0.655), (0.355, 0.75), (0.275, 0.75), (0.243, 0.655)]
            else:
                pts = [(0.243, a + 0.004), (0.387, a + 0.004), (0.387, b - 0.004), (0.243, b - 0.004)]
            prism(k, pts, 0.050, 0.026, 0.03, (COAL, GUN)[i % 2], 0.018, 20 + i, half=False, hexa=(i == 2))
            k.neon(lines([[(0.235, b), (0.395, b)]]), VIOLET, 0.8)
        k.ribs(rrect(0.315, 0.52, 0.075, 0.10), (0.275, 0.47, 0.355, 0.57), 18, STEEL, 0.004)
        k.array(0.272, -0.235, 0.272, 0.01, 14, 0.012, 0.010, 0.006, STEEL, gloss=0.7)
        base(k, 0.315, 0.180, 0.024)
        base(k, 0.318, -0.330, 0.020)
        k.array(0.358, -0.235, 0.358, 0.01, 14, 0.012, 0.010, 0.006, STEEL, gloss=0.7)
    k.both(bar)
    hullp = [(0, -0.985), (0.018, -0.985), (0.125, -0.56), (0.160, -0.30), (0.160, 0.78), (0.115, 0.925), (0, 0.925)]
    prism(k, hullp, 0.060, 0.008, 0.01, BLACK, None)
    W = lambda y: np.interp(y, [-0.96, -0.56, -0.30, 0.78, 0.91], [0.014, 0.113, 0.148, 0.148, 0.108])
    cuts = [-0.965, -0.66, -0.40, -0.14, 0.14, 0.42, 0.66, 0.91]
    for i, (a, b) in enumerate(zip(cuts[:-1], cuts[1:])):
        q = (a + b) / 2
        if i == 0:
            prism(k, [(0, a), (W(a), a), (W(b), b - 0.004), (0, b - 0.004)], 0.070, 0.045, 0.05, GUN, 0.018, 30)
        else:
            # flank plates and a raised middle plate
            k.both(lambda: prism(k, [(0.062, a + 0.004), (W(a), a + 0.004), (W(q), q), (W(b), b - 0.004), (0.062, b - 0.004)], 0.055, 0.024, 0.045, (COAL, GUN)[i % 2], 0.018, 30 + i, half=False))
            prism(k, [(0, a + 0.004), (0.054, a + 0.004), (0.054, b - 0.004), (0, b - 0.004)], 0.070, 0.018, 0.055, (GUN, COAL)[i % 2], 0.018, 40 + i)
            k.both(lambda: k.array(W(q) - 0.022, a + 0.04, W(q) - 0.022, b - 0.04, 9, 0.010, 0.012, 0.006, STEEL, gloss=0.7))
        if i < 6:
            k.neon(lines([[(-W(b) - 0.01, b), (W(b) + 0.01, b)]]), VIOLET, 0.9)
    k.both(lambda: (k.neon(lines([[(0.058, -0.66), (0.058, 0.90)]]), DEEPV, 0.8, 0.9), k.ribs(rrect(0.105, 0.54, 0.05, 0.13), (0.08, 0.475, 0.13, 0.605), 24, STEEL, 0.004)))
    k.neon(lines([[(0, -0.90), (0, -0.70)]]), VIOLET, 0.8)
    # core: nested hexagons
    for r, h, c in ((0.110, 0.030, COAL), (0.084, 0.026, GUN), (0.058, 0.024, COAL)):
        k.slab(ngon(0, 0.0, r, 6, math.pi / 6), c, h, 0.014, gloss=0.7)
        k.stroke(ngon(0, 0.0, r, 6, math.pi / 6), PALE, 1.2 * P, 0.5)
    eye(k, 0, 0.0, 0.030)
    f = 18 * 2 / 560
    k.slab(rrect(0, 0.79, 0.09, 0.17), "#0d0e11", -0.012, 0.004, gloss=0.3)
    k.neon(rrect(0, 0.79, 0.085, 0.165), VIOLET, 0.6, 0.8)
    k.stamp("fighter_synthetic", 0, 0.750, f)
    k.stamp("fighter_synthetic", 0, 0.830, f)
    k.mounts[:] = [k.mounts[i] for i in (0, 2, 1, 3)]
    for y in (0.54, 0.28, -0.27, -0.53):
        base(k, 0, y, 0.028)
    k.mounts[:] = k.mounts[4:] + k.mounts[:4]


def battleship(k):
    P, m = k.P, 2 / 1100
    k.engine(0, 0.985, 0.200, 0.050, z=0.03, **FIRE)
    k.both(lambda: k.engine(0.185, 0.965, 0.120, 0.045, z=0.03, **FIRE))
    O = [(0, -0.985), (0.115, -0.985), (0.345, -0.50), (0.360, -0.44), (0.360, 0.62), (0.265, 0.935), (0, 0.935)]
    prism(k, O, 0.030, 0.006, 0, BLACK, None)
    machine(k, sym(O), (-0.36, -0.98, 0.36, 0.93), 2200)
    W = lambda y: np.interp(y, [-0.985, -0.50, -0.44, 0.62, 0.935], [0.115, 0.345, 0.360, 0.360, 0.265])
    # monolith of three tiers, cut into equal courses
    cuts = np.linspace(-0.97, 0.92, 10)
    for tier, (u, v, z, h, c1, c2) in enumerate(((0.70, 0.985, 0.015, 0.045, COAL, GUN), (0.36, 0.68, 0.030, 0.060, GUN, COAL), (0.0, 0.34, 0.045, 0.075, COAL, GUN))):
        for i, (a, b) in enumerate(zip(cuts[:-1], cuts[1:])):
            q, e = (a + b) / 2, 0.0035
            col = (c1, c2)[i % 2]
            if tier < 2:
                k.both(lambda: prism(k, [(W(a) * u, a + e), (W(a) * v, a + e), (W(q) * v, q), (W(b) * v, b - e), (W(b) * u, b - e), (W(q) * u, q)], h, 0.020, z, col, 0.013, 20 * tier + i, half=False, line=0.4, hexa=(tier == 1 and i in (3, 5))))
            else:
                prism(k, [(0, a + e), (W(a) * v, a + e), (W(q) * v, q), (W(b) * v, b - e), (0, b - e)], h, 0.022, z, col, 0.013, 60 + i, line=0.4)
    for v in (0.69, 0.35):
        k.both(lambda: k.neon(lines([[(W(y) * v, y) for y in (-0.97, -0.50, -0.44, 0.62, 0.92)]]), VIOLET, 0.9))
    k.neon(lines([[(-W(cuts[i]), cuts[i]), (W(cuts[i]), cuts[i])] for i in (2, 4, 6, 8)]), DEEPV, 0.8, 0.9)

    def detail():
        for i in (2, 4, 6):
            q = (cuts[i] + cuts[i + 1]) / 2
            k.array(W(q) * 0.94, cuts[i] + 0.02, W(q) * 0.94, cuts[i + 1] - 0.02, 16, 0.012, 0.007, 0.006, STEEL, gloss=0.7)
            k.ribs(rrect(W(q) * 0.52, q, 0.055, 0.11), (W(q) * 0.52 - 0.03, q - 0.055, W(q) * 0.52 + 0.03, q + 0.055), 26, STEEL, 0.004)
        for i in (3, 5):
            for j in range(5):
                for l in range(2):
                    k.slab(ngon(0.285 + 0.024 * l, cuts[i] + 0.035 + 0.035 * j, 0.0105, 6, math.pi / 6), "#0c0c10", -0.006, 0.001, gloss=0.4)
                    k.sparks([(0.285 + 0.024 * l, cuts[i] + 0.035 + 0.035 * j)], (VIOLET,), 1.2)
        # dock slot with a sloop
        k.slab(rrect(0.300, 0.605, 0.056, 0.10), "#0b0b0f", -0.015, 0.002, gloss=0.3)
        k.neon(rrect(0.300, 0.605, 0.053, 0.097), VIOLET, 0.6, 0.8)
        k.stamp("sloop_synthetic", 0.300, 0.605, 36 * m)
    k.both(detail)
    for r, h, c in ((0.128, 0.035, GUN), (0.100, 0.032, COAL), (0.074, 0.030, GUN), (0.050, 0.028, COAL)):
        k.slab(ngon(0, 0.075, r, 6), c, h, 0.012, gloss=0.7)
        tiles(k, ngon(0, 0.075, r, 6), (-r, 0.075 - r, r, 0.075 + r), 0.012, seed=int(r * 1000), hexa=True, line=0.4)
        k.stroke(ngon(0, 0.075, r, 6), PALE, 1.1 * P, 0.5)
    eye(k, 0, 0.075, 0.026)
    for y, r in ((-0.235, 0.038), (0.38, 0.038), (-0.44, 0.036), (0.60, 0.036), (-0.655, 0.032), (0.80, 0.030)):
        base(k, 0, y, r)
    for y in (0.18, -0.34):
        for s in (1, -1):
            base(k, s * 0.187, y - 0.105, 0.022)


def capital(k):
    P, m = k.P, 2 / 2200
    f = 18 * m
    k.both(lambda: (k.engine(0.085, 0.985, 0.130, 0.036, z=0.02, **FIRE), k.engine(0.355, 0.955, 0.150, 0.036, z=0.02, **FIRE)))
    # an exact frame: two long hulls, a core bar and launch racks across the gaps
    racks = np.linspace(-0.66, 0.70, 13)

    def rack():
        for i, y in enumerate(racks):
            k.slab(rrect(0.215, y, 0.13, 0.012), GUN, 0.016, 0.003, z=0, gloss=0.6)
            k.neon(lines([[(0.155, y), (0.28, y)]]), DEEPV, 0.6, 0.9)
            if i < 12 and i not in (3, 8):
                for j in range(6):
                    if k.rng.random() < 0.85:
                        k.stamp("fighter_synthetic", 0.168 + 0.0195 * j, y + 0.020, f, z=0.004, h=0.004)
                        k.stamp("drone_synthetic", 0.168 + 0.0195 * j, y + 0.046, 0.011, z=0.004, h=0.004)
        k.stamp("frigate_synthetic", 0.212, racks[3] + 0.057, 0.098, math.pi / 2, z=0.004, h=0.006)
        k.stamp("sloop_synthetic", 0.190, racks[8] + 0.057, 36 * m, z=0.004)
        k.stamp("sloop_synthetic", 0.235, racks[8] + 0.057, 36 * m, z=0.004)
    k.both(rack)

    def side():
        O = [(0.275, -0.70), (0.330, -0.90), (0.375, -0.90), (0.470, -0.62), (0.470, 0.78), (0.430, 0.930), (0.275, 0.930)]
        prism(k, O, 0.040, 0.004, 0, BLACK, None, half=False)
        machine(k, poly(O), (0.27, -0.9, 0.47, 0.93), 900, (1.1, 4))
        X = lambda y: np.interp(y, [-0.90, -0.62, 0.78, 0.92], [0.372, 0.464, 0.464, 0.430])
        I = lambda y: np.interp(y, [-0.90, -0.70, 0.92], [0.332, 0.281, 0.281])
        cuts = np.linspace(-0.885, 0.915, 13)
        for i, (a, b) in enumerate(zip(cuts[:-1], cuts[1:])):
            e = 0.0028
            M = lambda y, t: I(y) + (X(y) - I(y)) * t
            for (u, v, h, z) in ((0, 0.47, 0.040, 0.025), (0.50, 1.0, 0.032, 0.020)):
                prism(k, [(M(a, u), a + e), (M(a, v), a + e), (M(b, v), b - e), (M(b, u), b - e)], h, 0.012, z, (COAL, GUN, BLACK)[(i + (u > 0)) % 2 if i % 5 else 2], 0.0105, 30 + 2 * i + (u > 0), half=False, line=0.4)
            if i % 3 == 1:
                k.ribs(rrect(M(a, 0.75), (a + b) / 2, 0.050, 0.09), (M(a, 0.75) - 0.03, a + 0.03, M(a, 0.75) + 0.03, b - 0.03), 24, STEEL, 0.003)
            elif i % 3 == 2:
                k.district(rrect(M(a, 0.25), (a + b) / 2, 0.066, 0.12), (M(a, 0.25) - 0.033, a + 0.015, M(a, 0.25) + 0.033, b - 0.015), 6, 1.0, (0.003, 0.018), (GUN, STEEL, COAL), seed=i, light=(VIOLET, HOT), glow=0.4, gloss=0.6)
        k.neon(lines([[(M(y, 0.485), y) for y in (-0.88, -0.70, -0.62, 0.78, 0.91)]]), VIOLET, 0.9)
        k.sparks([(X(y) + 0.003, y) for y in np.arange(-0.86, 0.90, 0.012)], (VIOLET, DEEPV), 1.0)
    k.both(side)
    # end beams and the core bar
    for a, b in ((-0.78, -0.70), (0.76, 0.93)):
        prism(k, [(0, a), (0.30, a), (0.30, b), (0, b)], 0.055, 0.012, 0.01, GUN, 0.011, int(abs(a) * 100), line=0.4)
    C = [(0, -0.985), (0.055, -0.985), (0.130, -0.80), (0.130, 0.90), (0.105, 0.95), (0, 0.95)]
    prism(k, C, 0.050, 0.004, 0.01, BLACK, None)
    cuts = np.linspace(-0.975, 0.935, 11)
    V = lambda y: np.interp(y, [-0.985, -0.80, 0.90, 0.95], [0.052, 0.124, 0.124, 0.100])
    for i, (a, b) in enumerate(zip(cuts[:-1], cuts[1:])):
        e = 0.003
        prism(k, [(0, a + e), (V(a), a + e), (V((a + b) / 2), (a + b) / 2), (V(b), b - e), (0, b - e)], 0.055, 0.018, 0.045, (GUN, COAL)[i % 2], 0.011, 80 + i, line=0.4, hexa=i in (4, 6))
        if i in (1, 3, 7):
            k.both(lambda: k.array(0.095, a + 0.03, 0.095, b - 0.03, 18, 0.020, 0.005, 0.006, STEEL, gloss=0.7))
        k.neon(lines([[(-V(b), b), (V(b), b)]]), VIOLET, 0.7) if i < 10 else None
    k.district(rrect(0, 0.26, 0.17, 0.24), (-0.085, 0.14, 0.085, 0.38), 8, 1.0, (0.004, 0.040), (GUN, STEEL, COAL), (0, 0.10), 0.12, seed=77, light=(VIOLET, HOT), glow=0.5, gloss=0.6)
    for r, h, c in ((0.112, 0.045, COAL), (0.088, 0.040, GUN), (0.064, 0.038, COAL), (0.042, 0.034, GUN)):
        k.slab(ngon(0, 0.04, r, 4, 0), c, h, 0.010, gloss=0.7)
        k.stroke(ngon(0, 0.04, r, 4, 0), PALE, 1.1 * P, 0.5)
    eye(k, 0, 0.04, 0.020, 4, 0)
    for y, r in ((-0.30, 0.026), (0.52, 0.026), (-0.56, 0.026), (0.69, 0.024)):
        base(k, 0, y, r)
    for x, y in ((0.372, 0.09), (0.355, -0.655), (0.372, 0.555), (0.372, -0.36)):
        for s in (1, -1):
            base(k, s * x, y, 0.018)


def titan(k):
    P, m = k.P, 2 / 5200
    k.engine(0, 0.985, 0.200, 0.032, z=0.03, **FIRE)
    k.both(lambda: [k.engine(x, y, w, 0.030, z=0.02, **FIRE) for x, y, w in ((0.170, 0.975, 0.100), (0.415, 0.820, 0.110))])
    # four satellites held by struts; ships wait in the gaps
    sats = ((0.415, -0.42), (0.415, 0.60))

    def satellite():
        for sx, sy in sats:
            for d in (-0.05, 0.05):
                k.slab(poly([(0.18, sy + d - 0.008), (sx, sy + d - 0.008), (sx, sy + d + 0.008), (0.18, sy + d + 0.008)]), GUN, 0.022, 0.003, z=0, gloss=0.6)
                k.neon(lines([[(0.2, sy + d), (sx, sy + d)]]), VIOLET, 0.7)
            p = poly([(sx, sy - 0.235), (sx + 0.095, sy - 0.11), (sx + 0.095, sy + 0.11), (sx, sy + 0.235), (sx - 0.095, sy + 0.11), (sx - 0.095, sy - 0.11)])
            k.slab(p, BLACK, 0.040, 0.004, z=0, gloss=0.6)
            machine(k, p, (sx - 0.1, sy - 0.235, sx + 0.1, sy + 0.235), 500, (1.1, 4))
            for t, h, c in ((0.93, 0.030, COAL), (0.72, 0.026, GUN), (0.50, 0.024, COAL)):
                q = poly([(sx, sy - 0.235 * t), (sx + 0.095 * t, sy - 0.11 * t), (sx + 0.095 * t, sy + 0.11 * t), (sx, sy + 0.235 * t), (sx - 0.095 * t, sy + 0.11 * t), (sx - 0.095 * t, sy - 0.11 * t)])
                k.slab(q, c, h, 0.007, gloss=0.65)
                tiles(k, q, (sx - 0.1, sy - 0.23, sx + 0.1, sy + 0.23), 0.0085, seed=int(t * 100), line=0.4)
                k.neon(q, VIOLET if t < 0.8 else DEEPV, 0.6, 0.9)
                k.stroke(q, PALE, 0.8 * P, 0.35)
            k.district(poly([(sx, sy - 0.10), (sx + 0.040, sy - 0.045), (sx + 0.040, sy + 0.045), (sx, sy + 0.10), (sx - 0.040, sy + 0.045), (sx - 0.040, sy - 0.045)]), (sx - 0.04, sy - 0.1, sx + 0.04, sy + 0.1), 5, 0.9, (0.004, 0.035), (GUN, STEEL, COAL), (sx, sy), 0.03, seed=int(sy * 100) + 50, light=(VIOLET, HOT), glow=0.4, gloss=0.6)
        # quay between the satellites
        k.slab(rrect(0.300, 0.09, 0.012, 0.56), GUN, 0.02, 0.003, z=0, gloss=0.6)
        k.neon(lines([[(0.300, -0.18), (0.300, 0.36)]]), VIOLET, 0.7)
        for y in np.linspace(-0.16, 0.34, 5):
            k.slab(rrect(0.31, y, 0.16, 0.008), GUN, 0.016, 0.002, z=0, gloss=0.6)
        for i, y in enumerate(np.linspace(-0.16, 0.34, 5)[:-1]):
            for j, (n, L) in enumerate((("destroyer", 320), ("frigate", 180), ("freighter", 140))[: 3 if i % 2 else 2]):
                k.stamp(n + "_synthetic", (0.340, 0.368, 0.388)[j], y + 0.0625, min(L * m, 0.112), z=0.004, h=0.006)
    k.both(satellite)
    # main body: long hexagon with trenches in equal steps
    B = lambda t: [(0, -0.985 * t), (0.275 * t, -0.50 * t), (0.275 * t, 0.62 * t), (0.17 * t, 0.955 * t), (0, 0.955 * t)]
    prism(k, B(1), 0.040, 0.004, 0, BLACK, None)
    machine(k, sym(B(1)), (-0.28, -0.98, 0.28, 0.95), 2600, (1.1, 4))
    for i, (t, h, c) in enumerate(((0.965, 0.045, GUN), (0.83, 0.050, BLACK), (0.70, 0.050, STEEL), (0.57, 0.040, BLACK))):
        q = sym(B(t))
        k.slab(q, c, h, 0.013, gloss=0.62)
        tiles(k, q, (-0.28, -0.98, 0.28, 0.95), 0.0095, 0.019, seed=100 + i, line=0.4, hexa=(i == 1))
        k.stroke(q, PALE, 0.9 * P, 0.45)
        k.neon(sym(B(t - 0.012)), VIOLET if i in (1, 3) else DEEPV, 0.7, 0.75)
        if i % 2 == 0:
            continue
        # equal machines along the step
        pts = []
        o = mirror_pts(B(t - 0.066))
        for a, b in zip(o, o[1:] + o[:1]):
            L = math.hypot(b[0] - a[0], b[1] - a[1])
            c_ = max(int(L / 0.022), 1)
            pts += [(a[0] + (b[0] - a[0]) * (j + 0.5) / c_, a[1] + (b[1] - a[1]) * (j + 0.5) / c_) for j in range(c_)]
        k.city([("box", x, y, 0.010, 0.010, 0.006 if j % 5 else 0.024, GUN if j % 5 else PALE) for j, (x, y) in enumerate(pts)], gloss=0.6)
        k.sparks([p for j, p in enumerate(pts) if j % 5 == 0], (HOT, VIOLET), 1.1)
    # the city of machines: towers on an exact raster, rising to the core
    core = sym(B(0.46))
    k.slab(core, "#0e0f13", 0.012, 0.004, gloss=0.5)
    items, lamps = [], []
    g = 0.0125
    for i in range(-11, 12):
        for j in range(-37, 37):
            x, y = i * g, j * g + 0.0
            d = math.hypot(x / 0.13, (y - 0.0) / 0.42)
            z = 0.006 + 0.075 * math.exp(-d * d * 3.2) * (0.35 + 0.65 * float(k.rng.random()))
            big = (i % 4 == 0 and j % 4 == 0)
            if d < 0.20:
                continue
            items.append(("box", x, y, g * (0.92 if big else 0.70), g * (0.92 if big else 0.70), z * (1.25 if big else 0.8), (STEEL if big else (GUN, COAL, STEEL)[int(k.rng.integers(3))])))
            if k.rng.random() < 0.30:
                lamps.append((x + g / 2, y + g / 2))
    k.city(sorted(items, key=lambda q: q[5]), sym(B(0.45)), gloss=0.65, roof=False)
    k.sparks(lamps, (VIOLET, HOT, DEEPV), 1.0, clip=sym(B(0.45)))
    for r, h, c in ((0.062, 0.070, COAL), (0.047, 0.040, GUN), (0.033, 0.036, COAL)):
        k.slab(ngon(0, 0, r, 6, math.pi / 6), c, h, 0.007, gloss=0.7)
        k.stroke(ngon(0, 0, r, 6, math.pi / 6), PALE, 1.0 * P, 0.5)
    eye(k, 0, 0, 0.018)
    # landing slots fore and aft: light lanes, no paint marks
    for y0, y1 in ((-0.74, -0.50), (0.50, 0.74)):
        k.slab(rrect(0, (y0 + y1) / 2, 0.060, y1 - y0), "#0b0b0f", -0.010, 0.002, gloss=0.3)
        k.beads([(s * 0.027, y) for s in (-1, 1) for y in np.arange(y0 + 0.008, y1, 0.012)], VIOLET, 0.55, 0.9)
        k.neon(lines([[(0, y0 + 0.02), (0, y1 - 0.02)]]), DEEPV, 0.6)
        k.stamp("sloop_synthetic", 0.0, (y0 + y1) / 2 + 0.03, 60 * m, h=0.002)
    spots = [(0, -0.835, 0.020), (0, 0.840, 0.020)]
    spots += [(s * x, y, r) for x, y, r in ((0.210, 0.06, 0.017), (0.190, -0.40, 0.016), (0.200, 0.50, 0.016), (0.110, 0.80, 0.015), (0.105, -0.655, 0.015), (0.415, -0.560, 0.013), (0.415, 0.740, 0.013)) for s in (1, -1)]
    for x, y, r in spots:
        base(k, x, y, r)


SHIPS = {
    "drone": (drone, dict(wear=0.3, grime=0.15, exposure=1.6)),
    "fighter": (fighter, dict(wear=0.25, grime=0.12, exposure=1.6)),
    "sloop": (sloop, dict(wear=0.2, grime=0.10, exposure=1.6)),
    "freighter": (freighter, dict(wear=0.25, grime=0.2, exposure=1.65)),
    "frigate": (frigate, dict(wear=0.2, grime=0.15, exposure=1.65)),
    "destroyer": (destroyer, dict(wear=0.2, grime=0.15, exposure=1.65)),
    "cruiser": (cruiser, dict(wear=0.2, grime=0.15, exposure=1.65)),
    "battleship": (battleship, dict(wear=0.2, grime=0.15, exposure=1.65)),
    "capital": (capital, dict(wear=0.15, grime=0.15, exposure=1.65)),
    "titan": (titan, dict(wear=0.15, grime=0.15, exposure=1.65)),
}
