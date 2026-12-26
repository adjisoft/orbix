//! Work for the pilot: the board of a station, progress of accepted missions, and standing with the three factions.
//! Pure rules: the game reports what happens, a mission answers when it is done or lost.

use crate::economy::{role, Legal, Trade, GOODS};
use crate::kinds::{Faction, Hull};
use crate::rng::{derive, Rng};

// --- Standing ---

/// What each faction thinks of the pilot, -100 to 100, in the order of `Faction::ALL`.
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub struct Standing(pub [i32; 3]);

impl Standing {
    /// Below this no station of the faction opens its dock.
    pub const REFUSED: i32 = -50;
    /// From here on restricted goods may be traded.
    pub const PERMIT: i32 = 10;
    /// From here on a faction shows its unidentified finds.
    pub const TRUST: i32 = 20;

    pub fn of(&self, f: Faction) -> i32 {
        self.0[f as usize].clamp(-100, 100)
    }
    pub fn rank(&self, f: Faction) -> &'static str {
        match self.of(f) {
            ..=-75 => "Enemy",
            -74..=-50 => "Outlaw",
            -49..=-20 => "Unwelcome",
            -19..=-6 => "Suspect",
            -5..=9 => "Stranger",
            10..=24 => "Known",
            25..=44 => "Partner",
            45..=64 => "Trusted",
            65..=84 => "Friend",
            _ => "Honoured",
        }
    }
    /// For `Market::favour` and docking fees: 1.12 for an enemy, 0.975 for a friend.
    pub fn price(&self, f: Faction) -> f64 {
        let s = self.of(f) as f64 / 100.0;
        1.0 - if s < 0.0 { 0.12 * s } else { 0.025 * s }
    }
    pub fn docks(&self, f: Faction) -> bool {
        self.of(f) >= Self::REFUSED
    }
    /// Whether stations trade a good of this legal class openly with the pilot.
    pub fn permits(&self, f: Faction, law: Legal) -> bool {
        law == Legal::Legal || law == Legal::Restricted && self.of(f) >= Self::PERMIT
    }
    /// Better known pilots are paid better.
    fn pay(&self, f: Faction) -> f64 {
        1.0 + 0.003 * self.of(f).max(0) as f64
    }

    /// Helping one side costs a little with its rival, hurting it pleases the rival a little.
    /// Concord and Axiom are rivals; the Covenant stands between them and loses less.
    pub fn change(&mut self, f: Faction, by: i32) {
        let by = by.clamp(-200, 200);
        let own = self.of(f);
        self.0[f as usize] = (own + by).clamp(-100, 100);
        for other in Faction::ALL.into_iter().filter(|o| *o != f) {
            let share = if f == Faction::Augmented || other == Faction::Augmented { 10 } else { 4 };
            let share = if by < 0 { share * 2 } else { share };
            self.0[other as usize] = (self.of(other) - by / share).clamp(-100, 100);
        }
    }

    /// Time heals: call it with the clock before and after. Crimes fade by 2 per hour, fame above 20 by 1 in two hours.
    pub fn drift(&mut self, from: f64, to: f64) {
        let steps = |hours: f64| ((to.clamp(0.0, 1e12) / 3600.0 / hours).floor() - (from.clamp(0.0, 1e12) / 3600.0 / hours).floor()).clamp(0.0, 200.0) as i32;
        let (heal, fade) = (steps(0.5), steps(2.0));
        for s in &mut self.0 {
            *s = if *s < 0 { (*s + heal).min(0) } else if *s > 20 { (*s - fade).max(20) } else { *s };
        }
    }

    pub fn encode(&self) -> String {
        format!("{},{},{}", self.0[0], self.0[1], self.0[2])
    }
    pub fn decode(s: &str) -> Option<Standing> {
        let v: Vec<i32> = s.split(',').map(|n| n.trim().parse().ok().filter(|n| (-100..=100).contains(n))).collect::<Option<_>>()?;
        Some(Standing(v.try_into().ok()?))
    }
}

// --- Missions ---

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Kind { Deliver, Courier, Passenger, Bounty, Escort, Survey, Sample, Salvage, Smuggle, Patrol, Rescue, Relic }

impl Kind {
    pub const ALL: [Kind; 12] = [Kind::Deliver, Kind::Courier, Kind::Passenger, Kind::Bounty, Kind::Escort, Kind::Survey, Kind::Sample, Kind::Salvage, Kind::Smuggle, Kind::Patrol, Kind::Rescue, Kind::Relic];
    pub fn name(self) -> &'static str {
        ["Delivery", "Courier", "Passengers", "Bounty", "Escort", "Survey", "Sample", "Salvage", "Smuggling", "Patrol", "Rescue", "Unidentified"][self as usize]
    }
    /// How often a kind of ship is asked: small ships, freighters, warships, giants.
    fn weight(self, hull: Hull) -> f32 {
        let column = match hull { Hull::Drone | Hull::Fighter | Hull::Sloop => 0, Hull::Freighter => 1, Hull::Frigate | Hull::Destroyer | Hull::Cruiser => 2, _ => 3 };
        [[4, 8, 2, 8], [6, 4, 3, 2], [4, 4, 2, 4], [5, 1, 8, 4], [3, 1, 7, 6], [4, 2, 2, 1], [3, 2, 1, 1], [3, 4, 3, 3], [2, 2, 1, 0], [3, 0, 8, 8], [3, 2, 3, 2], [1, 1, 1, 1]][self as usize][column] as f32
    }
    fn givers(self) -> &'static [&'static str] {
        match self {
            Kind::Deliver => &["Quartermaster", "Dock master", "Supply officer"],
            Kind::Courier => &["Clerk", "Trader", "Engineer"],
            Kind::Passenger => &["Travel agent", "Diplomat", "Dock master"],
            Kind::Bounty => &["Police officer", "Trader", "Bounty clerk"],
            Kind::Escort => &["Captain", "Trader", "Convoy leader"],
            Kind::Survey => &["Scientist", "Cartographer", "Prospector"],
            Kind::Sample => &["Scientist", "Medic", "Prospector"],
            Kind::Salvage => &["Salvage broker", "Engineer", "Insurer"],
            Kind::Smuggle => &["Smuggler", "Stranger", "Broker"],
            Kind::Patrol => &["Fleet officer", "Police officer", "Lane warden"],
            Kind::Rescue => &["Medic", "Rescue officer", "Captain"],
            Kind::Relic => &["Scientist", "Archivist", "Fleet officer"],
        }
    }
}

/// A system, and a station in it unless the whole system is meant.
#[derive(Clone, PartialEq, Eq, Default, Debug)]
pub struct Place { pub system: usize, pub name: String, pub station: String }

/// Things that a pilot picks up for a mission.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Find { Sample, Salvage, Survivor, Relic }

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Goal {
    /// The pilot buys the goods; the game removes them on arrival, see `Done::take`.
    Supply { good: usize, units: u32, to: Place },
    /// Sealed cargo that fills the hold and cannot be sold. `secret`: a police scan ends the mission.
    Carry { tonnes: u32, secret: bool, to: Place },
    Ferry { people: u32, to: Place },
    /// The game places a pirate with this name in the system.
    Hunt { target: String, hull: Hull, at: Place },
    /// The game lets this ship fly along; it must live until the pilot docks.
    Guard { ship: String, hull: Hull, to: Place },
    /// Different planets or moons.
    Scan { worlds: u32, at: Place },
    /// One unit takes one tonne (a survivor: one cabin or one tonne).
    Fetch { what: Find, units: u32, at: Place, to: Place },
    Clear { kills: u32, at: Place },
}

impl Goal {
    fn places(&mut self) -> Vec<&mut Place> {
        match self {
            Goal::Supply { to, .. } | Goal::Carry { to, .. } | Goal::Ferry { to, .. } | Goal::Guard { to, .. } => vec![to],
            Goal::Hunt { at, .. } | Goal::Scan { at, .. } | Goal::Clear { at, .. } => vec![at],
            Goal::Fetch { at, to, .. } => vec![at, to],
        }
    }
}

#[derive(Clone, PartialEq, Debug)]
pub struct Mission {
    /// The same offer always has the same number: hide offers that are taken or finished.
    pub id: u64,
    pub kind: Kind,
    pub giver: (&'static str, Faction),
    pub title: String,
    pub text: String,
    pub goal: Goal,
    pub reward: i64,
    /// Standing gained with the giver's faction.
    pub standing: i32,
    /// Clock in seconds.
    pub deadline: f64,
    /// 0 to 4.
    pub risk: u8,
}

/// The station that shows the board.
#[derive(Clone, Copy, Debug)]
pub struct Desk<'a> {
    pub seed: u64,
    pub system: usize,
    pub name: &'a str,
    pub station: &'a str,
    pub faction: Faction,
    pub trade: Trade,
    pub population: f64,
    pub danger: u8,
}

/// A system in reach. The own system belongs in the list too, with `ly` 0.
#[derive(Clone, Copy, Debug)]
pub struct Near<'a> {
    pub system: usize,
    pub name: &'a str,
    pub ly: f32,
    pub danger: u8,
    pub stations: &'a [String],
    /// Planets and moons, for surveys.
    pub worlds: u32,
    /// Those with ground to land on, for samples.
    pub ground: u32,
}

/// What the pilot flies.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Craft { pub hull: Hull, pub hold: u32, pub cabins: u32 }

impl Craft {
    pub fn typical(hull: Hull) -> Craft {
        let i = hull as usize;
        Craft { hull, hold: [0, 2, 8, 1_000, 40, 100, 300, 2_000, 20_000, 200_000][i], cabins: [0, 0, 2, 6, 8, 16, 30, 60, 200, 1_000][i] }
    }
}

/// How long a board stays the same, seconds.
pub const WINDOW: f64 = 2_400.0;

/// Number of the board's window, and the clock at which it ends. Stations change their boards at different moments.
fn window(seed: u64, clock: f64) -> (u64, f64) {
    let clock = if clock.is_finite() { clock.clamp(0.0, 1e12) } else { 0.0 };
    let shift = (derive(seed, 0xB0A2D) % WINDOW as u64) as f64;
    let w = ((clock + shift) / WINDOW).floor();
    (w as u64, (w + 1.0) * WINDOW - shift)
}

/// Four to eight offers that this ship and this pilot can do.
pub fn board(desk: &Desk, clock: f64, nearby: &[Near], standing: &Standing, craft: &Craft) -> Vec<Mission> {
    let (w, end) = window(desk.seed, clock);
    let seed = derive(derive(desk.seed, 0x0FFE_2), w);
    let many = 4 + (derive(seed, 99) % 5) as usize;
    let mut out: Vec<Mission> = vec![];
    for slot in 0..48 {
        if out.len() >= many {
            break;
        }
        let mut r = Rng(derive(seed, slot));
        // When nothing else fits, there is always a pirate nearby
        let kind = if slot >= 40 { Kind::Bounty } else { pick(&mut r, desk, standing, craft) };
        let Some(m) = offer(&mut r, kind, desk, end, nearby, standing, craft) else { continue };
        let same = out.iter().filter(|o| o.kind == kind).count();
        if slot >= 40 || same < 2 && !out.iter().any(|o| o.kind == kind && o.goal == m.goal || o.title == m.title) {
            out.push(Mission { id: derive(seed, slot), ..m });
        }
    }
    out
}

fn pick(r: &mut Rng, desk: &Desk, standing: &Standing, craft: &Craft) -> Kind {
    let known = standing.of(desk.faction);
    let weights = Kind::ALL.map(|k| {
        let trade = match (desk.trade, k) {
            (Trade::Military, Kind::Bounty | Kind::Patrol | Kind::Escort) => 2.0,
            (Trade::Research, Kind::Survey | Kind::Sample | Kind::Relic) => 2.2,
            (Trade::Tourism, Kind::Passenger) => 2.5,
            (Trade::Mining | Trade::Industry, Kind::Salvage | Kind::Courier) => 1.4,
            (Trade::Colony, Kind::Deliver | Kind::Rescue) => 1.6,
            _ => 1.0,
        };
        let trust = match k {
            Kind::Relic if known < Standing::TRUST => 0.0,
            // Nobody hands a convoy to a suspect
            Kind::Escort | Kind::Patrol if known < -5 => 0.0,
            Kind::Smuggle => (0.3 + 0.5 * desk.danger as f32) * if known < 0 { 1.6 } else { 1.0 },
            Kind::Bounty | Kind::Patrol | Kind::Escort => 0.5 + 0.3 * desk.danger as f32,
            _ => 1.0,
        };
        k.weight(craft.hull) * trade * trust
    });
    let mut at = r.unit() * weights.iter().sum::<f32>();
    for (k, w) in Kind::ALL.into_iter().zip(weights) {
        if at < w {
            return k;
        }
        at -= w;
    }
    Kind::Deliver
}

const PIRATES: ([&str; 20], [&str; 20]) = (
    ["Black", "Red", "Hollow", "Silent", "Broken", "Cold", "Rusty", "Crooked", "Last", "Bitter", "Grey", "Burning", "Lame", "Hungry", "Pale", "Iron", "Blind", "Ragged", "Sour", "Quick"],
    ["Lantern", "Jackal", "Anvil", "Widow", "Needle", "Crow", "Harpoon", "Debt", "Molar", "Viper", "Gallows", "Ember", "Hook", "Magpie", "Verdict", "Thorn", "Wolf", "Razor", "Shark", "Comet"],
);
const HAULERS: ([&str; 16], [&str; 16]) = (
    ["Patient", "Northern", "Honest", "Bright", "Steady", "Second", "Golden", "Distant", "Early", "Quiet", "Green", "Lucky", "Faithful", "Long", "Blue", "Silver"],
    ["Harvest", "Meridian", "Bargain", "Daughter", "Horizon", "Promise", "Orchard", "Voyage", "Bridge", "Morning", "Caravan", "Compass", "River", "Ledger", "Beacon", "Gannet"],
);

/// Pay for size: nobody hires a battleship for the price of a fighter.
fn grand(hull: Hull) -> f64 {
    [0.6, 1.0, 1.2, 5.0, 6.0, 14.0, 35.0, 100.0, 300.0, 1_200.0][hull as usize]
}

/// Prices on a board are round numbers.
fn round(v: f64) -> i64 {
    let step = 10f64.powf((v.max(100.0).log10() - 1.7).floor()).max(10.0);
    ((v / step).round() * step).max(100.0) as i64
}

fn plural(n: u32, one: &str, many: &str) -> String {
    if n == 1 { format!("1 {one}") } else { format!("{n} {many}") }
}

fn offer(r: &mut Rng, kind: Kind, desk: &Desk, end: f64, nearby: &[Near], standing: &Standing, craft: &Craft) -> Option<Mission> {
    let own = Near { system: desk.system, name: desk.name, ly: 0.0, danger: desk.danger, stations: &[], worlds: 0, ground: 0 };
    let home = Place { system: desk.system, name: desk.name.into(), station: desk.station.into() };
    let choose = |r: &mut Rng, ok: &dyn Fn(&Near) -> bool| -> Option<Near> {
        let v: Vec<&Near> = nearby.iter().filter(|n| n.ly.is_finite() && n.ly >= 0.0 && ok(n)).collect();
        if v.is_empty() { None } else { Some(*v[r.below(v.len())]) }
    };
    let whole = |n: &Near| Place { system: n.system, name: n.name.into(), station: String::new() };
    // Another station than this one, by preference in another system
    let port = |r: &mut Rng| -> Option<(Near, Place)> {
        let other = |n: &Near, s: &str| n.system != desk.system || s != desk.station;
        let has = |n: &Near| n.stations.iter().any(|s| other(n, s));
        let n = if r.chance(0.75) { choose(r, &|n| n.system != desk.system && has(n)) } else { None }.or_else(|| choose(r, &has))?;
        let v: Vec<&String> = n.stations.iter().filter(|s| other(&n, s)).collect();
        let station = v[r.below(v.len())].clone();
        Some((n, Place { station, ..whole(&n) }))
    };
    let (hull, big) = (craft.hull, grand(craft.hull));
    let mut names = |l: &[&str], k: &[&str]| format!("{} {}", l[r.below(l.len())], k[r.below(k.len())]);
    let (pirate, hauler) = (names(&PIRATES.0, &PIRATES.1), names(&HAULERS.0, &HAULERS.1));
    // `n` is the amount in words, `x` a name, `legs` how often the way is flown
    let n: String;
    let (mut x, mut legs) = (String::new(), 1.0);
    let trip = |n: &Near| (230.0 + 20.0 * n.ly as f64) * (1.0 + 0.25 * n.danger.min(3) as f64);
    let (near, goal, pay, risk, gain) = match kind {
        Kind::Deliver => {
            // The whole order is worth about what this ship can carry of cheap goods, and no more than the station can use
            let budget = (180.0 * craft.hold as f64).min(400_000.0 * (desk.population.clamp(1e2, 1e12) / 1e6).powf(0.47)) * r.range(0.5, 1.0) as f64;
            let goods: Vec<usize> = (0..GOODS.len()).filter(|g| role(desk.trade, desk.faction, *g).wanted() && standing.permits(desk.faction, GOODS[*g].legal[desk.faction as usize]) && GOODS[*g].base <= budget).collect();
            if goods.is_empty() {
                return None;
            }
            let good = goods[r.below(goods.len())];
            let units = ((budget / GOODS[good].base) as u32).clamp(1, craft.hold / GOODS[good].bulk.max(1));
            let units = if units > 50 { units / 10 * 10 } else { units };
            let value = units as f64 * GOODS[good].base;
            (x, legs) = (GOODS[good].name.to_lowercase(), 3.0);
            n = format!("{units} t of {x}");
            (own, Goal::Supply { good, units, to: home.clone() }, value * (1.0 + 0.4 * (value / 1000.0).max(0.2).powf(-0.2)) + 250.0, desk.danger.min(3) / 2, 2)
        }
        Kind::Courier | Kind::Smuggle => {
            let secret = kind == Kind::Smuggle;
            let (near, to) = port(r)?;
            if craft.hold == 0 {
                return None;
            }
            let tonnes = ((craft.hold as f32 * r.range(0.1, 0.5)) as u32).clamp(1, 2_000);
            n = format!("{tonnes} t");
            let pay = trip(&near) * if secret { 2.4 } else { 1.2 } * big;
            (near, Goal::Carry { tonnes, secret, to }, pay, if secret { 2 + near.danger.min(2) } else { near.danger.min(3) / 2 }, if secret { 0 } else { 2 })
        }
        Kind::Passenger => {
            let (near, to) = port(r)?;
            if craft.cabins == 0 {
                return None;
            }
            let people = ((craft.cabins as f32 * r.range(0.3, 1.0)) as u32).max(1);
            n = plural(people, "passenger", "passengers");
            (near, Goal::Ferry { people, to }, trip(&near) * (0.8 + 0.4 * (people as f64).powf(0.9)), near.danger.min(3) / 2, 2)
        }
        Kind::Bounty => {
            let near = choose(r, &|n| n.danger > 0).unwrap_or(own);
            // A pirate of about the pilot's own size
            const FIGHTERS: [Hull; 6] = [Hull::Fighter, Hull::Sloop, Hull::Frigate, Hull::Destroyer, Hull::Cruiser, Hull::Battleship];
            let top = FIGHTERS.iter().rposition(|h| *h <= hull && hull != Hull::Freighter).unwrap_or(0);
            let i = (top + r.below(2)).saturating_sub(r.below(2)).min(FIGHTERS.len() - 1).min(if hull <= Hull::Sloop { top } else { top + 1 });
            (x, n) = (pirate, FIGHTERS[i].name().to_lowercase());
            let pay = (700.0 + 14.0 * near.ly as f64) * (1.0 + 0.4 * near.danger.min(3) as f64) * big * if i > top { 1.5 } else { 1.0 };
            (near, Goal::Hunt { target: x.clone(), hull: FIGHTERS[i], at: whole(&near) }, pay, (1 + near.danger.min(3) / 2 + (i > top) as u8).min(4), 3)
        }
        Kind::Escort => {
            let (near, to) = port(r)?;
            let ship = if hull >= Hull::Battleship { Hull::Capital } else if r.chance(0.7) { Hull::Freighter } else { Hull::Sloop };
            (x, n) = (hauler, ship.name().to_lowercase());
            (near, Goal::Guard { ship: x.clone(), hull: ship, to }, (400.0 + trip(&near)) * 1.4 * big, (1 + near.danger).min(4), 3)
        }
        Kind::Survey => {
            let near = choose(r, &|n| n.worlds > 0)?;
            let worlds = (1 + r.below(4) as u32).min(near.worlds);
            n = plural(worlds, "world", "worlds");
            (near, Goal::Scan { worlds, at: whole(&near) }, (250.0 + trip(&near) * 0.9) * (worlds as f64).powf(0.6) * big.sqrt(), near.danger.min(3) / 2, 2)
        }
        Kind::Sample | Kind::Salvage | Kind::Rescue | Kind::Relic => {
            let ground = matches!(kind, Kind::Sample | Kind::Relic);
            let near = choose(r, &|n| !ground || n.ground > 0)?;
            let cabins = craft.cabins.max(craft.hold);
            let (what, most, space, pay, gain) = match kind {
                Kind::Sample => (Find::Sample, 3, craft.hold, 450.0, 2),
                Kind::Salvage => (Find::Salvage, 4, craft.hold, 550.0, 2),
                Kind::Rescue => (Find::Survivor, 3, cabins, 700.0, 4),
                _ => (Find::Relic, 1, craft.hold, 6_000.0, 6),
            };
            if space == 0 {
                return None;
            }
            let units = (1 + r.below(most) as u32).min(space);
            legs = 2.0;
            n = match kind {
                Kind::Sample => plural(units, "sample", "samples"),
                Kind::Salvage => plural(units, "crate", "crates"),
                _ => plural(units, "survivor", "survivors"),
            };
            x = r.pick(&["ice", "soil", "rock", "dust", "sediment"]).into();
            let risk = near.danger.min(3) / 2 + matches!(kind, Kind::Salvage | Kind::Rescue) as u8 + 2 * (kind == Kind::Relic) as u8;
            (near, Goal::Fetch { what, units, at: whole(&near), to: home.clone() }, (pay + trip(&near) * 1.3) * (units as f64).powf(0.5) * big.powf(0.45), risk, gain)
        }
        Kind::Patrol => {
            let near = choose(r, &|n| n.danger > 0)?;
            let kills = 2 + r.below(if hull <= Hull::Sloop { 2 } else { 2 + near.danger.min(3) as usize }) as u32;
            n = plural(kills, "pirate", "pirates");
            (near, Goal::Clear { kills, at: whole(&near) }, (kills as f64 * 420.0 + trip(&near) * 0.6) * big, (1 + near.danger).min(4), 3)
        }
    };
    let work = match &goal { Goal::Scan { worlds, .. } => *worlds, Goal::Fetch { units, .. } => *units, Goal::Clear { kills, .. } => *kills, _ => 1 };
    let time = 1_800.0 + legs * (300.0 + 22.0 * near.ly as f64) + 240.0 * work as f64;
    let place = match &goal {
        Goal::Supply { to, .. } | Goal::Carry { to, .. } | Goal::Ferry { to, .. } | Goal::Guard { to, .. } | Goal::Fetch { to, .. } => to,
        _ => &home,
    };
    let (title, text) = tell(r, kind, desk, near.name, place, &n, &x);
    let pay = pay * standing.pay(desk.faction) * r.range(0.92, 1.1) as f64;
    Some(Mission { id: 0, kind, giver: (r.pick(kind.givers()), desk.faction), title, text, goal, reward: round(pay), standing: gain, deadline: (end + time).round(), risk })
}

// --- Words ---

/// Titles, reasons, orders and details of one kind. {s} system, {p} station, {n} amount, {x} name of a ship or a good.
struct Words { titles: &'static [&'static str], why: &'static [&'static str], what: &'static [&'static str], more: &'static [&'static str] }

fn words(kind: Kind) -> Words {
    match kind {
        Kind::Deliver => Words {
            titles: &["Wanted: {n}", "Short of {x}", "Bring {x} to {p}", "Buying {x}", "Order for {n}"],
            why: &["Our stock of {x} will not last the week.", "A supplier has broken its contract.", "The last freighter never arrived.", "New arrivals have doubled our use of {x}.", "A leak in the store cost us our reserve of {x}.", "Two shipments in a row came too late.", "An inspection found half our {x} spoiled."],
            what: &["Buy {n} and bring it to {p}.", "Bring {n} to {p}. Where you buy it is up to you.", "We pay a fixed price for {n}, delivered to {p}."],
            more: &["The pay covers the goods and the trip.", "Half an order does not help us.", "We pay as soon as you dock.", "The dock crew will unload it for you."],
        },
        Kind::Courier => Words {
            titles: &["Sealed cargo to {p}", "Courier to {s}", "Crates for {p}", "Express cargo to {s}", "Parcels for {p}"],
            why: &["The regular mail ship is in repair.", "A stopped reactor waits for these spare parts.", "A court wants the original records, not copies.", "A family is moving and sends its things ahead.", "Our laboratory has finished a batch of test kits.", "A design office wants its prototypes back.", "A clinic is waiting for new instruments."],
            what: &["Carry {n} of sealed cargo to {p}.", "Take sealed crates, {n} in all, to {p}.", "Bring this load of {n} to {p}."],
            more: &["The seals must be whole on arrival.", "The crates stay in your hold until then.", "Someone will wait for you at the dock.", "Do not open the crates."],
        },
        Kind::Passenger => Words {
            titles: &["{n} to {p}", "Passage to {s}", "Cabins to {p} wanted", "Travellers for {s}"],
            why: &["The liner has cancelled its stop here.", "A work crew starts its new shift soon.", "A family wants to be there for a wedding.", "A team of doctors is expected.", "Students are on their way to a new school.", "Witnesses have to appear in court.", "Settlers have sold everything and want to leave."],
            what: &["Take {n} to {p}.", "Bring {n} safely to {p}.", "{n} would like to travel to {p}."],
            more: &["They carry hand luggage only.", "They ask for a calm flight.", "Each of them needs a cabin place.", "They are ready to board."],
        },
        Kind::Bounty => Words {
            titles: &["Bounty: {x}", "Stop the {x}", "Wanted: the {x}", "The {x} must go"],
            why: &["Three haulers were robbed this month.", "A mail ship was shot down without warning.", "One raider makes the whole lane unsafe.", "Insurers have put a price on a pirate.", "A captain lost his ship and wants justice.", "A raider ignores every order to stop.", "A patrol was ambushed and two pilots are dead."],
            what: &["Find the {x}, a {n}, in {s} and destroy it.", "The {x}, a {n}, was last seen in {s}. Destroy it.", "Hunt down the {n} {x} in {s}."],
            more: &["It will not surrender.", "Its captain knows how to fight.", "Your flight recorder is proof enough.", "Expect it near the shipping lanes."],
        },
        Kind::Escort => Words {
            titles: &["Escort the {x}", "Guard the {x} to {s}", "Cover for the {x}", "Safe passage to {p}"],
            why: &["Raiders have asked about our departure times.", "Our hired guard did not show up.", "The cargo is worth more than the ship.", "The last convoy lost two ships.", "Our guns are out of order.", "The insurers demand an armed escort."],
            what: &["Fly with the {x}, a {n}, to {p}.", "Protect the {n} {x} on its way to {p}.", "Bring the {x}, a {n}, safely to {p}."],
            more: &["We are paid only if it arrives, and so are you.", "Stay close to it.", "It is slow and turns badly.", "Dock there to finish the job."],
        },
        Kind::Survey => Words {
            titles: &["Survey of {s}", "Scan {n} in {s}", "New maps of {s}", "Measure {n} in {s}"],
            why: &["Our maps of the system are out of date.", "Two old surveys contradict each other.", "A mining company is looking for a new site.", "We want to compare orbits with older data.", "Settlers ask where they could build.", "A probe failed before it could finish its work."],
            what: &["Scan {n} in {s}.", "Fly to {s} and scan {n} there.", "We need fresh scans of {n} in {s}."],
            more: &["Planets and moons both count.", "The data reaches us by itself.", "Each world counts once.", "Get close enough for a full scan."],
        },
        Kind::Sample => Words {
            titles: &["Samples from {s}", "{n} of {x} from {s}", "Wanted: {x} from {s}", "Ground work in {s}"],
            why: &["We are looking for traces of life.", "A reading from orbit makes no sense to us.", "A new filter must be tested on real {x}.", "Our last samples were contaminated.", "We want to know how old the surface is.", "A drill site has to be chosen."],
            what: &["Land in {s}, collect {n} of {x} and return to {p}.", "Bring {n} of {x} from a surface in {s} to {p}.", "We need {n} of {x} from the ground in {s}. Bring it all to {p}."],
            more: &["Any solid world there will do.", "Keep it cold and sealed.", "Watch the weather before you land.", "Take it from an untouched spot."],
        },
        Kind::Salvage => Words {
            titles: &["Salvage in {s}", "Wreck in {s}", "Recover {n} from {s}", "Lost cargo in {s}"],
            why: &["A freighter broke up after a reactor fault.", "A battle left good parts drifting.", "Our transport was abandoned under fire.", "The owner of a lost ship wants his cargo back.", "An old hull still holds useful machines.", "A cargo pod tore loose during a jump."],
            what: &["Find the wreck in {s} and bring {n} from it to {p}.", "Search {s} for the wreck. Bring {n} back to {p}.", "Collect {n} of salvage in {s} and return to {p}."],
            more: &["Others may be searching as well.", "Look out for debris.", "The crates send a weak signal.", "Leave the rest of the wreck alone."],
        },
        Kind::Smuggle => Words {
            titles: &["Quiet cargo to {p}", "No questions: {s}", "Private delivery to {p}", "Unlisted crates for {s}"],
            why: &["You do not need to know what is inside.", "The usual pilot has been arrested.", "Customs would only cause delays.", "A friend is waiting for something special.", "This cargo is not on any list.", "We pay for silence more than for speed."],
            what: &["Bring {n} in unmarked crates to {p}.", "Take {n} to {p} and avoid police scans.", "Carry {n} to {p} without being scanned."],
            more: &["If the police find it, we have never met.", "A police scan ends the deal.", "Do not stay near patrols.", "Do not open the crates."],
        },
        Kind::Patrol => Words {
            titles: &["Patrol in {s}", "Clear the lanes of {s}", "Pirates in {s}", "Show of force in {s}"],
            why: &["Traders avoid the system since the last raids.", "Our own patrol ships are in repair.", "A convoy passes through soon.", "Raiders have built up a group there.", "Prices rise because nobody dares to fly there.", "The local police have asked for help."],
            what: &["Fly to {s} and destroy {n}.", "Destroy {n} in {s}.", "Make {s} safer: destroy {n} there."],
            more: &["Only pirates count.", "Check your targets before you fire.", "They hunt in groups.", "Do not chase ships that pay their fines."],
        },
        Kind::Rescue => Words {
            titles: &["Rescue in {s}", "Distress call from {s}", "Bring {n} home", "Lifeboats in {s}"],
            why: &["A ship sent a distress call and went silent.", "A research team has lost its base.", "A liner had to be abandoned.", "Miners are drifting in lifeboats.", "A fire destroyed a small outpost.", "A pilot launched his escape pod after a raid."],
            what: &["Find {n} in {s} and bring them to {p}.", "Pick up {n} in {s} and return to {p}.", "Search {s} for {n} and fly them to {p}."],
            more: &["Their air is running out.", "Our doctors are ready.", "Follow the emergency beacon.", "Nobody else is close enough."],
        },
        Kind::Relic => Words {
            titles: &["Unknown object in {s}", "Unidentified signal: {s}", "The find in {s}", "Sealed file: {s}"],
            why: &["A probe has seen a shape that matches no known maker.", "Miners heard a signal from inside the rock.", "An old map marks a place that nobody can explain.", "A crater glows at a steady rhythm.", "Something there answers our radar with music.", "A dead pilot's recorder shows a door in a cliff."],
            what: &["Find the object on the ground in {s} and bring it to {p}.", "Land in {s}, recover the object and bring it to {p}."],
            more: &["Do not try to switch it on.", "Tell nobody what you see.", "We do not know what it can do.", "Keep your distance until it is packed."],
        },
    }
}

/// Closing words in the manner of the faction.
fn manner(f: Faction) -> [&'static str; 4] {
    match f {
        Faction::Human => ["The Concord pays on time.", "You have our thanks in advance.", "Good luck, pilot.", "Fly safely."],
        Faction::Augmented => ["The Covenant remembers good work.", "Our voices agree on you.", "We will feel it when you return.", "May your course be clear."],
        Faction::Synthetic => ["Axiom has checked the price. It is fair.", "Estimated chance of success: acceptable.", "Delay lowers the value of this task.", "No further questions are expected."],
    }
}

fn tell(r: &mut Rng, kind: Kind, desk: &Desk, system: &str, to: &Place, n: &str, x: &str) -> (String, String) {
    let w = words(kind);
    let fill = |t: &str, p: &str| {
        let s = t.replace("{n}", n).replace("{x}", x).replace("{s}", system).replace("{p}", p);
        let mut c = s.chars();
        c.next().map_or(String::new(), |a| a.to_uppercase().chain(c).collect())
    };
    let first = r.below(w.titles.len());
    let title = (0..w.titles.len()).map(|i| fill(w.titles[(first + i) % w.titles.len()], &to.station)).find(|t| t.chars().count() <= 40).unwrap_or_else(|| kind.name().into());
    let place = if to.system == desk.system { to.station.clone() } else { format!("{} in {}", to.station, to.name) };
    let mut text = format!("{} {}", fill(r.pick(w.why), &place), fill(r.pick(w.what), &place));
    let more = if r.chance(0.7) { r.pick(w.more) } else { r.pick(&manner(desk.faction)) };
    if text.chars().count() + more.len() < 220 {
        text = format!("{text} {more}");
    }
    if text.chars().count() > 220 {
        // Only with absurdly long names
        text = text.chars().take(217).chain("...".chars()).collect();
    }
    (title, text)
}

// --- Progress ---

/// What the game tells every accepted mission. Send `Tick` first, then the rest.
#[derive(Clone, Copy, Debug)]
pub enum Happening<'a> {
    /// `cargo`: units aboard, in the order of `GOODS`.
    Docked { system: usize, station: &'a str, cargo: &'a [u32] },
    Arrived { system: usize },
    /// Any ship that is destroyed. `pirate` counts for patrols only if the pilot did it.
    Killed { system: usize, name: &'a str, pirate: bool },
    /// A planet or moon.
    Scanned { system: usize, body: &'a str },
    Collected { system: usize, what: Find, units: u32 },
    /// The police scanned the hold.
    Caught,
    /// The pilot's own ship was lost with everything in it.
    Wrecked,
    Tick(f64),
}

/// The end of a mission. Pass `faction` and `standing` to `Standing::change`.
#[derive(Clone, PartialEq, Debug)]
pub struct Done {
    pub id: u64,
    pub won: bool,
    pub reward: i64,
    pub faction: Faction,
    pub standing: i32,
    /// Goods that the game must take out of the hold: number of the good and units.
    pub take: Option<(usize, u32)>,
    pub text: String,
}

#[derive(Clone, PartialEq, Debug)]
pub struct Progress {
    pub mission: Mission,
    /// Kills, scans or finds so far.
    pub count: u32,
    /// Worlds that were scanned, so that one world does not count twice.
    seen: Vec<u64>,
    /// Set after the end: a mission pays once.
    pub closed: bool,
}

fn hash(s: &str) -> u64 {
    s.bytes().fold(0x0B17, |h, b| derive(h, b as u64))
}

impl Progress {
    pub fn new(mission: Mission) -> Progress {
        Progress { mission, count: 0, seen: vec![], closed: false }
    }

    pub fn report(&mut self, h: &Happening) -> Option<Done> {
        if self.closed {
            return None;
        }
        let there = |p: &Place| matches!(h, Happening::Docked { system, station, .. } if *system == p.system && *station == p.station);
        let mut take = None;
        let count = &mut self.count;
        // Some(true): done. Some(false): lost.
        let end = match (&self.mission.goal, h) {
            (_, Happening::Tick(clock)) => (*clock > self.mission.deadline).then_some((false, "The deadline has passed.")),
            (Goal::Supply { good, units, to }, Happening::Docked { cargo, .. }) => (there(to) && cargo.get(*good).is_some_and(|c| c >= units)).then(|| {
                take = Some((*good, *units));
                (true, "The goods are unloaded.")
            }),
            (Goal::Carry { to, .. }, Happening::Docked { .. }) => there(to).then_some((true, "The crates are unloaded.")),
            (Goal::Carry { secret: true, .. }, Happening::Caught) => Some((false, "The police took the crates.")),
            (Goal::Carry { .. }, Happening::Wrecked) => Some((false, "The cargo was lost with your ship.")),
            (Goal::Ferry { to, .. }, Happening::Docked { .. }) => there(to).then_some((true, "Your passengers have left the ship.")),
            (Goal::Ferry { .. }, Happening::Wrecked) => Some((false, "Your passengers had to take the lifeboats.")),
            (Goal::Hunt { target, .. }, Happening::Killed { name, .. }) => (name == target).then_some((true, "The target is destroyed.")),
            (Goal::Guard { ship, .. }, Happening::Killed { name, .. }) => (name == ship).then_some((false, "The ship in your care was destroyed.")),
            (Goal::Guard { .. }, Happening::Wrecked) => Some((false, "You could not protect the ship.")),
            (Goal::Guard { to, .. }, Happening::Docked { .. }) => there(to).then_some((true, "The ship has arrived safely.")),
            (Goal::Scan { worlds, at }, Happening::Scanned { system, body }) => {
                let b = hash(body);
                if *system == at.system && !self.seen.contains(&b) {
                    self.seen.push(b);
                    *count += 1;
                }
                (*count >= *worlds).then_some((true, "The survey data has arrived."))
            }
            (Goal::Fetch { what, units, at, .. }, Happening::Collected { system, what: w, units: u }) => {
                if *system == at.system && w == what {
                    *count = count.saturating_add(*u).min(*units);
                }
                None
            }
            (Goal::Fetch { units, to, .. }, Happening::Docked { .. }) => (*count >= *units && there(to)).then_some((true, "Everything was handed over.")),
            (Goal::Fetch { .. }, Happening::Wrecked) => {
                *count = 0;
                None
            }
            (Goal::Clear { kills, at }, Happening::Killed { system, pirate: true, .. }) => {
                *count += (*system == at.system) as u32;
                (*count >= *kills).then_some((true, "The lanes are safer now."))
            }
            _ => None,
        };
        end.map(|(won, text)| self.finish(won, text, take))
    }

    /// The pilot gives up. Costs as much standing as a failure.
    pub fn abandon(&mut self) -> Option<Done> {
        (!self.closed).then(|| self.finish(false, "You gave up the mission.", None))
    }

    fn finish(&mut self, won: bool, text: &str, take: Option<(usize, u32)>) -> Done {
        self.closed = true;
        let m = &self.mission;
        // Lost people and lost cargo weigh more than an order that somebody else can fill
        let loss = match m.goal { _ if m.standing == 0 => 0, Goal::Supply { .. } | Goal::Scan { .. } | Goal::Hunt { .. } | Goal::Clear { .. } => 1, _ => 3 };
        Done { id: m.id, won, reward: if won { m.reward } else { 0 }, faction: m.giver.1, standing: if won { m.standing } else { -loss }, take, text: text.into() }
    }

    /// Where to fly now; an empty station means anywhere in the system.
    pub fn target(&self) -> &Place {
        match &self.mission.goal {
            Goal::Fetch { units, at, to, .. } => if self.count < *units { at } else { to },
            Goal::Supply { to, .. } | Goal::Carry { to, .. } | Goal::Ferry { to, .. } | Goal::Guard { to, .. } => to,
            Goal::Hunt { at, .. } | Goal::Scan { at, .. } | Goal::Clear { at, .. } => at,
        }
    }

    /// One short line for the screen.
    pub fn status(&self) -> String {
        let (c, p) = (self.count, self.target());
        match &self.mission.goal {
            Goal::Supply { good, units, to } => format!("Bring {units} t of {} to {}", GOODS.get(*good).map_or(String::new(), |g| g.name.to_lowercase()), to.station),
            Goal::Carry { tonnes, to, .. } => format!("Take {tonnes} t of sealed cargo to {}", to.station),
            Goal::Ferry { people, to } => format!("Take {} to {}", plural(*people, "passenger", "passengers"), to.station),
            Goal::Hunt { target, at, .. } => format!("Destroy the {target} in {}", at.name),
            Goal::Guard { ship, to, .. } => format!("Escort the {ship} to {}", to.station),
            Goal::Scan { worlds, at } => format!("Scanned {c} of {} in {}", plural(*worlds, "world", "worlds"), at.name),
            Goal::Fetch { units, .. } if c >= *units => format!("Return to {}", p.station),
            Goal::Fetch { what, units, .. } => {
                let (one, many) = [("sample", "samples"), ("crate", "crates"), ("survivor", "survivors"), ("object", "objects")][*what as usize];
                format!("Found {c} of {} in {}", plural(*units, one, many), p.name)
            }
            Goal::Clear { kills, at } => format!("Destroyed {c} of {} in {}", plural(*kills, "pirate", "pirates"), at.name),
        }
    }

    /// Systems may get other numbers in a new catalogue: find them again by name after loading.
    pub fn relocate(&mut self, find: &dyn Fn(&str) -> Option<usize>) -> bool {
        self.mission.goal.places().into_iter().all(|p| find(&p.name).map(|i| p.system = i).is_some())
    }

    pub fn encode(&self) -> String {
        let seen: Vec<String> = self.seen.iter().map(|s| format!("{s:x}")).collect();
        format!("{}|{}|{}|{}", self.mission.encode(), self.count, self.closed as u8, seen.join("."))
    }
    pub fn decode(s: &str) -> Option<Progress> {
        let mut f = s.split('|');
        let mission = Mission::read(&mut f)?;
        let (count, closed) = (f.next()?.parse().ok()?, f.next()? == "1");
        let seen = f.next()?.split('.').filter(|s| !s.is_empty()).map(|s| u64::from_str_radix(s, 16).ok()).collect::<Option<_>>()?;
        f.next().is_none().then_some(Progress { mission, count, seen, closed })
    }
}

// --- Saving ---

/// Names may hold anything; fields are parted by `|`, and callers may join several missions with `;`.
fn pack(s: &str) -> String {
    s.chars().map(|c| if "%|;=".contains(c) || c.is_control() { format!("%{:x}.", c as u32) } else { c.to_string() }).collect()
}
fn unpack(s: &str) -> Option<String> {
    let mut parts = s.split('%');
    let mut out = parts.next()?.to_string();
    for p in parts {
        let (code, rest) = p.split_once('.')?;
        out.push(char::from_u32(u32::from_str_radix(code, 16).ok()?)?);
        out.push_str(rest);
    }
    Some(out)
}

impl Place {
    fn write(&self) -> String {
        format!("{}|{}|{}", self.system, pack(&self.name), pack(&self.station))
    }
    fn read<'a>(f: &mut impl Iterator<Item = &'a str>) -> Option<Place> {
        Some(Place { system: f.next()?.parse().ok()?, name: unpack(f.next()?)?, station: unpack(f.next()?)? })
    }
}

impl Mission {
    /// Tonnes in the hold and places in the cabins that must be free before the pilot can accept.
    pub fn space(&self) -> (u32, u32) {
        match self.goal { Goal::Carry { tonnes, .. } => (tonnes, 0), Goal::Ferry { people, .. } => (0, people), _ => (0, 0) }
    }

    pub fn encode(&self) -> String {
        let goal = match &self.goal {
            Goal::Supply { good, units, to } => format!("supply|{}|{units}|{}", GOODS.get(*good).map_or("", |g| g.key), to.write()),
            Goal::Carry { tonnes, secret, to } => format!("carry|{tonnes}|{}|{}", *secret as u8, to.write()),
            Goal::Ferry { people, to } => format!("ferry|{people}|{}", to.write()),
            Goal::Hunt { target, hull, at } => format!("hunt|{}|{}|{}", pack(target), hull.key(), at.write()),
            Goal::Guard { ship, hull, to } => format!("guard|{}|{}|{}", pack(ship), hull.key(), to.write()),
            Goal::Scan { worlds, at } => format!("scan|{worlds}|{}", at.write()),
            Goal::Fetch { what, units, at, to } => format!("fetch|{}|{units}|{}|{}", *what as usize, at.write(), to.write()),
            Goal::Clear { kills, at } => format!("clear|{kills}|{}", at.write()),
        };
        format!("{:x}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{goal}", self.id, self.kind as usize, pack(self.giver.0), self.giver.1.key(), pack(&self.title), pack(&self.text), self.reward, self.standing, self.deadline, self.risk)
    }
    pub fn decode(s: &str) -> Option<Mission> {
        let mut f = s.split('|');
        let m = Mission::read(&mut f)?;
        f.next().is_none().then_some(m)
    }

    fn read<'a>(f: &mut impl Iterator<Item = &'a str>) -> Option<Mission> {
        let id = u64::from_str_radix(f.next()?, 16).ok()?;
        let kind = *Kind::ALL.get(f.next()?.parse::<usize>().ok()?)?;
        let giver = unpack(f.next()?)?;
        let giver = *kind.givers().iter().find(|g| **g == giver).unwrap_or(&kind.givers()[0]);
        let faction = f.next()?;
        let faction = Faction::ALL.into_iter().find(|x| x.key() == faction)?;
        let (title, text) = (unpack(f.next()?)?, unpack(f.next()?)?);
        let (reward, standing) = (f.next()?.parse::<i64>().ok()?.max(0), f.next()?.parse::<i32>().ok()?.clamp(-100, 100));
        let deadline = f.next()?.parse::<f64>().ok().filter(|d| d.is_finite())?;
        let risk = f.next()?.parse::<u8>().ok()?.min(4);
        let goal = f.next()?;
        let hull = |k: &str| Hull::ALL.into_iter().find(|h| h.key() == k);
        let goal = match goal {
            "supply" => {
                let key = f.next()?;
                Goal::Supply { good: crate::economy::good_index(key)?, units: f.next()?.parse().ok()?, to: Place::read(f)? }
            }
            "carry" => Goal::Carry { tonnes: f.next()?.parse().ok()?, secret: f.next()? == "1", to: Place::read(f)? },
            "ferry" => Goal::Ferry { people: f.next()?.parse().ok()?, to: Place::read(f)? },
            "hunt" => Goal::Hunt { target: unpack(f.next()?)?, hull: hull(f.next()?)?, at: Place::read(f)? },
            "guard" => Goal::Guard { ship: unpack(f.next()?)?, hull: hull(f.next()?)?, to: Place::read(f)? },
            "scan" => Goal::Scan { worlds: f.next()?.parse().ok()?, at: Place::read(f)? },
            "fetch" => Goal::Fetch { what: *[Find::Sample, Find::Salvage, Find::Survivor, Find::Relic].get(f.next()?.parse::<usize>().ok()?)?, units: f.next()?.parse().ok()?, at: Place::read(f)?, to: Place::read(f)? },
            "clear" => Goal::Clear { kills: f.next()?.parse().ok()?, at: Place::read(f)? },
            _ => return None,
        };
        Some(Mission { id, kind, giver: (giver, faction), title, text, goal, reward, standing, deadline, risk })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::{HashMap, HashSet};

    /// Six systems around the desk; the last one is empty and wild.
    fn with_world<T>(f: impl FnOnce(&[Near]) -> T) -> T {
        let s = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        let ports = [s(&["Gagarin Station", "Le Verrier Station"]), s(&["Kovalevskaya Refinery", "Hypatia Ring"]), s(&["Al-Battani Observatory Port"]), s(&["Zhang Heng Works"]), s(&[]), s(&["Far Harbour"])];
        let names = ["Sol", "Alpha Centauri", "Epsilon Eridani", "Gliese 667 Cancri Minoris", "Barnard's Star", "Zubenelgenubi"];
        let near: Vec<Near> = (0..6).map(|i| Near { system: i * 3, name: names[i], ly: i as f32 * 9.0, danger: i as u8 % 4, stations: &ports[i], worlds: [12, 1, 3, 0, 2, 5][i], ground: [9, 0, 2, 0, 1, 4][i] }).collect();
        f(&near)
    }
    fn desk(seed: u64) -> Desk<'static> {
        Desk { seed, system: 0, name: "Sol", station: "Gagarin Station", faction: Faction::ALL[seed as usize % 3], trade: Trade::ALL[seed as usize / 3 % 9], population: 1e6, danger: (seed % 4) as u8 }
    }
    fn boards(mut f: impl FnMut(&Desk, &Standing, &Craft, f64, Vec<Mission>)) {
        with_world(|near| for seed in 0..1_500u64 {
            let (d, c, t) = (desk(seed), Craft::typical(Hull::ALL[seed as usize % 10]), seed as f64 * 777.0);
            let s = Standing([(seed % 21) as i32 * 10 - 100, (seed % 11) as i32 * 10, (seed % 7) as i32 * 10 - 30]);
            f(&d, &s, &c, t, board(&d, t, near, &s, &c));
        })
    }

    #[test]
    fn boards_fit_ship_and_pilot() {
        let mut kinds = [0; 12];
        boards(|d, s, c, t, b| {
            assert!((4..=8).contains(&b.len()), "{} offers for {c:?}", b.len());
            let ids: HashSet<u64> = b.iter().map(|m| m.id).collect();
            assert_eq!(ids.len(), b.len());
            for m in &b {
                kinds[m.kind as usize] += 1;
                assert!(m.title.chars().count() <= 40 && m.text.chars().count() <= 220, "{} / {}", m.title, m.text);
                assert!(!m.title.contains(['{', '}']) && !m.text.contains(['{', '}']) && !m.text.ends_with("..."), "{}", m.text);
                assert!(m.reward >= 100 && m.risk <= 4 && m.deadline > t + 1_800.0 && m.deadline < t + 20_000.0);
                let (hold, cabins) = m.space();
                assert!(hold <= c.hold && cabins <= c.cabins);
                if let Goal::Supply { good, units, .. } = m.goal {
                    assert!(units >= 1 && units <= c.hold && s.permits(d.faction, GOODS[good].legal[d.faction as usize]));
                    assert!(m.reward as f64 > units as f64 * GOODS[good].base * 1.02);
                }
                assert!(m.kind != Kind::Relic || s.of(d.faction) >= Standing::TRUST);
            }
        });
        println!("kinds {kinds:?}");
        assert!(kinds.iter().all(|k| *k > 30));
    }

    #[test]
    fn boards_are_steady_and_change_with_time() {
        with_world(|near| {
            let (s, c, d) = (Standing::default(), Craft::typical(Hull::Sloop), desk(5));
            let (_, end) = window(5, 50_000.0);
            let b = |t| board(&d, t, near, &s, &c);
            assert_eq!(b(50_000.0), b(end - 1.0));
            assert_ne!(b(50_000.0), b(end + 1.0));
            // Nothing around, no hold, strange clocks: still a board
            for t in [f64::NAN, -1.0, 1e300] { assert!((4..=8).contains(&board(&d, t, &[], &s, &Craft { hull: Hull::Drone, hold: 0, cabins: 0 }).len())) }
        });
    }

    #[test]
    fn a_new_pilot_can_live_from_it() {
        let mut pay = vec![];
        with_world(|near| for seed in 0..500 {
            for m in board(&desk(seed), seed as f64 * 900.0, near, &Standing::default(), &Craft::typical(Hull::Sloop)) {
                if let Goal::Supply { good, units, .. } = m.goal { assert!(units as f64 * GOODS[good].base <= 1_500.0) }
                let cost = if let Goal::Supply { good, units, .. } = m.goal { units as f64 * GOODS[good].base } else { 0.0 };
                pay.push(m.reward - cost as i64);
            }
        });
        pay.sort();
        println!("sloop earns {} / {} / {}", pay[pay.len() / 10], pay[pay.len() / 2], pay[pay.len() * 9 / 10]);
        assert!(pay[pay.len() / 10] > 250 && (500..2_500).contains(&pay[pay.len() / 2]));
    }

    #[test]
    fn words_rarely_repeat() {
        let (mut texts, mut n) = (HashMap::<String, u32>::new(), 0);
        boards(|_, _, _, _, b| for m in b { *texts.entry(m.text).or_default() += 1; n += 1 });
        println!("{} different texts of {n}", texts.len());
        assert!(texts.len() * 10 > n as usize * 8);
        with_world(|near| for seed in 0..4 {
            for m in board(&desk(seed * 7 + 1), 5_000.0, near, &Standing([40; 3]), &Craft::typical(Hull::Sloop)) {
                println!("[{}] {} ({} cr, risk {}, {:.0} min, {})\n    {}", m.kind.name(), m.title, m.reward, m.risk, (m.deadline - 5_000.0) / 60.0, m.giver.0, m.text);
            }
        });
    }

    /// Does what a mission asks for, step by step.
    fn play(p: &mut Progress) -> Option<Done> {
        let mut cargo = [0; 24];
        let goal = p.mission.goal.clone();
        for step in 0..20u32 {
            let to = p.target().clone();
            let mut out = p.report(&Happening::Tick(p.mission.deadline - 100.0));
            assert!(out.is_none());
            out = out.or_else(|| p.report(&Happening::Arrived { system: to.system }));
            // Half way through the pilot saves and loads
            *p = Progress::decode(&p.encode()).unwrap();
            let body = format!("world {step}");
            let act = match &goal {
                Goal::Hunt { target, at, .. } => Happening::Killed { system: at.system, name: target, pirate: true },
                Goal::Scan { at, .. } => Happening::Scanned { system: at.system, body: &body },
                Goal::Clear { at, .. } => Happening::Killed { system: at.system, name: "Nobody", pirate: true },
                Goal::Fetch { what, at, units, .. } if p.count < *units => Happening::Collected { system: at.system, what: *what, units: 1 },
                _ => {
                    if let Goal::Supply { good, units, .. } = goal { cargo[good] = units }
                    Happening::Docked { system: to.system, station: &to.station, cargo: &cargo }
                }
            };
            out = out.or_else(|| p.report(&act));
            if out.is_some() { return out }
        }
        None
    }

    #[test]
    fn every_mission_can_be_done_once() {
        boards(|_, _, _, _, b| for m in b {
            let mut p = Progress::new(m.clone());
            assert!(!p.status().is_empty());
            let d = play(&mut p).unwrap_or_else(|| panic!("cannot finish {m:?}"));
            assert!(d.won && d.reward == m.reward && d.id == m.id && d.standing == m.standing);
            assert_eq!(d.take.is_some(), m.kind == Kind::Deliver);
            assert!(play(&mut p).is_none() && p.abandon().is_none(), "paid twice");
        });
    }

    #[test]
    fn missions_can_be_lost() {
        boards(|_, _, _, _, b| for m in b {
            let mut p = Progress::new(m.clone());
            // Wrong places, wrong names and an empty hold change nothing
            for h in [Happening::Docked { system: 999, station: "Nowhere", cargo: &[] }, Happening::Docked { system: 0, station: "Gagarin Station", cargo: &[] }, Happening::Killed { system: 999, name: "", pirate: false }, Happening::Scanned { system: 999, body: "x" }, Happening::Collected { system: 999, what: Find::Relic, units: 5 }] {
                assert!(p.report(&h).is_none(), "{m:?}");
            }
            assert!(p.report(&Happening::Tick(m.deadline)).is_none());
            let d = p.report(&Happening::Tick(m.deadline + 1.0)).unwrap();
            assert!(!d.won && d.reward == 0 && d.standing <= 0);
            assert!(play(&mut p).is_none());
            let mut q = Progress::new(m.clone());
            match &m.goal {
                Goal::Guard { ship, .. } => assert!(!q.report(&Happening::Killed { system: 1, name: ship, pirate: false }).unwrap().won),
                Goal::Carry { secret, .. } => assert_eq!(q.report(&Happening::Caught).is_some(), *secret),
                Goal::Fetch { what, units, at, .. } => {
                    q.report(&Happening::Collected { system: at.system, what: *what, units: *units });
                    q.report(&Happening::Wrecked);
                    assert_eq!(q.count, 0);
                }
                Goal::Scan { at, worlds } if *worlds > 1 => for _ in 0..9 { assert!(q.report(&Happening::Scanned { system: at.system, body: "same" }).is_none()) },
                _ => {}
            }
        });
    }

    #[test]
    fn saving_keeps_everything() {
        boards(|_, _, _, _, b| for m in b {
            let s = m.encode();
            assert!(!s.contains(['\n', '=', ';']));
            assert_eq!(Mission::decode(&s).as_ref(), Some(&m));
            let mut p = Progress::new(m);
            (p.count, p.seen) = (3, vec![1, u64::MAX]);
            assert_eq!(Progress::decode(&p.encode()).as_ref(), Some(&p));
            assert!(p.relocate(&|n| Some(n.len())) && !p.relocate(&|_| None));
            // Damaged lines are refused or read, never a panic
            for cut in (0..s.len()).filter(|i| s.is_char_boundary(*i)).step_by(7) { let _ = (Mission::decode(&s[..cut]), Progress::decode(&s[cut..])); }
        });
        let odd = "a=b|c;d%e\nü";
        assert_eq!(unpack(&pack(odd)).as_deref(), Some(odd));
        assert!(unpack("%zz.").is_none() && unpack("%").is_none() && Progress::decode("").is_none());
    }

    #[test]
    fn standing_moves_and_heals() {
        let mut s = Standing::default();
        assert_eq!(s.rank(Faction::Human), "Stranger");
        assert!(!s.permits(Faction::Human, Legal::Restricted) && s.permits(Faction::Human, Legal::Legal));
        // Working for everybody in turn still leads up on every side
        for _ in 0..40 { for f in Faction::ALL { s.change(f, 4) } }
        assert!(s.0.iter().all(|v| *v >= 60), "{s:?}");
        // Working for one side only costs a little with the other
        let mut s = Standing::default();
        for _ in 0..20 { s.change(Faction::Human, 4) }
        assert!(s.0[0] == 80 && s.0[2] == -20 && s.0[1] == 0, "{s:?}");
        s.change(Faction::Synthetic, -500);
        assert!(s.0[2] == -100 && !s.docks(Faction::Synthetic) && s.price(Faction::Synthetic) > 1.1 && s.price(Faction::Human) >= 0.975);
        let mut t = s;
        t.drift(0.0, 26.0 * 3600.0);
        assert!(t.docks(Faction::Synthetic) && t.0[0] < s.0[0]);
        // Many small steps heal exactly as much as one large step
        let mut u = s;
        for i in 0..260 { u.drift(i as f64 * 360.0, (i + 1) as f64 * 360.0) }
        assert_eq!(t, u);
        t.drift(0.0, 1e9);
        assert!(t.0.iter().all(|v| (0..=20).contains(v)));
        t.drift(f64::NAN, 5.0);
        assert_eq!(Standing::decode(&s.encode()), Some(s));
        for bad in ["", "1,2", "1,2,3,4", "1,2,300", "a,b,c"] { assert!(Standing::decode(bad).is_none()) }
    }
}
