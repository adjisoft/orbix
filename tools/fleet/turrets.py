"""Turrets, 128 px, barrel up, pivot at the exact centre. Neutral grey for all factions. python3 turrets.py"""
from forge import *

LIGHT, GREY, STEEL, DARK, BLACK = "#8e9498", "#6a7075", "#4f555a", "#33383d", "#0a0b0d"


def mount(k, r=0.50):
    """Turning ring under every gun."""
    k.slab(circ(0, 0, r), DARK, 0.05, 0.04, z=0, gloss=0.4)
    k.slab(circ(0, 0, r * 0.90), STEEL, 0.05, 0.05, gloss=0.5)
    k.groove(group(*[circ(r * 0.95 * math.cos(a), r * 0.95 * math.sin(a), 0.016) for a in np.arange(16) * math.tau / 16]), depth=0.02, dark=0.7, stroke=False)


def bolts(k, pts, r=0.020):
    k.city([("dome", s * x, y, 2 * r, 2 * r, r * 0.8, LIGHT) for x, y in pts for s in (-1, 1)], gloss=0.7)


def tube(k, x, y0, y1, w, col=GREY, z=0.12, gloss=0.65):
    k.plate(rrect(x, (y0 + y1) / 2, w, abs(y1 - y0)), col, w * 0.45, prof=cyl(x, w * 0.52), z=z, gloss=gloss)


def house(k, pts, h, ch, col=LIGHT, z=0.10, cell=0.22, seed=1):
    p = sym(pts)
    k.slab(p, col, h, ch, z=z, gloss=0.4)
    k.plating(p, (0, min(q[1] for q in pts), max(q[0] for q in pts), max(q[1] for q in pts)), cell, 1.4, seed, mirror=True, line=0.8, split=True)
    return p


def beam(k):
    mount(k)
    tube(k, 0, -0.80, 0.0, 0.22, STEEL)
    for y in np.arange(-0.66, -0.25, 0.085):
        tube(k, 0, y - 0.022, y + 0.022, 0.30, GREY, 0.11)
    tube(k, 0, -0.95, -0.76, 0.27, LIGHT, 0.12)
    k.plate(ell(0, -0.915, 0.095, 0.030), "#0c1418", -0.02, 0.005, wear=0, gloss=1)
    k.glow(lambda c: (ell(0, -0.915, 0.060, 0.016)(c), c.set_source_rgba(0.88, 0.96, 1.0, 0.9), c.fill()), 0.9)
    k.both(lambda: k.pipe([(0.20, 0.10), (0.20, -0.42), (0.13, -0.50)], 0.045, "#6e5a48", z=0.10))
    house(k, [(0, -0.30), (0.17, -0.30), (0.33, -0.12), (0.33, 0.24), (0.22, 0.42), (0, 0.42)], 0.16, 0.08)
    k.ribs(rrect(0, 0.22, 0.30, 0.22), (-0.15, 0.11, 0.15, 0.33), 7, STEEL, 0.02)
    k.slab(circ(0, -0.08, 0.10), GREY, 0.03, 0.02, gloss=0.6)
    bolts(k, [(0.25, -0.06), (0.25, 0.20)])


def cannon(k):
    mount(k, 0.54)

    def gun():
        tube(k, 0.155, -0.88, 0.0, 0.115, STEEL)
        tube(k, 0.155, -0.52, 0.0, 0.165, GREY, 0.11)
        k.groove(lines([[(0.05, y), (0.26, y)] for y in (-0.47, -0.36)]), 0.018, 0.02, 0.6)
        tube(k, 0.155, -0.95, -0.80, 0.165, GREY, 0.11)
        k.groove(lines([[(0.07, y), (0.24, y)] for y in (-0.905, -0.855)]), 0.020, 0.03, 0.8)
        k.fill(ell(0.155, -0.942, 0.045, 0.010), BLACK, 0.95)
    k.both(gun)
    house(k, [(0, -0.27), (0.27, -0.27), (0.38, -0.12), (0.40, 0.18), (0.30, 0.44), (0, 0.44)], 0.18, 0.10)
    k.slab(sym([(0, -0.10), (0.12, -0.10), (0.16, 0.0), (0.14, 0.16), (0, 0.16)]), GREY, 0.04, 0.03)
    k.slab(circ(0.0, 0.04, 0.065), STEEL, 0.02, 0.015, gloss=0.6)
    k.ribs(rrect(0, 0.32, 0.36, 0.10), (-0.18, 0.27, 0.18, 0.37), 9, STEEL, 0.02, along="x")
    bolts(k, [(0.31, -0.08), (0.33, 0.10), (0.25, 0.22), (0.20, -0.19)])


def railgun(k):
    mount(k, 0.48)
    k.plate(rrect(0, -0.42, 0.10, 0.98), "#1a1d20", 0.03, 0.01, z=0.06, gloss=0.3)
    k.both(lambda: (k.slab(poly([(0.035, -0.95), (0.085, -0.95), (0.120, -0.86), (0.120, 0.05), (0.035, 0.05)]), LIGHT, 0.10, 0.03, z=0.10, gloss=0.6),
                    k.groove(lines([[(0.035, y), (0.13, y)] for y in np.arange(-0.88, 0, 0.11)]), 0.012, 0.012, 0.5)))
    for y in np.arange(-0.76, -0.2, 0.165):
        k.slab(rrect(0, y, 0.33, 0.060), STEEL, 0.17, 0.015, z=0.06, gloss=0.6)
        bolts(k, [(0.135, y)], 0.016)
    k.glow(lambda c: (rrect(0, -0.46, 0.022, 0.90)(c), c.set_source_rgba(0.80, 0.90, 1.0, 0.5), c.fill()), 0.6, group(*[rrect(0, y, 0.022, 0.09) for y in np.arange(-0.8425, -0.2, 0.165)]))
    house(k, [(0, -0.20), (0.18, -0.20), (0.27, -0.08), (0.27, 0.48), (0, 0.48)], 0.17, 0.07)
    k.both(lambda: [(k.plate(rrect(0.335, y, 0.11, 0.17, 0.02), GREY, 0.10, prof=cyl(0.335, 0.06), z=0.08, gloss=0.6), k.plate(rrect(0.335, y, 0.12, 0.025), "#7a5c40", 0.01, 0.005, gloss=0.7)) for y in (-0.03, 0.16, 0.35)])
    k.ribs(rrect(0, 0.33, 0.28, 0.20), (-0.14, 0.23, 0.14, 0.43), 7, STEEL, 0.02)
    k.slab(circ(0, 0.02, 0.09), GREY, 0.03, 0.02, gloss=0.6)


def missile(k):
    mount(k, 0.52)
    k.both(lambda: k.slab(poly([(0.30, -0.20), (0.44, -0.12), (0.44, 0.24), (0.30, 0.32)]), STEEL, 0.14, 0.04, z=0.08))
    p = house(k, [(0, -0.72), (0.33, -0.72), (0.36, -0.68), (0.36, 0.44), (0.30, 0.52), (0, 0.52)], 0.22, 0.05)
    k.fill(rrect(0, -0.695, 0.72, 0.05), STEEL, 1, p)
    # two columns of tubes, open caps, warheads inside
    for x in (-0.18, 0.18):
        for i, y in enumerate((-0.53, -0.24, 0.05)):
            k.slab(rrect(x, y, 0.29, 0.25), GREY, 0.015, 0.012, gloss=0.5)
            k.plate(circ(x, y, 0.108), BLACK, -0.06, 0.01, wear=0, gloss=0.2)
            k.plate(circ(x, y, 0.078), "#a3a29a", 0.07, prof=dome(x, y, 0.08), gloss=0.5)
            k.stroke(circ(x, y, 0.050), "#7a3b2e", 0.016, 0.9)
            k.plate(circ(x, y, 0.018), DARK, 0.02, 0.01)
    k.ribs(rrect(0, 0.34, 0.50, 0.17), (-0.25, 0.255, 0.25, 0.425), 12, STEEL, 0.02, along="x")
    k.seams([[(0, -0.7), (0, 0.22)]], 1.2, clip=p)


def plasma(k):
    mount(k, 0.52)
    tube(k, 0, -0.86, 0.0, 0.25, STEEL)
    k.plate(poly([(-0.13, -0.66), (0.13, -0.66), (0.20, -0.95), (-0.20, -0.95)]), GREY, 0.11, prof=cyl(0, 0.21), z=0.11, gloss=0.6)
    k.groove(lines([[(-0.2, y), (0.2, y)] for y in (-0.88, -0.80, -0.72)]), 0.018, 0.02, 0.5)
    k.plate(ell(0, -0.925, 0.155, 0.026), BLACK, -0.02, 0.004, wear=0)
    k.glow(lambda c: (ell(0, -0.924, 0.120, 0.015)(c), c.set_source_rgba(1.0, 0.86, 0.66, 0.9), c.fill()), 0.8)
    for i, y in enumerate((-0.58, -0.46, -0.34)):
        tube(k, 0, y - 0.035, y + 0.035, 0.34 + 0.06 * i, LIGHT, 0.10)
    k.both(lambda: (k.pipe([(0.33, 0.20), (0.36, -0.14), (0.27, -0.36)], 0.075, "#6e5a48", z=0.08, h=0.07), k.plate(rrect(0.34, 0.12, 0.13, 0.30, 0.06), GREY, 0.10, prof=cyl(0.34, 0.07), z=0.09, gloss=0.6)))
    k.plate(circ(0, 0.06, 0.30), LIGHT, 0.24, prof=dome(0, 0.06, 0.31), z=0.09, gloss=0.55)
    k.plating(circ(0, 0.06, 0.30), (-0.3, -0.24, 0.3, 0.36), 0.2, 1.0, 3, line=0.7, tone=0.08, split=True)
    k.groove(circ(0, 0.06, 0.20), 0.020, 0.014, 0.6)
    for a in np.arange(6) * math.tau / 6:
        with k.at(0, 0.06, a):
            k.slab(rrect(0, -0.245, 0.045, 0.07), DARK, -0.012, 0.004)
            k.glow(lambda c: (rrect(0, -0.245, 0.016, 0.042)(c), c.set_source_rgba(1.0, 0.80, 0.55, 0.75), c.fill()), 0.7)
    k.slab(circ(0, 0.06, 0.09), GREY, 0.03, 0.02, gloss=0.7)
    k.ribs(rrect(0, 0.44, 0.30, 0.11), (-0.15, 0.385, 0.15, 0.495), 8, STEEL, 0.05, along="x")


if __name__ == "__main__":
    for i, fn in enumerate((beam, cannon, railgun, missile, plasma)):
        k = Forge(128, 8, (1.0, 0.0, 0.0), 900 + i)
        fn(k)
        write_png(f"{OUT}/turret_{fn.__name__}.png", k.render(wear=0.6, grime=0.3))
    print("5 turrets")
