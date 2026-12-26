#!/usr/bin/env python3
"""Checks assets/src/ground: nothing missing, sizes, exact tiling, alpha, margins. Exit code 1 when something is wrong."""
from groundlib import *

SOILS = "regolith basalt dust dunes salt ice snow lava rust gravel mud moss grass sand crystal ash".split()
THINGS = {f"{n}{i}": 256 for n, k in (("rock", 6), ("boulder", 3), ("crater", 3), ("crystal", 3), ("vent", 2), ("flora", 6), ("bones", 1), ("pod", 1), ("debris", 2)) for i in range(1, k + 1)}
THINGS |= {n: 512 for n in "ruin1 ruin2 ruin3 ruin4 monolith obelisk_ring wreck1 wreck2 camp mine lab pad".split()}
THINGS |= {"rover": 128, "drone": 64, "suit": 64, **{f"suit_walk{i}": 64 for i in range(1, 5)}, **{f"lander_{f}": 256 for f in ("human", "augmented", "synthetic")}}
bad = []


def check(ok, text):
    if not ok:
        bad.append(text)


def load(name, size):
    p = os.path.join(OUT, name + ".png")
    if not os.path.exists(p):
        bad.append(f"{name}: missing"); return None, None
    with open(p, "rb") as f:
        head = f.read(26)
    kind = head[25]                              # 0 grey, 2 rgb, 6 rgba
    rgb, a = read(p); check(rgb.shape[1:] == (size, size), f"{name}: size {rgb.shape[2]}x{rgb.shape[1]}, wanted {size}")
    return kind, np.concatenate([rgb * a, a[None]])


def seam(a):
    """Step over the edges compared with the median and the largest step inside: about 1 when the tile closes."""
    out = []
    for ax in (1, 2):
        d = np.abs(a - np.roll(a, 1, ax)).mean(0).mean(1 if ax == 1 else 0); out.append((d[0] / np.median(d), d[0] / d[1:].max()))
    return max(o[0] for o in out), max(o[1] for o in out)


def tiles(name, size, kinds):
    kind, a = load(name, size)
    if a is None: return
    check(kind in kinds, f"{name}: colour type {kind}")
    m, x = seam(a); check(m < 1.6 and x < 1.15, f"{name}: seam {m:.2f} of the median step, {x:.2f} of the largest")
    print(f"{name:18s} {size:5d}  seam {m:4.2f} / {x:4.2f}  mean {a[:3].mean():.2f}")


for s in SOILS:
    tiles("soil_" + s, 1024, (2,)); tiles("height_" + s, 512, (0,))
for s in ("water", "shore", "fog", "cloud", "flakes"):
    tiles(s, 512, (6,))
for n, size in THINGS.items():
    for name in (n, n + "_shadow"):
        kind, a = load(name, size)
        if a is None: continue
        al = a[3]; check(kind == 6, f"{name}: no alpha")
        rim = max(al[0].max(), al[-1].max(), al[:, 0].max(), al[:, -1].max()); check(rim < 0.02, f"{name}: touches the edge ({rim:.2f})")
        check(0.004 < (al > 0.1).mean() < 0.95, f"{name}: covers {(al > 0.1).mean():.3f}")
        if name.endswith("_shadow"): check(a[:3].max() < 0.01 and al.max() > 0.15, f"{name}: not a black shadow")
want = {f"{p}_{s}" for p in ("soil", "height") for s in SOILS} | {"water", "shore", "fog", "cloud", "flakes"} | set(THINGS) | {n + "_shadow" for n in THINGS}
extra = {f[:-4] for f in os.listdir(OUT) if f.endswith(".png")} - want
check(not extra, "not in the list: " + " ".join(sorted(extra)))
print(f"{len(want)} pictures wanted, {len(bad)} problems"); print("\n".join(bad)); sys.exit(bool(bad))
