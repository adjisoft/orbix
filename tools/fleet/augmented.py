"""Meridian Covenant: ivory shells that seem to have grown over dark bronze machine frames; ribs, crescents, amber light."""
import numpy as np

from forge import *

IVORY, BONE, SAND = "#b9ad94", "#978a71", "#7c6f5a"
HUSK = "#5b4834"  # shell of dark bronze
BRONZE, DEEP, COPPER, BRASS = "#5f4733", "#33271f", "#8a5a38", "#a07c48"
AMBER, GOLD = "#ffb040", "#ffd79a"
MECH = ("#54412f", "#6d5439", "#40342a", "#83684a", "#4a4844")
FIRE = dict(style="petal", col="#5a4736", glow="#ffb565")


def frame(k, path, h, z=0.0, ch=None, n=0, box=None, size=(1.3, 5), ribs=0, seed=1):
    """Bronze skeleton: machinery with cross ribs."""
    k.slab(path, DEEP, h, ch or 2 * k.P, z=z, gloss=0.45)
    if n:
        k.scatter(path, box, n, size, (0.002, 0.009), MECH, tanks=0.25, gloss=0.5)
    if ribs:
        x0, y0, x1, y1 = box
        d = (y1 - y0) / ribs
        k.plate(lines([[(x0, y0 + d * (i + 0.5)), (x1, y0 + d * (i + 0.5))] for i in range(ribs)]), BRONZE, 0.012, 0.004, stroke=d * 0.32, clip=path, gloss=0.6)


def shell(k, pts, h, ch, z=None, col=IVORY, seed=1, cell=None, trim=1.6, half=False, tone=0.06, shape="round", line=0.45, gloss=0.42, lamps=0, inset=2.6):
    """Grown armour: spline outline, rounded edge, bronze rim, faint plates, amber lights that follow the edge."""
    P = k.P
    path = symsmooth(pts) if half else smooth(pts)
    k.slab(path, col, h, ch, z=z, shape=shape, gloss=gloss)
    xs, ys = [p[0] for p in pts], [p[1] for p in pts]
    k.plating(path, (0 if half else min(xs), min(ys), max(xs), max(ys)), cell or 12 * P, 1.8, seed, tone=tone, tilt=0.03, line=line, dark=0.22, split=True, mirror=half)
    if trim:
        k.stroke(path, BRONZE, 2 * trim * P, 0.9, path)
        k.groove(path, 2 * (trim + 0.5) * P + 0.8 * P, 0.0, 0.0, path)
    if lamps:
        q = curve(mirror_pts(pts) if half else pts, lamps, True)
        c = np.mean(np.array(q), 0)
        d = inset * P
        q = [(x - (x - c[0]) / max(math.hypot(x - c[0], y - c[1]), 1e-6) * d, y - (y - c[1]) / max(math.hypot(x - c[0], y - c[1]), 1e-6) * d) for x, y in q]
        k.sparks([p for p in q if k.rng.random() < 0.75], (AMBER, GOLD, "#fff0cf"), 0.9)
    return path


def bone(k, pts, w, col=BONE, h=None, z=None, gloss=0.45):
    """Curved strut."""
    k.plate(smooth(pts, closed=False), DEEP, (h or w * 0.7) * 0.6, w * 0.3, z=z, stroke=w * 1.35, cap=cairo.LINE_CAP_ROUND)
    k.plate(smooth(pts, closed=False), col, h or w * 0.7, w * 0.55, z=z, stroke=w, cap=cairo.LINE_CAP_ROUND, gloss=gloss)


def lens(k, x, y, rx, ry, z=None):
    """Amber eye or lit dome."""
    k.plate(ell(x, y, rx * 1.22, ry * 1.18), BRASS, rx * 0.25, rx * 0.12, z=z, gloss=0.7)
    k.glass(ell(x, y, rx, ry), (x - rx, y - ry, x + rx, y + ry), "#1c0f05", "#ffe2b0", rx * 0.5, rim=0.8, frame=BRONZE, warm="#ff9a30")


def drone(k):
    P = k.P
    k.both(lambda: k.engine(0.17, 0.985, 0.23, 0.25, z=0.02, **FIRE))

    def limbs():
        # hind and fore limbs, thrusters at the ends, claws in front
        bone(k, [(0.20, 0.10), (0.50, 0.06), (0.66, 0.24), (0.68, 0.50)], 0.060, BRONZE, z=0.0)
        bone(k, [(0.20, -0.16), (0.46, -0.24), (0.66, -0.10), (0.75, 0.10)], 0.050, BRONZE, z=0.0)
        bone(k, [(0.16, -0.48), (0.38, -0.60), (0.42, -0.80), (0.27, -0.97)], 0.055, BONE, z=0.02)
        bone(k, [(0.13, -0.56), (0.24, -0.68), (0.24, -0.80), (0.15, -0.90)], 0.034, COPPER, z=0.02)
        for x, y, r in ((0.68, 0.52, 0.105), (0.75, 0.12, 0.075)):
            shell(k, [(x, y - 1.5 * r), (x + r, y - 0.5 * r), (x + r * 0.9, y + r), (x, y + 1.4 * r), (x - r * 0.9, y + r), (x - r, y - 0.5 * r)], 0.10, 0.06, 0.02, IVORY, 3, 0.2)
            k.plate(circ(x, y, r * 0.52), BRONZE, 0.01, 0.01, gloss=0.7)
            k.plate(circ(x, y, r * 0.38), "#090604", -0.04, 0.01, wear=0)
            k.beads([(x, y + r * 0.95)], AMBER, 1.6)
        for x, y in ((0.38, -0.60), (0.50, 0.06), (0.46, -0.235)):
            k.plate(circ(x, y, 0.040), BRASS, 0.03, 0.02, gloss=0.7)
            k.groove(circ(x, y, 0.018), 1.2 * P, 0.006, 0.6)
    k.both(limbs)
    body = symsmooth([(0, -0.52), (0.20, -0.44), (0.32, -0.10), (0.33, 0.30), (0.24, 0.66), (0.10, 0.80), (0, 0.80)])
    frame(k, body, 0.08, 0.01, 0.03, 70, (-0.33, -0.5, 0.33, 0.8), (3, 9), 14)
    k.pipe([(0, -0.35), (0, 0.72)], 0.05, COPPER)
    k.both(lambda: (shell(k, [(0.035, -0.40), (0.17, -0.37), (0.295, -0.10), (0.310, 0.26), (0.235, 0.58), (0.12, 0.68), (0.085, 0.50), (0.075, 0.10), (0.045, -0.20)], 0.12, 0.11, 0.05, IVORY, 5, 0.30, 2),
                    k.groove(smooth([(0.13, -0.33), (0.215, -0.05), (0.215, 0.30), (0.15, 0.62)], closed=False), 1.4 * P, 0.008, 0.5),
                    k.beads([(0.262, -0.02), (0.274, 0.07), (0.276, 0.16)], AMBER, 1.5)))
    k.barbette(0, 0.10, 0.075, BRASS)
    shell(k, [(0, -0.80), (0.10, -0.77), (0.185, -0.62), (0.165, -0.45), (0.06, -0.38), (0, -0.375)], 0.13, 0.10, 0.04, BONE, 7, 0.3, 2, half=True)
    lens(k, 0, -0.63, 0.095, 0.105)
    k.both(lambda: lens(k, 0.125, -0.505, 0.022, 0.026))
    k.city([("dome", s * x, y, 0.024, 0.024, 0.012, BRASS) for s in (-1, 1) for x, y in ((0.115, -0.30), (0.165, 0.60), (0.23, 0.45), (0.09, 0.42), (0.09, 0.22))], gloss=0.7)


def fighter(k):
    P = k.P
    k.engine(0, 0.985, 0.20, 0.20, z=0.03, **FIRE)
    k.both(lambda: k.engine(0.205, 0.80, 0.11, 0.13, z=0.02, **FIRE))

    def wing():
        # crescent that sweeps forward to the tips
        frame(k, smooth([(0.08, 0.06), (0.32, 0.20), (0.56, 0.06), (0.69, -0.26), (0.735, -0.50), (0.755, -0.20), (0.70, 0.22), (0.50, 0.52), (0.25, 0.68), (0.08, 0.70)]), 0.03, 0, 0.02, 60, (0.08, 0, 0.75, 0.7), (2, 7), 0)
        shell(k, [(0.10, 0.10), (0.32, 0.225), (0.565, 0.085), (0.695, -0.22), (0.735, -0.47), (0.742, -0.20), (0.69, 0.10), (0.60, 0.235), (0.40, 0.375), (0.10, 0.43)], 0.05, 0.045, 0.02, IVORY, 1, 0.16, 1.4, line=0.6)
        for i, (a, b, w) in enumerate((((0.16, 0.45), (0.14, 0.68), 0.05), ((0.27, 0.43), (0.27, 0.65), 0.045), ((0.38, 0.40), (0.39, 0.585), 0.04), ((0.48, 0.345), (0.50, 0.495), 0.035), ((0.565, 0.275), (0.59, 0.395), 0.03))):
            bone(k, [a, ((a[0] + b[0]) / 2 + 0.01, (a[1] + b[1]) / 2), b], w, SAND if i % 2 else BONE, z=0.015)
        k.beads([(0.735, -0.30)], AMBER, 1.6)
        k.pipe([(0.335, 0.20), (0.335, -0.22)], 0.022, "#4b4036", z=0.03)
        shell(k, [(0.335, -0.02), (0.372, 0.08), (0.375, 0.24), (0.335, 0.34), (0.295, 0.24), (0.298, 0.08)], 0.05, 0.03, 0.05, BONE, 4, 0.2, 1)
        k.barbette(0.485, 0.185, 0.040, BRASS)
        k.stroke(smooth([(0.40, 0.33), (0.58, 0.20), (0.665, 0.02), (0.705, -0.20)], closed=False), COPPER, 0.016)
    k.both(wing)
    body = [(0, -0.985), (0.030, -0.88), (0.080, -0.62), (0.125, -0.30), (0.150, 0.06), (0.140, 0.44), (0.095, 0.74), (0, 0.80)]
    frame(k, symsmooth(body), 0.09, 0.02, 0.05, 50, (-0.15, 0.0, 0.15, 0.8), (2, 7), 22)
    shell(k, [(0, -0.98), (0.026, -0.88), (0.070, -0.62), (0.108, -0.30), (0.100, -0.08), (0.055, 0.03), (0, 0.05)], 0.11, 0.09, 0.05, IVORY, 6, 0.14, 1.4, half=True, line=0.6)
    k.both(lambda: shell(k, [(0.045, 0.10), (0.115, -0.02), (0.135, 0.12), (0.128, 0.42), (0.085, 0.68), (0.040, 0.72), (0.030, 0.40)], 0.09, 0.05, 0.06, IVORY, 8, 0.14, 1.4, line=0.6))
    k.pipe([(0, 0.08), (0, 0.72)], 0.026, COPPER, z=0.12)
    k.city([("box", 0, y, 0.05, 0.016, 0.02, BRASS) for y in np.arange(0.14, 0.7, 0.07)], gloss=0.6)
    k.glass(symsmooth([(0, -0.62), (0.030, -0.55), (0.053, -0.38), (0.045, -0.22), (0, -0.16)]), (-0.053, -0.62, 0.053, -0.16), "#1c1006", "#ffe6bd", frame=BRONZE, warm="#c87a28",
            frames=[[(-0.1, -0.36), (0, -0.42), (0.1, -0.36)]])
    k.both(lambda: k.beads([(0.074, -0.50), (0.085, -0.42), (0.094, -0.34)], AMBER, 1.0))


def sloop(k):
    P = k.P
    k.both(lambda: k.engine(0.105, 0.985, 0.165, 0.18, z=0.03, **FIRE))
    k.both(lambda: k.engine(0.315, 0.80, 0.115, 0.13, z=0.02, **FIRE))

    def wing():
        w = [(0.10, -0.22), (0.28, -0.16), (0.48, 0.02), (0.61, 0.30), (0.645, 0.60), (0.625, 0.80), (0.56, 0.62), (0.44, 0.50), (0.28, 0.60), (0.10, 0.66)]
        frame(k, smooth(w), 0.03, 0, 0.02, 90, (0.1, -0.2, 0.65, 0.8), (2, 6), 0)
        # feathers of radiator between the bones
        for i in range(5):
            a = (0.20 + 0.085 * i, 0.26 + 0.02 * i)
            b = (0.215 + 0.090 * i, 0.60 - 0.055 * i + 0.022 * i * i)
            k.ribs(poly([(a[0] - 0.032, a[1]), (a[0] + 0.032, a[1]), (b[0] + 0.028, b[1]), (b[0] - 0.028, b[1])], 0.01), (a[0] - 0.05, a[1], b[0] + 0.05, b[1]), 13, SAND, 0.012, z=0.02)
        shell(k, [(0.10, -0.20), (0.28, -0.145), (0.475, 0.035), (0.600, 0.31), (0.632, 0.60), (0.620, 0.76), (0.575, 0.52), (0.46, 0.30), (0.28, 0.24), (0.10, 0.30)], 0.055, 0.055, 0.025, IVORY, 1, 0.15, 1.5, line=0.55, lamps=0)
        k.stroke(smooth([(0.14, -0.10), (0.28, -0.06), (0.44, 0.10), (0.555, 0.34), (0.60, 0.62)], closed=False), COPPER, 0.020)
        k.stroke(smooth([(0.14, -0.065), (0.27, -0.025), (0.42, 0.13), (0.535, 0.36), (0.59, 0.62)], closed=False), COPPER, 0.007)
        k.beads([(0.622, 0.68)], AMBER, 1.5)
        shell(k, [(0.315, -0.02), (0.365, 0.08), (0.375, 0.34), (0.360, 0.58), (0.315, 0.68), (0.270, 0.58), (0.255, 0.34), (0.265, 0.08)], 0.09, 0.055, 0.045, BONE, 3, 0.13, 1.3, line=0.55)
        for y in (0.22, 0.44):
            k.plate(rrect(0.315, y, 0.128, 0.024, 0.004), BRASS, 0.008, 0.006, gloss=0.7)
        k.barbette(0.462, 0.20, 0.036, BRASS)
    k.both(wing)
    body = [(0, -0.985), (0.045, -0.94), (0.090, -0.78), (0.115, -0.55), (0.140, -0.28), (0.185, 0.02), (0.200, 0.32), (0.180, 0.62), (0.130, 0.82), (0, 0.86)]
    frame(k, symsmooth(body), 0.10, 0.02, 0.05, 70, (-0.2, -0.1, 0.2, 0.86), (2, 6), 34)
    shell(k, [(0, -0.98), (0.042, -0.935), (0.084, -0.78), (0.106, -0.55), (0.122, -0.32), (0.080, -0.20), (0, -0.16)], 0.12, 0.085, 0.05, IVORY, 6, 0.12, 1.4, half=True, line=0.55)
    k.both(lambda: (shell(k, [(0.055, -0.14), (0.130, -0.24), (0.168, 0.02), (0.182, 0.28), (0.150, 0.36), (0.070, 0.33), (0.045, 0.08)], 0.10, 0.06, 0.06, IVORY, 8, 0.12, 1.4, line=0.55),
                    shell(k, [(0.070, 0.38), (0.150, 0.41), (0.180, 0.40), (0.165, 0.60), (0.115, 0.78), (0.055, 0.79), (0.045, 0.56)], 0.10, 0.055, 0.05, IVORY, 9, 0.12, 1.4, line=0.55),
                    k.beads([(0.098, -0.50), (0.105, -0.44), (0.111, -0.38), (0.152, 0.02), (0.160, 0.08), (0.165, 0.14)], AMBER, 1.0)))
    k.pipe([(0, -0.10), (0, 0.80)], 0.030, COPPER, z=0.12)
    k.city([("box", 0, y, 0.060, 0.015, 0.02, BRASS) for y in np.arange(-0.06, 0.8, 0.055)], gloss=0.6)
    k.slab(circ(0, 0.10, 0.062), BRASS, 0.05, 0.012, gloss=0.6)
    lens(k, 0, 0.10, 0.042, 0.042)
    k.glass(symsmooth([(0, -0.90), (0.036, -0.86), (0.064, -0.74), (0.066, -0.60), (0.040, -0.50), (0, -0.48)]), (-0.066, -0.9, 0.066, -0.48), "#1c1006", "#ffe6bd", frame=BRONZE, warm="#d88a35",
            frames=[[(-0.1, -0.60), (0, -0.66), (0.1, -0.60)], [(-0.1, -0.73), (0, -0.79), (0.1, -0.73)]])


def freighter(k):
    P = k.P
    k.engine(0, 0.985, 0.15, 0.12, z=0.03, **FIRE)
    k.both(lambda: k.engine(0.165, 0.955, 0.115, 0.10, z=0.02, **FIRE))
    frame(k, symsmooth([(0, -0.75), (0.045, -0.70), (0.055, 0.0), (0.075, 0.60), (0.10, 0.75), (0, 0.80)]), 0.05, 0, 0.01, 260, (-0.1, -0.7, 0.1, 0.8), (1.5, 5), 70)
    cols = (BONE, "#6e6a5c", "#7d5038", "#5c6458", SAND, "#8f8468")
    rows = [-0.505, -0.26, -0.015, 0.23, 0.475]

    def hold():
        for i, y in enumerate(rows):
            half = (0.355, 0.400, 0.415, 0.400, 0.350)[i]
            # three capsules per bay, each made of rings
            n = 3
            for j in range(n):
                w = (half - 0.065) / n
                x = 0.065 + w * (j + 0.5)
                h = 0.205 - 0.012 * j
                col = cols[int(k.rng.integers(len(cols)))]
                k.plate(rrect(x, y + 0.015 * j, w * 0.92, h, w * 0.42), col, 0.075, prof=cyl(x, w * 0.47), z=0.005, gloss=0.4)
                k.groove(lines([[(x - w / 2, y + 0.015 * j + d), (x + w / 2, y + 0.015 * j + d)] for d in np.linspace(-h * 0.36, h * 0.36, 9)]), 0.6 * P, 0.002, 0.3)
                for d in (-0.055, 0.055):
                    k.plate(rrect(x, y + 0.015 * j + d, w * 0.95, 0.012), BRASS, 0.006, 0.003, gloss=0.6)
                k.fill(rrect(x + w * 0.05, y + 0.015 * j, w * 0.3, 0.018), IVORY, 0.7)
                k.beads([(x, y + 0.015 * j - h * 0.40)], AMBER, 0.6)
        for i, y in enumerate([-0.635, -0.385, -0.14, 0.105, 0.35, 0.60]):
            e = (0.32, 0.395, 0.425, 0.425, 0.395, 0.33)[i]
            bone(k, [(0.02, y - 0.02), (e * 0.5, y - 0.035), (e * 0.86, y + 0.0), (e, y + 0.075)], 0.030, IVORY, 0.05, z=0.05)
            k.sparks([(e * t, y - 0.028 + 0.03 * t ** 3) for t in np.linspace(0.2, 0.85, 12)], (AMBER, GOLD), 0.8)
            k.plate(circ(e, y + 0.075, 0.014), BRASS, 0.02, 0.008, gloss=0.7)
    k.both(hold)
    for y in np.arange(-0.60, 0.60, 0.049):
        k.slab(ell(0, y, 0.040, 0.020), BONE if int(round(y * 100)) % 2 else IVORY, 0.030, 0.012, z=0.055, shape="round")
    st = [(0, 0.62), (0.10, 0.63), (0.22, 0.68), (0.265, 0.77), (0.235, 0.87), (0.12, 0.905), (0, 0.905)]
    frame(k, symsmooth(st), 0.06, 0.01, 0.02, 160, (-0.26, 0.62, 0.26, 0.9), (1.5, 5), 0)
    shell(k, [(0, 0.64), (0.055, 0.65), (0.070, 0.75), (0.055, 0.86), (0, 0.875)], 0.08, 0.04, 0.05, IVORY, 4, 0.05, 1.3, half=True)
    k.both(lambda: (shell(k, [(0.090, 0.66), (0.19, 0.69), (0.245, 0.77), (0.215, 0.86), (0.10, 0.88), (0.085, 0.77)], 0.07, 0.04, 0.04, BONE, 5, 0.05, 1.3, lamps=40),
                    k.ribs(smooth([(0.125, 0.715), (0.19, 0.735), (0.205, 0.785), (0.18, 0.83), (0.125, 0.835)]), (0.10, 0.70, 0.22, 0.84), 13, BRONZE, 0.01)))
    head = [(0, -0.985), (0.085, -0.965), (0.165, -0.90), (0.195, -0.80), (0.165, -0.70), (0.08, -0.655), (0, -0.65)]
    frame(k, symsmooth(head), 0.06, 0.01, 0.02)
    shell(k, [(0, -0.975), (0.08, -0.955), (0.155, -0.895), (0.182, -0.80), (0.150, -0.725), (0.07, -0.700), (0, -0.695)], 0.09, 0.06, 0.03, IVORY, 6, 0.055, 1.4, half=True, lamps=70)
    shell(k, [(0, -0.685), (0.07, -0.690), (0.135, -0.71), (0.12, -0.68), (0.06, -0.662), (0, -0.66)], 0.05, 0.02, 0.03, HUSK, 7, 0.055, 1.2, half=True)
    k.glass(symsmooth([(0, -0.945), (0.05, -0.935), (0.075, -0.91), (0.045, -0.905), (0, -0.91)]), (-0.075, -0.945, 0.075, -0.90), "#1c1006", "#ffe6bd", h=0.012, frame=BRONZE, warm="#ffa040", rim=0.8,
            frames=[[(x, -0.96), (x * 0.9, -0.86)] for x in (-0.08, -0.04, 0, 0.04, 0.08)])
    k.city([("box", s * x, -0.80, 0.012, 0.05, 0.01, BRASS) for s in (-1, 1) for x in (0.03, 0.055)], gloss=0.6)
    k.barbette(0, -0.263, 0.030, BRASS)
    k.barbette(0, 0.228, 0.030, BRASS)


def frigate(k):
    P = k.P
    k.engine(0, 0.985, 0.095, 0.085, z=0.03, **FIRE)
    k.both(lambda: k.engine(0.092, 0.955, 0.070, 0.070, z=0.02, **FIRE))

    def fins():
        for pts, sd in (([(0.09, 0.14), (0.20, 0.24), (0.300, 0.48), (0.315, 0.68), (0.255, 0.58), (0.16, 0.50), (0.09, 0.50)], 1), ([(0.08, -0.36), (0.150, -0.28), (0.205, -0.12), (0.205, 0.02), (0.165, -0.05), (0.09, -0.08)], 2)):
            frame(k, smooth(pts), 0.025, 0, 0.01, 110, (0.08, pts[0][1], 0.32, 0.7), (1.4, 4), 0)
            c = np.mean(np.array(pts), 0)
            shell(k, [(c[0] + (x - c[0]) * 0.93, c[1] + (y - c[1]) * 0.93 - 0.006) for x, y in pts], 0.035, 0.028, 0.02, IVORY if sd == 1 else BONE, sd, 0.05, 1.2, lamps=60)
        for i in range(5):
            k.stroke(smooth([(0.12, 0.24 + 0.05 * i), (0.20, 0.31 + 0.055 * i), (0.27, 0.46 + 0.045 * i)], closed=False), BRONZE, 0.8 * P, 0.8, smooth([(0.09, 0.14), (0.20, 0.24), (0.300, 0.48), (0.315, 0.68), (0.255, 0.58), (0.16, 0.50), (0.09, 0.50)]))
        k.beads([(0.303, 0.60)], AMBER, 1.0)
        k.barbette(0.185, 0.375, 0.024, BRASS)
    k.both(fins)
    body = [(0, -0.985), (0.030, -0.93), (0.070, -0.70), (0.105, -0.40), (0.125, -0.05), (0.130, 0.30), (0.120, 0.65), (0.09, 0.86), (0, 0.90)]
    frame(k, symsmooth(body), 0.05, 0.015, 0.02, 500, (-0.13, -0.8, 0.13, 0.88), (1.4, 5), 70)
    # overlapping shells from bow to stern
    for i, (a, b, w0, w1) in enumerate(((-0.975, -0.62, 0.012, 0.070), (-0.60, -0.24, 0.074, 0.106), (-0.22, 0.10, 0.108, 0.120), (0.12, 0.44, 0.120, 0.120), (0.46, 0.84, 0.117, 0.080))):
        col = IVORY if i % 2 == 0 else BONE
        if i == 0:
            shell(k, [(0, a), (w0 + 0.012, a + 0.06), (w1 * 0.72, (a + b) / 2), (w1, b - 0.03), (w1 * 0.6, b + 0.02), (0, b + 0.05)], 0.07, 0.045, 0.045, col, 10 + i, 0.05, 1.3, half=True, lamps=90)
        else:
            k.both(lambda: shell(k, [(0.028, a + 0.045), (w0 * 0.6, a + 0.015), (w0 * 0.96, a - 0.01), (max(w0, w1) * 1.0, (a + b) / 2), (w1 * 0.96, b - 0.03), (w1 * 0.6, b), (0.028, b + 0.02)], 0.065, 0.032, 0.045, col, 10 + i, 0.05, 1.2, lamps=70))
    k.pipe([(0, -0.52), (0, 0.84)], 0.020, COPPER, z=0.075)
    k.city([("box", 0, y, 0.036, 0.010, 0.012, BRASS) for y in np.arange(-0.50, 0.84, 0.036)], gloss=0.6)
    # bridge
    shell(k, [(0, 0.17), (0.040, 0.20), (0.060, 0.28), (0.045, 0.38), (0, 0.42)], 0.045, 0.03, 0.10, IVORY, 20, 0.05, 1.2, half=True)
    k.windows([(p, q) for p, q in zip(curve([(-0.048, 0.27), (-0.03, 0.215), (0, 0.20), (0.03, 0.215), (0.048, 0.27)], 14)[:-1], curve([(-0.048, 0.27), (-0.03, 0.215), (0, 0.20), (0.03, 0.215), (0.048, 0.27)], 14)[1:])], 2, 1.2, 1.0, (AMBER, GOLD))
    lens(k, 0, 0.315, 0.020, 0.024)
    for y in (-0.25, 0.60):
        k.slab(circ(0, y, 0.044), BRONZE, 0.03, 0.008)
        k.barbette(0, y, 0.032, BRASS)
    # keep the order: large central turrets first
    k.mounts[:] = k.mounts[2:] + k.mounts[:2]


def destroyer(k):
    P = k.P
    k.engine(0, 0.985, 0.13, 0.085, z=0.03, **FIRE)
    k.both(lambda: k.engine(0.135, 0.955, 0.090, 0.070, z=0.02, **FIRE))
    k.plate(rrect(0, -0.36, 0.030, 0.90), "#5c5044", 0.030, prof=cyl(0, 0.017), z=0.01, gloss=0.8)
    for y in np.arange(-0.76, 0.05, 0.06):
        k.plate(ell(0, y, 0.030, 0.013), BRASS, 0.030, 0.008, z=0.012, gloss=0.7)
    k.beads([(0, y + 0.03) for y in np.arange(-0.76, 0.0, 0.06)], AMBER, 0.7)
    low = [(0, 0.0), (0.12, 0.02), (0.20, 0.18), (0.255, 0.44), (0.255, 0.66), (0.19, 0.84), (0.10, 0.90), (0, 0.90)]
    frame(k, symsmooth(low), 0.04, 0, 0.01, 800, (-0.25, 0.0, 0.25, 0.9), (1.2, 4.5), 0)

    def jaw():
        j = [(0.060, 0.14), (0.052, -0.25), (0.060, -0.60), (0.028, -0.86), (0.030, -0.985), (0.085, -0.88), (0.140, -0.62), (0.165, -0.28), (0.165, 0.08), (0.12, 0.18)]
        frame(k, smooth(j), 0.035, 0, 0.01, 260, (0.03, -0.9, 0.17, 0.15), (1.2, 4), 60)
        # scales along the horn
        for i, (a, b) in enumerate(((-0.965, -0.735), (-0.75, -0.50), (-0.515, -0.24), (-0.255, 0.06))):
            f = lambda y: np.interp(y, [-0.985, -0.88, -0.62, -0.28, 0.1], [0.036, 0.082, 0.136, 0.160, 0.160])
            g = lambda y: np.interp(y, [-0.985, -0.86, -0.60, -0.25, 0.14], [0.030, 0.034, 0.066, 0.058, 0.066])
            m = (a + b) / 2
            shell(k, [(g(a) + 0.004, a + 0.01), (f(a), a + 0.015), (f(m), m), (f(b), b), ((f(b) + g(b)) / 2, b + 0.02), (g(b), b - 0.01), (g(m), m)], 0.055, 0.024, 0.025, (HUSK, SAND, BONE, IVORY)[i], 10 + i, 0.036, 1.2, lamps=60)
        # flank lobe
        shell(k, [(0.135, 0.16), (0.185, 0.20), (0.236, 0.42), (0.240, 0.62), (0.185, 0.80), (0.135, 0.83), (0.140, 0.50)], 0.05, 0.035, 0.02, BONE, 20, 0.04, 1.2, lamps=90)
        k.ribs(smooth([(0.165, 0.56), (0.205, 0.56), (0.208, 0.64), (0.180, 0.74), (0.158, 0.74)]), (0.15, 0.55, 0.22, 0.75), 20, BRONZE, 0.006)
    k.both(jaw)
    frame(k, symsmooth([(0, 0.0), (0.09, 0.05), (0.128, 0.20), (0.130, 0.60), (0.095, 0.86), (0, 0.90)]), 0.06, 0.03, 0.01, 300, (-0.13, 0, 0.13, 0.9), (1.2, 4), 46)
    shell(k, [(0, 0.02), (0.07, 0.06), (0.112, 0.18), (0.112, 0.27), (0.06, 0.31), (0, 0.32)], 0.065, 0.04, 0.05, IVORY, 21, 0.04, 1.3, half=True, lamps=70)
    shell(k, [(0, 0.345), (0.06, 0.335), (0.118, 0.295), (0.122, 0.42), (0.110, 0.54), (0.05, 0.57), (0, 0.575)], 0.070, 0.04, 0.05, BONE, 22, 0.04, 1.3, half=True, lamps=70)
    shell(k, [(0, 0.60), (0.05, 0.595), (0.108, 0.565), (0.105, 0.70), (0.075, 0.82), (0, 0.85)], 0.060, 0.04, 0.05, IVORY, 23, 0.04, 1.3, half=True, lamps=70)
    shell(k, [(0, 0.36), (0.038, 0.38), (0.055, 0.44), (0.040, 0.51), (0, 0.535)], 0.040, 0.025, None, IVORY, 24, 0.04, 1.2, half=True, lamps=34)
    lens(k, 0, 0.435, 0.018, 0.022)
    k.barbette(0, 0.165, 0.036, BRASS)
    k.barbette(0, 0.695, 0.036, BRASS)
    for y, x in ((0.47, 0.198), (-0.38, 0.112)):
        for s in (1, -1):
            k.barbette(s * x, y, 0.022, BRASS)


def cruiser(k):
    P = k.P
    k.engine(0, 0.985, 0.115, 0.075, z=0.03, **FIRE)
    k.both(lambda: (k.engine(0.105, 0.965, 0.075, 0.060, z=0.03, **FIRE), k.engine(0.268, 0.915, 0.075, 0.062, z=0.02, **FIRE)))
    # struts to the crescents
    for y in (-0.04, 0.16, 0.36, 0.56, 0.72):
        k.both(lambda: (bone(k, [(0.05, y - 0.03), (0.18, y - 0.045), (0.32, y + 0.02)], 0.030, BRONZE, 0.03, z=0.0), k.sparks([(0.13 + 0.008 * i, y - 0.043 + 0.0008 * i) for i in range(18)], (AMBER, GOLD), 0.9)))

    def crescent():
        c = [(0.245, 0.86), (0.225, 0.62), (0.262, 0.30), (0.262, 0.0), (0.205, -0.28), (0.135, -0.46), (0.270, -0.32), (0.375, -0.06), (0.420, 0.26), (0.405, 0.58), (0.330, 0.84)]
        frame(k, smooth(c), 0.035, 0, 0.008, 900, (0.13, -0.45, 0.42, 0.87), (1.3, 5), 0)
        out = lambda y: np.interp(y, [-0.46, -0.32, -0.06, 0.26, 0.58, 0.84], [0.150, 0.262, 0.366, 0.410, 0.396, 0.330])
        inn = lambda y: np.interp(y, [-0.46, -0.28, 0.0, 0.30, 0.62, 0.86], [0.145, 0.213, 0.272, 0.274, 0.240, 0.255])
        for i, (a, b) in enumerate(((-0.44, -0.20), (-0.215, 0.02), (0.005, 0.24), (0.225, 0.45), (0.435, 0.65), (0.635, 0.85))):
            m = (a + b) / 2
            shell(k, [(inn(a), a + 0.012), (out(a), a - 0.004), (out(m), m), (out(b) - 0.004, b - 0.010), ((inn(b) + out(b)) / 2, b + 0.010), (inn(b), b - 0.004), (inn(m), m)], 0.055, 0.024, 0.02, (HUSK, HUSK, SAND, BONE, SAND, HUSK)[i], 10 + i, 0.03, 1.4, lamps=110)
        for m in (0.34, 0.545):
            k.ribs(smooth([(0.295, m - 0.05), (0.350, m - 0.045), (0.352, m + 0.04), (0.29, m + 0.045)]), (0.28, m - 0.055, 0.36, m + 0.05), 22, BRONZE, 0.005)
        k.beads([(0.413, 0.30), (0.395, 0.60)], AMBER, 1.2)
        k.barbette(0.330, 0.125, 0.026, BRASS)
        k.barbette(0.262, -0.205, 0.020, BRASS)
    k.both(crescent)
    body = [(0, -0.985), (0.040, -0.90), (0.080, -0.62), (0.110, -0.30), (0.140, 0.05), (0.150, 0.40), (0.135, 0.70), (0.10, 0.88), (0, 0.92)]
    frame(k, symsmooth(body), 0.06, 0.015, 0.012, 1100, (-0.15, -0.9, 0.15, 0.9), (1.3, 5), 100)
    W = lambda y: np.interp(y, [-0.985, -0.90, -0.62, -0.30, 0.05, 0.40, 0.70, 0.88], [0.008, 0.034, 0.072, 0.102, 0.132, 0.142, 0.127, 0.090])
    shell(k, [(0, -0.98), (0.030, -0.90), (0.052, -0.78), (0.066, -0.64), (0.045, -0.60), (0, -0.585)], 0.075, 0.045, 0.05, IVORY, 20, 0.03, 1.5, half=True, lamps=120)
    for i, (a, b) in enumerate(((-0.60, -0.37), (-0.38, -0.13), (-0.14, 0.12), (0.11, 0.37), (0.36, 0.62), (0.61, 0.87))):
        m = (a + b) / 2
        k.both(lambda: (shell(k, [(0.030, a + 0.035), (W(a) * 0.6, a + 0.012), (W(a), a - 0.004), (W(m), m), (W(b) * 0.98, b - 0.012), (W(b) * 0.6, b + 0.004), (0.030, b + 0.012)], 0.060, 0.030, 0.055, BONE if i % 2 == 0 else IVORY, 30 + i, 0.03, 1.4, lamps=110),
                        k.windows([((W(m - 0.06) - 0.012, m - 0.06), (W(m + 0.06) - 0.012, m + 0.06))], 2.6, 0.9, 0.8, (AMBER, GOLD))))
    k.pipe([(0, -0.56), (0, 0.86)], 0.018, COPPER, z=0.085)
    k.city([("box", 0, y, 0.040, 0.008, 0.012, BRASS) for y in np.arange(-0.55, 0.86, 0.026)], gloss=0.6)
    # bridge: three stacked shells with a lit dome
    shell(k, [(0, 0.06), (0.052, 0.09), (0.080, 0.19), (0.062, 0.31), (0, 0.36)], 0.040, 0.03, 0.115, IVORY, 40, 0.03, 1.5, half=True, lamps=90)
    shell(k, [(0, 0.10), (0.034, 0.12), (0.052, 0.19), (0.038, 0.26), (0, 0.29)], 0.034, 0.022, None, BONE, 41, 0.03, 1.2, half=True, lamps=60)
    lens(k, 0, 0.185, 0.022, 0.030)
    for y in (-0.36, 0.49, -0.13, 0.735):
        k.slab(circ(0, y, 0.050), BRONZE, 0.035, 0.008)
        k.barbette(0, y, 0.035, BRASS)
    k.mounts[:] = k.mounts[4:] + k.mounts[:1] + k.mounts[2:3] + k.mounts[1:2] + k.mounts[3:4]


def battleship(k):
    P, m_ = k.P, 2 / 1100
    k.engine(0, 0.985, 0.13, 0.065, z=0.03, **FIRE)
    k.both(lambda: (k.engine(0.120, 0.970, 0.085, 0.055, z=0.03, **FIRE), k.engine(0.215, 0.930, 0.065, 0.048, z=0.02, **FIRE)))
    W = lambda y: np.interp(y, [-0.985, -0.95, -0.85, -0.65, -0.35, 0.0, 0.35, 0.65, 0.85, 0.93], [0.06, 0.13, 0.205, 0.265, 0.315, 0.345, 0.350, 0.325, 0.270, 0.22])
    ys = np.linspace(-0.975, 0.92, 16)
    out = [(0, -0.985)] + [(W(y), y) for y in ys] + [(0, 0.935)]
    frame(k, symsmooth(out), 0.04, 0, 0.008, 2600, (-0.35, -0.97, 0.35, 0.93), (1.2, 5), 0)
    cuts = [-0.97, -0.74, -0.50, -0.25, 0.0, 0.25, 0.48, 0.70, 0.90]
    # three rows of scales that overlap towards the stern, as on a trilobite
    for i in reversed(range(len(cuts) - 1)):
        a, b = cuts[i], cuts[i + 1]
        mid = (a + b) / 2

        def scales():
            for j, (u, v) in enumerate(((0.66, 1.0), (0.33, 0.68))):
                sag = 0.035 * (1 - j * 0.4)
                x0a, x1a, x0b, x1b = W(a) * u, W(a) * v, W(b) * u, W(b) * v
                shell(k, [(x0a + 0.004, a + 0.012), (x1a - 0.004, a + 0.012 + sag * 0.4), (W(mid) * v, mid + sag), (x1b - 0.006, b + sag * 0.8), ((x0b + x1b) / 2, b + 0.018), (x0b + 0.002, b - 0.002), (W(mid) * u, mid)],
                      0.040 + 0.012 * j, 0.016, 0.015 + 0.022 * j, mix(HUSK, SAND, 0.15 * k.rng.random()) if j == 0 else mix(SAND, BONE, 0.3 + 0.7 * k.rng.random()), 10 * i + j, 0.024, 1.5, lamps=120)
            x = W(mid) * 0.83
            if i in (3, 5):
                k.ribs(smooth([(x - 0.022, mid - 0.045), (x + 0.022, mid - 0.04), (x + 0.024, mid + 0.045), (x - 0.022, mid + 0.05)]), (x - 0.03, mid - 0.05, x + 0.03, mid + 0.055), 22, BRONZE, 0.004)
            if i == 6:
                k.slab(ell(x, mid, 0.040, 0.050), "#1d150f", -0.012, 0.004, gloss=0.2)
                k.beads([(x + 0.042 * math.cos(t), mid + 0.052 * math.sin(t)) for t in np.arange(14) * math.tau / 14], AMBER, 0.7)
                k.stamp("sloop_augmented", x, mid, 36 * m_)
        k.both(scales)
        f = W(a) * 0.36
        shell(k, [(0, a + 0.010), (f, a + 0.018), (W(mid) * 0.37, mid), (W(b) * 0.35, b - 0.004), (W(b) * 0.2, b + 0.020), (0, b + 0.026)], 0.045, 0.018, 0.060, mix(BONE, IVORY, 0.45 + 0.55 * (i % 2)), 200 + i, 0.024, 1.5, half=True, lamps=150)
    # crest with the citadel
    k.pipe([(0, -0.80), (0, 0.86)], 0.014, COPPER)
    k.city([("box", 0, y, 0.034, 0.007, 0.010, BRASS) for y in np.arange(-0.80, 0.86, 0.022)], gloss=0.6)
    for s, h, col in ((1.0, 0.030, BRONZE), (0.86, 0.030, IVORY), (0.62, 0.028, BONE), (0.40, 0.026, IVORY)):
        shell(k, [(0, 0.12 - 0.17 * s), (0.055 * s, 0.12 - 0.13 * s), (0.092 * s, 0.12), (0.070 * s, 0.12 + 0.13 * s), (0, 0.12 + 0.17 * s)], h, 0.014, None, col, int(300 + s * 100), 0.022, 1.2, half=True, lamps=int(130 * s))
    lens(k, 0, 0.12, 0.022, 0.030)
    k.both(lambda: k.district(smooth([(0.055, 0.03), (0.095, 0.05), (0.105, 0.14), (0.080, 0.22), (0.060, 0.20), (0.080, 0.12)]), (0.05, 0.02, 0.11, 0.23), 6, 1, (0.003, 0.016), (BONE, SAND, BRONZE), seed=3, light=(AMBER, GOLD)))
    for y, r in ((-0.20, 0.042), (0.42, 0.042), (-0.44, 0.042), (0.63, 0.040), (-0.68, 0.036), (0.81, 0.032)):
        k.slab(circ(0, y, r * 1.45), BRONZE, 0.016, 0.006)
        k.barbette(0, y, r, BRASS)
    for y in (0.125, -0.38):
        for s in (1, -1):
            k.barbette(s * W(y) * 0.83, y, 0.024, BRASS)


def capital(k):
    P, m = k.P, 2 / 2200
    f = 18 * m
    k.both(lambda: [k.engine(x, y, w, 0.045, z=0.02, **FIRE) for x, y, w in ((0.105, 0.985, 0.080), (0.200, 0.975, 0.080), (0.290, 0.945, 0.060))])
    # the slit: a lit canal with a landing strip on its floor
    k.slab(rrect(0, -0.02, 0.24, 1.76), "#231b15", 0.012, 0.003, z=0)
    k.runway(0, -0.05, 0.080, 1.66, col="#3b342c", light=AMBER, dash="#d9cdb4", lamps=7)
    k.both(lambda: (k.scatter(rrect(0.085, 0, 0.05, 1.6), (0.06, -0.82, 0.11, 0.80), 420, (1.1, 4), (0.002, 0.009), MECH), k.sparks([(0.048 + 0.003 * j, y) for y in np.arange(-0.85, 0.78, 0.006) for j in range(2)], (AMBER, GOLD, "#ff8f30"), 0.9)))
    for y, r in ((-0.55, 0.1), (0.18, 0), (0.60, 0)):
        k.stamp("fighter_augmented", 0.02 * (1 if r else -1), y, f, r)

    def lobe():
        L = [(0.070, -0.80), (0.105, -0.985), (0.205, -0.80), (0.330, -0.45), (0.440, -0.05), (0.470, 0.32), (0.430, 0.66), (0.330, 0.90), (0.16, 0.945), (0.105, 0.80), (0.085, 0.40), (0.095, 0.0), (0.095, -0.45)]
        path = smooth(L)
        frame(k, path, 0.045, 0, 0.006, 2600, (0.07, -0.95, 0.47, 0.94), (1.1, 5), 0)
        O = lambda y: np.interp(y, [-0.985, -0.80, -0.45, -0.05, 0.32, 0.66, 0.90], [0.115, 0.196, 0.320, 0.430, 0.459, 0.420, 0.330])
        I = lambda y: np.interp(y, [-0.985, -0.80, -0.45, 0.0, 0.40, 0.80, 0.94], [0.106, 0.086, 0.108, 0.108, 0.098, 0.116, 0.155])
        cuts = [-0.955, -0.72, -0.48, -0.24, 0.0, 0.22, 0.44, 0.66, 0.90]
        for i, (a, b) in enumerate(zip(cuts[:-1], cuts[1:])):
            q = (a + b) / 2
            split = [0, 0.36, 0.70, 1.0] if i > 1 else [0, 0.55, 1.0]
            for j in range(len(split) - 1):
                u, v = split[j], split[j + 1]
                X = lambda y, t: I(y) + (O(y) - I(y)) * t
                e = 0.003
                shell(k, [(X(a, u) + e, a + 0.008), ((X(a, u) + X(a, v)) / 2, a + 0.014), (X(a, v) - e, a + 0.008), (X(q, v) - e, q), (X(b, v) - e, b - 0.004), ((X(b, u) + X(b, v)) / 2, b + 0.006), (X(b, u) + e, b - 0.004), (X(q, u) + e, q)],
                      0.034, 0.014, 0.022 + 0.008 * (len(split) - 2 - j), mix(HUSK, SAND, 0.2 * k.rng.random()) if j == len(split) - 2 else mix(BONE, IVORY, k.rng.random()) if j == 0 else mix(SAND, BONE, k.rng.random()), 20 * i + j, 0.017, 1.2, lamps=90, inset=2.2)
            # hangar mouths to the canal
            for t in (0.25, 0.5, 0.75):
                y = a + (b - a) * t
                k.slab(rrect(I(y) + 0.004, y, 0.020, 0.036), "#140e09", -0.012, 0.001, gloss=0.1)
                k.sparks([(I(y) + 0.004 + dx * P, y + dy * P) for dx in (-2, 2) for dy in range(-6, 7, 3)], (AMBER, "#ff9a40"), 1.0)
        # towns, gardens, pads
        for x, y, w, h, sd in ((0.300, 0.110, 0.13, 0.15, 1), (0.215, -0.36, 0.08, 0.17, 2), (0.270, 0.550, 0.12, 0.13, 3)):
            t = smooth([(x, y - h / 2), (x + w / 2, y - h / 4), (x + w / 2, y + h / 4), (x, y + h / 2), (x - w / 2, y + h / 4), (x - w / 2, y - h / 4)])
            k.slab(t, BRONZE, 0.010, 0.004)
            k.district(t, (x - w / 2, y - h / 2, x + w / 2, y + h / 2), 7, 1.0, (0.004, 0.030), (IVORY, BONE, SAND, SAND, BRONZE), (x, y), 0.05, ground="#2a2019", seed=sd, light=(AMBER, GOLD, "#ff9a40"), glow=0.7)
        k.garden(0.385, 0.330, 0.030, BRASS)
        k.garden(0.265, -0.10, 0.026, BRASS)
        for x, y in ((0.225, 0.330), (0.262, 0.330)):
            k.pad(x, y, 0.017, "#4a3e32", "#d9cdb4", AMBER)
        k.stamp("sloop_augmented", 0.262, 0.330, 36 * m, 0.3)
        for i in range(12):
            k.stamp("fighter_augmented", 0.185 + 0.019 * (i % 4), 0.735 + 0.023 * (i // 4), f, h=0.003)
        k.beads([(0.462, 0.30), (0.42, 0.66), (0.31, -0.46)], AMBER, 1.1)
    k.both(lobe)
    # two bridges over the slit; the after one carries the command dome
    for y, w, h in ((-0.30, 0.150, 0.075), (0.36, 0.185, 0.12)):
        shell(k, [(0, y - h), (w * 0.55, y - h * 0.7), (w, y - h * 0.35), (w, y + h * 0.35), (w * 0.55, y + h * 0.7), (0, y + h)], 0.055, 0.016, 0.050, IVORY, int(abs(y) * 100), 0.017, 1.4, half=True, lamps=160)
        shell(k, [(0, y - h * 0.6), (w * 0.35, y - h * 0.4), (w * 0.5, y), (w * 0.35, y + h * 0.4), (0, y + h * 0.6)], 0.030, 0.014, None, BONE, int(abs(y) * 100) + 1, 0.017, 1.2, half=True, lamps=90)
    lens(k, 0, 0.36, 0.024, 0.034)
    k.barbette(0, -0.30, 0.026, BRASS)
    k.barbette(0, 0.455, 0.020, BRASS)
    for x, y, r in ((0.375, -0.02, 0.024), (0.245, -0.60, 0.022), (0.400, 0.50, 0.022), (0.150, -0.80, 0.018), (0.300, 0.80, 0.022)):
        for s in (1, -1):
            k.barbette(s * x, y, r, BRASS)


def titan(k):
    P, m = k.P, 2 / 5200
    # three tails with engines
    k.engine(0, 0.985, 0.130, 0.040, z=0.03, **FIRE)
    k.both(lambda: [k.engine(x, y, w, 0.036, z=0.02, **FIRE) for x, y, w in ((0.100, 0.975, 0.060), (0.255, 0.925, 0.080), (0.325, 0.905, 0.050))])

    def tail():
        t = [(0.195, 0.40), (0.330, 0.44), (0.390, 0.60), (0.375, 0.78), (0.330, 0.885), (0.215, 0.905), (0.190, 0.75)]
        frame(k, smooth(t), 0.035, 0, 0.005, 700, (0.18, 0.4, 0.4, 0.9), (1.1, 4), 0)
        for i, (a, b, x0, x1) in enumerate(((0.43, 0.565, 0.205, 0.350), (0.575, 0.700, 0.200, 0.378), (0.71, 0.800, 0.200, 0.362), (0.81, 0.885, 0.212, 0.330))):
            shell(k, [(x0, a + 0.01), ((x0 + x1) / 2, a), (x1, a + 0.02), (x1 + 0.002, (a + b) / 2), (x1 - 0.012, b), ((x0 + x1) / 2, b + 0.008), (x0, b - 0.004)], 0.045, 0.018, 0.015, (IVORY, BONE, IVORY, SAND)[i], 400 + i, 0.013, 1.2, lamps=130, inset=2.2)
        k.district(smooth([(0.235, 0.60), (0.29, 0.59), (0.342, 0.62), (0.345, 0.67), (0.29, 0.685), (0.235, 0.67)]), (0.23, 0.59, 0.35, 0.69), 6, 1, (0.003, 0.018), (BONE, SAND, COPPER), seed=9, light=(AMBER, GOLD), glow=0.7)
    k.both(tail)
    # open ribs around the flanks, with ships at rest between them
    ys = [-0.52, -0.385, -0.245, -0.10, 0.045, 0.19, 0.325]
    E = (0.390, 0.450, 0.490, 0.510, 0.505, 0.475, 0.430)

    def cage():
        kinds = (("destroyer", 320), ("frigate", 180), ("freighter", 140), ("frigate", 180))
        for i in range(len(ys) - 1):
            x = 0.300 - 0.02 * abs(i - 3)
            while True:
                name, L = kinds[int(k.rng.integers(4))]
                L *= m
                w = L * 0.36 + 0.006
                if x + w > min(E[i], E[i + 1]) - 0.012:
                    break
                k.stamp(name + "_augmented", x + w / 2, (ys[i] + ys[i + 1]) / 2 + 0.030, min(L, 0.125), 0 if k.rng.random() < 0.6 else math.pi, z=0.006, h=0.006)
                x += w
        for y, e in zip(ys, E):
            bone(k, [(0.20, y - 0.030), (e * 0.75, y - 0.030), (e * 0.95, y + 0.005), (e, y + 0.060)], 0.017, IVORY, 0.020, z=0.012)
            k.sparks([(0.24 + (e - 0.25) * t, y - 0.022 + 0.045 * t ** 4) for t in np.linspace(0, 0.95, 26)], (AMBER, GOLD), 0.9)
            k.plate(circ(e, y + 0.060, 0.011), BRASS, 0.015, 0.004)
            k.beads([(e, y + 0.060)], AMBER, 1.0)
    k.both(cage)
    # bow crescent
    def bow():
        c = [(0.0, -0.985), (0.16, -0.955), (0.32, -0.86), (0.445, -0.70), (0.500, -0.52), (0.420, -0.60), (0.30, -0.70), (0.16, -0.75), (0.0, -0.76)]
        frame(k, smooth(c), 0.040, 0, 0.005, 900, (0, -0.98, 0.5, -0.5), (1.1, 4), 0)
        A = curve([(0.0, -0.980), (0.16, -0.950), (0.32, -0.855), (0.440, -0.70), (0.492, -0.54)], 8)
        B = curve([(0.0, -0.765), (0.16, -0.755), (0.30, -0.705), (0.42, -0.61), (0.488, -0.53)], 8)
        for i in range(7):
            a0, a1, b0, b1 = A[i], A[i + 1], B[i], B[i + 1]
            g = lambda p, q, t: (p[0] + (q[0] - p[0]) * t, p[1] + (q[1] - p[1]) * t)
            h0, h1 = 0.04, 0.96
            pts = [g(a0, a1, h0), g(a0, a1, 0.5), g(a0, a1, h1), g(g(a1, b1, 0.5), g(a0, b0, 0.5), 0.04), g(b0, b1, h1), g(b0, b1, 0.5), g(b0, b1, h0), g(g(a0, b0, 0.5), g(a1, b1, 0.5), 0.04)]
            shell(k, pts, 0.045, 0.018, 0.02, mix(IVORY, HUSK, i / 6), 500 + i, 0.013, 1.2, lamps=120, inset=2.2)
    k.both(bow)
    k.both(lambda: (k.garden(0.105, -0.865, 0.024, BRASS), k.garden(0.285, -0.775, 0.020, BRASS),
                    k.district(smooth([(0.165, -0.905), (0.225, -0.875), (0.215, -0.79), (0.150, -0.80)]), (0.15, -0.91, 0.23, -0.785), 6, 1, (0.003, 0.018), (BONE, SAND, IVORY), seed=11, light=(AMBER, GOLD), glow=0.7)))
    # neck and the great body
    neck = [(0, -0.80), (0.075, -0.78), (0.090, -0.66), (0.14, -0.55), (0, -0.50)]
    frame(k, symsmooth(neck), 0.05, 0, 0.006, 500, (-0.14, -0.8, 0.14, -0.5), (1.1, 4), 40)
    body = [(0, -0.64), (0.12, -0.60), (0.220, -0.46), (0.285, -0.22), (0.305, 0.04), (0.280, 0.30), (0.205, 0.52), (0.150, 0.72), (0.145, 0.90), (0.09, 0.945), (0, 0.95)]
    frame(k, symsmooth(body), 0.055, 0.01, 0.006, 3000, (-0.3, -0.64, 0.3, 0.95), (1.1, 5), 0)
    W = lambda y: np.interp(y, [-0.64, -0.60, -0.46, -0.22, 0.04, 0.30, 0.52, 0.72, 0.90], [0.05, 0.112, 0.210, 0.274, 0.294, 0.268, 0.196, 0.142, 0.136])
    cuts = np.linspace(-0.60, 0.50, 10)

    def rim():
        for i, (a, b) in enumerate(zip(cuts[:-1], cuts[1:])):
            q = (a + b) / 2
            shell(k, [(W(a) - 0.075, a + 0.010), (W(a) - 0.003, a + 0.004), (W(q) - 0.001, q), (W(b) - 0.004, b - 0.004), (W(b) - 0.04, b + 0.006), (W(b) - 0.075, b + 0.004), (W(q) - 0.078, q)], 0.055, 0.020, 0.04, mix(HUSK, SAND, 0.25 * (i % 2)), 600 + i, 0.013, 1.3, lamps=130, inset=2.4)
    k.both(rim)
    for i, (a, b) in enumerate(((0.485, 0.62), (0.63, 0.77), (0.78, 0.92))):
        w = W((a + b) / 2)
        shell(k, [(0, a), (w * 0.6, a + 0.004), (W(a) - 0.01, a - 0.004), (w, (a + b) / 2), (W(b) - 0.006, b - 0.01), (w * 0.6, b + 0.006), (0, b + 0.012)], 0.060, 0.028, 0.04, (BONE, IVORY, BONE)[i], 700 + i, 0.013, 1.3, half=True, lamps=170, inset=2.4)
        k.both(lambda: k.ribs(rrect(w * 0.62, (a + b) / 2, 0.045, 0.075, 0.01), (w * 0.62 - 0.03, a + 0.03, w * 0.62 + 0.03, b - 0.03), 20, BRONZE, 0.005))
    # the inner land: city, water and gardens under open sky lamps
    land = symsmooth([(0, -0.545), (0.090, -0.510), (0.152, -0.36), (0.198, -0.16), (0.212, 0.04), (0.185, 0.27), (0.115, 0.42), (0, 0.46)])
    k.slab(land, "#2a2019", 0.020, 0.004, z=0.055)
    k.district(land, (-0.215, -0.545, 0.215, 0.46), 9, 1.4, (0.004, 0.055), (IVORY, BONE, BONE, SAND, SAND, "#8d8a78", "#6f5a45"), (0, -0.03), 0.10, ground="#2a2019", seed=5, light=("#ffb040", "#ffd79a", "#ff8f30"), glow=0.75)
    for r in (0.115, 0.185):
        k.stroke(ell(0, -0.04, r, r * 1.62), "#3a2f26", 5 * P, 0.0)
        k.slab(lambda c: (ell(0, -0.04, r + 0.005, (r + 0.005) * 1.62)(c), c.new_sub_path(), ell(0, -0.04, r - 0.005, (r - 0.005) * 1.62)(c), c.set_fill_rule(cairo.FILL_RULE_EVEN_ODD)), BONE, 0.050, 0.003, z=0.060)
        k.sparks(curve([(r * math.cos(t), -0.04 + r * 1.62 * math.sin(t)) for t in np.arange(12) * math.tau / 12], int(900 * r), True), (AMBER, GOLD), 0.9)
    for x, y, r in ((0, 0.31, 0.040), (0, -0.40, 0.036), (0.150, 0.13, 0.024), (-0.150, 0.13, 0.024), (0.145, -0.20, 0.024), (-0.145, -0.20, 0.024)):
        k.garden(x, y, r, BRASS)
    # spire
    for s, h, col in ((1.0, 0.055, BRONZE), (0.85, 0.045, IVORY), (0.62, 0.035, BONE), (0.42, 0.030, IVORY)):
        shell(k, [(0, -0.04 - 0.085 * s), (0.050 * s, -0.04 - 0.05 * s), (0.062 * s, -0.04), (0.050 * s, -0.04 + 0.05 * s), (0, -0.04 + 0.085 * s)], h, 0.012, None, col, int(800 + s * 100), 0.013, 1.1, half=True, lamps=int(110 * s), inset=2)
    lens(k, 0, -0.04, 0.016, 0.022)
    k.runway(0, -0.655, 0.050, 0.15, col="#3b342c", light=AMBER, dash="#d9cdb4", lamps=6)
    spots = [(0, 0.555, 0.022), (0, 0.845, 0.020)]
    spots += [(s * x, y, r) for x, y, r in ((0.255, 0.04, 0.017), (0.215, -0.31, 0.016), (0.175, 0.42, 0.016), (0.030, -0.90, 0.016), (0.385, -0.71, 0.015), (0.290, 0.745, 0.015), (0.285, 0.50, 0.014)) for s in (1, -1)]
    for x, y, r in spots:
        k.barbette(x, y, r, BRASS)


SHIPS = {
    "drone": (drone, dict(wear=0.5, grime=0.35)),
    "fighter": (fighter, dict(wear=0.4, grime=0.3)),
    "sloop": (sloop, dict(wear=0.3, grime=0.25)),
    "freighter": (freighter, dict(wear=0.35, grime=0.35)),
    "frigate": (frigate, dict(wear=0.3, grime=0.3)),
    "destroyer": (destroyer, dict(wear=0.3, grime=0.3)),
    "cruiser": (cruiser, dict(wear=0.3, grime=0.3)),
    "battleship": (battleship, dict(wear=0.3, grime=0.3)),
    "capital": (capital, dict(wear=0.2, grime=0.25)),
    "titan": (titan, dict(wear=0.2, grime=0.25)),
}
