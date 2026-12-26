"""Black hole (ray-traced Schwarzschild light paths), pulsar, asteroids and a comet."""
from skylib import *


def film(x):
    """Soft highlight roll-off."""
    return 1 - np.exp(-x)


WARM = [(.10, "#5a1404"), (.24, "#b23a0a"), (.40, "#f07a22"), (.56, "#ffb35c"), (.74, "#ffe0b0"), (.95, "#fff6ea"), (1.25, "#e6eeff")]


def blackhole(name="blackhole", size=512, half=15.6, tilt=77.5, turn=-14, r_in=5.2, r_out=14.2, stops=WARM, power=8.5, clumps=1.0, puff=0.0):
    k = max(2, SS) if size == 512 else 1; n = size * k
    #                                                         # canvas half width in units of GM/c^2
    g = ((np.arange(n, dtype=F) + .5) / (n / 2) - 1) * half
    X, Y = np.meshgrid(g, -g); X, Y = X.ravel(), Y.ravel()
    inc = math.radians(tilt); roll = math.radians(turn)                   # viewed a little above the disk plane
    X, Y = X * math.cos(roll) - Y * math.sin(roll), X * math.sin(roll) + Y * math.cos(roll)
    D = 60.0
    e_r = np.array([math.sin(inc), 0, math.cos(inc)]); e_x = np.array([0, 1.0, 0]); e_y = np.cross(e_r, e_x)
    pos = np.stack([F(e_r[i] * D) + F(e_x[i]) * X + F(e_y[i]) * Y for i in range(3)]).astype(F)
    d = np.stack([np.full_like(X, F(-e_r[i])) for i in range(3)])
    # photon motion in Cartesian form: a = -3 M h^2 x / r^5 (exact for the shape of Schwarzschild null geodesics)
    h2 = sum(np.cross(pos.T, d.T).T ** 2)
    rgb = np.zeros((3, X.size), F); trans = np.ones(X.size, F); dead = np.zeros(X.size, bool)
    idx = np.arange(X.size)
    rng = np.random.default_rng(1)

    def disk(px, py, vel, order):
        r = np.hypot(px, py); ph = np.arctan2(py, px)
        # spiral-sheared gas: rotate the pattern with the Kepler rate
        a = ph + 3.4 * (r / 6) ** -1.5
        p = np.stack([np.cos(a) * r * .20, np.sin(a) * r * .20, r * .80])
        f = fbm(p, .75, 5, 31, .52); ringn = np.interp(r, np.linspace(4, 15, 90), np.random.default_rng(4).uniform(-1, 1, 90))
        gas = np.clip(.62 + clumps * (.55 * f + .16 * ringn), .03, 1.6)
        prof = smooth(r_in, r_in + .9, r) * smooth(r_out, r_out - 5.6, r)
        T = (r / r_in) ** -.75 * np.maximum(1 - .82 * np.sqrt(r_in / r) * .9, .05) ** .25
        v = np.sqrt(1 / np.maximum(r - 2, .5)); v = np.minimum(v, .68)
        vx, vy = -np.sin(ph) * v, np.cos(ph) * v                         # orbiting; the photon travels along -vel
        gam = 1 / np.sqrt(1 - v * v)
        dop = 1 / (gam * (1 + (vel[0] * vx + vel[1] * vy)))              # vel = backwards ray direction
        grav = np.sqrt(np.maximum(1 - 2 / r, .02))
        z = dop * grav
        inten = power * gas * prof * T ** 2.6 * np.clip(z, .25, 1.9) ** 1.75
        temp = T * np.clip(z, .3, 1.8) ** .85 * (1 + .12 * f)
        colr = ramp(temp, stops)
        tau = np.clip(1.6 * gas * prof, 0, 3.2)
        return colr * inten, 1 - np.exp(-tau)

    steps = 0
    crossings = np.zeros(X.size, np.int8)
    rmin = np.full(X.size, 1e9, F)
    while idx.size and steps < 900:
        r = np.sqrt(sum(pos[i] ** 2 for i in range(3)))
        dt = np.clip(.055 * r, .05, 2.2) * np.where(abs(pos[2]) < 1.0, .7, 1)
        r5 = r ** 5
        acc = -3 * h2 * pos / r5
        mid = d + acc * dt / 2
        new = pos + mid * dt
        r2 = np.sqrt(sum(new[i] ** 2 for i in range(3)))
        nd = mid - 3 * h2 * new / r2 ** 5 * dt / 2
        cross = (pos[2] * new[2] < 0)
        if cross.any():
            j = np.nonzero(cross)[0]
            t = pos[2][j] / (pos[2][j] - new[2][j])
            hx, hy = (pos[i][j] + (new[i][j] - pos[i][j]) * t for i in (0, 1))
            hr = np.hypot(hx, hy); ok = (hr > r_in) & (hr < r_out)
            j, hx, hy = j[ok], hx[ok], hy[ok]
            if j.size:
                vv = mid[:, j]; vv = vv / np.sqrt(sum(vv ** 2))
                e, a = disk(hx, hy, vv, 0)
                q = idx[j]
                rgb[:, q] += e * trans[q] * a * np.where(crossings[q] > 0, 1.25, 1)
                trans[q] *= 1 - a
                crossings[q] += 1
        rmin[idx] = np.minimum(rmin[idx], r2)
        cap = r2 < 2.02
        dead[idx[cap]] = True
        keep = ~cap & ~((r2 > D * 1.05) & (sum(new[i] * nd[i] for i in range(3)) > 0)) & (trans[idx] > .004)
        idx = idx[keep]; pos = new[:, keep]; d = nd[:, keep]; h2 = h2[keep]
        steps += 1
    rgb = rgb.reshape(3, n, n); trans = trans.reshape(n, n); dead = dead.reshape(n, n); rmin = rmin.reshape(n, n)
    # thin photon ring: light that nearly orbited at r = 3 GM/c^2
    pr = np.exp(-np.maximum(rmin - 3.0, 0) / .16) * (~dead) * trans
    rgb += col("#ffd9a8") * (1.5 * blur(pr, .8 * k))[None]
    s = k / 2
    if puff:                                                             # a thick, hot, half transparent flow
        rgb = mix(rgb, blur(rgb, puff * n / 1024), .7)
    bloom = .22 * blur(rgb, 5 * s) + .16 * blur(rgb, 16 * s) + .13 * blur(rgb, 38 * s)
    light = film(1.15 * (rgb + bloom))
    lum = light.max(0)
    cover = np.maximum(1 - trans, dead.astype(F))                        # horizon is opaque black
    gx = (np.arange(n, dtype=F) + .5) / (n / 2) - 1
    x, y = np.meshgrid(gx, gx); fade = smooth(.985, .80, np.maximum(abs(x), abs(y))) * smooth(1.10, .86, np.hypot(x, y))
    al = np.clip(np.maximum(cover, np.minimum(lum * 1.15, 1)), 0, 1) * fade
    save(name, light / np.maximum(al / np.maximum(fade, 1e-3), 1e-3), al, k)


def neutron():
    k = max(2, SS); n = 512 * k; c0 = n / 2
    g = (np.arange(n, dtype=F) + .5) / c0 - 1
    x, y = np.meshgrid(g, g); y = -y; r = np.hypot(x, y)
    tilt = math.radians(27)                                              # magnetic axis from the spin axis (up)
    u = x * math.sin(tilt) + y * math.cos(tilt); v = x * math.cos(tilt) - y * math.sin(tilt)
    pol = np.zeros((3, n, n), F)
    # beams: hollow cones with a bright core, structured along their length
    a = np.abs(u); ang = np.abs(v) / np.maximum(a, 1e-3)
    p = np.stack([v / np.maximum(a, .02) * 2.2, a * 2.2, np.sign(u) * 3])
    f = fbm(p, 1.6, 6, 3, .6)
    fall = np.exp(-a / .52) * smooth(.03, .10, a) * smooth(.985, .72, r)
    core = np.exp(-(ang / .055) ** 2); cone = np.exp(-((ang - .125) / .040) ** 2) * .55 + .30 * np.exp(-(ang / .15) ** 2)
    pol += col("#cfe4ff") * (2.6 * core * fall * (1 + .25 * f))[None] + col("#5d8dff") * (1.5 * cone * fall * (1 + .7 * f))[None]
    # equatorial wind torus of the nebula, seen at a slant around the spin axis
    q = np.hypot(x, y / .34); th = np.arctan2(y / .34, x)
    tor = fbm(np.stack([np.cos(th) * 1.6, np.sin(th) * 1.6, q * 7]), 1.5, 6, 5, .6)
    wis = np.exp(-((q - .47) / .035) ** 2) + .8 * np.exp(-((q - .62) / .05) ** 2) + .55 * np.exp(-((q - .80) / .07) ** 2) + .16 * np.exp(-((q - .5) / .30) ** 2)
    side = .60 + .40 * np.cos(th - .3)
    pol += col("#3f7fd8") * (.40 * wis * side * np.clip(.8 + .9 * tor, 0, 2) * smooth(.97, .75, r) * smooth(.12, .34, q))[None]
    # dipole field lines (Cairo): r = L sin^2(theta)
    s, c = canvas(n); c.translate(c0, c0); c.scale(c0, -c0); c.rotate(-tilt)
    for L, al in ((.16, .80), (.24, .66), (.34, .50), (.47, .36), (.62, .22)):
        for sg in (-1, 1):
            c.new_path()
            for i in range(121):
                t = math.pi * i / 120; rr = L * math.sin(t) ** 2
                (c.line_to if i else c.move_to)(sg * rr * math.sin(t) * 1.25, rr * math.cos(t) * 1.25)
            c.set_source_rgba(.50, .72, 1, al * .70); c.set_line_width(.0042); c.stroke()
    ln, _ = surface_rgba(s)
    pol += blur(ln, .7 * k) * .75 + blur(ln, 5 * k) * .9
    # the star: tiny, blue-white, with hot polar caps
    R = .062
    m = np.sqrt(np.maximum(0, 1 - (r / R) ** 2)); body = np.clip((R - r) * c0 + .5, 0, 1)
    pol += col("#a9c6ff") * (2.2 * np.exp(-np.maximum(r - R, 0) / .030) + .55 * np.exp(-np.maximum(r - R, 0) / .10))[None]
    cap = np.exp(-((np.abs(u) - .050) / .020) ** 2 - (v / .026) ** 2)
    surf = np.stack([.62 + .38 * m, .76 + .24 * m, np.ones_like(m)]) * (.75 + .25 * m) + cap
    light = film(pol)
    light = mix(light, np.clip(surf, 0, 1), body[None])
    al = np.maximum(light.max(0), body)
    al = al * smooth(.995, .90, r)
    save("neutron", light / np.maximum(light.max(0), 1e-3) * np.where(body > .5, 1, 1), al, k)


# ---------------------------------------------------------------- asteroids
def asteroid(i):
    seeds = {1: ((1.0, .74, .82), "#8d857b", 11), 2: ((.62, 1.0, .66), "#7a6f66", 22), 3: ((1.0, .60, .64), "#9a8a78", 33), 4: ((.86, .95, .8), "#6d6c6e", 44), 5: ((.95, .70, .9), "#a08d76", 55), 6: ((.72, 1.0, .74), "#837468", 66)}
    ax, hx, seed = seeds[i]
    n = 128 * 4; g = np.random.default_rng(seed)
    e = (np.arange(n, dtype=F) + .5) / (n / 2) - 1
    x, y = np.meshgrid(e, -e)
    rot = _rotation(g)
    L = np.array([-.60, .62, .50]); L = L / np.linalg.norm(L)
    cr = [(q / np.linalg.norm(q), r, dp) for q, r, dp in ((g.standard_normal(3), .10 + .42 * g.random() ** 2.2, g.uniform(.10, .20)) for _ in range(46))]
    lumps = [(q / np.linalg.norm(q), g.uniform(-.22, .24), g.uniform(.6, 1.1)) for q in g.standard_normal((7, 3))]

    def radius(D):
        """Surface radius along body directions D (3, m)."""
        b = 1 / np.sqrt(sum((D[j] / ax[j]) ** 2 for j in range(3)))
        for q, a, w in lumps:
            b = b * (1 + a * np.exp(-sum((D[j] - F(q[j])) ** 2 for j in range(3)) / (w * w * .5)))
        b = b * (1 + .085 * fbm(D, 1.5, 3, seed, .5) + .022 * fbm(D, 5, 5, seed + 1, .52))
        for q, r, dp in cr:
            d = np.sqrt(sum((D[j] - F(q[j])) ** 2 for j in range(3))) / r
            b = b + r * dp * (np.where(d < 1, np.maximum(d * d - 1, -.85), 0) + .28 * np.exp(-((d - 1) / .16) ** 2))
        return b
    # normalise so the silhouette fills the canvas
    dirs = g.standard_normal((3, 6000)).astype(F); dirs /= np.sqrt(sum(dirs ** 2))
    v = rot.T @ (dirs * radius(dirs)); ext = np.abs(v[:2]).max()
    sc = .935 / ext
    X, Y = x.ravel() / sc, y.ravel() / sc
    z = np.full(X.size, 1.6, F); hit = np.zeros(X.size, bool)

    def field(X, Y, z):
        p = rot @ np.stack([X, Y, z]); rr = np.sqrt(sum(p ** 2)) + 1e-6
        return rr - radius((p / rr).astype(F))
    live = np.nonzero(np.hypot(X, Y) < 1.6)[0]
    for _ in range(46):                                                   # sphere tracing along the view axis
        f = field(X[live], Y[live], z[live])
        z[live] -= np.clip(f * .62, -.05, .25)
        done = np.abs(f) < .0015
        hit[live[done]] = True
        live = live[~done & (z[live] > -1.6)]
        if not live.size:
            break
    h = np.nonzero(hit)[0]; nrm = np.zeros((3, X.size), F); eps = .006
    f0 = field(X[h], Y[h], z[h])
    nx = np.stack([field(X[h] + eps, Y[h], z[h]) - f0, field(X[h], Y[h] + eps, z[h]) - f0, field(X[h], Y[h], z[h] + eps) - f0])
    nrm[:, h] = nx / np.sqrt(sum(nx ** 2) + 1e-12)
    lam = np.clip(sum(nrm[j] * F(L[j]) for j in range(3)), 0, 1)
    sh = np.ones(X.size, F)                                               # soft self shadow
    for t in (.04, .08, .14, .22, .33, .48):
        q = field(X[h] + L[0] * t, Y[h] + L[1] * t, z[h] + L[2] * t)
        sh[h] = np.minimum(sh[h], np.clip(.5 + q * 9 / t * .12 * 6, 0, 1))
    P = rot @ np.stack([X, Y, z])
    tex = 1 + .16 * fbm(P, 3, 6, seed + 3, .6) + .10 * fbm(P, 16, 4, seed + 4)
    sky = .5 + .5 * nrm[1]
    shade = .055 + .055 * sky + 1.18 * lam ** .85 * (.18 + .82 * sh)
    base = col(hx)[:, :, 0] ** 1.5 * 1.35
    c = base * (shade * tex)[None]
    c = np.clip(c, 0, 1) ** (1 / 1.45)
    save(f"asteroid{i}", c.reshape(3, n, n).astype(F), hit.reshape(n, n).astype(F), 4)


def _rotation(g):
    q = g.standard_normal(4); q /= np.linalg.norm(q); w, a, b, c = q
    return np.array([[1 - 2 * (b * b + c * c), 2 * (a * b - c * w), 2 * (a * c + b * w)], [2 * (a * b + c * w), 1 - 2 * (a * a + c * c), 2 * (b * c - a * w)], [2 * (a * c - b * w), 2 * (b * c + a * w), 1 - 2 * (a * a + b * b)]], F)


def comet():
    k = max(2, SS); n = 512 * k
    e = (np.arange(n, dtype=F) + .5) / (n / 2) - 1
    x, y = np.meshgrid(e, -e); r = np.hypot(x, y)
    t = np.maximum(-x, 0)                                                 # distance down-tail
    end = smooth(1.0, .55, t) * smooth(.98, .72, abs(y))
    # ion tail: straight, narrow, blue, with rays and kinks
    kink = .006 * np.sin(t * 15 + 1) * t + .012 * fbm(np.stack([t * 3, t * 0, t * 0 + 1]), 1.2, 4, 3) * t
    yy = y - .035 * t - kink
    w = .012 + .070 * t
    rays_ = fbm(np.stack([yy / (w + .01) * 1.25, t * .9, t * 0]), 1.8, 5, 4, .62)
    knots = fbm(np.stack([yy / (w + .02) * .7, t * 5, t * 0]), 1.0, 5, 5, .55)
    ion = np.exp(-(yy / w) ** 2) * np.exp(-t / .75) * np.clip(.72 + .95 * rays_ + .45 * knots, 0, 2.4) * (x < .02) * end
    # dust tail: broad, curved away from the motion, with fine striae
    cy = -.02 * t - .38 * t ** 1.75
    s = (y - cy) / (.022 + .24 * t)
    stri = fbm(np.stack([s * 2.6 + t * 1.8, t * .7, t * 0 + 2]), 2.2, 5, 6, .6)
    prof = np.where(s > 0, np.exp(-(s / .55) ** 2), np.exp(-(s / 1.05) ** 2))
    dust = prof * np.exp(-t / .62) * (1 + .38 * stri) * (x < .02) * end * smooth(0, .04, t)
    # coma, bow-shaped toward the star (+x)
    rc = np.hypot(np.where(x > 0, x * 1.35, x * .75), y)
    jets = fbm(np.stack([np.cos(np.arctan2(y, x)) * 1.5, np.sin(np.arctan2(y, x)) * 1.5, rc * 5]), 1.5, 5, 7)
    coma = 2.2 * np.exp(-rc / .034) + .85 * np.exp(-rc / .085) * (1 + .25 * jets) + .13 * np.exp(-rc / .20)
    pol = col("#5fa8ff") * (2.0 * ion)[None] + col("#ffe3b8") * (1.6 * dust)[None] + col("#cdeee4") * coma[None]
    g = np.random.default_rng(9)
    for _ in range(150):                                                  # grains
        q = g.random() ** 1.3 * .8; gy = -.02 * q - .38 * q ** 1.75 + g.normal(0, .045 + .10 * q)
        px, py = -q, gy; R = g.uniform(.0014, .0034)
        x0, y0 = int((px + 1) * n / 2), int((1 - py) * n / 2); b = 5 * k
        if b < y0 < n - b and b < x0 < n - b:
            sl = (slice(y0 - b, y0 + b), slice(x0 - b, x0 + b))
            pol[(slice(None), *sl)] += col("#fff0d6") * (g.uniform(.15, .6) * math.exp(-q * 2.2) * np.exp(-((x[sl] - px) ** 2 + (y[sl] - py) ** 2) / R ** 2))[None]
    light = film(1.25 * pol)
    # nucleus: small dark irregular rock, lit from +x
    an = np.arctan2(y, x); f = fbm(np.stack([np.cos(an) * .8, np.sin(an) * .8, r * 0]), 1.3, 4, 8)
    R = .021 * (1 + .22 * f + .22 * np.cos(2 * an + .6))
    body = np.clip((R - r) * n / 2 + .5, 0, 1)
    nz = np.sqrt(np.maximum(0, 1 - (r / R) ** 2)); lam = np.clip(x / R * .85 + nz * .45, 0, 1)
    rock = col("#cbbda8") * (.16 + .95 * lam * (1 + .5 * fbm(np.stack([x, y, x * 0]), 55, 4, 10)))[None]
    al = light.max(0); c = light / np.maximum(al, 1e-3)
    c = mix(c, np.clip(rock, 0, 1), body[None]); al = np.maximum(al, body)
    al = al * smooth(.99, .62, np.maximum(abs(x), abs(y)))
    save("comet", c, al, k)


TABLE = dict(blackhole=blackhole, neutron=neutron, comet=comet, **{f"asteroid{i}": (lambda i=i: asteroid(i)) for i in range(1, 7)})
if __name__ == "__main__":
    run(TABLE)
