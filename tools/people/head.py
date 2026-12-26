"""The human head as one sculpture with parameters. Units of 10 cm, eyes at y = 0, face toward z."""
import numpy as np

from sdf import F, ball, box, bump, chain, cone, ell, fbm, line2, noise, smax, smin, step, turn

BASE = dict(
    # head
    jaw_w=0.0, jaw_y=0.0, chin_w=0.0, chin_y=0.0, chin_z=0.0, cheek=0.0, fat=0.0, brow=0.0, temple=0.0, neck=0.47, throat=1.0, trap=0.0, ear=1.0,
    # eyes: opening, tilt of the corners, fold of the upper lid, depth, puffiness under the eye
    open=1.0, tilt=0.0, fold=0.0, deep=0.0, bag=0.0, eye_w=1.0, lash=0.0,
    # nose
    n_w=0.0, n_len=0.0, n_z=0.0, n_bridge=0.0, n_tip=0.0, n_up=0.0, n_hump=0.0, n_wing=0.0,
    # mouth: fullness, width, opening, corners
    l_up=0.0, l_low=0.0, l_w=0.0, gape=0.0, smile=0.0, l_z=0.0,
    # age
    lines=0.0, seed=1,
)
EYE = (0.315, 0.0, 0.558)
EYE_R = 0.130


def params(**k):
    p = dict(BASE)
    p.update(k)
    return p


def sym(x, k=0.012):
    return np.sqrt(x * x + F(k * k))


def lid_edges(u, P):
    """Height of the upper and lower lid edge; u runs from -1 (inner corner) to 1 (outer corner)."""
    t = np.clip(u, -1.3, 1.3)
    arch = np.maximum(1 - np.abs(t + 0.10 - 0.10 * t * t) ** 2.3, -0.5)
    up = F(0.050 * P["open"]) * arch - F(0.012 * (1 - P["open"]))
    low = F(-0.041 * (0.35 + 0.65 * P["open"])) * np.maximum(1 - np.abs(t - 0.12) ** 2.4, -0.5)
    if P["open"] < 0.2:  # closed: both edges meet on one downward curve
        c = F(-0.030) * np.maximum(1 - t * t, -0.5)
        up, low = c + F(0.001), c - F(0.001)
    slant = F(P["tilt"] * 0.03 + 0.008) * t
    return up + slant, low + slant


def eye_local(ax, y, z, P):
    ex, ey, ez = EYE
    return ax - F(ex), y - F(ey), z - F(ez + 0.0 - 0.05 * P["deep"])


def eyeball(ax, y, z, P):
    x, y, z = eye_local(ax, y, z, P)
    return np.sqrt(x * x + y * y + z * z) - F(EYE_R)


def head(x, y, z, P, eyes=True):
    """Skin (and eyeballs) of head and neck."""
    ax = sym(x)
    sx = np.sign(x)
    jw, cw = P["jaw_w"], P["chin_w"]
    # skull
    d = ell(x, y, z, (0, 0.41, -0.20), (0.745, 0.80, 0.93))
    d = smin(d, ell(x, y, z, (0, 0.36, 0.13), (0.61 + 0.03 * P["temple"], 0.60, 0.66)), 0.20)
    # the mass of the face
    face = ell(x, y, z, (0, -0.36, 0.14), (0.52 + 0.05 * P["fat"] + 0.03 * jw, 0.72, 0.585))
    d = smin(d, face, 0.18)
    # jaw: from the ear down and forward to the chin
    cy, cz = -1.02 + 0.09 * P["chin_y"], 0.60 + 0.06 * P["chin_z"]
    gx, gy = 0.475 + 0.075 * jw, -0.70 + 0.07 * P["jaw_y"]
    jaw = cone(ax, y, z, (0.575 + 0.03 * jw, -0.20, -0.10), (gx, gy, -0.02), 0.11, 0.125)
    jaw = smin(jaw, cone(ax, y, z, (gx, gy, -0.02), (0.13 + 0.05 * cw, cy, cz - 0.02), 0.125, 0.115), 0.08)
    d = smin(d, jaw, 0.20)
    chin = ell(ax, y, z, (0.045 + 0.05 * cw, cy + 0.01, cz + 0.045), (0.135 + 0.03 * cw, 0.115, 0.135))
    d = smin(d, chin, 0.13)
    # floor of the mouth, so that the jaw is not hollow below
    d = smin(d, ell(x, y, z, (0, -0.83, 0.18), (0.42 + 0.04 * jw + 0.05 * P["fat"], 0.26, 0.46)), 0.14)
    # cheek bones and cheeks
    ch = P["cheek"]
    d = smin(d, ell(ax, y, z, (0.43, -0.20 + 0.02 * ch, 0.40 + 0.015 * ch), (0.165 + 0.02 * ch, 0.13, 0.22)), 0.24)
    d = smin(d, cone(ax, y, z, (0.50, -0.17, 0.36), (0.66, -0.10, -0.05), 0.050, 0.020), 0.28)
    d = smin(d, ell(ax, y, z, (0.31 + 0.05 * P["fat"], -0.47 - 0.05 * P["fat"], 0.47), (0.20 + 0.05 * P["fat"], 0.24, 0.24 + 0.04 * P["fat"])), 0.20)
    # hollow below the cheek bone and at the temple
    d = d + F(0.012 * (1 - P["fat"]) + 0.014 * ch) * bump(((ax - 0.52) / 1.0) ** 2 + ((y + 0.52) / 1.4) ** 2 + ((z - 0.35) / 1.5) ** 2, 0.22)
    d = d + F(0.025) * bump((ax - 0.66) ** 2 + (y - 0.18) ** 2 + (z - 0.38) ** 2, 0.17)
    d = smin(d, ell(ax, y, z, (0.46 + 0.03 * jw, -0.50, 0.12), (0.13, 0.30, 0.22)), 0.18)
    # muzzle, which carries the lips
    d = smin(d, ell(x, y, z, (0, -0.70, 0.50 + 0.03 * P["l_z"]), (0.30, 0.27, 0.33)), 0.14)
    # brow ridge and sockets
    br = P["brow"]
    ridge = chain(ax, y, z, [(0.07, 0.155, 0.725), (0.29, 0.215, 0.665), (0.49, 0.13, 0.49)], [0.062 + 0.018 * br, 0.066 + 0.02 * br, 0.062], 0.05)
    d = smin(d, ridge, 0.13)
    d = smax(d, -ell(ax, y, z, (0.315, 0.005, 0.80), (0.205, 0.125, 0.185 + 0.03 * P["deep"])), 0.13)
    # nose
    nl = -0.415 - 0.06 * P["n_len"]
    nz = 0.93 + 0.07 * P["n_z"]
    up = 0.03 * P["n_up"]
    nw = 1 + 0.30 * P["n_w"]
    brz = 0.665 + 0.05 * P["n_bridge"]
    hump = 0.035 * P["n_hump"]
    nose = chain(x, y, z, [(0, 0.10, brz), (0, -0.13, (brz + nz) * 0.5 + 0.005 + hump), (0, nl + 0.02 + up, nz - 0.018)],
                 [0.060 * (0.7 + 0.3 * nw), 0.066 * (0.7 + 0.3 * nw), 0.070], 0.08)
    d = smin(d, nose, 0.13)
    d = smin(d, ell(x, y, z, (0, -0.30 + 0.5 * (nl + 0.415), 0.66), (0.125 * nw, 0.20, 0.17)), 0.09)
    tr = 0.078 * (1 + 0.16 * P["n_tip"] + 0.10 * P["n_w"])
    d = smin(d, ell(ax, y, z, (0.018 * nw, nl + up, nz - 0.005), (tr, tr * 0.92, tr * 0.92)), 0.085)
    wx = 0.108 * nw + 0.015 * P["n_wing"]
    d = smin(d, ell(ax, y, z, (wx, nl - 0.035, 0.80 + 0.03 * P["n_z"]), (0.052 + 0.012 * P["n_wing"], 0.058 + 0.008 * P["n_wing"], 0.088)), 0.045)
    d = smin(d, cone(x, y, z, (0, nl - 0.052 + up * 0.6, nz - 0.03), (0, nl - 0.095, 0.79), 0.030, 0.034), 0.04)
    # crease around the wing of the nose
    wing = (ax - F(wx + 0.052)) ** 2 + ((y - F(nl - 0.030)) * 0.55) ** 2 + ((z - 0.765) * 0.6) ** 2
    d = d + F(0.016) * bump(wing, 0.030)
    nostril = ell(*_tilt(ax - F(0.056 * nw), y - F(nl - 0.088), z - F(0.862 + 0.04 * P["n_z"]), 24), (0, 0, 0), (0.030 * nw, 0.034, 0.050))
    d = smax(d, -nostril, 0.022)
    # philtrum
    pt = (nl - 0.10) * 0.5 - 0.33
    d = d + F(0.014) * bump((x / 0.022) ** 2 * 0.001 + ((y - F(pt - 0.015)) * 0.42) ** 2, 0.030) * step(0.5, 0.7, z)
    d = d - F(0.007) * bump((ax - 0.036) ** 2 + ((y - F(pt - 0.02)) * 0.4) ** 2, 0.020) * step(0.5, 0.7, z)
    # lips
    g = P["gape"]
    lw = 1 + 0.14 * P["l_w"]
    lz = 0.035 * P["l_z"]
    my = -0.735
    sm = 0.03 * P["smile"]
    uf, lf = 1 + 0.45 * P["l_up"], 1 + 0.42 * P["l_low"]
    oy, od = 0.012 * g, 0.075 * g
    upper = chain(ax, y, z, [(0.0, my + 0.034 * uf + oy, 0.822 + lz), (0.075, my + 0.038 * uf + oy, 0.808 + lz), (0.17 * lw, my + 0.016 + oy * 0.6 + sm * 0.4, 0.728 + lz * 0.6), (0.245 * lw, my - 0.006 + sm, 0.640)],
                  [0.038 * uf, 0.040 * uf, 0.028 * (0.6 + 0.4 * uf), 0.014], 0.03)
    lower = chain(ax, y, z, [(0.0, my - 0.052 * lf - od, 0.798 + lz), (0.09, my - 0.049 * lf - od * 0.95, 0.782 + lz), (0.18 * lw, my - 0.026 - od * 0.55 + sm * 0.4, 0.705 + lz * 0.6), (0.245 * lw, my - 0.010 + sm, 0.638)],
                  [0.049 * lf, 0.047 * lf, 0.028 * (0.6 + 0.4 * lf), 0.013], 0.03)
    d = smin(d, upper, 0.035)
    d = smin(d, lower, 0.035)
    # the line between the lips, deeper at the corners
    seam = my + F(0.010) * bump((ax / 1.0) ** 2, 0.045) - F(0.008) * bump((ax - 0.10) ** 2, 0.06) + F(sm * 16) * ax * ax
    inner = step(0.262 * lw, 0.20 * lw, ax) * step(0.45, 0.60, z)
    if g > 0:
        half_h = F(0.5 * (oy + od)) * np.sqrt(np.clip(1 - (ax / F(0.215 * lw)) ** 2, 0, 1)) + F(0.004)
        mid = seam + F(oy) * 0.5 - F(od) * 0.5
        slot = np.maximum(np.abs(y - mid) - half_h, F(0.60) - z)
        d = smax(d, -np.maximum(slot, ax - F(0.225 * lw)), 0.02)
        teeth = ell(x, y, z, (0, my + 0.030, 0.40), (0.24, 0.055, 0.345))
        d = np.minimum(d, teeth)
    else:
        d = d + F(0.026) * bump((y - seam) ** 2, 0.0105) * inner
    d = d + F(0.020) * bump((ax - 0.262 * lw) ** 2 + (y - F(my - 0.012 + sm)) ** 2, 0.032) * step(0.4, 0.55, z)
    # fold below the lower lip
    d = d + F(0.022) * bump(((y - F(my - 0.148 - 0.02 * P["l_low"] - od)) / 1.0) ** 2 + (x * 0.30) ** 2, 0.042) * step(0.4, 0.6, z)
    # upper and lower lids: a shell around the eyeball with an almond opening
    ex, ey, ez = eye_local(ax, y, z, P)
    r = np.sqrt(ex * ex + ey * ey + ez * ez)
    fw = 0.142 * P["eye_w"]
    u = ex / F(fw)
    hu, hl = lid_edges(u, P)
    outside = np.maximum(np.maximum(ey - hu, hl - ey), (np.abs(u) - 1) * F(fw)) * F(0.8)
    lid = r - F(EYE_R + 0.017)
    # the upper lid carries a second, softer roll above the crease
    crease_h = hu + F(0.040 - 0.022 * P["fold"]) + F(0.004) * u
    lid = smax(lid, F(0.02) - ez, 0.02)
    d = smin(d, lid, 0.045 + 0.03 * P["fold"])
    d = d + F(0.019 * (1 - 0.75 * P["fold"])) * bump(ey - crease_h, 1) * 0 + F(0.017 * (1 - 0.8 * P["fold"])) * bump((ey - crease_h) ** 2, 0.013) * step(1.25, 0.8, np.abs(u)) * step(0.0, 0.05, ez)
    if P["fold"] > 0:
        d = smin(d, ell(ax, y, z, (0.30, 0.075, 0.62), (0.18, 0.055, 0.085)) + F(0.05 * (1 - P["fold"])), 0.05)
    if P["bag"] > 0:
        b = P["bag"]
        d = d - F(0.016 * b) * bump(((ax - 0.30) * 0.42) ** 2 + (y + 0.105) ** 2, 0.034)
        d = d + F(0.013 * b) * bump(((ax - 0.29) * 0.30) ** 2 + (y + 0.150 + (ax - 0.29) * 0.12) ** 2, 0.017)
    inside = r - F(EYE_R + 0.040)
    cut = np.maximum(np.maximum(outside, inside), F(0.040) - ez)
    d = smax(d, -cut, 0.014)
    # tear duct
    d = smin(d, ell(ax, y, z, (EYE[0] - fw * 0.97, -0.010 - 0.02 * P["tilt"], EYE[2] + 0.050 - 0.05 * P["deep"]), (0.026, 0.015, 0.026)), 0.014)
    # lines of age
    if P["lines"] > 0:
        d = d + wrinkles(x, ax, y, z, P)
    # ears
    if P["ear"] > 0:
        d = smin(d, ear(ax, y, z), 0.035)
    # neck
    nr = P["neck"]
    n = cone(x, y, z, (0, -0.55, -0.27), (0, -2.0, -0.36), nr, nr + 0.05)
    th = P["throat"]
    n = smin(n, cone(ax, y, z, (0.56, -0.42, -0.18), (0.085, -1.80, 0.10), 0.075, 0.07), 0.16)
    n = smin(n, ell(x, y, z, (0, -1.36, 0.115 + 0.03 * th + nr - 0.47), (0.10, 0.13, 0.10)), 0.12)
    if P["trap"] > 0:  # only seen without clothes
        n = smin(n, cone(ax, y, z, (0.35, -1.45, -0.42), (1.05, -1.95, -0.42), 0.22, 0.24), 0.30)
    d = smin(d, n, 0.12)
    if eyes:
        d = np.minimum(d, eyeball(ax, y, z, P))
    return d


def _tilt(x, y, z, deg):
    y, z = turn(y, z, deg)
    return x, y, z


def ear(ax, y, z):
    x, y, z = ax - F(0.715), y + F(0.17), z + F(0.10)
    y, z = turn(y, z, -14)
    x, z = turn(x, z, -20)
    # outline: wide above, narrow at the lobe; the front edge is almost straight
    w = F(0.135) + F(0.045) * np.clip(y * F(3.2), -1, 1)
    zz = np.where(z > 0, z * F(1.25), z)
    q = np.sqrt((y / F(0.295)) ** 2 + (zz / w) ** 2)
    sheet = np.maximum(np.abs(x - F(0.030) * q * q) - F(0.020), (q - 1) * F(0.13))
    # outer rim, thickest above and gone toward the lobe
    top = step(-0.20, 0.0, y - z * F(0.4))
    rim = np.sqrt(((q - F(0.90)) * F(0.15)) ** 2 + (x - F(0.040)) ** 2) - F(0.008) - F(0.018) * top
    # inner fold, forked above
    q2 = np.sqrt(((y - F(0.03)) / F(0.165)) ** 2 + ((z + F(0.012)) / F(0.085)) ** 2)
    fold = np.sqrt(((q2 - 1) * F(0.085)) ** 2 + (x - F(0.030)) ** 2) - F(0.019) * step(0.06, -0.03, z)
    e = smin(smin(sheet, rim, 0.025), fold, 0.030)
    e = smax(e, -ell(x, y, z, (0.055, -0.045, 0.020), (0.062, 0.085, 0.055)), 0.03)
    e = smin(e, ell(x, y, z, (0.022, -0.06, 0.098), (0.030, 0.042, 0.026)), 0.03)
    e = smin(e, ell(x, y, z, (0.026, -0.135, 0.030), (0.022, 0.022, 0.030)), 0.03)
    return smin(e, ell(x, y, z, (0.018, -0.235, 0.030), (0.030, 0.060, 0.055)), 0.045)


def wrinkles(x, ax, y, z, P):
    a = F(P["lines"])
    front = step(0.25, 0.45, z)
    wob = noise(x, y, z, 3.0, 5) * F(0.034)
    w = 0
    # forehead
    for i, yy in enumerate((0.37, 0.46, 0.57)):
        w = w + F(0.0075) * bump((y + wob - F(yy) - F(0.05) * bump(ax * ax, 0.25)) ** 2, 0.015) * step(0.52, 0.25, ax + wob * 4) * (F(0.55) + F(0.6) * noise(x, y, z, 5.5, 8 + i))
    # between the brows
    w = w + F(0.010) * bump((ax - F(0.055) - (y - F(0.18)) * F(0.12)) ** 2 + ((y - F(0.20)) * F(0.13)) ** 2, 0.013)
    # nose to mouth, mouth to chin
    w = w + F(0.019) * bump(line2(ax, y, [(0.185, -0.40), (0.245, -0.52), (0.325, -0.68), (0.335, -0.76)]), 0.034)
    w = w - F(0.020) * bump(line2(ax, y, [(0.27, -0.44), (0.35, -0.58), (0.41, -0.70)]), 0.065)
    w = w + F(0.010) * bump(line2(ax, y, [(0.285, -0.79), (0.31, -0.92), (0.30, -1.0)]), 0.032)
    # corners of the eyes
    for dy, ey in ((0.075, 0.05), (0.02, 0.0), (-0.05, -0.05)):
        w = w + F(0.0065) * bump(line2(ax, y + wob * F(0.6), [(0.485, ey * 0.5), (0.60, ey + dy)]), 0.010)
    # neck bands
    w = w + F(0.010) * bump((y + F(1.22) + wob * 2 - ax * F(0.15)) ** 2, 0.02) * step(-0.2, 0.1, z)
    return w * a * front


def skin_detail(P):
    """The head with pores and fine creases, only used for normals."""
    s = P["seed"]

    def f(x, y, z):
        d = head(x, y, z, P)
        ax = sym(x)
        r = eyeball(ax, y, z, P)
        skin = step(0.006, 0.03, r)
        d = d + skin * (F(0.0011) * noise(x, y, z, 26, s) + F(0.0008) * noise(x, y, z, 48, s + 1) + F(0.0016) * noise(x, y, z, 9, s + 2))
        lips = lip_mask(x, y, z, P)
        return d + lips * F(0.0035) * noise(x * 3.2, y * F(0.5), z, 14, 9)
    return f


def lip_mask(x, y, z, P):
    """1 on the red of the lips."""
    ax = np.abs(x)
    lw = 0.247 * (1 + 0.14 * P["l_w"])
    uf, lf = 1 + 0.45 * P["l_up"], 1 + 0.42 * P["l_low"]
    sm = 0.03 * P["smile"]
    g = P["gape"]
    t = np.clip(ax / F(lw), 0, 1.2)
    my = F(-0.735 + sm) * t * t + F(-0.735) * (1 - t * t)
    top = my + F(0.012 * g) + F(0.070 * uf) * np.clip(1 - t ** 1.7, -0.2, 1) * (1 - F(0.17) * bump(ax * ax, 0.028)) + F(0.004)
    low = my - F(0.075 * g) * np.clip(1 - t * t, 0, 1) - F(0.092 * lf) * np.sqrt(np.clip(1 - t ** 2.2, 0, 1)) - F(0.002)
    m = step(-0.010, 0.010, top - y) * step(-0.012, 0.012, y - low) * step(1.04, 0.94, t)
    return m * step(0.45, 0.6, z)
