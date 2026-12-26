"""HUD and menu icons, 96 px, white with alpha. python3 icons.py [name ...]

Drawn on a 24 unit grid. One pen (2 units, round ends), solid masses for the
main subject and 1.4 unit gaps where one shape crosses another.
"""
import math
import sys

import cairo
import numpy as np

from kit import OUT, write_png

T = math.tau
PEN, GAP = 2.0, 1.4


class Pen:
    def __init__(self, c):
        self.c = c

    def path(self, *pts, close=False):
        """Points; a 6-tuple is a Bezier segment."""
        c = self.c
        c.new_sub_path()
        c.move_to(*pts[0])
        for p in pts[1:]:
            (c.curve_to if len(p) == 6 else c.line_to)(*p)
        if close:
            c.close_path()
        return self

    def circle(self, x, y, r):
        self.c.new_sub_path()
        self.c.arc(x, y, r, 0, T)
        self.c.close_path()
        return self

    def arc(self, x, y, r, a0, a1):
        self.c.new_sub_path()
        self.c.arc(x, y, r, math.radians(a0), math.radians(a1))
        return self

    def rect(self, x, y, w, h, r=0.0):
        c = self.c
        c.new_sub_path()
        if r:
            for cx, cy, a in ((x + w - r, y + r, -90), (x + w - r, y + h - r, 0), (x + r, y + h - r, 90), (x + r, y + r, 180)):
                c.arc(cx, cy, r, math.radians(a), math.radians(a + 90))
            c.close_path()
        else:
            c.rectangle(x, y, w, h)
        return self

    def line(self, w=PEN):
        self.c.set_line_width(w)
        self.c.stroke()
        return self

    def fill(self, soft=0.8):
        """Solid with slightly rounded corners."""
        self.c.set_line_width(soft)
        self.c.fill_preserve()
        self.c.stroke()
        return self

    def cut(self, w=0.0):
        """Erase the current path; w > 0 erases it as a line, w < 0 as a solid with a border of -w."""
        c = self.c
        c.save()
        c.set_operator(cairo.OPERATOR_CLEAR)
        if w > 0:
            c.set_line_width(w)
            c.stroke()
        else:
            if w < 0:
                c.set_line_width(-2 * w)
                c.stroke_preserve()
            c.fill()
        c.restore()
        return self

    def turn(self, deg, x=12, y=12):
        self.c.translate(x, y)
        self.c.rotate(math.radians(deg))
        self.c.translate(-x, -y)


def ship(p, x, y, s):
    """Family ship: a notched dart, nose up, half height s."""
    return p.path((x, y - s), (x + s * 0.80, y + s * 0.85), (x, y + s * 0.42), (x - s * 0.80, y + s * 0.85), close=True)


def fire(p):
    # two tracer rounds leaving the guns
    for x in (7, 17):
        p.path((x - 2.4, 12.6), (x - 2.4, 7.4, x - 1.6, 4.4, x, 2.6), (x + 1.6, 4.4, x + 2.4, 7.4, x + 2.4, 12.6), close=True).fill()
        p.path((x, 16.2), (x, 21.6)).line(2.4)


def boost(p):
    for y in (4.0, 10.2):
        p.path((5, y + 6.2), (12, y), (19, y + 6.2)).line(2.6)
    p.path((9, 21.2), (12, 18.2), (15, 21.2)).line(2.6)


def target(p):
    for i in range(4):
        p.c.save()
        p.turn(i * 90)
        p.path((3, 8), (3, 3), (8, 3)).line()
        p.c.restore()
    p.path((12, 7.6), (16.4, 12), (12, 16.4), (7.6, 12), close=True).fill()


def cruise(p):
    ship(p, 12, 9.6, 7.0).fill()
    for x, a, b in ((4, 12.5, 20.5), (20, 12.5, 20.5), (12, 17, 21.8)):
        p.path((x, a), (x, b)).line()


def jump(p):
    p.path((12, 6.4), (13.1, 10.9), (17.6, 12), (13.1, 13.1), (12, 17.6), (10.9, 13.1), (6.4, 12), (10.9, 10.9), close=True).fill(1.0)
    for i in range(8):
        a = i * T / 8 + T / 16
        r0, r1 = 7.0, (10.6 if i % 2 else 10.6)
        p.path((12 + r0 * math.cos(a), 12 + r0 * math.sin(a)), (12 + r1 * math.cos(a), 12 + r1 * math.sin(a))).line()


def drop(p):
    p.path((12, 2.6), (12, 12.5)).line(2.4)
    p.path((6.8, 8.8), (12, 14), (17.2, 8.8)).line(2.4)
    p.arc(12, 31, 12.2, 229, 311).line(2.4)


def assist(p):
    p.circle(12, 12, 9).line()
    p.path((3.8, 13.4), (8, 13.4)).line()
    p.path((16, 13.4), (20.2, 13.4)).line()
    p.path((7.6, 15.8), (12, 10.6), (16.4, 15.8)).line()
    p.path((12, 3), (12, 6)).line()


def _bay(p):
    p.path((8, 12.6), (3, 12.6), (3, 21), (21, 21), (21, 12.6), (16, 12.6)).line()


def dock(p):
    _bay(p)
    p.path((12, 2.6), (12, 10)).line(2.4)
    p.path((7.2, 9.2), (16.8, 9.2), (12, 16.4), close=True).fill()


def undock(p):
    _bay(p)
    p.path((12, 9.6), (12, 16.6)).line(2.4)
    p.path((7.2, 9.4), (16.8, 9.4), (12, 2.4), close=True).fill()


def map_(p):
    p.circle(12, 12, 2.7).fill(0.4)
    for s in (0, 180):
        p.c.save()
        p.turn(s)
        p.path((14.8, 11.2), (15.6, 6.6, 9.4, 4.8, 5.8, 8.2), (2.9, 11.0, 2.7, 15.4, 5.0, 18.4)).line(2.3)
        p.c.restore()


def system(p):
    p.circle(12, 12, 3.6).fill(0.2)
    p.circle(12, 12, 8.6).line(1.8)
    for a, s in ((-48, 2.6), (148, 1.9)):
        x, y = 12 + 8.6 * math.cos(math.radians(a)), 12 + 8.6 * math.sin(math.radians(a))
        p.circle(x, y, s + 1.3).cut()
        p.circle(x, y, s).fill(0.2)


def close(p):
    p.path((5, 5), (19, 19)).line(2.8)
    p.path((19, 5), (5, 19)).line(2.8)


def fuel(p):
    p.rect(3.6, 3, 10.4, 18, 1.4).fill(0.6)
    p.rect(6.2, 5.8, 5.2, 4.4, 0.4).cut()
    p.path((2.6, 21), (15, 21)).line()
    p.path((14.4, 12.6), (16.2, 12.6), (17.4, 12.6, 17.6, 13.4, 17.6, 14.4), (17.6, 16.6), (17.6, 19.0, 21, 19.0, 21, 16.6), (21, 8.6), (17.6, 5.0)).line(1.9)


def cargo(p):
    p.path((12, 2.4), (20.6, 7), (20.6, 17), (12, 21.6), (3.4, 17), (3.4, 7), close=True).line()
    p.path((12, 12), (20.0, 7.5), (20.0, 16.8), (12, 21), close=True).fill(0.4)
    p.path((3.8, 7.4), (12, 12), (20.2, 7.4)).line()
    p.path((12, 12), (12, 21)).line()
    p.path((7.6, 5.2), (15.8, 9.7)).line(1.6)


def _shield(p, i=0.0):
    k = 1 - i / 10
    f = lambda x, y: (12 + (x - 12) * k, 11.7 + (y - 11.7) * k)
    return p.path(f(12, 2.4), (*f(14.4, 4.4), *f(17.4, 5.2), *f(20.2, 5.2)), (*f(20.6, 13.0), *f(18.0, 18.6), *f(12, 21.6)),
                  (*f(6.0, 18.6), *f(3.4, 13.0), *f(3.8, 5.2)), (*f(6.6, 5.2), *f(9.6, 4.4), *f(12, 2.4)), close=True)


def shield(p):
    _shield(p).line()
    c = p.c
    c.save()
    c.rectangle(12, 0, 12, 24)
    c.clip()
    _shield(p, 3.2).fill(0.2)
    c.restore()


def hull(p):
    # ship seen from above, split along its seams
    p.path((12, 2.4), (14.6, 7.2), (15.4, 11), (21.4, 17.2), (21.4, 19.4), (15.4, 18.4), (14.6, 21.4), (9.4, 21.4), (8.6, 18.4), (2.6, 19.4), (2.6, 17.2), (8.6, 11), (9.4, 7.2), close=True).fill()
    p.path((12, 9.2), (12, 23)).cut(1.4)
    p.path((8, 14.4), (16, 14.4)).cut(1.4)


def heat(p):
    p.path((7.2, 13.4), (7.2, 5.4), (7.2, 1.6, 12.8, 1.6, 12.8, 5.4), (12.8, 13.4)).line()
    p.arc(10, 16.8, 4.4, -52, 232).line()
    p.circle(10, 16.8, 2.4).fill(0.2)
    p.path((10, 16), (10, 8.4)).line(1.8)
    for y in (4.6, 8.6, 12.6):
        p.path((16.8, y), (20.4, y)).line()


def laser(p):
    p.c.save()
    p.turn(45)
    p.rect(8.6, 15.6, 6.8, 7.6, 1.2).fill(0.6)
    p.rect(10.3, 12.8, 3.4, 3, 0.2).fill(0.6)
    p.path((12, 10.4), (12, 3.6)).line(2.0)
    p.c.restore()
    for a in (-100, -45, 10, 62):
        x, y = 18.0, 6.0
        c, s = math.cos(math.radians(a)), math.sin(math.radians(a))
        p.path((x + 2.6 * c, y + 2.6 * s), (x + 4.4 * c, y + 4.4 * s)).line(1.8)


def engine(p):
    p.rect(7.4, 2.4, 9.2, 2.8, 0.5).fill(0.6)
    p.path((9.8, 6.8), (14.2, 6.8), (14.8, 9.4, 17.6, 10.2, 18.8, 13.4), (5.2, 13.4), (6.4, 10.2, 9.2, 9.4, 9.8, 6.8), close=True).fill()
    for x, b, w in ((7.0, 18.6, 1.3), (12, 22.2, 1.8), (17.0, 18.6, 1.3)):
        p.path((x - w, 16.2), (x + w, 16.2), (x + w, 17.6, x + 0.5, b - 1.4, x, b), (x - 0.5, b - 1.4, x - w, 17.6, x - w, 16.2), close=True).fill(0.8)


def credits(p):
    # two stacks of coins
    for x, n in ((6.9, 4), (17.1, 2)):
        for i in range(n):
            y = 19.0 - i * 4.6
            p.rect(x - 3.9, y - 1.6, 7.8, 3.2, 1.6).fill(0.2)
    p.circle(17.1, 6.4, 3.2).line()


def danger(p):
    p.path((12, 4), (20.8, 19.6), (3.2, 19.6), close=True).fill(2.4)
    p.path((12, 9.4), (12, 13.6)).cut(2.3)
    p.circle(12, 17.1, 1.3).cut()


def market(p):
    for x, h in ((3, 5), (9.3, 8), (15.6, 11.2)):
        p.rect(x + 0.3, 21.2 - h, 4.6, h, 0.3).fill(0.6)
    p.path((3.4, 10.6), (9.2, 6.6), (12.2, 8.0), (18.6, 3.4)).line()
    p.path((14.6, 2.8), (19.4, 2.8), (19.4, 7.4)).line()


def services(p):
    p.c.save()
    p.turn(45)
    p.path((12, 9.5), (12, 20.4)).line(4.4)
    p.circle(12, 6.2, 5.3).fill(0.2)
    p.path((9.8, -1), (14.2, -1), (14.2, 5.4), (12, 7.0), (9.8, 5.4), close=True).cut()
    p.circle(12, 20.0, 0.95).cut()
    p.c.restore()


def shipyard(p):
    ship(p, 12, 12.4, 6.2).fill()
    p.path((7, 3), (3, 3), (3, 21), (7, 21)).line()
    p.path((17, 3), (21, 3), (21, 21), (17, 21)).line()


def star(p):
    p.circle(12, 12, 4.8).fill(0.2)
    for i in range(8):
        a = i * T / 8
        p.path((12 + 7.8 * math.cos(a), 12 + 7.8 * math.sin(a)), (12 + 9.8 * math.cos(a), 12 + 9.8 * math.sin(a))).line()


def planet(p):
    p.circle(12, 12, 6.0).fill(0.2)
    c = p.c
    p.c.save()
    p.turn(-24)
    c.save()
    c.translate(12, 12)
    c.scale(10.2, 2.9)
    c.arc(0, 0, 1, 0, math.pi)
    c.restore()
    p.cut(PEN + 2 * 1.2)
    # ring, hidden behind the globe on its far side
    c.save()
    c.translate(12, 12)
    c.scale(10.2, 2.9)
    c.arc(0, 0, 1, math.radians(-38), math.radians(218))
    c.restore()
    p.line()
    p.c.restore()


def moon(p):
    a = math.radians(50)
    c = p.c
    c.new_path()
    c.save()
    p.turn(-40)
    c.arc(12, 12, 9.0, math.radians(68), math.radians(292))
    x, y = c.get_current_point()
    d = x - 12
    c.arc_negative(12 + 4.6, 12, math.hypot(d - 4.6, y - 12), math.atan2(y - 12, d - 4.6), -math.atan2(y - 12, d - 4.6))
    c.close_path()
    p.fill()
    c.restore()


def station(p):
    p.circle(12, 12, 9.2).line(2.4)
    for i in range(4):
        a = i * T / 4 + T / 8
        p.path((12 + 4 * math.cos(a), 12 + 4 * math.sin(a)), (12 + 9 * math.cos(a), 12 + 9 * math.sin(a))).line()
    p.circle(12, 12, 4.0).fill(0.2)
    p.circle(12, 12, 1.5).cut()


def music(p):
    for x, y in ((6.6, 18.0), (17.2, 16.0)):
        p.c.save()
        p.c.translate(x, y)
        p.c.rotate(-0.35)
        p.c.scale(3.6, 2.8)
        p.c.arc(0, 0, 1, 0, T)
        p.c.restore()
        p.c.fill()
    p.path((9.2, 17.6), (9.2, 5.6), (19.8, 3.4), (19.8, 15.6)).line(2.0)
    p.path((9.2, 5.6), (19.8, 3.4), (19.8, 7.4), (9.2, 9.6), close=True).fill(1.0)


def food(p):
    # apple
    p.path((12, 8.4), (9.4, 6.2, 3.6, 6.6, 3.6, 12.8), (3.6, 17.6, 7.0, 21.4, 9.4, 21.4), (10.6, 21.4, 11.0, 20.7, 12, 20.7),
           (13.0, 20.7, 13.4, 21.4, 14.6, 21.4), (17.0, 21.4, 20.4, 17.6, 20.4, 12.8), (20.4, 6.6, 14.6, 6.2, 12, 8.4), close=True).fill()
    p.arc(9.6, 13.2, 3.3, 170, 250).cut(1.6)
    p.path((12.6, 5.6), (12.6, 3.0, 14.6, 1.9, 17.2, 2.2), (17.2, 4.6, 15.4, 5.9, 12.6, 5.6), close=True).fill(0.6)


def hydrogen(p):
    # one electron around one proton
    p.circle(12, 12, 3.3).fill(0.2)
    c = p.c
    for r in (35, -35):
        c.save()
        c.translate(12, 12)
        c.rotate(math.radians(r))
        c.scale(10.0, 4.4)
        c.arc(0, 0, 1, 0, T)
        c.close_path()
        c.restore()
        p.line(1.7)
    p.circle(12, 12, 4.4).cut(1.6)
    x, y = 12 + 10.0 * math.cos(math.radians(-35)) * 0.97, 12 + 10.0 * math.sin(math.radians(-35)) * 0.97
    p.circle(x, y, 3.0).cut()
    p.circle(x, y, 2.0).fill(0.1)


def ore(p):
    p.path((8.6, 4.0), (15.6, 3.2), (20.8, 9.0), (20.0, 16.4), (14.4, 20.8), (6.6, 19.6), (3.0, 13.0), (4.4, 7.4), close=True).fill(1.2)
    p.path((8.6, 4.0), (10.6, 10.4), (3.0, 13.0)).cut(1.4)
    p.path((10.6, 10.4), (16.2, 12.4), (20.8, 9.0)).cut(1.4)
    p.path((16.2, 12.4), (14.4, 20.8)).cut(1.4)


def minerals(p):
    # crystal cluster
    for deg, h, w in ((-40, 15.0, 2.9), (40, 13.0, 2.9)):
        p.c.save()
        p.turn(deg, 12, 21)
        p.path((12, 21 - h), (12 + w, 21 - h + 3.2), (12 + w, 21), (12 - w, 21), (12 - w, 21 - h + 3.2), close=True).fill()
        p.c.restore()
    body = ((12, 2.4), (15.6, 7.0), (14.4, 21.2), (9.6, 21.2), (8.4, 7.0))
    p.path(*body, close=True).cut(-1.7)
    p.path(*body, close=True).fill()
    p.path((8.6, 7.4), (12, 9.6), (15.4, 7.4)).cut(1.3)
    p.path((12, 9.6), (12, 18.0)).cut(1.3)
    p.rect(0, 21.7, 24, 3).cut()


def metals(p):
    for x, y in ((12, 4.6), (6.9, 13.2), (17.1, 13.2)):
        p.path((x - 2.4, y), (x + 2.4, y), (x + 3.9, y + 6.4), (x - 3.9, y + 6.4), close=True).fill(1.0)


def machinery(p):
    n = 8
    pts = []
    for i in range(n):
        a = i * T / n
        for d, r in ((-0.27, 7.2), (-0.17, 9.6), (0.17, 9.6), (0.27, 7.2)):
            pts.append((12 + r * math.cos(a + d), 12 + r * math.sin(a + d)))
    p.path(*pts, close=True).fill(0.9)
    p.circle(12, 12, 3.4).cut()


def medicine(p):
    p.rect(3, 6.4, 18, 14.4, 2.0).fill(0.4)
    p.path((8.4, 6), (8.4, 3.2), (15.6, 3.2), (15.6, 6)).line()
    p.path((12, 10.2), (12, 17)).cut(2.5)
    p.path((8.6, 13.6), (15.4, 13.6)).cut(2.5)


def computers(p):
    p.rect(5.2, 5.2, 13.6, 13.6, 1.2).fill(0.6)
    p.rect(8.4, 8.4, 7.2, 7.2, 0.4).cut(1.5)
    for i in range(4):
        p.c.save()
        p.turn(i * 90)
        for x in (8.0, 12.0, 16.0):
            p.path((x, 2.4), (x, 4.6)).line(1.6)
        p.c.restore()


ICONS = dict(fire=fire, boost=boost, target=target, cruise=cruise, jump=jump, drop=drop, assist=assist, dock=dock, map=map_, system=system,
             close=close, fuel=fuel, cargo=cargo, shield=shield, hull=hull, heat=heat, laser=laser, engine=engine, credits=credits,
             danger=danger, market=market, services=services, shipyard=shipyard, undock=undock, star=star, planet=planet, moon=moon,
             station=station, music=music, food=food, hydrogen=hydrogen, ore=ore, minerals=minerals, metals=metals, machinery=machinery,
             medicine=medicine, computers=computers)


def draw(fn, size=96, ss=8):
    S = size * ss
    s = cairo.ImageSurface(cairo.FORMAT_A8, S, S)
    c = cairo.Context(s)
    c.scale(S / 24, S / 24)
    c.set_line_cap(cairo.LINE_CAP_ROUND)
    c.set_line_join(cairo.LINE_JOIN_ROUND)
    c.set_source_rgb(1, 1, 1)
    fn(Pen(c))
    s.flush()
    a = np.frombuffer(s.get_data(), np.uint8).reshape(S, s.get_stride())[:, :S].astype(np.float32)
    a = a.reshape(size, ss, size, ss).mean(axis=(1, 3))
    img = np.full((size, size, 4), 255, np.uint8)
    img[..., 3] = (a + 0.5).astype(np.uint8)
    return img


if __name__ == "__main__":
    for n in sys.argv[1:] or ICONS:
        write_png(f"{OUT}/icon_{n}.png", draw(ICONS[n]))
