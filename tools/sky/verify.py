"""Check every sky PNG against docs/ASSETS.md: name, size, mode, disc geometry, opacity, luminance."""
import os, struct, sys
import cairo
import numpy as np
from skylib import OUT

DISCS = ("mercury venus earth moon mars jupiter io europa ganymede callisto saturn titan uranus neptune triton pluto ceres "
         "rock1 rock2 rock3 desert1 desert2 lava1 lava2 ice1 ice2 ocean1 terra1 terra2 terra3 gas1 gas2 gas3 gas4 hotjup1 minnep1 minnep2 "
         "star_o star_b star_a star_f star_g star_k star_m star_l star_d star_wr").split()
OTHER = "ring_saturn ring_uranus ring_dust ring_ice shade air corona blackhole neutron comet".split()
AST = [f"asteroid{i}" for i in range(1, 7)]
BG = ("bg_milkyway bg_orion bg_carina bg_veil bg_dark bg_core bg_pillars bg_crab bg_ring bg_helix bg_dumbbell bg_catseye bg_butterfly bg_homunculus bg_rosette "
      "bg_trifid bg_lagoon bg_omega bg_horsehead bg_remnant bg_wolf bg_pleiades bg_globular bg_cluster").split()
HOLES, GLOW = ["hole_stellar", "hole_super"], "pulsar magnetar quark wr_wind".split()
bad = []


def check(name, ok, msg):
    if not ok:
        bad.append(f"{name}: {msg}")


def load(name, size, opaque):
    p = os.path.join(OUT, name + ".png")
    if not os.path.exists(p):
        bad.append(name + ": missing"); return None
    head = open(p, "rb").read(33)
    w, h, depth, ctype = struct.unpack(">IIBB", head[16:26])
    check(name, (w, h) == (size, size), f"size {w}x{h}"); check(name, depth == 8 and ctype == (2 if opaque else 6), f"depth {depth} type {ctype}")
    s = cairo.ImageSurface.create_from_png(p); s.flush()
    a = np.frombuffer(s.get_data(), np.uint8).reshape(h, s.get_stride() // 4, 4)[:, :w].astype(float) / 255
    return a[..., 2::-1], np.ones((h, w)) if opaque else a[..., 3]


def main():
    g = (np.arange(512) + .5) / 256 - 1; x, y = np.meshgrid(g, g); r = np.hypot(x, y); px = 1 / 256
    margin = np.ones((512, 512), bool); margin[2:-2, 2:-2] = False
    for n in DISCS:
        q = load(n, 512, False)
        if not q: continue
        a = q[1]
        check(n, a[r < .96 - px].min() == 1, "not opaque inside"); check(n, a[r > .96 + px].max() == 0, "not empty outside")
        rad = np.sqrt(a.sum() / np.pi) / 256; cx, cy = (a * x).sum() / a.sum(), (a * y).sum() / a.sum()
        check(n, abs(rad - .96) < .0006, f"radius {rad:.4f}"); check(n, max(abs(cx), abs(cy)) < .0005, f"centre {cx:.4f} {cy:.4f}")
    for n in OTHER:
        q = load(n, 512, False)
        if not q: continue
        c, a = q; check(n, a[margin].max() == 0, "margin not empty"); check(n, a.max() > .6 or n == "ring_uranus", "too faint")
        if n.startswith("ring"):
            inn = .53 if n == "ring_saturn" else .60
            check(n, a[r < inn - .01].max() == 0 and a[r > .98 + px].max() == 0, "ring limits"); check(n, a[(r > .965) & (r < .975)].max() > .02, "outer edge missing")
        if n == "shade":
            check(n, c.max() == 0, "not black"); check(n, a[(r < .9) & (x > .6)].max() < .02, "day side dark"); check(n, abs(a[(r < .9) & (x < -.4)].min() - .96) < .01, "night alpha"); check(n, a[r > .96 + 3 * px].max() == 0, "outside")
        if n == "air":
            row = a[255:257, 256:].mean(0); check(n, abs(g[256:][row.argmax()] - .80) < .006, "peak radius"); check(n, row.max() > a[255:257, :256].max() * 3, "day side not stronger")
        if n == "blackhole":
            check(n, a[r < .15].min() == 1 and c[np.hypot(x, y + .13) < .06].max() < .05, "horizon not opaque black")
    for n in AST:
        q = load(n, 128, False)
        if q:
            a = q[1]; m = np.ones((128, 128), bool); m[2:-2, 2:-2] = False; check(n, a[m].max() == 0, "margin"); check(n, a[60:68, 60:68].min() == 1, "centre")
    for n in BG:
        q = load(n, 1024, True)
        if q:
            l = float((q[0] @ np.array([.2126, .7152, .0722])).mean()); check(n, l < .14, f"luminance {l:.3f}"); print(f"{n:12s} mean luminance {l * 100:.1f}%")
    for n in HOLES + GLOW:
        q = load(n, 1024, n not in HOLES)
        if q:
            edge = np.ones((1024, 1024), bool); edge[4:-4, 4:-4] = False; check(n, (q[0].max(-1) * q[1])[edge].max() < .05, "light at the edge")
    load("galaxy_top", 1024, True)
    want = {f + ".png" for f in DISCS + OTHER + AST + BG + HOLES + GLOW + ["galaxy_top"]}
    extra = set(os.listdir(OUT)) - want
    check("folder", not extra, f"extra files {sorted(extra)}")
    print(f"{len(want)} files, {sum(os.path.getsize(os.path.join(OUT, f)) for f in want if os.path.exists(os.path.join(OUT, f))) / 1e6:.1f} MB")
    print("\n".join(bad) if bad else "ALL OK"); return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
