"""Mercury, Venus, Earth, Moon, Mars: unlit discs, north up."""
from skylib import *
import earthdata as ED


def blob(S, lat, lon, rlat, rlon, ang=0, soft=0.5, wob=0.0, seed=1):
    e = S.ell(lat, lon, rlat, rlon, ang)
    if wob:
        e = e + wob * fbm(S.P, 60 / min(rlat, rlon) * 0.5, 5, seed)
    return smooth(1 + soft, 1 - soft, e)


# ---------------------------------------------------------------- Earth
def cyclones(S, storms):
    """Swirl the sphere points around storm centres (for cloud spirals)."""
    P = S.P.copy()
    for la, lo, rad, turn in storms:
        c = unit(la, lo)
        d = S.dist(la, lo) / rad
        a = (turn * np.exp(-d * 1.5)).astype(F)
        ca, sa = np.cos(a), np.sin(a)
        dot = sum(P[i] * F(c[i]) for i in range(3))
        cr = np.stack([F(c[1]) * P[2] - F(c[2]) * P[1], F(c[2]) * P[0] - F(c[0]) * P[2], F(c[0]) * P[1] - F(c[1]) * P[0]])
        P = np.stack([P[i] * ca + cr[i] * sa + F(c[i]) * dot * (1 - ca) for i in range(3)])
    return P


def earth():
    S = Sphere(13, 17)
    P, lat = S.P, S.lat
    # fractal coast: sample the vector map through a small multi-octave displacement
    k = 0.62 / np.maximum(np.cos(np.radians(lat)), 0.2)
    wx = fbm(P, 9, 6, 11, 0.62) * k * 1.1; wy = fbm(P, 9, 6, 12, 0.62) * 0.62
    lonw, latw = S.lon + wx, lat + wy
    m = LonLat(4096)
    for poly in (ED.AFRICA, ED.EURASIA, ED.S_AMERICA, ED.GREENLAND, *ED.ISLANDS):
        m.fill(poly, curved=False)
    for q in ED.LAKES:
        m.fill(q, erase=True)
    land_map = m.get(1.2)
    land = smooth(0.42, 0.58, sample(land_map, lonw, latw))
    li = LonLat(4096)
    for q in ED.LAKE_LINES:
        li.line(q, 0.55)
    land *= 1 - smooth(0.3, 0.6, sample(li.get(1), S.lon + wx * .4, lat + wy * .4))
    ant = LonLat(2048); ant.fill(ED.ANTARCTICA, curved=False)
    ice_shelf = smooth(0.4, 0.6, sample(ant.get(1.5), lonw, latw + 0.6 * fbm(P, 6, 4, 14)))
    shelf = sample(blur(land_map, 22), S.lon, lat)

    # sea
    dep = fbm(P, 3, 6, 21)
    sea = ramp(0.45 + 0.35 * dep + 0.25 * np.cos(np.radians(lat * 1.7)), [(0, "#0a2a52"), (0.5, "#0e3767"), (1, "#15497f")])
    sea = mix(sea, col("#2a7596"), (smooth(0.12, 0.62, shelf) * (0.32 + 0.28 * fbm(P, 12, 4, 22)))[None])
    for la, lo, r in ((24.5, -78, 4), (-19, 43, 3), (45.5, 36.3, 2.2), (45, 51, 2.0), (54.5, 6, 3.0), (26, 51, 2.6)):
        sea = mix(sea, col("#3f8f9f"), (0.4 * np.exp(-(S.dist(la, lo) / r) ** 2))[None])

    # climate belts on land
    n1 = fbm(P, 5, 7, 31); n2 = fbm(P, 22, 5, 32); n3 = ridged(P, 7, 6, 33)
    L = lat + 2.0 * n1
    c = ramp(L, [(-36, "#4c5a30"), (-30, "#6d6a40"), (-24, "#8d7a4c"), (-17, "#6b6b3a"), (-9, "#49592c"), (-4, "#2a4a20"),
                 (2, "#234519"), (6, "#36531f"), (9.5, "#616a33"), (13, "#958653"), (16.5, "#c3a36c"), (22, "#d6b57c"), (29, "#d2b480"),
                 (32.5, "#b89f70"), (35.5, "#7f7d4c"), (40, "#5f6d3c"), (46, "#50672f"), (55, "#3d5a2c"), (63, "#3a5030"), (68, "#6a6e58"), (72, "#a9a99c")])

    def tint(c, hexv, la, lo, ra, ro, a, ang=0, soft=0.6, wob=0.25, seed=5):
        return mix(c, col(hexv), (a * blob(S, la, lo, ra, ro, ang, soft, wob, seed))[None])
    c = tint(c, "#2b4d1f", 1, 21, 6.5, 11, 0.75)                       # Congo basin
    c = tint(c, "#31511f", 6, -8, 3, 7, 0.8)                           # Upper Guinea forest
    c = tint(c, "#87814c", -1, 37, 7, 5, 0.85)                         # East African savanna
    c = tint(c, "#b99c69", 6, 46, 7, 5, 0.95, 35)                      # Horn of Africa
    c = tint(c, "#5f6b35", 9, 38.5, 5, 3.5, 0.9)                       # Ethiopian highlands
    c = tint(c, "#a98a5a", -23, 21.5, 6, 6.5, 0.85)                    # Kalahari
    c = tint(c, "#cfa877", -24, 15.2, 7, 1.6, 0.95, 18)                # Namib
    c = tint(c, "#947f58", -31, 21, 3, 5, 0.8)                         # Karoo
    c = tint(c, "#55682f", -28, 30.5, 5, 2.5, 0.8, 30)                 # eastern South Africa
    c = tint(c, "#cba871", 24, 46, 9, 9, 0.95)                         # Arabia
    c = tint(c, "#dcae72", 20, 50, 3.3, 6, 0.85, 25)                   # Rub al Khali
    c = tint(c, "#b3966a", 32, 55, 6, 11, 0.9)                         # Iran
    c = tint(c, "#b9a071", 41, 61, 6, 10, 0.95)                        # Turan desert
    c = tint(c, "#9b9159", 49, 62, 3.5, 13, 0.75)                      # Kazakh steppe
    c = tint(c, "#8b7c52", 39, 34, 2.6, 6, 0.75)                       # Anatolia
    c = tint(c, "#8c7e4f", 40, -4, 2.8, 4, 0.7)                        # Spain
    c = tint(c, "#7d7745", 22, 77, 9, 7, 0.7)                          # India
    c = tint(c, "#33532a", 60, 40, 7, 26, 0.55)                        # taiga
    c = tint(c, "#3b5a26", -18.5, 48.8, 7, 1.3, 0.8, 12)               # Madagascar rain forest
    c = tint(c, "#93643f", -20, 46, 5, 2, 0.75, 12)
    c = tint(c, "#2c5320", -4, -58, 10, 14, 0.7)
    # Saharan geology: sand seas, dark massifs
    for la, lo, ra, ro, an in ((21, 17.5, 2.6, 2.2, 0), (23.2, 6, 2, 3, 0), (18.5, 8.7, 2.2, 1.2, 0), (27.5, 17.5, 1.3, 2.3, 0), (14, 24.2, 1.4, 1.1, 0), (22, 35, 5, 1.2, -25), (17, 43.6, 4.5, 1, -22)):
        c = tint(c, "#84684a", la, lo, ra, ro, 0.72, an, 0.7, 0.45, 41)
    for la, lo, ra, ro, an in ((30.5, 2.5, 1.7, 4, 30), (26.5, 26, 3.4, 2, 0), (21, -6, 2.6, 5, 20), (18.5, 13.5, 2.4, 2, 0), (27, 1, 1.3, 4, 60), (26.3, 13, 1.5, 2.2, 0)):
        c = tint(c, "#e6c78d", la, lo, ra, ro, 0.6, an, 0.7, 0.35, 42)
    dry = smooth(0.42, 0.62, luma(c))
    c = c * (1 + (0.10 * n2 + 0.13 * n1 - 0.16 * (n3 - 0.3) * dry))[None]
    c = c * (1 + 0.08 * fbm(P, 60, 4, 34))[None]
    # rivers: green ribbon of the Nile, delta
    r = LonLat(4096); r.line(ED.NILE, 0.26); r.fill([(30.9, 30), (29.9, 31.2), (31.2, 31.6), (32.4, 31.2)])
    c = mix(c, col("#46602c"), (0.65 * smooth(0.15, 0.7, S.map(r.get(1.2))))[None])
    # mountains: snow and rock
    mt = LonLat(2048)
    for ln, w in (([(6, 44.3), (7.5, 45.9), (10, 46.7), (13.5, 47.2)], 1.3), ([(7, 60), (8.5, 62), (13, 65), (17, 68), (20, 69.5)], 2.0),
                  ([(38, 43.8), (43, 43), (47, 41.6)], 1.0), ([(-1, 42.9), (1.6, 42.6)], 0.6), ([(68, 35), (73, 36.5), (78, 34), (84, 29), (92, 28)], 3.2),
                  ([(70, 39), (77, 41.5), (84, 43)], 2.2), ([(-20, 64.6), (-17, 64.4)], 1.4), ([(44, 33.5), (48, 33)], .5), ([(15, 78.5), (22, 79)], 2.5), ([(57, 72), (64, 76)], 2.4)):
        mt.line(ln, w)
    mtn = S.map(mt.get(3))
    snow = smooth(0.35, 0.8, mtn * 1.1 + 0.55 * n2 + 0.25 * n1) * smooth(0.05, 0.3, mtn)
    snow = np.maximum(snow, smooth(68, 74, lat + 5 * n1 + 2 * n2 - 3.0 * np.cos(np.radians(S.lon - 20))) * 0.85)
    gl = LonLat(1024); gl.fill([(-70, 78), (-58, 81.5), (-32, 82.6), (-22, 80), (-24, 74), (-27, 70.5), (-37, 67.5), (-43.5, 61.5), (-48, 63), (-51, 68), (-52, 71), (-58, 76)], curved=False)
    snow = np.maximum(snow, smooth(0.3, 0.7, S.map(gl.get(1.5))))
    c = mix(c, col("#e9eef2") * (1 + 0.05 * n2)[None], (0.93 * snow)[None])
    c = saturate(c, 0.88)
    c = mix(sea, c, land[None])
    # polar ice
    pack = smooth(80, 84, lat + 6 * fbm(P, 5, 5, 51)) * (1 - land)
    pack = np.maximum(pack, smooth(-63, -68, lat + 5 * fbm(P, 6, 5, 52)) * 0.75 * smooth(-0.5, 0.2, fbm(P, 24, 4, 53)))
    c = mix(c, col("#dfe8ef"), (0.9 * pack)[None])
    c = mix(c, col("#eef2f5") * (1 + 0.05 * n2)[None], ice_shelf[None])

    # clouds
    storms = [(-47, 2, 15, 3.4), (-50, 38, 14, 3.4), (-44, -32, 14, 3.2), (-46, 68, 13, 3.3), (57, -22, 13, -3.4), (62, 32, 9, -2.6), (44, -36, 12, -3.0),
              (15, -46, 6, -4.5), (-14, 66, 6, 4.5), (-60, -14, 10, 2.8)]
    Q = cyclones(S, storms)
    Q = warp(Q, 0.07, 3.0, 60, 4)
    # weather is stretched along latitude circles
    Qs = np.stack([Q[0] * 0.75, Q[1] * 1.5, Q[2] * 0.75])
    big = fbm(Qs, 2.3, 4, 61); fine = fbm(Qs, 9, 7, 62, 0.62); wisps = ridged(Qs, 5, 6, 63)
    cover = curve(lat, [(-90, 0.1), (-72, 0.1), (-62, 0.80), (-50, 0.88), (-42, 0.72), (-33, 0.34), (-22, 0.20), (-14, 0.28), (-7, 0.38), (2, 0.62), (7, 0.64), (12, 0.30), (18, 0.02),
                        (30, 0.04), (37, 0.28), (45, 0.52), (57, 0.64), (68, 0.45), (80, 0.35)])
    desert = np.maximum.reduce([blob(S, 24, 12, 10, 25, 0, 0.5), blob(S, 25, 47, 9, 13, 0, 0.5), blob(S, -24, 20, 7, 8, 0, 0.6)])
    cover = cover - 0.5 * desert
    cover = cover + 0.20 * np.exp(-(S.dist(-16, 3) / 13) ** 2)              # stratocumulus off Namibia
    f = big * 0.62 + fine * 0.42 + (wisps - 0.42) * 0.22
    for la, lo, rad, turn in storms:                                        # comma-shaped cloud shields
        d = S.dist(la, lo) / rad
        b = S.bearing(la, lo)
        arm = np.cos(b * 1 + (1 if turn > 0 else -1) * (5.2 * np.log(d + 0.12)) + lo)
        f = f + 0.34 * arm * np.exp(-(d / 0.85) ** 2) + 0.10 * np.exp(-(d / 0.5) ** 2)
    x = f + (cover - 0.62) * 1.25
    dens = smooth(-0.22, 0.50, x)
    pop = smooth(0.2, 1.0, 0.8 * fbm(warp(P, .03, 6, 67), 34, 5, 64) + 0.7 * fbm(Q, 7, 3, 65)) * smooth(0.10, 0.45, cover) * 0.8   # fair-weather cumulus
    dens = np.clip(np.maximum(dens, pop * (0.5 + 0.3 * big)), 0, 1)
    shadow = np.roll(dens, (3, 3), (0, 1))
    c = c * (1 - 0.30 * shadow * (1 - dens))[None]
    white = 0.90 + 0.09 * smooth(0.0, 0.9, x) + 0.05 * fbm(Q, 26, 5, 66)
    cl = np.stack([white * 0.985, white * 0.995, white])
    c = mix(c, cl, (0.96 * dens ** 0.85)[None])
    S.save("earth", c)


# ---------------------------------------------------------------- Moon
def moon():
    S = Sphere(0, 0)
    P = S.P
    n1 = fbm(P, 4, 7, 1); n2 = fbm(P, 18, 6, 2); n3 = fbm(P, 60, 4, 3)
    # maria as ellipses (lat, lon, rlat, rlon, tilt, darkness)
    maria = [(33, -16, 15.5, 18, 0, .92), (28, 17.5, 9.6, 10, 0, .95), (8.5, 31, 8.5, 12.5, 25, 1.0), (17, 59, 7, 9.2, 0, 1.0),       # Imbrium Serenitatis Tranquillitatis Crisium
             (1, 26, 6, 7, 0, .95), (-7.8, 51, 11.5, 9, 0, .92), (-4, 47, 7, 7, 0, .92), (-15.2, 35.5, 5.6, 5.8, 0, .92),                 # Fecunditatis Nectaris
             (-21, -16.5, 9.5, 10.5, 0, .9), (-24.4, -38.6, 6.4, 6.6, 0, .97), (-10, -23, 5, 7, 0, .88), (-13, -30, 9, 9, 0, .8),          # Nubium Humorum Cognitum
             (18, -57, 23, 14, 0, .92), (0, -46, 16, 14, 0, .88), (-9, -48, 8, 9, 0, .84), (36, -50, 11, 12, 25, .84), (22, -40, 13, 16, 0, .86),  # Procellarum
             (7.5, -28, 8, 12, 0, .82), (13.3, 3.6, 3.4, 5, 0, .88), (2, 1.5, 3, 5, 0, .72), (5, -7, 5, 6, 0, .62),                        # Insularum Vaporum Medii
             (56, 2, 2.6, 20, 0, .72), (55, 27, 3.2, 10, 8, .66), (58, -30, 3.0, 14, -8, .7), (45, -32, 3.4, 4.6, 0, .97), (57, 80, 6, 8, 0, .8),  # Frigoris Roris Iridum Humboldtianum
             (-2, 87, 5, 4, 0, .8), (13, 86, 6, 3, 0, .8), (7, 69, 3.4, 4.4, 0, .75), (1, 65, 2.6, 3.0, 0, .7), (38, 29, 4.5, 7, 0, .72),    # Smythii Marginis Undarum Spumans L.Somniorum
             (-5.2, -68.6, 2.5, 2.0, 0, 1.0), (51.6, -9.4, 1.5, 1.5, 0, 1.0), (-2, -4, 1.4, 1.2, 0, .5), (18, 24, 5, 6, 0, .9), (3, 39, 6, 5, 0, .9), (-9, 34, 4, 4, 0, .8), (-1, -30, 9, 10, 0, .85), (44, -28, 6, 12, 0, .8), (40, -38, 7, 7, 0, .8)]                                   # Grimaldi Plato
    w = 0.21 * fbm(P, 6.5, 7, 5, 0.62)
    mare = np.zeros_like(n1)
    for la, lo, ra, ro, an, a in maria:
        small = min(ra, ro) < 3
        e = S.ell(la, lo, ra, ro, an) + w * min(1.35, max(0.2, 1.9 * min(ra, ro) / 9 if small else 1.0 if ra > 5 else 1.35))
        mare = np.maximum(mare, a * smooth(1.16, 0.90, e))
    # highlands poking through: Apennines-Copernicus ring, Aristarchus plateau
    for la, lo, ra, ro, an, a in ((9.6, -20, 3.6, 3.8, 0, .55), (20, -1, 1.5, 6.5, -42, .8), (27.0, 6, 2.0, 2.6, 30, .7), (15, 8, 1.2, 5, 60, .4), (45.5, -1.5, 1.6, 6.0, 25, .7), (24, -49, 2, 2.4, 0, .45), (-11, -40, 3, 2, 0, .4), (23, 45, 4, 4, 0, .5)):
        mare *= 1 - a * smooth(1.3, 0.6, S.ell(la, lo, ra, ro, an) + w)
    hi = ramp(0.5 + 0.30 * n1 + 0.16 * n2, [(0, "#86827b"), (0.5, "#a29e96"), (1, "#bfbbb2")])
    tone = 0.5 + 0.55 * fbm(P, 5, 5, 6)
    lo_c = mix(col("#474749"), col("#6a655d"), np.clip(tone + 0.25 * n1, 0, 1)[None])
    blue = np.maximum(np.exp(-(S.ell(8, 31, 9, 13, 25)) ** 2), 0.6 * np.exp(-(S.ell(15, -56, 16, 12)) ** 2))
    lo_c = mix(lo_c, col("#45484d"), (0.8 * blue)[None]) * (1 + 0.08 * n2 + 0.05 * n3)[None]
    # named craters
    named = [(-43.3, -11.4, 1.45, 1.0), (9.6, -20, 1.6, 1.0), (8.1, -38, 0.6, 1), (23.7, -47.4, 0.7, 1), (-58.8, -14.1, 3.9, .7), (-9.2, -1.8, 2.7, .6), (-13.4, -2.8, 2.0, .7), (-18.2, -1.9, 1.7, .8),
             (-8.9, 61, 2.2, .8), (-25.3, 60.8, 3.0, .7), (-11.4, 26.4, 1.7, .9), (-13.3, 24, 1.6, .7), (-18, 23.6, 1.7, .6), (-41.8, 14, 2.1, .6), (-49.6, -6, 2.9, .5), (-21.2, 33.2, 2.1, .6), (-70, -8, 2.5, .6),
             (31.8, 29.9, 1.6, .7), (29.7, -4, 1.35, .5), (50, 17.4, 1.45, .9), (46.7, 39.1, 1.5, .8), (46.7, 44.4, 2.1, .6), (14.5, -11.3, 1.0, .9), (16.1, 46.8, .5, 1), (-17.6, -39.9, 1.9, .5), (-44, -55, 3.8, .5),
             (-51.9, -39, 1.9, .5), (-4.5, 4, 2.3, .5), (-33, .8, 2, .6), (-36, 5, 2, .5), (-28, 5, 1.7, .5), (-66, 30, 2, .6), (-45, 40, 3, .5), (-60, 50, 2, .5), (-48, -62, 2, .6), (-27, 33, 2.0, .5), (69, -28, 2, .5), (65, 60, 2, .5)]
    small = [(a, b, r, d * (0.42 if sample_scalar(S, mare, a, b) > .4 and r < 2 else 1)) for a, b, r, d in random_craters(4, 5200, 0.32, 3.4, 2.7, (0.25, 0.8))]
    h, ej = crater_field(S, small + named)
    h = h + 0.10 * fbm(P, 16, 4, 7, .4) * (1 - 0.7 * mare)
    c = mix(hi, lo_c, np.clip(mare, 0, 1)[None])
    shade = relief(S, h, 0.55, 0.75)
    c = c * (1 + (shade - 1) * (1 - 0.6 * mare))[None]
    b = np.zeros_like(n1)
    for la, lo, L, sd, n, wd, core, a in ((-43.3, -11.4, 105, 1, 40, .07, 1.9, 1.15), (9.6, -20, 21, 2, 36, .10, 2.0, .75), (8.1, -38, 14, 3, 26, .11, 1.0, .75), (23.7, -47.4, 9, 4, 18, .13, 1.1, 1.0),
                                          (16.1, 46.8, 12, 5, 12, .16, .8, .85), (-8.9, 61, 16, 6, 18, .09, 1.6, .6), (-32.5, 54.2, 16, 7, 18, .10, 1.1, .8), (62, 50, 13, 8, 14, .10, 1.0, .5),
                                          (73, -10, 16, 9, 14, .10, 1, .6), (-5.6, -65, 7, 10, 12, .2, .9, .6), (-17.4, -66.7, 13, 11, 16, .1, .8, .7), (-50, 80, 14, 12, 14, .1, 1, .6)):
        b = np.maximum(b, a * rays(S, la, lo, L, sd, n, wd, core))
    g = np.random.default_rng(8)
    for _ in range(70):                                                    # tiny fresh craters
        la, lo = math.degrees(math.asin(g.uniform(-1, 1))), g.uniform(-90, 90)
        b = np.maximum(b, g.uniform(.3, .8) * np.exp(-(S.dist(la, lo) / g.uniform(.35, .9)) ** 2))
    b = np.maximum(b, 0)
    c = mix(c, col("#e4e1da"), (np.clip(0.80 * b, 0, 0.92))[None])
    dk = np.exp(-((S.dist(-43.3, -11.4) - 2.6) / 0.6) ** 2) * 0.22          # dark halo of Tycho
    c = c * (1 - dk)[None]
    S.save("moon", c)


def sample_scalar(S, a, la, lo):
    v = S.view(la, lo)
    if v[2] <= 0:
        return 0
    return a[min(S.n - 1, int(S.n / 2 - v[1] * S.R)), min(S.n - 1, int(v[0] * S.R + S.n / 2))]


# ---------------------------------------------------------------- Mercury
def mercury():
    S = Sphere(2, -8)
    P = S.P
    n1 = fbm(P, 2.6, 6, 1); n2 = fbm(P, 14, 6, 2); n3 = fbm(P, 55, 4, 3)
    c = ramp(0.5 + 0.30 * n1 + 0.20 * n2 + 0.07 * n3, [(0, "#5f5a55"), (0.35, "#7d766f"), (0.65, "#958d83"), (1, "#b1a89b")])
    smoothp = np.maximum.reduce([blob(S, 62, 40, 20, 40, 0, .3, .5, 4), blob(S, 28, -28, 11, 14, 20, .3, .6, 5), blob(S, -12, 42, 9, 13, -20, .3, .6, 6), blob(S, -45, -40, 10, 14, 0, .3, .6, 7)])
    c = mix(c, col("#a3937e"), (0.40 * smoothp)[None])
    lrm = smooth(0.0, 0.9, fbm(P, 2.4, 7, 8, .58)) * (1 - smoothp)
    c = mix(c, col("#4f5054"), (0.50 * lrm)[None])
    cr = random_craters(5, 6200, 0.35, 6.0, 2.45, (0.3, 0.9))
    cr = [(a, b, r, d * (0.45 if sample_scalar(S, smoothp, a, b) > .5 else 1)) for a, b, r, d in cr]
    named = [(-27.6, -57.6, 7.4, .6), (-16, -32, 3.6, .7), (-33.9, 12.5, 1.0, 1), (58.3, 16.6, 1.2, 1), (-11.3, -31.3, .8, 1), (16.3, 57, 2.4, .6), (-33, 87, 8, .5), (-21, 13, 3.0, .6), (31, -18, 2.6, .6), (3, 22, 2.8, .7), (12, -9, 2.0, .8), (-48, 20, 4, .6), (43, -50, 4, .6)]
    h, _ = crater_field(S, cr + named)
    h = h + 0.12 * fbm(P, 14, 4, 9, .4)
    # lobate scarps
    sc = LonLat(2048)
    for q in ([(-20, 6), (-15, 0), (-13, -8), (-17, -14)], [(25, 38), (29, 30), (28, 22)], [(-45, 14), (-38, 8), (-37, -2)], [(35, -28), (30, -36), (32, -46)]):
        sc.line(q, 0.35)
    h = h - 0.4 * S.map(sc.get(2))
    c = c * relief(S, h, 0.6, 0.8)[None]
    b = np.zeros_like(n1)
    for la, lo, L, sd, n, w, core, a in ((58.3, 16.6, 105, 1, 34, .045, 2.0, 1.0), (-33.9, 12.5, 62, 2, 38, .065, 1.9, 1.0), (-11.3, -31.3, 17, 3, 26, .14, 1.4, .9), (-27, 57, 15, 4, 18, .12, 1.2, .7), (-60, -30, 24, 5, 20, .09, 1.2, .7), (21, -55, 13, 6, 16, .14, 1.0, .7), (18, 24, 8, 8, 14, .16, .9, .7)):
        b = np.maximum(b, a * rays(S, la, lo, L, sd, n, w, core))
    g = np.random.default_rng(3)
    for _ in range(90):
        la, lo = math.degrees(math.asin(g.uniform(-1, 1))), g.uniform(-100, 80)
        b = np.maximum(b, g.uniform(.25, .8) * np.exp(-(S.dist(la, lo) / g.uniform(.4, 1.2)) ** 2))
    c = mix(c, col("#dedad2"), (0.72 * b)[None])
    S.save("mercury", c)


# ---------------------------------------------------------------- Venus
def venus():
    S = Sphere(0, 0)
    jets = lambda la: -20 * np.exp(-(la / 45) ** 4)
    # super-rotating deck: the dark "Y" lies on its side, trailing toward the poles
    fl = Flow(jets, [(1.8, 34, 1, None), (4.5, 7, 2, None), (11, 1.2, 3, None)])
    lo, la = fl.back(S.lon, S.lat, 1.7, 40)
    P = unit(la, lo).astype(F)
    lat, lon = S.lat, S.lon
    tail = abs(lat + 1) - 0.42 * np.maximum(0, lon + 62) ** 0.96
    y = np.exp(-(tail / 10) ** 2) * smooth(-78, -30, lon) * smooth(85, 20, lon)
    y = np.maximum(y, np.exp(-((lat + 1) / 7.5) ** 2) * smooth(-40, 5, lon) * 0.75)
    y = np.maximum(y, np.exp(-(((lon + 58) / 17) ** 2 + (lat / 24) ** 2)) * 0.9)
    streak = np.stack([P[0] * .45, P[1] * 1.9, P[2] * .45])
    s1 = fbm(streak, 3.2, 7, 5, .56); s2 = fbm(P, 2.2, 5, 6); s3 = ridged(streak, 5, 5, 7)
    t = 0.60 + 0.17 * s1 + 0.09 * s2 - 0.30 * y * (0.75 + 0.5 * s1) + 0.10 * (s3 - .4)
    t = t + 0.26 * smooth(48, 66, abs(lat) + 5 * s2) - 0.10 * smooth(72, 84, abs(lat) + 4 * s1)
    c = ramp(t, [(0.1, "#b48f58"), (0.35, "#cfae76"), (0.55, "#e2c994"), (0.75, "#f0dfb6"), (1.0, "#fbf3d9")])
    c = c * (1 + 0.02 * fbm(streak, 28, 4, 8))[None]
    S.save("venus", c)


# ---------------------------------------------------------------- Mars
def mars():
    S = Sphere(6, -68)
    P = S.P
    n1 = fbm(P, 3, 7, 1); n2 = fbm(P, 14, 6, 2); n3 = fbm(P, 50, 5, 3)
    c = ramp(0.5 + 0.28 * n1 + 0.12 * n2, [(0, "#985a38"), (0.45, "#b57248"), (0.75, "#c78a5e"), (1, "#d9a67c")])
    # bright dust: Tharsis, Chryse, Amazonis
    for la, lo, ra, ro, a in ((5, -110, 26, 28, .55), (26, -38, 11, 14, .4), (18, -150, 22, 18, .4), (-48, -42, 7, 9, .75), (2, -65, 8, 14, .3), (20, -75, 9, 11, .3)):
        c = mix(c, col("#dc9f68"), (a * blob(S, la, lo, ra, ro, 0, .7, .3, 11))[None])
    # classical albedo features (lat, lon, rlat, rlon, tilt, strength)
    dark = [(45, -28, 15, 17, 20, .95), (54, -60, 5, 17, 5, .5), (38, -50, 6, 6, 0, .55), (66, -70, 4, 60, 0, .5),           # Acidalium, Baltia, Boreosyrtis fringe
            (-24, -42, 13, 21, 5, .78), (-13, -52, 5, 9, 25, .95), (-7, -29, 9, 6, -30, .92), (-5, -4, 4, 13, 0, .95), (-22, -8, 9, 14, 0, .5),   # Erythraeum, Aurorae, Margaritifer, Meridiani, Noachis
            (-26.5, -87, 4.6, 6.5, 0, .95), (-17, -77, 2.0, 9, 10, .6), (-33, -72, 4, 14, 0, .5), (-12, -70, 1.7, 13, 5, .4),         # Solis Lacus (eye of Mars) and frame
            (-36, -118, 9, 27, 8, .8), (-30, -152, 8, 20, 12, .85), (-48, -95, 6, 20, 0, .5), (-58, -60, 6, 38, 0, .55), (-42, -22, 6, 18, 0, .5)]  # Sirenum, Memnonia
    D = np.zeros_like(n1)
    w = 0.50 * fbm(P, 3.2, 8, 5, .56)
    for la, lo, ra, ro, an, a in dark:
        D = 1 - (1 - D) * (1 - a * smooth(1.45, 0.55, S.ell(la, lo, ra, ro, an) + w))
    D = np.clip(D * (0.88 + 0.16 * n2 + 0.22 * n1), 0, 1)
    c = mix(c, ramp(0.5 + .4 * n2, [(0, "#41322e"), (1, "#654738")]), (np.clip(1.02 * D, 0, 1))[None])
    # relief: craters mostly on the southern highlands
    rough = np.clip(smooth(18, -12, S.lat + 9 * n1) * (1 - blob(S, 0, -110, 28, 30, 0, .4)) + 0.10, 0, 1)
    cr = [(a, b, r, d * (1 if a < 5 + 6 * math.sin(b / 9) and not (-140 < b < -75 and a > -28) else (.10 if r > 1.2 else .3))) for a, b, r, d in random_craters(6, 3400, 0.3, 3.6, 2.7, (0.2, 0.65))]
    named = [(-50, -43, 7.8, .45), (-51, -31, 1.9, .7), (46.5, -23, 2.2, .5), (-23.8, -33.5, 1.3, .6), (-8, -7.2, 1, .7), (-36, -81, 1.5, .6), (-44, -96, 1.4, .6)]
    h, _ = crater_field(S, cr + named)
    h = h + 0.16 * fbm(P, 12, 5, 7, .42) * (0.3 + 0.7 * rough)
    # volcanoes: broad shields with calderas
    calderas = np.zeros_like(h)
    for la, lo, r, cal in ((18.6, -133.8, 5.4, .85), (11.9, -104.5, 3.6, .55), (1.5, -112.8, 3.2, .75), (-8.4, -120, 3.7, 1.0), (40, -110, 7.5, .9), (25, -91, 1.7, .45), (24, -97, 1.2, .4), (13.5, -90, 1.4, .45), (2.8, -124, 1.1, .5), (5.8, -127, 1, .4)):
        d = S.dist(la, lo) / r * (1 + 0.08 * n2)
        h += 1.8 * np.clip(1 - d, 0, 1) ** 0.7 * min(r / 4, 1.2)
        q = smooth(cal * 1.12, cal * 0.9, S.dist(la, lo) * (1 + .06 * n3))
        calderas = np.maximum(calderas, q)
        h -= 1.4 * q
        c = mix(c, col("#b96f44"), (0.50 * smooth(1.05, .5, d))[None])
        c = mix(c, col("#eec398"), (0.28 * np.exp(-((d - 1.03) / .13) ** 2))[None])
    # canyons
    v = LonLat(4096); v2 = LonLat(4096)
    vm = [([(-101, -6.5), (-98, -7), (-95, -6.6)], 2.2), ([(-95, -7), (-88, -7.4), (-81, -8.7), (-74, -10.4)], 2.0), ([(-88, -5.8), (-80, -7), (-75, -8.2)], 1.0), ([(-78, -6.4), (-71, -6.2)], 2.4), ([(-74, -8.3), (-71, -9)], 2.2),
          ([(-77, -9.0), (-70, -10.2), (-65, -11.6), (-60, -13)], 2.4), ([(-76, -11), (-70, -12.8), (-64, -14)], 2.2), ([(-76, -5), (-71, -4.2)], 1.8), ([(-79, -.7), (-74, -1.2)], 1.6), ([(-60, -13.6), (-53, -14.4), (-46, -12.8)], 2.6), ([(-60, -11.6), (-55, -11)], 1.0), ([(-42, -14), (-38, -15.5)], 2.0), ([(-47, -9.5), (-42, -5)], 1.0), ([(-46, -13), (-40, -9.5), (-35, -3), (-30, 2)], 1.7), ([(-41, -6), (-38, 0)], 1.2), ([(-72, -8.2), (-66, -9.5)], .8)]
    for q, wd in vm:
        v.line(q, wd)
    for q, wd in (([(-32, 2), (-31, 9), (-34, 17), (-38, 24)], 1.8), ([(-42, -3), (-44, 6), (-46, 15), (-42, 22)], 1.6), ([(-60, 2), (-62, 10), (-66, 18), (-60, 25)], 1.3), ([(-70, 20), (-73, 26), (-60, 27)], .9), ([(-27, -10), (-22, 0), (-18, 6)], 1.2),
                  ([(-101, -7), (-104, -5), (-102, -10), (-107, -9)], .6), ([(-99, -4), (-104, -9), (-108, -6)], .5), ([(-97, -9), (-100, -11), (-105, -10)], .4)):
        v2.line(q, wd)
    wx = .9 * fbm(P, 11, 5, 8, .5); wy = .9 * fbm(P, 11, 5, 9, .5)
    can = smooth(.30, .75, sample(v.get(2.0), S.lon + wx, S.lat + wy)); rimc = smooth(.03, .5, sample(v.get(7), S.lon + wx, S.lat + wy))
    chn = smooth(.25, .8, sample(v2.get(3.0), S.lon + wx, S.lat + wy))
    h -= 2.2 * can
    c = mix(c, col("#d79862"), (0.18 * rimc * (1 - can))[None])
    c = mix(c, col("#5e3526"), (0.72 * can * (0.80 + .35 * n2 + .2 * n3))[None])
    c = mix(c, col("#8a5236"), (0.22 * chn * smooth(-.3, .5, n2 + n1))[None])
    # wind streaks, texture
    c = c * (1 + 0.07 * n3 + 0.05 * n2)[None]
    c = c * relief(S, h, 0.75, 0.5)[None]
    c = c * (1 - .28 * calderas)[None]
    # polar caps
    pn = S.lat + 2.4 * n1 + 1.6 * n2
    spiral = np.sin(np.radians(S.lon) * 3 + (90 - S.lat) * 0.75 + 1.2 * n1)
    cap = smooth(75.5, 77.5, pn)
    c = mix(c, col("#53392f"), (0.55 * np.exp(-((pn - 73.5) / 2.6) ** 2))[None])
    c = mix(c, col("#f1efe9") * (1 - 0.10 * smooth(.45, .95, spiral))[None], (0.96 * cap)[None])
    ps = S.lat - 2.0 * n1
    c = mix(c, col("#e9e2da"), (0.8 * smooth(-79, -82, ps))[None])
    # thin clouds
    cl = smooth(.30, 1.0, fbm(np.stack([P[0], P[1] * 1.8, P[2]]), 5, 6, 12, .6))
    where = np.maximum.reduce([blob(S, 2, -118, 12, 15, 0, .7), .8 * blob(S, 18.6, -136, 6, 7, 0, .7), smooth(58, 72, S.lat) * .7, .3 * blob(S, -48, -42, 10, 12, 0, .8), .4 * blob(S, 22, -92, 9, 9, 0, .7)])
    c = mix(c, col("#f3e2d2"), (0.62 * cl * where)[None])
    S.save("mars", c)


TABLE = dict(mercury=mercury, venus=venus, earth=earth, moon=moon, mars=mars)
if __name__ == "__main__":
    run(TABLE)
