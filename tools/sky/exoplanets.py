"""Twenty generic exoplanets: unlit discs, north up. All land forms are procedural."""
from skylib import *
from planets_inner import blob, sample_scalar, cyclones
from planets_outer import bump


# ---------------------------------------------------------------- rocky worlds
def rocky(name, seed, stops, plains, dust, crater=(4200, .3, 5.5, 2.45), noise_h=.08, view=(6, 0), extra=None, basins=2, rayed=8):
    S = Sphere(*view); P = S.P
    n1 = fbm(P, 2.4, 7, seed + 1, .56); n2 = fbm(P, 12, 6, seed + 2, .6); n3 = fbm(P, 45, 4, seed + 3)
    c = ramp(.5 + .32 * n1 + .2 * n2 + .05 * n3, stops)
    pl = smooth(.05, .30, fbm(warp(P, .15, 2, seed + 4), 1.5, 7, seed + 5, .5))
    c = mix(c, ramp(.5 + .3 * n1 + .15 * n2, plains[1:]), (plains[0] * pl)[None])
    c = mix(c, col(dust[0]), (dust[1] * smooth(0, .9, fbm(P, 3.4, 7, seed + 6, .56)))[None])
    g = np.random.default_rng(seed)
    cr = [(a, b, r, d * (.35 if sample_scalar(S, pl, a, b) > .5 else 1)) for a, b, r, d in random_craters(seed + 7, *crater, (.3, .9))]
    big = [(g.uniform(-45, 45), g.uniform(-50, 50), g.uniform(8, 13), .4) for _ in range(basins)]
    h, _ = crater_field(S, big + cr)
    h += noise_h * fbm(P, 11, 6, seed + 8, .5)
    if extra:
        c, h = extra(S, c, h, n1, n2)
    c = c * relief(S, h, .65, .8)[None]
    b = np.zeros_like(n1)
    for i in range(rayed):
        v = g.uniform(-60, 60), g.uniform(-75, 75)
        b = np.maximum(b, g.uniform(.4, .9) * rays(S, *v, g.uniform(6, 26), seed * 10 + i, int(g.integers(14, 30)), g.uniform(.07, .15), g.uniform(.6, 1.4)))
    c = mix(c, np.clip(col(stops[-1][1]) * 1.18, 0, 1), (.62 * b)[None])
    S.save(name, c)


def rock1():
    rocky("rock1", 100, [(0, "#4a4642"), (.4, "#716a62"), (.7, "#90867a"), (1, "#aea292")], (.75, (0, "#4a4440"), (.6, "#665d54"), (1, "#7d7266")), ("#9b7f61", .30), view=(8, 20))


def rock2():
    def scarps(S, c, h, n1, n2):
        r = ridged(warp(S.P, .12, 2.4, 251), 2.3, 6, 250, .48)
        k = smooth(.60, .85, r)
        return mix(c, col("#4a2b22"), (.45 * k)[None]), h - .55 * k
    rocky("rock2", 200, [(0, "#54362b"), (.4, "#84583f"), (.7, "#a57757"), (1, "#c79c78")], (.60, (0, "#5d4337"), (.6, "#77584a"), (1, "#8d6f5e")), ("#b98b5e", .35), (2200, .3, 4, 2.6), .10, (-5, 60), scarps, 1, 4)


def rock3():
    def salts(S, c, h, n1, n2):
        v = ridged(warp(S.P, .10, 3, 351), 3.6, 7, 350, .5)
        c = mix(c, col("#23262b"), (.5 * smooth(.62, .85, v))[None])
        s = smooth(.30, .75, fbm(S.P, 2.0, 8, 352, .60) + .25 * n2)
        return mix(c, col("#c9c3b4"), (.72 * s)[None]), h * (1 - .6 * s) - .25 * smooth(.62, .85, v)
    rocky("rock3", 300, [(0, "#2b2d31"), (.4, "#43474c"), (.7, "#5d6064"), (1, "#83837f")], (.6, (0, "#26292e"), (.6, "#363b42"), (1, "#4b5058")), ("#8a7a63", .32), (2600, .3, 5, 2.5), .10, (12, -80), salts, 2, 5)


def dunes(S, seed, freq=60, amp=.4):
    """Wind-blown dune fields: wavy parallel crests broken into patches."""
    P = warp(S.P, .05, 4, seed)
    w = np.sin((P[1] * 1.0 + .25 * P[0]) * freq + 5 * fbm(S.P, 5, 5, seed + 1, .55))
    return amp * w * smooth(-.1, .6, fbm(S.P, 3, 5, seed + 2))


def desert1():
    S = Sphere(10, 0); P = S.P; s = 400
    n1 = fbm(P, 2.2, 7, s + 1, .56); n2 = fbm(P, 11, 6, s + 2, .6)
    st = fbm(np.stack([P[0] * .5, P[1] * 1.9, P[2] * .5]), 3.0, 7, s + 3, .56)
    c = ramp(.5 + .24 * n1 + .22 * st + .10 * n2, [(0, "#8b6238"), (.35, "#b98a52"), (.6, "#d5ab70"), (.85, "#e8ca94"), (1, "#f2dfb6")])
    pla = smooth(.12, .40, fbm(warp(P, .2, 1.8, s + 4), 1.7, 8, s + 5, .54))
    c = mix(c, ramp(.5 + .4 * n2 + .3 * n1, [(0, "#5f4029"), (1, "#94673f")]), (.80 * pla)[None])
    v = ridged(warp(P, .14, 2.6, s + 6), 2.2, 7, s + 7, .5); can = smooth(.72, .88, v)
    c = mix(c, col("#4a2e1f"), (.60 * can)[None])
    c = mix(c, col("#eee1c4"), (.65 * smooth(.45, .8, fbm(P, 2.7, 7, s + 8, .6)))[None])
    h, _ = crater_field(S, random_craters(s, 500, .3, 2.4, 2.6, (.2, .6)))
    h += .3 * smooth(0, 1, pla) - .5 * can + .06 * fbm(P, 12, 6, s + 9, .5) + .10 * dunes(S, s + 10, 95) * (1 - pla)
    c = c * relief(S, h, .8, .5)[None]
    c = mix(c, col("#efe0bf"), (.55 * smooth(66, 80, abs(S.lat) + 6 * n1))[None])
    S.save("desert1", c)


def desert2():
    S = Sphere(-6, 0); P = S.P; s = 500
    n1 = fbm(P, 2.4, 7, s + 1, .57); n2 = fbm(P, 12, 6, s + 2, .6)
    c = ramp(.5 + .30 * n1 + .15 * n2, [(0, "#66301f"), (.4, "#99502f"), (.7, "#bd7348"), (1, "#d99c6c")])
    dk = smooth(.05, .45, fbm(warp(P, .16, 2.2, s + 3), 2.0, 8, s + 4, .56))
    c = mix(c, ramp(.5 + .5 * n2, [(0, "#3b2723"), (1, "#5f3d30")]), (.78 * dk)[None])
    salt = smooth(.42, .62, fbm(P, 2.1, 7, s + 5, .52)) * (1 - dk)
    c = mix(c, col("#ead9c2"), (.80 * salt)[None])
    v = ridged(warp(P, .10, 3, s + 6), 3.1, 7, s + 7, .5); ch = smooth(.70, .88, v) * (1 - salt)
    h, _ = crater_field(S, random_craters(s, 1900, .3, 4.2, 2.5, (.25, .8)))
    h += -.6 * ch + .09 * fbm(P, 12, 6, s + 8, .5); h *= 1 - .8 * salt
    c = mix(c, col("#4b231a"), (.45 * ch)[None])
    c = c * relief(S, h, .7, .7)[None]
    cap = smooth(74, 77, abs(S.lat + 2) + 5 * n1 + 2 * n2)
    c = mix(c, col("#efe6dd"), (.92 * cap)[None])
    Q = cyclones(S, [(-28, 24, 15, 3.0), (32, -38, 11, -2.4)])
    d = fbm(np.stack([Q[0] * .6, Q[1] * 1.5, Q[2] * .6]), 3.4, 7, s + 9, .58)
    storm = smooth(.12, .9, d + .5 * np.exp(-(S.dist(-28, 24) / 17) ** 2) + .25 * np.exp(-(S.dist(32, -38) / 13) ** 2) - .15)
    c = mix(c, col("#dda878"), (.66 * storm)[None])
    S.save("desert2", c)


# ---------------------------------------------------------------- lava worlds
HEAT = [(0, "#120908"), (.18, "#4a0f08"), (.36, "#a32408"), (.56, "#e8560f"), (.76, "#ff9a2e"), (.92, "#ffd36e"), (1.1, "#fff0c2")]


def lava1():
    S = Sphere(0, 0); P = S.P; s = 600
    n1 = fbm(P, 2.4, 7, s + 1, .56); n2 = fbm(P, 12, 6, s + 2, .6); n3 = fbm(P, 45, 5, s + 3)
    W = warp(P, .10, 3.2, s + 4, 5)
    a1, a2, v = worley(W, 3.0, s + 5); b1, b2, v2 = worley(warp(W, .02, 14, s + 6), 9, s + 7)
    act = smooth(-.55, .55, fbm(P, 1.7, 5, s + 8, .5))                          # activity varies over the globe
    e1 = np.exp(-((a2 - a1) / (.018 + .05 * act)) ** 1.0); e2 = np.exp(-((b2 - b1) / (.03 + .06 * act)) ** 1.0) * act
    sea = smooth(.42, .62, fbm(warp(P, .12, 2.4, s + 9), 1.9, 7, s + 10, .52))
    crust = ramp(.5 + .3 * n1 + .25 * n2 + .1 * n3 + .25 * (v - .5), [(0, "#171316"), (.4, "#2b2527"), (.75, "#43393a"), (1, "#62534e")])
    h, _ = crater_field(S, random_craters(s, 350, .4, 2.4, 2.5, (.3, .9)))
    h += .10 * fbm(P, 12, 6, s + 11, .55) + .5 * smooth(0, .25, a2 - a1)
    crust = crust * relief(S, h, .8, .7)[None]
    heat = np.clip(.95 * e1 * (.55 + .6 * act) + .75 * e2 + .10 * n2 * (e1 + e2), 0, 1.1)
    plates = smooth(.06, .22, b2 - b1 + .1 * n2)
    seaheat = .95 - .52 * plates + .20 * n2 + .1 * n1
    heat = np.maximum(heat, sea * seaheat)
    g = np.random.default_rng(s)
    for _ in range(26):
        la, lo, r = g.uniform(-60, 60), g.uniform(-75, 75), g.uniform(.5, 1.7)
        heat = np.maximum(heat, 1.05 * smooth(1.3, .4, S.dist(la, lo) / r + .4 * n2))
    glow = blur(np.clip(heat - .30, 0, 1), 9 * S.k / 2) + .7 * blur(np.clip(heat - .3, 0, 1), 26 * S.k / 2)
    c = mix(crust, ramp(heat, HEAT), smooth(.05, .40, heat)[None])
    c = c + col("#ff5a1a") * (.55 * glow)[None]
    S.save("lava1", c)


def lava2():
    S = Sphere(0, 0); P = S.P; s = 700
    n1 = fbm(P, 2.4, 7, s + 1, .56); n2 = fbm(P, 11, 6, s + 2, .6)
    hot = np.cos(np.radians(np.minimum(S.dist(8, 28), 180)))                    # sub-stellar magma ocean
    shore = hot - .38 + .22 * fbm(P, 2.6, 8, s + 3, .56)
    sea = smooth(-.03, .05, shore)
    fl = Flow(lambda la: 10 * np.sin(np.radians(la * 4)), [(4, 9, s, None), (9, 4, s + 1, None), (20, 1.4, s + 2, None)], w=1024)
    lo, la = fl.back(S.lon, S.lat, 1.0, 25); Q = unit(la, lo).astype(F)
    f = fbm(Q, 4, 7, s + 4, .6); r = ridged(Q, 5, 6, s + 5, .55)
    heat = .52 + .36 * np.clip(hot, 0, 1) + .17 * f + .22 * (r - .4)
    a1, a2, v = worley(warp(P, .06, 5, s + 6, 5), 7.5, s + 7)
    raft = smooth(.10, .20, a2 - a1 + .05 * n2) * smooth(.62, .15, shore + .25 * (v - .5)) * (v > .35)
    crust = ramp(.5 + .3 * n1 + .25 * n2, [(0, "#1d1718"), (.45, "#3a2d2b"), (.8, "#5b4740"), (1, "#7c6256")])
    h, _ = crater_field(S, random_craters(s, 900, .3, 3.2, 2.5, (.3, .8)))
    h += .12 * fbm(P, 11, 6, s + 8, .55)
    crust = crust * relief(S, h, .8, .7)[None]
    e = np.exp(-(a2 - a1) / .045) * smooth(-.45, .02, shore)
    c = mix(crust, ramp(.95 * e, HEAT), smooth(.1, .5, e)[None])
    m = ramp(heat, HEAT)
    m = mix(m, crust * 1.0 + col("#5a1606") * .5, (.85 * raft)[None])
    c = mix(c, m, sea[None])
    c = c + col("#ff6a20") * (.30 * np.exp(-(shore / .07) ** 2) * (1 - sea) + .22 * blur(sea, 22 * S.k / 2) * (1 - sea))[None]
    c = mix(c, col("#a8988c"), (.35 * smooth(.1, .5, -hot - .1 + .2 * n1))[None])  # frozen vapour on the cold side
    S.save("lava2", c)


# ---------------------------------------------------------------- ice worlds
def cracks(S, seed, n, wob=.02):
    """Network of long curved fractures: returns (strength, signed side for relief)."""
    g = np.random.default_rng(seed); P = S.P
    w = wob * fbm(P, 4, 6, seed + 1, .55)
    k = np.zeros((S.n, S.n), F)
    for _ in range(n):
        q = g.standard_normal(3); q /= np.linalg.norm(q)
        off = g.uniform(-.55, .55); wd = .0028 * g.uniform(.6, 2.6) ** 1.3
        t = np.cross(q, g.standard_normal(3)); t /= np.linalg.norm(t)
        s = sum(P[i] * F(q[i]) for i in range(3)) - F(off) + w
        end = smooth(g.uniform(-.8, .5), g.uniform(.6, .95), sum(P[i] * F(t[i]) for i in range(3)))
        k = np.maximum(k, np.exp(-(s / wd) ** 2) * end * g.uniform(.35, 1))
    return k


def ice1():
    S = Sphere(8, 0); P = S.P; s = 800
    n1 = fbm(P, 2.2, 7, s + 1, .56); n2 = fbm(P, 11, 6, s + 2, .6)
    c = ramp(.55 + .30 * n1 + .16 * n2, [(0, "#7fa3bb"), (.35, "#a9c6d6"), (.65, "#d2e2ea"), (1, "#f4f8fa")])
    blue = smooth(.10, .65, fbm(warp(P, .15, 2.5, s + 3), 2.2, 8, s + 4, .55))
    c = mix(c, col("#5f91ad"), (.55 * blue)[None])
    k = cracks(S, s + 5, 85); k2 = cracks(S, s + 6, 60, .05)
    c = mix(c, col("#2e6f86"), (.75 * k)[None]); c = mix(c, col("#8a6a58"), (.45 * k2)[None])
    f1, f2, v = worley(warp(P, .04, 7, s + 7), 7, s + 8)
    raft = smooth(.35, .7, fbm(P, 2.6, 5, s + 9)) * smooth(.08, .0, f2 - f1)
    c = mix(c, col("#3d7d95"), (.6 * raft)[None])
    h, _ = crater_field(S, random_craters(s, 220, .3, 2.6, 2.5, (.3, .7)))
    h += -.5 * k - .3 * k2 - .5 * raft + .06 * fbm(P, 12, 6, s + 10, .5)
    c = c * relief(S, h, .8, .6)[None]
    S.save("ice1", c)


def ice2():
    S = Sphere(-14, 0); P = S.P; s = 900
    n1 = fbm(P, 2.2, 7, s + 1, .56); n2 = fbm(P, 12, 6, s + 2, .6)
    c = ramp(.5 + .30 * n1 + .16 * n2, [(0, "#8c8390"), (.4, "#b3abb2"), (.7, "#d4cdd0"), (1, "#efeaea")])
    old = smooth(-.05, .25, fbm(warp(P, .14, 2, s + 3), 1.7, 8, s + 4, .52))
    c = mix(c, ramp(.5 + .4 * n2, [(0, "#6e6064"), (1, "#a08d8a")]), (.70 * old)[None])
    f1, f2, v = worley(warp(P, .16, 1.8, s + 5, 4), 1.7, s + 6)                    # grooved crustal blocks
    a = v * 29
    gr = np.sin((P[0] * np.cos(a) + P[1] * np.sin(a) + P[2] * np.cos(a * 1.7)) * 95 + 4 * n1) * (1 - old)
    seam = smooth(.06, .0, f2 - f1)
    stripes = LonLat(2048)                                                      # warm "tiger stripes" in the south
    for i in range(5):
        x = -34 + i * 13
        stripes.line([(x, -40), (x + 6, -50), (x + 4, -60), (x + 14, -69)], .8)
    t = sample(stripes.get(1.5), S.lon + 5 * n1 / np.maximum(.3, np.cos(np.radians(S.lat))), S.lat + 1.5 * n1)
    c = mix(c, col("#3f8b98"), (.80 * smooth(.15, .7, t))[None])
    c = mix(c, col("#b98f86"), (.45 * seam)[None])
    k = cracks(S, s + 7, 34, .03); c = mix(c, col("#8d5e58"), (.45 * k)[None])
    h, _ = crater_field(S, [(a_, b_, r, d * (1 if sample_scalar(S, old, a_, b_) > .5 else .15)) for a_, b_, r, d in random_craters(s, 3200, .3, 3.6, 2.5, (.3, .9))])
    h += .03 * gr - .35 * seam - .7 * smooth(.15, .7, t) - .3 * k + .06 * fbm(P, 12, 6, s + 8, .5)
    c = c * relief(S, h, .8, .7)[None]
    S.save("ice2", c)


# ---------------------------------------------------------------- worlds with air and water
def clouds(S, c, seed, storms, cover, amount=.96, tint=("#ffffff"), freq=2.3):
    Q = warp(cyclones(S, storms), .07, 3.0, seed, 4)
    Qs = np.stack([Q[0] * .75, Q[1] * 1.5, Q[2] * .75])
    big = fbm(Qs, freq, 4, seed + 1); fine = fbm(Qs, freq * 3.9, 7, seed + 2, .62); wisps = ridged(Qs, freq * 2.2, 6, seed + 3)
    f = big * .62 + fine * .42 + (wisps - .42) * .22
    for la, lo, rad, turn in storms:
        d = S.dist(la, lo) / rad; b = S.bearing(la, lo)
        f = f + .34 * np.cos(b + (1 if turn > 0 else -1) * 5.2 * np.log(d + .12) + lo) * np.exp(-(d / .85) ** 2) + .1 * np.exp(-(d / .5) ** 2)
    x = f + (curve(S.lat, cover) - .62) * 1.25
    dens = smooth(-.22, .50, x)
    c = c * (1 - .30 * np.roll(dens, (S.k + 1, S.k + 1), (0, 1)) * (1 - dens))[None]
    w = .90 + .09 * smooth(0, .9, x) + .05 * fbm(Q, 26, 5, seed + 5)
    return mix(c, col(tint) * w[None], (amount * dens ** .85)[None])


COVER = [(-90, .5), (-62, .75), (-48, .70), (-32, .32), (-18, .24), (-5, .48), (4, .60), (14, .30), (26, .20), (38, .38), (52, .62), (66, .6), (90, .45)]


def terra(name, seed, view, sea_level, landstops, water, veg_dry=.0, ice=(72, 76), storms=(), cover=COVER, cont=.95, cloud_tint="#ffffff", inland=0, relief_k=1.0):
    S = Sphere(*view); P = S.P; s = seed
    n1 = fbm(P, 3.2, 7, s + 1, .56); n2 = fbm(P, 14, 6, s + 2, .6); n3 = fbm(P, 50, 4, s + 3)
    W = warp(P, .30, 1.4, s + 4, 6)
    base = fbm(W, cont, 3, s + 5, .40)
    e = base + .21 * fbm(W, cont * 3.2, 8, s + 6, .56) + .05 * n2
    mtn = ridged(warp(P, .15, 2, s + 7), 2.4, 7, s + 8, .52)
    if inland:
        e = e - inland * smooth(.55, .85, 1 - abs(fbm(P, 1.9, 5, s + 9, .5)) * 1.4)
    land = smooth(sea_level - .012, sea_level + .012, e)
    alt = np.clip((e - sea_level) / .9, 0, 1) + .45 * smooth(.5, .9, mtn) * smooth(0, .25, e - sea_level)
    depth = np.clip((sea_level - e) / .55, 0, 1)
    sea = ramp(depth + .06 * n2, water)
    lat = abs(S.lat) + 5 * n1
    wet = fbm(P, 1.9, 6, s + 10, .5) + .55 * np.exp(-(lat / 13) ** 2) - .50 * np.exp(-((lat - 25) / 10) ** 2) + .25 * smooth(35, 50, lat) - .5 * alt - veg_dry
    lc = ramp(.5 + .55 * wet + .10 * n2, landstops)
    lc = lc * (1 + .10 * n2 + .08 * n3)[None]
    rock = smooth(.35, .75, alt)
    lc = mix(lc, col("#7a6a58") * (1 + .2 * n2)[None], (.65 * rock)[None])
    snow = np.maximum(smooth(1.0, 1.25, alt + .008 * np.maximum(lat - 20, 0) + .1 * n2), smooth(ice[0] - 6, ice[1] - 4, lat + 2 * n2))
    lc = mix(lc, col("#edf2f5"), (.93 * snow)[None])
    h = .85 * smooth(.25, .95, mtn) * smooth(0, .3, e - sea_level) + .04 * fbm(P, 15, 5, s + 11, .5) + .3 * land
    lc = lc * (1 + (relief(S, h * land, .75 * relief_k, .45 * relief_k) - 1))[None]
    c = mix(sea, lc, land[None])
    pack = smooth(ice[0], ice[1], lat + 3 * fbm(P, 7, 6, s + 12, .6)) * (1 - land)
    c = mix(c, col("#e2ebf1") * (1 + .05 * n2)[None], (.93 * pack)[None])
    c = clouds(S, c, s + 20, storms, cover, tint=cloud_tint)
    S.save(name, c)


def terra1():
    terra("terra1", 1010, (6, 40), .02, [(0, "#d2b07a"), (.28, "#c0a06a"), (.42, "#8f8d4e"), (.58, "#54703a"), (.75, "#33562d"), (1, "#1f4324")],
          [(0, "#3f97a3"), (.12, "#256f92"), (.4, "#154a78"), (1, "#0a2c56")], storms=[(-42, 10, 14, 3.2), (-46, 70, 13, 3.2), (46, 20, 14, -3.2), (44, 85, 12, -3), (14, 78, 6, -4.4)])


def terra2():
    terra("terra2", 2020, (-8, 0), -.12, [(0, "#d9a877"), (.35, "#c08c5a"), (.55, "#a08050"), (.72, "#7b7a42"), (.88, "#566634"), (1, "#3b5430")],
          [(0, "#5fae9f"), (.15, "#33868c"), (.45, "#1d5f75"), (1, "#103f59")], .15, (78, 81), [(-38, -20, 12, 3), (40, 34, 12, -3)], [(p, max(0, v - .20)) for p, v in COVER], 1.15, "#fff6ec")


def terra3():
    terra("terra3", 3035, (12, 0), .10, [(0, "#a79a8c"), (.32, "#8d7c6c"), (.48, "#7a5548"), (.62, "#6b3b40"), (.8, "#4f2b38"), (1, "#3a2430")],
          [(0, "#5c98a8"), (.12, "#3a7390"), (.4, "#264f74"), (1, "#152f50")], 0, (50, 54), [(-40, 30, 13, 3.2), (35, -30, 13, -3.2), (30, 50, 12, -3), (-34, -50, 11, 3)], COVER, 1.05)


def ocean1():
    terra("ocean1", 4040, (4, 0), .62, [(0, "#cdbb86"), (.4, "#8f9a58"), (.6, "#4b7a48"), (1, "#235236")],
          [(0, "#58c0b8"), (.16, "#2a93a6"), (.38, "#17648c"), (1, "#0b3a68")], -.1, (71, 75),
          [(-14, 22, 11, 4.6), (20, -36, 13, -4.6), (-44, -30, 14, 3.4), (46, 28, 14, -3.4), (-46, 58, 12, 3.2), (12, 62, 7, -4.6)], [(p, v + .06) for p, v in COVER], 1.7)


# ---------------------------------------------------------------- giants
def giant(name, seed, view, bands, jets, storms=(), eddy=1.0, turb=None, tex=1.0, spots=(), haze=None, polar=None, time=1.4, extra=None):
    """bands: colour stops over latitude; jets: [(lat, speed, width)]; storms: [(lat, lon, rlat, rlon, spin, colour, amount)]."""
    S = Sphere(*view)
    jf = lambda la: sum(v * np.exp(-((la - c) / w) ** 2) for c, v, w in jets)
    am = (lambda la: np.ones_like(la)) if turb is None else (lambda la: curve(la, turb))
    vort = [(a, b, c * 1.15, d * 1.15, sp) for a, b, c, d, sp, _, _ in storms]
    g = np.random.default_rng(seed)
    for _ in range(40):
        la = g.uniform(-65, 65)
        vort.append((la, g.uniform(-180, 180), g.uniform(1, 2.4), g.uniform(1.4, 3.6), 7 * eddy * g.uniform(-1, 1)))
    fl = Flow(jf, [(6, 6.5 * eddy, seed + 1, am), (14, 3.0 * eddy, seed + 2, am), (30, 1.1 * eddy, seed + 3, am)], vort, w=2048)
    lo, la = fl.back(S.lon, S.lat, time, 50)
    P = unit(la, lo).astype(F); Q = np.stack([P[0] * .28, P[1] * 1.6, P[2] * .28])
    f1 = fbm(Q, 6, 7, seed + 4, .6); f2 = fbm(np.stack([P[0] * .4, P[1] * 1.5, P[2] * .4]), 15, 6, seed + 5, .62)
    c = ramp(la + 1.6 * f1, bands)
    c = c * (1 + tex * (.09 * f1 + .08 * f2))[None]
    for a, b, ra, ro, sp, hx, k in storms:
        x = (S.lon - b) * math.cos(math.radians(a)) / ro; soft = np.clip(4 - ra, 0, 3) / 3
        q = np.hypot(x, (S.lat - a - .12 * ro * soft * np.sin(2.2 * x)) / ra) + (.05 + .22 * soft) * f2
        an = np.arctan2((S.lat - a) / ra, (S.lon - b) / ro)
        sw = fbm(np.stack([np.cos(an - 3 * q) * .5, np.sin(an - 3 * q) * .5, q * 3]), 1.8, 4, seed + int(abs(a)) + 30)
        c = c * (1 - .20 * (1 - soft) * np.exp(-((q - 1.12) / .16) ** 2))[None]
        c = mix(c, col(hx) * (1 + .13 * sw)[None], (k * smooth(1.12 + .25 * soft, .78 - .5 * soft, q + .05 * sw))[None])
    if extra:
        c = extra(S, c, la, f1, f2)
    if polar:
        c = mix(c, col(polar[0]), (polar[1] * smooth(polar[2], polar[2] + 18, abs(S.lat) + 3 * f1))[None])
    if haze:
        c = mix(c, col(haze[0]), (haze[1] + haze[2] * (1 - S.mu) ** 2)[None])
    S.save(name, c)


def gas1():
    giant("gas1", 5100, (5, 0), [(-90, "#8a5f3f"), (-62, "#a87a50"), (-48, "#d2aa74"), (-40, "#a4683d"), (-30, "#e0bd86"), (-22, "#c98f55"), (-14, "#8f4f2c"), (-6, "#d8a767"), (0, "#f0d5a0"), (7, "#e2b877"), (12, "#a35c33"), (19, "#7d4227"), (25, "#cf9a60"), (33, "#e9cd9a"), (41, "#b57b4b"), (52, "#caa06c"), (64, "#9c7149"), (90, "#7c573b")],
          [(-40, 8, 3), (-28, -9, 3), (-15, 12, 3), (0, 26, 7), (12, -9, 3), (21, 13, 3), (32, -7, 3), (43, 8, 3), (55, -5, 4)],
          [(24, 26, 5.2, 9.5, -20, "#f2dfb8", .85), (-33, -34, 3.0, 5.0, 10, "#8a3d22", .8), (-34, -12, 1.8, 2.8, 8, "#f0dcb4", .8), (45, -40, 1.8, 2.6, -7, "#f3e2bd", .8), (45, -20, 1.6, 2.2, -7, "#f3e2bd", .7)], 1.15)


def gas2():
    giant("gas2", 5200, (-10, 0), [(-90, "#2f5661"), (-65, "#3f7480"), (-50, "#6aa3a4"), (-38, "#3c7a88"), (-27, "#93c2ba"), (-16, "#57959b"), (-7, "#c3dccb"), (2, "#e0ead6"), (9, "#a2c9bb"), (17, "#4c8890"), (28, "#7fb2ae"), (39, "#386f7e"), (52, "#5e979c"), (70, "#325f6c"), (90, "#274c58")],
          [(-45, 7, 4), (-30, -8, 4), (-14, 9, 4), (2, 20, 8), (17, -9, 4), (30, 8, 4), (45, -6, 5)],
          [(-32, 22, 4.4, 8.4, 14, "#dcebdc", .8), (33, -30, 2.6, 4.4, -9, "#24505e", .75), (-48, -28, 2, 3, 7, "#e8f0e2", .7)], .95, haze=("#9fc9c6", .04, .22))


def gas3():
    giant("gas3", 5300, (12, 0), [(-90, "#8e8496"), (-60, "#b0a3ad"), (-44, "#cdbcb8"), (-33, "#b59a9c"), (-22, "#e0cdbf"), (-12, "#c7a89f"), (-3, "#eee0cd"), (6, "#e6d0ba"), (14, "#b98f88"), (23, "#dcc3b6"), (33, "#a98d97"), (45, "#cbb8bd"), (58, "#9c8fa3"), (90, "#7a7190")],
          [(-50, 6, 4), (-35, -6, 4), (-18, 8, 4), (2, 24, 9), (18, -8, 4), (32, 8, 4), (48, -6, 4), (62, 5, 4)],
          [(-21, -26, 3.4, 7.2, 12, "#f4e8d8", .75), (38, 30, 2.2, 3.6, -8, "#8a5f66", .7)], .8, tex=.85, haze=("#d8c6c6", .05, .2))


def gas4():
    def poles(S, c, la, f1, f2):
        g = np.random.default_rng(54)
        for i in range(8):                                                       # polygon of circumpolar cyclones
            a, b = 74, i * 45 + 12
            q = S.dist(a, b) / 5.0; an = S.bearing(a, b)
            sw = np.cos(2 * an + 7 * q)
            c = mix(c, col("#d8a98a") * (1 + .16 * sw)[None], (.55 * smooth(1.05, .7, q))[None])
        return c
    giant("gas4", 5400, (24, 0), [(-90, "#33222a"), (-50, "#5c3536"), (-36, "#8e5243"), (-24, "#5f3336"), (-12, "#b0704f"), (-4, "#d59a68"), (4, "#c4804f"), (12, "#6d3734"), (21, "#93503f"), (30, "#c98c64"), (38, "#74403c"), (48, "#8d5a4c"), (58, "#5b383d"), (70, "#4d3440"), (90, "#3b2c3c")],
          [(-35, 7, 4), (-20, -9, 4), (-3, 20, 6), (12, -10, 3), (24, 11, 3), (36, -9, 3), (47, 9, 3), (58, -6, 3)],
          [(16.5, -22, 4.4, 9.0, -16, "#e3b184", .8), (43, 24, 2.6, 4.4, -9, "#e0b58e", .75), (42, 44, 1.8, 3.0, -7, "#dcae88", .7)], 1.35, extra=poles)


def hotjup1():
    def glow(S, c, la, f1, f2):
        d = S.ell(0, 16, 46, 62)                                                 # hot spot shifted east by the jet
        t = np.clip(.98 - .62 * d ** 1.1 + .22 * f1 + .14 * f2, 0, 1.05)
        t = t * (1 - .30 * bump(la, 27, 7) - .30 * bump(la, -29, 7))
        hot = ramp(t, [(0, "#1c1220"), (.2, "#3f1a28"), (.4, "#86291f"), (.6, "#cf5a20"), (.8, "#f79b41"), (1, "#ffe0a0")])
        night = c * .75
        c = mix(night, hot, smooth(.05, .42, t)[None])
        silicate = smooth(.25, .9, f1 + .5 * f2) * smooth(.9, 1.5, d)
        return mix(c, col("#5a5f7c"), (.50 * silicate)[None])
    giant("hotjup1", 5500, (0, 0), [(-90, "#1a1526"), (-50, "#2a2036"), (-28, "#3c2836"), (-10, "#2f1d2c"), (8, "#4a2a33"), (28, "#33233a"), (50, "#281f38"), (90, "#17131f")],
          [(0, 42, 16), (-42, -16, 12), (42, -16, 12)], [(-31, -36, 5, 10, 12, "#3a2736", .4), (33, -20, 5, 10, -12, "#3a2736", .4)], 1.7, time=1.5, extra=glow)


def minnep1():
    giant("minnep1", 5600, (16, 0), [(-90, "#2f6f8f"), (-55, "#4289a4"), (-35, "#5fa6b8"), (-20, "#4c93ab"), (0, "#8ec6cb"), (14, "#6fb2bf"), (30, "#4a90a9"), (45, "#70b3bf"), (62, "#3f839f"), (90, "#2c6585")],
          [(-45, 10, 9), (0, -20, 14), (35, 9, 8), (60, -7, 7)], [(-24, 20, 4, 9, 10, "#2f7390", .55), (28, -28, 1.8, 6, -6, "#eaf6f4", .75), (31, -12, 1.2, 4, -4, "#eaf6f4", .65), (-29, 26, 1.0, 7, 3, "#eaf6f4", .7)], .7, tex=.7, haze=("#8cc6cc", .12, .30))


def minnep2():
    giant("minnep2", 5700, (-14, 0), [(-90, "#6f6f9c"), (-60, "#8c88ad"), (-40, "#aaa0b8"), (-25, "#938bb0"), (-8, "#c6b5bd"), (4, "#d8c7c4"), (18, "#a79db9"), (34, "#857fa8"), (50, "#9a93b3"), (90, "#65638f")],
          [(-45, 9, 9), (0, 22, 13), (30, -9, 8), (55, 7, 8)], [(-30, -24, 3.0, 7.5, 9, "#6a6596", .5), (22, 30, 1.6, 6, -5, "#efe6e8", .6)], .7, tex=.7, haze=("#b7aec4", .14, .32))


TABLE = {n: globals()[n] for n in "rock1 rock2 rock3 desert1 desert2 lava1 lava2 ice1 ice2 ocean1 terra1 terra2 terra3 gas1 gas2 gas3 gas4 hotjup1 minnep1 minnep2".split()}
if __name__ == "__main__":
    run(TABLE)
