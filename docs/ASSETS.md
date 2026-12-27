# Orbix asset spec

Orbix is a top-down 2D space sim (Rust + macroquad) for phones with 3 to 12 GB RAM. World view: ships 30 to 140 px on screen, planets up to about 1500 px. Mood: grounded, realistic hard sci-fi, painterly detail, dark space, teal (#61E0D6) and amber (#FFB552) accents in the HUD. Original designs only: nothing copied from Elite Dangerous or any other franchise, no logos, no downloaded pictures, no NASA images.

Shared rules
- Everything is drawn by Python scripts with **pycairo** (`import cairo`, system python3). numpy may generate noise/normal maps that are composited on Cairo surfaces. Shapes, gradients, panel lines, craters etc. are Cairo.
- Deterministic (fixed seeds), re-runnable, supersampled at least 2x then reduced. One script should finish in about a minute; split into parts and run them in parallel (max 2 processes, the machine has 4 cores, 8 GB RAM and other jobs).
- PNG, 8-bit sRGB, straight alpha. Transparent margin of at least 2 px. No text in pictures.
- Heavy renders go through `./scripts/queue.sh`. Do not run cargo, do not edit `src/`, do not commit. Never use `rm -rf` with variables; overwrite files instead.
- Look at your own output (contact sheet on dark background, plus a view at in-game size) and iterate until it is genuinely good.

## A. Craft (0.1; its ships and stations are superseded by D and E, icons and small objects are still used): scripts in `tools/craft/`, output in `assets/src/craft/`

Nose/top points UP. Light comes from the upper left, soft. Centre of the canvas = centre of rotation.

| File | Size | Content |
|---|---|---|
| ship_sparrow.png | 256 | small multirole starter wedge, white/grey with orange accents |
| ship_mule.png | 256 | blocky hauler with visible cargo pods |
| ship_kestrel.png | 256 | fast police/fighter craft, white and blue |
| ship_fang.png | 256 | pirate raider, dark red, asymmetrical repairs allowed |
| ship_heron.png | 256 | large elegant long-range explorer, white and teal |
| station_ring.png | 512 | big rotating wheel habitat with central docking port |
| station_cylinder.png | 512 | large trade port seen along its axis, different silhouette from the wheel |
| station_outpost.png | 512 | small modular truss outpost with solar arrays, ISS-like realism |
| station_refinery.png | 512 | industrial refinery/mining platform, tanks and pipes |
| cargo.png, beacon.png, satellite.png, wreck.png | 128 | cargo canister, nav beacon, satellite, broken hull piece |

The hull must fill the canvas as far as the 2 px margin on its longest axis. Stations have a clearly readable docking port at the exact centre (radius about 6% of canvas). Also write `assets/src/craft/engines.json`: per ship a list of `[x, y, width]` nozzle centres in units where the canvas spans -1..1 (y down), both sides listed.

HUD and menu icons, `icon_<name>.png`, 96 px, pure white with alpha, one consistent line/solid style readable at 20 px: fire, boost, target, cruise, jump, drop, assist, dock, map, system, close, fuel, cargo, shield, hull, heat, laser, engine, credits, danger, market, services, shipyard, undock, star, planet, moon, station, music, food, hydrogen, ore, minerals, metals, machinery, medicine, computers.

App icon: `app_back.png` and `app_front.png` (432, Android adaptive: important content inside the central 264 px circle) and `app_legacy.png` (192, rounded).

## B. Sky (agent 2): scripts in `tools/sky/`, output in `assets/src/sky/`

Planet maps are **unlit** full discs: no day/night shading, no atmosphere, only the surface as seen in full light, gentle limb foreshortening (features compress toward the edge like a real sphere), north up. Disc centred, radius exactly 0.96 of half the canvas, transparent outside. The game adds shading separately so the lit side can face the star.

- 512 px, real Solar System, recognisable to an astronomer: `mercury venus earth moon mars jupiter io europa ganymede callisto saturn titan uranus neptune triton pluto ceres`. Venus shows clouds, Earth recognisable continents and clouds, Mars polar cap, Valles Marineris and dark albedo regions, Jupiter belts and Great Red Spot, Io volcanic spots, Europa lineae.
- 512 px, generic exoplanets: `rock1 rock2 rock3 desert1 desert2 lava1 lava2 ice1 ice2 ocean1 terra1 terra2 terra3 gas1 gas2 gas3 gas4 hotjup1 minnep1 minnep2` (alien continents, not Earth copies).
- `ring_saturn ring_uranus ring_dust ring_ice`, 512 px: ring systems seen exactly face-on (circles), transparent centre, outer edge at 0.98 of half canvas. Inner edge: Saturn 0.53 (D/C/B rings, Cassini and Encke gaps), others about 0.6. The game squashes them.
- `shade.png` 512: black with alpha = night side for a disc of radius 0.96 lit from +x (right): alpha 0 on the day side, soft realistic terminator, about 0.96 on the night side, zero outside the disc (antialiased edge).
- `air.png` 512: white with alpha = thin atmospheric scattering rim, peak at radius 0.80 of half canvas (this is where the game puts the planet edge), fading both inward and outward to 0 before the canvas edge, stronger on the +x side. Tinted by the game.
- Stars, 512, opaque photosphere disc radius 0.96 with granulation, spots, limb darkening: `star_o star_b star_a star_f star_g star_k star_m star_l` (L = brown dwarf, faint bands) and `star_d` (white dwarf). Realistic perceptual colours (O/B blue-white ... M orange-red), not saturated cartoon colours.
- `corona.png` 512 white with alpha: radial streamers/glow outside a disc of radius 0.40, fading to 0 at the edge; tinted by the game.
- Glowing objects, 1024 x 1024, added as light on black: `hole_stellar`, `hole_super` (shadow radius 1/3 of the half width), `pulsar` (beams along x, star radius 0.115), `magnetar` (0.15), `quark` (0.125), `wr_wind`. Script `tools/sky/exotic.py`.
- Nebula and cluster backgrounds, 1024 x 1024 opaque, same brightness rule as below, script `tools/sky/nebulae.py`: `bg_` + `pillars`, `crab`, `ring`, `helix`, `dumbbell`, `catseye`, `butterfly`, `homunculus`, `rosette`, `trifid`, `lagoon`, `omega`, `horsehead`, `remnant`, `wolf`, `pleiades`, `globular`, `cluster`. `tools/catalog.py` decides which system shows which one.
- `blackhole.png` 512: event horizon, lensed accretion disk, photon ring. `neutron.png` 512: pulsar with magnetic beams.
- `asteroid1..6.png` 128 (irregular, light from upper left), `comet.png` 512 (nucleus at centre, tails toward -x).
- Backgrounds, 1024 x 1024 opaque, dark enough that white HUD text stays readable (mean luminance under 14%), tile not needed: `bg_milkyway` (dust lanes, dense star haze), `bg_orion` (red/teal emission nebula), `bg_carina` (warm pillars), `bg_veil` (blue filaments), `bg_dark` (nearly empty deep space), `bg_core` (dense golden galactic centre).
- `galaxy_top.png` 1024 opaque: the Milky Way seen face-on from the north galactic pole. Barred spiral with correct structure: Galactic Centre at the exact centre, bar about 28 degrees from the Sun line, arms Norma, Scutum-Centaurus, Sagittarius-Carina, Orion Spur, Perseus, Outer. Canvas spans 100,000 ly. The Sun is 26,700 ly straight BELOW the centre and the galactic longitude 90 direction (Cygnus) is to the LEFT as seen from the Sun; the galaxy rotates clockwise, arms trail. No labels, no Sun marker.

## C. Music (agent 3): scripts in `tools/music/`, output in `assets/music/`

Host: a Python virtual environment with `pedalboard`, running the Linux VST3 `/usr/lib/vst3/Surge XT.vst3` (needs `xvfb-run -a`). Verified working. Factory patches: `/usr/share/surge-xt/patches_factory` and `patches_3rdparty`.

Organic synthesis: breathing pads, bowed/blown/plucked physical-model timbres, slow filter and pitch drift, humanised timing and velocity, soft tape-like saturation. Not chiptune, not EDM. Original compositions.

| File | Length | Mood | Where |
|---|---|---|---|
| title.ogg | 80 to 110 s | wonder, wide, memorable motif | title screen |
| cruise.ogg | 110 to 150 s | drifting, solitary, slow evolution | flight and supercruise |
| station.ogg | 80 to 110 s | warm, human, gentle pulse | docked |
| combat.ogg | 60 to 90 s | tense, organic percussion, driving but not harsh | hostile nearby |

The four tracks share one motif and related keys so they can crossfade. Each loops seamlessly (render the tail and wrap it onto the start; verify the seam). OGG Vorbis, 44.1 kHz stereo, about 96 to 112 kbps, integrated loudness -18 LUFS +-1, true peak under -1.5 dBTP, no clipping, no DC offset, must also work on phone speakers (little important content below 120 Hz, mono compatible).

## D. Fleet (0.3): scripts in `tools/fleet/`, output in `assets/src/fleet/`

Ten classes for three factions, `<class>_<human|augmented|synthetic>.png`. Canvas 256 (drone, fighter, sloop), 512 (freighter, frigate, destroyer) or 1024 (cruiser and larger). Nose up, light from the upper left, true relative detail: big ships carry pictures of small ones, so the build order matters. `turret_<beam|cannon|railgun|missile|plasma>.png` turn on the mounts. `fleet.json` holds width, engines `[x, y, width]` and mounts `[x, y]` in units where the canvas spans -1..1. Lengths are in `kinds.rs` and must agree with `LENGTH` in `forge.py`.

## E. Ports (0.3): scripts in `tools/ports/`, output in `assets/src/ports/`

`port_<ring|cylinder|outpost|refinery>_<faction>.png`, 1024, docking port at the exact centre. Icons of 96 px, white with alpha: goods, modules (`icon_mod_*`), interface. `yard`, `gate` and `derelict` are drawn but not used by the game yet.

## F. Ground (0.3): scripts in `tools/ground/`, output in `assets/src/ground/`

- 16 soils, `soil_<name>` with `height_<name>`: they tile exactly, and the shader blends them by height.
- Things on the ground, each with a `_shadow` picture: rocks, craters, crystals, vents, plants, wrecks, ruins, camp, mine, lab, landers, rover, suit.
- Weather: `fog`, `cloud`, `flakes`, `water`, `shore`.
- Look: seen from above at dusk, dark and mysterious, but readable on a phone in daylight.

## G. People (0.3): scripts in `tools/people/`, output in `assets/src/people/` and `assets/people.png`

Parts of 320 x 320 frames that hold light and masks, not colours; the channels are described in `tools/people/build.py`. `src/portrait.rs` mixes and colours them on the processor. All parts share one pose and one light, so every head, eye, nose, mouth and hair fits with the others.

## H. Decks (0.4): scripts in `tools/deck/`, output in `assets/src/deck/` and `assets/src/hangar/`

- `floor_<human|augmented|synthetic|hangar|lounge>` and `wall`: 512, tile exactly, one picture covers 8 m.
- Furniture from above with a `_shadow` picture each. The width in metres is in `METRES` in `tools/pack.py`, half sizes for walking in `deck.rs`. People `<faction><1..4>_<0|1|3>`: standing and two steps; number 4 is the commander.
- Whole ships beside which the pilot stands: 1024 px, drone to destroyer drawn again by `tools/fleet/large.py`, the rest from `assets/src/fleet/`. Packed as `assets/hull/<name>.jpg` (colours over black) and `<name>_shape.jpg` (alpha).

## I. Voyages and regions (0.5)

- `tools/deck/gear.py`: machines for the rooms of ships, weapons in the hand (`arm_*`, 1.6 m of canvas) and armour over a person (`wear_*`, 2.4 m). `pack.py` puts the last two into `things.png` as well, for fights outside.
- `tools/ground/town.py`: hover bike, crawler, skiff, twelve buildings and the gate of a land station. The buildings go into a sheet of their own, `assets/town.png` (four in a row, room for four more). They may turn up to 45 degrees, so their shadows are drawn from the buildings themselves. When a building changes, change its walls in `land.rs` (`walls`) too.
- `tools/deck/folk.py`: people from above, standing, walking, sitting, talking, working and lying down.
- `tools/earth.py`: `assets/earth.png`, 1024 x 512, equirectangular, from Natural Earth 1:110m land (public domain).
- `tools/music/cues.py`: `chime.ogg` for arrivals, `alarm.ogg` for trouble. Android plays them with SoundPool; the desktop build is silent.
- `things.png` is full. New things there need smaller sizes or a second sheet.

## J. Cities and industry (0.7)

- `tools/city/city.py`: cars, truck, bus, flying cars, delivery robot, kiosk, planter, sign, charger, and the parts of machines (belts, presses, bases and links of robot arms, furnace, vat, column, hydroponic racks). Packed into `assets/city.png`. Vehicles look up; machines have their front at the bottom.
- `tools/ground/solids.py`: measures which discs of a picture on the ground are solid, for `SOLID` in `src/soil.rs`.
- Streets, crossings, lights and moving parts are drawn by the game (`src/streets.rs`, `src/machines.rs`).

After any change: `python3 tools/pack.py`.
