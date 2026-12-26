//! Automatic tour for checking the looks on a computer without a screen:
//! `ORBIX_SHOTS=folder orbix-desktop` saves one picture per scene and quits. `ORBIX_SCENES=hole,super` shows only these.

use crate::app::Screen;
use crate::arms::{Arm, Armor, Vehicle};
use crate::deck::{Room, Wound};
use crate::fit::Fit;
use crate::galaxy::{low_orbit, World};
use crate::game::{Game, Input, Mode, Target};
use crate::hud::Controls;
use crate::kinds::{Faction, Grade, Hull, Tech};
use crate::menu::{Map, ShipView, Station, SystemView};
use crate::people::{Person, Role};
use crate::perf::{Bench, Level};
use crate::ship::{Ship, Team};
use crate::voyage::Trouble;
use crate::world::{PlanView, WorldView};
use macroquad::prelude::*;

pub struct Tour { dir: String, step: usize, wait: u32, quit: bool, only: Option<String> }

const STEPS: [&str; 94] = [
    "title", "credits", "hangar", "lock", "shops", "concourse", "gallery", "covenant", "axiom", "port", "market", "services", "shipyard", "outfit", "hire", "board", "news", "undock", "wheel", "combat", "call", "talk", "cruise", "Earth", "Saturn", "belt", "star",
    "computer", "commander", "crew", "missions", "radio", "journal", "system", "real", "list", "map", "galaxy", "tunnel", "giant", "orbit", "descent", "walk", "rover", "lava", "ice", "garden", "tale", "story", "titan", "drone",
    "augmented", "synthetic", "pulsar", "magnetar", "pillars", "hole", "noodle", "super", "invented", "rosette", "fleet", "carrier", "aboard", "bridge", "cabin", "bench", "report",
    "sloop", "liner", "tiny", "near", "damage", "boarded", "incident", "answer", "arrival", "earthmap", "marsmap", "unknown", "plan", "stationplan", "armoury", "equipment", "landhall", "town", "gate", "bike", "crawler", "skiff", "firefight", "trek", "treksand", "harbourmap",
];

/// By name, so that a new catalogue does not break the tour.
fn star(g: &Game, n: &str) -> usize {
    g.galaxy.stars.iter().position(|s| s.name == n).unwrap_or(1)
}
/// The first station of every pilot. Their home moves on during the tour.
fn gagarin(g: &Game) -> usize {
    g.galaxy.system(0, 0).bodies.iter().position(|b| b.name == "Gagarin Station").unwrap_or(1)
}
fn body(g: &Game, n: &str) -> usize {
    g.sys.bodies.iter().position(|b| b.name == n).unwrap_or(1)
}
/// Puts the ship on the sunlit side of a body, `far` radii from its centre.
fn near(g: &mut Game, i: usize, far: f64) {
    let b = &g.sys.bodies[i];
    let d = if i == 0 { dvec2(1.0, 0.0) } else { (g.sys.bodies[0].pos - b.pos).normalize() };
    let p = b.pos + d * b.radius * far;
    g.put(p);
    g.ships[0].angle = 2.4;
}
/// Down to a region of this world where nobody has built a station.
fn wild(g: &mut Game, i: usize) {
    let r = (0..g.regions_of(i).len()).find(|r| g.gate_of(i, *r).is_none()).unwrap_or(0);
    g.site = Some((i, r));
    g.touch_down(i);
}
/// The next world of this kind, wherever it is, and the pilot on its surface.
fn land(g: &mut Game, ok: impl Fn(World) -> bool) {
    let found = (0..g.galaxy.stars.len()).step_by(7).find_map(|s| {
        crate::galaxy::system(&g.galaxy.stars[s]).bodies.iter().position(|b| b.has_ground() && b.world().is_some_and(&ok)).map(|b| (s, b))
    });
    if let Some((s, b)) = found {
        g.place(s, None);
        wild(g, b);
    }
}
fn wear(g: &mut Game, hull: Hull, faction: Faction, grade: Grade, tech: Tech) {
    g.ships[0].refit(Fit::stock(hull, faction, grade, tech));
    g.tune();
    (g.fuel, g.ships[0].shield) = (g.me().spec().fuel, g.me().spec().shield);
}

/// Puts the pilot into a room of the place where they are, in front of its desk or near its middle.
fn step_in(g: &mut Game, room: Option<Room>) {
    g.update(&Input::default(), 0.02);
    let (Some(d), Some(room)) = (&mut g.deck, room) else { return };
    let Some(z) = d.zones.iter().find(|z| z.room == room).map(|z| z.area) else { return };
    let mid = vec2(z.x + z.w * 0.5, z.y + z.h * 0.5);
    let spot = d.desks.iter().map(|k| k.spot).find(|p| z.contains(*p) && room != Room::Hall).unwrap_or(mid);
    if let Some(p) = (0..400).map(|i| spot + Vec2::from_angle(i as f32 * 2.4) * (i as f32).sqrt() * 0.25).find(|p| d.free(*p)) {
        d.pos = p;
    }
}

/// A ship of some class on its way from Earth, with a crew.
fn journey(g: &mut Game, hull: Hull, faction: Faction, to: &str, hands: usize) {
    g.place(0, Some(gagarin(g)));
    wear(g, hull, faction, Grade::C, Tech::T1);
    g.wounds.clear();
    for (i, role) in [Role::Engineer, Role::Pilot, Role::Medic, Role::Security, Role::Navigator].into_iter().enumerate().take(hands) {
        let _ = g.life.crew.hire(Person::new(77 + i as u64, Faction::ALL[i % 3], role), hull);
    }
    g.undock();
    g.target = Some(Target::Body(body(g, to)));
    g.set_out();
    if let Some(v) = &mut g.voyage {
        v.done = v.span * 0.34;
        v.fates.clear();
    }
}
/// On the ground of a region of the Solar System, in the vehicle or in front of the gate.
fn region(g: &mut Game, world: &str, name: &str, ride: Option<Vehicle>) {
    g.place(0, None);
    let i = body(g, world);
    let r = g.regions_of(i).iter().position(|r| r.name == name).unwrap_or(0);
    g.site = Some((i, r));
    if let Some(v) = ride {
        g.kit.vehicles = Vehicle::ALL.to_vec();
        g.kit.ride = v;
    }
    g.touch_down(i);
    if g.deck.is_none() && matches!(g.mode, Mode::Docked(_)) {
        g.update(&Input::default(), 0.02);
    }
    if let (Some(l), Some(_)) = (&mut g.land, ride) {
        (l.on_foot, l.pos) = (false, l.rover);
    }
}

/// Scenes on foot inside, where nobody holds the stick.
fn g_walks(name: &str) -> bool {
    matches!(name, "hangar" | "lock" | "shops" | "concourse" | "gallery" | "covenant" | "axiom" | "port" | "aboard" | "bridge" | "cabin" | "sloop" | "liner" | "tiny" | "near" | "damage" | "boarded" | "incident" | "answer" | "arrival" | "landhall" | "town" | "gate" | "firefight")
}

impl Tour {
    pub fn from_env() -> Option<Self> {
        let dir = std::env::var("ORBIX_SHOTS").ok()?;
        std::fs::create_dir_all(&dir).ok()?;
        Some(Tour { dir, step: 0, wait: 0, quit: false, only: std::env::var("ORBIX_SCENES").ok() })
    }
    fn name(&self) -> &'static str {
        STEPS[self.step.min(STEPS.len() - 1)]
    }

    pub fn drive(&mut self, g: &mut Game, screen: &mut Screen, stats: &mut bool, station: &mut Station, controls: &mut Controls) {
        while self.wait == 0 && self.step < STEPS.len() - 1 && self.only.as_ref().is_some_and(|o| !o.split(',').any(|n| n == self.name())) {
            self.step += 1;
        }
        self.wait += 1;
        let name = self.name();
        if self.wait == 1 {
            (station.open, controls.wheel, controls.orbit, controls.near, controls.room) = (false, matches!(name, "wheel" | "port"), name == "orbit", name == "near", None);
            self.set(name, g, screen, station);
            *stats = name == "combat";
            if name == "damage" {
                controls.room = Some(0);
            }
        }
        if name == "noodle" || name == "hole" || name == "super" {
            // The picture matters here, not the survival of the ship
            g.ships[0].hull = g.me().spec().hull;
        }
        self.quit = self.wait > match name {
            "tunnel" => 12,
            "combat" | "bench" | "giant" | "pulsar" | "magnetar" | "hole" | "super" | "rover" | "walk" | "descent" | "boarded" | "firefight" | "damage" | "bike" | "crawler" | "skiff" | "trek" | "treksand" => 40,
            _ => 18,
        };
    }

    fn set(&self, name: &str, g: &mut Game, screen: &mut Screen, station: &mut Station) {
        (g.life.story, g.life.tale, g.life.talk, g.life.incoming) = (None, None, None, None);
        (g.incident, g.notice, g.trek) = (None, None, None);
        if !matches!(g.mode, Mode::Docked(_)) {
            g.deck = None;
        }
        if matches!(name, "combat" | "call" | "talk") && matches!(g.mode, Mode::Docked(_)) {
            g.undock();
        }
        match name {
            "market" | "services" | "shipyard" | "outfit" | "hire" | "board" | "news" | "armoury" => {
                if name == "armoury" { g.place(0, Some(gagarin(g))) }
                station.show(["market", "services", "shipyard", "outfit", "hire", "board", "news", "armoury"].iter().position(|s| *s == name).unwrap_or(0));
                g.credits = 160_000;
                g.cargo[0] = 3;
                g.ships[0].hull = g.me().spec().hull * 0.7;
                g.fuel = g.me().spec().fuel * 0.4;
                if name == "board" {
                    if let Some(m) = g.board_here().into_iter().next() {
                        let _ = g.accept(m);
                    }
                }
            }
            "undock" => g.undock(),
            "hangar" | "shops" | "concourse" | "gallery" | "lock" | "covenant" | "axiom" | "port" => {
                if name == "lock" {
                    wear(g, Hull::Destroyer, Faction::Human, Grade::C, Tech::T1);
                }
                let want = match name { "covenant" => Faction::Augmented, "axiom" => Faction::Synthetic, _ => Faction::Human };
                if want != Faction::Human {
                    let owner = |s: usize| g.galaxy.system(s, 0).bodies.iter().position(|b| b.is_station() && b.faction == want);
                    if let Some((s, i)) = (1..g.galaxy.stars.len()).filter(|s| g.galaxy.stars[*s].stations > 1).find_map(|s| owner(s).map(|i| (s, i))) {
                        g.place(s, Some(i));
                    }
                } else if g.here == 0 && name != "port" {
                    g.place(0, Some(gagarin(g)));
                }
                step_in(g, match name { "shops" => Some(Room::Market), "concourse" | "axiom" => Some(Room::Hall), "gallery" => Some(Room::Lounge), "covenant" => Some(Room::Shipyard), _ => None });
            }
            "wheel" => {
                g.place(0, Some(gagarin(g)));
                wear(g, Hull::Sloop, Faction::Human, Grade::E, Tech::T1);
                g.undock();
            }
            "carrier" | "aboard" => {
                g.place(0, g.galaxy.system(0, 0).bodies.iter().position(|b| b.is_carrier()));
                g.ships.truncate(1);
                wear(g, Hull::Sloop, Faction::Human, Grade::C, Tech::T1);
                if name == "carrier" { g.undock() } else { step_in(g, Some(Room::Hall)) }
            }
            "bridge" | "cabin" => {
                g.place(0, Some(gagarin(g)));
                wear(g, Hull::Capital, Faction::Human, Grade::B, Tech::T2);
                for (i, role) in [Role::Pilot, Role::Engineer, Role::Gunner, Role::Navigator, Role::Medic].into_iter().enumerate() {
                    let _ = g.life.crew.hire(Person::new(77 + i as u64, Faction::ALL[i % 3], role), Hull::Capital);
                }
                g.undock();
                g.ships.truncate(1);
                g.rise();
                step_in(g, (name == "cabin").then_some(Room::Engines));
            }
            "combat" => {
                let at = g.me().pos;
                for (hull, team, far) in [(Hull::Fighter, Team::Pirate, 700.0), (Hull::Fighter, Team::Pirate, 900.0), (Hull::Sloop, Team::Pirate, 800.0), (Hull::Frigate, Team::Police, 600.0)] {
                    let id = 900 + g.ships.len() as u32;
                    let mut s = Ship::new(id, Fit::stock(hull, Faction::Human, Grade::C, Tech::T1), team, at + DVec2::from_angle(id as f64 * 1.7) * far, 1.0);
                    (s.name, s.ai.called) = (g.stranger(&s), true);
                    g.ships.push(s);
                }
                g.next_target();
            }
            "call" | "talk" => {
                g.ships.truncate(1);
                let mut s = Ship::new(990, Fit::stock(Hull::Freighter, Faction::Augmented, Grade::C, Tech::T1), Team::Trader, g.me().pos + dvec2(300.0, 160.0), 1.0);
                (s.name, s.ai.called) = (g.stranger(&s), true);
                g.ships.push(s);
                g.target = Some(Target::Ship(990));
                if name == "call" { g.life.incoming = Some((990, 20.0)) } else { g.hail() }
            }
            "cruise" => journey(g, Hull::Fighter, Faction::Human, "Mars", 0),
            "sloop" => journey(g, Hull::Sloop, Faction::Augmented, "Jupiter", 1),
            "tiny" => journey(g, Hull::Drone, Faction::Synthetic, "Venus", 0),
            "liner" => journey(g, Hull::Titan, Faction::Human, "Saturn", 5),
            "near" => {
                journey(g, Hull::Frigate, Faction::Human, "Mars", 3);
                step_in(g, Some(Room::Engines));
            }
            "damage" => {
                journey(g, Hull::Frigate, Faction::Human, "Neptune", 3);
                for (i, w) in g.wounds.iter_mut().enumerate() {
                    *w = [Wound { wear: 0.6, fire: 0.8, breach: 0.0 }, Wound::default(), Wound { wear: 0.4, fire: 0.0, breach: 1.0 }, Wound { wear: 0.9, fire: 0.0, breach: 0.0 }][i % 4];
                }
                g.all_hands();
            }
            "boarded" => {
                journey(g, Hull::Sloop, Faction::Human, "Mars", 2);
                (g.kit.arms, g.kit.hand, g.kit.armor) = (Arm::ALL.to_vec(), 1, Armor::Combat);
                g.kit.armors = Armor::ALL.to_vec();
                let mut r = crate::rng::Rng(4);
                g.boarders(&mut r);
            }
            "incident" | "answer" => {
                journey(g, Hull::Sloop, Faction::Human, "Mars", 2);
                g.happen(Some(if name == "answer" { Trouble::Rocks } else { Trouble::Raiders }));
                if name == "answer" { g.decide(1) }
            }
            "arrival" => {
                journey(g, Hull::Sloop, Faction::Human, "Moon", 1);
                if let Some(v) = &mut g.voyage { v.done = v.span; }
            }
            "stationplan" => {
                g.place(0, Some(gagarin(g)));
                step_in(g, None);
            }
            "plan" => {
                g.place(0, Some(gagarin(g)));
                g.undock();
                wear(g, Hull::Destroyer, Faction::Human, Grade::B, Tech::T1);
                g.wounds.clear();
                g.rooms_ready();
                g.wounds[2] = Wound { wear: 0.7, fire: 0.4, breach: 0.0 };
            }
            "earthmap" | "marsmap" | "harbourmap" => g.place(0, Some(gagarin(g))),
            "unknown" => {
                let found = (1..g.galaxy.stars.len()).find_map(|s| {
                    let v = crate::galaxy::system(&g.galaxy.stars[s]);
                    (0..v.bodies.len()).find(|b| v.bodies[*b].world() == Some(World::Terra) && !crate::galaxy::inhabited(&g.galaxy.stars[s], &v.bodies, *b)).map(|b| (s, b))
                });
                if let Some((s, b)) = found {
                    g.place(s, None);
                    near(g, b, 1.2);
                }
            }
            "landhall" => {
                wear(g, Hull::Cruiser, Faction::Human, Grade::C, Tech::T1);
                region(g, "Earth", "Shenzhen", None);
                step_in(g, None);
            }
            "town" | "gate" => {
                region(g, "Earth", if name == "town" { "New York" } else { "Jakarta" }, None);
                g.go_out();
                if let (Some(l), "town") = (&mut g.land, name) {
                    let house = l.houses(Vec2::splat(-300.0), Vec2::splat(300.0)).into_iter().min_by(|a, b| a.pos.length().total_cmp(&b.pos.length()));
                    l.pos = house.map_or(l.pos, |h| h.pos + vec2(0.0, 23.0));
                    l.rover = l.pos + vec2(9.0, 3.0);
                } else if let Some(l) = &mut g.land {
                    l.pos = crate::land::GATE + vec2(1.0, 13.0);
                }
            }
            "bike" => region(g, "Earth", "Sahara", Some(Vehicle::Bike)),
            "crawler" => region(g, "Mars", "Olympus Mons", Some(Vehicle::Crawler)),
            "skiff" => region(g, "Earth", "Amazon", Some(Vehicle::Skiff)),
            "firefight" => {
                (g.kit.arms, g.kit.hand, g.kit.armor) = (Arm::ALL.to_vec(), 4, Armor::Powered);
                g.kit.armors = Armor::ALL.to_vec();
                region(g, "Mars", "Jezero Crater", None);
                if let Some(l) = &mut g.land {
                    let mut r = crate::rng::Rng(9);
                    l.pos = vec2(30.0, 22.0);
                    l.fray.fighters.iter_mut().for_each(|f| f.pos = vec2(28.0, 25.0));
                    l.danger = 3;
                    l.rouse(l.pos + vec2(9.0, 0.0), 3, false, &mut r);
                    l.rouse(l.pos + vec2(-4.0, -8.0), 1, true, &mut r);
                }
            }
            "trek" | "treksand" => {
                region(g, if name == "trek" { "Earth" } else { "Mars" }, if name == "trek" { "New York" } else { "Jezero Crater" }, Some(if name == "trek" { Vehicle::Rover } else { Vehicle::Crawler }));
                let i = body(g, if name == "trek" { "Earth" } else { "Mars" });
                let to = g.regions_of(i).iter().position(|r| r.name == if name == "trek" { "Amazon" } else { "Hellas Planitia" }).unwrap_or(1);
                let _ = g.set_off(to);
                if let Some(t) = &mut g.trek { (t.left, t.span) = (60.0, 100.0); }
            }
            "star" => {
                g.place(0, None);
                g.ships.truncate(1);
                near(g, 0, 3.0);
                g.target = Some(Target::Body(0));
            }
            "Earth" | "Saturn" => {
                let i = body(g, name);
                near(g, i, if name == "Earth" { low_orbit(&g.sys.bodies[i]) / g.sys.bodies[i].radius } else { 4.0 });
                g.target = Some(Target::Body(i));
            }
            "belt" => {
                let mid = g.sys.belts.first().map_or(0.0, |b| (b.0 + b.1) * 0.5);
                g.put(dvec2(mid, 0.0));
            }
            "crew" | "computer" => {
                wear(g, Hull::Cruiser, Faction::Human, Grade::A, Tech::T2);
                for (i, role) in [Role::Pilot, Role::Engineer, Role::Gunner, Role::Navigator].into_iter().enumerate() {
                    let _ = g.life.crew.hire(Person::new(77 + i as u64, Faction::ALL[i % 3], role), Hull::Cruiser);
                }
                g.tune();
            }
            "journal" => (0..6).for_each(|i| g.life.note(format!("Entry {i}: a quiet watch near {}", g.sys.bodies[i].name))),
            "map" => {
                let i = star(g, "Betelgeuse");
                g.plot(i);
            }
            "rosette" => {
                let i = star(g, "Rosette Nebula");
                g.plot(i);
            }
            "tunnel" => g.mode = Mode::Hyper { left: 2.0, to: star(g, "Betelgeuse") },
            "giant" | "pillars" => {
                let i = star(g, if name == "giant" { "Betelgeuse" } else { "Eagle Nebula" });
                g.place(i, None);
                near(g, 0, if name == "giant" { 2.4 } else { 9.0 });
            }
            "orbit" => {
                g.place(0, None);
                let i = body(g, "Mars");
                near(g, i, 1.4);
                g.ships[0].assist = false;
            }
            "descent" => {
                g.place(0, None);
                let i = body(g, "Mars");
                near(g, i, 1.1);
                g.descend(i);
            }
            "walk" => {
                g.place(0, None);
                wild(g, body(g, "Moon"));
            }
            "rover" => {
                g.place(0, None);
                wild(g, body(g, "Mars"));
                if let Some(l) = &mut g.land {
                    // Next to something worth seeing
                    let spot = l.specials(Vec2::splat(-900.0), Vec2::splat(900.0)).into_iter().min_by(|a, b| a.pos.length().total_cmp(&b.pos.length()));
                    l.pos = spot.map_or(vec2(40.0, 40.0), |t| t.pos + vec2(t.size * 0.5 + 9.0, 6.0));
                    l.rover = l.pos;
                    l.on_foot = false;
                }
            }
            "lava" => land(g, |w| w == World::Lava),
            "ice" => land(g, |w| w == World::Ice),
            "garden" => land(g, |w| w == World::Terra),
            "tale" => g.life.tale = Some(("Black stone".into(), "It is warm on one side only, and that side turns with the star. Your own footprints lead away from it, although you have only just arrived.".into())),
            "story" => {
                g.place(0, None);
                let scene = g.scene();
                if let Some(e) = crate::events::keys().filter_map(|k| crate::events::event(k, &scene, 5)).find(|e| e.speaker.is_some() && e.choices.len() > 2) {
                    g.tell(e);
                }
            }
            "titan" | "drone" | "augmented" | "synthetic" => {
                let (hull, faction) = match name { "titan" => (Hull::Titan, Faction::Human), "drone" => (Hull::Drone, Faction::Synthetic), "augmented" => (Hull::Destroyer, Faction::Augmented), _ => (Hull::Battleship, Faction::Synthetic) };
                wear(g, hull, faction, Grade::B, Tech::T2);
                // Beside a station of their own people
                let owner = |s: usize| crate::galaxy::system(&g.galaxy.stars[s]).bodies.iter().position(|b| b.is_station() && b.faction == faction);
                if let Some((s, i)) = (0..g.galaxy.stars.len()).filter(|s| g.galaxy.stars[*s].stations > 0).find_map(|s| owner(s).map(|i| (s, i))) {
                    g.place(s, Some(i));
                    g.undock();
                }
            }
            "pulsar" | "magnetar" | "hole" | "noodle" | "super" => {
                wear(g, Hull::Sloop, Faction::Human, Grade::B, Tech::T1);
                let (n, far) = match name { "pulsar" => ("Vela Pulsar", 60.0), "magnetar" => ("SGR 1806-20", 60.0), "hole" => ("Gaia BH1", 14.0), "noodle" => ("Gaia BH1", 5.0), _ => ("Sagittarius A*", 9.0) };
                g.place(star(g, n), None);
                near(g, 0, far);
            }
            "invented" => {
                // A star without a name, with a world that settlers did name
                let i = g.galaxy.stars.iter().position(|s| s.made && s.stations > 0 && s.name.starts_with("HD")).unwrap_or(1);
                g.place(i, None);
            }
            "fleet" => {
                g.place(0, Some(gagarin(g)));
                g.undock();
                wear(g, Hull::Titan, Faction::Human, Grade::B, Tech::T1);
                g.ships.truncate(1);
                let at = g.me().pos;
                let mut x = 0.0;
                for (i, hull) in Hull::ALL.into_iter().enumerate().take(9) {
                    x += hull.length() as f64 * 0.7 + 25.0;
                    let mut s = Ship::new(800 + i as u32, Fit::stock(hull, Faction::ALL[i % 3], Grade::C, Tech::T1), Team::Trader, at + dvec2(x - 1500.0, 750.0), -1.57);
                    x += hull.length() as f64 * 0.7;
                    (s.name, s.ai.called) = (g.stranger(&s), true);
                    g.ships.push(s);
                }
            }
            _ => {}
        }
        *screen = match name {
            "title" => Screen::Title,
            "earthmap" => { let i = body(g, "Earth"); Screen::World(Box::new(WorldView::new(g, i).choose(2))) }
            "marsmap" => { let i = body(g, "Mars"); Screen::World(Box::new(WorldView::new(g, i).choose(2))) }
            "unknown" => { let i = g.nearest_world().0; Screen::World(Box::new(WorldView::new(g, i))) }
            "harbourmap" => Screen::System(SystemView::new(g).style(g, false, false)),
            "plan" | "stationplan" => Screen::Plan(PlanView::new(g)),
            "equipment" => Screen::Ship(ShipView::at(6)),
            "credits" => Screen::Credits,
            "computer" | "commander" | "crew" | "missions" | "radio" | "journal" => Screen::Ship(ShipView::at(["computer", "commander", "crew", "missions", "radio", "journal"].iter().position(|s| *s == name).unwrap_or(0))),
            "system" | "invented" => Screen::System(SystemView::new(g)),
            "real" => Screen::System(SystemView::new(g).style(g, false, true)),
            "list" => Screen::System(SystemView::new(g).style(g, true, false)),
            "map" => Screen::Galaxy(Box::new(Map::new(g).view(vec2(15.0, 45.0), 4.0))),
            "galaxy" => Screen::Galaxy(Box::new(Map::new(g).view(vec2(0.0, -60.0), 1.0))),
            "rosette" => {
                let at = g.galaxy.stars[star(g, "Rosette Nebula")].pos;
                Screen::Galaxy(Box::new(Map::new(g).view(at, 5.0)))
            }
            "bench" => Screen::Bench(Box::new(Bench::at(2))),
            "report" => Screen::Report(Bench::default().report((screen_width(), screen_height()), (1200.0, 540.0), Level::Low, "Adreno sample")),
            _ => Screen::Play,
        };
    }

    pub fn pilot(&self, input: &mut Input) {
        let name = self.name();
        input.ctrl.fire = name == "combat";
        if g_walks(name) {
            return;
        }
        input.ctrl.throttle = match name { "star" => 1.0, "orbit" | "pulsar" | "magnetar" | "hole" | "noodle" | "super" | "fleet" => 0.0, _ => 0.6 };
        if matches!(name, "walk" | "rover") {
            (input.ctrl.aim, input.push, input.steering) = (Some(0.6), 1.0, true);
        }
    }

    /// Saves the picture when everything is loaded. `true` at the end of the tour.
    pub fn shoot(&mut self, busy: bool, screen: &Screen) -> bool {
        if !self.quit || (busy && self.name() != "tunnel") || matches!(screen, Screen::Galaxy(m) if !m.ready) {
            return false;
        }
        let mut shot = get_screen_data();
        shot.bytes.chunks_exact_mut(4).for_each(|p| p[3] = 255);
        shot.export_png(&format!("{}/{:02}-{}.png", self.dir, self.step, self.name()));
        (self.step, self.wait, self.quit) = (self.step + 1, 0, false);
        // Nothing left that was asked for
        self.step == STEPS.len() || self.only.as_ref().is_some_and(|o| !STEPS[self.step..].iter().any(|s| o.split(',').any(|n| n == *s)))
    }
}
