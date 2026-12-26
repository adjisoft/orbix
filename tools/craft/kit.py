"""Small deferred renderer for Orbix craft.

Cairo draws every shape (masks, paint, panel lines, lamps). Numpy keeps a height
map built from those masks and turns it into light: bevels, ambient occlusion,
soft cast shadows and worn edges. Light comes from the upper left.

Units: the canvas spans -1..1, y down. Heights use the same unit.
"""
import math
import os
import struct
import zlib
from contextlib import contextmanager

import cairo
import numpy as np

OUT = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../assets/src/craft"))


# ---------------------------------------------------------------- colour, files
def to_linear(v):
    v = np.asarray(v, np.float32)
    return np.where(v <= 0.04045, v / 12.92, ((v + 0.055) / 1.055) ** 2.4)


def to_srgb(v):
    v = np.clip(v, 0, 1)
    return np.where(v <= 0.0031308, v * 12.92, 1.055 * v ** (1 / 2.4) - 0.055)


def hexc(c):
    if isinstance(c, str):
        c = c.lstrip("#")
        return tuple(int(c[i:i + 2], 16) / 255 for i in (0, 2, 4))
    return tuple(c)


def write_png(path, rgba):
    """Straight-alpha 8-bit RGBA, uint8 array h*w*4."""
    h, w, _ = rgba.shape
    raw = np.zeros((h, w * 4 + 1), np.uint8)
    rows = rgba.reshape(h, w * 4)
    raw[:, 0] = 1  # "sub" filter
    raw[:, 1:] = rows
    raw[:, 5:] = rows[:, 4:] - rows[:, :-4]

    def chunk(tag, data):
        return struct.pack(">I", len(data)) + tag + data + struct.pack(">I", zlib.crc32(tag + data))
    with open(path, "wb") as f:
        f.write(b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", w, h, 8, 6, 0, 0, 0))
                + chunk(b"sRGB", b"\0") + chunk(b"IDAT", zlib.compress(raw.tobytes(), 9)) + chunk(b"IEND", b""))


def blur(a, r, passes=3):
    """Box blur, repeated; r in pixels. Edges are padded with zero."""
    r = int(round(r))
    if r < 1:
        return a
    a = a.astype(np.float64)
    n = 2 * r + 1
    for _ in range(passes):
        for ax in (0, 1):
            pad = [(0, 0), (0, 0)]
            pad[ax] = (r + 1, r)
            c = np.cumsum(np.pad(a, pad), axis=ax)
            a = (c[n:] - c[:-n] if ax == 0 else c[:, n:] - c[:, :-n]) / n
    return a


def smoothstep(a, b, x):
    t = np.clip((x - a) / (b - a), 0, 1)
    return t * t * (3 - 2 * t)


def fbm(h, w, cell, seed, octaves=4, stretch=(1, 1)):
    """Value noise in 0..1. cell = size in pixels of the largest feature."""
    rng = np.random.default_rng(seed)
    out = np.zeros((h, w), np.float32)
    amp, tot = 1.0, 0.0
    for o in range(octaves):
        cx, cy = max(cell * stretch[0] / 2 ** o, 1), max(cell * stretch[1] / 2 ** o, 1)
        g = rng.random((int(h / cy) + 3, int(w / cx) + 3)).astype(np.float32)
        y, x = np.arange(h) / cy, np.arange(w) / cx
        yi, xi = y.astype(int), x.astype(int)
        fy, fx = (y - yi)[:, None], (x - xi)[None]
        fy, fx = fy * fy * (3 - 2 * fy), fx * fx * (3 - 2 * fx)
        a = g[np.ix_(yi, xi)] * (1 - fx) + g[np.ix_(yi, xi + 1)] * fx
        b = g[np.ix_(yi + 1, xi)] * (1 - fx) + g[np.ix_(yi + 1, xi + 1)] * fx
        out += amp * (a * (1 - fy) + b * fy)
        tot += amp
        amp *= 0.5
    return out / tot


# ---------------------------------------------------------------- paths
def poly(pts, r=0.0):
    """Closed polygon with rounded corners; a point may carry its own radius."""
    def draw(c):
        n = len(pts)
        for i in range(n):
            p, a, b = pts[i], pts[i - 1], pts[(i + 1) % n]
            rad = p[2] if len(p) > 2 else r
            la = math.hypot(a[0] - p[0], a[1] - p[1])
            lb = math.hypot(b[0] - p[0], b[1] - p[1])
            t = min(rad, la * 0.5, lb * 0.5)
            q0 = (p[0] + (a[0] - p[0]) / la * t, p[1] + (a[1] - p[1]) / la * t)
            q1 = (p[0] + (b[0] - p[0]) / lb * t, p[1] + (b[1] - p[1]) / lb * t)
            (c.line_to if i else c.move_to)(*q0)
            if t:
                k = 0.55
                c.curve_to(q0[0] + (p[0] - q0[0]) * k, q0[1] + (p[1] - q0[1]) * k,
                           q1[0] + (p[0] - q1[0]) * k, q1[1] + (p[1] - q1[1]) * k, *q1)
        c.close_path()
    return draw


def mirror_pts(pts):
    left = [(-p[0],) + tuple(p[1:]) for p in reversed(pts) if abs(p[0]) > 1e-9]
    return list(pts) + left


def sym(pts, r=0.0):
    return poly(mirror_pts(pts), r)


def smooth(pts, tension=1.0, closed=True):
    """Catmull-Rom spline through the points."""
    def draw(c):
        n = len(pts)
        g = (lambda i: pts[i % n]) if closed else (lambda i: pts[max(0, min(n - 1, i))])
        c.move_to(*g(0)[:2])
        for i in range(n if closed else n - 1):
            p0, p1, p2, p3 = g(i - 1), g(i), g(i + 1), g(i + 2)
            k = tension / 6
            c.curve_to(p1[0] + (p2[0] - p0[0]) * k, p1[1] + (p2[1] - p0[1]) * k,
                       p2[0] - (p3[0] - p1[0]) * k, p2[1] - (p3[1] - p1[1]) * k, p2[0], p2[1])
        if closed:
            c.close_path()
    return draw


def symsmooth(pts, tension=1.0):
    return smooth(mirror_pts(pts), tension)


def rrect(x, y, w, h, r=0.0):
    """Centre based."""
    a, b = w / 2, h / 2
    return poly([(x - a, y - b), (x + a, y - b), (x + a, y + b), (x - a, y + b)], r)


def circ(x, y, r):
    def draw(c):
        c.new_sub_path()
        c.arc(x, y, r, 0, math.tau)
        c.close_path()
    return draw


def ngon(x, y, r, n, rot=0.0, cr=0.0):
    return poly([(x + r * math.cos(rot + i * math.tau / n), y + r * math.sin(rot + i * math.tau / n)) for i in range(n)], cr)


def ring(x, y, r1, r0):
    def draw(c):
        c.new_sub_path()
        c.arc(x, y, r1, 0, math.tau)
        c.close_path()
        c.new_sub_path()
        c.arc_negative(x, y, r0, math.tau, 0)
        c.close_path()
    return draw


def sector(r0, r1, a0, a1, x=0, y=0):
    def draw(c):
        c.new_sub_path()
        c.arc(x, y, r1, a0, a1)
        c.arc_negative(x, y, r0, a1, a0)
        c.close_path()
    return draw


def lines(segs):
    def draw(c):
        for s in segs:
            c.move_to(*s[0])
            for p in s[1:]:
                c.line_to(*p)
    return draw


def group(*paths):
    def draw(c):
        for p in paths:
            p(c)
    return draw


# ---------------------------------------------------------------- profiles
def cyl(x0, hw, flat=0.0):
    """Tube along local y."""
    return lambda X, Y: np.sqrt(np.clip(1 - np.clip((np.abs(X - x0) / hw - flat) / (1 - flat), 0, 1) ** 2, 0, 1))


def dome(x0, y0, rx, ry=None):
    ry = ry or rx
    return lambda X, Y: np.sqrt(np.clip(1 - ((X - x0) / rx) ** 2 - ((Y - y0) / ry) ** 2, 0, 1))


def torus(r, hw, flat=0.0):
    return lambda X, Y: np.sqrt(np.clip(1 - np.clip((np.abs(np.hypot(X, Y) - r) / hw - flat) / (1 - flat), 0, 1) ** 2, 0, 1))


# ---------------------------------------------------------------- the canvas
class Kit:
    def __init__(self, size, ss=4, fit=(1.0, 0.0, 0.0), seed=1):
        self.size, self.ss = size, ss
        self.S = S = size * ss
        self.fit = fit
        k = S / 2
        self.base = cairo.Matrix(k * fit[0], 0, 0, k * fit[0], k * (1 + fit[1]), k * (1 + fit[2]))
        self.m = self.base
        self.rng = np.random.default_rng(seed)
        self.seed = seed
        self.H = np.zeros((S, S), np.float32)
        self.A = np.zeros((S, S), np.float32)
        self.C = np.zeros((S, S, 3), np.float32)
        self.G = np.full((S, S), 0.25, np.float32)  # gloss 0..1
        self.W = np.ones((S, S), np.float32)        # how much the surface may wear
        self.E = np.zeros((S, S, 3), np.float32)    # light emitted
        self.over = []                              # drawn after lighting
        self.nozzles = []

    # -- transforms
    @contextmanager
    def at(self, x=0, y=0, rot=0.0, sx=1.0, sy=None):
        old = self.m
        t = cairo.Matrix()
        t.translate(x, y)
        t.rotate(rot)
        t.scale(sx, sy if sy is not None else abs(sx))
        self.m = t * old
        try:
            yield
        finally:
            self.m = old

    def both(self, fn):
        """Draw on the right, then mirrored on the left with the same random numbers."""
        st = self.rng.bit_generator.state
        fn()
        self.rng.bit_generator.state = st
        with self.at(sx=-1):
            fn()

    def scale(self):
        m = self.m
        return math.sqrt(abs(m.xx * m.yy - m.xy * m.yx)) / (self.S / 2)

    def px(self, v):
        return v * self.scale() * self.S / 2

    def surf(self, fmt=cairo.FORMAT_ARGB32):
        s = cairo.ImageSurface(fmt, self.S, self.S)
        c = cairo.Context(s)
        c.set_matrix(self.m)
        c.set_line_cap(cairo.LINE_CAP_BUTT)
        c.set_line_join(cairo.LINE_JOIN_MITER)
        return s, c

    def arr(self, s):
        s.flush()
        a = np.frombuffer(s.get_data(), np.uint8)
        if s.get_format() == cairo.FORMAT_A8:
            return a.reshape(self.S, s.get_stride())[:, :self.S]
        return a.reshape(self.S, self.S, 4)

    @staticmethod
    def bbox(a, pad=0):
        ys = np.flatnonzero(a.any(axis=1))
        if not len(ys):
            return None
        xs = np.flatnonzero(a.any(axis=0))
        n = a.shape[0]
        return slice(max(ys[0] - pad, 0), min(ys[-1] + pad + 1, n)), slice(max(xs[0] - pad, 0), min(xs[-1] + pad + 1, n))

    def mask(self, path, stroke=None, clip=None, cap=None):
        s, c = self.surf(cairo.FORMAT_A8)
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
        a = self.arr(s)
        b = self.bbox(a, 2)
        return (None, None) if b is None else (a[b].astype(np.float32) / 255, b)

    def coords(self, b):
        inv = cairo.Matrix(*self.m)
        inv.invert()
        y, x = np.mgrid[b[0].start:b[0].stop, b[1].start:b[1].stop].astype(np.float32) + 0.5
        return x * inv.xx + y * inv.xy + inv.x0, x * inv.yx + y * inv.yy + inv.y0

    # -- surfaces
    def plate(self, path, col=None, h=0.02, bevel=0.015, z=None, prof=None, gloss=0.3, wear=1.0,
              vary=0.03, stroke=None, clip=None, cap=None):
        """A solid piece. z=None lays it on whatever is there, a number puts it at that height."""
        M, b = self.mask(path, stroke, clip, cap)
        if M is None:
            return
        f = self.scale()
        if prof is not None:
            p = prof(*self.coords(b)).astype(np.float32)
        elif bevel:
            r = max(self.px(bevel) / 2.2, 1)
            pad = int(3 * r) + 2
            p = blur(np.pad(M, pad), r, 2)[pad:-pad, pad:-pad]
            p = np.clip((p - 0.5) * 2, 0, 1).astype(np.float32)
        else:
            p = 1.0
        H = self.H[b]
        self.H[b] = H * (1 - M) + ((H if z is None else z * self.fit[0]) + h * f * p) * M
        if col is not None:
            c = to_linear(hexc(col)) * (1 + (self.rng.random() - 0.5) * 2 * vary)
            self.C[b] = self.C[b] * (1 - M[..., None]) + c * M[..., None]
            self.G[b] = self.G[b] * (1 - M) + gloss * M
            self.W[b] = self.W[b] * (1 - M) + wear * M
        self.A[b] = np.maximum(self.A[b], M + self.A[b] * (1 - M))

    def groove(self, path, width=0.008, depth=0.004, dark=0.45, clip=None, stroke=True):
        M, b = self.mask(path, width if stroke else None, clip)
        if M is None:
            return
        self.H[b] -= depth * self.scale() * M
        self.C[b] *= 1 - dark * M[..., None]

    def paint(self, fn, clip=None, gloss=None):
        """fn(ctx) paints sRGB colour on the surface without changing its shape."""
        s, c = self.surf()
        if clip:
            clip(c)
            c.clip()
        fn(c)
        a = self.arr(s)
        b = self.bbox(a[..., 3])
        if b is None:
            return
        a = a[b].astype(np.float32) / 255
        al = a[..., 3:]
        rgb = to_linear(np.where(al > 0, a[..., 2::-1] / np.maximum(al, 1 / 255), 0))
        self.C[b] = self.C[b] * (1 - al) + rgb * al
        if gloss is not None:
            self.G[b] = self.G[b] * (1 - al[..., 0]) + gloss * al[..., 0]

    def fill(self, path, col, alpha=1.0, clip=None):
        self.paint(lambda c: (path(c), c.set_source_rgba(*hexc(col), alpha), c.fill()), clip)

    def stroke(self, path, col, width, alpha=1.0, clip=None):
        self.paint(lambda c: (path(c), c.set_source_rgba(*hexc(col), alpha), c.set_line_width(width), c.stroke()), clip)

    def glow(self, fn, strength=1.0):
        """fn(ctx) paints light that ignores shading."""
        s, c = self.surf()
        fn(c)
        a = self.arr(s)
        b = self.bbox(a[..., 3])
        if b is None:
            return
        a = a[b].astype(np.float32) / 255
        al = a[..., 3:]
        rgb = to_linear(np.where(al > 0, a[..., 2::-1] / np.maximum(al, 1 / 255), 0))
        self.E[b] += rgb * al * strength

    def overlay(self, fn):
        """Painted over the finished lighting (glass reflections)."""
        self.over.append((self.m, fn))

    # -- parts
    def panels(self, clip, box, cell=0.16, seed=0, tint=0.10, width=0.007, depth=0.003, dark=0.38, mirror=False,
               rivets=0.0):
        """Irregular hull plating inside a clip path."""
        rng = np.random.default_rng(self.seed * 1000 + seed)
        rects = []

        def split(x0, y0, x1, y1, d):
            w, h = x1 - x0, y1 - y0
            if max(w, h) < cell * (0.8 + rng.random() * 0.9) or d > 8:
                rects.append((x0, y0, x1, y1))
            elif w > h * (0.8 + rng.random() * 0.4):
                m = x0 + w * rng.uniform(0.33, 0.67)
                split(x0, y0, m, y1, d + 1)
                split(m, y0, x1, y1, d + 1)
            else:
                m = y0 + h * rng.uniform(0.33, 0.67)
                split(x0, y0, x1, m, d + 1)
                split(x0, m, x1, y1, d + 1)
        split(*box, 0)
        tones = [rng.uniform(-1, 1) for _ in rects]
        riv = [rng.random() < rivets for _ in rects]

        def one():
            def tones_fn(c):
                for (x0, y0, x1, y1), t in zip(rects, tones):
                    c.rectangle(x0, y0, x1 - x0, y1 - y0)
                    c.set_source_rgba(*((1, 1, 1) if t > 0 else (0, 0, 0)), t * tint * 0.4 if t > 0 else -t * tint * 1.5)
                    c.fill()
            self.paint(tones_fn, clip)
            self.groove(lines([[(x0, y0), (x1, y0)] for x0, y0, x1, y1 in rects]
                              + [[(x0, y0), (x0, y1)] for x0, y0, x1, y1 in rects]), width, depth, dark, clip)
            dots = []
            g = width * 1.6
            for (x0, y0, x1, y1), on in zip(rects, riv):
                if on:
                    n = max(int((y1 - y0) / (width * 3.4)), 2)
                    for i in range(n):
                        yy = y0 + g + (y1 - y0 - 2 * g) * i / (n - 1)
                        dots += [circ(x0 + g, yy, width * 0.42), circ(x1 - g, yy, width * 0.42)]
            if dots:
                self.groove(group(*dots), depth=depth * 0.6, dark=dark * 0.8, clip=clip, stroke=False)
        if mirror:
            self.both(one)
        else:
            one()

    def vent(self, x, y, w, h, n=5, rot=0.0, col="#14181d", rim="#5b636b"):
        """Recess with slats running across local x."""
        with self.at(x, y, rot):
            t = min(w, h) * 0.10
            self.plate(rrect(0, 0, w + 2.6 * t, h + 2.6 * t, t * 1.5), rim, 0.008, t, gloss=0.4)
            self.plate(rrect(0, 0, w, h, t), col, -0.022, 0.004, gloss=0.1, wear=0)
            p = h / n
            for i in range(n):
                self.plate(rrect(0, -h / 2 + p * (i + 0.42), w * 0.97, p * 0.42), "#4a525b", 0.017, p * 0.3, gloss=0.4, wear=0.3)

    def radiator(self, path, box, n=8, col="#c9ced2", h=0.012, z=None, fins="y", dark="#8b939a"):
        """Ribbed heat panel; box is the extent of the ribs."""
        self.plate(path, col, h, 0.008, z=z, gloss=0.5)
        x0, y0, x1, y1 = box
        segs = []
        for i in range(1, n):
            if fins == "y":
                yy = y0 + (y1 - y0) * i / n
                segs.append([(x0, yy), (x1, yy)])
            else:
                xx = x0 + (x1 - x0) * i / n
                segs.append([(xx, y0), (xx, y1)])
        step = ((y1 - y0) if fins == "y" else (x1 - x0)) / n
        self.groove(lines(segs), step * 0.32, 0.005, 0.5, clip=path)

    def rcs(self, x, y, rot=0.0, s=0.03):
        """Thruster quad: block with two small dark nozzles."""
        with self.at(x, y, rot, s):
            self.plate(rrect(0, 0, 2.0, 1.5, 0.35), "#8d959c", 0.5, 0.35, gloss=0.5)
            for sx in (-0.5, 0.5):
                self.plate(circ(sx, 0, 0.38), "#c4c9cc", 0.12, 0.12)
                self.plate(circ(sx, 0, 0.25), "#0a0c0f", -0.3, 0.05, wear=0)

    def nozzle(self, x, y, w, length, z=0.0, col="#6b7278", glow="#7fd0ff"):
        """Engine bell pointing down, exit at y. Recorded for engines.json."""
        r = w / 2
        t = y - length
        bell = poly([(x - r * 0.62, t), (x + r * 0.62, t), (x + r * 0.93, y - length * 0.35), (x + r, y), (x - r, y),
                     (x - r * 0.93, y - length * 0.35)])
        self.plate(rrect(x, t, w * 0.86, length * 0.34, 0.006), "#3c4349", r * 0.5, prof=cyl(x, r * 0.88), z=z, gloss=0.4)
        self.plate(bell, col, r * 0.85, prof=cyl(x, r * 1.02), z=z, gloss=0.75, wear=0.4)
        self.paint(lambda c: (bell(c), _heat(c, t, y), c.fill()))
        self.groove(lines([[(x - r, yy), (x + r, yy)] for yy in np.linspace(t + length * 0.2, y - length * 0.22, 4)]),
                    length * 0.05, 0.006, 0.4, clip=bell)
        lip = _ell(x, y - length * 0.06, r * 0.98, length * 0.13)
        self.plate(lip, "#a7a29b", 0.006, 0.005, gloss=0.8)
        self.plate(_ell(x, y - length * 0.05, r * 0.80, length * 0.085), "#0c0e12", -0.02, 0.003, wear=0, gloss=0.1)
        self.glow(lambda c: (_ell(x, y - length * 0.045, r * 0.55, length * 0.05)(c), c.set_source_rgba(*hexc(glow), 0.8), c.fill()), 0.8)
        px, py = self.m.transform_point(x, y)
        k = self.S / 2
        self.nozzles.append((px / k - 1, py / k - 1, w * self.scale()))

    def canopy(self, path, box, frames=(), frame_col="#59626b", tint="#0d2430", h=0.05, rim=0.022, sky="#9fd8ea"):
        """Cockpit glass with a frame, a bright sky reflection and a dim warm interior."""
        x0, y0, x1, y1 = box
        cx, cy, rx, ry = (x0 + x1) / 2, (y0 + y1) / 2, (x1 - x0) / 2, (y1 - y0) / 2
        self.plate(path, frame_col, 0.012, rim * 0.5, stroke=rim * 2, gloss=0.5, cap=cairo.LINE_CAP_ROUND)
        self.plate(path, tint, h, prof=dome(cx, cy, rx * 1.12, ry * 1.12), gloss=1.0, wear=0)

        def refl(c):
            c.save()
            path(c)
            c.clip()
            g = cairo.LinearGradient(x0, y0, x0 + (x1 - x0) * 0.9, y0 + (y1 - y0) * 0.75)
            g.add_color_stop_rgba(0, *hexc(sky), 0.85)
            g.add_color_stop_rgba(0.33, *hexc(sky), 0.28)
            g.add_color_stop_rgba(0.36, *hexc(sky), 0.04)
            g.add_color_stop_rgba(0.62, *hexc(sky), 0.0)
            g.add_color_stop_rgba(0.64, *hexc(sky), 0.16)
            g.add_color_stop_rgba(0.72, *hexc(sky), 0.10)
            g.add_color_stop_rgba(0.73, *hexc(sky), 0.0)
            c.set_source(g)
            c.paint()
            g = cairo.RadialGradient(cx + rx * 0.2, y1, 0, cx, y1, ry * 1.1)
            g.add_color_stop_rgba(0, 1.0, 0.62, 0.25, 0.08)
            g.add_color_stop_rgba(1, 1.0, 0.62, 0.25, 0)
            c.set_source(g)
            c.paint()
            c.restore()
        self.overlay(refl)
        if frames:
            f = lines(frames)

            def bars(c):
                c.save()
                path(c)
                c.clip()
                for dx, col, w in ((0, hexc("#2a3138"), rim * 0.75), (-rim * 0.12, hexc("#8d98a1"), rim * 0.35)):
                    c.save()
                    c.translate(dx, dx)
                    f(c)
                    c.restore()
                    c.set_source_rgb(*col)
                    c.set_line_width(w)
                    c.stroke()
                c.restore()
            self.overlay(bars)

    def lamp(self, x, y, r, col, halo=3.2, strength=1.0):
        self.plate(circ(x, y, r * 1.35), "#30363c", 0.004, 0.003, wear=0)

        def fn(c):
            g = cairo.RadialGradient(x, y, 0, x, y, r * halo)
            g.add_color_stop_rgba(0, *hexc(col), 0.75)
            g.add_color_stop_rgba(0.25, *hexc(col), 0.35)
            g.add_color_stop_rgba(1, *hexc(col), 0)
            c.set_source(g)
            c.arc(x, y, r * halo, 0, math.tau)
            c.fill()
            c.set_source_rgb(*hexc(col))
            c.arc(x, y, r, 0, math.tau)
            c.fill()
            c.set_source_rgb(1, 1, 1)
            c.arc(x, y, r * 0.5, 0, math.tau)
            c.fill()
        self.glow(fn, strength)

    # -- light
    def render(self, wear=0.5, grime=0.25, exposure=1.0, bare="#aab0b4", streak=(0.5, 2.5), ambient=0.34):
        S = self.S
        A, H = self.A, self.H
        u = S / 2
        n1 = fbm(S, S, S / 9, self.seed + 11, 5, streak)
        n2 = fbm(S, S, S / 40, self.seed + 12, 4)
        C = self.C * (1 - grime * smoothstep(0.40, 0.68, n1)[..., None] * self.W[..., None])
        C *= (0.93 + 0.14 * n2)[..., None]
        # worn edges: convex places show bare metal
        curv = (H - blur(H, S / 420, 2)) * u
        hi = smoothstep(0.5, 2.6, curv) * smoothstep(0.42, 0.62, n2) * self.W * wear
        C = C * (1 - hi[..., None]) + to_linear(hexc(bare)) * hi[..., None]
        dirt = smoothstep(0.4, 3.0, -curv) * self.W
        C *= (1 - 0.35 * dirt)[..., None]
        # normals
        form = blur(H, S / 45, 2) * A  # broad volume, so large parts do not read flat
        gy, gx = np.gradient((H.astype(np.float64) + 1.1 * form) * u)
        inv = 1 / np.sqrt(gx * gx + gy * gy + 1)
        nx, ny, nz = -gx * inv, -gy * inv, inv
        L = np.array([-0.50, -0.60, 0.72])
        L /= np.linalg.norm(L)
        diff = np.clip(nx * L[0] + ny * L[1] + nz * L[2], 0, 1)
        half = L + np.array([0, 0, 1])
        half /= np.linalg.norm(half)
        nh = np.clip(nx * half[0] + ny * half[1] + nz * half[2], 0, 1)
        spec = self.G * (nh ** (8 + 70 * self.G)) * (0.22 + 0.75 * self.G)
        fill = np.clip(nx * 0.55 + ny * 0.65 + nz * 0.35, 0, 1)
        # ambient occlusion on three scales
        ao = np.ones((S, S))
        for r, k in ((S / 200, 7.0), (S / 70, 5.0), (S / 26, 3.0)):
            ao *= 1 - np.clip((blur(H, r) - H) * k * 2.2, 0, 0.55)
        # soft shadow: walk toward the light
        d = L[:2] / np.hypot(*L[:2])
        slope = L[2] / np.hypot(*L[:2])
        sh = np.zeros((S, S), np.float32)
        t = 2.0
        while t < S * 0.14:
            dx, dy = int(round(d[0] * t)), int(round(d[1] * t))  # both negative
            hs = np.zeros_like(H)
            hs[-dy:, -dx:] = H[:dy or None, :dx or None]
            sh = np.maximum(sh, np.clip((hs - H - t / u * slope) / (0.004 + t / u * 0.35), 0, 1))
            t *= 1.14
        sh = np.clip(blur(sh, S / 500, 1), 0, 1)
        lit = (1 - 0.85 * sh)
        key = np.array([1.0, 0.975, 0.94]) * 1.06
        amb = np.array([0.80, 0.92, 1.08]) * ambient
        back = np.array([0.55, 0.75, 1.0]) * 0.13
        out = C * ((diff * lit)[..., None] * key + (ao * (0.65 + 0.35 * nz))[..., None] * amb + (fill * ao)[..., None] * back)
        out += (spec * lit)[..., None] * np.array([1.0, 0.98, 0.95]) * 0.9
        out = out * exposure + self.E
        out = np.where(out > 0.75, 0.75 + 0.25 * np.tanh((out - 0.75) / 0.25), out)  # soft shoulder
        for m, fn in self.over:
            old, self.m = self.m, m
            s, c = self.surf()
            fn(c)
            self.m = old
            a = self.arr(s).astype(np.float32) / 255
            al = a[..., 3:]
            rgb = to_linear(np.where(al > 0, a[..., 2::-1] / np.maximum(al, 1 / 255), 0))
            out = out * (1 - al) + rgb * al
        return reduce(out, A, self.ss)


def _ell(x, y, rx, ry):
    def draw(c):
        c.save()
        c.translate(x, y)
        c.scale(rx, ry)
        c.new_sub_path()
        c.arc(0, 0, 1, 0, math.tau)
        c.close_path()
        c.restore()
    return draw


ell = _ell


def _heat(c, t, y):
    g = cairo.LinearGradient(0, t, 0, y)
    g.add_color_stop_rgba(0, 0.1, 0.1, 0.12, 0.35)
    g.add_color_stop_rgba(0.45, 0.45, 0.33, 0.24, 0.25)
    g.add_color_stop_rgba(0.75, 0.32, 0.35, 0.55, 0.45)
    g.add_color_stop_rgba(1, 0.75, 0.58, 0.38, 0.45)
    c.set_source(g)


def reduce(lin, A, ss):
    """Average ss*ss blocks in linear light; bleed colour under the transparent edge."""
    n = A.shape[0] // ss
    A = np.clip(A, 0, 1)
    box = lambda a: a.reshape(n, ss, n, ss, -1).mean(axis=(1, 3))
    a = box(A)
    rgb = box(lin * A[..., None])
    wide = np.stack([blur(rgb[..., i], 1) for i in range(3)], -1)
    wa = blur(a[..., 0], 1)[..., None]
    straight = np.where(a > 0.002, rgb / np.maximum(a, 1e-6), np.where(wa > 1e-4, wide / np.maximum(wa, 1e-6), 0))
    img = np.concatenate([to_srgb(straight), a], -1)
    return (np.clip(img, 0, 1) * 255 + 0.5).astype(np.uint8)


def fitted(draw, size, ss, seed, centred=True, **render):
    """Measure the drawing at low resolution, then scale it to a 2 px margin on its longest axis."""
    probe = Kit(256, 2, (0.8, 0.0, 0.0), seed)
    draw(probe)
    b = Kit.bbox(probe.A > 0.02)
    u = probe.S / 2
    y0, y1, x0, x1 = [(v / u - 1) / 0.8 for v in (b[0].start, b[0].stop, b[1].start, b[1].stop)]
    room = 1 - 2.6 / (size / 2)
    if centred:
        f = 2 * room / max(x1 - x0, y1 - y0)
        fit = (f, -f * (x0 + x1) / 2, -f * (y0 + y1) / 2)
    else:
        fit = (room / max(-x0, x1, -y0, y1), 0.0, 0.0)
    k = Kit(size, ss, fit, seed)
    draw(k)
    return k, k.render(**render)


def view(img, bg=(10, 14, 24)):
    a = img[..., 3:] / 255
    return (img[..., :3] * a + np.array(bg) * (1 - a)).astype(np.uint8)
