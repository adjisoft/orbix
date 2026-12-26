"""Draws the parts of the portraits into assets/src/people: python3 build.py [names ...], without names lists them all.

The pictures hold light and masks, not colours; `src/portrait.rs` mixes them. Channels are stored as square roots.
  light   red key light, green sky light, blue rim light, alpha shine        (heads: green below 40 is the edge of the head)
  matter  red 0 main / 128 second / 255 metal, green and blue two patterns of light, alpha cover
  face    red lips, green white of the eye or teeth, blue iris, alpha dark lines
  hair    red key light, green sky light, blue rim light, alpha cover
"""
import os
import sys
import time

import cairo
import numpy as np

import hair
import head as H
import shapes
from sdf import *  # noqa: F401,F403

HERE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.normpath(os.path.join(HERE, "../../assets/src/people"))
CACHE = os.environ.get("PEOPLE_CACHE", "/tmp/orbix-people")
N = 320
SS = 2
HEAD = (0.17, 0.09, 0.80, 0.94)
EYES = (0.21, 0.34, 0.61, 0.49)
MOUTH = (0.25, 0.55, 0.58, 0.77)
FACE = (0.21, 0.33, 0.61, 0.74)

_w = dict(throat=0.0, brow=-1.0, eye_w=1.10, chin_y=0.35, lash=1.0, temple=-0.3)
HEADS = [
    # women, younger
    dict(_w, jaw_w=-0.8, chin_w=-0.9, l_up=0.45, l_low=0.45, l_w=-0.3, neck=0.375, n_w=-0.55, n_len=-0.5, n_up=0.7, n_tip=-0.8, open=1.22, fat=0.25, cheek=0.3),
    dict(_w, jaw_w=-0.5, chin_w=-0.6, l_up=0.80, l_low=0.80, l_z=0.6, neck=0.385, n_w=0.55, n_bridge=-0.6, n_wing=0.4, n_z=-0.25, n_len=-0.3, open=1.18, fat=0.35, cheek=0.5),
    dict(_w, jaw_w=-0.7, chin_w=-0.8, fold=0.80, open=1.08, tilt=0.7, neck=0.375, n_w=-0.1, n_bridge=-0.6, n_z=-0.35, n_len=-0.45, n_tip=-0.4, cheek=0.5, l_up=0.35, l_low=0.45, l_w=-0.3, fat=0.25),
    dict(_w, jaw_w=-0.4, chin_w=-0.5, chin_y=0.15, cheek=1.0, n_hump=0.3, n_len=0.0, n_w=-0.4, n_tip=-0.5, neck=0.39, l_up=0.25, l_low=0.35, l_w=0.3, tilt=0.8, open=1.12),
    # women, older
    dict(_w, jaw_w=-0.5, chin_w=-0.5, lines=0.60, bag=0.5, fat=0.40, open=1.0, fold=0.25, neck=0.40, l_up=0.0, l_low=0.1, n_len=-0.1, n_w=-0.3, cheek=0.3),
    dict(_w, jaw_w=-0.2, chin_w=-0.3, lines=0.50, bag=0.4, fat=0.6, open=1.0, neck=0.42, l_up=0.5, l_low=0.5, l_z=0.4, n_w=0.6, n_bridge=-0.5, n_wing=0.5, cheek=0.4),
    dict(_w, jaw_w=-0.5, chin_w=-0.5, lines=0.90, bag=0.7, fat=-0.1, cheek=0.7, open=0.90, fold=0.6, neck=0.385, l_up=-0.3, l_low=0.0, n_bridge=-0.3, n_z=-0.2, n_w=-0.2),
    # men, younger
    dict(jaw_w=0.6, chin_w=0.6, brow=0.5, neck=0.51, l_up=-0.3, l_low=0.0, n_w=0.1, open=0.90),
    dict(jaw_w=0.4, chin_w=0.4, brow=0.4, neck=0.52, l_up=0.7, l_low=0.7, l_z=0.7, n_w=1.0, n_bridge=-0.5, n_wing=0.8, open=0.92),
    dict(jaw_w=0.3, chin_w=0.2, brow=0.0, neck=0.49, fold=0.85, open=0.80, tilt=0.4, cheek=0.5, n_w=0.4, n_bridge=-0.5, n_z=-0.2, l_up=-0.1),
    dict(jaw_w=-0.1, chin_w=0.2, brow=0.8, neck=0.47, deep=0.6, cheek=0.8, n_hump=0.9, n_len=0.6, l_up=-0.4, l_low=-0.1, open=0.86, fat=-0.4),
    # men, older
    dict(jaw_w=0.9, chin_w=0.6, brow=0.7, neck=0.57, fat=0.9, lines=0.55, bag=0.7, open=0.82, l_up=-0.5, n_w=0.4, n_tip=0.8, fold=0.3),
    dict(jaw_w=0.0, chin_w=0.3, brow=0.9, neck=0.47, fat=-0.6, cheek=0.9, lines=1.0, bag=0.9, open=0.80, fold=0.5, deep=0.6, n_len=0.7, n_hump=0.7, l_up=-0.8, l_low=-0.5),
    dict(jaw_w=0.6, chin_w=0.5, brow=0.6, neck=0.54, fat=0.3, lines=0.85, bag=0.6, open=0.84, l_up=0.4, l_low=0.5, n_w=1.0, n_bridge=-0.4, n_wing=0.9),
    dict(jaw_w=0.4, chin_w=0.2, brow=0.3, neck=0.50, lines=0.9, bag=0.8, fold=0.9, open=0.72, cheek=0.7, n_w=0.4, n_bridge=-0.3, l_up=-0.4),
]
for i, h in enumerate(HEADS):
    h["seed"] = i + 1
FIT = H.params(neck=0.50)  # the head that everything else is fitted to


def root(v, top=1.0):
    return np.sqrt(np.clip(v / top, 0, 1))


def bytes4(a, b, c, d):
    return (np.clip(np.stack([a, b, c, d], -1), 0, 1) * 255 + 0.5).astype(np.uint8)


def view(window, ss=SS):
    return View(N * ss, window)


def halved(view_, ok, planes, ss=SS):
    """Averages over the covered points only. Returns the planes and the cover."""
    cov = plane(view_, ok, 1.0)
    c = half(cov, ss)
    return [half(plane(view_, ok, p), ss) / np.maximum(c, 1e-3) for p in planes], c


def soft_light(img, k=0.5):
    """Light spreads under the skin."""
    b = blur(np.pad(img, 4, mode="edge"), 1, 2)[4:-4, 4:-4]
    return img * (1 - k) + b * k


def face_parts(P, window):
    v = view(window)
    f = turned(lambda x, y, z: H.head(x, y, z, P))
    t = march(f, v)

    def local(p):
        x, y, z = to_head(p[:, 0], p[:, 1], p[:, 2])
        return x, H.sym(x), y, z

    def rough(p):
        x, ax, y, z = local(p)
        return np.where(H.eyeball(ax, y, z, P) < 0.004, 0.20, 0.50 - 0.12 * H.lip_mask(x, y, z, P)).astype(F)
    L = light(f, v, t, rough, turned(H.skin_detail(P)))
    x, ax, y, z = local(L["p"])
    eye = H.eyeball(ax, y, z, P) < 0.004
    lips = H.lip_mask(x, y, z, P)
    teeth = np.zeros_like(x)
    if P["gape"]:
        te = ell(x, y, z, (0, -0.705, 0.40), (0.24, 0.055, 0.345)) < 0.004
        teeth = te * 0.75
        lips = lips * ~te
        dark_in = step(0.76, 0.66, z) * (np.abs(y + 0.76) < 0.09) * (ax < 0.2) * ~te
    # the eyes look at the viewer
    g = to_head(*np.array([[-0.05], [0.0], [1.0]], F), pivot=(0, 0, 0))
    g = unit(np.array([q[0] for q in g]) * (0.85, 1, 1))
    e = np.stack([x - np.sign(x) * H.EYE[0], y - H.EYE[1], z - H.EYE[2] + 0.05 * P["deep"]], 1) / H.EYE_R
    a = np.sqrt(np.clip(1 - (e @ g) ** 2, 0, 1)) * H.EYE_R
    a = np.where(e @ g > 0, a, 1)
    ang = np.arctan2(e[:, 1], e[:, 0] - e[:, 2] * g[0])
    iris = step(0.0625, 0.0565, a) * eye
    fibre = 0.55 + 0.22 * noise(ang * 5, a * 20, a * 0, 1.6, 80) + 0.35 * step(0.052, 0.030, a) - 0.30 * bump((a - 0.058) ** 2, 0.007)
    pupil = step(0.0270, 0.0220, a) * eye
    # line of the lashes and the wet edge
    ex, ey, ez = H.eye_local(ax, y, z, P)
    u = ex / F(0.142 * P["eye_w"])
    hu, hl = H.lid_edges(u, P)
    lash = bump((ey - hu - 0.006) ** 2, 0.0105 + 0.004 * np.clip(u, 0, 1) + P["lash"] * (0.003 + 0.006 * np.clip(u, 0, 1))) * step(1.25, 0.95, np.abs(u)) * (ez > 0.02) * 0.95
    lash = np.maximum(lash, 0.42 * bump((ey - hl + 0.006) ** 2, 0.007) * step(1.15, 0.6, np.abs(u - 0.2)) * (ez > 0.02))
    line = np.maximum(lash, pupil)
    if P["gape"]:
        line = np.maximum(line, dark_in * 0.9)
    else:
        seam = bump((y + 0.735) ** 2 * 0.6, 0.012) * step(0.27, 0.2, ax) * (z > 0.5) * (1 - np.clip(L["ao"] * 1.5, 0, 1))
        line = np.maximum(line, seam * 0.9)
    (k, s, r, sp, lm, wh, ir, li), c = halved(v, L["ok"], [L["key"], L["sky"], L["rim"], L["spec"], lips, np.maximum(eye * 1.0, teeth), iris * np.clip(fibre, 0.15, 1), line])
    k, s = soft_light(k), soft_light(s, 0.3)
    green = np.where(c > 0, np.minimum(1, c) * (40 + 215 * root(s)) / 255, 0)
    return bytes4(root(k) * c, green, root(r) * c, root(sp, 2.0) * c), bytes4(lm, wh, ir, li)


def cut(img, frm, to):
    """The part `to` of a picture that shows the window `frm`."""
    x0, y0 = int(round(frm[0] * N)), int(round(frm[1] * N))
    a, b, c, d = (int(round(q * N)) for q in to)
    return img[b - y0:d - y0, a - x0:c - x0]


def save(name, img, window):
    os.makedirs(OUT, exist_ok=True)
    write_png(os.path.join(OUT, name + ".png"), img)
    with open(os.path.join(OUT, name + ".at"), "w") as f:
        f.write("%d %d\n" % (int(round(window[0] * N)), int(round(window[1] * N))))


def draw_head(i):
    P = H.params(**HEADS[i])
    a, b = face_parts(P, HEAD)
    save("head%02d" % i, a, HEAD)
    save("face%02d" % i, cut(b, HEAD, FACE), FACE)
    a, b = face_parts(dict(P, open=0.0), EYES)
    save("shut%02d" % i, a, EYES)
    save("lash%02d" % i, b, EYES)
    a, b = face_parts(dict(P, gape=0.75), MOUTH)
    save("talk%02d" % i, a, MOUTH)
    save("bite%02d" % i, b, MOUTH)


def fit_depth(window, ss):
    """Depth of the standard head, in world z."""
    path = os.path.join(CACHE, "fit.npy")
    if not os.path.exists(path):
        os.makedirs(CACHE, exist_ok=True)
        v = View(N * 2)
        t = march(turned(lambda x, y, z: H.head(x, y, z, FIT, False)), v)
        d = (v.o + v.d * np.where(np.isfinite(t), t, 0)[:, None])[:, 2]
        np.save(path, np.where(np.isfinite(t), d, -99).reshape(N * 2, N * 2))
    d = np.load(path)
    k = ss // 2
    d = np.repeat(np.repeat(d, k, 0), k, 1) if k > 1 else d
    v = View(N * ss, window)
    return d[v.y0:v.y0 + v.h, v.x0:v.x0 + v.w]


def draw_hair(name):
    w = (0, 0, 1, 1)
    h = hair.style(name, N, w, fit_depth(w, 4), seed=7)
    a = h[..., 3]
    rgb = h[..., :3] / np.maximum(a[..., None], 1e-3)
    save(name, bytes4(root(rgb[..., 0]), root(rgb[..., 1]), root(rgb[..., 2]), a), w)


def draw_shape(name, sh):
    w = (0, 0.55, 1, 1) if name in shapes.SUITS else ((0.14, 0.05, 0.86, 1) if name in shapes.SYNTHS else (0.10, 0.02, 0.92, 0.95))
    v = view(w)
    f = turned(sh["f"], sh["yaw"], sh["pitch"])
    t = march(f, v, steps=90, relax=0.75)
    skin = turned(lambda x, y, z: H.head(x, y, z, FIT, False))
    if not sh.get("bare"):
        depth = fit_depth(w, SS).reshape(-1)
        z = (v.o + v.d * np.where(np.isfinite(t), t, 0)[:, None])[:, 2]
        t[(z < depth - 0.02)] = np.inf
    weave = sh["weave"]

    def fine(x, y, z):
        d = f(x, y, z)
        return d + F(weave) * noise(x, y, z, 22, 90) + F(weave * 0.7) * noise(x, y, z, 45, 91) if weave else d + F(0.0006) * noise(x, y, z, 14, 92)

    def under(p, l):
        return shadow(skin, p, np.tile(l, (len(p), 1)), l, far=3.2, start=0.05)
    L = light(f, v, t, sh["rough"], fine, under if not sh.get("bare") else None)
    p = L["p"]
    n = L["n"]
    x, y, z = to_head(p[:, 0], p[:, 1], p[:, 2], sh["yaw"], sh["pitch"])
    sec, met, a, b = (np.broadcast_to(np.asarray(q, F), x.shape) for q in sh["paint"](x, y, z, n))
    kind = np.where(met > 0.5, 1.0, 0.5 * np.clip(sec, 0, 1))
    (k, s, r, sp, m, a, b), c = halved(v, L["ok"], [L["key"], L["sky"], L["rim"], L["spec"], kind, a, b])
    on = c > 0
    save(name, bytes4(root(k) * on, root(s) * on, root(r) * on, root(sp, 2.0) * on), w)
    save(name + "_m", bytes4(m, a, b, c), w)


def draw_skin():
    """Colour of the skin, the same for every face: red blush, green blotches, blue freckles, alpha shadow of a beard."""
    P = H.params()
    v = view(HEAD)
    t = march(turned(lambda x, y, z: H.head(x, y, z, P, False)), v)
    ok = np.isfinite(t)
    p = v.o + v.d[ok] * t[ok][:, None]
    x, y, z = to_head(p[:, 0], p[:, 1], p[:, 2])
    ax = np.abs(x)
    blush = 0.75 * bump((ax - 0.40) ** 2 + ((y + 0.33) * 1.1) ** 2, 0.20) + 0.85 * bump(x * x * 1.5 + (y + 0.42) ** 2 + (z - 0.95) ** 2, 0.15) + 0.35 * bump(x * x * 0.6 + (y + 1.0) ** 2, 0.16)
    blush += 0.6 * (H.ear(ax, y, z) < 0.03) + 0.45 * bump((ax - 0.31) ** 2 * 0.5 + (y + 0.07) ** 2, 0.09)
    blush = blush * (0.8 + 0.35 * fbm(x, y, z, 5, 3, 50))
    blot = 0.5 + 0.40 * fbm(x, y, z, 3.0, 5, 51) + 0.16 * noise(x, y, z, 30, 52)
    fr = noise(x, y, z, 17, 53)
    freck = step(0.40, 0.72, fr) * np.clip(0.3 + bump(ax * ax * 0.35 + (y + 0.24) ** 2, 0.26), 0, 1) * (0.6 + 0.6 * noise(x, y, z, 4, 54))
    st = step(-0.02, 0.10, hair.beard(0.2)(np.stack([x, y, z], -1))) * (0.72 + 0.45 * noise(x, y, z, 40, 55))
    q, c = halved(v, ok, [blush, blot, freck, st])
    # spread past the edge, for faces that are a little wider
    for _ in range(8):
        for i in range(4):
            b = blur(np.pad(q[i] * (c > 0.5), 2), 1, 1)[2:-2, 2:-2]
            w = blur(np.pad((c > 0.5) * 1.0, 2), 1, 1)[2:-2, 2:-2]
            q[i] = np.where(c > 0.5, q[i], b / np.maximum(w, 1e-3))
        c = np.maximum(c, (blur(np.pad((c > 0.5) * 1.0, 2), 1, 1)[2:-2, 2:-2] > 0) * 1.0)
    save("skin", bytes4(*q), HEAD)


def draw_plate(name):
    """Ceramic, seam and glow in the skin: red, green, blue."""
    v = view(HEAD, 3)
    t = march(turned(lambda x, y, z: H.head(x, y, z, H.params(neck=0.55, jaw_w=0.5, fat=0.4), False)), v)
    ok = np.isfinite(t)
    p = v.o + v.d[ok] * t[ok][:, None]
    x, y, z = to_head(p[:, 0], p[:, 1], p[:, 2])
    q = shapes.skin_plates(name, x, y, z)
    q = [half(plane(v, ok, w), 3) for w in q]
    save("plate_" + name, bytes4(q[0], q[1], q[2], np.maximum(np.maximum(q[0], q[1]), q[2])), HEAD)


def draw_cabin(_=None):
    """Three blurred rooms, one per people, in red, green and blue: 160 x 160."""
    out = []
    for i in range(3):
        n = 160
        s = cairo.ImageSurface(cairo.FORMAT_ARGB32, n, n)
        c = cairo.Context(s)
        c.scale(n, n)
        rng = np.random.default_rng(100 + i)
        c.set_source_rgb(0.10, 0.10, 0.10)
        c.paint()

        def bar(x, y, w, h, v, r=0.0):
            c.save()
            c.translate(x, y)
            c.rotate(r)
            c.set_source_rgba(1, 1, 1, v)
            c.rectangle(-w / 2, -h / 2, w, h)
            c.fill()
            c.restore()
        if i == 0:  # panels, a window frame, strip lights
            for k in range(7):
                bar(0.08 + 0.15 * k, 0.5, 0.012, 1.0, 0.10)
            bar(0.16, 0.30, 0.16, 0.34, 0.20)
            bar(0.86, 0.20, 0.30, 0.025, 0.85, -0.12)
            bar(0.90, 0.28, 0.26, 0.012, 0.45, -0.12)
            for k in range(16):
                bar(0.74 + 0.05 * (k % 5), 0.42 + 0.055 * (k // 5), 0.026, 0.018, rng.uniform(0.15, 0.8))
        elif i == 1:  # ribs and hanging lamps
            for k in range(6):
                c.set_source_rgba(1, 1, 1, 0.13)
                c.set_line_width(0.03)
                c.arc(0.5, 1.05, 0.30 + 0.17 * k, np.pi, 2 * np.pi)
                c.stroke()
            for k in range(9):
                x, y = rng.uniform(0, 1), rng.uniform(0.02, 0.55)
                c.set_source_rgba(1, 1, 1, rng.uniform(0.3, 0.9))
                c.arc(x, y, rng.uniform(0.012, 0.035), 0, 7)
                c.fill()
        else:  # racks of exact lights
            for k in range(12):
                x = 0.04 + 0.085 * k
                for j in range(14):
                    if rng.random() < 0.42:
                        bar(x, 0.05 + 0.065 * j, 0.045, 0.008, rng.uniform(0.15, 0.9))
            bar(0.80, 0.5, 0.012, 1.1, 0.7)
        s.flush()
        a = np.ndarray((n, n, 4), np.uint8, s.get_data())[..., 0] / 255.0
        p = np.pad(a, 24, mode="edge")
        b = 0.55 * blur(p, 3, 3) + 0.45 * blur(p, 8, 3)
        out.append(root(b[24:-24, 24:-24]))
    save("cabin", bytes4(*out, np.ones_like(out[0])), (0, 0, 0.5, 0.5))


JOBS = {"skin": draw_skin, "cabin": draw_cabin}
for _i in range(len(HEADS)):
    JOBS["head%02d" % _i] = lambda i=_i: draw_head(i)
for _n in hair.HAIR + hair.BEARDS + hair.BROWS:
    JOBS[_n] = lambda n=_n: draw_hair(n)
for _n in shapes.PLATES:
    JOBS["plate_" + _n] = lambda n=_n: draw_plate(n)
for _n in shapes.SUITS:
    JOBS[_n] = lambda n=_n: draw_shape(n, shapes.suit(n))
for _n in shapes.SYNTHS:
    JOBS[_n] = lambda n=_n: draw_shape(n, shapes.synth(n))
for _n in shapes.WORN:
    JOBS[_n] = lambda n=_n: draw_shape(n, shapes.worn(n))

if __name__ == "__main__":
    if len(sys.argv) == 1:
        print(" ".join(JOBS))
    for name in sys.argv[1:]:
        t0 = time.time()
        JOBS[name]()
        print(name, round(time.time() - t0, 1), flush=True)
