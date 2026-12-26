"""Draw the small ships again, 1024 pixels long, for the hangars that the player walks through. python3 large.py NAME ..."""
import os
import sys
from forge import OUT, forge, write_png
from make import FACTIONS
from forge import CANVAS

DIR = os.path.join(os.path.dirname(OUT), "hangar")
os.makedirs(DIR, exist_ok=True)
for name in sys.argv[1:]:
    hull, faction = name.split("_")
    fn, opt = FACTIONS[faction].SHIPS[hull]
    seed = 100 * list(FACTIONS).index(faction) + list(CANVAS).index(hull) + 3
    # Rivets and lines keep the size they have on the small picture times two
    _, img = forge(fn, 1024, 2, seed, **opt)
    write_png(f"{DIR}/{name}.png", img)
    print(name, flush=True)
