"""Check every file of section A: size, mode, margin, white icons, nozzle positions."""
import json
import os
import struct
import sys

import cairo
import numpy as np

from icons import ICONS
from kit import OUT

SPEC_ICONS = """fire boost target cruise jump drop assist dock map system close fuel cargo shield hull heat laser engine credits danger
market services shipyard undock star planet moon station music food hydrogen ore minerals metals machinery medicine computers""".split()
SHIPS = "sparrow mule kestrel fang heron".split()
want = {f"ship_{n}": 256 for n in SHIPS}
want.update({f"station_{n}": 512 for n in "ring cylinder outpost refinery".split()})
want.update({n: 128 for n in "cargo beacon satellite wreck".split()})
want.update({f"icon_{n}": 96 for n in SPEC_ICONS})
want.update(app_back=432, app_front=432, app_legacy=192)
bad = []


def check(ok, msg):
    if not ok:
        bad.append(msg)


def load(path):
    s = cairo.ImageSurface.create_from_png(path)
    a = np.frombuffer(s.get_data(), np.uint8).reshape(s.get_height(), s.get_stride() // 4, 4)
    return a[:, :s.get_width()]


check(set(SPEC_ICONS) == set(ICONS), "icon list differs from the spec")
alpha = {}
for n, size in want.items():
    p = f"{OUT}/{n}.png"
    if not os.path.exists(p):
        check(False, f"{n}: missing")
        continue
    w, h, depth, mode = struct.unpack(">IIBB", open(p, "rb").read(26)[16:26])
    check((w, h) == (size, size), f"{n}: {w}x{h}, expected {size}")
    check((depth, mode) == (8, 6), f"{n}: not 8-bit RGBA")
    img = load(p)
    a = alpha[n] = img[..., 3]
    ys, xs = np.flatnonzero(a.any(1)), np.flatnonzero(a.any(0))
    m = min(ys[0], xs[0], size - 1 - ys[-1], size - 1 - xs[-1])
    if n == "app_back":
        check(a.min() == 255, "app_back: must be opaque")
        continue
    check(m >= 2, f"{n}: margin {m}")
    if n.startswith(("ship_", "station_")) or n in ("cargo", "beacon", "satellite", "wreck"):
        check(m <= 4, f"{n}: does not fill the canvas, margin {m}")
        c = size // 2
        check(a[c - 2:c + 2, c - 2:c + 2].min() > 250, f"{n}: empty centre")
    if n.startswith("icon_"):
        check((img[..., :3] == a[..., None]).all(), f"{n}: not pure white")
    if n == "app_front":
        y, x = np.nonzero(a > 40)
        r = np.hypot(x - 215.5, y - 215.5)
        out = (r > 132).sum() / len(r)
        check(out < 0.04, f"app_front: {out:.1%} outside the safe circle")
        print(f"app_front: {out:.2%} of the drawing outside the 264 px circle")

eng = json.load(open(f"{OUT}/engines.json"))
check(set(eng) == {f"ship_{n}" for n in SHIPS}, "engines.json: ship list")
for n, rows in eng.items():
    a = alpha[n]
    for x, y, w in rows:
        px, py = int((x + 1) * 128), int((y + 1) * 128)
        check(y > 0.5, f"{n}: nozzle at y={y} not on the lower hull")
        check(a[py - 5:py - 2, px - 1:px + 2].min() > 200, f"{n}: no hull above nozzle {x},{y}")
        check(a[min(py + 4, 255), px] < 30, f"{n}: hull below nozzle {x},{y}")
        row = np.flatnonzero(a[py - 3] > 128)
        half = int(w * 64)
        got = ((row > px - half * 1.6) & (row < px + half * 1.6)).sum() / 128
        check(abs(got - w) < 0.05, f"{n}: nozzle width {w}, measured {got:.3f}")
print(f"{len(want)} pictures, {sum(map(len, eng.values()))} nozzles checked")
print("\n".join(bad) if bad else "all good")
sys.exit(bool(bad))
