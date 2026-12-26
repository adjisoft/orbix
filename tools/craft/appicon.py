"""Android app icon: app_back.png, app_front.png (432) and app_legacy.png (192)."""
import math

from kit import *
from ships import sparrow

T = math.tau
N, SS = 432, 3
S = N * SS


def ctx():
    s = cairo.ImageSurface(cairo.FORMAT_ARGB32, S, S)
    c = cairo.Context(s)
    c.scale(S / 2, S / 2)
    c.translate(1, 1)
    return s, c


def pixels(s):
    s.flush()
    a = np.frombuffer(s.get_data(), np.uint8).reshape(S, S, 4).astype(np.float32) / 255
    al = a[..., 3:]
    return np.where(al > 0, a[..., 2::-1] / np.maximum(al, 1 / 255), 0), al


def over(dst, src, al):
    return dst * (1 - al) + src * al


def back():
    y, x = (np.mgrid[0:S, 0:S].astype(np.float32) + 0.5) / S * 2 - 1
    img = np.stack([0.016 + 0.020 * (1 - y), 0.030 + 0.035 * (1 - y), 0.075 + 0.075 * (1 - y)], -1) / 1.4
    n = fbm(S, S, S / 2.2, 5, 6)
    m = fbm(S, S, S / 3.1, 9, 6)
    d = np.exp(-((x * 0.75 + y * 0.9 + 0.15 + (m - 0.5) * 0.9) / 0.42) ** 2)
    img += (smoothstep(0.38, 0.80, n) * d)[..., None] * np.array([0.05, 0.40, 0.44])
    img += (smoothstep(0.45, 0.85, m) * d)[..., None] * np.array([0.42, 0.20, 0.10]) * 0.7
    rng = np.random.default_rng(4)
    s, c = ctx()
    for _ in range(170):
        px, py, r = rng.uniform(-1, 1), rng.uniform(-1, 1), 0.0022 + 0.006 * rng.random() ** 5
        c.arc(px, py, r, 0, T)
        c.set_source_rgba(*[(1, 0.9, 0.78), (0.8, 0.9, 1), (1, 1, 1)][rng.integers(3)], rng.uniform(0.35, 1))
        c.fill()
    img = over(img, *pixels(s))
    # planet limb rising from below, lit from the upper left
    cx, cy, R = 0.42, 1.52, 1.25
    r = np.hypot(x - cx, y - cy)
    air = np.exp(-np.clip(r - R, 0, None) / 0.050) * (r >= R - 0.01)
    side = smoothstep(-1.0, 0.75, -((x - cx) * 0.55 + (y - cy) * 0.72) / np.maximum(r, 0.1))
    img += (air * side)[..., None] * np.array([0.20, 0.72, 0.74]) * 0.75
    disc = np.clip((R - r) * S / 2, 0, 1)
    nz = np.sqrt(np.clip(1 - (r / R) ** 2, 0, 1))
    lam = np.clip(-(x - cx) / R * 0.52 - (y - cy) / R * 0.60 + nz * 0.42, 0, 1)
    land = fbm(S, S, S / 5, 21, 6, (1.6, 1))
    cloud = fbm(S, S, S / 4, 33, 6, (2.4, 0.8))
    k = smoothstep(0.50, 0.56, land)[..., None]
    surf = np.array([0.03, 0.17, 0.30]) * (1 - k) + np.array([0.24, 0.27, 0.19]) * k * (0.6 + 0.8 * land[..., None])
    w = smoothstep(0.50, 0.74, cloud)[..., None] * 0.8
    surf = surf * (1 - w) + 0.80 * w
    rim = np.clip(1 - nz, 0, 1)[..., None] ** 3
    surf = surf * (1 - 0.6 * rim) + np.array([0.24, 0.72, 0.78]) * 0.6 * rim
    shade = (lam ** 0.8)[..., None] * 1.25 + 0.03
    img = over(img, np.clip(surf * shade, 0, 1), disc[..., None])
    return np.clip(img, 0, 1)


def front():
    """Ship climbing through an orbit ring. Content stays inside the 264 px safe circle (radius 0.61)."""
    rot = 0.62
    k = Kit(N, SS, (1, 0, 0), 7)
    with k.at(0.035, -0.055, rot, 0.475):
        sparrow(k)
    ship = k.render(wear=0.35, grime=0.12, exposure=1.12)  # reduced; used for its own alpha
    noz = [(a, b) for a, b, _ in k.nozzles]
    ship = np.repeat(np.repeat(ship.astype(np.float32) / 255, SS, 0), SS, 1)

    def ring(c, a0, a1):
        def arc():
            c.save()
            c.rotate(-0.42)
            c.scale(0.575, 0.235)
            c.arc(0, 0.12, 1, a0, a1)
            c.restore()
        for w, a in ((0.075, 0.06), (0.052, 0.12), (0.036, 0.22)):
            arc()
            c.set_source_rgba(*hexc("#61e0d6"), a)
            c.set_line_width(w)
            c.stroke()
        arc()
        c.set_source_rgb(*hexc("#61e0d6"))
        c.set_line_width(0.024)
        c.stroke()
        arc()
        c.set_source_rgba(0.9, 1, 1, 0.8)
        c.set_line_width(0.008)
        c.stroke()

    out, A = np.zeros((S, S, 3), np.float32), np.zeros((S, S, 1), np.float32)

    def add(rgb, al):
        nonlocal out, A
        a = al + A * (1 - al)
        out = np.where(a > 0, (rgb * al + out * A * (1 - al)) / np.maximum(a, 1e-5), 0)
        A = a
    s, c = ctx()
    ring(c, math.pi, T)
    add(*pixels(s))
    s, c = ctx()
    for px, py in noz:  # exhaust
        c.save()
        c.translate(px, py)
        c.rotate(rot)
        for w, L, col, a in ((0.075, 0.36, "#ff9a3c", 0.55), (0.055, 0.28, "#ffb552", 0.9), (0.032, 0.18, "#fff0c8", 1.0)):
            g = cairo.LinearGradient(0, 0, 0, L)
            g.add_color_stop_rgba(0, *hexc(col), a)
            g.add_color_stop_rgba(0.5, *hexc(col), a * 0.6)
            g.add_color_stop_rgba(1, *hexc(col), 0)
            c.set_source(g)
            c.move_to(-w, -0.01)
            c.curve_to(-w * 1.05, L * 0.35, -w * 0.3, L * 0.7, 0, L)
            c.curve_to(w * 0.3, L * 0.7, w * 1.05, L * 0.35, w, -0.01)
            c.close_path()
            c.fill()
        c.restore()
    add(*pixels(s))
    add(ship[..., :3], ship[..., 3:])
    s, c = ctx()
    ring(c, 0, math.pi)
    add(*pixels(s))
    return out, A


def shrink(rgb, a, n):
    """Area average to n pixels, in linear light, premultiplied."""
    m = rgb.shape[0]
    lin = np.concatenate([to_linear(rgb) * a, a], -1)
    edges = np.linspace(0, m, n + 1)
    for ax in (0, 1):
        c = np.concatenate([np.zeros_like(np.take(lin, [0], ax)), np.cumsum(lin, ax, dtype=np.float64)], ax)
        i = np.minimum(edges.astype(int), m - 1)
        f = (edges - i).reshape((-1, 1, 1) if ax == 0 else (1, -1, 1))
        v = np.take(c, i, ax) * (1 - f) + np.take(c, i + 1, ax) * f
        lin = np.diff(v, axis=ax) / (m / n)
    al = np.clip(lin[..., 3:], 0, 1)
    out = np.concatenate([to_srgb(np.where(al > 0.002, lin[..., :3] / np.maximum(al, 1e-6), 0)), al], -1)
    return (np.clip(out, 0, 1) * 255 + 0.5).astype(np.uint8)


if __name__ == "__main__":
    b = back()
    f, fa = front()
    write_png(f"{OUT}/app_back.png", shrink(b, np.ones((S, S, 1)), N))
    write_png(f"{OUT}/app_front.png", shrink(f, fa, N))
    # legacy: the middle of both layers, rounded corners, 4 px margin
    m = int(S * 0.15)
    full = over(b, f, fa)[m:S - m, m:S - m]
    n = full.shape[0]
    q = cairo.ImageSurface(cairo.FORMAT_A8, n, n)
    c = cairo.Context(q)
    rrect(n / 2, n / 2, n * (1 - 8 / 192), n * (1 - 8 / 192), n * 0.21)(c)
    c.fill()
    q.flush()
    a = np.frombuffer(q.get_data(), np.uint8).reshape(n, q.get_stride())[:, :n, None].astype(np.float32) / 255
    write_png(f"{OUT}/app_legacy.png", shrink(full, a, 192))
