"""Shared toolkit of the Orbix ground art: a small top-down renderer for height fields.

Soils and things on the ground go through the same steps: build a height field and a reflectance map, then light
both the way a drone photograph at dusk is lit: a low warm sun from the upper left with soft cast shadows, a cool
sky that fills the hollows less than the open ground, film response and grain.

Every field is periodic (a torus). Noise comes from Fourier spectra, stones and craters are stamped with wrapped
indices and shadows are traced with np.roll, so soils tile exactly without any blending of seams."""
import math, os, struct, sys, time, zlib
import cairo
import numpy as np

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "../sky"))
from skylib import F, blur, curve, hexc, luma, mix, saturate, shrink, smooth, write_png  # noqa: E402,F401

OUT = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../assets/src/ground"))
OUT = os.environ.get("GROUND_OUT", OUT)
SS = int(os.environ.get("GROUND_SS", 2))        # supersampling of the soils (1 = draft)
SUN = (-0.80, -0.60)                            # towards the sun, picture axes (y down)


# ---------------------------------------------------------------- colour
def lin(v):
    v = np.asarray(v, F)
    return np.where(v <= 0.04045, v / 12.92, ((v + 0.055) / 1.055) ** 2.4).astype(F)


def srgb(v):
    v = np.clip(v, 0, 1)
    return np.where(v <= 0.0031308, v * 12.92, 1.055 * np.maximum(v, 1e-6) ** (1 / 2.4) - 0.055).astype(F)


def C(h):
    """'#rrggbb' as a linear colour that broadcasts over a picture."""
    return lin(hexc(h))[:, None, None]


def ramp(t, stops):
    """Linear-light colour ramp, stops = [(position, '#hex'), ...]."""
    xs = [s[0] for s in stops]
    cs = np.array([lin(hexc(s[1])) for s in stops])
    return np.stack([np.interp(t, xs, cs[:, i]).astype(F) for i in range(3)])


def sat(x, a=0.0, b=1.0):
    return np.clip((x - a) / (b - a), 0, 1)


# ---------------------------------------------------------------- periodic noise
def _lattice(n):
    kx = np.fft.rfftfreq(n) * n; ky = np.fft.fftfreq(n) * n
    return kx[None, :].astype(F), ky[:, None].astype(F)


def _grow(f, m, n):
    """Spectrum of an m-lattice evaluated on an n-lattice (n >= m): exact band-limited upsampling."""
    if m == n:
        return np.fft.irfft2(f, s=(n, n)).astype(F)
    g = np.zeros((n, n // 2 + 1), np.complex64); h = m // 2
    g[:h, :h] = f[:h, :h]; g[-h + 1:, :h] = f[-h + 1:, :h]
    return (np.fft.irfft2(g, s=(n, n)) * (n / m) ** 2).astype(F)


def noise(n, seed, lo, hi, beta=1.0, aniso=None):
    """Gaussian noise with unit deviation, periodic; lo..hi in cycles per tile, amplitude falls as k**-beta.
    aniso = (degrees, factor): features stretched by the factor along that direction. The same seed gives the same
    picture at every resolution."""
    m = 32
    while m < 3 * hi and m < n:
        m *= 2
    r = np.random.default_rng(seed)
    kx, ky = _lattice(m)
    if aniso:
        a = math.radians(aniso[0]); ca, sa = math.cos(a), math.sin(a)
        u = kx * ca + ky * sa; v = -kx * sa + ky * ca
        q = np.hypot(u * aniso[1] ** 0.5, v / aniso[1] ** 0.5)
    else:
        q = np.hypot(kx, ky)
    q = np.maximum(q, 1e-3)
    s = q ** -beta * smooth(lo * 0.6, lo * 1.1, q) * (1 - smooth(hi * 0.85, hi * 1.25, q))
    f = np.fft.rfft2(r.standard_normal((m, m)).astype(F)) * s
    f[0, 0] = 0; f[m // 2, :] = 0; f[:, m // 2] = 0
    out = _grow(f, m, n)
    return out / max(out.std(), 1e-9)


def ridged(n, seed, lo, octaves=5, gain=0.55, sharp=1.5, aniso=None):
    """0..1, thin branching ridges."""
    s = 0; amp = 1.0; tot = 0; w = 1.0
    for i in range(octaves):
        k = lo * 2.0 ** i
        v = (1 - np.minimum(1, np.abs(noise(n, seed * 41 + i, k, k * 1.9, 0.5, aniso)) * 0.75)) ** (2 * sharp) * w
        s = s + amp * v; tot += amp; amp *= gain
        w = np.clip(v * 1.7, 0.1, 1)
    return (s / tot).astype(F)


def waves(n, seed, deg, k, spread=0.16, tidy=6, bend=0.0):
    """Wind ripples: phase and strength of a wave train with k crests per tile, running towards deg, with the
    forks and dead ends of real sand. More tidy = longer unbroken crests."""
    r = np.random.default_rng(seed)
    m = 64
    while m < 5 * k and m < n:
        m *= 2
    kx = (np.fft.fftfreq(m) * m).astype(F)[None, :]; ky = (np.fft.fftfreq(m) * m).astype(F)[:, None]
    a = math.radians(deg)
    gx, gy = kx - k * math.cos(a), ky - k * math.sin(a)
    al = gx * math.cos(a) + gy * math.sin(a); ac = -gx * math.sin(a) + gy * math.cos(a)
    g = np.exp(-(al / (k * spread)) ** 2 - (ac / (k * (spread * 1.6 + bend))) ** 2)
    z = np.fft.ifft2(np.fft.fft2(r.standard_normal((m, m)) + 1j * r.standard_normal((m, m))) * g)
    for _ in range(tidy):
        z = np.fft.ifft2(np.fft.fft2(z / np.maximum(np.abs(z), 1e-9)) * g)
    z /= np.abs(z).mean()
    f = np.fft.fft2(z); h = m // 2
    if n > m:
        G = np.zeros((n, n), np.complex64)
        G[:h, :h] = f[:h, :h]; G[:h, -h + 1:] = f[:h, -h + 1:]; G[-h + 1:, :h] = f[-h + 1:, :h]; G[-h + 1:, -h + 1:] = f[-h + 1:, -h + 1:]
        z = np.fft.ifft2(G) * (n / m) ** 2
    return np.angle(z).astype(F), np.abs(z).astype(F)


def crest(ph, lee=0.3, sharp=1.0):
    """Asymmetric ripple profile 0..1 from a phase: a long windward slope, a short lee side."""
    t = (ph / (2 * math.pi)) % 1.0
    up = t / (1 - lee); dn = (1 - t) / lee
    v = np.minimum(up, dn)
    return (0.5 - 0.5 * np.cos(np.pi * np.clip(v, 0, 1))) ** sharp


def sample(f, x, y):
    """Bilinear, wrapped sample at pixel positions."""
    n = f.shape[-1]
    x0 = np.floor(x); y0 = np.floor(y)
    fx = (x - x0).astype(F); fy = (y - y0).astype(F)
    xi = x0.astype(np.int32) % n; yi = y0.astype(np.int32) % n
    xj = (xi + 1) % n; yj = (yi + 1) % n
    a = f[..., yi, xi]; a = a + (f[..., yi, xj] - a) * fx
    b = f[..., yj, xi]; b = b + (f[..., yj, xj] - b) * fx
    return a + (b - a) * fy


def grid(n):
    g = np.arange(n, dtype=F)
    return np.meshgrid(g, g)


def warp(f, u, v):
    """f seen through a displacement of (u, v) tiles."""
    n = f.shape[-1]
    x, y = grid(n)
    return sample(f, x + u * n, y + v * n)


def cells(n, k, seed, jitter=0.8, u=None, v=None, squash=1.0):
    """Cracks and plates: about k x k*squash cells per tile. Returns (distance to the border, distance to the
    centre, random number of the cell, offset x, offset y), distances in tiles; u, v = displacement in tiles."""
    ny = max(2, int(round(k * squash)))
    r = np.random.default_rng(seed)
    px = 0.5 + (r.random((ny, k)).astype(F) - 0.5) * jitter; py = 0.5 + (r.random((ny, k)).astype(F) - 0.5) * jitter
    px[::2] += 0.25; px[1::2] -= 0.25            # brick order, closer to hexagons
    val = r.random((ny, k)).astype(F)
    x, y = grid(n)
    x = (x + 0.5) / n; y = (y + 0.5) / n
    if u is not None:
        x = x + u; y = y + v
    x = x * k; y = y * ny
    bx = np.floor(x - 0.5).astype(np.int32); by = np.floor(y - 0.5).astype(np.int32)
    sx, sy = F(1 / k), F(1 / ny)
    big = F(9)
    f1 = np.full((n, n), big); f2 = f1.copy(); id1 = np.zeros((n, n), F)
    ax = np.zeros((n, n), F); ay = ax.copy(); cx = ax.copy(); cy = ax.copy()
    for j in range(-1, 3):
        for i in range(-1, 3):
            iy = (by + j) % ny; ix = (bx + i) % k
            dx = (bx + i + px[iy, ix] - x) * sx; dy = (by + j + py[iy, ix] - y) * sy
            d = dx * dx + dy * dy
            near = d < f1; second = (d < f2) & ~near
            f2 = np.where(near, f1, np.where(second, d, f2))
            cx = np.where(near, ax, np.where(second, dx, cx)); cy = np.where(near, ay, np.where(second, dy, cy))
            f1 = np.where(near, d, f1); ax = np.where(near, dx, ax); ay = np.where(near, dy, ay)
            id1 = np.where(near, val[iy, ix], id1)
    ex, ey = cx - ax, cy - ay
    border = ((ax + cx) * ex + (ay + cy) * ey) / (2 * np.sqrt(ex * ex + ey * ey) + 1e-9)
    return border.astype(F), np.sqrt(f1), id1, -ax, -ay


# ---------------------------------------------------------------- stamping (heights in metres, sizes in pixels)
def _win(n, x, y, reach):
    x0, x1 = int(math.floor(x - reach)), int(math.ceil(x + reach)) + 1
    y0, y1 = int(math.floor(y - reach)), int(math.ceil(y + reach)) + 1
    gx = np.arange(x0, x1); gy = np.arange(y0, y1)
    return np.ix_(gy % n, gx % n), (gx - x).astype(F)[None, :], (gy - y).astype(F)[:, None]


def stone(r, dx, dy, rad, round_=0.12, flat=0.6, long=1.35):
    """Height of a broken stone of radius rad above its base: the inside of random planes, edges worn by round_."""
    a = r.uniform(0, 2 * math.pi); ca, sa = math.cos(a), math.sin(a)
    st = r.uniform(1, long)
    u = (dx * ca + dy * sa) / (rad * st ** 0.5); v = (-dx * sa + dy * ca) * st ** 0.5 / rad
    k = r.integers(5, 9)
    an = np.sort(r.uniform(0, 2 * math.pi, k)) * 0.45 + np.linspace(0, 2 * math.pi, k, endpoint=False) * 0.55 + r.uniform(0, 6)
    top = flat * r.uniform(0.75, 1.25)
    hs = [top + r.uniform(-0.28, 0.28) * u + r.uniform(-0.28, 0.28) * v]
    for t in an:
        steep = r.uniform(0.9, 2.6); d = r.uniform(0.78, 1.0)
        hs.append((d - u * math.cos(t) - v * math.sin(t)) * steep)
    for _ in range(int(r.integers(2, 5))):
        t = r.uniform(0, 2 * math.pi)
        hs.append(top * r.uniform(0.8, 1.05) + (r.uniform(0.1, 0.5) - u * math.cos(t) - v * math.sin(t)) * r.uniform(0.35, 0.9))
    if round_ <= 0:
        return np.minimum.reduce(hs)
    s = 0
    for h in hs:
        s = s + np.exp(np.clip(-h / round_, -30, 30))
    return -np.log(s) * round_


def power(r, n, lo, hi, p):
    """n sizes, number larger than x falls as x**-p."""
    u = r.random(n)
    return (lo ** -p + u * (hi ** -p - lo ** -p)) ** (-1 / p)


def scatter(r, n, count, dens=None):
    """Positions on the tile, optionally with a probability map in 0..1 (any size)."""
    if dens is None:
        return r.random(count) * n, r.random(count) * n
    m = dens.shape[0]; xs, ys = [], []; got = 0
    while got < count:
        x = r.random(count * 2); y = r.random(count * 2)
        ok = r.random(count * 2) < dens[(y * m).astype(int) % m, (x * m).astype(int) % m]
        xs.append(x[ok]); ys.append(y[ok]); got += int(ok.sum())
    return np.concatenate(xs)[:count] * n, np.concatenate(ys)[:count] * n


class Stones:
    """Stones laid on a height field h (metres per height unit, px = metres per pixel). tone holds a random number
    per stone, mask where stones show."""

    def __init__(self, h, px):
        self.h, self.px, self.n = h, px, h.shape[0]
        self.mask = np.zeros_like(h); self.tone = np.full_like(h, 0.5)

    def add(self, seed, count, lo, hi, p=2.2, dens=None, flat=0.6, sink=0.25, round_=0.12, long=1.35, pile=False):
        """lo, hi = radius in metres; pile = stones rest on each other instead of on the ground."""
        r = np.random.default_rng(seed); n = self.n
        rad = np.sort(power(r, count, lo, hi, p))
        if not pile:
            rad = rad[::-1]
        xs, ys = scatter(r, n, count, dens)
        for x, y, rm in zip(xs, ys, rad):
            q = rm / self.px
            if q < 0.35:
                continue
            w, dx, dy = _win(n, x, y, q * 1.45 + 1)
            if q < 2.2:
                e = r.uniform(0.7, 1.3)
                s = flat * (1 - (dx * dx * e + dy * dy / e) / (q * q))
            else:
                s = stone(r, dx, dy, q, round_, flat, long)
            old = self.h[w]
            base = old[old.shape[0] // 2, old.shape[1] // 2] if not pile else float(old.mean())
            new = base + (s - sink * flat) * rm
            on = np.clip((new - old) / (0.18 * rm) + 0.0, 0, 1) * (s > 0)
            self.h[w] = np.where((s > 0) & (new > old), new, old)
            self.mask[w] = np.maximum(self.mask[w] * (1 - on * 0.999), on)
            self.tone[w] = mix(self.tone[w], F(r.random()), on)
        return self


def crater(h, x, y, rad, px, fresh, r, floor=None):
    """Bowl, raised rim and thrown-out ground; rad in pixels, fresh 0..1 (old craters are shallow and soft)."""
    n = h.shape[0]
    w, dx, dy = _win(n, x, y, rad * 2.6 + 1)
    a = np.arctan2(dy, dx); wob = 0
    for k in range(2, 6):
        wob = wob + r.uniform(-1, 1) / k * np.cos(k * a + r.uniform(0, 6.3))
    d = np.hypot(dx, dy) / (rad * (1 + 0.07 * wob))
    depth = 0.34 * rad * px * (0.12 + 0.88 * fresh)
    rim = depth * (0.10 + 0.20 * fresh)
    soft = 0.10 + 0.34 * (1 - fresh)
    bowl = -(depth + rim) * (1 - np.clip(d, 0, 1) ** 2) ** (1.0 + 0.6 * (1 - fresh)) + rim
    out = rim * np.maximum(d, 1) ** -3.2 * (1 - smooth(1.6, 2.5, d))
    t = smooth(1 - soft, 1 + soft, d)
    prof = bowl * (1 - t) + out * t
    old = h[w]
    lvl = float((old * (d < 1)).sum() / max((d < 1).sum(), 1))
    cover = (1 - smooth(0.75, 1.15, d)) * (0.35 + 0.5 * fresh)
    h[w] = old + (lvl - old) * cover + prof


def carve(h, seed, drops=24000, steps=70, px=0.08, strength=0.3, n=512):
    """Running water on a coarse copy: vectorised drops that dig on slopes and settle in hollows. Returns the change
    of height (coarse, metres) and the density of the tracks."""
    r = np.random.default_rng(seed)
    k = h.shape[0] // n
    H = shrink(h, k).astype(np.float64); H0 = H.copy(); track = np.zeros((n, n))
    x = r.random(drops) * n; y = r.random(drops) * n
    vx = np.zeros(drops); vy = np.zeros(drops); load = np.zeros(drops); w = np.ones(drops)
    for _ in range(steps):
        xi = np.floor(x).astype(int); yi = np.floor(y).astype(int)
        fx = x - xi; fy = y - yi; xi %= n; yi %= n; xj = (xi + 1) % n; yj = (yi + 1) % n
        a, b, c, d = H[yi, xi], H[yi, xj], H[yj, xi], H[yj, xj]
        gx = ((b - a) * (1 - fy) + (d - c) * fy) / px; gy = ((c - a) * (1 - fx) + (d - b) * fx) / px
        vx = vx * 0.72 - gx * 0.9; vy = vy * 0.72 - gy * 0.9
        s = np.hypot(vx, vy) + 1e-6; m = np.minimum(1, s * 6)
        cap = np.minimum(s, 1.2) * w * 0.012
        dz = np.where(load > cap, (load - cap) * 0.25, -np.minimum((cap - load) * strength, 0.004))
        load -= dz
        for iy, ix, q in ((yi, xi, (1 - fx) * (1 - fy)), (yi, xj, fx * (1 - fy)), (yj, xi, (1 - fx) * fy), (yj, xj, fx * fy)):
            np.add.at(H, (iy, ix), dz * q); np.add.at(track, (iy, ix), q * w * (s > 0.02))
        x = (x + vx / s * m) % n; y = (y + vy / s * m) % n; w *= 0.985
    H = blur(H, 0.7)
    return (H - H0).astype(F), track.astype(F)


def up(a, n):
    """Smooth periodic enlargement."""
    m = a.shape[-1]
    return a.astype(F) if m == n else _grow(np.fft.rfft2(a.astype(F)).astype(np.complex64), m, n)


class Ink:
    """Cairo canvas on the torus: whatever crosses an edge comes back on the other side. Coordinates in tiles."""

    def __init__(self, n, colour=False, back=(0, 0, 0, 0)):
        self.n = n; self.colour = colour
        self.s = cairo.ImageSurface(cairo.FORMAT_ARGB32 if colour else cairo.FORMAT_A8, n, n)
        self.c = cairo.Context(self.s)
        self.c.set_source_rgba(*back); self.c.paint()
        self.c.set_line_cap(cairo.LINE_CAP_ROUND); self.c.set_line_join(cairo.LINE_JOIN_ROUND)

    def _copies(self, pts, pad):
        xs = [p[0] for p in pts]; ys = [p[1] for p in pts]
        for i in (-1, 0, 1):
            for j in (-1, 0, 1):
                if max(xs) + i + pad > 0 and min(xs) + i - pad < 1 and max(ys) + j + pad > 0 and min(ys) + j - pad < 1:
                    yield i, j

    def line(self, pts, width, rgba):
        """width in tiles"""
        c, n = self.c, self.n
        c.set_source_rgba(*rgba); c.set_line_width(width * n)
        for i, j in self._copies(pts, width):
            c.new_path()
            for x, y in pts:
                c.line_to((x + i) * n, (y + j) * n)
            c.stroke()

    def poly(self, pts, rgba):
        c, n = self.c, self.n
        c.set_source_rgba(*rgba)
        for i, j in self._copies(pts, 0):
            c.new_path()
            for x, y in pts:
                c.line_to((x + i) * n, (y + j) * n)
            c.close_path(); c.fill()

    def get(self):
        self.s.flush(); n = self.n
        if self.colour:
            b = np.frombuffer(self.s.get_data(), np.uint8).reshape(n, self.s.get_stride() // 4, 4)[:, :n].astype(F) / 255
            return np.stack([b[..., 2], b[..., 1], b[..., 0]]), b[..., 3].copy()
        return np.frombuffer(self.s.get_data(), np.uint8).reshape(n, self.s.get_stride())[:, :n].astype(F) / 255


def crack(r, x, y, deg, length, wob=0.25, step=0.004):
    """A long, nearly straight fracture that wanders and jumps a little."""
    a = math.radians(deg); pts = [(x, y)]; t = 0; d = 0
    while t < length:
        d = d * 0.93 + r.normal(0, wob * 0.35)
        if r.random() < 0.02:
            d += r.normal(0, wob * 2)
        x += math.cos(a + d) * step; y += math.sin(a + d) * step; t += step
        pts.append((x, y))
    return pts


# ---------------------------------------------------------------- light
def horizon(h, step, levels, direction=SUN):
    """Height of the shadow ceiling over every pixel for a ray that climbs `step` per pixel towards the sun."""
    s = h.copy()
    for m in range(levels):
        ox = int(round(-direction[0] * 2 ** m)); oy = int(round(-direction[1] * 2 ** m))
        s = np.maximum(s, np.roll(s, (oy, ox), (0, 1)) - F(step * math.hypot(ox, oy)))
    return s


def shadow(h, px, elev, levels=8, soft=0.35, rays=5):
    """Sunlight that arrives, 0..1; penumbra from several sun heights."""
    out = 0
    for t in np.linspace(-1, 1, rays):
        st = math.tan(math.radians(elev * (1 + soft * t))) * px
        out = out + 1 - np.clip((horizon(h, st, levels) - h) / (st * 1.6), 0, 1)
    return (out / rays).astype(F)


def occlusion(h, px, radii=(2, 6, 18, 50), gain=1.0):
    """Sky that a point sees, 0..1, from the height missing against its surroundings (radii in pixels)."""
    o = 0
    for i, q in enumerate(radii):
        o = o + np.clip((blur(h, q) - h) / (q * px), -0.18, 1.2) * (1.0, 0.95, 0.9, 0.8, 0.7)[i]
    return np.exp(-np.maximum(o, -0.25) * 1.5 * gain).astype(F)


def slope(h, px):
    gx = (np.roll(h, -1, 1) - np.roll(h, 1, 1)) / F(2 * px)
    gy = (np.roll(h, -1, 0) - np.roll(h, 1, 0)) / F(2 * px)
    return gx.astype(F), gy.astype(F)


def light(h, albedo, px, elev=22, levels=8, sun="#ffe2bd", sky="#93a9c9", sunk=1.0, skyk=0.42, gloss=None, rough=0.35,
          glow=None, ao=1.0, soft=0.35, radii=(2, 6, 18, 50), wrapk=0.10, spec=1.0):
    """Radiance of the ground. gloss: 0..1 map of wet or icy surface. glow: light given off by the ground."""
    gx, gy = slope(h, px)
    inv = 1 / np.sqrt(gx * gx + gy * gy + 1)
    ce, se = math.cos(math.radians(elev)), math.sin(math.radians(elev))
    lx, ly = SUN[0] * ce, SUN[1] * ce
    ndl = (-gx * lx - gy * ly + se) * inv
    d = np.clip((ndl + wrapk) / (1 + wrapk), 0, None) * shadow(h, px, elev, levels, soft)
    occ = occlusion(h, px, radii, ao)
    # the western sky after sunset is brighter than the eastern one
    side = 0.80 + 0.20 * inv + 0.22 * (gx * -SUN[0] + gy * -SUN[1]) * -inv
    s_c, k_c = C(sun) * (sunk / se), C(sky) * skyk / 0.4
    direct = s_c * d
    out = albedo * (direct + k_c * occ * side)
    bounce = np.stack([blur(c, 10) for c in albedo * direct])
    out += albedo * bounce * 0.55 * (1.15 - np.clip(occ, 0, 1))
    if gloss is not None:
        hx, hy, hz = lx, ly, se + 1
        q = math.sqrt(hx * hx + hy * hy + hz * hz)
        ndh = np.clip((-gx * hx - gy * hy + hz) * inv / q, 0, 1)
        a = rough * rough
        D = a * a / (math.pi * (ndh * ndh * (a * a - 1) + 1) ** 2)
        fres = 0.03 + 0.22 * (1 - np.clip(inv, 0.3, 1)) ** 2
        out += gloss * spec * (s_c * d / np.maximum(se, 0.1) * np.minimum(D, 12) * 0.045 + k_c * occ * fres * (0.8 + 0.6 * side) * 1.1)
    if glow is not None:
        out = out + glow
    return out.astype(F)


def film(rad, mean=0.17, contrast=1.0, toe=0.0, even=0.75, seed=1, grain=0.010, k=None, sat_=1.0, keep=None):
    """From radiance to a finished sRGB picture: exposure, evened-out large scale brightness (so that a repeated tile
    does not show a pattern), shoulder, reduction, grain. keep = radiance that is left out of the evening."""
    k = k or SS
    l = luma(rad if keep is None else rad - keep)
    n = l.shape[0]
    if even:
        b = blur(l, n / 11)
        rad = rad * ((b.mean() / np.maximum(b, 1e-6)) ** even)
    rad = rad * (mean / float(np.median(l)))
    x = rad ** contrast * mean ** (1 - contrast) if contrast != 1 else rad
    x = np.maximum(x - toe, 0)
    x = shrink(x, k)
    x = x * (1 + x / 2.2) / (1 + x)              # soft shoulder, white at about 2.2
    if sat_ != 1:
        x = np.maximum(saturate(x, sat_), 0)
    y = srgb(x)
    r = np.random.default_rng(seed); m = y.shape[-1]
    g = blur(r.standard_normal((m, m)).astype(F), 0.55); g /= g.std()
    cg = np.stack([blur(r.standard_normal((m, m)).astype(F), 0.8) for _ in range(3)]); cg /= cg.std()
    return np.clip(y + (g * 0.85 + cg * 0.5) * grain, 0, 1)


# ---------------------------------------------------------------- files
def put(name, rgb, alpha=None):
    os.makedirs(OUT, exist_ok=True)
    write_png(os.path.join(OUT, name + ".png"), rgb, alpha)


def put_height(name, h, size=512):
    """8-bit grey height map, full range between the 0.3 and 99.7 percentiles."""
    h = shrink(h, h.shape[0] // size)
    a, b = np.percentile(h, (0.3, 99.7))
    g = np.clip((h - a) / (b - a), 0, 1)
    w, hh = size, size
    img = (g * 255 + 0.5).astype(np.uint8)
    raw = np.zeros((hh, w + 1), np.uint8); raw[:, 0] = 2; raw[0, 1:] = img[0]; raw[1:, 1:] = img[1:] - img[:-1]

    def chunk(t, d):
        return struct.pack(">I", len(d)) + t + d + struct.pack(">I", zlib.crc32(t + d))
    with open(os.path.join(OUT, name + ".png"), "wb") as f:
        f.write(b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", w, hh, 8, 0, 0, 0, 0))
                + chunk(b"IDAT", zlib.compress(raw.tobytes(), 9)) + chunk(b"IEND", b""))


def read(path):
    """PNG as (rgb straight, alpha) floats."""
    s = cairo.ImageSurface.create_from_png(path)
    h, w = s.get_height(), s.get_width()
    f = s.get_format()
    if f == cairo.FORMAT_A8:
        b = np.frombuffer(s.get_data(), np.uint8).reshape(h, s.get_stride())[:, :w].astype(F) / 255
        return np.stack([b] * 3), np.ones((h, w), F)
    b = np.frombuffer(s.get_data(), np.uint8).reshape(h, s.get_stride() // 4, 4)[:, :w].astype(F) / 255
    a = b[..., 3] if f == cairo.FORMAT_ARGB32 else np.ones((h, w), F)
    rgb = np.stack([b[..., 2], b[..., 1], b[..., 0]]) / np.maximum(a, 1e-4)
    return rgb, a


def run(table):
    """script.py [name ...]; without names everything is drawn."""
    for name in sys.argv[1:] or list(table):
        t = time.time(); table[name](); print(f"{name:14s} {time.time() - t:5.1f}s", flush=True)
