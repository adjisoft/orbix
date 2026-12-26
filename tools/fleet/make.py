"""Draw ships. python3 make.py [pattern ...], for example `make.py human` or `make.py sloop_augmented`. Updates fleet.json."""
import fcntl
import json
import os
import sys
import time

import numpy as np

import augmented
import human
import synthetic
from forge import CANVAS, OUT, forge, write_png

FACTIONS = dict(human=human, augmented=augmented, synthetic=synthetic)
SS = {256: 6, 512: 4, 1024: 3}


def build(name, ss=None):
    hull, faction = name.split("_")
    fn, opt = FACTIONS[faction].SHIPS[hull]
    size = CANVAS[hull]
    seed = 100 * list(FACTIONS).index(faction) + list(CANVAS).index(hull) + 3
    k, img = forge(fn, size, ss or SS[size], seed, **opt)
    write_png(f"{OUT}/{name}.png", img)
    a = img[..., 3] > 128
    xs, ys = np.flatnonzero(a.any(0)), np.flatnonzero(a.any(1))
    r = lambda v: [round(float(q), 4) for q in v]
    return dict(width=round(float((xs[-1] - xs[0] + 1) / (ys[-1] - ys[0] + 1)), 4), engines=[r(e) for e in sorted(k.nozzles)], mounts=[r(m) for m in k.mounts])


def save(name, meta):
    """Merge one ship into fleet.json; several processes may do this at once."""
    path = f"{OUT}/fleet.json"
    with open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "make.py")) as lock:
        fcntl.flock(lock, fcntl.LOCK_EX)
        data = json.load(open(path)) if os.path.exists(path) else {}
        data[name] = meta
        order = [f"{h}_{f}" for h in CANVAS for f in FACTIONS]
        rows = ",\n".join(f'  "{n}": {json.dumps(data[n])}' for n in order if n in data)
        with open(path + ".new", "w") as f:
            f.write("{\n" + rows + "\n}\n")
        os.replace(path + ".new", path)


if __name__ == "__main__":
    args = [a for a in sys.argv[1:] if not a.startswith("ss=")]
    ss = next((int(a[3:]) for a in sys.argv[1:] if a.startswith("ss=")), None)
    # small classes first: big ships carry pictures of small ones
    for n in [f"{h}_{f}" for h in CANVAS for f in FACTIONS]:
        if n.split("_")[0] in FACTIONS[n.split("_")[1]].SHIPS and (not args or any(a in n for a in args)):
            t = time.time()
            save(n, build(n, ss))
            print(f"{n} {time.time() - t:.1f}s", flush=True)
