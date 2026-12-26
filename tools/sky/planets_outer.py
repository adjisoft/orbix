"""Jupiter, Saturn, Uranus, Neptune, the big moons, Pluto and Ceres: unlit discs, north up."""
from skylib import *
from planets_inner import blob, sample_scalar


def bump(x, c, w):
    return np.exp(-((x - c) / w) ** 2)


# ---------------------------------------------------------------- Jupiter
def jupiter():
    S = Sphere(-4, 0)
    grs = (-22.5, 14.0)
    # alternating jets (deg / unit time) at the belt edges
    J = [(-60, 6), (-52, -4), (-43, 9), (-36, 7), (-32, -7), (-27, 9), (-17.5, -14), (-7, 26), (0, 18), (7, 26), (13, -5), (17.5, -9), (23.5, 24), (30.5, -5), (35, 8), (39.5, -5), (43, 8), (48, -4), (56, 6), (65, 3)]
    jets = lambda la: sum(a * np.exp(-((la - c) / 2.6) ** 2) for c, a in J)
    belt = lambda la: 0.35 + 1.1 * bump(la, -13, 5) + 0.7 * bump(la, 12, 5) + 0.5 * bump(la, -40, 12) + 0.6 * bump(la, 45, 12) - 0.25 * bump(la, 0, 4) - 0.25 * bump(la, 21, 3)
    wake = lambda la: np.maximum(0, bump(la, -14, 4.5))
    vort = [(grs[0], grs[1], 5.6, 9.6, 16)]
    ovals = [(-33.3, -52, 2.7, 4.2), (-33.5, 48, 1.5, 2.2), (-40.5, -34, 1.7, 2.3), (-40.8, -18, 1.7, 2.3), (-40.4, -3, 1.6, 2.2), (-41, 26, 1.7, 2.4), (-40.6, 43, 1.6, 2.2), (-40.7, 62, 1.6, 2.2)]
    vort += [(a, b, c * 1.2, d * 1.2, 9) for a, b, c, d in ovals]
    barges = [(14.8, -30, 1.1, 3.4), (15, 22, 1.1, 3.0), (14.6, 58, 1.0, 3.0)]
    vort += [(a, b, 1.3, 3.2, 6) for a, b, _, _ in barges]
    g = np.random.default_rng(5)
    for _ in range(34):                                             # turbulent wake west of the spot
        vort.append((g.uniform(-18, -9.5), grs[1] - g.uniform(11, 75), g.uniform(1.0, 2.2), g.uniform(1.4, 3.2), g.uniform(-9, 9)))
    for _ in range(60):
        la = g.choice([g.uniform(-62, -36), g.uniform(33, 66)])
        vort.append((la, g.uniform(-100, 100), g.uniform(.9, 1.9), g.uniform(1.2, 2.4), g.uniform(-6, 6)))
    fl = Flow(jets, [(7, 7.0, 1, belt), (15, 3.4, 2, belt), (32, 1.3, 3, belt)], vort, w=2048)
    lo, la = fl.back(S.lon, S.lat, 1.5, 60)
    lo2, la2 = fl.back(S.lon, S.lat, 0.55, 30)
    # the northern edge of the South Equatorial Belt's zone bends around the spot: hollow
    d0 = np.hypot((S.lon - grs[1]) / 17.0, (S.lat - grs[0]) / 9.4)
    P = unit(la, lo).astype(F); P2 = unit(la2, lo2).astype(F)
    Q = np.stack([P[0] * .30, P[1] * 1.6, P[2] * .30]); Q2 = np.stack([P2[0] * .40, P2[1] * 1.5, P2[2] * .40])
    f1 = fbm(Q, 7, 7, 11, .60); f2 = fbm(Q2, 14, 6, 12, .62); f3 = fbm(P2, 34, 4, 13)
    lat = la + 1.6 * f1 * np.clip(0.4 + abs(la) / 40, 0, 1.2)
    # colour profile, south to north
    c = ramp(lat, [(-90, "#8f8a84"), (-66, "#a39a8e"), (-58, "#b3a694"), (-52, "#a08d78"), (-47, "#c4b398"), (-42, "#a98f73"), (-37.5, "#d6c6aa"), (-34, "#c9b18d"), (-31, "#a87f5b"), (-28.5, "#b98f69"),
                   (-26.5, "#e4d6bc"), (-21, "#efe4cd"), (-19, "#d9bd96"), (-17.5, "#9f7252"), (-14, "#8d5d42"), (-11, "#b58963"), (-9, "#8f6043"), (-7, "#b68a62"), (-5.2, "#e6d6b6"), (-1, "#f1e6cf"), (0.3, "#dfcba6"), (2, "#f0e4cb"), (5.5, "#e3d0ad"),
                   (7.5, "#976a52"), (10, "#8b563e"), (14, "#986144"), (17, "#b07b55"), (18.6, "#e3d2b1"), (22, "#eee3cb"), (24.5, "#c8925f"), (26.5, "#dcc4a0"), (29, "#a98560"), (32, "#d9c8ab"), (36, "#b39877"), (40, "#cfbfa4"), (45, "#a8937a"), (52, "#b7a892"), (60, "#9c9184"), (72, "#8c8780"), (90, "#807c78")])
    tex = 0.105 * f1 + 0.095 * f2 + 0.035 * f3
    c = c * (1 + tex)[None]
    brown = smooth(0.05, 0.9, f2) * np.clip(belt(la), 0, 1)
    c = mix(c, col("#6f3f28"), (0.34 * brown * (bump(la, -13, 5.5) + bump(la, 12, 5.5)))[None])
    pale = smooth(0.15, 1.0, -f2 + .4 * f1)
    c = mix(c, col("#f1e4cc"), (0.55 * pale * np.clip(bump(la, -13.5, 5) + .5 * bump(la, 11, 6), 0, 1))[None])
    # equatorial festoons and hot spots, blue-grey
    ph = np.radians(S.lon * 11 + 24 * np.sin(np.radians(S.lon * 2.3)) + 28 * f1)
    hot = np.exp(-((S.lat - 6.9 + .5 * f1) / 1.15) ** 2) * smooth(.35, .95, np.sin(ph))
    fest = np.exp(-((S.lat - 3.6) / 2.4) ** 2) * smooth(.62, .98, np.sin(ph - (S.lat - 7) * 0.62 + .8 * f2))
    c = mix(c, col("#5f7488"), (np.clip(.80 * hot + .46 * fest, 0, .9))[None])
    # polar mottling
    pol = smooth(48, 66, abs(la)) * .5
    c = mix(c, col("#8b8b8c"), (pol * (0.6 + .3 * f2))[None])
    # Great Red Spot: white hollow, dark rim, brick red spiral core
    dx = (S.lon - grs[1]) * math.cos(math.radians(grs[0])); dy = S.lat - grs[0]
    q = np.hypot(dx / 9.6, dy / 5.6); an = np.arctan2(dy / 5.6, dx / 9.6)
    sp = fbm(np.stack([np.cos(an - 3.4 * q) * .5, np.sin(an - 3.4 * q) * .5, q * 3.2]), 1.7, 5, 21)
    collar = smooth(1.42, 1.12, np.hypot(dx / 10.6, (dy - .3) / 6.4) + .07 * f2)
    c = mix(c, col("#efe3cc") * (1 + .05 * f2)[None], (0.72 * collar)[None])
    body = smooth(1.05, .92, q + .035 * sp)
    red = ramp(q + .20 * sp, [(0, "#b65a40"), (.3, "#b9583d"), (.55, "#c26c4c"), (.72, "#b85f42"), (.86, "#c97f5c"), (.99, "#d39c76")])
    c = mix(c, saturate(red, .90) * (1 + .10 * sp + .05 * f2)[None], (.96 * body)[None])
    c = c * (1 - .20 * np.exp(-((q - 1.03) / .055) ** 2))[None]
    for la0, lo0, ra, ro in ovals:                                  # white ovals, one reddish
        e = np.hypot((S.lon - lo0) * math.cos(math.radians(la0)) / ro, (S.lat - la0) / ra)
        c = c * (1 - .16 * np.exp(-((e - 1.25) / .24) ** 2))[None]
        c = mix(c, col("#d79a72" if ra > 2.5 else "#f3ebda"), (.80 * smooth(1.15, .55, e))[None])
    for la0, lo0, ra, ro in barges:
        e = np.hypot((S.lon - lo0) * .97 / ro, (S.lat - la0) / ra)
        c = mix(c, col("#5c3020"), (.75 * smooth(1.2, .5, e))[None])
    S.save("jupiter", saturate(c, 1.04))


# ---------------------------------------------------------------- Saturn
def saturn():
    S = Sphere(14, 0)
    jets = lambda la: 30 * bump(la, 0, 12) + sum(5 * bump(la, c, 3) * s for c, s in ((28, -1), (35, 1), (42, -1), (50, 1), (60, 1), (-28, -1), (-36, 1), (-45, -1)))
    amp = lambda la: .45 + .5 * bump(la, 38, 7) + .3 * bump(la, -36, 8)
    fl = Flow(jets, [(8, 2.6, 1, amp), (18, 1.2, 2, amp), (36, .45, 3, amp)], [(35, -28, 2, 4, 5), (41, 22, 1.4, 2.4, -4), (38, 55, 1.4, 2.6, 4), (-34, 10, 1.6, 3, -5)], w=2048)
    lo, la = fl.back(S.lon, S.lat, 1.6, 40)
    P = unit(la, lo).astype(F); Q = np.stack([P[0] * .18, P[1] * 1.8, P[2] * .18])
    f1 = fbm(Q, 6, 6, 4, .6); f2 = fbm(np.stack([P[0] * .3, P[1] * 1.4, P[2] * .3]), 20, 5, 5, .6)
    lat = la + .9 * f1
    c = ramp(lat, [(-80, "#a98f63"), (-60, "#c2a671"), (-52, "#ceb27c"), (-46, "#bd9e68"), (-40, "#d2b783"), (-35, "#bf9f6a"), (-30, "#d8be8b"), (-24, "#c9a975"), (-18, "#d3b684"), (-13, "#c7a470"), (-8, "#e6d2a2"), (0, "#f3e4bd"), (7, "#ecdaae"),
                   (11, "#d8bd8a"), (15, "#c7a673"), (19, "#d9c08e"), (24, "#c9ac79"), (29, "#dcc594"), (34, "#c2a675"), (38, "#d0b887"), (43, "#b9a075"), (48, "#c9b48a"), (54, "#b5a37d"), (60, "#c0b08c"), (66, "#a89f82"), (72, "#b0a586"), (76.5, "#8f8d78"), (80, "#a09a7e"), (90, "#77786a")])
    fine = noise(np.stack([np.zeros_like(la), np.radians(la), np.full_like(la, .3)]), 26, 9) * .030 + noise(np.stack([np.zeros_like(la), np.radians(la), np.full_like(la, .7)]), 55, 10) * .020
    c = c * (1 + .045 * f1 + .030 * f2 + fine)[None]
    # hexagon around the north pole
    colat = 90 - S.lat; a = (np.radians(S.lon) + .3) % (math.pi / 3) - math.pi / 6
    hx = colat * np.cos(a) / math.cos(math.pi / 6)
    c = c * (1 - .16 * np.exp(-((hx - 13.2) / .9) ** 2) - .05 * smooth(13.5, 12.5, hx))[None]
    e = np.hypot((S.lon + 28) * .82 / 4.2, (S.lat - 35) / 1.9)
    c = mix(c, col("#efe2bd"), (.55 * smooth(1.2, .5, e))[None])
    S.save("saturn", saturate(c, .97))


def uranus():
    S = Sphere(28, 0)
    fl = Flow(lambda la: 14 * np.cos(np.radians(la * 3)), [(5, 3, 1, None), (12, 1, 2, None)])
    lo, la = fl.back(S.lon, S.lat, 1.2, 25)
    P = unit(la, lo).astype(F); Q = np.stack([P[0] * .25, P[1] * 1.7, P[2] * .25])
    f = fbm(Q, 5, 5, 3)
    t = .42 + .05 * f + .34 * smooth(28, 58, la + 2 * f) - .07 * bump(la, 24, 7) + .05 * bump(la, 5, 6) - .06 * bump(la, -20, 12) + .02 * np.sin(np.radians(la * 14))
    c = ramp(t, [(0, "#7fb9c4"), (.35, "#96cdd4"), (.6, "#aeddde"), (.9, "#cbebe8")])
    for a, b, ra, ro, k in ((31, -34, .9, 3.6, .55), (27, 24, .8, 2.8, .4), (33, 6, .6, 2.2, .35), (-28, 30, .8, 3, .3)):
        c = mix(c, col("#eefaf8"), (k * smooth(1.4, .2, np.hypot((S.lon - b) / ro, (S.lat - a) / ra) + .3 * f))[None])
    S.save("uranus", c)


def neptune():
    S = Sphere(-20, 0)
    gds = (-20, -14)
    fl = Flow(lambda la: -26 * bump(la, 0, 26) + 18 * bump(la, -65, 14) + 16 * bump(la, 65, 14), [(5, 5, 1, None), (13, 2, 2, None), (28, .6, 3, None)], [(gds[0], gds[1], 6.5, 14, 16), (-54, 24, 3, 5, 7)], w=2048)
    lo, la = fl.back(S.lon, S.lat, 1.2, 40)
    P = unit(la, lo).astype(F); Q = np.stack([P[0] * .22, P[1] * 1.7, P[2] * .22])
    f = fbm(Q, 5, 6, 3, .58); f2 = fbm(Q, 16, 6, 4, .6)
    t = .50 + .16 * f + .07 * f2 + .10 * bump(la, -5, 8) - .12 * bump(la, -58, 9) - .09 * bump(la, 28, 9) + .13 * smooth(-66, -80, la) + .06 * bump(la, -38, 5)
    c = ramp(t, [(0, "#26488f"), (.35, "#3a69b4"), (.6, "#5088cb"), (.85, "#74a9de"), (1.1, "#a5cbec")])
    for a, b, ra, ro, k in ((gds[0], gds[1], 5.6, 12, .72), (-54, 24, 2.4, 4, .6)):
        e = np.hypot((S.lon - b) * math.cos(math.radians(a)) / ro, (S.lat - a) / ra) + .08 * f2
        c = mix(c, col("#203c78") * (1 + .10 * f2)[None], (k * smooth(1.18, .72, e))[None])
    # methane cirrus, streaked along the wind
    st = ridged(np.stack([S.P[0] * .5, S.P[1] * 2.4, S.P[2] * .5]), 7, 5, 8, .55)
    cir = np.zeros_like(f)
    for a, b, ra, ro, k in ((-28.5, -12, 1.9, 13, 1), (-31, -20, 1.0, 9, .8), (-40, 34, 1.5, 9, .8), (-42, 20, 1.2, 14, .5), (27, -20, 1.6, 17, .75), (30, 10, 1.1, 12, .7), (-70, 0, 1.6, 22, .6), (-54, 24.5, .8, 1.6, 1), (3, 40, 1, 10, .4)):
        cir = np.maximum(cir, k * smooth(1.5, .1, np.hypot((S.lon - b) / ro, (S.lat - a + (S.lon - b) * .03) / ra) + .35 * f2))
    c = mix(c, col("#f2f8fd"), (.92 * np.clip(cir * (.40 + 1.0 * st), 0, 1))[None])
    S.save("neptune", c)


# ---------------------------------------------------------------- Io
def io():
    S = Sphere(0, 110)                 # sub-observer longitude 250 W; west longitude w -> lon -w
    W = lambda w: -w
    P = S.P
    n1 = fbm(P, 3, 6, 1); n2 = fbm(P, 10, 6, 2, .58); n3 = fbm(P, 40, 4, 3)
    L = abs(S.lat) + 9 * n1
    c = ramp(.55 + .28 * n1 + .20 * n2, [(0, "#ad7a34"), (.3, "#d0a548"), (.52, "#e4c866"), (.78, "#f0e196"), (1, "#f7f1c8")])
    so2 = smooth(.15, .75, fbm(P, 2.4, 7, 6, .58) + .35 * np.exp(-(S.lat / 28) ** 2) - .1)
    c = mix(c, col("#f4efdb"), (.72 * so2 * smooth(58, 35, L))[None])
    c = mix(c, ramp(.5 + .4 * n2, [(0, "#6e4a2a"), (1, "#a8793f")]), (.80 * smooth(34, 66, L))[None])
    c = mix(c, col("#c98a3a"), (.55 * smooth(.1, .8, fbm(P, 2.6, 7, 10, .58)))[None])
    c = mix(c, col("#9c9a52"), (.42 * smooth(.2, .9, fbm(P, 4, 5, 9)))[None])
    # paterae and flows: dark irregular spots with coloured halos
    g = np.random.default_rng(12)
    spots = [(-18.7, W(255), 2.2, 1), (13, W(309), 4.6, 2), (-1.5, W(153), 1.6, 3), (-20, W(160), 2.3, 1), (-27, W(209), 1.8, 1), (-39, W(272), 2.4, 1), (62, W(123), 3, 0), (9, W(207), 2.2, 0), (28, W(214), 1.8, 0), (-33, W(233), 1.7, 0),
             (24, W(240), 2.2, 0), (43, W(263), 2.2, 0), (13, W(275), 1.8, 0), (-4, W(231), 1.2, 0), (-50, W(292), 3, 0), (-9, W(283), 1.4, 0), (4, W(193), 1.3, 3), (45, W(208), 1.8, 0), (-52, W(240), 2.0, 0), (-10, W(196), 1.6, 1)]
    for _ in range(150):
        spots.append((math.degrees(math.asin(g.uniform(-.97, .97))), W(g.uniform(160, 340)), .28 + 1.5 * g.random() ** 2.6, int(g.choice([0, 0, 0, 1, 4]))))
    for i, (a, b, r, kind) in enumerate(spots):
        d = S.dist(a, b)
        if kind == 1:
            c = mix(c, col("#c9542a"), (.62 * np.exp(-(d / (r * 1.9)) ** 2) * (.7 + .5 * n2))[None])
        if kind == 3:
            c = mix(c, col("#f8f6ea"), (.85 * np.exp(-((d - r * 4.2) / (r * 1.3)) ** 2) * np.clip(.8 + .6 * n2, 0, 1))[None])
        if kind == 4:
            c = mix(c, col("#e08c33"), (.5 * np.exp(-(d / (r * 2.6)) ** 2))[None])
        an = g.uniform(-60, 60)
        if kind == 2:                  # Loki: horseshoe lava lake around an island
            e = S.ell(a, b, r, r * 1.1) + .10 * n2
            k = smooth(1.08, .92, e) * (1 - smooth(.62, .5, S.ell(a + 1.0, b + .8, r, r) + .08 * n2))
        else:
            k = smooth(1.12, .88, S.ell(a, b, r, r * g.uniform(.45, 1.0), an) + .42 * n2 + .16 * n3)
        c = mix(c, col("#2b1d16" if i % 3 else "#3a2a1a"), (.90 * k)[None])
        if r > 1.4 and i % 2 == 0:
            c = mix(c, col("#d2541f"), (.75 * k * np.exp(-(S.dist(a + .4 * r, b) / (r * .32)) ** 2))[None])
    d = S.dist(-18.7, W(255)) * (1 + .05 * n1); b = S.bearing(-18.7, W(255))
    stre = fbm(np.stack([np.cos(b) * 2.2, np.sin(b) * 2.2, d * .03]), 2.4, 5, 15)
    ring = np.exp(-((d - 18.5 - 1.2 * stre) / 3.4) ** 2)
    c = mix(c, col("#c34a24"), (np.clip(ring * (.72 + .28 * stre), 0, .88))[None])
    c = mix(c, col("#d98a45"), (.35 * smooth(18, 6, d) * smooth(0, 5, d) * (.8 + .4 * stre))[None])
    # mountains and faint relief
    h, _ = crater_field(S, [])
    h = .06 * fbm(P, 9, 6, 20, .45)
    c = c * relief(S, h, .7, .4)[None] * (1 + .04 * n3)[None]
    S.save("io", saturate(c, .93))


# ---------------------------------------------------------------- Europa
def europa():
    S = Sphere(3, 88)                  # trailing hemisphere, 272 W
    P = S.P
    n1 = fbm(P, 2.4, 7, 1, .56); n2 = fbm(P, 12, 6, 2, .58); n3 = fbm(P, 45, 5, 3)
    c = ramp(.55 + .28 * n1 + .14 * n2, [(0, "#b9a58c"), (.4, "#d3c7b4"), (.7, "#e4ded1"), (1, "#f3f1ea")])
    chaos = smooth(-.05, .75, fbm(P, 3.4, 8, 5, .62) + .75 * np.exp(-(S.dist(-4, 90) / 38) ** 2) - .32)
    c = mix(c, ramp(.5 + .45 * n2, [(0, "#7f5335"), (1, "#a97c56")]), (.70 * chaos * (.75 + .3 * n3))[None])
    c = mix(c, col("#dfe6ea"), (.45 * smooth(45, 75, abs(S.lat) + 8 * n1))[None])
    # lineae: great and small circle arcs drawn as streaks in rotated frames
    g = np.random.default_rng(21)
    wob = .010 * fbm(P, 5, 5, 7, .55)
    along = fbm(P, 7, 5, 8)
    line_h = np.zeros_like(n1)

    def linea(lat, lon, az, width, strength, bend=0.0, length=70, double=False, hexv="#8a5433"):
        nonlocal c, line_h
        p = unit(lat, lon); a = math.radians(az)
        e = np.array([math.cos(math.radians(lon)), 0, -math.sin(math.radians(lon))]); nn = np.cross(p, e)
        t = e * math.sin(a) + nn * math.cos(a); q = np.cross(p, t)
        s = sum(P[i] * F(q[i]) for i in range(3)); u = sum(P[i] * F(t[i]) for i in range(3)); v = sum(P[i] * F(p[i]) for i in range(3))
        arc = np.arctan2(u, v)
        s = s - F(bend) * arc * arc + wob
        w = math.radians(width)
        near = np.exp(-(arc / math.radians(length)) ** 6) * (v > -.2)
        fade = np.clip(.75 + .5 * along, .15, 1.1)
        k = np.exp(-(s / w) ** 2)
        c = mix(c, col(hexv), np.clip(strength * k * near * fade, 0, 1)[None])
        if double:
            mid = np.exp(-(s / (w * .30)) ** 2)
            c = mix(c, col("#d8c6ae"), (.6 * strength * mid * near)[None])
            line_h += .10 * (np.exp(-((abs(s) - w * .6) / (w * .35)) ** 2)) * near
    for a in ((22, 80, 62, .55, .9, .22, 60, True), (32, 95, 75, .5, .85, -.18, 60, True), (12, 70, 108, .5, .8, .14, 70, True), (-6, 90, 40, .45, .8, -.1, 60, True), (-18, 110, 130, .5, .8, .16, 60, True), (45, 70, 95, .45, .7, .2, 60, True),
              (-30, 80, 85, .45, .7, -.2, 60, True), (0, 60, 160, .45, .75, .12, 60, True), (8, 118, 12, .5, .8, -.15, 60, True), (55, 110, 70, .4, .7, .2, 50, True), (-42, 100, 98, .7, .35, .12, 40, False, "#f4f2ec"), (-15, 58, 55, .4, .7, .2, 50, True)):
        linea(*a)
    for _ in range(120):
        linea(math.degrees(math.asin(g.uniform(-.95, .95))), 88 + g.uniform(-85, 85), g.uniform(0, 180), g.uniform(.10, .26), g.uniform(.25, .65), g.uniform(-.35, .35), g.uniform(12, 50), False, ["#8f5c3a", "#a2714e", "#77513a", "#f1ece2"][int(g.integers(0, 4))])
    h, _ = crater_field(S, [(a, b, r, d * .5) for a, b, r, d in random_craters(3, 60, .3, .9, 2.5)] + [(-25.2, 88.6, 1.1, .8), (-16.7, 28, 1, .6)])
    h += line_h + .016 * fbm(P, 22, 5, 9, .5) * (1 + chaos)
    b = np.maximum(rays(S, -25.2, 88.6, 24, 3, 30, .09, 1.3), .7 * rays(S, 10, 135, 7, 4, 16, .15, .8))
    c = mix(c, col("#f8f7f3"), (.75 * b * smooth(.4, 1.6, S.dist(-25.2, 88.6)))[None])
    c = c * relief(S, h, .7, .5)[None]
    S.save("europa", c)


# ---------------------------------------------------------------- Ganymede
def ganymede():
    S = Sphere(8, -140)
    W = lambda w: -w
    P = S.P
    n1 = fbm(P, 3, 7, 1, .55); n2 = fbm(P, 13, 6, 2, .58); n3 = fbm(P, 45, 5, 3)
    w = .16 * n1 + .14 * fbm(P, 6, 6, 4, .5)
    dark = np.zeros_like(n1)
    polys = [[(-172, 46), (-158, 60), (-135, 62), (-112, 52), (-103, 38), (-112, 20), (-130, 8), (-148, 14), (-165, 25)],                 # Galileo Regio
             [(-206, 32), (-190, 20), (-178, 4), (-184, -18), (-200, -26), (-215, -8)], [(-184, 26), (-172, 14), (-168, 2), (-178, 8)],   # Marius Regio
             [(-118, -6), (-96, -2), (-84, -20), (-96, -38), (-114, -30)], [(-88, 26), (-70, 30), (-62, 12), (-78, 4), (-92, 12)],            # Nicholson, Perrine
             [(-160, -38), (-140, -34), (-128, -48), (-150, -56)], [(-150, -4), (-138, -6), (-128, -18), (-142, -20)]]
    for q in polys:
        m = LonLat(2048); m.fill(q)
        dark = np.maximum(dark, smooth(.25, .70, sample(m.get(9), S.lon + 6 * w / np.maximum(.3, np.cos(np.radians(S.lat))), S.lat + 5 * fbm(P, 8, 6, 6, .6) * .5)))
    bright = ramp(.5 + .3 * n1 + .2 * n2, [(0, "#948b80"), (.5, "#b5ada1"), (1, "#d3cdc3")])
    dk = ramp(.5 + .3 * n2 + .2 * n1, [(0, "#4f463d"), (.6, "#6f6458"), (1, "#8d8173")])
    # sulci: bright grooved lanes that cut the dark terrain
    groove = np.zeros_like(n1); lanes = np.zeros_like(n1)
    f1, f2, val = worley(warp(P, .10, 3, 14), 2.7, 9)
    lanes = smooth(.16, .03, f2 - f1 + .10 * n2)
    ang = val * 31.0
    phase = (P[0] * np.cos(ang) + P[1] * np.sin(ang) + P[2] * np.sin(ang * 1.7)) * (170 + 130 * val) + 5 * n1
    groove = np.sin(phase) * (1 - dark) * np.clip(.35 + .8 * fbm(P, 5, 4, 15), 0, 1)
    dark = dark * (1 - .60 * lanes)
    furrow = np.sin(S.dist(-22, W(180) + 0) * 2.6 + 3 * n1) * dark
    c = mix(bright, dk, (.88 * dark)[None])
    c = c * (1 + .035 * groove + .05 * furrow)[None]
    c = mix(c, col("#d9dadb"), (.55 * smooth(44, 62, abs(S.lat) + 8 * n1))[None])
    cr = random_craters(7, 2600, .3, 3.0, 2.7, (.25, .7))
    h, _ = crater_field(S, cr)
    h += .012 * groove + .035 * fbm(P, 16, 4, 8, .45)
    c = c * relief(S, h, .55, .75)[None]
    b = np.zeros_like(n1); g = np.random.default_rng(4)
    for a in ((-38, W(166), 26, 1, 34, .08, 2.2, 1.0), (11, W(110), 12, 2, 20, .12, 1.2, .8), (16, W(125), 6, 3, 14, .16, .8, .8), (-62, W(110), 12, 4, 16, .11, 1.1, .7), (30, W(188), 10, 5, 16, .13, 1.0, .8), (-12, W(100), 7, 6, 14, .16, .9, .7), (42, W(90), 9, 7, 16, .13, .9, .8)):
        b = np.maximum(b, a[-1] * rays(S, *a[:-1]))
    for _ in range(120):
        b = np.maximum(b, g.uniform(.3, .95) * np.exp(-(S.dist(math.degrees(math.asin(g.uniform(-1, 1))), g.uniform(-230, -50)) / g.uniform(.4, 1.3)) ** 2))
    c = mix(c, col("#f0eeea"), (.75 * b)[None])
    S.save("ganymede", c)


# ---------------------------------------------------------------- Callisto
def callisto():
    S = Sphere(12, -72)
    W = lambda w: -w
    P = S.P
    n1 = fbm(P, 3, 7, 1, .56); n2 = fbm(P, 14, 6, 2, .6); n3 = fbm(P, 50, 4, 3)
    c = ramp(.45 + .30 * n1 + .22 * n2, [(0, "#3f3831"), (.4, "#5a5047"), (.75, "#746759"), (1, "#94877a")])
    b = np.zeros_like(n1)
    for la, lo, core, out, step in ((14.7, W(56), 8.5, 38, 1.55), (32.2, W(142), 5, 20, 1.6)):   # Valhalla, Asgard
        d = S.dist(la, lo) * (1 + .035 * n1) + .5 * n2
        c = mix(c, col("#b7aa98"), (.62 * smooth(core * 1.25, core * .55, d + 1.2 * n1))[None])
        an = S.bearing(la, lo)
        br = fbm(np.stack([np.cos(an) * 2, np.sin(an) * 2, d * .22]), 2.2, 5, 11)
        rings = smooth(.35, .95, np.sin(d / step * 2 * math.pi + .8 * br)) * smooth(core * .9, core * 1.3, d) * smooth(out, core * 1.6, d)
        b = np.maximum(b, .48 * rings * np.clip(.75 + .7 * br, 0, 1))
    c = mix(c, col("#bdb1a0"), b[None])
    cr = random_craters(17, 7000, .3, 3.2, 2.6, (.35, .9))
    h, _ = crater_field(S, cr)
    c = c * relief(S, h + .04 * fbm(P, 16, 4, 6, .45), .5, .8)[None]
    g = np.random.default_rng(2); f = np.zeros_like(n1)
    for _ in range(1500):                                          # frost on crater rims: "sprinkled with lights"
        la, lo = math.degrees(math.asin(g.uniform(-1, 1))), g.uniform(-165, 20)
        v = S.view(la, lo)
        if v[2] < .03:
            continue
        r = .20 + .9 * g.random() ** 7; R = S.R * math.radians(r) * 3 + 2
        cx, cy = v[0] * S.R + S.n / 2, S.n / 2 - v[1] * S.R
        sl = (slice(max(0, int(cy - R)), int(cy + R) + 1), slice(max(0, int(cx - R)), int(cx + R) + 1))
        d = np.degrees(np.sqrt(sum((S.V[(i, *sl)] - v[i]) ** 2 for i in range(3)))) / r
        f[sl] = np.maximum(f[sl], g.uniform(.25, .9) * np.exp(-((d - .6) / .5) ** 2))
    for a in ((43, W(130), 7, 1, 16, .15, 1.0, .9), (-28, W(48), 9, 2, 18, .14, 1.1, .85), (5, W(100), 6, 3, 14, .18, .8, .8), (-5, W(34), 8, 4, 16, .14, 1, .8), (-52, W(90), 11, 5, 18, .12, 1.2, .8), (56, W(70), 8, 6, 14, .14, 1, .8), (-14, W(76), 5, 7, 12, .2, .8, .9)):
        f = np.maximum(f, a[-1] * rays(S, *a[:-1]))
    c = mix(c, col("#e2dcd0"), (.82 * f)[None])
    S.save("callisto", c)


# ---------------------------------------------------------------- Titan
def titan():
    S = Sphere(8, -110)
    P = S.P
    n1 = fbm(P, 2.2, 6, 1, .55); n2 = fbm(P, 6, 6, 2, .58)
    c = ramp(.55 + .10 * n1 + .010 * S.lat, [(0, "#c08a35"), (.45, "#d9a44a"), (.8, "#e6b960"), (1.2, "#eac878")])
    # surface seen dimly through the haze: Xanadu bright, Shangri-La and Belet dune seas dark
    dk = np.zeros_like(n1); w = .5 * fbm(P, 3.5, 7, 3, .56)
    for la, lo, ra, ro, a in ((-8, -160, 11, 24, 1), (-6, 175, 9, 14, .8), (-10, -50, 7, 14, .8), (2, -20, 8, 14, .7), (72, -110, 9, 40, .5)):
        dk = np.maximum(dk, a * smooth(1.35, .65, S.ell(la, lo, ra, ro) + w))
    br = smooth(1.35, .6, S.ell(-10, -100, 14, 22) + w)
    c = mix(c, col("#8d5a22"), (.46 * dk * (.85 + .2 * n2))[None])
    c = mix(c, col("#f0d291"), (.38 * br * (.85 + .3 * n2))[None])
    st = fbm(np.stack([P[0] * .3, P[1] * 2, P[2] * .3]), 3.5, 5, 6)
    c = c * (1 + .035 * st + .02 * n2)[None]
    c = mix(c, col("#b57a3a"), (.42 * smooth(58, 74, S.lat + 2 * st))[None])
    haze = (1 - S.mu) ** 2.2                                        # thick haze softens the limb
    c = mix(c, col("#d99a4a"), (.75 * haze)[None])
    c = mix(c, col("#b98bb0"), (.30 * smooth(.965, .997, S.r))[None])   # detached violet haze layer
    S.save("titan", saturate(c, .88))


# ---------------------------------------------------------------- Triton
def triton():
    S = Sphere(-24, 10)
    P = S.P
    n1 = fbm(P, 3, 7, 1, .56); n2 = fbm(P, 14, 6, 2, .6); n3 = fbm(P, 45, 4, 3)
    edge = S.lat + 10 * n1 + 5 * fbm(P, 9, 6, 4, .6)
    cap = smooth(-6, -14, edge)
    f1, f2, _ = worley(warp(P, .05, 6, 9), 13, 5)
    cell = f2 - f1
    cant = ramp(.45 + .35 * n2 + .3 * n1, [(0, "#8f8f8c"), (.5, "#a9aca9"), (1, "#c2c6c2")]) * (1 - .15 * smooth(.16, .02, cell))[None]
    c = ramp(.5 + .3 * n1 + .2 * n2, [(0, "#c49f8f"), (.4, "#dcbfae"), (.7, "#ead6c9"), (1, "#f5ebe3")])
    c = mix(c, col("#cf9c8a"), (.55 * smooth(.0, .8, fbm(P, 4, 7, 7, .6)))[None])
    c = mix(c, col("#faf3ec"), (.55 * smooth(.15, .9, fbm(P, 3.2, 7, 17, .6)))[None])
    c = mix(cant, c, cap[None])
    c = mix(c, col("#c5d3d6"), (.60 * np.exp(-((edge + 3) / 4.5) ** 2))[None])      # bluish fringe
    h = .20 * (smooth(0, .35, cell) * (1 - cap)) + .03 * fbm(P, 14, 5, 8, .45)
    li = LonLat(2048)
    for q in ([(-60, 10), (-20, 18), (25, 12), (70, 22)], [(-30, -5), (0, 20), (20, 50)], [(40, -4), (30, 25), (10, 45)], [(-70, 30), (-30, 36), (15, 30), (60, 40)], [(60, 0), (75, 25), (80, 50)]):
        li.line(q, .55)
    h += .55 * S.map(li.get(1.5))
    hc, _ = crater_field(S, random_craters(9, 260, .3, 1.2, 2.6, (.2, .5)))
    c = c * relief(S, h + hc, .7, .6)[None]
    g = np.random.default_rng(6); k = np.zeros_like(n1)              # geyser streaks, blown to the north-east
    for _ in range(110):
        la, lo = -g.uniform(18, 68), g.uniform(-75, 95)
        d = S.dist(la, lo); b = S.bearing(la, lo) - math.radians(55 + g.uniform(-14, 14))
        x, y = d * np.cos(b), d * np.sin(b); L = g.uniform(3, 10)
        k = np.maximum(k, g.uniform(.45, 1) * smooth(-.4, .4, x) * np.exp(-(x / L) ** 2) * np.exp(-(y / (.45 + .17 * np.maximum(x, 0))) ** 2))
    c = mix(c, col("#5c4b48"), (np.clip(k * (.85 + .5 * n3), 0, 1) * .62)[None])
    S.save("triton", c * 0.97)


# ---------------------------------------------------------------- Pluto
def pluto():
    S = Sphere(16, 168)
    P = S.P
    n1 = fbm(P, 3, 7, 1, .56); n2 = fbm(P, 12, 6, 2, .6); n3 = fbm(P, 45, 5, 3)
    lat = S.lat
    wx = 2.4 * fbm(P, 7, 6, 4, .6); wy = 2.4 * fbm(P, 7, 6, 5, .6)

    def poly(pts, s=3, wob=1.0, soft=.12):
        m = LonLat(2048); m.fill(pts)
        lo = (S.lon + 360) % 360
        return smooth(.5 - soft, .5 + soft, sample(m.get(s), lo + wob * wx / np.maximum(.35, np.cos(np.radians(lat))), lat + wob * wy))
    c = ramp(.52 + .30 * n1 + .16 * n2, [(0, "#94755c"), (.42, "#b99c80"), (.75, "#d0b99f"), (1, "#e4d6c3")])
    c = mix(c, ramp(.5 + .4 * n2, [(0, "#b79a6d"), (1, "#d9c193")]), (.75 * smooth(48, 68, lat + 7 * n1))[None])      # Lowell Regio
    c = mix(c, col("#8d7564"), (.40 * smooth(.2, .9, fbm(P, 3.2, 6, 8)) * smooth(60, 35, lat))[None])
    dark = np.maximum.reduce([poly([(62, 2), (82, 8), (104, 4), (126, 4), (144, 8), (158, 1), (162, -9), (152, -20), (132, -22), (112, -20), (92, -18), (72, -16)]),          # Belton (Cthulhu)
                              .85 * poly([(212, -13), (222, -10), (232, -14), (226, -22), (214, -20)]), .8 * poly([(238, -6), (252, -2), (258, -14), (242, -16)])])
    c = mix(c, ramp(.5 + .5 * n2, [(0, "#3a241d"), (.6, "#5d3b2d"), (1, "#80563f")]), (.93 * dark)[None])
    c = mix(c, col("#cdb7a0"), (.35 * smooth(-28, -48, lat + 6 * n1))[None])
    cr = random_craters(9, 1500, .3, 3.6, 2.5, (.3, .8))
    west = poly([(159, 36), (164, 44), (173, 47.5), (182, 45), (188.5, 38), (191, 29), (190, 18), (187, 8), (182.5, -2), (177, -10), (173, -11), (169, -3), (164, 8), (159.5, 18), (157, 28)], 4, .55, .10)     # Sputnik Planitia
    east = poly([(186, 34), (194, 42), (205, 43), (215, 36), (219, 24), (214, 10), (204, -2), (192, -11), (179, -16), (176, -8), (184, 10)], 7, 1.1, .30)
    # keep craters out of the ice sheet
    cr = [q for q in cr if sample_scalar(S, west, q[0], q[1]) < .2]
    h, _ = crater_field(S, cr + [(19, 109, 3.6, .7), (52, 150, 6.5, .35)])
    rough = 1 - west
    h += .055 * fbm(P, 11, 6, 9, .5) * rough * (1 - .6 * east)
    mts = LonLat(2048)
    for q in ([(160, 24), (161, 12), (166, 0), (170, -8)], [(172, -12), (178, -8)]):
        mts.line(q, 2.6)
    mt = S.map(mts.get(3), None, None) * (1 - west)
    h += .55 * mt * abs(noise(P, 26, 40))
    f1, f2, _ = worley(warp(P, .02, 8, 6), 17, 5)                    # convection cells in the nitrogen ice
    c = mix(c, col("#efe3cf") * (1 + .10 * n2 + .05 * n1)[None], (.90 * east)[None])
    ice = col("#f3e8d5") * (1 + .035 * n2 - .055 * smooth(.10, .0, f2 - f1) * smooth(-4, 10, lat))[None]
    c = mix(c, ice, west[None])
    c = c * relief(S, h, .6, .6)[None]
    S.save("pluto", c)


# ---------------------------------------------------------------- Ceres
def ceres():
    S = Sphere(6, -128)
    P = S.P
    n1 = fbm(P, 3, 7, 1, .56); n2 = fbm(P, 14, 6, 2, .6)
    c = ramp(.5 + .28 * n1 + .18 * n2, [(0, "#54504c"), (.5, "#6d6964"), (1, "#8a8680")])
    c = mix(c, col("#6c7580"), (.45 * blob(S, 12, -145, 22, 26, 0, .7, .4, 8))[None])
    cr = random_craters(23, 5200, .35, 8.5, 2.35, (.35, .95))
    named = [(19.8, -120.7, 5.6, .8), (-10.6, -44, 1.6, .5), (4, -108, 3.6, .55), (-29, -128, 9.5, .5), (-22, -108, 4, .6), (38, -150, 6, .55), (-35, -159, 5, .6), (42, -114, 4, .7), (-6, -152, 4.5, .6), (32, -92, 5, .6)]
    cr = [q for q in cr if math.hypot(q[0] - 19.8, q[1] + 120.7) > 6.5 or q[2] < .7]
    h, _ = crater_field(S, cr + named)
    am = S.dist(-10.5, -134) / 1.5
    h += 1.6 * np.clip(1 - am, 0, 1)
    c = c * relief(S, h + .04 * fbm(P, 14, 4, 6, .45), .7, .75)[None]
    b = np.zeros_like(n1)
    spots = [(19.65, -120.4, 1.05, 1.0), (19.9, -119.2, .35, .85), (20.4, -118.0, .55, .9), (19.6, -117.3, .4, .8), (20.9, -117.4, .3, .7), (18.9, -121.6, .3, .6)]
    for la, lo, r, a in spots:
        b = np.maximum(b, a * smooth(1.6, .5, S.dist(la, lo) / r + .3 * n2))
    b = np.maximum(b, .35 * np.exp(-(S.dist(19.7, -119.8) / 2.3) ** 2))
    for a in ((3, -112, 9, 1, 14, .2, .8, .35), (-29, -140, 9, 2, 14, .16, .9, .30), (45, -100, 11, 3, 16, .14, .9, .35), (-14, -165, 9, 4, 14, .18, .8, .35)):
        b = np.maximum(b, a[-1] * rays(S, *a[:-1]))
    g = np.random.default_rng(3)
    for _ in range(30):
        b = np.maximum(b, g.uniform(.2, .55) * np.exp(-(S.dist(math.degrees(math.asin(g.uniform(-1, 1))), g.uniform(-215, -40)) / g.uniform(.3, .7)) ** 2))
    b = np.maximum(b, .30 * np.exp(-((am - .75) / .35) ** 2))
    c = mix(c, col("#f7f8fa"), np.clip(b, 0, 1)[None])
    S.save("ceres", c)


TABLE = dict(jupiter=jupiter, saturn=saturn, uranus=uranus, neptune=neptune, io=io, europa=europa, ganymede=ganymede, callisto=callisto, titan=titan, triton=triton, pluto=pluto, ceres=ceres)
if __name__ == "__main__":
    run(TABLE)
