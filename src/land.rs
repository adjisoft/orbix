//! Planet surfaces seen from above: the ground, what lies on it, and walking or driving over it. No drawing here.
//!
//! The ground has no end. Everything on it follows from the seed of the landing site, so only what was taken is remembered.

use crate::arms::{raider, Arm, Armor, Field, Fighter, Fray, Kind as Who, Side, Vehicle};
use crate::career::Data;
use crate::city::{City, Guest, Net};
use crate::economy::good_index;
use crate::fit::Module;
use crate::galaxy::{low_orbit, World};
use crate::game::{Event, Game, Input, Mode};
use crate::kinds::{Faction, Grade, Hull, Tech};
use crate::missions::Find;
use crate::people::Role;
use crate::regions::{regions, Ground, Region};
use crate::physics::G;
use crate::rng::{derive, fbm, Rng};
use crate::shape::dent;
use crate::ship::wrap;
use macroquad::math::{vec2, IVec2, Vec2};
use std::collections::HashSet;
use std::f32::consts::{PI, TAU};

/// Blocks of a town, streets included. Metres.
pub const BLOCK: f32 = 46.0;

/// Small things are placed in squares of this size, places of interest in larger ones. Metres.
const PATCH: f32 = 26.0;
const FIELD: f32 = 190.0;
/// Seconds from orbit to the ground.
pub const DESCENT: f32 = 8.0;

/// The look and the nature of a landscape.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Biome {
    /// Four kinds of ground that blend into each other, files `soil_*`.
    pub soils: [&'static str; 4],
    /// Colour of the light and of the haze in the distance.
    pub light: [f32; 3],
    pub haze: [f32; 3],
    /// Mist, 0 to 1, and wind, 0 to 1.
    pub fog: f32,
    pub wind: f32,
    /// Colour of stones and plants.
    pub stone: [f32; 3],
    pub plant: Option<[f32; 3]>,
    /// Liquid in the hollows: colour, and how much of the ground it covers.
    pub water: Option<([f32; 3], f32)>,
    /// Air that people can breathe.
    pub breathable: bool,
    /// Plants, and craters, compared with the usual number; and whether there are streets and houses.
    pub lush: f32,
    pub scars: f32,
    pub town: bool,
    pub name: &'static str,
}

/// The landscape of one region: the nature of its world, changed by what the ground is like there.
pub fn terrain(world: World, look: &str, seed: u64, region: Option<&Region>) -> Biome {
    let mut b = biome(world, look, seed);
    let Some(r) = region else { return b };
    let green = b.plant.is_some();
    match r.ground {
        Ground::City => (b.name, b.town, b.lush, b.scars, b.fog) = ("City", true, 0.4, 0.0, b.fog * 0.5),
        Ground::Coast | Ground::Sea => {
            b.name = "Shore";
            b.water = b.water.map(|w| (w.0, if r.ground == Ground::Sea { 0.55 } else { 0.40 }));
            if green { b.soils = ["sand", "grass", "mud", "gravel"]; }
        }
        Ground::Plain => {}
        Ground::Desert if green => (b.name, b.soils, b.water, b.lush, b.haze, b.wind) = ("Hot desert", ["dunes", "sand", "gravel", "dust"], None, 0.1, [0.55, 0.45, 0.32], 0.7),
        Ground::Desert => (b.name, b.water) = ("Dust desert", None),
        Ground::Ice => {
            (b.name, b.soils, b.lush) = ("Ice field", ["snow", "ice", "gravel", "crystal"], 0.05);
            (b.light, b.stone) = ([0.86, 0.94, 1.0], [0.62, 0.70, 0.78]);
            if green { (b.water, b.haze) = (None, [0.42, 0.50, 0.58]); }
        }
        Ground::Forest => (b.name, b.lush, b.soils[0]) = ("Forest", 2.0, if green { "moss" } else { b.soils[0] }),
        Ground::Mountain => {
            (b.name, b.lush, b.water) = ("Highland", 0.35, None);
            b.soils = [b.soils[1], "gravel", "basalt", b.soils[0]];
        }
        Ground::Crater => (b.name, b.scars) = ("Crater floor", 4.0),
        Ground::Volcano if world != World::Lava => (b.name, b.soils, b.lush) = ("Lava field", ["basalt", "ash", "gravel", b.soils[0]], 0.1),
        Ground::Volcano => {}
    }
    // Wherever a spaceport stands, streets and houses have grown around it
    if r.port.is_some() {
        (b.town, b.scars, b.fog) = (true, 0.0, b.fog * 0.6);
        b.lush = b.lush.min(0.4);
        b.name = if r.people >= 1.0e6 { "City" } else { "Settlement" };
        b.water = b.water.map(|w| (w.0, w.1.min(0.42)));
    }
    b
}

#[rustfmt::skip]
pub fn biome(world: World, look: &str, seed: u64) -> Biome {
    let mut r = Rng(derive(seed, 41));
    let b = |name, soils, light, haze, fog, wind, stone| Biome { name, soils, light, haze, fog, wind, stone, plant: None, water: None, breathable: false, lush: 1.0, scars: 1.0, town: false };
    match (world, look) {
        (_, "mars") => b("Rust desert", ["dust", "dunes", "gravel", "rust"], [1.0, 0.82, 0.66], [0.55, 0.34, 0.22], 0.35, 0.5, [0.66, 0.42, 0.30]),
        (_, "venus") => b("Furnace plain", ["basalt", "ash", "lava", "gravel"], [1.0, 0.72, 0.40], [0.62, 0.38, 0.14], 0.9, 0.2, [0.52, 0.42, 0.33]),
        (_, "titan") => Biome { water: Some(([0.20, 0.12, 0.05], 0.30)), ..b("Methane shore", ["mud", "sand", "ice", "gravel"], [1.0, 0.70, 0.38], [0.50, 0.32, 0.12], 0.75, 0.3, [0.62, 0.52, 0.42]) },
        (_, "io") => b("Sulphur field", ["ash", "salt", "lava", "basalt"], [1.0, 0.92, 0.62], [0.42, 0.36, 0.12], 0.25, 0.1, [0.72, 0.64, 0.36]),
        // Grey dust and dark lava, as the landings on the Moon have shown
        (World::Rock, "moon" | "mercury") => b("Dead plain", ["regolith", "basalt", "ash", "gravel"], [0.84, 0.92, 1.0], [0.02, 0.02, 0.03], 0.0, 0.0, [0.56, 0.56, 0.56]),
        (World::Rock, _) => b("Dead plain", [["regolith", "gravel", "basalt", "dust"], ["regolith", "gravel", "ash", "rust"], ["regolith", "basalt", "crystal", "gravel"]][r.below(3)], [1.0, 0.97, 0.92], [0.02, 0.02, 0.03], 0.0, 0.0, [0.60, 0.59, 0.58]),
        (World::Desert, _) => b("Dune sea", [["dunes", "sand", "salt", "gravel"], ["dunes", "rust", "gravel", "dust"], ["salt", "dust", "crystal", "dunes"]][r.below(3)], [1.0, 0.86, 0.68], [0.52, 0.40, 0.28], 0.4, 0.7, [0.66, 0.52, 0.40]),
        (World::Lava, _) => b("Burning crust", ["basalt", "lava", "ash", "gravel"], [1.0, 0.66, 0.46], [0.38, 0.12, 0.05], 0.55, 0.2, [0.34, 0.30, 0.30]),
        (World::Ice, _) => b("Ice field", [["ice", "snow", "gravel", "crystal"], ["snow", "ice", "regolith", "crystal"]][r.below(2)], [0.82, 0.92, 1.0], [0.20, 0.28, 0.36], 0.3, 0.45, [0.62, 0.70, 0.78]),
        (World::Ocean, _) => Biome { plant: Some([0.42, 0.72, 0.66]), water: Some(([0.06, 0.18, 0.24], 0.44)), breathable: true, ..b("Tidal land", ["sand", "moss", "mud", "gravel"], [0.90, 0.96, 1.0], [0.34, 0.46, 0.52], 0.7, 0.4, [0.52, 0.55, 0.55]) },
        _ => {
            let earth = look == "earth";
            let plant = if earth { [0.55, 0.66, 0.36] } else { r.pick(&[[0.62, 0.50, 0.72], [0.40, 0.66, 0.62], [0.72, 0.44, 0.36], [0.55, 0.66, 0.36]]) };
            Biome { plant: Some(plant), water: Some(([0.07, 0.16, 0.18], 0.22)), breathable: true, ..b("Living steppe", if earth { ["grass", "gravel", "mud", "sand"] } else { ["moss", "grass", "mud", "gravel"] }, [1.0, 0.93, 0.82], [0.40, 0.46, 0.50], 0.45, 0.35, [0.58, 0.57, 0.53]) }
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum What { Stone, Boulder, Crater, Plant, Vein, Vent, Growth, Bones, Pod, Debris, Wreck, Ruin, Monolith, Circle, Camp, Mine, Lab, Lode, House, Kiosk, Planter, Sign, Charger }

impl What {
    pub fn name(self) -> &'static str {
        ["Stone", "Boulder", "Crater", "Plant", "Mineral vein", "Vent", "Unknown life", "Fossil", "Supply pod", "Debris", "Wreck", "Ruin", "Monolith", "Stone circle", "Settlement", "Drill site", "Research station", "Metal lode", "House", "Kiosk", "Planter", "Sign", "Charging post"][self as usize]
    }
    /// What the pilot can do here, and for how many seconds.
    pub fn deed(self) -> Option<(&'static str, f32)> {
        Some(match self {
            What::Vein | What::Lode => ("Drill", 4.0),
            What::Vent | What::Bones => ("Study", 3.0),
            What::Growth => ("Take sample", 3.0),
            What::Pod | What::Debris => ("Open", 2.0),
            What::Wreck => ("Search", 4.0),
            What::Ruin | What::Circle => ("Explore", 5.0),
            What::Monolith => ("Touch", 3.0),
            What::Camp | What::Mine | What::Lab => ("Talk", 1.0),
            _ => return None,
        })
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Thing {
    pub id: u64, pub what: What, pub pos: Vec2,
    /// Width in metres, and turn.
    pub size: f32, pub turn: f32,
    /// Number of its picture, from 0.
    pub look: u8,
}

impl Thing {
    /// The picture in things.png.
    pub fn picture(&self) -> String {
        let n = self.look + 1;
        match self.what {
            What::Stone => format!("rock{n}"),
            What::Boulder => format!("boulder{n}"),
            What::Crater => format!("crater{n}"),
            What::Plant | What::Growth => format!("flora{n}"),
            What::Vein => format!("crystal{n}"),
            What::Vent => format!("vent{n}"),
            What::Bones => "bones1".into(),
            What::Pod => "pod1".into(),
            What::Debris | What::Lode => format!("debris{n}"),
            What::Wreck => format!("wreck{n}"),
            What::Ruin => format!("ruin{n}"),
            What::Monolith => "monolith".into(),
            What::Circle => "obelisk_ring".into(),
            What::Camp => "camp".into(),
            What::Mine => "mine".into(),
            What::Lab => "lab".into(),
            What::House => String::new(),
            What::Kiosk => "kiosk".into(),
            What::Planter => "planter".into(),
            What::Sign => "sign".into(),
            What::Charger => "charger".into(),
        }
    }
    /// Width of its picture in metres, which has some air around the thing.
    pub fn canvas(&self) -> f32 {
        self.size * match self.what { What::Stone => 1.35, What::Boulder => 1.25, What::Crater => 2.2, What::Vein => 1.5, What::Vent => 1.35, What::Plant | What::Growth => if self.look == 5 { 1.3 } else { 1.5 }, What::Bones => 1.1, What::Pod => 1.5, What::Debris | What::Lode => 1.2, What::Wreck => 1.3, What::Ruin => 1.35, What::Monolith => 2.5, What::Circle => 1.5, _ => 1.4 }
    }
    /// Whether it belongs to a street; its picture is in the sheet of the city.
    pub fn street(&self) -> bool {
        matches!(self.what, What::Kiosk | What::Planter | What::Sign | What::Charger)
    }
    /// How far the picture is turned. Light falls from the upper left in every picture, so nothing may turn far.
    pub fn lean(&self) -> f32 {
        if self.what == What::House || self.street() { self.turn } else { (self.turn / PI - 1.0) * 0.32 }
    }
}

/// Discs in the way within a picture, see `tools/ground/solids.py`.
fn discs(picture: &str) -> &'static [(f32, f32, f32)] {
    crate::soil::SOLID.iter().find(|s| s.0 == picture).map_or(&[], |s| s.1)
}

/// Something that one cannot walk through: a disc, or a box that may be turned. Vehicles climb over what is not `high`.
#[derive(Clone, Copy, Debug)]
struct Solid { at: Vec2, half: Vec2, turn: f32, round: bool, high: bool }

/// The walls of a building, by its picture: middle and half size of each part, and whether it is round. In the units of
/// `tools/ground/town.py`, which are `HOUSE` of the size of the building.
fn walls(look: u8) -> Vec<(Vec2, Vec2, bool)> {
    let disc = |x: f32, y: f32, r: f32| (vec2(x, y), Vec2::splat(r), true);
    let cube = |x: f32, y: f32, w: f32, h: f32| (vec2(x, y), vec2(w, h), false);
    let round = |n: i32, first: f32, last: f32, far: f32, r: f32| (0..n).map(move |i| { let p = Vec2::from_angle(first + (last - first) * i as f32 / (n - 1) as f32) * far; (p, Vec2::splat(r), true) });
    match look {
        0..=3 => vec![cube(0.0, 0.0, 0.64, 0.64)],
        4 => vec![disc(0.0, 0.0, 0.62)],
        5 => vec![disc(0.0, 0.0, 0.58)],
        6 => vec![cube(-0.38, 0.0, 0.22, 0.6), cube(0.0, 0.36, 0.6, 0.22)],
        7 => round(11, -2.1, 2.1, 0.48, 0.15).chain([disc(-0.16, 0.0, 0.15)]).collect(),
        8 => vec![cube(0.0, 0.0, 0.61, 0.2), cube(0.0, 0.0, 0.2, 0.61)],
        9 => round(6, -PI / 2.0, PI * 1.5, 0.45, 0.12).chain([disc(0.0, 0.0, 0.40)]).collect(),
        10 => round(4, -PI / 2.0, PI * 1.5, 0.36, 0.16).chain([disc(0.0, 0.0, 0.32)]).collect(),
        11 => vec![disc(0.0, 0.0, 0.46), disc(0.28, 0.0, 0.36), disc(-0.25, 0.0, 0.34)],
        12 => vec![cube(0.0, 0.0, 0.6, 0.6)],
        13 => vec![disc(0.0, 0.0, 0.61)],
        14 => vec![cube(-0.18, -0.10, 0.42, 0.50), disc(0.46, -0.44, 0.12), disc(0.46, -0.14, 0.12), disc(0.46, 0.16, 0.12), cube(-0.06, 0.52, 0.54, 0.075)],
        _ => vec![cube(0.0, 0.0, 0.58, 0.58)],
    }
}
/// One unit of `walls` as a part of the size of a house.
const HOUSE: f32 = 0.65;

/// How the streets of a town run: a grid, or avenues from the landing field outwards with roads around it, either round or
/// with straight sides from one avenue to the next.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Town { pub avenues: u8, pub straight: bool, pub lean: f32 }

/// The first road around the landing field, and the last one.
pub const INNER: f32 = 56.0;
pub const ROADS: i32 = 18;

impl Town {
    pub const GRID: Town = Town { avenues: 0, straight: false, lean: 0.0 };
    pub fn new(site: u64) -> Town {
        let mut r = Rng(derive(site, 31));
        match r.below(4) {
            0 => Town::GRID,
            1 => Town { avenues: 6 + r.below(3) as u8, straight: true, lean: r.angle() },
            _ => Town { avenues: 5 + r.below(4) as u8, straight: false, lean: r.angle() },
        }
    }
    /// How far a road that lies `d` metres from the middle, measured straight to its side, reaches in some direction.
    pub fn reach(&self, d: f32, a: f32) -> f32 {
        if self.straight { let n = self.avenues; d / (PI / n as f32).cos() * dent(n, self.lean, a) } else { d }
    }
    /// The road around the middle with some number.
    pub fn road(n: i32) -> f32 {
        INNER + n as f32 * BLOCK
    }
    /// Metres to the middle of the nearest street.
    pub fn street(&self, p: Vec2) -> f32 {
        let line = |c: f32| (c - (c / BLOCK).round() * BLOCK).abs();
        if self.avenues == 0 {
            return line(p.x).min(line(p.y));
        }
        let (far, a) = (p.length(), p.to_angle());
        let d = far / self.reach(1.0, a);
        let ring = (d - Town::road(((d - INNER) / BLOCK).round().clamp(0.0, ROADS as f32) as i32)).abs();
        let one = TAU / self.avenues as f32;
        let off = (a - self.lean + one * 0.5).rem_euclid(one) - one * 0.5;
        if d < INNER || d > Town::road(ROADS) || off.abs() > 1.5 { ring } else { ring.min((off.sin() * far).abs()) }
    }
    /// The building plots between two corners: place, and the way that they face.
    fn plots(&self, low: Vec2, high: Vec2) -> Vec<(IVec2, Vec2, f32)> {
        let inside = |p: Vec2| p.x >= low.x && p.y >= low.y && p.x <= high.x && p.y <= high.y;
        if self.avenues == 0 {
            let (a, b) = (square(low, BLOCK), square(high, BLOCK));
            return (a.y..=b.y).flat_map(|y| (a.x..=b.x).map(move |x| IVec2::new(x, y))).map(|c| (c, (c.as_vec2() + 0.5) * BLOCK, 0.0)).collect();
        }
        let mid = (low + high) * 0.5;
        let more = low.distance(high) * 0.5;
        let one = TAU / self.avenues as f32;
        let mut v = vec![];
        for ring in 0..ROADS {
            let d = Town::road(ring) + BLOCK * 0.5;
            if d > mid.length() + more || self.reach(d, self.lean) < mid.length() - more {
                continue;
            }
            // Between two avenues
            let long = if self.straight { 2.0 * d * (one * 0.5).tan() } else { d * one };
            let n = ((long - 14.0) / 38.0) as i32;
            for side in 0..self.avenues as i32 {
                let a = self.lean + (side as f32 + 0.5) * one;
                for k in 0..n {
                    let t = ((k as f32 + 0.5) / n as f32 - 0.5) * (long - 14.0);
                    let (p, face) = if self.straight { let u = Vec2::from_angle(a); (u * d + u.perp() * t, a) } else { (Vec2::from_angle(a + t / d) * d, a + t / d) };
                    if inside(p) {
                        // The light in the pictures comes from one side, so they turn no more than half a corner
                        let q = PI / 2.0;
                        v.push((IVec2::new(ring * 64 + side, k), p, (face + q * 0.5).rem_euclid(q) - q * 0.5));
                    }
                }
            }
        }
        v
    }
}

#[derive(Clone, Debug)]
pub struct Land {
    pub body: usize,
    pub region: usize,
    pub site: u64,
    /// Chances of life, minerals and metals here.
    pub rich: [f32; 3],
    /// Whether this is only the country beside the road of a `Trek`: no pad, and nothing stands in the way along y = 0.
    pub road: bool,
    /// The land station beside the pad, as the number of its body.
    pub gate: Option<usize>,
    pub ride: Vehicle,
    pub fray: Fray,
    /// Officers who came along and wait in the vehicle while the pilot drives.
    pub party: Vec<Fighter>,
    /// Places whose guards have already woken up.
    roused: HashSet<u64>,
    /// How dangerous people here are, 0 to 3, and whether nobody rules at all.
    pub danger: u8,
    /// Everything nearby that one cannot walk through.
    solids: Vec<Solid>,
    /// How the streets of a town run.
    pub plan: Town,
    /// Metres from the landing field to where the houses become fewer.
    pub spread: f32,
    seen: Vec2,
    pub biome: Biome,
    /// Gravity in g.
    pub pull: f32,
    pub pos: Vec2,
    pub vel: Vec2,
    pub face: f32,
    /// Metres walked, for the steps of the suit.
    pub steps: f32,
    pub on_foot: bool,
    pub rover: Vec2,
    pub rover_face: f32,
    /// Seconds of air, and health from 0 to 1.
    pub air: f32,
    pub air_max: f32,
    pub health: f32,
    pub taken: HashSet<u64>,
    /// Places that the scanner has shown.
    pub found: Vec<Thing>,
    /// Seconds since the last scan.
    pub pulse: f32,
    pub work: Option<(Thing, f32)>,
    pub time: f32,
    /// Fades after deep water has stopped the pilot, for a warning on the screen.
    pub balk: f32,
    /// The ship or lander on the pad: class, people who built it, and length. One cannot walk through it.
    pub craft: Option<(Hull, Faction, f32)>,
    /// Traffic and people, where somebody lives.
    pub city: Option<Box<City>>,
}

/// Deeper water than this stops people and wheels.
pub const WADE: f32 = 0.25;

fn square(p: Vec2, size: f32) -> IVec2 {
    (p / size).floor().as_ivec2()
}
fn key(site: u64, c: IVec2, n: u64) -> u64 {
    derive(derive(site, n), (c.x as u32 as u64) << 32 | c.y as u32 as u64)
}

impl Land {
    pub fn new(body: usize, site: u64, biome: Biome, pull: f32, air: f32) -> Land {
        let mut l = Land { body, region: 0, rich: [0.4; 3], road: false, gate: None, ride: Vehicle::Rover, fray: Fray::default(), party: vec![], roused: HashSet::new(), danger: 0, solids: vec![], spread: 350.0, plan: if biome.town { Town::new(site) } else { Town::GRID }, seen: Vec2::splat(1.0e9), site, biome, pull, pos: vec2(3.0, 15.0), vel: Vec2::ZERO, face: 1.57, steps: 0.0, on_foot: true, rover: vec2(-7.0, 18.0), rover_face: -0.6, air, air_max: air, health: 1.0, taken: HashSet::new(), found: vec![], pulse: 99.0, work: None, time: 0.0, balk: 0.0, craft: None, city: None };
        // Nobody lands in a lake
        for n in 0..40 {
            if !l.wet(Vec2::ZERO) && !l.wet(l.pos) && !l.wet(l.rover) {
                break;
            }
            l.site = derive(site, 500 + n);
        }
        l
    }
    fn seed(&self) -> u32 {
        self.site as u32 & 0xFFFF
    }
    /// Shares of the four soils at a place; they add up to 1.
    pub fn soil(&self, p: Vec2) -> [f32; 4] {
        let s = self.seed();
        let q = p / 95.0;
        let n = |k: u32, f: f32| fbm(q.x * f + 300.0 + k as f32 * 17.3, q.y * f + 300.0, 3, s.wrapping_add(k * 7919));
        let mut w = [0.50, n(1, 1.0), n(2, 1.6) * 0.97, n(3, 2.3) * 0.95];
        let top = w.iter().copied().fold(0.0, f32::max);
        w.iter_mut().for_each(|v| *v = (1.0 - (top - *v) * 9.0).max(0.0).powi(2));
        let sum: f32 = w.iter().sum();
        w.map(|v| v / sum)
    }
    /// Depth of liquid, above zero where it stands.
    pub fn depth(&self, p: Vec2) -> f32 {
        let Some((_, cover)) = self.biome.water else { return -1.0 };
        let q = p / 170.0;
        let level = 0.31 + 0.42 * cover;
        let deep = (level - fbm(q.x + 700.0, q.y + 700.0, 4, self.seed() ^ 0x55)) * 8.0;
        // The road crosses water on a bank of earth
        if self.road { return deep.min((p.y.abs() - 7.0) * 0.12) }
        // Streets run over dams, and so does the edge of the landing field
        if self.biome.town { deep.min((self.plan.street(p) - 9.5) * 0.12).min(((p.length() - 44.0) * 0.12).max(-1.0)) } else { deep }
    }
    pub fn wet(&self, p: Vec2) -> bool {
        self.depth(p) > 0.0
    }
    /// Where a step from `from` to `to` ends that must not lead into deep water: along the shore if need be. `None` if it
    /// cannot be taken at all.
    fn shore(&self, from: Vec2, to: Vec2, floats: bool) -> Option<Vec2> {
        let here = self.depth(from);
        let fits = |p: Vec2| { let d = self.depth(p); floats || d <= WADE || d <= here };
        if fits(to) {
            return Some(to);
        }
        // Towards the shallow side
        let e = 0.8;
        let slope = vec2(self.depth(from + vec2(e, 0.0)) - self.depth(from - vec2(e, 0.0)), self.depth(from + vec2(0.0, e)) - self.depth(from - vec2(0.0, e))).normalize_or_zero();
        let go = to - from;
        let along = go - slope * go.dot(slope);
        [from + along - slope * along.length() * 0.15, from + along * 0.5 - slope * along.length() * 0.3].into_iter().find(|p| p.distance(from) > 1e-4 && fits(*p) && self.push(*p, 0.4, false) == Vec2::ZERO)
    }

    /// Stones, craters and plants of one square.
    fn patch(&self, c: IVec2, out: &mut Vec<Thing>) {
        let mut r = Rng(key(self.site, c, 1));
        let mid = (c.as_vec2() + 0.5) * PATCH;
        let rough = fbm(mid.x * 0.011 + 90.0, mid.y * 0.011 + 90.0, 3, self.seed() ^ 9);
        let put = |out: &mut Vec<Thing>, r: &mut Rng, what: What, size: f32, looks: usize| {
            let pos = (c.as_vec2() + vec2(r.unit(), r.unit())) * PATCH;
            let t = Thing { id: r.next(), what, pos, size, turn: r.angle(), look: r.below(looks) as u8 };
            // The landing place stays free
            if (if self.road { pos.y.abs() > 6.0 + size * 0.5 } else { pos.length() > 24.0 + size }) && !self.wet(pos) {
                out.push(t);
            }
        };
        if r.chance(if self.biome.fog < 0.3 { 0.10 } else { 0.02 } * self.biome.scars) {
            let size = 6.0 + 26.0 * r.unit().powi(3);
            put(out, &mut r, What::Crater, size, 3);
        }
        for _ in 0..(rough * rough * 26.0) as usize {
            let size = 0.35 + 2.0 * r.unit().powi(4);
            put(out, &mut r, What::Stone, size, 6);
        }
        if r.chance(rough * 0.5) {
            let size = r.range(2.6, 7.5);
            put(out, &mut r, What::Boulder, size, 3);
        }
        if self.biome.plant.is_some() {
            let lush = fbm(mid.x * 0.016 + 20.0, mid.y * 0.016 + 20.0, 3, self.seed() ^ 77);
            // One kind rules in each area
            let kind = (fbm(mid.x * 0.006, mid.y * 0.006, 2, self.seed() ^ 78) * 9.0) as u8 % 6;
            for _ in 0..((lush - 0.36 + 0.10 * (self.biome.lush - 1.0).max(0.0)).max(0.0) * 46.0 * self.biome.lush) as usize {
                let size = r.range(0.7, 2.4) * if r.chance(0.1) { 2.2 } else { 1.0 };
                put(out, &mut r, What::Plant, size, 1);
                if let Some(t) = out.last_mut().filter(|t| t.what == What::Plant) {
                    t.look = if r.chance(0.8) { kind } else { r.below(6) as u8 };
                }
            }
        }
    }
    /// The place of interest of one large square, if it has one.
    fn special(&self, c: IVec2) -> Option<Thing> {
        let mut r = Rng(key(self.site, c, 2));
        if !r.chance(if self.biome.town { 0.12 } else { 0.72 }) {
            return None;
        }
        let pos = (c.as_vec2() + vec2(r.range(0.15, 0.85), r.range(0.15, 0.85))) * FIELD;
        let far = pos.length();
        let alive = self.biome.plant.is_some();
        let hot = self.biome.soils.contains(&"lava");
        let table = [
            (What::Vein, 6.0 + 48.0 * self.rich[1], 3.4, 3), (What::Lode, 4.0 + 40.0 * self.rich[2], 3.8, 3), (What::Vent, if hot { 14.0 } else { 3.0 }, 5.0, 2), (What::Growth, 2.0 + 44.0 * self.rich[0], 3.6, 6), (What::Bones, if alive { 6.0 } else { 1.5 }, 15.0, 1), (What::Pod, 8.0, 3.6, 1), (What::Debris, 9.0, 5.0, 2),
            (What::Wreck, 5.0, 34.0, 2), (What::Ruin, 5.0, 38.0, 4), (What::Monolith, 1.6, 9.0, 1), (What::Circle, 1.8, 30.0, 1), (What::Camp, 2.6, 46.0, 1), (What::Mine, 2.6, 36.0, 1), (What::Lab, 2.0, 40.0, 1),
        ];
        let mut roll = r.unit() * table.iter().map(|t| t.1).sum::<f32>();
        let (what, _, size, looks) = table.into_iter().find(|t| { roll -= t.1; roll < 0.0 })?;
        let clear = !self.biome.town || self.plan.street(pos) > size * 0.6 + 7.5;
        (clear && (if self.road { pos.y.abs() > 8.0 + size * 0.6 } else { far > 50.0 + size }) && !self.wet(pos)).then(|| Thing { id: r.next(), what, pos, size: size * r.range(0.9, 1.15), turn: r.angle(), look: r.below(looks) as u8 })
    }
    /// Everything between two corners, places of interest last.
    pub fn things(&self, low: Vec2, high: Vec2) -> Vec<Thing> {
        let mut v = vec![];
        let (a, b) = (square(low - 8.0, PATCH), square(high + 8.0, PATCH));
        for y in a.y..=b.y {
            for x in a.x..=b.x {
                self.patch(IVec2::new(x, y), &mut v);
            }
        }
        let mut near = self.specials(low - 30.0, high + 30.0);
        if self.biome.town {
            near.extend(self.houses(low - 30.0, high + 30.0));
            // Streets are swept
            v.retain(|t| t.what == What::Plant && self.plan.street(t.pos) > 7.6 && (self.road || t.pos.length() > 44.0));
            near.extend(self.yards(low - 10.0, high + 10.0));
        }
        // Loose stones do not lie inside buildings
        v.retain(|t| !near.iter().any(|s| s.pos.distance(t.pos) < s.size * 0.42));
        v.sort_by_key(|t| t.what != What::Crater);
        v.extend(near);
        v
    }
    /// Buildings of a town: one on nearly every plot, fewer towards the edge, none beside the pad.
    pub fn houses(&self, low: Vec2, high: Vec2) -> Vec<Thing> {
        let taken = self.specials(low - 40.0, high + 40.0);
        self.plan.plots(low, high).into_iter().filter_map(|(c, pos, turn)| {
            let mut r = Rng(key(self.site, c, 7));
            let far = pos.length();
            let t = (self.road || far > 62.0) && r.chance(1.0 - if self.road { 0.0 } else { (far - self.spread).max(0.0) / (self.spread * 1.6) }) && !self.wet(pos) && !self.green(c);
            t.then(|| Thing { id: r.next(), what: What::House, pos, size: r.range(26.5, 31.0), turn, look: r.below(16) as u8 }).filter(|t| !taken.iter().any(|s| s.pos.distance(pos) < (s.size + t.size) * 0.45))
        }).collect()
    }
    /// One plot in nine stays green.
    fn green(&self, c: IVec2) -> bool {
        key(self.site, c, 8) % 9 == 0
    }
    /// The plots between two corners: number of the place, middle, turn and whether it is a park. For the paving.
    pub fn plazas(&self, low: Vec2, high: Vec2) -> Vec<(u64, Vec2, f32, bool)> {
        self.plan.plots(low, high).into_iter().filter(|(_, p, _)| self.road || p.length() > 62.0).map(|(c, p, turn)| (key(self.site, c, 9), p, turn, self.green(c))).collect()
    }
    /// What stands on the pavements in front of the buildings, and the trees of the parks.
    fn yards(&self, low: Vec2, high: Vec2) -> Vec<Thing> {
        let mut v = vec![];
        for (c, mid, turn) in self.plan.plots(low, high) {
            if !self.road && mid.length() < 62.0 { continue }
            let mut r = Rng(key(self.site, c, 10));
            for side in 0..4 {
                let u = Vec2::from_angle(turn + side as f32 * PI / 2.0);
                let mut used: Vec<f32> = vec![];
                for _ in 0..1 + r.below(3) {
                    let (out, along) = (r.range(14.2, 15.4), r.range(-12.0, 12.0));
                    let (what, size) = r.pick(&[(What::Planter, 5.0), (What::Planter, 5.0), (What::Kiosk, 5.0), (What::Sign, 7.0), (What::Charger, 1.6), (What::Charger, 1.6)]);
                    let pos = mid + u * out + u.perp() * along;
                    let (id, look) = (r.next(), r.below(4) as u8);
                    // Free pavement on one side, free walls on the other, and the way to the door stays open
                    if used.iter().all(|k| (k - along).abs() > 7.0) && along.abs() > 4.2 && (7.6..9.6).contains(&self.plan.street(pos)) && !self.wet(pos) {
                        used.push(along);
                        v.push(Thing { id, what, pos, size, turn: wrap(turn + side as f32 * PI / 2.0 - PI / 2.0), look });
                    }
                }
            }
            if self.green(c) && self.biome.plant.is_some() {
                for _ in 0..9 {
                    let pos = mid + vec2(r.range(-11.0, 11.0), r.range(-11.0, 11.0));
                    let t = Thing { id: r.next(), what: What::Plant, pos, size: r.range(2.0, 5.0), turn: r.angle(), look: (key(self.site, c, 11) % 6) as u8 };
                    if v.iter().all(|o: &Thing| o.pos.distance(pos) > (o.size + t.size) * 0.5) && !self.wet(pos) { v.push(t) }
                }
            }
        }
        v
    }
    /// The door of a building, on the side of the nearest street, and the way out of it.
    pub fn door(&self, h: &Thing) -> (Vec2, Vec2) {
        let side = |k: i32| Vec2::from_angle(h.turn + k as f32 * PI / 2.0);
        let u = (0..4).map(side).min_by(|a, b| self.plan.street(h.pos + *a * 21.0).total_cmp(&self.plan.street(h.pos + *b * 21.0))).unwrap_or(Vec2::X);
        let (parts, out) = (walls(h.look), Vec2::from_angle(-h.turn).rotate(u));
        let inside = |p: Vec2| parts.iter().any(|(at, half, round)| if *round { p.distance(*at) < half.x } else { (p - *at).abs().cmplt(*half).all() });
        let t = (0..90).rev().map(|n| n as f32 * 0.01).find(|t| inside(out * *t)).unwrap_or(0.6);
        (h.pos + u * t * h.size * HOUSE, u)
    }
    /// The building whose door the pilot stands at.
    pub fn doorstep(&self) -> Option<Thing> {
        if !self.on_foot || !self.biome.town || self.city.is_none() { return None }
        let near = |t: &Thing| { let (p, u) = self.door(t); (p + u * 0.9).distance(self.pos) };
        self.houses(self.pos - 24.0, self.pos + 24.0).into_iter().filter(|t| near(t) < 3.6).min_by(|a, b| near(a).total_cmp(&near(b)))
    }
    /// The pilot as the people here see them.
    fn guest(&self) -> Guest {
        Guest { pos: self.pos, vel: self.vel, half: if self.on_foot { 0.4 } else { self.ride.half() }, foot: self.on_foot }
    }
    /// Fills the streets, or the one road of a journey, with life.
    pub fn populate(&mut self, faction: Faction) {
        let net = Net { plan: self.plan, road: self.road, town: self.biome.town };
        self.city = Some(Box::new(City::new(net, faction, self.site, self.guest())));
    }
    /// Collects what cannot be walked through around the pilot.
    fn look_around(&mut self) {
        if self.pos.distance(self.seen) < 12.0 {
            return;
        }
        self.seen = self.pos;
        self.solids.clear();
        for t in self.things(self.pos - 60.0, self.pos + 60.0) {
            if t.what == What::House {
                let k = t.size * HOUSE;
                self.solids.extend(walls(t.look).into_iter().map(|(at, half, round)| Solid { at: t.pos + Vec2::from_angle(t.turn).rotate(at) * k, half: half * k, turn: t.turn, round, high: true }));
                continue;
            }
            // Pebbles and small plants are stepped over
            if matches!(t.what, What::Stone if t.size < 1.2) {
                continue;
            }
            let (k, u) = (t.canvas() * 0.5, Vec2::from_angle(t.lean()));
            let high = matches!(t.what, What::Camp | What::Mine | What::Lab | What::Monolith | What::Wreck | What::Kiosk | What::Planter | What::Sign | What::Charger);
            for &(x, y, r) in discs(&t.picture()) {
                self.solids.push(Solid { at: t.pos + u.rotate(vec2(x, y)) * k, half: Vec2::splat(r * k), turn: 0.0, round: true, high });
            }
        }
        if !self.road {
            self.solids.extend(self.parked());
        }
        if self.gate.is_some() {
            // The upper part is the building, the lower one the porch with its lights
            let k = 13.0;
            for (at, half) in [(vec2(0.0, -0.13), vec2(0.69, 0.53)), (vec2(0.0, 0.47), vec2(0.36, 0.14))] {
                self.solids.push(Solid { at: GATE + at * k, half: half * k, turn: 0.0, round: false, high: true });
            }
        }
    }
    /// The ship on the pad with its wings, or the lander of a large one.
    fn parked(&self) -> Vec<Solid> {
        let Some((hull, faction, long)) = self.craft else { return vec![] };
        if long <= 60.0 {
            // It stands with its bow to the south
            let span = &crate::decks::SPANS[hull as usize * 3 + faction as usize];
            let (half, step) = (long * 0.5, long / 64.0);
            return span.iter().enumerate().filter(|(_, s)| s.0 + s.1 > 0.02).map(|(i, &(l, r))| {
                // The left side of the ship lies to the east
                Solid { at: vec2((l - r) * 0.5 * half, half - (i as f32 + 0.5) * step), half: vec2((l + r) * 0.5 * half, step * 0.5), turn: 0.0, round: false, high: true }
            }).collect();
        }
        discs(["lander_human", "lander_augmented", "lander_synthetic"][faction as usize]).iter().map(|&(x, y, r)| Solid { at: vec2(x, y) * 8.0, half: Vec2::splat(r * 8.0), turn: 0.0, round: true, high: true }).collect()
    }
    /// The nearest free place for somebody of this width, looking outwards in circles.
    fn beside(&self, p: Vec2, body: f32) -> Vec2 {
        for ring in 0..40 {
            for k in 0..16 {
                let q = p + Vec2::from_angle(k as f32 * TAU / 16.0) * ring as f32 * 0.7;
                if self.depth(q) < WADE && self.push(q, body, false) == Vec2::ZERO {
                    return q;
                }
            }
        }
        p
    }
    /// Puts the ship on the pad, and the pilot and the vehicle beside it.
    pub fn park(&mut self, hull: Hull, faction: Faction, long: f32) {
        self.craft = Some((hull, faction, long));
        self.seen = Vec2::splat(1.0e9);
        self.look_around();
        self.rover = self.beside(self.rover, self.ride.half() + 1.6);
        self.pos = self.beside(self.pos, 0.8);
    }
    /// How deep a body of some width sticks in something solid, as a push out of it.
    fn push(&self, p: Vec2, body: f32, climbs: bool) -> Vec2 {
        let mut q = p;
        for s in &self.solids {
            let d = q - s.at;
            if s.round {
                if (s.high || !climbs) && d.length() < s.half.x + body {
                    q += d.normalize_or(Vec2::X) * (s.half.x + body - d.length());
                }
            } else {
                let u = Vec2::from_angle(s.turn);
                let d = vec2(d.dot(u), d.dot(u.perp()));
                let deep = s.half + body - d.abs();
                if deep.min_element() > 0.0 {
                    q += u.rotate(if deep.x < deep.y { vec2(deep.x * d.x.signum(), 0.0) } else { vec2(0.0, deep.y * d.y.signum()) });
                }
            }
        }
        q - p
    }
    pub fn specials(&self, low: Vec2, high: Vec2) -> Vec<Thing> {
        let (a, b) = (square(low, FIELD), square(high, FIELD));
        (a.y..=b.y).flat_map(|y| (a.x..=b.x).map(move |x| IVec2::new(x, y))).filter_map(|c| self.special(c)).filter(|t| !self.taken.contains(&t.id)).collect()
    }
    /// The nearest thing that the pilot can work on.
    pub fn at_hand(&self) -> Option<Thing> {
        let near = |t: &Thing| t.pos.distance(self.pos) - t.size * 0.5;
        self.specials(self.pos - 40.0, self.pos + 40.0).into_iter().filter(|t| t.what.deed().is_some() && near(t) < if self.on_foot { 3.5 } else { 6.0 }).min_by(|a, b| near(a).total_cmp(&near(b)))
    }
    pub fn at_ship(&self) -> bool {
        self.craft.map_or(17.0, |c| if c.2 <= 60.0 { c.2 * 0.5 + 4.0 } else { 17.0 }).max(17.0) > self.pos.length() || self.gate.is_some() && self.pos.distance(GATE + vec2(0.0, 10.0)) < 7.0
    }
    pub fn at_rover(&self) -> bool {
        self.pos.distance(self.rover) < 6.0
    }
    /// The weapon that the pilot uses now: that of the vehicle, if it has one.
    pub fn weapon(&self, hand: Arm) -> Option<Arm> {
        if self.on_foot { Some(hand) } else { self.ride.gun() }
    }
    /// Raiders or machines come out of cover around a place.
    pub fn rouse(&mut self, at: Vec2, n: usize, machines: bool, r: &mut Rng) {
        for _ in 0..n {
            let pos = at + Vec2::from_angle(r.angle()) * r.range(4.0, 11.0);
            let f = if machines {
                let arm = r.pick(&[Arm::Saber, Arm::Pistol, Arm::Rifle]);
                Fighter::new(Side::Foe, Who::Machine, crate::kinds::Faction::Synthetic, pos, arm, Armor::Vest, r)
            } else {
                raider(pos, r.pick(&crate::kinds::Faction::ALL), self.danger, r)
            };
            self.fray.fighters.push(f);
        }
    }
    /// Storm strength from 0 to 1.
    pub fn storm(&self) -> f32 {
        let t = self.time / 75.0;
        ((fbm(t + 3.0, 0.5, 2, self.seed() ^ 5) - 0.55) * 5.0).clamp(0.0, 1.0) * self.biome.wind
    }
}

/// Where a land station stands beside its pad.
pub const GATE: Vec2 = Vec2::new(0.0, -34.0);

impl Field for Land {
    fn free(&self, p: Vec2) -> bool {
        self.depth(p) < WADE && self.push(p, 0.35, false) == Vec2::ZERO
    }
    fn open(&self, p: Vec2) -> bool {
        self.push(p, 0.0, false) == Vec2::ZERO
    }
}

/// A drive from one region to another.
#[derive(Clone, Debug)]
pub struct Trek {
    pub body: usize, pub from: usize, pub to: usize, pub left: f32, pub span: f32, pub fast: bool, pub km: f64,
    /// The country outside, for the eyes only.
    pub scene: Box<Land>,
}

/// Kilometres between two places of a world with this radius in metres.
pub fn apart(a: &Region, b: &Region, radius: f64) -> f64 {
    let p = |r: &Region| { let (y, x) = (r.lat.to_radians() as f64, r.lon.to_radians() as f64); [y.cos() * x.cos(), y.cos() * x.sin(), y.sin()] };
    let (p, q) = (p(a), p(b));
    (p[0] * q[0] + p[1] * q[1] + p[2] * q[2]).clamp(-1.0, 1.0).acos() * radius / 1000.0
}

impl Game {
    pub fn regions_of(&self, i: usize) -> Vec<Region> {
        let star = &self.galaxy.stars[self.here];
        self.sys.bodies.get(i).map_or(vec![], |b| regions(star, b, crate::galaxy::inhabited(star, &self.sys.bodies, i)))
    }
    /// Whether everything about a body can be read in a book, or was found out by the pilot.
    pub fn known(&self, i: usize) -> bool {
        self.sys.bodies[i].is_port() || self.sys.bodies[i].is_star() || crate::galaxy::inhabited(&self.galaxy.stars[self.here], &self.sys.bodies, i) || self.life.surveyed.contains(&(self.here, i))
    }
    /// The station on the ground of a region.
    pub fn gate_of(&self, body: usize, region: usize) -> Option<usize> {
        self.sys.bodies.iter().position(|b| b.is_ground() && b.parent == body && b.region == region)
    }
    /// The region below that the pilot has chosen, or the first one.
    pub fn landing_region(&self, body: usize) -> usize {
        if let Mode::Docked(p) = self.mode {
            if let Some(b) = self.sys.bodies.get(p).filter(|b| b.is_ground() && b.parent == body) {
                return b.region;
            }
        }
        self.site.filter(|s| s.0 == body).map_or(0, |s| s.1)
    }
    /// The landscape around the landing site, for the pictures that must be loaded in time.
    pub fn below(&self, i: usize) -> Option<Biome> {
        if let Some(l) = self.land.as_deref().or(self.trek.as_ref().map(|t| &*t.scene)).filter(|l| l.body == i) {
            return Some(l.biome);
        }
        let b = self.sys.bodies.get(i)?;
        let all = self.regions_of(i);
        Some(terrain(b.world()?, b.look, b.seed, all.get(self.landing_region(i))))
    }

    /// The world below that has ground to land on.
    pub fn landable(&self) -> Option<usize> {
        if self.mode != Mode::Normal || self.bounty > 0 && self.ships.len() > 1 {
            return None;
        }
        let (i, h) = self.nearest_world();
        let b = &self.sys.bodies[i];
        (b.has_ground() && h < (low_orbit(b) - b.radius) * 1.8 + 60_000.0).then_some(i)
    }
    pub fn request_land(&mut self) {
        if self.ships[1..].iter().any(|s| crate::game::hostile(crate::ship::Team::Player, s.team, self.bounty > 0) && s.pos.distance(self.me().pos) < 15_000.0) {
            return self.say("Not while enemies are near");
        }
        if let Some(i) = self.landable() {
            self.descend(i);
        }
    }
    /// Lands in a region that was chosen on the map, now or after the journey there.
    pub fn land_at(&mut self, body: usize, region: usize) {
        self.site = Some((body, region));
        if self.landable() == Some(body) {
            self.request_land();
        } else if self.mode == Mode::Normal {
            self.target = Some(crate::game::Target::Body(body));
            (self.route, self.course) = (None, None);
            self.path.clear();
            self.engage();
        }
    }
    pub(crate) fn descend(&mut self, i: usize) {
        self.ships.truncate(1);
        self.bolts.clear();
        (self.autodock, self.charge, self.warp) = (false, None, 0);
        self.mode = Mode::Descent { left: DESCENT, to: i };
        let name = self.sys.bodies[i].name.clone();
        // Only small ships can stand on the ground themselves
        self.say(if self.me().class().length() > 60.0 { format!("Your lander is on its way to {name}") } else { format!("Descending to {name}") });
        self.hover(i);
    }
    pub(crate) fn touch_down(&mut self, i: usize) {
        self.life.landings += 1;
        let region = self.landing_region(i);
        if self.sys.bodies[i].world().is_none() {
            return self.put(self.me().pos);
        }
        // Where people live, the ship lands at their station
        if let Some(port) = self.gate_of(i, region) {
            self.trek = None;
            self.land = None;
            return self.dock(port);
        }
        self.set_foot(i, region, None);
        let l = self.land.as_ref().expect("just made");
        let text = format!("{}, {}. {}", self.regions_of(i).get(region).map_or(String::new(), |r| r.name.clone()), self.sys.bodies[i].name, l.biome.name);
        self.say(text);
        self.events.push(Event::Landed);
    }
    /// Puts the pilot on the ground of a region, beside the ship or in front of a land station.
    fn set_foot(&mut self, i: usize, region: usize, gate: Option<usize>) {
        let all = self.regions_of(i);
        let place = all.get(region);
        let star = &self.galaxy.stars[self.here];
        let b = &self.sys.bodies[i];
        let Some(world) = b.world() else { return };
        let site = derive(derive(b.seed, 0x1A4D ^ place.map_or(0, |p| p.seed)), if gate.is_some() { 0 } else { self.life.landings as u64 });
        let pull = (b.gm / (b.radius * b.radius) / G) as f32;
        let mut land = Land::new(i, site, terrain(world, b.look, b.seed, place), pull, self.me().spec().air);
        (land.region, land.gate, land.ride) = (region, gate, self.kit.ride);
        land.rich = place.map_or([0.4; 3], |p| p.rich);
        land.spread = place.map_or(200.0, |p| 110.0 + 90.0 * (p.people.max(1.0) / 1.0e4).log10() as f32).clamp(100.0, 420.0);
        // Nobody lies in wait on worlds where everybody lives
        land.danger = if star.con.is_empty() && b.name == "Earth" { 0 } else { star.danger.max(1) };
        land.park(self.me().class(), self.me().faction(), self.me().spec().length);
        let mut r = Rng(derive(site, 77));
        let mut team: Vec<_> = self.life.crew.officers.iter().collect();
        team.sort_by_key(|p| match p.role { Role::Security => 0, Role::Gunner => 1, Role::Science => 2, _ => 3 });
        for (n, p) in team.into_iter().take(2).enumerate() {
            let arm = if p.role == Role::Security { Arm::Rifle } else { Arm::Pistol };
            let mut f = Fighter::new(Side::Friend, Who::Guard, p.faction, land.pos + vec2(1.6 + n as f32 * 1.4, 1.5), arm, Armor::Vest, &mut r);
            f.look = 1 + (p.seed % 3) as u8;
            land.fray.fighters.push(f);
        }
        if land.biome.town { land.populate(b.faction) }
        self.land = Some(Box::new(land));
        self.mode = Mode::Surface(i);
        self.chatter();
    }
    /// From the hall of a land station through the gate.
    pub fn go_out(&mut self) {
        if let Mode::Surface(_) = self.mode {
            // Out of a house, back into the street
            self.deck = None;
            return;
        }
        let Mode::Docked(port) = self.mode else { return };
        let b = &self.sys.bodies[port];
        if !b.is_ground() {
            return;
        }
        let (world, region) = (b.parent, b.region);
        self.deck = None;
        self.site = Some((world, region));
        self.set_foot(world, region, Some(port));
        self.say("The gate closes behind you");
        self.events.push(Event::Landed);
    }
    pub fn launch(&mut self) {
        let Mode::Surface(i) = self.mode else { return };
        let Some(l) = self.land.as_ref().filter(|l| l.at_ship()) else {
            return self.say("Return to the ship first");
        };
        if let Some(port) = l.gate {
            // Back inside; the fee was paid on arrival
            self.land = None;
            self.moor(port);
            self.ships[0].pos = self.sys.bodies[port].pos;
            self.mode = Mode::Docked(port);
            self.events.push(Event::Save);
            return;
        }
        self.lift_off(i);
    }
    /// From the ground into a low orbit.
    pub(crate) fn lift_off(&mut self, i: usize) {
        self.land = None;
        self.hover(i);
        self.put(self.me().pos);
        self.ships[0].assist = true;
        self.target = None;
        self.events.push(Event::Dropped);
        self.events.push(Event::Save);
        self.say("Back in orbit");
    }

    // --- From region to region ---

    /// Seconds that the vehicle in use needs for so many kilometres.
    pub fn trek_time(&self, km: f64) -> f32 {
        (5.0 + 7.0 * (1.0 + km / 40.0).log10() as f32) * (17.0 / self.kit.ride.speed()).powf(0.8)
    }
    /// Sets off over land. The ship follows on its own.
    pub fn set_off(&mut self, to: usize) -> Result<(), &'static str> {
        let (body, from) = match self.mode {
            Mode::Surface(i) => (i, self.land.as_ref().map_or(0, |l| l.region)),
            Mode::Docked(p) if self.sys.bodies[p].is_ground() => (self.sys.bodies[p].parent, self.sys.bodies[p].region),
            _ => return Err("You must stand on the ground of this world"),
        };
        let all = self.regions_of(body);
        if to == from || to >= all.len() {
            return Err("You are already there");
        }
        if self.land.as_ref().is_some_and(|l| l.fray.foes() > 0) {
            return Err("Not while somebody is shooting");
        }
        let km = apart(&all[from], &all[to], self.sys.bodies[body].radius);
        let span = self.trek_time(km);
        (self.deck, self.land) = (None, None);
        self.site = Some((body, to));
        self.set_foot(body, to, None);
        let Some(mut scene) = self.land.take() else { return Err("There is no road") };
        scene.fray = Fray::default();
        (scene.road, scene.on_foot, scene.pos, scene.face) = (true, false, vec2(-400.0, 0.0), 0.0);
        // A street lies along the way, whatever the plan of the town is
        (scene.plan, scene.craft, scene.city) = (Town::GRID, None, None);
        if crate::galaxy::inhabited(&self.galaxy.stars[self.here], &self.sys.bodies, body) { scene.populate(self.sys.bodies[body].faction) }
        self.trek = Some(Trek { body, from, to, left: span, span, fast: false, km, scene });
        self.mode = Mode::Trek(body);
        self.say(format!("The {} leaves for {}", self.kit.ride.name().to_lowercase(), all[to].name));
        Ok(())
    }
    pub(crate) fn trek_step(&mut self, dt: f32) {
        let Some(mut t) = self.trek.take() else {
            return self.lift_off(self.anchor.host);
        };
        t.left -= dt * if t.fast { 8.0 } else { 1.0 };
        // The vehicle weaves a little, as on any real road
        let l = &mut t.scene;
        l.time += dt;
        let speed = l.ride.speed() * if t.fast { 1.6 } else { 1.0 };
        let y = |x: f32| if l.city.is_some() { crate::city::LANE + 0.18 * (x * 0.03).sin() } else { 2.2 * (x * 0.021).sin() + 1.1 * (x * 0.053).sin() };
        let x = l.pos.x + speed * dt;
        let next = vec2(x, y(x));
        (l.vel, l.face) = (vec2(speed, 0.0), vec2(8.0, y(x + 8.0) - next.y).to_angle());
        l.steps += next.distance(l.pos);
        l.pos = next;
        let guest = l.guest();
        if let Some(c) = &mut l.city { c.step(guest, false, dt) }
        (l.rover, l.rover_face) = (l.pos, l.face);
        if t.left > 0.0 {
            self.trek = Some(t);
            return;
        }
        self.site = Some((t.body, t.to));
        self.touch_down(t.body);
        let name = self.regions_of(t.body).get(t.to).map_or(String::new(), |r| r.name.clone());
        let mut text = "Your ship has flown ahead and waits on the pad".to_string();
        let luck = self.rng.unit();
        let mut r = Rng(self.rng.next());
        if let Some(l) = &mut self.land {
            (l.on_foot, l.pos, l.face) = (false, l.rover, l.rover_face);
            l.party = std::mem::take(&mut l.fray.fighters);
            if l.danger > 0 && luck < 0.12 + 0.08 * l.danger as f32 {
                let at = l.pos + Vec2::from_angle(r.angle()) * 26.0;
                l.rouse(at, 2 + r.below(2), false, &mut r);
                text = "Somebody was waiting on the road. Raiders!".into();
            }
        }
        self.notify(format!("Arrived at {name}"), text);
    }

    pub(crate) fn walk(&mut self, input: &Input, dt: f32) {
        let Some(mut l) = self.land.take() else { return };
        l.time += dt;
        l.pulse += dt;
        l.look_around();
        let push = if input.steering { input.push.clamp(0.0, 1.0) } else { 0.0 };
        let turn = if let Some(a) = input.ctrl.aim { a } else { l.face + input.ctrl.turn };
        let ride = l.ride;
        // Light worlds make steps long, but wheels slip on them
        let (top, grip) = if l.on_foot { ((3.4 + 1.6 * (1.0 - l.pull).clamp(0.0, 1.0)) * self.kit.armor.speed(), 6.0) } else { (ride.speed(), ride.grip() * (0.6 + 1.0 * l.pull.min(1.2))) };
        let slow = 1.0 - 0.35 * l.storm();
        if l.on_foot {
            let want = Vec2::from_angle(turn) * top * push * slow;
            l.vel += (want - l.vel) * (1.0 - (-dt * grip).exp());
            if push > 0.1 {
                l.face = wrap(l.face + wrap(turn - l.face) * (1.0 - (-dt * 10.0).exp()));
            }
        } else {
            // It turns only while it moves, except for tracks and cushions
            let roll = l.vel.length() / top;
            if push > 0.1 {
                l.face = wrap(l.face + wrap(turn - l.face).clamp(-1.0, 1.0) * (if ride == Vehicle::Rover { 1.2 } else { 1.7 } + 1.2 * roll) * dt);
            }
            let ahead = Vec2::from_angle(l.face);
            // Whoever wants to go back backs up while turning, so that nobody gets stuck at a shore or a wall
            let facing = wrap(turn - l.face).cos();
            let want = ahead * top * push * if facing < -0.15 { facing * 0.35 } else { facing.max(0.12) } * slow;
            l.vel += (want - l.vel) * (1.0 - (-dt * grip).exp());
        }
        if l.vel.length() < 0.02 {
            l.vel = Vec2::ZERO;
        }
        // What is too big to step over pushes back; so does deep water
        let body = if l.on_foot { 0.4 } else { ride.half() };
        let climbs = !l.on_foot && ride.climbs();
        let mut next = l.pos;
        // In small steps, or a fast vehicle would jump over a thin wall
        let n = (l.vel.length() * dt / 0.4).ceil().clamp(1.0, 12.0);
        for _ in 0..n as i32 {
            let to = next + l.vel * dt / n;
            // Cars and people first, so that nobody is pushed into a wall
            let soft = l.city.as_ref().map_or(Vec2::ZERO, |c| c.push(to, if l.on_foot { 0.3 } else { body }));
            let out = soft + l.push(to + soft, body, climbs);
            if out != Vec2::ZERO {
                // Along the wall, not against it
                let wall = out.normalize_or_zero();
                let into = l.vel.dot(wall);
                if into < 0.0 { l.vel -= wall * into; }
            }
            let to = to + out;
            next = match l.shore(next, to, !l.on_foot && ride.floats()) {
                Some(p) => p,
                None => { l.vel *= 0.2; l.balk = 1.0; next }
            };
        }
        l.balk = (l.balk - dt).max(0.0);
        l.steps += next.distance(l.pos);
        l.pos = next;
        if !l.on_foot {
            (l.rover, l.rover_face) = (l.pos, l.face);
        }

        let (guest, alarm) = (l.guest(), l.fray.foes() > 0);
        if let Some(c) = &mut l.city { c.step(guest, alarm, dt) }

        // Air and health
        if l.at_ship() {
            l.air = (l.air + 60.0 * dt).min(l.air_max);
            l.health = (l.health + 0.1 * dt).min(1.0);
        } else if !l.biome.breathable {
            l.air = (l.air - dt * if l.on_foot { 1.0 } else { ride.breath() }).max(0.0);
        }
        if l.air <= 0.0 {
            l.health -= 0.05 * dt;
        }
        if let Some(t) = l.specials(l.pos - 12.0, l.pos + 12.0).iter().find(|t| t.what == What::Vent && t.pos.distance(l.pos) < 6.5) {
            // Vents breathe out from time to time
            if ((l.time + (t.id & 15) as f32) * 0.35).fract() > 0.72 {
                l.health -= if l.on_foot { 0.10 } else { 0.03 } * dt;
            }
        }
        // Somebody guards what is worth taking
        if l.danger > 0 {
            let mut r = Rng(self.rng.next());
            for t in l.specials(l.pos - 34.0, l.pos + 34.0) {
                let odds = match t.what { What::Ruin | What::Circle | What::Monolith => 0.45, What::Wreck => 0.25 + 0.12 * l.danger as f32, What::Pod | What::Debris => 0.05 * l.danger as f32, _ => 0.0 };
                if odds > 0.0 && l.roused.insert(t.id) && ((t.id >> 9 & 255) as f32 / 255.0) < odds {
                    let old = matches!(t.what, What::Ruin | What::Circle | What::Monolith);
                    let n = 1 + r.below(1 + l.danger as usize);
                    l.rouse(t.pos, n, old, &mut r);
                    self.say(if old { "Something in the ruin has woken up" } else { "Raiders! They were here first" });
                    self.events.push(Event::Alarm);
                }
            }
        }
        if !l.fray.fighters.is_empty() || !l.fray.shots.is_empty() || !l.fray.sparks.is_empty() {
            let there = l.fray.foes();
            let mut fray = std::mem::take(&mut l.fray);
            let mut r = Rng(self.rng.next());
            let arm = l.weapon(self.kit.arm()).unwrap_or(Arm::Pistol);
            let harm = fray.step(&*l, l.pos, l.face, arm, &mut r, dt);
            l.health -= harm / 100.0 * (1.0 - self.kit.armor.stops()) * if l.on_foot { 1.0 } else { 1.0 - ride.stops() };
            // Whoever is left behind gives up
            fray.fighters.retain(|f| f.side == Side::Friend || f.pos.distance(l.pos) < 90.0);
            l.fray = fray;
            if l.fray.downed > 0 && there > l.fray.foes() {
                let n = std::mem::take(&mut l.fray.downed) as i64;
                let pay = n * (90 + self.rng.below(170) as i64);
                self.credits += pay;
                self.say(format!("They carried {pay} cr"));
                if self.rng.chance(0.10) {
                    let arm = self.rng.pick(&[Arm::Rifle, Arm::Saber, Arm::Caster]);
                    if !self.kit.arms.contains(&arm) {
                        self.kit.arms.push(arm);
                        self.say(format!("You take a {} from the ground", arm.name().to_lowercase()));
                    }
                }
            }
        } else {
            l.fray.hero.power = (l.fray.hero.power + 0.3 * dt).min(1.0);
            l.fray.hero.wait -= dt;
            l.fray.hero.swing += dt;
            l.fray.hero.hurt += dt;
        }
        if l.health <= 0.0 {
            // The ship sends its drones out
            (l.pos, l.rover, l.vel, l.on_foot, l.health, l.air, l.work) = (vec2(3.0, 15.0), vec2(-7.0, 18.0), Vec2::ZERO, true, 0.5, l.air_max * 0.5, None);
            if let Some((hull, faction, long)) = l.craft { l.park(hull, faction, long) }
            l.fray.fighters.retain(|f| f.side == Side::Friend);
            l.fray.shots.clear();
            self.credits = (self.credits - 400).max(0);
            self.say("Rescue drones carried you back to the ship: -400 cr");
        }

        // Work ends when the pilot walks away
        let mut done = None;
        if let Some((t, left)) = &mut l.work {
            if l.vel.length() > 1.2 {
                l.work = None;
            } else {
                *left -= dt;
                if *left <= 0.0 {
                    done = Some(*t);
                    l.work = None;
                }
            }
        }
        let deeds = l.city.as_mut().map_or(vec![], |c| std::mem::take(&mut c.social.deeds));
        self.land = Some(l);
        if !deeds.is_empty() {
            self.remember(deeds);
            self.introduce();
        }
        if let Some(t) = done {
            self.harvest(t);
        }
    }
    /// Strikes or fires, on foot or from a vehicle that has a gun.
    pub fn attack(&mut self) {
        let mut r = Rng(self.rng.next());
        let hand = self.kit.arm();
        let Some(l) = &mut self.land else { return };
        let Some(arm) = l.weapon(hand) else { return };
        let mut fray = std::mem::take(&mut l.fray);
        if let Some(way) = fray.attack(&**l, l.pos, l.face, arm, &mut r) {
            if l.on_foot {
                l.face = way;
            }
        }
        l.fray = fray;
    }
    /// Gets into the rover or out of it.
    pub fn board(&mut self) {
        let Some(l) = &mut self.land else { return };
        if !l.on_foot {
            let side = Vec2::from_angle(l.face).perp() * 2.6;
            l.on_foot = true;
            l.pos = l.beside(l.pos + side, 0.45);
            l.vel = Vec2::ZERO;
            for (n, mut f) in std::mem::take(&mut l.party).into_iter().enumerate() {
                f.pos = l.pos - side * (2.0 + 0.3 * n as f32);
                l.fray.fighters.push(f);
            }
        } else if l.at_rover() {
            l.on_foot = false;
            (l.pos, l.face, l.vel) = (l.rover, l.rover_face, Vec2::ZERO);
            let (stay, go): (Vec<_>, Vec<_>) = std::mem::take(&mut l.fray.fighters).into_iter().partition(|f| f.side == Side::Foe);
            l.fray.fighters = stay;
            l.party.extend(go);
        }
    }
    /// Sends a radar pulse over the ground, which shows places of interest.
    pub fn sound(&mut self) {
        let reach = 420.0 * (0.8 + 0.4 * self.me().spec().scan) * (1.0 + self.life.bonus().scan);
        let Some(l) = &mut self.land else { return };
        if l.pulse < 4.0 {
            return;
        }
        l.pulse = 0.0;
        let p = l.pos;
        let new: Vec<Thing> = l.specials(p - reach, p + reach).into_iter().filter(|t| t.pos.distance(p) < reach && !l.found.iter().any(|f| f.id == t.id)).collect();
        let n = new.len();
        l.found.extend(new);
        self.say(match n { 0 => "Nothing new nearby".to_string(), 1 => "1 new signal".to_string(), n => format!("{n} new signals") });
    }
    pub fn work(&mut self) {
        let Some(l) = &mut self.land else { return };
        if l.work.take().is_none() {
            l.work = l.at_hand().and_then(|t| t.what.deed().map(|d| (t, d.1)));
        }
    }

    /// What comes of the work on a thing.
    fn harvest(&mut self, t: Thing) {
        let Some(l) = &mut self.land else { return };
        l.taken.insert(t.id);
        l.found.retain(|f| f.id != t.id);
        let (soils, body) = (l.biome.soils, l.body);
        let world = self.sys.bodies[body].name.clone();
        let mut r = Rng(derive(t.id, 3));
        let drill = 1.0 + self.me().spec().drill * 0.35;
        // Someone who comes in a great ship brings great machines
        let bulk = (self.me().spec().cargo as f32 / 20.0).sqrt().clamp(1.0, 40.0);
        let mut goods: Vec<(&str, f32)> = vec![];
        let mut text = String::new();
        let mut find = None;
        let mut data = 0;
        match t.what {
            What::Vein => {
                let rich: &[(&str, f32)] = if soils.contains(&"ice") { &[("water", 5.0), ("oxygen", 3.0), ("helium3", 1.0)] } else if soils.contains(&"lava") { &[("ore", 4.0), ("isotopes", 1.0), ("metals", 2.0)] } else { &[("ore", 4.0), ("minerals", 2.5), ("minerals", 3.0), ("isotopes", 0.8)] };
                let (good, n) = r.pick(rich);
                goods.push((good, n * drill * bulk * r.range(0.7, 1.4)));
                find = Some((Find::Sample, 1));
            }
            What::Lode => {
                let (good, n) = r.pick(if soils.contains(&"ice") || soils.contains(&"snow") { &[("metals", 1.6), ("ore", 3.0)] } else { &[("metals", 2.4), ("ore", 4.5), ("isotopes", 1.0), ("superconductors", 0.5)] });
                goods.push((good, n * drill * bulk * r.range(0.7, 1.4)));
                find = Some((Find::Sample, 1));
            }
            What::Growth => {
                goods.push(("bio_samples", r.range(0.6, 1.6)));
                find = Some((Find::Sample, 2));
                data = 260 + r.below(300) as i64;
                text = r.pick(&["It closes slowly when the light of the suit falls on it.", "Its branches point to the ship. They did not a minute ago.", "The tissue is warm, warmer than the ground.", "The pattern repeats every seven leaves, without a single mistake."]).into();
            }
            What::Vent | What::Bones => {
                data = if t.what == What::Bones { 700 } else { 240 } + r.below(260) as i64;
                find = Some((Find::Sample, 1));
                text = if t.what == What::Bones { r.pick(&["Eleven ribs, each longer than the rover. Something cut the last one.", "The fossil is older than the seas that should have fed it.", "The bones contain metal. It was not added later."]) } else { r.pick(&["The gas comes in beats, about forty in a minute.", "Traces of organic salts. Nothing here should make them.", "Heat from far below. The rock around it hums."]) }.into();
            }
            What::Pod => {
                goods.push((r.pick(&["food", "medicine", "machinery", "computers", "textiles", "luxury"]), r.range(1.0, 3.4)));
                find = Some((if r.chance(0.5) { Find::Survivor } else { Find::Salvage }, 1));
            }
            What::Debris => {
                goods.push((r.pick(&["metals", "ship_parts", "polymers", "computers"]), r.range(0.8, 2.6)));
                find = Some((Find::Salvage, 1));
            }
            What::Wreck => {
                goods.push((r.pick(&["ship_parts", "superconductors", "data_cores", "weapons", "robots"]), r.range(1.0, 3.6)));
                find = Some((Find::Salvage, 3));
                if r.chance(0.55) {
                    let g = [Grade::D, Grade::C, Grade::C, Grade::B, Grade::A, Grade::S][r.below(6)];
                    let t = Tech::ALL[r.below(3)];
                    let m = self.random_module(&mut r, g, t);
                    text = format!("A working part was still inside: {} {}.", m.name(), m.label());
                    self.life.spares.push(m);
                }
            }
            What::Ruin | What::Circle | What::Monolith => {
                find = Some((Find::Relic, 1));
                data = 900 + r.below(900) as i64;
                if r.chance(0.5) {
                    goods.push(("artifacts", 1.0));
                }
                if r.chance(if t.what == What::Monolith { 0.5 } else { 0.16 }) {
                    let m = self.random_module(&mut r, Grade::U, Tech::T3);
                    text = format!("You carry out a machine that nobody can name. It behaves like a {}.", m.kind.name().to_lowercase());
                    self.life.spares.push(m);
                } else {
                    text = r.pick(&[
                        "The walls meet at angles that the compass does not agree with.", "Every stone has the same weight, to the gram.", "The floor is swept clean. There is no wind here.", "One of the marks is new. The dust in it has not settled.",
                        "The hall is larger than the hill above it.", "Your steps come back as an echo, one step too many.", "The slab is black and holds no dust. Your radio plays your own breath, a second early.", "The marks list eleven worlds. The ninth one is yours.",
                    ]).into();
                }
            }
            What::Camp | What::Mine | What::Lab => {
                let l = self.land.as_mut().map(|l| { l.air = l.air_max; l.health = 1.0; });
                debug_assert!(l.is_some());
                goods.push(match t.what { What::Mine => ("ore", 3.0 * bulk), What::Lab => ("medicine", 1.0), _ => ("food", 2.0) });
                let f = self.galaxy.stars[self.here].owner;
                self.life.standing.change(f, 1);
                text = r.pick(&["They fill your tanks and ask for news from other stars.", "They share what they can spare. Someone has painted the airlock blue.", "They say that lights move in the hills at night, always three.", "They ask you to stay for a meal. There is one plate too many on the table."]).into();
            }
            _ => {}
        }
        let mut got = vec![];
        for (key, n) in goods {
            let n = self.stow(key, n.round().max(1.0) as i32);
            if n > 0 {
                got.push(format!("{n} t of {}", crate::events::good_name(key)));
            }
        }
        if got.is_empty() && matches!(t.what, What::Vein | What::Lode | What::Pod | What::Debris) {
            got.push("nothing, because the hold is full".into());
        }
        if data > 0 {
            self.life.data.push(Data { name: format!("{} on {world}", t.what.name()), value: data });
            got.push(format!("data worth {data} cr"));
        }
        let line = if got.is_empty() { t.what.name().to_string() } else { format!("{}: {}", t.what.name(), got.join(", ")) };
        self.say(line.clone());
        self.life.note(if text.is_empty() { line } else { format!("{line}. {text}") });
        if !text.is_empty() {
            self.life.tale = Some((t.what.name().to_string(), text));
        }
        if let Some((what, units)) = find {
            self.collected(what, units);
        }
        debug_assert!(good_index("ore").is_some());
        // What was learned about the region: life, minerals, metals
        let class = match t.what { What::Growth | What::Bones => 0, What::Vein | What::Vent => 1, What::Lode => 2, _ => return };
        self.learn(class);
    }
    /// Writes down one more find. A few of them make a survey of the region that is worth real money on unknown worlds.
    pub(crate) fn learn(&mut self, class: usize) {
        let Some(l) = &self.land else { return };
        let (body, region, rich) = (l.body, l.region, l.rich);
        let field = self.life.fields.entry((self.here, body, region)).or_default();
        field[class] = field[class].saturating_add(1);
        let sum: u32 = field.iter().map(|n| *n as u32).sum();
        let star = &self.galaxy.stars[self.here];
        let new = !crate::galaxy::inhabited(star, &self.sys.bodies, body);
        let far = 1.0 + (star.ly as f64 / 60.0).min(12.0).sqrt();
        let name = self.regions_of(body).get(region).map_or(self.sys.bodies[body].name.clone(), |r| r.name.clone());
        let kind = ["Life", "Mineral", "Metal"][class];
        let value = ([150.0, 90.0, 110.0][class] * (0.6 + rich[class] as f64) * if new { far } else { 0.25 }).round() as i64;
        self.life.data.push(Data { name: format!("{kind} data, {name}"), value });
        if sum == 5 {
            let value = ((500.0 + 1600.0 * rich.iter().sum::<f32>() as f64) * if new { far } else { 0.2 }).round() as i64;
            self.life.data.push(Data { name: format!("Ground survey of {name}"), value });
            self.notify(format!("{name} is mapped"), format!("Life, minerals and metals are on file, worth {} cr at any station", crate::ui::thousands(value)));
        }
    }
    pub(crate) fn random_module(&self, r: &mut Rng, grade: Grade, tech: Tech) -> Module {
        use crate::fit::Kind::*;
        Module::new(r.pick(&[Core, Reactor, Distributor, Sensors, Jump, Armor, Thrusters, Radiator, Shield, Repair, Beam, Cannon, Railgun, Missile, Plasma, Scanner, Drill]), grade, tech)
    }
}
