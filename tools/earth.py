#!/usr/bin/env python3
"""Map of the Earth for the world map screen, from the Natural Earth 1:110m land polygons (public domain).
earth.py land.json   writes assets/earth.png: 1024 x 512, land in the alpha channel, plate carree."""
import json, sys
from pathlib import Path
import cairo

W, H = 1024, 512
s = cairo.ImageSurface(cairo.FORMAT_ARGB32, W, H)
c = cairo.Context(s)


def outline(ring):
    for i, (x, y) in enumerate(ring):
        (c.line_to if i else c.move_to)((x + 180) / 360 * W, (90 - y) / 180 * H)
    c.close_path()


polys = []
for f in json.load(open(sys.argv[1]))["features"]:
    g = f["geometry"]
    polys += g["coordinates"] if g["type"] == "MultiPolygon" else [g["coordinates"]]
for p in polys:
    for ring in p:
        outline(ring)
    c.set_source_rgba(1, 1, 1, 0.36)
    c.fill_preserve()
    c.set_source_rgba(1, 1, 1, 0.95)
    c.set_line_width(1.6)
    c.stroke()
s.write_to_png(str(Path(__file__).resolve().parent.parent / "assets/earth.png"))
