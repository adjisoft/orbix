"""Small distance field sculpting kit: shapes, ray marching and light passes, in numpy only.

One unit is 10 cm. x is to the right of the picture, y up, z toward the viewer (before the head turns).
A sculpture is a function f(x, y, z) -> distance on float32 arrays; everything here works in chunks on three threads.
"""
import os
import sys
from concurrent.futures import ThreadPoolExecutor

import numpy as np

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "craft"))
from kit import blur, write_png  # noqa: E402,F401

F = np.float32
CHUNK = 12000
POOL = ThreadPoolExecutor(3)


# ---- shapes ----------------------------------------------------------------

def smin(a, b, k):
    h = np.maximum(k - np.abs(a - b), 0)
    return np.minimum(a, b) - h * h * F(0.25 / k)


def smax(a, b, k):
    h = np.maximum(k - np.abs(a - b), 0)
    return np.maximum(a, b) + h * h * F(0.25 / k)


def ball(x, y, z, c, r):
    return np.sqrt((x - F(c[0])) ** 2 + (y - F(c[1])) ** 2 + (z - F(c[2])) ** 2) - F(r)


def ell(x, y, z, c, r):
    a, b, d = (x - F(c[0])) * F(1 / r[0]), (y - F(c[1])) * F(1 / r[1]), (z - F(c[2])) * F(1 / r[2])
    k0 = np.sqrt(a * a + b * b + d * d) + F(1e-6)
    a, b, d = a * F(1 / r[0]), b * F(1 / r[1]), d * F(1 / r[2])
    return k0 * (k0 - 1) / (np.sqrt(a * a + b * b + d * d) + F(1e-6))


def cone(x, y, z, a, b, ra, rb):
    """A capsule whose radius changes from ra to rb."""
    ba = [b[i] - a[i] for i in range(3)]
    px, py, pz = x - F(a[0]), y - F(a[1]), z - F(a[2])
    t = np.clip((px * F(ba[0]) + py * F(ba[1]) + pz * F(ba[2])) * F(1 / (ba[0] ** 2 + ba[1] ** 2 + ba[2] ** 2)), 0, 1)
    dx, dy, dz = px - t * F(ba[0]), py - t * F(ba[1]), pz - t * F(ba[2])
    return np.sqrt(dx * dx + dy * dy + dz * dz) - (F(ra) + t * F(rb - ra))


def chain(x, y, z, pts, rs, k=0.03):
    d = None
    for i in range(len(pts) - 1):
        e = cone(x, y, z, pts[i], pts[i + 1], rs[i], rs[i + 1])
        d = e if d is None else smin(d, e, k)
    return d


def box(x, y, z, c, h, r):
    a, b, d = np.abs(x - F(c[0])) - F(h[0] - r), np.abs(y - F(c[1])) - F(h[1] - r), np.abs(z - F(c[2])) - F(h[2] - r)
    o = np.sqrt(np.maximum(a, 0) ** 2 + np.maximum(b, 0) ** 2 + np.maximum(d, 0) ** 2)
    return o + np.minimum(np.maximum(a, np.maximum(b, d)), 0) - F(r)


def turn(a, b, deg):
    """Rotates the pair (a, b)."""
    c, s = F(np.cos(np.radians(deg))), F(np.sin(np.radians(deg)))
    return a * c - b * s, a * s + b * c


def bump(d2, w):
    return np.exp(-d2 * F(1 / (w * w)))


def line2(x, y, pts):
    """Squared distance in the plane to a line of points."""
    best = None
    for (ax, ay), (bx, by) in zip(pts[:-1], pts[1:]):
        ux, uy = bx - ax, by - ay
        px, py = x - F(ax), y - F(ay)
        t = np.clip((px * F(ux) + py * F(uy)) * F(1 / (ux * ux + uy * uy)), 0, 1)
        d = (px - t * F(ux)) ** 2 + (py - t * F(uy)) ** 2
        best = d if best is None else np.minimum(best, d)
    return best


def step(a, b, x):
    t = np.clip((x - F(a)) * F(1 / (b - a)), 0, 1)
    return t * t * (3 - 2 * t)


_VOL = {}


def noise(x, y, z, freq, seed=0):
    """Smooth value noise, -1 to 1."""
    v = _VOL.get(seed)
    if v is None:
        v = _VOL[seed] = np.random.default_rng(seed + 77).uniform(-1, 1, (32, 32, 32)).astype(F)
    c = []
    for q in (x, y, z):
        q = q * F(freq) + F(100)
        i = np.floor(q)
        f = q - i
        c.append((i.astype(np.int32) & 31, f * f * (3 - 2 * f)))
    (i, u), (j, v1), (k, w) = c
    i1, j1, k1 = (i + 1) & 31, (j + 1) & 31, (k + 1) & 31
    a = v[i, j, k] * (1 - u) + v[i1, j, k] * u
    b = v[i, j1, k] * (1 - u) + v[i1, j1, k] * u
    cc = v[i, j, k1] * (1 - u) + v[i1, j, k1] * u
    d = v[i, j1, k1] * (1 - u) + v[i1, j1, k1] * u
    a = a * (1 - v1) + b * v1
    cc = cc * (1 - v1) + d * v1
    return a * (1 - w) + cc * w


def fbm(x, y, z, freq, octaves=4, seed=0):
    s, a, t = 0, 1.0, 0.0
    for o in range(octaves):
        s = s + F(a) * noise(x, y, z, freq * 2.03 ** o, seed + o)
        t += a
        a *= 0.5
    return s * F(1 / t)


# ---- marching --------------------------------------------------------------

def run(f, *a):
    """Calls f on chunks of flat arrays, three at a time."""
    n = len(a[0])
    if n <= CHUNK:
        return f(*a)
    parts = list(POOL.map(lambda s: f(*(q[s:s + CHUNK] for q in a)), range(0, n, CHUNK)))
    if isinstance(parts[0], tuple):
        return tuple(np.concatenate(q) for q in zip(*parts))
    return np.concatenate(parts)


class View:
    """The camera shared by every part: same frame, same lens, same turn of the head."""
    YAW, PITCH = -27.0, 3.0
    TOP, SIZE, DIST = 1.62, 3.5, 13.0
    CX = 0.0

    def __init__(self, n, window=None):
        """n pixels for the whole square frame; window (x0, y0, x1, y1) in fractions renders a part of it."""
        w = window or (0, 0, 1, 1)
        self.x0, self.y0 = int(round(w[0] * n)), int(round(w[1] * n))
        self.w, self.h = int(round(w[2] * n)) - self.x0, int(round(w[3] * n)) - self.y0
        self.n = n
        px = (np.arange(self.w) + self.x0 + 0.5) / n
        py = (np.arange(self.h) + self.y0 + 0.5) / n
        X, Y = np.meshgrid(px, py)
        sx, sy = (X - 0.5) * self.SIZE + self.CX, self.TOP - Y * self.SIZE
        mid = self.TOP - self.SIZE * 0.5
        o = np.array([self.CX, mid, self.DIST])
        d = np.stack([sx - o[0], sy - o[1], np.full_like(sx, -self.DIST)], -1)
        self.d = (d / np.linalg.norm(d, axis=-1, keepdims=True)).reshape(-1, 3).astype(F)
        self.o = o.astype(F)

    def project(self, p):
        """World points (N, 3) to pixels of the whole frame, plus depth."""
        mid = self.TOP - self.SIZE * 0.5
        k = self.DIST / (self.DIST - p[:, 2])
        sx, sy = self.CX + (p[:, 0] - self.CX) * k, mid + (p[:, 1] - mid) * k
        return ((sx - self.CX) / self.SIZE + 0.5) * self.n - self.x0, (self.TOP - sy) / self.SIZE * self.n - self.y0


def turned(f, yaw=View.YAW, pitch=View.PITCH, pivot=(0, -0.9, -0.2)):
    """A sculpture in head space, seen in the turned pose of the portraits."""
    def g(x, y, z):
        return f(*to_head(x, y, z, yaw, pitch, pivot))
    return g


def to_head(x, y, z, yaw=View.YAW, pitch=View.PITCH, pivot=(0, -0.9, -0.2)):
    x, y, z = x - F(pivot[0]), y - F(pivot[1]), z - F(pivot[2])
    x, z = turn(x, z, yaw)
    y, z = turn(y, z, pitch)
    return x + F(pivot[0]), y + F(pivot[1]), z + F(pivot[2])


def to_world(p, yaw=View.YAW, pitch=View.PITCH, pivot=(0, -0.9, -0.2)):
    x, y, z = p[:, 0] - pivot[0], p[:, 1] - pivot[1], p[:, 2] - pivot[2]
    y, z = turn(y, z, -pitch)
    x, z = turn(x, z, -yaw)
    return np.stack([x + pivot[0], y + pivot[1], z + pivot[2]], -1).astype(F)


def march(f, view, near=10.6, far=15.5, steps=70, eps=0.0012, relax=0.85):
    """Distance along each ray, or inf."""
    d, o = view.d, view.o
    n = len(d)
    t = np.full(n, near, F)
    alive = np.arange(n)
    hit = np.zeros(n, bool)
    for _ in range(steps):
        if not len(alive):
            break
        q = t[alive]
        dd = d[alive]
        v = run(f, o[0] + dd[:, 0] * q, o[1] + dd[:, 1] * q, o[2] + dd[:, 2] * q)
        done = v < eps
        hit[alive[done]] = True
        q = q + v * F(relax)
        t[alive] = q
        alive = alive[~done & (q < far)]
    # what still crawls along an edge counts as hit when it is close
    if len(alive):
        q, dd = t[alive], d[alive]
        v = run(f, o[0] + dd[:, 0] * q, o[1] + dd[:, 1] * q, o[2] + dd[:, 2] * q)
        hit[alive[v < 0.01]] = True
    t[~hit] = np.inf
    return t


def normals(f, p, e=0.004):
    x, y, z = p[:, 0], p[:, 1], p[:, 2]
    e = F(e)
    a = run(f, x + e, y - e, z - e)
    b = run(f, x - e, y - e, z + e)
    c = run(f, x - e, y + e, z - e)
    d = run(f, x + e, y + e, z + e)
    n = np.stack([a - b - c + d, -a - b + c + d, -a + b - c + d], -1)
    return n / (np.linalg.norm(n, axis=1, keepdims=True) + F(1e-9))


def occlusion(f, p, n, reach=0.55, taps=6):
    """1 where open, 0 in deep folds."""
    s, w = 0, 0
    for i in range(1, taps + 1):
        h = reach * (i / taps) ** 1.6
        q = p + n * F(h)
        v = run(f, q[:, 0], q[:, 1], q[:, 2])
        k = 1 / (0.12 + h)
        s = s + np.clip(F(h) - v, 0, h) * F(k)
        w += k * h
    return np.clip(1 - s * F(1.25 / w), 0, 1)


def shadow(f, p, n, l, k=9.0, far=2.6, steps=26, start=0.03):
    """Soft shadow toward the light l."""
    l = np.asarray(l, F)
    res = np.ones(len(p), F)
    t = np.full(len(p), start, F)
    q0 = p + n * F(0.012)
    alive = np.arange(len(p))[(n @ l) > -0.15]
    for _ in range(steps):
        if not len(alive):
            break
        tt = t[alive]
        q = q0[alive]
        v = run(f, q[:, 0] + l[0] * tt, q[:, 1] + l[1] * tt, q[:, 2] + l[2] * tt)
        res[alive] = np.minimum(res[alive], np.clip(0.5 + 0.5 * F(k) * v / tt, 0, 1))
        tt = tt + np.clip(np.abs(v), 0.025, 0.25)
        t[alive] = tt
        alive = alive[(tt < far) & (res[alive] > 0.01)]
    return res * res * (3 - 2 * res)


def unit(v):
    v = np.asarray(v, float)
    return (v / np.linalg.norm(v)).astype(F)


KEY = unit((-0.78, 0.62, 0.50))
RIM = unit((0.86, 0.30, -0.45))


def ggx(n, v, l, rough):
    """Highlight strength; rough may be an array."""
    h = l[None] + v
    h = h / np.linalg.norm(h, axis=1, keepdims=True)
    nh = np.clip((n * h).sum(1), 0, 1)
    nl = np.clip(n @ l, 0, 1)
    nv = np.clip((n * v).sum(1), 0.05, 1)
    vh = np.clip((v * h).sum(1), 0, 1)
    a2 = np.asarray(rough, F) ** 4
    d = a2 / (np.pi * (nh * nh * (a2 - 1) + 1) ** 2)
    k = np.asarray(rough, F) ** 2 * 0.5
    g = 1 / ((nl * (1 - k) + k) * (nv * (1 - k) + k))
    fr = 0.04 + 0.96 * (1 - vh) ** 5
    return (d * g * fr * 0.25 * nl).astype(F), fr


def light(f, view, t, rough=0.5, detail=None, extra_shadow=None):
    """Light passes for the pixels that were hit: key, sky (with folds), shine, rim, and the geometry."""
    ok = np.isfinite(t)
    d = view.d[ok]
    p = view.o + d * t[ok][:, None]
    n0 = normals(f, p)
    n = normals(detail, p, 0.003) if detail else n0
    v = -d
    if callable(rough):
        rough = rough(p)
    ao = occlusion(f, p, n0)
    sk = shadow(f, p, n0, KEY)
    sr = shadow(f, p, n0, RIM, k=7.0, steps=18)
    if extra_shadow is not None:
        sk = sk * extra_shadow(p, KEY)
    key = np.clip((n * F(0.6) + n0 * F(0.4)) @ KEY * 0.90 + 0.10, 0, 1) ** 1.15 * sk
    sky = np.clip(0.55 + 0.35 * n[:, 1] + 0.25 * n[:, 2] - 0.12 * n[:, 0], 0, 1) * (0.12 + 0.88 * ao)
    sp, _ = ggx(n, v, KEY, rough)
    fres = (1 - np.clip((n * v).sum(1), 0, 1)) ** 3
    rim = (np.clip(n @ RIM + 0.1, 0, 1) * (0.35 + 0.65 * fres) + 0.7 * fres * np.clip(n[:, 0] + 0.3, 0, 1)) * sr
    return dict(ok=ok, p=p, n=n, n0=n0, v=v, ao=ao, key=key, sky=sky, spec=sp * sk, rim=rim)


def plane(view, ok, values, fill=0.0):
    out = np.full(view.w * view.h, fill, F)
    out[ok] = values
    return out.reshape(view.h, view.w)


def half(a, k=2):
    h, w = a.shape[0] // k * k, a.shape[1] // k * k
    a = a[:h, :w]
    return a.reshape(h // k, k, w // k, k, *a.shape[2:]).mean((1, 3))
