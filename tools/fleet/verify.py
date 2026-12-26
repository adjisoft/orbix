"""Check the fleet pictures and fleet.json: size, margin, centring, width, mounts and engines on opaque pixels."""
import json
import os
import struct
import sys

import cairo
import numpy as np

from forge import CANVAS, OUT

MOUNTS = dict(drone=1, fighter=2, sloop=2, freighter=2, frigate=4, destroyer=6, cruiser=8, battleship=10, capital=12, titan=16)
TURRETS = "beam cannon railgun missile plasma".split()
bad = []


def check(ok, msg):
    if not ok:
        bad.append(msg)


def load(name, size):
    p = f"{OUT}/{name}.png"
    if not os.path.exists(p):
        check(False, f"{name}: missing")
        return None
    w, h, depth, mode = struct.unpack(">IIBB", open(p, "rb").read(26)[16:26])
    check((w, h, depth, mode) == (size, size, 8, 6), f"{name}: {w}x{h} depth {depth} mode {mode}, expected {size} RGBA")
    s = cairo.ImageSurface.create_from_png(p)
    return np.frombuffer(s.get_data(), np.uint8).reshape(h, s.get_stride() // 4, 4)[:, :w, 3].astype(int)


data = json.load(open(f"{OUT}/fleet.json"))
names = [f"{h}_{f}" for h in CANVAS for f in ("human", "augmented", "synthetic")]
check(set(data) == set(names), f"fleet.json: list of ships differs: {set(data) ^ set(names)}")
eng = 0
for n in names:
    size = CANVAS[n.split("_")[0]]
    a = load(n, size)
    if a is None or n not in data:
        continue
    ys, xs = np.flatnonzero((a > 8).any(1)), np.flatnonzero((a > 8).any(0))
    top, low, left, right = ys[0], size - 1 - ys[-1], xs[0], size - 1 - xs[-1]
    check(2 <= top <= 4 and 2 <= low <= 4, f"{n}: margins top {top}, bottom {low}")
    check(min(left, right) >= 2, f"{n}: side margins {left}, {right}")
    check(abs(left - right) <= max(2, size * 0.004), f"{n}: not centred, {left} left and {right} right")
    d = data[n]
    check(set(d) == {"width", "engines", "mounts"}, f"{n}: keys {list(d)}")
    xs, ys = np.flatnonzero((a > 128).any(0)), np.flatnonzero((a > 128).any(1))
    w = (xs[-1] - xs[0] + 1) / (ys[-1] - ys[0] + 1)
    check(abs(w - d["width"]) < 0.02, f"{n}: width {d['width']}, measured {w:.3f}")
    check(0.18 <= w <= 1, f"{n}: odd width {w:.3f}")
    check(len(d["mounts"]) == MOUNTS[n.split("_")[0]], f"{n}: {len(d['mounts'])} mounts")
    check(len({tuple(m) for m in d["mounts"]}) == len(d["mounts"]), f"{n}: two mounts at one place")
    at = lambda x, y: (int((x + 1) * size / 2), int((y + 1) * size / 2))
    for x, y in d["mounts"]:
        px, py = at(x, y)
        check(a[py - 2:py + 3, px - 2:px + 3].min() > 250, f"{n}: mount {x},{y} not on the hull")
    check(len(d["engines"]) > 0, f"{n}: no engines")
    for x, y, w in d["engines"]:
        eng += 1
        px, py = at(x, y)
        check(y > 0.45, f"{n}: engine {x},{y} not at the stern")
        check(0 < w < 0.5, f"{n}: engine width {w}")
        check(a[py, px] > 200, f"{n}: engine {x},{y} not on an opaque pixel")
        below = a[min(py + max(4, int(size * 0.03)), size - 1), px]
        check(below < 60, f"{n}: hull below engine {x},{y}")
for t in TURRETS:
    a = load(f"turret_{t}", 128)
    if a is None:
        continue
    ys, xs = np.flatnonzero((a > 8).any(1)), np.flatnonzero((a > 8).any(0))
    check(min(ys[0], xs[0], 127 - ys[-1], 127 - xs[-1]) >= 2, f"turret_{t}: margin")
    check(a[62:66, 62:66].min() > 250, f"turret_{t}: empty pivot")
    check(ys[0] < (24 if t == "missile" else 6), f"turret_{t}: barrel does not reach the top")
    check(abs((xs[0] + xs[-1]) / 2 - 63.5) <= 1, f"turret_{t}: not centred")
print(f"{len(names)} ships, {eng} engines, {sum(len(d['mounts']) for d in data.values())} mounts, {len(TURRETS)} turrets checked")
print("\n".join(bad) if bad else "all good")
sys.exit(bool(bad))
