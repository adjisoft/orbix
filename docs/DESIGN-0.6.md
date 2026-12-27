# Orbix 0.6: design

- **Shapes** (`shape.rs`): floors are slanted boxes or parts of rings, round or with straight sides. Walls, light, paths and the plan on the screen all follow from the same shape.
- **Stations** (`plan.rs`, `station`): a core with the hangar in its middle and the eight shops along its streets, then tram lines (`swift`) to districts at the true radius of the station. `form` chooses the core from the kind of port, the owner and the seed: ring, two rings, twin rings, spiral, snowflake, star, crescent. When something does not fit, the core grows by 14% and is planned again.
- **Ships** (`plan.rs`, `vessel`): the rooms lie inside `outline`, which `tools/pack.py` measures from the picture of the hull. Four styles: spine, ring, wings, ladder. `Game.wounds` still has one entry per room in the order of `rooms_of`.
- **Ways on foot** (`deck.rs`): a net of points on streets, in doors and on the free floor of each room, with Dijkstra on top. `mend` in `plan.rs` joins the parts of a net that a ship or furniture has split.
- **People** (`social.rs`): only some 10 to 30 civilians exist. They live around the pilot, and the next district fills while the pilot is still on the tram. Each one takes a seat, works at a machine, walks, or begins a talk with a neighbour. A scene (`SCENES` in `talk.rs`) brings two or more together; some end with a call for help.
- **Rumours** are made from the state of the galaxy: the best trade run, news, carriers, dangerous and quiet stars, quark star candidates, black holes, worlds.
- **Towns** (`land.rs`, `Town`): a grid, or avenues from the landing field with round or straight roads around it. Everything follows from the seed of the site. The walls of the twelve buildings are boxes and discs (`walls`).
