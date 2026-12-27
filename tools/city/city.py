#!/usr/bin/env python3
"""Streets and workshops from above: cars, flying cars, street furniture, conveyor belts, robot arms and machines.
city.py [name ...]   Vehicles look up; machines have their front at the bottom. Metres are in SIZE of tools/pack.py."""
import os, sys
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "../deck"))
from deckkit import *            # noqa: E402,F401,F403
import groundlib                 # noqa: E402
OUT = os.path.normpath(os.path.join(HERE, "../../assets/src/city"))
os.makedirs(OUT, exist_ok=True)
GLASS, RUBBER, STEEL = "#0f171c", "#1b1d1f", "#8b9196"
HEAD, TAIL = "#eaf6ff", "#ff3b2c"


def M(seed, size=160, ss=4): return Model(size, ss, seed)


def lights(m, x, front, back, w=0.05):
    for s in (-1, 1):
        m.box(s * x, front, w, 0.016, 0.30, "#cfd8dc", bev=0.004); m.lamp(s * x, front, 0.026, HEAD, 1.0, 2.6); m.lamp(s * x, back, 0.024, TAIL, 0.9, 2.6)


def car(name, seed, body, roof, hw=0.40, hh=0.86, cab=(0.02, 0.44), sharp=0.16, stripe=None):
    """Electric cars, 5 m."""
    m = M(seed)
    for s in (-1, 1):
        for y in (-0.52, 0.52): m.box(s * (hw - 0.02), y, 0.060, 0.150, 0.13, RUBBER, r=0.03, bev=0.02)
    hull = [(-hw + sharp, -hh), (hw - sharp, -hh), (hw, -hh + 0.24), (hw, hh - 0.10), (hw - 0.09, hh), (-hw + 0.09, hh), (-hw, hh - 0.10), (-hw, -hh + 0.24)]
    m.poly(hull, 0.24, body, r=0.02, bev=0.09, gloss=0.75, dirt=0.12)
    m.poly([(x * 0.80, cab[0] + (y / hh) * cab[1]) for x, y in hull], 0.38, GLASS, bev=0.07, gloss=1.0, dirt=0.05)
    m.poly([(x * 0.60, cab[0] + 0.05 + (y / hh) * cab[1] * 0.62) for x, y in hull], 0.42, roof, bev=0.03, gloss=0.6, dirt=0.1)
    if stripe: m.box(0, -0.58, 0.035, 0.20, 0.265, stripe, bev=0.004); m.box(0, 0.68, 0.035, 0.13, 0.265, stripe, bev=0.004)
    lights(m, hw - 0.12, -hh + 0.05, hh - 0.03)
    done(m, name, 0.15, 0.15)


def car1(): car("car1", 601, "#c9ced2", "#dfe3e5")
def car2(): car("car2", 602, "#8f2f26", "#a63a2e", hw=0.38, sharp=0.20, stripe="#1a1a1c")
def car3(): car("car3", 603, "#2c5d78", "#1f4457", cab=(0.10, 0.56), hh=0.82)
def car4(): car("car4", 604, "#c49a2c", "#d8af3a", hw=0.39, stripe="#22252a")
def car5(): car("car5", 605, "#2b2f36", "#3a4048", hw=0.41, sharp=0.12, cab=(0.0, 0.60))


def truck():                                     # 10 m
    m = M(606, 224)
    for s in (-1, 1):
        for y in (-0.72, 0.30, 0.50, 0.70): m.box(s * 0.225, y, 0.030, 0.075, 0.08, RUBBER, r=0.015, bev=0.012)
    m.box(0, -0.72, 0.225, 0.17, 0.26, "#c26a2c", r=0.05, bev=0.05, gloss=0.6, dirt=0.3); m.box(0, -0.80, 0.19, 0.045, 0.28, GLASS, r=0.02, bev=0.02, gloss=1.0)
    m.box(0, 0.17, 0.245, 0.68, 0.32, "#b9bebf", r=0.015, bev=0.015, dirt=0.4)
    for i in range(16): m.box(0, -0.45 + i * 0.083, 0.225, 0.012, 0.328, "#a5abad", bev=0.005)
    m.box(0, 0.17, 0.04, 0.66, 0.335, TEAL, bev=0.004); [m.lamp(0, -0.45 + i * 0.083, 0.010, TEAL, 0.5, 2) for i in range(16)]
    lights(m, 0.16, -0.885, 0.85, 0.035); done(m, "truck", 0.3)


def bus():                                       # 12 m
    m = M(607, 256)
    m.box(0, 0, 0.215, 0.90, 0.28, "#d5dadc", r=0.09, bev=0.05, gloss=0.6, dirt=0.2); m.box(0, 0, 0.165, 0.84, 0.31, GLASS, r=0.06, bev=0.02, gloss=1.0)
    for i in range(7): m.box(0, -0.72 + i * 0.24, 0.20, 0.018, 0.325, "#aeb5b8", bev=0.006)
    m.box(0, 0, 0.045, 0.80, 0.335, "#2f6f86", bev=0.008); [m.lamp(0, -0.76 + i * 0.076, 0.009, TEAL, 0.7, 3) for i in range(21)]
    for s in (-1, 1): m.box(s * 0.205, 0, 0.008, 0.80, 0.30, TEAL, bev=0.003); [m.lamp(s * 0.205, -0.76 + i * 0.09, 0.007, TEAL, 0.5, 3) for i in range(18)]
    lights(m, 0.14, -0.885, 0.885, 0.04); done(m, "bus", 0.2)


def pods(m, at, rad, col=TEAL):
    for x, y in at:
        m.disc(x, y, rad, 0.20, "#3b4147", bev=0.03, gloss=0.4); m.disc(x, y, rad * 0.74, 0.17, "#14181b", bev=0, under=True)
        for i in range(6): a = i * 1.0472; m.tube([(x, y), (x + rad * 0.68 * math.cos(a), y + rad * 0.68 * math.sin(a))], rad * 0.07, 0.17, "#575e64")
        m.disc(x, y, rad * 0.22, 0.22, STEEL, bev=0.01)
        for i in range(10): a = i * 0.6283; m.lamp(x + rad * 0.87 * math.cos(a), y + rad * 0.87 * math.sin(a), rad * 0.07, col, 0.7, 2.6)


def flyer1():                                    # 6 m: four fans
    m = M(611, 192); pods(m, [(s * 0.60, y) for s in (-1, 1) for y in (-0.52, 0.55)], 0.25)
    m.tube([(-0.60, -0.52), (0.60, -0.52)], 0.05, 0.20, "#5d656b"); m.tube([(-0.60, 0.55), (0.60, 0.55)], 0.05, 0.20, "#5d656b")
    m.poly([(-0.10, -0.92), (0.10, -0.92), (0.30, -0.45), (0.30, 0.50), (0.14, 0.88), (-0.14, 0.88), (-0.30, 0.50), (-0.30, -0.45)], 0.34, "#c7ccd0", bev=0.10, gloss=0.7, dirt=0.1)
    m.poly([(-0.06, -0.72), (0.06, -0.72), (0.20, -0.34), (0.19, 0.18), (-0.19, 0.18), (-0.20, -0.34)], 0.44, GLASS, bev=0.06, gloss=1.0)
    m.box(0, 0.50, 0.08, 0.20, 0.42, "#b3552a", r=0.02, bev=0.03); m.lamp(0, -0.90, 0.03, HEAD, 1.0, 3); m.lamp(0, 0.88, 0.03, TAIL, 1.0, 3); done(m, "flyer1", 0.15)


def flyer2():                                    # 6 m: a wedge on a glowing ring
    m = M(612, 192)
    m.poly([(0, -0.94), (0.26, -0.40), (0.62, 0.42), (0.56, 0.72), (0.20, 0.62), (-0.20, 0.62), (-0.56, 0.72), (-0.62, 0.42), (-0.26, -0.40)], 0.26, "#34506a", r=0.03, bev=0.08, gloss=0.8, dirt=0.1)
    m.poly([(0, -0.70), (0.15, -0.30), (0.22, 0.24), (-0.22, 0.24), (-0.15, -0.30)], 0.38, GLASS, bev=0.08, gloss=1.0)
    for s in (-1, 1): m.box(s * 0.40, 0.44, 0.10, 0.22, 0.32, "#28394a", a=s * -0.12, r=0.04, bev=0.04); m.disc(s * 0.42, 0.66, 0.07, 0.34, "#14181b", bev=0.0); m.lamp(s * 0.42, 0.66, 0.05, "#58c8ff", 1.0, 2.6); m.tube([(s * 0.06, -0.80), (s * 0.55, 0.36)], 0.010, 0.29, VIOLET); [m.lamp(s * (0.06 + 0.49 * t), -0.80 + 1.16 * t, 0.012, "#9c7bff", 0.8, 3) for t in np.linspace(0, 1, 14)]
    m.lamp(0, -0.90, 0.028, HEAD, 1.0, 3); done(m, "flyer2", 0.12)


def flyer3():                                    # 6 m: city watch
    m = M(613, 192); pods(m, [(-0.62, 0.10), (0.62, 0.10)], 0.29, BLUE)
    m.box(0, 0.10, 0.60, 0.09, 0.20, "#4a5056", r=0.03, bev=0.03)
    m.poly([(-0.14, -0.88), (0.14, -0.88), (0.30, -0.50), (0.28, 0.62), (0.14, 0.90), (-0.14, 0.90), (-0.28, 0.62), (-0.30, -0.50)], 0.34, "#e2e6e8", bev=0.09, gloss=0.6, dirt=0.1); m.box(0, 0.40, 0.29, 0.10, 0.37, "#1f3f7a", bev=0.02)
    m.poly([(-0.10, -0.74), (0.10, -0.74), (0.21, -0.46), (0.19, 0.02), (-0.19, 0.02), (-0.21, -0.46)], 0.43, GLASS, bev=0.06, gloss=1.0)
    for s in (-1, 1): m.box(s * 0.10, 0.18, 0.085, 0.03, 0.48, "#2a2d30", bev=0.01); m.lamp(s * 0.10, 0.18, 0.05, BLUE if s < 0 else RED, 1.0, 3)
    m.lamp(0, -0.87, 0.03, HEAD, 1.0, 3); done(m, "flyer3", 0.12)


def flyer4():                                    # 8 m: air bus
    m = M(614, 224); pods(m, [(s * 0.50, y) for s in (-1, 1) for y in (-0.62, 0.0, 0.62)], 0.20, AMBER)
    for y in (-0.62, 0.0, 0.62): m.box(0, y, 0.50, 0.05, 0.20, "#575d62", bev=0.02)
    m.box(0, 0, 0.27, 0.90, 0.34, "#b9813a", r=0.16, bev=0.08, gloss=0.6, dirt=0.15); m.box(0, -0.62, 0.20, 0.13, 0.40, GLASS, r=0.08, bev=0.05, gloss=1.0)
    for i in range(6): m.box(0, -0.30 + i * 0.18, 0.18, 0.060, 0.375, GLASS, r=0.02, bev=0.015, gloss=1.0)
    lights(m, 0.12, -0.88, 0.88, 0.03); done(m, "flyer4", 0.15)


def courier():                                   # 2.4 m: a drone with a parcel
    m = M(615, 96); pods(m, [(s * 0.62, y) for s in (-1, 1) for y in (-0.62, 0.62)], 0.26)
    for s in (-1, 1): m.tube([(-0.62, s * 0.62), (0.62, -s * 0.62)], 0.05, 0.20, "#5d656b")
    m.box(0, 0, 0.32, 0.32, 0.36, "#a37a48", r=0.03, bev=0.05); m.box(0, 0, 0.05, 0.32, 0.37, "#d5c08c", bev=0.01); m.lamp(0, -0.36, 0.05, HEAD, 1.0, 3); done(m, "courier", 0.2)


# --- Beside the street

def kiosk():                                     # 5 m: food and drinks
    m = M(621, 224); m.box(0, -0.10, 0.74, 0.46, 0.34, "#3c4a50", r=0.06, bev=0.03, dirt=0.3); m.box(0, -0.10, 0.70, 0.42, 0.40, "#a9462c", r=0.05, bev=0.03)
    for i in range(7): m.box(-0.60 + i * 0.20, -0.10, 0.048, 0.42, 0.405, "#d9d2c0", bev=0.02)
    m.box(0, 0.48, 0.72, 0.12, 0.26, "#8d9497", r=0.03, bev=0.02); [m.lamp(-0.66 + i * 0.11, 0.38, 0.020, "#ffb050", 0.9, 3) for i in range(13)]
    for i in range(6): m.disc(-0.55 + i * 0.22, 0.49, 0.045, 0.32, ("#c96f3a", "#7fae52", "#d3b04e")[i % 3], bev=0.02)
    screen(m, 0, -0.16, 0.26, 0.11, 0.46, AMBER, seed=21); done(m, "kiosk", 0.3)


def planter():                                   # 5 m: trees in a lit frame
    m = M(622, 224); m.box(0, 0, 0.90, 0.40, 0.12, "#7d858a", r=0.10, bev=0.03, gloss=0.2); m.box(0, 0, 0.83, 0.33, 0.10, "#33291f", r=0.08, bev=0.0, under=True, dirt=0.1)
    for s in (-1, 1): [m.lamp(-0.80 + i * 0.10, s * 0.37, 0.014, TEAL, 0.8, 3) for i in range(17)]
    for x, rad in ((-0.52, 0.30), (0.04, 0.34), (0.56, 0.28)):
        for i in range(60): a, q = m.r.uniform(0, 6.28), rad * math.sqrt(m.r.uniform(0, 1)); m.dome(x + q * math.cos(a), q * math.sin(a) * 0.95, m.r.uniform(0.045, 0.085), 0.25 + 0.30 * (1 - q / rad), 0.08, ("#3f7a3a", "#5b9447", "#2f6334", "#6ea650")[i % 4], dirt=0.05)
    done(m, "planter", 0.1)


def sign():                                      # 7 m: a board that shows news
    m = M(623, 256); m.box(0, 0, 0.92, 0.10, 0.60, "#22272b", r=0.03, bev=0.02); m.box(0, 0.05, 0.88, 0.05, 0.64, BLACK, r=0.02, bev=0.01, gloss=0.7)
    for i in range(46): m.lamp(-0.86 + i * 0.038, 0.05, 0.022, (TEAL, VIOLET, "#ff5aa8")[int(3 * i / 46)], 0.9, 2.5)
    for s in (-1, 1): m.disc(s * 0.70, -0.02, 0.06, 0.30, STEEL, bev=0.02)
    done(m, "sign", 0.2)


def charger():                                   # 1.6 m
    m = M(624, 96); m.box(0, -0.15, 0.40, 0.45, 0.50, "#d3d8da", r=0.12, bev=0.08, gloss=0.4); screen(m, 0, -0.05, 0.24, 0.14, 0.58, TEAL, seed=9); m.tube([(0.36, 0.0), (0.62, 0.25), (0.40, 0.62)], 0.05, 0.12, RUBBER); m.lamp(0, -0.46, 0.05, GREEN, 1.0, 3); done(m, "charger", 0.2)


# --- Workshops

def belt():                                      # 3 m long, 1.5 m wide: the band itself runs in the game
    m = M(631, 192); m.box(0, 0, 0.995, 0.44, 0.20, "#4b5156", r=0.0, bev=0.0, dirt=0.4); m.box(0, 0, 0.995, 0.34, 0.22, "#1d2023", r=0.0, bev=0.0, gloss=0.2, dirt=0.3)
    for s in (-1, 1):
        m.box(0, s * 0.40, 0.995, 0.050, 0.28, "#b8892f", r=0.0, bev=0.012, dirt=0.5)
        for i in range(8): m.disc(-0.875 + i * 0.25, s * 0.40, 0.022, 0.30, DARK, bev=0.008)
    done(m, "belt", 0.5, wrapk=0.05)


def armbase():                                   # 2.2 m
    m = M(632, 160); m.poly(ngon(0, 0, 0.80, 8, 0.3927), 0.10, "#3e4449", bev=0.03); m.disc(0, 0, 0.62, 0.22, "#c9762c", bev=0.05, gloss=0.4); m.disc(0, 0, 0.44, 0.30, "#8f979c", bev=0.04, gloss=0.5); m.disc(0, 0, 0.26, 0.34, DARK, bev=0.03)
    for i in range(8): a = i * 0.7854 + 0.39; m.disc(0.70 * math.cos(a), 0.70 * math.sin(a), 0.045, 0.14, STEEL, bev=0.02)
    m.lamp(0.0, 0.53, 0.04, GREEN, 1.0, 3); done(m, "armbase", 0.4)


def arm(name, seed, wide, col, cable):           # a link: from the joint at the left end to the one at the right end
    m = M(seed, 192); m.poly([(-0.76, -wide), (0.70, -wide * 0.72), (0.70, wide * 0.72), (-0.76, wide)], 0.30, col, r=0.02, bev=0.05, gloss=0.45, dirt=0.25)
    m.box(-0.02, 0, 0.44, wide * 0.36, 0.33, DARK, r=0.02, bev=0.02); m.tube([(-0.7, wide * 0.7), (-0.2, wide * 1.15), (0.35, wide * 0.95), (0.7, wide * 0.4)], 0.022, 0.33, cable)
    for x, q in ((-0.76, wide * 1.12), (0.72, wide * 0.86)): m.disc(x, 0, q, 0.38, "#6b7277", bev=0.04, gloss=0.4); m.disc(x, 0, q * 0.55, 0.42, "#2c3034", bev=0.02)
    done(m, name, 0.3)


def arm1(): arm("arm1", 633, 0.150, "#d07a2c", "#191b1d")
def arm2(): arm("arm2", 634, 0.115, "#d88a3a", "#1c2a33")


def claw():                                      # 1.1 m
    m = M(635, 96); m.disc(-0.35, 0, 0.30, 0.34, "#5d646a", bev=0.06, gloss=0.4); m.box(-0.02, 0, 0.10, 0.42, 0.30, "#8b9298", r=0.03, bev=0.04)
    for s in (-1, 1): m.poly([(0.05, s * 0.44), (0.05, s * 0.26), (0.55, s * 0.18), (0.80, s * 0.24), (0.60, s * 0.36)][::s], 0.26, "#c4c9cc", bev=0.04)
    m.lamp(-0.35, 0, 0.07, TEAL, 0.9, 2.5); done(m, "claw", 0.2)


def press():                                     # 3.6 m: a stamping press over the belt
    m = M(636, 224)
    for s in (-1, 1): m.box(s * 0.74, 0, 0.16, 0.80, 0.55, "#41484d", r=0.04, bev=0.04, dirt=0.5); [m.disc(s * 0.74, y, 0.09, 0.62, "#a7adb0", bev=0.03, gloss=0.6) for y in (-0.55, 0.55)]; m.box(s * 0.74, 0, 0.05, 0.36, 0.60, "#c8982e", bev=0.02)
    m.box(0, 0, 0.62, 0.52, 0.72, "#6e777d", r=0.05, bev=0.04, gloss=0.3); m.box(0, 0, 0.44, 0.34, 0.80, "#8f989d", r=0.03, bev=0.03); m.disc(0, 0, 0.20, 0.90, "#c2c8cb", bev=0.04, gloss=0.7)
    for i in range(6): m.box(-0.50 + i * 0.2, 0.47, 0.06, 0.03, 0.74, "#c8a52e" if i % 2 else BLACK, a=0.4, bev=0.004)
    m.lamp(0.54, -0.44, 0.035, AMBER, 1.0, 3); done(m, "press", 0.5)


def vat():                                       # 4 m: an open tank; the liquid moves in the game
    m = M(637, 256); m.disc(0, 0, 0.90, 0.30, "#50575c", bev=0.04, dirt=0.5); m.disc(0, 0, 0.82, 0.55, "#9aa2a6", bev=0.04, gloss=0.5); m.disc(0, 0, 0.70, 0.30, "#14181a", bev=0.0, under=True, gloss=0.9, dirt=0.0)
    for i in range(12): a = i * 0.5236; m.disc(0.76 * math.cos(a), 0.76 * math.sin(a), 0.028, 0.58, DARK, bev=0.01)
    m.tube([(-0.95, 0.0), (0.95, 0.0)], 0.06, 0.62, "#c2742c", gloss=0.4); m.disc(0, 0, 0.15, 0.72, "#7b8388", bev=0.04)
    for s in (-1, 1): m.tube([(s * 0.62, s * -0.62), (s * 0.90, s * -0.90)], 0.05, 0.30, STEEL, gloss=0.5)
    done(m, "vat", 0.4)


def column():                                    # 3 m: a tower of the refinery
    m = M(638, 192); m.disc(0, 0, 0.84, 0.16, "#474d51", bev=0.04); m.disc(0, 0, 0.62, 0.70, "#b3babd", bev=0.06, gloss=0.6); m.disc(0, 0, 0.46, 0.92, "#8f979b", bev=0.05, gloss=0.6); m.disc(0, 0, 0.26, 1.05, "#c9762c", bev=0.05); m.disc(0, 0, 0.12, 1.0, "#131517", bev=0.0, under=True)
    for i in range(3): a = 0.6 + i * 2.1; m.tube([(0.50 * math.cos(a), 0.50 * math.sin(a)), (0.94 * math.cos(a), 0.94 * math.sin(a))], 0.075, 0.40, "#7a8287", gloss=0.5)
    for i in range(16): a = i * 0.3927; m.lamp(0.73 * math.cos(a), 0.73 * math.sin(a), 0.020, AMBER, 0.8, 2.5)
    done(m, "column", 0.4)


def furnace():                                   # 4.4 m
    m = M(639, 256); m.box(0, -0.12, 0.84, 0.66, 0.50, "#54595c", r=0.08, bev=0.05, dirt=0.7); m.box(0, -0.16, 0.66, 0.48, 0.62, "#70777a", r=0.06, bev=0.04, dirt=0.6)
    for i in range(3): m.disc(-0.40 + i * 0.40, -0.26, 0.13, 0.80, "#3a3e41", bev=0.03); m.disc(-0.40 + i * 0.40, -0.26, 0.085, 0.70, "#120a06", bev=0.0, under=True); m.lamp(-0.40 + i * 0.40, -0.26, 0.05, "#ff7a22", 0.8, 2.2)
    m.box(0, 0.50, 0.46, 0.10, 0.44, "#26292b", r=0.02, bev=0.02); m.box(0, 0.56, 0.40, 0.045, 0.30, "#ff8a30", bev=0.0, under=True); [m.lamp(-0.34 + i * 0.085, 0.56, 0.05, "#ff7a22", 1.0, 2.0) for i in range(9)]
    done(m, "furnace", 0.6)


def hydro():                                     # 4 m: shelves of green under violet light
    m = M(640, 256); m.box(0, 0, 0.92, 0.42, 0.22, "#c9ced0", r=0.03, bev=0.02, gloss=0.3)
    for y in (-0.20, 0.20):
        m.box(0, y, 0.86, 0.145, 0.24, "#2a211a", r=0.02, bev=0.01, dirt=0.1)
        for i in range(17):
            x = -0.80 + i * 0.10
            for k in range(6): a = k * 1.0472 + i; leaf(m, x, y, a, 0.075, 0.030, 0.33, ("#5fae45", "#4a9a4a", "#86bf4e")[(i + k) % 3]) if False else m.dome(x + 0.032 * math.cos(a), y + 0.050 * math.sin(a), 0.036, 0.28, 0.06, ("#5fae45", "#4a9a4a", "#86bf4e")[(i + k) % 3], dirt=0.02)
            if i % 3 == 1: m.dome(x, y, 0.026, 0.36, 0.04, "#d8452f")
    m.box(0, 0, 0.90, 0.022, 0.46, "#dfe3e6", bev=0.008); [m.lamp(-0.84 + i * 0.07, 0, 0.018, "#ff62e0", 0.7, 3) for i in range(25)]
    done(m, "hydro", 0.1)


def jig():                                       # 5 m: a stand on which a vehicle grows; its body is the picture of a car
    m = M(641, 256); m.box(0, 0, 0.92, 0.60, 0.06, "#43494e", r=0.05, bev=0.02, dirt=0.5)
    for i in range(18): m.box(-0.86 + i * 0.101, 0.55, 0.030, 0.035, 0.065, "#c8a52e" if i % 2 else BLACK, a=0.5, bev=0.002); m.box(-0.86 + i * 0.101, -0.55, 0.030, 0.035, 0.065, "#c8a52e" if i % 2 else BLACK, a=0.5, bev=0.002)
    for x in (-0.50, 0.50):
        m.box(x, 0, 0.05, 0.46, 0.14, STEEL, r=0.02, bev=0.02); [m.disc(x, y, 0.07, 0.20, "#c9762c", bev=0.03) for y in (-0.38, 0.38)]
    done(m, "jig", 0.4)


def part(name, seed, draw): m = M(seed, 64); draw(m); done(m, name, 0.2)
def part1(): part("part1", 651, lambda m: (m.box(0, 0, 0.80, 0.60, 0.40, "#a9b0b4", r=0.06, bev=0.10, gloss=0.7), m.box(0, 0, 0.50, 0.34, 0.46, "#c6ccd0", r=0.05, bev=0.06, gloss=0.8)))        # ingot
def part2(): part("part2", 652, lambda m: (m.poly([(r * math.cos(a), r * math.sin(a)) for a, r in ((i * 0.3927, 0.86 if i % 2 else 0.66) for i in range(16))], 0.30, "#c08a3a", bev=0.06, gloss=0.5), m.disc(0, 0, 0.34, 0.36, "#6d7479", bev=0.05), m.disc(0, 0, 0.16, 0.2, BLACK, bev=0.0, under=True)))   # gear
def part3(): part("part3", 653, lambda m: (m.box(0, 0, 0.78, 0.78, 0.44, "#a37a48", r=0.04, bev=0.05), m.box(0, 0, 0.12, 0.78, 0.46, "#d5c08c", bev=0.01), m.lamp(0.5, 0.5, 0.08, TEAL, 1.0, 2.5)))         # parcel
def part4(): part("part4", 654, lambda m: (m.box(0, 0, 0.84, 0.66, 0.30, "#5a6a4a", r=0.05, bev=0.05), [m.dome(-0.55 + 0.36 * (i % 4), -0.28 + 0.52 * (i // 4), 0.20, 0.30, 0.16, ("#c9482e", "#d8b04a", "#7cb04c")[i % 3], dirt=0.02) for i in range(8)]))    # food
def part5(): part("part5", 655, lambda m: (m.box(0, 0, 0.72, 0.50, 0.24, "#23492f", r=0.03, bev=0.03), [m.box(-0.40 + 0.40 * i, 0.0, 0.13, 0.20, 0.34, BLACK, r=0.02, bev=0.02) for i in range(3)], [m.lamp(-0.6 + 0.15 * i, 0.38, 0.03, AMBER, 0.8, 2) for i in range(9)]))   # electronics


ALL = {f.__name__: f for f in (car1, car2, car3, car4, car5, truck, bus, flyer1, flyer2, flyer3, flyer4, courier, kiosk, planter, sign, charger, belt, armbase, arm1, arm2, claw, press, vat, column, furnace, hydro, jig, part1, part2, part3, part4, part5)}
if __name__ == "__main__":
    groundlib.OUT = OUT
    for n in sys.argv[1:] or ALL:
        ALL[n]()
