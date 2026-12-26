"""Hair, beards and brows: strands grown on the sculpted head, lit as fibres and splatted with depth.

Every result is a picture of light, not of colour: red = key light, green = sky light, blue = rim light, alpha = cover.
"""
import numpy as np

import head as H
from sdf import F, KEY, RIM, View, bump, chain, cone, ell, fbm, half, noise, run, smin, step, to_head, to_world

DOWN = np.array([0, -1, 0], F)


def norm(v):
    return v / (np.linalg.norm(v, axis=-1, keepdims=True) + 1e-9)


class Scalp:
    """What strands lie on: head, neck and shoulders."""

    def __init__(self, P=None):
        self.P = P or H.params()
        self.bald = dict(self.P, ear=0.0)

    def f(self, x, y, z):
        d = H.head(x, y, z, self.P, False)
        body = chain(np.abs(x), y, z, [(0, -1.75, -0.35), (0.8, -1.95, -0.35), (1.6, -2.4, -0.35)], [0.42, 0.36, 0.40], 0.1)
        return smin(d, body, 0.2)

    def dist(self, p):
        return run(self.f, p[:, 0], p[:, 1], p[:, 2])

    def grad(self, p, e=0.012):
        x, y, z = p[:, 0], p[:, 1], p[:, 2]
        e = F(e)
        g = np.stack([run(self.f, x + e, y, z) - run(self.f, x - e, y, z),
                      run(self.f, x, y + e, z) - run(self.f, x, y - e, z),
                      run(self.f, x, y, z + e) - run(self.f, x, y, z - e)], -1)
        return norm(g)

    def cast(self, d, o=(0, 0.25, -0.12)):
        """Points on the skin in the directions d from the middle of the skull (ears left out)."""
        f = lambda x, y, z: H.head(x, y, z, self.bald, False)
        p = np.tile(np.array(o, F), (len(d), 1)) + d * F(1.9)
        for _ in range(26):
            v = run(f, p[:, 0], p[:, 1], p[:, 2])
            p = p - d * (v * F(0.8))[:, None]
        return p.astype(F)


SCALP = Scalp()


def sphere(n, rng):
    """Even random directions."""
    v = rng.normal(size=(n, 3)).astype(F)
    return norm(v)


def hairline(p, back=0.0, recede=0.0, low=0.0):
    """Positive inside the hair of the head, in units of 10 cm."""
    x, y, z = np.abs(p[:, 0]), p[:, 1], p[:, 2]
    # forehead, with corners at the temples
    front = y - (0.73 + back * 0.35 - 0.10 * low + (0.10 + 0.35 * recede) * bump((x - 0.36) ** 2, 0.13) - 0.75 * np.clip(x - 0.45, 0, 1))
    # side: a line that runs down in front of the ear, over it, and to the nape
    side = np.where(z > -0.02, np.minimum(y + 0.12, (0.30 - z) + np.clip(y - 0.35, 0, 1) * 1.2), np.where(z > -0.32, y - 0.10 + np.clip(-0.12 - z, 0, 1) * 1.0, y + 0.55))
    a = np.minimum(np.where(z > 0.10, front, 9), side)
    return a + 0.03 * noise(p[:, 0], p[:, 1], p[:, 2], 7.0, 40)


def grow(roots, st, rng, steps=34):
    """Guide strands, (N, steps, 3)."""
    n = len(roots)
    nrm = SCALP.grad(roots)
    L = st["length"](roots) * rng.uniform(0.82, 1.08, n)
    vol = st["volume"](roots) * (0.25 + 0.75 * rng.random(n) ** 0.7)
    lift = st.get("lift", 0.6)
    p = roots.copy()
    c0 = norm(st["comb"](p, roots))
    v = norm(nrm * lift + c0)
    out = [p.copy()]
    ds = (L / (steps - 1)).astype(F)[:, None]
    grav, stiff = st.get("gravity", 0.5), st.get("stiff", 0.25)
    ph = rng.uniform(0, 6.283, (n, 2))
    wa, wf = st.get("wave", (0.0, 1.0))
    for i in range(1, steps):
        t = i / (steps - 1)
        g = grav * np.clip(t * st.get("fall", 1.6), 0, 1)
        want = norm(st["comb"](p, roots)) * (1 - g) + DOWN * g
        if "rise" in st:
            want = want + nrm * st["rise"] * (1 - t)
        v = norm(v * (1 - stiff) + want * stiff)
        s = (i * ds[:, 0] * wf * 6.283)
        side = norm(np.cross(v, nrm) + 1e-4)
        w = side * (np.cos(s + ph[:, 0]) * wa)[:, None] + nrm * (np.sin(s + ph[:, 0]) * wa * 0.6)[:, None]
        p = p + (norm(v + w) * ds).astype(F)
        need = vol * min(1.0, t * 4.0) + 0.008
        d = SCALP.dist(p)
        low = d < need
        if low.any():
            q = p[low]
            p[low] = q + SCALP.grad(q) * (need[low] - d[low])[:, None].astype(F)
        # hair keeps near its volume when the style is held
        hold = st.get("hold", 0.0)
        if hold:
            far = d > need * 1.15 + 0.01
            if far.any():
                q = p[far]
                p[far] = q - SCALP.grad(q) * ((d[far] - need[far]) * hold)[:, None].astype(F)
        out.append(p.copy())
    return np.stack(out, 1)


def children(guides, per, spread, pinch, frizz, rng, sub=5):
    """Many strands around each guide, resampled finely. Returns points (M, 3), tangents, strand value, place along the strand."""
    n, s, _ = guides.shape
    t = np.linspace(0, s - 1, s * sub)
    i = np.minimum(t.astype(int), s - 2)
    f = (t - i)[None, :, None]
    P0, P1, P2, P3 = guides[:, np.maximum(i - 1, 0)], guides[:, i], guides[:, i + 1], guides[:, np.minimum(i + 2, s - 1)]
    g = 0.5 * (2 * P1 + (P2 - P0) * f + (2 * P0 - 5 * P1 + 4 * P2 - P3) * f * f + (3 * P1 - P0 - 3 * P2 + P3) * f ** 3)
    T = norm(np.gradient(g, axis=1))
    u = t / (s - 1)
    ref = np.array([0.31, 0.2, 0.93], F)
    A = norm(np.cross(T, ref))
    B = np.cross(T, A)
    pts, tan, val, along = [], [], [], []
    m = g.shape[1]
    for k in range(per):
        r = np.sqrt(rng.random(n)) * spread
        a = rng.uniform(0, 6.283, n)
        w = (1 - pinch * u ** 0.8)[None, :] * r[:, None]
        twist = a[:, None] + rng.uniform(-1.5, 1.5, n)[:, None] * u[None]
        wob = frizz * np.cumsum(rng.normal(size=(n, m, 2)), 1) / np.sqrt(m)
        q = g + A * (np.cos(twist) * w + wob[..., 0])[..., None] + B * (np.sin(twist) * w + wob[..., 1])[..., None]
        cut = rng.uniform(0.80, 1.0, n)[:, None]  # uneven ends
        keep = (u[None] <= cut).ravel()
        pts.append(q.reshape(-1, 3)[keep])
        tan.append(T.reshape(-1, 3)[keep])
        val.append(np.repeat(rng.random(n), m)[keep])
        along.append(np.tile(u, n)[keep])
    return np.concatenate(pts).astype(F), np.concatenate(tan).astype(F), np.concatenate(val).astype(F), np.concatenate(along).astype(F)


def depth_from(p, l, cell=0.022, reach=2.6):
    """How much hair lies between each point and the light l: a coarse deep shadow map."""
    l = norm(np.asarray(l, float))
    a = norm(np.cross(l, [0.1, 1, 0.05]))
    b = np.cross(l, a)
    n = int(2 * reach / cell)
    i = np.clip(((p @ a) + reach) / cell, 0, n - 1).astype(np.int32)
    j = np.clip(((p @ b) + reach) / cell, 0, n - 1).astype(np.int32)
    z = p @ l
    layers = np.full((n, n), -9.0, F)
    np.maximum.at(layers, (j, i), z.astype(F))
    # soften the nearest surface a little
    lay = layers.copy()
    for dy, dx in ((0, 1), (1, 0), (0, -1), (-1, 0)):
        lay = np.maximum(lay, np.roll(layers, (dy, dx), (0, 1)) - 0.02)
    lay = (lay + sum(np.maximum(np.roll(lay, s, a_), lay - 0.1) for s in (1, -1) for a_ in (0, 1))) / 5
    return np.clip(lay[j, i] - z, 0, 9)


def shade(world, tan, val, along, ground=0.0):
    """Fibre lighting: key, sky, rim."""
    eye = norm(np.array([0, -0.13, View.DIST], F) - world)
    centre = norm(world - np.array([0, 0.15, -0.2], F))

    def lobe(l, p, shift):
        h = norm(l + eye)
        t = tan + centre * np.broadcast_to(np.asarray(shift, F), len(tan))[:, None]
        t = norm(t)
        th = (t * h).sum(1)
        return np.sqrt(np.clip(1 - th * th, 0, 1)) ** p

    out = []
    for l, k in ((KEY, 9.0), (RIM, 7.0)):
        tl = tan @ l
        dif = np.sqrt(np.clip(1 - tl * tl, 0, 1))
        face = np.clip(centre @ l * 0.75 + 0.42, 0, 1)
        tr = np.exp(-depth_from(world, l) * k)
        out.append((dif, face, tr, lobe(l, 60, 0.10 + 0.10 * (val - 0.5)), lobe(l, 14, -0.14)))
    dif, face, tr, s1, s2 = out[0]
    body = 0.62 + 0.62 * val
    key = face * (0.10 + 0.90 * tr) * (dif * 0.42 * body + s1 * 0.62 * (0.4 + 0.9 * val) + s2 * 0.24)
    dif, face, tr, s1, s2 = out[1]
    rim = face * (0.05 + 0.95 * tr) * (dif * 0.22 + s1 * 0.55 + s2 * 0.35) * body
    up = np.exp(-depth_from(world, (0.0, 0.9, 0.5)) * 6.0)
    sky = (0.16 + 0.84 * up) * (0.50 + 0.30 * centre[:, 1] + 0.25 * centre[:, 2]) * body
    root = 0.45 + 0.55 * np.clip(along * 5, 0, 1)
    return np.stack([key * root, np.clip(sky, 0, 1) * root, rim * root], -1)


class Canvas:
    """Splats points with depth at four times the final size."""

    def __init__(self, n, window, ss=4, depth=None):
        self.v = View(n * ss, window)
        self.ss = ss
        self.rgb = np.zeros((self.v.h, self.v.w, 3), F)
        self.a = np.zeros((self.v.h, self.v.w), F)
        self.z = np.full((self.v.h, self.v.w), -99.0, F) if depth is None else depth.copy()

    def splat(self, world, rgb, size=2):
        x, y = self.v.project(world)
        z = world[:, 2]
        size = np.broadcast_to(size, z.shape)
        for dy in range(int(size.max())):
            for dx in range(int(size.max())):
                k = (size > dx) & (size > dy)
                xi, yi = np.floor(x[k] + dx).astype(np.int32), np.floor(y[k] + dy).astype(np.int32)
                zz, cc = z[k], rgb[k]
                ok = (xi >= 0) & (yi >= 0) & (xi < self.v.w) & (yi < self.v.h)
                xi, yi, zz, cc = xi[ok], yi[ok], zz[ok], cc[ok]
                front = zz > self.z[yi, xi]
                xi, yi, zz, cc = xi[front], yi[front], zz[front], cc[front]
                o = np.argsort(zz, kind="stable")
                xi, yi, zz, cc = xi[o], yi[o], zz[o], cc[o]
                self.rgb[yi, xi] = cc
                self.a[yi, xi] = 1
                self.z[yi, xi] = zz

    def image(self):
        """Premultiplied, final size."""
        im = np.concatenate([self.rgb * self.a[..., None], self.a[..., None]], -1)
        return half(im, self.ss)


def cap(st, rng, n=110000):
    """Dark roots, so that no skin shines through."""
    d = sphere(n, rng)
    p = SCALP.cast(d)
    m = st["mask"](p)
    keep = m > rng.uniform(-0.02, 0.05, n)
    p = p[keep]
    return p + SCALP.grad(p) * F(0.006)


def style(name, n=320, window=(0, 0, 1, 1), depth=None, seed=7, ss=4):
    st = STYLES[name]
    rng = np.random.default_rng(seed)
    c = Canvas(n, window, ss, depth)
    roots = SCALP.cast(sphere(st.get("guides", 1500) * st.get("tries", 3), rng), st.get("middle", (0, 0.25, -0.12)))
    m = st["mask"](roots)
    roots = roots[m > rng.uniform(-0.02, 0.035, len(roots))][:st.get("guides", 1500)]
    g = grow(roots, st, rng, st.get("steps", 34))
    if st.get("after"):
        g = st["after"](g, roots, rng)
    p, t, val, along = children(g, st.get("per", 16), st.get("spread", 0.045), st.get("pinch", 0.6), st.get("frizz", 0.02), rng, st.get("sub", 5))
    if st.get("cap", True):
        q = cap(st, rng)
        w = to_world(q)
        k = np.clip(norm(q) @ np.array([0, 0.6, 0.6], F), 0, 1)
        dark = np.stack([0.05 + 0.03 * k, 0.10 + 0.08 * k, 0.03 + 0 * k], -1)
        c.splat(w, dark, 4)
    w = to_world(p)
    tw = to_world(t, pivot=(0, 0, 0))
    c.splat(w, shade(w, tw, val, along), st.get("size", 2))
    return c.image()


# ---- directions ------------------------------------------------------------

def vec(x, y, z):
    x, y, z = np.broadcast_arrays(x, y, z)
    return np.stack([x, y, z], -1).astype(F)


def const(v):
    return lambda p: np.full(len(p), v, F)


def back(p, r):
    """Combed back over the head."""
    return vec(p[:, 0] * 0.25, np.where(p[:, 2] > 0.1, 0.25, -0.55 - 0.3 * np.clip(-p[:, 2], 0, 1)), -1.0)


def part(px, fwd=0.15, out=1.0):
    """Away from a parting at x = px, then down."""
    def f(p, r):
        s = np.where(r[:, 0] > px, 1.0, -1.0)
        top = np.clip((p[:, 1] - 0.2) / 0.8, 0, 1)
        return vec(s * out * (0.25 + top), -0.9 + 0.6 * top, fwd - 0.35 * (p[:, 2] < 0) * (1 - top))
    return f


def crown(p, r):
    """From the crown outward: short natural hair."""
    d = p - np.array([0.05, 1.1, -0.45], F)
    return vec(d[:, 0], d[:, 1] * 0.8, d[:, 2])


def swept(side=1.0, up=0.0):
    def f(p, r):
        top = np.clip((r[:, 1] - 0.45) / 0.45, 0, 1)
        a = crown(p, r)
        b = vec(side * 1.0, up + 0.05, 0.10 + 0 * top)
        return norm(a) * (1 - top)[:, None] + b * top[:, None]
    return f


def tied(q, tight=1.0):
    """Pulled toward one point behind the head."""
    q = np.array(q, F)
    return lambda p, r: norm(q - p) * tight + 0


def topside(top, side, lo=0.35, hi=0.75):
    """Length or volume that differs between the top and the sides."""
    return lambda p: side + (top - side) * step(lo, hi, p[:, 1] + 0.15 * p[:, 2] * 0).astype(F)


def bob(level):
    def cut(g, r, rng):
        # nothing hangs below the cut
        y = level + rng.uniform(-0.03, 0.03, len(g))[:, None]
        yy = np.minimum(g[..., 1], 99)
        low = yy < y
        first = np.argmax(low, 1)
        for i in np.nonzero(low.any(1))[0]:
            g[i, first[i]:] = g[i, max(first[i] - 1, 0)]
        return g
    return cut


STYLES = {}


def add(name, **k):
    k.setdefault("mask", hairline)
    STYLES[name] = k


add("buzz", length=const(0.075), volume=const(0.05), comb=crown, lift=1.2, gravity=0.0, guides=7000, per=5, spread=0.03, pinch=0.0, frizz=0.004, steps=5, size=2)
add("crop", length=topside(0.30, 0.11), volume=topside(0.12, 0.035), comb=swept(-0.45, 0.0), lift=0.9, gravity=0.05, stiff=0.35, guides=2600, per=14, spread=0.040, pinch=0.7, frizz=0.012, steps=14)
add("sidepart", length=topside(0.80, 0.13, 0.45, 0.62), volume=topside(0.16, 0.04), comb=lambda p, r: np.where((r[:, :1] > 0.30) & (r[:, 1:2] > 0.45), vec(1.0, -0.5 + 0 * p[:, 0], -0.3), norm(swept(-0.9, 0.05)(p, r)) + np.array([0, 0, -0.45], F)),
    lift=0.8, gravity=0.30, stiff=0.32, guides=2400, per=16, spread=0.04, pinch=0.45, frizz=0.010, steps=22, hold=0.55)
add("slick", length=topside(1.25, 0.28), volume=topside(0.11, 0.05), comb=back, lift=0.45, gravity=0.10, stiff=0.4, guides=2200, per=16, spread=0.036, pinch=0.55, frizz=0.008, steps=26, hold=0.6)
add("quiff", length=topside(0.62, 0.10, 0.5, 0.75), volume=topside(0.21, 0.03), comb=lambda p, r: norm(swept(-0.30, 0.45)(p, r)) + np.array([0, 0, -0.75], F), hold=0.35, lift=1.4, rise=0.25, gravity=0.0, stiff=0.22, wave=(0.25, 1.6), guides=2200, per=18, spread=0.045, pinch=0.75, frizz=0.014, steps=20)
add("receding", mask=lambda p: hairline(p, back=0.9, recede=1.0) - 0.0, length=topside(0.16, 0.12), volume=topside(0.05, 0.05), comb=crown, lift=0.8, gravity=0.0, guides=5000, per=6, spread=0.035, pinch=0.3, frizz=0.006, steps=6, cap=True)
add("coils", length=const(0.20), volume=const(0.13), comb=lambda p, r: crown(p, r) * 0.2 + norm(r - np.array([0, 0.2, -0.2], F)), lift=2.5, gravity=0.0, stiff=0.5, wave=(1.5, 7.0), guides=5200, per=7, spread=0.030, pinch=0.2, frizz=0.03, steps=22)
add("afro", length=const(0.50), volume=const(0.36), comb=lambda p, r: norm(r - np.array([0, 0.2, -0.2], F)), lift=3.0, gravity=0.0, stiff=0.5, wave=(1.6, 5.5), guides=7000, per=8, spread=0.045, pinch=0.1, frizz=0.05, steps=34, sub=4)
add("waves", length=topside(1.75, 1.10), volume=topside(0.17, 0.12), comb=part(0.22, 0.0), hold=0.45, lift=0.9, gravity=0.85, stiff=0.22, wave=(0.42, 1.5), guides=1700, per=24, spread=0.055, pinch=0.72, frizz=0.022, steps=40)
add("long", length=const(3.1), volume=topside(0.10, 0.08), comb=part(0.0, 0.02), hold=0.5, lift=0.5, gravity=0.92, stiff=0.30, wave=(0.05, 0.6), guides=1700, per=26, spread=0.05, pinch=0.35, frizz=0.014, steps=60)
add("flow", length=const(2.9), volume=topside(0.18, 0.15), comb=part(0.28, 0.02), hold=0.4, lift=1.0, gravity=0.85, stiff=0.22, wave=(0.40, 0.9), guides=1700, per=26, spread=0.06, pinch=0.6, frizz=0.022, steps=60)
add("bob", length=const(1.75), volume=topside(0.14, 0.12), comb=lambda p, r: np.where((r[:, 2:3] > 0.32) & (np.abs(r[:, :1]) < 0.46), vec(r[:, 0] * 0.35, -0.5 + 0 * r[:, 0], 0.55), part(0.05, 0.0)(p, r)), after=None, hold=0.45, lift=0.8, gravity=0.92, stiff=0.32, guides=1900, per=22, spread=0.045, pinch=0.35, frizz=0.010, steps=44)
add("bun", length=topside(1.7, 1.5), volume=topside(0.07, 0.05), comb=tied((0.05, 1.10, -0.95)), after=None, lift=0.4, gravity=0.0, stiff=0.6, hold=0.7, guides=2000, per=18, spread=0.036, pinch=0.3, frizz=0.010, steps=34)
add("pixie", length=topside(0.55, 0.30, 0.3, 0.7), volume=topside(0.13, 0.06), comb=lambda p, r: norm(crown(p, r)) + np.array([-0.45, -0.1, 0.25], F), hold=0.45, lift=0.8, gravity=0.35, stiff=0.32, guides=2200, per=16, spread=0.045, pinch=0.8, frizz=0.012, steps=22)
add("undercut", length=topside(0.95, 0.045, 0.60, 0.66), volume=topside(0.15, 0.03), comb=back, hold=0.5, lift=1.0, gravity=0.12, stiff=0.3, wave=(0.12, 1.2), guides=3200, per=13, spread=0.036, pinch=0.6, frizz=0.010, steps=24)
add("locs", length=topside(2.1, 1.8), volume=topside(0.16, 0.14), comb=part(0.1, 0.05), hold=0.4, lift=0.7, gravity=0.9, stiff=0.25, wave=(0.12, 0.8), guides=230, per=90, spread=0.040, pinch=0.0, frizz=0.012, steps=44)


def bob_cut(g, r, rng):
    front = (r[:, 2] > 0.32) & (np.abs(r[:, 0]) < 0.46)
    lev = np.where(front, 0.27, -0.88)
    return _level(g, lev + rng.uniform(-0.03, 0.03, len(g)))


def _level(g, lev):
    low = g[..., 1] < lev[:, None]
    first = np.where(low.any(1), np.argmax(low, 1), g.shape[1])
    i = np.minimum(np.arange(g.shape[1])[None], np.maximum(first - 1, 1)[:, None])
    return np.take_along_axis(g, i[..., None], 1)


def knot(g, r, rng, mid=(0.06, 1.24, -0.72), size=0.27, n=420):
    """A bun: strands wound around a ball."""
    s = g.shape[1]
    a = norm(rng.normal(size=(n, 3)) + np.array([0.3, 1.2, 0.5]))
    b = norm(np.cross(a, rng.normal(size=(n, 3))))
    c = np.cross(a, b)
    t = np.linspace(0, 4.6, s)[None, :, None]
    lift = (size * rng.uniform(0.80, 1.0, n))[:, None, None]
    off = (a * rng.uniform(-0.6, 0.9, n)[:, None])[:, None] * lift
    q = (b[:, None] * np.cos(t) + c[:, None] * np.sin(t)) * np.sqrt(np.maximum(lift ** 2 - (off ** 2).sum(-1, keepdims=True), 0))
    return np.concatenate([g, (q + off + np.array(mid)).astype(F)])


STYLES["bob"]["after"] = bob_cut
STYLES["bun"]["after"] = knot


# ---- faces: beards and brows ----------------------------------------------

def beard(cheek=0.0, chin=True, lip=True, side=True, wide=9.0):
    """Positive where a beard grows; cheek lowers its upper edge."""
    def m(p):
        x, y, z = np.abs(p[:, 0]), p[:, 1], p[:, 2]
        edge = -0.60 - cheek * 0.15 + np.clip((0.62 - z) * 1.0, 0, 0.62)
        edge = np.where(side, np.minimum(edge, 0.05), -0.80)
        a = np.minimum(np.minimum(edge - y, z + 0.06 + 0.25 * np.clip(-0.3 - y, 0, 1)), y + 1.22 + (0.62 - z) * 0.10)
        a = np.minimum(a, (wide - x))
        # bare around the mouth, a gap beside the small tuft
        a = np.minimum(a, np.sqrt((x / 1.25) ** 2 + (y + 0.735) ** 2 * 3.0) - 0.215)
        if not chin:
            a = np.minimum(a, -9.0)
        if lip:
            l = 0.045 - np.abs(y + 0.612 + 0.35 * np.clip(x - 0.10, 0, 1)) - 0.25 * np.clip(x - 0.22, 0, 1)
            l = np.where(z > 0.4, np.minimum(l, 0.33 - x), -9)
            a = np.maximum(a, l)
        return a + 0.012 * noise(p[:, 0], p[:, 1], p[:, 2], 9.0, 41)
    return m


def brow(thick=0.034, arch=0.0, drop=0.0):
    def m(p):
        x, y, z = np.abs(p[:, 0]), p[:, 1], p[:, 2]
        t = np.clip((x - 0.10) / 0.42, 0, 1)
        mid = 0.150 + drop * (1 - t) * -0.05 + (0.075 + 0.03 * arch) * np.sin(np.clip(t * 1.25, 0, 1.3) * 1.45) - 0.115 * np.clip(t - 0.6, 0, 1) ** 1.2 * (1 + arch)
        w = thick * np.clip(1.15 - 0.95 * t, 0.12, 1) * np.clip((x - 0.075) * 14, 0, 1)
        return np.where((z > 0.2) & (x > 0.075) & (x < 0.53), (w - np.abs(y - mid)), -9)
    return m


def brow_comb(p, r):
    s = np.sign(r[:, 0])
    t = np.clip((np.abs(r[:, 0]) - 0.10) / 0.42, 0, 1)
    return vec(s * (0.55 + 0.5 * t), 0.65 - 1.05 * t, -0.35 * t)


def beard_comb(p, r):
    return vec(p[:, 0] * 0.5, -1.0, 0.25 - 0.5 * np.abs(r[:, 0]))


FACE = (0, -0.45, 0.05)
_b = dict(comb=beard_comb, middle=FACE, cap=False, tries=9, lift=0.7, stiff=0.35)
add("beard_short", mask=beard(0.3), length=const(0.085), volume=const(0.035), gravity=0.3, guides=5200, per=5, spread=0.028, pinch=0.2, frizz=0.006, steps=6, **_b)
add("beard_full", mask=beard(-0.2), length=lambda p: (0.16 + 0.16 * step(-0.7, -1.0, p[:, 1])).astype(F), volume=const(0.075), gravity=0.4, wave=(0.4, 3.0), guides=4200, per=9, spread=0.030, pinch=0.5, frizz=0.012, steps=10, **_b)
add("beard_long", mask=beard(-0.2), length=lambda p: (0.22 + 0.62 * step(-0.75, -1.05, p[:, 1]) * np.clip(1.1 - np.abs(p[:, 0]) * 2.2, 0, 1)).astype(F), volume=const(0.09), gravity=0.8, wave=(0.35, 1.8), guides=3600, per=12, spread=0.035, pinch=0.6, frizz=0.016, steps=16, **_b)
add("goatee", mask=beard(0.0, wide=0.27), length=const(0.13), volume=const(0.05), gravity=0.4, guides=2200, per=7, spread=0.026, pinch=0.4, frizz=0.008, steps=8, **{**_b, "tries": 24})
add("moustache", mask=beard(0.0, chin=False), length=const(0.15), volume=const(0.045), comb=lambda p, r: vec(np.sign(r[:, 0]) * 0.9, -0.55 + 0 * r[:, 0], -0.2), gravity=0.1, guides=900, per=10, spread=0.022, pinch=0.4, frizz=0.006, steps=9, middle=FACE, cap=False, tries=70, lift=0.6, stiff=0.35)
_w = dict(comb=brow_comb, middle=(0, 0.15, 0.1), cap=False, tries=60, lift=0.35, stiff=0.5, gravity=0.0, volume=const(0.012), spread=0.010, pinch=0.3, frizz=0.003, steps=6, sub=6)
add("brow_plain", mask=brow(), length=const(0.085), guides=420, per=4, **_w)
add("brow_thick", mask=brow(0.046, -0.4, 0.5), length=const(0.10), guides=700, per=5, **_w)
add("brow_fine", mask=brow(0.022, 0.8), length=const(0.075), guides=300, per=4, **_w)
add("brow_flat", mask=brow(0.032, -1.0), length=const(0.085), guides=420, per=4, **_w)
HAIR = [k for k in STYLES if not k.startswith(("beard", "goatee", "moustache", "brow"))]
BEARDS = ["beard_short", "beard_full", "beard_long", "goatee", "moustache"]
BROWS = ["brow_plain", "brow_thick", "brow_fine", "brow_flat"]
