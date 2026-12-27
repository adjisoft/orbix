# Orbix: guide for coding agents

A 2D space sim in the spirit of Elite Dangerous, for Android. Rust + macroquad, no engine with an editor. What the game contains is in [README.md](README.md); how to contribute is in [CONTRIBUTING.md](CONTRIBUTING.md).

## Commands

| Task | Command |
|---|---|
| Run on the desktop (silent) | `cargo run` |
| Rule tests | `cargo test --release` |
| Tests plus picture tours at High and Low quality | `./scripts/check.sh` |
| Only some scenes | `ORBIX_SCENES=hole,super ./scripts/check.sh` |
| APK for 64-bit and 32-bit ARM | `./scripts/build-apk.sh --arm32` |
| One heavy job at a time, 3 GB cap | `./scripts/queue.sh COMMAND` |

Look at the pictures of a tour, not only at its exit code. Scene names are in `src/tour.rs`; add a scene for every new screen.

## Language

Everything is in English: text in the game, code, comments, documents, commit messages.

## Rules of the project

- The galaxy uses real stars, constellations and planets. Do not make up astronomical facts. Invented things (stations, undiscovered planets) are named as such in the README.
- Procedural stars are always marked `made`, and their numbers are outside the ranges of the real catalogues.
- Scale 1:1: metres, seconds, real masses. Position and velocity of a ship are relative to `Game::anchor`. Move ships only with `put()`. `Game.time` is the clock of the economy, `Game.clock` that of the orbits.
- Game rules never draw, so that they can be tested. Drawing belongs only in `app`, `art`, `faces`, `ground`, `hall`, `hud`, `menu`, `render`, `ui`, `world`, `tour`, `device`, `streets` and `machines`.
- The HUD is a ring: gauges around the ship and buttons as slices around the thumb. Everything else is on the pilot's devices (`device.rs`): watch, phone, tablet, and the computer in the cockpit, all with the same commands (`orders` in `hud.rs`) and apps. The screen must not be crowded, so new commands go there. The font is monospace (Share Tech Mono).
- Everything in space grows with nearness and shrinks with distance (`spot` in `render.rs`). Nothing has a fixed size on the screen, and a planet still must not hide the ship or the HUD.
- Interiors: plans in `plan.rs` (made of the shapes in `shape.rs`), walking in `deck.rs`, people in `social.rs` with their words in `talk.rs`, drawing in `hall.rs`. Lengths are true: a station is as large inside as its `Port::radius`, a ship as its outline. Only `larger` in `plan.rs` makes exceptions. Every room must be reachable (tests `every_room_*`); to look at plans, run `cargo test --test plans -- --ignored`, which writes pictures to `target/plans`. Travelling stations (`Carrier`) always go at the end of the list of bodies, so that the other numbers stay the same.
- What stops the pilot must be seen, and what is seen must stop them. Outlines are measured from the pictures by `tools/pack.py` and `tools/ground/solids.py` (`SPANS` in `decks.rs` for ships with their wings, `SOLID` in `soil.rs` for things on the ground); nobody types them in by hand.
- People on foot cut corners and steer around each other (`corner` and `steer` in `deck.rs`). Never make everybody step on the same point of the net, and never compute a route on every frame. `tests/crowd.rs` watches that everybody gets on.
- People have a character (`mind.rs`), made from their seed and never stored. Contacts, letters and calls are in `contacts.rs`. Towns live in `city.rs` (drawn by `streets.rs`); the inside of their buildings comes from `indoors.rs`. All of it follows from seeds, so a place looks the same at every visit.
- Rumours in `social.rs` must be true in this galaxy. Tall tales belong in `LEGENDS` in `talk.rs`.
- Journeys inside a system run by themselves on a timer (`voyage.rs`); the world stops while an incident waits for an answer. A land station (`Port::Ground`) has no gravity and is not an orbital station: choose between `is_port`, `is_station` and `is_ground` on purpose.
- Saved games (`save.rs`) carry a version. If their shape changes, old ones must still load.
- Shared words for factions, grades, technology and ship classes are in `kinds.rs`; the design of later versions is in `docs/DESIGN-*.md`.

## Traps

- Colours in `render.rs` are premultiplied: alpha 0 means that they glow. Nearly the whole world comes from one atlas; only planets, stars and backgrounds have textures of their own.
- A macroquad mesh holds at most 5000 indices. The rest is cut off with nothing but a warning in the log.
- Frame rates from a machine without a GPU say nothing about phones. Results from real phones go into `docs/PHONE-TESTING.md`.
- Files written by tools are listed under "Assets" in the README. Do not edit them by hand. For new pictures, write PNGs to `assets/src/`, then run `python3 tools/pack.py`, and follow `docs/ASSETS.md`.

## Before you finish

1. `cargo test --release` passes and the build has no warnings.
2. If the screen changed, you looked at the pictures.
3. README and docs still agree with the code. After a change to `Cargo.lock`, run `python3 tools/licenses.py`.
4. A new APK for others gets a higher `version` and `version_code` in `Cargo.toml`.
5. Third-party material has a licence that allows noncommercial redistribution, and it is credited in the README and in `assets/licenses/`.
6. Never commit keys, tokens or keystores.
