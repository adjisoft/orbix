# Orbix 0.7: design

- **Solid things** (`land.rs`, `deck.rs`): every collision shape is measured from its picture. Small stones and plants are stepped over, deep water stops wheels with a warning on the screen, and whoever stands inside something is pushed out of it. `tests/world.rs` drives and walks into everything.
- **Size of planets** (`spot` in `render.rs`): the size on the screen is a gentle curve of the real angle, without a fixed limit. It always grows with nearness.
- **Free flight** (`roam.rs`): the speed is a share of the distance to the nearest surface, so a world takes seconds to grow and cannot be hit. Signals appear ahead and turn into wrecks, ships or data when the drive is switched off near them.
- **Devices** (`device.rs`): one set of apps, laid out for four screens. `App` is the page, `Gear` the state. Every device starts up once with its own animation. The games (`arcade.rs`) are rules only, on a field of their own.
- **Character** (`mind.rs`): temper, patience, warmth, talkativeness, pace, share of time online, loves and hates, habits of speech, all from the seed. `fret` turns seconds of waiting into asking, annoyance and anger.
- **Contacts** (`contacts.rs`): time is cut into slots of five minutes, and the seed decides in which of them somebody is online; so "last seen" needs no memory. Answers to people who are away wait for their next slot. Up to 48 contacts and 60 letters are saved.
- **Towns** (`city.rs`): `Net` turns the plan of the town into lanes, crossings and lights. Only what is near the pilot exists; whoever is left behind comes back out of sight. The town stands still while the pilot is inside a building.
- **Buildings** (`indoors.rs`): a floor is a corridor, or rooms around a court. The same builder as for stations, and the same test: every room must be reachable.
- **Industry** (`machines.rs`): belts, arms, presses, furnaces and pumps move with the clock of the picture. The arms are solved with two links, and they weld and lift, but no goods come out of them: the economy does not know about the halls.

Invented: all towns, their buildings and their traffic, the devices, and everybody in them.
