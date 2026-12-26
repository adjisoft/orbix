//! Ships are put together like computers: a frame with slots, and modules that share power and computing. A module gets
//! better with its grade (E to SS, and U for finds that nobody understands) and its technology (T1 to T3).

use crate::kinds::{Faction, Grade, Hull, Tech};
use crate::rng::{derive, Rng};

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum Kind {
    Core, Reactor, Distributor, LifeSupport, Sensors, Jump, Fuel, Frame, Armor, Thrusters, Radiator, Shield, Cargo, Cabin, Repair,
    Beam, Cannon, Railgun, Missile, Plasma, Scanner, Drill, Clamp,
}
use Kind::*;

impl Kind {
    pub const ALL: [Kind; 23] = [Core, Reactor, Distributor, LifeSupport, Sensors, Jump, Fuel, Frame, Armor, Thrusters, Radiator, Shield, Cargo, Cabin, Repair, Beam, Cannon, Railgun, Missile, Plasma, Scanner, Drill, Clamp];
    pub const WEAPONS: [Kind; 5] = [Beam, Cannon, Railgun, Missile, Plasma];
    pub fn name(self) -> &'static str {
        ["Computer core", "Reactor", "Power distributor", "Life support", "Sensors", "Jump drive", "Fuel tank", "Hull frame", "Armor plating", "Thrusters", "Radiators", "Shield generator", "Cargo bay", "Crew quarters", "Repair unit",
         "Beam laser", "Cannon", "Railgun", "Missile rack", "Plasma projector", "Survey scanner", "Mining drill", "Salvage clamp"][self as usize]
    }
    pub fn icon(self) -> &'static str {
        ["mod_core", "mod_reactor", "mod_distributor", "mod_life_support", "mod_sensors", "mod_jump", "mod_fuel", "mod_hull", "mod_armor", "mod_thrusters", "mod_radiator", "mod_shield", "mod_cargo", "mod_cabin", "mod_repair",
         "mod_beam", "mod_cannon", "mod_railgun", "mod_missile", "mod_plasma", "mod_scanner", "mod_drill", "mod_clamp"][self as usize]
    }
    pub fn about(self) -> &'static str {
        match self {
            Core => "Gives computing power. Every smart module needs some of it, and aiming and turning get better.",
            Reactor => "Gives power. If the modules ask for more than it makes, all of them slow down.",
            Distributor => "Refills the capacitors of weapons, engines and shield.",
            LifeSupport => "Air, water and heat for the crew. Decides how long you can stay on a surface.",
            Sensors => "Range of the radar and of target locks.",
            Jump => "Distance of one jump between stars.",
            Fuel => "Fuel for engines and jumps.",
            Frame => "The structure itself. Gives hull strength.",
            Armor => "Heavy plates: more hull, less damage from every hit.",
            Thrusters => "Thrust and turning. A heavy ship needs strong ones.",
            Radiator => "Gets rid of heat from weapons, stars and air.",
            Shield => "A field that takes hits before the hull does.",
            Cargo => "Room for goods.",
            Cabin => "Bunks for officers and passengers. Every officer needs one.",
            Repair => "Drones that mend the hull during flight.",
            Beam => "Fast and precise. Good against shields.",
            Cannon => "Shells. Good against the hull.",
            Railgun => "One very fast slug, long pause. Goes through armor.",
            Missile => "Homes in on the locked target. Slow to reload.",
            Plasma => "Slow, hot and heavy. Heats the target.",
            Scanner => "Surveys planets from orbit and finds places worth a visit.",
            Drill => "Digs more ore out of mineral veins on the ground.",
            Clamp => "Picks up wreckage and lost cargo.",
        }
    }
    pub fn is_weapon(self) -> bool {
        Kind::WEAPONS.contains(&self)
    }
    pub fn is_external(self) -> bool {
        matches!(self, Frame | Armor | Thrusters | Radiator | Scanner | Drill | Clamp) || self.is_weapon()
    }
    /// Share of the reactor and of the computer that this module takes on a plain ship, in percent. Weapons, free slots and
    /// tools are shared out over their number.
    fn needs(self) -> (f32, f32) {
        match self {
            Core => (6.0, 0.0), Distributor => (4.0, 4.0), LifeSupport => (7.0, 6.0), Sensors => (6.0, 14.0), Jump => (9.0, 14.0), Thrusters => (17.0, 12.0), Radiator => (2.0, 1.0),
            Shield => (42.0, 24.0), Cabin => (6.0, 6.0), Repair => (12.0, 18.0), Beam => (26.0, 24.0), Cannon => (14.0, 22.0), Railgun => (32.0, 30.0), Missile => (8.0, 38.0), Plasma => (34.0, 20.0),
            Scanner => (6.0, 16.0), Drill => (9.0, 5.0), Clamp => (4.0, 6.0), Reactor | Fuel | Frame | Armor | Cargo => (0.0, 0.0),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Module { pub kind: Kind, pub grade: Grade, pub tech: Tech }

impl Module {
    pub fn new(kind: Kind, grade: Grade, tech: Tech) -> Module {
        Module { kind, grade, tech }
    }
    pub fn name(self) -> String {
        if self.grade == Grade::U { format!("Unidentified {}", self.kind.name().to_lowercase()) } else { self.kind.name().to_string() }
    }
    pub fn label(self) -> String {
        format!("{} {}", self.grade.name(), self.tech.name())
    }
    /// How much better it is than the plainest one.
    pub fn quality(self) -> f32 {
        let grade = [1.0, 1.10, 1.21, 1.33, 1.46, 1.62, 1.80, 2.15][self.grade as usize];
        grade * [1.0, 1.14, 1.30][self.tech as usize]
    }
    /// Better modules want more power and computing, but not as much more as they give.
    fn hunger(self) -> f32 {
        1.0 + (self.quality() - 1.0) * 0.55
    }
    /// Share of the mass of the ship. Newer technology is lighter.
    fn weight(self) -> f32 {
        let k = match self.kind { Frame => 0.40, Armor => 0.16, Reactor => 0.10, Thrusters => 0.08, Core => 0.02, Jump => 0.06, Radiator => 0.03, Distributor | Sensors | LifeSupport | Fuel => 0.02, Shield => 0.03, k if k.is_weapon() => 0.015, _ => 0.008 };
        k * [1.0, 0.92, 0.84][self.tech as usize]
    }
    pub fn price(self, hull: Hull) -> i64 {
        let part = match self.kind { Frame => 0.18, Reactor => 0.13, Core => 0.12, Jump => 0.12, Thrusters => 0.10, Armor => 0.08, Sensors | Distributor => 0.05, LifeSupport | Radiator => 0.04, Fuel => 0.02, Shield => 0.09, Cargo => 0.012, Cabin => 0.02, Repair => 0.06, k if k.is_weapon() => 0.12 / design(hull).mounts as f64, _ => 0.03 };
        let grade = [1.0, 1.6, 2.6, 4.2, 6.8, 13.0, 26.0, 60.0][self.grade as usize] * [1.0, 1.9, 3.8][self.tech as usize];
        ((design(hull).price as f64 * part * grade) / 10.0).round() as i64 * 10
    }
}

/// What the class of a ship decides. Numbers are for a ship full of E T1 modules.
pub struct Design {
    pub about: &'static str,
    /// Tonnes without modules, cargo and fuel being empty.
    pub mass: f32,
    pub hull: f32,
    pub shield: f32,
    pub speed: f32,
    pub accel: f32,
    pub turn: f32,
    pub range: f32,
    pub fuel: f32,
    /// Tonnes in one cargo bay.
    pub bay: u32,
    /// Free inner slots, weapon mounts, tool mounts.
    pub free: usize,
    pub mounts: usize,
    pub tools: usize,
    /// Damage of one plain hit and how far it reaches, metres.
    pub damage: f32,
    pub reach: f32,
    pub price: i64,
    /// Output of a plain reactor, megawatts, only for show.
    pub power: f32,
}

#[rustfmt::skip]
const DESIGNS: [Design; 10] = [
    Design { about: "Unmanned scout, flown by remote", mass: 5.0, hull: 45.0, shield: 25.0, speed: 380.0, accel: 170.0, turn: 3.4, range: 11.0, fuel: 1.2, bay: 1, free: 1, mounts: 1, tools: 1, damage: 2.4, reach: 900.0, price: 4_000, power: 4.0 },
    Design { about: "Fast and nimble, made to fight", mass: 24.0, hull: 90.0, shield: 75.0, speed: 340.0, accel: 150.0, turn: 3.0, range: 12.0, fuel: 4.0, bay: 2, free: 2, mounts: 2, tools: 1, damage: 5.6, reach: 1100.0, price: 32_000, power: 22.0 },
    Design { about: "Small all-round ship for a first captain", mass: 62.0, hull: 120.0, shield: 80.0, speed: 250.0, accel: 115.0, turn: 2.4, range: 14.0, fuel: 9.0, bay: 8, free: 3, mounts: 2, tools: 2, damage: 5.5, reach: 1100.0, price: 12_000, power: 30.0 },
    Design { about: "Slow hauler with an enormous hold", mass: 2_600.0, hull: 900.0, shield: 500.0, speed: 150.0, accel: 26.0, turn: 0.75, range: 16.0, fuel: 420.0, bay: 180, free: 8, mounts: 2, tools: 3, damage: 22.0, reach: 1700.0, price: 240_000, power: 260.0 },
    Design { about: "Patrol warship and long-range explorer", mass: 5_200.0, hull: 1_700.0, shield: 1_300.0, speed: 220.0, accel: 48.0, turn: 1.15, range: 19.0, fuel: 700.0, bay: 140, free: 4, mounts: 4, tools: 3, damage: 24.0, reach: 2200.0, price: 2_600_000, power: 700.0 },
    Design { about: "Fast heavy hitter of a war fleet", mass: 26_000.0, hull: 5_200.0, shield: 4_000.0, speed: 190.0, accel: 32.0, turn: 0.75, range: 18.0, fuel: 2_800.0, bay: 260, free: 5, mounts: 6, tools: 3, damage: 48.0, reach: 3200.0, price: 13_000_000, power: 2_600.0 },
    Design { about: "Leads squadrons and holds systems", mass: 120_000.0, hull: 17_000.0, shield: 14_000.0, speed: 160.0, accel: 20.0, turn: 0.48, range: 20.0, fuel: 11_000.0, bay: 800, free: 6, mounts: 8, tools: 3, damage: 110.0, reach: 4600.0, price: 62_000_000, power: 9_000.0 },
    Design { about: "A fortress with engines", mass: 850_000.0, hull: 64_000.0, shield: 52_000.0, speed: 125.0, accel: 12.0, turn: 0.27, range: 18.0, fuel: 70_000.0, bay: 3_000, free: 8, mounts: 10, tools: 4, damage: 320.0, reach: 7000.0, price: 340_000_000, power: 48_000.0 },
    Design { about: "Carries fleets, workshops and a small city", mass: 6_500_000.0, hull: 230_000.0, shield: 200_000.0, speed: 105.0, accel: 7.0, turn: 0.16, range: 22.0, fuel: 480_000.0, bay: 9_000, free: 10, mounts: 12, tools: 5, damage: 950.0, reach: 10_500.0, price: 1_900_000_000, power: 260_000.0 },
    Design { about: "The largest thing ever built to move", mass: 78_000_000.0, hull: 1_000_000.0, shield: 900_000.0, speed: 85.0, accel: 4.0, turn: 0.085, range: 26.0, fuel: 5_200_000.0, bay: 17_000, free: 12, mounts: 16, tools: 6, damage: 3_100.0, reach: 17_000.0, price: 14_000_000_000, power: 2_400_000.0 },
];

pub fn design(h: Hull) -> &'static Design {
    &DESIGNS[h as usize]
}

/// What a slot may hold.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Slot { Fixed(Kind), Free, Mount, Tool }

impl Slot {
    pub fn takes(self, k: Kind) -> bool {
        match self {
            Slot::Fixed(f) => f == k,
            Slot::Free => matches!(k, Shield | Cargo | Cabin | Repair | Fuel),
            Slot::Mount => k.is_weapon(),
            Slot::Tool => matches!(k, Scanner | Drill | Clamp),
        }
    }
    pub fn name(self) -> &'static str {
        match self { Slot::Fixed(k) => k.name(), Slot::Free => "Free bay", Slot::Mount => "Weapon mount", Slot::Tool => "Tool mount" }
    }
    pub fn is_external(self) -> bool {
        match self { Slot::Fixed(k) => k.is_external(), Slot::Free => false, _ => true }
    }
}

const FIXED: [Kind; 11] = [Core, Reactor, Distributor, LifeSupport, Sensors, Jump, Fuel, Frame, Armor, Thrusters, Radiator];

pub fn slots(h: Hull) -> impl Iterator<Item = Slot> {
    let d = design(h);
    FIXED.into_iter().map(Slot::Fixed).chain(std::iter::repeat_n(Slot::Free, d.free)).chain(std::iter::repeat_n(Slot::Mount, d.mounts)).chain(std::iter::repeat_n(Slot::Tool, d.tools))
}

/// One weapon as the flight rules need it.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Gun { pub kind: Kind, pub damage: f32, pub speed: f32, pub life: f32, pub reload: f32, pub energy: f32, pub heat: f32 }

/// Everything the flight rules need to know about a ship.
#[derive(Clone, Debug)]
pub struct Spec {
    pub hull: f32, pub shield: f32, pub shield_rate: f32, pub speed: f32, pub boost: f32, pub accel: f32, pub mass: f32, pub turn: f32, pub cargo: u32, pub fuel: f32, pub range: f32,
    /// For hits and for docking, metres.
    pub radius: f32, pub length: f32,
    /// Share of the damage that armour lets through.
    pub armor: f32,
    /// Refill of the capacitors and cooling, 1.0 on a plain ship.
    pub charge: f32, pub cooling: f32,
    pub radar: f32, pub mend: f32, pub bunks: usize, pub scan: f32, pub drill: f32, pub clamp: bool, pub air: f32,
    pub guns: Vec<Gun>,
    /// Power and computing: asked for and available, in percent of a plain ship.
    pub power: (f32, f32), pub compute: (f32, f32),
}

#[derive(Clone, PartialEq, Debug)]
pub struct Fit { pub hull: Hull, pub faction: Faction, pub slots: Vec<Option<Module>> }

impl Fit {
    /// A complete ship as the yard sells it, or as others fly it.
    pub fn stock(hull: Hull, faction: Faction, grade: Grade, tech: Tech) -> Fit {
        let m = |k| Some(Module::new(k, grade, tech));
        let mut bays = match hull {
            Hull::Drone => vec![Cargo], Hull::Fighter => vec![Shield, Cargo], Hull::Sloop => vec![Shield, Cargo, Cabin], Hull::Freighter => vec![Shield, Cabin, Cabin, Cargo, Cargo, Cargo, Cargo, Cargo],
            Hull::Frigate => vec![Shield, Cabin, Cabin, Cargo], Hull::Destroyer => vec![Shield, Shield, Cabin, Cabin, Cargo], _ => vec![Shield, Shield, Cabin, Cabin, Repair, Cargo, Cargo, Cabin],
        }.into_iter();
        // Each people trusts another weapon
        let mut guns = match faction { Faction::Human => [Cannon, Cannon, Beam, Missile], Faction::Augmented => [Beam, Beam, Plasma, Cannon], Faction::Synthetic => [Beam, Railgun, Beam, Railgun] }.into_iter().cycle();
        let mut tools = [Scanner, Drill, Clamp].into_iter();
        let slots = slots(hull).map(|s| match s {
            Slot::Fixed(LifeSupport) if hull == Hull::Drone => None,
            Slot::Fixed(k) => m(k),
            Slot::Free => m(bays.next().unwrap_or(Cargo)),
            Slot::Mount => m(guns.next().unwrap_or(Cannon)),
            Slot::Tool => tools.next().and_then(m),
        }).collect();
        Fit { hull, faction, slots }
    }
    /// The ship of a new pilot: a sloop with one empty tool mount.
    pub fn first(faction: Faction) -> Fit {
        Fit::stock(Hull::Sloop, faction, Grade::E, Tech::T1)
    }

    pub fn has(&self, k: Kind) -> bool {
        self.of(k).next().is_some()
    }
    pub fn of(&self, k: Kind) -> impl Iterator<Item = Module> + '_ {
        self.slots.iter().flatten().filter(move |m| m.kind == k).copied()
    }
    fn best(&self, k: Kind) -> f32 {
        self.of(k).map(Module::quality).fold(0.0, f32::max)
    }
    fn sum(&self, k: Kind) -> f32 {
        self.of(k).map(Module::quality).sum()
    }
    /// The grade shown for the whole ship: the mean of all modules.
    pub fn grade(&self) -> Grade {
        let v: Vec<usize> = self.slots.iter().flatten().filter(|m| m.kind != Cargo).map(|m| m.grade as usize).collect();
        Grade::ALL[(v.iter().sum::<usize>() as f32 / v.len().max(1) as f32).round() as usize]
    }
    pub fn tech(&self) -> Tech {
        let v: Vec<usize> = self.slots.iter().flatten().map(|m| m.tech as usize).collect();
        Tech::ALL[(v.iter().sum::<usize>() as f32 / v.len().max(1) as f32).round() as usize]
    }
    pub fn price(&self) -> i64 {
        design(self.hull).price / 5 + self.slots.iter().flatten().map(|m| m.price(self.hull)).sum::<i64>()
    }

    pub fn spec(&self) -> Spec {
        let d = design(self.hull);
        let count = |k: Kind| if k.is_weapon() { d.mounts } else { slots(self.hull).filter(|s| *s == Slot::Tool && s.takes(k)).count().max(1) } as f32;
        let share = |m: Module| if matches!(m.kind, Shield | Cabin | Repair) { 1.0 / (d.free as f32 * 0.6).max(1.0) } else { 1.0 / if FIXED.contains(&m.kind) { 1.0 } else { count(m.kind) } };
        let ask = |pick: fn((f32, f32)) -> f32| self.slots.iter().flatten().map(|m| pick(m.kind.needs()) * m.hunger() * share(*m)).sum::<f32>();
        let power = (ask(|n| n.0), 120.0 * self.best(Reactor));
        let compute = (ask(|n| n.1), 120.0 * self.best(Core));
        // Too little power or computing slows everything that uses it
        let strain = |v: (f32, f32)| if v.0 > v.1 { (v.1 / v.0).max(0.15) } else { 1.0 };
        let (volts, wits) = (strain(power), strain(compute));
        let weight: f32 = self.slots.iter().flatten().map(|m| m.weight()).sum();
        let mass = d.mass * (0.12 + weight).max(0.2);
        let push = self.best(Thrusters) * volts;
        let thrust = if self.has(Thrusters) { 0.25 + 0.75 * push } else { 0.05 };
        // The listed acceleration belongs to a plain ship; plates and extra modules cost some of it
        let usual = d.mass;
        let shields = self.sum(Shield);
        let guns = self.slots.iter().flatten().filter(|m| m.kind.is_weapon()).map(|m| {
            let (hit, speed, reload, energy, heat, far) = match m.kind {
                Beam => (0.62, 2400.0, 0.16, 1.5, 1.0, 0.9), Cannon => (1.15, 1050.0, 0.28, 1.9, 0.9, 1.0), Railgun => (5.2, 4200.0, 1.7, 9.0, 4.0, 1.7), Missile => (7.0, 520.0, 3.2, 6.0, 0.6, 2.2), _ => (3.6, 640.0, 0.95, 7.0, 5.0, 0.75),
            };
            // A share of energy and heat, so that sixteen guns drain the capacitor as fast as two
            let part = 2.0 / d.mounts as f32;
            Gun { kind: m.kind, damage: d.damage * hit * m.quality(), speed, life: d.reach * far / speed * m.quality().sqrt(), reload: reload * (1.0 + 0.15 * self.hull as usize as f32) / wits, energy: energy * part * (1.0 + 0.15 * self.hull as usize as f32), heat: heat * part }
        }).collect();
        Spec {
            hull: d.hull * (0.65 * self.best(Frame) + 0.35 * self.best(Armor)).max(0.2),
            armor: 1.0 / (1.0 + 0.16 * self.best(Armor)),
            shield: d.shield * if shields > 1.0 { 1.0 + (shields - 1.0) * 0.6 } else { shields },
            shield_rate: 0.018 * self.best(Distributor).max(0.3) * volts,
            speed: d.speed * (0.70 + 0.30 * push), boost: d.speed * (0.70 + 0.30 * push) * 1.45,
            accel: d.accel * thrust * usual / mass, mass,
            turn: d.turn * (0.5 + 0.35 * push + 0.15 * self.best(Core) * wits) * (usual / mass).sqrt(),
            cargo: self.of(Cargo).map(|m| (d.bay as f32 * (0.7 + 0.3 * m.quality())).round() as u32).sum(),
            fuel: d.fuel * (0.6 + 0.4 * self.sum(Fuel)).max(0.3),
            range: if self.has(Jump) { d.range * (0.55 + 0.45 * self.best(Jump)) * volts } else { 0.0 },
            radius: self.hull.length() * 0.33, length: self.hull.length(),
            charge: self.best(Distributor).max(0.3) * volts, cooling: self.best(Radiator).max(0.3),
            radar: 9_000.0 * self.best(Sensors).max(0.3) * wits * (1.0 + self.hull as usize as f32 * 0.35), mend: self.sum(Repair) * 0.0012 * volts,
            bunks: match self.hull { Hull::Drone => 0, _ => self.of(Cabin).map(|m| 1 + (m.quality() * 1.4) as usize).sum() },
            scan: self.best(Scanner) * wits, drill: self.sum(Drill) * volts, clamp: self.has(Clamp), air: if self.has(LifeSupport) { 420.0 * self.best(LifeSupport) } else { 60.0 },
            guns, power, compute,
        }
    }
    /// Why the ship may not leave the dock.
    pub fn fault(&self) -> Option<&'static str> {
        [(Core, "No computer core"), (Reactor, "No reactor"), (Thrusters, "No thrusters"), (Fuel, "No fuel tank"), (Frame, "No hull frame")].into_iter().find(|(k, _)| !self.has(*k)).map(|f| f.1)
            .or((self.hull != Hull::Drone && !self.has(LifeSupport)).then_some("No life support"))
    }

    pub fn encode(&self) -> String {
        let m: Vec<String> = self.slots.iter().map(|m| m.map_or("-".into(), pack)).collect();
        format!("{}:{}:{}", self.hull as usize, self.faction as usize, m.join(","))
    }
    pub fn decode(s: &str) -> Option<Fit> {
        let mut p = s.split(':');
        let hull = *Hull::ALL.get(p.next()?.parse::<usize>().ok()?)?;
        let faction = *Faction::ALL.get(p.next()?.parse::<usize>().ok()?)?;
        let list: Vec<&str> = p.next()?.split(',').collect();
        let want: Vec<Slot> = slots(hull).collect();
        if list.len() != want.len() || p.next().is_some() {
            return None;
        }
        let slots = list.iter().zip(want).map(|(t, s)| if *t == "-" { Some(None) } else { unpack(t).filter(|m| s.takes(m.kind)).map(Some) }).collect::<Option<_>>()?;
        Some(Fit { hull, faction, slots })
    }
}

/// A module as three numbers joined by dots.
pub fn pack(m: Module) -> String {
    format!("{}.{}.{}", m.kind as usize, m.grade as usize, m.tech as usize)
}
pub fn unpack(s: &str) -> Option<Module> {
    let v: Vec<usize> = s.split('.').map(|n| n.parse().ok()).collect::<Option<_>>()?;
    let [k, g, t] = v[..] else { return None };
    Some(Module::new(*Kind::ALL.get(k)?, *Grade::ALL.get(g)?, *Tech::ALL.get(t)?))
}

/// Modules on sale at a station today. `level` 0 to 3 says how advanced the place is.
pub fn offers(seed: u64, day: u64, level: usize) -> Vec<Module> {
    let mut v = vec![];
    for (i, kind) in Kind::ALL.into_iter().enumerate() {
        let mut r = Rng(derive(derive(seed, day), i as u64));
        // Plain spare parts are everywhere
        v.push(Module::new(kind, Grade::ALL[r.below(2)], Tech::T1));
        for _ in 0..1 + level {
            if r.chance(0.55) {
                let grade = (r.below(3) + level + usize::from(r.chance(0.15))).min(if level >= 3 { 6 } else { 5 });
                let tech = (r.below(2 + usize::from(level > 1)) + usize::from(level > 2 && r.chance(0.4))).min(2);
                v.push(Module::new(kind, Grade::ALL[grade], Tech::ALL[tech]));
            }
        }
    }
    v.sort_by_key(|m| (m.kind, m.grade, m.tech));
    v.dedup();
    v
}

/// The ship that another pilot flies here. Danger brings better equipment.
pub fn wild(hull: Hull, faction: Faction, danger: u8, r: &mut Rng) -> Fit {
    let grade = (danger as usize + r.below(3)).min(6);
    let tech = usize::from(r.chance(0.2 + 0.15 * danger as f32)) + usize::from(r.chance(0.08 * danger as f32));
    Fit::stock(hull, faction, Grade::ALL[grade], Tech::ALL[tech])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_stock_ship_works() {
        for h in Hull::ALL {
            for f in Faction::ALL {
                for g in Grade::ALL {
                    let fit = Fit::stock(h, f, g, Tech::T2);
                    let s = fit.spec();
                    assert!(fit.fault().is_none() && s.accel > 0.0 && s.range > 8.0 && s.range <= 60.0 && s.cargo > 0 && !s.guns.is_empty(), "{h:?} {f:?} {g:?} {s:?}");
                    assert!(s.power.0 <= s.power.1 && s.compute.0 <= s.compute.1, "{h:?} {f:?} {g:?}: power {:?} compute {:?}", s.power, s.compute);
                    assert_eq!(Fit::decode(&fit.encode()), Some(fit));
                }
            }
        }
    }
    #[test]
    fn better_parts_are_better_and_dearer() {
        for k in Kind::ALL {
            for t in Tech::ALL {
                for g in Grade::ALL.windows(2) {
                    let (a, b) = (Module::new(k, g[0], t), Module::new(k, g[1], t));
                    assert!(b.quality() > a.quality() && b.price(Hull::Sloop) > a.price(Hull::Sloop));
                }
            }
        }
    }
    #[test]
    fn a_hungry_ship_slows_down() {
        let plain = Fit::first(Faction::Human);
        let mut greedy = plain.clone();
        for m in greedy.slots.iter_mut().flatten().filter(|m| m.kind != Reactor) {
            (m.grade, m.tech) = (Grade::SS, Tech::T3);
        }
        let s = greedy.spec();
        assert!(s.power.0 > s.power.1, "{:?}", s.power);
        let mut fed = greedy.clone();
        fed.slots.iter_mut().flatten().filter(|m| m.kind == Reactor).for_each(|m| (m.grade, m.tech) = (Grade::SS, Tech::T3));
        assert!(fed.spec().accel > s.accel * 1.05);
        for bad in ["", "2:0", "2:0:1.0.0", "99:0:-", &plain.encode().replace("0.0.0", "15.0.0")] {
            assert_eq!(Fit::decode(bad), None);
        }
    }
    #[test]
    fn shops_sell_everything_but_the_unknown() {
        for level in 0..4 {
            let v = offers(7, 3, level);
            assert!(Kind::ALL.iter().all(|k| v.iter().any(|m| m.kind == *k)) && v.iter().all(|m| m.grade != Grade::U));
        }
        assert!(offers(7, 3, 3).iter().any(|m| m.grade >= Grade::S) && offers(7, 3, 0) != offers(8, 3, 0));
    }
}
