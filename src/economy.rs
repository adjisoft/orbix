//! A living economy: what every station makes and needs, prices that follow stock against demand, shocks and news.
//! Pure rules. Everything a market is comes from its seed and the clock; only the pilot's own trades are remembered.

use crate::kinds::{Faction, Grade, Hull};
use crate::rng::{derive, Rng};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Legal { Legal, Restricted, Illegal }

impl Legal {
    pub fn name(self) -> &'static str {
        ["Legal", "Restricted", "Illegal"][self as usize]
    }
}

pub struct Good {
    /// Part of file names: `icon_<key>.png`.
    pub key: &'static str,
    pub name: &'static str,
    /// Credits per tonne when stock and demand are even.
    pub base: f64,
    /// Tonnes per unit.
    pub bulk: u32,
    /// In the order of `Faction::ALL`.
    pub legal: [Legal; 3],
    pub about: &'static str,
    /// How strongly the price answers to a shortage. Dear goods move less, or one run with them would make a fortune.
    bend: f64,
    /// One letter per `Trade`: M makes a lot, m makes some, n needs some, N needs a lot, . trades a little, - never.
    roles: &'static [u8; 9],
}

const FREE: [Legal; 3] = [Legal::Legal; 3];
const PERMIT: [Legal; 3] = [Legal::Restricted; 3];

const fn good(key: &'static str, name: &'static str, base: f64, bend: f64, roles: &'static [u8; 9], legal: [Legal; 3], about: &'static str) -> Good {
    Good { key, name, base, bulk: 1, legal, about, bend, roles }
}

/// Order of the letters: Agriculture Mining Refinery Industry Technology Military Tourism Research Colony.
pub const GOODS: [Good; 24] = [
    good("food", "Food", 140.0, 0.29, b"MNnnnnNnN", FREE, "Grain, protein and dried fruit for crews and colonies"),
    good("water", "Water", 60.0, 0.32, b"nm.m.nN.n", FREE, "Melted from ice, clean enough to drink"),
    good("oxygen", "Oxygen", 90.0, 0.31, b"MnmNnnnnN", FREE, "Liquid oxygen for breathing and for furnaces"),
    good("hydrogen", "Hydrogen", 110.0, 0.30, b"n.MnnNnnn", FREE, "Reaction mass and fuel for every drive"),
    good("ore", "Metal ore", 130.0, 0.30, b"-MNn----m", FREE, "Raw iron, nickel and titanium ore"),
    good("minerals", "Rare minerals", 210.0, 0.28, b"nMNnn-.nm", FREE, "Rare earths and crystals, still in the rock"),
    good("metals", "Refined metals", 340.0, 0.27, b".nMNnm--n", FREE, "Alloy bars, ready for the workshop"),
    good("polymers", "Polymers", 280.0, 0.27, b"nnMNn.n.n", FREE, "Plastics, seals and insulation"),
    good("machinery", "Machinery", 780.0, 0.22, b"NNnM..n.N", FREE, "Pumps, drills and presses"),
    good("robots", "Robots", 2_600.0, 0.16, b"nNnmMn.nn", FREE, "Work machines without a mind of their own"),
    good("ship_parts", "Ship parts", 3_400.0, 0.15, b".n.MnN..n", FREE, "Hull frames, nozzles and actuators"),
    good("computers", "Computers", 1_900.0, 0.17, b"n.nNMn.Nn", FREE, "Control units and navigation sets"),
    good("superconductors", "Superconductors", 5_200.0, 0.125, b"--mnMn-N-", FREE, "Cable that carries current without loss"),
    good("medicine", "Medicine", 950.0, 0.21, b"nnn.MNnmN", FREE, "Drugs, plasma and surgical kits"),
    good("textiles", "Textiles", 420.0, 0.26, b"M..mnnm.n", FREE, "Cloth, pressure suits and filters"),
    good("luxury", "Luxury goods", 2_900.0, 0.16, b"n.nmn.N.n", FREE, "Fine food, instruments and art"),
    good("weapons", "Weapons", 2_400.0, 0.16, b".n.MmN--n", [Legal::Restricted, Legal::Restricted, Legal::Legal], "Small arms and ammunition, sold with a permit"),
    good("data_cores", "Data cores", 8_200.0, 0.10, b"--nnMn-N-", [Legal::Restricted, Legal::Legal, Legal::Legal], "Memory for minds and archives"),
    good("bio_samples", "Bio samples", 4_200.0, 0.14, b"m--.n.mNm", [Legal::Legal, Legal::Legal, Legal::Restricted], "Living tissue from other worlds, kept cold"),
    good("artifacts", "Artifacts", 52_000.0, 0.065, b"-m--n.nNm", [Legal::Restricted, Legal::Legal, Legal::Illegal], "Objects that nobody known has made"),
    good("antimatter", "Antimatter", 60_000.0, 0.06, b"--m-nN-m-", PERMIT, "Milligrams of it, in tonnes of magnetic traps"),
    good("helium3", "Helium-3", 1_300.0, 0.19, b"-mMnnn-nn", FREE, "Clean fusion fuel, skimmed from gas giants"),
    good("contraband", "Contraband", 6_800.0, 0.13, b"..nm.-N-m", [Legal::Illegal; 3], "Stolen, forged or forbidden. Sealed crates"),
    good("isotopes", "Isotopes", 3_100.0, 0.15, b"-mM.nmnN-", [Legal::Restricted, Legal::Legal, Legal::Legal], "Hot material for reactors and medicine"),
];

/// Number of a good by its key, so that other modules need no numbers.
pub fn good_index(key: &str) -> Option<usize> {
    GOODS.iter().position(|g| g.key == key)
}

/// What a station lives from.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Trade { Agriculture, Mining, Refinery, Industry, Technology, Military, Tourism, Research, Colony }

impl Trade {
    pub const ALL: [Trade; 9] = [Trade::Agriculture, Trade::Mining, Trade::Refinery, Trade::Industry, Trade::Technology, Trade::Military, Trade::Tourism, Trade::Research, Trade::Colony];
    pub fn name(self) -> &'static str {
        ["Agriculture", "Mining", "Refinery", "Industry", "Technology", "Military", "Tourism", "Research", "Colony"][self as usize]
    }
    pub fn about(self) -> &'static str {
        [
            "Grows food, makes oxygen and cloth",
            "Digs ore, minerals and ice",
            "Turns ore and gas into metals, polymers and fuel",
            "Builds machinery, ship parts and weapons",
            "Makes computers, robots and medicine",
            "Guards the lanes and sells scrap",
            "Hotels, parks and craft markets",
            "Laboratories and archives",
            "Settlers who need nearly everything",
        ][self as usize]
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Supply { Never, Little, Needs, Craves, Makes, Exports }

impl Supply {
    pub fn made(self) -> bool {
        matches!(self, Supply::Makes | Supply::Exports)
    }
    pub fn wanted(self) -> bool {
        matches!(self, Supply::Needs | Supply::Craves)
    }
    /// Demand and stock in parts of the normal store.
    fn level(self) -> (f64, f64) {
        match self {
            Supply::Exports => (0.5, 1.8),
            Supply::Makes => (0.7, 1.45),
            Supply::Never | Supply::Little => (1.0, 1.0),
            Supply::Needs => (1.35, 0.5),
            Supply::Craves => (1.6, 0.3),
        }
    }
}

/// What a station of this trade and faction does with a good.
pub fn role(trade: Trade, faction: Faction, good: usize) -> Supply {
    let Some(g) = GOODS.get(good) else { return Supply::Never };
    let r = match g.roles[trade as usize] { b'M' => Supply::Exports, b'm' => Supply::Makes, b'n' => Supply::Needs, b'N' => Supply::Craves, b'.' => Supply::Little, _ => Supply::Never };
    if faction != Faction::Synthetic || r.made() {
        return r;
    }
    // Machines do not eat, breathe, dress or fall ill, and they have their own hunger
    match g.key {
        "food" | "oxygen" | "medicine" | "textiles" | "luxury" => Supply::Never,
        "superconductors" | "data_cores" | "isotopes" => if r.wanted() { Supply::Craves } else { Supply::Needs },
        _ => r,
    }
}

/// Extra demand of a faction on top of the trade.
fn taste(faction: Faction, key: &str) -> f64 {
    match (faction, key) {
        (Faction::Human, "luxury" | "textiles") => 0.2,
        (Faction::Augmented, "medicine" | "computers" | "data_cores" | "bio_samples") => 0.3,
        (Faction::Synthetic, "helium3" | "robots" | "computers") => 0.25,
        _ => 0.0,
    }
}

// --- Shocks and news ---

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Shock { Famine, Strike, Boom, Blockade, Plague, War, Discovery, Festival }

/// Length of one time window. Each system may have one shock per window.
const WINDOW: f64 = 9_000.0;

/// A shock that is under way: `force` rises from 0 to 1 and falls again, so that prices never jump.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Event { pub shock: Shock, pub force: f64, pub start: f64, pub end: f64, words: u64 }

impl Shock {
    pub const ALL: [Shock; 8] = [Shock::Famine, Shock::Strike, Shock::Boom, Shock::Blockade, Shock::Plague, Shock::War, Shock::Discovery, Shock::Festival];
    pub fn name(self) -> &'static str {
        ["Famine", "Strike", "Boom", "Blockade", "Plague", "War", "Discovery", "Festival"][self as usize]
    }

    /// The shock that starts in this window, if there is one.
    fn plan(system: u64, window: i64) -> Option<Event> {
        let mut r = Rng(derive(derive(system, 0x5_40C4), window as u64));
        if window < 0 || !r.chance(0.42) {
            return None;
        }
        let shock = r.pick(&Shock::ALL);
        let start = window as f64 * WINDOW + r.range(0.0, 0.6) as f64 * WINDOW;
        Some(Event { shock, force: 0.0, start, end: start + r.range(2_700.0, 9_000.0) as f64, words: r.next() })
    }

    /// Everything that moves the prices of a system now. A shock can reach into the next window, never further.
    pub fn at(system: u64, clock: f64) -> [Option<Event>; 2] {
        let w = (clock / WINDOW).floor() as i64;
        let soft = |t: f64| { let t = t.clamp(0.0, 1.0); t * t * (3.0 - 2.0 * t) };
        [w.saturating_sub(1), w].map(|w| Shock::plan(system, w).filter(|e| clock > e.start && clock < e.end).map(|e| Event { force: soft((clock - e.start) / 600.0) * soft((e.end - clock) / 900.0), ..e }))
    }

    /// Extra demand, and what is left of the stock.
    fn effect(self, key: &str, role: Supply) -> (f64, f64) {
        match (self, key) {
            (Shock::Famine, "food") => (1.8, 0.3),
            (Shock::Famine, "water" | "medicine") => (0.5, 0.8),
            (Shock::Strike, _) if role.made() => (0.0, 0.35),
            (Shock::Boom, "metals" | "polymers" | "machinery" | "robots" | "ship_parts" | "luxury" | "computers") => (0.8, 0.8),
            (Shock::Blockade, _) if role.made() => (0.0, 1.35),
            (Shock::Blockade, _) => (0.6, 0.5),
            (Shock::Plague, "medicine") => (2.4, 0.3),
            (Shock::Plague, "bio_samples" | "oxygen") => (0.9, 0.7),
            (Shock::Plague, "luxury") => (-0.4, 1.2),
            (Shock::War, "weapons") => (2.2, 0.4),
            (Shock::War, "ship_parts") => (1.3, 0.6),
            (Shock::War, "medicine" | "hydrogen" | "metals" | "antimatter") => (0.7, 0.7),
            (Shock::War, "luxury") => (-0.5, 1.3),
            (Shock::Discovery, "ore" | "minerals" | "artifacts") => (-0.1, 1.6),
            (Shock::Discovery, "machinery" | "robots" | "computers") => (0.9, 0.7),
            (Shock::Festival, "luxury") => (1.6, 0.6),
            (Shock::Festival, "food" | "textiles" | "water" | "contraband") => (0.8, 0.7),
            _ => (0.0, 1.0),
        }
    }

    fn words(self) -> ([&'static str; 3], &'static str, &'static str) {
        match self {
            Shock::Famine => (["Harvest fails in {}", "Food is rationed in {}", "{}: empty shelves after a blight in the farms"], "Food sells high.", "{}: the farms recover and rationing ends."),
            Shock::Strike => (["Dock workers strike in {}", "{}: factories stand still in a wage dispute", "Work stops in {}"], "Local products are scarce and dear.", "{}: the strike is over and the factories run again."),
            Shock::Boom => (["{} is building: new yards and homes", "Construction boom in {}", "{}: investors fill the order books"], "Metals, polymers and machinery sell high.", "{}: the building boom slows down."),
            Shock::Blockade => (["Raiders cut the lanes to {}", "{}: few freighters get through", "Convoys to {} are delayed"], "Imports sell high, local products are cheap.", "{}: the lanes are open again."),
            Shock::Plague => (["Fever spreads in {}", "{}: hospitals are full", "Quarantine wards open in {}"], "Medicine sells high.", "{}: the fever is under control."),
            Shock::War => (["Fighting breaks out in {}", "{}: border fleets exchange fire", "{} calls up its reserves"], "Weapons, ship parts and medicine sell high.", "{}: a ceasefire holds."),
            Shock::Discovery => (["Survey team finds a rich field in {}", "{}: new deposits mapped", "Prospectors rush to {}"], "Ore and minerals are cheap, machinery sells high.", "{}: the rush to the new deposits is over."),
            Shock::Festival => (["{} prepares for its founding festival", "Festival week in {}", "{}: visitors fill every hotel"], "Luxury goods, food and textiles sell high.", "{}: the festival closes and the visitors leave."),
        }
    }
}

/// Headlines for the news screen, newest first. Empty when nothing has happened lately.
pub fn news(system: &str, seed: u64, clock: f64) -> Vec<String> {
    let w = (clock / WINDOW).floor() as i64;
    [w, w.saturating_sub(1)].into_iter().filter_map(|w| Shock::plan(seed, w)).filter(|e| clock > e.start && clock < e.end + 2_400.0).map(|e| {
        let (heads, hint, over) = e.shock.words();
        if clock >= e.end { over.replace("{}", system) } else { format!("{}. {hint}", heads[(e.words % 3) as usize].replace("{}", system)) }
    }).collect()
}

// --- Markets ---

/// Everything that decides a market besides the clock and the pilot.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Profile {
    /// Seed of the station.
    pub seed: u64,
    /// Seed of the star system, shared by its stations: shocks and news hang on it.
    pub system: u64,
    pub trade: Trade,
    pub faction: Faction,
    /// People, thousands to billions.
    pub population: f64,
    /// 0 to 3.
    pub danger: u8,
    /// Light years from Sol.
    pub distance: f64,
}

#[derive(Clone, Copy, PartialEq, Debug)]
struct Shelf {
    role: Supply,
    /// Price at even stock and demand.
    price: f64,
    need: f64,
    stock: f64,
    /// Normal store, tonnes. Decides how much a deal moves the price.
    size: f64,
    /// The same as `need` and `stock` at the current clock, without the pilot's own trades.
    need_now: f64,
    stock_now: f64,
    /// Price in the middle between buying and selling, now and with the pilot's own trades.
    mid: f64,
    /// Percent of change over the last quarter of an hour.
    trend: f32,
    /// Tonnes that the pilot added (or took, below zero), and when.
    own: f64,
    at: f64,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Quote {
    /// What the next unit costs. `None`: not for sale here.
    pub buy: Option<i64>,
    /// What the station pays for the next unit. `None`: not wanted here.
    pub sell: Option<i64>,
    /// Units in store.
    pub stock: u32,
    /// Units that the station still takes.
    pub demand: u32,
    /// Percent of change over the last quarter of an hour.
    pub trend: f32,
}

/// Result of a purchase or a sale.
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub struct Deal { pub units: u32, pub credits: i64 }

#[derive(Clone, PartialEq, Debug)]
pub struct Market {
    pub profile: Profile,
    pub clock: f64,
    /// Price factor from the pilot's standing, see `Standing::price`. Below 1 is a discount on both sides.
    pub favour: f64,
    /// Whether the pilot may trade restricted goods here, see `Standing::permits`. True in a new market.
    pub permit: bool,
    shelves: [Shelf; 24],
}

/// Half of the gap between buying and selling. `favour` can never close it: that would be a money machine.
const SPREAD: f64 = 0.035;
const FAVOUR: (f64, f64) = (0.975, 1.3);
/// A station stops buying when its store is this much above its demand.
const FULL: f64 = 1.6;

/// Smooth noise over time, -1 to 1, without any memory.
fn wave(seed: u64, t: f64) -> f64 {
    let i = t.floor();
    let at = |i: i64| (derive(seed, i as u64) >> 40) as f64 / (1u64 << 23) as f64 - 1.0;
    let (f, i) = (t - i, i as i64);
    let (a, b) = (at(i), at(i.wrapping_add(1)));
    a + (b - a) * f * f * (3.0 - 2.0 * f)
}

fn sound(clock: f64) -> f64 {
    if clock.is_finite() { clock.clamp(0.0, 1e12) } else { 0.0 }
}

impl Market {
    pub fn new(profile: Profile, clock: f64) -> Market {
        let mut p = profile;
        p.population = if p.population.is_finite() { p.population.clamp(1e2, 1e12) } else { 1e6 };
        p.distance = if p.distance.is_finite() { p.distance.max(0.0) } else { 0.0 };
        p.danger = p.danger.min(3);
        let far = p.distance / (p.distance + 80.0);
        let busy = busy(&p);
        // Big markets are deep: a full titan must be able to trade somewhere
        let value = 250_000.0 * (p.population / 1e6).powf(0.47);
        let shelves = std::array::from_fn(|i| {
            let g = &GOODS[i];
            let mut r = Rng(derive(p.seed, 0x600D + i as u64));
            let role = role(p.trade, p.faction, i);
            let (mut need, mut stock) = role.level();
            // Busy lanes level out differences
            let calm = 1.0 - 0.3 * busy;
            (need, stock) = (1.0 + (need - 1.0) * calm, 1.0 + (stock - 1.0) * calm);
            if !role.made() {
                need += 0.25 * far + 0.07 * p.danger as f64 + taste(p.faction, g.key);
            }
            // Forbidden goods fetch more where the law is close
            if g.legal[p.faction as usize] == Legal::Illegal {
                need += 0.3 * (3 - p.danger) as f64;
            }
            stock *= r.range(0.85, 1.15) as f64;
            let size = (value * (g.base / 300.0).powf(0.25) / g.base * r.range(0.75, 1.3) as f64).max(4.0);
            Shelf { role, price: g.base * r.range(0.96, 1.04) as f64, need, stock, size, need_now: need, stock_now: stock, mid: 0.0, trend: 0.0, own: 0.0, at: 0.0 }
        });
        let mut m = Market { profile: p, clock: 0.0, favour: 1.0, permit: true, shelves };
        m.advance(clock);
        m
    }

    /// Moves the market to another moment. Costs the same for a second or for a thousand hours.
    pub fn advance(&mut self, clock: f64) {
        self.clock = sound(clock);
        let (t, before) = (self.clock, (self.clock - 900.0).max(0.0));
        let (now, old) = (Shock::at(self.profile.system, t), Shock::at(self.profile.system, before));
        for i in 0..GOODS.len() {
            let (need, stock) = self.state(i, t, &now);
            let (need_old, stock_old) = self.state(i, before, &old);
            let own = self.own(i, t) - if self.shelves[i].at <= before { self.own(i, before) } else { 0.0 };
            let s = &mut self.shelves[i];
            (s.need_now, s.stock_now) = (need, stock);
            s.trend = (((need - need_old - stock + stock_old - own / s.size) * GOODS[i].bend).exp_m1() * 100.0) as f32;
            self.settle(i);
        }
    }

    /// Demand and stock at any time, without the pilot.
    fn state(&self, i: usize, t: f64, shocks: &[Option<Event>; 2]) -> (f64, f64) {
        let (s, seed) = (&self.shelves[i], derive(self.profile.seed, 0xD21F + i as u64));
        let mut need = s.need * (1.0 + 0.14 * wave(seed, t / 12_000.0));
        let mut stock = s.stock * (0.20 * wave(seed ^ 1, t / 8_000.0) + 0.10 * wave(seed ^ 2, t / 2_500.0)).exp();
        for e in shocks.iter().flatten() {
            let (more, left) = e.shock.effect(GOODS[i].key, s.role);
            need += more * e.force;
            stock *= 1.0 + (left - 1.0) * e.force;
        }
        // Nobody hauls more to a store that is already full
        (need.max(0.1), stock.min(need.max(0.1) + FULL - 0.1))
    }

    /// Own trades fade as other ships refill or empty the store, faster on a busy lane.
    fn own(&self, i: usize, t: f64) -> f64 {
        let s = &self.shelves[i];
        if s.own == 0.0 { 0.0 } else { s.own * (-(t - s.at).max(0.0) / (16_000.0 - 10_000.0 * busy(&self.profile))).exp() }
    }

    /// Works out the price once, so that a quote costs next to nothing.
    fn settle(&mut self, i: usize) {
        let own = self.own(i, self.clock);
        let s = &mut self.shelves[i];
        s.mid = s.price * (GOODS[i].bend * (s.need_now - s.stock_now - own / s.size)).exp();
    }
    /// Price in the middle, and the tonnage over which it grows by a factor e.
    fn curve(&self, i: usize) -> (f64, f64) {
        (self.shelves[i].mid, self.shelves[i].size / GOODS[i].bend)
    }
    fn favour(&self) -> f64 {
        if self.favour.is_finite() { self.favour.clamp(FAVOUR.0, FAVOUR.1) } else { 1.0 }
    }
    fn ask(&self, i: usize) -> f64 {
        self.curve(i).0 * (1.0 + SPREAD) * self.favour()
    }
    fn bid(&self, i: usize) -> f64 {
        self.curve(i).0 * (1.0 - SPREAD) / self.favour()
    }

    pub fn role(&self, good: usize) -> Supply {
        self.shelves.get(good).map_or(Supply::Never, |s| s.role)
    }
    pub fn law(&self, good: usize) -> Legal {
        GOODS.get(good).map_or(Legal::Legal, |g| g.legal[self.profile.faction as usize])
    }
    pub fn illegal(&self, good: usize) -> bool {
        self.law(good) == Legal::Illegal
    }

    fn open(&self, i: usize) -> bool {
        self.permit || self.law(i) != Legal::Restricted
    }
    /// Units for sale. Nothing for goods that the station needs itself, nor for forbidden goods where the law is close.
    fn stock(&self, i: usize) -> u32 {
        let Some(s) = self.shelves.get(i) else { return 0 };
        if !self.open(i) || !(s.role.made() || s.role == Supply::Little) || self.illegal(i) && self.profile.danger == 0 { 0 } else { self.store(i) }
    }
    fn store(&self, i: usize) -> u32 {
        ((self.shelves[i].stock_now * self.shelves[i].size + self.own(i, self.clock)).max(0.0) / GOODS[i].bulk as f64) as u32
    }
    /// Units that the station still takes.
    fn room(&self, i: usize) -> u32 {
        let Some(s) = self.shelves.get(i).filter(|s| s.role != Supply::Never && self.open(i)) else { return 0 };
        (((s.need_now + FULL - s.stock_now) * s.size - self.own(i, self.clock)).max(0.0) / GOODS[i].bulk as f64) as u32
    }

    pub fn quote(&self, good: usize) -> Quote {
        if good >= GOODS.len() {
            return Quote { buy: None, sell: None, stock: 0, demand: 0, trend: 0.0 };
        }
        let (stock, demand) = (self.stock(good), self.room(good));
        let store = if stock > 0 || self.shelves[good].role == Supply::Never { stock } else { self.store(good) };
        Quote { buy: (stock > 0).then(|| self.cost(good, 1)), sell: (demand > 0).then(|| self.value(good, 1)), stock: store, demand, trend: self.shelves[good].trend }
    }

    /// Price of a whole purchase. The price climbs while the store empties, so this is an integral, rounded up.
    pub fn cost(&self, good: usize, units: u32) -> i64 {
        if good >= GOODS.len() || units == 0 {
            return 0;
        }
        let (n, d) = (units as f64 * GOODS[good].bulk as f64, self.curve(good).1);
        ((self.ask(good) * d * (n / d).exp_m1()).ceil() as i64).max(1)
    }

    /// What a whole sale brings, rounded down. The price falls while the store fills.
    pub fn value(&self, good: usize, units: u32) -> i64 {
        if good >= GOODS.len() || units == 0 {
            return 0;
        }
        let (n, d) = (units as f64 * GOODS[good].bulk as f64, self.curve(good).1);
        (self.bid(good) * d * -(-n / d).exp_m1()).floor() as i64
    }

    /// The largest number of units for sale that this money can buy.
    pub fn afford(&self, good: usize, credits: i64) -> u32 {
        if good >= GOODS.len() || credits <= 0 {
            return 0;
        }
        let d = self.curve(good).1;
        let mut n = ((d * (credits as f64 / (self.ask(good) * d)).ln_1p() / GOODS[good].bulk as f64) as u32).min(self.stock(good));
        while n > 0 && self.cost(good, n) > credits {
            n -= 1;
        }
        n
    }

    /// Buys up to `units`, as far as stock and money go.
    pub fn buy(&mut self, good: usize, units: u32, credits: i64) -> Deal {
        let units = units.min(self.afford(good, credits));
        let deal = Deal { units, credits: self.cost(good, units) };
        self.shift(good, -(units as f64));
        deal
    }

    /// Sells up to `units`, as far as the station takes them.
    pub fn sell(&mut self, good: usize, units: u32) -> Deal {
        let units = units.min(self.room(good));
        let deal = Deal { units, credits: self.value(good, units) };
        self.shift(good, units as f64);
        deal
    }

    fn shift(&mut self, good: usize, units: f64) {
        if units != 0.0 && good < GOODS.len() {
            // Rounded, so that a saved game holds exactly the same numbers
            let own = ((self.own(good, self.clock) + units * GOODS[good].bulk as f64) * 1000.0).round() / 1000.0;
            (self.shelves[good].own, self.shelves[good].at) = (own, self.clock);
            self.settle(good);
        }
    }

    /// True when the pilot's trades no longer matter: such a market need not be saved.
    pub fn untouched(&self) -> bool {
        (0..GOODS.len()).all(|i| self.faded(i))
    }
    fn faded(&self, i: usize) -> bool {
        self.own(i, self.clock).abs() < self.shelves[i].size * 1e-4
    }

    /// Only the pilot's own trades: `good:tonnes:clock,...`. Everything else follows from the profile.
    pub fn encode(&self) -> String {
        let own: Vec<String> = (0..GOODS.len()).filter(|i| !self.faded(*i)).map(|i| format!("{}:{}:{}", GOODS[i].key, self.shelves[i].own, self.shelves[i].at)).collect();
        own.join(",")
    }

    pub fn decode(profile: Profile, clock: f64, s: &str) -> Option<Market> {
        let mut m = Market::new(profile, clock);
        for part in s.split(',').filter(|p| !p.is_empty()) {
            let mut f = part.split(':');
            let i = good_index(f.next()?)?;
            let mut num = || f.next()?.parse::<f64>().ok().filter(|v| v.is_finite() && v.abs() < 1e12);
            (m.shelves[i].own, m.shelves[i].at) = (num()?, num()?.max(0.0));
            if f.next().is_some() {
                return None;
            }
        }
        m.advance(clock);
        Some(m)
    }

    // --- Services ---

    /// Credits per tonne of ship fuel. Follows the hydrogen of this station.
    pub fn fuel_price(&self) -> f64 {
        let h = good_index("hydrogen").unwrap_or(0);
        40.0 * self.curve(h).0 / GOODS[h].base * self.favour()
    }
    pub fn fuel_cost(&self, tonnes: f64) -> i64 {
        (self.fuel_price() * tonnes.max(0.0)).ceil() as i64
    }
}

/// How much traffic a station sees, 0 to 1.
fn busy(p: &Profile) -> f64 {
    ((p.population.log10() - 4.0) / 5.0).clamp(0.0, 1.0) * (1.0 - 0.2 * p.danger as f64) * (1.0 - 0.6 * p.distance / (p.distance + 80.0))
}

/// Full repair of a hull costs this much times the damage, 0 to 1. Better grades use dearer parts.
pub fn repair_cost(hull: Hull, grade: Grade, damage: f32) -> i64 {
    let full = 600.0 * (hull.length() as f64 / 18.0).powf(1.8) * (1.0 + 0.45 * grade as usize as f64);
    if damage > 0.0 { (full * damage.min(1.0) as f64).ceil() as i64 } else { 0 }
}

/// Fee for one stay. `favour` as in `Market`.
pub fn docking_fee(hull: Hull, favour: f64) -> i64 {
    let favour = if favour.is_finite() { favour.clamp(0.5, 2.0) } else { 1.0 };
    (12.0 * (hull.length() as f64 / 18.0).powf(1.4) * favour).ceil() as i64
}

/// Salary of one crew member with a name, credits per hour of play.
pub fn salary(skill: Grade) -> i64 {
    [90, 140, 220, 360, 600, 1_000, 1_800, 3_000][skill as usize]
}

/// Wages of the ordinary crew without names, credits per hour of play.
pub fn wages(hull: Hull) -> i64 {
    [0, 0, 60, 1_500, 4_000, 11_000, 28_000, 80_000, 220_000, 650_000][hull as usize]
}

// --- Trade computer ---

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Route {
    /// Places in the list of markets.
    pub from: usize,
    pub to: usize,
    pub good: usize,
    pub units: u32,
    pub cost: i64,
    pub income: i64,
    pub profit: i64,
    pub per_tonne: f64,
}

/// The best single good from one market to another for this hold and this money.
fn best_good(a: &Market, b: &Market, good: usize, hold: u32, credits: i64) -> Option<(u32, i64, i64)> {
    let (ask, bid) = (a.ask(good), b.bid(good));
    if bid <= ask || a.illegal(good) || b.illegal(good) {
        return None;
    }
    // More units are worth it until the last one costs what it brings
    let best = (bid / ask).ln() / (1.0 / a.curve(good).1 + 1.0 / b.curve(good).1) / GOODS[good].bulk as f64;
    let n = (best as u32).max(1).min(hold / GOODS[good].bulk).min(a.stock(good)).min(b.room(good)).min(a.afford(good, credits));
    let (cost, income) = (a.cost(good, n), b.value(good, n));
    (n > 0 && income > cost).then_some((n, cost, income))
}

/// For a trade computer: routes with one legal good, the largest profit first. At most one good per pair of markets.
pub fn best_routes(markets: &[&Market], hold: u32, credits: i64) -> Vec<Route> {
    let mut all = vec![];
    for (from, a) in markets.iter().enumerate() {
        let goods: Vec<usize> = (0..GOODS.len()).filter(|g| a.stock(*g) > 0).collect();
        for (to, b) in markets.iter().enumerate().filter(|(to, _)| *to != from) {
            let best = goods.iter().filter_map(|&good| best_good(a, b, good, hold, credits).map(|(units, cost, income)| {
                let profit = income - cost;
                Route { from, to, good, units, cost, income, profit, per_tonne: profit as f64 / (units as f64 * GOODS[good].bulk as f64) }
            })).max_by_key(|r| r.profit);
            all.extend(best);
        }
    }
    all.sort_by(|a, b| b.profit.cmp(&a.profit));
    all
}

/// A mixed load for a large hold, in 64 steps: each step takes the good that earns most for the space and money it uses.
pub fn best_load(a: &Market, b: &Market, hold: u32, credits: i64) -> Vec<(usize, u32)> {
    let mut load = [0u32; 24];
    let (mut room, mut money) = (hold, credits);
    let step = (hold / 64).max(1);
    let goods: Vec<usize> = (0..GOODS.len()).filter(|g| a.stock(*g) > 0 && !a.illegal(*g) && !b.illegal(*g) && b.bid(*g) > a.ask(*g)).collect();
    while room > 0 && money > 0 {
        let best = goods.iter().filter_map(|&g| {
            let bulk = GOODS[g].bulk;
            let mut n = step.min(room / bulk).min(a.stock(g).saturating_sub(load[g])).min(b.room(g).saturating_sub(load[g]));
            let paid = a.cost(g, load[g]);
            let cost = |n: u32| a.cost(g, load[g] + n) - paid;
            while n > 0 && cost(n) > money {
                n /= 2;
            }
            let profit = b.value(g, load[g] + n) - b.value(g, load[g]) - cost(n);
            (n > 0 && profit > 0).then(|| (g, n, cost(n), profit as f64 / ((n * bulk) as f64 / room as f64 + cost(n) as f64 / money as f64)))
        }).max_by(|a, b| a.3.total_cmp(&b.3));
        let Some((g, n, cost, _)) = best else { break };
        load[g] += n;
        room -= n * GOODS[g].bulk;
        money -= cost;
    }
    (0..GOODS.len()).filter(|g| load[*g] > 0).map(|g| (g, load[g])).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn profile(seed: u64) -> Profile {
        let mut r = Rng(derive(seed, 1));
        Profile {
            seed, system: derive(seed / 4, 9), trade: r.pick(&Trade::ALL), faction: r.pick(&[Faction::Human, Faction::Human, Faction::Augmented, Faction::Synthetic]),
            population: 10f64.powf(r.range(4.0, 7.5) as f64), danger: r.below(4) as u8, distance: r.range(0.0, 150.0) as f64,
        }
    }
    fn world(n: u64, clock: f64) -> Vec<Market> {
        (0..n).map(|i| Market::new(profile(100 + i), clock)).collect()
    }

    #[test]
    fn goods_and_chains() {
        let keys = "food water oxygen hydrogen ore minerals metals polymers machinery robots ship_parts computers superconductors medicine textiles luxury weapons data_cores bio_samples artifacts antimatter helium3 contraband isotopes";
        assert!(GOODS.iter().map(|g| g.key).eq(keys.split(' ')));
        for (i, g) in GOODS.iter().enumerate() {
            assert!(g.base >= 60.0 && g.base <= 60_000.0 && g.about.len() <= 60);
            assert!(Trade::ALL.iter().any(|t| role(*t, Faction::Human, i).made()), "nobody makes {}", g.key);
            assert!(Trade::ALL.iter().any(|t| role(*t, Faction::Human, i).wanted()), "nobody needs {}", g.key);
        }
        for t in Trade::ALL {
            for f in Faction::ALL {
                let count = |k: fn(Supply) -> bool| (0..24).filter(|i| k(role(t, f, *i))).count();
                assert!(count(Supply::made) >= 2 && count(Supply::wanted) >= 3, "{t:?} {f:?} {} {}", count(Supply::made), count(Supply::wanted));
            }
        }
        let is = |t, f, k| role(t, f, good_index(k).unwrap());
        assert!(is(Trade::Mining, Faction::Human, "ore").made() && is(Trade::Refinery, Faction::Human, "ore").wanted());
        assert!(is(Trade::Refinery, Faction::Human, "metals").made() && is(Trade::Industry, Faction::Human, "metals").wanted());
        assert!(is(Trade::Industry, Faction::Human, "ship_parts").made() && is(Trade::Military, Faction::Human, "ship_parts").wanted());
        for t in Trade::ALL {
            assert!(!is(t, Faction::Synthetic, "food").wanted() && !is(t, Faction::Synthetic, "medicine").wanted());
            assert!(is(t, Faction::Synthetic, "data_cores") != Supply::Never);
        }
    }

    #[test]
    fn prices_stay_sane_over_a_thousand_hours() {
        let mut markets = world(60, 0.0);
        let (mut low, mut high) = (f64::MAX, 0f64);
        for h in 0..1000 {
            for m in &mut markets {
                let old: Vec<f64> = (0..24).map(|g| m.curve(g).0).collect();
                m.advance(h as f64 * 3600.0);
                for g in 0..24 {
                    let q = m.quote(g);
                    let k = m.curve(g).0 / GOODS[g].base;
                    (low, high) = (low.min(k), high.max(k));
                    assert!(q.buy.is_none_or(|p| p > 0) && q.sell.is_none_or(|p| p > 0) && q.trend.is_finite());
                    if let (Some(b), Some(s)) = (q.buy, q.sell) { assert!(s < b) }
                }
                // Smooth: one second later nearly nothing has changed
                m.advance(h as f64 * 3600.0 + 1.0);
                assert!((0..24).all(|g| old[g] > 0.0));
                let now: Vec<f64> = (0..24).map(|g| m.curve(g).0).collect();
                m.advance(h as f64 * 3600.0 + 2.0);
                assert!((0..24).all(|g| (m.curve(g).0 / now[g] - 1.0).abs() < 0.003));
            }
        }
        println!("price over base: {low:.2} to {high:.2}");
        assert!(low > 0.5 && high < 3.6);
        // No slow creep: the average of the last hundred hours is the average of the first
        let mean = |from: usize| { let (mut s, mut n) = (0.0, 0.0); for h in from..from + 100 { for m in world(60, h as f64 * 3600.0) { for g in 0..24 { s += m.curve(g).0 / GOODS[g].base; n += 1.0; } } } s / n };
        let (a, b) = (mean(0), mean(900));
        println!("mean {a:.3} then {b:.3}");
        assert!((a / b - 1.0).abs() < 0.02);
    }

    #[test]
    fn no_money_machine() {
        let mut r = Rng(5);
        for (i, mut m) in world(200, 7_777.0).into_iter().enumerate() {
            m.favour = [1.0, 0.0, 0.975, 1.2, f64::NAN][i % 5];
            for g in 0..24 {
                // Any order of purchases and sales that ends with the same cargo loses
                let (mut money, mut cargo) = (0i64, 0u32);
                for _ in 0..30 {
                    if r.chance(0.5) {
                        let n = [1, 3, 50, 100_000][r.below(4)];
                        let want = m.quote(g);
                        let d = m.buy(g, n, 1 << 50);
                        assert!(d.units <= want.stock);
                        money -= d.credits;
                        cargo += d.units;
                    } else {
                        let d = m.sell(g, cargo.min(1 + r.below(200) as u32));
                        money += d.credits;
                        cargo -= d.units;
                    }
                }
                let back = m.sell(g, cargo);
                assert!(money + back.credits <= 0, "{} earned {}", GOODS[g].key, money + back.credits);
                if back.units == cargo && money != 0 { assert!(money + back.credits < 0) }
            }
        }
    }

    #[test]
    fn waiting_does_not_pay_for_pumping() {
        // Buy everything, wait until the store has recovered, sell into it again: still a loss while the market is quiet
        for mut m in world(200, 0.0) {
            let quiet = (0..200).map(|k| k as f64 * 3600.0).find(|t| (0..10).all(|k| Shock::at(m.profile.system, t + k as f64 * 3600.0) == [None, None]));
            let Some(t) = quiet else { continue };
            for g in 0..24 {
                m.advance(t);
                let d = m.buy(g, u32::MAX, 1 << 50);
                m.advance(t + 1800.0);
                let mut back = m.sell(g, d.units);
                for k in 2..18 {
                    m.advance(t + 1800.0 * k as f64);
                    let more = m.sell(g, d.units - back.units);
                    back = Deal { units: back.units + more.units, credits: back.credits + more.credits };
                }
                assert!(back.credits <= d.credits, "{} {} {}", GOODS[g].key, d.credits, back.credits);
            }
        }
    }

    #[test]
    fn big_deals_move_the_price() {
        let mut m = Market::new(Profile { seed: 4, system: 4, trade: Trade::Refinery, faction: Faction::Human, population: 1e9, danger: 0, distance: 5.0 }, 100.0);
        let g = good_index("metals").unwrap();
        let first = m.quote(g).buy.unwrap();
        let (one, many) = (m.cost(g, 1), m.cost(g, 20_000));
        assert!(many > one * 20_000 / 100 * 104, "{one} {many}");
        let d = m.buy(g, 20_000, i64::MAX / 4);
        assert_eq!(d, Deal { units: 20_000, credits: many });
        assert!(m.quote(g).buy.unwrap() > first && m.quote(g).stock < 60_000);
        // Two halves cost what the whole costs
        let mut n = Market::new(m.profile, 100.0);
        let halves = n.buy(g, 10_000, i64::MAX / 4).credits + n.buy(g, 10_000, i64::MAX / 4).credits;
        assert!((halves - many).abs() <= 2);
        // After a day of play nobody remembers
        m.advance(100.0 + 86_400.0);
        n = Market::new(m.profile, 100.0 + 86_400.0);
        assert!((m.quote(g).buy.unwrap() - n.quote(g).buy.unwrap()).abs() <= 1 && m.untouched());
    }

    #[test]
    fn same_seed_same_market_and_saves() {
        for i in 0..100 {
            let t = i as f64 * 1234.5;
            let (mut a, b) = (Market::new(profile(i), 0.0), Market::new(profile(i), t));
            a.advance(1e7);
            a.advance(t);
            assert_eq!(a, b);
            assert_eq!(a.encode(), "");
            for g in 0..24 { a.buy(g, 7, 1 << 40); a.sell(g, 3); }
            a.advance(t + 500.0);
            let s = a.encode();
            assert!(!s.contains(['\n', '=']));
            let c = Market::decode(profile(i), t + 500.0, &s).unwrap();
            for g in 0..24 { assert_eq!(a.quote(g), c.quote(g)) }
            assert_eq!(c.encode(), s);
        }
        for bad in ["x", "food:1", "food:nan:0", "food:1:2:3", "::", "nothing:1:1"] { assert!(Market::decode(profile(1), 0.0, bad).is_none(), "{bad}") }
        for t in [f64::NAN, f64::INFINITY, -5.0, 1e300] { Market::new(profile(1), t); news("Sol", 1, t); }
        let odd = Market::new(Profile { population: f64::NAN, distance: -1.0, danger: 200, ..profile(3) }, 0.0);
        assert!(odd.quote(99).buy.is_none() && odd.cost(99, 1) == 0);
    }

    #[test]
    fn shocks_change_prices_and_make_news() {
        let (mut seen, mut hours) = ([0; 8], 0);
        for s in 0..40u64 {
            for h in 0..200 {
                let t = h as f64 * 3600.0;
                let e = Shock::at(s, t);
                for e in e.iter().flatten() { seen[e.shock as usize] += 1 }
                hours += e.iter().flatten().count().min(1);
                let n = news("Epsilon Eridani", s, t);
                assert!(n.len() >= e.iter().flatten().count() && n.iter().all(|l| l.contains("Epsilon Eridani") && l.chars().count() < 130));
            }
        }
        println!("shocks {seen:?}, active {:.0}% of the time", hours as f64 / 80.0);
        assert!(seen.iter().all(|n| *n > 50));
        // A plague doubles what a farm colony pays for medicine
        let g = good_index("medicine").unwrap();
        let (sys, t) = (0..500u64).flat_map(|s| (0..40).map(move |h| (s, h as f64 * 1800.0))).find(|(s, t)| Shock::at(*s, *t).iter().flatten().any(|e| e.shock == Shock::Plague && e.force > 0.95)).unwrap();
        let p = Profile { seed: 8, system: sys, trade: Trade::Agriculture, faction: Faction::Human, population: 1e6, danger: 0, distance: 10.0 };
        let calm = (0..500u64).find(|s| Shock::at(*s, t) == [None, None]).unwrap();
        let (a, b) = (Market::new(p, t).quote(g).sell.unwrap(), Market::new(Profile { system: calm, ..p }, t).quote(g).sell.unwrap());
        println!("medicine {b} then {a}");
        assert!(a as f64 > b as f64 * 1.45);
    }

    /// A greedy trader who always takes the best load to one of a few neighbours.
    fn career(seed: u64, hold: u32, start: i64, people: f64, neighbours: usize, runs: usize) -> (Vec<i64>, i64) {
        let mut r = Rng(seed);
        let mut all: Vec<Market> = world(12, 0.0).into_iter().enumerate().map(|(i, m)| Market::new(Profile { population: people * 10f64.powf(r.range(-0.5, 0.5) as f64), trade: Trade::ALL[(i + seed as usize) % 9], seed: seed * 100 + i as u64, ..m.profile }, 0.0)).collect();
        let (mut at, mut money, mut gains) = (0, start, vec![]);
        for run in 0..runs {
            let t = run as f64 * 900.0;
            all.iter_mut().for_each(|m| m.advance(t));
            let near: Vec<usize> = (1..=neighbours).map(|_| (at + 1 + r.below(11)) % 12).collect();
            let worth = |to: usize| { let l = best_load(&all[at], &all[to], hold, money); (l.iter().map(|(g, n)| all[to].value(*g, *n) - all[at].cost(*g, *n)).sum::<i64>(), l, to) };
            let Some((_, load, to)) = near.into_iter().map(worth).max_by_key(|w| w.0) else { break };
            let before = money;
            for (g, n) in &load {
                let d = all[at].buy(*g, *n, money);
                assert_eq!(d.units, *n);
                money -= d.credits;
            }
            all[to].advance(t + 600.0);
            for (g, n) in load { money += all[to].sell(g, n).credits; }
            assert!(money >= 0);
            gains.push(money - before);
            at = to;
        }
        (gains, money)
    }

    #[test]
    fn careers_are_balanced() {
        let mid = |mut v: Vec<i64>| { v.sort(); (v[v.len() / 10], v[v.len() / 2], v[v.len() * 9 / 10]) };
        // A new pilot: always the same purse, one run
        let first: Vec<i64> = (0..300).flat_map(|s| career(s, 8, 1_500, 1e6, 3, 1).0).collect();
        let small = mid(first);
        println!("new pilot, first run: {small:?}");
        assert!(small.0 >= 250 && small.1 >= 400 && small.1 <= 1_500 && small.2 <= 1_900);
        let (g, end) = career(3, 8, 1_500, 1e6, 3, 200);
        println!("new pilot after 200 runs: {end}, last runs {:?}", mid(g[100..].to_vec()));
        for (hold, start, people, name, low, high) in [(1_000, 2_000_000, 3e6, "freighter", 20_000, 200_000), (200_000, 2_000_000_000, 3e9, "titan", 1_000_000, 60_000_000)] {
            let (g, end) = career(7, hold, start, people, 3, 200);
            let m = mid(g);
            println!("{name}: {m:?}, end {end}");
            assert!(m.1 >= low && m.1 <= high, "{name}");
        }
    }

    #[test]
    fn trade_computer_finds_what_it_promises() {
        let mut w = world(20, 5_000.0);
        let routes = best_routes(&w.iter().collect::<Vec<_>>(), 40, 50_000);
        assert!(routes.len() > 50 && routes.windows(2).all(|p| p[0].profit >= p[1].profit));
        for r in routes.iter().take(50) {
            assert!(r.units <= 40 && r.cost <= 50_000 && r.profit == r.income - r.cost && r.profit > 0);
        }
        w.iter_mut().for_each(|m| m.permit = false);
        assert!(best_routes(&w.iter().collect::<Vec<_>>(), 40, 5_000_000).iter().all(|r| w[r.from].law(r.good) == Legal::Legal && w[r.to].law(r.good) == Legal::Legal));
        w.iter_mut().for_each(|m| m.permit = true);
        let r = routes[0];
        assert_eq!(w[r.from].buy(r.good, r.units, 50_000), Deal { units: r.units, credits: r.cost });
        assert_eq!(w[r.to].sell(r.good, r.units), Deal { units: r.units, credits: r.income });
        assert!(best_routes(&[], 10, 10).is_empty() && best_routes(&[&w[0]], 10, 10).is_empty());
    }

    #[test]
    fn services_scale_with_the_hull() {
        let m = Market::new(profile(2), 0.0);
        assert!(m.fuel_price() > 15.0 && m.fuel_price() < 90.0 && m.fuel_cost(0.0) == 0);
        for h in Hull::ALL.windows(2) {
            assert!(docking_fee(h[0], 1.0) < docking_fee(h[1], 1.0) && repair_cost(h[0], Grade::E, 0.5) < repair_cost(h[1], Grade::E, 0.5) && wages(h[0]) <= wages(h[1]));
        }
        println!("dock fighter {} freighter {} titan {}", docking_fee(Hull::Fighter, 1.0), docking_fee(Hull::Freighter, 1.0), docking_fee(Hull::Titan, 1.0));
        assert_eq!(repair_cost(Hull::Titan, Grade::A, f32::NAN), 0);
    }

    #[test]
    fn fast_enough() {
        let mut w = world(60, 0.0);
        let t = std::time::Instant::now();
        let mut sum = 0;
        for k in 0..100 { for m in &mut w { m.advance(k as f64 * 60.0); for g in 0..24 { sum += m.quote(g).sell.unwrap_or(0) } } }
        let each = t.elapsed().as_secs_f64() * 1e6 / 6_000.0;
        let t = std::time::Instant::now();
        let n = best_routes(&w.iter().collect::<Vec<_>>(), 100, 1_000_000).len();
        println!("advance and 24 quotes: {each:.1} us per station; {n} routes in {:.1} ms ({sum})", t.elapsed().as_secs_f64() * 1e3);
        assert!(each < 200.0);
    }
}
