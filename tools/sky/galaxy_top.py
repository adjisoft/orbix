"""The Milky Way from the north galactic pole.

Geometry (kpc): Galactic Centre at the canvas centre, canvas = 100,000 ly = 30.66 kpc. beta is the
galactocentric azimuth, 0 toward the Sun (straight down), growing toward longitude 90 (left), which is
also the direction of rotation (clockwise). Trailing arms therefore have R falling as beta grows.
Arm positions follow the published parallax fits (pitch angles and kinks) inside their range and are
continued as logarithmic spirals that pass the known tangent directions (Carina l=284, Centaurus l=309,
Norma l=328, Scutum l=31) and the far Outer Scutum-Centaurus segment."""
from skylib import *

LY = 100000.0
LEAD = 1                                     # side of the bar that leads in clockwise rotation
KPC = LY / 3261.56 / 2                       # half canvas in kpc


def spiral(ref_b, ref_r, pieces):
    """pieces: [(beta_from, beta_to, pitch)] ordered by falling beta from the inner end; returns knots (beta, ln R)."""
    b = [ref_b]; l = [math.log(ref_r)]
    for to, pitch in pieces[1]:               # outward: beta decreasing
        l.append(l[-1] + math.radians(b[-1] - to) * math.tan(math.radians(pitch))); b.append(to)
    bi, li = [ref_b], [math.log(ref_r)]
    for to, pitch in pieces[0]:               # inward: beta increasing
        li.append(li[-1] - math.radians(to - bi[-1]) * math.tan(math.radians(pitch))); bi.append(to)
    bb = b[::-1] + bi[1:]; ll = l[::-1] + li[1:]
    return np.array(bb), np.array(ll)


# name: (knots, strength over beta [(beta, s)], width kpc, brightness of young stars)
ARMS = {
    "scutum_centaurus": (spiral(23, 4.91, ([(60, 14.1), (118, 12.6)], [(-60, 14.1), (-250, 13.9), (-330, 12)])), [(-330, 0), (-285, .35), (-200, .60), (-90, 1.0), (60, 1.1), (95, .8), (118, 0)], .42, 1.0),
    "sagittarius_carina": (spiral(24, 6.04, ([(97, 1.0), (170, 13)], [(-70, 17.1), (-190, 11), (-260, 11)])), [(-260, 0), (-200, .45), (-110, .75), (-60, .95), (40, .72), (100, .5), (165, 0)], .34, 1.0),
    "perseus": (spiral(40, 8.87, ([(120, 11.5), (212, 14.6)], [(-23, 10.3), (-150, 9.6), (-215, 9)])), [(-215, 0), (-165, .3), (-90, .65), (0, .85), (100, .95), (190, 1.0), (212, 0)], .42, .9),
    "norma_outer": (spiral(18, 4.46, ([(54, 13.0), (80, 12)], [(-60, 8.6), (-200, 8.9), (-342, 9.9), (-376, 3.0), (-430, 8)])), [(-430, 0), (-385, .35), (-300, .5), (-200, .60), (-90, .8), (18, .85), (55, .6), (80, 0)], .34, .9),
    "orion_spur": (spiral(9, 8.26, ([(34, 11.4), (72, 11.4)], [(-8, 11.4), (-34, 11.4)])), [(-34, 0), (-12, .5), (5, .62), (30, .55), (72, 0)], .26, .85),
}


def main():
    k = SS; n = 1024 * k
    g = ((np.arange(n, dtype=F) + .5) / (n / 2) - 1) * F(KPC)
    X, Y = np.meshgrid(g, g)                                        # Y down, toward the Sun
    P0 = np.stack([X, Y, np.full_like(X, .37)])
    wx = .20 * fbm(P0, .45, 4, 1, .55) + .06 * fbm(P0, 2.2, 4, 2, .6); wy = .20 * fbm(P0, .45, 4, 3, .55) + .06 * fbm(P0, 2.2, 4, 4, .6)
    fade = smooth(1.5, 4, np.hypot(X, Y))
    x, y = X + wx * fade, Y + wy * fade
    R = np.maximum(np.hypot(x, y), .02); beta = np.degrees(np.arctan2(-x, y)); lnR = np.log(R)

    # texture coordinates constant along ~14 degree trailing spirals: flocculence, spurs, feathers
    def shear(kphi, kr, pitch, seed, octs=6, gain=.58):
        ph = np.radians(beta) + lnR / math.tan(math.radians(pitch))
        return fbm(np.stack([np.cos(ph) * kphi, np.sin(ph) * kphi, lnR * kr]).astype(F), 1.0, octs, seed, gain)
    calm = smooth(3.0, 4.6, R)
    floc = shear(3.2, 4.0, 15, 11) * calm; floc2 = shear(6.5, 6, 26, 12) * calm
    cl = fbm(P0, 1.6, 6, 13, .62); fine = fbm(P0, 6.5, 5, 14, .62)

    old = np.zeros_like(R); young = np.zeros_like(R); dust = np.zeros_like(R)
    for name, ((kb, kl), st, wd, yb) in ARMS.items():
        sb, ss = zip(*st)
        for w in (-720, -360, 0, 360):
            b = beta + w
            on = (b > kb[0]) & (b < kb[-1])
            if not on.any():
                continue
            d = (lnR - np.interp(b, kb, kl)) * R * .97              # signed distance, + = outside the arm
            s = np.where(on, np.interp(b, sb, ss), 0).astype(F)
            wR = wd * (.95 + .055 * R) * (1 + .28 * floc)
            old += s * np.exp(-(d / (1.55 * wR)) ** 2)
            young += yb * s * (.62 * np.exp(-((d - .05 - .22 * wR * cl) / (.50 * wR)) ** 2) + .38 * np.exp(-((d - .10) / (1.15 * wR)) ** 2))
            lane = np.exp(-((d + .52 * wR + .10 * cl) / (.26 * wR)) ** 2) + .40 * np.exp(-((d + .15 * wR + .16 * floc) / (.17 * wR)) ** 2)
            dust += s * lane
    disc = (1 - .42 * smooth(4.6, 3.0, R)) * np.exp(-R / 3.1) * smooth(15.8, 9.0, R + .8 * cl)
    armfall = np.exp(-(R - 5) / 6.4) * smooth(16.2, 12.0, R + .6 * floc) * smooth(2.6, 4.2, R)

    # bar: boxy bulge plus long bar, 28 degrees from the Sun line, near end toward positive longitude (left)
    a = math.radians(28); ux, uy = -math.sin(a), math.cos(a)
    u = X * ux + Y * uy; v = X * uy - Y * ux
    m = ((abs(u) / 2.05) ** 2.6 + (abs(v) / 1.0) ** 2.6) ** (1 / 2.6)
    bulge = np.exp(-1.25 * m ** 1.15)
    lb = (.62 * np.exp(-((v / .50) ** 2)) + .38 * np.exp(-((v / .95) ** 2))) * smooth(5.1, 3.1, abs(u)) * np.exp(-abs(u) / 5.5)
    core = np.exp(-np.hypot(X, Y) / .22)
    # straight dust lanes on the leading edges of the bar
    lead = np.where(u > 0, 1, -1)                                   # clockwise rotation: leading side
    vl = v * lead
    bl = .8 * np.exp(-((vl + LEAD * (.24 + .11 * abs(u)) + .10 * cl + .05 * fine) / (.10 + .045 * abs(u))) ** 2) * smooth(4.6, 2.6, abs(u)) * smooth(.2, 1.3, abs(u)) * np.clip(.75 + .8 * cl, .15, 1.3)

    # light
    c = np.zeros((3, n, n), F)
    yel = col("#ffd9a0"); wht = col("#f3ead9"); blu = col("#98baf6")
    c += mix(yel, col("#c9c6cf"), smooth(2, 10, R)[None]) * (.80 * disc * (1 + .30 * floc + .10 * fine) * (1 - .55 * bl))[None]
    c += mix(col("#f6dfb8"), col("#c3cbe0"), smooth(3, 11, R)[None]) * (.30 * old * armfall * (1 + .45 * floc + .22 * cl))[None]
    knots = np.clip(.62 + .80 * cl + .60 * floc + .55 * floc2 + .30 * fine, 0, 2.8)
    c += mix(wht * .9, blu, smooth(3, 7, R)[None]) * (.50 * young * armfall * knots ** 1.25)[None]
    spurs = smooth(.0, 1.1, floc2 + .5 * cl) * (.40 + np.clip(old, 0, 1))
    c += blu * (.24 * spurs * armfall)[None]
    c += yel * (1.0 * bulge + .74 * lb * (1 + .14 * cl))[None] + col("#fff1d6") * (.95 * core)[None]
    # dust: absorbs blue more than red
    lanes = dust * np.clip(.80 + .75 * floc + .45 * cl, 0, 2) * smooth(2.8, 4.0, R) * np.clip(1.25 - R / 15, 0, 1)
    fil = smooth(.55, .95, ridged(np.stack([x, y, x * 0 + 2]), .55, 6, 21, .55) + .22 * floc) * smooth(3, 4.5, R) * smooth(14, 8, R)
    tau = 1.05 * lanes + .60 * fil * (.4 + old) + .85 * bl + .10 * np.clip(floc2, 0, 1) * smooth(3, 5, R)
    c *= np.exp(-tau[None] * np.array([.72, .95, 1.22], F)[:, None, None])

    # H II regions and young clusters strung along the arms, drawn with Cairo
    sf, cr = canvas(n); cr.scale(n / 2 / KPC, n / 2 / KPC); cr.translate(KPC, KPC)
    rng = np.random.default_rng(77)
    cr.set_operator(cairo.OPERATOR_ADD)

    def dot(px, py, rad, rgb, al):
        p = cairo.RadialGradient(px, py, 0, px, py, rad)
        p.add_color_stop_rgba(0, *rgb, al); p.add_color_stop_rgba(.35, *rgb, al * .42); p.add_color_stop_rgba(1, *rgb, 0)
        cr.set_source(p); cr.arc(px, py, rad, 0, 7); cr.fill()
    for name, ((kb, kl), st, wd, yb) in ARMS.items():
        sb, ss = zip(*st)
        cnt = int((kb[-1] - kb[0]) * 1.35)
        for _ in range(cnt):
            b = rng.uniform(kb[0], kb[-1]); s = np.interp(b, sb, ss)
            if rng.random() > s:
                continue
            r0 = math.exp(np.interp(b, kb, kl)) + rng.normal(-.03, .36) * wd * 1.6
            if r0 > 13.5 or r0 < 3.2:
                continue
            f = math.exp(-(r0 - 5) / 7.5)
            px, py = -r0 * math.sin(math.radians(b)), r0 * math.cos(math.radians(b))
            # undo the domain warp so knots sit on the drawn arm
            ii = min(n - 1, max(0, int((py / KPC + 1) * n / 2))); jj = min(n - 1, max(0, int((px / KPC + 1) * n / 2)))
            px -= float(wx[ii, jj]); py -= float(wy[ii, jj])
            if rng.random() < .36:
                q = .045 + .13 * rng.random() ** 2.2
                dot(px, py, q * 1.4, (1, .32, .44), .62 * f); dot(px, py, q * .45, (1, .78, .82), .75 * f)
            else:
                for _ in range(int(rng.integers(2, 7))):
                    dot(px + rng.normal(0, .11), py + rng.normal(0, .11), rng.uniform(.018, .05), (.75, .86, 1), rng.uniform(.35, .9) * f)
    for _ in range(170):                                            # globular clusters around the centre
        r0 = abs(rng.normal(0, 4.2)); t = rng.uniform(0, 2 * math.pi)
        dot(r0 * math.cos(t), r0 * math.sin(t), rng.uniform(.02, .04), (1, .88, .68), rng.uniform(.15, .5))
    hii, _ = surface_rgba(sf)
    c += .85 * hii + .30 * blur(hii, 4 * k)

    # unresolved star grain
    grain = rng.standard_normal((n, n)).astype(F)
    lum = luma(c)
    pts = (rng.random((n, n)) < .010 * np.clip(lum * 3, 0.02, 1)).astype(F) * rng.uniform(.2, 1, (n, n)).astype(F)
    c += blur(pts, .55 * k)[None] * col("#fff0de") * (1.6 * k * k * .22) * (.25 + lum)[None]
    c *= (1 + .05 * blur(grain, .5 * k) * 1.5)[None]
    halo = np.exp(-np.hypot(X, Y) / 6.5)
    c += col("#3b4560") * (.055 * halo)[None] + col("#04060b")[...]
    c = c * 1.02 + .05 * blur(c, 14 * k)
    c = 1 - np.exp(-1.55 * c)                                       # film curve keeps the bulge from burning out
    c = saturate(np.clip(c, 0, 1) ** .94, 1.18)
    # faint background stars outside the disc
    sky = (rng.random((n, n)) < .00022).astype(F) * rng.uniform(.25, 1, (n, n)).astype(F) * smooth(11, 15, np.hypot(X, Y))
    c += blur(sky, .6 * k)[None] * (1.6 * k * k * .45)
    save("galaxy_top", c, None, k)


TABLE = dict(galaxy_top=main)
if __name__ == "__main__":
    run(TABLE)
