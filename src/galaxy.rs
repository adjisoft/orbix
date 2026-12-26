//! The Milky Way: real stars, the real Solar System, known exoplanets, and everything that orbits them. No drawing here.
//!
//! Star data comes from `assets/stars.txt` (see `tools/catalog.py`). Planets that astronomy does not know yet are generated.

pub use crate::economy::Trade as Economy;
use crate::economy::Profile;
use crate::kinds::Faction;
use crate::regions::regions;
use crate::rng::{derive, fbm, Rng};
use macroquad::math::{dvec2, vec2, vec3, DVec2, Vec2, Vec3};
use std::f64::consts::TAU;

/// Everything has its true size, in metres and seconds.
pub const AU: f64 = 1.495_978_707e11;
pub const EARTH: f64 = 6.371e6;
pub const SUN_RADIUS: f64 = 6.957e8;
/// G times the mass of the Sun, and the radius of its horizon if it were a black hole.
pub const SUN_GM: f64 = 1.327_124_4e20;
pub const HORIZON: f64 = 2953.25;

const STARS: &str = include_str!("../assets/stars.txt");
const FIGURES: &str = include_str!("../assets/figures.txt");

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Class { O, B, A, F, G, K, M, L, WhiteDwarf, Neutron, BlackHole, WolfRayet, Pulsar, Magnetar, Quark, Supermassive }

impl Class {
    fn parse(s: &str) -> Class {
        match s {
            "O" => Class::O, "B" => Class::B, "A" => Class::A, "F" => Class::F, "G" => Class::G, "K" => Class::K,
            "L" => Class::L, "D" => Class::WhiteDwarf, "N" | "Q" => Class::Neutron, "X" => Class::BlackHole,
            "W" => Class::WolfRayet, "P" => Class::Pulsar, "T" => Class::Magnetar, "S" => Class::Supermassive, _ => Class::M,
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            Class::O => "Blue star, class O",
            Class::B => "Blue-white star, class B",
            Class::A => "White star, class A",
            Class::F => "Yellow-white star, class F",
            Class::G => "Yellow star, class G",
            Class::K => "Orange star, class K",
            Class::M => "Red star, class M",
            Class::L => "Brown dwarf",
            Class::WhiteDwarf => "White dwarf",
            Class::Neutron => "Neutron star",
            Class::BlackHole => "Black hole",
            Class::WolfRayet => "Wolf-Rayet star",
            Class::Pulsar => "Pulsar",
            Class::Magnetar => "Magnetar",
            Class::Quark => "Quark star",
            Class::Supermassive => "Supermassive black hole",
        }
    }
    pub fn color(self) -> [f32; 3] {
        match self {
            Class::O => [0.61, 0.74, 1.0],
            Class::B => [0.70, 0.81, 1.0],
            Class::A => [0.84, 0.90, 1.0],
            Class::F => [0.98, 0.96, 0.98],
            Class::G => [1.0, 0.91, 0.72],
            Class::K => [1.0, 0.76, 0.48],
            Class::M => [1.0, 0.55, 0.32],
            Class::L => [0.72, 0.30, 0.24],
            Class::WhiteDwarf => [0.88, 0.94, 1.0],
            Class::Neutron => [0.60, 0.72, 1.0],
            Class::BlackHole => [1.0, 0.66, 0.34],
            Class::WolfRayet => [0.60, 0.68, 1.0],
            Class::Pulsar => [0.66, 0.84, 1.0],
            Class::Magnetar => [0.62, 0.55, 1.0],
            Class::Quark => [0.95, 0.45, 0.95],
            Class::Supermassive => [1.0, 0.62, 0.25],
        }
    }
    /// Texture in `assets/sky`.
    pub fn look(self) -> &'static str {
        ["star_o", "star_b", "star_a", "star_f", "star_g", "star_k", "star_m", "star_l", "star_d", "neutron", "hole_stellar", "star_wr", "pulsar", "magnetar", "quark", "hole_super"][self as usize]
    }
    /// Only ordinary stars can refill the tank.
    pub fn scoopable(self) -> bool {
        (self as usize) < Class::L as usize
    }
    pub fn is_hole(self) -> bool {
        matches!(self, Class::BlackHole | Class::Supermassive)
    }
    /// Collapsed stars: no light to speak of, but gravity that bends space.
    pub fn is_compact(self) -> bool {
        self.is_hole() || matches!(self, Class::Neutron | Class::Pulsar | Class::Magnetar | Class::Quark)
    }
    /// Typical mass in units of the Sun.
    fn mass(self, giant: bool) -> f64 {
        [30.0, 6.0, 2.0, 1.3, 1.0, 0.7, 0.3, 0.05, 0.6, 1.4, 9.0, 20.0, 1.4, 1.5, 1.2, 4.3e6][self as usize] * if giant { 1.8 } else { 1.0 }
    }
    /// Typical surface temperature in kelvin. Collapsed stars give next to no light.
    fn kelvin(self, giant: bool) -> f64 {
        match self {
            Class::K if giant => 4_300.0,
            Class::M if giant => 3_500.0,
            _ => [38_000.0, 18_000.0, 8_700.0, 6_600.0, 5_700.0, 4_600.0, 3_100.0, 1_500.0, 11_000.0, 0.0, 0.0, 70_000.0, 0.0, 0.0, 0.0, 0.0][self as usize],
        }
    }
    /// Typical radius in metres; for black holes the event horizon.
    fn radius(self, mass: f64, spectrum: &str) -> f64 {
        let size = if spectrum.contains("Ia") { 3 } else if spectrum.contains("Ib") { 2 } else if spectrum.contains("II") { 1 } else { 0 };
        SUN_RADIUS * match self {
            Class::O => [8.5, 14.0, 20.0, 24.0][size],
            Class::B => [4.0, 7.0, 35.0, 70.0][size],
            Class::A => [1.9, 4.0, 60.0, 180.0][size],
            Class::F => [1.4, 5.0, 65.0, 200.0][size],
            Class::G => [1.0, 11.0, 80.0, 220.0][size],
            Class::K => [0.76, 18.0, 150.0, 450.0][size],
            Class::M => [0.32, 75.0, 520.0, 900.0][size],
            Class::L => 0.10,
            Class::WhiteDwarf => 0.0105,
            Class::WolfRayet => 2.6,
            Class::Neutron | Class::Pulsar | Class::Magnetar => return 12_000.0,
            Class::Quark => return 10_000.0,
            Class::BlackHole | Class::Supermassive => return HORIZON * mass,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum World { Rock, Desert, Lava, Ice, Ocean, Terra, Gas, HotJupiter, MiniNeptune }

impl World {
    pub fn name(self) -> &'static str {
        ["Rocky world", "Desert world", "Lava world", "Ice world", "Ocean world", "Earth-like world", "Gas giant", "Hot Jupiter", "Ice giant"][self as usize]
    }
    fn looks(self) -> &'static [&'static str] {
        match self {
            World::Rock => &["rock1", "rock2", "rock3"],
            World::Desert => &["desert1", "desert2"],
            World::Lava => &["lava1", "lava2"],
            World::Ice => &["ice1", "ice2"],
            World::Ocean => &["ocean1"],
            World::Terra => &["terra1", "terra2", "terra3"],
            World::Gas => &["gas1", "gas2", "gas3", "gas4"],
            World::HotJupiter => &["hotjup1"],
            World::MiniNeptune => &["minnep1", "minnep2"],
        }
    }
    /// Colour and strength of the air seen at the edge.
    pub fn air(self) -> ([f32; 3], f32) {
        match self {
            World::Rock => ([0.6, 0.6, 0.6], 0.0),
            World::Desert => ([1.0, 0.70, 0.45], 0.35),
            World::Lava => ([1.0, 0.38, 0.12], 0.55),
            World::Ice => ([0.65, 0.85, 1.0], 0.25),
            World::Ocean | World::Terra => ([0.42, 0.68, 1.0], 0.9),
            World::Gas => ([0.95, 0.85, 0.70], 0.4),
            World::HotJupiter => ([1.0, 0.50, 0.25], 0.8),
            World::MiniNeptune => ([0.50, 0.80, 1.0], 0.6),
        }
    }
}

/// Station model, which also decides its texture.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Port {
    Ring, Cylinder, Outpost, Refinery,
    /// Ships large enough to be a harbour. They travel from star to star.
    Capital, Titan,
    /// Not in space at all: a spaceport on the surface of a world.
    Ground,
}

impl Port {
    pub fn name(self) -> &'static str {
        ["Ring habitat", "Trade port", "Outpost", "Refinery platform", "Travelling capital ship", "Travelling titan", "Land station"][self as usize]
    }
    /// Half of its true width, metres.
    pub fn radius(self) -> f64 {
        [2000.0, 1600.0, 420.0, 950.0, 1100.0, 2600.0, 900.0][self as usize]
    }
    pub fn travels(self) -> bool {
        matches!(self, Port::Capital | Port::Titan)
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind { Star(Class), Planet(World), Moon(World), Station(Economy, Port) }

#[derive(Clone, Debug)]
pub struct Body {
    pub name: String,
    pub kind: Kind,
    pub look: &'static str,
    pub ring: Option<&'static str>,
    /// Body it circles. Parents always come first in the list.
    pub parent: usize,
    pub orbit: f64,
    pub phase: f64,
    /// Seconds for one turn; negative turns the other way.
    pub period: f64,
    pub pos: DVec2,
    pub vel: DVec2,
    pub radius: f64,
    /// G times its mass, m³/s².
    pub gm: f64,
    /// Radius of its sphere of influence, where its gravity rules. Endless for the main star.
    pub reach: f64,
    /// Mass in units of the Sun. Only stars have one.
    pub mass: f64,
    pub seed: u64,
    /// Who runs it; only stations have an owner of their own.
    pub faction: Faction,
    /// People on board of a station.
    pub people: f64,
    /// For a station on the ground: which region of its world.
    pub region: usize,
    pub note: String,
}

impl Star {
    /// What decides prices at one of its stations.
    pub fn profile(&self, b: &Body) -> Option<Profile> {
        let Kind::Station(trade, _) = b.kind else { return None };
        Some(Profile { seed: b.seed, system: self.seed, trade, faction: b.faction, population: b.people, danger: self.danger, distance: self.ly as f64 })
    }
}

impl Body {
    /// Solid ground, where a ship or its lander can set down.
    pub fn has_ground(&self) -> bool {
        matches!(self.kind, Kind::Planet(w) | Kind::Moon(w) if !matches!(w, World::Gas | World::HotJupiter | World::MiniNeptune))
    }
    pub fn world(&self) -> Option<World> {
        if let Kind::Planet(w) | Kind::Moon(w) = self.kind { Some(w) } else { None }
    }
    pub fn describe(&self) -> &'static str {
        match self.kind {
            Kind::Star(c) => c.name(),
            Kind::Planet(w) => w.name(),
            Kind::Moon(_) => "Moon",
            Kind::Station(e, _) => e.name(),
        }
    }
    /// A station in space.
    pub fn is_station(&self) -> bool {
        matches!(self.kind, Kind::Station(_, p) if p != Port::Ground)
    }
    /// A station on the surface of a world.
    pub fn is_ground(&self) -> bool {
        matches!(self.kind, Kind::Station(_, Port::Ground))
    }
    /// Any place where a ship can dock and trade.
    pub fn is_port(&self) -> bool {
        matches!(self.kind, Kind::Station(..))
    }
    /// A harbour that travels from star to star.
    pub fn is_carrier(&self) -> bool {
        matches!(self.kind, Kind::Station(_, p) if p.travels())
    }
    pub fn is_star(&self) -> bool {
        matches!(self.kind, Kind::Star(_))
    }
}

pub struct System {
    pub bodies: Vec<Body>,
    /// Inner and outer edge of asteroid belts around the main star, metres.
    pub belts: Vec<(f64, f64)>,
}

impl System {
    /// Puts every body where it is at time `t` and works out how fast it moves.
    pub fn turn(&mut self, t: f64) {
        for i in 1..self.bodies.len() {
            let b = &self.bodies[i];
            let a = b.phase + TAU * t / b.period;
            // y points down on the screen, so this runs counter-clockwise as seen from the north
            let (host, w) = (&self.bodies[b.parent], TAU / b.period);
            let pos = host.pos + dvec2(a.cos(), -a.sin()) * b.orbit;
            let vel = host.vel + dvec2(-a.sin(), -a.cos()) * b.orbit * w;
            (self.bodies[i].pos, self.bodies[i].vel) = (pos, vel);
        }
    }
}

#[derive(Clone, Debug)]
pub struct Star {
    pub name: String,
    /// Made up by the game, because no survey has a name for every star.
    pub made: bool,
    /// Background picture seen from here.
    pub back: &'static str,
    /// What this object is, empty for ordinary stars.
    pub note: &'static str,
    /// Chance in percent that this compact star is made of quarks. The odds are an invention of the game.
    pub quark: u8,
    /// In units of the Sun.
    pub mass: f64,
    /// Catalogue name, for example "Alpha Canis Majoris" for Sirius.
    pub designation: &'static str,
    /// Three-letter constellation code, empty for Sol.
    pub con: &'static str,
    pub pos: Vec2,
    /// True distance from Sol, light years.
    pub ly: f32,
    pub class: Class,
    pub giant: bool,
    pub spectrum: &'static str,
    pub magnitude: f32,
    /// Right ascension and declination in degrees.
    pub sky: Vec2,
    pub mates: Vec<(String, Class)>,
    pub stations: usize,
    pub danger: u8,
    pub seed: u64,
    /// The faction whose law rules here.
    pub owner: Faction,
}

pub struct Figure { pub con: &'static str, pub name: &'static str, pub lines: Vec<Vec<Vec2>> }

/// A capital ship or titan with a harbour on board. It spends one `STAY` at every stop of its route, then jumps to the next.
#[derive(Clone, Debug)]
pub struct Carrier { pub name: String, pub faction: Faction, pub port: Port, pub route: Vec<usize>, seed: u64 }

/// Seconds of play that a carrier stays in one system.
pub const STAY: f64 = 3600.0;
const CARRIERS: usize = 42;

impl Carrier {
    /// The system where it is during one epoch, a count of `STAY`.
    pub fn stop(&self, epoch: u64) -> usize {
        self.route[(epoch % self.route.len() as u64) as usize]
    }
    fn trade(&self) -> Economy {
        [Economy::Military, Economy::Technology, Economy::Industry, Economy::Tourism, Economy::Research][(self.seed >> 9) as usize % 5]
    }
}

pub struct Galaxy { pub stars: Vec<Star>, pub figures: Vec<Figure>, pub carriers: Vec<Carrier>, grid: Vec<Vec<u16>> }

impl Default for Galaxy {
    fn default() -> Self {
        Galaxy::new()
    }
}

impl Star {
    /// What kind of star it is, with giants named as such.
    pub fn describe(&self) -> String {
        if self.quark > 0 {
            return format!("Neutron star, quark star odds {}%", self.quark);
        }
        let size = if !self.giant { "star" } else if self.spectrum.contains("Ia") || self.spectrum.contains("Ib") { "supergiant" } else { "giant" };
        self.class.name().replacen(" star", &format!(" {size}"), if self.class == Class::Neutron { 0 } else { 1 })
    }
    /// Colour on the map. It does not tell what a quark star candidate turns out to be.
    pub fn color(&self) -> [f32; 3] {
        if self.quark > 0 { Class::Neutron.color() } else { self.class.color() }
    }
    /// Colour of the nebula around it, for the map.
    pub fn nebula(&self) -> Option<[f32; 3]> {
        Some(match self.back {
            _ if self.made || self.note.is_empty() => return None,
            "bg_pillars" | "bg_ring" | "bg_dumbbell" | "bg_catseye" => [0.25, 0.75, 0.70],
            "bg_crab" | "bg_remnant" | "bg_veil" => [0.45, 0.55, 1.0],
            "bg_helix" | "bg_butterfly" | "bg_homunculus" | "bg_wolf" => [1.0, 0.50, 0.25],
            "bg_pleiades" => [0.35, 0.50, 1.0],
            "bg_rosette" | "bg_trifid" | "bg_lagoon" | "bg_omega" | "bg_horsehead" | "bg_orion" | "bg_carina" => [1.0, 0.30, 0.40],
            _ => return None,
        })
    }
}

impl Galaxy {
    pub fn new() -> Galaxy {
        let mut stars = vec![Star {
            name: "Sol".into(), designation: "The Sun", con: "", pos: Vec2::ZERO, ly: 0.0, class: Class::G, giant: false, spectrum: "G2V", magnitude: -26.74,
            made: false, back: "bg_milkyway", note: "", quark: 0, mass: 1.0,
            sky: Vec2::ZERO, mates: vec![], stations: 11, danger: 0, seed: 1, owner: Faction::Human,
        }];
        for (i, l) in STARS.lines().filter(|l| !l.starts_with('#')).enumerate() {
            let f: Vec<&'static str> = l.split('|').collect();
            let num = |k: usize| f[k].parse::<f32>().unwrap_or(0.0);
            let seed = derive(0x04B1_7000, i as u64);
            let mut r = Rng(seed);
            let pos = vec2(num(3), num(4));
            // People live near Sol and near famous stars; the far reaches are empty and lawless
            let far = pos.length();
            let bright = if num(9) < 2.6 { 0.35 } else { 0.0 };
            let stations = if r.chance(1.15 - far / 120.0 + bright) { 1 + r.below(if far < 45.0 { 4 } else { 2 }) } else { 0 };
            let stations = if f[0] == "Sagittarius A*" || f[0] == "Alpha Centauri" { stations.max(1) } else { stations };
            let (class, giant) = (Class::parse(f[6]), f[7] == "1");
            let back = BACKS.into_iter().find(|b| &b[3..] == f[13]).unwrap_or_else(|| background(f[2], pos));
            stars.push(Star {
                made: false, back, note: f[14], quark: ODDS.iter().find(|o| o.0 == f[0]).map_or(0, |o| o.1),
                mass: MASSES.iter().find(|m| m.0 == f[0]).map_or(class.mass(giant), |m| m.1),
                name: f[0].into(), designation: f[1], con: f[2], pos, ly: num(5), class, giant, spectrum: f[8], magnitude: num(9),
                sky: vec2(num(10), num(11)),
                mates: f[12].split(',').filter_map(|m| m.split_once(':')).map(|(n, c)| (n.to_string(), Class::parse(c))).collect(),
                stations, danger: if far < 12.0 { 0 } else { (far / 48.0 + r.range(-0.7, 1.1)).clamp(0.0, 3.0) as u8 }, seed, owner: territory(pos),
            });
        }
        let figures = FIGURES.lines().filter(|l| !l.starts_with('#')).filter_map(|l| {
            let mut f = l.split('|');
            let (con, name, lines) = (f.next()?, f.next()?, f.next()?);
            let point = |p: &str| p.split_once(',').and_then(|(a, d)| Some(vec2(a.parse().ok()?, d.parse().ok()?)));
            Some(Figure { con, name, lines: lines.split(';').map(|part| part.split(' ').filter_map(point).collect()).collect() })
        }).collect();
        survey(&mut stars);
        let mut grid = vec![vec![]; GRID * GRID];
        for (i, s) in stars.iter().enumerate() {
            let (x, y) = cell(s.pos);
            grid[y * GRID + x].push(i as u16);
        }
        let mut g = Galaxy { stars, figures, carriers: vec![], grid };
        g.launch();
        g
    }
    /// Sends the carriers on their way. Each one visits a handful of neighbours over and over.
    fn launch(&mut self) {
        let ports: Vec<usize> = (0..self.stars.len()).filter(|i| self.stars[*i].stations > 0).collect();
        for n in 0..CARRIERS {
            let seed = derive(0xCA44_1E45, n as u64);
            let mut r = Rng(seed);
            // The first one is at home around Sol, so that every new pilot can visit it
            let start = if n == 0 { 0 } else { r.pick(&ports) };
            let faction = if n == 0 { Faction::Human } else { self.stars[start].owner };
            let mut route = vec![start];
            for _ in 0..4 + r.below(4) {
                let here = route[route.len() - 1];
                let mut near: Vec<usize> = self.around(here, 29.0).filter(|i| !route.contains(i) && self.stars[*i].stations > 0).collect();
                near.sort_by(|a, b| self.distance(here, *a).total_cmp(&self.distance(here, *b)));
                near.truncate(4);
                if near.is_empty() {
                    break;
                }
                route.push(r.pick(&near));
            }
            // Back the same way, so that no leg is longer than the drive allows
            let back: Vec<usize> = route[1..route.len().max(2) - 1].iter().rev().copied().collect();
            route.extend(back);
            let mut name = crate::career::vessel(seed, faction);
            while self.carriers.iter().any(|c| c.name == name) {
                name = crate::career::vessel(r.next(), faction);
            }
            let port = if n == 0 || r.chance(0.3) { Port::Titan } else { Port::Capital };
            self.carriers.push(Carrier { name, faction, port, route, seed });
        }
    }
    /// Numbers of the carriers that are in a system during an epoch.
    pub fn visitors(&self, system: usize, epoch: u64) -> impl Iterator<Item = usize> + '_ {
        (0..self.carriers.len()).filter(move |n| self.carriers[*n].stop(epoch) == system)
    }
    pub fn carrier(&self, b: &Body) -> Option<usize> {
        self.carriers.iter().position(|c| b.is_carrier() && c.name == b.name)
    }
    /// A system with the carriers that visit it. They come after everything else, so that no number changes.
    pub fn system(&self, i: usize, epoch: u64) -> System {
        let mut s = system(&self.stars[i]);
        for n in self.visitors(i, epoch) {
            let c = &self.carriers[n];
            // Around a world with a harbour of its own, but on a higher orbit
            let fixed: Vec<usize> = s.bodies.iter().filter(|b| b.is_station() && !b.is_carrier()).map(|b| b.parent).collect();
            let host = fixed.get((c.seed >> 20) as usize % fixed.len().max(1)).copied().unwrap_or(0);
            let mut b = port(c.name.clone(), c.trade(), c.port, c.seed).body;
            b.faction = c.faction;
            b.parent = host;
            b.orbit = low_orbit(&s.bodies[host]) * (1.09 + 0.05 * s.bodies.iter().filter(|b| b.is_carrier()).count() as f64);
            b.period = TAU * (b.orbit.powi(3) / s.bodies[host].gm).sqrt();
            let next = &self.stars[c.stop(epoch + 1)];
            b.note = format!("{}. Next stop: {}", c.port.name(), next.name);
            s.bodies.push(b);
        }
        s.turn(0.0);
        s
    }
    /// What decides prices on a carrier: the same wherever it is.
    pub fn profile_of(&self, i: usize, b: &Body) -> Option<Profile> {
        self.stars[if b.is_carrier() { 0 } else { i }].profile(b)
    }
    /// Decides for one pilot which candidates really are quark stars.
    pub fn settle(&mut self, pilot: u64) {
        for s in self.stars.iter_mut().filter(|s| s.quark > 0) {
            s.class = if Rng(derive(s.seed, pilot)).chance(s.quark as f32 / 100.0) { Class::Quark } else { Class::Neutron };
        }
    }
    /// Every other star within `range`, at most `BOX` light years on the map.
    pub fn around(&self, i: usize, range: f32) -> impl Iterator<Item = usize> + '_ {
        let (x, y) = cell(self.stars[i].pos);
        let span = |c: usize| c.saturating_sub(1)..=(c + 1).min(GRID - 1);
        span(y).flat_map(move |y| span(x).map(move |x| y * GRID + x)).flat_map(|c| &self.grid[c]).map(|j| *j as usize).filter(move |j| *j != i && self.distance(i, *j) <= range)
    }

    pub fn distance(&self, a: usize, b: usize) -> f32 {
        self.stars[a].pos.distance(self.stars[b].pos)
    }
    pub fn figure(&self, con: &str) -> Option<&Figure> {
        self.figures.iter().find(|f| f.con == con)
    }
}

// --- Building a system ---

/// Side of a square of the search grid. No ship may jump farther.
const BOX: f32 = 30.0;
const GRID: usize = 20;
fn cell(p: Vec2) -> (usize, usize) {
    let at = |v: f32| ((v / BOX + GRID as f32 * 0.5).max(0.0) as usize).min(GRID - 1);
    (at(p.x), at(p.y))
}

const BACKS: [&str; 24] = [
    "bg_milkyway", "bg_orion", "bg_carina", "bg_veil", "bg_dark", "bg_core", "bg_pillars", "bg_crab", "bg_ring", "bg_helix", "bg_dumbbell", "bg_catseye", "bg_butterfly", "bg_homunculus",
    "bg_rosette", "bg_trifid", "bg_lagoon", "bg_omega", "bg_horsehead", "bg_remnant", "bg_wolf", "bg_pleiades", "bg_globular", "bg_cluster",
];
/// Chances that a compact star is a quark star. Science has no agreed numbers; these belong to the game.
const ODDS: [(&str, u8); 3] = [("RX J1856.5-3754", 15), ("3C 58", 15), ("HESS J1731-347", 35)];
/// Measured masses, in units of the Sun.
const MASSES: [(&str, f64); 14] = [
    ("Sagittarius A*", 4.3e6), ("Cygnus X-1", 21.2), ("Gaia BH1", 9.6), ("Gaia BH2", 8.9), ("Gaia BH3", 33.0), ("V404 Cygni", 9.0), ("A0620-00", 6.6), ("GRO J1655-40", 6.3), ("GRS 1915+105", 12.4),
    ("XTE J1118+480", 7.0), ("V4641 Sagittarii", 6.4), ("HESS J1731-347", 0.77), ("Eta Carinae", 100.0), ("Sirius", 2.06),
];

/// Measured radii, in units of the Sun.
#[rustfmt::skip]
const RADII: [(&str, f64); 46] = [
    ("Betelgeuse", 764.0), ("Antares", 680.0), ("Rigel", 78.9), ("Deneb", 203.0), ("Aldebaran", 45.1), ("Arcturus", 25.4), ("Pollux", 9.06), ("Capella", 12.0), ("Canopus", 71.0), ("Polaris", 46.3), ("Spica", 7.47),
    ("Sirius", 1.71), ("Sirius B", 0.0084), ("Vega", 2.52), ("Altair", 1.79), ("Fomalhaut", 1.84), ("Procyon", 2.05), ("Procyon B", 0.0123), ("Regulus", 4.35), ("Achernar", 9.2), ("Castor", 2.09), ("Bellatrix", 5.75), ("Mira", 332.0),
    ("Alpha Centauri", 1.22), ("Toliman", 0.86), ("Proxima Centauri", 0.154), ("Barnard's Star", 0.187), ("Wolf 359", 0.144), ("Lalande 21185", 0.392), ("Epsilon Eridani", 0.738), ("Tau Ceti", 0.793), ("61 Cygni", 0.665), ("61 Cygni B", 0.595),
    ("Epsilon Indi", 0.711), ("TRAPPIST-1", 0.119), ("Gliese 581", 0.302), ("Gliese 876", 0.372), ("Teegarden's Star", 0.120), ("Mu Cephei", 972.0), ("VY Canis Majoris", 1420.0), ("Eta Carinae", 240.0), ("WR 124", 11.9), ("Gacrux", 84.0), ("Scheat", 95.0),
    ("Mirach", 86.4), ("Enif", 211.0),
];
/// Real mean distance of companion stars, astronomical units. The others are invented.
const APART: [(&str, f64); 9] = [("Toliman", 23.5), ("Proxima Centauri", 600.0), ("Sirius B", 19.8), ("Procyon B", 15.2), ("61 Cygni B", 84.0), ("Luyten 726-8 B", 5.5), ("70 Ophiuchi B", 23.2), ("Kruger 60 B", 9.5), ("Achird B", 71.0)];

/// Who rules at a place on the map: humans around Sol, the Covenant to one side, Axiom towards the core. The borders are ragged.
fn territory(pos: Vec2) -> Faction {
    let wild = |seed: u32| (fbm(pos.x * 0.02 + 40.0, pos.y * 0.02 + 40.0, 3, seed) - 0.5) * 1.6;
    let far = pos.length() / 60.0;
    let d = pos.normalize_or_zero();
    let human = 0.9 - far * 0.45 + wild(1);
    let augmented = d.dot(vec2(0.87, 0.5)) * far.min(1.4) * 0.8 + wild(2);
    let synthetic = d.dot(vec2(-0.45, -0.9)) * far.min(1.4) * 0.8 + wild(3);
    if pos.length() < 14.0 || human > augmented.max(synthetic) { Faction::Human } else if augmented > synthetic { Faction::Augmented } else { Faction::Synthetic }
}

/// The view from ordinary stars, by the part of the sky they lie in.
fn background(con: &str, pos: Vec2) -> &'static str {
    let far = pos.length();
    match con {
        _ if pos.distance(vec2(0.0, -234.0)) < 45.0 => "bg_core",
        "Ori" | "Mon" | "Tau" if far > 60.0 => "bg_orion",
        "Car" | "Vel" | "Cen" | "Pup" if far > 60.0 => "bg_carina",
        "Cyg" | "Lyr" | "Vul" | "Cep" | "Cas" if far > 50.0 => "bg_veil",
        "Vir" | "Com" | "CVn" | "Scl" | "Phe" | "For" | "Leo" | "Boo" if far > 40.0 => "bg_dark",
        _ => "bg_milkyway",
    }
}

// --- Stars without a name ---

/// Radius on the map to light years; see `tools/catalog.py`.
pub fn unbend(r: f32) -> f32 {
    if r <= 30.0 { r } else { 30.0 * (r / 30.0 - 1.0).exp() }
}
fn unit(ra: f32, dec: f32) -> Vec3 {
    let (a, d) = (ra.to_radians(), dec.to_radians());
    vec3(d.cos() * a.cos(), d.cos() * a.sin(), d.sin())
}
/// Galactic longitude and latitude to right ascension and declination, all in degrees.
fn equatorial(l: f64, b: f64) -> Vec2 {
    let (l, b, dp) = ((122.93192 - l).to_radians(), b.to_radians(), 27.12825f64.to_radians());
    let d = (b.sin() * dp.sin() + b.cos() * dp.cos() * l.cos()).asin();
    let a = 192.85948 + (b.cos() * l.sin()).atan2(b.sin() * dp.cos() - b.cos() * dp.sin() * l.cos()).to_degrees();
    vec2(a.rem_euclid(360.0) as f32, d.to_degrees() as f32)
}

/// Fills the disc of the Milky Way between the known stars. Names follow the real catalogues, but their numbers lie
/// beyond the last real entry, so that nothing false is said about a real star.
fn survey(stars: &mut Vec<Star>) {
    const STEP: f32 = 8.5;
    const HALF: i32 = 32;
    let real = stars.len();
    let sky: Vec<(Vec3, &'static str)> = stars[1..].iter().map(|s| (unit(s.sky.x, s.sky.y), s.con)).collect();
    let mut used = std::collections::HashSet::new();
    for n in 0..(2 * HALF * 2 * HALF) as u64 {
        let seed = derive(0x5A7E_1117, n);
        let mut r = Rng(seed);
        let (cx, cy) = (n as i32 % (2 * HALF) - HALF, n as i32 / (2 * HALF) - HALF);
        let pos = vec2(cx as f32 + r.range(0.12, 0.88), cy as f32 + r.range(0.12, 0.88)) * STEP;
        let far = pos.length();
        let ly = unbend(far);
        // From the centre of the Galaxy, in light years
        let core = (pos / far.max(0.001) * ly).distance(vec2(0.0, -26_700.0));
        if far < 36.0 || core > 50_000.0 || r.chance((core - 30_000.0) / 40_000.0) || stars[..real].iter().any(|s| s.pos.distance(pos) < 4.0) {
            continue;
        }
        let l = (-pos.x).atan2(-pos.y).to_degrees().rem_euclid(360.0) as f64;
        // The disc is about a thousand light years thick
        let b = ((r.range(-1.0, 1.0) * r.unit() * 500.0 / ly).clamp(-0.6, 0.6).asin() as f64).to_degrees();
        let at = equatorial(l, b);
        let p = unit(at.x, at.y);
        let con = sky.iter().max_by(|a, b| a.0.dot(p).total_cmp(&b.0.dot(p))).map_or("Sgr", |s| s.1);
        // Bright stars are chosen more often than nature makes them, as in every real catalogue
        let roll = r.unit() * 100.0;
        let mut sum = 0.0;
        let class = [(Class::O, 2.0), (Class::B, 9.0), (Class::A, 12.0), (Class::F, 13.0), (Class::G, 16.0), (Class::K, 17.0), (Class::L, 3.0), (Class::WhiteDwarf, 4.0), (Class::Neutron, 0.4), (Class::Pulsar, 1.0), (Class::Magnetar, 0.2), (Class::BlackHole, 0.8), (Class::WolfRayet, 0.7)]
            .into_iter().find(|c| { sum += c.1; roll < sum }).map_or(Class::M, |c| c.0);
        let giant = match class { Class::G | Class::K | Class::M => r.chance(0.25), Class::A | Class::B => r.chance(0.06), _ => false };
        let spectrum: &[&'static str] = match (class, giant) {
            (Class::O, _) => &["O6V", "O7V", "O8V", "O9V"], (Class::B, false) => &["B1V", "B3V", "B5V", "B8V"], (Class::B, true) => &["B2Ia", "B8Ib"], (Class::A, false) => &["A0V", "A2V", "A5V", "A7V"], (Class::A, true) => &["A0Ib", "A3Ia"],
            (Class::F, _) => &["F0V", "F3V", "F5V", "F8V"], (Class::G, false) => &["G0V", "G2V", "G5V", "G8V"], (Class::G, true) => &["G5III", "G8III"], (Class::K, false) => &["K0V", "K2V", "K5V", "K7V"], (Class::K, true) => &["K0III", "K2III", "K4III"],
            (Class::M, false) => &["M0V", "M2V", "M4V", "M6V"], (Class::M, true) => &["M1III", "M4III", "M7III"], (Class::L, _) => &["L1", "L4", "L8", "T3", "T7"], (Class::WhiteDwarf, _) => &["DA2", "DA5", "DB3", "DQ6"],
            (Class::WolfRayet, _) => &["WN5", "WN8", "WC6", "WC9"], (Class::Pulsar, _) => &["PSR"], (Class::Magnetar, _) => &["MGR"], (Class::BlackHole, _) => &["BH"], _ => &["NS"],
        };
        let spectrum = r.pick(spectrum);
        let hours = at.x / 15.0;
        let (h, m, sec) = (hours as u32, (hours.fract() * 60.0) as u32, (hours * 60.0).fract() * 60.0);
        let (sign, dd) = (if at.y < 0.0 { '-' } else { '+' }, at.y.abs());
        let (d, dm, ds) = (dd as u32, (dd.fract() * 60.0) as u32, (dd * 60.0).fract() * 60.0);
        let mut turn = 0;
        // Tried again in the rare case that a number was drawn twice
        let name = loop {
            let kind = r.unit();
            let name = match class {
                Class::Pulsar | Class::Neutron => format!("PSR J{h:02}{m:02}{sign}{d:02}{dm:02}"),
                Class::Magnetar => format!("SGR {h:02}{m:02}{sign}{d:02}"),
                Class::BlackHole => format!("MAXI J{h:02}{m:02}{sign}{:03}", (dd * 10.0) as u32),
                Class::WolfRayet => format!("WR {}", 200 + r.below(700)),
                Class::WhiteDwarf => format!("WD J{h:02}{m:02}{:02}{sign}{d:02}{dm:02}{:02}", sec as u32, ds as u32),
                Class::L => format!("WISE J{h:02}{m:02}{:02}{sign}{d:02}{dm:02}{:02}", sec as u32, ds as u32),
                _ if kind < if ly < 3000.0 { 0.42 } else { 0.18 } => format!("HIP {}", 130_000 + r.below(60_000)),
                _ if kind < if ly < 3000.0 { 0.86 } else { 0.48 } => format!("HD {}", 360_000 + r.below(140_000)),
                _ if kind < 0.72 => format!("TYC {}-{}-1", 9_538 + r.below(462), 1 + r.below(9_999)),
                _ if kind < 0.94 => format!("2MASS J{h:02}{m:02}{:04}{sign}{d:02}{dm:02}{:03}", (sec * 100.0) as u32, (ds * 10.0) as u32),
                _ => format!("Gaia DR3 {}", 6_917_600_000_000_000_000 + r.next() % 99_999_999_999),
            };
            turn += 1;
            if used.insert(name.clone()) {
                break name;
            } else if turn > 5 {
                break format!("{name} {n}");
            }
        };
        let bright = [-5.0, -1.2, 1.6, 3.2, 4.9, 6.8, 10.0, 17.0, 12.5, 22.0, 20.0, -5.5, 22.0, 21.0, 22.0, 9.0][class as usize] - if giant { 5.0 } else { 0.0 };
        let mates = if !class.is_compact() && r.chance(0.16) { vec![(format!("{name} B"), r.pick(&[Class::K, Class::M, Class::M, Class::WhiteDwarf, Class::G]))] } else { vec![] };
        let stations = if r.chance(0.30 - far / 1200.0) { 1 + r.below(2) } else { 0 };
        let nebula = stars[..real].iter().find(|s| s.pos.distance(pos) < 7.0 && matches!(s.back, "bg_rosette" | "bg_lagoon" | "bg_orion" | "bg_carina" | "bg_core"));
        stars.push(Star {
            made: true, back: nebula.map_or_else(|| background(con, pos), |s| s.back), note: "", quark: 0, mass: class.mass(giant), designation: "Procedural star",
            name, con, pos, ly, class, giant, spectrum, magnitude: bright + 5.0 * (ly / 32.6).log10(), sky: at, mates, stations,
            danger: (far / 62.0 + r.range(-1.2, 0.8)).clamp(0.0, 3.0) as u8, seed, owner: territory(pos),
        });
    }
}

/// A name that settlers might have given to their world.
fn settled(r: &mut Rng) -> String {
    let a = r.pick(&["Ae", "Al", "An", "Ar", "Bel", "Bor", "Cal", "Cor", "Da", "Dor", "El", "Es", "Fa", "Gal", "Hal", "Il", "Is", "Ka", "Kor", "La", "Lum", "Ma", "Mir", "Na", "Nor", "O", "Or", "Pel", "Qua", "Ra", "Sa", "Sel", "Ta", "Tir", "Ul", "Va", "Ver", "Xan", "Yl", "Zeph"]);
    let b = r.pick(&["a", "ada", "ali", "ana", "ari", "e", "eli", "ena", "eri", "i", "ida", "ili", "ino", "ira", "o", "oli", "ona", "ora", "u", "una"]);
    let c = r.pick(&["bia", "ca", "dea", "don", "dris", "gard", "la", "lon", "mar", "mea", "nia", "nis", "phe", "ra", "ria", "ris", "ron", "sa", "stra", "tha", "tis", "tor", "va", "vos", "xis"]);
    format!("{a}{b}{c}")
}

struct Node { body: Body, au: f64, kids: Vec<Node> }

/// Orbit of the stations of a world, counted from its centre: low, but above any air.
pub fn low_orbit(b: &Body) -> f64 {
    match b.kind {
        Kind::Star(c) if c.is_compact() => (b.radius * 40.0).max(4.0e9),
        Kind::Star(_) => b.radius * 12.0,
        _ => b.radius + (b.radius * 0.06).max(18_000.0),
    }
}

fn node(name: impl Into<String>, kind: Kind, look: &'static str, radius: f64, seed: u64) -> Node {
    let phase = Rng(derive(seed, 3)).unit() as f64 * TAU;
    Node { body: Body { name: name.into(), kind, look, ring: None, parent: 0, orbit: 0.0, phase, period: 1.0, pos: DVec2::ZERO, vel: DVec2::ZERO, radius, gm: 0.0, reach: f64::INFINITY, mass: 0.0, seed, faction: Faction::Human, people: 0.0, region: 0, note: String::new() }, au: 0.0, kids: vec![] }
}

/// Gravity from the real pull at the surface, measured in Earth's.
fn heavy(n: &mut Node, gravity: f64) {
    n.body.gm = gravity * 9.80665 * n.body.radius.powi(2);
}
/// Gravity of a star from its mass.
fn shine(mut n: Node, mass: f64) -> Node {
    n.body.mass = mass;
    n.body.gm = SUN_GM * mass;
    n
}

fn port(name: impl Into<String>, e: Economy, p: Port, seed: u64) -> Node {
    let look = ["station_ring", "station_cylinder", "station_outpost", "station_refinery", "capital", "titan", ""][p as usize];
    let mut n = node(name, Kind::Station(e, p), look, p.radius(), seed);
    n.body.note = p.name().into();
    n.body.people = [1.6e6, 7.0e5, 3.5e3, 3.0e4, 1.2e4, 9.0e4, 1.0e5][p as usize] * Rng(derive(seed, 5)).range(0.4, 2.2) as f64;
    n
}

/// Sets the orbits of everything below `n`. `au` of a planet is its real distance; moons without a known one get theirs here.
fn arrange(n: &mut Node, limit: f64) {
    let low = low_orbit(&n.body);
    let (host, gm, radius) = (n.body.is_star(), n.body.gm, n.body.radius);
    // Stations share the lowest orbit, evenly spaced
    let ports = n.kids.iter().filter(|k| k.body.is_station()).count();
    let first = n.kids.iter().find(|k| k.body.is_station()).map_or(0.0, |k| k.body.phase);
    let (mut p, mut m) = (0, 0);
    // Moons without a measured orbit fill the room between the planet and the edge of its reach
    let free = |n: &Node| n.kids.iter().filter(|k| !k.body.is_station() && k.au <= 0.0).count() as i32;
    let step = 1.55 + (n.body.seed >> 7 & 63) as f64 * 0.006;
    let (near, far) = (radius * 2.4, limit * 0.4);
    let crowded = |count: i32| near * 1.4f64.powi(count) > far;
    while !host && free(n) > 0 && crowded(free(n)) {
        // No room for all of them: the last one without a station of its own was never captured
        let Some(i) = n.kids.iter().rposition(|k| !k.body.is_station() && k.au <= 0.0 && k.kids.is_empty()) else { break };
        n.kids.remove(i);
    }
    let count = free(n);
    let outer = radius * 4.2 * step.powi(count);
    let (inner, step) = if outer > far && count > 0 && !host { (near, (far / near).max(1.01).powf(1.0 / count as f64)) } else { (radius * 4.2, step) };
    for k in &mut n.kids {
        if k.body.is_station() {
            k.body.orbit = low;
            k.body.phase = first + TAU * p as f64 / ports as f64;
            p += 1;
        } else {
            if k.au > 0.0 {
                k.body.orbit = k.au * AU;
            } else {
                m += 1;
                k.body.orbit = inner * step.powi(m);
            }
            k.body.orbit = k.body.orbit.max(if host { radius * 1.6 } else { radius * 1.5 });
            k.body.reach = (k.body.orbit * (k.body.gm / gm).powf(0.4)).clamp(k.body.radius * 1.02, k.body.orbit * 0.45);
            let reach = k.body.reach;
            arrange(k, reach);
        }
        // Kepler's third law
        k.body.period = TAU * (k.body.orbit.powi(3) / gm).sqrt();
    }
}

fn flatten(n: Node, parent: usize, out: &mut Vec<Body>) {
    let me = out.len();
    out.push(Body { parent, ..n.body });
    for k in n.kids {
        flatten(k, me, out);
    }
}

fn facts(au: f64, earths: f64, gravity: f64, kelvin: f64) -> String {
    let far = if au >= 10.0 { format!("{au:.1}") } else { format!("{au:.2}") };
    format!("{far} AU, {earths:.2} Earth radii, {gravity:.2} g, {kelvin:.0} K")
}

type Row = (&'static str, f64, f64, f64, f64, f64, World, &'static str);

/// Name, AU (moons: thousand km), Earth radii, surface gravity, temperature, longitude on 1 January 2000, type, texture.
#[rustfmt::skip]
const SOL: [Row; 10] = [
    ("Mercury", 0.387, 0.383, 0.38, 440.0, 252.3, World::Rock, "mercury"),
    ("Venus", 0.723, 0.950, 0.90, 737.0, 182.0, World::Desert, "venus"),
    ("Earth", 1.000, 1.000, 1.00, 288.0, 100.5, World::Terra, "earth"),
    ("Mars", 1.524, 0.532, 0.38, 210.0, 355.4, World::Desert, "mars"),
    ("Ceres", 2.766, 0.074, 0.03, 168.0, 160.0, World::Rock, "ceres"),
    ("Jupiter", 5.203, 11.21, 2.53, 165.0, 34.4, World::Gas, "jupiter"),
    ("Saturn", 9.537, 9.449, 1.07, 134.0, 49.9, World::Gas, "saturn"),
    ("Uranus", 19.19, 4.007, 0.89, 76.0, 313.2, World::MiniNeptune, "uranus"),
    ("Neptune", 30.07, 3.883, 1.14, 72.0, 304.9, World::MiniNeptune, "neptune"),
    ("Pluto", 39.48, 0.186, 0.06, 44.0, 238.9, World::Ice, "pluto"),
];
#[rustfmt::skip]
const MOONS: [(&str, Row); 10] = [
    ("Earth", ("Moon", 384.4, 0.273, 0.17, 220.0, 218.3, World::Rock, "moon")),
    ("Mars", ("Phobos", 9.4, 0.0017, 0.0006, 233.0, 35.0, World::Rock, "asteroid2")),
    ("Mars", ("Deimos", 23.5, 0.0010, 0.0003, 233.0, 190.0, World::Rock, "asteroid4")),
    ("Jupiter", ("Io", 421.7, 0.286, 0.18, 110.0, 106.0, World::Lava, "io")),
    ("Jupiter", ("Europa", 671.0, 0.245, 0.13, 102.0, 176.0, World::Ice, "europa")),
    ("Jupiter", ("Ganymede", 1070.4, 0.413, 0.15, 110.0, 121.0, World::Ice, "ganymede")),
    ("Jupiter", ("Callisto", 1882.7, 0.378, 0.13, 134.0, 85.0, World::Rock, "callisto")),
    ("Saturn", ("Titan", 1221.9, 0.404, 0.14, 94.0, 120.0, World::Desert, "titan")),
    ("Neptune", ("Triton", 354.8, 0.212, 0.08, 38.0, 264.0, World::Ice, "triton")),
    ("Uranus", ("Titania", 435.9, 0.124, 0.04, 70.0, 77.0, World::Ice, "ice2")),
];
#[rustfmt::skip]
const SOL_PORTS: [(&str, &str, Economy, Port); 11] = [
    ("Earth", "Gagarin Station", Economy::Technology, Port::Ring),
    ("Moon", "Armstrong Dock", Economy::Industry, Port::Cylinder),
    ("Mars", "Valles Port", Economy::Agriculture, Port::Ring),
    ("Venus", "Venera Outpost", Economy::Refinery, Port::Outpost),
    ("Ceres", "Piazzi Works", Economy::Mining, Port::Refinery),
    ("Ganymede", "Galilei Port", Economy::Tourism, Port::Cylinder),
    ("Europa", "Conamara Station", Economy::Technology, Port::Outpost),
    ("Titan", "Huygens Refinery", Economy::Refinery, Port::Refinery),
    ("Uranus", "Herschel Outpost", Economy::Refinery, Port::Outpost),
    ("Triton", "Le Verrier Station", Economy::Military, Port::Outpost),
    ("Pluto", "Tombaugh Outpost", Economy::Research, Port::Outpost),
];

type Exo = (&'static str, f64, f64, World);

/// Planets known to astronomy: name, AU, Earth radii (often estimated from mass), likely type.
/// A second entry in the system name picks a companion star, as with Proxima.
#[rustfmt::skip]
pub const KNOWN: [(&str, &[Exo]); 31] = [
    ("Lich", &[("Draugr", 0.19, 0.34, World::Rock), ("Poltergeist", 0.36, 1.50, World::Rock), ("Phobetor", 0.46, 1.45, World::Rock)]),
    ("Proxima Centauri", &[("Proxima d", 0.029, 0.81, World::Rock), ("Proxima b", 0.049, 1.07, World::Desert)]),
    ("Barnard's Star", &[("Barnard d", 0.019, 0.75, World::Lava), ("Barnard b", 0.023, 0.75, World::Rock), ("Barnard c", 0.027, 0.76, World::Rock), ("Barnard e", 0.038, 0.60, World::Rock)]),
    ("Lalande 21185", &[("Lalande 21185 b", 0.079, 1.40, World::Desert), ("Lalande 21185 c", 2.94, 3.70, World::MiniNeptune)]),
    ("Epsilon Eridani", &[("AEgir", 3.50, 11.8, World::Gas)]),
    ("Lacaille 9352", &[("Lacaille 9352 b", 0.068, 1.60, World::Lava), ("Lacaille 9352 c", 0.120, 1.90, World::Desert)]),
    ("Ross 128", &[("Ross 128 b", 0.050, 1.10, World::Ocean)]),
    ("Epsilon Indi", &[("Epsilon Indi Ab", 28.4, 12.0, World::Gas)]),
    ("Tau Ceti", &[("Tau Ceti e", 0.538, 1.60, World::Desert), ("Tau Ceti f", 1.334, 1.60, World::Ice)]),
    ("Luyten's Star", &[("Luyten c", 0.036, 1.06, World::Lava), ("Luyten b", 0.091, 1.50, World::Ocean)]),
    ("Teegarden's Star", &[("Teegarden b", 0.026, 1.05, World::Terra), ("Teegarden c", 0.046, 1.05, World::Ocean), ("Teegarden d", 0.079, 0.90, World::Ice)]),
    ("Gliese 1061", &[("Gliese 1061 b", 0.021, 1.10, World::Lava), ("Gliese 1061 c", 0.035, 1.20, World::Desert), ("Gliese 1061 d", 0.054, 1.20, World::Ocean)]),
    ("Wolf 1061", &[("Wolf 1061 b", 0.038, 1.20, World::Lava), ("Wolf 1061 c", 0.089, 1.60, World::Desert), ("Wolf 1061 d", 0.470, 2.20, World::MiniNeptune)]),
    ("Gliese 876", &[("Gliese 876 d", 0.021, 1.90, World::Lava), ("Gliese 876 c", 0.130, 11.0, World::Gas), ("Gliese 876 b", 0.208, 12.0, World::Gas), ("Gliese 876 e", 0.334, 3.50, World::MiniNeptune)]),
    ("82 G. Eridani", &[("82 G. Eridani b", 0.126, 1.30, World::Lava), ("82 G. Eridani c", 0.360, 1.50, World::Desert), ("82 G. Eridani d", 1.36, 1.80, World::Ocean)]),
    ("Gliese 581", &[("Gliese 581 e", 0.028, 1.20, World::Lava), ("Gliese 581 b", 0.041, 4.00, World::MiniNeptune), ("Gliese 581 c", 0.072, 1.80, World::Desert)]),
    ("61 Virginis", &[("61 Virginis b", 0.050, 2.10, World::Lava), ("61 Virginis c", 0.218, 4.30, World::MiniNeptune), ("61 Virginis d", 0.476, 4.60, World::MiniNeptune)]),
    ("TRAPPIST-1", &[("TRAPPIST-1 b", 0.0115, 1.12, World::Lava), ("TRAPPIST-1 c", 0.0158, 1.10, World::Desert), ("TRAPPIST-1 d", 0.0223, 0.79, World::Desert), ("TRAPPIST-1 e", 0.0293, 0.92, World::Terra), ("TRAPPIST-1 f", 0.0385, 1.05, World::Ocean), ("TRAPPIST-1 g", 0.0469, 1.13, World::Ice), ("TRAPPIST-1 h", 0.0619, 0.76, World::Ice)]),
    ("Pollux", &[("Thestias", 1.64, 12.5, World::Gas)]),
    ("Errai", &[("Tadmor", 2.05, 12.5, World::Gas)]),
    ("Edasich", &[("Hypatia", 1.27, 12.0, World::Gas)]),
    ("Hamal", &[("Hamal b", 1.20, 13.0, World::Gas)]),
    ("Ain", &[("Amateru", 1.93, 12.0, World::Gas)]),
    ("Beta Pictoris", &[("Beta Pictoris c", 2.70, 13.0, World::Gas), ("Beta Pictoris b", 10.0, 16.0, World::Gas)]),
    ("Titawin", &[("Saffar", 0.059, 14.0, World::HotJupiter), ("Samh", 0.83, 13.0, World::Gas), ("Majriti", 2.51, 12.0, World::Gas)]),
    ("Copernicus", &[("Janssen", 0.015, 1.88, World::Lava), ("Galileo", 0.113, 13.0, World::HotJupiter), ("Brahe", 0.237, 8.50, World::Gas), ("Harriot", 0.77, 7.60, World::Gas), ("Lipperhey", 5.96, 13.0, World::Gas)]),
    ("Chalawan", &[("Taphao Thong", 2.10, 13.0, World::Gas), ("Taphao Kaew", 3.60, 12.0, World::Gas), ("Chalawan d", 11.6, 13.0, World::Gas)]),
    ("Helvetios", &[("Dimidium", 0.053, 14.0, World::HotJupiter)]),
    ("Tonatiuh", &[("Quetzalcoatl", 1.34, 12.0, World::Gas)]),
    ("Veritate", &[("Spe", 0.68, 12.0, World::Gas)]),
    ("Fafnir", &[("Orbitar", 1.65, 12.0, World::Gas)]),
];

const PEOPLE: [&str; 72] = [
    "Hypatia", "Al-Sufi", "Ulugh Beg", "Aryabhata", "Zhang Heng", "Galilei", "Kepler", "Brahe", "Cassini", "Huygens", "Halley", "Messier", "Bessel", "Leavitt", "Cannon", "Payne", "Hubble",
    "Chandrasekhar", "Oort", "Kuiper", "Sagan", "Rubin", "Bell Burnell", "Tereshkova", "Leonov", "Ride", "Jemison", "Chawla", "Korolev", "Tsiolkovsky", "Goddard", "Oberth", "Johnson", "Hamilton",
    "Faraday", "Maxwell", "Curie", "Noether", "Meitner", "Bohr", "Raman", "Bose", "Salam", "Yukawa", "Tycho", "Copernicus", "Ptolemy", "Eratosthenes", "Aristarchus", "Hipparchus", "Zheng He",
    "Magellan", "Batuta", "Cook", "Nansen", "Amundsen", "Shackleton", "Earhart", "Cousteau", "Hillary", "Tenzing", "Habibie", "Pratiwi", "Somerville", "Herschel", "Mitchell", "Fleming", "Lovelace",
    "Turing", "Hopper", "Shannon", "Feynman",
];

fn station_name(r: &mut Rng, p: Port, used: &mut Vec<&'static str>) -> String {
    let mut who = r.pick(&PEOPLE);
    while used.contains(&who) {
        who = r.pick(&PEOPLE);
    }
    used.push(who);
    let kind = match p {
        Port::Ring => r.pick(&["Station", "Orbital", "Habitat"]),
        Port::Cylinder => r.pick(&["Port", "Terminal", "Gateway"]),
        Port::Outpost => r.pick(&["Outpost", "Relay", "Base"]),
        Port::Refinery => r.pick(&["Refinery", "Works", "Platform"]),
        Port::Capital | Port::Titan | Port::Ground => "Carrier",
    };
    format!("{who} {kind}")
}

fn planet(name: String, au: f64, earths: f64, world: World, light: f64, seed: u64) -> Node {
    let mut r = Rng(seed);
    let mut n = node(name, Kind::Planet(world), r.pick(world.looks()), earths * EARTH, seed);
    let giant = earths > 3.0;
    let gravity = if giant { r.range(0.8, 2.6) as f64 } else { earths.powf(1.6) * r.range(0.9, 1.1) as f64 };
    n.au = au;
    heavy(&mut n, gravity);
    n.body.note = facts(au, earths, gravity, 278.0 * light.powf(0.25) / au.sqrt() * r.range(0.92, 1.1) as f64);
    if giant && world != World::HotJupiter && r.chance(0.45) {
        n.body.ring = Some(r.pick(&["ring_saturn", "ring_dust", "ring_ice", "ring_uranus"]));
    }
    n
}

fn sol() -> System {
    let row = |(name, au, earths, gravity, kelvin, longitude, world, look): Row, moon: bool, seed: u64| {
        let mut n = node(name, if moon { Kind::Moon(world) } else { Kind::Planet(world) }, look, earths * EARTH, seed);
        n.au = if moon { au * 1e6 / AU } else { au };
        heavy(&mut n, gravity);
        n.body.phase = longitude.to_radians();
        n.body.note = if moon { format!("{:.0},000 km orbit, {earths:.3} Earth radii, {gravity:.2} g, {kelvin:.0} K", au.max(1.0)) } else { facts(au, earths, gravity, kelvin) };
        n
    };
    let mut sun = shine(node("Sol", Kind::Star(Class::G), Class::G.look(), SUN_RADIUS, 1), 1.0);
    sun.body.note = "Class G2V, 4.6 billion years old, 5772 K".into();
    let mut seed = 100;
    let mut ports = |n: &mut Node| {
        for (_, name, e, p) in SOL_PORTS.iter().filter(|p| p.0 == n.body.name) {
            seed += 1;
            let mut k = port(*name, *e, *p, seed);
            k.body.faction = match *name { "Conamara Station" | "Le Verrier Station" => Faction::Augmented, "Venera Outpost" => Faction::Synthetic, _ => Faction::Human };
            n.kids.push(k);
        }
    };
    for (i, p) in SOL.into_iter().enumerate() {
        let mut n = row(p, false, 10 + i as u64);
        n.body.ring = match p.0 { "Saturn" => Some("ring_saturn"), "Uranus" => Some("ring_uranus"), _ => None };
        ports(&mut n);
        for (k, (_, m)) in MOONS.into_iter().filter(|m| m.0 == p.0).enumerate() {
            let mut m = row(m, true, 40 + (i * 5 + k) as u64);
            ports(&mut m);
            n.kids.push(m);
        }
        sun.kids.push(n);
    }
    // The main belt and the inner Kuiper belt
    finish(sun, &[(2.1, 3.3), (42.0, 47.0)])
}

fn finish(mut root: Node, belts: &[(f64, f64)]) -> System {
    arrange(&mut root, f64::INFINITY);
    let belts = belts.iter().map(|(a, b)| (a * AU, b * AU)).collect();
    let mut bodies = vec![];
    flatten(root, 0, &mut bodies);
    // Triton really does orbit backwards
    bodies.iter_mut().filter(|b| b.name == "Triton").for_each(|b| b.period = -b.period);
    let mut s = System { bodies, belts };
    s.turn(0.0);
    s
}

fn surprise(r: &mut Rng, au: f64, light: f64) -> (World, f64) {
    // How warm it is compared with Earth decides what can be there
    let warmth = light / (au * au);
    let pick = |r: &mut Rng, v: &[World]| r.pick(v);
    let w = if warmth > 60.0 {
        pick(r, &[World::Lava, World::Lava, World::Rock, World::HotJupiter])
    } else if warmth > 2.2 {
        pick(r, &[World::Rock, World::Desert, World::Lava, World::Desert])
    } else if warmth > 0.35 {
        pick(r, &[World::Terra, World::Ocean, World::Desert, World::Rock, World::Terra, World::Gas])
    } else if warmth > 0.02 {
        pick(r, &[World::Gas, World::Gas, World::Ice, World::MiniNeptune])
    } else {
        pick(r, &[World::MiniNeptune, World::Ice, World::Gas, World::Ice])
    };
    let earths = match w {
        World::Gas => r.range(7.0, 13.0),
        World::HotJupiter => r.range(11.0, 15.0),
        World::MiniNeptune => r.range(2.4, 4.6),
        _ => r.range(0.4, 1.7),
    };
    (w, earths as f64)
}

/// Whether people live on or right above a world, so that everything about it is known.
pub fn inhabited(star: &Star, bodies: &[Body], i: usize) -> bool {
    let b = &bodies[i];
    star.con.is_empty() || star.stations > 0 && (matches!(b.world(), Some(World::Terra | World::Ocean)) || bodies.iter().any(|p| p.parent == i && p.is_station() && !p.is_carrier()))
}

/// Everything inside one system. `bodies[0]` is always the main star; stations on the ground come last.
pub fn system(star: &Star) -> System {
    let mut s = if star.con.is_empty() { sol() } else { space(star) };
    for i in 0..s.bodies.len() {
        if !s.bodies[i].has_ground() || !inhabited(star, &s.bodies, i) {
            continue;
        }
        for (n, region) in regions(star, &s.bodies[i], true).into_iter().enumerate() {
            let Some((name, trade)) = region.port else { continue };
            let mut b = port(name, trade, Port::Ground, region.seed).body;
            let mut r = Rng(derive(region.seed, 6));
            let world = &s.bodies[i];
            b.faction = if star.con.is_empty() || r.chance(0.84) { star.owner } else { Faction::ALL[r.below(3)] };
            (b.parent, b.region, b.people) = (i, n, region.people);
            // It turns with its world, once in a day
            (b.orbit, b.phase, b.period) = (world.radius, region.lon.to_radians() as f64, 86_164.0);
            b.note = region.about;
            s.bodies.push(b);
        }
    }
    s.turn(0.0);
    s
}
fn space(star: &Star) -> System {
    let mut r = Rng(derive(star.seed, 77));
    let known = |name: &str| KNOWN.iter().find(|k| k.0 == name).map(|k| k.1);
    // Measured where astronomy could do it, otherwise typical for the class
    let radius = RADII.iter().find(|v| v.0 == star.name).map_or_else(|| star.class.radius(star.mass, star.spectrum), |v| v.1 * SUN_RADIUS);
    let mut root = shine(node(star.name.clone(), Kind::Star(star.class), star.class.look(), radius, star.seed), star.mass);
    let mass = if star.mass > 1e5 { format!("{:.1} million", star.mass / 1e6) } else if star.mass < 10.0 { format!("{:.2}", star.mass) } else { format!("{:.0}", star.mass) };
    let about = if star.note.is_empty() { format!("{}, spectrum {}", star.describe(), star.spectrum) } else { star.note.to_string() };
    root.body.note = format!("{}. {about}. {mass} solar masses", star.designation);
    if star.quark > 0 {
        root.body.note += if star.class == Class::Quark { ". The scan shows strange quark matter" } else { ". The scan shows ordinary neutron matter" };
    }
    let glow = |radius: f64, class: Class, giant: bool| (radius / SUN_RADIUS).powi(2) * (class.kelvin(giant) / 5772.0).powi(4);
    let light = glow(radius, star.class, star.giant).max(1e-6);
    // Planets do not survive between two stars that are close to each other
    let mates: Vec<f64> = star.mates.iter().map(|(name, _)| APART.iter().find(|a| a.0 == name).map_or_else(|| 60.0 * 9f64.powf(r.unit() as f64), |a| a.1).max(root.body.radius * 6.0 / AU)).collect();
    let room = mates.iter().copied().fold(f64::INFINITY, f64::min) * 0.3;
    let discovered = "Discovered from Earth";
    if let Some(list) = known(&star.name) {
        for (name, au, earths, w) in list {
            let mut p = planet(name.to_string(), *au, *earths, *w, light, r.next());
            p.body.note += &format!(". {discovered}");
            root.kids.push(p);
        }
    } else {
        let many = match star.class { c if c.is_compact() || c == Class::WolfRayet => r.below(3), Class::WhiteDwarf | Class::L => 1 + r.below(3), _ => 2 + r.below(6) };
        let mut au = (r.range(0.25, 0.6) as f64 * light.sqrt().clamp(0.03, 60.0)).max(radius * 2.6 / AU);
        for i in 0..many {
            if au > room {
                break;
            }
            let (w, earths) = surprise(&mut r, au, light);
            let code = format!("{} {}", star.name, (b'b' + i as u8) as char);
            let mut p = planet(code.clone(), au, earths, w, light, r.next());
            // Worlds that people can live on have a name of their own besides their letter
            if star.made && matches!(w, World::Terra | World::Ocean) {
                p.body.name = settled(&mut Rng(derive(p.body.seed, 8)));
                p.body.note = format!("{code}. {}", p.body.note);
            }
            root.kids.push(p);
            au *= r.range(1.5, 2.1) as f64;
        }
    }
    root.kids.sort_by(|a, b| a.au.total_cmp(&b.au));
    // Moons for the planets that are big enough to hold them
    for p in &mut root.kids {
        let big = p.body.radius > 3.0 * EARTH;
        for m in 0..if big { r.below(4) } else if p.body.radius > 0.8 * EARTH { r.below(2) } else { 0 } {
            let w = r.pick(&[World::Rock, World::Ice, World::Ice, World::Lava]);
            let earths = r.range(0.12, 0.42) as f64;
            let mut n = node(format!("{} {}", p.body.name, ["I", "II", "III", "IV"][m]), Kind::Moon(w), r.pick(w.looks()), earths * EARTH, r.next());
            let gravity = earths.powf(1.3) * 0.7;
            heavy(&mut n, gravity);
            n.body.note = format!("{earths:.2} Earth radii, {gravity:.2} g");
            p.kids.push(n);
        }
    }
    // Companion stars travel on wide orbits beyond the planets
    for ((name, class), far) in star.mates.iter().zip(&mates) {
        let mass = class.mass(false);
        let radius = RADII.iter().find(|v| v.0 == name).map_or_else(|| class.radius(mass, "V"), |v| v.1 * SUN_RADIUS);
        let mut n = shine(node(name.clone(), Kind::Star(*class), class.look(), radius, r.next()), mass);
        n.au = *far;
        n.body.note = format!("Companion of {}, {far:.0} AU away", star.name);
        if name == "Proxima Centauri" {
            n.body.note += ". In nature about 13,000 AU; moved closer so that a ship can follow it";
        }
        let light = glow(radius, *class, false).max(1e-6);
        for (p, au, earths, w) in known(name).unwrap_or(&[]) {
            let mut p = planet(p.to_string(), *au, *earths, *w, light, r.next());
            p.body.note += &format!(". {discovered}");
            n.kids.push(p);
        }
        root.kids.push(n);
    }
    // Stations around planets and moons, or around the star itself when there is nothing else
    let mut used = vec![];
    for _ in 0..star.stations {
        let small = r.chance(star.pos.length() / 160.0);
        let spot = r.below(root.kids.len().max(1));
        let host = if spot < root.kids.len() && !root.kids[spot].body.is_station() { &mut root.kids[spot] } else { &mut root };
        let host = if !host.kids.is_empty() && r.chance(0.6) {
            let i = r.below(host.kids.len());
            if host.kids[i].body.is_station() { host } else { &mut host.kids[i] }
        } else {
            host
        };
        let economy = match host.body.kind {
            Kind::Planet(World::Terra | World::Ocean) => r.pick(&[Economy::Agriculture, Economy::Agriculture, Economy::Technology]),
            Kind::Planet(World::Gas | World::HotJupiter | World::MiniNeptune) => r.pick(&[Economy::Refinery, Economy::Technology, Economy::Industry]),
            Kind::Star(_) => Economy::Technology,
            _ => r.pick(&[Economy::Mining, Economy::Refinery, Economy::Industry, Economy::Agriculture]),
        };
        let model = match economy {
            _ if small => Port::Outpost,
            Economy::Mining | Economy::Refinery => r.pick(&[Port::Refinery, Port::Refinery, Port::Outpost]),
            _ => r.pick(&[Port::Ring, Port::Cylinder]),
        };
        let name = station_name(&mut r, model, &mut used);
        // Some stations do not live from the ground below them
        let economy = if r.chance(0.35) { r.pick(&[Economy::Military, Economy::Research, Economy::Tourism, Economy::Colony]) } else { economy };
        let mut k = port(name, economy, model, r.next());
        k.body.faction = if r.chance(0.84) { star.owner } else { Faction::ALL[r.below(3)] };
        host.kids.push(k);
    }
    let belts: &[(f64, f64)] = match star.name.as_str() {
        "Vega" | "Fomalhaut" | "Epsilon Eridani" | "Beta Pictoris" | "Tau Ceti" => &[(14.0, 22.0)],
        _ if r.chance(0.3) => &[(2.2, 3.1)],
        _ => &[],
    };
    finish(root, belts)
}
