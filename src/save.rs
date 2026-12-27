//! The saved game: one text file of `key=value` lines, easy to read and tolerant of new versions.

use crate::comms::Log;
use crate::economy::{Market, GOODS};
use crate::events::Director;
use crate::fit::{pack, unpack, Fit};
use crate::galaxy::Body;
use crate::game::{Game, Mode};
use crate::missions::{Progress, Standing};
use crate::people::Crew;
use crate::port::CARRIED;
use crate::career::Data;
use std::path::PathBuf;

/// What the ships of version 0.2 cost, in their old order: Sparrow, Mule, Kestrel, Fang, Heron.
const OLD_SHIPS: [i64; 5] = [6_000, 48_000, 95_000, 38_000, 420_000];

pub fn dir() -> PathBuf {
    std::env::var("ORBIX_DIR").map_or_else(|_| PathBuf::from("."), PathBuf::from)
}

fn join<T>(list: &[T], f: impl Fn(&T) -> String) -> String {
    list.iter().map(f).collect::<Vec<_>>().join(";")
}
/// The parts of a list; an empty text is an empty list.
fn parts(s: &str) -> impl Iterator<Item = &str> {
    s.split(';').filter(|p| !p.is_empty())
}

pub fn encode(g: &Game) -> String {
    let (life, star) = (&g.life, |i: usize| g.galaxy.stars[i].name.as_str());
    let dock = g.dock_station().map_or("", |b| &b.name);
    let home = crate::galaxy::system(&g.galaxy.stars[g.home.0]).bodies.get(g.home.1).map_or(String::new(), |b| b.name.clone());
    let cargo: Vec<String> = g.cargo.iter().zip(&GOODS).filter(|(n, _)| **n > 0).map(|(n, x)| format!("{}:{n}", x.key)).collect();
    // Markets that have forgotten the pilot need no room
    let markets: Vec<String> = life.markets.iter().filter(|(_, m)| !m.untouched()).map(|((s, b), m)| format!("{}|{b}|{}", star(*s), m.encode())).collect();
    let mut out = format!(
        "v=4\npilot={}\nclock={}\ntime={}\nepoch={}\nsystem={}\ndock={dock}\nhome={home}|{}\nfit={}\nhull={}\nfuel={}\ncredits={}\nbounty={}\nkills={}\njumps={}\nlandings={}\nowed={}\ncargo={}\n",
        g.pilot, g.clock, g.time, g.epoch, star(g.here), star(g.home.0), g.me().fit.encode(), g.me().hull / g.me().spec().hull, g.fuel, g.credits, g.bounty, g.kills, g.jumps, life.landings, life.owed, cargo.join(";"),
    );
    let used = &life.used[life.used.len().saturating_sub(200)..];
    for (key, value) in [
        ("crew", life.crew.encode()),
        ("standing", life.standing.encode()),
        ("missions", join(&life.missions, Progress::encode)),
        ("used", join(used, |n| format!("{n:x}"))),
        ("stories", life.director.encode()),
        ("spares", join(&life.spares, |m| pack(*m))),
        ("data", join(&life.data, |d| format!("{}|{}", d.name.replace(['|', ';'], " "), d.value))),
        ("surveyed", join(&life.surveyed, |(s, b)| format!("{}|{b}", star(*s)))),
        ("markets", markets.join(";")),
        ("radio", life.log.encode()),
        ("kit", g.kit.encode()),
        ("rooms", join(&g.wounds, |w| format!("{:.2},{:.2},{:.2}", w.wear, w.fire, w.breach))),
        ("fields", life.fields.iter().map(|((s, b, r), n)| format!("{}|{b}|{r}|{}|{}|{}", star(*s), n[0], n[1], n[2])).collect::<Vec<_>>().join(";")),
    ] {
        out += &format!("{key}={value}\n");
    }
    for (key, value) in g.book.encode(|i| star(i).to_string()) {
        out += &format!("{key}={value}\n");
    }
    for line in &life.journal {
        out += &format!("note={line}\n");
    }
    out
}

/// `None` when the file is broken; the player then begins anew.
pub fn decode(s: &str) -> Option<Game> {
    let get = |k: &str| s.lines().find_map(|l| l.split_once('=').filter(|(a, _)| *a == k).map(|(_, v)| v.trim()));
    let float = |k: &str| get(k).and_then(|v| v.parse::<f64>().ok()).filter(|v| v.is_finite() && *v >= 0.0);
    let int = |k: &str| get(k).and_then(|v| v.parse::<i64>().ok()).unwrap_or(0).max(0);
    let mut g = Game::start(get("pilot").and_then(|p| p.parse().ok()).unwrap_or(1));
    if matches!(get("v")?, "1" | "2" | "3") {
        // Ships, places and distances have all changed since: keep the pilot, and pay for the old ship
        let ship: usize = get("ship")?.parse().ok()?;
        g.credits = int("credits") + OLD_SHIPS.get(ship)?;
        (g.kills, g.jumps) = (int("kills") as u32, int("jumps") as u32);
        g.life.note("Handed in the old ship on Earth and took command of a new sloop");
        return Some(g);
    }
    // Stars and stations are stored by name, so that a new catalogue does not move anybody
    let find = |g: &Game, n: &str| g.galaxy.stars.iter().position(|s| s.name == n);
    let port = |g: &Game, star: usize, name: &str| crate::galaxy::system(&g.galaxy.stars[star]).bodies.iter().position(|b| b.is_port() && b.name == name);
    let system = find(&g, get("system")?)?;
    let (body, star) = get("home")?.split_once('|')?;
    let star = find(&g, star)?;
    g.home = (star, port(&g, star, body)?);
    // Carriers may have moved on since; the one that the pilot slept on is still there
    g.epoch = float("epoch").unwrap_or(0.0) as u64;
    let dock = match get("dock")? { "" => None, name => Some(g.galaxy.system(system, g.epoch).bodies.iter().position(|b| b.is_port() && b.name == name)?) };

    g.life.crew = Crew::decode(get("crew")?)?;
    g.ships[0].refit(Fit::decode(get("fit")?)?);
    g.tune();
    let whole = g.me().spec().hull;
    g.ships[0].hull = whole * float("hull").unwrap_or(1.0).clamp(0.01, 1.0) as f32;
    g.ships[0].shield = g.me().spec().shield;
    g.fuel = float("fuel").map_or(f32::MAX, |v| v as f32).min(g.me().spec().fuel);
    (g.credits, g.bounty, g.kills, g.jumps, g.life.landings) = (int("credits"), int("bounty"), int("kills") as u32, int("jumps") as u32, int("landings") as u32);
    (g.clock, g.time, g.life.owed) = (float("clock").unwrap_or(0.0), float("time").unwrap_or(0.0), float("owed").unwrap_or(0.0));
    for p in parts(get("cargo")?) {
        let (key, n) = p.split_once(':')?;
        g.cargo[crate::economy::good_index(key)?] = n.parse().ok()?;
    }
    if g.cargo.iter().zip(&GOODS).map(|(n, x)| *n as u64 * x.bulk as u64).sum::<u64>() > g.me().spec().cargo as u64 {
        return None;
    }

    // Whatever is unreadable from here on is a pity, but no reason to lose the pilot
    g.life.standing = get("standing").and_then(Standing::decode).unwrap_or_default();
    g.life.director = get("stories").and_then(Director::decode).unwrap_or_else(Director::new);
    g.life.log = get("radio").and_then(Log::decode).unwrap_or_default();
    g.life.missions = parts(get("missions").unwrap_or("")).filter_map(Progress::decode).filter_map(|mut m| m.relocate(&|n| find(&g, n)).then_some(m)).collect();
    g.life.used = parts(get("used").unwrap_or("")).filter_map(|n| u64::from_str_radix(n, 16).ok()).collect();
    g.life.spares = parts(get("spares").unwrap_or("")).filter_map(unpack).collect();
    g.life.data = parts(get("data").unwrap_or("")).filter_map(|d| d.rsplit_once('|')).filter_map(|(n, v)| Some(Data { name: n.into(), value: v.parse::<i64>().ok()?.max(0) })).collect();
    g.life.surveyed = parts(get("surveyed").unwrap_or("")).filter_map(|p| p.split_once('|')).filter_map(|(n, b)| Some((find(&g, n)?, b.parse().ok()?))).collect();
    for p in parts(get("markets").unwrap_or("")) {
        let market = || {
            let mut f = p.splitn(3, '|');
            let (star, b): (usize, usize) = (find(&g, f.next()?)?, f.next()?.parse().ok()?);
            let profile = if b >= CARRIED {
                let c = g.galaxy.carriers.get(b - CARRIED)?;
                g.galaxy.profile_of(0, g.galaxy.system(c.stop(0), 0).bodies.iter().find(|b| b.name == c.name)?)?
            } else {
                g.galaxy.profile_of(star, crate::galaxy::system(&g.galaxy.stars[star]).bodies.get(b).filter(|b| Body::is_port(b))?)?
            };
            Some(((star, b), Market::decode(profile, g.time, f.next()?)?))
        };
        if let Some((at, m)) = market() {
            g.life.markets.insert(at, m);
        }
    }
    g.kit = get("kit").and_then(crate::arms::Kit::decode).unwrap_or_default();
    g.wounds = parts(get("rooms").unwrap_or("")).map(|p| { let mut f = p.split(',').map(|n| n.parse::<f32>().unwrap_or(0.0).clamp(0.0, 1.0)); let mut n = || f.next().unwrap_or(0.0); crate::deck::Wound { wear: n(), fire: n(), breach: n() } }).collect();
    g.life.fields = parts(get("fields").unwrap_or("")).filter_map(|p| {
        let f: Vec<&str> = p.split('|').collect();
        let n = |i: usize| f.get(i)?.parse::<usize>().ok();
        Some(((find(&g, f.first()?)?, n(1)?, n(2)?), [n(3)?.min(99) as u8, n(4)?.min(99) as u8, n(5)?.min(99) as u8]))
    }).collect();
    g.book = crate::contacts::Book::decode(s.lines().filter_map(|l| l.split_once('=')), g.time, |n| find(&g, n));
    g.life.journal = s.lines().filter_map(|l| l.strip_prefix("note=")).map(String::from).collect();
    g.place(system, dock);
    debug_assert!(dock.is_none() || matches!(g.mode, Mode::Docked(_)));
    Some(g)
}

pub fn store(g: &Game) -> std::io::Result<()> {
    // First into another file: an empty battery halfway through does not harm the old one
    let (tmp, path) = (dir().join("orbix.tmp"), dir().join("orbix.save"));
    std::fs::write(&tmp, encode(g))?;
    std::fs::rename(tmp, path)
}

pub fn load() -> Option<Game> {
    decode(&std::fs::read_to_string(dir().join("orbix.save")).ok()?)
}
