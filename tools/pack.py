#!/usr/bin/env python3
"""Turns the drawn pictures in assets/src into what the game embeds:

assets/atlas.png (2048 x 2048, one draw call for almost everything), assets/icons.png, assets/things.png, assets/deck.png, assets/city.png, assets/sky, assets/ground,
assets/deck, src/atlas.rs, src/sky.rs, src/soil.rs, src/decks.rs
"""
import json, math, subprocess, sys
from pathlib import Path
import cairo
import numpy as np

ROOT = Path(__file__).resolve().parent.parent
CRAFT, SKY, OUT = ROOT / "assets/src/craft", ROOT / "assets/src/sky", ROOT / "assets/sky"
OUT.mkdir(exist_ok=True)
FLEET, PORTS, GROUND = ROOT / "assets/src/fleet", ROOT / "assets/src/ports", ROOT / "assets/src/ground"
HULLS = ["drone", "fighter", "sloop", "freighter", "frigate", "destroyer", "cruiser", "battleship", "capital", "titan"]
FACTIONS = ["human", "augmented", "synthetic"]

# Rows of the atlas: y, x, then (name, size). The first 256 rows on the left are kept free for glows painted by art.rs.
rows = [
    (0, 640, [("shade", 256), ("air", 256), ("corona", 256), ("comet", 256)]),
    (1024, 0, [("ring_saturn", 512), ("ring_uranus", 512), ("ring_dust", 512), ("ring_ice", 512)]),
    (1536, 0, [("neutron", 512)]),
    (1536, 512, [("cargo", 128), ("beacon", 128), ("satellite", 128), ("wreck", 128)]),
    (1664, 512, [("asteroid1", 128), ("asteroid2", 128), ("asteroid3", 128), ("asteroid4", 128)]),
    (1792, 512, [("asteroid5", 128), ("asteroid6", 128)]),
]
# What is left for ships and turrets: x, y, width, height of each shelf
shelves = [[0, 256, 2048, 512], [0, 768, 2048, 256], [1024, 1536, 1024, 256], [1024, 1792, 1024, 256], [1664, 0, 384, 256], [512, 1920, 512, 128]]


def load(name):
    for d in (CRAFT, SKY, FLEET, PORTS, GROUND):
        if (d / f"{name}.png").exists():
            return cairo.ImageSurface.create_from_png(str(d / f"{name}.png"))
    return None


def pixels(path):
    s = cairo.ImageSurface.create_from_png(str(path))
    t = cairo.ImageSurface(cairo.FORMAT_ARGB32, s.get_width(), s.get_height())
    c = cairo.Context(t)
    c.set_source_surface(s)
    c.paint()
    t.flush()
    return np.ndarray((t.get_height(), t.get_width(), 4), np.uint8, t.get_data(), strides=(t.get_stride(), 4, 1)).astype(np.float32)[:, :, :4].copy()


def paint(ctx, src, x, y, size):
    # Reduced in halves, so that thin details do not flicker away
    while src.get_width() >= size * 2:
        half = cairo.ImageSurface(cairo.FORMAT_ARGB32, src.get_width() // 2, src.get_height() // 2)
        c = cairo.Context(half)
        c.scale(0.5, 0.5)
        c.set_source_surface(src)
        c.get_source().set_filter(cairo.FILTER_BILINEAR)
        c.paint()
        src = half
    ctx.save()
    ctx.translate(x, y)
    ctx.scale(size / src.get_width(), size / src.get_height())
    ctx.set_source_surface(src)
    ctx.get_source().set_filter(cairo.FILTER_BEST)
    ctx.rectangle(0, 0, src.get_width(), src.get_height())
    ctx.fill()
    ctx.restore()


atlas = cairo.ImageSurface(cairo.FORMAT_ARGB32, 2048, 2048)
ctx, cells = cairo.Context(atlas), []
for y, x, row in rows:
    for name, size in row:
        src = load(name)
        if src:
            paint(ctx, src, x, y, size)
            cells.append((name, x, y, size, size))
        else:
            print("missing", name)
        x += size

# Ships are long: only their own width is kept
data = json.load(open(FLEET / "fleet.json")) if (FLEET / "fleet.json").exists() else {}
jobs = [(f"{h}_{f}", 512 if h in HULLS[8:] else 480 if h == "battleship" else 256, data.get(f"{h}_{f}", {}).get("width", 1.0)) for h in HULLS for f in FACTIONS]
jobs += [(p.stem, 128, 1.0) for p in sorted(FLEET.glob("turret*.png"))]
for name, size, width in sorted(jobs, key=lambda j: (-j[1], -j[2])):
    src = load(name)
    if not src:
        print("missing", name)
        continue
    w = min(size, 2 * math.ceil(width * size * 0.5 + 3))
    shelf = next((s for s in shelves if s[2] >= w and s[3] >= size), None)
    if not shelf:
        raise SystemExit(f"no room for {name}")
    x, y = shelf[0], shelf[1]
    ctx.save()
    ctx.rectangle(x, y, w, size)
    ctx.clip()
    paint(ctx, src, x - (size - w) / 2, y, size)
    ctx.restore()
    cells.append((name, x, y, w, size))
    shelf[0] += w
    shelf[2] -= w
atlas.write_to_png(str(ROOT / "assets/atlas.png"))

icons = sorted({p.stem[5:] for d in (CRAFT, PORTS) for p in d.glob("icon_*.png")})
sheet = cairo.ImageSurface(cairo.FORMAT_ARGB32, 1024, 512)
ctx = cairo.Context(sheet)
if len(icons) > 128:
    raise SystemExit("too many icons")
for i, n in enumerate(icons):
    # New drawings win over old ones of the same name
    src = cairo.ImageSurface.create_from_png(str(next(p for p in (PORTS / f"icon_{n}.png", CRAFT / f"icon_{n}.png") if p.exists())))
    paint(ctx, src, i % 16 * 64 + 1, i // 16 * 64 + 1, 62)
sheet.write_to_png(str(ROOT / "assets/icons.png"))

# Everything that lies on the ground, on shelves in one sheet
sheet = cairo.ImageSurface(cairo.FORMAT_ARGB32, 2048, 2048)
ctx, things, lines = cairo.Context(sheet), [], []
flat = ("soil_", "height_", "fog", "cloud", "flakes", "water", "shore")
found, houses = [], []
for p in sorted(GROUND.glob("*.png")):
    if not p.stem.startswith(flat):
        shadow = p.stem.endswith("_shadow")
        # Flat things throw no shadow, and what turns uses its own shape instead
        if shadow and p.stem.startswith(("crater", "vent", "rover", "suit", "drone", "bike", "crawler", "skiff")):
            continue
        src = cairo.ImageSurface.create_from_png(str(p))
        n = src.get_width()
        if p.stem.startswith("house"):
            # Only the block itself with a narrow rim
            m = round(n * 0.68)
            cut = cairo.ImageSurface(cairo.FORMAT_ARGB32, m, m)
            c = cairo.Context(cut)
            c.set_source_surface(src, (m - n) // 2, (m - n) // 2)
            c.paint()
            src = cut
        size = 290 if n >= 512 else 192 if p.stem.startswith(("rock", "crystal", "flora", "pod", "debris")) else min(n, 256)
        if p.stem.startswith("house"):
            houses.append((p.stem, src))
            continue
        found.append((size // 2 if shadow else size, p.stem, src))
# What people carry and wear is also seen outside
for p in sorted((ROOT / "assets/src/deck").glob("*.png")):
    if p.stem.startswith(("arm_", "wear_")) and not p.stem.endswith("_shadow"):
        found.append((64 if p.stem.startswith("arm_") else 96, p.stem, cairo.ImageSurface.create_from_png(str(p))))
x = y = high = 0
for size, name, src in sorted(found, key=lambda f: (-f[0], f[1])):
    if x + size > 2048:
        x, y, high = 0, y + high, 0
    if y + size > 2048:
        raise SystemExit("things.png is full")
    paint(ctx, src, x + 1, y + 1, size - 2)
    things.append((name, x + 1, y + 1, size - 2))
    x, high = x + size, max(high, size)
sheet.write_to_png(str(ROOT / "assets/things.png"))
# Buildings have a sheet of their own: four in a row. Their shadows are drawn from the buildings themselves, as those may turn
houses = [h for h in houses if not h[0].endswith("_shadow")]
sheet = cairo.ImageSurface(cairo.FORMAT_ARGB32, 1024, 1024)
ctx, homes = cairo.Context(sheet), []
if len(houses) > 16:
    raise SystemExit("town.png is full")
for i, (name, src) in enumerate(sorted(houses)):
    paint(ctx, src, i % 4 * 256 + 1, i // 4 * 256 + 1, 254)
    homes.append((name, i % 4 * 256 + 1, i // 4 * 256 + 1, 254))
sheet.write_to_png(str(ROOT / "assets/town.png"))
SOIL = ROOT / "assets/ground"
SOIL.mkdir(exist_ok=True)
soils = []
for p in sorted(GROUND.glob("*.png")):
    if p.stem.startswith(("soil_", "height_")):
        size, out = ("1024x1024", "85") if p.stem.startswith("soil_") else ("512x512", "88"), SOIL / f"{p.stem}.jpg"
        if not out.exists() or out.stat().st_mtime < p.stat().st_mtime:
            subprocess.run(["convert", str(p), "-background", "black", "-flatten", "-resize", size[0], "-quality", size[1], str(out)], check=True)
        soils.append((p.stem, f"ground/{p.stem}.jpg"))
    elif p.stem.startswith(flat):
        # Mist, clouds and flakes need their transparency
        out = SOIL / f"{p.stem}.png"
        if not out.exists() or out.stat().st_mtime < p.stat().st_mtime:
            subprocess.run(["convert", str(p), "-resize", "512x512", str(out)], check=True)
        soils.append((p.stem, f"ground/{p.stem}.png"))
code = ["//! Written by tools/pack.py. Do not edit.", "", "/// Name, x, y, size within things.png.", f"pub const THINGS: [(&str, u16, u16, u16); {len(things)}] = ["]
code += [f'    ("{n}", {x}, {y}, {s}),' for n, x, y, s in sorted(things)]
code += ["];", "", "/// The same for town.png.", f"pub const HOMES: [(&str, u16, u16, u16); {len(homes)}] = ["]
code += [f'    ("{n}", {x}, {y}, {s}),' for n, x, y, s in homes]
code += ["];", "", "pub fn picture(name: &str) -> Option<&'static [u8]> {", "    Some(match name {"]
code += [f'        "{n}" => include_bytes!("../assets/{f}"),' for n, f in soils]
# Where one bumps into things
sys.path.insert(0, str(ROOT / "tools/ground"))
from solids import THINGS, discs
solid = [(n, discs(pixels(ROOT / "assets/src" / d / f"{n}.png")[:, :, 3] / 255.0)) for d, names in [("ground", THINGS), ("city", ["kiosk", "planter", "sign", "charger"])] for n in names]
code += ["        _ => return None,", "    })", "}", "", "/// Discs that one cannot walk through, by picture: x, y and radius, where the picture spans -1 to 1.", f"pub const SOLID: [(&str, &[(f32, f32, f32)]); {len(solid)}] = ["]
code += [f'    ("{n}", &[' + ", ".join(f"({x:.3f}, {y:.3f}, {r:.3f})" for x, y, r in v) + "])," for n, v in solid] + ["];"]
(ROOT / "src/soil.rs").write_text("\n".join(code) + "\n")

# Furniture and people inside stations: cut to what is drawn, but around the middle of the picture, so that it still turns there
DECK, HALL = ROOT / "assets/src/deck", ROOT / "assets/deck"
HALL.mkdir(exist_ok=True)
METRES = dict(counter=4, terminal=1.6, holotable=3.4, crate1=1.5, crate2=3, container=6.5, barrels=2.2, bench=3.6, rack=3.2, engine=4.4, sofa=2.8, table=3.2, bar=6, bed=2.6, plant1=1.6, plant2=2.4,
              desk=2.8, server=3, loader=5, pump=2.4, pillar=1.8, helm=6.5, medbed=3, reactor=7, board=3, stall=4, clamp=5,
              emitter=3, breech=3.4, scrubber=2.6, locker=2.6, core=4.4, fountain=5.4, tree=4.6, tram=8, hover=1.7, arm_sword=1.6, arm_saber=1.6, arm_pistol=1.6, arm_rifle=1.6, arm_caster=1.6)
found = []
for p in sorted(DECK.glob("*.png")):
    if p.stem.startswith(("floor_", "wall")):
        out = HALL / f"{p.stem}.jpg"
        if not out.exists() or out.stat().st_mtime < p.stat().st_mtime:
            subprocess.run(["convert", str(p), "-background", "black", "-flatten", *(["-modulate", "94,58"] if p.stem == "floor_augmented" else []), "-quality", "86", str(out)], check=True)
        continue
    src = cairo.ImageSurface.create_from_png(str(p))
    n = src.get_width()
    a = np.ndarray((n, n, 4), np.uint8, src.get_data(), strides=(src.get_stride(), 4, 1))[:, :, 3]
    shadow = p.stem.endswith("_shadow")
    ys, xs = np.nonzero(a > 3)
    w, h = (min(n, 2 * int(max(n / 2 - v.min(), v.max() + 1 - n / 2)) + 4) for v in (xs, ys))
    m = METRES.get(p.stem.removesuffix("_shadow"), 2.4)
    k = 0.5 if shadow else 1.0
    found.append((math.ceil(w * k), math.ceil(h * k), p.stem, src, n, w, h, m))
# Whole ships, large enough to stand beside: the colours over black, which is the same as multiplied by alpha, and the shape
BERTH, hulls = ROOT / "assets/hull", []
BERTH.mkdir(exist_ok=True)
large = {p.stem: p for d in (FLEET, ROOT / "assets/src/hangar") for p in sorted(d.glob("*.png")) if p.stem.split("_")[0] in HULLS}
for name, p in sorted(large.items()):
    for out, how in ((BERTH / f"{name}.jpg", ["-background", "black", "-flatten", "-quality", "84"]), (BERTH / f"{name}_shape.jpg", ["-alpha", "extract", "-resize", "512x512", "-quality", "80"])):
        if not out.exists() or out.stat().st_mtime < p.stat().st_mtime:
            subprocess.run(["convert", str(p), *how, str(out)], check=True)
        hulls.append(out)
sheet = cairo.ImageSurface(cairo.FORMAT_ARGB32, 2048, 1024)
ctx, props = cairo.Context(sheet), []
x = y = high = 0
for w, h, name, src, n, fw, fh, m in sorted(found, key=lambda f: (-f[1], f[2])):
    if x + w + 2 > 2048:
        x, y, high = 0, y + high, 0
    if y + h + 2 > 1024:
        raise SystemExit("deck.png is full")
    ctx.save()
    ctx.rectangle(x + 1, y + 1, w, h)
    ctx.clip()
    size = n * w / fw
    paint(ctx, src, x + 1 + (w - size) / 2, y + 1 + (h - size) / 2, size)
    ctx.restore()
    props.append((name, x + 1, y + 1, w, h, m * fw / n))
    x, high = x + w + 2, max(high, h + 2)
print("deck.png is used up to line", y + high)
sheet.write_to_png(str(ROOT / "assets/deck.png"))
# Streets and workshops: the same kind of sheet
CITY_M = dict(car1=5, car2=5, car3=5, car4=5, car5=5, truck=10, bus=12, flyer1=6, flyer2=6, flyer3=6, flyer4=8.5, courier=2.2, kiosk=5, planter=5, sign=7, charger=1.6,
              belt=3, armbase=2.2, arm1=2.4, arm2=2.2, claw=1.2, press=3.6, vat=4, column=3.2, furnace=4.4, hydro=4, jig=5.4, part1=0.8, part2=0.8, part3=0.8, part4=0.9, part5=0.7)
found = []
for p in sorted((ROOT / "assets/src/city").glob("*.png")):
    src = cairo.ImageSurface.create_from_png(str(p))
    n, shadow = src.get_width(), p.stem.endswith("_shadow")
    a = np.ndarray((n, n, 4), np.uint8, src.get_data(), strides=(src.get_stride(), 4, 1))[:, :, 3]
    ys, xs = np.nonzero(a > 3)
    w, h = (min(n, 2 * int(max(n / 2 - v.min(), v.max() + 1 - n / 2)) + 4) for v in (xs, ys))
    k = 0.5 if shadow else 1.0
    found.append((math.ceil(w * k), math.ceil(h * k), p.stem, src, n, w, h, CITY_M[p.stem.removesuffix("_shadow")]))
sheet = cairo.ImageSurface(cairo.FORMAT_ARGB32, 2048, 1024)
ctx, works = cairo.Context(sheet), []
x = y = high = 0
for w, h, name, src, n, fw, fh, m in sorted(found, key=lambda f: (-f[1], f[2])):
    if x + w + 2 > 2048:
        x, y, high = 0, y + high, 0
    if y + h + 2 > 1024:
        raise SystemExit("city.png is full")
    ctx.save()
    ctx.rectangle(x + 1, y + 1, w, h)
    ctx.clip()
    size = n * w / fw
    paint(ctx, src, x + 1 + (w - size) / 2, y + 1 + (h - size) / 2, size)
    ctx.restore()
    works.append((name, x + 1, y + 1, w, h, m * fw / n))
    x, high = x + w + 2, max(high, h + 2)
print("city.png is used up to line", y + high)
sheet.write_to_png(str(ROOT / "assets/city.png"))
code = ["//! Written by tools/pack.py. Do not edit.", "", "/// Name, x, y, width, height within deck.png, and width in metres.", f"pub const PROPS: [(&str, u16, u16, u16, u16, f32); {len(props)}] = ["]
code += [f'    ("{n}", {x}, {y}, {w}, {h}, {m:.3f}),' for n, x, y, w, h, m in sorted(props)]
code += ["];", "", "/// The same for city.png.", f"pub const CITY: [(&str, u16, u16, u16, u16, f32); {len(works)}] = ["]
code += [f'    ("{n}", {x}, {y}, {w}, {h}, {m:.3f}),' for n, x, y, w, h, m in sorted(works)]
code += ["];", "", "pub fn floor(name: &str) -> Option<&'static [u8]> {", "    Some(match name {"]
code += [f'        "{p.stem}" => include_bytes!("../assets/deck/{p.name}"),' for p in sorted(HALL.glob("*.jpg"))]
code += ["        _ => return None,", "    })", "}", "", "pub fn hull(name: &str) -> Option<&'static [u8]> {", "    Some(match name {"]
code += [f'        "{p.stem}" => include_bytes!("../assets/hull/{p.name}"),' for p in hulls]
(ROOT / "src/decks.rs").write_text("\n".join(code + ["        _ => return None,", "    })", "}"]) + "\n")

# Outline of every hull: how far the part around the middle line reaches to the left and to the right
ROWS, lines, wides = 64, [], []
for h in HULLS:
    for f in FACTIONS:
        src = load(f"{h}_{f}")
        n = src.get_width()
        a = np.ndarray((n, n, 4), np.uint8, src.get_data(), strides=(src.get_stride(), 4, 1))[:, :, 3] > 90
        row = []
        # And everything of it, with wings and engines, for whoever walks around it
        whole = [a[k * n // ROWS:(k + 1) * n // ROWS].mean(0) > 0.25 for k in range(ROWS)]
        wides.append("    [" + ", ".join("({:.3f}, {:.3f})".format(*((n / 2 - v[0]) / (n / 2) if len(v := np.nonzero(b)[0]) else 0, (v[-1] + 1 - n / 2) / (n / 2) if len(v) else 0)) for b in whole) + "],")
        for k in range(ROWS):
            band = a[k * n // ROWS:(k + 1) * n // ROWS].mean(0) > 0.5
            ends, gap = [], max(2, n // 90)
            for side in (band[:n // 2][::-1], band[n // 2:]):
                hit = np.nonzero(side)[0]
                far, last = 0, -1
                for x in hit:
                    if x - last > gap + (n // 24 if last < 0 else 0):
                        break
                    far = last = x + 1
                ends.append(far / (n / 2))
            row.append(ends)
        lines.append("    [" + ", ".join(f"({l:.3f}, {q:.3f})" for l, q in row) + "],")
with open(ROOT / "src/decks.rs", "a") as out:
    out.write("\n/// Outline of every hull, by class and then faction, from the bow to the stern in 64 steps: how far it reaches to the\n/// left and right of its middle line, where the picture spans -1 to 1.\npub const OUTLINES: [[(f32, f32); 64]; 30] = [\n" + "\n".join(lines) + "\n];\n")
    out.write("\n/// The same for the whole picture, with wings and engines.\npub const SPANS: [[(f32, f32); 64]; 30] = [\n" + "\n".join(wides) + "\n];\n")

code = ["//! Written by tools/pack.py. Do not edit.", "", "/// Name, x, y, width, height.", f"pub const CELLS: [(&str, u16, u16, u16, u16); {len(cells)}] = ["]
code += [f'    ("{n}", {x}, {y}, {w}, {h}),' for n, x, y, w, h in cells]
code += ["];", "", f"pub const ICONS: [&str; {len(icons)}] = [" + ", ".join(f'"{n}"' for n in icons) + "];"]
for title, key, kind, note in [("ENGINES", "engines", "(f32, f32, f32)", "Engine nozzles, by class and then faction: x, y and width, where the sprite spans -1 to 1."), ("MOUNTS", "mounts", "(f32, f32)", "Places of the turrets, in the same order.")]:
    code += ["", f"/// {note}", f"pub const {title}: [&[{kind}]; 30] = ["]
    code += ["    &[" + ", ".join("(" + ", ".join(f"{float(v):.3f}" for v in e) + ")" for e in data.get(f"{h}_{f}", {}).get(key, [])) + "]," for h in HULLS for f in FACTIONS]
    code += ["];"]
(ROOT / "src/atlas.rs").write_text("\n".join(code) + "\n")


# The galaxy map is logarithmic, so the picture of the Milky Way is bent the same way around the Sun
if (SKY / "galaxy_top.png").exists():
    top, n, half = pixels(SKY / "galaxy_top.png")[:, :, :3], 1024, 260.0
    v, u = np.mgrid[0:n, 0:n]
    x, y = (u + 0.5) / n * 2 * half - half, (v + 0.5) / n * 2 * half - half
    r = np.hypot(x, y)
    ly = np.where(r <= 30, r, 30 * np.exp(np.minimum(r / 30 - 1, 9)))
    k = ly / np.maximum(r, 1e-6)
    size = top.shape[0]
    px, py = (x * k / 100_000 + 0.5) * size - 0.5, (y * k / 100_000 + 0.5 + 0.267) * size - 0.5
    inside = (px >= 0) & (py >= 0) & (px < size - 1) & (py < size - 1)
    px, py = np.clip(px, 0, size - 1.001), np.clip(py, 0, size - 1.001)
    ix, iy = px.astype(int), py.astype(int)
    fx, fy = (px - ix)[..., None], (py - iy)[..., None]
    img = (top[iy, ix] * (1 - fx) + top[iy, ix + 1] * fx) * (1 - fy) + (top[iy + 1, ix] * (1 - fx) + top[iy + 1, ix + 1] * fx) * fy
    img *= inside[..., None] * 0.62
    bgra = np.dstack([img, np.full((n, n), 255.0)]).clip(0, 255).astype(np.uint8).copy()
    cairo.ImageSurface.create_for_data(bgra, cairo.FORMAT_ARGB32, n, n, n * 4).write_to_png(str(ROOT / "target/map.png"))

names = []
skip = {c[0] for c in cells} 
jobs = []
# Glowing objects are added as light, so they lie on black
GLOW = ("hole_stellar", "hole_super", "pulsar", "magnetar", "quark", "wr_wind")
for p in [*sorted(SKY.glob("*.png")), ROOT / "target/map.png"]:
    name = p.stem.replace("galaxy_top", "galaxy")
    if name in skip or p.stem in ("shade", "blackhole"):
        continue
    names.append(name)
    if (OUT / f"{name}.jpg").exists() and (OUT / f"{name}.jpg").stat().st_mtime > p.stat().st_mtime and name != "map":
        continue
    px = pixels(p)
    w = px[:, :, 3].sum()
    b, g, r = (px[:, :, i].sum() / max(w, 1) * 255 for i in range(3))
    # Outside the disc lies the mean colour: the JPEG then has no hard edge to smear
    jobs.append(subprocess.Popen(["convert", str(p), "-background", "black" if name in GLOW else f"rgb({r:.0f},{g:.0f},{b:.0f})", "-flatten", "-quality", "80" if name.startswith("bg") or name == "map" or name in GLOW else "87", *(["-resize", "512x512"] if name == "galaxy" else []), str(OUT / f"{name}.jpg")]))
    if len(jobs) >= 3:
        jobs.pop(0).wait()
for j in jobs:
    j.wait()
code = ["//! Written by tools/pack.py. Do not edit.", "", "pub fn jpeg(name: &str) -> Option<&'static [u8]> {", "    Some(match name {"]
code += [f'        "{n}" => include_bytes!("../assets/sky/{n}.jpg"),' for n in sorted(names)]
# Stations are cut out, so they need their transparency
for p in sorted(PORTS.glob("port_*.png")):
    out = OUT / f"{p.stem}.png"
    if not out.exists() or out.stat().st_mtime < p.stat().st_mtime:
        if subprocess.run(["convert", str(p), "-resize", "512x512", str(out)]).returncode:
            print("unreadable", p.name)
            continue
    code.append(f'        "{p.stem}" => include_bytes!("../assets/sky/{p.stem}.png"),')
(ROOT / "src/sky.rs").write_text("\n".join(code + ["        _ => return None,", "    })", "}"]) + "\n")
total = sum(f.stat().st_size for d in (OUT, SOIL) for f in d.iterdir()) + (ROOT / "assets/atlas.png").stat().st_size
print(f"{len(cells)} cells, {len(icons)} icons, {len(names)} pictures, {total / 1e6:.1f} MB")
