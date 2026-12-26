"""Shipyard, relay and the derelict. python3 objects.py [yard gate derelict]; -q draws a quick draft."""
import sys

from human import (BOXES, DARK, DEEP, GREY, LIGHT, MID, ORANGE, PLATE, STEEL, WINS, YELLOW, _ember, containers, house, town_box, windows)
from portkit import *


def yard(k):
    """Open building dock, about 1.4 km long, around a cruiser that is half plated."""
    rnd = random.Random(7)
    b = Batch(rnd)
    W, H = 0.560, 0.930
    # floor of the dock: a light lattice, so that space shows below the hull
    for i in range(9):
        y = -0.86 + i * 0.215
        b.truss(-W, y, W, y, 0.030, MID, 0.012, 0.028, 0.09)
    for x in (-0.36, 0.36):
        b.truss(x, -H, x, H, 0.022, MID, 0.012, 0.022, 0.09)
    b.flush(k, 0.0)
    # hull: outline shared by plates and ribs
    half = lambda y: 0.004 + 0.228 * min(1.0, (max(y + 0.80, 0.0) / 0.62) ** 0.62) * (1.0 if y < 0.42 else 1.0 - (y - 0.42) * 0.30)
    ys = np.linspace(-0.80, 0.640, 60)
    out = poly([(half(y), y) for y in ys] + [(-half(y), y) for y in ys[::-1]])
    # inside: decks, bulkheads, tanks, all still open
    k.plate(out, DEEP, 0.020, 0.004, z=0.02, wear=0.5)
    skin(k, out, (-0.24, -0.8, 0.24, 0.66), 0.045, 3, 0.35, dark=0.5)
    for i in range(50):  # frames
        y = -0.765 + i * 0.0282
        w = half(y)
        if w > 0.02:
            b.rect(0, y, 2 * w, 0.0052, 0.058, "#8a8f8f")
            for s in (-1, 1):
                b.rect(s * w, y, 0.012, 0.0085, 0.070, STEEL)
    for x in (-0.150, -0.075, 0.075, 0.150):
        for i in range(50):
            y = -0.765 + i * 0.0282
            if abs(x) < half(y) - 0.01:
                b.rect(x, y + 0.014, 0.0045, 0.0282, 0.052, "#7d8383")
    b.rect(0, -0.05, 0.030, 1.30, 0.064, STEEL)
    for i in range(46):
        b.rect(0, -0.68 + i * 0.0282, 0.040, 0.006, 0.070, GREY)
    b.flush(k)
    for _ in range(300):  # machinery between the frames
        y = rnd.uniform(-0.55, 0.60)
        x = rnd.uniform(-0.92, 0.92) * half(y)
        t = rnd.random()
        col = rnd.choice((GREY, MID, "#b98a62", "#9a7b4a", "#5f7f86", LIGHT))
        if t < 0.6:
            b.rect(x, y, rnd.uniform(0.010, 0.030), rnd.uniform(0.010, 0.022), rnd.uniform(0.030, 0.056), col)
        elif t < 0.8:
            b.ball(x, y, rnd.uniform(0.007, 0.014), col, 0.026)
        else:
            b.tube(x, y, x + rnd.uniform(-0.05, 0.05), y, 0.006, col, 0.04)
    for _ in range(170):
        y = rnd.uniform(-0.60, 0.62)
        b.lamp(rnd.uniform(-0.94, 0.94) * half(y), y, 0.0036, rnd.choice((WARM, WARM, "#ffc56e", COOL)), rnd.uniform(0.5, 1))
    b.flush(k)
    # finished plating: the bow, one flank and scattered strakes
    done = [poly([(half(y), y) for y in np.linspace(-0.80, -0.330, 24)] + [(-half(y), y) for y in np.linspace(-0.265, -0.80, 24)])]
    done.append(poly([(-half(y), y) for y in np.linspace(-0.27, 0.330, 24)] + [(-0.088, 0.330), (-0.088, 0.180), (-0.118, 0.180), (-0.118, -0.020), (-0.060, -0.020), (-0.060, -0.27)]))
    done.append(poly([(0.150, -0.335), (0.150, -0.12), (half(-0.12), -0.12), (half(-0.335), -0.335)]))
    for y0, y1, x0 in ((-0.080, 0.040, 0.172), (0.180, 0.270, 0.165), (0.060, 0.110, 0.190)):
        done.append(poly([(x0, y0), (x0, y1), (half(y1), y1), (half(y0), y0)]))
    done.append(poly([(-half(y), y) for y in np.linspace(0.430, 0.560, 8)] + [(-0.130, 0.560), (-0.130, 0.430)]))
    prof = lambda X, Y: np.sqrt(np.clip(1 - (np.abs(X) / 0.262) ** 2.4, 0.05, 1))
    for i, p in enumerate(done):
        k.plate(p, PLATE if i % 2 == 0 else LIGHT, 0.045, prof=prof, z=0.055, gloss=0.45, wear=0.5)
        skin(k, p, (-0.24, -0.81, 0.24, 0.66), 0.044, 10 + i, 0.17, dark=0.42)
        k.stroke(p, "#b98a62", 0.0040, 0.55, clip=p)  # primer at the edges
    zone = group(*done)
    k.fill(rrect(0, -0.520, 0.5, 0.020), TEAL, 0.9, clip=zone)
    for _ in range(26):  # plates still in red primer
        x, y = rnd.uniform(-0.2, 0.2), rnd.uniform(-0.6, 0.3)
        k.fill(rrect(x, y, rnd.uniform(0.02, 0.05), rnd.uniform(0.018, 0.04)), "#9a5a42", 0.55, clip=zone)
    greeble(b, [(rnd.uniform(-0.8, 0.5) * half(y), y, 0) for y in (rnd.uniform(-0.62, -0.30) for _ in range(46))], 0.012, [GREY, MID, LIGHT], (0.004, 0.010))
    b.rect(0, -0.420, 0.062, 0.092, 0.024, LIGHT)
    b.rect(0, -0.430, 0.042, 0.050, 0.038, PLATE)
    for j in range(6):
        b.lamp((j - 2.5) * 0.0066, -0.4535, 0.0046, WARM, 0.9, 0.0030)
    for y, s in ((-0.60, 0), (-0.30, -1), (0.10, -1)):
        b.disc(s * 0.155, y, 0.022, 0.014, GREY, 24)
        b.disc(s * 0.155, y, 0.015, 0.020, MID, 24)
    b.flush(k)
    # engine block: two bells fitted, two mounts empty
    k.plate(poly([(-0.190, 0.620), (0.190, 0.620), (0.170, 0.700), (-0.170, 0.700)], 0.004), MID, 0.050, 0.008, z=0.03)
    skin(k, rrect(0, 0.660, 0.38, 0.08), (-0.19, 0.62, 0.19, 0.70), 0.030, 40, 0.25, dark=0.45)
    for i, x in enumerate((-0.127, -0.043, 0.043, 0.127)):
        if i in (0, 1):
            for q in range(10):
                w = 0.040 + q * 0.0038
                b.rect(x, 0.704 + q * 0.0075, w, 0.0080, 0.060 + 0.012 * math.sin(q), tone("#6b6f73", -0.02 * q), vary=0)
            b.rect(x, 0.7765, 0.074, 0.006, 0.066, "#b9a68c", vary=0)
        else:
            b.disc(x, 0.700, 0.030, 0.062, STEEL)
            b.disc(x, 0.700, 0.019, 0.050, DEEP)
            for q in range(6):
                b.lamp(*[p + t for p, t in zip((x, 0.700), pol(0.025, q * T / 6))], 0.0034, AMBER)
    # a bell hanging in the crane, waiting
    b.disc(0.085, 0.800, 0.040, 0.080, "#8a8f92", 30)
    b.disc(0.085, 0.800, 0.033, 0.066, "#4a4038", 30)
    b.disc(0.085, 0.800, 0.014, 0.078, "#1d1a18", 20)
    b.flush(k, 0.03)
    # side towers of the dock: workshops, stores, homes for the crews
    for s in (-1, 1):
        for q in (-0.030, 0.030):
            b.truss(s * W + q, -H, s * W + q, H, 0.026, LIGHT, 0.070, 0.026, 0.11)
        b.flush(k, 0.0)
        for i in range(8):
            y = -0.80 + i * 0.228
            p = rrect(s * W, y, 0.112, 0.168, 0.004)
            k.plate(p, (LIGHT, GREY, "#b3aa9b")[(i + (s > 0)) % 3], 0.030, 0.004, z=0.075, gloss=0.4)
            skin(k, p, (s * W - 0.06, y - 0.09, s * W + 0.06, y + 0.09), 0.028, 60 + i + 10 * s, 0.18, dark=0.4)
            kind = (i * 2 + (s > 0)) % 4
            if kind == 0:
                town_box(b, s * W, y, 0.100, 0.156, 0.021, lit=0.55)
            elif kind == 1:
                for q in range(4):
                    b.tube(s * W - 0.045, y - 0.057 + q * 0.038, s * W + 0.045, y - 0.057 + q * 0.038, 0.034, LIGHT, 0.004)
                    b.rect(s * W, y - 0.057 + q * 0.038, 0.006, 0.035, 0.028, ORANGE)
            elif kind == 2:
                containers(b, s * W, y, 7, 9, 0.0140, 0.0168, 0, 0.9, h=0.007)
            else:
                pad(b, s * W, y, 0.046, MID, PLATE, TEAL, 0.008, 14)
                vessel(b, s * W, y, rnd.random() * T, 0.064, (GREY, PLATE), "dart", base=0.010)
            for q in (-1, 1):
                b.lamp(s * W + q * 0.052, y + 0.080, 0.0045, AMBER)
            b.flush(k)
        # outer side: arrays, radiators, tugs at their moorings
        for i in range(7):
            y = -0.686 + i * 0.228
            if i % 3 == 0:
                radiator(b, s * 0.735, y, 0.200, 0.150, 18, T / 4, "#d3d7d8", 0.010)
            elif i % 3 == 1:
                solar(b, s * 0.745, y, 0.220, 0.160, 26, 18)
            else:
                b.rect(s * 0.680, y, 0.110, 0.010, 0.014, YELLOW)
                vessel(b, s * 0.735, y, 0 if s > 0 else T / 2, 0.130, (GREY, PLATE), "freighter")
            b.line(s * 0.60, y, s * 0.86 if i % 3 != 2 else s * 0.70, y, 0.007, 0.016, STEEL)
        b.flush(k, 0.02)
    for s in (-1, 1):
        for y in (-H, H):
            b.rect(s * W, y, 0.120, 0.060, 0.110, GREY)
            b.rect(s * W, y, 0.090, 0.040, 0.125, YELLOW)
            b.lamp(s * W + s * 0.050, y, 0.0085, RED if s < 0 else GREEN)
    b.flush(k, 0.0)
    # gantries that run over the hull
    for i, y in enumerate((-0.170, 0.120, 0.395, 0.800)):
        for q in (-0.018, 0.018):
            b.truss(-W, y + q, W, y + q, 0.018, YELLOW, 0.030, 0.022, 0.15)
        x = (0.110, -0.150, 0.060, 0.085)[i]
        b.rect(x, y, 0.062, 0.066, 0.050, ORANGE)
        b.rect(x, y, 0.040, 0.044, 0.062, PLATE)
        b.rect(x + 0.014, y - 0.012, 0.012, 0.012, 0.070, DEEP)
        for s in (-1, 1):
            b.rect(s * W, y, 0.050, 0.070, 0.045, YELLOW)
            b.lamp(x + s * 0.028, y + 0.030, 0.0050, COOL)
        b.flush(k, 0.165)
    # weld lights
    for x, y, r in ((0.150, -0.10, 0.018), (0.060, 0.12, 0.013), (-0.090, 0.345, 0.018), (0.198, 0.300, 0.014), (-0.02, 0.50, 0.013), (0.140, 0.600, 0.016), (-0.120, 0.020, 0.010)):
        def spark(c):
            g = cairo.RadialGradient(x, y, 0, x, y, r)
            g.add_color_stop_rgba(0, 1, 1, 1, 1)
            g.add_color_stop_rgba(0.18, 0.75, 0.90, 1, 0.95)
            g.add_color_stop_rgba(0.45, 0.35, 0.65, 1, 0.35)
            g.add_color_stop_rgba(1, 0.2, 0.5, 1, 0)
            c.set_source(g)
            c.arc(x, y, r, 0, T)
            c.fill()
            for _ in range(9):
                a, q = rnd.random() * T, rnd.uniform(0.8, 2.4) * r
                c.set_source_rgba(1, 0.78, 0.40, 0.8)
                c.set_line_width(0.0014)
                c.move_to(x + r * 0.3 * math.cos(a), y + r * 0.3 * math.sin(a))
                c.line_to(x + q * math.cos(a), y + q * math.sin(a))
                c.stroke()
        k.glow(spark, 1.3)
    # flood lights along the inner edge
    for s in (-1, 1):
        for i in range(24):
            b.lamp(s * (W - 0.066), -0.86 + i * 0.075, 0.0050, COOL, 0.95)
    b.flush(k)


def gate(k):
    """Relay: a segmented reflector on a girder ring, side dishes on booms."""
    rnd = random.Random(9)
    b = Batch(rnd)
    for i in range(4):  # booms: two with dishes, two with arrays
        with b.at(rot=i * T / 4 + T / 8):
            b.truss(0.40, 0, 0.930, 0, 0.075, GREY, 0.030, 0.055, 0.11)
            if i % 2 == 0:
                for j in range(4):
                    for s in (-1, 1):
                        solar(b, 0.625 + j * 0.090, s * 0.150, 0.078, 0.205, 8, 20, h=0.006)
                b.rect(0.76, 0, 0.36, 0.022, 0.034, LIGHT)
            b.rect(0.945, 0, 0.050, 0.095, 0.040, MID)
    b.flush(k, 0.0)
    for i in (1, 3):
        a = i * T / 4 + T / 8
        x, y = pol(0.790, a)
        b.disc(x, y, 0.060, 0.050, MID)
        b.flush(k, 0.0)
        dish(b, x, y, 0.165, "#dfe3e4", a + 0.4, 0.05)
        for s in (-1, 1):
            dish(b, *pol(0.590, a + s * 0.155), 0.060, "#cfd4d6", a, 0.03)
        b.flush(k, 0.02)
    # ring girder
    for r0, r1, col, z in ((0.515, 0.550, GREY, 0.0), (0.440, 0.462, MID, 0.0)):
        for i in range(72):
            a, c = i * T / 72, (i + 1) * T / 72
            b.line(*pol(r0, a), *pol(r1, c), 0.006, 0.020, MID)
            b.line(*pol(r1, a), *pol(r0, c), 0.006, 0.020, MID)
        b.flush(k, z)
        for r in (r0, r1):
            k.plate(circ(0, 0, r), col, 0.020, 0.004, z=0.016, stroke=0.011, gloss=0.5)
    for i in range(24):
        with b.at(rot=i * T / 24):
            b.rect(0.500, 0, 0.120, 0.014, 0.030, GREY)
            if i % 3 == 0:
                b.rect(0.535, 0, 0.062, 0.060, 0.050, PLATE)
                b.rect(0.535, 0, 0.040, 0.036, 0.062, LIGHT)
                b.lamp(0.558, 0.018, 0.0090, TEAL)
                b.lamp(0.558, -0.018, 0.0090, TEAL)
            elif i % 3 == 1:
                b.rect(0.534, 0, 0.030, 0.046, 0.044, rnd.choice((ORANGE, MID, STEEL)))
    b.flush(k, 0.01)
    # reflector: hexagonal mirrors on a bowl
    k.plate(circ(0, 0, 0.430), DEEP, 0.010, 0.004, z=0.030)
    s = 0.0625
    for q in range(-5, 6):
        for r in range(-5, 6):
            if abs(q + r) > 5:
                continue
            x, y = s * 1.5 * q * 0.92, s * math.sqrt(3) * (r + q / 2) * 0.92
            d = math.hypot(x, y)
            if d > 0.400 or d < 0.045:
                continue
            h = 0.055 + 0.50 * d * d
            p = ngon(x, y, s * 0.985, 6, 0, 0.004)
            col = tone("#d9d3c2" if (q - r) % 3 else "#cbbf9f", rnd.uniform(-0.10, 0.06))
            k.plate(p, col, 0.75 * d * 0.06, prof=lambda X, Y, x=x, y=y, d=d: 0.5 + ((X - x) * x + (Y - y) * y) / d / s, z=h, gloss=0.85, wear=0.2)
            k.groove(p, 0.0045, 0.004, 0.35, clip=p)
            k.groove(circ(x, y, 0.006), depth=0.003, dark=0.5, stroke=False)
    k.paint(lambda c: (circ(0, 0, 0.425)(c), _sweep(c), c.fill()))
    # feed on three legs over the bowl
    for i in range(3):
        a = i * T / 3 + 0.35
        b.tube(*pol(0.425, a), 0, 0, 0.014, PLATE, 0.0)
        b.disc(*pol(0.425, a), 0.020, 0.02, STEEL)
    b.flush(k, 0.215)
    k.plate(circ(0, 0, 0.070), LIGHT, 0.040, 0.012, z=0.225, gloss=0.5)
    k.stroke(circ(0, 0, 0.058), ORANGE, 0.007)
    k.plate(circ(0, 0, 0.044), DEEP, -0.006, 0.004, wear=0)
    glowline(k, circ(0, 0, 0.034), TEAL, 0.0080, 1.0)
    glowfill(k, circ(0, 0, 0.012), "#eafffb")
    for i in range(4):
        x, y = pol(0.962, i * T / 4 + T / 8)
        b.lamp(x, y, 0.016, RED if i % 2 else AMBER)
    b.flush(k)


def _sweep(c):
    g = cairo.LinearGradient(-0.35, -0.35, 0.35, 0.35)
    for t, a, v in ((0, 0.20, 1), (0.30, 0.05, 1), (0.42, 0.0, 1), (0.50, 0.24, 1), (0.60, 0.0, 1), (1, 0.25, 0)):
        g.add_color_stop_rgba(t, v, v, v, a)
    c.set_source(g)


MAG, ROSE = "#ff3fc4", "#ffb0ea"


def derelict(k):
    """Nobody knows what it was. Nested arcs that nearly share a centre, eaten away on one side."""
    rnd = random.Random(1313)
    b = Batch(rnd)
    hide = "#24222b"

    def arc(cx, cy, r, w, a0, a1, h, z, seed, col=hide, steps=70):
        """Crescent of changing width with a ragged broken end."""
        q = random.Random(seed)
        O, I = [], []
        for i in range(steps + 1):
            t = i / steps
            a = a0 + (a1 - a0) * t
            ww = w * (0.18 + 0.82 * math.sin(math.pi * (0.06 + 0.70 * t)) ** 1.3)
            j = q.uniform(-1, 1) * 0.010 * (t > 0.86) + q.uniform(-1, 1) * 0.0022
            O.append((cx + (r + ww * 0.62 + j) * math.cos(a), cy + (r + ww * 0.62 + j) * math.sin(a)))
            I.append((cx + (r - ww * 0.38 - j) * math.cos(a), cy + (r - ww * 0.38 - j) * math.sin(a)))
        end = [(O[-1][0] + (I[-1][0] - O[-1][0]) * f + q.uniform(-1, 1) * 0.022, O[-1][1] + (I[-1][1] - O[-1][1]) * f + q.uniform(-1, 1) * 0.022) for f in (0.2, 0.4, 0.6, 0.8)]
        p = poly(O + end + I[::-1])
        k.plate(p, col, h, w * 0.34, z=z, gloss=0.75, wear=0.25)
        # long grooves that follow the arc but drift off it
        m = max(int(w / 0.0115), 3)
        for g in range(1, m):
            f, drift, s0, s1 = g / m, q.uniform(-0.10, 0.10), q.uniform(0, 0.35), q.uniform(0.55, 1.0)
            seg = []
            for i in range(int(s0 * steps), int(s1 * steps)):
                e = min(max(f + drift * (i / steps - 0.5), 0.05), 0.95)
                seg.append((O[i][0] + (I[i][0] - O[i][0]) * e, O[i][1] + (I[i][1] - O[i][1]) * e))
            if len(seg) > 2:
                k.groove(lines([seg]), 0.0034, 0.0045, 0.5, clip=p)
                if q.random() < 0.34:  # a few still carry something
                    c0 = q.randrange(0, max(len(seg) - 9, 1))
                    glowline(k, lines([seg[c0:c0 + q.randint(4, 12)]]), MAG, 0.0026, 0.55, q.uniform(0.25, 0.75))
        # cross cuts at intervals that shrink toward the broken end
        t = 0.05
        while t < 0.97:
            i = int(t * steps)
            k.groove(lines([[O[i], I[min(i + 1, steps)]]]), 0.0036, 0.006, 0.55, clip=p)
            if q.random() < 0.45:
                e = q.uniform(0.2, 0.8)
                x, y = O[i][0] + (I[i][0] - O[i][0]) * e, O[i][1] + (I[i][1] - O[i][1]) * e
                b.poly([(x + d * math.cos(u), y + d * math.sin(u)) for u, d in ((q.random() * T, q.uniform(0.004, 0.013)) for _ in range(4))], 0.012, "#34313c")
            t += 0.135 * (1 - 0.80 * t)
        b.flush(k, gloss=0.7)
        return O, I, p

    # needles behind the arcs, all pointing at a place that is not the centre
    fx, fy = 0.17, -0.12
    for i, (a, r0, r1, w) in enumerate(((2.62, 0.20, 0.99, 0.040), (2.94, 0.25, 0.80, 0.026), (3.12, 0.25, 0.93, 0.032), (3.48, 0.2, 0.68, 0.022), (3.74, 0.22, 0.90, 0.036), (4.38, 0.22, 0.74, 0.024),
                                        (1.98, 0.22, 0.86, 0.030), (1.60, 0.3, 0.62, 0.020))):
        d = lambda r, u: (fx * 0.6 + r * math.cos(a) - u * math.sin(a), fy * 0.6 + r * math.sin(a) + u * math.cos(a))
        k.plate(poly([d(r0, -w), d(r0 + (r1 - r0) * 0.45, -w * 0.72), d(r1, 0), d(r0 + (r1 - r0) * 0.52, w * 0.40), d(r0, w * 0.7)]), "#1e1c25", 0.050, 0.014, z=0.0, gloss=0.8, wear=0.2)
        k.groove(lines([[d(r0, 0), d(r1 * 0.96, 0)]]), 0.0030, 0.004, 0.5)
        if i in (1, 4):
            glowline(k, lines([[d(r0 + (r1 - r0) * 0.70, 0), d(r0 + (r1 - r0) * 0.90, 0)]]), MAG, 0.0024, 0.45)
    ends = []
    for cx, cy, r, w, a0, a1, h, z, s in ((0.000, 0.000, 0.700, 0.150, 1.10, 5.62, 0.060, 0.020, 1), (0.045, -0.030, 0.520, 0.120, 2.30, 7.05, 0.055, 0.040, 2),
                                          (0.085, -0.055, 0.372, 0.105, -1.10, 3.35, 0.052, 0.060, 3), (0.125, -0.085, 0.240, 0.085, 1.70, 6.55, 0.050, 0.080, 4)):
        O, I, p = arc(cx, cy, r, w, a0, a1, h, z, s)
        ends.append((O[-1], I[-1]))
    # the thing in the middle: a smooth black eye that reflects nothing we brought
    k.plate(circ(fx, fy, 0.150), "#15131a", 0.05, 0.012, z=0.07, gloss=0.8, wear=0.1)
    k.glow(lambda c: (c.new_sub_path(), c.arc(fx, fy, 0.1215, 0.6, 3.9), c.set_source_rgba(*hexc(MAG), 0.8), c.set_line_width(0.0032), c.stroke()), 0.6)
    k.plate(circ(fx, fy, 0.114), "#08070b", 0.100, prof=dome(fx, fy, 0.117), z=0.08, gloss=0.35, wear=0)
    k.glow(lambda c: (circ(fx, fy, 0.114)(c), _eye(c, fx, fy, 0.114), c.fill()))
    for i in range(7):  # filaments still holding the arcs together
        a = rnd.random() * T
        p0, p1 = (fx + 0.14 * math.cos(a), fy + 0.14 * math.sin(a)), pol(rnd.uniform(0.45, 0.68), a + rnd.uniform(-0.5, 0.5))
        m = ((p0[0] + p1[0]) / 2 + rnd.uniform(-0.05, 0.05), (p0[1] + p1[1]) / 2 + rnd.uniform(-0.05, 0.05))
        k.plate(smooth([p0, m, p1], closed=False), "#2e2b36", 0.012, 0.003, z=0.10, stroke=0.0075, gloss=0.7)
    # pieces that drift where the outer arc ends, in the order they broke off
    for i in range(46):
        t = (i + rnd.random()) / 46
        a = 5.70 + 1.62 * t
        r = 0.720 + rnd.gauss(0, 0.045) + 0.05 * math.sin(a * 3)
        s = 0.050 * (1 - t) ** 1.2 * rnd.uniform(0.35, 1.0) + 0.007
        x, y = pol(r, a)
        n = rnd.randint(4, 6)
        pts = [(x + s * rnd.uniform(0.6, 1.1) * math.cos(j * T / n + a), y + s * rnd.uniform(0.6, 1.1) * math.sin(j * T / n + a)) for j in range(n)]
        k.plate(poly(pts), tone(hide, rnd.uniform(-0.2, 0.12)), s * 0.6, s * 0.4, z=0.02, gloss=0.7, wear=0.2)
        if s > 0.024 and i % 3 == 0:
            glowline(k, lines([[pts[0], (x, y), pts[2]]]), MAG, 0.0024, 0.45)
    for o, e in ends:  # torn ends glow from inside
        x, y = (o[0] + e[0]) / 2, (o[1] + e[1]) / 2
        for _ in range(16):
            b.lamp(x + rnd.gauss(0, 0.016), y + rnd.gauss(0, 0.016), rnd.uniform(0.003, 0.008), rnd.choice((MAG, MAG, ROSE)), rnd.uniform(0.4, 1), rnd.uniform(0.002, 0.005), rnd.random() * T)
    b.flush(k)


def _eye(c, x, y, r):
    g = cairo.RadialGradient(x + r * 0.18, y + r * 0.22, r * 0.05, x, y, r)
    g.add_color_stop_rgba(0, 1.0, 0.25, 0.75, 0.0)
    g.add_color_stop_rgba(0.70, 0.9, 0.15, 0.65, 0.015)
    g.add_color_stop_rgba(0.93, 1.0, 0.25, 0.78, 0.13)
    g.add_color_stop_rgba(1, 1.0, 0.45, 0.85, 0.42)
    c.set_source(g)


OBJECTS = {
    "yard": (yard, 1024, 201, dict(wear=0.45, grime=0.28)),
    "gate": (gate, 512, 202, dict(grime=0.14)),
    "derelict": (derelict, 512, 203, dict(wear=0.10, grime=0.35, exposure=2.0, bare="#6d6878", ambient=0.30, halo=0.4, bloom=0.9, pool=0.6)),
}

if __name__ == "__main__":
    quick = "-q" in sys.argv
    for n in [a for a in sys.argv[1:] if a != "-q"] or OBJECTS:
        fn, size, seed, opt = OBJECTS[n]
        save(n, make(fn, size, (2 if quick else 3) * 1024 // size, seed, **opt))
        print(n, flush=True)
