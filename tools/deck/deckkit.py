"""Inside of stations and great ships, seen from above. Uses the modelling kit of the planet surfaces with an even
light from the ceiling. Lengths in the comments are metres; the game keeps the same table in src/deck.rs."""
import os, sys
HERE = os.path.dirname(os.path.abspath(__file__))
os.environ["GROUND_OUT"] = os.path.normpath(os.path.join(HERE, "../../assets/src/deck"))
sys.path.insert(0, os.path.join(HERE, "../ground"))
from model import *            # noqa: E402,F401
from nature import leaf       # noqa: E402,F401

WHITE, PALE, GREY, DARK, BLACK = "#c3c6c6", "#9a9e9f", "#64696c", "#34383b", "#15181a"
ORANGE, TEAL, AMBER, VIOLET, BLUE, RED, GREEN = "#b4642e", "#61e0d6", "#ffb552", "#a070ff", "#5aa8ff", "#ff5040", "#7be08a"
WOOD, RUG = "#6d4a30", "#4a5a63"


def done(m, name, dirt=0.35, edge=0.28, **kw):
    """Clean, indoor light: high, white, with soft shadows."""
    m.weather(dirt="#4c4740", edge=edge, low=dirt, grain=0.03, streak=0.07)
    kw = {"elev": 58, "expo": 0.72, "sun": "#fff6e8", "sky": "#a9b8c8", "skyk": 0.50, "reach": 0.8, **kw}
    m.finish(name, **kw)


def screen(m, x, y, hw, hh, z, col, a=0.0, k=0.55, seed=0):
    """A lit display with rows of something that looks like data."""
    m.box(x, y, hw + 0.012, hh + 0.012, z, BLACK, a=a, r=0.008, bev=0.006, gloss=0.6, dirt=0.1)
    q = math.hypot(hw, hh); w = m.win(x - q, y - q, x + q, y + q); u, v = rot(m.X[w] - x, m.Y[w] - y, a)
    on = (np.abs(u) < hw) & (np.abs(v) < hh); r = np.random.default_rng(seed + 7)
    rows = max(3, int(hh / 0.016)); rnd = r.random((rows, 9)); i = np.clip(((v / hh + 1) / 2 * rows).astype(int), 0, rows - 1); j = np.clip(((u / hw + 1) / 2 * 9).astype(int), 0, 8)
    f = ((v / hh + 1) / 2 * rows) % 1; lit = 0.30 + 0.85 * (rnd[i, j] > 0.42) * (f > 0.25) * (f < 0.8)
    m.E[(slice(None),) + w] += C(col) * (on * lit * k).astype(F)


def tile(m, name, mean=0.20, glow=None, even=0.45, elev=50, grain=0.012, sat_=0.9, contrast=1.0):
    """Finishes a floor that repeats without a seam."""
    rad = light(m.H, m.A, m.px, elev=elev, levels=6, sun="#fff4e4", sky="#a9b8c8", skyk=0.55, gloss=m.G, rough=0.34, ao=1.0, radii=(2, 5, 12, 30), wrapk=0.2, soft=0.3)
    rgb = film(rad, mean=mean, even=even, k=m.ss, sat_=sat_, grain=grain, contrast=contrast)
    if glow is not None:
        rgb = np.clip(rgb + shrink(glow, m.ss), 0, 1)
    put(name, rgb)
