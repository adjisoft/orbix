"""Axiom stations: black and gunmetal prisms at exact intervals, violet light in the joints, no windows."""
from portkit import *

BLACK, COAL, IRON, GUN, STEEL = "#191b21", "#24272f", "#343943", "#484f5b", "#67707d"
VIO, PALE = "#9a6bff", "#dcc8ff"
METALS = [COAL, IRON, GUN, IRON, "#2c303a"]
S2 = math.sqrt(2)


def fins(b, x, y, w, d, n, col=GUN, h=0.008, rot=0.0, thick=0.5):
    """Exact row of fins along local x."""
    with b.at(x, y, rot):
        for i in range(n):
            b.rect((i - (n - 1) / 2) * w / n, 0, w / n * thick, d, h, col, vary=0)


def grid(b, x, y, nx, ny, step, size, h, cols=METALS, rot=0.0, skip=None):
    """Exact grid of blocks; the height follows a rule, not chance."""
    with b.at(x, y, rot):
        for i in range(nx):
            for j in range(ny):
                if skip and skip(i, j):
                    continue
                v = (i * 7 + j * 13 + i * j * 3) % 8
                b.rect((i - (nx - 1) / 2) * step, (j - (ny - 1) / 2) * step, size, size, h * (0.45 + v / 8), cols[v % len(cols)], vary=0.03)


def trace(b, pts, col=VIO, w=0.0022, a=0.9):
    """Conductor drawn as light."""
    for (x0, y0), (x1, y1) in zip(pts, pts[1:]):
        L = math.hypot(x1 - x0, y1 - y0)
        b.lamp((x0 + x1) / 2, (y0 + y1) / 2, L + w, col, a, w, math.atan2(y1 - y0, x1 - x0))


def blade(b, x, y, rot, L, base=0.004, col=IRON):
    """Axiom ship: a split prism."""
    with b.at(x, y, rot, L):
        q = base / L
        for s in (-1, 1):
            b.poly([(s * 0.018, -0.50), (s * 0.075, -0.30), (s * 0.115, 0.44), (s * 0.018, 0.44)], q + 0.10, col, 0)
            b.poly([(s * 0.035, -0.38), (s * 0.060, -0.28), (s * 0.085, 0.38), (s * 0.035, 0.38)], q + 0.13, GUN, 0)
            b.poly([(s * 0.115, 0.10), (s * 0.20, 0.30), (s * 0.20, 0.47), (s * 0.115, 0.44)], q + 0.06, COAL, 0)
            b.lamp(s * 0.065, 0.455, 0.075, VIO, 1.0, 0.035)
        b.lamp(0, 0.0, 0.020, VIO, 0.9, 0.80)


def dock(k, z, n=6, rot=0.0):
    """Docking well of n sides: nested frames, each one step deeper, around a violet cell."""
    P = lambda r: ngon(0, 0, r / math.cos(math.pi / n), n, rot)
    k.plate(P(0.196), IRON, 0.018, 0.004, z=z - 0.018, gloss=0.6)
    k.plate(P(0.180), COAL, 0.012, 0.003, z=z - 0.004, gloss=0.6)
    b = Batch(random.Random(1), 0.02)
    for i in range(n):
        with b.at(rot=rot + (i + 0.5) * T / n):
            half = 0.170 * math.tan(math.pi / n)
            m = 13
            for j in range(m):
                u = (j - (m - 1) / 2) * 2 * half * 0.92 / m
                b.rect(0.1625, u, 0.022, 2 * half * 0.92 / m * 0.72, 0.010 if j % 2 else 0.006, GUN if j % 2 else IRON, vary=0)
            for s in (-1, 1):
                b.rect(0.137, s * 0.137 * math.tan(math.pi / n) * 0.52, 0.018, 0.137 * math.tan(math.pi / n) * 0.90, 0.012, STEEL, vary=0)
    b.flush(k, gloss=0.6)
    glowline(k, P(0.1485), VIO, 0.0022, 0.9)
    for i, (q, col) in enumerate(((0.1240, "#20232b"), (0.1110, "#181a21"), (0.0980, "#111318"), (0.0850, "#0c0e12"))):
        k.plate(P(q), col, 0, 0, z=z - 0.024 * (i + 1), wear=0.1, gloss=0.5)
        glowline(k, P(q - 0.0035), VIO, 0.0013, 0.32)
        for j in range(n):
            for u in np.linspace(-0.8, 0.8, 9):
                with b.at(rot=rot + (j + 0.5) * T / n):
                    b.rect(q - 0.0075, u * q * math.tan(math.pi / n), 0.004, 0.006, 0.004, GUN, vary=0)
    b.flush(k)
    k.plate(P(0.0720), "#08090c", 0, 0, z=z - 0.112, wear=0, gloss=0.6)
    glowline(k, P(0.0560), VIO, 0.0042, 0.95)
    glowline(k, P(0.1235), "#b893ff", 0.0028, 0.9)
    k.glow(lambda c: (P(0.0300)(c), P(0.0170)(c), c.set_fill_rule(cairo.FILL_RULE_EVEN_ODD), c.set_source_rgb(*hexc("#b893ff")), c.fill()))
    glowfill(k, P(0.0070), PALE)
    for i in range(n):
        b.lamp(*pol(0.190 / math.cos(math.pi / n), rot + i * T / n), 0.0055, PALE)
    b.flush(k)


def prism(k, path, col, h, z, bevel=0.0035, gloss=0.6, rim=True):
    k.plate(path, col, h, bevel, z=z, gloss=gloss, wear=0.25)
    if rim:
        k.stroke(path, STEEL, 0.0022, 0.55, clip=path)


def ring_(k):
    """Rotating works, 4 km: twenty-four identical prisms that share an axis and never touch."""
    b = Batch(random.Random(61), 0.03)
    N = 24
    R0, R1 = 0.705, 0.905
    # rails: three thin polygons that carry the prisms
    for r, w in ((0.672, 0.010), (0.4300, 0.012), (0.4600, 0.005), (0.938, 0.007)):
        k.plate(ngon(0, 0, r, N, T / 48), GUN, 0.016, 0.002, z=0.0, stroke=w, gloss=0.6)
    glowline(k, ngon(0, 0, 0.4300, N, T / 48), VIO, 0.0022, 0.9)
    glowline(k, ngon(0, 0, 0.672, N, T / 48), VIO, 0.0020, 0.7)
    for i in range(12):  # paired spokes
        with b.at(rot=i * T / 12 + T / 24):
            for s in (-1, 1):
                b.rect(0.445, s * 0.0125, 0.52, 0.0075, 0.018, GUN, vary=0)
                b.rect(0.445, s * 0.0125, 0.52, 0.0025, 0.021, STEEL, vary=0)
            b.lamp(0.445, 0, 0.50, VIO, 0.55, 0.0022)
            for j in range(26):
                b.rect(0.205 + j * 0.0185, 0, 0.0055, 0.034, 0.012, COAL, vary=0)
    b.flush(k, 0.0, gloss=0.6)
    # collector tiles between the spokes: perfect rows
    for i in range(12):
        with b.at(rot=(i + 0.5) * T / 12 + T / 24):
            for j in range(9):
                r = 0.490 + j * 0.0190
                w = 2 * (r * math.tan(T / 24) - 0.030)
                m = 5 + j // 2
                for q in range(m):
                    b.rect(r, (q - (m - 1) / 2) * w / m, 0.0165, w / m * 0.90, 0.004, "#20263a", vary=0.10)
            b.rect(0.566, 0, 0.180, 0.0040, 0.008, GUN, vary=0)
            # berths on the inner rail
            for s in (-1, 1):
                b.rect(0.400, s * 0.034, 0.052, 0.0050, 0.012, GUN, vary=0)
                blade(b, 0.373, s * 0.034, -T / 4, 0.060 if i % 2 else 0.046, 0.004)
                b.lamp(0.424, s * 0.034, 0.0042, PALE)
    b.flush(k, 0.0, gloss=0.8)
    # the prisms
    for i in range(N):
        a = (i + 0.5) * T / N + T / 48
        with k.at(rot=a):
            t = math.tan(T / N / 2)
            g = 0.0058
            body = poly([(R0, -R0 * t + g), (R1, -R1 * t + g), (R1, R1 * t - g), (R0, R0 * t - g)], 0.002)
            prism(k, body, COAL, 0.070, 0.010)
            deck = poly([(R0 + 0.010, -R0 * t + g + 0.009), (R1 - 0.010, -R1 * t + g + 0.011), (R1 - 0.010, R1 * t - g - 0.011), (R0 + 0.010, R0 * t - g - 0.009)])
            k.plate(deck, IRON, 0.006, 0.001, gloss=0.6, wear=0.2)
            k.plate(rrect(0.805, 0, 0.076, 0.150), BLACK, -0.016, 0.002, gloss=0.5, wear=0.1)
        with b.at(rot=a):
            grid(b, 0.805, 0, 8, 16, 0.0092, 0.0070, 0.020, skip=lambda p, q: q in (7, 8) or p in (3, 4) and i % 2 == 0)
            for s in (-1, 1):
                fins(b, 0.738, s * 0.046, 0.052, 0.070, 13, GUN, 0.010, 0)
                fins(b, 0.874, s * 0.050, 0.044, 0.082, 11, STEEL if i % 3 == 0 else GUN, 0.010, 0)
                b.rect(0.7075, s * 0.045, 0.004, 0.080, 0.012, STEEL, vary=0)
            trace(b, [(0.712, 0), (0.898, 0)], VIO, 0.0034, 0.9)
            if i % 2 == 0:
                trace(b, [(0.805, -0.070), (0.805, 0.070)], VIO, 0.0026, 0.8)
            b.rect(0.738, 0, 0.012, 0.012, 0.016, STEEL, vary=0)
            b.rect(0.874, 0, 0.014, 0.014, 0.018, STEEL, vary=0)
            b.lamp(0.738, 0, 0.0055, PALE)
            b.lamp(0.874, 0, 0.0065, PALE)
        b.flush(k, gloss=0.6)
        with b.at(rot=a):  # masts and heat blades outside
            if i % 2 == 0:
                fins(b, 0.952, 0, 0.0001, 0.0001, 1)
                for q in range(9):
                    b.rect(0.953, (q - 4) * 0.0185, 0.074, 0.0110, 0.012, IRON, vary=0)
                    b.rect(0.953, (q - 4) * 0.0185, 0.074, 0.0028, 0.016, GUN, vary=0)
                    b.lamp(0.9885, (q - 4) * 0.0185, 0.0028, "#c0468a", 0.9, 0.0100)
            else:
                b.rect(0.945, 0, 0.080, 0.0060, 0.012, STEEL, vary=0)
                b.rect(0.930, 0, 0.012, 0.050, 0.016, GUN, vary=0)
                b.rect(0.955, 0, 0.008, 0.028, 0.016, GUN, vary=0)
                b.lamp(0.983, 0, 0.0050, PALE)
        b.flush(k, 0.004, gloss=0.6)
    # light that shows through the gaps, on a thin rail below
    for i in range(N):
        a = i * T / N + T / 48
        with b.at(rot=a):
            b.lamp(0.805, 0, 0.190, VIO, 0.55, 0.0022)
    b.flush(k)
    # hub: dodecagons, each turned by half a side
    for j, (r, col, z) in enumerate(((0.300, COAL, 0.020), (0.276, IRON, 0.052), (0.246, COAL, 0.080), (0.216, IRON, 0.104))):
        p = ngon(0, 0, r, 12, T / 24 * (j % 2))
        prism(k, p, col, 0.030, z)
        glowline(k, ngon(0, 0, r - 0.0045, 12, T / 24 * (j % 2)), VIO, 0.0016, 0.55)
        for i in range(12):
            with b.at(rot=(i + 0.5) * T / 12 + T / 24 * (j % 2)):
                fins(b, r * math.cos(T / 24) - 0.0125, 0, r * 0.0 + 0.0001, 0.0001, 1)
                for q in range(9):
                    b.rect(r * math.cos(T / 24) - 0.0130, (q - 4) * r * 0.050, 0.0115, r * 0.030, 0.006, GUN if q % 2 else STEEL, vary=0)
        b.flush(k, gloss=0.6)
    dock(k, 0.150, 12, 0.0)


def cylinder(k):
    """Trade port, 3 km: squares inside squares, each turned by an eighth, and four freight combs."""
    b = Batch(random.Random(71), 0.03)
    # combs on the axes: rails with ships in exact rows
    for i in range(4):
        with b.at(rot=i * T / 4):
            for s in (-1, 1):
                b.rect(0.780, s * 0.030, 0.400, 0.014, 0.024, IRON, vary=0)
                b.rect(0.780, s * 0.030, 0.400, 0.004, 0.028, STEEL, vary=0)
            b.lamp(0.780, 0, 0.400, VIO, 0.85, 0.0028)
            for j in range(22):
                b.rect(0.590 + j * 0.018, 0, 0.006, 0.070, 0.012, COAL, vary=0)
            for j in range(5):
                x = 0.640 + j * 0.072
                for s in (-1, 1):
                    b.rect(x, s * 0.066, 0.008, 0.062, 0.016, GUN, vary=0)
                    b.lamp(x, s * 0.096, 0.0045, PALE)
                    if (i * 5 + j * 2 + (s > 0)) % 5:
                        blade(b, x, s * 0.150, 0 if s < 0 else T / 2, 0.094, 0.004)
            b.rect(0.978, 0, 0.020, 0.110, 0.030, GUN, vary=0)
            for q in range(7):
                b.lamp(0.984, (q - 3) * 0.0145, 0.0034, VIO, 1.0, 0.0085)
    b.flush(k, 0.0, gloss=0.6)
    # heat planes on the diagonals
    for i in range(4):
        with b.at(rot=i * T / 4 + T / 8):
            b.rect(0.730, 0, 0.300, 0.012, 0.022, GUN, vary=0)
            for j in range(9):
                L = 0.150 - j * 0.0130
                for s in (-1, 1):
                    b.rect(0.640 + j * 0.030, s * (0.012 + L / 2), 0.0255, L, 0.006, IRON, vary=0)
                    for q in range(4):
                        b.rect(0.640 + j * 0.030 + (q - 1.5) * 0.0062, s * (0.012 + L / 2), 0.0026, L, 0.010, GUN, vary=0)
                    b.lamp(0.640 + j * 0.030, s * (0.012 + L), 0.0215, "#c0468a", 0.9, 0.0026)
            b.lamp(0.882, 0, 0.0060, PALE)
    b.flush(k, 0.0, gloss=0.6)
    # body: eight-pointed plan of two squares, rising in terraces
    q = lambda half, turn: rrect_rot(half, turn)
    lev = ((0.470, 0.020), (0.415, 0.056), (0.352, 0.092), (0.292, 0.126))
    for j, (half, z) in enumerate(lev):
        for t in (T / 8, 0.0):
            prism(k, q(half, t), COAL if j % 2 == 0 else IRON, 0.036, z + (0.004 if t == 0 else 0))
        inner = lev[j + 1][0] if j < 3 else 0.230
        for t in (T / 8, 0.0):
            for i in range(4):
                with b.at(rot=i * T / 4 + t):
                    w = half - inner
                    c = (half + inner) / 2 + 0.002
                    reach = half * (S2 - 1) if t else half * (S2 - 1)
                    m = int(2 * reach / 0.0112)
                    rows = max(int((w - 0.012) / 0.0112), 1)
                    for u in range(m):
                        for v in range(rows):
                            x, y = c + (v - (rows - 1) / 2) * 0.0112, (u - (m - 1) / 2) * 0.0112
                            h = (u * 5 + v * 11 + u * v) % 7
                            if u % 9 == 4:
                                continue
                            b.rect(x, y, 0.0088, 0.0088, 0.004 + 0.0030 * h, METALS[h % 5], vary=0.03)
                    for u in range(4, m, 9):
                        b.lamp(c, (u - (m - 1) / 2) * 0.0112, w - 0.012, VIO, 0.75, 0.0024)
                    b.lamp(half - 0.0035, 0, 0.0018, VIO, 0.8, 2 * reach)
        # corners of the star: exact stacks
        for i in range(8):
            with b.at(rot=i * T / 8 + T / 8):
                d = half * S2
                for v in range(5):
                    e = d - 0.018 - v * 0.0165
                    ww = 2 * (d - e) * 0.66
                    b.rect(e, 0, 0.0105, ww, 0.007 + 0.002 * v, GUN if v % 2 else STEEL, vary=0)
                b.lamp(d - 0.0075, 0, 0.0050, PALE)
        b.flush(k, gloss=0.6)
    k.plate(ngon(0, 0, 0.232, 8, T / 16), COAL, 0.020, 0.003, z=0.150, gloss=0.6)
    dock(k, 0.176, 8, T / 16)


def rrect_rot(half, turn):
    return ngon(0, 0, half * S2, 4, turn + T / 8)


def outpost(k):
    """Small base, 600 m: hexagonal cells on a hexagonal lattice. One pixel is 60 cm."""
    b = Batch(random.Random(81), 0.02)
    A = 0.196  # half width of a cell, flat to flat
    G = 0.012
    R = (A - G / 2) / math.cos(math.pi / 6)
    pos = lambda q, r: (2 * A * (q + r / 2), 2 * A * r * math.sqrt(3) / 2)
    ring1 = [(1, 0), (0, 1), (-1, 1), (-1, 0), (0, -1), (1, -1)]
    outer = [(2, 0), (-2, 2), (0, -2)]  # three arms, exact thirds
    mid = [(1, 1), (-2, 1), (1, -2)]
    # rails out to three collectors
    for i in range(3):
        a = T / 6 + i * T / 3
        with b.at(rot=a):
            for s in (-1, 1):
                b.rect(0.560, s * 0.030, 0.560, 0.014, 0.024, GUN, vary=0)
                b.rect(0.560, s * 0.030, 0.560, 0.004, 0.028, STEEL, vary=0)
            for j in range(18):
                b.rect(0.300 + j * 0.031, 0, 0.010, 0.074, 0.014, COAL, vary=0)
            b.lamp(0.560, 0, 0.560, VIO, 0.85, 0.0045)
            for j in range(7):
                for s in (-1, 1):
                    L = 0.160
                    x = 0.585 + j * 0.056
                    b.rect(x, s * (0.046 + L / 2), 0.050, L, 0.008, IRON, vary=0)
                    for m in range(12):
                        b.rect(x, s * (0.046 + (m + 0.5) * L / 12), 0.044, L / 12 * 0.80, 0.010, "#20263a", vary=0.10)
                    b.lamp(x, s * (0.046 + L), 0.040, VIO, 0.7, 0.0030)
            b.rect(0.965, 0, 0.022, 0.120, 0.030, GUN, vary=0)
            b.lamp(0.968, 0, 0.0075, PALE)
    b.flush(k, 0.0, gloss=0.75)
    for n, (q, r) in enumerate(ring1 + outer):
        x, y = pos(q, r)
        far = n >= 6
        with k.at(x, y):
            prism(k, ngon(0, 0, R, 6, T / 12), COAL, 0.060, 0.012, 0.006)
            k.stroke(ngon(0, 0, R - 0.010, 6, T / 12), STEEL, 0.0030, 0.35)
        with b.at(x, y):
            if far:  # landing cell
                for s in range(6):
                    with b.at(rot=s * T / 6):
                        for m in range(9):
                            b.rect(A - 0.026, (m - 4) * 0.0205, 0.020, 0.0135, 0.012 if m % 2 else 0.007, GUN if m % 2 else IRON, vary=0)
            elif n % 2 == 0:  # processor cell: hexagonal field of small columns
                for i in range(-6, 7):
                    for j in range(-6, 7):
                        if abs(i + j) <= 6:
                            u, v = 0.0262 * (i + j / 2), 0.0262 * j * math.sqrt(3) / 2
                            h = (i * i + j * j + i * j) % 7
                            c = math.cos(math.pi / 6)
                            b.poly([(u + 0.0130 * math.cos(T / 12 + e * T / 6), v + 0.0130 * math.sin(T / 12 + e * T / 6)) for e in range(6)], 0.008 + 0.0045 * h, METALS[h % 5], 0.02)
                            if h == 0:
                                b.lamp(u, v, 0.0075, VIO, 1.0)
            else:  # heat cell: six fans of fins
                for s in range(6):
                    with b.at(rot=s * T / 6):
                        for m in range(7):
                            e = 0.055 + m * 0.0185
                            b.rect(e, 0, 0.0100, e * 1.02, 0.014 + 0.003 * m, GUN if m % 2 else STEEL, vary=0)
                    with b.at(rot=s * T / 6 + T / 12):
                        b.lamp(0.115, 0, 0.170, VIO, 0.9, 0.0040)
                b.poly([(0.034 * math.cos(T / 12 + e * T / 6), 0.034 * math.sin(T / 12 + e * T / 6)) for e in range(6)], 0.030, IRON, 0)
                b.lamp(0, 0, 0.014, PALE)
        b.flush(k, gloss=0.6)
        if far:
            with k.at(x, y):
                k.plate(ngon(0, 0, R - 0.046, 6, T / 12), BLACK, -0.010, 0.002, gloss=0.5, wear=0.1)
                for rr in (0.122, 0.082):
                    glowline(k, ngon(0, 0, rr, 6, T / 12), VIO, 0.0050 if rr > 0.1 else 0.0024, 0.9)
                for s in range(6):
                    k.groove(lines([[pol(0.082, T / 12 + s * T / 6), pol(0.160, T / 12 + s * T / 6)]]), 0.003, 0.002, 0.5)
            blade(b, x, y, math.atan2(y, x) + T / 4, 0.215, 0.006, IRON)
            b.flush(k, gloss=0.65)
    for q, r in mid:  # half-height cells close the triangle
        x, y = pos(q, r)
        with k.at(x, y):
            prism(k, ngon(0, 0, R * 0.62, 6, T / 12), IRON, 0.040, 0.012, 0.006)
            prism(k, ngon(0, 0, R * 0.42, 6, 0), COAL, 0.018, 0.052, 0.005)
            glowline(k, ngon(0, 0, R * 0.52, 6, T / 12), VIO, 0.0036, 0.9)
            k.plate(ngon(0, 0, R * 0.20, 6, T / 12), STEEL, 0.012, 0.004, gloss=0.7)
        b.line(*pos(q * 0.5, r * 0.5), x, y, 0.030, 0.016, GUN)
    # light in the joints between the cells
    for s in range(6):
        a = s * T / 6 + T / 12
        glowline(k, lines([[pol(2 * A / S2 * 0.0 + 0.232, a), pol(0.440, a)]]), VIO, 0.0040, 0.9)
    k.plate(ngon(0, 0, R, 6, T / 12), IRON, 0.085, 0.006, z=0.02, gloss=0.6)
    dock(k, 0.128, 6, T / 12)


def refinery(k):
    """Works, 2 km: a lattice of equal cells, each doing one thing, joined by channels of light."""
    b = Batch(random.Random(91), 0.03)
    P, M = 0.1500, 5  # pitch and reach of the lattice
    C = P - 0.026
    cells = [(i, j) for i in range(-M, M + 1) for j in range(-M, M + 1) if 2 <= max(abs(i), abs(j)) and abs(i) + abs(j) <= 8 and not (abs(i) == abs(j) == 4)]
    # bus lines under the cells
    for i in range(-M, M + 1):
        e = min(M, 8 - abs(i)) * P + C / 2
        for rot in (0, T / 4):
            with b.at(rot=rot):
                for s in (-1, 1):
                    b.rect(0, (i + 0.5 * s) * P, 2 * e, 0.0080, 0.010, GUN, vary=0)
    b.flush(k, 0.0, gloss=0.6)
    for i in range(-M, M + 1):
        e = min(M, 8 - abs(i)) * P + C / 2
        for rot in (0, T / 4):
            with b.at(rot=rot):
                if abs(i) < M:
                    for s in (-1, 1):
                        b.lamp(0, (i + 0.5 * s) * P, 2 * e, VIO, 0.50, 0.0026)
    b.flush(k)
    for i, j in cells:
        x, y = i * P, j * P
        r = max(abs(i), abs(j))
        kind = (abs(i) * 2 + abs(j) * 3 + (abs(i) * abs(j))) % 5 if r < M else 5
        with k.at(x, y):
            prism(k, rrect(0, 0, C, C, 0.003), COAL, 0.034, 0.006)
        turn = math.atan2(j, i) // (T / 4) * (T / 4)
        with b.at(x, y, turn):
            if kind == 0:  # condenser stack
                for v in range(5):
                    b.rect(0, 0, C - 0.016 - v * 0.020, C - 0.016 - v * 0.020, 0.012 * (v + 1), IRON if v % 2 else GUN, vary=0)
                b.rect(0, 0, 0.016, 0.016, 0.064, BLACK, vary=0)
                b.lamp(0, 0, 0.011, PALE)
                for s in range(4):
                    b.lamp(*pol(0.072, s * T / 4 + T / 8), 0.0045, VIO)
            elif kind == 1:  # fin field
                fins(b, 0, 0, C - 0.016, C - 0.016, 19, GUN, 0.022)
                b.rect(0, 0, C - 0.012, 0.012, 0.028, STEEL, vary=0)
                b.lamp(0, 0, C - 0.020, VIO, 0.8, 0.0028)
            elif kind == 2:  # block memory
                grid(b, 0, 0, 10, 10, 0.0112, 0.0086, 0.026)
                b.lamp(0, 0, 0.0030, VIO, 0.9, C - 0.012)
                b.lamp(0, 0, C - 0.012, VIO, 0.9, 0.0030)
            elif kind == 3:  # nine furnaces under grids
                for u in (-1, 0, 1):
                    for v in (-1, 0, 1):
                        b.rect(u * 0.036, v * 0.036, 0.030, 0.030, 0.016, IRON, vary=0)
                        b.rect(u * 0.036, v * 0.036, 0.022, 0.022, 0.004, BLACK, vary=0)
                        f = 0.55 + 0.45 * ((u + v + i + j) % 3) / 2
                        b.lamp(u * 0.036, v * 0.036, 0.020, "#6a2fe0", 0.9 * f)
                        b.lamp(u * 0.036, v * 0.036, 0.012, "#b58cff", 0.9 * f)
                        b.lamp(u * 0.036, v * 0.036, 0.0055, "#f4ecff", f)
            elif kind == 4:  # four square tanks
                for u in (-1, 1):
                    for v in (-1, 1):
                        for n in range(4):
                            b.rect(u * 0.029, v * 0.029, 0.050 - n * 0.009, 0.050 - n * 0.009, 0.020 + n * 0.007, (IRON, GUN, IRON, STEEL)[n], vary=0)
                        b.lamp(u * 0.029, v * 0.029, 0.0055, VIO)
                b.rect(0, 0, 0.010, C - 0.014, 0.010, STEEL, vary=0)
                b.rect(0, 0, C - 0.014, 0.010, 0.010, STEEL, vary=0)
            else:  # edge: docking slots, blades moored outward
                for u in range(5):
                    b.rect((u - 2) * 0.0235, 0, 0.0165, C - 0.022, 0.012, IRON if u % 2 else GUN, vary=0)
                    b.lamp((u - 1.5) * 0.0235, 0, 0.0020, VIO, 0.55 if u < 4 else 0.0, C - 0.044)
        b.flush(k, gloss=0.6)
        if r == M:
            ox, oy = (1 if i > 0 else -1, 0) if abs(i) == M else (0, 1 if j > 0 else -1)
            a = math.atan2(oy, ox)
            along = j if abs(i) == M else i
            with b.at(x, y, a):
                if along % 2:
                    b.rect(C / 2 + 0.024, 0, 0.060, 0.008, 0.014, STEEL, vary=0)
                    blade(b, C / 2 + 0.096, 0, T / 4, 0.130, 0.004)
                    b.lamp(C / 2 + 0.004, 0, 0.0050, PALE)
                else:
                    for q in range(7):
                        b.rect(C / 2 + 0.030, (q - 3) * 0.0175, 0.066, 0.0100, 0.010, IRON, vary=0)
                        b.rect(C / 2 + 0.030, (q - 3) * 0.0175, 0.066, 0.0028, 0.014, GUN, vary=0)
                        b.lamp(C / 2 + 0.0610, (q - 3) * 0.0175, 0.0028, "#c0468a", 0.9, 0.0090)
            b.flush(k, 0.004, gloss=0.6)
    # middle: a square deck three cells wide with a lit pad
    H = 1.5 * P - 0.014
    prism(k, rrect(0, 0, 2 * H, 2 * H, 0.003), IRON, 0.050, 0.010, 0.005)
    for i in range(4):
        with b.at(rot=i * T / 4):
            for u in range(24):
                b.rect(H - 0.016, (u - 11.5) * 0.0170, 0.018, 0.0110, 0.012 if u % 2 else 0.007, GUN if u % 3 else STEEL, vary=0)
            b.lamp(H - 0.0300, 0, 0.0024, VIO, 0.9, 2 * H - 0.070)
        with b.at(rot=i * T / 4 + T / 8):
            grid(b, 0.232, 0, 5, 5, 0.0125, 0.0095, 0.024, rot=T / 8)
            b.lamp(0.190, 0, 0.0055, PALE)
    b.flush(k, gloss=0.6)
    prism(k, ngon(0, 0, 0.172 * S2 / 1.12, 4, 0), COAL, 0.010, 0.060, 0.003)
    k.plate(rrect(0, 0, 0.236, 0.236, 0.002), BLACK, -0.004, 0.002, z=0.070, gloss=0.5, wear=0.1)
    k.groove(lines([[(-0.118 + u * 0.0236, -0.118), (-0.118 + u * 0.0236, 0.118)] for u in range(1, 10)] + [[(-0.118, -0.118 + u * 0.0236), (0.118, -0.118 + u * 0.0236)] for u in range(1, 10)]), 0.0016, 0.0012, 0.6)
    glowline(k, rrect(0, 0, 0.212, 0.212), VIO, 0.0050, 1.0)
    glowline(k, ngon(0, 0, 0.090, 4, 0), VIO, 0.0040, 0.95)
    k.glow(lambda c: (rrect(0, 0, 0.056, 0.056)(c), rrect(0, 0, 0.034, 0.034)(c), c.set_fill_rule(cairo.FILL_RULE_EVEN_ODD), c.set_source_rgb(*hexc("#b893ff")), c.fill()))
    glowfill(k, rrect(0, 0, 0.012, 0.012), PALE)
    for i in range(4):
        for u in range(9):
            with b.at(rot=i * T / 4):
                b.lamp(0.1135, (u - 4) * 0.0255, 0.0044, PALE)
    b.flush(k)
