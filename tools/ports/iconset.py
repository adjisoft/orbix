"""Icons for goods, modules and the interface, 96 px, white with alpha. python3 iconset.py [name ...]

Same pen, grid (24 units) and gaps as tools/craft/icons.py, whose drawings are reused where the meaning is the same.
"""
import math
import os
import sys

sys.path.insert(0, os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../craft")))
sys.dont_write_bytecode = True

import icons as base
from icons import PEN, T, draw, ship
from kit import write_png

OUT = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../assets/src/ports"))


def pol(r, deg, x=12.0, y=12.0):
    a = math.radians(deg)
    return x + r * math.cos(a), y + r * math.sin(a)


def gon(p, x, y, r, n, rot=0.0):
    return p.path(*[pol(r, rot + i * 360 / n, x, y) for i in range(n)], close=True)


def star5(p, x, y, r, q=0.45):
    return p.path(*[pol(r if i % 2 == 0 else r * q, -90 + i * 36, x, y) for i in range(10)], close=True)


class turned:
    def __init__(self, p, deg, x=12, y=12):
        self.p, self.a = p, (deg, x, y)

    def __enter__(self):
        self.p.c.save()
        self.p.turn(*self.a)

    def __exit__(self, *_):
        self.p.c.restore()


# ---------------------------------------------------------------- goods
def water(p):
    p.path((12, 2.6), (15.4, 7.4, 18.8, 10.8, 18.8, 14.8), (18.8, 18.8, 15.8, 21.4, 12, 21.4), (8.2, 21.4, 5.2, 18.8, 5.2, 14.8), (5.2, 10.8, 8.6, 7.4, 12, 2.6), close=True).fill()
    p.arc(12, 14.8, 3.7, 95, 170).cut(1.7)


def oxygen(p):
    for y in (10.2, 13.8):
        p.path((9, y), (15, y)).line(1.8)
    for x in (6.7, 17.3):
        p.circle(x, 12, 4.5).fill(0.2)
        p.circle(x, 12, 1.7).cut()


def polymers(p):
    for x, y in ((7.0, 7.4), (17.0, 7.4), (12, 16.0)):
        gon(p, x, y, 4.7, 6, 30).line(1.9)
    p.circle(12, 16.0, 1.7).fill(0.2)


def robots(p):
    p.rect(4.4, 7.6, 15.2, 12.6, 2.6).fill(0.4)
    for x in (8.9, 15.1):
        p.circle(x, 12.4, 1.75).cut()
    p.path((9, 16.9), (15, 16.9)).cut(1.5)
    p.path((12, 7), (12, 3.6)).line()
    p.circle(12, 3.4, 1.5).fill(0.2)
    for x in (2.2, 21.8):
        p.path((x, 11.6), (x, 16)).line()


def ship_parts(p):
    # a dart in three pieces
    p.path((12, 2.2), (14.6, 9.2), (9.4, 9.2), close=True).fill()
    p.path((8.7, 12.2), (10.7, 12.2), (10.7, 18.0), (3.4, 21.4), close=True).fill()
    p.path((15.3, 12.2), (13.3, 12.2), (13.3, 18.0), (20.6, 21.4), close=True).fill()


def superconductors(p):
    p.rect(6.2, 3.6, 11.6, 4.8, 1.0).fill(0.4)
    p.rect(2.8, 16.6, 18.4, 4.4, 1.0).fill(0.4)
    for x in (7.4, 12, 16.6):
        p.path((x, 10.9), (x, 14.1)).line(1.8)


def textiles(p):
    p.rect(4.6, 2.6, 14.8, 3.6, 0.9).fill(0.4)
    p.rect(4.6, 17.8, 14.8, 3.6, 0.9).fill(0.4)
    p.rect(7.0, 7.6, 10.0, 8.8, 0.3).fill(0.4)
    for y in (8.2, 11.4, 14.6):
        p.path((6.2, y + 1.6), (17.8, y - 0.8)).cut(1.1)
    p.path((17.4, 9.6), (21.6, 10.2, 20.6, 14.4, 21.4, 17.2)).line(1.6)


def luxury(p):
    p.path((7, 4.2), (17, 4.2), (21.6, 9.6), (12, 21), (2.4, 9.6), close=True).fill()
    p.path((2, 9.8), (22, 9.8)).cut(1.3)
    p.path((8.2, 9.8), (12, 20)).cut(1.3)
    p.path((15.8, 9.8), (12, 20)).cut(1.3)


def weapons(p):
    p.rect(2.8, 6.2, 18.4, 5.0, 0.8).fill(0.4)
    p.path((13.4, 10.8), (19.4, 10.8), (21.0, 19.8), (15.4, 19.8), close=True).fill()
    p.path((9.4, 12.6), (9.4, 15.6), (13.4, 15.6)).line(1.7)
    p.path((4.6, 8.6), (11.6, 8.6)).cut(1.2)


def data_cores(p):
    for y in (4.8, 11.9, 19.0):
        p.rect(4.0, y - 2.5, 16, 5.0, 2.2).fill(0.2)
        p.circle(16.4, y, 1.05).cut()
        p.path((7.4, y), (11.2, y)).cut(1.3)


def bio_samples(p):
    # double helix
    f = lambda y, s: 12 + s * 5.0 * math.sin((y - 2.4) / 19.2 * T * 0.75 + T / 8)
    ys = [2.4 + i * 0.4 for i in range(49)]
    for y in (3.6, 6.2, 12.2, 14.6, 20.4):
        p.path((f(y, -1), y), (f(y, 1), y)).line(1.5)
    p.path(*[(f(y, -1), y) for y in ys]).line(2.1)
    p.path(*[(f(y, 1), y) for y in ys]).cut(4.4)
    p.path(*[(f(y, 1), y) for y in ys]).line(2.1)


def artifacts(p):
    # old vessel with a broken line around it
    p.path((8.6, 2.8), (15.4, 2.8), (14.6, 6.0), (18.8, 8.0, 18.6, 14.2, 14.4, 18.4), (15.6, 21.2), (8.4, 21.2), (9.6, 18.4), (5.4, 14.2, 5.2, 8.0, 9.4, 6.0), close=True).fill()
    p.path((5, 12.6), (8.4, 10.2), (10.8, 13.0), (13.2, 10.2), (15.6, 13.0), (19, 10.6)).cut(1.4)
    for s in (-1, 1):
        p.path((12 + s * 3.2, 4.4), (12 + s * 8.4, 3.6, 12 + s * 9.8, 7.4, 12 + s * 7.6, 9.8)).line(1.6)


def antimatter(p):
    p.circle(12, 12, 4.9).fill(0.2)
    p.path((9.8, 12), (14.2, 12)).cut(1.8)
    for a in (0, 180):
        p.arc(12, 12, 9.0, a - 52, a + 52).line(2.2)
    for y in (3.0, 21.0):
        p.circle(12, y, 0.9).fill(0.2)


def helium3(p):
    for a in (-90, 30, 150):
        p.circle(*pol(2.9, a), 2.75).fill(0)
    p.circle(12, 12, 9.0).line(1.6)
    for a in (-35, 145):
        p.circle(*pol(9.0, a), 3.0).cut()
        p.circle(*pol(9.0, a), 1.9).fill(0.1)


def contraband(p):
    # sealed crate, struck out
    p.rect(2.8, 3.0, 18.4, 4.4, 0.8).fill(0.4)
    p.rect(4.2, 9.0, 15.6, 12.0, 0.8).fill(0.4)
    p.path((9.0, 12.0), (15.0, 18.0)).cut(2.1)
    p.path((15.0, 12.0), (9.0, 18.0)).cut(2.1)


def isotopes(p):
    p.circle(12, 12, 2.1).fill(0.2)
    for a in (-90, 30, 150):
        q = [pol(4.4, a - 30 + i * 5) for i in range(13)] + [pol(9.6, a + 30 - i * 5) for i in range(13)]
        p.path(*q, close=True).fill(0.4)


# ---------------------------------------------------------------- modules
def m_core(p):
    p.rect(8.2, 6.6, 7.6, 10.8, 3.8).fill(0.2)
    p.path((12.6, 9.4), (10.9, 12.4), (13.1, 12.4), (11.4, 15.2)).cut(1.1)
    for s in (0, 180):
        with turned(p, s):
            p.path((3.4, 8.4), (3.4, 3.0), (20.6, 3.0), (20.6, 8.4)).line()


def m_reactor(p):
    p.circle(12, 12, 9.0).line()
    p.path((13.6, 5.4), (7.8, 13.2), (11.4, 13.2), (10.4, 18.6), (16.2, 10.8), (12.6, 10.8), close=True).fill(0.6)


def m_distributor(p):
    p.path((12, 8), (12, 12.4)).line()
    p.path((4.8, 17), (4.8, 12.4), (19.2, 12.4), (19.2, 17)).line()
    p.path((12, 12.4), (12, 17)).line()
    p.circle(12, 5.4, 3.0).fill(0.2)
    for x in (4.8, 12, 19.2):
        p.rect(x - 2.3, 16.8, 4.6, 4.6, 0.8).fill(0.2)


def m_life_support(p):
    p.path((12, 21.2), (4.4, 15.0, 2.4, 11.8, 2.4, 8.6), (2.4, 5.4, 4.8, 3.4, 7.4, 3.4), (9.4, 3.4, 11.0, 4.4, 12, 6.2), (13.0, 4.4, 14.6, 3.4, 16.6, 3.4),
           (19.2, 3.4, 21.6, 5.4, 21.6, 8.6), (21.6, 11.8, 19.6, 15.0, 12, 21.2), close=True).fill()
    p.path((1.6, 11.8), (8.2, 11.8), (10.2, 8.4), (13.2, 15.2), (15.2, 11.8), (22.4, 11.8)).cut(1.5)


def m_sensors(p):
    with turned(p, 45, 9.4, 13.4):
        q = [(9.4 + 7.6 * math.cos(math.radians(a)), 11.0 + 7.6 * math.sin(math.radians(a))) for a in range(0, 181, 10)]
        p.path(*q, close=True).fill()
        p.path((9.4, 10.6), (9.4, 6.2)).line(1.8)
    p.path((4.0, 21), (12.4, 21)).line()
    for r in (5.0, 8.6):
        p.arc(12.4, 10.8, r, -82, -8).line(1.9)


def m_cabin(p):
    p.path((3, 5.4), (3, 19.4)).line()
    p.path((21, 19.4), (21, 14.6)).line()
    p.path((3, 16.6), (21, 16.6)).line(2.4)
    p.circle(6.9, 10.9, 1.9).fill(0.4)
    p.path((10.6, 8.8), (17.6, 8.8), (19.8, 8.8, 21, 10.0, 21, 12.0), (21, 13.6), (10.6, 13.6), close=True).fill()


def m_repair(p):
    with turned(p, -45):
        p.path((12, 2.6), (12, 9.6)).line(1.7)
        p.path((12, 13), (12, 20.4)).line(4.2)
    with turned(p, 45):
        p.path((12, 8), (12, 20.2)).cut(6.2)
        p.path((12, 8), (12, 20.2)).line(3.4)
        p.circle(12, 5.6, 4.5).fill(0.2)
        p.path((10.2, -1), (13.8, -1), (13.8, 4.8), (12, 6.2), (10.2, 4.8), close=True).cut()


def m_armor(p):
    for y in (3.0, 9.0, 15.0):
        p.path((12, y), (21, y + 3.4), (21, y + 6.2), (12, y + 2.8), (3, y + 6.2), (3, y + 3.4), close=True).fill(0.5)


def m_thrusters(p):
    p.rect(8.7, 8.7, 6.6, 6.6, 1.2).fill(0.2)
    for a in (0, 90, 180, 270):
        with turned(p, a):
            p.path((12, 2.4), (15.2, 6.2), (8.8, 6.2), close=True).fill(0.6)


def m_radiator(p):
    for y in (3.8, 20.2):
        p.path((3.4, y), (20.6, y)).line(2.4)
    for x in (5.2, 9.7, 14.3, 18.8):
        p.rect(x - 1.35, 6.4, 2.7, 11.2, 0.5).fill(0.2)


def m_cannon(p):
    with turned(p, 45):
        p.rect(9.8, 2.6, 4.4, 12, 0.2).fill(0.4)
        p.rect(8.2, 0.6, 7.6, 4.0, 0.6).fill(0.4)
        p.circle(12, 16.6, 6.6).cut()
        p.circle(12, 16.6, 5.2).fill(0.2)
        p.circle(12, 16.6, 1.6).cut()


def m_railgun(p):
    for x in (7.0, 17.0):
        p.rect(x - 1.5, 2.6, 3.0, 13.4, 0.4).fill(0.4)
    p.path((12, 4.0), (13.5, 7.4), (13.5, 11.8), (10.5, 11.8), (10.5, 7.4), close=True).fill(0.4)
    p.rect(4.6, 17.6, 14.8, 3.8, 0.8).fill(0.4)


def m_missile(p):
    with turned(p, 45):
        p.path((12, 0.8), (14.6, 3.4, 15.0, 5.6, 15.0, 8.4), (15.0, 17.4), (9.0, 17.4), (9.0, 8.4), (9.0, 5.6, 9.4, 3.4, 12, 0.8), close=True).fill(0.6)
        for s in (-1, 1):
            p.path((12 + s * 4.4, 11.4), (12 + s * 7.6, 15.6), (12 + s * 7.6, 18.6), (12 + s * 4.4, 17.2), close=True).fill(0.5)
        p.path((8, 7.6), (16, 7.6)).cut(1.3)
        p.path((12, 19.6), (12, 22.6)).line(2.2)


def m_plasma(p):
    # ball of plasma with a torn tail
    p.circle(15.0, 9.0, 5.6).fill(0.2)
    p.arc(15.0, 9.0, 2.9, 180, 290).cut(1.4)
    for x0, y0, x1, y1, w in ((7.6, 7.6, 3.0, 12.2, 2.0), (10.2, 13.8, 3.4, 20.6, 2.6), (16.4, 16.4, 11.8, 21.0, 2.0)):
        p.path((x0, y0), (x1, y1)).line(w)


def m_scanner(p):
    p.circle(10.2, 10.2, 7.2).line(2.2)
    p.path((15.8, 15.8), (21, 21)).line(3.4)
    p.circle(10.2, 10.2, 2.6).fill(0.2)


def m_drill(p):
    p.rect(7.0, 2.4, 10.0, 4.4, 0.8).fill(0.4)
    p.path((6.4, 8.8), (17.6, 8.8), (12, 21.8), close=True).fill(0.6)
    for y in (10.8, 14.4, 18.0):
        p.path((5, y + 2.0), (19, y - 1.0)).cut(1.3)


def m_clamp(p):
    p.path((12, 2.4), (12, 6)).line(3.4)
    for s in (-1, 1):
        p.path((12, 6.4), (12 + s * 7.4, 9.0), (12 + s * 7.4, 15.4), (12 + s * 4.6, 19.8)).line(2.6)
    p.circle(12, 6.4, 2.2).fill(0.2)
    p.rect(8.9, 11.4, 6.2, 6.2, 0.7).fill(0.2)


# ---------------------------------------------------------------- interface
def comms(p):
    p.rect(2.8, 3.6, 18.4, 12.8, 2.8).fill(0.4)
    p.path((6.4, 15), (6.4, 21), (12.6, 15), close=True).fill()
    for x in (7.8, 12, 16.2):
        p.circle(x, 10, 1.35).cut()


def _person(p, x, y, s, border=0.0):
    head = lambda: p.circle(x, y, 3.3 * s)
    body = lambda: p.path((x - 5.4 * s, y + 11.6 * s), (x - 5.4 * s, y + 6.8 * s, x - 3.4 * s, y + 5.0 * s, x, y + 5.0 * s),
                          (x + 3.4 * s, y + 5.0 * s, x + 5.4 * s, y + 6.8 * s, x + 5.4 * s, y + 11.6 * s), close=True)
    for f in (head, body):
        if border:
            f().cut(-border)
        f().fill(0.5)


def crew(p):
    _person(p, 5.6, 8.4, 0.80)
    _person(p, 18.4, 8.4, 0.80)
    _person(p, 12, 6.6, 1.12, 1.5)


def commander(p):
    p.circle(12, 7.0, 4.2).fill(0.2)
    p.path((3.4, 21.2), (3.4, 15.4, 7.0, 13.0, 12, 13.0), (17.0, 13.0, 20.6, 15.4, 20.6, 21.2), close=True).fill(0.6)
    star5(p, 12, 17.4, 3.1).cut()


def mission(p):
    p.rect(4.2, 4.2, 15.6, 17.2, 1.8).line()
    p.rect(8.2, 2.2, 7.6, 4.4, 1.0).fill(0.2)
    p.path((8.0, 13.4), (11.0, 16.4), (16.2, 10.6)).line(2.3)


def fit(p):
    # a module sliding into its bay
    p.path((8.6, 3), (3, 3), (3, 21), (21, 21), (21, 15.4)).line()
    p.rect(6.4, 12.4, 5.6, 5.6, 0.8).fill(0.2)
    p.path((21, 3), (14.6, 9.4)).line(2.4)
    p.path((13.2, 4.8), (13.2, 10.8), (19.2, 10.8)).line(2.4)


def land(p):
    p.path((3, 21.2), (21, 21.2)).line()
    p.path((8.8, 3.0), (15.2, 3.0), (17.6, 10.4), (6.4, 10.4), close=True).fill()
    p.rect(9.9, 5.2, 4.2, 2.6, 0.5).cut()
    for s in (-1, 1):
        p.path((12 + s * 4.6, 12.6), (12 + s * 7.0, 17.8)).line(1.9)
        p.path((12 + s * 5.4, 17.9), (12 + s * 8.6, 17.9)).line(1.9)
    p.path((10.6, 12.8), (13.4, 12.8), (12, 17.2), close=True).fill(0.6)


def launch(p):
    p.path((12, 1.8), (15.4, 4.6, 16.0, 8.2, 15.6, 13.4), (8.4, 13.4), (8.0, 8.2, 8.6, 4.6, 12, 1.8), close=True).fill(0.5)
    p.circle(12, 7.2, 1.5).cut()
    for s in (-1, 1):
        p.path((12 + s * 5.0, 9.4), (12 + s * 7.8, 12.6), (12 + s * 7.8, 15.6), (12 + s * 5.0, 13.8), close=True).fill(0.5)
    p.path((12, 15.8), (12, 18.6)).line(2.4)
    p.path((3, 21.4), (21, 21.4)).line()


def rover(p):
    p.rect(2.4, 8.8, 13.6, 1.8, 0.4).fill(0.5)
    p.path((4.6, 11.8), (18.6, 11.8), (20.4, 14.4), (4.6, 14.4), close=True).fill(0.6)
    for x in (5.0, 12, 19.0):
        p.circle(x, 18.0, 4.1).cut()
        p.circle(x, 18.0, 2.9).fill(0.2)
        p.circle(x, 18.0, 0.95).cut()
    p.path((18.2, 11.6), (18.2, 5.4)).line(1.6)
    p.rect(16.0, 2.8, 5.6, 3.0, 0.6).fill(0.3)
    p.path((4.6, 8.4), (4.6, 4.0)).line(1.5)


def scan(p):
    for i in range(4):
        with turned(p, i * 90):
            p.path((3, 7.6), (3, 3), (7.6, 3)).line()
    p.path((2.4, 12), (21.6, 12)).line(2.4)
    for y in (8.0, 16.0):
        p.path((7.6, y), (16.4, y)).line(1.6)


def orrery(p):
    p.circle(12, 12, 2.3).fill(0.2)
    for r, a, s in ((5.3, 200, 1.5), (9.2, -40, 2.1)):
        p.circle(12, 12, r).line(1.5)
        p.circle(*pol(r, a), s + 1.1).cut()
        p.circle(*pol(r, a), s).fill(0.2)


def faction_human(p):
    # a star over the curve of a world
    p.path(*[pol(9.4, 180 + i * 6, 12, 20.6) for i in range(31)], close=True).fill(0.8)
    p.arc(12, 20.6, 5.0, 180, 360).cut(1.4)
    star5(p, 12, 6.0, 4.4).fill(0.4)


def faction_augmented(p):
    # one half grown, one half built
    p.path((10.8, 2.8), (5.2, 3.6, 2.8, 7.8, 2.8, 12), (2.8, 16.2, 5.2, 20.4, 10.8, 21.2), close=True).fill(0.5)
    p.arc(10.8, 12, 2.9, 90, 270).cut(1.5)
    p.path((13.8, 3.2), (18.4, 5.2), (21, 10), (21, 14), (18.4, 18.8), (13.8, 20.8)).line()
    p.path((13.8, 12), (16.6, 12)).line()
    p.circle(16.8, 12, 1.7).fill(0.2)
    p.path((13.8, 7.6), (16, 8.6)).line(1.5)
    p.path((13.8, 16.4), (16, 15.4)).line(1.5)


def faction_synthetic(p):
    # squares set exactly inside each other
    p.path((12, 1.9), (22.1, 12), (12, 22.1), (1.9, 12), close=True).line(1.9)
    p.rect(7.2, 7.2, 9.6, 9.6).fill(0.1)
    p.path((12, 8.9), (15.1, 12), (12, 15.1), (8.9, 12), close=True).cut()


def warp(p):
    # looking down a tunnel
    p.circle(12, 12, 9.4).line(1.9)
    p.circle(13.7, 11.2, 5.9).line(1.8)
    p.circle(15.0, 10.6, 2.6).fill(0.2)


def news(p):
    p.rect(2.8, 3.8, 14.8, 16.4, 1.4).line()
    p.path((17.8, 8.6), (21.2, 8.6), (21.2, 17.8), (21.2, 19.4, 20.4, 20.2, 19.0, 20.2), (15, 20.2)).line()
    p.rect(6.0, 7.0, 8.4, 4.6, 0.3).fill(0.3)
    for y in (13.9, 17.0):
        p.path((6.2, y), (14.2, y)).line(1.5)


def reputation(p):
    for s in (-1, 1):
        p.path((12 + s * 1.6, 14.4), (12 + s * 5.6, 13.0), (12 + s * 7.4, 21.8), (12 + s * 4.6, 20.2), (12 + s * 2.8, 22.0), close=True).fill(0.4)
    p.circle(12, 9.0, 7.9).cut()
    p.circle(12, 9.0, 6.6).fill(0.2)
    star5(p, 12, 9.3, 4.2).cut()


def sample(p):
    p.path((8.4, 2.8), (15.6, 2.8)).line()
    p.path((9.8, 3), (9.8, 8.8), (3.8, 18.4), (3.0, 20.0, 3.8, 21.2, 5.4, 21.2), (18.6, 21.2), (20.2, 21.2, 21.0, 20.0, 20.2, 18.4), (14.2, 8.8), (14.2, 3)).line()
    p.path((8.8, 13.8), (15.2, 13.8), (18.4, 19.0), (5.6, 19.0), close=True).fill(0.4)
    p.circle(10.2, 16.9, 1.0).cut()


def dig(p):
    with turned(p, 45):
        p.path((8.8, 1.6), (15.2, 1.6)).line(2.4)
        p.path((12, 1.8), (12, 13)).line(2.3)
        p.path((7.6, 13.0), (16.4, 13.0), (16.4, 17.0), (16.4, 19.8, 14.0, 21.6, 12, 23.2), (10.0, 21.6, 7.6, 19.8, 7.6, 17.0), close=True).fill(0.6)


def attack(p):
    for a in (-45, 45):
        with turned(p, a):
            if a > 0:
                p.path((12, 1), (12, 18)).cut(6.0)
            p.path((12, -0.4), (14.0, 2.6), (14.0, 15.2), (10.0, 15.2), (10.0, 2.6), close=True).fill(0.3)
            p.path((7.8, 17.0), (16.2, 17.0)).line(2.2)
            p.path((12, 17), (12, 22.4)).line(2.6)


def trade(p):
    for a in (0, 180):
        with turned(p, a):
            p.path((3.4, 7.6), (15, 7.6)).line(2.6)
            p.path((14.4, 2.8), (21.2, 7.6), (14.4, 7.6), close=True).fill(0.8)


def wait(p):
    p.path((5.4, 2.8), (18.6, 2.8)).line(2.4)
    p.path((5.4, 21.2), (18.6, 21.2)).line(2.4)
    p.path((7.0, 4.6), (17.0, 4.6), (17.0, 8.0), (13.0, 12.0), (17.0, 16.0), (17.0, 19.4), (7.0, 19.4), (7.0, 16.0), (11.0, 12.0), (7.0, 8.0), close=True).line(1.7)
    p.path((8.8, 18.4), (12, 14.8), (15.2, 18.4), close=True).fill(0.3)
    p.path((9.6, 8.4), (14.4, 8.4), (12, 10.8), close=True).fill(0.3)


def sword(p):
    with turned(p, 45):
        p.path((12, -1.6), (13.9, 1.8), (13.9, 15.0), (10.1, 15.0), (10.1, 1.8), close=True).fill(0.3)
        p.path((7.0, 16.8), (17.0, 16.8)).line(2.3)
        p.path((12, 17), (12, 23.4)).line(2.8)


def saber(p):
    with turned(p, 45):
        p.path((12, -1.6), (12, 13.6)).line(4.6)
        p.path((12, -1.2), (12, 13.2)).cut(1.3)
        p.rect(9.9, 15.6, 4.2, 9.0, 0.8).fill(0.3)
        p.path((9.0, 19.0), (15.0, 19.0)).cut(1.2)


def pistol(p):
    p.path((2.4, 7.2), (20.8, 7.2), (20.8, 11.8), (13.2, 11.8), (11.8, 20.4), (6.4, 20.4), (7.8, 11.8), (2.4, 11.8), close=True).fill(0.6)
    p.path((15.0, 9.5), (22.4, 9.5)).cut(1.2)
    p.path((13.4, 15.4), (15.8, 15.4), (16.4, 12.4)).line(1.5)


def rifle(p):
    p.path((1.8, 10.0), (15.0, 10.0), (15.0, 13.4), (10.6, 13.4), (9.6, 18.4), (6.6, 18.4), (7.4, 13.4), (5.0, 13.4), (1.8, 17.0), close=True).fill(0.6)
    p.path((15.0, 11.6), (22.6, 11.6)).line(1.9)
    p.path((6.4, 7.0), (13.0, 7.0)).line(2.0)


def caster(p):
    p.rect(1.8, 8.2, 11.4, 7.6, 1.6).fill(0.4)
    p.rect(13.4, 9.4, 6.2, 5.2, 0.8).fill(0.3)
    p.circle(7.4, 12, 1.9).cut()
    for a in (-35, 0, 35):
        with turned(p, a, 18.4, 12):
            p.path((21.4, 12), (23.4, 12)).line(1.6)
    p.path((6.0, 15.8), (5.0, 21.0)).line(2.4)


def bike(p):
    for x in (5.0, 19.0):
        p.path((x - 3.6, 17.6), (x + 3.6, 17.6)).line(2.4)
        p.path((x - 2.4, 21.0), (x + 2.4, 21.0)).line(1.3)
    p.path((2.6, 13.6), (9.0, 10.0), (15.0, 10.6), (21.6, 14.6), (4.0, 15.2), close=True).fill(0.6)
    p.path((15.4, 10.0), (13.4, 5.6), (10.6, 5.6)).line(1.8)


def crawler(p):
    p.rect(1.6, 14.4, 20.8, 7.0, 3.4).line(2.0)
    for x in (6.0, 12.0, 18.0):
        p.circle(x, 17.9, 1.6).fill(0.2)
    p.path((4.4, 12.6), (6.0, 8.2), (15.4, 8.2), (18.4, 12.6), close=True).fill(0.6)
    p.path((14.0, 6.4), (23.0, 4.2)).line(2.0)
    p.rect(8.0, 4.6, 6.6, 3.0, 0.8).fill(0.3)


def skiff(p):
    p.path((1.6, 13.0), (22.4, 13.0), (19.0, 18.0), (4.4, 18.0), close=True).fill(0.6)
    p.path((7.0, 11.4), (9.4, 6.8), (15.0, 6.8), (17.6, 11.4), close=True).fill(0.5)
    for x in (4.0, 9.4, 14.8):
        p.path((x, 21.4), (x + 3.4, 21.4)).line(1.6)


def plan(p):
    p.rect(2.6, 4.0, 18.8, 16.0, 1.2).line()
    p.path((10.0, 4.0), (10.0, 9.0)).line(1.8)
    p.path((10.0, 13.0), (10.0, 20.0)).line(1.8)
    p.path((10.0, 12.6), (15.0, 12.6)).line(1.8)
    p.path((18.4, 12.6), (21.4, 12.6)).line(1.8)


def region(p):
    p.path((12, 22.6), (7.4, 16.6, 4.8, 13.2, 4.8, 9.2), (4.8, 5.0, 8.0, 1.8, 12, 1.8), (16.0, 1.8, 19.2, 5.0, 19.2, 9.2), (19.2, 13.2, 16.6, 16.6, 12, 22.6), close=True).fill(0.5)
    p.circle(12, 9.2, 3.2).cut()


def gate(p):
    p.path((3.0, 21.0), (3.0, 9.0), (12, 3.0), (21.0, 9.0), (21.0, 21.0)).line(2.2)
    p.path((8.0, 21.0), (8.0, 13.4), (16.0, 13.4), (16.0, 21.0), close=True).fill(0.3)
    p.path((1.6, 21.6), (22.4, 21.6)).line(1.8)


# ---------------------------------------------------------------- the devices of the pilot and their games
def watch(p):
    p.path((8.2, 6.6), (9.0, 1.6), (15.0, 1.6), (15.8, 6.6), close=True).fill(0.2)
    p.path((8.2, 17.4), (9.0, 22.4), (15.0, 22.4), (15.8, 17.4), close=True).fill(0.2)
    p.circle(12, 12, 6.2).line(2.2)
    p.path((12, 8.6), (12, 12), (14.6, 13.4)).line(1.6)


def tablet(p):
    p.path((3.6, 3.2), (20.4, 3.2), (20.4, 20.8), (3.6, 20.8), close=True).line(2.2)
    for x in (7.4, 12, 16.6):
        for y in (7.6, 12.2):
            p.path((x - 1.4, y - 1.4), (x + 1.4, y - 1.4), (x + 1.4, y + 1.4), (x - 1.4, y + 1.4), close=True).fill(0.2)
    p.path((9.6, 17.6), (14.4, 17.6)).line(1.6)


def games(p):
    p.path((6.6, 6.4), (17.4, 6.4), (20.4, 9.0), (22.4, 17.4), (19.4, 19.2), (15.8, 15.6), (8.2, 15.6), (4.6, 19.2), (1.6, 17.4), (3.6, 9.0), close=True).fill(0.6)
    p.path((8.0, 8.8), (8.0, 13.2)).cut(1.6)
    p.path((5.8, 11.0), (10.2, 11.0)).cut(1.6)
    p.circle(15.4, 12.4, 1.2).cut()
    p.circle(17.8, 9.8, 1.2).cut()


def roam(p):
    p.circle(12, 12, 9.4).line(1.8)
    p.path((16.6, 7.4), (13.8, 13.8), (7.4, 16.6), (10.2, 10.2), close=True).fill(0.3)
    p.circle(12, 12, 1.3).cut()


def merge(p):
    for x, y in ((3, 3), (13, 3), (3, 13)):
        p.path((x, y), (x + 8, y), (x + 8, y + 8), (x, y + 8), close=True).line(1.7)
    p.path((13, 13), (21, 13), (21, 21), (13, 21), close=True).fill(0.3)


def tether(p):
    p.path((3.4, 19.6), (12.4, 19.6), (12.4, 12.6), (5.0, 12.6), (5.0, 5.4), (16.0, 5.4)).line(3.0)
    p.circle(19.4, 5.4, 2.0).fill(0.2)


def breaker(p):
    for i, x in enumerate((2.4, 9.2, 16.0)):
        p.path((x, 3.4), (x + 5.6, 3.4), (x + 5.6, 6.8), (x, 6.8), close=True).fill(0.2)
    p.circle(12.6, 12.4, 1.9).fill(0.2)
    p.path((6.4, 20.2), (17.6, 20.2)).line(2.8)


def circuit(p):
    for x, y in ((5, 5), (19, 5), (12, 12), (5, 19), (19, 19)):
        p.circle(x, y, 2.6).line(1.7)
    p.path((7.0, 7.0), (10.0, 10.0)).line(1.7)
    p.path((14.0, 14.0), (17.0, 17.0)).line(1.7)
    p.path((17.0, 7.0), (14.0, 10.0)).line(1.7)


def touchdown(p):
    p.path((8.2, 12.6), (8.2, 6.8), (12, 2.4), (15.8, 6.8), (15.8, 12.6), close=True).fill(0.4)
    p.path((8.2, 11.4), (4.4, 17.2)).line(1.8)
    p.path((15.8, 11.4), (19.6, 17.2)).line(1.8)
    p.path((12, 14.6), (12, 18.2)).line(2.0)
    p.path((2.4, 21.2), (21.6, 21.2)).line(1.8)


def swarm(p):
    for x, y in ((5, 5), (12, 5), (19, 5), (8.5, 10), (15.5, 10)):
        p.path((x - 2.2, y - 1.6), (x + 2.2, y - 1.6), (x, y + 2.0), close=True).fill(0.3)
    p.path((12, 15.4), (16.4, 21.6), (7.6, 21.6), close=True).fill(0.4)


GOODS = "food water oxygen hydrogen ore minerals metals polymers machinery robots ship_parts computers superconductors medicine textiles luxury weapons data_cores bio_samples artifacts antimatter helium3 contraband isotopes".split()
MODULES = "core reactor distributor life_support shield sensors jump cargo fuel cabin repair hull armor thrusters radiator beam cannon railgun missile plasma scanner drill clamp".split()
UI = "comms crew commander mission fit land launch rover scan orrery faction_human faction_augmented faction_synthetic warp news reputation sample dig attack trade wait sword saber pistol rifle caster bike crawler skiff plan region gate watch tablet games roam merge tether breaker circuit touchdown swarm".split()
OLD = "food hydrogen ore minerals metals machinery medicine computers".split()  # drawn in tools/craft
SAME = dict(shield=base.shield, jump=base.jump, cargo=base.cargo, fuel=base.fuel, hull=base.hull, beam=base.laser)

ICONS = {n: globals()[n] for n in GOODS + UI if n not in OLD}
ICONS.update({f"mod_{n}": SAME.get(n) or globals()[f"m_{n}"] for n in MODULES})

if __name__ == "__main__":
    for n in sys.argv[1:] or ICONS:
        p = f"{OUT}/icon_{n}.png"
        write_png(p + ".tmp", draw(ICONS[n]))
        os.replace(p + ".tmp", p)  # never a half-written file under the final name
