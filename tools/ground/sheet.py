#!/usr/bin/env python3
"""Contact sheets for checking the ground art.
sheet.py soils out.png name...                        each soil as 300 px tiles, then a piece at full size
sheet.py things out.png cell columns soil,soil name...  objects with their shadow on real ground; tiling overlays too"""
from groundlib import *


def tile(a, h, w, dy=0, dx=0):
    n = a.shape[-1]
    return a[:, (np.arange(h) + dy) % n][:, :, (np.arange(w) + dx) % n]


def fit(a, z):
    """Box reduction or bilinear enlargement to z pixels."""
    n = a.shape[-1]; k = n / z
    if k <= 1:
        x, y = np.meshgrid((np.arange(z, dtype=F) + 0.5) * F(k) - 0.5, (np.arange(z, dtype=F) + 0.5) * F(k) - 0.5)
        return sample(a, x, y)
    m = 4 if k < 8 else 2
    x, y = np.meshgrid((np.arange(z * m, dtype=F) + 0.5) * F(k / m) - 0.5, (np.arange(z * m, dtype=F) + 0.5) * F(k / m) - 0.5)
    return shrink(sample(a, x, y), m)


def over(bg, name, z):
    rgb, a = read(os.path.join(OUT, name + ".png")); a = np.broadcast_to(a, rgb.shape[1:])
    al = fit(a[None].astype(F), z); return bg * (1 - al) + fit((rgb * a).astype(F), z)


def main():
    mode, out = sys.argv[1:3]
    if mode == "soils":
        cellz = []
        for n in sys.argv[3:]:
            a, _ = read(os.path.join(OUT, f"soil_{n}.png")); cellz.append(np.concatenate([tile(fit(a, 300), 480, 480), a[:, 200:680, 300:780]], 2))
        cols = 2
    else:
        z, cols, soils = int(sys.argv[3]), int(sys.argv[4]), sys.argv[5].split(","); S = {s: read(os.path.join(OUT, f"soil_{s}.png"))[0] for s in soils}; cellz = []
        for i, n in enumerate(sys.argv[6:]):
            bg = tile(S[soils[i % len(soils)]], z, z, 137 * i, 211 * i)
            if os.path.exists(os.path.join(OUT, n + "_shadow.png")): bg = over(bg, n + "_shadow", z)
            cellz.append(over(bg, n, z))
    h, w = cellz[0].shape[1:]; rows = -(-len(cellz) // cols); sheet = np.zeros((3, rows * (h + 4), cols * (w + 4)), F)
    for i, c in enumerate(cellz):
        y, x = (i // cols) * (h + 4), (i % cols) * (w + 4); sheet[:, y:y + h, x:x + w] = c
    write_png(out, sheet)


main()
