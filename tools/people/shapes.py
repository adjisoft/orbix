"""Everything that is not skin or hair: uniforms, machine heads, implants, glasses.

A shape is a dict: f = distance function in its own space, paint(x, y, z, n) -> (second, metal, glow, dark) masks,
rough = roughness, turn = yaw of the thing. Light and paint are kept apart; the game mixes the colours.
"""
import numpy as np

import head as H
from head import sym
from sdf import F, View, ball, bump, chain, cone, ell, box, fbm, line2, noise, smax, smin, step, to_head, turn, turned

Z = F(0)


def gap(d, w):
    """1 inside a groove of width w around d = 0."""
    return np.exp(-(d / F(w)) ** 2)


# ---- uniforms --------------------------------------------------------------

def bust(x, y, z, wide=1.0, thick=0.0):
    ax = sym(x)
    d = chain(ax, y, z, [(0.0, -1.80, -0.34), (0.70, -1.90, -0.36), (1.28 * wide, -2.14, -0.36), (1.52 * wide, -3.3, -0.30)], [0.34 + thick, 0.30 + thick, 0.33 + thick, 0.30], 0.25)
    d = smin(d, ell(x, y, z, (0, -2.75, -0.16), (1.12 * wide, 1.02, 0.66 + thick)), 0.30)
    return smin(d, ell(ax, y, z, (0.45, -2.45, 0.16), (0.52, 0.50, 0.36)), 0.25)


def folds(x, y, z, a=0.018, seed=60):
    return F(a) * fbm(x + F(0.35) * y, y * F(0.55), z, 1.9, 4, seed)


def collar(x, y, z, r=0.60, h=0.17, lean=0.10, t=0.045, y0=-1.52, cz=-0.22, front=0.0):
    """A standing ring around the neck; front > 0 leaves it open there."""
    yy = y - F(y0) + (z - F(cz)) * F(0.30)
    rr = np.sqrt(x * x + ((z - F(cz)) * F(0.94)) ** 2) - F(r) - yy * F(-lean)
    d = np.maximum(np.abs(rr) - F(t * 0.5), np.abs(yy) - F(h)) - F(t * 0.35)
    if front:
        d = smax(d, F(front) * step(0.0, 0.5, z) - np.abs(x) - (z < 0) * F(9) * -1 * 0 - F(9) * (z < 0.0), 0.03)
    return d * F(0.8)


def suit(kind):
    """The uniforms; kind picks cut and fittings."""
    def f(x, y, z):
        ax = sym(x)
        if kind == "flight":  # ring collar, harness, soft suit
            d = bust(x, y, z) + folds(x, y, z, 0.022)
            d = smin(d, collar(x, y, z, 0.62, 0.13, 0.05, 0.13), 0.02)
            strap = np.maximum(bust(x, y, z, 1, 0.045), np.abs(ax - F(0.52) - (y + 2) * F(0.10)) - F(0.105))
            d = np.minimum(d, strap)
            return np.minimum(d, box(ax, y, z, (0.50, -2.42, 0.50), (0.15, 0.10, 0.10), 0.03))
        if kind == "officer":  # high closed collar, shoulder boards, seam
            d = bust(x, y, z, 1.03) + folds(x, y, z, 0.012)
            d = smin(d, collar(x, y, z, 0.565, 0.24, 0.10, 0.06, -1.46), 0.03)
            d = d + F(0.018) * gap(x - F(0.16) - (y + 2) * F(0.10), 0.018) * step(-1.55, -1.65, y) * step(0, 0.1, z)
            b = np.maximum(bust(x, y, z, 1.03, 0.055), np.maximum(np.abs(z + F(0.30)) - F(0.17), np.abs(ax - F(0.98)) - F(0.30)))
            return np.minimum(d, b)
        if kind == "vest":  # padded vest over a shirt
            d = bust(x, y, z) + folds(x, y, z, 0.02)
            d = smin(d, collar(x, y, z, 0.585, 0.10, 0.02, 0.08, -1.55), 0.04)
            q = F(0.030) * np.abs(np.sin((y + F(0.05) * ax) * F(13)))
            v = np.maximum(bust(x, y, z, 1, 0.075) - q, np.maximum(ax - F(1.02), F(0.40) - np.sqrt(ax * ax + (y + F(1.62)) ** 2 * F(0.6))))
            v = smax(v, F(0.045) - np.abs(x), 0.03) * F(0.8)
            return np.minimum(d, v)
        if kind == "coat":  # open coat with a wide fold-over collar
            d = bust(x, y, z, 0.97) + folds(x, y, z, 0.015, 63)
            d = smin(d, collar(x, y, z, 0.55, 0.08, 0.02, 0.06, -1.60), 0.03)
            c = np.maximum(bust(x, y, z, 1.02, 0.08) + folds(x, y, z, 0.035, 65), F(0.17) + (F(-1.35) - y) * F(0.22) - ax - F(9) * (z < 0.0))
            r = np.sqrt(x * x + ((z + F(0.28)) * F(0.95)) ** 2)
            flap = np.maximum(np.abs(r - F(0.60) - (F(-1.38) - y) * F(0.75)) - F(0.032), np.maximum(np.maximum(y + F(1.36) + z * F(0.35), F(-1.84) - z * F(0.35) - y), F(0.22) - ax - F(9) * (z < 0.0)))
            return np.minimum(d, smin(c, flap * F(0.7), 0.03))
        if kind == "scarf":  # thick wound cloth
            d = bust(x, y, z, 0.98) + folds(x, y, z, 0.03, 66)
            for i, (yy, rr, tilt) in enumerate(((-1.36, 0.55, 0.30), (-1.50, 0.63, 0.12), (-1.66, 0.71, 0.36))):
                w = y - F(yy) + z * F(tilt) + x * F(0.10 * (1 - i))
                r = np.sqrt(x * x + ((z + F(0.22)) * F(0.92)) ** 2) - F(rr)
                a = np.arctan2(z + F(0.22), x)
                rib = F(0.014) * np.sin(np.arctan2(w, r) * F(7) + a * F(3 + i) + F(2) * noise(x, y, z, 2, 70 + i))
                d = smin(d, (np.sqrt(w * w * F(0.8) + r * r) - F(0.115) + rib) * F(0.75), 0.03)
            return d
        if kind == "cowl":  # layered cloth with a torque of metal
            d = bust(x, y, z, 0.95) + folds(x, y, z, 0.02, 67)
            r = np.sqrt(x * x + ((z + F(0.25)) * F(0.93)) ** 2)
            for i, (yy, rr) in enumerate(((-1.62, 0.66), (-1.80, 0.86), (-2.02, 1.08))):
                w = y - F(yy) + z * F(0.42) + F(0.03) * np.sin(np.arctan2(z, x) * F(5) + F(i))
                d = smin(d, (np.sqrt(w * w * F(1.3) + (r - F(rr)) ** 2) - F(0.125) - F(0.012) * np.sin(w * F(60))) * F(0.75), 0.03)
            t = y + F(1.47) + z * F(0.30)
            return np.minimum(d, np.sqrt(t * t + (r - F(0.585)) ** 2) - F(0.052))
        if kind == "carapace":  # ivory shoulder shells over ribs of bronze
            d = bust(x, y, z, 0.96) - F(0.018) * np.abs(np.sin(y * F(19) + z * F(3)))
            d = smin(d, collar(x, y, z, 0.565, 0.22, 0.05, 0.07, -1.48) - F(0.012) * np.abs(np.sin(y * F(34))), 0.02)
            for i in range(3):
                s = ell(ax, y, z, (0.98 + 0.17 * i, -1.98 - 0.22 * i, -0.30), (0.46, 0.34, 0.50))
                d = np.minimum(d, np.maximum(np.abs(s) - F(0.022), F(-2.06 - 0.24 * i) - y + ax * F(-0.12)) * F(0.8))
            return d
        if kind == "wing":  # one high side of the collar
            d = bust(x, y, z, 1.0) + folds(x, y, z, 0.014, 68)
            h = F(-1.24) + F(0.20) * np.clip(x * F(1.6), -1, 1) - z * F(0.22)
            r = np.sqrt(x * x + ((z + F(0.24)) * F(0.93)) ** 2) - F(0.62) - (y + F(1.6)) * F(0.24)
            c = np.maximum(np.maximum(np.abs(r) - F(0.026), y - h), F(-1.95) - y)
            d = smin(d, c * F(0.8), 0.05)
            return d + F(0.016) * gap(x + F(0.25) - (y + 1.6) * F(0.35), 0.016) * step(0, 0.1, z)
        if kind == "facets":  # exact plates
            d = None
            for a, b, c, o in ((0, 0.35, 0.94, 0.22), (0.62, 0.25, 0.74, 0.62), (0.30, 0.93, 0.20, 1.55 - 3.2), (0.55, 0.83, 0.05, -1.16), (0.96, 0.27, 0.05, 0.86), (0, 0.80, -0.6, -1.02), (0.45, -0.1, -0.88, 0.7)):
                n = np.sqrt(a * a + b * b + c * c)
                q = (ax * F(a) + (y + F(0.0)) * F(b) + z * F(c)) * F(1 / n) - F(o)
                d = q if d is None else smax(d, q, 0.015)
            d = np.minimum(np.maximum(d, y + F(1.62)), bust(x, y, z, 0.86))
            d = d + F(0.03) * gap(ax - F(0.42) + (y + 2) * F(0.35), 0.014) + F(0.03) * gap(y + F(2.12) + ax * F(0.22), 0.014)
            return np.minimum(d, np.maximum(collar(x, y, z, 0.54, 0.16, 0.0, 0.10, -1.55), -(np.abs(np.sin(np.arctan2(x, z + F(0.2)) * F(9))) - F(0.12)) * F(0.05) - F(0.02)))
        if kind == "spine":  # frame with a floating ring
            d = np.minimum(cone(x, y, z, (0, -1.1, -0.30), (0, -2.4, -0.30), 0.20, 0.26) - F(0.03) * np.abs(np.sin(y * F(24))), bust(x, y, z, 0.90) + F(0.16))
            for sgn in (0.16, 0.30):
                d = np.minimum(d, cone(ax, y, z, (sgn * 0.8, -1.05, -0.12), (sgn * 1.7, -2.2, 0.16), 0.035, 0.045))
            r = np.sqrt(x * x + ((z + F(0.22)) * F(0.9)) ** 2)
            w = y + F(1.70) + z * F(0.28)
            ring = np.maximum(np.abs(r - F(0.80)) - F(0.10), np.abs(w) - F(0.05)) - F(0.012)
            s = np.maximum(np.abs(ell(ax, y, z, (1.02, -2.12, -0.30), (0.50, 0.42, 0.52))) - F(0.03), -(np.abs(z + F(0.3)) - F(0.03)))
            return np.minimum(np.minimum(d, ring * F(0.8)), s * F(0.8))
        # mantle: one smooth shell
        d = smin(bust(x, y, z, 1.05, 0.03), cone(x, y, z, (0, -1.3, -0.26), (0, -2.0, -0.28), 0.50, 0.95), 0.35)
        r = np.sqrt(x * x + (z + F(0.24)) ** 2)
        d = np.maximum(d, y + F(1.38) + z * F(0.3))
        return d + F(0.022) * gap(np.mod(r + F(0.35) * y, F(0.22)) - F(0.11), 0.012)

    def paint(x, y, z, n):
        ax = np.abs(x)
        o = np.zeros_like(x)
        sec, met, glow = o.copy(), o.copy(), o.copy()
        r = np.sqrt(x * x + (z + F(0.22)) ** 2)
        up = y > -1.72 - 0.3 * z
        if kind == "flight":
            strap = bust(x, y, z, 1, 0.045) < 0.006
            sec = np.where(strap, 1, 0)
            met = np.where(box(ax, y, z, (0.50, -2.42, 0.50), (0.15, 0.10, 0.10), 0.03) < 0.006, 1, 0)
            met = np.maximum(met, up * step(0.60, 0.64, r))
            glow = gap(y + F(1.52) + z * 0.3 - 0.066, 0.012) * (r > 0.62) * (np.abs(np.arctan2(x, z)) < 0.9)
        elif kind == "officer":
            b = bust(x, y, z, 1.03, 0.055) < 0.006
            sec = np.maximum(b * 1.0, up * step(0.03, 0.05, y + 1.46 + z * 0.3 - 0.10))
            met = gap(np.mod(ax, 0.13) - 0.065, 0.018) * b * (ax < 1.12)
            met = np.maximum(met, step(0.030, 0.022, np.sqrt((ax - 0.17) ** 2 + (y + 1.60 + 0.3 * z) ** 2)) * (z > 0))
            glow = step(0.011, 0.006, np.abs(y + 2.32 + ax * 0.1)) * (np.abs(x - 0.62) < 0.13) * (z > 0)
        elif kind == "vest":
            v = bust(x, y, z, 1, 0.075) < 0.036
            sec = v * 1.0
            met = step(0.035, 0.028, np.abs(x)) * v
            glow = step(0.035, 0.028, np.abs(y + 2.18)) * v * (ax > 0.45) * 0.55
        elif kind == "coat":
            sec = ((bust(x, y, z, 0.97) < 0.045) & (ax < 0.62) & (z > 0)) * 1.0
            met = step(0.032, 0.025, np.sqrt((x - 0.62) ** 2 + (y + 2.02) ** 2)) * (z > 0)
        elif kind == "scarf":
            sec = (bust(x, y, z, 0.98) > 0.05) * 1.0
            sec = sec * (0.75 + 0.25 * (np.sin(np.arctan2(z, x) * 16) > 0.5))
        elif kind == "cowl":
            t = y + 1.47 + z * 0.30
            met = (np.sqrt(t * t + (r - 0.585) ** 2) < 0.075) * 1.0
            sec = (r > 0.96) * 1.0
            glow = step(0.028, 0.020, np.sqrt(x * x + t * t)) * (z > 0) + 0.8 * met * gap(np.abs(x) - 0.20, 0.010) * (z > 0)
        elif kind == "carapace":
            for i in range(3):
                s = ell(ax, y, z, (0.98 + 0.17 * i, -1.98 - 0.22 * i, -0.30), (0.46, 0.34, 0.50))
                sec = np.maximum(sec, (np.abs(s) < 0.03) * 1.0)
                glow = np.maximum(glow, gap(y + 2.05 + 0.24 * i + ax * 0.12, 0.010) * (np.abs(s) < 0.03) * 0.8)
            met = 1.0 - sec
        elif kind == "wing":
            sec = up * step(0.0, 0.02, y + 1.80 - 0.3 * x) * 1.0
            h = -1.24 + 0.20 * np.clip(x * 1.6, -1, 1) - z * 0.22
            met = gap(y - h, 0.028) * (r > 0.5)
            glow = gap(y - h + 0.075, 0.009) * (r > 0.6) * (x > 0)
        elif kind == "facets":
            glow = np.maximum(gap(ax - 0.42 + (y + 2) * 0.35, 0.009), gap(y + 2.12 + ax * 0.22, 0.009) * (ax > 0.42)) * (z > -0.2) * (r > 0.60)
            sec = (ax > 0.42 - (y + 2) * 0.35) * 1.0
            met = (r < 0.62) * (y > -1.75) * 1.0
        elif kind == "spine":
            w = y + 1.70 + z * 0.28
            ring = (np.abs(r - 0.80) < 0.14) & (np.abs(w) < 0.08)
            sec = ring * 1.0
            glow = ring * gap(np.abs(w), 0.016) + (np.abs(np.sin(y * 24)) < 0.16) * (r < 0.30) * 0.7
            met = (r < 0.45) * 1.0
        else:
            q = np.mod(r + 0.35 * y, 0.22) - 0.11
            glow = gap(q, 0.007) * (np.mod(np.floor((r + 0.35 * y) / 0.22), 2) == 0) * (z > -0.2)
            sec = (y > -1.52 - 0.3 * z) * 1.0
        return sec, met, glow, o
    hard = kind in ("carapace", "facets", "spine", "mantle")
    return dict(f=f, paint=paint, rough=0.34 if hard else 0.72, yaw=-13.0, pitch=0.0, weave=0.0 if hard else 0.0035)


SUITS = ["flight", "officer", "vest", "coat", "scarf", "cowl", "carapace", "wing", "facets", "spine", "mantle"]


# ---- machine heads ---------------------------------------------------------

def neck(x, y, z, r=0.27):
    return cone(x, y, z, (0, -0.7, -0.22), (0, -2.0, -0.28), r, r + 0.04) + F(0.022) * np.abs(np.sin(y * F(26)))


def smooth_head(x, y, z, P=H.params(ear=0.0, throat=0.0, neck=0.40, n_w=-0.3, brow=-0.5, l_up=-0.2)):
    return H.head(x, y, z, P, False)


def synth(kind):
    """Machine heads. paint gives (second, metal, light A, light B)."""
    def f(x, y, z):
        ax = sym(x)
        n = neck(x, y, z)
        if kind == "mask":  # porcelain face set into a dark shell
            face = np.maximum(ell(x, y, z, (0, -0.16, -0.02), (0.60, 0.92, 0.80)), -(z - F(0.10)))
            face = smin(face, chain(x, y, z, [(0, 0.12, 0.72), (0, -0.40, 0.86)], [0.05, 0.075], 0.05), 0.12)
            face = smax(face, -ell(ax, y, z, (0.27, 0.02, 0.76), (0.17, 0.045, 0.20)), 0.03)
            face = face + F(0.014) * gap(x - F(0.02) * np.sin(y * F(5)), 0.009) * (y > 0.25) + F(0.014) * gap(y + F(0.62) - ax * F(0.4), 0.010) + F(0.012) * gap(ax - F(0.40) - (y + 0.2) * F(0.2), 0.009) * (y < 0.05)
            shell = ell(x, y, z, (0, 0.20, -0.25), (0.72, 0.92, 0.86)) - F(0.02) * np.abs(np.sin(z * F(16)))
            eye = ell(ax, y, z, (0.27, 0.02, 0.56), (0.15, 0.04, 0.10))
            return np.minimum(np.minimum(np.minimum(face, shell), eye), n)
        if kind == "facet":  # cut like a dark stone
            d = None
            rng = np.random.default_rng(5)
            for i in range(22):
                a = (i + 0.5) * 2.39996
                yy = 1 - 2 * (i + 0.5) / 22
                q = np.sqrt(max(1 - yy * yy, 0))
                v = np.array([np.cos(a) * q, yy, np.sin(a) * q])
                v[0] = abs(v[0])
                o = np.sqrt((0.66 * v[0]) ** 2 + (1.10 * v[1]) ** 2 + (0.80 * v[2]) ** 2) * (0.90 + 0.05 * rng.random())
                e = ax * F(v[0]) + (y - F(0.05)) * F(v[1]) + (z + F(0.10)) * F(v[2]) - F(o)
                d = e if d is None else smax(d, e, 0.010)
            d = smax(d, ax * F(0.75) + z * F(0.66) - F(0.60) - (y + F(1)) * F(0.10), 0.01)
            return np.minimum(d, n)
        if kind == "halo":  # smooth egg with one ring of light
            d = ell(x, y, z, (0, 0.08, -0.08), (0.66, 1.02, 0.80))
            r = np.sqrt(x * x + (y - F(0.05)) ** 2)
            d = d + F(0.05) * gap((r - F(0.36)) * (z > 0) + F(9) * (z <= 0), 0.035)
            return np.minimum(d + F(0.012) * gap(z + F(0.12), 0.010), n)
        if kind == "lens":  # frame with a cluster of lenses
            d = box(x, y, z, (0, 0.34, -0.22), (0.56, 0.52, 0.70), 0.30)
            d = smin(d, box(x, y, z, (0, -0.42, 0.05), (0.34, 0.40, 0.42), 0.12), 0.10)
            d = d + F(0.02) * np.abs(np.sin(y * F(20))) * step(-0.10, -0.2, y) * step(0.3, 0.4, z)
            for c, r in LENSES:
                q = np.sqrt((x - F(c[0])) ** 2 + (y - F(c[1])) ** 2) - F(r)
                tube = np.maximum(np.abs(q) - F(0.028), np.abs(z - F(c[2])) - F(0.17))
                d = np.minimum(d, tube)
                d = np.minimum(d, np.maximum(ball(x, y, z, (c[0], c[1], c[2] - r * 1.2), r * 1.55), q))
            d = np.minimum(d, cone(ax, y, z, (0.50, -0.05, 0.05), (0.36, -0.72, 0.28), 0.05, 0.04))
            return np.minimum(np.minimum(d, np.maximum(np.abs(x - F(0.60)) - F(0.05), np.sqrt((y - F(0.2)) ** 2 + (z + F(0.2)) ** 2) - F(0.24))), n)
        if kind == "slab":  # a monolith with a field of signs
            d = box(x, y, z, (0, 0.10, -0.05), (0.50, 0.98, 0.42), 0.05)
            d = smax(d, z * F(0.94) + y * F(0.10) - F(0.40), 0.02)
            return np.minimum(d + F(0.016) * gap(z - F(0.10), 0.010), n)
        if kind == "fins":  # blades around a burning core
            core = ell(x, y, z, (0, 0.06, -0.10), (0.42, 0.80, 0.52))
            o = ell(x, y, z, (0, 0.06, -0.10), (0.68, 1.06, 0.84))
            a = np.arctan2(x, z + F(0.10))
            k = F(np.pi / 9)
            m = np.abs(np.mod(a + k * F(0.5), k) - k * F(0.5)) * np.sqrt(x * x + (z + F(0.10)) ** 2)
            blade = np.maximum(np.maximum(o, m - F(0.040)), -(o + F(0.34)))
            band = np.maximum(np.maximum(o - F(0.012), np.abs(y - F(0.62)) - F(0.05)), -(o + F(0.10)))
            return np.minimum(np.minimum(np.minimum(core, blade * F(0.8)), band), n)
        if kind == "visage":  # a human face in dark glass, light under the skin
            d = smooth_head(x, y, z)
            d = d + F(0.014) * gap(z - F(0.02) - y * F(0.15), 0.012) + F(0.010) * gap(x, 0.008) * step(0.1, 0.3, y)
            return d
        # orrery: rings around a small sun
        d = ball(x, y, z, (0, 0.05, -0.1), 0.30)
        for r, (p, q), t in (((0.52), (20, 35), 0.030), ((0.70), (68, -20), 0.026), ((0.88), (-38, 60), 0.034)):
            a, b, c = x, y - F(0.05), z + F(0.1)
            b, c = turn(b, c, p)
            a, b = turn(a, b, q)
            s = np.sqrt(a * a + c * c) - F(r)
            d = np.minimum(d, np.maximum(np.abs(s) - F(t), np.abs(b) - F(t * 1.9)) - F(0.006))
        d = np.minimum(d, np.maximum(np.abs(np.sqrt(x * x + (z + F(0.2)) ** 2) - F(0.36)) - F(0.05), np.abs(y + F(1.02)) - F(0.05)))
        return np.minimum(d, neck(x, y, z, 0.20) + F(9) * (y > -0.95))

    def paint(x, y, z, n):
        ax = np.abs(x)
        o = np.zeros_like(x)
        sec, met, a, b = o.copy(), o.copy(), o.copy(), o.copy()
        nk = (y < -0.95) & (np.sqrt(x * x + (z + 0.24) ** 2) < 0.34)
        if kind == "mask":
            shell = (ell(x, y, z, (0, 0.20, -0.25), (0.72, 0.92, 0.86)) - F(0.02) * np.abs(np.sin(z * F(16)))) < 0.01
            eye = ell(ax, y, z, (0.27, 0.02, 0.56), (0.15, 0.04, 0.10)) < 0.006
            sec = np.where(shell | nk, 0, 1)
            a = eye * 1.0
            b = gap(y + 0.62 - ax * 0.4, 0.008) * (sec > 0) * 0.9 + gap(ax - 0.40 - (y + 0.2) * 0.2, 0.007) * (y < 0.05) * (sec > 0) * 0.7
        elif kind == "facet":
            g = np.abs(np.mod(y * 9 + 0.5, 1) - 0.5) < 0.13
            c = np.abs(np.mod(ax * 13 + np.floor(y * 9) * 0.5, 1) - 0.5) < 0.30
            band = (y < 0.32) & (y > -0.16) & (z > 0.25)
            on = noise(np.floor(ax * 13) * 1.7, np.floor(y * 9) * 1.3, o, 0.9, 3)
            a = g * c * band * (on > -0.25) * 1.0
            b = gap(ax * 0.7 + y * 0.9 - 0.62, 0.008) * (z > 0) + gap(ax * 0.7 - y * 0.6 - 0.72, 0.008) * (z > 0)
        elif kind == "halo":
            r = np.sqrt(x * x + (y - 0.05) ** 2)
            ang = np.arctan2(y - 0.05, x)
            a = gap(r - 0.36, 0.022) * (z > 0) * (0.35 + 0.65 * (np.mod(ang * 6 / np.pi, 1) > 0.12))
            b = (gap(r - 0.22, 0.007) * (np.mod(ang * 2 / np.pi + 0.3, 1) > 0.35) + gap(r - 0.50, 0.006) * (np.mod(ang * 3 / np.pi, 1) > 0.5) + step(0.035, 0.025, r)) * (z > 0)
        elif kind == "lens":
            for i, (c, r) in enumerate(LENSES):
                q = np.sqrt((x - c[0]) ** 2 + (y - c[1]) ** 2)
                inside = (q < r - 0.02) & (z > c[2] - 0.10)
                met = np.maximum(met, ((q >= r - 0.03) & (q < r + 0.04) & (z > c[2] - 0.17)) * 1.0)
                sec = np.maximum(sec, inside * 1.0)
                (a if i % 2 == 0 else b)[:] += inside * (step(r * 0.45, r * 0.15, q) + 0.5 * gap(q - r * 0.72, 0.008))
            b += (np.abs(np.sin(y * 20)) < 0.12) * (y < -0.2) * (z > 0.35) * 0.6
        elif kind == "slab":
            front = z > 0.28
            gx, gy = np.floor((x + 0.5) * 11), np.floor((y + 1) * 11)
            fx, fy = np.mod((x + 0.5) * 11, 1), np.mod((y + 1) * 11, 1)
            on = noise(gx * 1.37, gy * 1.91, o, 0.83, 11)
            on2 = noise(gx * 1.11, gy * 1.57, o, 0.91, 17)
            cell = (np.abs(fx - 0.5) < 0.32) & (np.abs(fy - 0.5) < 0.18)
            env = np.exp(-(x / 0.33) ** 2 - ((y - 0.08) / 0.55) ** 2)
            a = front * cell * (on * 0.7 + env > 0.62) * 1.0
            b = front * cell * (on2 * 0.7 + env > 0.62) * (a < 0.5) * 0.9
        elif kind == "fins":
            core = ell(x, y, z, (0, 0.06, -0.10), (0.42, 0.80, 0.52)) < 0.02
            w = 0.5 + 0.5 * np.sin(y * 9)
            a = core * (0.35 + 0.65 * w)
            b = core * (0.35 + 0.65 * (1 - w))
            met = (np.abs(y - 0.62) < 0.055) * (1 - core)
        elif kind == "visage":
            q = noise(x, y, z, 2.2, 21)
            v = gap(noise(x, y, z, 3.1, 22), 0.05) * (q > -0.15)
            v2 = gap(noise(x, y, z, 3.6, 23), 0.045) * (q < 0.15)
            eye = step(0.115, 0.06, np.sqrt(((ax - 0.315) * 0.85) ** 2 + (y * 1.9) ** 2)) * (z > 0.3)
            a = np.maximum(eye, v * 0.65 * (z > -0.1))
            b = np.maximum(eye * 0.8, v2 * 0.65 * (z > -0.1))
            sec = (z < 0.02 + y * 0.15) * 1.0
        else:
            sun = ball(x, y, z, (0, 0.05, -0.1), 0.30) < 0.01
            q = noise(x, y, z, 5, 24)
            a = sun * np.clip(0.75 + 0.5 * q, 0, 1)
            b = sun * np.clip(0.75 - 0.5 * q, 0, 1)
            r = np.sqrt(x * x + (y - 0.05) ** 2 + (z + 0.1) ** 2)
            an = np.arctan2(y, x)
            tick = (np.mod(an * 14 / np.pi, 1) < 0.18) & (r > 0.4) & (y > -0.9)
            b = np.maximum(b, tick * 0.9)
            sec = ((r > 0.62) & (r < 0.78)) * 1.0
            met = 1.0 - sun
        met = np.where(nk, 1, met)
        return sec, met, np.clip(a, 0, 1), np.clip(b, 0, 1)
    return dict(f=f, paint=paint, rough=0.30, yaw=View.YAW, pitch=View.PITCH, weave=0.0, bare=True)


LENSES = [((-0.20, 0.30, 0.52), 0.20), ((0.24, 0.40, 0.50), 0.135), ((0.22, 0.10, 0.52), 0.10), ((-0.12, -0.02, 0.50), 0.075)]
SYNTHS = ["mask", "facet", "halo", "lens", "slab", "fins", "visage", "orrery"]


# ---- worn on the head ------------------------------------------------------

def worn(kind):
    """Implants and gear. Only the near side of the head (x > 0) carries large parts."""
    def f(x, y, z):
        ax = sym(x)
        if kind == "optic":  # a plate over the near eye with a lens
            plate = np.maximum(np.abs(ell(x, y, z, (0.335, 0.03, 0.40), (0.255, 0.235, 0.335))) - F(0.014), F(0.36) - z)
            plate = plate + F(0.010) * gap(np.sqrt((x - F(0.33)) ** 2 + (y - F(0.01)) ** 2) - F(0.165), 0.008)
            q = np.sqrt((x - F(0.330)) ** 2 + (y - F(0.005)) ** 2)
            ring = np.maximum(np.abs(q - F(0.095)) - F(0.020), np.abs(z - F(0.745)) - F(0.055)) - F(0.006)
            lens = ball(x, y, z, (0.33, 0.005, 0.62), 0.135)
            arm = chain(x, y, z, [(0.52, 0.06, 0.52), (0.68, 0.12, 0.20), (0.76, 0.02, -0.10)], [0.028, 0.030, 0.045], 0.02)
            return np.minimum(np.minimum(np.minimum(plate, ring), lens), arm)
        if kind == "temple":  # a machine where the ear was
            r = np.sqrt((y + F(0.12)) ** 2 + (z + F(0.10)) ** 2)
            d = np.maximum(r - F(0.25), np.abs(x - F(0.72)) - F(0.085)) - F(0.012)
            d = d + F(0.03) * gap(r - F(0.17), 0.016)
            d = np.minimum(d, np.maximum(r - F(0.09), np.abs(x - F(0.80)) - F(0.05)) - F(0.008))
            d = smin(d, chain(x, y, z, [(0.74, 0.12, -0.02), (0.715, 0.42, 0.10), (0.60, 0.62, 0.22)], [0.045, 0.036, 0.020], 0.02), 0.02)
            for i in range(3):
                d = np.minimum(d, chain(x, y, z, [(0.76, -0.24 - 0.02 * i, -0.02 - 0.10 * i), (0.74, -0.70, -0.08 - 0.13 * i), (0.52, -1.20, 0.02 - 0.17 * i), (0.55, -1.75, 0.02 - 0.2 * i)], [0.026] * 4, 0.03) + F(0.004) * np.abs(np.sin(y * F(60))))
            return d
        if kind == "diadem":  # a band of nodes across the brow
            shell = np.abs(ell(x, y, z, (0, 0.36, 0.0), (0.742, 0.74, 0.815))) - F(0.016)
            d = np.maximum(shell, np.abs(y - F(0.47) + ax * F(0.12) - F(0.08) * bump(x * x, 0.10)) - F(0.040)) - F(0.004)
            for a in (0, 0.26, 0.50):
                zz = F(0.0 + 0.835 * np.sqrt(max(1 - (a / 0.742) ** 2 - 0.02, 0)))
                d = np.minimum(d, ell(ax, y, z, (a, 0.50 - a * 0.12, zz), (0.042, 0.042, 0.035)))
            return d
        if kind == "glasses":
            d = None
            q = np.maximum(np.abs(ax - F(0.325)) - F(0.115), np.abs(y + F(0.012)) - F(0.055))
            o = np.sqrt(np.maximum(np.abs(ax - F(0.325)) - F(0.115), 0) ** 2 + np.maximum(np.abs(y + F(0.012)) - F(0.055), 0) ** 2)
            q = np.where(o > 0, o, q)
            bend = z - F(0.835) + ax * ax * F(0.42)
            d = np.sqrt((q - F(0.055)) ** 2 + bend * bend) - F(0.013)
            d = np.minimum(d, chain(ax, y, z, [(0.0, 0.040, 0.845), (0.11, 0.028, 0.825), (0.155, 0.0, 0.822)], [0.012] * 3, 0.01))
            return np.minimum(d, chain(ax, y, z, [(0.495, 0.03, 0.735), (0.66, 0.04, 0.45), (0.755, 0.02, -0.12)], [0.013, 0.014, 0.014], 0.01))
        if kind == "visor":  # a shield of dark glass over both eyes
            s = np.abs(ell(x, y, z, (0, 0.02, 0.10), (0.735, 0.80, 0.775))) - F(0.012)
            d = np.maximum(s, np.maximum(y - F(0.145) - F(0.03) * ax, F(-0.13) + F(0.05) * np.exp(-(ax / F(0.10)) ** 2) + ax * F(0.02) - y))
            d = np.maximum(d, F(0.02) - z)
            return np.minimum(d, np.maximum(np.sqrt((y - F(0.02)) ** 2 + (z + F(0.08)) ** 2) - F(0.13), np.abs(ax - F(0.735)) - F(0.05)) - F(0.01))
        # headset: ear cup, band, microphone
        r = np.sqrt((y + F(0.15)) ** 2 + ((z + F(0.09)) * F(1.12)) ** 2)
        d = smax(r - F(0.265), np.abs(ax - F(0.80)) - F(0.085), 0.05)
        d = np.minimum(d, smax(r - F(0.17), np.abs(ax - F(0.90)) - F(0.03), 0.02))
        band = np.maximum(np.abs(np.sqrt(x * x + ((y - F(0.32)) * F(0.93)) ** 2) - F(0.86)) - F(0.026), np.abs(z + F(0.10)) - F(0.062)) - F(0.008)
        d = np.minimum(d, np.maximum(band, F(0.05) - y))
        d = np.minimum(d, chain(x, y, z, [(0.84, -0.32, 0.05), (0.72, -0.62, 0.50), (0.42, -0.80, 0.86)], [0.015, 0.014, 0.013], 0.02))
        return np.minimum(d, ell(x, y, z, (0.36, -0.80, 0.90), (0.075, 0.040, 0.040)))

    def paint(x, y, z, n):
        ax = np.abs(x)
        o = np.zeros_like(x)
        sec, met, a, b = o.copy(), o.copy() + 1, o.copy(), o.copy()
        if kind == "optic":
            q = np.sqrt((x - 0.33) ** 2 + (y - 0.005) ** 2)
            lens = (q < 0.075) & (z > 0.70)
            sec = ((q > 0.118) & (x < 0.60) & (z > 0.36)) * 1.0
            met = 1 - np.maximum(sec, lens)
            a = lens * (step(0.040, 0.015, q) + 0.7 * gap(q - 0.052, 0.007))
            b = sec * gap(q - 0.165, 0.007) * (np.arctan2(y, x - 0.33) > 0.3)
        elif kind == "temple":
            r = np.sqrt((y + 0.12) ** 2 + (z + 0.10) ** 2)
            sec = ((r > 0.19) & (r < 0.30) & (x > 0.6)) * 1.0
            a = gap(r - 0.17, 0.014) * (x > 0.7)
            b = step(0.045, 0.035, r) * (x > 0.8)
            met = 1 - sec
        elif kind == "diadem":
            for c in (0, 0.26, 0.50):
                a = np.maximum(a, step(0.036, 0.026, np.sqrt((ax - c) ** 2 + (y - 0.50 + c * 0.12) ** 2)))
        elif kind == "visor":
            sec = ((z > 0.03) & (ax < 0.735)) * 1.0
            met = 1 - sec
            a = gap(y + 0.085 - 0.02 * ax, 0.008) * sec * (x > 0.05) * (z > 0.2) * 0.8
            b = step(0.05, 0.04, np.sqrt((y - 0.02) ** 2 + (z + 0.08) ** 2)) * (ax > 0.75)
        elif kind == "headset":
            r = np.sqrt((y + 0.15) ** 2 + ((z + 0.09) * 1.12) ** 2)
            sec = ((r > 0.17) & (r < 0.30) & (ax > 0.65)) * 1.0
            met = 1 - sec
            a = gap(r - 0.12, 0.012) * (ax > 0.88)
        return sec, met, np.clip(a, 0, 1), np.clip(b, 0, 1)
    return dict(f=f, paint=paint, rough=0.30, yaw=View.YAW, pitch=View.PITCH, weave=0.0, worn=True)


WORN = ["optic", "temple", "diadem", "glasses", "visor", "headset"]


# ---- plates and circuits in the skin ---------------------------------------

def skin_plates(kind, x, y, z):
    """Masks painted on the skin itself: ceramic, seam, glow. They follow any face."""
    ax = np.abs(x)
    o = np.zeros_like(x)
    if kind == "jaw":  # near cheek and jaw
        e = np.minimum(x - 0.30 - 0.30 * (y + 0.75) - 0.10 * np.sin(y * 5), np.minimum(-0.28 - y + 0.25 * (x - 0.3), y + 1.13 - 1.1 * (x - 0.3)))
        seams = [y + 0.62 + (x - 0.4) * 0.35, x - 0.52 - (y + 0.7) * 0.2]
    elif kind == "half":  # everything on the near side
        e = np.minimum(x - 0.06 - 0.05 * np.sin(y * 7) - 0.16 * np.exp(-((y + 0.15) / 0.22) ** 2) * (z > 0.5), y + 1.25)
        e = np.minimum(e, np.where(z > 0.5, (np.sqrt((x / 0.31) ** 2 + ((y + 0.74) / 0.17) ** 2) - 1) * 0.16, 9))
        seams = [y - 0.40 - (x - 0.3) * 0.25, y + 0.42 - (x - 0.3) * 0.5, x - 0.55 - y * 0.1]
    elif kind == "brow":  # forehead and temple
        e = np.minimum(np.minimum(y - 0.30 - 0.18 * x, x + 0.18 - (y - 0.4) * 0.3), 1.05 - y)
        seams = [x - 0.22 - (y - 0.5) * 0.4, y - 0.62 + x * 0.2]
    elif kind == "neck":  # throat
        e = np.minimum(-1.04 - y - 0.12 * ax + 0.20 * (z < 0.2), y + 2.2)
        seams = [np.mod(y, 0.13) - 0.065, ax - 0.16]
    else:  # circuit: thin lines of light only
        e = o - 1
        seams = []
    m = step(-0.004, 0.006, e)
    dark = gap(e, 0.012)
    for s in seams:
        dark = np.maximum(dark, gap(s, 0.007) * m)
    glow = gap(e - 0.030, 0.005) * 0.0
    if kind == "jaw":
        glow = gap(seams[0], 0.006) * m * (x > 0.42)
    elif kind == "half":
        glow = np.maximum(gap(seams[1], 0.006) * m, gap(seams[0], 0.006) * m * (x > 0.3))
    elif kind == "brow":
        glow = gap(seams[0], 0.006) * m * (y < 0.75)
    elif kind == "neck":
        glow = gap(ax - 0.16, 0.007) * m * 0.9
    elif kind == "circuit":
        for pts in ([(0.44, 0.10), (0.56, -0.02), (0.56, -0.30), (0.47, -0.42), (0.47, -0.62)], [(0.62, 0.02), (0.62, -0.34), (0.55, -0.44), (0.55, -0.80)], [(0.20, 0.36), (0.42, 0.36), (0.52, 0.28), (0.60, 0.28)], [(0.10, 0.62), (0.10, 0.48), (0.34, 0.48), (0.48, 0.40)]):
            glow = np.maximum(glow, gap(np.sqrt(line2(x, y, pts)), 0.0075))
            for c in (pts[0], pts[-1]):
                q = np.sqrt((x - c[0]) ** 2 + (y - c[1]) ** 2)
                glow = np.maximum(glow, gap(q - 0.020, 0.007))
        glow = glow * (z > -0.05)
        dark = np.maximum(dark, glow * 0.8)
    return m, dark, np.clip(glow, 0, 1)


PLATES = ["jaw", "half", "brow", "neck", "circuit"]
