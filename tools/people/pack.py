"""Packs assets/src/people into assets/people.png and writes the table src/portrait_parts.rs."""
import glob
import os
import struct
import zlib

import cairo
import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "../.."))
SRC = os.path.join(ROOT, "assets/src/people")
W = 2048


def read(path):
    """8-bit RGBA with straight alpha, as `write_png` leaves it (filter 1). Cairo would multiply by alpha."""
    b = open(path, "rb").read()
    w, h = struct.unpack(">II", b[16:24])
    i, data = 8, b""
    while i < len(b):
        n, tag = struct.unpack(">I4s", b[i:i + 8])
        if tag == b"IDAT":
            data += b[i + 8:i + 8 + n]
        i += 12 + n
    raw = np.frombuffer(zlib.decompress(data), np.uint8).reshape(h, w * 4 + 1)[:, 1:].reshape(h, w, 4)
    return np.cumsum(raw, axis=1, dtype=np.uint8)


def coarse(a, step):
    """Fewer steps of brightness pack much better; the game adds fine grain on top."""
    return np.minimum(np.round(a.astype(np.float32) / step) * step, 255).astype(np.uint8)


def write(path, a):
    """PNG with the best filter for each row."""
    h, w, _ = a.shape
    rows = a.reshape(h, w * 4).astype(np.int16)
    up = np.zeros_like(rows)
    up[1:] = rows[:-1]
    left = np.zeros_like(rows)
    left[:, 4:] = rows[:, :-4]
    ul = np.zeros_like(rows)
    ul[:, 4:] = up[:, :-4]
    p = left + up - ul
    pa, pb, pc = abs(p - left), abs(p - up), abs(p - ul)
    pae = np.where((pa <= pb) & (pa <= pc), left, np.where(pb <= pc, up, ul))
    cand = [rows, rows - left, rows - up, rows - (left + up) // 2, rows - pae]
    cand = [c.astype(np.uint8) for c in cand]
    cost = np.stack([np.abs(c.astype(np.int8).astype(np.int16)).sum(1) for c in cand])
    best = cost.argmin(0)
    raw = b"".join(bytes([best[y]]) + cand[best[y]][y].tobytes() for y in range(h))

    def chunk(tag, data):
        return struct.pack(">I", len(data)) + tag + data + struct.pack(">I", zlib.crc32(tag + data))
    c = zlib.compressobj(9, zlib.DEFLATED, 15, 9, zlib.Z_FILTERED)
    body = c.compress(raw) + c.flush()
    with open(path, "wb") as f:
        f.write(b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", w, h, 8, 6, 0, 0, 0)) + chunk(b"IDAT", body) + chunk(b"IEND", b""))


items = []
for p in sorted(glob.glob(SRC + "/*.png")):
    name = os.path.basename(p)[:-4]
    a = read(p)
    x, y = map(int, open(p[:-4] + ".at").read().split())
    # light of a shape is trimmed by its own cover, so that both pictures stay alike
    m = a
    if os.path.exists(os.path.join(SRC, name + "_m.png")):
        m = read(os.path.join(SRC, name + "_m.png"))
    if name not in ("skin", "cabin"):
        on = m[..., 3] > 2 if not name.startswith(("head", "face", "lash", "bite", "shut", "talk")) else m.max(-1) > 0
        r, c = np.nonzero(on.any(1))[0], np.nonzero(on.any(0))[0]
        a = a[r[0]:r[-1] + 1, c[0]:c[-1] + 1]
        on = on[r[0]:r[-1] + 1, c[0]:c[-1] + 1]
        x, y = x + c[0], y + r[0]
        a = a * on[..., None].astype(np.uint8)
    fine = name.startswith(("head", "shut", "talk"))
    a = coarse(a, 4 if fine else 6 if name.startswith(("face", "bite", "lash")) or name.endswith("_m") else 9 if a.shape[0] > 0 and os.path.exists(os.path.join(SRC, name + "_m.png")) is False and name not in ("skin", "cabin") else 5)
    items.append((name, a, x, y))

# shelves, tallest first
items.sort(key=lambda i: (-i[1].shape[0], i[0]))
shelves, table, bottom = [], [], 0
sheet = np.zeros((W, W, 4), np.uint8)
for name, a, x, y in items:
    h, w = a.shape[:2]
    for s in shelves:
        if s[1] >= h and s[2] + w <= W:
            break
    else:
        s = [bottom, h, 0]
        bottom += h + 1
        shelves.append(s)
    if s[0] + h > W:
        raise SystemExit("the sheet is full at " + name)
    sheet[s[0]:s[0] + h, s[2]:s[2] + w] = a
    table.append((name, s[2], s[0], w, h, x, y))
    s[2] += w + 1
sheet = sheet[:min(W, bottom)]
write(os.path.join(ROOT, "assets/people.png"), sheet)
with open(os.path.join(ROOT, "src/portrait_parts.rs"), "w") as f:
    f.write("//! Made by tools/people/pack.py. Name, place in the sheet (x, y, w, h), place in the 320 x 320 frame (x, y).\n\n")
    f.write("pub const PARTS: &[(&str, u16, u16, u16, u16, u16, u16)] = &[\n")
    for t in sorted(table):
        f.write("    (\"%s\", %d, %d, %d, %d, %d, %d),\n" % t)
    f.write("];\n")
print("sheet", sheet.shape, os.path.getsize(os.path.join(ROOT, "assets/people.png")) // 1024, "kB", len(table), "parts")
