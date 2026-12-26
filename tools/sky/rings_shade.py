"""Ring systems (face-on), night-side shade and atmosphere rim."""
from skylib import *

N = 512; K = 4 if SS > 1 else 2


def polar(n=N, k=K):
    g = (np.arange(n * k, dtype=F) + .5) / (n * k / 2) - 1
    x, y = np.meshgrid(g, g)
    return x, y, np.hypot(x, y)


def profile(seed, m, octs):
    """1-D noise over radius with the given numbers of knots, -1..1."""
    g = np.random.default_rng(seed); u = np.linspace(0, 1, m); out = 0
    for n, a in octs:
        out = out + a * np.interp(u, np.linspace(0, 1, n), g.uniform(-1, 1, n))
    return out


def ring(name, inner, tau, colour, seed, clump=.03, edge_fade=.004):
    """tau, colour: functions of the normalised radius array u (0 inner edge .. 1 outer edge)."""
    x, y, r = polar()
    m = 4096; u = np.linspace(0, 1, m)
    a1 = np.clip(tau(u), 0, 1); c1 = colour(u)
    q = np.clip((r - inner) / (.98 - inner), 0, 1)
    al = np.interp(q, u, a1).astype(F)
    c = np.stack([np.interp(q, u, c1[i]) for i in range(3)]).astype(F)
    th = np.arctan2(y, x)
    p = np.stack([np.cos(th) * 1.5, np.sin(th) * 1.5, r * 9])          # clumps smeared along the orbits
    f = fbm(p, 1.6, 4, seed); f2 = fbm(np.stack([np.cos(th) * 4, np.sin(th) * 4, r * 60]), 1.5, 3, seed + 1)
    al = al * (1 + clump * (f + f2)); c = c * (1 + clump * .8 * f2)[None]
    px = 2 / (N * K)
    al = al * smooth(inner - px, inner + edge_fade, r) * smooth(.98 + px, .98 - px, r)
    save(name, c, al, K)


def saturn_ring():
    # canvas radius r maps to r / 0.98 * 136775 km, so gaps sit at their true places
    R0 = .53
    km = lambda u: (R0 + u * (.98 - R0)) / .98 * 136775

    def tau(u):
        k = km(u)
        fine = profile(1, u.size, [(60, .5), (170, .5), (420, .45)]); med = profile(2, u.size, [(14, .6), (34, .5)])
        c = .13 + .10 * smooth(74600, 91900, k) + .07 * fine * .8 + .05 * med
        for g, w, a in ((77870, 160, -.2), (87500, 170, -.25), (88710, 150, .28), (90200, 130, .25), (84950, 140, .2), (81200, 120, .18), (79200, 110, .18)):
            c = c + a * np.exp(-((k - g) / w) ** 2)
        b = curve(k, [(91975, .55), (94500, .62), (98500, .70), (99500, .90), (104500, .95), (110000, .97), (116500, .95), (117580, .86)]) + fine * curve(k, [(91975, .20), (99000, .16), (105000, .06), (117580, .06)])
        cas = .10 + .07 * fine + .05 * np.sin((k - 117580) / 330)
        a = curve(k, [(122170, .80), (124000, .72), (129000, .64), (133000, .62), (136775, .58)]) + .07 * fine + .04 * med
        t = np.where(k < 91975, c, np.where(k < 117580, b, np.where(k < 122170, cas, a)))
        t = t * (1 - .97 * np.exp(-((k - 133589) / 235) ** 4)) * (1 - .85 * np.exp(-((k - 136505) / 95) ** 2))      # Encke, Keeler
        t = t * (1 - .85 * np.exp(-((k - 117930) / 200) ** 2))                                                            # Huygens gap
        return np.clip(t, .02, .98)

    def colour(u):
        k = km(u); fine = profile(3, u.size, [(40, .5), (130, .5), (380, .4)])
        c = ramp(k, [(74000, "#6f655a"), (91500, "#8d8172"), (92200, "#b09a78"), (98000, "#c9b08a"), (105000, "#e0c9a2"), (112000, "#ead6b1"), (117500, "#d8c29d"), (117800, "#84796b"), (122000, "#92877a"), (122400, "#cdbda0"), (129000, "#c4b59b"), (136700, "#b9ac96")])
        return np.clip(c * (1 + .10 * fine), 0, 1)
    ring("ring_saturn", R0, tau, colour, 11, .02)


def uranus_ring():
    R0 = .60                                                             # narrow dark rings; radii scaled 41,800..51,150 km
    rk = [(41837, 1.6, .55), (42234, 1.7, .55), (42571, 1.7, .5), (44718, 3.0, .75), (45661, 3.0, .75), (47176, 1.8, .45), (47627, 2.4, .65), (48300, 3, .70), (50024, 1.5, .35), (51149, 7.5, .96)]
    pos = lambda k: (k - 41600) / (51320 - 41600)

    def tau(u):
        t = .045 + .035 * profile(4, u.size, [(12, .6), (60, .5), (200, .4)])
        for k, w, a in rk:
            t = np.maximum(t, a * np.exp(-((u - pos(k)) / (w * .0028)) ** 4))
        return np.clip(t, .012, 1)
    ring("ring_uranus", R0, tau, lambda u: ramp(u + .02 * profile(5, u.size, [(50, 1)]), [(0, "#7d8084"), (.5, "#8f9296"), (.9, "#a4a7aa"), (1, "#b4b6b8")]), 21, .10)


def dust_ring():
    def tau(u):
        f = profile(6, u.size, [(9, .5), (26, .5), (90, .35), (300, .25)])
        t = .50 * smooth(0, .22, u) * smooth(1, .66, u) + .10 + .22 * f
        for g, w, a in ((.30, .012, .8), (.55, .020, .9), (.78, .010, .7)):
            t = t * (1 - a * np.exp(-((u - g) / w) ** 2)) + .16 * np.exp(-((u - g - 1.9 * w) / (.5 * w)) ** 2)
        return np.clip(t, .03, .85) * smooth(0, .05, u) * smooth(1, .93, u)
    ring("ring_dust", .60, tau, lambda u: np.clip(ramp(u, [(0, "#6b4f3b"), (.3, "#96714f"), (.55, "#a98562"), (.8, "#8a6a52"), (1, "#6a5547")]) * (1 + .12 * profile(7, u.size, [(30, .6), (150, .5)])), 0, 1), 31, .12, .02)


def ice_ring():
    def tau(u):
        f = profile(8, u.size, [(20, .4), (70, .5), (260, .5)])
        t = curve(u, [(0, .25), (.10, .55), (.32, .88), (.36, .90), (.365, .06), (.41, .06), (.415, .80), (.62, .92), (.70, .70), (.705, .12), (.725, .12), (.73, .72), (.90, .50), (.905, .10), (.94, .10), (.945, .70), (1, .60)]) + .14 * f
        return np.clip(t, .03, .97)
    ring("ring_ice", .60, tau, lambda u: np.clip(ramp(u, [(0, "#7f98a8"), (.3, "#bcd3de"), (.5, "#dfecf1"), (.7, "#c9dee8"), (1, "#a9c3d2")]) * (1 + .09 * profile(9, u.size, [(40, .6), (200, .5)])), 0, 1), 41, .03)


def shade():
    x, y, r = polar(); R = RAD
    k = np.where(r > R * .999, R * .999 / np.maximum(r, 1e-6), 1) / R
    nx, ny = x * k, y * k; nz = np.sqrt(np.maximum(0, 1 - nx * nx - ny * ny))
    t = math.radians(12)                                                  # star slightly in front, so the lit part is a bit over half
    mu = nx * math.cos(t) + nz * math.sin(t)
    lit = np.clip((mu + .12) / .68, 0, 1)
    lit = 1 - (1 - lit) ** 2.1                                            # display-space brightness of a Lambert sphere, soft penumbra
    lit = lit * smooth(-.13, .20, mu)
    al = .96 * (1 - lit)
    al = al * np.clip((R - r) * N * K / 2 + .5 + .8 * K, 0, 1)            # 0.8 px wider than the planet: no bright night rim
    save("shade", np.zeros((3, N * K, N * K), F), al, K)


def air():
    x, y, r = polar(); th = np.arctan2(y, x)
    c = np.cos(th)
    day = .05 + .95 * smooth(-.55, .85, c) ** 1.25                       # scattering reaches a little past the terminator
    out = np.exp(-np.maximum(r - .80, 0) / .034) * smooth(.975, .86, r)
    inn = .62 * np.exp(-np.maximum(.80 - r, 0) / .045) + .38 * np.exp(-np.maximum(.80 - r, 0) / .15)
    inn = inn * smooth(.18, .62, r)
    p = np.where(r > .80, out, inn)
    al = .95 * p * day
    save("air", np.ones((3, N * K, N * K), F), al, K)


TABLE = dict(ring_saturn=saturn_ring, ring_uranus=uranus_ring, ring_dust=dust_ring, ring_ice=ice_ring, shade=shade, air=air)
if __name__ == "__main__":
    run(TABLE)
