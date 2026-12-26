#!/usr/bin/env python3
"""Seamless ground pictures (1024 px = 40 m) with matching height maps. soils.py [name ...]"""
from groundlib import *
from groundlib import _win

N = 1024 * SS
PX = 40.0 / N                                   # metres per pixel


def nz(seed, lo, hi, beta=1.0, aniso=None):
    return noise(N, seed, lo, hi, beta, aniso)


def tone(seed, lo=3, hi=300, beta=1.1):
    """Natural patchiness, about -1..1, without anything larger than a third of the tile."""
    return np.tanh(nz(seed, lo, hi, beta) * 0.7)


def finish(name, rad, h, seed, **kw):
    put("soil_" + name, film(rad, seed=seed, **kw))
    put_height("height_" + name, h)


def craters(h, seed, count, lo, hi, p=2.1, old=0.7):
    r = np.random.default_rng(seed)
    rad = np.sort(power(r, count, lo, hi, p))[::-1]
    for q in rad:
        fresh = r.random() ** (1 + 3 * old)
        crater(h, r.random() * N, r.random() * N, q / PX, PX, fresh, r)
    return h


def regolith():
    h = 0.075 * nz(1, 3, 40, 1.7)
    craters(h, 2, 1100, 0.16, 1.05, 1.9)
    h = blur(h, 1.2 * SS)
    craters(h, 3, 1700, 0.07, 0.32, 2.1, 0.35)
    # clods: the surface is churned everywhere, more so on the rims
    clod = nz(4, 60, 420, 1.0) * 0.0075 + np.maximum(nz(5, 90, 260, 0.6), 0) ** 2 * 0.0055
    h += clod * (0.75 + 0.35 * tone(6, 4, 20))
    dens = sat(shrink(0.35 + 0.35 * tone(7, 4, 30), 4), 0, 1) ** 2 + 0.03
    st = Stones(h, PX).add(8, 10000, 0.02, 0.27, 2.4, dens, flat=0.6, sink=0.28)
    h = st.h
    alb = mix(C("#6b6864"), C("#94908a"), sat(tone(9), -1, 1)) * (1 + 0.10 * nz(10, 150, 480, 0.3))
    alb = mix(alb, C("#a8a49c") * (0.7 + 0.6 * st.tone), st.mask * 0.8)
    rad = light(h, alb, PX, elev=17, sky="#8b97ab", skyk=0.24, sun="#ffeed8")
    finish("regolith", rad, h, 11, mean=0.135, sat_=0.85, contrast=1.1)


def plates(seed, k, fine, rough):
    """Broken lava crust: (distance to the big cracks, number of the plate, fine cracks, tilt)."""
    u = 0.030 * nz(seed, 3, 8, 1.0) * 0.6 + 0.0028 * nz(seed + 1, 12, 60, 1.0) + rough * nz(seed + 2, 70, 300, 0.8)
    v = 0.030 * nz(seed + 3, 3, 8, 1.0) * 0.6 + 0.0028 * nz(seed + 4, 12, 60, 1.0) + rough * nz(seed + 5, 70, 300, 0.8)
    e1, d1, id1, ox, oy = cells(N, k, seed + 6, 0.95, u, v)
    e2, d2, id2, *_ = cells(N, fine, seed + 7, 0.95, u * 0.5, v * 0.5)
    tilt = (ox * np.cos(id1 * 40) + oy * np.sin(id1 * 40)) * 40
    return e1, id1, e2, id2, tilt, u, v


def basalt():
    e1, id1, e2, id2, tilt, u, v = plates(21, 11, 34, 0.00045)
    big = nz(25, 3, 24, 1.5)
    h = 0.11 * big + (id1 - 0.5) * 0.10 + tilt * 0.06
    # some cracks gape, others are healed or buried
    open1 = sat(tone(26, 4, 40), -0.7, 0.8)
    gap = 1 - smooth(0.0002 + 0.0010 * open1, 0.0010 + 0.0030 * open1, e1)
    h += 0.09 * (1 - np.exp(-e1 / 0.0050)) * (0.3 + 0.7 * open1) - gap * (0.04 + 0.26 * open1)
    open2 = sat(tone(29, 4, 30), -0.2, 0.8)
    fine = (1 - smooth(0.0002, 0.0014, e2)) * open2
    h += (id2 - 0.5) * 0.03 * open2 - fine * 0.07
    # ropes of chilled skin on part of the plain
    ph, am = waves(N, 30, 35, 70, 0.30, 2, 0.5)
    fold = sat(nz(31, 4, 14, 0.5), 0.1, 1.2)
    h += 0.030 * fold * (0.5 + 0.5 * np.cos(ph + 2.2 * nz(20, 5, 30, 1.0))) * np.minimum(am, 1.4)
    h += 0.011 * nz(32, 40, 500, 1.0) - 0.022 * sat(nz(33, 130, 420, 0.4), 1.3, 2.8)
    st = Stones(h, PX).add(34, 9000, 0.022, 0.40, 2.3, sat(shrink(gap * 0.7 + 0.12 + 0.35 * tone(35, 4, 20), 4), 0.02, 1), flat=0.65)
    h = st.h
    ash_ = sat(blur(h, 12 * SS) - h, 0.015, 0.16) * sat(tone(36, 4, 120), -0.6, 0.6)
    alb = mix(C("#33322f"), C("#514d47"), sat(tone(37), -1, 1)) * (0.88 + 0.24 * id1) * (1 + 0.14 * nz(38, 120, 480, 0.3))
    alb = mix(alb, C("#5d4b3b"), 0.40 * sat(nz(39, 5, 120, 1.0), 0.3, 2))
    alb = mix(alb, C("#7d7060"), 0.80 * ash_ * (1 - st.mask))
    alb = mix(alb, C("#55504a") * (0.6 + 0.8 * st.tone), st.mask * 0.7)
    rad = light(h, alb, PX, elev=18, gloss=0.30 * (1 - ash_), rough=0.6, skyk=0.30, sky="#8fa0b8")
    finish("basalt", rad, h, 40, mean=0.060, sat_=0.55, contrast=1.05)


def dust():
    ph, am = waves(N, 51, 28, 25, 0.17, 5, 0.12)
    ph = ph + 0.45 * nz(52, 6, 40, 1.4)
    ph2, am2 = waves(N, 53, 46, 130, 0.22, 4, 0.2)
    cover = smooth(-1.3, 1.1, nz(54, 3, 12, 1.0) + 0.10 * nz(55, 20, 80, 0.8))
    base = 0.05 * nz(56, 3, 60, 1.6) + 0.0065 * nz(57, 60, 480, 1.0)
    craters(base, 58, 60, 0.15, 0.9, 1.8, 0.95)
    st = Stones(base, PX).add(59, 15000, 0.02, 0.40, 2.3, sat(shrink(1.0 - cover, 4), 0, 1) ** 1.5 * 0.9 + 0.06, flat=0.62, sink=0.3)
    sand = 0.135 * crest(ph, 0.36, 1.1) * np.minimum(am, 1.15) * cover + 0.0065 * crest(ph2, 0.35) * np.minimum(am2, 1.2) * smooth(0.2, 0.7, cover)
    drift = blur(base, 9 * SS) - 0.055 + 0.060 * cover + sand + 0.0018 * nz(64, 150, 480, 0.4)
    k = 0.010                                    # smooth maximum: sand laps around stones
    h = np.logaddexp(st.h / k, drift / k) * k
    is_sand = sat(drift - st.h, -0.02, 0.03)
    alb = mix(C("#8c674d"), C("#a98360"), sat(tone(60), -1, 1)) * (1 + 0.06 * nz(61, 150, 480, 0.2))
    lag = mix(C("#6f5a4c"), C("#8d7058"), sat(tone(65, 20, 400, 0.6), -1, 1)) * (1 + 0.12 * nz(62, 100, 480, 0.3))
    rock = mix(C("#4f4540"), C("#8a7160"), st.tone)
    alb = mix(mix(lag, rock, st.mask), alb, is_sand)
    alb = mix(alb, C("#6d5546"), 0.45 * sat(crest(ph, 0.36), 0.55, 1) * cover * is_sand)      # dark grains on the crests
    alb = mix(alb, C("#bb9670"), 0.45 * sat(blur(h, 10 * SS) - h, 0, 0.05) * (1 - st.mask))
    rad = light(h, alb, PX, elev=17, sun="#ffe0bd", sky="#a79a9c", skyk=0.30)
    finish("dust", rad, h, 63, mean=0.150, sat_=0.66, contrast=1.05)


def dunes():
    ph, am = waves(N, 71, 24, 6, 0.13, 9, 0.16)
    ph = ph + 0.55 * nz(72, 3, 14, 1.3)
    am = np.minimum(am, 1.15)
    body = crest(ph, 0.30, 1.05) * am * (0.85 + 0.15 * tone(73, 3, 8))
    t = (ph / (2 * math.pi)) % 1.0
    lee = smooth(0.70, 0.76, t) * (1 - smooth(0.93, 1.0, t)) * sat(am, 0.35, 0.8)
    h = 0.52 * body * (1 + 0.35 * tone(70, 3, 9))
    # ripples bend around the dunes
    ph2, am2 = waves(N, 74, 32, 84, 0.16, 6, 0.10)
    ph2 = ph2 + 5.0 * body + 0.6 * nz(75, 6, 50, 1.2)
    ph3, am3 = waves(N, 76, 62, 150, 0.22, 4, 0.2)
    h += (1 - lee) * (0.030 * crest(ph2, 0.36, 1.1) * np.minimum(am2, 1.2) + 0.006 * crest(ph3, 0.4) * sat(nz(77, 4, 20), 0, 1.5))
    # slipped tongues on the lee side
    h += lee * (0.006 * nz(78, 12, 90, 1.1, (24, 4)) + 0.003 * nz(69, 60, 300, 0.7))
    h += 0.0015 * nz(79, 120, 490, 0.4)
    alb = mix(C("#9c8468"), C("#b89d7c"), sat(tone(80), -1, 1)) * (1 + 0.05 * nz(81, 150, 490, 0.2))
    alb = mix(alb, C("#6f5c4c"), 0.42 * sat(crest(ph2, 0.36), 0.35, 1) * (1 - lee) * sat(nz(82, 3, 20, 1), -0.9, 1.2))
    alb = mix(alb, C("#7b6858"), 0.35 * sat(0.25 - body, 0, 0.25))
    rad = light(h, alb, PX, elev=19, levels=9, sun="#ffe3c0", sky="#a3a4ae", skyk=0.46)
    finish("dunes", rad, h, 83, mean=0.20, even=0.45, sat_=0.72)


def salt():
    u = 0.012 * nz(91, 3, 10, 1.0) + 0.0016 * nz(92, 16, 160, 0.9); v = 0.012 * nz(93, 3, 10, 1.0) + 0.0016 * nz(94, 16, 160, 0.9)
    e1, d1, id1, ox, oy = cells(N, 15, 95, 0.72, u, v)
    e2, d2, id2, *_ = cells(N, 52, 96, 0.9, u * 0.7, v * 0.7)
    lump = 0.5 + 0.5 * tone(97, 30, 300, 0.7)
    old = sat(tone(98, 3, 20), -0.9, 0.7)       # crisp young ridges against dissolved ones
    ridge = np.exp(-(e1 / 0.0026) ** 1.3) * (0.35 + 0.65 * lump) * (0.35 + 0.65 * old)
    slit = np.exp(-(e1 / 0.00055) ** 2) * sat(tone(99, 20, 120), -0.3, 0.6) * old
    h = 0.030 * nz(100, 3, 30, 1.6) + 0.105 * ridge - 0.10 * slit - 0.020 * np.exp(-((e1 - 0.007) / 0.004) ** 2)
    h += 0.014 * np.exp(-(e2 / 0.0012) ** 1.4) * sat(tone(101, 4, 30), -0.2, 0.8) + (id1 - 0.5) * 0.012
    pop = np.maximum(nz(102, 60, 300, 0.7), 0) ** 2
    h += 0.0045 * pop * (0.3 + 0.7 * ridge + 0.6 * sat(tone(103, 4, 30), 0, 1)) + 0.0022 * nz(104, 120, 490, 0.5)
    alb = mix(C("#b9b1a5"), C("#d3cec6"), sat(tone(105), -1, 1)) * (1 + 0.04 * nz(106, 150, 490, 0.2))
    damp = sat(nz(107, 4, 40, 1.2) + 0.5 * (id1 - 0.5), 0.1, 2.0) * (1 - 0.8 * sat(ridge, 0, 0.5))
    alb = mix(alb, C("#8f8274"), 0.62 * damp)
    alb = mix(alb, C("#a08a82"), 0.30 * sat(nz(108, 5, 60, 1.2), 0.5, 2))
    alb = mix(alb, C("#e2dfd9"), 0.7 * sat(ridge, 0.1, 0.7))
    alb = mix(alb, C("#5f564c"), 0.7 * slit)
    rad = light(h, alb, PX, elev=17, sun="#ffe9d0", sky="#9fafc9", skyk=0.36, gloss=0.12 * damp, rough=0.4)
    finish("salt", rad, h, 109, mean=0.37, sat_=0.9)


def ice():
    r = np.random.default_rng(121)
    dark = Ink(N); pale = Ink(N); haze = Ink(N)
    fam = [18, 63, 128, 160]                    # directions in which the ice was pulled apart
    for i in range(150):
        big = r.random() ** 3
        p = crack(r, r.random(), r.random(), fam[r.integers(0, 4)] + r.normal(0, 9), 0.10 + 0.7 * r.random() ** 1.5, 0.14)
        w = 0.0004 + 0.0022 * big
        haze.line(p, w * 9 + 0.004, (0, 0, 0, 0.10 + 0.12 * r.random()))
        (dark if r.random() < 0.55 else pale).line(p, w, (0, 0, 0, 0.45 + 0.5 * r.random()))
        for _ in range(int(3 + 22 * big)):        # feather cracks along the main one
            q = p[r.integers(0, len(p))]
            pale.line(crack(r, q[0], q[1], r.uniform(0, 360), 0.006 + 0.03 * r.random(), 0.3, 0.002), 0.0003, (0, 0, 0, 0.25 + 0.4 * r.random()))
    j = 0.0011
    ju, jv = j * nz(122, 8, 60, 1.2), j * nz(123, 8, 60, 1.2)
    dk = warp(dark.get(), ju, jv); pl = warp(pale.get(), ju, jv); hz = blur(warp(haze.get(), ju * 4, jv * 4), 4 * SS)
    u, v = 0.02 * nz(124, 3, 10, 1), 0.02 * nz(125, 3, 10, 1)
    e, d, idc, *_ = cells(N, 26, 126, 0.95, u + ju * 2, v + jv * 2)
    web = np.exp(-(e / 0.0007) ** 1.5) * sat(tone(127, 4, 30), -0.1, 0.7)
    h = 0.035 * nz(128, 3, 24, 1.8) + (idc - 0.5) * 0.010 + 0.0045 * nz(129, 24, 160, 1.0, (30, 3)) - 0.055 * dk - 0.022 * web + 0.012 * pl
    h += 0.0013 * nz(130, 150, 480, 0.4)
    # wind-packed snow in the lows and behind edges
    f = nz(131, 4, 200, 1.35, (35, 2.6)) + 1.6 * sat(blur(h, 16 * SS) - h, 0.0, 0.05)
    snow_ = smooth(0.9, 3.0, f) * 0.8
    h += 0.030 * snow_ * (0.7 + 0.3 * tone(132, 30, 200)) + 0.0020 * snow_ * nz(133, 80, 400, 0.6)
    deep = sat(tone(134, 3, 60, 1.3), -1, 1)
    alb = mix(C("#46586a"), C("#6f8494"), deep) * (0.90 + 0.20 * idc)
    bub = sat(nz(135, 110, 460, 0.2), 1.4, 2.6) * sat(tone(136, 4, 30), -0.1, 0.8)
    alb = mix(alb, C("#a9b8c1"), np.clip(0.45 * hz + 0.6 * pl + 0.45 * bub + 0.35 * web, 0, 0.9))
    alb = mix(alb, C("#1f2a35"), np.clip(0.85 * dk + 0.18 * blur(dk, 5 * SS) * 4, 0, 0.92))
    alb = mix(alb, C("#c6cdd2"), 0.85 * snow_)
    rad = light(h, alb, PX, elev=17, sky="#90a8c4", skyk=0.36, gloss=0.8 * (1 - snow_), rough=0.42)
    finish("ice", rad, h, 137, mean=0.155, sat_=0.85)


def snow():
    w = 27                                      # wind direction
    f = nz(141, 5, 150, 1.25, (w, 4.5))
    g = nz(142, 14, 300, 1.05, (w, 3.2))
    # sastrugi: smooth backs, undercut fronts towards the wind
    ph, am = waves(N, 143, w, 13, 0.34, 2, 0.35)
    t = crest(ph + 1.0 * f, 0.22, 1.0) * np.minimum(am, 1.3)
    cut = sat(tone(144, 4, 20), -0.8, 0.8)
    h = 0.045 * nz(145, 3, 16, 1.7) + 0.085 * t * cut * (0.6 + 0.4 * np.tanh(f)) + 0.020 * np.tanh(g * 1.3) * (0.4 + 0.6 * cut) + 0.018 * f
    ph2, am2 = waves(N, 146, w + 8, 95, 0.24, 3, 0.25)
    h += 0.0045 * crest(ph2, 0.35) * np.minimum(am2, 1.2) * (1 - 0.8 * cut)
    h = blur(h, 0.8 * SS) + 0.0016 * nz(147, 90, 490, 0.5)
    alb = mix(C("#c9ccd0"), C("#dcdedf"), sat(tone(148), -1, 1)) * (1 + 0.025 * nz(149, 200, 490, 0.1))
    r = np.random.default_rng(150)
    spark = (r.random((N // SS, N // SS)) > 0.9993).repeat(SS, 0).repeat(SS, 1) * F(0.35)
    rad = light(h, alb, PX, elev=16, sun="#ffe6cc", sky="#9db4d6", skyk=0.40) + spark * C("#fff4e6") * 0.4
    finish("snow", rad, h, 151, mean=0.40, sat_=0.9, contrast=1.05)


def lava():
    e1, id1, e2, id2, tilt, u, v = plates(161, 12, 40, 0.0005)
    heat = sat(nz(170, 3, 24, 1.1), -0.5, 1.7)  # where the melt is close to the surface
    gap = 1 - smooth(0.0004 + 0.0012 * heat, 0.0012 + 0.0034 * heat, e1)
    fine = (1 - smooth(0.0001, 0.0011 + 0.0006 * heat, e2)) * sat(heat + 0.35 * tone(171, 6, 60), 0.15, 0.9)
    ph, am = waves(N, 172, 130, 75, 0.32, 2, 0.6)
    fold = sat(nz(173, 4, 16, 0.5), -0.3, 0.9)
    skin = 0.034 * fold * (0.5 + 0.5 * np.cos(ph + 2.6 * nz(174, 5, 30, 1.0))) * np.minimum(am, 1.4)
    h = 0.09 * nz(175, 3, 24, 1.5) + (id1 - 0.5) * 0.10 + tilt * 0.07 + 0.09 * (1 - np.exp(-e1 / 0.005)) - gap * 0.30 + skin
    h += 0.011 * nz(176, 30, 400, 1.3) - fine * 0.05 - 0.02 * sat(nz(177, 130, 420, 0.4), 1.2, 2.6)
    st = Stones(h, PX).add(178, 5000, 0.025, 0.32, 2.4, sat(shrink(0.2 + 0.3 * tone(179, 4, 20) - 0.5 * heat, 4), 0.01, 1), flat=0.65)
    h = st.h
    alb = mix(C("#26241f"), C("#3c3936"), sat(tone(180), -1, 1)) * (0.85 + 0.3 * id1) * (1 + 0.14 * nz(181, 120, 480, 0.3))
    alb = mix(alb, C("#544a44"), 0.35 * sat(nz(182, 5, 150, 1.0), 0.4, 2))
    wob = 0.75 + 0.35 * tone(183, 8, 50, 0.9)
    T = np.clip(gap * sat(heat, 0.05, 0.75) * wob + 0.55 * fine * sat(heat, 0.15, 0.9) * wob, 0, 1)
    melt = ramp(T, [(0, "#000000"), (0.25, "#260300"), (0.5, "#8a1c04"), (0.75, "#d9560f"), (1, "#ffae45")]) * (0.05 + T ** 1.5)
    halo = np.stack([blur(c, 5 * SS) * 0.9 + blur(c, 22 * SS) * 0.7 for c in melt])
    rad = light(h, alb, PX, elev=18, gloss=0.30 * np.ones_like(h), rough=0.55, skyk=0.34, sky="#94949f", sun="#ffdcb8")
    k = float(np.median(luma(rad)))
    g = (melt * 26 + halo * 1.6 * (0.3 + 0.7 * (1 - st.mask))) * k
    finish("lava", rad + g, h, 184, mean=0.030, keep=g, sat_=0.85)


def rust():
    # an iron crust that weathers in thin sheets
    f = nz(191, 4, 60, 1.9) + 0.035 * nz(192, 60, 300, 1.0)
    lv = f * 2.6 + 0.6 * tone(193, 3, 12)
    k = np.floor(lv); t = lv - k
    step = k + smooth(0.0, 0.16, t) * 1.0
    r = np.random.default_rng(194); pick = r.random(64).astype(F)
    sheet = pick[(k.astype(int) + 32) % 64]
    h = 0.055 * step + 0.012 * t + 0.0040 * nz(195, 40, 490, 0.9)
    pits = sat(nz(196, 90, 330, 0.3), 1.1, 2.6) * sat(tone(197, 4, 40), -0.4, 0.6)
    h -= 0.035 * pits
    e, d, idc, *_ = cells(N, 24, 198, 0.95, 0.012 * nz(199, 4, 30, 1.2), 0.012 * nz(200, 4, 30, 1.2))
    slit = np.exp(-(e / 0.0007) ** 1.5) * sat(tone(201, 5, 40), 0.0, 0.7)
    h -= 0.07 * slit
    st = Stones(h, PX).add(202, 13000, 0.02, 0.30, 2.4, sat(shrink(0.25 + 0.5 * tone(203, 4, 40), 4), 0.03, 1), flat=0.42, round_=0.07, long=1.8)
    h = st.h
    low = sat(blur(h, 14 * SS) - h, -0.01, 0.06)
    crust = mix(C("#3a2f2d"), C("#5d443a"), sheet) * (1 + 0.12 * nz(204, 100, 480, 0.3))
    crust = mix(crust, C("#4a4444"), sat(nz(205, 5, 80, 1.0), 0.2, 1.6) * 0.8)              # blue-grey haematite
    alb = mix(crust, C("#74503c"), 0.70 * low * (0.6 + 0.4 * tone(206, 20, 200)))
    alb = mix(alb, C("#8d6447"), 0.40 * sat(nz(207, 8, 200, 1.0, (75, 3)), 0.7, 2.2))
    alb = mix(alb, mix(C("#40322e"), C("#7a5442"), st.tone), st.mask * 0.8)
    rad = light(h, alb, PX, elev=18, gloss=0.55 * (1 - low), rough=0.5, skyk=0.30, sky="#98a0b0")
    finish("rust", rad, h, 208, mean=0.085, sat_=0.75)


def gravel():
    h = 0.05 * nz(211, 3, 30, 1.6) + 0.010 * nz(212, 80, 480, 0.6)
    st = Stones(h, PX)
    st.add(213, 26000, 0.045, 0.11, 1.5, flat=0.75, sink=0.25, round_=0.2, pile=True)
    d = sat(shrink(0.45 + 0.5 * tone(214, 4, 24), 4), 0.06, 1)
    st.add(215, 6500, 0.09, 0.34, 1.9, d, flat=0.72, sink=0.18, round_=0.18, pile=True)
    st.add(216, 30000, 0.028, 0.07, 1.6, 1.05 - d, flat=0.8, sink=0.2, round_=0.2, pile=True)
    h = st.h
    q = st.tone
    kind = np.modf(q * 7.31)[0]
    alb = mix(C("#5a5854"), C("#8d8a83"), np.modf(q * 3.77)[0])
    alb = np.where(kind > 0.72, mix(C("#6b5a4c"), C("#8c7866"), np.modf(q * 5.1)[0]), alb)
    alb = np.where(kind > 0.93, C("#b7b1a6"), alb); alb = np.where(kind < 0.10, C("#3f3f42"), alb)
    alb = mix(C("#4d463f"), alb, st.mask) * (1 + 0.10 * nz(217, 60, 490, 0.5))
    alb = alb * (1 + 0.14 * tone(218, 3, 20))
    rad = light(h, alb, PX, elev=20, skyk=0.34, sky="#94a2b8")
    finish("gravel", rad, h, 219, mean=0.135, sat_=0.85)


def mud():
    h = 0.075 * nz(221, 5, 60, 1.35)
    dz, track = carve(h, 222, 26000, 80)
    h += up(blur(dz, 0.8), N) * 1.2
    h += 0.006 * nz(223, 40, 400, 0.9)
    level = np.percentile(h, 19)
    wet = smooth(0.16, 0.0, h - level)
    e, d, idc, *_ = cells(N, 60, 224, 0.9, 0.006 * nz(225, 6, 80, 1.1), 0.006 * nz(226, 6, 80, 1.1))
    dry = sat(h - level, 0.09, 0.20)
    h += dry * (0.016 * (1 - np.exp(-e / 0.0016)) - 0.030 * np.exp(-(e / 0.0006) ** 1.5))
    st = Stones(h, PX).add(227, 2600, 0.025, 0.26, 2.3, flat=0.55, sink=0.45)
    h = st.h
    depth = np.maximum(level - h, 0)
    water = smooth(0.0, 0.006, level - h)
    hs = np.where(water > 0, np.maximum(h, level + 0.0006 * nz(228, 30, 200, 0.6)), h)
    alb = mix(C("#3a342e"), C("#524840"), sat(tone(229), -1, 1)) * (1 + 0.08 * nz(230, 100, 480, 0.3))
    alb = mix(alb, C("#62574b"), 0.55 * dry)
    alb = alb * (1 - 0.45 * wet)
    alb = mix(alb, C("#62594f") * (0.6 + 0.7 * st.tone), st.mask * 0.7 * (1 - water))
    alb = mix(alb, C("#544c3c"), 0.30 * sat(nz(231, 6, 90, 1.2), 0.6, 2) * (1 - water))
    bed = np.exp(-depth[None] / np.array([0.07, 0.10, 0.11], F)[:, None, None])
    alb = alb * mix(1.0, bed * 0.75, water)
    rad = light(hs, alb, PX, elev=17, gloss=np.clip(0.25 + 0.75 * wet, 0, 1), rough=0.33, skyk=0.40, sky="#93a4ba")
    # the pools mirror the dusk sky, slightly uneven
    rad += water * C("#7f93ac") * 0.050 * (1 + 0.25 * tone(232, 3, 9))
    finish("mud", rad, hs, 233, mean=0.058, sat_=0.75)


def moss():
    r = np.random.default_rng(241)
    x, y = grid(N); x /= N; y /= N
    # growth follows faint old rings
    ring = 0
    for _ in range(9):
        dx = (x - r.random() + 0.5) % 1 - 0.5; dy = (y - r.random() + 0.5) % 1 - 0.5
        q = np.hypot(dx, dy) + 0.010 * nz(int(r.integers(1000, 9000)), 4, 30, 1.2); rr = r.uniform(0.07, 0.2)
        ring = np.maximum(ring, np.exp(-((q - rr) / 0.013) ** 2) * r.uniform(0.5, 1.0))
    ground = 0.06 * nz(242, 3, 40, 1.6) + 0.008 * nz(243, 40, 480, 0.8)
    st = Stones(ground, PX).add(244, 5000, 0.025, 0.40, 2.2, flat=0.6)
    grow = nz(245, 4, 120, 1.2) * 0.8 + 0.9 * ring + 0.15
    u, v = 0.0035 * nz(246, 10, 120, 1.0), 0.0035 * nz(247, 10, 120, 1.0)
    H = np.full((N, N), -1, F); tint = np.zeros((N, N), F); idn = np.zeros((N, N), F)
    for i, (k, sz) in enumerate(((30, 0.16), (58, 0.105), (112, 0.06))):
        e, d, idc, *_ = cells(N, k, 248 + i, 0.95, u, v)
        lim = 0.62 / k * (0.45 + 0.75 * np.modf(idc * 9.7)[0])
        dome = np.sqrt(np.clip(1 - (d / lim) ** 2, 0, 1)) * np.minimum(1, e / (0.12 / k))
        live = sat(grow + (idc - 0.5) * 1.2, 0.0, 0.5)
        hh = sz * dome * live
        up_ = hh > np.maximum(H, 0.004)
        H = np.where(up_, hh, H); idn = np.where(up_, np.modf(idc * 5.3)[0], idn)
    cover = smooth(0.004, 0.02, H)
    fur = nz(252, 130, 490, 0.1)
    h = np.maximum(st.h, blur(st.h, 5 * SS) + H + cover * (0.0075 * fur + 0.006 * nz(253, 60, 200, 0.4)))
    alb = mix(C("#4b443d"), C("#625a50"), sat(tone(254), -1, 1)) * (1 + 0.10 * nz(255, 100, 480, 0.3))
    alb = mix(alb, C("#6a665f") * (0.6 + 0.7 * st.tone), st.mask * 0.8)
    hue = sat(nz(256, 3, 24, 1.0) * 0.8 + (idn - 0.5) * 1.8, -0.9, 0.9)
    teal = mix(C("#33504c"), C("#64807a"), idn); viol = mix(C("#4c4056"), C("#7a6c84"), idn)
    green = mix(teal, viol, smooth(0.45, 0.85, hue)) * (1 + 0.20 * fur * 0.7)
    old = sat(nz(257, 5, 80, 1.0) + ring * 0.4, 0.8, 2.0)
    green = mix(green, C("#857d6b"), 0.65 * old)
    alb = mix(alb, green, cover)
    dots = Ink(N)
    xs, ys = r.random(2600), r.random(2600)
    for a, b in zip(xs, ys):
        dots.line([(a, b), (a + 1e-6, b)], 0.0008 + 0.0009 * r.random(), (0, 0, 0, 0.5 + 0.5 * r.random()))
    s = dots.get() * cover
    h += 0.03 * s; alb = mix(alb, C("#a7b3a6"), 0.7 * s)
    rad = light(h, alb, PX, elev=18, skyk=0.36, sky="#93a6bd")
    finish("moss", rad, h, 258, mean=0.085, sat_=0.55)


def grass():
    r = np.random.default_rng(261)
    h = 0.05 * nz(262, 3, 40, 1.6) + 0.007 * nz(263, 50, 480, 0.8)
    st = Stones(h, PX).add(264, 7500, 0.022, 0.30, 2.3, flat=0.55)
    h = st.h
    veg = sat(nz(265, 4, 60, 1.1), -1.0, 1.6)
    ink = Ink(N, True); ht = Ink(N)
    xs, ys = scatter(r, 1.0, 6200, np.clip(shrink(veg, 8), 0.02, 1) ** 1.3)
    straw = [srgb(lin(hexc(c))) for c in ("#8e7f58", "#a39366", "#75704a", "#5f6542", "#b3a27a", "#6d5f45")]
    size = 0.35 + 0.65 * r.random(len(xs)) ** 2
    for x, y, q in zip(xs, ys, size):
        base = straw[r.integers(0, 6)]; L0 = 0.0125 * q
        n = int(10 + 30 * q)
        an = r.uniform(0, 6.283, n); ln = L0 * r.uniform(0.35, 1.0, n); of = r.normal(0, 0.0022 * q, (n, 2)); sh = r.uniform(0.7, 1.25, n)
        for a, l, o, k in zip(an, ln, of, sh):
            ca, sa = math.cos(a), math.sin(a)
            x0, y0 = x + o[0], y + o[1]
            x1, y1 = x0 + ca * l * 0.55, y0 + sa * l * 0.55
            x2, y2 = x0 + ca * l + 0.0030 * q, y0 + sa * l + 0.0021 * q     # bent by the wind
            c = [min(1, v * k) for v in base]
            ink.line([(x0, y0), (x1, y1)], 0.00085, (*c, 0.95)); ink.line([(x1, y1), (x2, y2)], 0.00055, (*c, 0.9))
            z = 0.35 + 0.6 * q * k * 0.8
            ht.line([(x0, y0), (x1, y1)], 0.00085, (0, 0, 0, min(1, z))); ht.line([(x1, y1), (x2, y2)], 0.00055, (0, 0, 0, z * 0.55))
    col, a = ink.get(); col = lin(col / np.maximum(a, 1e-3)); z = ht.get()
    alb = mix(C("#5b4d3e"), C("#7b6a55"), sat(tone(266), -1, 1)) * (1 + 0.10 * nz(267, 100, 480, 0.3))
    alb = mix(alb, C("#6a6048"), 0.6 * veg)                         # litter between the tufts
    alb = mix(alb, C("#77705f") * (0.6 + 0.7 * st.tone), st.mask * 0.8)
    alb = mix(alb, C("#5c6148"), 0.35 * sat(nz(268, 5, 200, 0.9), 0.4, 2) * (1 - st.mask))
    alb = mix(alb, col, a)
    h = h + 0.16 * z + 0.05 * blur(a, 2.5 * SS)
    rad = light(h, alb, PX, elev=20, skyk=0.40, sky="#97a7bb", wrapk=0.25)
    finish("grass", rad, h, 269, mean=0.13, sat_=0.85)


def sand():
    ph, am = waves(N, 271, 58, 105, 0.15, 6, 0.10)
    ph = ph + 0.9 * nz(272, 5, 40, 1.2)
    patch = sat(nz(273, 3, 18, 1.0), -0.9, 1.0)
    h = 0.055 * nz(274, 3, 30, 1.8) + 0.021 * crest(ph, 0.42, 0.9) * np.minimum(am, 1.2) * patch + 0.0016 * nz(275, 60, 490, 0.5)
    h += 0.010 * nz(276, 12, 90, 1.2) * (1 - patch)
    # lines left by falling water: contours of a smooth surface
    s = nz(277, 3, 9, 1.6) * 1.5 + 0.05 * nz(278, 12, 90, 1.0)
    t = np.abs(((s * 1.3) % 1.0) - 0.5) * 2
    line = np.exp(-(np.minimum(t, 1) / 0.045) ** 2) * sat(tone(279, 6, 60), -0.2, 0.8)
    h += 0.010 * line
    dens = np.clip(shrink(line, 8), 0, 1) * 0.9 + 0.035
    st = Stones(h, PX).add(280, 5200, 0.018, 0.075, 2.0, dens, flat=0.5, sink=0.25, round_=0.25, long=1.8)
    st.add(281, 260, 0.06, 0.20, 2.2, flat=0.55, sink=0.4, round_=0.25)
    h = st.h
    damp = sat(((s * 1.3) % 1.0), 0.5, 0.95) * sat(tone(282, 3, 14), -0.8, 0.6)
    alb = mix(C("#a99b86"), C("#c0b29b"), sat(tone(283), -1, 1)) * (1 + 0.06 * nz(284, 150, 490, 0.2))
    alb = alb * (1 - 0.26 * damp)
    alb = mix(alb, C("#6d6255"), 0.40 * line + 0.18 * sat(nz(285, 6, 120, 1.0), 0.6, 2.2))
    q = st.tone
    alb = mix(alb, np.where(q > 0.6, C("#d5cbbb"), mix(C("#4d4842"), C("#8d8072"), q / 0.6)), st.mask * 0.85)
    rad = light(h, alb, PX, elev=17, skyk=0.36, sky="#9fb0c4", gloss=0.18 * damp, rough=0.4)
    finish("sand", rad, h, 286, mean=0.27, sat_=0.88)


def blade(st, r, x, y, deg, length, width, lift):
    """One crystal lying at an angle: six-sided prism with a pointed end; it rises towards the tip."""
    n = st.n; L = length / PX; W = width / PX
    w, dx, dy = _win(n, x + math.cos(deg) * L / 2, y + math.sin(deg) * L / 2, L * 0.62 + W)
    ca, sa = math.cos(deg), math.sin(deg)
    a = dx * ca + dy * sa + L / 2; b = -dx * sa + dy * ca          # along (0..L) and across
    sk = r.uniform(-0.25, 0.25)
    roof = np.minimum.reduce([1.0 + 0 * b, (W - b) / W * 1.9 + sk, (W + b) / W * 1.9 - sk, (L - a) / W * r.uniform(0.7, 1.3) + 0.2 * b / W, a / W * 2 + 0.6])
    z = a / L * lift + roof * width * 0.8
    old = st.h[w]; base = float(old.mean()) - 0.3 * width
    on = (roof > 0) & (base + z > old)
    st.h[w] = np.where(on, base + z, old)
    st.gem[w] = np.where(on, 0.25 + 0.75 * np.clip(a / L, 0, 1), st.gem[w])
    st.tone[w] = np.where(on, F(r.random()), st.tone[w])


def crystal():
    r = np.random.default_rng(291)
    h = 0.06 * nz(292, 3, 40, 1.6) + 0.010 * nz(293, 40, 480, 0.8)
    st = Stones(h, PX).add(294, 15000, 0.022, 0.30, 2.2, sat(shrink(0.45 + 0.5 * tone(295, 4, 30), 4), 0.05, 1), flat=0.6, round_=0.05)
    rock = st.mask.copy(); rt = st.tone.copy(); st.gem = np.zeros_like(h)
    vein = ridged(N, 296, 4, 3, 0.5, 2.0)
    xs, ys = scatter(r, N, 1250, np.clip(shrink(vein, 8) * 1.3, 0.01, 1) ** 2)
    for x, y in zip(xs, ys):
        s = 0.10 + 0.42 * r.random() ** 2.5; a0 = r.uniform(0, 6.283); fan = r.uniform(0.6, 3.0)
        for _ in range(int(r.integers(2, 8))):
            L = s * r.uniform(0.45, 1.15)
            blade(st, r, x + r.normal(0, 0.10) * s / PX, y + r.normal(0, 0.10) * s / PX, a0 + r.normal(0, fan * 0.5), L, L * r.uniform(0.07, 0.15) + 0.008, L * r.uniform(0.15, 0.7))
    h = st.h; gem = st.gem; on = (gem > 0).astype(F)
    alb = mix(C("#45434a"), C("#605d63"), sat(tone(297), -1, 1)) * (1 + 0.10 * nz(298, 100, 480, 0.3))
    alb = mix(alb, C("#625e62") * (0.6 + 0.8 * rt), rock * 0.8)
    alb = mix(alb, C("#8b8794"), 0.45 * sat(vein, 0.45, 0.9))        # mineral bloom
    q = st.tone
    body = mix(mix(C("#5e7d86"), C("#9db4b8"), gem), mix(C("#6f6280"), C("#b0a4b6"), gem), sat(nz(299, 3, 14, 0.8) + (q - 0.5), 0.1, 0.9))
    alb = mix(alb, body * (0.75 + 0.5 * q), on)
    rad = light(h, alb, PX, elev=20, skyk=0.38, sky="#97a5bd", gloss=0.08 + 0.92 * on, rough=0.38, wrapk=0.12, radii=(2, 6, 18, 40))
    rad += on * body * 0.10 * gem                                    # light let through the tips
    finish("crystal", rad, h, 300, mean=0.095, sat_=0.85)


def ash():
    w = 38
    h = 0.075 * nz(311, 3, 30, 1.75) + 0.012 * nz(312, 14, 110, 1.2, (w, 2.5))
    ph, am = waves(N, 313, w, 58, 0.24, 3, 0.25)
    rip = sat(nz(314, 3, 16, 0.9), -0.2, 1.4)
    h += 0.016 * crest(ph, 0.36) * np.minimum(am, 1.2) * rip
    craters(h, 315, 420, 0.05, 0.34, 2.2, 0.6)
    h = blur(h, 1.0 * SS)
    e, d, idc, *_ = cells(N, 17, 316, 0.95, 0.02 * nz(317, 3, 7, 1.2) + 0.0018 * nz(329, 12, 90, 1.1), 0.02 * nz(318, 3, 7, 1.2) + 0.0018 * nz(328, 12, 90, 1.1))
    slit = np.exp(-(e / 0.0009) ** 1.4) * sat(tone(319, 4, 30), 0.1, 0.8)
    h += -0.055 * slit + 0.0028 * nz(320, 90, 490, 0.5)
    st = Stones(h, PX).add(321, 11000, 0.018, 0.24, 2.5, sat(shrink(0.4 + 0.45 * tone(322, 4, 24), 4), 0.05, 1), flat=0.7, sink=0.35, round_=0.16)
    h = st.h
    streak = nz(323, 6, 160, 1.0, (w, 9))
    alb = mix(C("#4a4846"), C("#6a6764"), sat(tone(324), -1, 1)) * (1 + 0.08 * nz(325, 130, 490, 0.2))
    alb = mix(alb, C("#8d8984"), 0.32 * sat(streak, 0.4, 2.6))
    alb = mix(alb, C("#3a3734"), 0.45 * sat(-streak, 0.5, 2.2))
    alb = mix(alb, C("#66554b"), 0.30 * sat(nz(326, 4, 60, 1.2), 0.5, 2))
    alb = mix(alb, mix(C("#2f2d2c"), C("#8c8781"), st.tone ** 2), st.mask * 0.8)
    rad = light(h, alb, PX, elev=17, skyk=0.30, sky="#8f98a8")
    finish("ash", rad, h, 327, mean=0.095, sat_=0.85)


TABLE = {k: v for k, v in list(globals().items()) if k in (
    "regolith basalt dust dunes salt ice snow lava rust gravel mud moss grass sand crystal ash").split()}
if __name__ == "__main__":
    run(TABLE)
