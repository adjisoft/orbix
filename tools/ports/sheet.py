"""Contact sheet on a dark sky. python3 sheet.py OUT.png SIZE COLUMNS FILE ... ; FILE may carry @x,y,s to crop."""
import math
import sys

import cairo


def sheet(out, size, cols, files, bg=(0.035, 0.05, 0.085)):
    rows = math.ceil(len(files) / cols)
    g = max(size // 16, 4)
    s = cairo.ImageSurface(cairo.FORMAT_RGB24, cols * (size + g) + g, rows * (size + g) + g)
    c = cairo.Context(s)
    c.set_source_rgb(*bg)
    c.paint()
    for i, f in enumerate(files):
        f, _, crop = f.partition("@")
        p = cairo.ImageSurface.create_from_png(f)
        x0, y0, w = [int(v) for v in crop.split(",")] if crop else (0, 0, p.get_width())
        c.save()
        c.translate(g + i % cols * (size + g), g + i // cols * (size + g))
        c.rectangle(0, 0, size, size)
        c.clip()
        c.scale(size / w, size / w)
        c.set_source_surface(p, -x0, -y0)
        c.get_source().set_filter(cairo.FILTER_BEST)
        c.paint()
        c.restore()
    s.write_to_png(out)


if __name__ == "__main__":
    sheet(sys.argv[1], int(sys.argv[2]), int(sys.argv[3]), sys.argv[4:])
