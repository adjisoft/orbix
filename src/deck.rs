//! Rooms that the player can walk through: stations, great ships that travel from star to star, and the player's own ship
//! when it is large enough. Plan, furniture, people and movement. No drawing here; see `hall.rs`.
//!
//! Everything is measured in metres from the upper left corner of the plan. One cell is one square metre.

use crate::arms::{Arm, Field, Fray};
use crate::decks::PROPS;
use crate::galaxy::Port;
use crate::kinds::{Faction, Hull};
use crate::people::{Crew, Person, Role};
use crate::rng::{derive, Rng};
use macroquad::math::{vec2, Rect, Vec2};
use std::f32::consts::{FRAC_PI_2, PI};

/// Metres per second. A brisk walk, or long halls would get dull.
const WALK: f32 = 4.6;
/// Half the width of a person.
const BODY: f32 = 0.34;
/// How close somebody or something must be to use it.
const REACH: f32 = 1.7;
/// Ships up to this length stand inside the hangar; longer ones wait outside at an airlock.
pub const INDOORS: f32 = 40.0;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Tile { Void, Wall, Window, Floor, Hangar, Lounge }

impl Tile {
    pub fn open(self) -> bool {
        matches!(self, Tile::Floor | Tile::Hangar | Tile::Lounge)
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Room { Hangar, Hall, Market, Services, Shipyard, Outfitting, Lounge, Missions, Office, Bridge, Engines, Quarters, Mess, Sickbay, Hold, Lab, Cockpit, Shields, Weapons, Air, Airlock, Armoury }

impl Room {
    pub fn name(self) -> &'static str {
        ["Hangar", "Concourse", "Market", "Services", "Shipyard", "Outfitting", "Crew lounge", "Mission office", "Harbourmaster", "Bridge", "Reactor", "Quarters", "Mess", "Sick bay", "Cargo hold", "Laboratory", "Cockpit", "Shield room", "Weapon control", "Life support", "Airlock", "Armoury"][self as usize]
    }
    pub fn icon(self) -> &'static str {
        ["shipyard", "station", "market", "services", "shipyard", "fit", "crew", "mission", "news", "computers", "engine", "commander", "food", "medicine", "cargo", "sample", "computers", "shield", "weapons", "oxygen", "undock", "weapons"][self as usize]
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
            _ => "Part of the ship",
        }
    }
    /// Colour of its lamps, for people who like it warm.
    fn lamp(self) -> [f32; 3] {
        match self {
            Room::Market => [1.0, 0.84, 0.62],
            Room::Services | Room::Hold => [1.0, 0.90, 0.72],
            Room::Lounge => [1.0, 0.58, 0.42],
            Room::Mess | Room::Quarters => [1.0, 0.78, 0.56],
            Room::Shipyard | Room::Bridge | Room::Cockpit | Room::Shields => [0.52, 0.76, 1.0],
            Room::Engines => [0.42, 0.78, 1.0],
            Room::Sickbay | Room::Lab | Room::Air => [0.80, 1.0, 0.96],
            Room::Outfitting | Room::Airlock => [0.90, 0.92, 1.0],
            Room::Weapons | Room::Armoury => [1.0, 0.72, 0.60],
            Room::Missions | Room::Office => [0.94, 0.90, 0.80],
            Room::Hangar => [0.84, 0.90, 1.0],
            Room::Hall => [0.92, 0.95, 1.0],
        }
    }
}

#[derive(Clone, Debug)]
pub struct Zone { pub room: Room, pub area: Rect, pub door: Option<Vec2> }

#[derive(Clone, Copy, Debug)]
pub struct Prop { pub kind: &'static str, pub pos: Vec2, pub turn: f32, half: Vec2 }

#[derive(Clone, Copy, Debug)]
pub struct Lamp { pub pos: Vec2, pub color: [f32; 3], pub reach: f32, pub zone: usize }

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
    /// Through the gate of a land station, onto the ground.
    Outside,
}

#[derive(Clone, Debug)]
pub struct Desk { pub what: Use, pub pos: Vec2, pub spot: Vec2, pub title: &'static str, pub verb: &'static str, pub person: Option<Person> }

/// Somebody on the deck. Those with a post stay there.
#[derive(Clone, Debug)]
pub struct Folk { pub faction: Faction, pub look: u8, pub pos: Vec2, pub face: f32, pub steps: f32, pub moving: bool, pub(crate) path: Vec<Vec2>, wait: f32, post: bool, pub(crate) room: usize,
    /// On the own ship: number of the officer, or `HAND` and more for the hands.
    pub crew: Option<usize>, pub name: String, pub home: usize,
    /// The room where they were sent, and how well they feel, 0 to 1.
    pub job: Option<usize>, pub health: f32,
    /// Carries a weapon in the open, and seconds until it fires again.
    pub armed: Option<Arm>, pub(crate) gun: f32,
}

/// Crew without a name of their own have numbers from here on.
pub const HAND: usize = 100;

impl Folk {
    pub fn new(faction: Faction, look: u8, pos: Vec2, room: usize) -> Folk {
        Folk { faction, look, pos, face: 0.0, steps: 0.0, moving: false, path: vec![], wait: 0.0, post: false, room, crew: None, name: String::new(), home: room, job: None, health: 1.0, armed: None, gun: 0.0 }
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

/// Rooms on both sides of the corridor, width and depth of a room, width of the corridor, length of stern and bow.
#[allow(clippy::type_complexity)]
fn layout(hull: Hull, faction: Faction) -> (Vec<Room>, i32, i32, i32, i32, i32) {
    use Room::*;
    let (mut rooms, wide, rh, hall, stern, bow) = match hull {
        Hull::Drone => (vec![Shields, Air], 4, 3, 2, 4, 4),
        Hull::Fighter => (vec![Quarters, Weapons, Shields, Air], 5, 4, 2, 5, 5),
        Hull::Sloop => (vec![Quarters, Hold, Shields, Weapons, Air, Airlock], 6, 5, 2, 6, 6),
        Hull::Freighter => (vec![Quarters, Hold, Mess, Hold, Shields, Hold, Air, Airlock], 9, 7, 3, 9, 11),
        Hull::Frigate => (vec![Quarters, Mess, Sickbay, Hold, Shields, Weapons, Air, Airlock], 9, 7, 3, 11, 11),
        Hull::Destroyer => (vec![Quarters, Mess, Sickbay, Hold, Shields, Weapons, Air, Airlock, Weapons, Lab], 10, 8, 4, 11, 12),
        Hull::Cruiser => (vec![Quarters, Mess, Sickbay, Hold, Shields, Weapons, Air, Airlock, Weapons, Lab, Hold, Quarters], 10, 8, 4, 11, 12),
        Hull::Battleship => (vec![Quarters, Mess, Sickbay, Hold, Shields, Weapons, Air, Airlock, Weapons, Lab, Shields, Quarters], 13, 11, 6, 15, 16),
        Hull::Capital => (vec![Quarters, Mess, Sickbay, Hold, Shields, Weapons, Air, Airlock, Weapons, Lab, Shields, Quarters, Hold, Air], 13, 11, 6, 15, 16),
        Hull::Titan => (vec![Quarters, Mess, Sickbay, Hold, Shields, Weapons, Air, Airlock, Weapons, Lab, Shields, Quarters, Hold, Air, Weapons, Quarters], 13, 11, 6, 15, 16),
    };
    let mut r = Rng(derive(0x1A10, hull as u64 * 3 + faction as u64));
    for i in (1..rooms.len()).rev() {
        rooms.swap(i, r.below(i + 1));
    }
    (rooms, wide, rh, hall, stern, bow)
}
/// The rooms of a ship in the order of the zones of its deck.
pub fn rooms_of(hull: Hull, faction: Faction) -> Vec<Room> {
    let mut v = vec![Room::Engines, Room::Hall, if hull < Hull::Freighter { Room::Cockpit } else { Room::Bridge }];
    v.extend(layout(hull, faction).0);
    v
}

/// Which place this is; a new one is built when it changes.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Site { Station { system: usize, body: usize, hull: Hull }, Own(Hull, Faction) }

pub struct Deck {
    pub site: Site,
    pub faction: Faction,
    pub w: usize,
    pub h: usize,
    cells: Vec<Tile>,
    pub zones: Vec<Zone>,
    pub props: Vec<Prop>,
    pub lamps: Vec<Lamp>,
    pub desks: Vec<Desk>,
    pub folk: Vec<Folk>,
    /// Where the ship of the player stands, nose to the left, if it fits inside: middle and length.
    pub ship: Option<(Vec2, f32)>,
    pub pos: Vec2,
    pub vel: Vec2,
    pub face: f32,
    pub steps: f32,
    pub time: f32,
    /// Where the pilot walks by themselves after a tap on the map.
    pub path: Vec<Vec2>,
    /// Health of the pilot, 0 to 1, and whoever fights on board.
    pub health: f32,
    pub fray: Fray,
    pub(crate) rng: Rng,
}

fn half(kind: &str) -> Vec2 {
    let k = if matches!(kind, "table" | "plant1" | "plant2") { 0.36 } else { 0.46 };
    PROPS.iter().find(|p| p.0 == kind).map_or(Vec2::splat(0.5), |p| vec2(p.5, p.5 * p.4 as f32 / p.3 as f32) * k)
}
fn around(p: Vec2, h: Vec2) -> Rect {
    Rect::new(p.x - h.x, p.y - h.y, h.x * 2.0, h.y * 2.0)
}
fn swap(h: Vec2, turn: f32) -> Vec2 {
    if turn.sin().abs() > 0.7 { vec2(h.y, h.x) } else { h }
}

struct Build { d: Deck, keep: Vec<Rect>, seed: u64,
    /// Share of the people who belong to the faction of the place.
    mix: f32 }

/// A room as seen from its back wall: x from the middle, y towards the door.
#[derive(Clone, Copy)]
struct Nook { area: Rect, flip: bool }

impl Nook {
    fn at(&self, x: f32, y: f32) -> Vec2 {
        let mid = self.area.x + self.area.w * 0.5;
        if self.flip { vec2(mid - x, self.area.y + self.area.h - y) } else { vec2(mid + x, self.area.y + y) }
    }
    fn turn(&self, t: f32) -> f32 {
        if self.flip { t + PI } else { t }
    }
}

impl Build {
    fn new(site: Site, faction: Faction, seed: u64, w: usize, h: usize) -> Build {
        let d = Deck { site, faction, w, h, cells: vec![Tile::Void; w * h], zones: vec![], props: vec![], lamps: vec![], desks: vec![], folk: vec![], ship: None, pos: Vec2::ZERO, vel: Vec2::ZERO, face: 0.0, steps: 0.0, time: 0.0, path: vec![], health: 1.0, fray: Fray::default(), rng: Rng(derive(seed, 0xDEC)) };
        Build { d, keep: vec![], seed, mix: 0.8 }
    }
    fn set(&mut self, x: i32, y: i32, t: Tile) {
        if x >= 0 && y >= 0 && (x as usize) < self.d.w && (y as usize) < self.d.h {
            self.d.cells[y as usize * self.d.w + x as usize] = t;
        }
    }
    /// A room with walls around it. Lamps hang in a grid.
    fn carve(&mut self, room: Room, x: i32, y: i32, w: i32, h: i32, t: Tile) -> usize {
        for cy in y - 1..=y + h {
            for cx in x - 1..=x + w {
                let inside = cx >= x && cy >= y && cx < x + w && cy < y + h;
                if inside {
                    self.set(cx, cy, t);
                } else if self.d.tile(cx, cy) == Tile::Void {
                    self.set(cx, cy, Tile::Wall);
                }
            }
        }
        let area = Rect::new(x as f32, y as f32, w as f32, h as f32);
        let zone = self.d.zones.len();
        self.d.zones.push(Zone { room, area, door: None });
        let (nx, ny) = ((area.w / 7.5).ceil().max(1.0), (area.h / 7.5).ceil().max(1.0));
        let tint = self.d.faction.color();
        for i in 0..nx as i32 {
            for j in 0..ny as i32 {
                let pos = vec2(area.x + area.w * (i as f32 + 0.5) / nx, area.y + area.h * (j as f32 + 0.5) / ny);
                let c = room.lamp();
                let k = if matches!(room, Room::Lounge | Room::Quarters | Room::Engines | Room::Bridge) { 0.72 } else { 0.95 };
                let color = [0, 1, 2].map(|n| (c[n] * 0.84 + tint[n] * 0.16) * k);
                self.d.lamps.push(Lamp { pos, color, reach: 7.6, zone });
            }
        }
        zone
    }
    /// Opens the wall between a room and the hall beside it.
    fn door(&mut self, zone: usize, x: i32, y: i32) {
        for dx in -1..=1 {
            self.set(x + dx, y, Tile::Floor);
        }
        let p = vec2(x as f32 + 0.5, y as f32 + 0.5);
        self.d.zones[zone].door = Some(p);
        self.keep.push(around(p, vec2(1.7, 2.6)));
    }
    /// A narrow door for small ships.
    fn hatch(&mut self, zone: usize, x: i32, y: i32) {
        self.set(x, y, Tile::Floor);
        let p = vec2(x as f32 + 0.5, y as f32 + 0.5);
        self.d.zones[zone].door = Some(p);
        self.keep.push(around(p, vec2(0.7, 1.7)));
    }
    fn glass(&mut self, x: i32, y: i32, w: i32, h: i32) {
        for cy in y..y + h {
            for cx in x..x + w {
                self.set(cx, cy, Tile::Window);
            }
        }
    }
    /// Places furniture, if there is room and nothing important would be blocked.
    fn put(&mut self, kind: &'static str, pos: Vec2, turn: f32) -> bool {
        let h = swap(half(kind), turn);
        let r = around(pos, h);
        let on_floor = [(r.x, r.y), (r.x + r.w, r.y), (r.x, r.y + r.h), (r.x + r.w, r.y + r.h), (pos.x, pos.y)].iter().all(|(x, y)| self.d.tile(x.floor() as i32, y.floor() as i32).open());
        if !on_floor || self.keep.iter().any(|k| k.overlaps(&r)) || self.d.props.iter().any(|p| around(p.pos, p.half + 0.12).overlaps(&r)) {
            return false;
        }
        self.d.props.push(Prop { kind, pos, turn, half: h });
        true
    }
    /// Against the wall on the left (-1) or right (1) of a nook, `y` metres from the back.
    fn side(&mut self, n: Nook, kind: &'static str, side: f32, y: f32, turn: f32) -> bool {
        let h = swap(half(kind), turn);
        let x = side * (n.area.w * 0.5 - h.x - 0.25);
        self.put(kind, n.at(x, y.max(h.y + 0.2)), n.turn(turn))
    }
    /// The desk with its keeper at the back of the room, and a free way from there to the door.
    #[allow(clippy::too_many_arguments)]
    fn keeper(&mut self, n: Nook, kind: &'static str, what: Use, title: &'static str, verb: &'static str, person: Person) {
        let h = half(kind);
        let turn = if kind == "desk" { PI } else { 0.0 };
        let y = h.y / 0.46 * 0.5 + if kind == "bar" { 0.1 } else { 0.85 };
        // Nothing may have taken the place yet
        self.put(kind, n.at(0.0, y), n.turn(turn));
        let front = y + h.y + 0.9;
        let stand = n.at(0.0, if kind == "bar" { y - 0.25 } else { (y - 0.62).max(0.6) });
        let spot = n.at(0.0, front);
        let end = n.at(0.0, n.area.h);
        self.keep.push(Rect::new(spot.x - 1.25, spot.y.min(end.y) - if n.flip { 0.0 } else { 0.4 }, 2.5, (end.y - spot.y).abs() + 0.4));
        self.staff(&person, stand, n.turn(FRAC_PI_2));
        self.d.desks.push(Desk { what, pos: stand, spot, title, verb, person: Some(person) });
    }
    fn staff(&mut self, p: &Person, pos: Vec2, face: f32) {
        let look = if matches!(p.role, Role::Commander | Role::Harbourmaster | Role::Governor) { 4 } else { 1 + (p.seed % 3) as u8 };
        let room = self.d.zone(pos).unwrap_or(0);
        self.d.folk.push(Folk { face, post: true, ..Folk::new(p.faction, look, pos, room) });
    }
    fn person(&self, n: u64, role: Role) -> Person {
        let f = if Rng(derive(self.seed, 0xFA + n)).chance(0.88) { self.d.faction } else { Faction::ALL[(derive(self.seed, n) % 3) as usize] };
        Person::new(derive(self.seed, 0xDE5C + n), f, role)
    }
    /// People who come and go.
    fn crowd(&mut self, n: usize) {
        for _ in 0..n {
            // Every other one is on the way somewhere
            let halls: Vec<usize> = self.d.zones.iter().enumerate().filter(|z| z.1.room == Room::Hall).map(|z| z.0).collect();
            let room = if self.d.rng.chance(0.5) && !halls.is_empty() { self.d.rng.pick(&halls) } else { self.d.rng.below(self.d.zones.len()) };
            let Some(pos) = self.d.somewhere(room) else { continue };
            let faction = if self.d.rng.chance(self.mix) { self.d.faction } else { Faction::ALL[self.d.rng.below(3)] };
            let look = 1 + self.d.rng.below(3) as u8;
            let (face, wait) = (self.d.rng.angle(), self.d.rng.range(0.0, 8.0));
            self.d.folk.push(Folk { face, wait, ..Folk::new(faction, look, pos, room) });
        }
    }

    /// Furniture for the small rooms of small ships: along the back wall and the sides.
    fn pack(&mut self, room: Room, n: Nook) {
        let quarter = FRAC_PI_2;
        let list: &[(&'static str, f32, f32, f32)] = match room {
            Room::Quarters => &[("bed", -1.0, 0.0, 0.0), ("bed", 1.0, 0.0, 0.0), ("plant1", 1.0, 3.6, 0.0)],
            Room::Hold => &[("crate2", -1.0, 0.0, 0.0), ("barrels", 1.0, 0.0, 0.0), ("crate1", -1.0, 3.2, 0.0), ("crate1", 1.0, 3.2, 0.0)],
            Room::Shields => &[("emitter", -1.0, 0.0, 0.0), ("terminal", 1.0, 0.0, 0.0), ("terminal", 1.0, 2.4, quarter)],
            Room::Weapons => &[("breech", -1.0, 0.0, 0.0), ("rack", 1.0, 1.0, -quarter), ("breech", 1.0, 0.0, 0.0)],
            Room::Air => &[("scrubber", -1.0, 0.0, 0.0), ("pump", 1.0, 0.0, 0.0), ("plant1", 1.0, 3.0, 0.0)],
            Room::Airlock => &[("locker", -1.0, 0.0, 0.0), ("locker", 1.0, 0.0, 0.0), ("crate1", -1.0, 3.2, 0.0)],
            _ => &[],
        };
        for (kind, side, y, turn) in list {
            let y = y.min(n.area.h - swap(half(kind), *turn).y - 0.3);
            self.side(n, kind, *side, y, *turn);
        }
    }

    fn furnish(&mut self, room: Room, n: Nook) {
        let (w, h) = (n.area.w * 0.5, n.area.h);
        let quarter = FRAC_PI_2;
        let list: &[(&'static str, f32, f32, f32)] = match room {
            Room::Market => &[("stall", -1.0, 5.4, quarter), ("stall", 1.0, 5.4, -quarter), ("crate2", -1.0, 1.7, 0.0), ("container", 1.0, 1.4, 0.0), ("barrels", 1.0, 9.0, 0.0), ("crate1", -1.0, 9.0, 0.0)],
            Room::Services => &[("pump", -1.0, 1.4, 0.0), ("pump", -1.0, 3.8, 0.0), ("bench", 1.0, 5.2, -quarter), ("barrels", 1.0, 1.5, 0.0), ("medbed", -1.0, 7.4, 0.0)],
            Room::Shipyard => &[("holotable", -1.0, 4.4, 0.0), ("holotable", 1.0, 4.4, 0.0), ("terminal", -1.0, 1.0, 0.0), ("terminal", 1.0, 1.0, 0.0), ("plant2", -1.0, 8.4, 0.0), ("plant2", 1.0, 8.4, 0.0)],
            Room::Outfitting => &[("engine", -1.0, 3.6, quarter), ("rack", 1.0, 2.4, -quarter), ("rack", 1.0, 5.9, -quarter), ("crate1", -1.0, 7.4, 0.0), ("bench", -1.0, 9.6, 0.0)],
            Room::Lounge => &[("table", -1.0, 5.6, 0.0), ("table", 1.0, 5.6, 0.0), ("sofa", -1.0, 8.8, PI), ("sofa", 1.0, 8.8, PI), ("plant1", -1.0, 1.2, 0.0), ("plant1", 1.0, 1.2, 0.0)],
            Room::Missions => &[("board", -1.0, 0.8, 0.0), ("board", 1.0, 0.8, 0.0), ("sofa", -1.0, 5.4, -quarter), ("holotable", 1.0, 5.2, 0.0), ("terminal", -1.0, 8.4, quarter)],
            Room::Office => &[("server", -1.0, 1.4, 0.0), ("plant2", 1.0, 1.4, 0.0), ("sofa", 1.0, 5.4, quarter), ("table", -1.0, 5.6, 0.0), ("plant1", -1.0, 9.0, 0.0)],
            Room::Quarters => &[("bed", -1.0, 1.6, 0.0), ("bed", 1.0, 1.6, 0.0), ("plant1", 1.0, 4.2, 0.0), ("desk", -1.0, 4.9, quarter), ("sofa", 1.0, 6.6, quarter)],
            Room::Mess => &[("table", -1.0, 5.2, 0.0), ("table", 1.0, 5.2, 0.0), ("plant1", 1.0, 8.6, 0.0)],
            Room::Sickbay => &[("medbed", -1.0, 1.7, 0.0), ("medbed", 1.0, 1.7, 0.0), ("server", -1.0, 5.6, quarter), ("terminal", 1.0, 5.4, -quarter), ("plant1", 1.0, 7.8, 0.0)],
            Room::Hold => &[("container", -1.0, 1.4, 0.0), ("container", 1.0, 1.4, 0.0), ("container", -1.0, 4.0, 0.0), ("crate2", 1.0, 4.6, 0.0), ("loader", 1.0, 7.4, 0.0), ("barrels", -1.0, 6.8, 0.0)],
            Room::Lab => &[("server", -1.0, 1.4, 0.0), ("rack", 1.0, 2.4, -quarter), ("holotable", -1.0, 5.0, 0.0), ("bench", 1.0, 6.2, -quarter)],
            Room::Shields => &[("emitter", -1.0, 1.8, 0.0), ("emitter", 1.0, 1.8, 0.0), ("terminal", -1.0, 5.2, quarter), ("server", 1.0, 5.2, -quarter)],
            Room::Weapons => &[("breech", -1.0, 1.6, 0.0), ("breech", 1.0, 1.6, 0.0), ("rack", -1.0, 5.0, quarter), ("terminal", 1.0, 5.0, -quarter)],
            Room::Air => &[("scrubber", -1.0, 1.5, 0.0), ("scrubber", 1.0, 1.5, 0.0), ("pump", -1.0, 5.0, 0.0), ("plant2", 1.0, 5.0, 0.0)],
            Room::Airlock => &[("locker", -1.0, 1.0, 0.0), ("locker", 1.0, 1.0, 0.0), ("crate1", -1.0, 4.6, 0.0), ("rack", 1.0, 4.6, -quarter)],
            Room::Armoury => &[("rack", -1.0, 3.0, quarter), ("rack", 1.0, 3.0, -quarter), ("locker", -1.0, 6.4, quarter), ("locker", 1.0, 6.4, -quarter), ("crate1", -1.0, 9.2, 0.0)],
            _ => &[],
        };
        for (kind, side, y, turn) in list {
            // What stands far from the back wall moves up in a small room
            let y = y.min(h - swap(half(kind), *turn).y - 0.3);
            if w > swap(half(kind), *turn).x * 2.0 + 1.0 {
                self.side(n, kind, *side, y, *turn);
            }
        }
    }
}

impl Deck {
    /// Inside a station or a travelling ship with a harbour.
    pub fn station(site: Site, seed: u64, faction: Faction, port: Port, boss: Person, hull: Hull, people: usize) -> Deck {
        let mut r = Rng(derive(seed, 0x9A11));
        // Width and depth of the rooms, and width of the hall
        let (wide, rh, hall) = match port {
            Port::Outpost => (10, 9, 5),
            Port::Refinery => (12, 10, 6),
            Port::Ring => (13, 11, 8),
            Port::Cylinder => (14, 11, 9),
            Port::Capital => (12, 10, 6),
            Port::Titan => (14, 12, 9),
            Port::Ground => (14, 11, 10),
        };
        let long = hull.length();
        let inside = long <= INDOORS;
        let hangar = if inside { (long as i32 + 12).max(24) } else { 15 };
        let mut shops = vec![(0, Room::Market), (1, Room::Services), (2, Room::Shipyard), (3, Room::Outfitting), (4, Room::Lounge), (5, Room::Missions), (6, Room::Office), (7, Room::Armoury)];
        for i in (1..shops.len()).rev() {
            shops.swap(i, r.below(i + 1));
        }
        let sizes: Vec<i32> = shops.iter().map(|_| wide + r.below(4) as i32).collect();
        let row = |k: usize| sizes.iter().enumerate().filter(|(i, _)| i % 2 == k).map(|(_, w)| w + 1).sum::<i32>();
        let start = 1 + hangar + 1;
        let length = row(0).max(row(1) + 9) + 7;
        let (w, h) = (start + length + 2, 1 + rh + 1 + hall + 1 + rh + 1);
        let mut b = Build::new(site, faction, seed, w as usize, h as usize);
        if port == Port::Ground {
            // Everybody meets in the towns of a world: people, half people and AI
            b.mix = 0.5;
        }
        let top = 1 + rh + 1;

        b.carve(Room::Hangar, 1, 1, hangar, h - 2, Tile::Hangar);
        let lane = b.carve(Room::Hall, start, top, length, hall, Tile::Floor);
        // Wide gate between them
        for y in top + 1..top + hall - 1 {
            b.set(start - 1, y, Tile::Floor);
        }
        b.keep.push(Rect::new(start as f32 - 4.0, top as f32 + 0.5, 7.0, hall as f32 - 1.0));
        b.keep.push(Rect::new(start as f32, top as f32 + hall as f32 * 0.5 - 1.1, length as f32, 2.2));
        b.glass(start + length, top, 1, hall);
        b.glass(0, 3, 1, h - 6);

        let mut x = [start, start];
        for (i, ((page, room), size)) in shops.into_iter().zip(&sizes).enumerate() {
            let below = i % 2 == 1;
            let y = if below { top + hall + 1 } else { 1 };
            let at = x[i % 2];
            x[i % 2] += size + 1;
            let zone = b.carve(room, at, y, *size, rh, if room == Room::Lounge { Tile::Lounge } else { Tile::Floor });
            b.door(zone, at + size / 2, if below { top + hall } else { top - 1 });
            let mut area = b.d.zones[zone].area;
            // The door is in the middle of a cell, so the room is seen from there
            area.x = at as f32 + (size / 2) as f32 + 0.5 - area.w * 0.5;
            let n = Nook { area, flip: below };
            let (kind, role, title, verb) = match room {
                Room::Market => ("counter", Role::Trader, "Market", "Trade"),
                Room::Services => ("counter", Role::Quartermaster, "Services", "Refuel and repair"),
                Room::Shipyard => ("counter", Role::Broker, "Shipyard", "See ships"),
                Room::Outfitting => ("counter", Role::Engineer, "Outfitting", "Refit"),
                Room::Lounge => ("bar", Role::Settler, "Crew lounge", "Hire"),
                Room::Missions => ("desk", Role::Broker, "Mission office", "See work"),
                Room::Armoury => ("counter", Role::Security, "Armoury", "Weapons and vehicles"),
                _ => ("desk", Role::Harbourmaster, "Harbourmaster", "News"),
            };
            let who = if room == Room::Office { boss.clone() } else { b.person(page as u64, role) };
            b.keeper(n, kind, Use::Page(page), title, verb, who);
            b.furnish(room, n);
        }
        // A place to sit and look at the stars at the end of the hall
        let end = (start + length) as f32;
        let mid = top as f32 + hall as f32 * 0.5;
        for (kind, dx, dy, turn) in [("sofa", 1.6, 1.9, FRAC_PI_2), ("sofa", 1.6, -1.9, FRAC_PI_2), ("plant2", 1.5, hall as f32 * 0.5 - 1.2, 0.0), ("plant2", 1.5, 1.2 - hall as f32 * 0.5, 0.0)] {
            b.put(kind, vec2(end - dx, mid + dy), turn);
        }
        if x[1] + 8 < start + length {
            // What is left below the hall becomes a gallery with a wide window
            let (at, size) = (x[1], start + length - x[1]);
            b.carve(Room::Hall, at, top + hall + 1, size, rh.min(6), Tile::Lounge);
            for cx in at + 1..at + size - 1 {
                b.set(cx, top + hall, Tile::Floor);
            }
            b.glass(at, top + hall + 1 + rh.min(6), size, 1);
            let y = (top + hall + 1 + rh.min(6)) as f32;
            b.keep.push(Rect::new(at as f32, (top + hall) as f32 - 1.0, size as f32, 3.4));
            for k in 0..size / 4 {
                b.put(["sofa", "plant1", "table"][k as usize % 3], vec2(at as f32 + 2.2 + k as f32 * 3.9, y - 1.4), 0.0);
            }
        }
        // Benches, plants and pillars along the walls between the doors
        let doors: Vec<f32> = b.d.zones.iter().filter_map(|z| z.door).map(|p| p.x).collect();
        let mut cx = start as f32 + 4.0;
        let mut k = r.below(6);
        while cx < end - 5.0 {
            for (y, turn) in [(top as f32, 0.0), ((top + hall) as f32, PI)] {
                let kind = ["plant2", "sofa", "terminal", "pillar", "plant1", "sofa", "board", "crate1"][k % 8];
                k += 1;
                let far = half(kind).y + 0.25;
                b.put(kind, vec2(cx, if turn == 0.0 { y + far } else { y - far }), turn);
            }
            cx += 3.4;
        }
        let _ = (doors, lane);

        // The hangar
        let (hw, hh) = (hangar as f32, (h - 2) as f32);
        let hatch = if inside {
            let spot = vec2(1.0 + hw * 0.5, 1.0 + hh * 0.5);
            let wide = crate::atlas::CELLS.iter().find(|c| c.0 == format!("{}_{}", hull.key(), faction.key())).map_or(0.6, |c| c.3 as f32 / c.4 as f32);
            b.d.ship = Some((spot, long));
            // The hull is thinner at the nose, so three boxes fit it better than one
            let body = long * wide * 0.5;
            for (dx, k) in [(-0.32, 0.45), (-0.05, 0.8), (0.24, 0.92)] {
                b.d.props.push(Prop { kind: "", pos: spot + vec2(dx * long, 0.0), turn: 0.0, half: vec2(long * 0.15, (body * k).min(hh * 0.5 - 2.4)) });
            }
            spot + vec2(long * 0.12, (body * 0.92).min(hh * 0.5 - 2.4) + 1.3)
        } else {
            // A lock in the outer wall; the ship floats beyond the glass
            for y in 0..3 {
                b.set(0, h / 2 - 1 + y, Tile::Hangar);
            }
            for dy in [-3.6, 3.6] {
                b.put("clamp", vec2(3.4, h as f32 * 0.5 + dy), FRAC_PI_2);
            }
            vec2(1.6, h as f32 * 0.5)
        };
        b.keep.push(around(hatch, vec2(2.0, 1.6)));
        if inside {
            // A free way along the hull, and past the tail to the gate
            b.keep.push(Rect::new(hatch.x, hatch.y - 0.8, 1.0 + hw - hatch.x, 1.6));
            b.keep.push(Rect::new(hw - 1.4, h as f32 * 0.5 - 1.0, 1.6, hatch.y - h as f32 * 0.5 + 1.8));
        }
        b.d.desks.push(Desk { what: Use::Launch, pos: hatch, spot: hatch, title: "Your ship", verb: "Launch", person: None });
        for (kind, x, y, turn) in [("container", 0.72, 0.06, 0.0), ("container", 0.42, 0.06, 0.0), ("crate2", 0.95, 0.08, 0.0), ("loader", 0.86, 0.24, 0.0), ("container", 0.70, 0.95, 0.0), ("barrels", 0.95, 0.94, 0.0), ("pump", 0.45, 0.93, 0.0), ("engine", 0.24, 0.92, 0.0), ("bench", 0.20, 0.06, 0.0), ("crate1", 0.93, 0.80, 0.0), ("rack", 0.96, 0.18, -FRAC_PI_2), ("terminal", 0.60, 0.90, PI)] {
            let h = swap(half(kind), turn) + 0.3;
            b.put(kind, vec2((1.0 + hw * x).clamp(1.0 + h.x, 1.0 + hw - h.x), (1.0 + hh * y).clamp(1.0 + h.y, 1.0 + hh - h.y)), turn);
        }
        if port == Port::Ground {
            // A gate in the outer wall of the hangar, beside the landing field
            let p = vec2(1.0 + hw * 0.5, 2.0);
            for x in -2..=2 {
                b.set((1.0 + hw * 0.5) as i32 + x, 0, Tile::Hangar);
            }
            b.keep.push(around(p, vec2(2.6, 1.8)));
            b.d.desks.push(Desk { what: Use::Outside, pos: vec2(p.x, 0.8), spot: p, title: "Vehicle gate", verb: "Go outside", person: None });
        }
        if port.travels() {
            let p = vec2(end - 3.6, mid);
            b.d.desks.push(Desk { what: Use::Ride, pos: p, spot: p, title: "Passage", verb: "Ride along", person: None });
        }
        b.d.pos = if inside { hatch } else { hatch + vec2(1.2, 0.0) };
        b.d.face = 0.0;
        let mechanic = b.person(31, Role::Engineer);
        let by = hatch + vec2(3.2, 0.6);
        if b.d.free(by) {
            b.staff(&mechanic, by, PI);
        }
        b.crowd(people);
        // Guards beside the gate to the concourse
        for (dy, arm) in [(-1.0, Arm::Rifle), (1.0, if port == Port::Ground { Arm::Saber } else { Arm::Rifle })] {
            let p = vec2(start as f32 + 1.0, mid + dy * (hall as f32 * 0.5 - 0.9));
            if b.d.free(p) {
                let guard = b.person(40 + dy as u64 % 7, Role::Security);
                b.staff(&guard, p, PI);
                if let Some(f) = b.d.folk.last_mut() {
                    f.armed = Some(arm);
                }
            }
        }
        b.d
    }

    /// Inside the ship of the player, cut open from above: engines left, bow right, rooms on both sides of a corridor.
    pub fn own(hull: Hull, faction: Faction, crew: &Crew) -> Deck {
        let seed = derive(0x0517, hull as u64 * 3 + faction as u64);
        let (rooms, wide, rh, hall, stern, bow) = layout(hull, faction);
        let small = wide < 8;
        let half_ = rooms.len() as i32 / 2;
        let start = 1 + stern + 1;
        let length = half_ * (wide + 1) - 1;
        let (w, h) = (start + length + 1 + bow + 1, 1 + rh + 1 + hall + 1 + rh + 1);
        let top = 1 + rh + 1;
        let mid = top as f32 + hall as f32 * 0.5;
        let mut b = Build::new(Site::Own(hull, faction), faction, seed, w as usize, h as usize);
        // The bow and the stern are narrower than the middle
        let slim = (((h - 2) * 3 / 4).max(hall + 2)).min(h - 2);
        let slim = if (h - slim) % 2 == 0 { slim } else { slim - 1 };
        let off = (h - slim) / 2;
        b.carve(Room::Engines, 1, off, stern, slim, Tile::Hangar);
        b.carve(Room::Hall, start, top, length, hall, Tile::Floor);
        let bx = start + length + 1;
        b.carve(if hull < Hull::Freighter { Room::Cockpit } else { Room::Bridge }, bx, off, bow, slim, Tile::Floor);
        for y in top..top + hall {
            if y > top && y < top + hall - 1 || hall <= 4 {
                b.set(start - 1, y, Tile::Floor);
                b.set(bx - 1, y, Tile::Floor);
            }
        }
        b.glass(bx + bow, off + 1, 1, slim - 2);
        let lane = if small { 0.8 } else { 1.1 };
        b.keep.push(Rect::new(start as f32 - 2.0, mid - lane, length as f32 + if small { 3.2 } else { 7.0 }, lane * 2.0));
        for (i, room) in rooms.iter().enumerate() {
            let below = i % 2 == 1;
            let at = start + (i as i32 / 2) * (wide + 1);
            let zone = b.carve(*room, at, if below { top + hall + 1 } else { 1 }, wide, rh, if matches!(room, Room::Quarters | Room::Mess) { Tile::Lounge } else if matches!(room, Room::Hold | Room::Airlock | Room::Weapons) { Tile::Hangar } else { Tile::Floor });
            let y = if below { top + hall } else { top - 1 };
            if small {
                b.hatch(zone, at + wide / 2, y);
            } else {
                b.door(zone, at + wide / 2, y);
            }
            let mut area = b.d.zones[zone].area;
            area.x = at as f32 + (wide / 2) as f32 + 0.5 - area.w * 0.5;
            let n = Nook { area, flip: below };
            if !small {
                let way = n.at(0.0, area.h * 0.5);
                b.keep.push(around(vec2(way.x, n.at(0.0, area.h * 0.72).y), vec2(1.2, area.h * 0.28)));
            }
            if *room == Room::Mess && !small {
                b.put("bar", n.at(0.0, 1.75), n.turn(0.0));
                let spot = n.at(0.0, 4.2);
                b.d.desks.push(Desk { what: Use::Ship(2), pos: spot, spot, title: "Mess", verb: "Crew list", person: None });
            }
            if small { b.pack(*room, n) } else { b.furnish(*room, n) }
        }
        // The bow: controls under the windows, and on a bridge a chart table and the radio
        let front = (bx + bow) as f32;
        let (helm, back) = if small { (vec2(front - 0.9, mid), 1.0) } else { (vec2(front - 3.6, mid), half("helm").y + 0.9) };
        b.put(if small { "terminal" } else { "helm" }, helm, FRAC_PI_2);
        let spot = helm - vec2(back, 0.0);
        b.d.desks.push(Desk { what: Use::Helm, pos: helm, spot, title: "Helm", verb: "Take the helm", person: None });
        if small {
            for dy in [-1.0, 1.0] {
                b.put("terminal", vec2(front - 1.0, mid + dy * (slim as f32 * 0.5 - 0.8)), if dy < 0.0 { 0.0 } else { PI });
            }
        } else {
            let chart = vec2(bx as f32 + 3.0, mid + slim as f32 * 0.28);
            if b.put("holotable", chart, 0.0) {
                let spot = chart - vec2(0.0, half("holotable").y + 0.8);
                b.d.desks.push(Desk { what: Use::Chart, pos: chart, spot, title: "Chart table", verb: "Maps", person: None });
            }
            let log = vec2(bx as f32 + 3.0, mid - slim as f32 * 0.28);
            if b.put("board", log, 0.0) {
                let spot = log + vec2(0.0, half("board").y + 0.8);
                b.d.desks.push(Desk { what: Use::Ship(4), pos: log, spot, title: "Radio desk", verb: "Radio log", person: None });
            }
            for dy in [-1.0, 1.0] {
                b.put("terminal", vec2(front - 1.4, mid + dy * (slim as f32 * 0.5 - 1.4)), 0.0);
            }
        }
        // Reactor and engines
        let core = vec2(if small { 1.0 + stern as f32 * 0.42 } else { 1.0 + stern as f32 * 0.5 }, mid);
        let kind = if stern >= 11 { "reactor" } else { "core" };
        if b.put(kind, core, 0.0) {
            let spot = core + vec2(half(kind).x + if small { 0.7 } else { 1.0 }, 0.0);
            b.d.desks.push(Desk { what: Use::Ship(0), pos: core, spot, title: "Engineering", verb: "Ship systems", person: None });
        }
        if !small {
            for (kind, x, y, turn) in [("engine", 0.24, 0.10, 0.0), ("engine", 0.24, 0.90, 0.0), ("server", 0.80, 0.08, 0.0), ("server", 0.80, 0.92, PI), ("pump", 0.55, 0.07, 0.0), ("barrels", 0.55, 0.93, 0.0)] {
                let s = swap(half(kind), turn) + 0.25;
                b.put(kind, vec2((1.0 + stern as f32 * x).clamp(1.0 + s.x, 1.0 + stern as f32 - s.x), (off as f32 + slim as f32 * y).clamp(off as f32 + s.y, (off + slim) as f32 - s.y)), turn);
            }
            for i in 0..length / 6 {
                let x = start as f32 + 3.0 + i as f32 * 6.0;
                let far = half("terminal").y + 0.2;
                b.put("terminal", vec2(x, if i % 2 == 0 { top as f32 + far } else { (top + hall) as f32 - far }), if i % 2 == 0 { 0.0 } else { PI });
            }
        }

        // Officers at their posts, and hands for everything else
        for (n, p) in crew.officers.iter().enumerate() {
            let want = match p.role { Role::Engineer => Room::Engines, Role::Medic => Room::Sickbay, Role::Science => Room::Lab, Role::Quartermaster => Room::Hold, Role::Security | Role::Gunner => Room::Weapons, _ => Room::Bridge };
            let zone = b.d.zones.iter().position(|z| z.room == want).unwrap_or(2);
            let Some(pos) = b.d.spot(zone) else { continue };
            let face = b.d.rng.angle();
            b.staff(p, pos, face);
            let last = b.d.folk.len() - 1;
            (b.d.folk[last].crew, b.d.folk[last].home, b.d.folk[last].name) = (Some(n), zone, p.name.clone());
        }
        for n in 0..hands(hull) {
            let zone = b.d.rng.below(b.d.zones.len());
            let Some(pos) = b.d.spot(zone) else { continue };
            // Small ships carry a machine that keeps them running
            let robot = hull <= Hull::Sloop;
            let f = if robot { Faction::Synthetic } else { faction };
            let look = 1 + b.d.rng.below(3) as u8;
            let face = b.d.rng.angle();
            b.d.folk.push(Folk { face, crew: Some(HAND + n), home: zone, name: if robot { "Service robot".into() } else { format!("Deckhand {}", n + 1) }, ..Folk::new(f, look, pos, zone) });
        }
        b.d.pos = spot;
        b.d.face = 0.0;
        b.d
    }
    /// A place in a room where somebody can stand and be reached.
    pub(crate) fn spot(&mut self, zone: usize) -> Option<Vec2> {
        let area = self.zones[zone].area;
        for _ in 0..60 {
            let pos = vec2(self.rng.range(area.x + 0.6, area.x + area.w - 0.6), self.rng.range(area.y + 0.6, area.y + area.h - 0.6));
            if self.free(pos) && self.folk.iter().all(|f| f.pos.distance(pos) > 0.9) && self.desks.iter().all(|d| d.spot.distance(pos) > 0.9) {
                return Some(pos);
            }
        }
        None
    }

    pub fn tile(&self, x: i32, y: i32) -> Tile {
        if x < 0 || y < 0 || x as usize >= self.w || y as usize >= self.h { Tile::Void } else { self.cells[y as usize * self.w + x as usize] }
    }
    pub fn zone(&self, p: Vec2) -> Option<usize> {
        self.zones.iter().position(|z| z.area.contains(p))
    }
    /// Whether a person can stand here.
    pub fn free(&self, p: Vec2) -> bool {
        let floor = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].iter().all(|(x, y)| self.tile((p.x + x * BODY).floor() as i32, (p.y + y * BODY).floor() as i32).open());
        floor && !self.props.iter().any(|o| (p - o.pos).abs().cmplt(o.half + BODY * 0.8).all())
    }
    /// The desk within reach, with people before consoles.
    pub fn at_hand(&self) -> Option<usize> {
        let near = |d: &Desk| d.spot.distance(self.pos).min(d.pos.distance(self.pos));
        (0..self.desks.len()).filter(|i| near(&self.desks[*i]) < REACH).min_by(|a, b| near(&self.desks[*a]).total_cmp(&near(&self.desks[*b])))
    }
    /// A free place in the open part of a room.
    fn somewhere(&mut self, room: usize) -> Option<Vec2> {
        let z = &self.zones[room];
        let (a, door) = (z.area, z.door);
        for _ in 0..12 {
            let p = match door {
                // Between the door and the desk the floor is always clear
                Some(d) => {
                    let into = (a.y + a.h * 0.5 - d.y).signum();
                    vec2(d.x + self.rng.range(-0.9, 0.9), d.y + into * self.rng.range(1.2, a.h * 0.42))
                }
                None if z.room == Room::Hall => vec2(self.rng.range(a.x + 1.5, a.x + a.w - 1.5), a.y + a.h * 0.5 + self.rng.range(-0.8, 0.8)),
                None => vec2(self.rng.range(a.x + 1.0, a.x + a.w - 1.0), a.y + a.h * 0.5 + self.rng.range(-1.0, 1.0)),
            };
            if self.free(p) {
                return Some(p);
            }
        }
        None
    }

    /// `push` is the direction of the stick, with a length up to 1.
    pub fn step(&mut self, push: Vec2, dt: f32) {
        self.time += dt;
        // On the way to a place that was tapped, until the stick is touched
        let mut push = push;
        if push.length() > 0.1 {
            self.path.clear();
        } else if let Some(next) = self.path.first().copied() {
            let d = next - self.pos;
            if d.length() < 0.35 {
                self.path.remove(0);
            }
            push = d.normalize_or_zero() * (d.length() * 2.0).clamp(0.35, 1.0);
        }
        self.vel += (push.clamp_length_max(1.0) * WALK - self.vel) * (1.0 - (-dt * 12.0).exp());
        if self.vel.length() > 0.2 {
            let turn = crate::ship::wrap(self.vel.to_angle() - self.face);
            self.face += turn * (1.0 - (-dt * 14.0).exp());
        }
        let go = self.vel * dt;
        let before = self.pos;
        // Along each axis alone, so that one slides along a wall
        for d in [vec2(go.x, 0.0), vec2(0.0, go.y)] {
            if self.free(self.pos + d) {
                self.pos += d;
            }
        }
        self.steps += self.pos.distance(before);

        let hall = self.zones.iter().position(|z| z.room == Room::Hall).unwrap_or(0);
        for i in 0..self.folk.len() {
            let f = &self.folk[i];
            let near = f.pos.distance(self.pos);
            if f.post && f.path.is_empty() && f.job.is_none() {
                // Whoever works here looks up when somebody comes
                if near < 3.6 {
                    let turn = crate::ship::wrap((self.pos - f.pos).to_angle() - f.face);
                    self.folk[i].face += turn * (1.0 - (-dt * 5.0).exp());
                }
                continue;
            }
            let Some(next) = f.path.first().copied() else {
                self.folk[i].wait -= dt;
                self.folk[i].moving = false;
                if self.folk[i].crew.is_some() {
                    // The crew has duties, see `voyage.rs`
                    continue;
                }
                if self.folk[i].wait <= 0.0 {
                    let to = self.rng.below(self.zones.len());
                    self.folk[i].wait = self.rng.range(2.5, 12.0);
                    if let Some(end) = self.somewhere(to) {
                        self.folk[i].path = self.way(self.folk[i].pos, self.folk[i].room, end, to, hall);
                        self.folk[i].room = to;
                    }
                }
                continue;
            };
            let d = next - f.pos;
            let ahead = d.normalize_or_zero();
            // They stop rather than walk into the player
            let blocked = near < 1.1 && ahead.dot(self.pos - f.pos) > 0.0;
            let f = &mut self.folk[i];
            f.moving = !blocked;
            if blocked {
                continue;
            }
            let pace = if f.job.is_some() { 3.1 } else { 1.25 + (i % 5) as f32 * 0.14 };
            f.face += crate::ship::wrap(d.to_angle() - f.face) * (1.0 - (-dt * 9.0).exp());
            if d.length() <= pace * dt {
                f.pos = next;
                f.path.remove(0);
            } else {
                f.pos += ahead * pace * dt;
            }
            f.steps += pace * dt;
        }
    }
    /// From one room to another: out of the door, along the hall, and in at the other door.
    /// Sends the pilot to a room on foot.
    pub fn walk_to(&mut self, zone: usize) {
        let Some(from) = self.zone(self.pos) else { return };
        let desk = self.desks.iter().find(|d| self.zones[zone].area.contains(d.spot) && d.person.is_some()).or_else(|| self.desks.iter().find(|d| self.zones[zone].area.contains(d.spot))).map(|d| d.spot);
        if let Some(to) = desk.or_else(|| self.somewhere(zone)) {
            self.path = self.route(self.pos, from, to, zone);
        }
    }
    pub(crate) fn route(&self, from: Vec2, a: usize, to: Vec2, b: usize) -> Vec<Vec2> {
        self.way(from, a, to, b, self.zones.iter().position(|z| z.room == Room::Hall).unwrap_or(0))
    }
    fn way(&self, from: Vec2, a: usize, to: Vec2, b: usize, hall: usize) -> Vec<Vec2> {
        let area = self.zones[hall].area;
        let mid = area.y + area.h * 0.5;
        // Everybody keeps to one side, and nobody walks in a row
        let side = (area.h * 0.5 - 0.5).min(0.55);
        let lane = mid + if to.x > from.x { side } else { -side };
        let mut v = vec![];
        if a == b {
            return vec![to];
        }
        let mut gate = |z: usize, out: bool| {
            let zone = &self.zones[z];
            match zone.door {
                Some(d) => {
                    let into = (zone.area.y + zone.area.h * 0.5 - d.y).signum();
                    let (inner, outer) = (vec2(d.x, d.y + into * 1.2), vec2(d.x, lane));
                    if out { v.extend([inner, outer]) } else { v.extend([outer, inner]) }
                }
                None if z == hall => {}
                None => {
                    // A gate in the short wall of the hall, or an open side
                    let x = (zone.area.x + zone.area.w * 0.5).clamp(area.x + 0.5, area.x + area.w - 0.5);
                    v.push(vec2(x, lane));
                }
            }
        };
        gate(a, true);
        gate(b, false);
        v.push(to);
        v
    }

    /// Moves the fight on board and returns the damage to the pilot.
    pub(crate) fn fight(&mut self, arm: Arm, r: &mut Rng, dt: f32) -> f32 {
        let mut fray = std::mem::take(&mut self.fray);
        let harm = fray.step(self, self.pos, self.face, arm, r, dt);
        self.fray = fray;
        harm
    }

    /// Whether every desk can be reached on foot. For tests.
    pub fn connected(&self) -> Result<(), String> {
        let step = 0.25;
        let (nx, ny) = ((self.w as f32 / step) as usize, (self.h as f32 / step) as usize);
        let at = |x: usize, y: usize| vec2(x as f32, y as f32) * step;
        let mut seen = vec![false; nx * ny];
        let (sx, sy) = ((self.pos.x / step).round() as usize, (self.pos.y / step).round() as usize);
        if !self.free(at(sx, sy)) {
            return Err(format!("{:?}: the first place is blocked", self.site));
        }
        let mut todo = vec![(sx, sy)];
        seen[sy * nx + sx] = true;
        while let Some((x, y)) = todo.pop() {
            for (dx, dy) in [(1i32, 0i32), (-1, 0), (0, 1), (0, -1)] {
                let (x, y) = ((x as i32 + dx) as usize, (y as i32 + dy) as usize);
                if x < nx && y < ny && !seen[y * nx + x] && self.free(at(x, y)) {
                    seen[y * nx + x] = true;
                    todo.push((x, y));
                }
            }
        }
        let reached = |p: Vec2, far: f32| (0..ny).any(|y| (0..nx).any(|x| seen[y * nx + x] && at(x, y).distance(p) < far));
        for d in &self.desks {
            if !reached(d.spot, REACH - 0.3) && !reached(d.pos, REACH - 0.3) {
                return Err(format!("{:?}: {} cannot be reached", self.site, d.title));
            }
        }
        for z in &self.zones {
            let c = vec2(z.area.x + z.area.w * 0.5, z.area.y + z.area.h * 0.5);
            if !reached(c, z.area.w.min(z.area.h) * 0.5) {
                return Err(format!("{:?}: {} cannot be entered", self.site, z.room.name()));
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
        self.tile(p.x.floor() as i32, p.y.floor() as i32).open()
    }
    fn toward(&self, from: Vec2, to: Vec2) -> Vec2 {
        if self.clear(from, to) {
            return to;
        }
        let (Some(a), Some(b)) = (self.zone(from), self.zone(to)) else { return to };
        // The farthest corner of the way that can be seen from here
        let way = self.route(from, a, to, b);
        way.iter().rev().find(|p| self.clear(from, **p)).or(way.first()).copied().unwrap_or(to)
    }
}
