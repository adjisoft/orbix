# Orbix

A 2D space sim: fly, trade, fight and explore a Milky Way with real stars and constellations. Inspired by Elite Dangerous, seen from above. For Android phones with 3 GB of RAM and up.

Written in Rust with [macroquad](https://github.com/not-fl3/macroquad). The APK is built without Gradle.

**Status:** prototype 0.7.1. Feedback from phones is still thin: screenshots and videos of 0.3.0 to 0.7.0, and no "Phone test" report yet. Version 0.7.1 (people no longer gather in knots at corners) has not been tried on a phone.

**Free for noncommercial use.** The full source is public, and you may play, study, change and share it, but not sell it or use it commercially. See [Licence](#licence).

## Install

Download the APK from [Releases](https://github.com/adjisoft/orbix/releases), open it on the phone and allow the installation. It needs Android 7.0 or newer and asks for no permissions.

## Build

```bash
cargo run                       # desktop (without sound)
./scripts/check.sh              # rule tests plus screenshots without a monitor (needs xvfb)
./scripts/build-apk.sh --arm32  # test APK for 64-bit and 32-bit ARM, written to dist/
```

The APK needs a JDK, the Android SDK (platform and build tools) and the NDK. The script looks for them in `ANDROID_HOME`, or in `~/Android/Sdk`.

## The galaxy

- 994 real systems: every bright and named star of the HYG catalogue, the neighbours of Sol, every Messier object in the Milky Way, nebulae, supernova remnants, Wolf-Rayet stars, pulsars, magnetars and black holes, up to Sagittarius A*. All 88 constellations are there.
- About 2000 **procedural** stars fill the rest of the disc. Their names follow the catalogues (HIP, HD, TYC, 2MASS, Gaia DR3, PSR, WR, WD, MAXI). HIP, HD, TYC and WR numbers are deliberately outside the real ranges, so nothing false is said about a real star. The map labels them "Procedural star". Their planets carry letters (b, c, d), and Earth-like worlds also have a name.
- The map is seen from the north galactic pole. The direction of every star is exact; the distance is exact up to 30 light years and then compressed (logarithmic), so that the galactic centre is within reach. The true distance is always shown.
- Sol: nine planets and large dwarf planets in their real order, Ceres, ten moons, the asteroid belt, the Kuiper belt and eleven permanent stations.
- 31 stars have the planets that were really discovered there (Proxima Centauri b, TRAPPIST-1 and others). Planets of other systems, all stations and their economy are invented.
- Three candidate **quark stars** (RX J1856.5-3754, 3C 58, HESS J1731-347) have odds of 15%, 15% and 35% per player. Those numbers belong to the game; science has no answer yet. The result shows only on arrival.
- Places and distances of objects that HYG does not hold (the tables `EXTRA`, `OBJECTS` and `MESSIER` in `tools/catalog.py`) were written from memory and have not been checked against the original catalogues.
- Everything orbits by Kepler's third law with real masses. Stations orbit planets, moons or their star.

## Four maps

All of them are under **Maps** on the watch and the other devices; the tabs at the top switch between them.

- **Galaxy** (M): stars, constellations, nebulae, jump range and details of each system.
- **System** (N): orbits in an even or a true scale, plus a list of bodies. **Travel** starts a journey there.
- **World:** the regions of one planet or moon, with population, land stations and the odds of finding life, minerals and metals.
- **Rooms:** the plan of a station, a travelling station or your own ship. Tap a room to walk there or to send the crew.

## Known and unknown worlds

- **Known world:** inhabited or already surveyed. Earth, for example, has the regions New York, California, Shenzhen, Jakarta and more. The Solar System has 55 regions with real names and places, 21 of them with a land station. Their positions were written from memory and rounded.
- **Unknown world:** the map stays empty until the ship surveys it from orbit or the pilot goes down. Five finds in one region complete its ground survey. Data on life, minerals and metals sells at stations.
- **Invented:** future populations, the texts about cities, all land stations and the names of regions outside the Solar System.

## Devices

The round button at the edge of the screen opens what the pilot carries; keyboard: G.

- **Watch** on the wrist, **phone** and **tablet:** each has tiles to change to the other two, and the button remembers the last one. **Computer:** the screen in the cockpit, while the pilot is at the helm. Each starts up with an animation of its own.
- All of them have the commands for the place where the pilot is, and the same apps, laid out for their size.
- **Inbox:** letters from harbours, news, tips and requests. **Messages:** a thread with every contact; choose what to write. **Calls:** ring somebody, or be rung.
- **Contacts:** talk to people in stations, ships and towns, and ask for their address. Whether they give it depends on their character and on how well they know the pilot. The bond goes from Enemy to Close friend; favours, gifts and good manners raise it, standing in the way lowers it.
- Not everybody is there all the time. Contacts are **nearby**, **online** or **offline** with the time when they were last seen. Whoever is offline answers when they come back.
- **Games:** Merge (fuse elements), Tether (a snake of containers), Breaker (asteroids and a paddle), Circuit (switch off the relays), Touchdown (land softly) and Swarm (drones). The last two need the computer or an arcade machine.

## Journeys inside a system

Choose a destination, tap **Travel**, and the ship flies by itself for about 15 to 80 seconds, depending on the distance. **Time** speeds it up 3 or 10 times; **Wait** runs at 40 times until the ship arrives or something happens. A notice and a sound announce the arrival.

Meanwhile the ship is seen from above with all its rooms: cockpit, reactor, hold, corridors, cabins, galley, clinic and more, depending on its class. Rocks, pirates, signals, stellar flares or breakdowns may come up, each with several choices. Rooms can be damaged, burn or leak. A damaged reactor slows the ship. Tap the room and then **Send crew**, or use **Repair** to send everybody; the pilot can also repair by standing there.

## Free flight

**Free flight** switches the drive on without a destination. The pilot steers, and the speed follows the distance to the nearest world: slow beside a planet, very fast between them. The world grows in front of the ship and shrinks behind it. The sensors pick up signals on the way (wrecks, convoys, calls for help, pirates in hiding, rich rocks, beacons, strange things); leave the drive near one of them to see what it is, or beside a planet or station to go there. Journeys by timer still exist for those who only want to arrive.

## Weapons, armour and vehicles

Sold in the **Armoury** of every station, used on board and on the ground. Pirates and crew use weapons and armour too.

- **Weapons:** Steel sword, Beam saber, Plasma pistol, Plasma rifle, Plasma caster.
- **Armour:** Flight suit, Woven vest, Combat armour, Powered armour.
- **Vehicles:** Rover, Hover bike, Crawler (armed, rolls over rocks), Skiff (floats over water). With a vehicle the pilot can drive from one region to another; the ship follows.

## True sizes

Distances, radii, masses and speeds use metres, seconds and astronomical units (scale 1:1). Earth has a radius of 6371 km and is 1 AU from the Sun; one low orbit takes about an hour and a half, so time can be sped up (Tab). Deliberately unreal:

- Planets and stars grow as the ship comes nearer and shrink as it leaves, in their true direction. The size on the screen follows the real distance, but on a curve that is gentler than in nature: from close by, a real planet would fill the whole view. Distance, gravity and orbits stay real.
- Small ships, stations and space suits are drawn larger than life where they would be too small to see.
- The rooms of a drone are three times and those of a fighter 1.6 times as large as the hull allows, because nobody could stand in them otherwise. All other ships and all stations have their true size inside. People inside are drawn a third larger than life.
- Fast travel and interstellar jumps are invented technology.
- The asteroid belt is far denser than the real one. The distance from Proxima to Alpha Centauri is compressed.

## Ships and modules

Ten classes, each with a design for three factions: drone (6 m), fighter (18 m), sloop (36 m), freighter (140 m), frigate (180 m), destroyer (320 m), cruiser (560 m), battleship (1.1 km), capital ship (2.2 km), titan (5.2 km).

- A ship is put together like a computer: a frame with slots, and modules that share power and processing. **Internal:** core, reactor, power distributor, life support, shield generator, sensors, jump drive, cargo, fuel, cabin, repair. **External:** hull, armor plating, thrusters, radiator, scanner, drill and weapons.
- Grades E, D, C, B, A, S, SS and U (Unidentified: found, never sold). Technology T1 to T3. Both apply to ships, modules and weapons.
- The numbers are in `src/fit.rs`.

## People and factions

| Faction | People | Look of the ships |
|---|---|---|
| Terran Concord | Human | White and grey, teal lights |
| Meridian Covenant | Half human, half AI | Bronze and ivory, amber lights |
| Axiom | Full AI | Black, violet lights |

- Commanders and crew have procedural names, ranks, traits, skills and portraits (for example "Cmdr. Vincent Mark"). Crew members draw a wage and help the ship according to their job.
- **Radio:** hail ships and stations, answer calls, ask for docking permission, bargain with pirates and listen to the chatter nearby.
- **Economy:** every station makes and uses goods; prices follow the stock, and shocks are reported in the news.
- **Missions, reputation and random events** with choices that have consequences.

## Walking inside stations and ships

After docking, the pilot gets out and walks through the station, seen from above: the hangar with the ship in it, streets, market, workshop, shipyard, outfitting, crew lounge, mission office and harbour office. Services open at their desk, or directly from the watch.

- **Shapes:** the core of a station is a ring, two rings, twin rings, a spiral, a snowflake, a star or a crescent, round or with straight sides. It comes from the seed of the station, the kind of port and the faction that owns it.
- **True size:** tram lines lead from the core to districts with gardens, farms, homes, cafes and observatories, at the distance that the station really measures (up to 2.3 km from the middle). Keep walking on a tram line to ride it, or pick a room on the **Rooms** map.
- **Ships up to 40 m** stand inside the hangar in their true size, and nobody walks over them. Longer ones float outside the glass, full length, at the end of a boarding tube.
- **Industry:** halls with moving conveyor belts, presses, robot arms that weld and lift, furnaces, columns, vats and pumps, and farms with rows under lamps. People work at the machines.
- **Character:** every human and every augmented person has one of twelve tempers, made from their seed: hot-headed, grumpy, shy, nosy, cheerful, dreaming, joking, worried and so on. It decides how fast they walk, how long they wait when the pilot blocks their way and what they say then, how much they talk, and when they are online. Machines ask twice and stay calm.
- **People** sit, work, walk, greet the pilot, chat with each other, pass on rumours and get into small scenes. Stand next to somebody and use the large button to talk: ask for news or about themselves. An orange "!" marks people who need help. Rumours about prices, ships on their way and dangerous stars come from the state of the galaxy; tall tales are tall tales.
- **Travelling stations:** 42 capital ships and titans carry a port of their own and jump to the next system after every hour of play. The galaxy and system maps show their timetable. The pilot can ride along (Passage).
- **Land stations:** they stand in inhabited regions. A gate in the hangar leads out (**Outside**) to the town around it. Every region with a land station has one.
- **Your own ship:** every class has rooms, laid out inside the true outline of its hull: along a spine, around a ring, on slanted wings or like a ladder. In the largest ones trams run from bow to stern. The ship keeps flying on autopilot, and danger calls the pilot back to the helm.

## Towns

- Streets with lanes, pavements, crossings and traffic lights, on a grid or on avenues with round or angled roads around the landing field. Twelve kinds of buildings, parks, kiosks and chargers. The plans are invented; they do not show the real streets of a city.
- **Traffic:** cars, trucks and buses keep to their lanes, stop at red and brake for people. Whoever stands in the road hears the horn, then the driver. Flying cars cross above the roofs.
- **People, robots and delivery carts** walk on the pavements, wait for green, step aside, chat and can be talked to like the people in stations.
- **Buildings can be entered:** walk to a door and tap **Enter**. Inside are flats, shops, arcades, offices, factories, robot works, refineries, vertical farms, clinics, laboratories or depots, with one to nine floors. Rooms and furniture come from the seed of the building, so it is the same at every visit. The shops in towns have nothing to sell yet; trade happens in the stations.

## Landing

Any body with solid ground can be landed on. The surface is seen from above, has no end and comes from the seed of the landing site. The pilot can walk or drive, scan, collect materials and find wrecks and ruins. Temperature and air outside affect the oxygen and the suit.

## Physics

The formulas are in `src/physics.rs`; `ship.rs` and `game.rs` apply them.

- **Engines:** acceleration = force / mass. Cargo and fuel make the ship slower. Fuel use follows the Tsiolkovsky rocket equation with an exhaust speed of 3000 km/s. An empty tank leaves 20% of the thrust.
- **Without Assist:** pure Newton, no speed limit. **With Assist:** the computer holds the speed, fights gravity as far as the engines can, and brakes before hitting the ground.
- **Gravity:** real masses and sizes. Every body rules inside its own sphere of influence (patched conics). A moon can fling the ship away.
- **Air:** drag grows with the square of the speed, heat with the cube.
- **Collapsed stars:** tides, time dilation and event horizon use the Schwarzschild formulas. A small black hole tears the ship apart before the horizon (spaghettification); Sagittarius A* swallows it whole. Magnetars drain shields and weapons, pulsar beams heat the ship.
- Gravity does not apply during fast travel.

## Controls

| | Phone | Keyboard |
|---|---|---|
| Steer | Drag on the left half | A, D |
| Throttle | The arc around the left stick | W, S |
| Watch, phone, tablet, computer | The round button with the device | G |
| Free flight | Free flight | O |
| Fire, boost | Fire, Boost | Space, Shift |
| Lock on to a ship | Target, or tap the ship | T |
| Flight assist | Device, Assist | Z |
| Travel, jump, leave (Drop) | Orange button | F |
| Dock | Dock button near a station, or device | E |
| Indoors: walk, use a desk | Left stick, the large button or its card | A, D, W, S, Space |
| Walk in your own ship | Device, Walk | B |
| Power to shield, engines, weapons | Device | 1, 2, 3 |
| Hail by radio, answer | Device, Hail; Answer | H, Y |
| Land, take off | Land on, Launch buttons | L |
| Orbit figures | Tap the small disc at the top right | |
| Speed up time | Device, Time | Tab |
| Ship computer | Device, Ship | C |
| System map, galaxy map | Device, Maps | N, M |
| On the ground: use, talk, enter; scan; vehicle | Buttons on the right | Space; Q; R |
| Zoom the map | Pinch, or the + and - buttons | Mouse wheel |
| Performance panel | Tap the FPS number | F3 |

## Source

| File | Content |
|---|---|
| `src/kinds.rs` | Factions, grades, technology, ship classes |
| `src/galaxy.rs`, `physics.rs` | Stars, planets, orbits, stations; laws of nature |
| `src/game.rs`, `ship.rs`, `fight.rs` | Flight, orbits, jumps; flight model; combat |
| `src/fit.rs`, `port.rs` | Frames and modules; station services |
| `src/economy.rs`, `missions.rs`, `career.rs` | Markets, missions and reputation, commander and crew |
| `src/people.rs`, `portrait.rs`, `faces.rs` | Names and traits; portraits; their maker in the background |
| `src/comms.rs`, `radio.rs`, `events.rs` | Conversations; their link to the game; random events |
| `src/voyage.rs` | Journeys, incidents on the way, damage and the work of the crew |
| `src/regions.rs`, `world.rs` | Regions of planets; region map, room plans and armoury |
| `src/arms.rs` | Weapons, armour, vehicles and fights on foot |
| `src/land.rs`, `ground.rs` | Rules of planet surfaces; how they are drawn |
| `src/plan.rs`, `shape.rs` | Plans of stations and ships; the shapes that they are made of |
| `src/deck.rs`, `hall.rs` | Interiors: walking, seats, ways on foot; how they are drawn |
| `src/social.rs`, `talk.rs` | What people inside do and say; their words |
| `src/mind.rs`, `contacts.rs` | Character of people; contacts, letters, messages, calls |
| `src/device.rs`, `arcade.rs` | Watch, phone, tablet and computer; the rules of their games |
| `src/roam.rs` | Free flight and its signals |
| `src/city.rs`, `streets.rs` | Traffic and people of towns; how they are drawn |
| `src/indoors.rs`, `machines.rs` | Buildings of towns and industrial halls; machines that move |
| `src/save.rs` | Saved games |
| `src/art.rs`, `render.rs` | Unpacking of pictures and drawing of the world |
| `src/app.rs`, `hud.rs`, `menu.rs`, `ui.rs` | Screens, controls, HUD and menus |
| `src/music.rs`, `android/java/Music.java` | Choice of tracks and their player |
| `src/perf.rs`, `tour.rs` | Quality by RAM and phone test; automatic picture tour |

## Assets

All pictures and tracks were made for Orbix by code. Their sizes and rules are in [docs/ASSETS.md](docs/ASSETS.md).

| Step | Command |
|---|---|
| Ships of ten classes (Cairo) | `tools/fleet/build.sh` |
| Stations and more icons (Cairo) | `tools/ports/build.sh` |
| Planet surfaces (Cairo) | `tools/ground/build.sh` |
| Floors, furniture, people from above (Cairo) | `tools/deck/build.sh` |
| Cars, flyers, street furniture, machines (Cairo) | `python3 tools/city/city.py` |
| Small ships in a large size for the hangar | `cd tools/fleet && python3 large.py NAME ...` |
| Portrait parts | `tools/people/build.sh` |
| Basic icons, small objects, app icon (Cairo) | `tools/craft/build.sh` |
| Planets, stars, sky (Cairo) | see `tools/sky/` |
| Music (VST3 Surge XT), notification sounds | see `tools/music/` |
| Map of Earth | `tools/earth.py` |
| Pack the pictures into the game | `python3 tools/pack.py` |
| Star catalogue | `python3 tools/catalog.py <folder with HYG and d3-celestial data>` |
| Licence texts of the Rust crates | `python3 tools/licenses.py` |

These files are written by the tools, so do not edit them by hand: `src/atlas.rs`, `src/sky.rs`, `src/soil.rs`, `src/decks.rs`, `src/portrait_parts.rs`, `assets/deck.png`, `assets/deck/`, `assets/hull/`, `assets/people.png`, `assets/things.png`, `assets/town.png`, `assets/city.png`, `assets/atlas.png`, `assets/icons.png`, `assets/sky/`, `assets/stars.txt`, `assets/figures.txt` and `assets/licenses/rust-crates.txt`.

## Next

1. Results from phones, then better controls and performance ([docs/PHONE-TESTING.md](docs/PHONE-TESTING.md))
2. Sound effects
3. Mining in the asteroid belt

Want to help? Read [CONTRIBUTING.md](CONTRIBUTING.md).

## Licence

Orbix, its code, pictures and music, is under the [PolyForm Noncommercial License 1.0.0](LICENSE). In short, and without replacing the licence text:

- You may use, study, change and share it for any noncommercial purpose, and pass on your own versions.
- You may not sell it or use it for a commercial purpose.
- Whoever gets a copy from you must also get the licence and its `Required Notice` line.

All the source is open to read and change. Because commercial use is excluded, this is not an "open source" licence as the Open Source Initiative defines the term; "source-available, noncommercial" is the exact name.

Parts by others keep their own licences, which the terms above do not restrict:

- `assets/stars.txt`: derived from the HYG Database v4.1 by David Nash, **CC BY-SA 4.0**. The list must keep that licence and name its source.
- `assets/figures.txt` and the places of the Messier objects: d3-celestial, Olaf Frohn, BSD 3-Clause.
- `assets/earth.png`: coastlines from Natural Earth 1:110m, public domain.
- The Share Tech Mono font: Carrois Type Design, SIL Open Font License 1.1.
- Rust crates: MIT, Apache 2.0 and similar, listed in `assets/licenses/rust-crates.txt`.
- `android/java/`: the activity is a simplified version of the one in miniquad, MIT/Apache 2.0.

The texts are in `assets/licenses/` and are part of the APK.
