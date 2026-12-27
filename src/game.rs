//! Rules of the game: flight, supercruise, jumps, orbits and time. Fighting is in `fight.rs`, services in `port.rs`,
//! planets in `land.rs`. No drawing here.
//!
//! All sizes are real. A ship moves at hundreds of metres per second while planets move at tens of kilometres per second,
//! so everything near the player is measured against an `Anchor`: a station, or a point that falls freely around the
//! nearest great mass, exactly like an astronaut who floats beside a space station.

use crate::arms::Kit;
use crate::career::Career;
use crate::deck::{Deck, Site, Wound};
use crate::economy::GOODS;
pub use crate::fight::{aim_at, Bolt};
use crate::fit::{Fit, Kind as Part};
use crate::galaxy::{low_orbit, Body, Class, Galaxy, Kind, System, AU};
use crate::kinds::{Faction, Hull};
use crate::land::{Land, Trek};
use crate::physics;
use crate::rng::Rng;
use crate::ship::{wrap, Ctrl, Ship, Team};
use crate::voyage::{star_berth, Incident, Notice, Voyage};
use macroquad::math::{dvec2, DVec2, Vec2};

/// Within this distance a station answers a request to dock, metres.
pub const DOCK_REQUEST: f64 = 40_000.0;
/// Within this distance ships share the orbit of a station.
const HARBOUR: f64 = 60_000.0;
/// The free anchor follows when the ship is farther away than this.
const TETHER: f64 = 40_000.0;
pub const RESCUE_PRICE: i64 = 500;
/// How much faster time may run while the ship coasts.
pub const WARPS: [f64; 5] = [1.0, 10.0, 100.0, 1000.0, 10_000.0];

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Mode {
    /// Ordinary flight.
    Normal,
    /// Supercruise, a journey inside one system, see `voyage.rs`.
    Cruise,
    /// The drive is on and the pilot steers, see `roam.rs`.
    Roam,
    /// The tunnel between systems: time left, and where it leads.
    Hyper { left: f32, to: usize },
    Docked(usize),
    /// Going down to the surface of a body; time left.
    Descent { left: f32, to: usize },
    /// On the ground, see `land.rs`.
    Surface(usize),
    /// On the way over land from one region of a world to another.
    Trek(usize),
    /// Destroyed; time left before waking up in the last station.
    Dead(f32),
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Drive { Cruise, Jump(usize) }

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Target { Body(usize), Ship(u32) }

#[derive(Clone, Debug)]
pub enum Event {
    Shot(DVec2),
    Hit { pos: DVec2, shield: bool, size: f32 },
    Boom { pos: DVec2, vel: Vec2, size: f32 },
    Boost(DVec2),
    /// A new system: its pictures must be loaded.
    Arrived,
    Dropped,
    Landed,
    Save,
    /// Sounds and shaking: something good, something bad, and a blow of some strength.
    Chime,
    Alarm,
    Jolt(f32),
    /// The pilot must choose where to go first.
    Choose,
}

#[derive(Clone, Copy, Default, Debug)]
pub struct Input {
    pub ctrl: Ctrl,
    /// How far the stick is pushed, 0 to 1. Only walking and driving need it.
    pub push: f32,
    /// Whether the player holds the stick. If not, supercruise steers itself to the target.
    pub steering: bool,
}

/// Something to pick up: goods from a wreck, or what a mission asks for.
#[derive(Clone, Copy, Debug)]
pub struct Drift { pub pos: DVec2, pub what: Loot }

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Loot { Goods(usize, u32), Find(crate::missions::Find) }

/// What the space around the player hangs on.
#[derive(Clone, Copy, Debug)]
pub struct Anchor {
    pub port: Option<usize>,
    /// The mass that it falls around.
    pub host: usize,
    /// Relative to the host.
    at: DVec2,
    go: DVec2,
    /// In the system.
    pub pos: DVec2,
    pub vel: DVec2,
}

pub struct Game {
    pub galaxy: Galaxy,
    pub here: usize,
    pub sys: System,
    /// Which stop of their routes the carriers have reached. It does not change while the ship is in a system.
    pub epoch: u64,
    /// The rooms around the player while they walk through a station or their own ship.
    pub deck: Option<Box<Deck>>,
    /// Orbital clock, seconds.
    pub clock: f64,
    /// Place in `WARPS`.
    pub warp: usize,
    pub anchor: Anchor,
    /// Tidal pull on the ship, m/s² from nose to tail, and the speed of its clock compared with one far away.
    pub tide: f64,
    pub rate: f64,
    /// Decides what cannot be known beforehand, such as which compact stars are quark stars.
    pub pilot: u64,
    pub mode: Mode,
    pub charge: Option<(f32, Drive)>,
    /// `ships[0]` is always the player.
    pub ships: Vec<Ship>,
    pub bolts: Vec<Bolt>,
    /// Things that float in space and can be picked up.
    pub drift: Vec<Drift>,
    pub events: Vec<Event>,
    pub message: (String, f32),
    pub target: Option<Target>,
    /// The next jump on the way to `course`.
    pub route: Option<usize>,
    /// Final destination on the galaxy map.
    pub course: Option<usize>,
    /// Every stop from here to `course`.
    pub path: Vec<usize>,
    /// Speed in supercruise, metres per second.
    pub cruise: f64,
    pub autodock: bool,
    pub credits: i64,
    pub bounty: i64,
    pub fuel: f32,
    /// Units of every good in the hold.
    pub cargo: [u32; GOODS.len()],
    pub kills: u32,
    pub jumps: u32,
    /// Seconds played.
    pub time: f64,
    /// Last station: system and number of the body.
    pub home: (usize, usize),
    /// Performance test: the computer flies every ship and replaces the lost ones.
    pub bench: bool,
    pub rng: Rng,
    /// The surface that the player walks on.
    pub land: Option<Box<Land>>,
    /// Crew, missions, standing, stories and everything else that makes up a life in space.
    pub life: Career,
    /// People that the pilot knows, letters and calls.
    pub book: crate::contacts::Book,
    pub(crate) visitors: f32,
    next_id: u32,
    /// The journey that the ship is on, and what has stopped it.
    pub voyage: Option<Voyage>,
    pub roaming: Option<crate::roam::Roam>,
    pub incident: Option<Incident>,
    /// The latest great news, shown for a few seconds.
    pub notice: Option<Notice>,
    /// Damage in every room of the ship, in the order of its deck.
    pub wounds: Vec<Wound>,
    /// Where to land: body and region.
    pub site: Option<(usize, usize)>,
    pub trek: Option<Trek>,
    /// Weapons, armour and vehicles of the pilot.
    pub kit: Kit,
}

pub fn hostile(a: Team, b: Team, wanted: bool) -> bool {
    use Team::*;
    match (a, b) {
        (Red, Blue) | (Blue, Red) => true,
        (Alien, x) | (x, Alien) => x != Alien,
        (Pirate, Player | Trader | Police) | (Player | Trader | Police, Pirate) => true,
        (Police, Player) | (Player, Police) => wanted,
        _ => false,
    }
}

impl Game {
    pub fn new() -> Game {
        Game::start(1)
    }
    pub fn start(pilot: u64) -> Game {
        let mut galaxy = Galaxy::new();
        galaxy.settle(pilot);
        let sys = galaxy.system(0, 0);
        let dock = sys.bodies.iter().position(|b| b.name == "Gagarin Station").unwrap_or(0);
        let me = Ship::new(1, Fit::first(Faction::Human), Team::Player, sys.bodies[dock].pos, 0.0);
        let mut g = Game {
            here: 0, epoch: 0, deck: None, mode: Mode::Docked(dock), charge: None, fuel: me.spec().fuel, ships: vec![me],
            bolts: vec![], drift: vec![], events: vec![Event::Arrived], message: (String::new(), 0.0), target: None, route: None, course: None, path: vec![],
            cruise: 0.0, autodock: false, credits: 2500, bounty: 0, cargo: [0; GOODS.len()],
            kills: 0, jumps: 0, time: 0.0, home: (0, dock), bench: false, rng: Rng(0x5EED ^ pilot), next_id: 2, voyage: None, roaming: None, incident: None, notice: None, wounds: vec![], site: None, trek: None, kit: Kit::default(), clock: 0.0, warp: 0, tide: 0.0, rate: 1.0, pilot,
            anchor: Anchor { port: None, host: 0, at: DVec2::ZERO, go: DVec2::ZERO, pos: DVec2::ZERO, vel: DVec2::ZERO }, land: None, life: Career::new(pilot), book: Default::default(), visitors: 30.0,
            galaxy, sys,
        };
        g.moor(dock);
        g.tune();
        g.say(format!("Welcome, {}. Walk to any desk, or look at your watch", g.life.commander()));
        g
    }

    /// Test scene: two fleets fight near a station, the same on every phone.
    pub fn bench(n: usize) -> Game {
        let mut g = Game::new();
        g.bench = true;
        g.mode = Mode::Normal;
        g.rng = Rng(n as u64);
        let at = g.anchor.pos;
        g.ships.clear();
        for i in 0..n {
            let s = g.bench_ship(i % 2 == 0, at);
            g.ships.push(s);
        }
        g
    }
    pub(crate) fn bench_ship(&mut self, red: bool, at: DVec2) -> Ship {
        let a = self.rng.angle();
        let off = dvec2(a.cos() as f64, a.sin() as f64) * self.rng.range(150.0, 700.0) as f64;
        let hull = self.rng.pick(&[Hull::Drone, Hull::Fighter, Hull::Fighter, Hull::Sloop, Hull::Sloop, Hull::Frigate]);
        let faction = Faction::ALL[self.rng.below(3)];
        let id = self.id();
        let fit = Fit::stock(hull, faction, crate::kinds::Grade::C, crate::kinds::Tech::T1);
        let mut s = Ship::new(id, fit, if red { Team::Red } else { Team::Blue }, at + off, self.rng.angle());
        (s.ai.goal, s.ai.room) = (at, 700.0);
        s
    }

    pub(crate) fn id(&mut self) -> u32 {
        self.next_id += 1;
        self.next_id
    }
    pub fn me(&self) -> &Ship {
        &self.ships[0]
    }
    /// The stop that the carriers have reached by now.
    pub fn now(&self) -> u64 {
        (self.time / crate::galaxy::STAY) as u64
    }
    pub fn say(&mut self, s: impl Into<String>) {
        self.message = (s.into(), 4.5);
    }
    /// Tonnes in the hold.
    pub fn cargo_used(&self) -> u32 {
        self.cargo.iter().zip(&GOODS).map(|(n, g)| n * g.bulk).sum()
    }
    pub fn room(&self) -> u32 {
        self.me().spec().cargo.saturating_sub(self.cargo_used() + self.life.reserved().0)
    }
    pub fn target_pos(&self) -> Option<DVec2> {
        match self.target? {
            Target::Body(i) => self.sys.bodies.get(i).map(|b| b.pos),
            Target::Ship(id) => self.ships.iter().find(|s| s.id == id).map(|s| s.pos),
        }
    }
    /// The closest body and the distance to its surface.
    pub fn nearest(&self) -> (usize, f64) {
        self.near(|b| !b.is_ground())
    }
    /// The closest star, planet or moon.
    pub fn nearest_world(&self) -> (usize, f64) {
        self.near(|b| !b.is_port())
    }
    fn near(&self, f: impl Fn(&Body) -> bool) -> (usize, f64) {
        let p = self.me().pos;
        self.sys.bodies.iter().enumerate().filter(|(_, b)| f(b)).map(|(i, b)| (i, (b.pos.distance(p) - b.radius).max(0.0)))
            .min_by(|a, b| a.1.total_cmp(&b.1)).unwrap_or((0, 0.0))
    }
    /// The station that can grant docking: the chosen one if it is in range, otherwise the nearest.
    pub fn station_near(&self) -> Option<usize> {
        let p = self.me().pos;
        let far = |i: usize| self.sys.bodies[i].pos.distance(p);
        let inside = (0..self.sys.bodies.len()).filter(|i| self.sys.bodies[*i].is_station() && far(*i) < DOCK_REQUEST);
        inside.min_by(|a, b| (self.target != Some(Target::Body(*a))).cmp(&(self.target != Some(Target::Body(*b)))).then(far(*a).total_cmp(&far(*b))))
    }

    // --- The anchor and gravity ---

    /// The star, planet or moon whose gravity rules at `p`: from the main star down to the innermost sphere of influence.
    pub fn ruler(&self, p: DVec2) -> usize {
        let b = &self.sys.bodies;
        let mut now = 0;
        loop {
            let depth = |i: usize| b[i].pos.distance(p) / b[i].reach / if i == self.anchor.host { 1.02 } else { 1.0 };
            let inside = (1..b.len()).filter(|i| b[*i].parent == now && !b[*i].is_port() && depth(*i) < 1.0);
            match inside.min_by(|i, j| depth(*i).total_cmp(&depth(*j))) {
                Some(i) => now = i,
                None => return now,
            }
        }
    }
    /// Ties the space around the player to a station.
    pub(crate) fn moor(&mut self, port: usize) {
        let b = &self.sys.bodies[port];
        let h = &self.sys.bodies[b.parent];
        self.anchor = Anchor { port: Some(port), host: b.parent, at: b.pos - h.pos, go: b.vel - h.vel, pos: b.pos, vel: b.vel };
    }
    /// Lets the anchor fall freely from `p`, on a round orbit.
    fn float(&mut self, p: DVec2) {
        let host = self.ruler(p);
        let h = &self.sys.bodies[host];
        let at = p - h.pos;
        let r = at.length().max(h.radius);
        // The same way round as everything else in the system
        let go = dvec2(at.y, -at.x).normalize_or(dvec2(1.0, 0.0)) * (h.gm / r).sqrt();
        self.anchor = Anchor { port: None, host, at, go, pos: p, vel: h.vel + go };
    }
    /// Puts the anchor where it belongs for the place of the player, whose own speed starts at zero.
    fn settle_anchor(&mut self) {
        let p = self.me().pos;
        match self.harbour(p, HARBOUR) {
            Some(i) => self.moor(i),
            None => self.float(p),
        }
    }
    /// Holds the ship above a body while the pilot is on the ground.
    pub(crate) fn hover(&mut self, i: usize) {
        let b = &self.sys.bodies[i];
        let up = DVec2::from_angle(self.ships[0].angle as f64);
        let (pos, vel) = (b.pos + up * low_orbit(b), b.vel);
        self.anchor = Anchor { port: None, host: i, at: pos - b.pos, go: DVec2::ZERO, pos, vel };
        (self.ships[0].pos, self.ships[0].vel) = (pos, Vec2::ZERO);
    }
    fn harbour(&self, p: DVec2, reach: f64) -> Option<usize> {
        let b = &self.sys.bodies;
        (0..b.len()).filter(|i| b[*i].is_station() && b[*i].pos.distance(p) < reach).min_by(|i, j| b[*i].pos.distance(p).total_cmp(&b[*j].pos.distance(p)))
    }
    /// Moves the anchor for `dt` seconds after the bodies have moved, and says how far it went.
    fn fall(&mut self, dt: f64) -> DVec2 {
        let before = self.anchor.pos;
        if let Some(i) = self.anchor.port {
            self.moor(i);
        } else {
            let h = &self.sys.bodies[self.anchor.host];
            let a = &mut self.anchor;
            // Half a push, a step, half a push: this way an orbit keeps its energy. The steps get shorter closer in
            let mut pull = physics::pull(h.gm, h.radius, a.at);
            let mut left = dt;
            for n in 0..3000 {
                let r = a.at.length();
                if left <= 0.0 || r < h.radius {
                    // Below the surface or the horizon there is nothing left to compute
                    break;
                }
                let pace = (h.gm / r.powi(3)).sqrt().max(a.go.length() / r);
                let dt = if n == 2999 { left } else { left.min(0.04 / pace) };
                left -= dt;
                a.go += pull * dt * 0.5;
                a.at += a.go * dt;
                pull = physics::pull(h.gm, h.radius, a.at);
                a.go += pull * dt * 0.5;
            }
            (a.pos, a.vel) = (h.pos + a.at, h.vel + a.go);
            let host = self.ruler(self.anchor.pos);
            if host != self.anchor.host {
                let h = &self.sys.bodies[host];
                (self.anchor.host, self.anchor.at, self.anchor.go) = (host, self.anchor.pos - h.pos, self.anchor.vel - h.vel);
            }
        }
        self.anchor.pos - before
    }
    /// Changes the velocity of everything that is measured against the anchor, so that nothing really changes.
    fn shift(&mut self, by: DVec2) {
        let by = by.as_vec2();
        self.ships.iter_mut().for_each(|s| s.vel += by);
        self.bolts.iter_mut().for_each(|b| b.vel += by);
    }
    /// Makes the ship itself the anchor.
    fn fold(&mut self) {
        let (p, v) = (self.ships[0].pos, self.anchor.vel + self.ships[0].vel.as_dvec2());
        self.shift(-self.ships[0].vel.as_dvec2());
        let h = &self.sys.bodies[self.anchor.host];
        self.anchor = Anchor { port: None, host: self.anchor.host, at: p - h.pos, go: v - h.vel, pos: p, vel: v };
    }
    fn follow(&mut self) {
        let p = self.me().pos;
        let far = p.distance(self.anchor.pos);
        let alone = self.ships.len() == 1;
        if let Some(i) = self.anchor.port {
            if far > HARBOUR * 1.3 {
                let v = self.anchor.vel;
                let h = &self.sys.bodies[self.anchor.host];
                self.anchor = Anchor { port: None, host: self.anchor.host, at: p - h.pos, go: v - h.vel, pos: p, vel: v };
                let _ = i;
            }
            return;
        }
        if let Some(i) = self.harbour(p, HARBOUR) {
            let old = self.anchor.vel;
            // Only when the ship nearly shares its orbit; otherwise the station just rushes past
            if (self.sys.bodies[i].vel - old).length() < 1500.0 {
                self.moor(i);
                self.shift(old - self.anchor.vel);
                return;
            }
        }
        if alone && (!self.me().assist || self.deep()) {
            self.fold();
        } else if far > TETHER {
            let h = &self.sys.bodies[self.anchor.host];
            (self.anchor.at, self.anchor.pos) = (p - h.pos, p);
        }
    }
    /// Acceleration of something that floats at `p`, as seen from the anchor, which falls as well: only the difference is left.
    pub fn gravity(&self, p: DVec2) -> DVec2 {
        let h = &self.sys.bodies[self.anchor.host];
        physics::pull(h.gm, h.radius, p - h.pos) - physics::pull(h.gm, h.radius, self.anchor.pos - h.pos)
    }
    /// Place and velocity of the player relative to a body.
    pub fn relative(&self, i: usize) -> (DVec2, DVec2) {
        let (me, b) = (self.me(), &self.sys.bodies[i]);
        (me.pos - b.pos, me.vel.as_dvec2() + self.anchor.vel - b.vel)
    }
    /// The free path around the ruling body.
    pub fn orbit(&self) -> (usize, physics::Orbit) {
        let i = self.anchor.host;
        let (at, vel) = self.relative(i);
        (i, physics::orbit(self.sys.bodies[i].gm, at, vel))
    }
    /// Moves a place out of planets and stars, up to where a ship can stay.
    pub(crate) fn clear(&self, p: DVec2) -> DVec2 {
        let floor = |b: &Body| if b.is_star() { b.radius * if matches!(b.kind, Kind::Star(c) if c.is_compact()) { 1.5 } else { 1.6 } } else { b.radius + (low_orbit(b) - b.radius) * 0.7 };
        let hit = self.sys.bodies.iter().find(|b| !b.is_port() && b.pos.distance(p) < floor(b));
        hit.map_or(p, |b| b.pos + (p - b.pos).normalize_or(dvec2(1.0, 0.0)) * floor(b) * 1.0001)
    }
    /// Lets time run faster while the ship only coasts.
    pub fn hurry(&mut self) {
        let max = self.warp_limit();
        if max == 0 {
            self.warp = 0;
            return self.say(if self.ships.len() > 1 { "Other ships are too close to speed up time" } else { "Time cannot run faster here" });
        }
        self.warp = if self.warp >= max { 0 } else { self.warp + 1 };
        if self.warp > 0 {
            self.say(format!("Time runs {} times faster", WARPS[self.warp]));
        }
    }
    pub fn can_hurry(&self) -> bool {
        self.warp_limit() > 0
    }
    fn warp_limit(&self) -> usize {
        let danger = self.ships[1..].iter().any(|s| hostile(Team::Player, s.team, self.bounty > 0));
        if self.mode != Mode::Normal || danger || self.autodock || self.charge.is_some() || self.tide > physics::TIDE_LIMIT { 0 } else if self.anchor.port.is_some() { 3 } else { 4 }
    }

    // --- Jumps ---

    pub fn range(&self) -> f32 {
        self.me().spec().range
    }
    /// Tonnes of fuel for a jump. The longest one takes a quarter of the tank.
    pub fn jump_cost(&self, ly: f32) -> f32 {
        let s = self.me().spec();
        s.fuel * 0.25 * (ly / s.range.max(0.1)).powf(1.6) * (1.0 - self.life.bonus().jump_fuel)
    }
    pub fn can_jump(&self, to: usize) -> Result<(), &'static str> {
        let ly = self.galaxy.distance(self.here, to);
        if to == self.here {
            Err("Already in this system")
        } else if !self.me().fit.has(Part::Jump) {
            Err("This ship has no jump drive")
        } else if ly > self.range() {
            Err("Out of jump range")
        } else if self.jump_cost(ly) > self.fuel {
            Err("Not enough fuel")
        } else {
            Ok(())
        }
    }
    /// Looks for the way with the fewest jumps and returns their number.
    pub fn plot(&mut self, to: usize) -> Option<usize> {
        let n = self.galaxy.stars.len();
        let mut from = vec![usize::MAX; n];
        let mut queue = std::collections::VecDeque::from([self.here]);
        from[self.here] = self.here;
        while let Some(a) = queue.pop_front() {
            for b in self.galaxy.around(a, self.range()) {
                if from[b] == usize::MAX {
                    from[b] = a;
                    queue.push_back(b);
                }
            }
        }
        (self.route, self.course) = (None, None);
        self.path.clear();
        if to == self.here || from[to] == usize::MAX {
            return None;
        }
        self.path.push(to);
        while from[self.path[0]] != self.here {
            self.path.insert(0, from[self.path[0]]);
        }
        (self.route, self.course) = (Some(self.path[0]), Some(to));
        Some(self.path.len())
    }
    /// Stuck: no system can be reached, and nothing here can fill the tank.
    pub fn stranded(&self) -> bool {
        !self.sys.bodies.iter().any(|b| matches!(b.kind, Kind::Star(c) if c.scoopable())) && self.galaxy.stars[self.here].stations == 0
            && self.galaxy.around(self.here, self.range()).all(|i| self.can_jump(i).is_err())
    }
    pub fn rescue(&mut self) {
        if self.stranded() {
            self.fuel = self.me().spec().fuel * 0.5;
            self.credits = (self.credits - RESCUE_PRICE).max(0);
            self.say("Fuel rescue filled half the tank");
        }
    }

    // --- Commands of the player ---

    /// Starts a drive: a jump when there is a route, otherwise supercruise.
    pub fn engage(&mut self) {
        if self.charge.take().is_some() {
            return self.say("Drive cancelled");
        }
        self.warp = 0;
        match (self.mode, self.route) {
            (Mode::Normal, Some(to)) => match self.can_jump(to) {
                Ok(()) => {
                    self.charge = Some((4.0, Drive::Jump(to)));
                    self.say(format!("Charging jump to {}", self.galaxy.stars[to].name));
                }
                Err(e) => self.say(e),
            },
            (Mode::Normal, None) => match self.can_travel() {
                Ok(to) => {
                    self.charge = Some((2.5, Drive::Cruise));
                    self.say(format!("Charging the drive for {}", self.sys.bodies[to].name));
                }
                Err(e) => {
                    self.say(e);
                    self.events.push(Event::Choose);
                }
            },
            (Mode::Cruise, _) => {
                self.drop_out(None);
                self.say("Dropped out. The destination is still set");
            }
            (Mode::Roam, _) => self.roam_stop(),
            _ => {}
        }
        self.autodock = false;
    }

    pub fn request_dock(&mut self) {
        if self.mode != Mode::Normal {
            return;
        }
        self.warp = 0;
        if self.autodock {
            self.autodock = false;
            return self.say("Docking cancelled");
        }
        match self.station_near() {
            Some(_) if self.bounty > 0 && self.ships.iter().any(|s| s.team == Team::Police && s.pos.distance(self.me().pos) < 6000.0) => {
                self.say("Docking denied: police pursuit in progress")
            }
            Some(i) => {
                self.autodock = true;
                self.ships[0].assist = true;
                self.target = Some(Target::Body(i));
                self.say("Docking granted. Station tugs take over");
            }
            None => self.say("No station in range"),
        }
    }

    pub fn undock(&mut self) {
        if let Mode::Docked(i) = self.mode {
            if let Some(why) = self.me().fit.fault() {
                return self.say(format!("{why}: the ship may not leave"));
            }
            let a = self.rng.angle();
            self.deck = None;
            if self.sys.bodies[i].is_ground() {
                return self.lift_off(self.sys.bodies[i].parent);
            }
            self.moor(i);
            let b = &self.sys.bodies[i];
            let me = &mut self.ships[0];
            me.pos = b.pos + dvec2(a.cos() as f64, a.sin() as f64) * (b.radius * 1.05 + me.spec().length as f64 * 0.6);
            me.angle = a;
            me.spin = 0.0;
            me.vel = Vec2::from_angle(a) * me.spec().speed * 0.4;
            me.assist = true;
            self.mode = Mode::Normal;
            self.target = None;
            self.populate();
            self.say("Undocked. Safe travels");
            self.events.push(Event::Save);
        }
    }

    // --- Changing place ---

    pub(crate) fn arrive(&mut self, to: usize) {
        self.here = to;
        self.sys = self.galaxy.system(to, self.epoch);
        self.deck = None;
        self.sys.turn(self.clock);
        self.land = None;
        let star = &self.sys.bodies[0];
        let edge = if matches!(star.kind, Kind::Star(c) if c.is_compact()) { (star.radius * 9.0).max(6.0e9) } else { star.radius * 6.0 };
        (self.tide, self.rate, self.warp) = (0.0, 1.0, 0);
        let a = self.ships[0].angle;
        self.ships.truncate(1);
        self.bolts.clear();
        // Facing the star, as jumps always end
        let me = &mut self.ships[0];
        me.pos = dvec2(-a.cos() as f64, -a.sin() as f64) * edge;
        me.vel = Vec2::ZERO;
        (self.site, self.trek, self.drift) = (None, None, vec![]);
        let p = self.clear(self.ships[0].pos);
        self.put(p);
        if self.deep() {
            self.ships[0].assist = false;
        }
        // Without a station the star is the first target: there the ship can fill its tank
        self.target = Some(Target::Body(self.sys.bodies.iter().position(Body::is_station).unwrap_or(0)));
        match self.course.filter(|c| *c != to) {
            Some(c) => { self.plot(c); }
            None => {
                (self.route, self.course) = (None, None);
                self.path.clear();
            }
        }
        self.events.push(Event::Arrived);
    }

    /// Used when a saved game is loaded.
    pub fn place(&mut self, system: usize, station: Option<usize>) {
        self.arrive(system);
        if let Some(i) = station.filter(|i| self.sys.bodies.get(*i).is_some_and(Body::is_port)) {
            self.place_dock(i);
        }
    }
    /// Puts the player into ordinary flight at a point of this system.
    pub fn put(&mut self, p: DVec2) {
        self.mode = Mode::Normal;
        self.cruise = 0.0;
        self.warp = 0;
        (self.voyage, self.incident, self.roaming) = (None, None, None);
        self.ships.truncate(1);
        self.bolts.clear();
        self.ships[0].pos = p;
        self.ships[0].vel = Vec2::ZERO;
        self.settle_anchor();
    }

    /// Ends supercruise, near a body when it was the target.
    pub(crate) fn drop_out(&mut self, to: Option<usize>) {
        let me = &mut self.ships[0];
        (me.assist, me.hold) = (true, None);
        let push = me.dir() * me.spec().speed * 0.5;
        let mut p = me.pos;
        if let Some(i) = to {
            let b = &self.sys.bodies[i];
            let mut from = (p - b.pos).normalize_or(dvec2(1.0, 0.0));
            if b.is_station() {
                // On the open side, never between the station and the ground
                let out = (b.pos - self.sys.bodies[b.parent].pos).normalize_or(dvec2(1.0, 0.0));
                let up = from.dot(out);
                from = (from - out * up + out * up.max(0.25)).normalize_or(out);
            }
            p = b.pos + from * if b.is_station() { b.radius + 3200.0 + self.me().spec().length as f64 } else if b.is_star() { star_berth(b) } else { low_orbit(b) };
        }
        let p = self.clear(p);
        self.put(p);
        self.ships[0].vel = push;
        // The helm calls, unless there is still something to do in the corridors
        if self.deck.as_ref().is_some_and(|d| d.fray.foes() == 0) {
            self.deck = None;
        }
        if self.deep() {
            self.ships[0].assist = false;
        }
        self.populate();
        self.events.push(Event::Dropped);
    }

    // --- Time ---

    pub fn update(&mut self, input: &Input, dt: f32) {
        // Long frames are split, so that flight is the same at 30, 60 and 120 Hz
        if let Some(n) = &mut self.notice {
            n.age += dt;
            if n.age > 6.0 {
                self.notice = None;
            }
        }
        let steps = (dt * 50.0).ceil().max(1.0);
        let dt = dt * self.pace() as f32;
        let steps = steps * self.pace() as f32;
        for i in 0..steps as u32 {
            let mut once = *input;
            once.ctrl.boost &= i == 0;
            let flies = self.voyage.is_some();
            self.step(&once, dt / steps);
            if flies && (self.voyage.is_none() || self.incident.is_some() || self.life.story.is_some()) {
                // Whatever ends the hurry ends it at once
                break;
            }
        }
    }

    fn step(&mut self, input: &Input, dt: f32) {
        self.time += dt as f64;
        self.message.1 -= dt;
        // Whoever walks around on board leaves the controls to the autopilot
        let walks = self.stroll(input, dt);
        let input = &if walks { Input { ctrl: Ctrl { throttle: input.ctrl.throttle, ..Ctrl::default() }, ..Input::default() } } else { *input };
        let busy = input.steering || input.ctrl.fire || input.ctrl.boost;
        if self.warp > 0 && (busy || self.warp > self.warp_limit()) {
            self.warp = 0;
            self.say("Normal time");
        }
        // Deep in the gravity of a collapsed star the rest of the universe seems to hurry
        let pass = dt as f64 / self.rate.max(0.05) * WARPS[self.warp];
        if self.warp > 0 && self.mode == Mode::Normal && self.anchor.port.is_none() {
            // Before the worlds move on: place and speed must belong to the same moment
            self.fold();
        }
        self.clock += pass;
        self.sys.turn(self.clock);
        if matches!(self.mode, Mode::Normal | Mode::Dead(_)) {
            let moved = self.fall(pass);
            for s in &mut self.ships {
                s.pos += moved;
                s.ai.goal += moved;
            }
            self.bolts.iter_mut().for_each(|b| b.pos += moved);
            self.drift.iter_mut().for_each(|d| d.pos += moved);
            if !self.bench {
                self.follow();
            }
        }
        if !self.bench {
            self.live(dt);
        }
        match self.mode {
            Mode::Docked(i) => {
                self.moor(i);
                self.ships[0].pos = self.sys.bodies[i].pos;
            }
            Mode::Dead(left) if left > dt => {
                self.mode = Mode::Dead(left - dt);
                self.space(&Ctrl::default(), dt);
            }
            Mode::Dead(_) => self.respawn(),
            Mode::Hyper { left, to } if left > dt => self.mode = Mode::Hyper { left: left - dt, to },
            Mode::Hyper { to, .. } => {
                self.jumps += 1;
                self.epoch = self.now();
                self.arrive(to);
                self.note_arrival();
                let s = &self.galaxy.stars[to];
                self.say(match (s.quark > 0, s.class) {
                    (true, Class::Quark) => format!("{}: the scan confirms a quark star!", s.name),
                    (true, _) => format!("{}: the scan shows an ordinary neutron star", s.name),
                    _ => format!("Arrived at {}", s.name),
                });
                self.events.push(Event::Save);
            }
            Mode::Descent { left, to } if left > dt => {
                self.mode = Mode::Descent { left: left - dt, to };
                self.hover(to);
            }
            Mode::Descent { to, .. } => self.touch_down(to),
            Mode::Surface(i) => {
                self.hover(i);
                // The town waits while the pilot is inside a building
                if self.deck.is_none() { self.walk(input, dt) }
            }
            Mode::Trek(i) => {
                self.hover(i);
                self.trek_step(dt);
            }
            Mode::Normal if self.warp > 0 => {
                // Only falling; everything else waits
                self.ships[0].recharge(dt);
                self.ships[0].thrust = 0.0;
                self.hazards(dt);
                self.meet_ground(dt);
            }
            Mode::Normal => {
                let ctrl = if self.autodock { self.dock_pilot(input) } else { input.ctrl };
                self.space(&ctrl, dt);
                if self.mode == Mode::Normal {
                    self.charge_drive(dt);
                    self.try_dock();
                    self.traffic(dt);
                    self.pick_up();
                    self.meet_ground(dt);
                }
            }
            Mode::Cruise => self.voyage_step(dt),
            Mode::Roam => self.roam_step(input, dt),
        }
        self.tend(dt);
        if !self.bench {
            self.book_step(dt);
        }
    }

    // --- On foot, inside ---

    /// Moves the player through the rooms around them. `true` while they are away from the controls.
    fn stroll(&mut self, input: &Input, dt: f32) -> bool {
        match self.mode {
            Mode::Docked(i) if !self.bench => {
                let site = Site::Station { system: self.here, body: i, hull: self.me().class() };
                if self.deck.as_ref().is_none_or(|d| d.site != site) {
                    let b = &self.sys.bodies[i];
                    let Kind::Station(_, port) = b.kind else { return false };
                    let people = if b.people < 1.0e4 { 10 } else if b.people < 1.0e5 { 20 } else { 30 };
                    self.deck = Some(Box::new(Deck::station(site, b.seed, b.faction, port, self.harbourmaster(b), (self.me().class(), self.me().faction()), people)));
                    self.gossip(&self.sys.bodies[i].name.clone());
                }
            }
            Mode::Surface(_) if self.deck.as_ref().is_some_and(|d| matches!(d.site, Site::House { .. })) => {}
            Mode::Normal | Mode::Cruise if self.deck.is_some() => {
                let danger = self.ships[1..].iter().any(|s| hostile(Team::Player, s.team, self.bounty > 0) && s.pos.distance(self.me().pos) < 12_000.0);
                let boarded = self.deck.as_ref().is_some_and(|d| d.fray.foes() > 0);
                if !boarded && (danger || self.me().quiet < 1.0 && self.mode == Mode::Normal) || self.tide > physics::TIDE_LIMIT {
                    self.deck = None;
                    self.say("Battle stations! You run back to the helm");
                    return false;
                }
            }
            _ => {
                self.deck = None;
                return false;
            }
        }
        let push = input.ctrl.aim.map_or(Vec2::ZERO, |a| Vec2::from_angle(a) * input.push);
        if let Some(d) = &mut self.deck {
            d.step(push, dt);
            self.credits += std::mem::take(&mut d.social.thanks);
            let deeds = std::mem::take(&mut d.social.deeds);
            if !deeds.is_empty() {
                self.remember(deeds);
                self.introduce();
            }
        }
        true
    }
    /// Tells the people on the deck what is new, and what everything is called.
    pub(crate) fn gossip(&mut self, place: &str) {
        let (rumours, names) = (crate::social::rumours(self), crate::social::names(self, place));
        if let Some(d) = &mut self.deck {
            (d.social.rumours, d.social.names) = (rumours, names);
        }
        self.introduce();
        // Friends who live here and are awake may walk past
        let here: Vec<_> = self.book.friends.iter().filter(|f| f.star == self.here && f.place == place && f.bond > -40 && matches!(crate::contacts::presence(f.faction, f.seed, self.time), crate::contacts::Presence::Online)).map(|f| (f.seed, f.faction, f.role)).collect();
        if let Some(d) = self.deck.as_mut().filter(|d| matches!(d.site, Site::Station { .. })) {
            d.invite(&here);
        }
    }
    /// The people on the deck know who has met the pilot before.
    pub(crate) fn introduce(&mut self) {
        let known: Vec<_> = self.book.friends.iter().map(|f| (f.seed, f.bond, f.known)).collect();
        if let Some(c) = self.land.as_mut().and_then(|l| l.city.as_mut()) { c.social.known.clone_from(&known) }
        if let Some(d) = &mut self.deck { d.social.known = known }
    }
    /// Through the door of a building in a town, or with its lift to another floor.
    pub fn enter(&mut self) {
        let Some(l) = self.land.as_ref() else { return };
        let Some(t) = l.doorstep() else { return };
        let kind = crate::indoors::House::of(t.id);
        self.floor(t.id, kind, 0, self.sys.bodies[l.body].faction);
        if let Some(l) = &mut self.land {
            // There is air inside
            (l.vel, l.air) = (Vec2::ZERO, l.air_max);
            if let Some(c) = &mut l.city { c.social.meeting = None }
        }
    }
    fn floor(&mut self, id: u64, kind: crate::indoors::House, floor: u8, faction: Faction) {
        self.deck = Some(Box::new(Deck::house(id, kind, floor, faction)));
        self.gossip(kind.name());
        if let (Some(d), Some(c)) = (&mut self.deck, self.land.as_ref().and_then(|l| l.city.as_ref())) {
            d.social.names[2].clone_from(&c.social.names[2]);
        }
    }
    pub fn lift(&mut self) {
        let Some(Site::House { id, kind, floor }) = self.deck.as_ref().map(|d| d.site) else { return };
        let next = if floor + 1 < kind.floors(id) { floor + 1 } else { 0 };
        self.floor(id, kind, next, self.deck.as_ref().map_or(Faction::Human, |d| d.faction));
        // One steps out of the lift, not through the front door
        if let Some(d) = &mut self.deck {
            if let Some(k) = d.desks.iter().find(|k| k.what == crate::deck::Use::Lift) {
                (d.pos, d.face) = (k.spot, std::f32::consts::FRAC_PI_2);
            }
        }
        self.say(if next == 0 { "Ground floor".to_string() } else { format!("Floor {next}") });
    }
    /// Tells the people of a town what is new.
    pub(crate) fn chatter(&mut self) {
        let Some(l) = self.land.as_ref().filter(|l| l.city.is_some()) else { return };
        let (body, region) = (l.body, l.region);
        let place = self.regions_of(body).get(region).map_or(self.sys.bodies[body].name.clone(), |r| r.name.clone());
        let mut names = crate::social::names(self, &place);
        names[2].clone_from(&self.sys.bodies[body].name);
        let rumours = crate::social::rumours(self);
        if let Some(c) = self.land.as_mut().and_then(|l| l.city.as_mut()) {
            (c.social.rumours, c.social.names) = (rumours, names);
        }
        self.introduce();
    }

    /// Leaves the helm to walk through the own ship.
    pub fn rise(&mut self) {
        if matches!(self.mode, Mode::Normal | Mode::Cruise) && self.deck.is_none() {
            self.rooms_ready();
            self.deck = Some(Box::new(self.own_deck()));
            self.say("The autopilot has the helm");
        }
    }
    pub fn take_helm(&mut self) {
        // On a journey there is nothing to steer: the pilot stays among the crew
        if self.mode == Mode::Normal {
            self.deck = None;
        }
    }
    /// The next stop of the carrier where the ship is docked, and what the passage costs.
    pub fn passage(&self) -> Option<(usize, i64)> {
        let c = &self.galaxy.carriers[self.galaxy.carrier(self.dock_station()?)?];
        Some((c.stop(self.epoch + 1), 800 + 40 * self.me().spec().length as i64))
    }
    /// Stays on board while the carrier jumps to its next stop.
    pub fn ride(&mut self) {
        let Some((to, price)) = self.passage() else { return };
        let Some(name) = self.dock_station().map(|b| b.name.clone()) else { return };
        if price > self.credits {
            return self.say("Not enough credits for the passage");
        }
        if to == self.here {
            return self.say("This ship stays where it is");
        }
        self.credits -= price;
        // The time until it leaves passes on board; when the pilot came late, it leaves at once
        self.epoch += 1;
        let start = self.epoch as f64 * crate::galaxy::STAY + 1.0;
        let wait = (start - self.time).max(0.0);
        self.time += wait;
        self.clock += wait;
        self.jumps += 1;
        self.arrive(to);
        self.note_arrival();
        if let Some(i) = self.sys.bodies.iter().position(|b| b.is_carrier() && b.name == name) {
            self.place_dock(i);
        }
        self.say(format!("{name} has jumped to {}", self.galaxy.stars[to].name));
        self.events.push(Event::Save);
    }
    fn place_dock(&mut self, i: usize) {
        self.moor(i);
        self.ships[0].pos = self.sys.bodies[i].pos;
        self.mode = Mode::Docked(i);
        self.target = None;
    }

    fn charge_drive(&mut self, dt: f32) {
        let Some((left, drive)) = self.charge else { return };
        if left > dt {
            self.charge = Some((left - dt, drive));
            return;
        }
        self.charge = None;
        self.autodock = false;
        self.ships.truncate(1);
        self.bolts.clear();
        match drive {
            Drive::Cruise => self.set_out(),
            Drive::Jump(to) => {
                self.fuel = (self.fuel - self.jump_cost(self.galaxy.distance(self.here, to))).max(0.0);
                self.mode = Mode::Hyper { left: 4.0, to };
            }
        }
    }

    pub(crate) fn overheat(&mut self, dt: f32) {
        if self.me().heat > 100.0 && matches!(self.mode, Mode::Normal | Mode::Cruise | Mode::Roam) {
            let me = &mut self.ships[0];
            me.heat = me.heat.min(150.0);
            me.hull -= (me.heat - 100.0) * 0.0025 * me.spec().hull * dt;
            if me.hull <= 0.0 {
                self.die();
            }
        }
    }

    fn dock_pilot(&mut self, input: &Input) -> Ctrl {
        self.ships[0].hold = None;
        if input.steering {
            self.autodock = false;
            self.say("Autopilot released");
            return input.ctrl;
        }
        let Some(i) = self.station_near() else {
            self.autodock = false;
            return input.ctrl;
        };
        let me = self.me();
        let b = &self.sys.bodies[i];
        let d = (b.pos - me.pos).as_vec2();
        // As fast as the tugs can still stop
        let speed = (2.0 * 14.0 * (d.length() - b.radius as f32 * 0.25).max(0.0)).sqrt().clamp(25.0, 650.0);
        let want = d.normalize_or_zero() * speed + (b.vel - self.anchor.vel).as_vec2();
        self.ships[0].hold = Some(want);
        Ctrl { aim: Some(d.y.atan2(d.x)), fire: input.ctrl.fire, ..Ctrl::default() }
    }

    fn try_dock(&mut self) {
        let Some(i) = self.station_near().filter(|_| self.autodock) else { return };
        let b = &self.sys.bodies[i];
        if self.me().pos.distance(b.pos) > b.radius * 0.42 {
            return;
        }
        self.dock(i);
    }
    pub(crate) fn dock(&mut self, i: usize) {
        self.mode = Mode::Docked(i);
        // Insurance needs an address that stays where it is
        if !self.sys.bodies[i].is_carrier() {
            self.home = (self.here, i);
        }
        (self.autodock, self.charge, self.target) = (false, None, None);
        self.ships.truncate(1);
        self.bolts.clear();
        let at = self.sys.bodies[i].pos;
        let me = &mut self.ships[0];
        (me.pos, me.vel, me.heat, me.shield, me.hold) = (at, Vec2::ZERO, 0.0, me.spec().shield, None);
        self.docked(i);
        self.welcome_mail();
        self.events.push(Event::Save);
    }

    pub(crate) fn die(&mut self) {
        let me = &self.ships[0];
        self.events.push(Event::Boom { pos: me.pos, vel: me.vel, size: me.spec().length / 18.0 });
        self.mode = Mode::Dead(3.5);
        (self.charge, self.autodock, self.rate, self.warp, self.land) = (None, false, 1.0, 0, None);
        self.wrecked();
        self.say("Ship destroyed");
    }

    /// Insurance: the ship comes back, the cargo is lost, and 5% of the price of the ship is due.
    fn respawn(&mut self) {
        let fit = self.me().fit.clone();
        self.credits = (self.credits - fit.price() / 20).max(0);
        self.cargo = [0; GOODS.len()];
        self.ships = vec![Ship::new(1, fit, Team::Player, DVec2::ZERO, 0.0)];
        self.tune();
        self.fuel = self.me().spec().fuel;
        self.bounty = 0;
        self.epoch = self.now();
        self.place(self.home.0, Some(self.home.1));
        self.say("Insurance replaced your ship");
        self.events.push(Event::Save);
    }

    // --- Ordinary space ---

    fn space(&mut self, ctrl: &Ctrl, dt: f32) {
        let dead = matches!(self.mode, Mode::Dead(_));
        let cargo = self.cargo_used() as f32;
        let tugs = self.autodock && !dead;
        if !self.bench {
            (self.ships[0].load, self.ships[0].dry) = (self.fuel + cargo, self.fuel <= 0.0);
            if self.deep() && self.ships[0].assist {
                self.ships[0].assist = false;
                self.say("Gravity is too steep here for flight assist");
            }
        }
        for i in 0..self.ships.len() {
            if i == 0 && dead {
                continue;
            }
            let c = if i == 0 && !self.bench { *ctrl } else { self.think(i, dt) };
            if (i > 0 || !tugs) && self.ships[i].hold.is_some() {
                self.ships[i].hold = None;
            }
            let mut outside = self.surroundings(i, dt);
            if i == 0 && tugs {
                let s = &self.ships[0];
                outside += ((s.hold.unwrap_or(s.vel) - s.vel) / dt).clamp_length_max(18.0);
            }
            if self.ships[i].fly(&c, outside, dt) {
                self.events.push(Event::Boost(self.ships[i].pos));
            }
            if i == 0 && !self.bench {
                let me = &self.ships[0];
                let used = (me.burn * me.accel() * me.mass()) as f64 / physics::EXHAUST * dt as f64 * (1.0 - self.life.bonus().fuel as f64);
                self.fuel = (self.fuel - used as f32).max(0.0);
            }
            if c.fire {
                self.shoot(i);
            }
        }
        self.fly_bolts(dt);
        self.bury();
        if !matches!(self.mode, Mode::Dead(_)) && !self.bench {
            self.hazards(dt);
            self.overheat(dt);
        }
    }

    /// Gravity and air at a ship.
    fn surroundings(&mut self, i: usize, dt: f32) -> Vec2 {
        let pos = self.ships[i].pos;
        let mut sum = self.gravity(pos).as_vec2();
        self.ships[i].plasma = 0.0;
        let b = &self.sys.bodies[self.anchor.host];
        let air = physics::air(b, b.pos.distance(pos) - b.radius) as f32;
        if air > 0.0 {
            let s = &mut self.ships[i];
            let wind = s.vel + (self.anchor.vel - b.vel).as_vec2();
            let v = wind.length();
            // Drag grows with the square of the speed, heating with its cube
            sum -= wind * (0.0010 * air * v).min(0.5 / dt);
            let hot = 2.0e-8 * air * v.powi(3);
            s.heat += hot.min(90.0) * dt;
            s.plasma = (hot / 25.0).min(1.0);
        }
        sum
    }

    /// What happens when flight ends at a planet: a landing where there is ground, pressure where there is none.
    fn meet_ground(&mut self, dt: f32) {
        let i = self.anchor.host;
        let b = &self.sys.bodies[i];
        let h = b.pos.distance(self.me().pos) - b.radius;
        if b.is_star() {
            if h < 0.0 {
                self.ships[0].heat += 400.0 * dt;
            }
        } else if physics::is_gas(b) {
            if h < 0.0 {
                self.warp = 0;
                let me = &mut self.ships[0];
                me.hull -= me.spec().hull * 0.12 * dt;
                if self.message.1 < 0.5 {
                    self.say("The pressure is crushing the hull");
                }
                if self.ships[0].hull <= 0.0 {
                    self.die();
                }
            }
        } else if h < if physics::air(b, 0.0) > 0.0 { 30_000.0 } else { 2_500.0 } {
            self.warp = 0;
            self.descend(i);
        }
    }

    /// Whether the player has crossed an event horizon or hit a star that has no way out.
    fn swallowed(&mut self) -> bool {
        let p = self.me().pos;
        let Some((name, hole, torn)) = self.sys.bodies.iter().find_map(|b| match b.kind {
            Kind::Star(c) if c.is_compact() && b.pos.distance(p) < b.radius => Some((b.name.clone(), c.is_hole(), physics::tide(b, b.radius, self.me().spec().length as f64) > physics::TIDE_LIMIT)),
            _ => None,
        }) else { return false };
        self.die();
        self.say(if torn { format!("Torn apart by the tidal forces of {name}") } else if hole { format!("Lost beyond the event horizon of {name}") } else { format!("Crushed on the surface of {name}") });
        true
    }

    /// What stars do to a ship in ordinary flight: light, tides, magnetic fields and beams.
    pub(crate) fn hazards(&mut self, dt: f32) {
        (self.tide, self.rate) = (0.0, 1.0);
        if self.swallowed() {
            return;
        }
        for i in 0..self.sys.bodies.len() {
            let b = &self.sys.bodies[i];
            let Kind::Star(class) = b.kind else { continue };
            let d = self.me().pos - b.pos;
            let far = d.length();
            if far > (b.radius * 30.0).max(1.0e9) {
                continue;
            }
            self.tide = self.tide.max(self.tide_of(b));
            self.rate = self.rate.min(physics::clock_rate(b, far));
            let beam = wrap((d.y.atan2(d.x) - physics::beam(b, self.clock)) as f32 * 2.0) * 0.5;
            let x = (far / b.radius) as f32;
            let me = &mut self.ships[0];
            if class.scoopable() && x < 4.2 {
                // Close to a star the scoops drink hydrogen from its wind
                let full = me.spec().fuel;
                self.fuel = (self.fuel + full * 0.045 * dt).min(full);
            }
            if !class.is_compact() {
                me.heat += match class { Class::L => 8.0, Class::WhiteDwarf => 40.0, Class::O | Class::WolfRayet => 80.0, _ => 60.0 } / (x * x) * dt;
            }
            if class == Class::Magnetar && far < 2.0e8 {
                // The strongest magnets known drain everything that carries a current
                let k = (2.0e7 / far).min(4.0) as f32;
                me.shield = (me.shield - me.spec().shield * 0.5 * k * dt).max(0.0);
                me.weapon = (me.weapon - 60.0 * k * dt).max(0.0);
            }
            if class == Class::Pulsar && far < 4.0e8 && beam.abs() < 0.12 {
                me.heat += 55.0 * dt;
            }
        }
        let over = self.tide / physics::TIDE_LIMIT;
        if over > 1.0 {
            self.ships[0].hull -= self.me().spec().hull * (0.025 + 0.02 * over.ln() as f32) * dt;
            if self.message.1 <= 0.5 {
                self.say("Tidal forces are stretching the ship");
            }
            if self.ships[0].hull <= 0.0 {
                self.die();
                self.say("Torn apart by tidal forces");
            }
        }
    }
}

impl Default for Game {
    fn default() -> Self {
        Game::new()
    }
}

/// Distance of the Sun from the Earth, for texts.
pub const ASTRONOMICAL: f64 = AU;
