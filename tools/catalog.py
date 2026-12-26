#!/usr/bin/env python3
"""Real stars for Orbix: HYG v4.1 (CC BY-SA 4.0) + d3-celestial figures (BSD-3) -> assets/stars.txt, assets/figures.txt.

    tools/catalog.py DATA_FOLDER

The map is seen from the north galactic pole with Sol at 0,0, the Galactic Centre up and Cygnus to the left. Galactic
longitude is exact. Distance is exact to 30 ly, then logarithmic, so that both Proxima and Sagittarius A* are reachable.
"""
import csv, json, math, sys
from pathlib import Path

DATA, ROOT = Path(sys.argv[1]), Path(__file__).resolve().parent.parent
LY, KNEE = 3.26156, 30.0
GREEK = dict(Alp="Alpha", Bet="Beta", Gam="Gamma", Del="Delta", Eps="Epsilon", Zet="Zeta", Eta="Eta", The="Theta", Iot="Iota", Kap="Kappa", Lam="Lambda", Mu="Mu", Nu="Nu", Xi="Xi", Omi="Omicron", Pi="Pi", Rho="Rho", Sig="Sigma", Tau="Tau", Ups="Upsilon", Phi="Phi", Chi="Chi", Psi="Psi", Ome="Omega")
SYSTEM = {71683: "Alpha Centauri", 87937: "Barnard's Star", 54035: "Lalande 21185", 92403: "Ross 154", 16537: "Epsilon Eridani", 114046: "Lacaille 9352", 57548: "Ross 128", 104214: "61 Cygni", 108870: "Epsilon Indi", 8102: "Tau Ceti", 36208: "Luyten's Star", 24186: "Kapteyn's Star", 105090: "Lacaille 8760", 85523: "Gliese 674", 1475: "Groombridge 34", 80824: "Wolf 1061", 439: "Gliese 1", 3829: "Van Maanen's Star", 110893: "Kruger 60", 30920: "Ross 614", 15510: "82 G. Eridani", 113020: "Gliese 876", 74995: "Gliese 581", 64924: "61 Virginis"}
GLIESE = {"Gl 406": "Wolf 359", "Gl 905": "Ross 248", "Gl 65A": "Luyten 726-8", "Gl 866A": "EZ Aquarii", "Gl 725A": "Struve 2398", "Gl 473A": "Wolf 424", "GJ 1111": "DX Cancri"}
# Not in HYG. name, designation, constellation, galactic l, b, light years, type, magnitude
EXTRA = [
    ("Luhman 16", "WISE J1049-5319", "Vel", 285.2, 5.3, 6.5, "L7.5", 14.9), ("WISE 0855-0714", "WISE J0855-0714", "Hya", 234.8, 23.4, 7.4, "Y4", 25.0),
    ("Teegarden's Star", "SO J0253+1652", "Ari", 160.3, -37.0, 12.5, "M7V", 15.1), ("TRAPPIST-1", "2MASS J2306-0502", "Aqr", 69.7, -56.6, 40.7, "M8V", 18.8),
    ("Orion Nebula", "Messier 42", "Ori", 209.0, -19.4, 1344, "O6V", 4.0), ("Vela Pulsar", "PSR J0835-4510", "Vel", 263.6, -2.8, 940, "PSR", 23.6),
    ("Carina Nebula", "NGC 3372", "Car", 287.6, -0.9, 8500, "O3V", 1.0), ("Crab Pulsar", "PSR B0531+21", "Tau", 184.6, -5.8, 6500, "PSR", 16.5),
    ("Cygnus X-1", "HDE 226868", "Cyg", 71.3, 3.1, 7200, "BH", 8.9), ("Cassiopeia A", "3C 461", "Cas", 111.7, -2.1, 11000, "NS", 20.0),
    ("Eagle Nebula", "Messier 16", "Ser", 17.0, 0.8, 5700, "O4V", 6.0), ("Omega Nebula", "Messier 17", "Sgr", 15.1, -0.7, 5500, "O4V", 6.0),
    ("Lagoon Nebula", "Messier 8", "Sgr", 6.0, -1.2, 4100, "O4V", 6.0), ("Webb's Cross", "Messier 21", "Sgr", 7.7, -0.4, 3930, "B0V", 6.5),
    ("Messier 23", "NGC 6494", "Sgr", 9.9, 2.8, 2150, "B9V", 6.9), ("W28", "SNR G6.4-0.1", "Sgr", 6.4, -0.1, 6200, "O7V", 12.0),
    ("NGC 6544", "Globular cluster", "Sgr", 5.8, -2.2, 9800, "K2III", 7.8), ("Messier 22", "NGC 6656", "Sgr", 9.9, -7.6, 10400, "K2III", 5.1),
    ("NGC 6553", "Globular cluster", "Sgr", 5.3, -3.0, 18000, "K3III", 8.1), ("Terzan 5", "Globular cluster", "Sgr", 3.8, 1.7, 19000, "K3III", 12.8),
    ("V4641 Sagittarii", "SAX J1819.3-2525", "Sgr", 6.8, -4.8, 20200, "BH", 13.5), ("Baade's Window", "NGC 6522", "Sgr", 1.0, -3.9, 25000, "K3III", 8.3),
    ("NGC 6871", "Open cluster", "Cyg", 72.6, 2.1, 5100, "O9V", 5.2), ("P Cygni", "34 Cygni", "Cyg", 75.8, 1.3, 5200, "B1Ia", 4.8), ("Messier 29", "NGC 6913", "Cyg", 76.9, 0.6, 3740, "B0V", 7.1),
    ("Messier 35", "NGC 2168", "Gem", 186.6, 2.2, 2800, "B3V", 5.3), ("Messier 37", "NGC 2099", "Aur", 177.6, 3.1, 4500, "B9V", 6.2),
    ("Messier 52", "NGC 7654", "Cas", 112.8, 0.4, 4600, "B4V", 5.0), ("Caroline's Rose", "NGC 7789", "Cas", 115.5, -5.4, 7600, "K0III", 6.7),
    ("NGC 3532", "Wishing Well Cluster", "Car", 289.6, 1.4, 1320, "A0V", 3.0), ("NGC 3496", "Open cluster", "Car", 289.5, -0.4, 3200, "B9V", 8.2), ("Rho Cassiopeiae", "7 Cassiopeiae", "Cas", 115.3, -4.5, 3400, "G2Ia", 4.5), ("Messier 6", "Butterfly Cluster", "Sco", 356.6, -0.8, 1590, "B4V", 4.2),
    ("Sigma Cassiopeiae", "8 Cassiopeiae", "Cas", 115.6, -6.4, 1400, "B1V", 4.9),
    ("NGC 3114", "Open cluster", "Car", 283.3, -3.8, 3000, "B8V", 4.2), ("NGC 3590", "Open cluster", "Car", 291.2, -0.2, 5400, "B2V", 8.2), ("Pearl Cluster", "NGC 3766", "Cen", 294.1, 0.0, 6500, "B1V", 5.3),
    ("Sagittarius A*", "Galactic Centre", "Sgr", 0.0, 0.0, 26700, "SMBH", 99.0),
]
PILLARS = "Emission nebula with the Pillars of Creation"
# More objects that HYG does not have: name, designation, galactic l, b, light years, type, magnitude, background, what it is
OBJECTS = [
    # Nebulae
    ("Rosette Nebula", "NGC 2237", 206.3, -2.1, 5200, "O4V", 4.8, "rosette", "Emission nebula around the young cluster NGC 2244"),
    ("Helix Nebula", "NGC 7293", 36.2, -57.1, 650, "DA", 7.6, "helix", "Planetary nebula, the Eye of God"),
    ("Horsehead Nebula", "Barnard 33", 206.95, -16.8, 1375, "O9V", 6.8, "horsehead", "Dark nebula in front of IC 434"),
    ("Cat's Eye Nebula", "NGC 6543", 96.5, 30.0, 3300, "DO", 8.1, "catseye", "Planetary nebula with eleven or more shells"),
    ("Eskimo Nebula", "NGC 2392", 197.9, 17.4, 6500, "DO", 9.1, "helix", "Bipolar double-shell planetary nebula"),
    ("Butterfly Nebula", "NGC 6302", 349.5, 1.1, 3400, "DO", 7.1, "butterfly", "Bipolar planetary nebula around one of the hottest stars"),
    ("Hourglass Nebula", "MyCn 18", 307.5, -4.9, 8000, "DO", 13.0, "butterfly", "Young bipolar planetary nebula"),
    ("Veil Nebula", "NGC 6960", 74.0, -8.6, 2400, "B9V", 7.0, "veil", "Supernova remnant, part of the Cygnus Loop"),
    ("North America Nebula", "NGC 7000", 84.8, -0.5, 2590, "O5V", 4.0, "orion", "Emission nebula"),
    ("Eta Carinae", "HD 93308", 287.6, -0.63, 7500, "O5Ia", 4.3, "homunculus", "Luminous blue variable inside the Homunculus Nebula"),
    ("California Nebula", "NGC 1499", 160.6, -12.0, 1500, "O7V", 6.0, "orion", "Emission nebula lit by Xi Persei"),
    ("Heart Nebula", "IC 1805", 134.7, 0.9, 7500, "O4V", 6.5, "rosette", "Emission nebula around the cluster Melotte 15"),
    ("Soul Nebula", "IC 1848", 137.2, 1.0, 7500, "O7V", 6.5, "rosette", "Emission nebula, Westerhout 5"),
    ("Cone Nebula", "NGC 2264", 202.9, 2.2, 2350, "O7V", 3.9, "pillars", "Dark cone beside the Christmas Tree Cluster"),
    ("Crescent Nebula", "NGC 6888", 75.5, 2.4, 5000, "WN6", 7.4, "wolf", "Shell blown by the Wolf-Rayet star WR 136"),
    ("Bubble Nebula", "NGC 7635", 112.2, 0.2, 7100, "O6V", 10.0, "omega", "Bubble blown by the hot star BD+60 2522"),
    ("Elephant's Trunk Nebula", "IC 1396", 99.3, 3.7, 2400, "O6V", 3.5, "pillars", "Dark globule in an emission nebula"),
    # Clusters
    ("Jewel Box", "NGC 4755", 303.2, 2.5, 6400, "B1Ia", 4.2, "cluster", "Open cluster"),
    ("Omega Centauri", "NGC 5139", 309.1, 14.97, 17000, "K2III", 3.9, "globular", "Largest globular cluster of the Milky Way, ten million stars"),
    ("47 Tucanae", "NGC 104", 305.9, -44.9, 14700, "K3III", 4.1, "globular", "Globular cluster with at least 25 millisecond pulsars"),
    ("Double Cluster", "NGC 869", 134.6, -3.7, 7500, "B2Ia", 3.7, "cluster", "Two open clusters, h and Chi Persei"),
    ("Westerlund 1", "Ara Cluster", 339.55, -0.4, 12000, "K5Ia", 15.0, "cluster", "Most massive young star cluster known in the Milky Way"),
    # Supernova remnants
    ("Tycho's Supernova", "SN 1572", 120.1, 1.4, 8900, "G2V", 17.0, "remnant", "Remnant of the supernova that Tycho Brahe saw in 1572"),
    ("Kepler's Supernova", "SN 1604", 4.5, 6.8, 16600, "K1V", 18.0, "remnant", "Remnant of the last supernova seen by eye in the Milky Way"),
    ("SN 1006", "PKS 1459-41", 327.6, 14.6, 7200, "F6V", 17.0, "remnant", "Remnant of the brightest supernova on record"),
    # Wolf-Rayet stars
    ("WR 124", "Merrill's Star", 50.2, 3.3, 15000, "WN8", 11.5, "wolf", "Runaway Wolf-Rayet star inside the nebula M1-67"),
    ("WR 104", "Pinwheel Star", 6.4, -0.5, 8400, "WC9", 13.5, "core", "Wolf-Rayet binary that winds its dust into a spiral"),
    ("WR 140", "HD 193793", 80.9, 4.2, 5400, "WC7", 6.9, "wolf", "Wolf-Rayet binary with nested dust shells, one every eight years"),
    ("WR 102", "Sand 4", 2.4, 1.4, 9700, "WO2", 14.1, "wolf", "Hottest star known, about 210,000 K"),
    ("EZ Canis Majoris", "WR 6", 234.8, -10.1, 4900, "WN4", 6.9, "wolf", "Wolf-Rayet star in the bubble Sharpless 308"),
    ("Theta Muscae", "WR 48", 304.7, -2.5, 7400, "WC5", 5.5, "carina", "Wolf-Rayet star with two hot companions"),
    # Pulsars
    ("Geminga", "PSR J0633+1746", 195.1, 4.3, 815, "PSR", 25.5, "milkyway", "Gamma-ray pulsar, turns 4.2 times a second"),
    ("CP 1919", "PSR B1919+21", 55.8, 3.5, 1000, "PSR", 25.0, "milkyway", "First pulsar, found by Jocelyn Bell Burnell in 1967"),
    ("Lich", "PSR B1257+12", 311.3, 75.4, 2300, "PSR", 26.0, "dark", "Millisecond pulsar with the first planets found outside the Solar System"),
    ("PSR J0437-4715", "Pictor pulsar", 253.4, -41.96, 510, "PSR", 20.8, "dark", "Nearest bright millisecond pulsar, 174 turns a second"),
    ("PSR B0329+54", "Camelopardalis pulsar", 145.0, -1.2, 5500, "PSR", 25.0, "milkyway", "Bright radio pulsar, one turn in 0.71 seconds"),
    ("Hulse-Taylor Pulsar", "PSR B1913+16", 49.97, 2.12, 21000, "PSR", 26.0, "milkyway", "Binary pulsar whose shrinking orbit revealed gravitational waves"),
    ("Double Pulsar", "PSR J0737-3039", 245.2, -4.5, 2400, "PSR", 26.0, "milkyway", "Two pulsars that circle each other in 2.4 hours"),
    # Magnetars
    ("SGR 1806-20", "Magnetar", 10.0, -0.24, 28000, "MGR", 27.0, "core", "Magnetar whose flare of December 2004 disturbed the air of Earth"),
    ("SGR 1900+14", "Magnetar", 43.0, 0.8, 41000, "MGR", 27.0, "milkyway", "Soft gamma repeater, giant flare in August 1998"),
    ("1E 2259+586", "Magnetar", 109.1, -1.0, 10400, "MGR", 26.0, "remnant", "Anomalous X-ray pulsar in the remnant CTB 109"),
    ("4U 0142+61", "Magnetar", 129.4, -0.4, 11700, "MGR", 26.0, "milkyway", "Anomalous X-ray pulsar with a disc of debris"),
    ("XTE J1810-197", "Magnetar", 10.7, -0.2, 8100, "MGR", 26.0, "core", "First magnetar with radio pulses"),
    ("SGR J1745-2900", "Magnetar", 359.94, -0.05, 26650, "MGR", 27.0, "core", "Magnetar a third of a light year from Sagittarius A*"),
    ("SGR 1935+2154", "Magnetar", 57.25, 0.82, 21500, "MGR", 27.0, "remnant", "Source of the fast radio burst of April 2020"),
    ("1E 1547.0-5408", "Magnetar", 327.2, -0.1, 14700, "MGR", 26.0, "milkyway", "Fast magnetar, one turn in 2.1 seconds"),
    # Compact stars that may be made of quarks; the game decides per pilot with odds of its own
    ("RX J1856.5-3754", "Magnificent Seven", 358.6, -17.2, 400, "QS", 25.6, "milkyway", "Nearest known neutron star, once proposed as a quark star"),
    ("3C 58", "PSR J0205+6449", 130.7, 3.1, 10400, "QS", 26.0, "crab", "Pulsar that cooled faster than neutron matter should"),
    ("HESS J1731-347", "Compact star", 353.5, -0.7, 8150, "QS", 26.0, "remnant", "Strangely light compact star, 0.77 solar masses"),
    # Black holes
    ("Gaia BH1", "Dormant black hole", 22.6, 18.05, 1560, "BH", 13.8, "dark", "Nearest known black hole, 9.6 solar masses, with a Sun-like companion"),
    ("Gaia BH2", "Dormant black hole", 310.4, 2.8, 3800, "BH", 12.3, "milkyway", "Black hole of 8.9 solar masses with a red giant"),
    ("Gaia BH3", "Dormant black hole", 50.6, -4.0, 1926, "BH", 11.2, "milkyway", "Black hole of 33 solar masses, the heaviest of its kind in the Milky Way"),
    ("V404 Cygni", "GS 2023+338", 73.1, -2.1, 7800, "BH", 11.5, "milkyway", "Black hole of 9 solar masses, last outburst in 2015"),
    ("A0620-00", "V616 Monocerotis", 209.96, -6.54, 3460, "BH", 11.5, "milkyway", "Black hole of 6.6 solar masses that feeds on an orange star"),
    ("GRO J1655-40", "V1033 Scorpii", 344.98, 2.46, 11000, "BH", 17.0, "milkyway", "Microquasar of 6.3 solar masses with jets near the speed of light"),
    ("GRS 1915+105", "V1487 Aquilae", 45.4, -0.2, 28000, "BH", 25.0, "milkyway", "Microquasar of 12 solar masses that spins near the limit"),
    ("XTE J1118+480", "KV Ursae Majoris", 157.7, 62.3, 5700, "BH", 12.9, "dark", "Black hole of 7 solar masses high above the disc"),
    ("GX 339-4", "V821 Arae", 338.9, -4.3, 30000, "BH", 15.5, "milkyway", "Black hole binary with frequent outbursts"),
]
# Distances to the Messier objects of the Milky Way, light years. Their places come from d3-celestial.
MESSIER = {2: 37500, 3: 33900, 4: 6000, 5: 24500, 7: 980, 9: 25800, 10: 14300, 11: 6200, 12: 15700, 13: 22200, 14: 30300, 15: 33600, 18: 4900, 19: 28700, 20: 4100, 24: 10000, 25: 2000, 26: 5000, 27: 1360, 28: 17900, 30: 27100, 34: 1500, 36: 4340, 38: 3480, 39: 1010, 40: 510, 41: 2300, 43: 1344, 44: 577, 46: 4920, 47: 1600, 48: 2500, 50: 2900, 53: 58000, 55: 17600, 56: 32900, 57: 2570, 62: 21500, 67: 2700, 68: 33300, 69: 29700, 70: 29300, 71: 13000, 72: 54600, 75: 67500, 76: 2500, 78: 1350, 79: 42000, 80: 32600, 92: 26700, 93: 3380, 97: 2030, 103: 8500, 107: 20900}
MESSIER_BG = {13: "globular", 20: "trifid", 24: "core", 27: "dumbbell", 43: "orion", 57: "ring", 76: "dumbbell", 97: "helix", 78: "pleiades"}
MESSIER_KIND = dict(gc=("Globular cluster", "K2III", "globular"), oc=("Open cluster", "B8V", "cluster"), sfr=("Emission nebula", "O7V", "orion"), rn=("Reflection nebula", "B2V", "pleiades"), pn=("Planetary nebula", "DO", "helix"), pos=("Star cloud", "A0V", "milkyway"))
# Background and description for objects that are already in the lists above or in HYG
SCENE = {
    "Orion Nebula": ("orion", "Nearest large stellar nursery"), "Vela Pulsar": ("veil", "Pulsar in the Vela remnant, 11 turns a second"), "Carina Nebula": ("carina", "One of the largest emission nebulae of the Milky Way"),
    "Crab Pulsar": ("crab", "Messier 1, the Crab Nebula: remnant of the supernova of 1054, 30 turns a second"), "Cygnus X-1": ("milkyway", "Black hole of 21 solar masses that feeds on a blue supergiant"),
    "Cassiopeia A": ("remnant", "Supernova remnant about 350 years old with a quiet neutron star"), "Eagle Nebula": ("pillars", PILLARS), "Omega Nebula": ("omega", "Emission nebula, also called the Swan"), "Lagoon Nebula": ("lagoon", "Emission nebula"),
    "Webb's Cross": ("cluster", "Open cluster"), "Messier 23": ("cluster", "Open cluster"), "W28": ("remnant", "Supernova remnant"), "NGC 6544": ("globular", "Globular cluster"), "Messier 22": ("globular", "Globular cluster"),
    "NGC 6553": ("globular", "Globular cluster"), "Terzan 5": ("globular", "Globular cluster with 49 known pulsars"), "V4641 Sagittarii": ("core", "Black hole of 6.4 solar masses with a blue companion"),
    "Baade's Window": ("core", "Clear view through the dust towards the core"), "NGC 6871": ("cluster", "Open cluster"), "Messier 29": ("cluster", "Open cluster"), "Messier 35": ("cluster", "Open cluster"), "Messier 37": ("cluster", "Open cluster"),
    "Messier 52": ("cluster", "Open cluster"), "Caroline's Rose": ("cluster", "Open cluster"), "NGC 3532": ("cluster", "Open cluster"), "NGC 3496": ("cluster", "Open cluster"), "Messier 6": ("cluster", "Open cluster"), "NGC 3114": ("cluster", "Open cluster"),
    "NGC 3590": ("cluster", "Open cluster"), "Pearl Cluster": ("cluster", "Open cluster"), "Sagittarius A*": ("core", "Supermassive black hole of 4.3 million solar masses at the heart of the Milky Way"),
    **{n: ("pleiades", "In the Pleiades, Messier 45") for n in ("Alcyone", "Electra", "Maia", "Merope", "Taygeta", "Pleione", "Atlas", "Celaeno")},
}


def galactic(ra, dec):
    a, d, ap, dp = map(math.radians, (ra, dec, 192.85948, 27.12825))
    b = math.asin(math.sin(d) * math.sin(dp) + math.cos(d) * math.cos(dp) * math.cos(a - ap))
    y, x = math.cos(d) * math.sin(a - ap), math.sin(d) * math.cos(dp) - math.cos(d) * math.sin(dp) * math.cos(a - ap)
    return (122.93192 - math.degrees(math.atan2(y, x))) % 360, math.degrees(b)


def equatorial(l, b):
    l, b, ap, dp = math.radians(122.93192 - l), math.radians(b), math.radians(192.85948), math.radians(27.12825)
    d = math.asin(math.sin(b) * math.sin(dp) + math.cos(b) * math.cos(dp) * math.cos(l))
    a = ap + math.atan2(math.cos(b) * math.sin(l), math.sin(b) * math.cos(dp) - math.cos(b) * math.sin(dp) * math.cos(l))
    return math.degrees(a) % 360, math.degrees(d)


def radius(ly):
    return ly if ly <= KNEE else KNEE * (1 + math.log(ly / KNEE))


def letter(spect):
    s = spect.strip()
    code = dict(BH="X", SMBH="S", NS="N", PSR="P", MGR="T", QS="Q").get(s)
    if code:
        return code
    if s[:1] == "D":
        return "D"
    s = s.lstrip("sdg")
    c = s[:1].upper()
    return {"C": "M", "S": "M", "N": "M", "R": "M", "T": "L", "Y": "L"}.get(c, c if c in "OBAFGKMLW" and c else "M")


def giant(spect, absmag):
    return int(letter(spect) in "GKMFAB" and (absmag < 1.5 if letter(spect) in "GKM" else absmag < -2.5))


gen = {f["id"][:3]: (f["properties"]["gen"], f["properties"]["name"]) for f in json.load(open(DATA / "constellations.json"))["features"]}
rows, sky = [], []
for r in csv.DictReader(open(DATA / "hyg.csv")):
    ly = float(r["dist"]) * LY
    # HIP 82724 and 82725 are a known bad Hipparcos solution, not neighbours of the Sun
    if r["id"] == "0" or r["hip"] in ("82724", "82725") or not 0 < ly < 20000 or r["con"] not in gen:
        continue
    if float(r["mag"]) < 6.5:
        sky.append((float(r["ra"]) * 15, float(r["dec"]), r["con"]))
    g = gen[r["con"]][0]
    bayer = r["bayer"].split("-")
    greek = GREEK.get(bayer[0], "") + (bayer[1] if len(bayer) > 1 else "") if r["bayer"] else ""
    des = f"{greek} {g}" if greek else f"{r['flam']} {g}" if r["flam"] else ""
    gl = r["gl"].strip()
    glname = ("Gliese " + gl.split(" ", 1)[1].strip()) if " " in gl else ""
    hip = int(r["hip"] or 0)
    name = SYSTEM.get(hip) or GLIESE.get(gl) or r["proper"] or des or glname or (f"HIP {hip}" if hip else "")
    if not name:
        continue
    ra, dec = float(r["ra"]) * 15, float(r["dec"])
    rows.append(dict(name=name, proper=r["proper"], des=des or glname or f"HIP {hip}", con=r["con"], ra=ra, dec=dec, l=galactic(ra, dec)[0], ly=ly, spect=r["spect"], mag=float(r["mag"]), abs=float(r["absmag"]), hip=hip, greek=bool(greek),
                     p=(float(r["x"]) * LY, float(r["y"]) * LY, float(r["z"]) * LY), mates=[]))
def unit(ra, dec):
    a, d = math.radians(ra), math.radians(dec)
    return math.cos(d) * math.cos(a), math.cos(d) * math.sin(a), math.sin(d)
sky = [(unit(a, d), c) for a, d, c in sky]
def region(ra, dec):
    p = unit(ra, dec)
    return max(sky, key=lambda s: sum(a * b for a, b in zip(s[0], p)))[1]
scene = dict(SCENE)
for n, des, l, b, ly, sp, mag, bg, note in OBJECTS:
    scene[n] = (bg, note)
    EXTRA.append((n, des, region(*equatorial(l, b)), l, b, ly, sp, mag))
for f in json.load(open(DATA / "messier.json"))["features"]:
    k = int(f["id"][1:])
    if k in MESSIER:
        p, (ra, dec) = f["properties"], f["geometry"]["coordinates"]
        kind, sp, bg = MESSIER_KIND[p["type"]]
        n = p["alt"].replace("\u00b4", "'").replace("Great Hercules Cluster", "Hercules Cluster") if p["alt"] not in ("", "Milky Way patch") else f"Messier {k}"
        note = {24: "Star cloud of the Sagittarius Arm", 40: "Two stars that Charles Messier took for a nebula", 43: "Part of the Orion Nebula"}.get(k, kind)
        scene[n] = (MESSIER_BG.get(k, bg), note)
        EXTRA.append((n, f"Messier {k}" if n != f"Messier {k}" else p["desig"] or "Star cloud", region(ra, dec), *galactic(ra % 360, dec), MESSIER[k], sp, float(p["mag"])))
rows = [r for r in rows if r["name"] not in {e[0] for e in EXTRA}]
for n, des, con, l, b, ly, sp, mag in EXTRA:
    ra, dec = equatorial(l, b)
    q = [ly * math.cos(math.radians(dec)) * math.cos(math.radians(ra)), ly * math.cos(math.radians(dec)) * math.sin(math.radians(ra)), ly * math.sin(math.radians(dec))]
    rows.append(dict(name=n, proper=n, des=des, con=con, ra=ra, dec=dec, l=l, ly=ly, spect=sp, mag=mag, abs=5.0, hip=-1, greek=False, p=q, mates=[]))

for r in rows:
    r["spect"] = {"Struve 2398": "M3V"}.get(r["name"], r["spect"])
near = [r for r in rows if r["ly"] <= 21]
keep = near + [r for r in rows if r["ly"] > 21 and (r["hip"] == -1 or r["hip"] in SYSTEM or (r["proper"] and r["mag"] < 6.6) or (r["greek"] and r["mag"] < 4.05))]
# Every constellation keeps at least its six brightest designated stars
for c in gen:
    have = [r for r in keep if r["con"] == c]
    more = sorted((r for r in rows if r["con"] == c and r not in have and r["greek"]), key=lambda r: r["mag"])
    keep += more[:max(0, 6 - len(have))]
# Real designated stars that bridge the gaps, so that a short-range ship can follow every constellation outward
HOP = 13.0
def place(r):
    a, rad = math.radians(r["l"]), radius(r["ly"])
    r["x"], r["y"] = -math.sin(a) * rad, -math.cos(a) * rad
def flood(pts, start, hop):
    todo = list(start)
    came = {i: None for i in todo}
    for i in todo:
        for j in range(len(pts)):
            if j not in came and math.dist(pts[i], pts[j]) <= hop:
                came[j] = i
                todo.append(j)
    return came
for r in rows:
    place(r)
chosen = {id(r) for r in keep}
pool = [r for r in rows if id(r) not in chosen and r["des"][:3] not in ("HIP", "Gli") and 21 < r["ly"] < 6000 and r["mag"] < 6.5]
while True:
    pts = [(0, 0)] + [(r["x"], r["y"]) for r in keep]
    reached = flood(pts, [0], HOP)
    lost = {i for i in range(len(pts)) if i not in reached and keep[i - 1]["ly"] < 3000}
    if not lost:
        break
    every = pts + [(r["x"], r["y"]) for r in pool]
    came = flood(every, reached, HOP)
    ends = [i for i in came if i in lost]
    if not ends:
        print("no bridge for", [keep[i - 1]["name"] for i in lost]); break
    i, add = came[ends[0]], []
    while i is not None:
        if i >= len(pts):
            add.append(pool[i - len(pts)])
        i = came[i]
    keep += add
    pool = [r for r in pool if all(r is not a for a in add)]
# Members of one multiple star become one system
keep.sort(key=lambda r: (r["name"] not in SYSTEM.values(), r["mag"]))
def same(s, r):
    apart = math.hypot((s["ra"] - r["ra"]) * math.cos(math.radians(r["dec"])), s["dec"] - r["dec"])
    return apart < 3 and math.dist(s["p"], r["p"]) < (0.35 if r["ly"] < 25 else 0.12) + r["ly"] * 1e-4 or apart < 0.06 and abs(s["ly"] - r["ly"]) < 0.12 * r["ly"]
systems = []
for r in keep:
    host = next((s for s in systems if same(s, r)), None)
    host["mates"].append(r) if host else systems.append(r)
# Stars that share a line of sight are eased apart so that every one can be tapped
for _ in range(300):
    moved = 0
    for i, a in enumerate(systems):
        for b in systems[i + 1:]:
            dx, dy = b["x"] - a["x"], b["y"] - a["y"]
            d = math.hypot(dx, dy)
            if d < 1.7:
                ux, uy = (dx / d, dy / d) if d > 1e-6 else (1.0, 0.0)
                push = (1.75 - d) / 2
                a["x"] -= ux * push; a["y"] -= uy * push; b["x"] += ux * push; b["y"] += uy * push
                moved += 1
    if not moved:
        break
out = ["# Derived from the HYG Database v4.1 by David Nash (astronexus), CC BY-SA 4.0; this file is under the same licence.",
       "# name|designation|constellation|x|y|light years|class|giant|spectral type|magnitude|ra|dec|companions (name:class,...)|background|description"]
names = set()
for s in sorted(systems, key=lambda s: s["ly"]):
    if s["name"] in names:
        s["name"] = s["des"] if s["des"] not in names else f"{s['name']} B"
    names.add(s["name"])
    mates = ",".join(f"{m['proper'] or s['name'] + ' ' + 'BCD'[k]}:{letter(m['spect'])}" for k, m in enumerate(s["mates"][:3]))
    out.append("|".join([s["name"], s["des"], s["con"], f"{s['x']:.2f}", f"{s['y']:.2f}", f"{s['ly']:.2f}" if s["ly"] < 100 else f"{s['ly']:.0f}", letter(s["spect"]), str(giant(s["spect"], s["abs"])), s["spect"] or "M", f"{s['mag']:.2f}", f"{s['ra']:.3f}", f"{s['dec']:.3f}", mates, *scene.get(s["name"], ("", ""))]))
(ROOT / "assets/stars.txt").write_text("\n".join(out) + "\n")

figs = ["# Constellation figures from d3-celestial, (c) 2015 Olaf Frohn, BSD-3-Clause. id|name|ra,dec ra,dec;ra,dec ..."]
shapes = {}
for f in json.load(open(DATA / "constellations.lines.json"))["features"]:
    # Serpens comes in two halves, which belong to one constellation
    shapes.setdefault(f["id"][:3], []).extend(f["geometry"]["coordinates"])
for i, parts in shapes.items():
    figs.append("|".join([i, "Serpens" if i == "Ser" else gen[i][1], ";".join(" ".join(f"{p[0]:.1f},{p[1]:.1f}" for p in part) for part in parts)]))
(ROOT / "assets/figures.txt").write_text("\n".join(figs) + "\n")

pts = [(0, 0)] + [(s["x"], s["y"]) for s in systems]
lost = [n for n in scene if n not in names]
print("scenes without a system:", lost)
print(len(systems), "systems,", len({s["con"] for s in systems}), "constellations,", sum(bool(s["mates"]) for s in systems), "multiple")
for hop in (13, 17, 24, 30):
    seen = flood(pts, [0], hop)
    print(hop, len(seen), [systems[i - 1]["name"] for i in range(len(pts)) if i not in seen][:12])
