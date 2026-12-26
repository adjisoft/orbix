"""Stations of the three factions. python3 stations.py [name ...], names like ring_human; -q draws a quick draft."""
import sys
import time

import augmented
import human
import synthetic
from portkit import make, save

DARK = dict(wear=0.18, grime=0.12, exposure=1.45, bare="#8c95a3", ambient=0.36, pool=0.45, bloom=0.8)  # black hulls need the light turned up

STATIONS = {
    "ring_human": (human.ring_, 101, {}),
    "cylinder_human": (human.cylinder, 102, {}),
    "outpost_human": (human.outpost, 103, dict(grime=0.14)),
    "refinery_human": (human.refinery, 104, dict(wear=0.55, grime=0.34)),
    "ring_augmented": (augmented.ring_, 111, dict(grime=0.24)),
    "cylinder_augmented": (augmented.cylinder, 112, dict(grime=0.24)),
    "outpost_augmented": (augmented.outpost, 113, dict(grime=0.18)),
    "refinery_augmented": (augmented.refinery, 114, dict(wear=0.5, grime=0.32)),
    "ring_synthetic": (synthetic.ring_, 121, dict(DARK)),
    "cylinder_synthetic": (synthetic.cylinder, 122, dict(DARK)),
    "outpost_synthetic": (synthetic.outpost, 123, dict(DARK)),
    "refinery_synthetic": (synthetic.refinery, 124, dict(DARK)),
}

if __name__ == "__main__":
    args = [a for a in sys.argv[1:] if a != "-q"]
    quick = "-q" in sys.argv
    for n in args or STATIONS:
        fn, seed, opt = STATIONS[n]
        t = time.time()
        save(f"port_{n}", make(fn, 1024, 2 if quick else 3, seed, **opt))
        print(n, round(time.time() - t, 1), "s", flush=True)
