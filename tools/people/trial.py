"""Quick look at a sculpture while modelling: python3 trial.py OUT.png [n] [key=value ...]"""
import sys
import time

import numpy as np

import head as H
from sdf import *  # noqa: F401,F403


def colour(L, P, skin=(0.62, 0.40, 0.29), iris=(0.20, 0.30, 0.34), key=(1.0, 0.86, 0.70), fill=(0.20, 0.30, 0.36), rimc=(0.35, 0.80, 0.80)):
    p = L["p"]
    x, y, z = to_head(p[:, 0], p[:, 1], p[:, 2])
    ax = H.sym(x)
    eye = H.eyeball(ax, y, z, P) < 0.004
    lips = H.lip_mask(x, y, z, P)[:, None]
    al = np.tile(np.array(skin), (len(p), 1))
    al = al * (1 - lips) + lips * np.array(skin) * (0.95, 0.60, 0.62)
    k, s = L["key"][:, None], L["sky"][:, None]
    # skin glows red at the edge of the shadow
    kk = np.concatenate([k ** 0.80, k ** 1.05, k ** 1.15], 1)
    c = al * (kk * np.array(key) * 2.1 + s * np.array(fill) * 0.9)
    c += (L["spec"] * 0.55)[:, None] * np.array(key) + L["rim"][:, None] * np.array(rimc) * 0.5
    # eyes look at the viewer
    gz = to_head(*np.array([[-0.05], [0.0], [1.0]], np.float32), pivot=(0, 0, 0))
    gz = unit(np.array([g[0] for g in gz]) * (0.8, 1, 1))
    ex = np.stack([x - np.sign(x) * H.EYE[0], y - H.EYE[1], z - H.EYE[2] + 0.05 * P["deep"]], 1) / H.EYE_R
    a = np.sqrt(np.clip(1 - (ex @ gz) ** 2, 0, 1)) * H.EYE_R
    e = np.tile(np.array((0.56, 0.50, 0.46)), (len(p), 1))
    ir = step(0.060, 0.054, a)[:, None]
    e = e * (1 - ir) + ir * np.array(iris) * (0.5 + 0.8 * step(0.06, 0.03, a))[:, None]
    e = e * (1 - step(0.026, 0.021, a)[:, None] * 0.96) * (1 - 0.5 * bump((a - 0.057) ** 2, 0.005)[:, None])
    ec = e * (k * np.array(key) * 1.6 + s * np.array(fill) * 0.9 + 0.02)
    c[eye] = ec[eye] + (L["spec"][eye] * 0.5)[:, None]
    return c


def tone(c):
    c = np.clip(c, 0, None)
    c = c * (1 + c / 2.2) / (1 + c)
    return np.clip(c, 0, 1) ** (1 / 2.2)


def render(P, n=256, window=(0.16, 0.10, 0.84, 1.0), extra=None):
    v = View(n, window)
    f = turned(lambda x, y, z: H.head(x, y, z, P))
    t = march(f, v)

    def rough(p):
        x, y, z = to_head(p[:, 0], p[:, 1], p[:, 2])
        e = H.eyeball(H.sym(x), y, z, P) < 0.004
        return np.where(e, 0.22, 0.52 - 0.10 * H.lip_mask(x, y, z, P)).astype(np.float32)
    L = light(f, v, t, rough, turned(H.skin_detail(P)))
    c = np.zeros((v.w * v.h, 3)) + (0.012, 0.016, 0.02)
    c[L["ok"]] = colour(L, P)
    return tone(c.reshape(v.h, v.w, 3))


def sheet(imgs, cols, path):
    h, w = imgs[0].shape[:2]
    rows = -(-len(imgs) // cols)
    S = np.zeros((rows * h, cols * w, 4), np.uint8)
    S[..., 3] = 255
    for i, m in enumerate(imgs):
        r, c = divmod(i, cols)
        S[r * h:r * h + h, c * w:c * w + w, :3] = (np.clip(m, 0, 1) * 255 + 0.5).astype(np.uint8)
    write_png(path, S)


if __name__ == "__main__":
    n = int(sys.argv[2]) if len(sys.argv) > 2 else 256
    kv = dict((a.split("=")[0], float(a.split("=")[1])) for a in sys.argv[3:])
    t0 = time.time()
    im = half(render(H.params(**kv), n * 2))
    print(im.shape, time.time() - t0)
    sheet([im], 1, sys.argv[1])
