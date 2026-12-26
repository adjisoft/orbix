"""Renderer and parts for structures that are kilometres wide.

Builds on tools/craft/kit.py (Cairo masks on a height map). New here: batches, so that a station can carry
ten thousand small blocks; exact cast shadows, hard as in vacuum; light from lamps that falls on the plates
around them. Units: the canvas spans -1..1, y down, heights in the same unit. One pixel of the result is PX.
"""
import math
import os
import random
import sys

sys.path.insert(0, os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../craft")))
sys.dont_write_bytecode = True

import cairo
import numpy as np

from kit import (Kit, blur, circ, cyl, dome, ell, fbm, group, hexc, lines, ngon, poly, ring, rrect, sector, smooth,
                 smoothstep, to_linear, to_srgb, torus, write_png)

OUT = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../assets/src/ports"))
T = math.tau
PX = 1 / 512
RED, GREEN, WARM, COOL, TEAL, AMBER, VIOLET = "#ff4538", "#58ff9a", "#ffdf9e", "#d5ecff", "#61e0d6", "#ffb14a", "#a87bff"


def save(name, img, out=None):
    """Write under another name, then rename: a reader never meets a half-written picture."""
    p = f"{out or os.environ.get('PORTS_OUT', OUT)}/{name}.png"
    write_png(p + ".tmp", img)
    os.replace(p + ".tmp", p)


def pol(r, a):
    return r * math.cos(a), r * math.sin(a)


def mixc(a, b, t):
    a, b = hexc(a), hexc(b)
    return tuple(x + (y - x) * t for x, y in zip(a, b))


def tone(col, t):
    """Lighter (t > 0) or darker (t < 0)."""
    return mixc(col, "#ffffff" if t > 0 else "#000000", abs(t))


def wide(a, r):
    """Blur; large radii are done on a reduced copy."""
    q = 8 if r >= 40 else 4 if r >= 12 else 1
    if q == 1:
        return blur(a, r, 2).astype(np.float32)
    n = a.shape[0] // q
    s = blur(a.reshape(n, q, n, q).mean(axis=(1, 3)), r / q, 2).astype(np.float32)
    p = np.clip((np.arange(n * q) + 0.5) / q - 0.5, 0, n - 1.001)
    i, f = p.astype(int), (p - p.astype(int)).astype(np.float32)
    s = s[i] * (1 - f[:, None]) + s[i + 1] * f[:, None]
    return s[:, i] * (1 - f) + s[:, i + 1] * f


# ---------------------------------------------------------------- batches
class Batch:
    """Many flat pieces drawn in one go. h is the height above what lies below; later pieces cover earlier ones."""

    def __init__(self, rnd, vary=0.06):
        self.rnd, self.vary = rnd, vary
        self.m, self.s = (1.0, 0.0, 0.0, 1.0, 0.0, 0.0), 1.0
        self.items, self.lights = [], []

    def at(self, x=0.0, y=0.0, rot=0.0, s=1.0):
        return _At(self, x, y, rot, s)

    def pt(self, x, y):
        a, b, c, d, e, f = self.m
        return a * x + c * y + e, b * x + d * y + f

    def poly(self, pts, h, col, vary=None):
        v = self.vary if vary is None else vary
        t = 1 + self.rnd.uniform(-v, v)
        self.items.append(([self.pt(*p) for p in pts], h * self.s, tuple(min(c * t, 1) for c in hexc(col))))

    def rect(self, x, y, w, d, h, col, rot=0.0, vary=None):
        c, s = math.cos(rot), math.sin(rot)
        self.poly([(x + u * c - v * s, y + u * s + v * c) for u, v in ((-w / 2, -d / 2), (w / 2, -d / 2), (w / 2, d / 2), (-w / 2, d / 2))],
                  h, col, vary)

    def disc(self, x, y, r, h, col, n=18, vary=None):
        self.poly([(x + r * math.cos(i * T / n), y + r * math.sin(i * T / n)) for i in range(n)], h, col, vary)

    def ball(self, x, y, r, col, base=0.0, k=0.9, steps=0, n=0):
        """Dome made of nested discs."""
        steps, n = steps or min(max(int(r / PX * 0.7), 7), 48), n or min(max(int(r / PX * 2.2), 14), 72)
        for i in range(steps):
            q = 1 - (i / steps) ** 1.6
            self.disc(x, y, r * q, base + r * k * math.sqrt(max(1 - q * q, 0.0)) + r * 0.12, col, n, 0)

    def line(self, x0, y0, x1, y1, w, h, col, vary=0):
        L = math.hypot(x1 - x0, y1 - y0)
        if L > 1e-9:
            nx, ny = -(y1 - y0) / L * w / 2, (x1 - x0) / L * w / 2
            self.poly([(x0 + nx, y0 + ny), (x1 + nx, y1 + ny), (x1 - nx, y1 - ny), (x0 - nx, y0 - ny)], h, col, vary)

    def tube(self, x0, y0, x1, y1, w, col, base=0.0, steps=4):
        """Round bar."""
        for i in range(steps):
            q = 1 - i / steps
            self.line(x0, y0, x1, y1, w * q, base + w * 0.55 * (0.35 + math.sqrt(1 - q * q)), col)

    def pipe(self, pts, w, col, base=0.0, joints=True):
        for a, b in zip(pts, pts[1:]):
            self.tube(*a, *b, w, col, base)
        for p in pts:
            self.disc(*p, w * 0.62, base + w * 0.62, tone(col, -0.12), 12)
        if joints:
            for a, b in zip(pts, pts[1:]):
                L = math.hypot(b[0] - a[0], b[1] - a[1])
                n = int(L / (w * 6))
                for i in range(1, n + 1):
                    f = i / (n + 1)
                    self.rect(a[0] + (b[0] - a[0]) * f, a[1] + (b[1] - a[1]) * f, w * 0.5, w * 1.35, base + w * 0.72, tone(col, 0.25),
                              math.atan2(b[1] - a[1], b[0] - a[0]))

    def truss(self, x0, y0, x1, y1, w, col, h=0.012, cell=None, bar=0.10, base=0.0):
        """Open girder; space shows between the members."""
        L = math.hypot(x1 - x0, y1 - y0)
        n = max(int(round(L / (cell or w))), 1)
        d = L / n
        with self.at(x0, y0, math.atan2(y1 - y0, x1 - x0)):
            dark = tone(col, -0.25)
            for i in range(n):
                self.line(i * d, -w / 2, (i + 1) * d, w / 2, w * bar * 0.8, base + h * 0.4, dark)
                self.line(i * d, w / 2, (i + 1) * d, -w / 2, w * bar * 0.8, base + h * 0.5, dark)
            for i in range(n + 1):
                self.line(i * d, -w / 2, i * d, w / 2, w * bar, base + h * 0.7, col)
            for s in (-1, 1):
                self.line(0, s * w / 2, L, s * w / 2, w * bar * 1.4, base + h, tone(col, 0.1))

    def lamp(self, x, y, w, col, a=1.0, d=None, rot=0.0):
        """A small light: a square of w, or w by d."""
        d = d or w
        c, s = math.cos(rot), math.sin(rot)
        self.lights.append(([self.pt(x + u * c - v * s, y + u * s + v * c) for u, v in
                             ((-w / 2, -d / 2), (w / 2, -d / 2), (w / 2, d / 2), (-w / 2, d / 2))], hexc(col), a))

    def flush(self, k, z=None, gloss=0.4, wear=0.5, light=1.0):
        if self.items:
            k.blocks(self.items, z, gloss, wear)
        if self.lights:
            k.lamps(self.lights, light)
        self.items, self.lights = [], []


class _At:
    def __init__(self, b, x, y, rot, s):
        self.b, self.v = b, (x, y, rot, s)

    def __enter__(self):
        b, (x, y, rot, s) = self.b, self.v
        self.old = b.m, b.s
        a0, b0, c0, d0, _, _ = b.m
        c, n = math.cos(rot) * s, math.sin(rot) * s
        b.m, b.s = (a0 * c + c0 * n, b0 * c + d0 * n, -a0 * n + c0 * c, -b0 * n + d0 * c, *b.pt(x, y)), b.s * s
        return b

    def __exit__(self, *_):
        self.b.m, self.b.s = self.old


# ---------------------------------------------------------------- the canvas
class Port(Kit):
    def __init__(self, *a, **k):
        super().__init__(*a, **k)
        self._probe = cairo.Context(cairo.ImageSurface(cairo.FORMAT_A8, 1, 1))

    def _window(self, x0, y0, x1, y1, pad=3):
        """Device box of a box in local units, clamped to the canvas."""
        q = [self.m.transform_point(x, y) for x in (x0, x1) for y in (y0, y1)]
        xs, ys = [p[0] for p in q], [p[1] for p in q]
        a, b = max(int(min(xs)) - pad, 0), min(int(max(xs)) + pad + 1, self.S)
        c, d = max(int(min(ys)) - pad, 0), min(int(max(ys)) + pad + 1, self.S)
        return None if a >= b or c >= d else (slice(c, d), slice(a, b))

    def _surf(self, b, fmt=cairo.FORMAT_ARGB32):
        s = cairo.ImageSurface(fmt, b[1].stop - b[1].start, b[0].stop - b[0].start)
        c = cairo.Context(s)
        c.set_matrix(self.m * cairo.Matrix(1, 0, 0, 1, -b[1].start, -b[0].start))
        return s, c

    @staticmethod
    def _arr(s):
        s.flush()
        h, w = s.get_height(), s.get_width()
        a = np.frombuffer(s.get_data(), np.uint8).reshape(h, s.get_stride())
        return a[:, :w] if s.get_format() == cairo.FORMAT_A8 else a.reshape(h, w, 4)

    def mask(self, path, stroke=None, clip=None, cap=None):
        p = self._probe
        p.set_matrix(self.m)
        p.new_path()
        path(p)
        if stroke:
            p.set_line_width(stroke)
            if cap:
                p.set_line_cap(cap)
        b = self._window(*(p.stroke_extents() if stroke else p.fill_extents()))
        if b is None:
            return None, None
        s, c = self._surf(b, cairo.FORMAT_A8)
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
        a = self._arr(s)
        return (a.astype(np.float32) / 255, b) if a.any() else (None, None)

    def blocks(self, items, z=None, gloss=0.4, wear=0.5):
        xs, ys = [p[0] for i in items for p in i[0]], [p[1] for i in items for p in i[0]]
        b = self._window(min(xs), min(ys), max(xs), max(ys))
        if b is None:
            return
        lo, hi = min(min(i[1] for i in items), 0.0), max(max(i[1] for i in items), 1e-6)
        s, c = self._surf(b)
        s2, c2 = self._surf(b)
        for pts, h, col in items:
            for q in (c, c2):
                q.move_to(*pts[0])
                for p in pts[1:]:
                    q.line_to(*p)
                q.close_path()
            v = (h - lo) / (hi - lo)
            f = math.floor(v * 255)
            c.set_source_rgb(f / 255, v * 255 - f, 0)  # two bytes of height
            c.fill()
            c2.set_source_rgb(*col)
            c2.fill()
        a = self._arr(s).astype(np.float32) / 255
        M = a[..., 3]
        f = self.scale()
        h = (a[..., 2] + a[..., 1] / 255) * (hi - lo) + lo * M
        H = self.H[b]
        self.H[b] = (H if z is None else H * (1 - M) + z * self.fit[0] * M) + h * f
        rgb = self._arr(s2)[..., 2::-1].astype(np.float32) / 255
        m3 = M[..., None]
        self.C[b] = self.C[b] * (1 - m3) + to_linear(rgb / np.maximum(m3, 1 / 255)) * m3
        self.G[b] = self.G[b] * (1 - M) + gloss * M
        self.W[b] = self.W[b] * (1 - M) + wear * M
        self.E[b] *= 1 - m3
        self.A[b] = np.maximum(self.A[b], M + self.A[b] * (1 - M))

    def lamps(self, lights, strength=1.0):
        xs, ys = [p[0] for i in lights for p in i[0]], [p[1] for i in lights for p in i[0]]
        b = self._window(min(xs), min(ys), max(xs), max(ys))
        if b is None:
            return
        s, c = self._surf(b)
        for pts, col, a in lights:
            c.move_to(*pts[0])
            for p in pts[1:]:
                c.line_to(*p)
            c.close_path()
            c.set_source_rgba(*col, a)
            c.fill()
        a = self._arr(s).astype(np.float32) / 255
        al = a[..., 3:]
        self.E[b] += to_linear(a[..., 2::-1] / np.maximum(al, 1 / 255)) * al * strength

    def tex(self, path, fn, alpha=1.0):
        """fn(X, Y, bounds) returns linear colour for the pixels inside a path."""
        M, b = self.mask(path)
        if M is None:
            return
        m = (M * alpha)[..., None]
        self.C[b] = self.C[b] * (1 - m) + fn(*self.coords(b), b) * m

    def rough(self, path, cell, depth, seed=0, octaves=5):
        """Uneven surface: rock, melted hull."""
        M, b = self.mask(path)
        n = fbm(self.S, self.S, max(self.px(cell), 2), self.seed * 77 + seed, octaves)[b]
        self.H[b] += (n - 0.5) * depth * self.scale() * M
        self.C[b] *= (1 + (n - 0.5) * 1.2 * M)[..., None]

    # -- light
    def shadow(self):
        """Hard shadows: in a sheared copy the light runs straight down, so a running maximum finds the horizon."""
        S, u = self.S, self.S / 2
        run, slope = 0.50 / 0.60, 0.72 / 0.60  # x per row, height per row
        off = np.round((S - 1 - np.arange(S)) * run).astype(int)
        w = S + off[0]
        sh = np.zeros((S, w), np.float32)
        for y in range(S):
            sh[y, off[y]:off[y] + S] = self.H[y] * u
        ramp = (np.arange(S, dtype=np.float32) * slope)[:, None]
        sh = np.maximum.accumulate(sh + ramp, axis=0) - ramp
        out = np.empty((S, S), np.float32)
        for y in range(S):
            out[y] = sh[y, off[y]:off[y] + S]
        return np.clip((out - self.H * u - 0.8) / 1.6, 0, 1)

    def render(self, wear=0.35, grime=0.2, exposure=1.0, bare="#b4babd", ambient=0.27, pool=1.0, bloom=1.0, halo=0.0, form=0.5):
        S, u, ss = self.S, self.S / 2, self.ss
        A, H, C, W = np.clip(self.A, 0, 1), self.H, self.C, self.W
        n1 = fbm(S, S, S / 7, self.seed + 11, 6, (0.8, 1.6)).astype(np.float32)
        n2 = fbm(S, S, S / 60, self.seed + 12, 4).astype(np.float32)
        curv = (H - blur(H, 2 * ss, 2).astype(np.float32)) * u / ss
        hi = smoothstep(0.35, 1.8, curv) * smoothstep(0.42, 0.62, n2) * W * wear
        k = (1 - grime * smoothstep(0.40, 0.66, n1) * W) * (0.92 + 0.16 * n2) * (1 - 0.35 * smoothstep(0.3, 2.4, -curv) * W)
        for i in range(3):
            C[..., i] = C[..., i] * k * (1 - hi) + to_linear(hexc(bare))[i] * hi
        del n1, n2, hi, k, curv
        gy, gx = np.gradient((H + form * wide(H, S / 60) * A) * u)
        nz = 1 / np.sqrt(gx * gx + gy * gy + 1)
        nx, ny = -gx * nz, -gy * nz
        del gx, gy
        L = np.array([-0.50, -0.60, 0.72], np.float32)
        L /= np.linalg.norm(L)
        half = L + np.array([0, 0, 1], np.float32)
        half /= np.linalg.norm(half)
        diff = np.clip(nx * L[0] + ny * L[1] + nz * L[2], 0, 1)
        nh = np.clip(nx * half[0] + ny * half[1] + nz * half[2], 0, 1)
        spec = self.G * nh ** (8 + 70 * self.G) * (0.22 + 0.75 * self.G)
        fill = np.clip(nx * 0.55 + ny * 0.65 + nz * 0.35, 0, 1)
        ao = np.ones((S, S), np.float32)
        for r, q in ((1.6 * ss, 9.0), (5 * ss, 6.0), (14 * ss, 4.0), (40 * ss, 2.2)):
            ao *= 1 - np.clip((wide(H, r) - H) * q * 2.2, 0, 0.55)
        lit = 1 - 0.93 * blur(self.shadow(), 1, 1).astype(np.float32)
        low = np.clip(1 - (H - wide(H, 8 * ss)) * 14, 0.25, 1.0)
        n = self.size
        box = lambda a: a.reshape(n, ss, n, ss).mean(axis=(1, 3))
        a1 = box(A)
        res = np.empty((n, n, 3), np.float32)
        key, amb, back, sp = (1.04, 1.01, 0.97), (0.82, 0.92, 1.06), (0.07, 0.10, 0.13), (0.90, 0.88, 0.86)
        for i in range(3):
            E = self.E[..., i]
            spill = (0.55 * wide(E, 3 * ss) + 0.50 * wide(E, 10 * ss) + 0.45 * wide(E, 30 * ss)) * low * pool * 1.5
            out = C[..., i] * (diff * lit * key[i] + ao * (0.65 + 0.35 * nz) * amb[i] * ambient + fill * ao * back[i] + spill)
            out = (out + spec * lit * sp[i] * 0.8) * exposure + E
            out = np.where(out > 0.72, 0.72 + 0.28 * np.tanh((out - 0.72) / 0.28), out)
            res[..., i] = box(out * A)
        glow = np.stack([0.45 * blur(e, 1, 2) + 0.35 * blur(e, 4, 2) + 0.25 * blur(e, 12, 2) for e in (box(self.E[..., i] * A) for i in range(3))], -1) * bloom
        res += glow * a1[..., None]
        if halo:  # light that reaches past the hull, as a faint veil
            veil = np.clip(np.stack([blur(box(self.E[..., i]), r, 2) for i in range(3) for r in (3,)], -1) + glow, 0, None) * halo
            va = np.clip(veil.max(-1), 0, 1) * (1 - a1)
            va[:3], va[-3:], va[:, :3], va[:, -3:] = 0, 0, 0, 0
            res += veil / np.maximum(veil.max(-1), 1e-6)[..., None] * va[..., None]
            a1 = a1 + va
        wa = blur(a1, 1)
        bleed = np.stack([blur(res[..., i], 1) for i in range(3)], -1) / np.maximum(wa, 1e-6)[..., None]
        straight = np.where(a1[..., None] > 0.002, res / np.maximum(a1, 1e-6)[..., None], np.where(wa[..., None] > 1e-4, bleed, 0))
        img = np.concatenate([to_srgb(straight), a1[..., None]], -1)
        return (np.clip(img, 0, 1) * 255 + 0.5).astype(np.uint8)


def make(draw, size=1024, ss=3, seed=1, **opt):
    """Measure at low resolution around the origin, then draw to a 2 px margin on the longest reach."""
    probe = Port(256, 2, (0.8, 0.0, 0.0), seed)
    draw(probe)
    b = Kit.bbox(probe.A > 0.02)
    u = probe.S / 2
    reach = max(abs((v / u - 1) / 0.8) for v in (b[0].start, b[0].stop, b[1].start, b[1].stop))
    del probe
    f = (1 - 3.0 / (size / 2)) / reach
    k = Port(size, ss, (f, 0.0, 0.0), seed)
    draw(k)
    # the probe is coarse: anything that reaches the last two pixels is trimmed
    m = 2 * ss
    k.A[:m], k.A[-m:], k.A[:, :m], k.A[:, -m:] = 0, 0, 0, 0
    return k.render(**opt)


# ---------------------------------------------------------------- plating
def skin(k, clip, box, cell, seed=0, tint=0.12, width=0.8 * PX, dark=0.30, depth=0.0010):
    """Irregular plates in a box."""
    rng = random.Random(k.seed * 1000 + seed)
    out, todo = [], [box]
    while todo:
        x0, y0, x1, y1 = todo.pop()
        w, h = x1 - x0, y1 - y0
        if max(w, h) < cell * rng.uniform(0.8, 1.7):
            out.append((x0, y0, x1, y1))
        elif w > h * rng.uniform(0.8, 1.2):
            m = x0 + w * rng.uniform(0.35, 0.65)
            todo += [(x0, y0, m, y1), (m, y0, x1, y1)]
        else:
            m = y0 + h * rng.uniform(0.35, 0.65)
            todo += [(x0, y0, x1, m), (x0, m, x1, y1)]
    _tones(k, clip, [(rrect((a + c) / 2, (b + d) / 2, c - a, d - b), rng.gauss(0, 0.5)) for a, b, c, d in out], tint)
    if dark:
        k.groove(lines([[(a, b), (c, b)] for a, b, c, d in out] + [[(a, b), (a, d)] for a, b, c, d in out]), width, depth, dark, clip)


def _tones(k, clip, tiles, tint):
    def fn(c):
        for p, t in tiles:
            p(c)
            c.set_source_rgba(*((1, 1, 1) if t > 0 else (0, 0, 0)), min(abs(t) * tint * (0.8 if t > 0 else 1.8), 1))
            c.fill()
    k.paint(fn, clip)


def pskin(k, r0, r1, rows, cell, seed=0, tint=0.12, a0=0.0, a1=T, width=0.8 * PX, dark=0.30, depth=0.0010, clip=None, regular=False):
    """Plates that follow a circle. rows: count, or a list of radii."""
    rng = random.Random(k.seed * 1000 + seed)
    rr = rows if isinstance(rows, (list, tuple)) else [r0 + (r1 - r0) * i / rows for i in range(rows + 1)]
    tiles, segs = [], []
    for q0, q1 in zip(rr, rr[1:]):
        n = max(int((a1 - a0) * (q0 + q1) / 2 / cell), 1)
        cuts = [a0 + (a1 - a0) * i / n for i in range(n + 1)]
        if not regular:
            cuts = [cuts[0]] + [c + rng.uniform(-0.35, 0.35) * (a1 - a0) / n for c in cuts[1:-1] if rng.random() < 0.82] + [cuts[-1]]
        for c0, c1 in zip(cuts, cuts[1:]):
            tiles.append((sector(q0, q1, c0, c1), rng.gauss(0, 0.5)))
            segs.append([pol(q0, c0), pol(q1, c0)])
    zone = clip or sector(r0, r1, a0, a1)
    _tones(k, zone, tiles, tint)
    if dark:
        k.groove(lines(segs), width, depth, dark, zone)
        k.groove(group(*[lambda c, r=r: (c.new_sub_path(), c.arc(0, 0, r, a0, a1)) for r in rr]), width, depth, dark, zone)


def glowline(k, path, col, width, strength=1.0, alpha=1.0):
    k.glow(lambda c: (path(c), c.set_source_rgba(*hexc(col), alpha), c.set_line_width(width), c.stroke()), strength)


def glowfill(k, path, col, strength=1.0, alpha=1.0):
    k.glow(lambda c: (path(c), c.set_source_rgba(*hexc(col), alpha), c.fill()), strength)


# ---------------------------------------------------------------- parts for batches
def windows(b, x, y, w, d, step, cols, lit=0.55, size=0.9 * PX, rot=0.0, amax=1.0):
    """Rows of tiny lit panes over a w by d roof or wall."""
    nx, ny = max(int(w / step), 1), max(int(d / step), 1)
    with b.at(x, y, rot):
        for i in range(nx):
            for j in range(ny):
                if b.rnd.random() < lit:
                    b.lamp((i - (nx - 1) / 2) * step, (j - (ny - 1) / 2) * step, size, b.rnd.choice(cols), b.rnd.uniform(0.35, 1.0) * amax)


def house(b, x, y, w, d, h, cols, wins, rot=0.0, lit=0.5, step=2.4 * PX):
    """One building seen from above: block, parapet, roof plant, lit panes."""
    r = b.rnd
    with b.at(x, y, rot):
        col = r.choice(cols)
        b.rect(0, 0, w, d, h, col)
        if min(w, d) > 5 * PX:
            b.rect(0, 0, w - 1.6 * PX, d - 1.6 * PX, h - 0.8 * PX, tone(col, -0.10))
            kind = r.random()
            if kind < 0.45:  # upper storeys
                s, t = r.uniform(0.35, 0.65), r.uniform(0.35, 0.65)
                b.rect(r.uniform(-0.15, 0.15) * w, r.uniform(-0.15, 0.15) * d, w * s, d * t, h * r.uniform(1.25, 1.7), tone(col, 0.12))
            elif kind < 0.75:  # plant boxes
                for _ in range(r.randint(2, 4)):
                    b.rect(r.uniform(-0.3, 0.3) * w, r.uniform(-0.3, 0.3) * d, w * r.uniform(0.12, 0.25), d * r.uniform(0.12, 0.25), h * 1.15 + PX, tone(col, -0.3))
            elif kind < 0.86:
                b.ball(0, 0, min(w, d) * 0.32, tone(col, 0.15), h)
        if wins and lit:
            windows(b, 0, 0, w, d, step, wins, lit * r.uniform(0.2, 1.3), rot=0)


def town(b, r0, r1, a0, a1, lot, cols, wins, height=(0.006, 0.022), fill=0.85, lit=0.5, gap=0.22):
    """Streets of buildings that follow a circle."""
    rows = max(int(round((r1 - r0) / lot)), 1)
    dr = (r1 - r0) / rows
    for i in range(rows):
        r = r0 + (i + 0.5) * dr
        n = max(int((a1 - a0) * r / lot), 1)
        j = 0
        while j < n:
            m = min(b.rnd.choice((1, 1, 1, 2, 2, 3)), n - j)
            a = a0 + (a1 - a0) * (j + m / 2) / n
            if b.rnd.random() < fill:
                w = (a1 - a0) * r / n * (m - gap) * b.rnd.uniform(0.85, 1.0)
                house(b, *pol(r, a), w, dr * (1 - gap) * b.rnd.uniform(0.75, 1.0), b.rnd.uniform(*height) * b.rnd.uniform(0.6, 1.0),
                      cols, wins, a + T / 4, lit)
            j += m


def greeble(b, spots, size, cols, h=(0.002, 0.006)):
    """Hatches, boxes and short pipes at the given (x, y, rot)."""
    r = b.rnd
    for x, y, a in spots:
        with b.at(x, y, a):
            t, s = r.random(), size * r.uniform(0.5, 1.2)
            if t < 0.5:
                b.rect(0, 0, s, s * r.uniform(0.35, 1.0), r.uniform(*h), r.choice(cols))
            elif t < 0.75:
                for i in range(r.randint(2, 4)):
                    b.rect(i * s * 0.4, 0, s * 0.22, s * 0.9, r.uniform(*h), r.choice(cols))
            elif t < 0.9:
                b.tube(-s, 0, s, 0, s * 0.25, r.choice(cols))
            else:
                b.disc(0, 0, s * 0.4, r.uniform(*h), r.choice(cols), 12)


def solar(b, x, y, w, d, nx, ny, rot=0.0, frame="#6b6350", cell="#152a5c", h=0.004):
    """Photovoltaic wing: cells of slightly different blue in a thin frame."""
    with b.at(x, y, rot):
        b.rect(0, 0, w + 1.4 * PX, d + 1.4 * PX, h, frame, vary=0)
        cw, ch = w / nx, d / ny
        for i in range(nx):
            for j in range(ny):
                b.rect(-w / 2 + (i + 0.5) * cw, -d / 2 + (j + 0.5) * ch, cw - 0.55 * PX, ch - 0.55 * PX, h + 0.0003, cell, vary=0.22)


def radiator(b, x, y, w, d, n, rot=0.0, col="#cfd4d6", h=0.006, spine=True):
    """Heat panel with ribs across local x."""
    with b.at(x, y, rot):
        b.rect(0, 0, w, d, h * 0.5, tone(col, -0.45), vary=0)
        for i in range(n):
            b.rect(0, -d / 2 + (i + 0.5) * d / n, w, d / n * 0.62, h, col, vary=0.05)
        if spine:
            b.rect(0, 0, w * 0.06, d, h * 1.5, tone(col, -0.3))


def dish(b, x, y, r, col="#dfe3e4", rot=0.6, base=0.012):
    """Antenna bowl that faces the viewer."""
    b.disc(x, y, r, base, tone(col, -0.35), 28)
    m = min(max(int(r / PX * 0.7), 7), 40)
    for i in range(m):
        q = 1 - i / m
        b.disc(x, y, r * 0.96 * q, base + r * 0.34 * q * q, tone(col, -0.12) if i % 6 == 5 else col, 40, 0)
    for i in range(3):
        a = rot + i * T / 3
        b.line(x, y, x + r * 0.9 * math.cos(a), y + r * 0.9 * math.sin(a), max(r * 0.05, 0.6 * PX), base + r * 0.45, tone(col, -0.5))
    b.disc(x, y, r * 0.13, base + r * 0.55, tone(col, -0.55), 12)


BOXES = ["#5f7f86", "#8c5a45", "#b08a3e", "#8f979c", "#4c6480", "#a7abac", "#6d7378"]


def containers(b, x, y, nx, ny, w, d, rot=0.0, fill=0.8, cols=BOXES, h=0.006):
    """Yard of stacked freight boxes."""
    with b.at(x, y, rot):
        for i in range(nx):
            for j in range(ny):
                if b.rnd.random() < fill:
                    b.rect((i - (nx - 1) / 2) * w, (j - (ny - 1) / 2) * d, w * 0.86, d * 0.86, h * b.rnd.choice((1, 1, 2, 3)), b.rnd.choice(cols), vary=0.15)


def vessel(b, x, y, rot, L, cols, kind="freighter", light="#9fe6ff", base=0.004, boxes=BOXES):
    """A small ship, nose along local -y. L is its length."""
    r = b.rnd
    with b.at(x, y, rot, L):
        q = base / L
        if kind == "freighter":
            b.rect(0, 0.02, 0.09, 0.86, q + 0.08, tone(cols[0], -0.35))
            for j in range(6):
                for s in (-1, 1):
                    if r.random() < 0.9:
                        b.rect(s * 0.085, -0.20 + j * 0.092, 0.095, 0.078, q + 0.12, r.choice(boxes), vary=0.12)
            b.poly([(-0.05, -0.50), (0.05, -0.50), (0.09, -0.40), (0.09, -0.27), (-0.09, -0.27), (-0.09, -0.40)], q + 0.14, cols[1])
            b.rect(0, -0.34, 0.08, 0.05, q + 0.18, cols[0])
            b.rect(0, 0.40, 0.24, 0.13, q + 0.15, cols[0])
            b.rect(0, 0.39, 0.12, 0.10, q + 0.19, tone(cols[0], -0.25))
            for s in (-0.075, 0.075):
                b.rect(s, 0.48, 0.07, 0.05, q + 0.09, "#3a4046")
                b.lamp(s, 0.495, 0.045, light, 0.9)
            b.lamp(0, -0.455, 0.05, WARM, 0.9, 0.02)
        elif kind == "liner":
            pts = lambda k: [(k * math.sin(t) * 0.15 * (1 - 0.25 * math.cos(t)), -0.5 * math.cos(t) * (0.9 + 0.1 * k)) for t in (i * T / 22 for i in range(22))]
            for i, g in enumerate((1, 0.75, 0.45)):
                b.poly(pts(g), q + 0.08 + 0.04 * i, tone(cols[1], -0.05 * (2 - i)), 0)
            b.rect(0, 0.42, 0.16, 0.10, q + 0.12, cols[0])
            for j in range(9):
                for s in (-1, 1):
                    b.lamp(s * 0.075, -0.30 + j * 0.07, 0.025, WARM, r.uniform(0.4, 1))
        elif kind == "dart":
            b.poly([(0, -0.5), (0.10, -0.05), (0.34, 0.32), (0.34, 0.42), (0.12, 0.38), (0.10, 0.48), (-0.10, 0.48), (-0.12, 0.38), (-0.34, 0.42), (-0.34, 0.32), (-0.10, -0.05)],
                   q + 0.08, cols[0])
            b.poly([(0, -0.42), (0.065, -0.05), (0.075, 0.40), (-0.075, 0.40), (-0.065, -0.05)], q + 0.14, cols[1])
            b.poly([(0, -0.27), (0.035, -0.12), (0, 0.0), (-0.035, -0.12)], q + 0.16, "#1d2c38", 0)
            b.lamp(-0.05, 0.47, 0.05, light, 0.9)
            b.lamp(0.05, 0.47, 0.05, light, 0.9)


def pad(b, x, y, r, col, mark, light, base=0.006, n=8, rot=0.0):
    """Landing pad with a painted ring and edge lights."""
    b.disc(x, y, r, base, tone(col, -0.1), 28)
    b.disc(x, y, r * 0.86, base + 0.0004, mark, 28, 0)
    b.disc(x, y, r * 0.76, base + 0.0004, tone(col, -0.35), 28, 0)
    for a in (0, T / 4):
        b.rect(x, y, r * 0.75, r * 0.10, base + 0.0006, mark, rot + a, 0)
    for i in range(n):
        px, py = pol(r * 0.94, rot + i * T / n)
        b.lamp(x + px, y + py, max(r * 0.10, 0.9 * PX), light, 1.0)
