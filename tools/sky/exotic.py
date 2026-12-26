"""Black holes, neutron stars and their stranger relatives on black. The game adds their light to the sky behind them."""
from compact import *
from backgrounds import *
from backgrounds import _spot

M = 1024
BLUE = [(.10, "#2a1a6a"), (.24, "#3f56d0"), (.40, "#6f9cff"), (.56, "#a9cbff"), (.74, "#dcebff"), (.95, "#ffffff"), (1.25, "#ffffff")]
EMBER = [(.10, "#4a0d02"), (.24, "#a62c05"), (.40, "#e8600f"), (.56, "#ff9a35"), (.74, "#ffcf7a"), (.95, "#fff0c8"), (1.25, "#ffffff")]


def hole_stellar():
    """Ten suns, fed by a neighbour: a thin and very hot disc."""
    blackhole("hole_stellar", M, 15.6, 74, 12, 5.0, 14.2, BLUE, 8.0)


def hole_super():
    """Sagittarius A*: starved, so its gas is thin and swollen; seen fairly face-on, as the Event Horizon Telescope found."""
    blackhole("hole_super", M, 15.6, 38, -28, 3.6, 13.6, EMBER, 5.0, 1.15, 5.0)


def frame():
    g = (np.arange(M, dtype=F) + .5) / (M / 2) - 1
    x, y = np.meshgrid(g, -g); return x, y, np.hypot(x, y)


def lines(shells, tilt, twist=0.0, seed=1, jitter=0.0, squash=1.0):
    """Dipole field lines, r = L sin^2(theta), seen from the side; twist winds them around the axis."""
    s, c = canvas(M); c.translate(M / 2, M / 2); c.scale(M / 2, -M / 2); c.rotate(-math.radians(tilt)); g = np.random.default_rng(seed)
    for L, al in shells:
        for ph in np.linspace(0, math.pi, 7)[:-1] + g.uniform(0, .4):
            a0 = ph + g.uniform(-jitter, jitter); l = L * (1 + g.uniform(-jitter, jitter) * .4)
            for i in range(120):
                q = []
                for t in (math.pi * i / 120, math.pi * (i + 1) / 120):
                    rr = l * math.sin(t) ** 2; ph2 = a0 + twist * math.cos(t) * (1 + l)
                    q.append((rr * math.sin(t) * math.cos(ph2), rr * math.cos(t) * squash, rr * math.sin(t) * math.sin(ph2)))
                for sg in (-1, 1):
                    near = .45 + .55 * (sg * q[0][2] / max(l, .01) + 1) / 2
                    c.move_to(sg * q[0][0], q[0][1]); c.line_to(sg * q[1][0], q[1][1]); c.set_source_rgba(1, 1, 1, al * near); c.set_line_width(.0032); c.stroke()
    return surface_rgba(s)[1]


def sphere(x, y, r, R):
    m = np.sqrt(np.maximum(0, 1 - (r / R) ** 2)); return np.stack([x / R, y / R, m]).astype(F), m, np.clip((R - r) * M / 2 + .5, 0, 1)


def show(name, light, body=None, surf=None):
    x, y, r = frame(); light = film(1.2 * light) * smooth(.99, .80, r)
    save(name, light if body is None else mix(light, np.clip(surf, 0, 1), body[None]), None, 1)


def pulsar():
    x, y, r = frame(); R = .115; tilt = 90; u, v = x, y                          # beams along +-x, so that turning the picture sweeps them
    a = np.abs(u); ang = np.abs(v) / np.maximum(a, 1e-3); f = fbm(np.stack([v / np.maximum(a, .02) * 2.2, a * 2.4, np.sign(u) * 3]), 1.7, 6, 501, .6)
    fall = np.exp(-a / .60) * smooth(.06, .14, a)
    c = col("#dcebff") * (2.7 * np.exp(-(ang / .050) ** 2) * fall * (1 + .25 * f))[None] + col("#5c8cff") * (1.3 * (np.exp(-((ang - .14) / .045) ** 2) + .5 * np.exp(-(ang / .17) ** 2)) * fall * (1 + .7 * f))[None]
    ln = lines(((.24, .8), (.36, .6), (.52, .42), (.72, .26)), tilt)
    c += col("#6fa4ff") * (.75 * blur(ln, .7) + 1.0 * blur(ln, 6))[None] + col("#8fb4ff") * (1.5 * np.exp(-np.maximum(r - R, 0) / .035) + .35 * np.exp(-np.maximum(r - R, 0) / .16))[None]
    p, m, body = sphere(x, y, r, R); cap = np.exp(-((1 - np.abs(p[0])) / .16) ** 2); n = fbm(p, 3, 5, 502)
    show("pulsar", c, body, col("#a8c6ff") * (.62 + .38 * m + .10 * n)[None] + (cap * .8)[None])


def magnetar():
    x, y, r = frame(); R = .15; p, m, body = sphere(x, y, r, R)
    ln = lines(((.24, .95), (.33, .8), (.45, .65), (.60, .48), (.80, .30)), 24, 1.9, 510, .5)
    hue = smooth(-.5, .5, x * .7 + y); c = (mix(col("#b05cff"), col("#35e0c8"), hue[None])) * (1.1 * blur(ln, .8) + 1.6 * blur(ln, 7))[None]
    q = np.stack([x, y, x * 0]); arc = ridged(warp(q, .20, 3.0, 511, 5), 3.0, 6, 512, .55, sharp=2.4)
    c += col("#d9a8ff") * (1.5 * smooth(.50, .95, arc) * np.exp(-np.maximum(r - R, 0) / .20) * (r > R))[None] + col("#8a4dff") * (1.4 * np.exp(-np.maximum(r - R, 0) / .05) + .40 * np.exp(-np.maximum(r - R, 0) / .24))[None]
    fl = np.hypot(x - .115, y - .105); c += col("#fff0ff") * (1.8 * np.exp(-fl / .030))[None] + col("#ff8ae0") * (.6 * np.exp(-fl / .09))[None]      # a giant flare breaks the crust
    f1, f2, vv = worley(warp(p, .10, 4, 513), 4.2, 514); crack = smooth(.16, .01, f2 - f1)
    show("magnetar", c, body, col("#6a4fb8") * (.40 + .45 * m + .22 * (vv - .5) + .12 * fbm(p, 6, 5, 515))[None] + col("#ffd8ff") * (1.0 * crack * (.4 + .6 * m))[None])


def quark():
    """Hypothetical: bare strange matter, smooth as glass, with a hair-thin electric skin."""
    x, y, r = frame(); R = .125; p, m, body = sphere(x, y, r, R); w = warp(p, .55, 1.4, 520, 4)
    flow = [smooth(-.7, .8, fbm(w, 1.1, 2, 521 + i, .4)) for i in range(3)]                    # the three colours of quark matter
    s = col("#ff2d4c") * flow[0][None] + col("#2fe08a") * (.55 * flow[1])[None] + col("#3f6bff") * (.9 * flow[2])[None]
    s = .62 * s * (.45 + .75 * m)[None] + (.35 * np.exp(-((m - .85) / .12) ** 2))[None] * .5
    e = np.maximum(r - R, 0); c = col("#ff5a8a") * (1.6 * np.exp(-e / .010))[None] + col("#b04dff") * (.85 * np.exp(-e / .055))[None] + col("#4060ff") * (.26 * np.exp(-e / .24))[None]
    th = np.arctan2(y, x)
    for i, t in enumerate(("#ff4a6a", "#40e0a0", "#5a86ff")):                                    # faint coloured halos
        c += col(t) * (.42 * np.exp(-((r - .27 - .055 * i) / .010) ** 2) * (.7 + .3 * np.cos(3 * th + 2.1 * i)))[None]
    show("quark", c, body, s)


def wr_wind():
    """The wind of a Wolf-Rayet star: a sun's mass thrown out every hundred thousand years, in clumps and a spiral of dust."""
    x, y, r = frame(); th = np.arctan2(y, x); q = np.stack([np.cos(th) * 3, np.sin(th) * 3, r * 2.0])
    rays_ = fbm(q, 1.8, 6, 530, .6); cl = ridged(warp(np.stack([x, y, x * 0]), .12, 3, 531, 4), 4.0, 6, 532, .58, sharp=1.4)
    arm = np.angle(np.exp(1j * (th + r * 13.5))); spiral = np.exp(-(arm / (.34 + .3 * r)) ** 2) * smooth(.10, .2, r) * smooth(.95, .35, r)
    c = col("#7fb0ff") * (.85 * np.exp(-r / .15) * (1 + .5 * rays_))[None] + col("#5a78e0") * (.34 * np.exp(-r / .40) * np.clip(.7 + rays_, 0, 2))[None]
    c += col("#ff9a50") * (.62 * spiral * (.45 + .9 * cl))[None] + col("#ffb070") * (.36 * smooth(.35, .85, cl) * np.exp(-((r - .62) / .20) ** 2))[None]
    show("wr_wind", c)


TABLE = {f.__name__: f for f in (hole_stellar, hole_super, pulsar, magnetar, quark, wr_wind)}
if __name__ == "__main__":
    run(TABLE)
