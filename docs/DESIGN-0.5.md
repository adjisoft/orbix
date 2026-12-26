# Orbix 0.5: design

- **Journeys** (`voyage.rs`): fast travel now runs on a timer. Choose a destination on the map, the ship leaves, and the screen shows it from above with its rooms cut open. Time can run at x3, x10, or "Wait" until arrival, which brings a notice.
- **Incidents:** rocks, pirates, signals, stellar flares, engine trouble, fire. They always stop the time acceleration.
- **Rooms of the ship** (`deck.rs`, `ship_deck`): every class has rooms. Damage is kept per room in `Game.wounds`. The crew takes orders: tap a room, then "Send crew". They put out fires, close leaks and repair systems.
- **Regions** (`regions.rs`): every world with solid ground has regions. Known worlds use real names (Solar System) and have land stations; unknown worlds must be surveyed. A land station is a body `Port::Ground`, added after the ordinary bodies and before the `Carrier`s. `is_station()` still means an orbital station, `is_port()` means both.
- **Vehicles** (`arms.rs`): rover, hover bike, crawler, skiff. Driving between regions uses `Mode::Trek`.
- **Weapons on foot** (`arms.rs`): steel sword, beam saber, plasma pistol, rifle and caster; four kinds of armour. Used by the player, crew, guards, pirates and wild machines, on board and on the ground.
