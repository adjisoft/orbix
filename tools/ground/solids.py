"""Finds out where one can bump into the pictures of tools/ground: a few discs that cover what is really drawn.

Used by tools/pack.py, which writes them into src/soil.rs, so that nothing invisible ever stands in the way."""
import numpy as np

# Things that are high or heavy enough to stop somebody. Trails of dust and cables do not count: they are faint or thin.
THINGS = ["boulder1", "boulder2", "boulder3", "rock1", "rock2", "rock3", "rock4", "rock5", "rock6", "monolith", "wreck1", "wreck2", "ruin1", "ruin2", "ruin3", "ruin4",
          "obelisk_ring", "camp", "mine", "lab", "lander_human", "lander_augmented", "lander_synthetic", "crystal1", "crystal2", "crystal3", "pod1", "debris1", "debris2"]
N = 64


def discs(alpha, most=30):
    """Discs (x, y, radius) where the picture spans -1 to 1. `alpha` runs from 0 to 1."""
    k = max(1, round(len(alpha) / N))
    pick = np.minimum(((np.arange(N * k) + 0.5) * len(alpha) / (N * k)).astype(int), len(alpha) - 1)
    small = alpha[np.ix_(pick, pick)].reshape(N, k, N, k).mean((1, 3))
    full = np.pad(small > 0.62, 1)
    ys, xs = np.nonzero(full)
    gone = np.argwhere(~full)
    here = np.stack([ys, xs], 1)
    if not len(here):
        return []
    apart = np.sqrt(((here[:, None] - gone[None]) ** 2).sum(-1)).min(1)
    each = np.sqrt(((here[:, None] - here[None]) ** 2).sum(-1))
    left = np.ones(len(here), bool)
    out = []
    while left.sum() > 0.05 * len(here) and len(out) < most:
        gain = ((each <= apart[:, None]) & left[None]).sum(1)
        i = int(np.argmax(gain))
        if gain[i] < 5:
            break
        left &= each[i] > apart[i]
        y, x = here[i] - 0.5
        out.append((x / N * 2 - 1, y / N * 2 - 1, (apart[i] - 0.25) / N * 2))
    return out
