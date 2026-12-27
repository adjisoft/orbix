//! Rooms that the player can walk through: stations, great ships that travel from star to star, and the player's own ship
//! when it is large enough. Plan, furniture, people and movement. No drawing here; see `hall.rs`.
//!
//! Everything is measured in metres. Floors are slabs of any shape (see `shape.rs`); where slabs overlap there is no wall.
//! `plan.rs` lays them out.

use crate::arms::{Arm, Field, Fray};
use crate::decks::{CITY, OUTLINES, PROPS, SPANS};
use crate::kinds::{Faction, Hull};
use crate::people::{Person, Role};
use crate::rng::{derive, Rng};
use macroquad::math::{vec2, Rect, Vec2};
use crate::shape::{Block, Shape};
use std::collections::{BinaryHeap, HashMap};

/// Metres per second. A brisk walk, or long halls would get dull.
const WALK: f32 = 4.6;
/// Half the width of a person.
const BODY: f32 = 0.34;
/// How close two people come to each other.
const APART: f32 = 0.78;
/// How close somebody or something must be to use it.
const REACH: f32 = 1.7;
/// Ships up to this length stand inside the hangar; longer ones wait outside at an airlock.
pub const INDOORS: f32 = 40.0;

/// The covering of a floor.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Tile { Floor, Hangar, Lounge }

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Room { Hangar, Hall, Market, Services, Shipyard, Outfitting, Lounge, Missions, Office, Bridge, Engines, Quarters, Mess, Sickbay, Hold, Lab, Cockpit, Shields, Weapons, Air, Airlock, Armoury, Garden, Farm, Homes, Cafe, View, Plaza, Line, Factory, Assembly, Refinery, Arcade }

impl Room {
    pub fn name(self) -> &'static str {
        ["Hangar", "Concourse", "Market", "Services", "Shipyard", "Outfitting", "Crew lounge", "Mission office", "Harbourmaster", "Bridge", "Reactor", "Quarters", "Mess", "Sick bay", "Cargo hold", "Laboratory", "Cockpit", "Shield room", "Weapon control", "Life support", "Airlock", "Armoury", "Garden", "Farm", "Homes", "Cafe", "Observatory", "Plaza", "Tram line", "Factory", "Assembly hall", "Refinery", "Arcade"][self as usize]
    }
    pub fn icon(self) -> &'static str {
        ["shipyard", "station", "market", "services", "shipyard", "fit", "crew", "mission", "news", "computers", "engine", "commander", "food", "medicine", "cargo", "sample", "computers", "shield", "weapons", "oxygen", "undock", "weapons", "bio_samples", "food", "commander", "food", "scan", "station", "route", "mod_repair", "fit", "fuel", "games"][self as usize]
    }
    /// What one finds there, in a few words.
    pub fn about(self) -> &'static str {
        match self {
            Room::Hangar => "Your ship",
            Room::Hall => "Benches and plants",
            Room::Market => "Goods of all kinds",
            Room::Services => "Fuel and repairs",
            Room::Shipyard => "New ships",
            Room::Outfitting => "Modules",
            Room::Lounge => "People looking for work",
            Room::Missions => "Paid work",
            Room::Office => "News and permits",
            Room::Armoury => "Weapons and vehicles",
            Room::Garden => "Trees and fresh air",
            Room::Farm => "Food for everybody",
            Room::Factory => "Presses and conveyors",
            Room::Assembly => "Robots build robots",
            Room::Refinery => "From ore to fuel",
            Room::Arcade => "Games for a few coins",
            Room::Homes => "People live here",
            Room::Cafe => "Drinks and rumours",
            Room::View => "The best view",
            Room::Plaza => "Everybody meets here",
            Room::Line => "To the far districts",
            _ => "Part of the ship",
        }
    }
    /// Places that one passes through: no door, no sign.
    pub fn open(self) -> bool {
        matches!(self, Room::Hall | Room::Line | Room::Plaza)
    }
    /// Colour of its lamps, for people who like it warm.
    pub fn lamp(self) -> [f32; 3] {
        match self {
            Room::Market => [1.0, 0.84, 0.62],
            Room::Services | Room::Hold => [1.0, 0.90, 0.72],
            Room::Lounge | Room::Cafe => [1.0, 0.58, 0.42],
            Room::Mess | Room::Quarters | Room::Homes => [1.0, 0.78, 0.56],
            Room::Shipyard | Room::Bridge | Room::Cockpit | Room::Shields => [0.52, 0.76, 1.0],
            Room::Engines | Room::View => [0.42, 0.78, 1.0],
            Room::Sickbay | Room::Lab | Room::Air => [0.80, 1.0, 0.96],
            Room::Outfitting | Room::Airlock => [0.90, 0.92, 1.0],
            Room::Weapons | Room::Armoury => [1.0, 0.72, 0.60],
            Room::Missions | Room::Office => [0.94, 0.90, 0.80],
            Room::Hangar => [0.84, 0.90, 1.0],
            Room::Hall | Room::Line => [0.92, 0.95, 1.0],
            Room::Plaza => [1.0, 0.95, 0.84],
            Room::Garden => [0.92, 1.0, 0.78],
            Room::Farm => [0.95, 0.62, 0.95],
            Room::Factory | Room::Refinery => [1.0, 0.82, 0.58],
            Room::Assembly => [0.86, 0.94, 1.0],
            Room::Arcade => [0.72, 0.50, 1.0],
        }
    }
}

/// A room or a street. `hub` is a free place in it, `into` points from its door inwards, and `part` tells which district
/// of the station it belongs to: 0 is the core.
#[derive(Clone, Debug)]
pub struct Zone { pub room: Room, pub area: Rect, pub door: Option<Vec2>, pub into: Vec2, pub hub: Vec2, pub part: u8 }

/// A piece of floor. `glass` tells which of its sides are windows; on a `swift` one people ride.
#[derive(Clone, Debug)]
pub struct Slab { pub shape: Shape, pub floor: Tile, pub zone: usize, pub glass: [bool; 4], pub swift: bool, pub bounds: Rect }

/// A straight piece of wall; `inward` points onto the floor.
#[derive(Clone, Copy, Debug)]
pub struct Edge { pub a: Vec2, pub b: Vec2, pub inward: Vec2, pub glass: bool }

#[derive(Clone, Copy, Debug)]
pub struct Prop { pub kind: &'static str, pub pos: Vec2, pub turn: f32, pub half: Vec2 }

impl Prop {
    pub fn block(&self) -> Block {
        Block::new(self.pos, self.half, self.turn)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Lamp { pub pos: Vec2, pub color: [f32; 3], pub reach: f32, pub zone: usize }

/// What somebody does with their body.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Pose { Stand, Sit, Lie, Work, Talk }

/// A stool, a sofa, a bed, or a place in front of a machine. `way` is where one stands before sitting down.
#[derive(Clone, Copy, Debug)]
pub struct Seat { pub pos: Vec2, pub face: f32, pub pose: Pose, pub way: Vec2, pub zone: usize, pub at: &'static str }

/// A point of the net of paths, with the points that can be reached from it in a straight line.
#[derive(Clone, Debug)]
pub struct Node { pub pos: Vec2, pub links: Vec<(u32, f32)> }

/// A quick hash for the numbers of a square. The usual one guards against attacks and is four times slower.
#[derive(Clone, Copy, Default)]
pub(crate) struct Quick(u64);
impl std::hash::Hasher for Quick {
    fn finish(&self) -> u64 {
        self.0 ^ self.0 >> 29
    }
    fn write(&mut self, bytes: &[u8]) {
        bytes.iter().for_each(|b| self.write_i32(*b as i32));
    }
    fn write_i32(&mut self, n: i32) {
        self.0 = (self.0.rotate_left(23) ^ n as u32 as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    }
}
pub(crate) type Grid = HashMap<(i32, i32), Near, std::hash::BuildHasherDefault<Quick>>;

/// Which slabs, props and walls lie in a square of `CELL` metres.
#[derive(Default)]
pub(crate) struct Near { pub slabs: Vec<u32>, pub props: Vec<u32>, pub edges: Vec<u32> }
pub(crate) const CELL: f32 = 12.0;
pub(crate) fn cell(p: Vec2) -> (i32, i32) {
    ((p.x / CELL).floor() as i32, (p.y / CELL).floor() as i32)
}

/// What a desk, a console or a hatch is good for.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Use {
    /// One of the pages of a station.
    Page(usize),
    /// Back to the ship and out into space.
    Launch,
    /// Travel along on a ship that carries a whole harbour.
    Ride,
    /// Back to the controls of the own ship.
    Helm,
    /// One of the pages of the ship computer.
    Ship(usize),
    Chart,
    /// Through the gate of a land station, onto the ground, or out of a house.
    Outside,
    /// To the next floor of a house.
    Lift,
    /// A game for the pilot.
    Play,
}

#[derive(Clone, Debug)]
pub struct Desk { pub what: Use, pub pos: Vec2, pub spot: Vec2, pub title: &'static str, pub verb: &'static str, pub person: Option<Person> }

/// Somebody on the deck. Those with a post stay there.
#[derive(Clone, Debug)]
pub struct Folk { pub faction: Faction, pub look: u8, pub pos: Vec2, pub face: f32, pub steps: f32, pub moving: bool, pub(crate) path: Vec<Vec2>, pub(crate) wait: f32, pub(crate) post: bool, pub(crate) room: usize,
    /// On the own ship: number of the officer, or `HAND` and more for the hands.
    pub crew: Option<usize>, pub name: String, pub home: usize,
    /// The room where they were sent, and how well they feel, 0 to 1.
    pub job: Option<usize>, pub health: f32,
    /// Carries a weapon in the open, and seconds until it fires again.
    pub armed: Option<Arm>, pub(crate) gun: f32,
    /// What they do now, and the seat that they use or walk to.
    pub pose: Pose, pub(crate) seat: Option<usize>,
    /// Who they are; see `who`.
    pub seed: u64, pub role: Role,
    /// Busy with somebody or something for so many seconds, and seconds since the pilot was greeted.
    pub(crate) hold: f32, pub(crate) greeted: f32,
    /// Speed on foot or on a tram, metres per second.
    pub pace: f32,
    /// The nearest they have been to the next corner, for how long they have not come nearer, and seconds until they look
    /// whether they can cut that corner.
    pub(crate) best: f32, pub(crate) stall: f32, pub(crate) look_out: f32,
    /// How long the pilot has held them up, in seconds that fade, and how loudly they have complained about it.
    pub vexed: f32, pub(crate) fret: u8,
}

/// Crew without a name of their own have numbers from here on.
pub const HAND: usize = 100;

impl Folk {
    pub fn new(faction: Faction, look: u8, pos: Vec2, room: usize) -> Folk {
        Folk { faction, look, pos, face: 0.0, steps: 0.0, moving: false, path: vec![], wait: 0.0, post: false, room, crew: None, name: String::new(), home: room, job: None, health: 1.0, armed: None, gun: 0.0, pose: Pose::Stand, seat: None, seed: 0, role: Role::Settler, hold: 0.0, greeted: 99.0, pace: 0.0, best: f32::MAX, stall: 0.0, look_out: 0.0, vexed: 0.0, fret: 0 }
    }
    /// Name, rank and home, made up from the seed whenever somebody asks.
    pub fn who(&self) -> Person {
        Person::new(self.seed, self.faction, self.role)
    }
    pub fn mind(&self) -> crate::mind::Mind {
        crate::mind::Mind::of(self.faction, self.seed)
    }
    /// Turns the body and moves the legs for a step.
    fn stride(&mut self, go: Vec2, walk: f32, dt: f32) {
        if go.length() > 1e-5 {
            self.face += crate::ship::wrap(go.to_angle() - self.face) * (1.0 - (-dt * 9.0).exp());
        }
        self.steps += go.length().min(walk * 1.2 * dt);
    }
    pub fn idle(&self) -> bool {
        self.path.is_empty() && self.job.is_none() && self.hold <= 0.0
    }
}

/// What is broken in a room of the own ship, each from 0 to 1.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Wound { pub wear: f32, pub fire: f32, pub breach: f32 }

impl Wound {
    pub fn any(&self) -> bool {
        self.wear > 0.0 || self.fire > 0.0 || self.breach > 0.0
    }
    /// How badly the room needs somebody.
    pub fn need(&self) -> f32 {
        self.fire * 3.0 + self.breach * 2.0 + self.wear
    }
}

/// Crew without rank.
pub fn hands(hull: Hull) -> usize {
    [0, 1, 1, 3, 4, 5, 6, 9, 11, 14][hull as usize]
}

/// The rooms of a ship besides reactor, corridor and controls.
fn layout(hull: Hull, faction: Faction) -> Vec<Room> {
    use Room::*;
    let mut rooms = match hull {
        Hull::Drone => vec![Shields, Air],
        Hull::Fighter => vec![Quarters, Weapons, Shields, Air],
        Hull::Sloop => vec![Quarters, Hold, Shields, Weapons, Air, Airlock],
        Hull::Freighter => vec![Quarters, Hold, Mess, Hold, Shields, Hold, Air, Airlock],
        Hull::Frigate => vec![Quarters, Mess, Sickbay, Hold, Shields, Weapons, Air, Airlock],
        Hull::Destroyer => vec![Quarters, Mess, Sickbay, Hold, Shields, Weapons, Air, Airlock, Weapons, Lab],
        Hull::Cruiser => vec![Quarters, Mess, Sickbay, Hold, Shields, Weapons, Air, Airlock, Weapons, Lab, Hold, Quarters],
        Hull::Battleship => vec![Quarters, Mess, Sickbay, Hold, Shields, Weapons, Air, Airlock, Weapons, Lab, Shields, Quarters],
        Hull::Capital => vec![Quarters, Mess, Sickbay, Hold, Shields, Weapons, Air, Airlock, Weapons, Lab, Shields, Quarters, Hold, Air],
        Hull::Titan => vec![Quarters, Mess, Sickbay, Hold, Shields, Weapons, Air, Airlock, Weapons, Lab, Shields, Quarters, Hold, Air, Weapons, Quarters],
    };
    let mut r = Rng(derive(0x1A10, hull as u64 * 3 + faction as u64));
    for i in (1..rooms.len()).rev() {
        rooms.swap(i, r.below(i + 1));
    }
    rooms
}
/// The rooms of a ship in the order of the zones of its deck.
pub fn rooms_of(hull: Hull, faction: Faction) -> Vec<Room> {
    let mut v = vec![Room::Engines, Room::Hall, if hull < Hull::Freighter { Room::Cockpit } else { Room::Bridge }];
    v.extend(layout(hull, faction));
    v
}

/// Which place this is; a new one is built when it changes.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Site { Station { system: usize, body: usize, hull: Hull }, Own(Hull, Faction),
    /// A floor of a building in a town: number of the building, what it is, and the floor from 0.
    House { id: u64, kind: crate::indoors::House, floor: u8 } }

/// The ship of the player in the hangar, nose to the left.
#[derive(Clone, Copy, Debug)]
pub struct Moored { pub pos: Vec2, pub long: f32, pub hull: Hull, pub faction: Faction }

impl Moored {
    /// How far the ship with its wings and engines reaches up and down at a place along it; nothing beyond bow and stern.
    pub fn reach(&self, x: f32) -> Option<(f32, f32)> {
        let (a, b) = profile(&SPANS, self.hull, self.faction, (x - self.pos.x) / (self.long * 1.04) + 0.5)?;
        // Nose to the left, so what is on the right of the pilot lies above
        Some((b * self.long * 0.52, a * self.long * 0.52))
    }
    pub(crate) fn holds(&self, p: Vec2, more: f32) -> bool {
        let d = p.y - self.pos.y;
        [-more, 0.0, more].iter().any(|m| self.reach(p.x + m).is_some_and(|(up, down)| d > -up - more && d < down + more))
    }
}
/// Left and right reach of a hull, from 0 at the bow to 1 at the stern, as a part of half its length.
pub fn outline(hull: Hull, faction: Faction, k: f32) -> Option<(f32, f32)> {
    profile(&OUTLINES, hull, faction, k)
}
fn profile(table: &[[(f32, f32); 64]; 30], hull: Hull, faction: Faction, k: f32) -> Option<(f32, f32)> {
    let line = &table[hull as usize * 3 + faction as usize];
    let f = k * 63.0;
    if !(0.0..=63.0).contains(&f) {
        return None;
    }
    let (i, t) = ((f as usize).min(62), f.fract());
    // Between the hull and its engines a picture may show a gap; the frame runs through it
    let at = |i: usize| {
        let there = |p: &(f32, f32)| p.0 + p.1 > 0.01;
        let ends = (line[..=i].iter().rev().find(|p| there(p)), line[i..].iter().find(|p| there(p)));
        match ends { (Some(a), Some(b)) => (a.0.min(b.0), a.1.min(b.1)), _ => (0.0, 0.0) }
    };
    let (a, b) = (at(i), at(i + 1));
    let r = (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t);
    (r.0 + r.1 > 0.01).then_some(r)
}

pub struct Deck {
    pub site: Site,
    pub faction: Faction,
    /// The smallest box around all floors.
    pub bounds: Rect,
    pub slabs: Vec<Slab>,
    pub edges: Vec<Edge>,
    pub zones: Vec<Zone>,
    pub props: Vec<Prop>,
    pub lamps: Vec<Lamp>,
    pub desks: Vec<Desk>,
    pub seats: Vec<Seat>,
    pub folk: Vec<Folk>,
    pub nodes: Vec<Node>,
    pub(crate) grid: Grid,
    /// Where the ship of the player stands, if it fits inside.
    pub ship: Option<Moored>,
    /// Where it waits outside otherwise: the lock, and the direction out of it.
    pub berth: Option<(Vec2, Vec2)>,
    /// On the own ship: length of the hull around the rooms. Larger than life for the smallest ones.
    pub long: f32,
    pub pos: Vec2,
    pub vel: Vec2,
    pub face: f32,
    pub steps: f32,
    pub time: f32,
    /// Where the pilot walks by themselves after a tap on the map, and how fast.
    pub path: Vec<Vec2>,
    pub pace: f32,
    /// Health of the pilot, 0 to 1, and whoever fights on board.
    pub health: f32,
    pub fray: Fray,
    pub social: crate::social::Social,
    /// Share of the people who belong to the faction of the place, and how many come and go.
    pub(crate) mix: f32,
    pub(crate) crowd: usize,
    pub(crate) rng: Rng,
}

pub(crate) fn half(kind: &str) -> Vec2 {
    let k = if matches!(kind, "table" | "plant1" | "plant2" | "tree") { 0.36 } else { 0.46 };
    PROPS.iter().chain(&CITY).find(|p| p.0 == kind).map_or(Vec2::splat(0.5), |p| vec2(p.5, p.5 * p.4 as f32 / p.3 as f32) * k)
}

/// Follows a path without stopping at its corners. On long straight runs of a tram line the speed rises, and falls in time.
fn glide(d: &Deck, pos: &mut Vec2, path: &mut Vec<Vec2>, pace: &mut f32, walk: f32, dt: f32) -> Vec2 {
    let mut left = 0.0;
    if d.swift(*pos) {
        let (mut p, mut way) = (*pos, Vec2::ZERO);
        for q in path.iter() {
            let go = (*q - p).normalize_or_zero();
            if way != Vec2::ZERO && go.dot(way) < 0.85 || !d.swift(*q) {
                break;
            }
            left += p.distance(*q);
            (p, way) = (*q, if go == Vec2::ZERO { way } else { go });
        }
    }
    let most = if left > 40.0 || *pace > walk * 1.2 { (walk + left * 0.9).min(300.0) } else { walk };
    *pace = if *pace < walk { walk } else { *pace + (*pace * 1.1 + 2.0) * dt }.min(most);
    let (mut go, start) = (*pace * dt, *pos);
    while let Some(next) = path.first().copied() {
        let far = next.distance(*pos);
        if far > go {
            *pos += (next - *pos) / far * go;
            break;
        }
        go -= far;
        *pos = next;
        path.remove(0);
    }
    *pos - start
}

impl Deck {
    /// What people call a room here: a house has other words for some of them than a station.
    pub fn title(&self, room: Room) -> &'static str {
        if !matches!(self.site, Site::House { .. }) { return room.name() }
        match room {
            Room::Hall => "Corridor",
            Room::Office => "Office",
            Room::Mess => "Canteen",
            Room::Hold => "Store",
            Room::Homes | Room::Quarters => "Flat",
            Room::Lounge => "Club room",
            Room::Missions => "Agency",
            Room::Outfitting => "Workshop",
            Room::Air => "Air plant",
            Room::Market => "Shop",
            _ => room.name(),
        }
    }
    /// Whether there is floor.
    pub fn open(&self, p: Vec2) -> bool {
        self.grid.get(&cell(p)).is_some_and(|n| n.slabs.iter().any(|i| { let s = &self.slabs[*i as usize]; s.bounds.contains(p) && s.shape.contains(p) }))
    }
    pub(crate) fn slab(&self, p: Vec2) -> impl Iterator<Item = &Slab> {
        self.grid.get(&cell(p)).into_iter().flat_map(|n| n.slabs.iter()).map(|i| &self.slabs[*i as usize]).filter(move |s| s.bounds.contains(p) && s.shape.contains(p))
    }
    /// The floor that one sees at a place: that of a street before that of a threshold.
    pub fn slab_at(&self, p: Vec2) -> Option<usize> {
        let list = &self.grid.get(&cell(p))?.slabs;
        list.iter().map(|i| *i as usize).filter(|i| self.slabs[*i].bounds.contains(p) && self.slabs[*i].shape.contains(p)).max_by_key(|i| (self.zones[self.slabs[*i].zone].room.open(), *i))
    }
    /// Floors and walls that may be visible between two corners.
    pub fn in_view(&self, low: Vec2, high: Vec2) -> Vec<usize> {
        let view = Rect::new(low.x - 3.0, low.y - 3.0, high.x - low.x + 6.0, high.y - low.y + 6.0);
        (0..self.slabs.len()).filter(|i| self.slabs[*i].bounds.overlaps(&view)).collect()
    }
    pub fn edges_in(&self, low: Vec2, high: Vec2) -> Vec<u32> {
        self.near((low + high) * 0.5, (high - low).max_element() * 0.5 + 2.0, |n| &n.edges).collect()
    }
    pub fn swift(&self, p: Vec2) -> bool {
        self.slab(p).any(|s| s.swift)
    }
    /// The room at a place; a doorway belongs to its room.
    pub fn zone(&self, p: Vec2) -> Option<usize> {
        let mut found = None;
        for s in self.slab(p) {
            if !self.zones[s.zone].room.open() {
                return Some(s.zone);
            }
            found = Some(s.zone);
        }
        found
    }
    /// The box around one district, without the tram lines, or around the rooms near a place on a long ship.
    pub fn part(&self, part: u8, by: Vec2) -> Rect {
        let list = self.slabs.iter().filter(|s| self.zones[s.zone].part == part && self.zones[s.zone].room != Room::Line && !s.swift);
        let near = list.filter(|s| matches!(self.site, Site::Station { .. }) || s.bounds.center().distance(by) < 75.0);
        near.map(|s| s.bounds).reduce(|a, b| a.combine_with(b)).unwrap_or(self.bounds)
    }
    /// Whether a person can stand here.
    pub fn free(&self, p: Vec2) -> bool {
        const D: f32 = BODY * 0.72;
        [(BODY, 0.0), (-BODY, 0.0), (0.0, BODY), (0.0, -BODY), (D, D), (-D, D), (D, -D), (-D, -D)].iter().all(|(x, y)| self.open(p + vec2(*x, *y)))
            && !self.near(p, 2.0, |n| &n.props).any(|i| self.props[i as usize].block().holds(p, BODY * 0.8))
            && !self.ship.is_some_and(|s| s.holds(p, BODY))
    }
    /// Where others want to pass, and nobody should stop.
    pub(crate) fn doorway(&self, p: Vec2) -> bool {
        self.zones.iter().any(|z| z.door.is_some_and(|q| q.distance(p) < 1.6))
    }
    /// Whatever lies in the squares around a place.
    pub(crate) fn near<'a>(&'a self, p: Vec2, far: f32, what: impl Fn(&'a Near) -> &'a Vec<u32> + 'a) -> impl Iterator<Item = u32> + 'a {
        let ((x0, y0), (x1, y1)) = (cell(p - far), cell(p + far));
        (y0..=y1).flat_map(move |y| (x0..=x1).map(move |x| (x, y))).filter_map(|c| self.grid.get(&c)).flat_map(move |n| what(n).iter().copied())
    }
    /// Whether one can walk from one place straight to another.
    pub fn walkable(&self, a: Vec2, b: Vec2) -> bool {
        let n = (a.distance(b) / 0.3).ceil().max(1.0) as i32;
        (0..=n).all(|i| self.free(a.lerp(b, i as f32 / n as f32)))
    }
    /// The desk within reach, with people before consoles.
    pub fn at_hand(&self) -> Option<usize> {
        let near = |d: &Desk| d.spot.distance(self.pos).min(d.pos.distance(self.pos));
        (0..self.desks.len()).filter(|i| near(&self.desks[*i]) < REACH).min_by(|a, b| near(&self.desks[*a]).total_cmp(&near(&self.desks[*b])))
    }
    /// A place in a room where somebody can stand. Of a long street only the part near `by` counts.
    pub(crate) fn somewhere(&mut self, zone: usize, by: Vec2) -> Option<Vec2> {
        let list: Vec<usize> = (0..self.slabs.len()).filter(|i| self.slabs[*i].zone == zone && self.slabs[*i].shape.size().min_element() > 1.0).collect();
        if list.is_empty() {
            return None;
        }
        // In a small room, near the door or where somebody else is going will do as well
        let mut tight = None;
        for _ in 0..24 {
            let s = &self.slabs[self.rng.pick(&list)].shape;
            let (low, high) = if s.size().max_element() > 60.0 { s.window(by, 30.0) } else { (Vec2::ZERO, Vec2::ONE) };
            let p = s.point(self.rng.range(low.x, high.x), self.rng.range(low.y.max(0.08), high.y.min(0.92)));
            if self.free(p) && self.folk.iter().all(|f| f.pos.distance(p) > 0.9) && self.desks.iter().all(|d| d.spot.distance(p) > 1.0) {
                if !self.doorway(p) && self.folk.iter().all(|f| f.path.last().is_none_or(|q| q.distance(p) > 0.9)) {
                    return Some(p);
                }
                tight = tight.or(Some(p));
            }
        }
        tight
    }
    pub(crate) fn spot(&mut self, zone: usize) -> Option<Vec2> {
        let hub = self.zones.get(zone)?.hub;
        self.somewhere(zone, hub)
    }

    /// `push` is the direction of the stick, with a length up to 1.
    pub fn step(&mut self, push: Vec2, dt: f32) {
        self.time += dt;
        let before = self.pos;
        if push.length() > 0.1 {
            // The stick takes over from a path
            self.path.clear();
            // Whoever keeps going on a tram line rides faster and faster
            let fast = self.swift(self.pos) && self.vel.length() > WALK * 0.7;
            self.pace = if fast { (self.pace.max(WALK) + self.pace.max(WALK) * 0.9 * dt * push.length()).min(70.0) } else { (self.pace - self.pace * 5.0 * dt).max(WALK) };
        } else if self.path.is_empty() {
            self.pace = (self.pace - self.pace * 5.0 * dt).max(WALK);
        }
        if self.path.is_empty() {
            self.vel += (push.clamp_length_max(1.0) * self.pace - self.vel) * (1.0 - (-dt * 12.0).exp());
            // In small steps, and along each axis alone, so that one slides along a wall
            let n = (self.vel.length() * dt / 0.25).ceil().max(1.0);
            let go = self.vel * dt / n;
            for _ in 0..n as i32 {
                let next = [go, vec2(go.x, 0.0), vec2(0.0, go.y), go.rotate(Vec2::from_angle(0.9)) * 0.6, go.rotate(Vec2::from_angle(-0.9)) * 0.6].into_iter().map(|d| self.pos + d).find(|p| p.distance_squared(self.pos) > 1e-9 && self.free(*p));
                match next {
                    Some(p) => self.pos = p,
                    None => { self.pace = WALK; break }
                }
            }
        } else {
            let (mut pos, mut path, mut pace) = (self.pos, std::mem::take(&mut self.path), self.pace);
            let go = glide(self, &mut pos, &mut path, &mut pace, WALK, dt);
            (self.pos, self.path, self.pace) = (pos, path, pace);
            self.vel = if self.path.is_empty() { Vec2::ZERO } else { go / dt.max(1e-4) };
        }
        if self.vel.length() > 0.2 {
            let turn = crate::ship::wrap(self.vel.to_angle() - self.face);
            self.face += turn * (1.0 - (-dt * 14.0).exp());
        }
        self.steps += self.pos.distance(before).min(WALK * 1.2 * dt);
        for i in 0..self.folk.len() {
            self.move_folk(i, dt);
        }
        self.keep_apart(dt);
        crate::social::step(self, dt);
    }

    /// Some of the people here are old acquaintances of the pilot.
    pub(crate) fn invite(&mut self, who: &[(u64, Faction, Role)]) {
        let mut free: Vec<usize> = (0..self.folk.len()).filter(|i| { let f = &self.folk[*i]; !f.post && f.crew.is_none() }).collect();
        free.sort_by(|a, b| self.folk[*a].pos.distance(self.pos).total_cmp(&self.folk[*b].pos.distance(self.pos)));
        for (i, (seed, faction, role)) in free.into_iter().zip(who.iter().take(4)) {
            let f = &mut self.folk[i];
            (f.seed, f.faction, f.role) = (*seed, *faction, *role);
        }
    }

    /// Nobody walks through anybody. Whoever meets somebody steps aside, to the right if they come head-on; those who sit,
    /// lie or work behind a counter stay where they are.
    fn keep_apart(&mut self, dt: f32) {
        let fixed = |f: &Folk| f.post || f.seat.is_some_and(|_| f.path.is_empty()) || f.pose == Pose::Lie;
        let rides = |f: &Folk| f.pace > 6.5;
        // Only those in view matter
        let list: Vec<usize> = (0..self.folk.len()).filter(|i| { let f = &self.folk[*i]; f.pos.distance_squared(self.pos) < 1600.0 && !rides(f) }).collect();
        let give = |gap: Vec2, way: Vec2| { let out = gap.normalize_or(Vec2::X); if way.dot(out) < -0.5 { (out - way.perp() * 0.9).normalize_or(out) } else { out } };
        let most = 2.6 * dt;
        for (n, &a) in list.iter().enumerate() {
            for &b in &list[n + 1..] {
                let gap = self.folk[a].pos - self.folk[b].pos;
                let deep = APART - gap.length();
                if deep <= 0.0 || fixed(&self.folk[a]) && fixed(&self.folk[b]) {
                    continue;
                }
                for (i, sign) in [(a, 1.0), (b, -1.0)] {
                    let f = &self.folk[i];
                    if fixed(f) { continue }
                    let way = f.path.first().map_or(Vec2::ZERO, |p| (*p - f.pos).normalize_or_zero());
                    let go = give(gap * sign, way) * deep.min(most);
                    // Out of a corner along the wall, if not straight away from the other
                    if let Some(next) = [0.0, 1.0, -1.0, 1.6, -1.6].iter().map(|t| f.pos + Vec2::from_angle(*t).rotate(go)).find(|p| self.free(*p)) { self.folk[i].pos = next }
                }
            }
        }
        if self.vel.length() > 8.0 {
            return;
        }
        for &i in &list {
            let gap = self.folk[i].pos - self.pos;
            let deep = APART - gap.length();
            if deep <= 0.0 {
                continue;
            }
            // Nobody likes to be pushed around
            if self.vel.length() > 0.4 && !self.folk[i].post { self.folk[i].vexed += dt * 1.8 }
            let f = &self.folk[i];
            // People make room if they can, and otherwise the pilot has to
            let next = f.pos + give(gap, -self.vel.normalize_or_zero()) * deep.min(most * 0.6);
            if !fixed(f) && self.free(next) { self.folk[i].pos = next }
            let gap = self.pos - self.folk[i].pos;
            let deep = APART - gap.length();
            let next = self.pos + gap.normalize_or(Vec2::X) * deep;
            if deep > 0.0 && self.path.is_empty() && self.free(next) { self.pos = next }
        }
    }

    fn move_folk(&mut self, i: usize, dt: f32) {
        let f = &mut self.folk[i];
        f.hold = (f.hold - dt).max(0.0);
        f.greeted += dt;
        let near = f.pos.distance(self.pos);
        if f.path.is_empty() {
            f.moving = false;
            f.pace = 0.0;
            if let Some(s) = f.seat.map(|s| self.seats[s]) {
                // Down onto the seat
                f.pos = f.pos.lerp(s.pos, 1.0 - (-dt * 6.0).exp());
                f.face += crate::ship::wrap(s.face - f.face) * (1.0 - (-dt * 8.0).exp());
                f.pose = if s.pos.distance(f.pos) < 0.3 { s.pose } else { Pose::Stand };
            } else if f.post && f.job.is_none() && f.hold <= 0.0 && near < 3.6 {
                // Whoever works here looks up when somebody comes
                let turn = crate::ship::wrap((self.pos - f.pos).to_angle() - f.face);
                f.face += turn * (1.0 - (-dt * 5.0).exp());
            }
            return;
        }
        let ahead = (f.path[0] - f.pos).normalize_or_zero();
        f.pose = Pose::Stand;
        // Somebody who stands in the way for long gets to hear about it
        if near < 1.25 && ahead.dot(self.pos - f.pos) > 0.0 && self.vel.length() < 8.0 { f.vexed += dt * 1.35 }
        let walk = if f.job.is_some() { 3.1 } else if f.crew.is_some() { 1.25 + (i % 5) as f32 * 0.14 } else { 1.42 * f.mind().pace * if f.fret > 1 { 1.35 } else { 1.0 } };
        let (pos, pace) = (f.pos, f.pace);
        // Those who go the same way ride along; only who stands there or comes towards them is in the way
        let blocks = |o: &Folk| o.pace < 6.5 && o.pos.distance_squared(pos) < 3.0 && ahead.dot(o.pos - pos) > 0.0 && (!o.moving || ahead.dot(Vec2::from_angle(o.face)) < 0.3);
        let alone = |d: &Deck| near > 2.5 && !d.folk.iter().enumerate().any(|(j, o)| j != i && blocks(o));
        if pace > 6.5 || self.swift(pos) && alone(self) {
            // On the tram nobody is in the way
            let f = &mut self.folk[i];
            let (mut pos, mut path, mut pace) = (f.pos, std::mem::take(&mut f.path), f.pace);
            let go = glide(self, &mut pos, &mut path, &mut pace, walk, dt);
            let f = &mut self.folk[i];
            (f.pos, f.path, f.pace, f.moving, f.best, f.stall) = (pos, path, pace, true, f32::MAX, 0.0);
            f.stride(go, walk, dt);
            return;
        }
        if self.corner(i, dt) {
            self.folk[i].path.clear();
            self.folk[i].moving = false;
            return;
        }
        let way = self.steer(i, walk, dt);
        let f = &mut self.folk[i];
        let left = f.path[0].distance(f.pos);
        (f.pace, f.moving) = (walk, way != Vec2::ZERO);
        // The last step ends at the goal and not behind it
        let go = way * (walk * dt).min(left);
        f.pos += go;
        f.stride(go, walk, dt);
    }

    /// Goes on to the next corner of the path as soon as the way there is free: many people pass the same corner, and they
    /// need not all step on the same spot. `true` when they have arrived, or give up because there is no getting through.
    fn corner(&mut self, i: usize, dt: f32) -> bool {
        let f = &mut self.folk[i];
        f.look_out -= dt;
        let left = f.path[0].distance(f.pos);
        if f.best == f32::MAX {
            // A new corner says nothing yet about whether they get on
            f.best = left;
        } else if left < f.best - 0.08 {
            // Half a metre makes up for a second lost
            (f.stall, f.best) = ((f.stall - (f.best - left) * 2.0).max(0.0), left);
        }
        f.stall += dt * 0.5;
        let look = f.look_out <= 0.0;
        if look { f.look_out = 0.12 }
        let (pos, last) = (f.pos, f.path.len() == 1);
        if left < 0.04 {
            f.path.remove(0);
            f.best = f32::MAX;
            return last;
        }
        // Each cuts corners a little differently
        let near = 0.9 + (f.seed % 5) as f32 * 0.35;
        if !last && look && left < near {
            let next = f.path[1];
            if self.walkable(pos, pos + (next - pos).clamp_length_max(12.0)) {
                let f = &mut self.folk[i];
                f.path.remove(0);
                f.best = f32::MAX;
                return false;
            }
        }
        // Somebody stands where they wanted to sit or work: something else, then
        if let Some(s) = self.folk[i].seat.filter(|_| last && look && left < 1.0).map(|s| self.seats[s].pos) {
            if s.distance(self.pos) < 0.6 || self.folk.iter().enumerate().any(|(j, o)| j != i && o.pos.distance(s) < 0.6) {
                (self.folk[i].seat, self.folk[i].wait) = (None, 0.4);
                return true;
            }
        }
        // Somebody else is already there
        if last && look && left < 1.0 && self.folk[i].job.is_none() {
            let goal = self.folk[i].path[0];
            if goal.distance(self.pos) < APART || self.folk.iter().enumerate().any(|(j, o)| j != i && o.pos.distance(goal) < APART * 0.9) {
                return true;
            }
        }
        let f = &mut self.folk[i];
        // Whoever is held up by the pilot tries for longer, long enough to say what they think
        let patience = if f.pos.distance(self.pos) < 1.8 { 6.0 } else { 2.0 };
        if f.stall > patience && f.job.is_none() {
            (f.stall, f.best, f.seat, f.wait) = (0.0, f32::MAX, None, 0.5 + (f.seed % 4) as f32 * 0.5);
            return true;
        }
        if f.stall > 0.7 && f.stall % 0.7 < dt * 0.5 {
            // Pushed off the path: a new way from here
            let to = f.path[f.path.len() - 1];
            let way = self.route(pos, to);
            if !way.is_empty() { (self.folk[i].path, self.folk[i].best) = (way, f32::MAX) }
        }
        false
    }

    /// The direction of the next step, with a length up to 1. People see each other coming and go around in time, to the
    /// right if they meet head-on; without room they wait.
    fn steer(&self, i: usize, walk: f32, dt: f32) -> Vec2 {
        const TURNS: [f32; 11] = [0.0, 0.3, -0.3, 0.65, -0.65, 1.05, -1.05, 1.5, -1.5, 2.2, -2.2];
        /// Seconds they look ahead.
        const AHEAD: f32 = 1.4;
        let f = &self.folk[i];
        let want = (f.path[0] - f.pos).normalize_or(Vec2::X);
        let mut others = [(Vec2::ZERO, Vec2::ZERO); 10];
        let mut n = 0;
        let mut see = |pos: Vec2, vel: Vec2| {
            let gap = pos - f.pos;
            if n < others.len() && gap.length_squared() < 6.8 { others[n] = (gap, vel); n += 1 }
        };
        see(self.pos, self.vel);
        for (j, o) in self.folk.iter().enumerate() {
            if j != i && o.pace < 6.5 { see(o.pos, if o.moving { Vec2::from_angle(o.face) * o.pace } else { Vec2::ZERO }) }
        }
        // Exactly the step that they will take, and a little more in case the next frame takes longer
        let clear = |go: Vec2| self.free(f.pos + go * walk * dt) && self.free(f.pos + go * (walk * dt * 1.3).max(0.04));
        if !self.free(f.pos) {
            // Up from a seat, or squeezed against something: out of there first
            return want;
        }
        if n == 0 && clear(want) {
            return want;
        }
        let (mut best, mut way) = (-0.25, Vec2::ZERO);
        for t in TURNS {
            let go = Vec2::from_angle(t).rotate(want);
            // A little to the right, and rather on than back and forth
            let mut good = t.cos() + if t > 0.0 { 0.05 } else { 0.0 } + 0.14 * go.dot(Vec2::from_angle(f.face));
            for (gap, vel) in &others[..n] {
                let v = go * walk - *vel;
                let when = (gap.dot(v) / v.length_squared().max(0.01)).clamp(0.0, AHEAD);
                let miss = (*gap - v * when).length();
                // Away from somebody is always fine
                if when > 0.0 && miss < APART { good -= (0.35 + (APART - miss) / APART) * 1.9 * (1.15 - when / AHEAD) }
            }
            if good <= best || !clear(go) { continue }
            // Along a wall rather than against it
            if !self.free(f.pos + go * 0.25) { good -= 0.45 }
            if good > best { (best, way) = (good, go) }
        }
        way
    }

    /// Sends somebody to a room, or to a seat.
    pub(crate) fn send(&mut self, i: usize, to: Vec2, zone: usize) {
        let from = self.rise(i);
        let path = self.route(from, to);
        let f = &mut self.folk[i];
        (f.path, f.room, f.best, f.stall) = (path, zone, f32::MAX, 0.0);
    }
    pub(crate) fn sit(&mut self, i: usize, seat: usize) {
        let s = self.seats[seat];
        self.send(i, s.way, s.zone);
        // Without a way there they stay where they are
        if !self.folk[i].path.is_empty() {
            self.folk[i].seat = Some(seat);
        }
    }
    /// Up from a seat; returns where the way begins.
    pub(crate) fn rise(&mut self, i: usize) -> Vec2 {
        let f = &mut self.folk[i];
        f.pose = Pose::Stand;
        match f.seat.take().map(|s| self.seats[s]) {
            Some(s) if s.pos.distance(f.pos) < 0.6 => { f.pos = s.way; s.way }
            _ => f.pos,
        }
    }
    pub(crate) fn seat_free(&self, seat: usize) -> bool {
        !self.folk.iter().any(|f| f.seat == Some(seat)) && self.seats[seat].pos.distance(self.pos) > 0.8
    }

    /// Sends the pilot to a room on foot.
    pub fn walk_to(&mut self, zone: usize) {
        let here = |d: &&Desk| self.zone(d.spot) == Some(zone);
        let desk = self.desks.iter().filter(|d| d.person.is_some()).find(here).or_else(|| self.desks.iter().find(here)).map(|d| d.spot);
        if let Some(to) = desk.or_else(|| self.zones.get(zone).map(|z| z.hub)) {
            self.path = self.route(self.pos, to);
            // Squeezed between things: first out to the nearest point of the net
            if self.path.is_empty() {
                if let Some(p) = self.nodes.iter().map(|n| n.pos).min_by(|a, b| a.distance(self.pos).total_cmp(&b.distance(self.pos))) {
                    self.path = self.route(p, to);
                    self.path.insert(0, p);
                }
            }
        }
    }

    /// Points of the net that can be seen from a place, the nearest first.
    fn ways(&self, p: Vec2) -> Vec<(usize, f32)> {
        let mut all: Vec<(usize, f32)> = self.nodes.iter().enumerate().map(|(i, n)| (i, n.pos.distance(p))).filter(|n| n.1 < 200.0).collect();
        // The nearest places first. In a corner next to a crowded room they may all be behind the wall, so then farther ones
        let mut done = 0;
        while done < all.len() {
            let most = (all.len() - done).min(if done == 0 { 24 } else { 96 });
            let rest = &mut all[done..];
            rest.select_nth_unstable_by(most - 1, |a, b| a.1.total_cmp(&b.1));
            rest[..most].sort_by(|a, b| a.1.total_cmp(&b.1));
            let v: Vec<(usize, f32)> = rest[..most].iter().copied().filter(|(i, far)| *far < 0.1 || self.walkable(p, self.nodes[*i].pos)).take(4).collect();
            if !v.is_empty() {
                return v;
            }
            done += most;
        }
        vec![]
    }
    pub(crate) fn reachable(&self, p: Vec2) -> bool {
        !self.ways(p).is_empty()
    }
    /// The way on foot from one place to another, without the place where it begins. Empty if there is none.
    pub(crate) fn route(&self, from: Vec2, to: Vec2) -> Vec<Vec2> {
        if from.distance(to) < 30.0 && self.walkable(from, to) {
            return vec![to];
        }
        let ends = self.ways(to);
        let mut far = vec![f32::MAX; self.nodes.len()];
        let mut back = vec![u32::MAX; self.nodes.len()];
        // Largest first in the heap, so distances are negative. Centimetres are exact enough
        let mut heap = BinaryHeap::new();
        for (i, d) in self.ways(from) {
            far[i] = d;
            heap.push((-(d * 100.0) as i64, i as u32));
        }
        let (mut best, mut last) = (f32::MAX, None);
        while let Some((d, i)) = heap.pop() {
            let (d, i) = (-d as f32 / 100.0, i as usize);
            if d > best {
                break;
            }
            if d > far[i] + 0.02 {
                continue;
            }
            if let Some(e) = ends.iter().find(|e| e.0 == i).filter(|e| far[i] + e.1 < best) {
                (best, last) = (far[i] + e.1, Some(i));
            }
            for (j, w) in &self.nodes[i].links {
                let n = far[i] + w;
                if n < far[*j as usize] - 0.001 {
                    far[*j as usize] = n;
                    back[*j as usize] = i as u32;
                    heap.push((-(n * 100.0) as i64, *j));
                }
            }
        }
        if last.is_none() {
            return vec![];
        }
        let mut v = vec![to];
        let mut at = last;
        while let Some(i) = at {
            v.push(self.nodes[i].pos);
            at = (back[i] != u32::MAX).then_some(back[i] as usize);
        }
        v.reverse();
        // Cuts the corners that nobody would walk
        let (mut out, mut here, mut i) = (vec![], from, 0);
        while i < v.len() {
            let mut j = i;
            while j + 1 < v.len() && j < i + 8 && here.distance(v[j + 1]) < 24.0 && self.walkable(here, v[j + 1]) {
                j += 1;
            }
            here = v[j];
            out.push(here);
            i = j + 1;
        }
        out
    }

    /// Moves the fight on board and returns the damage to the pilot.
    pub(crate) fn fight(&mut self, arm: Arm, r: &mut Rng, dt: f32) -> f32 {
        let mut fray = std::mem::take(&mut self.fray);
        let harm = fray.step(self, self.pos, self.face, arm, r, dt);
        self.fray = fray;
        harm
    }

    pub fn paths_len(&self) -> usize {
        self.nodes.len()
    }
    /// Whether every desk and every room can be reached on foot, step by step. For tests.
    pub fn connected(&self) -> Result<(), String> {
        if !self.free(self.pos) {
            return Err(format!("{:?}: the first place is blocked", self.site));
        }
        let goals = self.desks.iter().map(|d| (d.title, d.spot)).chain(self.zones.iter().map(|z| (z.room.name(), z.hub)));
        for (name, goal) in goals {
            let mut p = self.pos;
            let way = self.route(self.pos, goal);
            if way.is_empty() {
                return Err(format!("{:?} {:?}: no way at all to {name} at {goal}", self.site, self.faction));
            }
            for q in way {
                if !self.walkable(p, q) {
                    let n = (p.distance(q) / 0.3).ceil();
                    let bad = (0..=n as i32).map(|i| p.lerp(q, i as f32 / n)).find(|p| !self.free(*p)).unwrap_or(p);
                    let thing = self.props.iter().find(|o| o.block().holds(bad, 0.5)).map_or("a wall", |o| o.kind);
                    return Err(format!("{:?} {:?}: no way to {name}, blocked at {bad} between {p} and {q} by {thing}", self.site, self.faction));
                }
                p = q;
            }
        }
        Ok(())
    }
}

impl Field for Deck {
    fn free(&self, p: Vec2) -> bool {
        Deck::free(self, p)
    }
    fn open(&self, p: Vec2) -> bool {
        Deck::open(self, p)
    }
    fn toward(&self, from: Vec2, to: Vec2) -> Vec2 {
        if self.clear(from, to) && self.walkable(from, to) {
            return to;
        }
        self.route(from, to).first().copied().unwrap_or(to)
    }
}
