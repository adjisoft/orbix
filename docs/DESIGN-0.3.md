# Orbix 0.3: shared contract

The brief that the makers of version 0.3 worked from. Kept because `tools/ports/verify.py` reads its lists and `kinds.rs` follows its words.

Orbix is a 2D top-down space sim (Rust + macroquad, Android phones with 3 to 12 GB RAM). Everything shown in the game is **English**. Version 0.3 adds true sizes, modular ships, factions with crews, communication, random events, a living economy, a map of each star system, landing and planet exploration. The main agent does all integration.

## Rules for everybody
- Read `CLAUDE.md`, `src/kinds.rs` (shared words), and the parts of the project you need. Write **only** the files listed for you. Do not touch any other file, `Cargo.toml` and `src/lib.rs` included.
- Never commit. Never `rm -rf` with variables. Do not stop processes you did not start. No downloads, no network, no copied designs, names or text from existing games, films or brands.
- Shared machine: 4 cores, 8 GB RAM, no GPU, six workers. Heavy work (cargo, renders longer than 20 s) goes through `./scripts/queue.sh COMMAND` (a queue, one at a time). At most 1 other process of your own at a time. Keep single commands around a minute; split longer renders by picture.
- Rust modules must be pure rules: no drawing, no macroquad calls except the maths types, no file access, no `rand`; use `crate::rng::{Rng, derive}`. Everything is deterministic from a `u64` seed. No panics on any input, no `unwrap` on data. Saveable state gets `encode(&self) -> String` (one line, no `\n`, no `=`) and `decode(&str) -> Option<Self>`.
- Develop Rust in a scratch crate of your own under `target/` whose `lib.rs` has `#[path = "<repository>/src/rng.rs"] pub mod rng;`, the same for `kinds` and your own modules. Use `-j2 --release`. Tests go into the module itself under `#[cfg(test)]`.
- Match the code style: dense, wide lines, short doc comments that say why, plain names. New comments in English.
- Write plain text for players: short, concrete, consistent terms, no jokes about real people, nothing sexual, no real-world politics or religions.
- Art: Python 3 + pycairo + numpy, deterministic, supersampled, PNG with straight alpha, light from the upper left, realistic painterly hard sci-fi, no text in pictures. Reuse `tools/craft/kit.py` or `tools/sky/skylib.py` by importing. Look at contact sheets of your own work (dark background, and at in-game size) and iterate until it is genuinely good.
- Finish with a short report: files, public API or list of pictures with sizes, what you tested and saw, what is weak or missing.

## Shared words
- Factions: Human (Terran Concord: white and grey plates, teal lights, functional), Augmented (Meridian Covenant, half human half AI: dark bronze and ivory, amber lights, organic curves over machine frames), Synthetic (Axiom, full AI: black and gunmetal, violet lights, exact geometry, no windows).
- Grades E D C B A S SS U, technology T1 T2 T3.
- Goods keys (icon file `icon_<key>.png`): food water oxygen hydrogen ore minerals metals polymers machinery robots ship_parts computers superconductors medicine textiles luxury weapons data_cores bio_samples artifacts antimatter helium3 contraband isotopes
- Module keys (icon file `icon_mod_<key>.png`): core reactor distributor life_support shield sensors jump cargo fuel cabin repair hull armor thrusters radiator beam cannon railgun missile plasma scanner drill clamp

## Work packages
| Key | Files | Content |
|---|---|---|
| fleet | `tools/fleet/*`, `assets/src/fleet/*` | Ships: 10 classes for 3 factions, turrets |
| ports | `tools/ports/*`, `assets/src/ports/*` | Stations per faction, all new icons |
| ground | `tools/ground/*`, `assets/src/ground/*` | Planet surfaces and things found on them |
| people | `src/people.rs`, `src/portrait.rs`, `tools/people/*`, `assets/src/people/*`, `assets/people.png` | Names, crews, portraits |
| story | `src/events.rs`, `src/comms.rs` | Random events, communication |
| trade | `src/economy.rs`, `src/missions.rs` | Markets, trade, missions, standing |
