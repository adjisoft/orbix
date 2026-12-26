"""Top-down modelling for the Orbix ground objects: shapes are laid on a height field (canvas -1..1, y down, heights in
the same unit), then lit by the same light as the soils. Every object also gets the shadow it throws on flat ground."""
from groundlib import *

ELEV = 30                                       # the sun stands a little higher than for the soils: shadows must fit


def rot(x, y, a):
    c, s = math.cos(a), math.sin(a)
    return x * c + y * s, -x * s + y * c


def ngon(cx, cy, r, n, a=0.0, sx=1.0, sy=1.0):
    return [(cx + r * sx * math.cos(a + i * 2 * math.pi / n), cy + r * sy * math.sin(a + i * 2 * math.pi / n)) for i in range(n)]


def move(pts, dx=0, dy=0, a=0.0, k=1.0):
    c, s = math.cos(a), math.sin(a)
    return [(dx + k * (x * c - y * s), dy + k * (x * s + y * c)) for x, y in pts]


class Model:
    def __init__(self, size, ss, seed=1):
        self.size, self.ss, self.seed = size, ss, seed
        n = self.n = size * ss
        self.px = 2 / n
        g = (np.arange(n, dtype=F) + 0.5) * F(self.px) - 1
        self.X, self.Y = np.meshgrid(g, g)
        self.H = np.zeros((n, n), F); self.A = np.zeros((3, n, n), F) + F(0.2)
        self.M = np.zeros((n, n), F); self.G = np.zeros((n, n), F); self.E = np.zeros((3, n, n), F)
        self.T = np.zeros((n, n), F)            # how much weather and dirt shows
        self.r = np.random.default_rng(seed)
        self.grime = np.tanh(noise(n, seed * 13 + 1, 3, size * 0.3, 1.1) * 0.8)
        self.fine = noise(n, seed * 13 + 2, size * 0.10, size * 0.45, 0.4)

    def nz(self, k, lo, hi, beta=1.0, aniso=None):
        return noise(self.n, self.seed * 131 + k, lo, hi, beta, aniso)

    # ---- laying shapes
    def win(self, x0, y0, x1, y1, pad=0.0):
        n = self.n
        a = [int(np.clip((v + 1) / self.px + o, 0, n)) for v, o in ((x0 - pad, -2), (x1 + pad, 3), (y0 - pad, -2), (y1 + pad, 3))]
        return slice(a[2], a[3]), slice(a[0], a[1])

    def lay(self, w, sd, z, col, bev=0.008, gloss=0.0, dirt=0.5, under=False):
        """sd = signed distance (inside negative), z = height of the top, bev = width of the rounded edge."""
        cov = np.clip(0.5 - sd / self.px, 0, 1)
        h = z
        if bev > 0:
            t = np.clip(-sd / bev, 0, 1)
            h = z - bev * (1 - np.sqrt(np.clip(1 - (1 - t) ** 2, 0, 1)))
        old = self.H[w]
        on = (cov if under else cov * (h > old - 1e-5)).astype(F)
        self.H[w] = np.where(on > 0.5, h, old)
        c = C(col) if isinstance(col, str) else col
        q = (slice(None),) + w
        self.A[q] = mix(self.A[q], c, on)
        self.M[w] = np.maximum(self.M[w], on)
        self.G[w] = mix(self.G[w], F(gloss), on); self.T[w] = mix(self.T[w], F(dirt), on)
        self.E[q] *= 1 - on

    def box(self, cx, cy, hw, hh, z, col, a=0.0, r=0.004, **k):
        q = math.hypot(hw, hh)
        w = self.win(cx - q, cy - q, cx + q, cy + q)
        x, y = rot(self.X[w] - cx, self.Y[w] - cy, a)
        dx, dy = np.abs(x) - hw + r, np.abs(y) - hh + r
        self.lay(w, np.hypot(np.maximum(dx, 0), np.maximum(dy, 0)) + np.minimum(np.maximum(dx, dy), 0) - r, z, col, **k)

    def disc(self, cx, cy, rad, z, col, inner=None, **k):
        w = self.win(cx - rad, cy - rad, cx + rad, cy + rad)
        d = np.hypot(self.X[w] - cx, self.Y[w] - cy)
        self.lay(w, d - rad if inner is None else np.maximum(d - rad, inner - d), z, col, **k)

    def dome(self, cx, cy, rad, z0, height, col, bev=0, **k):
        w = self.win(cx - rad, cy - rad, cx + rad, cy + rad)
        d = np.hypot(self.X[w] - cx, self.Y[w] - cy)
        self.lay(w, d - rad, z0 + height * np.sqrt(np.clip(1 - (d / rad) ** 2, 0, 1)), col, bev=bev, **k)

    def poly_sd(self, pts, w):
        x, y = self.X[w], self.Y[w]
        d = np.full(x.shape, 9, F); inside = np.zeros(x.shape, bool)
        for (ax, ay), (bx, by) in zip(pts, pts[1:] + pts[:1]):
            ex, ey = bx - ax, by - ay
            t = np.clip(((x - ax) * ex + (y - ay) * ey) / (ex * ex + ey * ey + 1e-12), 0, 1)
            d = np.minimum(d, (x - ax - ex * t) ** 2 + (y - ay - ey * t) ** 2)
            if ay != by:
                inside ^= ((ay > y) != (by > y)) & (x < ex * (y - ay) / ey + ax)
        d = np.sqrt(d)
        return np.where(inside, -d, d)

    def poly(self, pts, z, col, r=0.0, **k):
        xs, ys = [p[0] for p in pts], [p[1] for p in pts]
        w = self.win(min(xs), min(ys), max(xs), max(ys), r)
        self.lay(w, self.poly_sd(pts, w) - r, z(self.X[w], self.Y[w]) if callable(z) else z, col, **k)

    def tube(self, pts, rad, z, col, rad2=None, flat=1.0, bev=0, **k):
        """Round rod through the points, axis at height z (number or one per point); rad2 = radius at the end."""
        n = len(pts); rad2 = rad if rad2 is None else rad2
        zs = [z] * n if np.isscalar(z) else z
        for i in range(n - 1):
            (ax, ay), (bx, by) = pts[i], pts[i + 1]
            r0 = rad + (rad2 - rad) * i / (n - 1); r1 = rad + (rad2 - rad) * (i + 1) / (n - 1); q = max(r0, r1)
            w = self.win(min(ax, bx), min(ay, by), max(ax, bx), max(ay, by), q)
            x, y = self.X[w], self.Y[w]; ex, ey = bx - ax, by - ay
            t = np.clip(((x - ax) * ex + (y - ay) * ey) / (ex * ex + ey * ey + 1e-12), 0, 1)
            d = np.hypot(x - ax - ex * t, y - ay - ey * t); rr = r0 + (r1 - r0) * t
            self.lay(w, d - rr, zs[i] + (zs[i + 1] - zs[i]) * t + flat * rr * np.sqrt(np.clip(1 - (d / np.maximum(rr, 1e-5)) ** 2, 0, 1)), col, bev=bev, **k)

    def groove(self, pts, width, depth, dark=0.6, closed=False):
        """Panel line cut into whatever is there."""
        p = pts + pts[:1] if closed else pts
        for (ax, ay), (bx, by) in zip(p, p[1:]):
            w = self.win(min(ax, bx), min(ay, by), max(ax, bx), max(ay, by), width)
            x, y = self.X[w], self.Y[w]; ex, ey = bx - ax, by - ay
            t = np.clip(((x - ax) * ex + (y - ay) * ey) / (ex * ex + ey * ey + 1e-12), 0, 1)
            c = np.clip(0.5 - (np.hypot(x - ax - ex * t, y - ay - ey * t) - width / 2) / self.px, 0, 1) * (self.M[w] > 0.5)
            self.H[w] -= (c * depth).astype(F); self.A[(slice(None),) + w] *= (1 - c * dark).astype(F)

    def paint(self, sd_fn, box, col, a=1.0):
        """Flat colour on what is there; sd_fn(x, y) = signed distance."""
        w = self.win(*box); c = np.clip(0.5 - sd_fn(self.X[w], self.Y[w]) / self.px, 0, 1) * a
        self.A[(slice(None),) + w] = mix(self.A[(slice(None),) + w], C(col), c)

    def lamp(self, x, y, rad, col, k=1.0, halo=2.5):
        q = rad * halo * 2.2
        w = self.win(x - q, y - q, x + q, y + q)
        d = np.hypot(self.X[w] - x, self.Y[w] - y) / rad
        e = np.clip(1.4 - d, 0, 1) + 0.22 * np.exp(-(d / halo) ** 2)
        self.E[(slice(None),) + w] += C(col) * (e * k * (self.M[w] > 0.3)).astype(F)

    def stones(self, count, lo, hi, dens=None, col=("#5a5651", "#8a857d"), seed=5, flat=0.6, sink=0.25):
        """Loose rubble; dens = map of probability."""
        st = Stones(self.H, self.px)
        st.add(self.seed * 17 + seed, count, lo, hi, 1.7, None if dens is None else np.clip(shrink(dens.astype(F), 4), 0, 1), flat=flat, sink=sink, round_=0.07)
        self.H = st.h; m = st.mask
        self.A = mix(self.A, mix(C(col[0]), C(col[1]), st.tone), m); self.M = np.maximum(self.M, m)
        self.T = mix(self.T, F(0.4), m); self.G *= 1 - m; self.E *= 1 - m
        return m

    def bury(self, level, soft=0.012):
        """Everything below the level (map of ground height) disappears into the ground."""
        self.M *= smooth(0, soft, self.H - level)
        self.H = np.maximum(self.H - level, 0).astype(F)

    # ---- finishing
    def weather(self, dirt="#6f6558", edge=0.35, low=0.6, grain=0.05, streak=0.10):
        """Dust in the corners, worn bright edges, uneven paint."""
        s = self.ss
        hollow = sat((blur(self.H, 4 * s) - self.H) / (4 * s * self.px), 0.05, 0.8)
        ridge = sat((self.H - blur(self.H, 1.3 * s)) / (1.3 * s * self.px), 0.05, 0.45)
        g = 0.5 + 0.5 * self.grime
        self.A = mix(self.A, C(dirt), np.clip(low * hollow * self.T + 0.55 * self.T * sat(self.grime, 0.0, 1.2), 0, 0.85))
        self.A = self.A * (1 - streak * (1 - g)) * (1 + grain * self.fine)
        self.A = mix(self.A, np.minimum(self.A * 1.9 + 0.03, 0.8), edge * ridge * np.clip(self.T * 1.6, 0, 1))

    def finish(self, name, expo=0.60, shadow_=True, sky="#94a4bc", skyk=0.42, sun="#ffe8cc", ao=1.0, reach=1.0, sat_=0.88, wrapk=0.10, alpha=None, edge=0.03, elev=ELEV):
        s = self.ss
        self.H = np.where(self.M > 0.02, self.H, 0).astype(F)
        rad = light(self.H, self.A, self.px, elev=elev, levels=10, sun=sun, sky=sky, skyk=skyk, gloss=self.G, rough=0.36, ao=ao,
                    radii=(1.5 * s, 4 * s, 10 * s, 24 * s), wrapk=wrapk, soft=0.25)
        x = np.maximum(saturate(rad * expo, sat_), 0)
        x = x * (1 + x / 2.2) / (1 + x) + self.E
        a = np.clip(self.M if alpha is None else alpha, 0, 1)
        cut(name, x, a, s)
        if shadow_:
            cast(name, self.H * F(reach), self.M, self.px, s, edge)


def border(n, px, width):
    """1 inside, 0 on the outermost pixels."""
    g = np.abs((np.arange(n, dtype=F) + 0.5) * F(px) - 1)
    v = 1 - smooth(1 - width, 1 - 2.5 * px, g)
    return v[None, :] * v[:, None]


def cut(name, linrgb, a, k):
    """Reduce with colours weighted by alpha, continue the colour a few pixels outside (no dark fringes), save."""
    n = a.shape[0]
    a = (a * border(n, 2 / n, 0.02 + 8 / n)).astype(F)
    al = shrink(a, k); c = shrink(np.clip(linrgb, 0, 1) * a, k); w = al.copy()
    for _ in range(6):
        hole = w < 1 / 512
        cs, ws = c.copy(), w.copy()
        for ax, d in ((-1, 1), (-1, -1), (-2, 1), (-2, -1)):
            cs += np.roll(c, d, ax); ws += np.roll(w, d, ax)
        c = np.where(hole, cs, c); w = np.where(hole, ws, w)
    rgb = np.where(w > 1e-5, c / np.maximum(w, 1e-5), 0)
    m = al.shape[0]; g = blur(np.random.default_rng(3).standard_normal((m, m)).astype(F), 0.5)
    put(name, srgb(rgb) + g / g.std() * 0.010, al)


def cast(name, h, a, px, k, edge=0.03):
    """Shadow on flat ground: raking to the lower right, sharp at the foot and softer at the far end."""
    lit = 0
    for t in np.linspace(-1, 1, 7):
        st = math.tan(math.radians(ELEV * (1 + 0.16 * t))) * px
        lit = lit + 1 - np.clip(horizon(h, st, 10) / (st * 2.5), 0, 1)
    s = 1 - lit / 7
    s = np.maximum(s, a * (h > 0.004))
    contact = blur(a * np.clip(h / 0.05, 0, 1), 0.022 / px)
    v = np.clip(0.74 * blur(s, 0.8 * k) + 0.40 * contact, 0, 0.84) * border(h.shape[0], px, 0.03 + edge)
    v = shrink(v.astype(F), k)
    put(name + "_shadow", np.zeros((3,) + v.shape, F), v)
