"""Real nebulae and clusters of the Milky Way as 1024 px backgrounds. Shapes follow the well-known photographs; colours too."""
from backgrounds import *
from backgrounds import _spot
from skylib import canvas, surface_rgba

K = 1
HA, O3, SY, HOT = "#ff4148", "#37c9c0", "#4f86ff", "#ffe9d8"


def base(seed, z=.3, amt=.3, f=1.4):
    x, y = grid(K); p = P(x, y, z); w = warp(p, amt, f, seed, 5)
    return x, y, p, w


def put(c, x, y, s, f, tint, halo=0.0):
    n = c.shape[1]; px, py = (x + 1) * n / 2, (y + 1) * n / 2
    _spot(c, px, py, s, f, hexc(tint), int(4 * s + 3))
    if halo:
        _spot(c, px, py, s * 6, halo, hexc(tint), int(s * 20))


def spikes(c, x, y, size, f, tint="#dfe9ff"):
    """Diffraction cross of a reflecting telescope."""
    X, Y = grid(K); dx, dy = X - x, Y - y; r = np.hypot(dx, dy)
    c += col(tint) * (f * (np.exp(-np.abs(dx) / .0022) + np.exp(-np.abs(dy) / .0022)) * np.exp(-r / size))[None]


def field(seed, count, tau=0, big=5, bright=1.0, warm=.45):
    return stars(K, seed, count * 3, np.clip(np.exp(-tau) if np.ndim(tau) else np.ones((N, N), F), .02, 1), bright, warm, big)


def dim(c, tau):
    return c * np.exp(-tau[None] * np.array([.78, 1.0, 1.2], F)[:, None, None])


def pillars():
    """Messier 16: three dusty columns in front of blue-green gas, lit from above."""
    x, y, p, w = base(301, .7, .26, 1.4)
    n1 = fbm(w, 1.5, 8, 302, .6); n2 = fbm(w, 4.6, 7, 303, .62); rd = ridged(w, 2.0, 7, 304, .56)
    lx, ly = .15, -1.25; dl = np.hypot(x - lx, y - ly)
    c = col("#4fb3ae") * (1.05 * np.exp(-(dl / 1.5) ** 1.6) * (.75 + .35 * rd + .30 * n1))[None] + col("#7fa6c9") * (.24 * np.exp(-((x + .5) ** 2 + (y + .3) ** 2) / .5) * (.8 + .4 * n1))[None] + col("#d0904c") * (.30 * smooth(-.2, .9, y + .25 * n1) * (.7 + .6 * rd))[None]
    low = fbm(p, 1.4, 3, 306, .5); mid = fbm(p, 4.2, 4, 307, .55); hi = fbm(warp(p, .05, 3, 308), 7.5, 6, 309, .58)
    D = (y - .74 + .14 * low + .10 * np.sin(2.7 * x + 2)) / .20
    for tx, ty, bx, wt, wb, hd in ((-.36, -.74, -.50, .118, .27, .34), (.10, -.36, -.02, .088, .20, .36), (.44, -.02, .30, .062, .15, .34)):
        t = np.clip((y - ty) / (.95 - ty), -.6, 1.2)
        cx = tx + (bx - tx) * t + (.09 * low + .045 * mid) * smooth(-.1, .5, t) + .03 * np.sin(5 * t + tx * 9)
        wd = wt * (hd * np.exp(-((t - .08) / .08) ** 2) + .85) * (1 + .36 * mid) + (wb - wt) * np.clip(t, 0, 1.2) ** 1.7
        head = np.where(y < ty + wt, np.hypot((x - cx) / wd, (y - ty - wt + .35 * wt * mid) / (wt * 1.35)), np.abs(x - cx) / wd)
        D = np.maximum(D, (1 - head) * 1.3)
    for g, (fx, fy, r) in enumerate(((-.22, -.80, .035), (-.50, -.50, .03), (.22, -.42, .028), (.52, -.12, .022), (-.18, -.30, .03))):    # small fingers and globules
        D = np.maximum(D, (1 - np.hypot((x - fx) / r, (y - fy) / (r * 1.7)) + .5 * mid) * .8)
    D = D + .18 * mid + .19 * hi
    body = smooth(-.02, .32, D); deep = smooth(.1, 1.3, D); soft = blur(body, 3)
    gy, gx = np.gradient(soft)
    rim = np.clip(-(gx * (lx - x) + gy * (ly - y)) / np.maximum(dl, .05) * 15, 0, 1.4) * smooth(.15, .6, body)
    dust = col("#a56c3c") * (.80 * (1 + .9 * n2 + .7 * hi) * (1 - .66 * deep))[None] + col("#ffd99a") * (1.5 * rim * (1 + .6 * hi))[None]
    evap = np.clip(blur(body, 11) - .08, 0, 1) * (1 - body)
    c = c * (1 - .97 * body)[None] + dust * body[None] + col("#bfe6d8") * (.36 * evap)[None]
    c += field(310, 900, 4 * body, 7)
    finish("bg_pillars", c, K, .135)


def crab():
    """Messier 1: a web of glowing filaments around a blue synchrotron cloud."""
    x, y, p, w = base(320, .1, .16, 2.4); a = math.radians(35)
    u = (x * math.cos(a) + y * math.sin(a)) / .74; v = (-x * math.sin(a) + y * math.cos(a)) / .50
    r = np.hypot(u, v) + .12 * fbm(w, 1.6, 6, 321, .6)
    inside = smooth(1.05, .82, r)
    web = ridged(warp(p, .10, 3, 322, 4), 3.4, 6, 323, .55, sharp=1.8); web2 = ridged(warp(p, .08, 4, 324, 4), 5.6, 5, 325, .55, sharp=2.0)
    syn = np.exp(-(r / .62) ** 2) * (.75 + .5 * ridged(w, 2.6, 6, 326)) * (1 + .2 * fbm(p, 6, 5, 327))
    n = fbm(p, 2, 4, 328)
    c = col("#7fa8ff") * (.50 * syn)[None] + col("#cfe0ff") * (.30 * np.exp(-(r / .20) ** 2))[None]
    fil = inside * smooth(.20, .66, web) * (.45 + .9 * smooth(.2, .95, r)); fil2 = inside * smooth(.26, .72, web2) * smooth(.15, .8, r)
    c += col("#ff6a35") * (1.05 * fil * smooth(-.6, .5, n))[None] + col("#ff3a3a") * (.65 * fil2)[None] + col("#7fe08a") * (.45 * fil * smooth(.4, -.5, n))[None] + col("#ffd08a") * (.5 * fil * fil2)[None]
    c += field(329, 1500, .8 * inside)
    put(c, .01, -.01, 1.5, 1.2, "#f2f6ff", .25); put(c, .035, -.045, 1.2, .7, "#ffe6c8")
    finish("bg_crab", c, K)


def planetary(name, seed, rx, ry, tilt, inner, shell, outer, halo, thick=.16, lobes=0.0, knots=0.0, petals=0.0, dot="#e4efff"):
    """Gas thrown off by a dying star of low mass."""
    x, y, p, w = base(seed, .2, .10, 2.2); a = math.radians(tilt)
    u = x * math.cos(a) + y * math.sin(a); v = -x * math.sin(a) + y * math.cos(a)
    th = np.arctan2(v / ry, u / rx); q = np.stack([np.cos(th) * 1.4, np.sin(th) * 1.4, np.hypot(u, v) * 2.5])
    n1 = fbm(w, 2.4, 7, seed + 1, .58); rad = fbm(np.stack([np.cos(th) * 7, np.sin(th) * 7, np.hypot(u, v) * 1.3]), 1.6, 5, seed + 2, .6)
    r = np.hypot(u / rx, v / ry) * (1 + lobes * np.cos(2 * th)) + .05 * n1
    ring = np.exp(-((r - 1) / thick) ** 2) * (1 + .35 * n1 + .28 * rad)
    core = np.exp(-(r / .80) ** 4) * (.75 + .25 * n1)
    skin = np.exp(-((r - 1 - thick * 1.1) / (thick * .85)) ** 2) * (1 + .5 * rad)
    far = np.exp(-((r - 1.75 - petals * np.abs(np.cos(4.5 * th)) * .35) / .38) ** 2) * (.6 + .7 * ridged(q, 1.8, 6, seed + 3)) + .5 * np.exp(-(r / 2.1) ** 2)
    c = col(inner) * (.34 * core)[None] + col(shell) * (.82 * ring)[None] + col(outer) * (.62 * skin)[None] + col(halo) * (.13 * far)[None]
    if knots:                                                                  # cometary knots point at the star
        t = noise(np.stack([np.cos(th) * 22, np.sin(th) * 22, np.hypot(u, v) * 2.2]), 1.0, seed + 5)
        band = np.exp(-((r - .82) / .15) ** 2)
        c += col("#ffb48a") * (knots * band * smooth(.45, .95, t))[None]; c *= (1 - .35 * band * smooth(.35, .8, -t))[None]
    c += field(seed + 6, 1500)
    put(c, 0, 0, 1.6, 1.3, dot, .22)
    return x, y, u, v, r, th, n1, c, name


def ring():
    x, y, u, v, r, th, n1, c, name = planetary("bg_ring", 340, .44, .335, -32, "#4fa8d8", "#ffd27a", "#ff4a34", "#b0344a", .17, petals=1.0)
    c += col("#58d4b4") * (.32 * np.exp(-((r - .74) / .13) ** 2))[None]
    finish(name, c, K)


def helix():
    x, y, u, v, r, th, n1, c, name = planetary("bg_helix", 350, .56, .50, 20, "#2f9fb8", "#ff9a5c", "#ff3f3a", "#a02c3c", .19, knots=.8)
    r2 = np.hypot((u + .10) / .80, (v - .04) / .60) + .05 * n1
    c += col("#ff5a40") * (.30 * np.exp(-((r2 - 1) / .11) ** 2) * (1 + .5 * n1))[None]
    finish(name, c, K)


def dumbbell():
    x, y, p, w = base(360, .4, .16, 2.0); a = math.radians(28)
    u = x * math.cos(a) + y * math.sin(a); v = -x * math.sin(a) + y * math.cos(a)
    n1 = fbm(w, 2.2, 7, 361, .6); rd = ridged(w, 2.6, 6, 362)
    r = np.hypot(u, v); waist = .20 + .62 * np.abs(u) ** .9
    body = smooth(1.14, .62, r / .62 + .16 * n1) * smooth(1.75, .25, np.abs(v) / waist + .30 * n1)
    ball = smooth(1.05, .75, np.hypot(u / .74, v / .62) + .06 * n1)
    edge = np.exp(-((r / .62 - .92) / .13) ** 2) * smooth(1.7, .5, np.abs(v) / waist + .2 * n1)
    c = col("#49cfa6") * (.52 * body * (.7 + .6 * rd))[None] + col("#5d9dff") * (.20 * ball * (.8 + .4 * n1))[None] + col("#ff5748") * (.62 * edge * (.7 + .8 * rd))[None] + col("#ffc9a0") * (.25 * body * smooth(.4, .9, rd))[None]
    c += field(363, 2600, .5 * body); put(c, 0, 0, 1.6, 1.3, "#e4efff", .22)
    finish("bg_dumbbell", c, K)


def catseye():
    x, y, p, w = base(370, .2, .06, 3.0); a = math.radians(-20)
    u = x * math.cos(a) + y * math.sin(a); v = -x * math.sin(a) + y * math.cos(a); r = np.hypot(x, y)
    n1 = fbm(w, 3, 7, 371, .58); th = np.arctan2(y, x)
    c = np.zeros((3, N, N), F)
    for i in range(11):                                                       # shells shed every 1500 years
        c += col("#4f7bd0") * (.085 * np.exp(-((r - .40 - .052 * i + .004 * n1) / .012) ** 2) * math.exp(-i * .16))[None]
    for rx, ry, off, tint, f in ((.17, .27, 0, "#59d6c4", .62), (.29, .16, 0, "#ff9f62", .48), (.13, .13, .15, "#ff5c50", .50), (.13, .13, -.15, "#ff5c50", .50)):
        q = np.hypot((u - off) / rx, v / ry) + .05 * n1
        c += col(tint) * (f * np.exp(-((q - 1) / .10) ** 2) * (1 + .5 * n1) + f * .28 * smooth(1, .6, q))[None]
    jet = np.exp(-(v / (.010 + .05 * np.abs(u))) ** 2) * np.exp(-((np.abs(u) - .36) / .10) ** 2)
    c += col("#ff6a55") * (.5 * jet)[None] + col("#7f5a9a") * (.10 * np.exp(-(r / .75) ** 2) * (.6 + .8 * ridged(np.stack([np.cos(th) * 2, np.sin(th) * 2, r * 5]), 1.6, 5, 372)))[None]
    c += field(373, 1300); put(c, 0, 0, 1.7, 1.4, "#e8f2ff", .3); spikes(c, 0, 0, .07, .35)
    finish("bg_catseye", c, K)


def butterfly():
    """NGC 6302: two torn wings from a star of a quarter million degrees."""
    x, y, p, w = base(380, .5, .20, 2.0); a = math.radians(-12)
    u = x * math.cos(a) + y * math.sin(a); v = -x * math.sin(a) + y * math.cos(a); s = np.abs(u)
    n1 = fbm(w, 2.0, 7, 381, .6); rd = ridged(np.stack([w[0] * .8, w[1] * 2.4, w[2]]), 2.4, 7, 382)
    wide = .04 + .60 * np.clip(s, 0, 1) ** .85
    wing = smooth(1.2, .55, np.abs(v) / wide + .22 * n1) * smooth(.98, .45, s + .12 * n1) * smooth(.0, .06, s)
    rim = np.exp(-((np.abs(v) / wide + .20 * n1 - .85) / .20) ** 2) * smooth(.95, .5, s) * smooth(.02, .1, s)
    c = col("#ff8a4a") * (.55 * wing * (.45 + 1.0 * rd))[None] + col("#ffe2c0") * (.45 * wing * np.exp(-s / .22))[None] + col("#ff3f46") * (.50 * rim * (.6 + .8 * rd))[None] + col("#6fb4c8") * (.22 * wing * np.exp(-(v / .10) ** 2))[None]
    c = dim(c, 2.6 * np.exp(-(u / .035) ** 2 - (v / .16) ** 2)); c += field(383, 1800, .5 * wing); finish("bg_butterfly", c, K)


def homunculus():
    """Eta Carinae: two lobes blown out in the 1840s, and red shrapnel."""
    x, y, p, w = base(390, .3, .07, 3.4); a = math.radians(-48)
    u = x * math.cos(a) + y * math.sin(a); v = -x * math.sin(a) + y * math.cos(a)
    th = np.arctan2(y, x); r = np.hypot(x, y)
    c = np.zeros((3, N, N), F); n1 = fbm(w, 3, 7, 391, .6); cell = worley(warp(p, .05, 5, 392), 11, 393); vein = smooth(.16, .0, cell[1] - cell[0])
    for sg in (-1, 1):
        q = np.hypot((u - sg * .20) / .205, v / .165) + .04 * n1
        lobe = smooth(1.03, .90, q); m = np.sqrt(np.maximum(0, 1 - np.minimum(q, 1) ** 2))
        c += (col("#f2d3b0") if sg > 0 else col("#c9b0b8")) * (lobe * (.26 + .42 * m) * (1 + .5 * n1) * (1 - .42 * vein))[None]
    rays_ = noise(np.stack([np.cos(th) * 9, np.sin(th) * 9, r * 1.1]), 1.2, 394)
    c += col("#d7dcff") * (.30 * np.exp(-(u / .045) ** 2) * np.exp(-(np.abs(v) / .28) ** 2) * (.5 + rays_))[None]
    sh = np.exp(-((np.hypot(u / .62, v / .50) + .16 * n1 - 1) / .20) ** 2) * smooth(.30, .85, ridged(warp(p, .1, 3, 395), 3.4, 6, 396, sharp=1.4))
    c += col("#ff4a3c") * (.75 * sh)[None] + col("#7a4f9a") * (.08 * np.exp(-(r / .8) ** 2))[None]
    c += field(397, 1500); put(c, 0, 0, 3.2, 1.8, "#fff2dc", .5); spikes(c, 0, 0, .12, .5, "#ffe9c8")
    finish("bg_homunculus", c, K)


def rosette():
    x, y, p, w = base(400, .4, .32, 1.3); th = np.arctan2(y, x)
    n1 = fbm(w, 1.5, 8, 401, .6); n2 = fbm(w, 4.2, 7, 402, .62); rd = ridged(w, 2.4, 7, 403)
    r = np.hypot(x, y) + .13 * n1 + .05 * np.cos(5 * th + 1)
    ringy = np.exp(-((r - .50) / .20) ** 2)
    c = col("#ff3b46") * (.72 * ringy * (.45 + .85 * rd))[None] + col("#ff9a78") * (.26 * np.exp(-((r - .36) / .08) ** 2) * (.6 + .7 * rd))[None] + col("#3d8fb0") * (.17 * np.exp(-(r / .33) ** 2))[None] + col("#5a1726") * (.22 * np.exp(-(r / .95) ** 2))[None]
    glob = smooth(.55, .9, ridged(warp(p, .18, 2.4, 404, 4), 3.0, 6, 405, sharp=1.3)) * np.exp(-((r - .42) / .20) ** 2)
    c = dim(c, 2.0 * glob + .9 * smooth(.2, .9, n2)); c += field(406, 1800)
    for i, (a, b) in enumerate(((-.03, .02), (.05, -.04), (.02, .08), (-.08, -.05), (.09, .05), (-.01, -.10))):
        put(c, a, b, 1.7, 1.2, "#dbe7ff", .16)
    finish("bg_rosette", c, K)


def trifid():
    x, y, p, w = base(410, .6, .26, 1.6); cx, cy = x + .06, y - .16; th = np.arctan2(cy, cx)
    n1 = fbm(w, 1.7, 8, 411, .6); rd = ridged(w, 2.6, 7, 412)
    r = np.hypot(cx, cy) + .12 * n1
    red = smooth(.62, .15, r) * (.55 + .7 * rd)
    c = col("#ff4a5c") * (.80 * red)[None] + col("#ffd0c8") * (.42 * np.exp(-(r / .13) ** 2))[None]
    bx, by = x + .02, y + .52; rb = np.hypot(bx, by) + .12 * n1
    c += col("#4d86ff") * (.48 * smooth(.48, .05, rb) * (.6 + .6 * rd))[None] + col("#4a78e0") * (.16 * np.exp(-((r - .66) / .16) ** 2) * (.7 + .6 * n1))[None]
    tau = np.zeros_like(x)
    for a in (-2.5, -.35, 1.75):                                              # the three dark lanes
        d = np.abs(np.angle(np.exp(1j * (th - a - .5 * n1 * r - .18 * np.sin(9 * r))))) * r
        tau = np.maximum(tau, 3.0 * smooth(.055, .012, d - .03 * r + .02 * fbm(w, 5, 5, 413)) * smooth(.02, .10, r) * smooth(.72, .45, r))
    c = dim(c, tau + .7 * smooth(.35, .95, fbm(w, 2.6, 7, 414))); c += field(415, 2400, tau); put(c, -.055, .165, 2, 1.4, "#eaf1ff", .3); put(c, -.02, -.52, 2, 1.3, "#dbe8ff", .3)
    finish("bg_trifid", c, K)


def lagoon():
    x, y, p, w = base(420, .8, .34, 1.2); n1 = fbm(w, 1.4, 8, 421, .6); n2 = fbm(w, 4, 7, 422, .62); rd = ridged(w, 2.1, 7, 423)
    r = np.hypot(x * .72, y * 1.15) + .20 * n1
    c = col("#ff4f66") * (.62 * np.exp(-(r / .55) ** 2) * (.5 + .8 * rd))[None] + col("#a63a55") * (.24 * np.exp(-(r / .95) ** 2) * (.7 + .6 * n1))[None] + col("#6fb7d8") * (.30 * np.exp(-(np.hypot(x - .06, y + .02) / .24) ** 2) * (.6 + .7 * rd))[None]
    hg = np.exp(-(np.hypot(x + .20, (y - .02) * 1.2) / .085) ** 1.6)          # the Hourglass
    c += col("#ffe6d6") * (.95 * hg * (.8 + .5 * n2))[None]
    lane = np.exp(-((x * .88 + y * .45 + .10 + .14 * n1) / .055) ** 2) * smooth(.62, .2, np.abs(y))
    glob = smooth(.60, .92, ridged(warp(p, .2, 2.2, 424, 4), 2.8, 6, 425, sharp=1.2))
    c = dim(c, 2.6 * lane + 1.5 * glob * np.exp(-(r / .8) ** 2) + .8 * smooth(.25, .9, fbm(w, 2.4, 7, 426)))
    c += field(427, 2600, 2 * lane)
    g = np.random.default_rng(428)
    for _ in range(26):
        put(c, .22 + g.normal(0, .07), .02 + g.normal(0, .06), g.uniform(.8, 1.4), g.uniform(.5, 1.1), "#dfe9ff", .05)
    finish("bg_lagoon", c, K)


def omega():
    x, y, p, w = base(430, .5, .26, 1.5); n1 = fbm(w, 1.6, 8, 431, .6); n2 = fbm(w, 4.4, 7, 432, .62); rd = ridged(w, 2.4, 7, 433)
    bar = np.exp(-((y - .10 - .22 * x + .10 * n1) / .15) ** 2) * smooth(.80, .30, np.abs(x + .05))
    neck = np.exp(-((np.hypot(x - .36, y + .18) - .24 + .06 * n1) / .075) ** 2) * smooth(-.25, .1, x - .22 + .5 * (y + .2))   # the swan's neck
    c = col("#ff6a5a") * (.78 * bar * (.5 + .8 * rd))[None] + col("#ffd9b0") * (.65 * bar ** 2 * smooth(.35, .85, rd))[None] + col("#ff7a66") * (.55 * neck * (.6 + .7 * rd))[None] + col("#b7402f") * (.26 * np.exp(-(np.hypot(x, y) / .8) ** 2) * (.6 + .7 * n1 + .3 * n2))[None] + col("#4f9fae") * (.14 * np.exp(-(np.hypot(x + .1, y + .3) / .4) ** 2))[None]
    tau = 2.4 * smooth(.05, .7, fbm(warp(p, .3, 1.6, 434, 5), 1.9, 8, 435, .6) + .7 * np.exp(-(np.hypot(x - .05, y + .13) / .17) ** 2) - .8 * bar)
    c = dim(c, tau); c += field(436, 2000, .7 * tau); finish("bg_omega", c, K)


def horsehead():
    """Barnard 33: a dark cloud in front of the red curtain of IC 434."""
    x, y, p, w = base(440, .3, .16, 2.0); n1 = fbm(w, 1.8, 7, 441, .58); hi = fbm(warp(p, .05, 3, 442), 6.5, 6, 443, .58)
    stri = fbm(np.stack([x * 5.5 + .5 * n1, y * .45, x * 0]), 1.5, 5, 444, .55)
    edge = .28 + .05 * np.sin(4 * x) + .06 * n1
    c = col("#ff3f4c") * (.66 * np.exp(-np.maximum(edge - y, 0) / .75) * (.75 + .32 * stri + .18 * n1))[None] + col("#ffb090") * (.42 * np.exp(-np.abs(edge - y) / .06))[None]
    s, k = canvas(N); k.translate(N / 2, N / 2); k.scale(N / 2, N / 2); k.set_source_rgba(1, 1, 1, 1)
    k.move_to(-1.1, 1.1); k.line_to(-1.1, .36); k.curve_to(-.6, .28, -.45, .34, -.20, .30)
    k.curve_to(-.13, .20, -.14, .02, -.12, -.10); k.curve_to(-.12, -.24, -.06, -.37, .03, -.42)       # neck and mane
    k.curve_to(.05, -.49, .08, -.50, .095, -.43); k.curve_to(.17, -.41, .23, -.34, .28, -.25)        # ears and brow
    k.curve_to(.33, -.19, .39, -.12, .385, -.06); k.curve_to(.375, .00, .31, .00, .27, -.03)         # muzzle
    k.curve_to(.22, -.05, .17, -.04, .155, .02); k.curve_to(.15, .12, .20, .20, .26, .29)            # throat and chest
    k.curve_to(.55, .36, .8, .26, 1.1, .33); k.line_to(1.1, 1.1); k.close_path(); k.fill()
    m = np.where(y > .85, 1, np.where(y < -.85, 0, blur(surface_rgba(s)[1], 7)))
    dark = smooth(.30, .72, m + .16 * hi + .08 * n1)
    gy, gx = np.gradient(blur(dark, 2)); rim = np.clip(-gy * 14, 0, 1) * (np.abs(y) < .95)
    c = c * (1 - .965 * dark)[None] + col("#5a2620") * (.20 * dark * (1 + .8 * hi) * np.exp(-np.maximum(y, 0) / .8))[None] + col("#ff9c80") * (.5 * rim)[None]
    rb = np.hypot(x + .52, y - .52) + .06 * n1; c += col("#6fa0ff") * (.45 * np.exp(-(rb / .13) ** 2))[None]    # NGC 2023
    c += field(445, 700, 5 * dark); put(c, -.52, .52, 1.8, 1.0, "#dfe9ff", .3); put(c, -.70, -.62, 3.4, 1.8, "#cfe0ff", .45); spikes(c, -.70, -.62, .16, .55)
    finish("bg_horsehead", c, K)


def remnant():
    """Cassiopeia A: expanding knots of a star that exploded about 350 years ago."""
    x, y, p, w = base(450, .2, .10, 3.0); th = np.arctan2(y, x); n1 = fbm(w, 1.8, 6, 451, .58)
    r = np.hypot(x, y * 1.04) + .05 * n1
    web = ridged(warp(p, .06, 4, 452, 4), 6.0, 6, 453, .58, sharp=1.7); web2 = ridged(warp(p, .08, 3, 454, 4), 3.4, 6, 455, .55, sharp=1.3); hue = fbm(p, 1.6, 4, 456)
    ringy = np.exp(-((r - .50) / .085) ** 2); knots = np.exp(-((r - .48) / .14) ** 2) * smooth(.22, .66, web)
    fw = np.exp(-((r - .72) / .018) ** 2) * (.6 + .6 * noise(np.stack([np.cos(th) * 3, np.sin(th) * 3, r]), 1.2, 457))
    c = col("#ff9a4a") * (1.0 * knots * smooth(-.3, .5, hue))[None] + col("#6fd6a8") * (.75 * knots * smooth(.3, -.5, hue))[None] + col("#ff4a5a") * (.95 * ringy * web2)[None] + col("#5a7dff") * (.20 * np.clip(blur(fw, 5), 0, 1))[None] + col("#6a5ac0") * (.42 * smooth(.75, .2, r) * (.3 + 1.0 * web2))[None]
    jet = np.exp(-(np.angle(np.exp(1j * (th + .45))) / .16) ** 2) * smooth(.45, .6, r) * smooth(.95, .7, r)
    c += col("#ffc06a") * (.6 * jet * smooth(.4, .9, web))[None]
    c += field(458, 1700); put(c, 0, 0, 1.3, .9, "#cfe0ff", .1); finish("bg_remnant", c, K)


def wolf():
    """Messier 1-67 around WR 124: a hot star tearing itself apart in clumps."""
    x, y, p, w = base(460, .4, .10, 2.8); th = np.arctan2(y, x); r0 = np.hypot(x, y); n1 = fbm(w, 1.7, 7, 461, .6); r = r0 + .10 * n1
    rays_ = fbm(np.stack([np.cos(th) * 5, np.sin(th) * 5, r0 * .9]), 1.5, 6, 462, .6)
    clump = ridged(warp(p, .09, 3, 463, 4), 4.4, 6, 464, .58, sharp=1.5)
    shell = smooth(.80, .25, r) * smooth(.05, .22, r)
    c = col("#ff8a3a") * (.80 * shell * smooth(.25, .85, clump) * (.7 + .6 * rays_))[None] + col("#ff4a3a") * (.36 * smooth(.95, .3, r) * (.5 + .6 * clump) * (1 + .5 * rays_))[None] + col("#ffe0b0") * (.55 * shell * clump ** 3)[None] + col("#7f9fff") * (.30 * np.exp(-(r0 / .15) ** 2))[None]
    c += field(465, 2200); finish("bg_wolf", c, K)


def pleiades():
    x, y, p, w = base(470, .2, .22, 1.8); n1 = fbm(w, 1.8, 7, 471, .6)
    a = math.radians(-25); u = x * math.cos(a) + y * math.sin(a); v = -x * math.sin(a) + y * math.cos(a)
    wisp = ridged(np.stack([u * .55, v * 2.8 + .5 * n1, u * 0]), 2.2, 7, 472, .6)
    # Alcyone, Atlas, Electra, Maia, Merope, Taygeta, Pleione, Celaeno, Asterope: true offsets, north up, east left
    at = [(.0, .0, 1.5), (-.52, .02, 1.2), (.62, -.02, 1.2), (.42, -.36, 1.15), (.32, .20, 1.1), (.60, -.50, .95), (-.53, -.05, .8), (.66, -.26, .65), (.40, -.62, .6)]
    c = np.zeros((3, N, N), F)
    for sx, sy, f in at:
        d = np.hypot(x - sx, y - sy)
        c += col("#5c93ff") * (.30 * f * np.exp(-(d / .20) ** 1.2) * (.35 + .95 * wisp))[None]
    c += col("#3d62b8") * (.13 * np.exp(-(np.hypot(x - .1, y) / .8) ** 2) * (.4 + .9 * wisp))[None] + field(473, 1000)
    for sx, sy, f in at:
        put(c, sx, sy, 3.0 * f, 1.6, "#cfe0ff", .42); spikes(c, sx, sy, .10 * f, .6 * f, "#bcd2ff")
    finish("bg_pleiades", c, K)


def globular():
    """Hundreds of thousands of old stars."""
    x, y = grid(K); r = np.hypot(x, y); g = np.random.default_rng(480); c = np.zeros((3, N, N), F)
    c += col("#ffdcae") * (.62 * (1 + (r / .10) ** 2) ** -1.35)[None]
    tints = ["#ffd9a8", "#ffe8cc", "#fff6ea", "#ffbf86", "#cfdcff"]
    for i in range(24000):
        q = .13 * math.sqrt(1 / (1 - g.random() * .984) - 1); a = g.uniform(0, math.tau); px, py = q * math.cos(a), q * math.sin(a)
        if max(abs(px), abs(py)) < .99:
            put(c, px, py, g.uniform(.55, 1.0), min(1.3, .16 + .09 * g.pareto(1.3)), tints[int(g.integers(0, 5))])
    c += field(481, 500); finish("bg_globular", c, K, .135)


def cluster():
    """A young open cluster in its last wisps of gas."""
    x, y, p, w = base(490, .4, .3, 1.4); n1 = fbm(w, 1.6, 7, 491, .6); rd = ridged(w, 2.2, 7, 492); r = np.hypot(x, y); g = np.random.default_rng(493)
    c = col("#4968b8") * (.17 * np.exp(-(r / .65) ** 2) * (.4 + .9 * rd))[None] + col("#7a3450") * (.10 * np.exp(-((r - .7) / .3) ** 2) * (.6 + .7 * n1))[None]
    for i in range(230):
        q = abs(g.normal(0, .30)); a = g.uniform(0, math.tau); f = min(1.7, .25 + .22 * g.pareto(1.5))
        put(c, q * math.cos(a), q * math.sin(a), .8 + .9 * f, f, "#ffb980" if g.random() < .07 else ["#bcd0ff", "#d8e4ff", "#ffffff"][int(g.integers(0, 3))], .16 * f if f > .8 else 0)
    c += field(494, 2200); finish("bg_cluster", c, K)


TABLE = {f"bg_{f.__name__}": f for f in (pillars, crab, ring, helix, dumbbell, catseye, butterfly, homunculus, rosette, trifid, lagoon, omega, horsehead, remnant, wolf, pleiades, globular, cluster)}
if __name__ == "__main__":
    run(TABLE)
