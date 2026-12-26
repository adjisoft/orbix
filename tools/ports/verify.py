"""Check every file in assets/src/ports: completeness, size, mode, margin, centring, port, white icons."""
import os
import struct
import sys

import cairo
import numpy as np

from iconset import GOODS, ICONS, MODULES, OLD, OUT, UI

CRAFT = os.path.normpath(os.path.join(OUT, "../craft"))
CONTRACT = os.path.normpath(os.path.join(OUT, "../../../docs/DESIGN-0.3.md"))
want = {f"port_{m}_{f}": 1024 for m in "ring cylinder outpost refinery".split() for f in "human augmented synthetic".split()}
want.update(yard=1024, gate=512, derelict=512)
want.update({f"icon_{n}": 96 for n in GOODS + UI if n not in OLD})
want.update({f"icon_mod_{n}": 96 for n in MODULES})
bad = []


def check(ok, msg):
    if not ok:
        bad.append(msg)


def load(path):
    s = cairo.ImageSurface.create_from_png(path)
    return np.frombuffer(s.get_data(), np.uint8).reshape(s.get_height(), s.get_stride() // 4, 4)[:, :s.get_width()].astype(int)


text = open(CONTRACT).read()
for key, names in (("Goods keys", GOODS), ("Module keys", MODULES)):
    line = next(l for l in text.splitlines() if l.startswith(f"- {key}"))
    check(set(line.split("):", 1)[1].split()) == set(names), f"{key}: list differs from the contract")
check(len(ICONS) == len([n for n in want if n.startswith("icon_")]), "icon table differs from the list")
for n in OLD:
    check(os.path.exists(f"{CRAFT}/icon_{n}.png"), f"icon_{n}: missing in craft")
extra = {f[:-4] for f in os.listdir(OUT) if f.endswith(".png")} - set(want)
check(not extra, f"unexpected files: {sorted(extra)}")
for n, size in want.items():
    p = f"{OUT}/{n}.png"
    if not os.path.exists(p):
        check(False, f"{n}: missing")
        continue
    w, h, depth, mode = struct.unpack(">IIBB", open(p, "rb").read(26)[16:26])
    check((w, h, depth, mode) == (size, size, 8, 6), f"{n}: {w}x{h} depth {depth} mode {mode}")
    img = load(p)
    a = img[..., 3]
    ys, xs = np.flatnonzero((a > 8).any(1)), np.flatnonzero((a > 8).any(0))
    l, t, r, d = xs[0], ys[0], size - 1 - xs[-1], size - 1 - ys[-1]
    m = min(l, t, r, d)
    hard = np.concatenate([a[:2].ravel(), a[-2:].ravel(), a[:, :2].ravel(), a[:, -2:].ravel()]).max()
    check(hard == 0, f"{n}: paint inside the 2 px margin")
    if n.startswith("icon_"):
        check((img[..., :3] == a[..., None]).all(), f"{n}: not pure white")
        check(m <= 16 and a.max() == 255, f"{n}: too small, margin {m}")
        check(abs(l - r) <= 10 and abs(t - d) <= 12, f"{n}: off centre {l, t, r, d}")
        cover = (a > 128).mean()
        check(0.12 < cover < 0.72, f"{n}: covers {cover:.0%}")
        continue
    check(m <= size // 100, f"{n}: does not fill the canvas, margin {m}")
    c = size // 2
    half = size * 0.055
    y, x = np.mgrid[:size, :size]
    disc = np.hypot(x - c + 0.5, y - c + 0.5)
    # the derelict is open in the middle on purpose
    check(n == "derelict" or a[disc < half].min() > 250, f"{n}: hole in the centre")
    check(((a > 0) & (a < 255)).any() and (a == 0).mean() > 0.10, f"{n}: no clear surroundings")
    if n.startswith("port_"):
        # how far the outline reaches in each of eight directions, for turning on the spot
        ang = np.arctan2(y - c, x - c)
        reach = [disc[(a > 60) & (np.abs((ang - q * np.pi / 4 + np.pi) % (2 * np.pi) - np.pi) < np.pi / 8)].max() / c for q in range(8)]
        mass = np.array([(a * (x - c)).sum(), (a * (y - c)).sum()]) / a.sum() / size
        print(f"{n:26s} margin {m:2d}  reach {min(reach):.2f}..{max(reach):.2f}  centre of mass {mass[0]:+.3f} {mass[1]:+.3f}")
        check(np.abs(mass).max() < 0.03, f"{n}: centre of mass off by {mass}")
        lum = img[..., :3].max(-1)
        well, mark = lum[(disc > size * 0.036) & (disc < size * 0.055)], lum[disc < size * 0.034]
        check(mark.max() > 200, f"{n}: landing mark not lit")
        check(np.median(well) < 130, f"{n}: well not dark, {np.median(well):.0f}")
print(len(want), "pictures checked")
print("\n".join(bad) if bad else "all good")
sys.exit(bool(bad))
