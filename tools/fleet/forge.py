"""Shipyard kit for the Orbix fleet: tools/craft/kit.py with sharper armour, batches of thousands of parts and a harder light.

What it adds to the craft kit
- every shape is rasterised on a surface of its own size, so big canvases stay fast
- `slab`: armour with true chamfers (distance to the outline), flat, faceted or rounded
- `plating`: each hull plate has its own tone, gloss and a tiny tilt, which is what makes real metal look like metal
- `city`, `scatter`: many boxes, tanks and domes in one pass; `windows`: many lit windows in one pass
- `stamp`: finished pictures of smaller ships, docked at true scale

Units: the canvas spans -1..1, y down, and the ship is drawn nose up from about -1 to 1. `k.P` is one pixel of the final picture.
"""
import math
import os
import sys
from contextlib import contextmanager

import cairo
import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "../craft"))
from kit import (Kit, blur, circ, cyl, dome, ell, fbm, group, hexc, lines, mirror_pts, ngon, poly, reduce, ring, rrect, sector, smooth, smoothstep,  # noqa: E402,F401
                 sym, symsmooth, to_linear, to_srgb, view, write_png)

OUT = os.path.normpath(os.path.join(HERE, "../../assets/src/fleet"))
LENGTH = dict(drone=6, fighter=18, sloop=36, freighter=140, frigate=180, destroyer=320, cruiser=560, battleship=1100, capital=2200, titan=5200)
CANVAS = dict(drone=256, fighter=256, sloop=256, freighter=512, frigate=512, destroyer=512, cruiser=1024, battleship=1024, capital=1024, titan=1024)


SHIPYARD = {}  # finished pictures, for docked ships


def zoom(a, h, w):
    """Bilinear resize of a 2D array to h*w."""
    def axis(n, m):
        p = np.clip((np.arange(m) + 0.5) * n / m - 0.5, 0, n - 1)
        i = np.minimum(p.astype(int), max(n - 2, 0))
        return i, np.minimum(i + 1, n - 1), (p - i).astype(np.float32)
    i, j, f = axis(a.shape[0], h)
    a = a[i] * (1 - f[:, None]) + a[j] * f[:, None]
    i, j, f = axis(a.shape[1], w)
    return a[:, i] * (1 - f) + a[:, j] * f


def soft(a, r):
    """Blur with a wide radius, worked out on a smaller copy."""
    f = max(int(r / 4), 1)
    if f == 1:
        return blur(a, r, 2).astype(np.float32)
    h, w = a.shape
    H, W = -(-h // f) * f, -(-w // f) * f
    s = np.pad(a, ((0, H - h), (0, W - w))).reshape(H // f, f, W // f, f).mean(axis=(1, 3))
    return zoom(blur(s, r / f, 2).astype(np.float32), H, W)[:h, :w]


def tint(c, f):
    """Lighter (f > 1) or darker colour."""
    return tuple(min(v * f, 1) for v in hexc(c))


def mix(a, b, t):
    return tuple(p + (q - p) * t for p, q in zip(hexc(a), hexc(b)))


def curve(pts, n, closed=False):
    """n points at equal distances on the same spline that `smooth` draws."""
    m = len(pts)
    g = (lambda i: np.array(pts[i % m][:2], float)) if closed else (lambda i: np.array(pts[max(0, min(m - 1, i))][:2], float))
    q = []
    for i in range(m if closed else m - 1):
        p0, p1, p2, p3 = g(i - 1), g(i), g(i + 1), g(i + 2)
        a, b = p1 + (p2 - p0) / 6, p2 - (p3 - p1) / 6
        for t in np.linspace(0, 1, 24, endpoint=False):
            q.append((1 - t) ** 3 * p1 + 3 * (1 - t) ** 2 * t * a + 3 * (1 - t) * t * t * b + t ** 3 * p2)
    q = np.array(q + [g(0) if closed else g(m - 1)])
    d = np.concatenate([[0], np.cumsum(np.hypot(*np.diff(q, axis=0).T))])
    t = np.linspace(0, d[-1], n)
    return list(zip(np.interp(t, d, q[:, 0]), np.interp(t, d, q[:, 1])))


def wide(f, fn):
    """Draw a ship broader than its numbers say; round parts and docked ships keep their shape (see Forge.true)."""
    def draw(k):
        k.broad = f
        with k.at(sx=f, sy=1.0):
            fn(k)
    return draw


def unstretched(fn):
    """For methods that draw one round part: which argument holds x, y is found by name."""
    skip = 1 if fn.__name__ == "stamp" else 0

    def draw(self, *a, **kw):
        with self.true(a[skip], a[skip + 1]):
            return fn(self, *a, **kw)
    return draw


class Forge(Kit):
    def __init__(self, size, ss, fit, seed, px=None):
        super().__init__(size, ss, fit, seed)
        self.P = 2 / (px or size)
        self.TX = np.zeros((self.S, self.S), np.float32)
        self.TY = np.zeros((self.S, self.S), np.float32)
        self.mounts = []
        self.broad = 1.0

    @contextmanager
    def true(self, x, y):
        """Undo the stretch of `wide` around one point."""
        if self.broad == 1.0:
            yield
        else:
            with self.at(x, y, sx=1 / self.broad, sy=1.0), self.at(-x, -y):
                yield

    # -- rasterising on small surfaces
    def _ext(self, path, pad=0.0):
        s = cairo.ImageSurface(cairo.FORMAT_A8, 1, 1)
        c = cairo.Context(s)
        c.set_matrix(self.m)
        path(c)
        c.identity_matrix()
        x0, y0, x1, y1 = c.path_extents()
        pad = self.px(pad) + 2
        return x0 - pad, y0 - pad, x1 + pad, y1 + pad

    def _slices(self, e):
        S = self.S
        x0, y0, x1, y1 = max(int(math.floor(e[0])), 0), max(int(math.floor(e[1])), 0), min(int(math.ceil(e[2])), S), min(int(math.ceil(e[3])), S)
        return (slice(y0, y1), slice(x0, x1)) if x1 > x0 and y1 > y0 else None

    def _local(self, b, fmt=cairo.FORMAT_ARGB32):
        s = cairo.ImageSurface(fmt, b[1].stop - b[1].start, b[0].stop - b[0].start)
        c = cairo.Context(s)
        m = self.m
        c.set_matrix(cairo.Matrix(m.xx, m.yx, m.xy, m.yy, m.x0 - b[1].start, m.y0 - b[0].start))
        return s, c

    @staticmethod
    def _get(s):
        s.flush()
        a = np.frombuffer(s.get_data(), np.uint8)
        h, w = s.get_height(), s.get_width()
        return a.reshape(h, s.get_stride())[:, :w] if s.get_format() == cairo.FORMAT_A8 else a.reshape(h, w, 4)

    def mask(self, path, stroke=None, clip=None, cap=None):
        e = self._ext(path, stroke or 0)
        if clip:
            q = self._ext(clip)
            e = max(e[0], q[0]), max(e[1], q[1]), min(e[2], q[2]), min(e[3], q[3])
        b = self._slices(e)
        if b is None:
            return None, None
        s, c = self._local(b, cairo.FORMAT_A8)
        if clip:
            clip(c)
            c.clip()
        if cap:
            c.set_line_cap(cap)
            c.set_line_join(cairo.LINE_JOIN_ROUND)
        path(c)
        if stroke:
            c.set_line_width(stroke)
            c.stroke()
        else:
            c.fill()
        return self._get(s).astype(np.float32) / 255, b

    def _drawn(self, fn, clip=None):
        """Run free drawing code; returns premultiplied RGBA 0..1 and its place."""
        rec = cairo.RecordingSurface(cairo.CONTENT_COLOR_ALPHA, None)
        c = cairo.Context(rec)
        c.set_matrix(self.m)
        if clip:
            clip(c)
            c.clip()
        fn(c)
        x, y, w, h = rec.ink_extents()
        b = self._slices((x - 1, y - 1, x + w + 1, y + h + 1)) if w > 0 else None
        if b is None:
            return None, None
        s = cairo.ImageSurface(cairo.FORMAT_ARGB32, b[1].stop - b[1].start, b[0].stop - b[0].start)
        c = cairo.Context(s)
        c.set_source_surface(rec, -b[1].start, -b[0].start)
        c.paint()
        return self._get(s).astype(np.float32) / 255, b

    @staticmethod
    def _straight(a):
        al = a[..., 3:]
        return to_linear(np.where(al > 0, a[..., 2::-1] / np.maximum(al, 1 / 255), 0)), al

    def paint(self, fn, clip=None, gloss=None):
        a, b = self._drawn(fn, clip)
        if b is None:
            return
        rgb, al = self._straight(a)
        self.C[b] = self.C[b] * (1 - al) + rgb * al
        if gloss is not None:
            self.G[b] = self.G[b] * (1 - al[..., 0]) + gloss * al[..., 0]

    def glow(self, fn, strength=1.0, clip=None):
        a, b = self._drawn(fn, clip)
        if b is None:
            return
        rgb, al = self._straight(a)
        self.E[b] += rgb * al * strength

    # -- armour
    def _depth(self, path, b):
        """Distance from the outline in local units, on the pixels of b."""
        s = cairo.ImageSurface(cairo.FORMAT_A8, 1, 1)
        c = cairo.Context(s)
        c.set_matrix(self.m)
        c.set_tolerance(0.4)
        path(c)
        c.identity_matrix()
        segs, start, cur = [], None, None
        for kind, p in c.copy_path_flat():
            if kind == cairo.PATH_MOVE_TO:
                start = cur = p
            elif kind == cairo.PATH_LINE_TO:
                segs.append((*cur, *p))
                cur = p
            elif cur != start:
                segs.append((*cur, *start))
                cur = start
        h, w = b[0].stop - b[0].start, b[1].stop - b[1].start
        f = max(1, math.ceil(max(h, w) / 420))
        gh, gw = max(h // f, 2), max(w // f, 2)
        y = (b[0].start + (np.arange(gh, dtype=np.float32) + 0.5) * h / gh)[:, None]
        x = (b[1].start + (np.arange(gw, dtype=np.float32) + 0.5) * w / gw)[None]
        best = np.full((gh, gw), 1e12, np.float32)
        for ax, ay, bx, by in segs:
            dx, dy = bx - ax, by - ay
            n = dx * dx + dy * dy
            if n < 1e-9:
                continue
            t = np.clip(((x - ax) * dx + (y - ay) * dy) / n, 0, 1)
            np.minimum(best, (x - ax - t * dx) ** 2 + (y - ay - t * dy) ** 2, out=best)
        return zoom(np.sqrt(best), h, w) / self.px(1.0)

    def slab(self, path, col, h=0.03, ch=0.02, z=None, shape="flat", gloss=0.35, wear=1.0, vary=0.02, clip=None, keep=False):
        """Armour with a chamfer of width ch. shape: flat facet, round, or arch (rises all the way to the middle).
        keep=True leaves the old colour (only the form changes)."""
        M, b = self.mask(path, clip=clip)
        if M is None:
            return
        d = self._depth(path, b)
        if shape == "arch":
            p = np.sin(np.clip(d / max(float((d * (M > 0.5)).max()), 1e-6), 0, 1) * math.pi / 2)
        else:
            p = np.clip(d / max(ch, 1e-6), 0, 1)
            if shape == "round":
                p = np.sqrt(1 - (1 - p) ** 2)
        f = self.scale()
        H = self.H[b]
        self.H[b] = H * (1 - M) + ((H if z is None else z * f) + h * f * p) * M
        if not keep:
            c = to_linear(hexc(col)) * (1 + (self.rng.random() - 0.5) * 2 * vary)
            self.C[b] = self.C[b] * (1 - M[..., None]) + c * M[..., None]
            self.G[b] = self.G[b] * (1 - M) + gloss * M
            self.W[b] = self.W[b] * (1 - M) + wear * M
            self.TX[b] *= 1 - M
            self.TY[b] *= 1 - M
            self.E[b] *= 1 - M[..., None]  # lamps below are covered
        self.A[b] = np.maximum(self.A[b], M + self.A[b] * (1 - M))

    def plate(self, path, col=None, h=0.02, bevel=0.015, stroke=None, clip=None, cap=None, **more):
        """As in the craft kit; a new part also covers the tilt of the plates below."""
        M, b = self.mask(path, stroke, clip, cap)
        if M is not None:
            self.TX[b] *= 1 - M
            self.TY[b] *= 1 - M
            self.E[b] *= 1 - M[..., None]
            super().plate(path, col, h, bevel, stroke=stroke, clip=clip, cap=cap, **more)

    def plating(self, clip, box, cell, aspect=2.0, seed=0, tone=0.10, tilt=0.035, line=0.7, dark=0.34, depth=0.0012, mirror=False, cols=(), split=False):
        """Hull plates inside a clip path. cell = width of a plate, aspect = length/width.
        cols = [(colour, share)] repaints some plates. split=True: irregular cuts in place of strakes."""
        rng = np.random.default_rng(self.seed * 1000 + seed)
        x0, y0, x1, y1 = box
        rects = []
        if split:
            def cut(a, b, c, d, n):
                w, h = c - a, d - b
                if n > 9 or (w < cell * 1.5 and h < cell * aspect * 1.5) or (n > 3 and rng.random() < 0.10):
                    rects.append((a, b, c, d))
                elif w * aspect > h:
                    m = a + w * rng.uniform(0.35, 0.65)
                    cut(a, b, m, d, n + 1), cut(m, b, c, d, n + 1)
                else:
                    m = b + h * rng.uniform(0.35, 0.65)
                    cut(a, b, c, m, n + 1), cut(a, m, c, d, n + 1)
            cut(*box, 0)
        else:
            x = x0
            while x < x1 - 1e-9:
                w = cell * rng.choice([0.6, 1.0, 1.0, 1.5])
                if x + w > x1 - cell * 0.4:
                    w = x1 - x
                y = y0 - rng.random() * cell * aspect
                while y < y1:
                    h = cell * aspect * rng.uniform(0.5, 1.6)
                    rects.append((x, y, x + w, min(y + h, y1)))
                    y += h
                x += w
        val = rng.random((len(rects), 4))
        pick = rng.random(len(rects))

        def one():
            if cols:
                def recol(c):
                    for r, q in zip(rects, pick):
                        for col, share in cols:
                            if q < share:
                                c.rectangle(r[0], r[1], r[2] - r[0], r[3] - r[1])
                                c.set_source_rgb(*hexc(col))
                                c.fill()
                                break
                            q -= share
                self.paint(recol, clip)
            M, b = self.mask(clip)
            if M is None:
                return
            s, c = self._local(b)
            c.set_antialias(cairo.ANTIALIAS_FAST)
            c.save()
            c.identity_matrix()
            c.set_source_rgb(0.5, 0.5, 0.5)
            c.paint()
            c.restore()
            for r, v in zip(rects, val):
                c.rectangle(r[0], r[1], r[2] - r[0], r[3] - r[1])
                c.set_source_rgb(*v[:3])
                c.fill()
            a = (self._get(s)[..., :3].astype(np.float32) / 255 - 0.5) * 2 * M[..., None]
            self.C[b] *= (1 + a[..., 2] * tone)[..., None]
            self.TX[b] += a[..., 1] * tilt * (1 if self.m.xx > 0 else -1)
            self.TY[b] += a[..., 0] * tilt
            self.G[b] = np.clip(self.G[b] * (1 + 0.35 * a[..., 2] * a[..., 1] + 0.2 * a[..., 0]), 0.03, 1)
            if line:
                self.groove(lines([[(r[0], r[1]), (r[2], r[1])] for r in rects] + [[(r[0], r[1]), (r[0], r[3])] for r in rects]), line * self.P, depth, dark, clip)
        self.both(one) if mirror else one()

    def seams(self, segs, w=1.0, dark=0.55, depth=0.003, clip=None):
        """Deep joints between big hull sections, w in final pixels."""
        self.groove(lines(segs), w * self.P, depth, dark, clip)

    # -- many small parts
    def city(self, items, clip=None, gloss=0.3, roof=True):
        """items: (kind, x, y, w, h, height, colour). kind: box, tank (round along its long side), dome. Later ones lie on top."""
        if not items:
            return
        items = [(k, x, y, w, h, z, hexc(c)) for k, x, y, w, h, z, c in items]
        top = max(max(i[5] for i in items) * 1.35, 1e-6)
        ext = group(*[rrect(i[1], i[2], i[3], i[4]) for i in items])
        e = self._ext(ext)
        if clip:
            q = self._ext(clip)
            e = max(e[0], q[0]), max(e[1], q[1]), min(e[2], q[2]), min(e[3], q[3])
        b = self._slices(e)
        if b is None:
            return
        (s1, c1), (s2, c2) = self._local(b), self._local(b)
        for c in (c1, c2):
            if clip:
                clip(c)
                c.clip()
        P = self.P

        def box(c, x, y, w, h):
            c.rectangle(x - w / 2, y - h / 2, w, h)
        for kind, x, y, w, h, z, col in items:
            v = z / top
            if kind == "box":
                box(c1, x, y, w, h)
                c1.set_source_rgb(*col)
                c1.fill()
                box(c2, x, y, w, h)
                c2.set_source_rgb(v, v, v)
                c2.fill()
                if roof and min(w, h) > 4.5 * P:
                    # a roof unit and a rim, so that no large box stays bare
                    r = ((x * 7919.7 + y * 104.3) % 1.0)
                    for c, rgb in ((c1, tint(col, 0.86 + 0.3 * r)), (c2, (v * 1.22,) * 3)):
                        box(c, x + w * (r - 0.5) * 0.3, y + h * ((r * 7) % 1 - 0.5) * 0.3, w * (0.35 + 0.25 * r), h * (0.3 + 0.3 * ((r * 13) % 1)))
                        c.set_source_rgb(*rgb)
                        c.fill()
            else:
                if kind == "dome":
                    ell(x, y, w / 2, h / 2)(c1)
                    ell(x, y, w / 2, h / 2)(c2)
                    g = cairo.RadialGradient(0, 0, 0, 0, 0, 1)
                    g.set_matrix(cairo.Matrix(2 / w, 0, 0, 2 / h, -x * 2 / w, -y * 2 / h))
                else:
                    r = min(w, h) / 2
                    rrect(x, y, w, h, r * 0.7)(c1)
                    rrect(x, y, w, h, r * 0.7)(c2)
                    g = cairo.LinearGradient(x, y, x + r, y) if h >= w else cairo.LinearGradient(x, y, x, y + r)
                    g.set_extend(cairo.EXTEND_REFLECT)
                for i in range(9):
                    t = i / 8
                    q = v * math.sqrt(max(1 - t * t * 0.96, 0))
                    g.add_color_stop_rgb(t, q, q, q)
                c1.set_source_rgb(*col)
                c1.fill()
                c2.set_source(g)
                c2.fill()
        rgb, al = self._straight(self._get(s1).astype(np.float32) / 255)
        z = self._get(s2)[..., 1].astype(np.float32) / 255 * top * self.scale()
        M = al[..., 0]
        self.H[b] += z
        self.C[b] = self.C[b] * (1 - al) + rgb * al
        self.G[b] = self.G[b] * (1 - M) + gloss * M
        self.E[b] *= 1 - al
        self.TX[b] *= 1 - M
        self.TY[b] *= 1 - M
        self.A[b] = np.maximum(self.A[b], M)

    def scatter(self, clip, box, n, size=(2, 7), height=(0.004, 0.012), cols=("#7f868c",), grid=1.5, elong=2.2, tanks=0.12, domes=0.03, gloss=0.3, seed=None):
        """n random machine parts in a box, snapped to a grid; sizes in final pixels, small ones far more often than large."""
        rng = self.rng if seed is None else np.random.default_rng(self.seed * 77 + seed)
        P, g = self.P, grid * self.P
        x0, y0, x1, y1 = box
        out = []
        while len(out) < n:
            a = size[0] + (size[1] - size[0]) * rng.random() ** 2.6
            e = 1 + (elong - 1) * rng.random()
            tall = rng.random() < 0.62
            w, h = (a, a * e) if tall else (a * e, a)
            q = rng.random()
            kind = "tank" if q < tanks else "dome" if q < tanks + domes else "box"
            if kind == "dome":
                h = w = a * 1.2
            x, y = round(rng.uniform(x0, x1) / g) * g, round(rng.uniform(y0, y1) / g) * g
            col = tint(cols[int(rng.integers(len(cols)))], rng.uniform(0.80, 1.16))
            z = rng.uniform(*height)
            # machines come in rows of equal units
            rep = int(rng.choice([1, 1, 2, 3, 4, 6])) if a < size[1] * 0.6 else 1
            for i in range(rep):
                d = i * (min(w, h) + 1.0) * P
                out.append((kind, x + d if tall else x, y if tall else y + d, w * P, h * P, z, col))
        out.sort(key=lambda i: i[5])
        self.city(out, clip, gloss)

    def array(self, x0, y0, x1, y1, n, w, h, z, col, kind="box", clip=None, gloss=0.35):
        """n equal units in a row between two points."""
        self.city([(kind, x0 + (x1 - x0) * (i + 0.5) / n, y0 + (y1 - y0) * (i + 0.5) / n, w, h, z, col) for i in range(n)], clip, gloss)

    def district(self, clip, box, lot=9.0, street=1.2, height=(0.004, 0.03), cols=("#8f979b",), peak=None, spread=0.2, ground=None, light="#ffe3b0", glow=0.35, seed=0, gloss=0.3, fullness=0.94):
        """City: streets cut the ground into lots, every lot carries a stepped building. peak = (x, y) of the tallest towers."""
        rng = np.random.default_rng(self.seed * 311 + seed)
        P = self.P
        lots = []

        def cut(a, b, c, d, n):
            w, h = (c - a) / P, (d - b) / P
            if max(w, h) < lot * rng.uniform(0.8, 1.7) or n > 14:
                lots.append((a, b, c, d))
                return
            s = street * (2.0 if n < 3 else 1.0) * P / 2
            if w > h:
                m = a + (c - a) * rng.uniform(0.36, 0.64)
                cut(a, b, m - s, d, n + 1), cut(m + s, b, c, d, n + 1)
            else:
                m = b + (d - b) * rng.uniform(0.36, 0.64)
                cut(a, b, c, m - s, n + 1), cut(a, m + s, c, d, n + 1)
        cut(*box, 0)
        if ground:
            self.fill(clip, ground, 0.85)
        items, lamps = [], []
        for a, b, c, d in lots:
            x, y, w, h = (a + c) / 2, (b + d) / 2, c - a, d - b
            if rng.random() > fullness:
                continue
            near = 0.35 if peak is None else math.exp(-((x - peak[0]) ** 2 + (y - peak[1]) ** 2) / (2 * spread * spread))
            z = height[0] + (height[1] - height[0]) * near * rng.uniform(0.25, 1.0) ** 1.4
            col = tint(cols[int(rng.integers(len(cols)))], rng.uniform(0.82, 1.14))
            q = rng.random()
            if q < 0.06:
                r = min(w, h) * 0.9
                items.append(("dome", x, y, r, r, r * 0.35, tint(col, 1.1)))
            elif q < 0.13:
                items += [("tank", a + w * (i + 0.5) / 3, y, w / 3.3, h * 0.9, w / 7, col) for i in range(3)]
            else:
                items.append(("box", x, y, w, h, z * 0.55, col))
                f = 0.8
                for _ in range(int(rng.integers(1, 4))):
                    w2, h2 = w * f * rng.uniform(0.6, 0.95), h * f * rng.uniform(0.6, 0.95)
                    if min(w2, h2) < 1.2 * P:
                        break
                    x2, y2 = x + (w - w2) * rng.uniform(-0.3, 0.3), y + (h - h2) * rng.uniform(-0.3, 0.3)
                    z += height[1] * 0.12 * rng.random()
                    items.append(("box", x2, y2, w2, h2, z, tint(col, rng.uniform(0.9, 1.15))))
                    f *= 0.75
            if rng.random() < glow:
                n = int(rng.integers(1, 5))
                for i in range(n):
                    lamps.append((c + street * P * 0.4, b + h * (i + 0.5) / n) if rng.random() < 0.5 else (a + w * (i + 0.5) / n, d + street * P * 0.4))
        items.sort(key=lambda i: i[5])
        self.city(items, clip, gloss, roof=False)
        self.sparks(lamps, light if isinstance(light, (list, tuple)) else (light,), clip=clip)

    def sparks(self, pts, cols, size=0.95, strength=1.15, clip=None):
        """Tiny lights of uneven strength, below one pixel: a populated surface seen from far away."""
        val = [(p, cols[int(self.rng.integers(len(cols)))], self.rng.uniform(0.25, 1.0)) for p in pts]
        s = size * self.P

        def fn(c):
            for (x, y), col, a in val:
                c.rectangle(x - s / 2, y - s / 2, s, s)
                c.set_source_rgba(*hexc(col), a)
                c.fill()
        self.glow(fn, strength, clip)

    def windows(self, segs, gap=3.0, size=0.9, lit=0.65, cols=("#ffe3b0", "#fff4dc", "#bff4ec"), strength=0.9, long=1.0, clip=None, dark=True):
        """Lit windows along lines; gap and size in final pixels. long stretches them along the line."""
        P = self.P
        on, off = [], []
        for (ax, ay), (bx, by) in segs:
            d = math.hypot(bx - ax, by - ay)
            n = max(int(d / (gap * P)), 1)
            a = math.atan2(by - ay, bx - ax)
            for i in range(n):
                t = (i + 0.5) / n
                p = (ax + (bx - ax) * t, ay + (by - ay) * t, a)
                q = self.rng.random()
                (on if q < lit else off).append((*p, cols[int(self.rng.integers(len(cols)))], self.rng.uniform(0.35, 1.0)))

        def put(c, p, f=1.0):
            c.save()
            c.translate(p[0], p[1])
            c.rotate(p[2])
            c.rectangle(-size * long * f * P / 2, -size * f * P / 2, size * long * f * P, size * f * P)
            c.restore()

        def holes(c):
            for p in on + off:
                put(c, p, 1.25)
            c.set_source_rgba(0.04, 0.06, 0.08, 0.85)
            c.fill()
        if dark:
            self.paint(holes, clip, gloss=0.8)

        def light(c):
            for p in on:
                put(c, p)
                c.set_source_rgba(*hexc(p[3]), p[4])
                c.fill()
        self.glow(light, strength, clip)

    def beads(self, pts, col, r=0.8, strength=1.0, halo=2.6):
        """Small lamps, r in final pixels."""
        r *= self.P

        def fn(c):
            for x, y in pts:
                g = cairo.RadialGradient(x, y, 0, x, y, r * halo)
                g.add_color_stop_rgba(0, *hexc(col), 0.55)
                g.add_color_stop_rgba(1, *hexc(col), 0)
                c.set_source(g)
                c.arc(x, y, r * halo, 0, math.tau)
                c.fill()
                c.arc(x, y, r, 0, math.tau)
                c.set_source_rgb(*mix(col, "#ffffff", 0.35))
                c.fill()
        self.glow(fn, strength)

    def neon(self, path, col, w=1.0, strength=1.0, clip=None, depth=0.004):
        """A lit joint: groove with light at the bottom. w in final pixels."""
        self.groove(path, (w + 1.2) * self.P, depth, 0.75, clip)

        def fn(c):
            path(c)
            c.set_source_rgba(*hexc(col), 1)
            c.set_line_width(w * self.P)
            c.stroke()
        self.glow(fn, strength, clip)

    # -- parts
    def ribs(self, path, box, n, col="#8d9499", h=0.008, z=None, along="y", gloss=0.5, dark=0.5, ch=None):
        """Radiator: parallel fins; along = direction in which they follow each other."""
        x0, y0, x1, y1 = box
        self.slab(path, col, h, ch or self.P, z, gloss=gloss)
        d = ((y1 - y0) if along == "y" else (x1 - x0)) / n
        s = [[(x0, y0 + d * (i + 0.5)), (x1, y0 + d * (i + 0.5))] if along == "y" else [(x0 + d * (i + 0.5), y0), (x0 + d * (i + 0.5), y1)] for i in range(n)]
        self.groove(lines(s), d * 0.42, h * 0.6, dark, clip=path)

    def truss(self, x0, y0, x1, y1, w, col="#6d747a", z=0.0, h=0.02, bays=None, t=0.16):
        """Open lattice beam between two points; the gaps stay transparent."""
        L = math.hypot(x1 - x0, y1 - y0)
        n = bays or max(int(L / w), 1)
        with self.at(x0, y0, math.atan2(y1 - y0, x1 - x0) - math.pi / 2):
            a, b = w / 2 * (1 - t), t * w
            d = L / n
            zig = [[(-a, i * d), (a, (i + 1) * d)] for i in range(n)] + [[(a, i * d), (-a, (i + 1) * d)] for i in range(n)]
            self.plate(lines(zig), tint(col, 0.75), h * 0.6, b * 0.3, z=z, stroke=b * 0.7, gloss=0.4)
            self.plate(lines([[(-a, i * d), (a, i * d)] for i in range(n + 1)]), col, h * 0.8, b * 0.3, z=z, stroke=b * 0.8, gloss=0.4)
            self.plate(lines([[(-a, 0), (-a, L)], [(a, 0), (a, L)]]), tint(col, 1.1), h, b * 0.4, z=z, stroke=b, gloss=0.5)

    def pipe(self, pts, w, col="#8a9197", h=None, z=None, gloss=0.5, clip=None):
        self.plate(lines([pts]), col, h or w * 0.8, w * 0.5, z=z, stroke=w, gloss=gloss, cap=cairo.LINE_CAP_ROUND, clip=clip)

    @unstretched
    def barbette(self, x, y, r, col="#7b8288", mount=True, tick=None):
        """Ring on which the game sets a turret."""
        self.slab(circ(x, y, r * 1.30), tint(col, 0.80), r * 0.10, r * 0.12, gloss=0.35)
        self.slab(circ(x, y, r), col, r * 0.22, r * 0.16, gloss=0.5)
        self.groove(circ(x, y, r * 0.76), max(r * 0.09, 0.5 * self.P), r * 0.06, 0.6)
        if r > 5 * self.P:
            n = 12
            self.groove(group(*[circ(x + r * 1.13 * math.cos(i * math.tau / n), y + r * 1.13 * math.sin(i * math.tau / n), r * 0.05) for i in range(n)]),
                        depth=r * 0.03, dark=0.6, stroke=False)
        self.fill(circ(x, y, r * 0.5), tint(col, 0.55), 0.8)
        if tick:
            self.stroke(sector(r * 1.13, r * 1.13, -2.2, -0.94, x, y), tick, r * 0.10, 0.8)
        if mount:
            self.mount(x, y)

    def mount(self, x, y):
        px, py = self.m.transform_point(x, y)
        self.mounts.append((px / (self.S / 2) - 1, py / (self.S / 2) - 1))

    def engine(self, x, y, w, length, style="bell", col="#5d646a", glow="#8fe9ff", z=0.0, strength=0.9):
        """Nozzle that ends at y. style: bell (round, human), petal (ribbed, augmented), slot (flat, synthetic)."""
        r, P = w / 2, self.P
        t = y - length
        if style == "slot":
            body = poly([(x - r, t), (x + r, t), (x + r, y - length * 0.1), (x + r * 0.94, y), (x - r * 0.94, y), (x - r, y - length * 0.1)])
            self.slab(body, col, r * 0.35, min(r * 0.25, length * 0.4), z, gloss=0.6)
            n = max(3, int(length / (3 * P)))
            self.groove(lines([[(x - r, t + length * (i + 0.5) / n * 0.7), (x + r, t + length * (i + 0.5) / n * 0.7)] for i in range(n)]), 0.8 * P, 0.003, 0.5, body)
            lip = rrect(x, y - length * 0.10, w * 0.86, max(length * 0.14, 1.6 * P))
        else:
            k = 0.70 if style == "bell" else 0.92
            body = poly([(x - r * k, t), (x + r * k, t), (x + r * 0.96, y - length * 0.34), (x + r, y), (x - r, y), (x - r * 0.96, y - length * 0.34)])
            self.plate(body, col, r * 0.8, prof=cyl(x, r * 1.03), z=z, gloss=0.7, wear=0.5)

            def heat(c):
                body(c)
                g = cairo.LinearGradient(0, t, 0, y)
                for s, rgba in ((0, (0.05, 0.05, 0.06, 0.45)), (0.4, (0.30, 0.25, 0.22, 0.25)), (0.75, (0.20, 0.22, 0.32, 0.45)), (1, (0.42, 0.33, 0.25, 0.5))):
                    g.add_color_stop_rgba(s, *rgba)
                c.set_source(g)
                c.fill()
            self.paint(heat)
            if style == "petal":
                self.groove(lines([[(x + r * 1.0 * math.sin(a), t), (x + r * 1.02 * math.sin(a), y)] for a in np.linspace(-1.25, 1.25, 7)]), max(w * 0.03, 0.5 * P), r * 0.05, 0.5, body)
            else:
                n = 4
                self.groove(lines([[(x - r, t + length * (0.2 + 0.17 * i)), (x + r, t + length * (0.2 + 0.17 * i))] for i in range(n)]), max(length * 0.04, 0.45 * P), r * 0.05, 0.4, body)
            lip = ell(x, y - length * 0.08, r * 0.86, max(length * 0.10, 0.9 * P))
        self.plate(lip, "#07090c", -r * 0.10, 0, wear=0, gloss=0.1)

        def fire(c):
            c.save()
            lip(c)
            c.clip()
            g = cairo.LinearGradient(x - r, 0, x + r, 0)
            for s, a in ((0, 0.25), (0.5, 1), (1, 0.25)):
                g.add_color_stop_rgba(s, *hexc(glow), a)
            c.set_source(g)
            c.paint()
            c.restore()
        self.glow(fire, strength)
        px, py = self.m.transform_point(x, y - length * 0.08)
        self.nozzles.append((px / (self.S / 2) - 1, py / (self.S / 2) - 1, w * abs(self.m.xx) / (self.S / 2)))

    def runway(self, x, y, w, h, col="#4b5055", light="#7ff0e4", dash="#d9dcd8", lamps=9, n=None):
        """Landing strip: dark deck, centre dashes, thresholds, edge lights. Pixel sizes follow P."""
        P = self.P
        r = rrect(x, y, w, h)
        self.slab(r, col, 0.0015, P, gloss=0.18, wear=0.3)
        self.plating(r, (x - w / 2, y - h / 2, x + w / 2, y + h / 2), w / 4, 1.6, seed=int(abs(x * 991 + y * 37)) % 900, tone=0.10, tilt=0.01, line=0.5, dark=0.3)

        def marks(c):
            c.set_source_rgba(*hexc(dash), 0.75)
            d = max(w * 0.35, 5 * P)
            m = max(int(h / d / 1.9), 2)
            for i in range(m):
                c.rectangle(x - max(w * 0.025, 0.45 * P), y - h / 2 + h * (i + 0.28) / m, max(w * 0.05, 0.9 * P), h / m * 0.5)
            for s in (-1, 1):
                c.rectangle(x + s * w * 0.44 - 0.3 * P, y - h / 2, 0.6 * P, h)
                for j in range(6):
                    c.rectangle(x - w * 0.36 + w * 0.72 * j / 6 + w * 0.02, y + s * (h / 2 - w * 0.28) - w * 0.12, w * 0.07, w * 0.24)
            c.fill()
        self.paint(marks, r)
        m = n or max(int(h / (lamps * P)), 2)
        self.beads([(x + s * w * 0.5, y - h / 2 + h * (i + 0.5) / m) for i in range(m) for s in (-1, 1)], light, 0.55, 0.9)

    @unstretched
    def pad(self, x, y, r, col="#565c62", mark="#d8dbd6", light="#7ff0e4"):
        """Round landing pad."""
        self.slab(circ(x, y, r), col, 0.002, self.P, gloss=0.2, wear=0.4)
        self.stroke(circ(x, y, r * 0.78), mark, max(r * 0.06, 0.6 * self.P), 0.7)
        self.fill(group(circ(x, y, r * 0.14), poly([(x, y - r * 0.62), (x + r * 0.2, y - r * 0.36), (x - r * 0.2, y - r * 0.36)])), mark, 0.7)
        n = 10
        self.beads([(x + r * 0.96 * math.cos(i * math.tau / n), y + r * 0.96 * math.sin(i * math.tau / n)) for i in range(n)], light, 0.5, 0.8)

    def garden(self, x, y, r, rim="#70787d", green="#3f5a47", n=8, ground=True):
        """Park under a glass dome."""
        if ground:
            self.slab(circ(x, y, r * 1.18), rim, 0.03, 0.002)
        self.plate(circ(x, y, r), green, r * 0.8, prof=dome(x, y, r * 1.02), gloss=0.9, wear=0)
        rng = np.random.default_rng(int(abs(x * 7001 + y * 911)) + 5)
        self.paint(lambda c: [(circ(x + r * u, y + r * v, r * w)(c), c.set_source_rgba(*hexc(col), 0.55), c.fill())
                              for u, v, w, col in zip(rng.uniform(-0.8, 0.8, 26), rng.uniform(-0.8, 0.8, 26), rng.uniform(0.06, 0.22, 26), ["#5d7a4c", "#2c4638", "#3c6a72", "#77804f"] * 7)], circ(x, y, r))
        self.groove(lines([[(x, y), (x + r * math.cos(a), y + r * math.sin(a))] for a in np.arange(n) * math.tau / n]), 0.6 * self.P, 0.0005, 0.4, circ(x, y, r))
        self.groove(circ(x, y, r * 0.55), 0.6 * self.P, 0.0005, 0.4)

    @unstretched
    def dish(self, x, y, r, col="#c3c8ca", rot=0.0):
        self.plate(circ(x, y, r), col, -r * 0.45, prof=dome(x, y, r), gloss=0.4)
        self.plate(ring(x, y, r, r * 0.90), tint(col, 1.05), r * 0.5, 0)
        self.groove(circ(x, y, r * 0.55), 0.5 * self.P, 0.001, 0.3)
        self.plate(lines([[(x, y), (x + r * 0.9 * math.cos(rot + a), y + r * 0.9 * math.sin(rot + a))] for a in (0.4, 2.5, 4.6)]), "#4c545b", r * 0.25, 0, stroke=max(r * 0.08, 0.6 * self.P))
        self.plate(circ(x, y, r * 0.16), "#3c444b", r * 0.5, r * 0.1)

    def glass(self, path, box, tint_="#0c1a22", sky="#a9d3df", h=0.03, frames=(), frame="#454d54", rim=1.2, warm=None):
        """Cockpit glass: near black, one hard reflection of the light and a thin frame."""
        x0, y0, x1, y1 = box
        cx, cy, rx, ry = (x0 + x1) / 2, (y0 + y1) / 2, (x1 - x0) / 2, (y1 - y0) / 2
        self.plate(path, frame, 0.006, rim * self.P, stroke=rim * 2 * self.P, gloss=0.6, cap=cairo.LINE_CAP_ROUND)
        self.plate(path, tint_, h, prof=dome(cx, cy, rx * 1.15, ry * 1.15), gloss=1.0, wear=0)

        def refl(c):
            c.save()
            path(c)
            c.clip()
            g = cairo.LinearGradient(x0, y0, x0 + rx * 1.7, y0 + ry * 1.1)
            for s, a in ((0, 0.75), (0.30, 0.42), (0.46, 0.20), (0.50, 0.03), (0.72, 0.0), (0.76, 0.12), (0.88, 0.05), (0.9, 0.0)):
                g.add_color_stop_rgba(s, *hexc(sky), a)
            c.set_source(g)
            c.paint()
            if warm:
                g = cairo.RadialGradient(cx, y1 - ry * 0.4, 0, cx, y1 - ry * 0.4, max(rx, ry * 0.8))
                g.add_color_stop_rgba(0, *hexc(warm), 0.55)
                g.add_color_stop_rgba(1, *hexc(warm), 0)
                c.set_source(g)
                c.paint()
            for w, col, d in ((rim * 1.5, tint(frame, 0.55), 0), (rim * 0.6, tint(frame, 1.7), -0.25)):
                c.set_line_width(w * self.P)
                c.set_source_rgb(*col)
                c.save()
                c.translate(d * self.P, d * self.P)
                lines(frames)(c)
                c.restore()
                c.stroke()
            c.restore()
        self.overlay(refl)

    @unstretched
    def stamp(self, name, x, y, length, rot=0.0, z=None, h=0.006):
        """A finished smaller ship, docked. length in local units. It becomes part of the relief, so it casts a shadow."""
        if name not in SHIPYARD:
            SHIPYARD[name] = cairo.ImageSurface.create_from_png(os.path.join(OUT, name + ".png"))
        src = SHIPYARD[name]
        n = src.get_width()

        def fn(c):
            c.save()
            c.translate(x, y)
            c.rotate(rot)
            c.scale(length / n, length / n)
            c.set_source_surface(src, -n / 2, -n / 2)
            c.get_source().set_filter(cairo.FILTER_BEST)
            c.paint()
            c.restore()
        s, c = None, None
        e = self._ext(circ(x, y, length * 0.72))
        b = self._slices(e)
        if b is None:
            return
        s, c = self._local(b)
        fn(c)
        rgb, al = self._straight(self._get(s).astype(np.float32) / 255)
        M = al[..., 0]
        self.C[b] = self.C[b] * (1 - al) + rgb * 1.05 * al
        f = self.scale()
        self.H[b] = self.H[b] * (1 - M) + ((self.H[b].max() if z is None else z * f) + h * f) * M
        self.G[b] = self.G[b] * (1 - M) + 0.15 * M
        self.W[b] *= 1 - M
        self.E[b] *= 1 - al
        self.TX[b] *= 1 - M
        self.TY[b] *= 1 - M
        self.A[b] = np.maximum(self.A[b], M + self.A[b] * (1 - M))

    # -- light
    def render(self, wear=0.5, grime=0.3, exposure=1.0, bare="#a4a9ac", soot="#17130f", ambient=0.27, sun=0.66, streak=1.0, sharpen=0.35, form=0.8, contrast=1.0):
        """Relief to picture. sun = height of the light (1 = straight above gives short shadows)."""
        full = self.A > 0.004
        pad = int(self.S * 0.02)
        b = self.bbox(full, pad)
        A, H = self.A[b], self.H[b]
        ss, u, S = self.ss, self.S / 2, self.S
        h, w = H.shape
        sm = lambda r: soft(H, r)
        big = fbm(S, S, S / 7, self.seed + 11, 4, (0.45, 2.6))[b].astype(np.float32)
        fine = fbm(S, S, S / 60, self.seed + 12, 4, (0.7, 1.6))[b].astype(np.float32)
        W = self.W[b]
        C = self.C[b]
        # dirt collects in the low places and is drawn aft
        near = sm(1.6 * ss)
        curv = (H - near) * u / ss
        low = np.clip(-curv * 0.9, 0, 1) * A
        if streak:
            run, sh = low.copy(), 1
            while sh < S * 0.035:
                down = np.zeros_like(run)
                down[sh:] = run[:-sh]
                run = np.maximum(run * 0.98, down * 0.90)
                sh *= 2
            low = np.maximum(low, blur(run, ss * 0.6, 1) * streak * (0.35 + 0.9 * big))
        dirt = np.clip(grime * (0.75 * smoothstep(0.42, 0.72, big) + 0.95 * np.clip(low, 0, 1)), 0, 0.9) * W
        C = C * (1 - dirt[..., None]) + C * (to_linear(hexc(soot)) + 0.18) * dirt[..., None]
        C = C * (0.90 + 0.20 * fine)[..., None]
        # paint worn off the ridges
        chip = smoothstep(0.12, 0.60, curv) * smoothstep(0.54 - 0.10 * wear, 0.64, fine) * W * wear * 0.6
        C = C * (1 - chip[..., None]) + to_linear(hexc(bare)) * chip[..., None]
        G = np.clip(self.G[b] * (0.75 + 0.5 * fine) * (1 - 0.5 * dirt), 0.03, 1)
        # normals: relief, broad volume, tilt of each plate
        vol = soft(H, S / 45) * form
        gy, gx = np.gradient((H + vol) * u)
        gx = (gx + self.TX[b]).astype(np.float32)
        gy = (gy + self.TY[b]).astype(np.float32)
        inv = 1 / np.sqrt(gx * gx + gy * gy + 1)
        nx, ny, nz = -gx * inv, -gy * inv, inv
        L = np.array([-0.52, -0.60, sun], np.float32)
        L /= np.linalg.norm(L)
        diff = np.clip(nx * L[0] + ny * L[1] + nz * L[2], 0, 1)
        half = L + np.array([0, 0, 1], np.float32)
        half /= np.linalg.norm(half)
        nh = np.clip(nx * half[0] + ny * half[1] + nz * half[2], 0, 1)
        spec = G * nh ** (6 + 90 * G * G) * (0.25 + 1.1 * G)
        fill = np.clip(nx * 0.6 + ny * 0.62 + nz * 0.3, 0, 1)
        ao = np.ones_like(H)
        for r, k in ((1.2 * ss, 0.10 * u / ss), (4 * ss, 0.045 * u / ss), (S / 28, 5.0)):
            ao *= 1 - np.clip((sm(r) - H) * k, 0, 0.55)
        # soft shadow: walk toward the light
        d = L[:2] / np.hypot(*L[:2])
        slope = float(L[2] / np.hypot(*L[:2]))
        sh = np.zeros_like(H)
        far = min(float(H.max() - H.min()) * u / slope * 1.1, S * 0.2)
        t = 1.5
        while t < far:
            dx, dy = -int(round(d[0] * t)), -int(round(d[1] * t))
            if dy < h and dx < w:
                p = np.clip((H[:h - dy, :w - dx] - H[dy:, dx:] - t / u * slope) / (0.6 * ss / u + t / u * 0.22), 0, 1)
                np.maximum(sh[dy:, dx:], p, out=sh[dy:, dx:])
            t = t * 1.09 + 0.6
        sh = np.clip(blur(sh, max(ss * 0.35, 1), 1), 0, 1).astype(np.float32)
        lit = 1 - 0.90 * sh
        y, x = np.mgrid[b[0].start:b[0].stop, b[1].start:b[1].stop].astype(np.float32) / u - 1
        fall = 1.04 - 0.07 * (x + y)
        key = np.array([1.0, 0.972, 0.93], np.float32) * 1.27
        amb = np.array([0.80, 0.92, 1.10], np.float32) * ambient
        back = np.array([0.50, 0.70, 1.0], np.float32) * 0.10
        out = C * ((diff * lit * fall)[..., None] * key + (ao * (0.6 + 0.4 * nz))[..., None] * amb + (fill * ao)[..., None] * back)
        out += (spec * lit * fall)[..., None] * np.array([1.0, 0.98, 0.95], np.float32) * 0.55
        # lamps light their surroundings
        E = self.E[b]
        if E.any():
            spill = np.stack([soft(E[..., i], 3.5 * ss) for i in range(3)], -1)
            out += (C * 2.2 + 0.05) * spill
        out = out * exposure + E
        if contrast != 1.0:
            out = 0.18 * (np.maximum(out, 0) / 0.18) ** contrast
        out = np.where(out > 0.70, 0.70 + 0.30 * np.tanh((out - 0.70) / 0.30), out)
        for m, fn in self.over:
            old, self.m = self.m, m
            a, q = self._drawn(fn)
            self.m = old
            if q is None:
                continue
            y0, y1 = max(q[0].start, b[0].start), min(q[0].stop, b[0].stop)
            x0, x1 = max(q[1].start, b[1].start), min(q[1].stop, b[1].stop)
            rgb, al = self._straight(a[y0 - q[0].start:y1 - q[0].start, x0 - q[1].start:x1 - q[1].start])
            s = (slice(y0 - b[0].start, y1 - b[0].start), slice(x0 - b[1].start, x1 - b[1].start))
            out[s] = out[s] * (1 - al) + rgb * al
        lin = np.zeros((S, S, 3), np.float32)
        lin[b] = out
        img = reduce(lin, self.A, ss)
        if sharpen:
            a = img[..., 3].astype(np.float32) / 255
            rgb = img[..., :3].astype(np.float32)
            wa = np.maximum(blur(a, 1, 1), 1e-3)
            sof = np.stack([blur(rgb[..., i] * a, 1, 1) / wa for i in range(3)], -1)
            rgb = np.where((a > 0.5)[..., None], np.clip(rgb + (rgb - sof) * sharpen, 0, 255), rgb)
            img = np.concatenate([(rgb + 0.5).astype(np.uint8), img[..., 3:]], -1)
        return img


def forge(draw, size, ss, seed, **render):
    """Measure the drawing, scale it so that its LENGTH fills the canvas up to a 2 px margin, centre it, render it."""
    fit = (0.8, 0.0, 0.0)
    probe = Forge(256, 2, fit, seed, px=size)
    draw(probe)
    b = Kit.bbox(probe.A > 0.10)
    u = probe.S / 2
    y0, y1, x0, x1 = [(v / u - 1) / 0.8 for v in (b[0].start, b[0].stop, b[1].start, b[1].stop)]
    f = 2 * (1 - 5.0 / size) / (y1 - y0)
    k = Forge(size, ss, (f, -f * (x0 + x1) / 2, -f * (y0 + y1) / 2), seed)
    draw(k)
    # the probe is coarse: correct what is left, so that the margin is exact
    b = Kit.bbox(k.A > 0.03)
    s, e = b[0].start / ss, b[0].stop / ss
    if not (2.0 <= s <= 3.2 and 2.0 <= size - e <= 3.2):
        g = f * (size - 5.0) / (e - s)
        mid = ((s + e) / size - 1 - k.fit[2]) / f
        k = Forge(size, ss, (g, k.fit[1] * g / f, -g * mid), seed)
        draw(k)
    return k, k.render(**render)
