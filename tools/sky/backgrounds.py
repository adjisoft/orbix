"""Dark, opaque 1024 px sky backgrounds."""
from skylib import *

N = 1024
SS = 1  # at this size the shrinking on the phone is supersampling enough
LIMIT = .122                                                       # mean luminance target ceiling (spec: under 14%)


def grid(k):
    g = (np.arange(N * k, dtype=F) + .5) / (N * k / 2) - 1
    x, y = np.meshgrid(g, g)
    return x, y


def P(x, y, z=0.0):
    return np.stack([x, y, np.full_like(x, z)]).astype(F)


def stars(k, seed, count, dens=None, bright=1.0, warm=.5, big=0):
    """Star field: Pareto fluxes, blackbody-like tints, bright ones with a soft halo."""
    n = N * k; rng = np.random.default_rng(seed); out = np.zeros((3, n, n), F)
    tints = np.array([hexc(h) for h in ("#a9c3ff", "#d5e2ff", "#ffffff", "#ffe9c9", "#ffcf9a", "#ffb37a")])
    pw = np.array([1 - warm, 1 - warm * .7, 1, .4 + warm, warm, warm * .6]); pw /= pw.sum()
    m = 0
    while m < count:
        px, py = rng.uniform(0, n, 2); i, j = int(py), int(px)
        if dens is not None and rng.random() > dens[i, j]:
            m += .5; continue
        m += 1
        f = min(1.0, .055 * rng.pareto(1.25) + .05) * bright
        s = (.42 + .42 * f) * k; R = int(3 * s + 2)
        _spot(out, px, py, s, f, tints[rng.choice(6, p=pw)], R)
    for _ in range(big):
        px, py = rng.uniform(8 * k, n - 8 * k, 2); t = tints[rng.choice(6, p=pw)]
        _spot(out, px, py, .85 * k, 1.1 * bright, t, 5 * k); _spot(out, px, py, 3.2 * k, .13 * bright, t, 12 * k)
    return out


def _spot(out, px, py, s, f, t, R):
    n = out.shape[1]
    x0, x1, y0, y1 = max(0, int(px) - R), min(n, int(px) + R + 1), max(0, int(py) - R), min(n, int(py) + R + 1)
    gx = np.exp(-((np.arange(x0, x1) + .5 - px) / s) ** 2); gy = np.exp(-((np.arange(y0, y1) + .5 - py) / s) ** 2)
    out[:, y0:y1, x0:x1] += (f * gy[:, None] * gx[None])[None] * t[:, None, None]


def finish(name, c, k, limit=LIMIT):
    c = 1 - np.exp(-1.25 * np.maximum(c, 0))
    m = float(luma(c).mean())
    if m > limit:
        c = c * (limit / m) ** 1.0
    rng = np.random.default_rng(1)
    c = c + (rng.random(c.shape[1:]) - .5)[None].astype(F) * .008          # dither against banding
    save(name, c, None, k)


def milkyway():
    k = SS; x, y = grid(k); a = math.radians(-32)
    u = x * math.cos(a) + y * math.sin(a); v = -x * math.sin(a) + y * math.cos(a)
    p = P(u, v, .4)
    n1 = fbm(p, 1.6, 7, 1, .58); n2 = fbm(warp(p, .25, 1.6, 2, 4), 3.2, 7, 3, .6)
    vv = v + .07 * n1
    band = np.exp(-(vv / .36) ** 2); core = np.exp(-(vv / .17) ** 2) * np.exp(-((u - .25) / .75) ** 2)
    q = np.stack([u * .55, v * 1.25, u * 0 + 1.3]); q = warp(q, .22, 1.8, 5, 5)
    rift = np.exp(-((v + .02 + .10 * np.sin(u * 2.6 + .6) + .05 * n1) / .085) ** 2)
    d = fbm(q, 2.2, 8, 6, .62)
    tau = 2.6 * rift * smooth(-.55, .55, d + .15) + 1.5 * smooth(.15, .95, d) * np.exp(-(v / .30) ** 2) + .6 * smooth(.2, .9, ridged(q, 2.4, 6, 7, .55)) * band
    light = col("#9aa6c4") * (.17 * band * (1 + .5 * n2))[None] + col("#ffd9a8") * (.44 * core * (1 + .45 * n2))[None] + col("#5d6fa0") * (.045 * np.exp(-(v / .8) ** 2))[None]
    ext = np.exp(-tau[None] * np.array([.72, 1.0, 1.35], F)[:, None, None])
    dens = np.clip((.10 + 1.0 * band + .3 * core) * np.exp(-tau), .05, 1)
    c = light * ext + stars(k, 11, 15000, dens, .55, .55) + stars(k, 12, 260, None, 1.0, .45, 5)
    g = np.random.default_rng(4)
    for _ in range(9):                                                       # small pink emission knots
        uu = g.uniform(-.9, .9); w = g.uniform(-.12, .12); r = g.uniform(.010, .030)
        c += col("#ff5a6e") * (.26 * np.exp(-(((u - uu) ** 2 + (v - w) ** 2) / r ** 2)) * (1 + .5 * n2))[None]
    finish("bg_milkyway", c, k)


def orion():
    k = SS; x, y = grid(k); p = P(x, y, .2)
    w = warp(p, .38, 1.15, 21, 6); n1 = fbm(w, 1.4, 8, 22, .60); n2 = fbm(w, 4.0, 7, 23, .62); rd = ridged(w, 2.0, 7, 24, .56)
    cx, cy = x + .10, y - .06
    r = np.hypot(cx * .95, cy * 1.15) + .20 * n1
    shell = np.exp(-((r - .50) / .20) ** 2); cav = np.exp(-(r / .36) ** 2); wide = np.exp(-(r / .85) ** 2)
    ha = (.52 * shell * (.55 + .9 * rd) + .20 * wide * (.8 + .6 * n2)) * (1 + .3 * n2)
    o3 = .46 * cav * (.65 + .8 * rd) * (1 + .35 * n2) + .06 * wide
    hot = .75 * np.exp(-(np.hypot(cx + .02, cy + .05) / .085) ** 1.4)
    c = col("#ff3d3f") * ha[None] + col("#2fc4bd") * o3[None] + col("#ffe3d2") * hot[None] + col("#ff9a62") * (.22 * shell * smooth(.45, .85, rd) * smooth(.1, -.4, x + y))[None]
    bay = smooth(.40, -.05, np.hypot((x + .42) * .8, (y + .40)) + .24 * n1 + .08 * n2)      # dark bay and dust
    d = fbm(warp(p, .30, 1.7, 26, 5), 2.1, 8, 25, .6)
    tau = 2.3 * bay + 1.7 * smooth(.10, .85, d) * (1 - .6 * cav) + .5 * smooth(.45, .9, ridged(w, 3.4, 5, 27))
    c = c * np.exp(-tau[None] * np.array([.80, 1.05, 1.1], F)[:, None, None]) + col("#1d1220") * (.10 * wide)[None]
    c += stars(k, 31, 900, np.clip(1 - .7 * np.minimum(tau, 1), .1, 1), .75, .4, 5)
    for a, b, f in ((-.115, .010, 1.4), (-.085, .030, 1.1), (-.130, .040, .9), (-.100, -.012, .8), (.02, .16, .9)):
        _spot(c, (a + 1) * N * k / 2, (b + 1) * N * k / 2, .8 * k, f, hexc("#e8f0ff"), 5 * k); _spot(c, (a + 1) * N * k / 2, (b + 1) * N * k / 2, 4 * k, .18 * f, hexc("#d0e4ff"), 14 * k)
    finish("bg_orion", c, k)


def carina():
    k = SS; x, y = grid(k); p = P(x, y, .7)
    w = warp(p, .30, 1.3, 41, 5); n1 = fbm(w, 1.5, 8, 42, .6); n2 = fbm(w, 4.4, 7, 43, .62); rd = ridged(w, 2.2, 7, 44, .56)
    lx, ly = .30, -1.05                                                        # the ionising cluster sits above the frame
    dl = np.hypot(x - lx, y - ly)
    back = col("#f59a4c") * (.90 * np.exp(-(dl / .95) ** 1.5) * (.74 + .34 * rd + .34 * n1 + .12 * n2))[None] + col("#58a8a6") * (.34 * np.exp(-((x + .45) ** 2 + (y + .55) ** 2) / .30) * (.75 + .4 * rd + .3 * n1))[None] \
        + col("#a8432f") * (.24 * np.exp(-((y - .25) / .55) ** 2) * (.7 + .5 * rd))[None]
    # dust density: tapering columns that lean toward the light and merge into a ragged cloud bank
    low = fbm(p, 1.3, 3, 46, .5); mid = fbm(p, 4.0, 4, 47, .55); hi = fbm(warp(p, .05, 3, 50), 7, 6, 48, .56)
    D = (y - .60 + .16 * low + .10 * np.sin(3.1 * x + .7)) / .20
    for tx, ty, bx, wt, wb, hd in ((-.26, -.52, -.58, .080, .30, .32), (.14, -.10, -.10, .058, .22, .30), (.50, .14, .36, .040, .15, .28), (-.80, .06, -1.0, .046, .16, .25), (.88, -.08, .98, .046, .20, .30)):
        t = np.clip((y - ty) / (.85 - ty), -.6, 1.2)                          # 0 at the head, 1 at the foot
        cx = tx + (bx - tx) * t ** 1 + (.075 * low + .040 * mid) * smooth(-.1, .5, t)
        wd = wt * (hd * np.exp(-((t - .07) / .07) ** 2) + .85) * (1 + .34 * mid) + (wb - wt) * np.clip(t, 0, 1.2) ** 1.5
        head = np.where(y < ty + wt, np.hypot((x - cx) / wd, (y - ty - wt + .35 * wt * mid) / (wt * 1.5)), np.abs(x - cx) / wd)
        D = np.maximum(D, (1 - head) * 1.25)
    D = D + .16 * mid + .17 * hi
    body = smooth(-.02, .34, D); deep = smooth(.1, 1.3, D)
    soft = blur(body, 3 * k)
    gy, gx = np.gradient(soft)
    rim = np.clip(-(gx * (lx - x) + gy * (ly - y)) / np.maximum(dl, .05) * 15 * k, 0, 1.4) * smooth(.15, .6, body)
    dust = col("#6e3420") * (.20 * (1 + .9 * n2 + .6 * hi) * (1 - .62 * deep) * np.exp(-dl / 2.2))[None] * 1.5 + col("#ffb869") * (.95 * rim * np.exp(-(dl / 1.5) ** 2) * (1 + .6 * hi))[None]
    evap = np.clip(blur(body, 10 * k) - .10, 0, 1) * (1 - body)               # ionised haze streaming off the surfaces
    c = back * (1 - .965 * body)[None] + dust * body[None] + col("#ffc890") * (.34 * evap * np.exp(-dl / .9))[None]
    veil_ = smooth(.25, .95, fbm(warp(p, .3, 1.6, 48, 5), 2.0, 7, 49, .6)) * (1 - body)
    c = c * np.exp(-1.0 * veil_)[None] * smooth(1.75, .55, np.hypot(x * .9, y * .75 + .1))[None]
    c += stars(k, 51, 1000, np.clip(1 - .99 * body, .005, 1), .8, .4, 0)
    finish("bg_carina", c, k)


def veil():
    k = SS; x, y = grid(k); c = np.zeros((3, N * k, N * k), F)
    al = x * .62 - y * .78; ac = x * .78 + y * .62                              # along and across the shock front
    env = np.exp(-((ac + .20 * np.sin(1.9 * al + .4)) / .40) ** 2)
    sheets = (("#3f86f5", .60, .017, .55), ("#4fa6ff", .52, .012, .80), ("#6fdce4", .42, .010, 1.05), ("#f0524e", .34, .012, .70), ("#a8cdff", .34, .008, 1.35))
    for i, (cl, a, w0, f) in enumerate(sheets):
        q = np.stack([al * .50, ac * 1.45, np.full_like(x, .5 + .21 * i)])
        q = warp(q, .30, 1.0, 60 + 10 * i, 4)
        s = fbm(q, f * 1.75, 2, 61 + 10 * i, .34)
        gy, gx = np.gradient(s); gm = np.hypot(gx, gy) * N * k / 2 + .22
        for j, lv in enumerate((-.55, -.30, -.10, .08, .28, .52)):                         # each level set is a folded sheet seen edge-on
            d = np.abs(s - lv) / gm
            amp = np.clip(.16 + 1.15 * fbm(q, 1.7 * f + .5, 5, 63 + 10 * i + j, .55), 0, 1.5) ** 1.2
            back = np.where(s > lv, np.exp(-d / (w0 * 6)) * .26, 0) * (1 + .8 * fbm(q, 6, 4, 90 + i, .6))   # soft glow behind the front
            line = np.exp(-(d / (w0 * .16)) ** 2) * .95 + np.exp(-d / (w0 * .5)) * .34
            c += col(cl) * (a * env * amp * (line + back))[None]
    c += col("#16315c") * (.16 * env * (1 + .5 * fbm(P(x, y), 2, 6, 99)))[None]
    c += stars(k, 71, 1900, None, .75, .5, 5)
    finish("bg_veil", c, k)


def dark():
    k = SS; x, y = grid(k); p = P(x, y, .9)
    n1 = fbm(warp(p, .3, 1, 81, 4), 1.1, 6, 82, .55)
    c = col("#0a0f1c") * (.42 + .22 * n1)[None] + col("#1a1430") * (.10 * smooth(-.2, 1, fbm(p, .9, 5, 83)))[None]
    c += stars(k, 84, 700, None, .62, .5, 3)
    g = np.random.default_rng(6)
    for _ in range(26):                                                        # remote galaxies
        px, py = g.uniform(-.97, .97, 2); a = g.uniform(0, math.pi); L = g.uniform(.004, .012) * (1.6 if g.random() < .15 else 1); q = g.uniform(.25, .9)
        u = (x - px) * math.cos(a) + (y - py) * math.sin(a); v = -(x - px) * math.sin(a) + (y - py) * math.cos(a)
        c += col(["#ffd9b0", "#cfdcff", "#ffe9d0"][int(g.integers(0, 3))]) * (g.uniform(.10, .30) * np.exp(-np.hypot(u, v / q) / L))[None]
    finish("bg_dark", c, k)


def core():
    k = SS; x, y = grid(k); a = math.radians(14)
    u = x * math.cos(a) + y * math.sin(a); v = -x * math.sin(a) + y * math.cos(a); p = P(u, v, .3)
    n1 = fbm(p, 1.5, 7, 91, .58); q = warp(np.stack([u * .8, v * 1.35, u * 0 + .6]), .28, 1.6, 92, 5); d = fbm(q, 1.9, 8, 93, .62)
    r = np.hypot(u * .72, v * 1.25)
    glow = .62 * np.exp(-r / .30) + .30 * np.exp(-r / .75)
    tau = 2.0 * smooth(.0, .85, d + .35 * np.exp(-((v - .06 - .1 * np.sin(2.2 * u)) / .16) ** 2)) * smooth(.02, .30, r) + .8 * smooth(.45, .9, ridged(q, 2.6, 6, 94))
    c = ramp(np.clip(glow, 0, 1), [(0, "#3a1d10"), (.25, "#a4632b"), (.55, "#eeb061"), (1, "#fff0cc")]) * (glow * (1 + .3 * n1))[None]
    c = c * np.exp(-tau[None] * np.array([.70, 1.0, 1.4], F)[:, None, None])
    dens = np.clip((.18 + 1.2 * np.exp(-r / .55)) * np.exp(-.8 * tau), .06, 1)
    c += stars(k, 95, 17000, dens, .50, .95) + stars(k, 96, 330, dens, 1.0, .8, 4)
    finish("bg_core", c, k)


TABLE = dict(bg_milkyway=milkyway, bg_orion=orion, bg_carina=carina, bg_veil=veil, bg_dark=dark, bg_core=core)
if __name__ == "__main__":
    run(TABLE)
