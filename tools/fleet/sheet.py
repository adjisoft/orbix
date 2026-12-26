"""Contact sheets. python3 sheet.py out.png mode [names ...]
mode: ten (up to ten ships, 5 in a row), full (pictures next to each other), true (true relative size), small (every ship 30, 60, 100, 140 px long)."""
import os
import sys

import cairo

from forge import CANVAS, LENGTH, OUT

BG = (0.035, 0.05, 0.09)


def load(n):
    return cairo.ImageSurface.create_from_png(f"{OUT}/{n}.png")


def put(c, s, cx, cy, length, clipw=None):
    n = s.get_width()
    f = length / n
    # halve until close to the final size, as mipmaps do
    while f < 0.5:
        t = cairo.ImageSurface(cairo.FORMAT_ARGB32, n // 2, n // 2)
        d = cairo.Context(t)
        d.scale(0.5, 0.5)
        d.set_source_surface(s)
        d.get_source().set_filter(cairo.FILTER_BILINEAR)
        d.paint()
        s, n, f = t, n // 2, f * 2
    c.save()
    c.translate(cx - length / 2, cy - length / 2)
    c.scale(f, f)
    c.set_source_surface(s)
    c.get_source().set_filter(cairo.FILTER_BILINEAR)
    c.paint()
    c.restore()


def main(out, mode, names):
    fac = ["human", "augmented", "synthetic"]
    names = names or [f"{h}_{f}" for f in fac for h in CANVAS]
    names = [n for n in names if os.path.exists(f"{OUT}/{n}.png")]
    if mode == "small":
        cols = max(1, min(10, len(names)))
        rows = -(-len(names) // cols)
        W, H = cols * 150, rows * 370
        s = cairo.ImageSurface(cairo.FORMAT_RGB24, W, H)
        c = cairo.Context(s)
        c.set_source_rgb(*BG)
        c.paint()
        for i, n in enumerate(names):
            x, y = (i % cols) * 150, (i // cols) * 370
            im = load(n)
            for size, dx, dy in ((30, 25, 25), (60, 90, 40), (100, 75, 130), (140, 75, 265)):
                put(c, im, x + dx, y + dy, size)
    elif mode == "true":
        # every class next to the next larger one, each pair at true relative scale
        W, H = 1500, 1000
        s = cairo.ImageSurface(cairo.FORMAT_RGB24, W, H)
        c = cairo.Context(s)
        c.set_source_rgb(*BG)
        c.paint()
        x = 20
        order = sorted(names, key=lambda n: -LENGTH[n.split("_")[0]])
        big = LENGTH[order[0].split("_")[0]]
        for n in order:
            L = 960 * LENGTH[n.split("_")[0]] / big
            w = L * 0.62
            put(c, load(n), x + w / 2, 500, L)
            x += w + 14
    elif mode == "ten":
        # up to ten ships on one readable sheet
        s = cairo.ImageSurface(cairo.FORMAT_RGB24, 1950, 780 * -(-len(names) // 5))
        c = cairo.Context(s)
        c.set_source_rgb(*BG)
        c.paint()
        for i, n in enumerate(names):
            L = 370 if n.startswith(("drone", "fighter")) else 540 if n.startswith("sloop") else 760
            put(c, load(n), (i % 5 + 0.5) * 390, (i // 5 + 0.5) * 780, L)
    else:
        big = max(load(n).get_width() for n in names)
        big = min(big, 1024)
        cell = {256: 512, 512: 768, 1024: 1024}[big]
        cols = max(1, 2048 // cell if cell < 1024 else 3)
        cols = min(cols, len(names))
        cw = cell if big < 512 else int(cell * 0.62)
        s = cairo.ImageSurface(cairo.FORMAT_RGB24, cw * cols, cell * -(-len(names) // cols))
        c = cairo.Context(s)
        c.set_source_rgb(*BG)
        c.paint()
        for i, n in enumerate(names):
            put(c, load(n), (i % cols + 0.5) * cw, (i // cols + 0.5) * cell, cell)
    s.write_to_png(out)


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2], sys.argv[3:])
