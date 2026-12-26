"""Shared toolkit for the Orbix sky art: sphere projection, noise, craters, flow tracing, PNG output.

Everything is deterministic. Vector shapes are drawn with Cairo on longitude/latitude maps or on the
canvas; numpy evaluates noise on the unit sphere, so nothing stretches at the poles or at the limb."""
import math, os, struct, sys, time, zlib
import cairo
import numpy as np

OUT = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../assets/src/sky"))
F = np.float32
RAD = 0.96          # disc radius as a fraction of half the canvas
SS = int(os.environ.get("SKY_SS", 2))      # supersampling (1 = fast draft)


# ---------------------------------------------------------------- output
def write_png(path, rgb, alpha=None):
    """rgb (3,h,w) and alpha (h,w) in 0..1, straight alpha, 8 bit, adaptive row filters."""
    a = [np.clip(rgb[i], 0, 1) for i in range(3)]
    if alpha is not None:
        a.append(np.clip(alpha, 0, 1))
    img = (np.stack(a, -1) * 255 + 0.5).astype(np.uint8)
    h, w, ch = img.shape
    raw = img.reshape(h, w * ch).astype(np.int16)
    left = np.zeros_like(raw); left[:, ch:] = raw[:, :-ch]
    up = np.zeros_like(raw); up[1:] = raw[:-1]
    ul = np.zeros_like(raw); ul[1:, ch:] = raw[:-1, :-ch]
    p = left + up - ul
    pa, pb, pc = abs(p - left), abs(p - up), abs(p - ul)
    paeth = np.where((pa <= pb) & (pa <= pc), left, np.where(pb <= pc, up, ul))
    cand = np.stack([raw, raw - left, raw - up, raw - ((left + up) >> 1), raw - paeth]) & 255
    cost = np.minimum(cand, 256 - cand).sum(2)
    best = cost.argmin(0)
    rows = cand[best, np.arange(h)].astype(np.uint8)
    data = np.concatenate([best[:, None].astype(np.uint8), rows], 1).tobytes()

    def chunk(t, d):
        return struct.pack(">I", len(d)) + t + d + struct.pack(">I", zlib.crc32(t + d))
    with open(path, "wb") as f:
        f.write(b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", w, h, 8, 6 if ch == 4 else 2, 0, 0, 0))
                + chunk(b"sRGB", b"\0") + chunk(b"IDAT", zlib.compress(data, 9)) + chunk(b"IEND", b""))


def shrink(a, k=None):
    k = k or SS
    h, w = a.shape[-2:]
    return a.reshape(a.shape[:-2] + (h // k, k, w // k, k)).mean((-3, -1))


def save(name, rgb, alpha=None, k=None):
    """Reduce by k with colours weighted by alpha, then bleed colour a little into the empty margin
    (straight-alpha textures would otherwise get dark fringes when filtered)."""
    rgb = np.clip(rgb, 0, 1)
    if alpha is None:
        write_png(os.path.join(OUT, name + ".png"), shrink(rgb, k))
        return
    al = np.clip(alpha, 0, 1).astype(F)
    a = shrink(al, k)
    c = shrink(rgb * al, k)
    w = a.copy()
    for _ in range(4):
        hole = w < 1 / 512
        if not hole.any():
            break
        cs, ws = c.copy(), w.copy()
        for ax, d in ((-1, 1), (-1, -1), (-2, 1), (-2, -1)):
            cs += np.roll(c, d, ax); ws += np.roll(w, d, ax)
        c = np.where(hole, cs, c); w = np.where(hole, ws, w)
    rgbo = np.where(w > 1e-5, c / np.maximum(w, 1e-5), 0)
    write_png(os.path.join(OUT, name + ".png"), rgbo, a)


def run(table, argv=None):
    """Command line: script.py [name ...]; without names everything in the table is drawn."""
    os.makedirs(OUT, exist_ok=True)
    names = (argv if argv is not None else sys.argv[1:]) or list(table)
    for n in names:
        t = time.time()
        table[n]()
        print(f"{n:12s} {time.time() - t:5.1f}s", flush=True)


# ---------------------------------------------------------------- colour and shaping
def hexc(h):
    h = h.lstrip("#")
    return np.array([int(h[i:i + 2], 16) / 255 for i in (0, 2, 4)], F)


def col(h):
    return hexc(h)[:, None, None]


def mix(a, b, t):
    return a + (b - a) * t


def smooth(e0, e1, x):
    t = np.clip((x - e0) / (e1 - e0), 0, 1)
    return t * t * (3 - 2 * t)


def ramp(t, stops):
    """Colour ramp: stops = [(position, '#hex'), ...]."""
    xs = [s[0] for s in stops]
    cs = np.array([hexc(s[1]) for s in stops])
    return np.stack([np.interp(t, xs, cs[:, i]).astype(F) for i in range(3)])


def curve(t, pts):
    xs, ys = zip(*pts)
    return np.interp(t, xs, ys).astype(F)


def luma(c):
    return 0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2]


def saturate(c, k):
    l = luma(c)
    return l + (c - l) * k


# ---------------------------------------------------------------- noise
_N = 128


def _volume(seed, lo, hi):
    r = np.random.default_rng(seed)
    f = np.fft.rfftn(r.standard_normal((_N, _N, _N)).astype(F))
    k = np.fft.fftfreq(_N) * _N
    kz = np.fft.rfftfreq(_N) * _N
    q = np.sqrt(k[:, None, None] ** 2 + k[None, :, None] ** 2 + kz[None, None, :] ** 2)
    f *= np.exp(-((q - (lo + hi) / 2) / ((hi - lo) / 2)) ** 2)
    v = np.fft.irfftn(f, s=(_N, _N, _N)).astype(F)
    v /= v.std() * 2.6          # roughly -1..1
    return v.ravel()


_VOL = None


def _rot(r):
    q = r.standard_normal(4); q /= np.linalg.norm(q)
    w, x, y, z = q
    return np.array([[1 - 2 * (y * y + z * z), 2 * (x * y - z * w), 2 * (x * z + y * w)],
                     [2 * (x * y + z * w), 1 - 2 * (x * x + z * z), 2 * (y * z - x * w)],
                     [2 * (x * z - y * w), 2 * (y * z + x * w), 1 - 2 * (x * x + y * y)]], F)


def noise(p, freq=1.0, seed=0):
    """Band-limited 3-D noise, about -1..1, one feature per 1/freq units. p is (3, ...)."""
    global _VOL
    if _VOL is None:
        _VOL = _volume(7, 9, 19)
    r = np.random.default_rng(seed * 7919 + 13)
    m = _rot(r) * (freq * _N / 14.0)
    off = r.random(3) * _N
    idx = 0; fr = []
    lo, hi = [], []
    for i in range(3):
        c = m[i, 0] * p[0] + m[i, 1] * p[1] + m[i, 2] * p[2] + F(off[i])
        fl = np.floor(c)
        t = c - fl
        fr.append((t * t * (3 - 2 * t)).astype(F))
        n = fl.astype(np.int32) & (_N - 1)
        s = (_N * _N, _N, 1)[i]
        lo.append(n * s); hi.append(((n + 1) & (_N - 1)) * s)
    V = _VOL
    fx, fy, fz = fr
    a00 = lo[0] + lo[1]; a01 = lo[0] + hi[1]; a10 = hi[0] + lo[1]; a11 = hi[0] + hi[1]

    def zl(a):
        u = V[a + lo[2]]
        return u + (V[a + hi[2]] - u) * fz
    x0 = zl(a00); x0 += (zl(a01) - x0) * fy
    x1 = zl(a10); x1 += (zl(a11) - x1) * fy
    return x0 + (x1 - x0) * fx


def fbm(p, freq=1.0, octaves=6, seed=0, gain=0.5, lac=2.03):
    s = 0; amp = 1.0; tot = 0
    for i in range(octaves):
        s = s + amp * noise(p, freq * lac ** i, seed * 31 + i)
        tot += amp * amp; amp *= gain
    return (s / math.sqrt(tot)).astype(F)


def ridged(p, freq=1.0, octaves=6, seed=0, gain=0.5, lac=2.07, sharp=1.0):
    """0..1, bright thin ridges."""
    s = 0; amp = 1.0; tot = 0; w = 1.0
    for i in range(octaves):
        n = 1 - np.minimum(1, abs(noise(p, freq * lac ** i, seed * 37 + i)) * 1.6)
        n = n ** (2 * sharp) * w
        s = s + amp * n; tot += amp; amp *= gain
        w = np.clip(n * 1.6, 0.15, 1)
    return (s / tot).astype(F)


def warp(p, amt, freq, seed, octaves=3):
    """Domain warp of 3-D points."""
    return p + amt * np.stack([fbm(p, freq, octaves, seed + 101 + i) for i in range(3)])


def worley(p, freq, seed=0, jitter=0.9):
    """Cellular noise: (F1, F2, random value of the nearest cell)."""
    r = np.random.default_rng(seed + 991)
    perm = r.permutation(4096).astype(np.int32)
    pts = r.random((4096, 3)).astype(F) * F(jitter) + F((1 - jitter) / 2)
    val = r.random(4096).astype(F)
    q = p * F(freq) + F(50.0)
    base = np.floor(q).astype(np.int32)
    fr = (q - base).astype(F)
    f1 = np.full(p.shape[1:], 9, F); f2 = f1.copy(); cid = np.zeros(p.shape[1:], np.int32)
    for i in (-1, 0, 1):
        hx = perm[(base[0] + i) & 4095]
        for j in (-1, 0, 1):
            hy = perm[(hx + base[1] + j) & 4095]
            for k in (-1, 0, 1):
                h = perm[(hy + base[2] + k) & 4095]
                d = (pts[h, 0] + i - fr[0]) ** 2 + (pts[h, 1] + j - fr[1]) ** 2 + (pts[h, 2] + k - fr[2]) ** 2
                near = d < f1
                f2 = np.where(near, f1, np.minimum(f2, d))
                cid = np.where(near, h, cid)
                f1 = np.where(near, d, f1)
    return np.sqrt(f1), np.sqrt(f2), val[cid]


def blur(a, sigma):
    """Gaussian blur over the last two axes (FFT, periodic: use only where the border is flat)."""
    h, w = a.shape[-2:]
    g = np.exp(-2 * (math.pi * sigma) ** 2 * (np.fft.fftfreq(h)[:, None] ** 2 + np.fft.rfftfreq(w)[None] ** 2))
    return np.fft.irfft2(np.fft.rfft2(a) * g, s=(h, w)).astype(F)


# ---------------------------------------------------------------- the sphere
def unit(lat, lon):
    la, lo = np.radians(lat), np.radians(lon)
    return np.stack([np.cos(la) * np.sin(lo), np.sin(la), np.cos(la) * np.cos(lo)])


class Sphere:
    """Orthographic view of a unit sphere, north up, centred on (lat0, lon0) in degrees, east right.

    P: body-fixed unit vectors per pixel (y = north pole); V: view-space vectors; lat, lon in degrees;
    mu: cosine of the angle to the line of sight."""

    def __init__(self, lat0=0.0, lon0=0.0, size=512, rad=RAD, k=None, roll=0.0):
        k = k or SS
        n = size * k
        self.n, self.k = n, k
        self.R = rad * n / 2
        g = (np.arange(n, dtype=F) + 0.5 - n / 2) / self.R
        x, y = np.meshgrid(g, -g)
        r = np.hypot(x, y)
        self.r = r
        self.alpha = np.clip((1 - r) * self.R + 0.5, 0, 1).astype(F)
        s = np.where(r > 0.9995, 0.9995 / np.maximum(r, 1e-6), 1)
        x, y = x * s, y * s
        z = np.sqrt(np.maximum(0, 1 - x * x - y * y))
        self.V = np.stack([x, y, z]).astype(F)
        self.mu = z.astype(F)
        a, b, c = math.radians(lat0), math.radians(lon0), math.radians(roll)
        rz = np.array([[math.cos(c), -math.sin(c), 0], [math.sin(c), math.cos(c), 0], [0, 0, 1]])
        rx = np.array([[1, 0, 0], [0, math.cos(a), math.sin(a)], [0, -math.sin(a), math.cos(a)]])
        ry = np.array([[math.cos(b), 0, math.sin(b)], [0, 1, 0], [-math.sin(b), 0, math.cos(b)]])
        self.M = (ry @ rx @ rz).astype(F)          # view -> body
        self.P = np.einsum("ij,jhw->ihw", self.M, self.V).astype(F)
        self.lat = np.degrees(np.arcsin(np.clip(self.P[1], -1, 1))).astype(F)
        self.lon = np.degrees(np.arctan2(self.P[0], self.P[2])).astype(F)

    def view(self, lat, lon):
        return self.M.T @ unit(lat, lon)

    def dist(self, lat, lon):
        """Angular distance in degrees from a surface point."""
        c = unit(lat, lon).astype(F)
        d = np.sqrt(sum((self.P[i] - c[i]) ** 2 for i in range(3)))
        return np.degrees(2 * np.arcsin(np.clip(d / 2, 0, 1))).astype(F)

    def bearing(self, lat, lon):
        """Bearing (radians, 0 = north, + = east) of every pixel as seen from a surface point."""
        c = unit(lat, lon)
        e = np.array([math.cos(math.radians(lon)), 0, -math.sin(math.radians(lon))])
        nn = np.cross(c, e)
        return np.arctan2(sum(self.P[i] * F(e[i]) for i in range(3)), sum(self.P[i] * F(nn[i]) for i in range(3)))

    def ell(self, lat, lon, rlat, rlon, ang=0.0):
        """Normalised elliptical distance (1 = edge) from a point, radii in degrees, ang = tilt."""
        d = self.dist(lat, lon); b = self.bearing(lat, lon) - F(math.radians(ang))
        return np.hypot(d * np.sin(b) / rlon, d * np.cos(b) / rlat)

    def map(self, m, lon=None, lat=None):
        """Bilinear sample of an equirectangular map (lon -180..180, lat 90..-90)."""
        lon = self.lon if lon is None else lon
        lat = self.lat if lat is None else lat
        return sample(m, lon, lat)

    def save(self, name, rgb):
        save(name, rgb, self.alpha, self.k)


def sample(m, lon, lat):
    h, w = m.shape[-2:]
    x = (lon + 180) / 360 * w - 0.5
    y = np.clip((90 - lat) / 180 * h - 0.5, 0, h - 1.001)
    x0 = np.floor(x); y0 = np.floor(y)
    fx = (x - x0).astype(F); fy = (y - y0).astype(F)
    xi = x0.astype(np.int32) % w; xj = (xi + 1) % w; yi = y0.astype(np.int32)
    a = m[..., yi, xi] * (1 - fx) + m[..., yi, xj] * fx
    b = m[..., yi + 1, xi] * (1 - fx) + m[..., yi + 1, xj] * fx
    return (a * (1 - fy) + b * fy).astype(F)


class LonLat:
    """Cairo canvas in degrees (x = longitude, y = latitude) that wraps at the date line; grey map 0..1."""

    def __init__(self, w=4096, bg=0.0):
        self.w, self.h = w, w // 2
        self.s = cairo.ImageSurface(cairo.FORMAT_A8, self.w, self.h)
        self.c = cairo.Context(self.s)
        self.c.scale(self.w / 360, -self.h / 180)
        self.c.translate(180, -90)
        self.c.set_line_cap(cairo.LINE_CAP_ROUND); self.c.set_line_join(cairo.LINE_JOIN_ROUND)
        if bg:
            self.c.set_source_rgba(0, 0, 0, bg); self.c.paint()

    def _path(self, pts, closed, curved):
        c = self.c; c.new_path(); n = len(pts)
        if not curved:
            for p in pts:
                c.line_to(*p)
            if closed:
                c.close_path()
            return
        g = (lambda i: pts[i % n]) if closed else (lambda i: pts[max(0, min(n - 1, i))])
        c.move_to(*g(0))
        for i in range(n if closed else n - 1):       # Catmull-Rom as Beziers
            p0, p1, p2, p3 = g(i - 1), g(i), g(i + 1), g(i + 2)
            c.curve_to(p1[0] + (p2[0] - p0[0]) / 6, p1[1] + (p2[1] - p0[1]) / 6,
                       p2[0] - (p3[0] - p1[0]) / 6, p2[1] - (p3[1] - p1[1]) / 6, *p2)
        if closed:
            c.close_path()

    def _wrap(self, pts, fn):
        xs = [p[0] for p in pts]
        for d in (-360, 0, 360):
            if max(xs) + d > -200 and min(xs) + d < 200:
                fn([(x + d, y) for x, y in pts])

    def fill(self, pts, a=1.0, curved=True, erase=False):
        def f(q):
            self._path(q, True, curved)
            self.c.set_operator(cairo.OPERATOR_DEST_OUT if erase else cairo.OPERATOR_OVER)
            self.c.set_source_rgba(0, 0, 0, a); self.c.fill()
        self._wrap(pts, f)

    def line(self, pts, width, a=1.0, curved=True):
        def f(q):
            self._path(q, False, curved)
            self.c.set_operator(cairo.OPERATOR_OVER)
            self.c.set_source_rgba(0, 0, 0, a); self.c.set_line_width(width); self.c.stroke()
        self._wrap(pts, f)

    def get(self, sigma=0):
        self.s.flush()
        b = np.frombuffer(self.s.get_data(), np.uint8).reshape(self.h, self.s.get_stride())[:, :self.w]
        a = b.astype(F) / 255
        return blur(a, sigma) if sigma else a


# ---------------------------------------------------------------- relief
def crater_field(S, craters, floor=0.35, rim=0.16, ejecta=0.10):
    """Height map from craters [(lat, lon, radius_deg, depth)]; also a freshness-weighted ejecta map."""
    h = np.zeros((S.n, S.n), F); e = np.zeros((S.n, S.n), F)
    for la, lo, rd, dep in craters:
        v = S.view(la, lo)
        if v[2] < -0.05:
            continue
        r = math.radians(rd); reach = 2.4 * r * S.R + 2
        cx, cy = (v[0] * S.R + S.n / 2, S.n / 2 - v[1] * S.R)
        x0, x1 = max(0, int(cx - reach)), min(S.n, int(cx + reach) + 1)
        y0, y1 = max(0, int(cy - reach)), min(S.n, int(cy + reach) + 1)
        if x0 >= x1 or y0 >= y1:
            continue
        w = S.V[:, y0:y1, x0:x1]
        d = np.sqrt((w[0] - v[0]) ** 2 + (w[1] - v[1]) ** 2 + (w[2] - v[2]) ** 2) / r
        bowl = np.clip((d - floor) / (1 - floor), 0, 1) ** 1.6 - 1
        inside = np.where(d < 1, bowl, 0)
        rm = np.exp(-((d - 1) / rim) ** 2) * 0.55
        ej = np.where(d > 1, np.exp(-(d - 1) * 2.6), 0) * np.clip((2.4 - d), 0, 1)
        old = h[y0:y1, x0:x1]
        cover = np.clip((1.05 - d) * 6, 0, 1)
        h[y0:y1, x0:x1] = old * (1 - 0.75 * cover) + dep * r * 14 * (inside + rm + ejecta * ej)
        e[y0:y1, x0:x1] += dep * ej
    return h, e


def random_craters(seed, n, rmin, rmax, power=2.0, depth=(0.5, 1.0)):
    """Power-law sizes, uniform over the sphere, biggest first."""
    g = np.random.default_rng(seed)
    u = g.random(n)
    k = 1 - power
    rd = (rmin ** k + u * (rmax ** k - rmin ** k)) ** (1 / k)
    rd = np.sort(rd)[::-1]
    la = np.degrees(np.arcsin(g.uniform(-1, 1, n))); lo = g.uniform(-180, 180, n)
    dp = g.uniform(depth[0], depth[1], n)
    return list(zip(la, lo, rd, dp))


def relief(S, h, directional=0.5, cavity=0.5, sigma=5):
    """Neutral shading factor around 1: weak light from the upper left plus symmetric cavity shading,
    so relief reads without contradicting the day/night overlay the game adds."""
    gy, gx = np.gradient(h * S.R / 14)
    d = np.clip(0.7 * (gx + gy), -3, 3) * np.clip(S.mu * 1.6, 0.15, 1)
    c = np.clip(h - blur(h, sigma), -1.2, 1.2) * np.clip(S.mu * 1.5, 0, 1)
    return (1 + directional * 0.32 * np.tanh(d * 1.2) + cavity * 0.55 * c).astype(F)


def rays(S, lat, lon, length, seed, n=26, width=0.10, core=1.6):
    """Bright crater ray system, 0..1: thin uneven streaks along great circles from the crater."""
    d = S.dist(lat, lon); b = S.bearing(lat, lon)
    g = np.random.default_rng(seed)
    out = np.zeros_like(d)
    wob = 0.10 * fbm(S.P, 5, 4, seed + 5)
    for _ in range(n):
        a = g.uniform(-math.pi, math.pi); w = width * g.uniform(0.3, 1.0); L = length * g.uniform(0.35, 1.0) ** 1.3
        da = np.abs((b - a + wob * 0.6 + math.pi) % (2 * math.pi) - math.pi)
        out = np.maximum(out, np.exp(-(da / w) ** 2) * np.clip(1 - d / L, 0, 1) ** 0.75 * g.uniform(0.45, 1.0))
    patch = 0.80 + 0.45 * fbm(S.P, 16, 4, seed + 9)
    halo = np.exp(-(d / (core * 2.2)) ** 2)
    return np.clip(out * np.clip(patch, 0.1, 1.2) * smooth(0, core * 1.5, d) + halo, 0, 1).astype(F)


# ---------------------------------------------------------------- flowing atmospheres
class Flow:
    """Steady wind on the sphere; pixels are traced back along it, so colour patterns get sheared into
    filaments, wrapped around vortices and stay perfectly sharp."""

    def __init__(self, jets, eddies=(), vortices=(), w=1024):
        """jets: function(lat array) -> zonal wind (deg per unit time, + = east).
        eddies: [(freq, strength, seed, lat_function or None)], vortices: [(lat, lon, rlat, rlon, strength)]
        (positive strength = counter-clockwise on the picture)."""
        h = w // 2
        lat = (90 - (np.arange(h) + 0.5) * 180 / h).astype(F)
        lon = (-180 + (np.arange(w) + 0.5) * 360 / w).astype(F)
        lon, lat = np.meshgrid(lon, lat)
        p = unit(lat, lon).astype(F)
        psi = np.zeros((h, w), F)
        for f, s, sd, fn in eddies:
            psi += s * noise(p, f, sd) * (1 if fn is None else fn(lat))
        for la, lo, ra, ro, s in vortices:
            dx = (lon - lo + 180) % 360 - 180
            q = (dx * np.cos(np.radians(la)) / ro) ** 2 + ((lat - la) / ra) ** 2
            psi += -s * math.sqrt(ra * ro) * np.exp(-q)
        dl = 180 / h
        dlat = -np.gradient(psi, axis=0) / dl
        dlon = (np.roll(psi, -1, 1) - np.roll(psi, 1, 1)) / (2 * dl)
        cs = np.maximum(np.cos(np.radians(lat)), 0.12)
        self.vel = np.stack([(-dlat + jets(lat)) / cs, dlon / cs]).astype(F)

    def back(self, lon, lat, time=1.0, steps=40):
        dt = F(time / steps)
        lon, lat = lon.copy(), lat.copy()
        for _ in range(steps):
            u = sample(self.vel, lon, lat)
            v = sample(self.vel, lon - u[0] * dt / 2, np.clip(lat - u[1] * dt / 2, -89.9, 89.9))
            lon -= v[0] * dt
            lat = np.clip(lat - v[1] * dt, -89.9, 89.9)
        return (lon + 180) % 360 - 180, lat


def stretched(lon, lat, k):
    """Sphere-like coordinates whose noise is elongated k times along longitude."""
    lo = np.radians(lon)
    return np.stack([np.sin(lo) / k * 1.0, np.radians(lat), np.cos(lo) / k]).astype(F)


# ---------------------------------------------------------------- Cairo picture helpers
def canvas(n):
    s = cairo.ImageSurface(cairo.FORMAT_ARGB32, n, n)
    return s, cairo.Context(s)


def surface_rgba(s):
    """Premultiplied (3,h,w), alpha (h,w)."""
    s.flush()
    h, w = s.get_height(), s.get_width()
    b = np.frombuffer(s.get_data(), np.uint8).reshape(h, s.get_stride() // 4, 4)[:, :w].astype(F) / 255
    return np.stack([b[..., 2], b[..., 1], b[..., 0]]), b[..., 3]
