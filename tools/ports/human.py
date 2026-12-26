"""Terran Concord stations: white and grey plates, teal lights, everything in plain sight and bolted on."""
from portkit import *

PLATE, LIGHT, GREY, MID, DARK, DEEP = "#dfe2e1", "#bfc5c7", "#979ea3", "#737b81", "#4a5157", "#2a3036"
ORANGE, YELLOW, GOLD = "#d9782a", "#d9a430", "#a8925f"
ROOFS = [LIGHT, "#d0d3d1", GREY, "#a9afb2", "#b9b2a4", "#8b9399", "#cfc9bb"]
WINS = [WARM, WARM, WARM, COOL, "#ffc56e", TEAL]
SHIP = (GREY, PLATE)


def dock(k, z, rnd, r=0.12):
    """Docking well: collar with traffic marks, stepped shaft with lit galleries, deck with the approach cross."""
    s = r / 0.12
    k.plate(circ(0, 0, 0.200 * s), GREY, 0.02, 0.010, z=z - 0.015, gloss=0.4)
    pskin(k, 0.12 * s, 0.20 * s, 3, 0.022, 71, 0.16, dark=0.35)
    k.plate(ring(0, 0, 0.176 * s, 0.124 * s), LIGHT, 0.020, 0.006, z=z, gloss=0.45)
    pskin(k, 0.124 * s, 0.176 * s, [0.124 * s, 0.140 * s, 0.158 * s, 0.176 * s], 0.026, 72, 0.12, dark=0.38, regular=True)
    k.paint(lambda c: [(sector(0.127 * s, 0.137 * s, i * T / 48, (i + 0.5) * T / 48)(c), c.set_source_rgb(*hexc(ORANGE)), c.fill()) for i in range(48)])
    # shaft
    for i, (q, col) in enumerate(((0.1200, "#59626a"), (0.1080, "#474f57"), (0.0960, "#384047"), (0.0850, "#2b3239"))):
        k.plate(circ(0, 0, q * s), col, 0.0, 0, z=z - 0.022 * (i + 1), wear=0.2, gloss=0.2)
        pskin(k, (q - 0.012) * s, q * s, 1, 0.012, 80 + i, 0.22, dark=0.4)
    b = Batch(rnd)
    for i in range(72):  # galleries
        a = i * T / 72
        for q, col in ((0.1145, COOL), (0.1025, WARM), (0.0905, WARM)):
            if rnd.random() < 0.72:
                b.lamp(*pol(q * s, a), 0.0052 * s, col, rnd.uniform(0.5, 1), 0.0026 * s, a + T / 4)
    for i in range(12):  # clamps and small craft on the ledges
        x, y = pol(0.103 * s, (i + 0.5) * T / 12)
        b.rect(x, y, 0.010 * s, 0.018 * s, 0.012, LIGHT, (i + 0.5) * T / 12 + T / 4)
    b.flush(k)
    deck = circ(0, 0, 0.074 * s)
    k.plate(deck, "#20272e", 0.0, 0, z=z - 0.105, wear=0.1, gloss=0.3)
    skin(k, deck, (-0.08 * s, -0.08 * s, 0.08 * s, 0.08 * s), 0.016 * s, 5, 0.25, dark=0.5)
    glowline(k, circ(0, 0, 0.056 * s), TEAL, 0.0052 * s, 1.0)
    glowline(k, circ(0, 0, 0.0655 * s), TEAL, 0.0016 * s, 0.6)
    glowfill(k, group(rrect(0, 0, 0.0085 * s, 0.070 * s), rrect(0, 0, 0.070 * s, 0.0085 * s)), TEAL, 1.0)
    glowline(k, circ(0, 0, 0.1215 * s), "#a8f4ec", 0.0026 * s, 0.8)
    b = Batch(rnd)
    for i in range(36):
        x, y = pol(0.149 * s, i * T / 36)
        b.lamp(x, y, 0.0048 * s, "#eafffb" if i % 9 else (GREEN if i < 18 else RED), 1.0)
    for i in range(12):  # cranes on the collar
        with b.at(rot=i * T / 12 + 0.13):
            b.rect(0.167 * s, 0, 0.013 * s, 0.012 * s, 0.012, MID)
            b.line(0.167 * s, 0, 0.143 * s, 0.010 * s, 0.0028, 0.020, YELLOW)
    b.flush(k)


def garden(X, Y, b, k, seed=5, cell=0.03, water=0.36):
    """Fields, woods, water and paths under glass."""
    n = fbm(k.S, k.S, max(k.px(cell), 2), seed, 5)[b]
    m = fbm(k.S, k.S, max(k.px(cell * 0.25), 2), seed + 1, 3)[b]
    g = to_linear(np.array([[0.20, 0.34, 0.16], [0.40, 0.52, 0.24], [0.62, 0.60, 0.36], [0.16, 0.36, 0.44]], np.float32))
    t = smoothstep(0.42, 0.62, n)[..., None]
    col = g[0] * (1 - t) + g[1] * t
    d = smoothstep(0.62, 0.68, n)[..., None]
    col = col * (1 - d) + g[2] * d
    w = smoothstep(water + 0.015, water, n)[..., None]
    return (col * (0.55 + 0.9 * m[..., None])) * (1 - w) + g[3] * w


def ring_(k):
    """Rotating habitat, 4 km across: one pixel is four metres."""
    rnd = random.Random(3)
    R0, R1 = 0.700, 0.900
    b = Batch(rnd)
    # fine lattice that carries the arrays between the spokes
    for i in range(8):
        a = (i + 0.5) * T / 8
        with b.at(rot=a + T / 4):
            b.truss(0, -0.27, 0, -0.71, 0.022, MID, 0.012, 0.018)
            for r in (0.47, 0.545, 0.62):
                w = 0.060 + (r - 0.47) * 0.5
                for s in (-1, 1):
                    solar(b, s * (w / 2 + 0.017), -r, w, 0.062, int(w / 0.007), 9)
                b.rect(0, -r, 0.034, 0.010, 0.014, LIGHT)
    for i in range(8):  # stays
        a = i * T / 8
        for s in (-1, 1):
            b.line(*pol(0.30, a + s * 0.10), *pol(0.71, a + s * 0.33), 0.7 * PX, 0.004, GREY)
            b.line(*pol(0.43, a + s * 0.03), *pol(0.71, a + s * 0.20), 0.7 * PX, 0.004, GREY)
    b.flush(k, 0.0)
    # inner harbour: a lattice ring with piers and moored freighters
    for i in range(96):
        a, c = i * T / 96, (i + 1) * T / 96
        b.line(*pol(0.372, a), *pol(0.402, c), 0.8 * PX, 0.008, MID)
        b.line(*pol(0.402, a), *pol(0.372, c), 0.8 * PX, 0.008, MID)
        b.line(*pol(0.372, a), *pol(0.402, a), 0.9 * PX, 0.010, GREY)
    b.flush(k, 0.02)
    for r in (0.371, 0.403):
        k.plate(circ(0, 0, r), LIGHT, 0.012, 0.001, z=0.02, stroke=0.006, gloss=0.5)
    for i in range(16):
        a = (i + 0.5) * T / 16
        with b.at(rot=a + T / 4):
            b.rect(0, -0.387, 0.030, 0.040, 0.020, LIGHT)
            windows(b, 0, -0.387, 0.028, 0.034, 0.006, WINS, 0.6)
            if i % 2 == 0:
                b.line(0, -0.40, 0, -0.455, 0.007, 0.014, GREY)
                b.rect(0, -0.455, 0.020, 0.008, 0.018, YELLOW)
                for s in (-1, 1):
                    if rnd.random() < 0.8:
                        vessel(b, s * 0.021, -0.438 + rnd.uniform(-0.006, 0.006), 0 if s > 0 else T / 2, rnd.uniform(0.052, 0.068), SHIP, rnd.choice(("freighter", "freighter", "liner")))
                b.lamp(0, -0.461, 0.004, RED)
    b.flush(k, 0.02)
    # spokes: pressurised trunk with lifts on both sides
    for i in range(8):
        big = i % 2 == 0
        with k.at(rot=i * T / 8 + T / 4):
            w = 0.052 if big else 0.030
            p = rrect(0, -0.46, w, 0.56, 0.002)
            k.plate(p, LIGHT if big else GREY, w * 0.5, prof=cyl(0, w * 0.52, 0.2), z=0.03, gloss=0.45)
            skin(k, p, (-w / 2, -0.75, w / 2, -0.18), 0.018, 20 + i, 0.18, dark=0.35)
            with b.at(rot=i * T / 8 + T / 4):
                for s in (-1, 1):
                    b.truss(s * (w / 2 + 0.008), -0.24, s * (w / 2 + 0.008), -0.72, 0.010, GREY, 0.03, 0.010, 0.13)
                for j in range(30):
                    y = -0.235 - j * 0.0158
                    if j % 6 == 3:
                        b.rect(0, y, w * 1.12, 0.007, 0.007, PLATE)
                        b.rect(0, y, w * 1.12, 0.0022, 0.0085, ORANGE)
                    elif j % 3 != 2:
                        windows(b, 0, y, w * 0.7, 0.010, 0.0056, WINS, 0.55)
                    elif big:
                        b.rect(rnd.uniform(-0.01, 0.01), y, 0.014, 0.008, 0.006, MID)
                for q in (0.33, 0.52, 0.63):
                    b.rect(rnd.choice((-1, 1)) * (w / 2 + 0.008), -q - rnd.uniform(0, 0.05), 0.013, 0.018, 0.045, PLATE)  # lift cars
            b.flush(k)
    # outer flank: radiator fans, thrusters and freight cranes make the outline
    for i in range(32):
        with b.at(rot=(i + 0.5) * T / 32 + T / 4):
            if i % 4 in (0, 1):
                for j in range(5):
                    radiator(b, (j - 2) * 0.031, -0.935, 0.026, 0.070, 14, 0, "#d3d7d8", 0.006)
                b.rect(0, -0.905, 0.165, 0.010, 0.02, MID)
            elif i % 4 == 2:
                for s in (-0.05, 0.05):
                    b.truss(s, -0.89, s, -0.965, 0.013, GREY, 0.016, 0.012)
                b.rect(0, -0.968, 0.135, 0.010, 0.022, YELLOW)
                containers(b, 0, -0.928, 7, 4, 0.0115, 0.013, 0, 0.75)
                for s in (-0.066, 0.066):
                    b.lamp(s, -0.968, 0.004, RED if s < 0 else GREEN)
            else:
                b.rect(0, -0.915, 0.060, 0.040, 0.025, GREY)
                b.rect(0, -0.925, 0.040, 0.030, 0.032, LIGHT)
                for s in (-0.036, 0.036):
                    b.tube(s, -0.90, s, -0.955, 0.016, "#c9b98f")
                    b.disc(s, -0.958, 0.007, 0.012, DARK)
                b.truss(0, -0.935, 0, -0.985, 0.009, LIGHT, 0.012, 0.009)
                b.lamp(0, -0.983, 0.0045, RED)
    b.flush(k, 0.02)
    # torus
    RM, HW = (R0 + R1) / 2, (R1 - R0) / 2
    body = ring(0, 0, R1, R0)
    k.plate(body, LIGHT, 0.085, prof=torus(RM, HW * 1.01, 0.55), z=0.02, gloss=0.4)
    pskin(k, R0, R1, [R0, 0.712, 0.724, 0.742, 0.790, 0.800, 0.808, 0.862, 0.874, 0.888, R1], 0.024, 30, 0.16, dark=0.32)
    for q in (0.7155, 0.8685):
        k.stroke(circ(0, 0, q), ORANGE, 0.0040)
    # park under glass
    glass = ring(0, 0, 0.790, 0.742)
    k.plate(glass, "#24352a", -0.010, 0.002, wear=0, gloss=0.85)
    k.tex(glass, lambda X, Y, w: garden(X, Y, w, k))
    k.paint(lambda c: [(circ(*pol(rnd.uniform(0.745, 0.787), rnd.random() * T), rnd.uniform(0.0015, 0.0042))(c),
                        c.set_source_rgba(*hexc(rnd.choice(("#2c4d28", "#3b6430", "#55803d", "#24452c"))), 0.9), c.fill()) for _ in range(1500)], glass)
    k.stroke(circ(0, 0, 0.766), "#d8cda8", 0.0022, 0.8)
    for i in range(260):
        x, y = pol(rnd.uniform(0.745, 0.787), rnd.random() * T)
        b.lamp(x, y, 1.0 * PX, WARM, rnd.uniform(0.3, 0.9))
    b.flush(k)
    k.plate(lines([[pol(0.742, i * T / 288), pol(0.790, i * T / 288)] for i in range(288)]), "#c2c8ca", 0.006, 0, stroke=0.7 * PX, gloss=0.6)
    for r in (0.754, 0.766, 0.778):
        k.plate(circ(0, 0, r), "#c2c8ca", 0.006, 0, stroke=0.6 * PX, gloss=0.6)
    k.paint(lambda c: [(sector(0.742, 0.790, a, a + 0.05)(c), c.set_source_rgba(0.80, 0.92, 1.0, 0.16), c.fill()) for a in (i * T / 24 + 0.03 for i in range(24)) if rnd.random() < 0.5])
    # the city on the torus: inner terrace and outer terrace
    for r0, r1 in ((0.726, 0.740), (0.8105, 0.8605)):
        k.plate(ring(0, 0, r1, r0), DARK, -0.006, 0.001, wear=0.2, gloss=0.2)
    glowline(k, circ(0, 0, 0.8355), "#ffc978", 0.0018, 0.5)
    for i in range(24):
        a0, a1 = i * T / 24 + 0.012, (i + 1) * T / 24 - 0.012
        town(b, 0.811, 0.860, a0, a1, 0.0160, ROOFS, WINS, (0.006, 0.030), 0.9, 0.42)
        town(b, 0.726, 0.740, a0, a1, 0.0135, ROOFS, WINS, (0.004, 0.012), 0.92, 0.4)
    b.flush(k, gloss=0.3)
    greeble(b, [(*pol(rnd.choice((0.706, 0.718, 0.796, 0.804, 0.868, 0.880, 0.892)), a), a + T / 4) for a in (rnd.random() * T for _ in range(620))], 0.0085, [GREY, PLATE, MID, "#cfc9bb"])
    for i in range(720):
        a = i * T / 720
        for q, lit in ((0.8810, 0.7), (0.8945, 0.5), (0.7065, 0.6)):
            if rnd.random() < lit and i % 30 not in (0, 29):
                b.lamp(*pol(q, a), 0.0042, rnd.choice(WINS), rnd.uniform(0.35, 1), 0.0021, a + T / 4)
    b.flush(k)
    # bulkheads, and the heavy joints where the spokes land
    for i in range(24):
        big = i % 3 == 0
        with k.at(rot=i * T / 24 + T / 4):
            w = 0.074 if big else 0.014
            p = rrect(0, -RM, w, 2 * HW + 0.010, 0.006)
            k.plate(p, PLATE if big else LIGHT, 0.016 if big else 0.010, 0.004, z=0.112, gloss=0.45)
            if big:
                skin(k, p, (-w / 2, -R1 - 0.01, w / 2, -R0 + 0.01), 0.020, 60 + i, 0.14, dark=0.4)
                k.plate(rrect(0, -RM - 0.01, w * 0.62, 0.115, 0.006), LIGHT, 0.014, 0.004)
        with b.at(rot=i * T / 24 + T / 4):
            if big:
                for y in (-0.72, -0.875):
                    b.rect(0, y, w * 0.96, 0.0045, 0.002, ORANGE)
                town_box(b, 0, -RM - 0.01, w * 0.56, 0.105, 0.013)
                pad(b, 0, -0.735, 0.0125, MID, PLATE, TEAL, 0.004)
                for s in (-1, 1):
                    b.lamp(s * w * 0.42, -0.905, 0.0045, RED if s < 0 else GREEN)
            else:
                for q in np.linspace(R0 + 0.012, R1 - 0.012, 7):
                    b.rect(0, -q, 0.008, 0.010, 0.004, rnd.choice((GREY, MID)))
                b.lamp(0, -RM, 0.0035, TEAL)
        b.flush(k)
    # hub
    k.plate(ngon(0, 0, 0.292, 16, T / 32, 0.01), GREY, 0.05, 0.012, z=0.03, gloss=0.4)
    pskin(k, 0.18, 0.292, 5, 0.026, 31, 0.2, dark=0.35)
    k.plate(ring(0, 0, 0.272, 0.222), DARK, -0.004, 0.001, wear=0.2, gloss=0.2)
    town(b, 0.223, 0.271, 0, T, 0.0165, ROOFS, WINS, (0.008, 0.034), 0.9, 0.45)
    for i in range(8):
        with b.at(rot=(i + 0.5) * T / 8 + T / 4):
            b.rect(0, -0.247, 0.058, 0.050, 0.006, MID)
            pad(b, 0, -0.247, 0.020, MID, PLATE, TEAL, 0.012, 10)
            if i % 3 != 2:
                vessel(b, 0, -0.247, rnd.random() * T, 0.022, SHIP, "dart", base=0.013)
    b.flush(k)
    glowline(k, circ(0, 0, 0.2175), TEAL, 0.0024, 0.9)
    glowline(k, circ(0, 0, 0.2835), TEAL, 0.0018, 0.6)
    k.plate(circ(0, 0, 0.213), LIGHT, 0.02, 0.008, gloss=0.4)
    dock(k, 0.125, rnd)


def town_box(b, x, y, w, d, lot, cols=ROOFS, wins=WINS, height=(0.004, 0.018), lit=0.45):
    """Grid of buildings in a box."""
    nx, ny = max(int(w / lot), 1), max(int(d / lot), 1)
    for i in range(nx):
        for j in range(ny):
            if b.rnd.random() < 0.9:
                house(b, x + (i + 0.5 - nx / 2) * w / nx, y + (j + 0.5 - ny / 2) * d / ny, w / nx * b.rnd.uniform(0.6, 0.85),
                      d / ny * b.rnd.uniform(0.6, 0.85), b.rnd.uniform(*height), cols, wins, 0, lit)


def freight_pier(b, L, rnd):
    """Pier along -y from 0 to L with container yards and gantry cranes."""
    b.truss(-0.034, 0, -0.034, -L, 0.012, GREY, 0.014, 0.012)
    b.truss(0.034, 0, 0.034, -L, 0.012, GREY, 0.014, 0.012)
    b.rect(0, -L / 2, 0.056, L, 0.012, MID)
    n = int(L / 0.052)
    for i in range(n):
        y = -(i + 0.55) * L / n
        b.rect(0, y - 0.024, 0.056, 0.0016, 0.0126, YELLOW, vary=0)
        with b.at(0, y):
            for q in range(5):
                for j in range(4):
                    if rnd.random() < 0.85:
                        b.rect((q - 2) * 0.0098, (j - 1.5) * 0.0105, 0.0084, 0.0088, 0.013 + 0.005 * rnd.randint(1, 4), rnd.choice(BOXES), vary=0.18)
        if i % 2 == 1:  # gantry crane across the yard and out over the ships
            yy = y - 0.026
            b.truss(-0.095, yy, 0.095, yy, 0.009, YELLOW, 0.012, 0.009, 0.16, base=0.034)
            b.rect(rnd.uniform(-0.06, 0.06), yy, 0.012, 0.013, 0.050, ORANGE)
            b.lamp(-0.095, yy, 0.0035, RED)
            b.lamp(0.095, yy, 0.0035, RED)


def ship_pier(b, L, rnd):
    """Pier with closed boarding fingers and moored ships."""
    b.rect(0, -L / 2, 0.034, L, 0.024, LIGHT)
    b.rect(0, -L / 2, 0.022, L, 0.029, PLATE)
    windows(b, 0, -L / 2, 0.030, L, 0.0058, WINS, 0.45)
    n = 3
    for i in range(n):
        y = -(i + 0.62) * L / n
        for s in (-1, 1):
            b.rect(s * 0.040, y, 0.050, 0.011, 0.020, LIGHT)
            b.rect(s * 0.040, y + 0.030, 0.050, 0.004, 0.012, YELLOW)
            b.rect(s * 0.062, y, 0.009, 0.020, 0.024, GREY)
            for q in range(4):
                b.lamp(s * (0.026 + q * 0.009), y, 0.0032, COOL, 0.8)
            if rnd.random() < 0.88:
                kind = rnd.choice(("freighter", "freighter", "liner"))
                vessel(b, s * 0.085, y + rnd.uniform(-0.008, 0.008), rnd.choice((0, T / 2)), rnd.uniform(0.080, 0.104), SHIP, kind, base=0.006)
    b.rect(0, -L, 0.090, 0.024, 0.030, GREY)
    b.rect(0, -L, 0.070, 0.016, 0.038, PLATE)
    for s in (-1, 1):
        b.lamp(s * 0.042, -L - 0.006, 0.005, RED if s < 0 else GREEN)
        b.lamp(s * 0.015, -L - 0.009, 0.012, TEAL, 0.9, 0.0026)


def cylinder(k):
    """Trade port, 3 km: the end cap of a long drum, piers all around it."""
    rnd = random.Random(8)
    b = Batch(rnd)
    for i in range(6):
        with b.at(rot=(i + 0.5) * T / 6 + T / 4):
            b.truss(0, -0.55, 0, -0.90, 0.026, GREY, 0.014, 0.020)
            if i % 2:
                for r in range(4):
                    for s in (-1, 1):
                        radiator(b, s * (0.088 + r * 0.012), -0.665 - r * 0.066, 0.130 + r * 0.024, 0.056, 9, 0, "#d3d7d8", 0.008)
            else:
                for r in range(4):
                    for s in (-1, 1):
                        w = 0.130 + r * 0.024
                        solar(b, s * (0.022 + w / 2), -0.665 - r * 0.066, w, 0.056, int(w / 0.0075), 7)
            for r in range(5):
                b.rect(0, -0.632 - r * 0.066, 0.040, 0.010, 0.018, LIGHT)
            b.lamp(0, -0.905, 0.005, RED)
            b.rect(0, -0.905, 0.030, 0.010, 0.012, MID)
    b.flush(k, 0.0)
    for i in range(6):
        with b.at(rot=i * T / 6 + T / 4):
            with b.at(0, -0.585):
                (ship_pier if i % 2 == 0 else freight_pier)(b, 0.385, rnd)
        b.flush(k, 0.02)
    # drum
    R = 0.625
    k.plate(ngon(0, 0, R, 36), MID, 0.05, 0.008, z=0.0)
    pskin(k, 0.55, R, 3, 0.03, 1, 0.2, dark=0.4)
    k.plate(ngon(0, 0, 0.606, 36), LIGHT, 0.014, 0.006)
    pskin(k, 0.40, 0.606, [0.40, 0.44, 0.47, 0.505, 0.55, 0.578, 0.592, 0.606], 0.028, 2, 0.16, dark=0.35)
    # outer terrace: halls of the harbour with big roofs, one ward per 15 degrees
    k.plate(ring(0, 0, 0.590, 0.492), DARK, -0.006, 0.001, wear=0.2, gloss=0.2)
    for i in range(24):
        a = (i + 0.5) * T / 24
        with b.at(rot=a + T / 4):
            kind = i % 4
            if kind == 0:
                pad(b, 0, -0.541, 0.040, MID, PLATE, TEAL, 0.012, 16)
                vessel(b, 0, -0.541, rnd.random() * T, 0.050, SHIP, rnd.choice(("dart", "liner")), base=0.014)
                town_box(b, -0.056, -0.541, 0.020, 0.09, 0.013, lit=0.4)
                town_box(b, 0.056, -0.541, 0.020, 0.09, 0.013, lit=0.4)
            elif kind == 2:  # vaulted hall
                for q in range(5):
                    x = (q - 2) * 0.0225
                    b.tube(x, -0.500, x, -0.584, 0.021, rnd.choice((LIGHT, PLATE, "#b9b2a4")), 0.012)
                    for j in range(7):
                        b.rect(x, -0.506 - j * 0.012, 0.0215, 0.0016, 0.0265, GREY, vary=0)
                    b.lamp(x, -0.5865, 0.012, WARM, 0.7, 0.002)
                b.rect(0, -0.542, 0.118, 0.007, 0.030, ORANGE)
            else:
                for q in range(2):
                    town_box(b, 0, -0.518 - q * 0.047, 0.118, 0.040, 0.0150, lit=0.42, height=(0.010, 0.042))
        for j in range(9):
            b.lamp(*pol(0.4935 + j * 0.012, i * T / 24), 0.0022, "#ffc978", 0.8)
    b.flush(k, gloss=0.3)
    k.stroke(circ(0, 0, 0.5985), ORANGE, 0.0036)
    for i in range(480):
        if rnd.random() < 0.7:
            b.lamp(*pol(0.6155, i * T / 480), 0.0048, rnd.choice(WINS), rnd.uniform(0.35, 1), 0.0022, i * T / 480 + T / 4)
    # middle terrace: canal of light, housing, garden domes
    k.plate(circ(0, 0, 0.474), GREY, 0.022, 0.008)
    pskin(k, 0.27, 0.474, [0.27, 0.30, 0.33, 0.366, 0.44, 0.458, 0.474], 0.024, 3, 0.16, dark=0.35)
    k.plate(ring(0, 0, 0.452, 0.346), DARK, -0.004, 0.001, wear=0.2, gloss=0.2)
    glowline(k, circ(0, 0, 0.466), TEAL, 0.0024, 0.85)
    for i in range(12):
        a = i * T / 12
        town(b, 0.349, 0.450, a + 0.02, a + T / 12 - 0.02, 0.0168, ROOFS, WINS, (0.008, 0.046), 0.92, 0.45)
        for j in range(12):
            b.lamp(*pol(0.350 + j * 0.0088, a), 0.0024, "#ffc978", 0.9)
    b.flush(k, gloss=0.3)
    for i in range(6):
        x, y = pol(0.400, (i + 0.5) * T / 6)
        k.plate(circ(x, y, 0.047), LIGHT, 0.020, 0.004, z=0.088)
        g = circ(x, y, 0.041)
        k.plate(g, "#22382a", 0.018, prof=dome(x, y, 0.043), gloss=0.9, wear=0)
        k.tex(g, lambda X, Y, w: garden(X, Y, w, k, 9, 0.022, 0.40))
        with k.at(x, y):
            k.plate(group(lines([[(0, 0), pol(0.041, j * T / 12)] for j in range(12)]), circ(0, 0, 0.0145), circ(0, 0, 0.028)), "#cdd3d5", 0.003, 0, stroke=0.75 * PX, gloss=0.6)
        k.paint(lambda c: (g(c), c.set_source(_sheen(x, y, 0.041)), c.fill()))
        for j in range(20):
            b.lamp(*[p + q for p, q in zip((x, y), pol(0.0442, j * T / 20))], 0.0024, WARM, 0.8)
    b.flush(k)
    # inner terrace: control towers and ducts
    k.plate(circ(0, 0, 0.322), LIGHT, 0.030, 0.008)
    pskin(k, 0.20, 0.322, [0.20, 0.225, 0.262, 0.300, 0.312, 0.322], 0.022, 4, 0.16, dark=0.35)
    k.stroke(circ(0, 0, 0.3055), ORANGE, 0.0034)
    for i in range(24):
        with b.at(rot=(i + 0.5) * T / 24 + T / 4):
            if i % 3 == 0:
                b.rect(0, -0.272, 0.036, 0.040, 0.026, PLATE)
                b.rect(0, -0.272, 0.024, 0.026, 0.040, LIGHT)
                windows(b, 0, -0.272, 0.034, 0.036, 0.0054, WINS, 0.8)
            elif i % 3 == 1:
                b.rect(0, -0.272, 0.050, 0.036, 0.006, MID)
                for j in range(8):
                    b.rect((j - 3.5) * 0.006, -0.272, 0.0034, 0.032, 0.010, LIGHT)
            else:
                b.rect(0, -0.272, 0.046, 0.034, 0.010, GREY)
                b.ball(-0.011, -0.272, 0.0095, PLATE, 0.008)
                b.ball(0.011, -0.272, 0.0095, PLATE, 0.008)
    for i in range(240):
        if rnd.random() < 0.75:
            b.lamp(*pol(0.3165, i * T / 240), 0.0048, rnd.choice(WINS), rnd.uniform(0.4, 1), 0.0022, i * T / 240 + T / 4)
    b.flush(k)
    k.plate(circ(0, 0, 0.216), LIGHT, 0.014, 0.006, gloss=0.4)
    dock(k, 0.165, rnd)


def _sheen(x, y, r):
    g = cairo.RadialGradient(x - r * 0.4, y - r * 0.5, 0, x - r * 0.4, y - r * 0.5, r * 1.1)
    g.add_color_stop_rgba(0, 0.85, 0.95, 1, 0.55)
    g.add_color_stop_rgba(0.35, 0.8, 0.92, 1, 0.12)
    g.add_color_stop_rgba(1, 0.8, 0.92, 1, 0.04)
    return g


def can(k, x, y, w, L, rot=0.0, col=PLATE, z=0.03, seed=1, bands=4, win=0, rnd=None, wear=0.6):
    """Pressurised module along local y, close enough to see its plates."""
    with k.at(x, y, rot):
        p = rrect(0, 0, w, L, w * 0.12)
        k.plate(p, col, w * 0.5, prof=cyl(0, w * 0.51), z=z, gloss=0.45, wear=wear)
        skin(k, p, (-w / 2, -L / 2, w / 2, L / 2), w * 0.26, seed, 0.13, dark=0.34)
        for i in range(bands):
            y0 = -L / 2 + L * (i + 0.5) / bands
            k.plate(rrect(0, y0, w * 1.03, 0.007, 0.001), GREY, 0.005, 0.002)
        for s in (-1, 1):
            k.plate(rrect(0, s * (L / 2 - 0.006), w * 0.90, 0.016, 0.003), MID, 0.004, 0.003)
            k.plate(rrect(s * w * 0.27, 0, 0.006, L * 0.86, 0.001), "#e9ebea", 0.005, 0.002)  # handrails, conduits
        if win:
            b = Batch(rnd or random.Random(seed))
            for i in range(bands * 2):
                if i % 2 == 0:
                    y0 = -L / 2 + L * (i + 1.0) / (bands * 2) + L / bands / 2
                    if y0 < L / 2 - 0.02:
                        for s in (-0.5, 0, 0.5):
                            b.rect(s * w * 0.30, y0, 0.013, 0.010, 0.002, DEEP, vary=0)
                            if b.rnd.random() < 0.75:
                                b.lamp(s * w * 0.30, y0, 0.010, b.rnd.choice((WARM, WARM, COOL)), 0.95, 0.007)
            b.m = (1, 0, 0, 1, 0, 0)
            b.flush(k)


def outpost(k):
    """Small base, 600 m: modules on a girder, three pads, arrays on the sunny side. One pixel is 60 cm."""
    rnd = random.Random(5)
    b = Batch(rnd)
    b.truss(-0.80, 0.0, 0.80, 0.0, 0.070, GREY, 0.030, 0.050, 0.09)
    b.truss(0.0, 0.0, 0.0, 0.80, 0.060, GREY, 0.030, 0.046, 0.09)
    b.flush(k, 0.0)
    # solar wings on both ends
    for sx in (-1, 1):
        x = sx * 0.80
        for sy in (-1, 1):
            b.rect(x, sy * 0.29, 0.016, 0.50, 0.012, GOLD)
            for s in (-1, 1):
                for q in range(4):
                    solar(b, x + s * 0.082, sy * (0.105 + q * 0.128), 0.140, 0.120, 14, 12, h=0.004)
            b.rect(x, sy * 0.555, 0.31, 0.012, 0.016, LIGHT)
            b.lamp(x, sy * 0.566, 0.008, RED if sx < 0 else GREEN)
        b.rect(x, 0, 0.085, 0.105, 0.045, GREY)
        b.rect(x, 0, 0.055, 0.070, 0.058, LIGHT)
        b.disc(x, 0, 0.022, 0.066, MID)
        for q in (-0.036, 0.036):
            b.lamp(x + q, 0.043, 0.006, AMBER)
    # radiators
    for i in range(4):
        radiator(b, -0.300 - i * 0.092, 0.175, 0.078, 0.230, 26, 0, "#dadddd", 0.010)
        radiator(b, 0.300 + i * 0.092, -0.175, 0.078, 0.230, 26, 0, "#dadddd", 0.010)
    b.tube(-0.63, 0.052, -0.25, 0.052, 0.016, LIGHT)
    b.tube(0.63, -0.052, 0.25, -0.052, 0.016, LIGHT)
    b.flush(k, 0.02)
    # landing arms
    for i, (a, r, kind) in enumerate(((T * 0.125, 0.545, "dart"), (T * 0.375, 0.545, "freighter"), (T * 0.75, 0.70, "dart"))):
        x, y = pol(r, a)
        with b.at(rot=a - T / 4):
            b.truss(0, 0.20, 0, r - 0.10, 0.075, GREY, 0.030, 0.040, 0.10)
            b.rect(0, r * 0.55, 0.036, r * 0.62, 0.028, LIGHT)
            for j in range(10):
                b.lamp(0, 0.24 + j * (r - 0.36) / 9, 0.016, COOL, 0.7, 0.004)
        b.flush(k, 0.0)
        with k.at(x, y, a - T / 4):
            deck = ngon(0, 0, 0.148, 8, T / 16, 0.006)
            k.plate(deck, MID, 0.026, 0.006, z=0.02, gloss=0.3)
            skin(k, deck, (-0.15, -0.15, 0.15, 0.15), 0.040, 30 + i, 0.22, dark=0.42)
            k.stroke(ngon(0, 0, 0.139, 8, T / 16), YELLOW, 0.007)
            k.stroke(circ(0, 0, 0.100), "#e9ebe6", 0.007)
            k.stroke(circ(0, 0, 0.066), "#e9ebe6", 0.003)
            k.fill(group(rrect(0, 0, 0.010, 0.165), rrect(0, 0, 0.165, 0.010)), "#e9ebe6")
        with b.at(x, y, a - T / 4):
            for j in range(16):
                b.lamp(*pol(0.119, (j + 0.5) * T / 16), 0.0062, TEAL)
            vessel(b, 0, 0, T / 2 + 0.12 * (i - 1), 0.165 if kind == "dart" else 0.23, (LIGHT, PLATE) if i else ("#8a9298", "#dfe2e1"), kind, base=0.008)
            b.rect(0.118, -0.095, 0.030, 0.022, 0.030, YELLOW)
            b.line(0.118, -0.095, 0.060, -0.070, 0.006, 0.040, YELLOW)
            for j in range(6):
                b.rect(-0.118 + rnd.uniform(-0.01, 0.01), -0.02 - j * 0.013, 0.018, 0.010, 0.010 + 0.006 * (j % 2), rnd.choice(BOXES))
        b.flush(k)
    # modules
    can(k, 0, -0.300, 0.125, 0.230, 0, PLATE, 0.03, 3, 4, 1, rnd)
    can(k, -0.170, -0.235, 0.100, 0.210, 0.0, LIGHT, 0.03, 4, 3, 1, rnd)
    can(k, 0.170, -0.235, 0.100, 0.190, 0.0, "#c9bfa6", 0.03, 5, 3, 0, rnd)
    can(k, 0, 0.330, 0.130, 0.260, 0, PLATE, 0.03, 6, 4, 1, rnd)
    can(k, -0.205, 0.0, 0.110, 0.180, T / 4, LIGHT, 0.045, 7, 3, 1, rnd)
    can(k, 0.205, 0.0, 0.110, 0.180, T / 4, PLATE, 0.045, 8, 3, 1, rnd)
    can(k, 0.145, 0.300, 0.085, 0.170, 0, "#c9bfa6", 0.03, 9, 3, 0, rnd)
    can(k, -0.140, 0.300, 0.085, 0.190, 0, LIGHT, 0.03, 10, 3, 1, rnd)
    # greenhouse, dish mast, tanks, store
    k.plate(rrect(0, 0.530, 0.120, 0.135, 0.010), GREY, 0.050, 0.010, z=0.03)
    g = rrect(0, 0.530, 0.094, 0.110, 0.008)
    k.plate(g, "#22382a", 0.030, prof=cyl(0, 0.050), gloss=0.9, wear=0)
    k.tex(g, lambda X, Y, w: garden(X, Y, w, k, 4, 0.030, 0.30))
    k.plate(lines([[(-0.047, 0.476 + j * 0.0135), (0.047, 0.476 + j * 0.0135)] for j in range(9)] + [[(q, 0.475), (q, 0.585)] for q in (-0.024, 0, 0.024)]),
            "#cdd3d5", 0.004, 0, stroke=0.0022, gloss=0.6)
    k.paint(lambda c: (g(c), c.set_source(_sheen(0, 0.53, 0.08)), c.fill()))
    b.truss(0, 0.60, 0, 0.93, 0.030, LIGHT, 0.020, 0.024, 0.10)
    dish(b, 0, 0.745, 0.082, "#e4e7e7", 0.5, 0.045)
    dish(b, 0.060, 0.885, 0.032, "#e4e7e7", 1.2, 0.035)
    b.line(0.0, 0.90, 0, 0.955, 0.005, 0.012, PLATE)
    b.lamp(0, 0.953, 0.008, RED)
    for x, y, r in ((-0.075, 0.500, 0.0), (-0.075, 0.565, 0.0)):
        b.ball(x - 0.030, y, 0.031, "#d9dcdb", 0.02)
    for q in range(3):
        b.tube(0.085 + q * 0.030, 0.470, 0.085 + q * 0.030, 0.570, 0.027, ("#c9bfa6", LIGHT, "#c98a5a")[q], 0.02)
        b.rect(0.085 + q * 0.030, 0.520, 0.0285, 0.008, 0.040, GREY)
    b.truss(-0.235, -0.405, -0.05, -0.405, 0.080, GREY, 0.012, 0.040, 0.07)
    containers(b, -0.205, -0.405, 4, 3, 0.024, 0.028, 0, 0.9, h=0.014)
    b.truss(0.235, -0.395, 0.05, -0.395, 0.050, GREY, 0.012, 0.040, 0.07)
    for q in range(3):
        b.ball(0.115 + q * 0.050, -0.395, 0.023, ("#d9dcdb", "#c98a5a", "#d9dcdb")[q], 0.012)
    b.tube(-0.12, 0.533, 0.17, 0.533, 0.012, MID)
    b.tube(0.02, 0.885, 0.06, 0.885, 0.008, MID)
    b.rect(0, -0.44, 0.10, 0.035, 0.05, MID)
    for s in (-1, 1):  # equipment on the girder
        for j in range(16):
            x = s * (0.285 + j * 0.030)
            if rnd.random() < 0.8:
                b.rect(x, rnd.uniform(-0.018, 0.018), rnd.uniform(0.012, 0.024), rnd.uniform(0.014, 0.030), rnd.uniform(0.034, 0.050), rnd.choice((PLATE, GREY, "#c9bfa6", MID, LIGHT)))
        b.tube(s * 0.26, 0.030, s * 0.76, 0.030, 0.007, "#c9bfa6", 0.030)
        b.tube(s * 0.26, -0.030, s * 0.76, -0.030, 0.007, LIGHT, 0.030)
    b.flush(k, 0.02)
    # middle block
    core = ngon(0, 0, 0.235, 8, T / 16, 0.010)
    k.plate(core, LIGHT, 0.085, 0.016, z=0.03, gloss=0.4)
    skin(k, core, (-0.24, -0.24, 0.24, 0.24), 0.036, 12, 0.15, dark=0.40)
    k.stroke(ngon(0, 0, 0.219, 8, T / 16), ORANGE, 0.007)
    for i in range(8):
        with b.at(rot=i * T / 8):
            if i % 2:
                b.rect(0, -0.205, 0.060, 0.022, 0.016, MID)
                for j in range(7):
                    b.rect((j - 3) * 0.008, -0.205, 0.0045, 0.018, 0.021, LIGHT)
            else:
                for j in range(4):
                    b.rect((j - 1.5) * 0.017, -0.206, 0.013, 0.010, 0.001, DEEP)
                    b.lamp((j - 1.5) * 0.017, -0.206, 0.0105, WARM, 0.95, 0.0072)
        b.lamp(*pol(0.222, i * T / 8 + T / 16), 0.007, AMBER)
    b.flush(k)
    dock(k, 0.145, rnd, 0.120)


RUST, STEEL = "#8d5c42", "#8f979b"


def rack(b, pts, n, w, cols, base=0.010):
    """Bundle of parallel pipes on sleepers, bent at right angles."""
    for a, c in zip(pts, pts[1:]):
        L = math.hypot(c[0] - a[0], c[1] - a[1])
        r = math.atan2(c[1] - a[1], c[0] - a[0])
        with b.at(*a, r):
            for i in range(int(L / 0.022)):
                b.rect(i * 0.022 + 0.011, 0, 0.004, w * (n + 0.6), base * 0.7, DARK, vary=0)
    for i in range(n):
        o = (i - (n - 1) / 2) * w
        run = []
        for j, p in enumerate(pts):  # offset polyline
            d = [(q[0] - p0[0], q[1] - p0[1]) for p0, q in ((pts[j - 1], p) if j else (p, pts[1]), (p, pts[j + 1]) if j < len(pts) - 1 else (pts[j - 1], p))]
            d = [(x / math.hypot(x, y), y / math.hypot(x, y)) for x, y in d]
            nx, ny = -(d[0][1] + d[1][1]) / 2, (d[0][0] + d[1][0]) / 2
            m = nx * nx + ny * ny
            run.append((p[0] + nx / m * o, p[1] + ny / m * o))
        b.pipe(run, w * 0.74, cols[i % len(cols)], base, joints=False)


def column(b, x, y, r, col, h=0.09, hot=False):
    """Process tower from above: ring of platforms around a dark or burning mouth."""
    b.disc(x, y, r * 1.30, 0.012, DARK, 24)
    for q in range(6):
        b.disc(x, y, r * (1.12 - q * 0.015), h * (0.4 + q * 0.1), tone(col, -0.10 if q % 2 else 0), 26, 0)
    b.disc(x, y, r * 0.84, h * 0.94, tone(col, -0.45), 26, 0)
    b.disc(x, y, r * 0.62, h * 1.08, col, 24, 0)
    b.disc(x, y, r * 0.42, h * 0.75, "#17120f", 20, 0)
    b.rect(x + r * 1.15, y, r * 0.5, r * 0.32, h * 0.8, GREY)
    if hot:
        for q, a, c in ((0.38, 0.5, "#ff6a1e"), (0.24, 0.9, "#ffb45a"), (0.12, 1.0, "#fff0c8")):
            b.lights.append(([b.pt(x + r * q * math.cos(i * T / 16), y + r * q * math.sin(i * T / 16)) for i in range(16)], hexc(c), a))
    for i in range(6):
        b.lamp(*[p + q for p, q in zip((x, y), pol(r * 1.02, i * T / 6 + 0.3))], 0.0030, AMBER)


def tank(k, x, y, r, col, band):
    """Large pressure sphere on a ring of legs."""
    b = Batch(random.Random(int(x * 1000)))
    b.disc(x, y, r * 1.14, 0.008, DARK, 40)
    for i in range(16):
        b.disc(*[p + q for p, q in zip((x, y), pol(r * 1.07, i * T / 16))], r * 0.055, 0.03, STEEL, 10)
    b.flush(k)
    s = circ(x, y, r)
    k.plate(s, col, r * 0.95, prof=dome(x, y, r * 1.01), z=0.05, gloss=0.55, wear=0.7)
    with k.at(x, y):
        pskin(k, r * 0.15, r, [r * q for q in (0.15, 0.38, 0.60, 0.79, 0.93, 1.0)], r * 0.30, int(r * 999), 0.10, dark=0.28, regular=True)
        k.fill(ring(0, 0, r * 0.58, r * 0.48), band, 0.9)
    b.disc(x, y, r * 0.14, 0.010, STEEL)
    b.disc(x, y, r * 0.08, 0.016, DARK)
    b.line(x, y, x + r * 0.72, y + r * 0.62, r * 0.05, 0.006, PLATE)
    for i in range(10):
        b.lamp(*[p + q for p, q in zip((x, y), pol(r * 1.09, i * T / 10))], 0.0032, AMBER)
    b.flush(k)


def rock(k, x, y, r, seed, col="#8a7b6d"):
    """Captured ore body with cut benches and exposed veins."""
    rnd = random.Random(seed)
    pts = [(x + r * q * math.cos(a), y + r * q * math.sin(a)) for i in range(26) for a, q in ((i * T / 26, rnd.uniform(0.84, 1.0)),)]
    p = smooth(pts)
    k.plate(p, col, r * 0.62, prof=dome(x, y, r * 1.06), z=0.0, gloss=0.10, wear=0)
    k.rough(p, r * 0.75, r * 0.50, seed, 7)
    for _ in range(16):
        a, q, c = rnd.random() * T, rnd.uniform(0, 0.8) * r, rnd.uniform(0.03, 0.13) * r
        cx, cy = x + q * math.cos(a), y + q * math.sin(a)
        k.plate(circ(cx, cy, c), None, -c * 0.45, prof=dome(cx, cy, c), clip=p)
    return p


def refinery(k):
    """Ore refinery, 2 km: works bolted into an open frame. One pixel is two metres."""
    rnd = random.Random(12)
    b = Batch(rnd)
    G = 0.158  # frame spacing
    inside = lambda i, j: abs(i) <= 5 and abs(j) <= 5 and abs(i) + abs(j) <= 7.6
    for i in np.arange(-5, 6):
        for j in np.arange(-5, 6):
            for di, dj in ((1, 0), (0, 1)):
                if inside(i, j) and inside(i + di, j + dj):
                    b.truss(i * G, j * G, (i + di) * G, (j + dj) * G, 0.022, MID, 0.014, 0.0226, 0.11)
    for i in np.arange(-5, 6):
        for j in np.arange(-5, 6):
            if inside(i, j):
                b.rect(i * G, j * G, 0.030, 0.030, 0.020, STEEL)
                if abs(i) + abs(j) > 6 or max(abs(i), abs(j)) == 5:
                    b.lamp(i * G, j * G, 0.0045, rnd.choice((RED, AMBER, AMBER)))
    b.flush(k, 0.0)
    # decks inside the frame
    decks = [(-0.395, -0.395, 0.620, 0.620, "#6c747a"), (0.395, 0.355, 0.600, 0.530, "#676f75"), (-0.395, 0.375, 0.600, 0.560, "#70777c"),
             (0.0, 0.0, 0.560, 0.560, "#7b8388"), (0.255, -0.300, 0.300, 0.300, "#6c747a"), (0.0, 0.690, 0.330, 0.150, "#70777c"), (0.0, -0.690, 0.300, 0.140, "#6c747a"),
             (-0.700, 0.0, 0.150, 0.300, "#6c747a")]
    for i, (x, y, w, d, col) in enumerate(decks):
        p = rrect(x, y, w, d, 0.02)
        k.plate(p, col, 0.018, 0.003, z=0.012, gloss=0.3, wear=1)
        skin(k, p, (x - w / 2, y - d / 2, x + w / 2, y + d / 2), 0.040, 10 + i, 0.24, dark=0.42)
        k.stroke(rrect(x, y, w - 0.010, d - 0.010, 0.016), YELLOW, 0.0030, 0.85)
        greeble(b, [(x + rnd.uniform(-0.47, 0.47) * w, y + rnd.uniform(-0.47, 0.47) * d, rnd.choice((0, T / 4))) for _ in range(int(w * d * 1500))],
                0.012, [GREY, MID, STEEL, "#a08a6c", RUST], (0.003, 0.012))
        for q in range(int(w * d * 340)):
            b.lamp(x + rnd.uniform(-0.48, 0.48) * w, y + rnd.uniform(-0.48, 0.48) * d, 0.0026, rnd.choice((WARM, "#ffc978")), rnd.uniform(0.4, 1))
        b.flush(k)
    # ore body, held by four clamps, with cutters at work
    X, Y = 0.560, -0.590
    body = rock(k, X, Y, 0.255, 77)
    for i in range(9):  # benches left by the cutters
        k.groove(lambda c, i=i: (c.new_sub_path(), c.arc(0.395, -0.425, 0.045 + i * 0.013, 0, T)), 0.0035, 0.010, 0.25, clip=body)

    def veins(c):
        for cx, cy in ((0.60, -0.70), (0.68, -0.52), (0.50, -0.62), (0.44, -0.50)):
            for _ in range(70):
                x, y = cx + rnd.gauss(0, 0.034), cy + rnd.gauss(0, 0.026)
                ngon(x, y, rnd.uniform(0.0015, 0.0048), 5, rnd.random() * 6)(c)
                c.set_source_rgba(*hexc(rnd.choice(("#d9a44e", "#b17a38", "#efcf8c"))), rnd.uniform(0.4, 0.9))
                c.fill()
    k.paint(veins, body, gloss=0.8)
    for a in (T * 0.02, T * 0.30, T * 0.70, T * 0.50):
        with b.at(X, Y, a):
            b.rect(0.275, 0, 0.040, 0.075, 0.10, YELLOW)
            b.rect(0.272, 0, 0.028, 0.050, 0.12, MID)
            for s in (-0.026, 0, 0.026):
                b.line(0.27, s, 0.190, s * 0.8, 0.009, 0.165, YELLOW)
                b.rect(0.190, s * 0.8, 0.014, 0.012, 0.175, DARK)
            b.lamp(0.285, 0.028, 0.004, RED)
    b.truss(0.300, -0.330, 0.430, -0.460, 0.040, YELLOW, 0.030, 0.026, 0.11, base=0.12)
    b.flush(k, 0.0)
    for x, y in ((0.440, -0.470), (0.400, -0.505), (0.475, -0.425)):
        k.glow(lambda c: (circ(x, y, 0.016)(c), _ember(c, x, y, 0.016)), 1.2)
    # conveyors to the crusher
    for x0, y0, x1, y1 in ((0.355, -0.385, 0.255, -0.285), (0.385, -0.355, 0.285, -0.255)):
        b.line(x0, y0, x1, y1, 0.018, 0.050, DARK)
        for j in range(34):
            t = rnd.random()
            b.disc(x0 + (x1 - x0) * t + rnd.uniform(-0.004, 0.004), y0 + (y1 - y0) * t + rnd.uniform(-0.004, 0.004), rnd.uniform(0.002, 0.0045), 0.056, "#8a7b6d", 6, 0.3)
    b.rect(0.250, -0.250, 0.110, 0.095, 0.075, STEEL)
    b.rect(0.250, -0.250, 0.092, 0.077, 0.070, "#59616a")
    for j in range(7):
        b.rect(0.250 + (j - 3) * 0.012, -0.250, 0.006, 0.070, 0.082, RUST if j % 2 else GREY)
    b.flush(k, 0.02)
    # tank farm
    tank(k, -0.560, -0.560, 0.112, "#d3d6d4", ORANGE)
    tank(k, -0.300, -0.575, 0.092, "#d3d6d4", ORANGE)
    tank(k, -0.565, -0.300, 0.092, "#b98a62", "#e8e3d6")
    for i in range(4):
        for j in range(3):
            x, y = -0.405 + i * 0.056, -0.415 + j * 0.056
            b.disc(x, y, 0.027, 0.012, DARK)
            b.ball(x, y, 0.023, ("#d3d6d4", "#cfc9bb", "#8fa3a3")[j], 0.02)
            b.lamp(x + 0.026, y + 0.026, 0.0026, AMBER)
    # process towers and furnace halls
    for i, (x, y, r, col, hot) in enumerate(((0.185, 0.215, 0.036, STEEL, 1), (0.290, 0.200, 0.028, RUST, 0), (0.370, 0.210, 0.028, "#b3aa9b", 1), (0.455, 0.200, 0.034, STEEL, 0),
                                             (0.550, 0.205, 0.026, RUST, 1), (0.620, 0.215, 0.026, "#b3aa9b", 0), (0.185, 0.315, 0.026, "#b3aa9b", 0), (0.185, 0.390, 0.026, RUST, 1))):
        column(b, x, y, r, col, 0.07 + 0.02 * (i % 3), hot)
    for j in range(3):
        y = 0.330 + j * 0.105
        b.rect(0.465, y, 0.400, 0.074, 0.050, "#8b9297")
        b.rect(0.465, y, 0.388, 0.062, 0.056, "#9aa1a4")
        for q in range(14):
            x = 0.465 + (q - 6.5) * 0.0275
            b.rect(x, y, 0.016, 0.050, 0.044, "#241c18", vary=0)
            if rnd.random() < 0.8:
                f = rnd.uniform(0.5, 1)
                b.lamp(x, y, 0.012, "#ff6a1e", 0.75 * f, 0.044)
                b.lamp(x, y, 0.007, "#ffc26a", f, 0.030)
            b.rect(x + 0.01375, y, 0.0040, 0.070, 0.062, MID, vary=0)
        b.rect(0.255, y, 0.030, 0.040, 0.075, PLATE)
        windows(b, 0.255, y, 0.028, 0.036, 0.006, WINS, 0.8)
    b.flush(k, 0.02)
    # shipping side: metal in stacks, two bulk carriers alongside
    town_box(b, -0.250, 0.225, 0.240, 0.110, 0.030, lit=0.6, height=(0.02, 0.06))
    for i in range(4):
        containers(b, -0.590 + i * 0.112, 0.390, 9, 11, 0.0112, 0.0125, 0, 0.85, h=0.006)
    for y in (0.300, 0.480):
        b.truss(-0.665, y, -0.120, y, 0.012, YELLOW, 0.012, 0.012, 0.16, base=0.050)
        b.rect(rnd.uniform(-0.6, -0.2), y, 0.018, 0.020, 0.070, ORANGE)
    containers(b, -0.400, 0.590, 34, 8, 0.0165, 0.0120, 0, 0.9, h=0.004, cols=["#c9ccca", "#a9754f", "#b9bcbc", "#8d9396"])
    b.rect(-0.790, 0.330, 0.200, 0.016, 0.018, LIGHT)
    b.rect(-0.790, 0.500, 0.200, 0.016, 0.018, LIGHT)
    vessel(b, -0.845, 0.415, 0, 0.30, ("#8a9298", PLATE), "freighter", base=0.004)
    b.rect(-0.300, 0.800, 0.014, 0.16, 0.018, LIGHT)
    vessel(b, -0.300, 0.860, T / 4, 0.22, ("#8a9298", PLATE), "freighter", base=0.004)
    # radiators along two sides, solar strip on the third
    for i in range(6):
        radiator(b, 0.850, -0.110 + i * 0.082, 0.150, 0.070, 16, 0, "#d0c9bd", 0.008)
        radiator(b, 0.210 + i * 0.082, 0.850, 0.070, 0.150, 28, 0, "#d0c9bd", 0.008)
        solar(b, -0.120 - i * 0.100, -0.880, 0.090, 0.150, 11, 18)
    b.flush(k, 0.02)
    # flare stacks
    for x, y in ((-0.780, -0.330), (-0.830, -0.250)):
        b.truss(-0.70, y, x, y, 0.016, STEEL, 0.02, 0.014)
        b.disc(x, y, 0.013, 0.03, RUST)
    b.flush(k, 0.02)
    for x, y in ((-0.780, -0.330), (-0.830, -0.250)):
        k.glow(lambda c: (circ(x, y, 0.012)(c), _ember(c, x, y, 0.012)), 1.5)
    # pipe racks between the works
    hue = ["#c3c8c9", "#b98a62", "#c3c8c9", "#6f8f91", "#d1a645", "#c3c8c9"]
    rack(b, [(-0.560, -0.420), (-0.500, -0.420), (-0.500, -0.215), (-0.210, -0.215)], 5, 0.010, hue)
    rack(b, [(-0.300, -0.470), (-0.460, -0.470)], 3, 0.010, hue)
    rack(b, [(-0.140, -0.440), (-0.140, -0.300), (0.130, -0.300)], 4, 0.010, hue)
    rack(b, [(0.215, -0.200), (0.215, 0.110), (0.640, 0.110)], 6, 0.010, hue, 0.020)
    rack(b, [(0.330, 0.110), (0.330, 0.260)], 3, 0.010, hue)
    rack(b, [(0.110, 0.440), (0.110, 0.235), (0.215, 0.235)], 4, 0.010, hue)
    rack(b, [(-0.220, -0.120), (-0.640, -0.120), (-0.640, 0.110), (-0.220, 0.110)], 5, 0.010, hue, 0.018)
    rack(b, [(-0.060, 0.215), (-0.060, 0.700), (0.120, 0.700)], 5, 0.010, hue, 0.018)
    rack(b, [(-0.110, 0.300), (-0.110, 0.640)], 3, 0.008, hue, 0.014)
    rack(b, [(-0.700, -0.115), (-0.700, 0.115)], 4, 0.010, hue, 0.018)
    for i in range(5):
        b.tube(-0.100 + i * 0.050, -0.735, -0.100 + i * 0.050, -0.645, 0.036, ("#d3d6d4", "#b98a62")[i % 2], 0.02)
        b.rect(-0.100 + i * 0.050, -0.690, 0.038, 0.008, 0.045, MID)
        b.rect(0.060 + i * 0.022, 0.690, 0.015, 0.090, 0.03 + 0.01 * (i % 2), (GREY, LIGHT)[i % 2])
    b.flush(k)
    # landing deck in the middle, lit from its rim
    k.plate(ngon(0, 0, 0.205, 12, T / 24, 0.008), LIGHT, 0.060, 0.008, z=0.03, gloss=0.4)
    pskin(k, 0.10, 0.205, [0.10, 0.142, 0.168, 0.186, 0.205], 0.026, 40, 0.2, dark=0.4, clip=ngon(0, 0, 0.205, 12, T / 24))
    k.paint(lambda c: [(sector(0.170, 0.183, i * T / 48, (i + 0.5) * T / 48)(c), c.set_source_rgb(*hexc(YELLOW)), c.fill()) for i in range(48)])
    k.plate(circ(0, 0, 0.140), "#4b535a", 0.004, 0.001, gloss=0.3)
    skin(k, circ(0, 0, 0.140), (-0.14, -0.14, 0.14, 0.14), 0.026, 41, 0.25, dark=0.4)
    k.stroke(circ(0, 0, 0.102), PLATE, 0.0050)
    k.stroke(circ(0, 0, 0.072), PLATE, 0.0020)
    k.fill(group(rrect(0, 0, 0.007, 0.100), rrect(0, 0, 0.100, 0.007)), PLATE)
    glowline(k, circ(0, 0, 0.1235), TEAL, 0.0050, 1.0)
    for i in range(24):
        b.lamp(*pol(0.112, i * T / 24), 0.0050, "#eafffb")
    for i in range(12):
        with b.at(rot=(i + 0.5) * T / 12):
            b.rect(0.155, 0, 0.016, 0.026, 0.012, rnd.choice((GREY, PLATE, MID)))
            b.lamp(0.195, 0, 0.0035, AMBER)
    b.flush(k)


def _ember(c, x, y, r):
    g = cairo.RadialGradient(x, y, 0, x, y, r)
    g.add_color_stop_rgba(0, 1.0, 0.93, 0.70, 1)
    g.add_color_stop_rgba(0.35, 1.0, 0.60, 0.20, 0.9)
    g.add_color_stop_rgba(1, 0.9, 0.2, 0.05, 0)
    c.set_source(g)
    c.fill()
