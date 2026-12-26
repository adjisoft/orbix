"""Star photospheres (opaque discs) and the tintable corona."""
from skylib import *
from planets_outer import bump


def groups(S, seed, n, lat_band, size, spread=5):
    """Active regions: [(lat, lon, radius)] with a leader, a follower and pores."""
    g = np.random.default_rng(seed); out = []
    for _ in range(n):
        la = g.choice([-1, 1]) * g.uniform(*lat_band); lo = g.uniform(-68, 68); r = size * g.uniform(.45, 1.0)
        out.append((la, lo, r))
        if g.random() < .8:
            out.append((la + g.uniform(1, 2) * np.sign(la), lo - g.uniform(2.0, 3.2) * r * .9 - 1, r * g.uniform(.45, .8)))
        for _ in range(int(g.integers(3, 8))):
            out.append((la + g.normal(0, .35) * spread, lo - g.uniform(-.2, 1.1) * spread * 1.4, r * g.uniform(.08, .28)))
    return out


def star(name, seed, cols, gran=28, gran_amp=.10, mott=.05, limb=.55, spots=(), spot_dark="#5a2c12", spot_amt=.8, facula=.25, plage=.0, filaments=0, swirl=0.0, extra=None, blot=0.0, hot=False):
    """cols: ramp from the darkest lanes to the brightest cells; limb: strength of limb darkening."""
    S = Sphere(0, 0); P = S.P
    n1 = fbm(P, 2.6, 6, seed + 1, .55); n2 = fbm(P, 9, 6, seed + 2, .6)
    W = warp(P, .35 / gran, gran * .35, seed + 3, 3)
    a1, a2, v = worley(W, gran, seed + 4)
    cell = np.clip((a2 - a1) * 1.7, 0, 1) ** .6 * (.80 + .40 * v) - .50              # bright cells, dark lanes
    b1, b2, v2 = worley(warp(P, .05, 5, seed + 5), gran * .24, seed + 6)              # supergranulation
    net = smooth(.22, .0, b2 - b1)
    fine = fbm(P, gran * 1.6, 4, seed + 7, .6)
    t = .60 + gran_amp * (1.6 * cell + .45 * fine) + mott * (1.3 * n1 + 1.0 * n2) + .35 * mott * (v2 - .5)
    # magnetic structure around the active regions
    active = np.zeros_like(n1); pen = np.zeros_like(n1); umb = np.zeros_like(n1)
    for la, lo, r in spots:
        d = S.dist(la, lo) / r
        if d.min() > 6:
            continue
        an = S.bearing(la, lo)
        fil = fbm(np.stack([np.cos(an) * 3, np.sin(an) * 3, d * .25]), 3.2, 3, seed + int(lo * 7) % 97 + 40)   # radial penumbral filaments
        dd = d * (1 + .16 * n2 + .10 * fil)
        pen = np.maximum(pen, smooth(1.10, .92, dd) * (.62 + .30 * fil))
        umb = np.maximum(umb, smooth(.55, .40, dd))
        active = np.maximum(active, np.exp(-(d / 3.2) ** 2) * min(1, r / 1.2 + .3))
    pl = smooth(.15, .75, active * (1 + .5 * n2) + .35 * net * active)
    t = t + plage * pl * (.6 + .8 * net)
    t = t + facula * (1 - S.mu) ** 1.4 * net * (.35 + active * 1.3)                    # faculae show near the limb
    if swirl:
        t = t + swirl * (ridged(warp(P, .25, 2.2, seed + 8, 5), 3.2, 6, seed + 9, .55) - .42)
    if blot:
        t = t - blot * smooth(.1, .8, fbm(warp(P, .2, 2, seed + 10), 1.8, 7, seed + 11, .55))
    if filaments:
        g = np.random.default_rng(seed + 12); m = LonLat(2048)
        for _ in range(filaments):
            x, y = g.uniform(-60, 60), g.uniform(-48, 48); pts = [(x, y)]; a = g.uniform(-.5, .5)
            for _ in range(int(g.integers(3, 6))):
                a += g.uniform(-.5, .5); x += 5 * math.cos(a); y += 5 * math.sin(a); pts.append((x, y))
            m.line(pts, g.uniform(.5, .9))
        t = t - .22 * sample(m.get(1.5), S.lon + 1.2 * n2, S.lat + 1.2 * n2) * (.7 + .5 * n2)
    t = t + .30 * limb * (S.mu ** 1.1 - .45)                                            # hotter, whiter centre
    c = ramp(t, cols)
    if extra:
        c = extra(S, c, n1, n2)
    c = mix(c, col(spot_dark) * .60 + c * .40, (spot_amt * np.clip(pen, 0, 1))[None])
    c = mix(c, col(spot_dark) * .55, (spot_amt * umb)[None])
    ld = 1 - limb * (1 - np.sqrt(np.maximum(S.mu, 0)) ** 1.1)                          # limb darkening, stronger in blue
    tint = np.stack([ld ** 1.25, ld, ld ** .62]) if hot else np.stack([ld ** .70, ld, ld ** 1.35])
    c = c * tint
    S.save(name, c)


def star_o():
    star("star_o", 10, [(.15, "#6f8df0"), (.40, "#94aefc"), (.60, "#b9cbff"), (.80, "#dfe8ff"), (1.0, "#ffffff")], gran=20, gran_amp=.05, mott=.10, limb=.46, swirl=.24, facula=.1, hot=True)


def star_b():
    star("star_b", 20, [(.15, "#7e9bee"), (.40, "#a5bcfb"), (.60, "#c6d6ff"), (.80, "#e6eeff"), (1.0, "#ffffff")], gran=24, gran_amp=.05, mott=.09, limb=.46, swirl=.16, blot=.10, facula=.1, hot=True)


def star_a():
    star("star_a", 30, [(.15, "#a8bbee"), (.40, "#c6d4f8"), (.60, "#dde6ff"), (.80, "#f1f5ff"), (1.0, "#ffffff")], gran=34, gran_amp=.07, mott=.06, limb=.48, swirl=.06, blot=.07, facula=.1, hot=True)


def star_f():
    star("star_f", 40, [(.15, "#d3c9bd"), (.40, "#ece4d8"), (.60, "#f8f3ea"), (.80, "#fffdf8"), (1.0, "#ffffff")], gran=36, gran_amp=.13, mott=.05, limb=.50, spots=groups(None, 41, 3, (12, 32), 1.5), spot_dark="#6b5a49", facula=.35, plage=.10, filaments=2)


def star_g():
    star("star_g", 50, [(.12, "#d99c50"), (.36, "#f6cb80"), (.55, "#ffe6b2"), (.74, "#fff6dc"), (1.0, "#fffdf4")], gran=32, gran_amp=.13, mott=.055, limb=.58, spots=groups(None, 57, 5, (8, 28), 2.1), spot_dark="#6a3b17", facula=.45, plage=.16, filaments=5)


def star_k():
    star("star_k", 60, [(.10, "#b05c22"), (.36, "#e08a3e"), (.58, "#f8b266"), (.80, "#ffd59a"), (1.0, "#fff0cf")], gran=25, gran_amp=.17, mott=.075, limb=.62, spots=groups(None, 63, 7, (6, 45), 3.2), spot_dark="#5a2609", facula=.40, plage=.16, filaments=6)


def star_m():
    star("star_m", 70, [(.08, "#7e2a10"), (.34, "#b9481d"), (.56, "#e0703a"), (.78, "#f79c60"), (1.0, "#ffcf9c")], gran=17, gran_amp=.19, mott=.12, limb=.66, spots=groups(None, 71, 8, (5, 65), 5.0, 9), spot_dark="#3d1007", facula=.35, plage=.18, filaments=5, blot=.12)


def star_l():
    S = Sphere(6, 0)
    fl = Flow(lambda la: 16 * bump(la, 0, 14) - 9 * bump(la, 26, 7) + 8 * bump(la, 44, 7) - 9 * bump(la, -28, 7) + 8 * bump(la, -46, 7), [(5, 8, 81, None), (12, 3.5, 82, None), (26, 1.2, 83, None)],
              [(-22, 24, 6, 11, 14), (30, -28, 4, 7, -10)], w=2048)
    lo, la = fl.back(S.lon, S.lat, 1.5, 45); P = unit(la, lo).astype(F)
    Q = np.stack([P[0] * .35, P[1] * 1.6, P[2] * .35])
    f1 = fbm(Q, 5, 7, 84, .6); f2 = fbm(P, 12, 6, 85, .62)
    t = .46 + .16 * np.cos(np.radians(la * 8.5 + 20)) + .20 * f1 + .12 * f2 + .10 * bump(la, 0, 8)
    q = np.hypot((S.lon - 24) * .92 / 10, (S.lat + 22) / 5.2)
    t = mix(t, .30 + .12 * np.cos(6 * q), .7 * smooth(1.15, .7, q))
    c = ramp(t, [(0, "#23090e"), (.25, "#4b1418"), (.45, "#7d2a1f"), (.65, "#ad4a2c"), (.85, "#d57643"), (1.05, "#f2a86c")])
    ld = 1 - .62 * (1 - np.sqrt(S.mu)); c = c * np.stack([ld ** .8, ld, ld ** 1.2])
    S.save("star_l", c)


def star_d():
    def shell(S, c, n1, n2):
        g = smooth(.35, 0, abs(S.ell(34, -22, 24, 30) - 1 + .12 * n2))                 # faint magnetic polar cap edge
        return mix(c, col("#ffffff"), (.35 * g + .25 * smooth(1.05, .6, S.ell(34, -22, 24, 30) + .12 * n2))[None])
    star("star_d", 90, [(.15, "#9fb6e6"), (.40, "#bccdf3"), (.60, "#d6e2fb"), (.80, "#eef4ff"), (1.0, "#ffffff")], gran=52, gran_amp=.025, mott=.075, limb=.50, swirl=.05, facula=0, extra=shell, hot=True)


def star_wr():
    """Wolf-Rayet: no true surface, only the hot inner wind."""
    star("star_wr", 100, [(.15, "#5f6ff0"), (.40, "#8fa0ff"), (.60, "#c0ccff"), (.80, "#eaf0ff"), (1.0, "#ffffff")], gran=12, gran_amp=.05, mott=.20, limb=.30, swirl=.46, facula=.1, hot=True)


def corona():
    k = SS * 1; n = 512 * k
    g = (np.arange(n, dtype=F) + .5) / (n / 2) - 1
    x, y = np.meshgrid(g, g); r = np.hypot(x, y); th = np.arctan2(y, x)
    u = np.clip((r - .40) / .60, 0, 1)
    ct, st = np.cos(th), np.sin(th)
    # helmet streamers: wide at the base, pinching into long rays; twisted a little with radius
    out = np.zeros_like(r); rng = np.random.default_rng(3)
    wob = .10 * fbm(np.stack([ct * 2, st * 2, r * 2.2]), 1.5, 4, 5)
    for i in range(15):
        a = i * 2 * math.pi / 15 + rng.uniform(-.20, .20); w0 = rng.uniform(.16, .34); L = rng.uniform(.45, 1.0); bend = rng.uniform(-.22, .22)
        d = np.abs((th - a - bend * u + wob * (1 + u) + math.pi) % (2 * math.pi) - math.pi)
        w = w0 * (.25 + .75 * np.exp(-u * 4.5))
        out += rng.uniform(.5, 1) * np.exp(-(d / w) ** 2) * np.exp(-u / (.36 * L)) * .60
    fine = fbm(np.stack([ct * 9, st * 9, r * 1.3]), 1.6, 6, 6, .62)                    # thin radial threads
    big = fbm(np.stack([ct * 2.2, st * 2.2, r * 1.6]), 1.3, 5, 7, .55)
    glow = .85 * np.exp(-u / .055) + .36 * np.exp(-u / .19)
    al = glow * (1 + .18 * big + .16 * fine) + out * (.80 + .60 * fine + .25 * big)
    al = 1 - np.exp(-1.25 * np.maximum(al, 0))
    al *= smooth(1.0, .55, u) * smooth(.985, .90, r)
    inside = np.where(r < .40, .90 * smooth(.30, .40, r), 1)                           # soft start hidden under the star disc
    save("corona", np.ones((3, n, n), F), al * inside, k)


TABLE = dict(star_o=star_o, star_b=star_b, star_a=star_a, star_f=star_f, star_g=star_g, star_k=star_k, star_m=star_m, star_l=star_l, star_d=star_d, star_wr=star_wr, corona=corona)
if __name__ == "__main__":
    run(TABLE)
