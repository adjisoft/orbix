"""Meridian Covenant stations: ivory shells grown over dark bronze frames, amber light in the seams."""
from portkit import *

IVORY, BONE, SAND = "#e6dcc6", "#cfc2a6", "#ad9d80"
BRONZE, UMBER, SOOT, BLACK = "#80603f", "#54402d", "#33281f", "#1a1512"
AMB, HOT = "#ffb24d", "#ffe2a8"
WINS = [AMB, AMB, HOT, "#ff9a3c", "#ffd08a"]
ROOFS = [BONE, "#d8ccb2", SAND, BRONZE, "#93775a", IVORY, "#6d543c"]
SHIP = (BRONZE, IVORY)
PODS = ["#6d543c", "#93775a", "#54402d", "#a58a66"]


def spiral(r0, r1, a0, a1, n=24, q=1.0):
    """Points of a curved rib from the middle outward."""
    return [pol(r0 + (r1 - r0) * i / n, a0 + (a1 - a0) * (i / n) ** q) for i in range(n + 1)]


def rib(pts, w0, w1, bulge=0.0):
    """Closed outline of a limb that swells and tapers."""
    n, L, R = len(pts) - 1, [], []
    for i, p in enumerate(pts):
        a, b = pts[max(i - 1, 0)], pts[min(i + 1, n)]
        d = math.hypot(b[0] - a[0], b[1] - a[1])
        nx, ny = -(b[1] - a[1]) / d, (b[0] - a[0]) / d
        t = i / n
        w = (w0 + (w1 - w0) * t + bulge * math.sin(t * math.pi)) / 2
        L.append((p[0] + nx * w, p[1] + ny * w))
        R.append((p[0] - nx * w, p[1] - ny * w))
    return L + R[::-1]


def limb(k, pts, w0, w1, col, h, z=None, bulge=0.0, gloss=0.5):
    """Rounded limb: the height follows the distance to its spine."""
    out = poly(rib(pts, w0, w1, bulge))
    r = max(w0, w1) * 0.42
    k.plate(out, col, h, r, z=z, gloss=gloss)
    return out


def shell(k, pts, col, h, tip=0.4, z=None, bevel=0.012, gloss=0.55, veins=5, edge=True):
    """Overlapping shell plate with growth lines; pts is a closed outline in local units."""
    p = smooth(pts)
    k.plate(p, col, h, bevel, z=z, gloss=gloss, wear=0.5)
    if edge:
        k.stroke(p, UMBER, 0.0032, 0.75, clip=p)
    return p


def beads(b, pts, step, size, col=AMB, a=1.0, p=1.0):
    """Lights along a polyline."""
    left = 0.0
    for (x0, y0), (x1, y1) in zip(pts, pts[1:]):
        L = math.hypot(x1 - x0, y1 - y0)
        t = left
        while t < L:
            if b.rnd.random() < p:
                b.lamp(x0 + (x1 - x0) * t / L, y0 + (y1 - y0) * t / L, size, col, a * b.rnd.uniform(0.55, 1))
            t += step
        left = t - L


def mark(s):
    """Landing mark of the Covenant: three curved strokes around a point."""
    def draw(c):
        for i in range(3):
            a = i * T / 3 - T / 4
            for j, t in enumerate([0, 0.25, 0.5, 0.75, 1.0]):
                r, w = s * (0.22 + 0.78 * t), s * 0.115 * math.sin(math.pi * (0.12 + 0.80 * t))
                x, y = pol(r, a + t * 1.25)
                q = a + t * 1.25 + T / 4
                (c.line_to if j else c.move_to)(x + w * math.cos(q), y + w * math.sin(q))
            for t in (1.0, 0.75, 0.5, 0.25, 0):
                r, w = s * (0.22 + 0.78 * t), s * 0.115 * math.sin(math.pi * (0.12 + 0.80 * t))
                x, y = pol(r, a + t * 1.25)
                q = a + t * 1.25 - T / 4
                c.line_to(x + w * math.cos(q), y + w * math.sin(q))
            c.close_path()
        c.new_sub_path()
        c.arc(0, 0, s * 0.13, 0, T)
        c.close_path()
    return draw


def dock(k, z, rnd, n=14):
    """Docking well like an iris: curved ivory lids folded back around an amber throat."""
    k.plate(circ(0, 0, 0.205), BRONZE, 0.018, 0.010, z=z - 0.015, gloss=0.5)
    pskin(k, 0.12, 0.205, 3, 0.020, 71, 0.2, dark=0.4)
    for i in range(n):
        a = i * T / n
        lid = [pol(0.1225, a), pol(0.1225, a + T / n * 0.45), pol(0.1240, a + T / n * 0.92), pol(0.150, a + T / n * 1.22), pol(0.180, a + T / n * 1.30),
               pol(0.197, a + T / n * 1.05), pol(0.186, a + T / n * 0.62), pol(0.155, a + T / n * 0.18)]
        p = smooth(lid, 0.8)
        k.plate(p, IVORY if i % 2 else BONE, 0.016, 0.006, z=z, gloss=0.6)
        k.stroke(p, UMBER, 0.0024, 0.8, clip=p)
        for t in (0.38, 0.62, 0.84):
            k.groove(lines([[pol(0.125 + 0.062 * t, a + T / n * (0.05 + t * 0.40)), pol(0.125 + 0.062 * t, a + T / n * (1.0 + 0.28 * t))]]), 0.0014, 0.001, 0.3, clip=p)
    for i, (q, col) in enumerate(((0.1200, "#6b5238"), (0.1090, "#54402d"), (0.0975, "#40311f"), (0.0860, "#2e241a"))):
        k.plate(circ(0, 0, q), col, 0, 0, z=z - 0.022 * (i + 1), wear=0.2, gloss=0.35)
        k.groove(lines([[pol(q - 0.011, j * T / 84 + 0.03 * i), pol(q, j * T / 84 + 0.03 * i + 0.05)] for j in range(84)]), 0.0014, 0.001, 0.4)
    b = Batch(rnd)
    for i in range(84):
        a = i * T / 84
        for q in (0.1145, 0.1030, 0.0915):
            if rnd.random() < 0.6:
                b.lamp(*pol(q, a + q * 9), 0.0044, rnd.choice(WINS), rnd.uniform(0.4, 1), 0.0024, a + q * 9 + T / 4)
    b.flush(k)
    k.plate(circ(0, 0, 0.0745), "#241c14", 0, 0, z=z - 0.105, wear=0.1, gloss=0.4)
    k.groove(group(*[lambda c, i=i: [(c.move_to if j == 0 else c.line_to)(*p) for j, p in enumerate(spiral(0.01, 0.074, i * T / 21, i * T / 21 + 1.4, 12))] for i in range(21)]), 0.0014, 0.001, 0.4)
    glowline(k, circ(0, 0, 0.0610), AMB, 0.0050, 1.0)
    glowline(k, circ(0, 0, 0.0690), AMB, 0.0014, 0.6)
    glowfill(k, mark(0.046), AMB, 1.0)
    glowline(k, circ(0, 0, 0.1210), "#ffca7a", 0.0028, 0.9)
    for i in range(n):
        b.lamp(*pol(0.1905, (i + 1.40) * T / n), 0.0050, HOT)
    b.flush(k)


def cells(b, zone, n, size, seed_a=0.0, cols=ROOFS, height=(0.004, 0.018), lit=0.55):
    """Rounded cell houses scattered by the golden angle inside zone(x, y)."""
    g = math.pi * (3 - math.sqrt(5))
    for i in range(n):
        r = math.sqrt((i + 0.5) / n)
        x, y = pol(r, i * g + seed_a)
        if zone(x, y):
            s = size * b.rnd.uniform(0.62, 1.0)
            pod(b, x, y, s, cols, height, lit)


def pod(b, x, y, s, cols=ROOFS, height=(0.004, 0.018), lit=0.55):
    """One grown house: a soft-cornered cell with a cap and a light."""
    r = b.rnd
    h, col, a = r.uniform(*height), r.choice(cols), r.random() * T
    q = r.uniform(0.7, 1.0)
    with b.at(x, y, a):
        for g, dh in ((1.0, 0.75), (0.8, 0.95), (0.5, 1.08)):
            b.poly([(s * g * math.cos(j * T / 12), s * g * q * math.sin(j * T / 12)) for j in range(12)], h * dh, tone(col, (g - 0.8) * -0.4), 0.03)
        if r.random() < lit:
            b.lamp(r.uniform(-0.3, 0.3) * s, r.uniform(-0.3, 0.3) * s, 0.0030, r.choice(WINS), r.uniform(0.5, 1))
        if r.random() < lit:
            b.lamp(s * 0.8, 0, 0.0026, r.choice(WINS), r.uniform(0.4, 0.9))


def wisp(b, x, y, rot, L, base=0.006):
    """Covenant ship: a seed-shaped hull with swept fins."""
    with b.at(x, y, rot, L):
        q = base / L
        for s in (-1, 1):
            b.poly([(s * 0.06, -0.10), (s * 0.27, 0.22), (s * 0.24, 0.46), (s * 0.14, 0.30), (s * 0.06, 0.32)], q + 0.05, BRONZE)
        for g, dh, col in ((1, 0.07, SAND), (0.78, 0.11, BONE), (0.5, 0.14, IVORY)):
            b.poly([(g * 0.125 * math.sin(t) * (1 - 0.30 * math.cos(t)), -0.5 * math.cos(t) * (0.88 + 0.12 * g)) for t in (i * T / 24 for i in range(24))], q + dh, col, 0)
        b.poly([(0, -0.34), (0.03, -0.24), (0, -0.12), (-0.03, -0.24)], q + 0.155, "#2a1d12", 0)
        b.lamp(0, 0.45, 0.07, AMB, 1.0, 0.05)
        for i in range(5):
            b.lamp(0, -0.05 + i * 0.09, 0.022, AMB, 0.8)


def sail(b, pts, w, cols, cell="#4e311d", skew=0.12, frame=0.0055):
    """Swept collector blade: dark cells in a bronze frame with struts, wider on its trailing side."""
    n = len(pts) - 1
    prof = lambda t: w * (0.40 + 0.60 * math.sin(math.pi * min(0.10 + t * 0.78, 1.0)) ** 0.8) * (1 if t < 0.9 else 1 - (t - 0.9) * 3.5)

    def at(i, u):
        i = min(max(i, 0.0), n - 1e-6)
        j, f = int(i), i - int(i)
        (x0, y0), (x1, y1) = pts[j], pts[j + 1]
        q = math.atan2(y1 - y0, x1 - x0)
        d = u * prof(i / n)
        d *= 1.0 if u > 0 else 0.55
        c, e = pol(1, q + T / 4), pol(1, q)
        return x0 + (x1 - x0) * f + c[0] * d + e[0] * abs(d) * skew, y0 + (y1 - y0) * f + c[1] * d + e[1] * abs(d) * skew
    for i in range(n):
        for v in (0.0, 0.5):
            for sd, m in ((1, cols), (-1, max(int(cols * 0.55), 1))):
                for c in range(m):
                    u0, u1 = sd * (0.05 + 0.93 * c / m), sd * (0.05 + 0.93 * (c + 0.88) / m)
                    b.poly([at(i + v + 0.04, u0), at(i + v + 0.04, u1), at(i + v + 0.46, u1), at(i + v + 0.46, u0)], 0.003, cell, 0.18)
        if i % 4 == 0:
            for sd in (1, -1):
                b.line(*at(i, 0), *at(i, sd), frame * 0.55, 0.007, SAND)
    for sd in (1, -1):
        e = [at(i, sd) for i in range(n + 1)]
        for u, v in zip(e, e[1:]):
            b.tube(*u, *v, frame * 0.8, BRONZE, 0.002)
        b.line(*e[-1], *pts[-1], frame * 0.8, 0.008, BRONZE)
    for u, v in zip(pts, pts[1:]):
        b.tube(*u, *v, frame * 1.4, SAND, 0.004)


def ring_(k):
    """Rotating habitat, 4 km: scales of ivory over a bronze skeleton, carried by curved ribs."""
    rnd = random.Random(21)
    b = Batch(rnd)
    R0, R1, N = 0.700, 0.900, 9
    # fans of sail between the ribs, like the webbing of a leaf
    for i in range(N):
        a = i * T / N
        A, B = spiral(0.36, 0.70, a + 0.16, a + 0.70, 16), spiral(0.36, 0.70, a + 0.50, a + 1.02, 16)
        for j in range(15):
            if j % 5 == 4:
                continue
            for q in range(7):
                f = lambda t, j: (A[j][0] + (B[j][0] - A[j][0]) * t, A[j][1] + (B[j][1] - A[j][1]) * t)
                t0, t1 = 0.10 + q * 0.115, 0.10 + (q + 0.93) * 0.115
                c0, c1, c2, c3 = f(t0, j), f(t1, j), f(t1, j + 1), f(t0, j + 1)
                s = 0.10
                d = [(c0[u] + (c3[u] - c0[u]) * s, c1[u] + (c2[u] - c1[u]) * s) for u in (0, 1)]
                b.poly([(d[0][0], d[1][0]), (d[0][1], d[1][1]), c2, c3], 0.003, "#4a2f1c", 0.18)
        mid = [((p[0] + q[0]) / 2, (p[1] + q[1]) / 2) for p, q in zip(A, B)]
        for u, v in zip(mid, mid[1:]):
            b.tube(*u, *v, 0.006, BRONZE, 0.002)
    b.flush(k, 0.0, gloss=0.75)
    # curved ribs, ivory over bronze, with lights along the spine
    for i in range(N):
        a = i * T / N
        pts = spiral(0.20, 0.735, a, a + 0.78, 30)
        limb(k, pts, 0.070, 0.062, UMBER, 0.030, 0.02, -0.018)
        p = limb(k, pts, 0.046, 0.040, BONE, 0.030, None, -0.012, 0.6)
        k.groove(lines([[q0, q1] for q0, q1 in zip(rib(pts, 0.05, 0.05)[:31], rib(pts, 0.05, 0.05)[:30:-1])]), 0.0022, 0.002, 0.40, clip=p)
        beads(b, pts[3:-3], 0.0085, 0.0036, AMB, 0.9, 0.8)
        for s in (-1, 1):
            side = rib(pts, 0.060, 0.054, -0.016)
            side = side[3:28] if s > 0 else side[::-1][3:28]
            for u, v in zip(side, side[1:]):
                b.tube(*u, *v, 0.0045, SAND, 0.0)
        # berths halfway along the rib
        for t, L in ((12, 0.070), (17, 0.054)):
            x, y = pts[t]
            q = math.atan2(pts[t + 1][1] - y, pts[t + 1][0] - x)
            nx, ny = pol(1, q + T / 4)
            b.tube(x, y, x + nx * 0.050, y + ny * 0.050, 0.007, BRONZE, 0.012)
            b.disc(x + nx * 0.050, y + ny * 0.050, 0.008, 0.022, SAND)
            if rnd.random() < 0.85:
                wisp(b, x + nx * 0.068, y + ny * 0.068, q + T / 4, L, 0.004)
            b.lamp(x + nx * 0.050, y + ny * 0.050, 0.0042, HOT)
        b.flush(k)
    # fins on the outer edge, curved the same way as the ribs
    for i in range(54):
        a = i * T / 54
        big = i % 6 == 0
        L = 0.990 if big else (0.948, 0.962, 0.955)[i % 3]
        pts = spiral(0.880, L, a, a + (0.105 if big else 0.075), 10)
        limb(k, pts, 0.050 if big else 0.040, 0.006, BONE if big else (BRONZE if i % 2 else UMBER), 0.020, 0.015, 0, 0.6)
        if big:
            b.lamp(*pts[-2], 0.0048, "#ff7a3a")
            beads(b, pts[2:-2], 0.010, 0.003, AMB)
    b.flush(k)
    # ring: bronze body, then scales in two rows with glowing gaps between them
    RM, HW = 0.800, 0.100
    k.plate(ring(0, 0, R1, R0), UMBER, 0.075, prof=torus(RM, HW * 1.01, 0.45), z=0.015, gloss=0.5)
    pskin(k, R0, R1, 12, 0.018, 30, 0.25, dark=0.4)
    k.plate(ring(0, 0, 0.838, 0.768), SOOT, -0.008, 0.002, wear=0.1, gloss=0.3)
    glowline(k, circ(0, 0, 0.803), "#ff9e3a", 0.0030, 0.45)
    for i in range(780):  # town in the groove
        r, a = rnd.uniform(0.774, 0.832), rnd.random() * T
        pod(b, *pol(r, a), rnd.uniform(0.0055, 0.0105), ROOFS, (0.004, 0.022), 0.75)
    b.flush(k)
    M = 72
    for row, (q0, q1, tw) in enumerate(((0.905, 0.826, 1), (0.695, 0.780, -1))):
        for i in range(M):
            a, d = (i + 0.5 * row) * T / M, T / M
            w = 1.24
            pts = [pol(q0, a - d * w / 2), pol(q0 + (q1 - q0) * 0.5, a - d * w * 0.56 + tw * d * 0.12), pol(q0 + (q1 - q0) * 0.88, a - d * w * 0.30 + tw * d * 0.25), pol(q1, a + tw * d * 0.32),
                   pol(q0 + (q1 - q0) * 0.88, a + d * w * 0.34 + tw * d * 0.25), pol(q0 + (q1 - q0) * 0.5, a + d * w * 0.56 + tw * d * 0.12), pol(q0, a + d * w / 2)]
            p = smooth(pts, 0.9)
            k.plate(p, (IVORY, BONE, "#ddd0b4")[rnd.randrange(3)], 0.012, 0.006, z=0.092 + 0.0022 * (i % 2), gloss=0.6)
            k.stroke(p, UMBER, 0.0026, 0.85, clip=p)
            k.groove(lines([[pol(q0 + (q1 - q0) * t, a - d), pol(q0 + (q1 - q0) * t, a + d)] for t in (0.2, 0.36, 0.52, 0.68)]), 0.0012, 0.0008, 0.22, clip=p)
            for t in (0.28, 0.60):
                for s in (-0.22, 0, 0.22):
                    if rnd.random() < 0.55:
                        b.lamp(*pol(q0 + (q1 - q0) * t, a + s * d + tw * d * 0.12), 0.0034, rnd.choice(WINS), rnd.uniform(0.4, 1), 0.0020, a + T / 4)
            b.lamp(*pol(q1 + (0.0035 if row else -0.0035) * 1, a + tw * d * 0.32), 0.0034, HOT, 0.8)
    b.flush(k)
    # joints where the ribs meet the ring
    for i in range(N):
        a = i * T / N + 0.78 + 0.03
        x, y = pol(RM, a)
        for g, col, dz in ((0.078, BRONZE, 0.100), (0.064, IVORY, 0.114), (0.040, BRONZE, 0.126)):
            pr = [(x + g * q * math.cos(a + t), y + g * q * math.sin(a + t)) for t, q in ((j * T / 12, 1.0 if j % 2 else 0.88) for j in range(12))]
            k.plate(smooth(pr), col, 0.012, 0.008, z=dz, gloss=0.6)
        k.plate(circ(x, y, 0.029), "#2a1d12", 0.012, prof=dome(x, y, 0.031), gloss=1.0, wear=0)
        glowline(k, circ(x, y, 0.0335), AMB, 0.0026, 0.9)
        for j in range(16):
            b.lamp(*[p + q for p, q in zip((x, y), pol(0.055, j * T / 16))], 0.0030, HOT, 0.8)
        for j in range(14):
            pod(b, *[p + q for p, q in zip((x, y), pol(0.019 * math.sqrt(rnd.random()), rnd.random() * T))], 0.0045, ROOFS, (0.001, 0.004), 1.0)
    b.flush(k)
    # hub
    k.plate(circ(0, 0, 0.315), BRONZE, 0.045, 0.020, z=0.02, gloss=0.5)
    pskin(k, 0.19, 0.315, 7, 0.018, 31, 0.25, dark=0.4)
    k.plate(ring(0, 0, 0.300, 0.232), SOOT, -0.004, 0.001, wear=0.2, gloss=0.2)
    for i in range(560):
        pod(b, *pol(rnd.uniform(0.237, 0.296), rnd.random() * T), rnd.uniform(0.006, 0.012), ROOFS, (0.006, 0.028), 0.7)
    b.flush(k)
    for i in range(27):
        a = i * T / 27
        w = T / 27
        p = smooth([pol(0.195, a), pol(0.195, a + w * 1.1), pol(0.232, a + w * 1.45), pol(0.262, a + w * 1.25), pol(0.236, a + w * 0.35)], 0.9)
        k.plate(p, IVORY if i % 3 else BRONZE, 0.014, 0.006, z=0.086 + 0.002 * (i % 2), gloss=0.6)
        k.stroke(p, UMBER, 0.0024, 0.8, clip=p)
        b.lamp(*pol(0.254, a + w * 1.16), 0.0040, AMB)
    b.flush(k)
    dock(k, 0.110, rnd)


def cylinder(k):
    """Trade port, 3 km: whorls of shell around a throat, tendrils that hold the ships."""
    rnd = random.Random(31)
    b = Batch(rnd)
    N = 7
    # tendrils with berths
    for i in range(N):
        a = i * T / N
        pts = spiral(0.50, 0.975, a, a + 0.42, 26, 1.3)
        limb(k, pts, 0.050, 0.012, UMBER, 0.020, 0.01, 0.006)
        limb(k, pts, 0.028, 0.006, BONE, 0.016, None, 0.004, 0.6)
        beads(b, pts[6:], 0.0085, 0.0034, AMB, 0.9)
        for t in (9, 13, 17, 21, 24):
            x, y = pts[t]
            q = math.atan2(pts[t + 1][1] - y, pts[t + 1][0] - x)
            for s in (-1, 1):
                nx, ny = pol(1, q + s * T / 4)
                b.tube(x, y, x + nx * 0.044, y + ny * 0.044, 0.006, BRONZE, 0.006)
                b.disc(x + nx * 0.044, y + ny * 0.044, 0.007, 0.018, SAND)
                b.lamp(x + nx * 0.044, y + ny * 0.044, 0.0036, HOT)
                if rnd.random() < 0.78:
                    L = rnd.uniform(0.062, 0.092)
                    wisp(b, x + nx * 0.066, y + ny * 0.066, q + (T / 4 if rnd.random() < 0.6 else -T / 4), L, 0.004)
        b.lamp(*pts[-1], 0.006, "#ff7a3a")
        b.flush(k)
        # sail leaf between two tendrils
        leaf = spiral(0.52, 0.900, a + 0.42, a + 0.76, 22, 1.2)
        sail(b, leaf, 0.128, 11)
        b.lamp(*leaf[-1], 0.005, "#ff7a3a")
        b.flush(k, 0.0, gloss=0.75)
    # whorls of petals, each layer higher and turned by half a petal
    k.plate(circ(0, 0, 0.545), UMBER, 0.040, 0.02, z=0.0)
    layers = ((14, 0.640, 0.420, 0.030, "#4c3a28"), (14, 0.540, 0.330, 0.062, BONE), (14, 0.430, 0.240, 0.096, "#5c4630"), (14, 0.325, 0.165, 0.130, IVORY))
    for li, (n, ro, ri, z, col) in enumerate(layers):
        w = T / n
        for i in range(n):
            a = (i + 0.5 * (li % 2)) * w
            tw = 0.16
            f = lambda t, u: pol(ri + (ro - ri) * t, a + u * w + tw * t * t)
            side = [(0.0, 0.40), (0.25, 0.50), (0.50, 0.56), (0.72, 0.52), (0.88, 0.36), (0.97, 0.15)]
            pts = [f(t, -u) for t, u in side] + [f(1.0, 0.0)] + [f(t, u) for t, u in side[::-1]]
            p = smooth(pts, 0.9)
            k.plate(p, tone(col, rnd.uniform(-0.10, 0.03)), 0.022, 0.020, z=z + 0.003 * (i % 2), gloss=0.55)
            for t in (0.44, 0.55, 0.66, 0.76, 0.85, 0.92):  # growth lines
                k.groove(lines([[f(t - 0.10 * abs(u), u) for u in (-0.6, -0.4, -0.2, 0, 0.2, 0.4, 0.6)]]), 0.0014, 0.0010, 0.28, clip=p)
            k.groove(lines([[f(0.2, u * 0.7), f(0.95, u * 0.75)] for u in (-0.42, -0.2, 0.2, 0.42)]), 0.0012, 0.0008, 0.22, clip=p)
            k.stroke(p, BRONZE if li % 2 else SAND, 0.0085, 1.0, clip=p)
            k.stroke(p, SOOT, 0.0036, 0.9, clip=p)
            for t, u in [(rnd.uniform(0.3, 0.9), rnd.choice((-1, 1)) * rnd.uniform(0.17, 0.42)) for _ in range(16)]:  # hatches and plant
                b.rect(*f(t, u * (1 if t < 0.75 else 0.7)), rnd.uniform(0.005, 0.013), rnd.uniform(0.003, 0.006), rnd.uniform(0.002, 0.005), tone(col, rnd.choice((-0.3, -0.18, 0.12))), a + tw * t * t)
            # spine with a slot of houses
            slot = smooth([f(0.42, -0.10), f(0.66, -0.13), f(0.88, -0.03), f(0.88, 0.03), f(0.66, 0.13), f(0.42, 0.10)], 0.9)
            k.plate(slot, SOOT, -0.006, 0.002, wear=0.1, gloss=0.3)
            glowfill(k, slot, "#ff9a35", 0.035)
            for _ in range(44 if li < 2 else 24):
                pod(b, *f(rnd.uniform(0.46, 0.86), rnd.uniform(-0.095, 0.095)), rnd.uniform(0.0036, 0.0075), ROOFS, (0.003, 0.018), 0.9)
            for t in np.linspace(0.40, 0.96, 24):
                for s in (-1, 1):
                    if rnd.random() < 0.62:
                        u = s * (0.30 + 0.14 * math.sin(math.pi * t)) * (1.0 if t < 0.8 else (1.0 - t) * 4 + 0.18)
                        b.lamp(*f(t, u), 0.0034, rnd.choice(WINS), rnd.uniform(0.4, 1))
            b.lamp(*f(0.965, 0), 0.0052, HOT)
        b.flush(k)
    k.plate(circ(0, 0, 0.222), BRONZE, 0.020, 0.012, z=0.150)
    pskin(k, 0.18, 0.222, 3, 0.016, 32, 0.25, dark=0.4)
    for i in range(56):
        b.lamp(*pol(0.2125, i * T / 56), 0.0036, AMB)
    b.flush(k)
    dock(k, 0.190, rnd, 14)


def outpost(k):
    """Small base, 600 m: three grown lobes on curved limbs. One pixel is 60 cm."""
    rnd = random.Random(41)
    b = Batch(rnd)
    for i in range(3):
        a = i * T / 3 - T / 4
        # leaf arrays between the limbs
        for s, r1 in ((0, 0.90), (1, 0.80)):
            pts = spiral(0.24, r1, a + 0.92 + s * 0.42, a + 1.18 + s * 0.46, 22, 1.2)
            sail(b, pts, 0.125, 12, frame=0.010)
            b.lamp(*pts[-1], 0.008, "#ff7a3a")
    b.flush(k, 0.0, gloss=0.75)
    for i in range(3):
        a = i * T / 3 - T / 4
        pts = spiral(0.16, 0.70, a - 0.45, a, 26)
        limb(k, pts, 0.115, 0.080, UMBER, 0.045, 0.01, -0.030)
        p = limb(k, pts, 0.078, 0.056, BONE, 0.038, None, -0.020, 0.6)
        o = rib(pts, 0.09, 0.09)
        k.groove(lines([[u, v] for u, v in zip(o[:27], o[:26:-1])]), 0.0050, 0.004, 0.45, clip=p)
        for sd in (0, 1):
            e = rib(pts, 0.100, 0.070, -0.026)
            e = e[:27] if sd else e[::-1][:27]
            for u, v in zip(e, e[1:]):
                b.tube(*u, *v, 0.010, BRONZE if sd else SAND, 0.004)
        for j in range(3, 24):
            x, y = pts[j]
            q = math.atan2(pts[j + 1][1] - y, pts[j + 1][0] - x)
            b.lamp(x, y, 0.016, rnd.choice(WINS), 0.95, 0.008, q)
        b.flush(k)
        # lobe: landing cup held by shell plates
        X, Y = pol(0.735, a)
        k.plate(circ(X, Y, 0.196), UMBER, 0.040, 0.020, z=0.01)
        with k.at(X, Y):
            pskin(k, 0.10, 0.196, 4, 0.026, 50 + i, 0.25, dark=0.4)
        for j in range(9):
            c = a + (j + 0.5) * T / 9
            w = T / 9
            f = lambda r, u: (X + r * math.cos(c + u * w), Y + r * math.sin(c + u * w))
            p = smooth([f(0.128, -0.50), f(0.170, -0.46), f(0.208, -0.22), f(0.228, 0.28), f(0.226, 0.72), f(0.190, 0.78), f(0.155, 0.66), f(0.128, 0.52)], 0.9)
            k.plate(p, (IVORY, BRONZE, BONE)[j % 3], 0.030, 0.016, z=0.040 + 0.006 * (j % 2), gloss=0.6)
            k.stroke(p, BRONZE, 0.0090, 1.0, clip=p)
            k.stroke(p, UMBER, 0.0036, 0.9, clip=p)
            for r in (0.150, 0.168, 0.186, 0.203):
                k.groove(lines([[f(r - 0.012 * abs(u) * 2, u) for u in (-0.5, -0.25, 0, 0.25, 0.5)]]), 0.0022, 0.0014, 0.3, clip=p)
            for u in (-0.16, 0, 0.16):
                x, y = f(0.178, u + 0.12)
                b.disc(x, y, 0.0075, 0.002, BLACK, 14, 0)
                b.lights.append(([(x + 0.0056 * math.cos(m * T / 12), y + 0.0056 * math.sin(m * T / 12)) for m in range(12)], hexc(rnd.choice(WINS)), rnd.uniform(0.5, 1)))
            b.lamp(*f(0.219, 0.50), 0.0070, HOT)
        b.flush(k)
        with k.at(X, Y, a + T / 4):
            deck = circ(0, 0, 0.124)
            k.plate(deck, SOOT, 0, 0.003, z=0.046, gloss=0.35, wear=0.4)
            k.groove(group(*[lambda c, m=m: [(c.move_to if j == 0 else c.line_to)(*q) for j, q in enumerate(spiral(0.03, 0.122, m * T / 18, m * T / 18 + 0.9, 12))] for m in range(18)]), 0.0024, 0.0016, 0.45)
            k.stroke(circ(0, 0, 0.108), BONE, 0.0060)
            k.fill(mark(0.090), BONE, 0.9)
            glowline(k, circ(0, 0, 0.1175), AMB, 0.0040, 0.9)
        wisp(b, X, Y, a + (0.6, 2.4, -0.9)[i], (0.190, 0.160, 0.205)[i], 0.010)
        b.flush(k)
    # small bulbs around the core
    for i in range(3):
        a = i * T / 3 - T / 4 + 0.62
        for r, d, g, col in ((0.330, 0.0, 0.070, IVORY), (0.435, 0.10, 0.050, BRONZE), (0.505, 0.18, 0.035, BONE)):
            x, y = pol(r, a + d)
            b.tube(*pol(0.22, a), x, y, 0.024, UMBER, 0.01)
        b.flush(k, 0.02)
        for r, d, g, col in ((0.330, 0.0, 0.070, IVORY), (0.435, 0.10, 0.050, BRONZE), (0.505, 0.18, 0.035, BONE)):
            x, y = pol(r, a + d)
            k.plate(circ(x, y, g * 1.10), UMBER, 0.02, 0.008, z=0.02)
            p = circ(x, y, g)
            k.plate(p, col, g * 0.8, prof=dome(x, y, g * 1.02), z=0.03, gloss=0.65)
            k.groove(group(*[lambda c, m=m: [(c.move_to if j == 0 else c.line_to)(x + q[0], y + q[1]) for j, q in enumerate(spiral(g * 0.2, g, m * T / 8, m * T / 8 + 1.0, 10))] for m in range(8)]), 0.0026, 0.002, 0.4)
            k.plate(circ(x, y, g * 0.22), SOOT, 0.004, 0.003, wear=0)
            glowfill(k, circ(x, y, g * 0.13), AMB)
            for m in range(8):
                b.lamp(*[p_ + q for p_, q in zip((x, y), pol(g * 1.05, m * T / 8))], 0.006, AMB, 0.9)
        b.flush(k)
    # core
    k.plate(circ(0, 0, 0.250), UMBER, 0.060, 0.022, z=0.02, gloss=0.5)
    pskin(k, 0.15, 0.250, 5, 0.026, 33, 0.25, dark=0.4)
    for i in range(12):
        c, w = i * T / 12, T / 12
        f = lambda r, u: pol(r, c + u * w)
        p = smooth([f(0.180, -0.50), f(0.220, -0.44), f(0.250, -0.15), f(0.262, 0.45), f(0.244, 0.72), f(0.212, 0.68), f(0.180, 0.50)], 0.9)
        k.plate(p, IVORY if i % 3 else BRONZE, 0.022, 0.014, z=0.076 + 0.003 * (i % 2), gloss=0.6)
        k.stroke(p, UMBER, 0.0040, 0.9, clip=p)
        k.groove(lines([[f(r, u) for u in (-0.5, 0, 0.5)] for r in (0.205, 0.224, 0.240)]), 0.0020, 0.0014, 0.3, clip=p)
        for u in (-0.17, 0.17):
            b.lamp(*f(0.228, u), 0.0125, rnd.choice(WINS), rnd.uniform(0.6, 1), 0.0075, c + T / 4)
    b.flush(k)
    dock(k, 0.130, rnd, 14)


def refinery(k):
    """Works, 2 km: vessels placed like seeds in a flower head, fed by branching veins."""
    rnd = random.Random(51)
    b = Batch(rnd)
    N = 11
    # outer hoop and curved carriers
    for s in (1, -1):
        for i in range(N * 2):
            a = i * T / (2 * N)
            pts = spiral(0.20, 0.900, a, a + s * 0.95, 26)
            for u, v in zip(pts, pts[1:]):
                b.tube(*u, *v, 0.011 if s > 0 else 0.008, UMBER if s > 0 else SOOT, 0.0)
    b.flush(k, 0.0)
    for r, w, col in ((0.900, 0.030, UMBER), (0.900, 0.014, SAND), (0.620, 0.012, UMBER)):
        k.plate(circ(0, 0, r), col, 0.022, w * 0.4, z=0.006 if col == UMBER else None, stroke=w, gloss=0.55)
    for i in range(132):
        if i % 6:
            b.lamp(*pol(0.900, i * T / 132), 0.0034, AMB, 0.8)
    # gills: heat shed along the hoop, in groups
    for i in range(N * 12):
        if i % 12 < 9:
            a = i * T / (N * 12)
            L = 0.052 * math.sin(math.pi * (i % 12 + 0.8) / 9.6) + 0.030
            with b.at(rot=a + T / 4):
                b.poly([(-0.0135, -0.908), (0.0135, -0.908), (0.0175, -0.908 - L * 0.8), (0.008, -0.912 - L), (-0.010, -0.908 - L * 0.85)], 0.016, "#a5502c" if i % 12 in (4, 5) else "#8a5233", 0.12)
                b.line(0, -0.905, 0, -0.900 - L * 0.9, 0.004, 0.022, SAND)
    b.flush(k, 0.004)
    for i in range(N):  # loading stems with ships
        a = (i + 0.875) * T / N
        if i % 2 == 0:
            b.tube(*pol(0.90, a), *pol(0.975, a), 0.012, BRONZE, 0.01)
            b.disc(*pol(0.975, a), 0.011, 0.024, SAND)
            b.lamp(*pol(0.975, a), 0.0055, "#ff7a3a")
    b.flush(k, 0.004)
    # vessels by the golden angle, larger outward
    g = math.pi * (3 - math.sqrt(5))
    seeds = []
    for i in range(9, 92):
        r = 0.0905 * math.sqrt(i + 0.4)
        x, y = pol(r, i * g)
        s = 0.0400 + 0.034 * (r / 0.88)
        if 0.255 < r < 0.862:
            seeds.append((i, x, y, r, s))
    for i, x, y, r, s in seeds:  # veins toward the parent seed on the same spiral
        q = [p for p in seeds if p[0] in (i - 8, i - 13)]
        for _, u, v, _, _ in q:
            m = ((x + u) / 2 + (y - v) * 0.10, (y + v) / 2 - (x - u) * 0.10)
            b.pipe([(x, y), m, (u, v)], 0.0085, rnd.choice((SAND, "#a5764a", BRONZE)), 0.014, joints=False)
        for _ in range(9):
            w = rnd.random() * T
            pod(b, *[p + t for p, t in zip((x, y), pol(s * rnd.uniform(1.10, 1.42), w))], rnd.uniform(0.005, 0.010), PODS + [SAND], (0.006, 0.024), 0.6)
    b.flush(k, 0.008)
    for i, x, y, r, s in seeds:
        kind = i % 5
        k.plate(circ(x, y, s * 1.10), SOOT, 0.016, 0.006, z=0.012, gloss=0.4)
        if kind == 3:  # open crucible
            k.plate(circ(x, y, s), BRONZE, 0.050, s * 0.35, z=0.03, gloss=0.6)
            k.plate(circ(x, y, s * 0.66), BLACK, -0.030, 0.004, wear=0)
            glowfill(k, circ(x, y, s * 0.60), "#ff5a14", 0.9, 0.85)
            nz = Batch(rnd)
            for _ in range(26):
                t = pol(s * 0.52 * math.sqrt(rnd.random()), rnd.random() * T)
                nz.lamp(x + t[0], y + t[1], rnd.uniform(0.004, 0.011), rnd.choice(("#ffb44a", "#ffd98a", "#ff8a2a")), rnd.uniform(0.3, 0.8), rnd.uniform(0.003, 0.008), rnd.random() * T)
            nz.flush(k)
            for m in range(6):
                q = m * T / 6 + i
                b.line(x + s * 0.92 * math.cos(q), y + s * 0.92 * math.sin(q), x + s * 0.50 * math.cos(q + 0.5), y + s * 0.50 * math.sin(q + 0.5), s * 0.12, 0.010, IVORY)
        else:
            col = (IVORY, "#a5764a", BONE, None, BRONZE)[kind]
            p = circ(x, y, s)
            k.plate(p, col, s * 0.92, prof=dome(x, y, s * 1.015), z=0.024, gloss=0.65, wear=0.7)
            n = 7 if kind == 0 else 5
            for m in range(n):  # turned seams
                c0 = m * T / n + i
                k.groove(lines([[(x + q[0], y + q[1]) for q in spiral(s * 0.22, s, c0, c0 + 1.1, 9)]]), 0.0018, 0.0014, 0.38)
            k.plate(circ(x, y, s * 0.24), UMBER, 0.006, 0.003)
            b.disc(x, y, s * 0.13, 0.004, BLACK, 14, 0)
            if kind in (0, 4):
                b.lamp(x, y, s * 0.16, HOT)
            for m in range(10):
                if rnd.random() < 0.7:
                    b.lamp(*[p_ + q for p_, q in zip((x, y), pol(s * 1.05, m * T / 10 + i))], 0.0032, rnd.choice(WINS), 0.9)
        b.flush(k)
    # centre: lit landing cup
    k.plate(circ(0, 0, 0.225), BRONZE, 0.050, 0.020, z=0.03, gloss=0.5)
    pskin(k, 0.13, 0.225, 6, 0.017, 34, 0.25, dark=0.4)
    for i in range(21):
        c, w = i * T / 21, T / 21
        p = smooth([pol(0.150, c), pol(0.150, c + w), pol(0.190, c + w * 1.42), pol(0.216, c + w * 1.25), pol(0.194, c + w * 0.40)], 0.9)
        k.plate(p, IVORY if i % 3 else SAND, 0.012, 0.006, z=0.078 + 0.002 * (i % 2), gloss=0.6)
        k.stroke(p, UMBER, 0.0024, 0.8, clip=p)
        b.lamp(*pol(0.207, c + w * 1.16), 0.0040, HOT)
    k.plate(circ(0, 0, 0.146), SOOT, 0, 0.003, z=0.076, gloss=0.35, wear=0.4)
    k.groove(group(*[lambda c, m=m: [(c.move_to if j == 0 else c.line_to)(*q) for j, q in enumerate(spiral(0.03, 0.145, m * T / 24, m * T / 24 + 1.0, 12))] for m in range(24)]), 0.0016, 0.0012, 0.4)
    k.stroke(circ(0, 0, 0.104), BONE, 0.0044)
    glowfill(k, mark(0.082), AMB, 0.95)
    glowline(k, circ(0, 0, 0.1290), AMB, 0.0050, 1.0)
    for i in range(28):
        b.lamp(*pol(0.1165, i * T / 28), 0.0044, HOT)
    b.flush(k)
