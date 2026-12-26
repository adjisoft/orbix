//! Random events: small stories with choices, and the director that decides when one happens. Pure rules, no drawing.
//!
//! The book at the end of this file holds every event. `Director::tick` hands one out, the player picks a choice,
//! `resolve` rolls the outcome, the game applies its effects and tells the director with `settle`.

use crate::kinds::{Faction, Grade, Hull, Tech};
use crate::rng::Rng;

/// Where the player is, as far as stories care. The most special place wins: a black hole before open space.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Place { Cruise, NearStation, NearPlanet, NearStar, NearBlackHole, NearNebula, Arrival, Surface, DeepSpace }

impl Place {
    pub const ALL: [Place; 9] = [Place::Cruise, Place::NearStation, Place::NearPlanet, Place::NearStar, Place::NearBlackHole, Place::NearNebula, Place::Arrival, Place::Surface, Place::DeepSpace];
    /// Mean wait for an event once the quiet time is over, seconds. Rare and short visits get theirs sooner.
    fn wait(self) -> f32 {
        [50.0, 70.0, 45.0, 30.0, 14.0, 16.0, 10.0, 40.0, 35.0][self as usize]
    }
}

/// What the director and the needs of a choice look at.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Scene {
    pub place: Place,
    /// 0 is safe, 3 is lawless.
    pub danger: u8,
    /// Who rules here.
    pub faction: Faction,
    pub hull: Hull,
    /// Free tonnes in the hold.
    pub cargo: u32,
    pub credits: i64,
    /// Share of the tank, 0 to 1.
    pub fuel: f32,
    /// An uncharted (procedural) system.
    pub made: bool,
    /// Standing with each faction, -100 to 100, in the order of `Faction::ALL`.
    pub standing: [i32; 3],
}

impl Scene {
    /// Small craft fly alone; from a sloop on there is somebody else aboard.
    pub fn crewed(&self) -> bool {
        self.hull >= Hull::Sloop
    }
}

/// Who talks, so that a portrait can be shown. `Unknown` has no face.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Role { Captain, Trader, Police, Customs, Pirate, Smuggler, Military, Engineer, Medic, Scientist, Refugee, Miner, Controller, Racer, Diplomat, Crew, Unknown }

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Speaker { pub role: Role, pub faction: Faction }

#[derive(Clone, PartialEq, Debug)]
pub struct Event {
    pub key: &'static str,
    pub title: &'static str,
    pub speaker: Option<Speaker>,
    /// May hold placeholders, see `fill`.
    pub text: &'static str,
    pub choices: Vec<Choice>,
    /// Same number through all steps of a chain: derive names from it and the same person comes back.
    pub seed: u64,
}

#[derive(Clone, PartialEq, Debug)]
pub struct Choice { pub label: &'static str, pub needs: Vec<Need>, pub results: Vec<(u32, Outcome)> }

/// What a choice asks for before it can be taken.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Need {
    Credits(i64),
    /// Free tonnes in the hold.
    Room(u32),
    /// Tonnes of a good aboard.
    Goods(&'static str, u32),
    /// Share of the tank.
    Fuel(f32),
    Standing(Faction, i32),
    Crew,
}

#[derive(Clone, PartialEq, Debug)]
pub struct Outcome { pub text: String, pub effects: Vec<Effect> }

#[derive(Clone, PartialEq, Debug)]
pub enum Effect {
    Credits(i64),
    /// Share of the tank.
    Fuel(f32),
    /// Share of the full hull. Events never kill: the game keeps at least a sliver.
    Hull(f32),
    /// Share of the full shield.
    Shield(f32),
    /// Share of the heat limit.
    Heat(f32),
    /// Goods key and tonnes, negative when they leave the hold.
    Cargo(&'static str, i32),
    Standing(Faction, i32),
    /// Ships that appear close by. In supercruise they pull the player out first.
    SpawnPirates(u32),
    SpawnTraders(u32),
    SpawnPolice(u32),
    /// A line for the journal.
    Clue(String),
    /// A module of this grade, of any kind the game likes.
    Module { grade: Grade, tech: Tech },
    /// Points of experience for one member of the crew, negative when somebody suffers.
    CrewSkill(i32),
    /// Another event, this many seconds from now. `Director::settle` takes care of it.
    Follow(&'static str, f32),
    /// Something hidden in this system appears on the map.
    Reveal,
    /// A price on the player's head.
    Bounty(i64),
}

/// Names of the goods inside a sentence.
pub const GOODS: [(&str, &str); 24] = [
    ("food", "food"), ("water", "water"), ("oxygen", "oxygen"), ("hydrogen", "hydrogen"), ("ore", "metal ore"), ("minerals", "rare minerals"),
    ("metals", "refined metals"), ("polymers", "polymers"), ("machinery", "machinery"), ("robots", "robots"), ("ship_parts", "ship parts"), ("computers", "computers"),
    ("superconductors", "superconductors"), ("medicine", "medicine"), ("textiles", "textiles"), ("luxury", "luxury goods"), ("weapons", "weapons"), ("data_cores", "data cores"),
    ("bio_samples", "bio samples"), ("artifacts", "artifacts"), ("antimatter", "antimatter"), ("helium3", "helium-3"), ("contraband", "contraband"), ("isotopes", "isotopes"),
];

pub fn good_name(key: &str) -> &'static str {
    GOODS.iter().find(|g| g.0 == key).map_or("goods", |g| g.1)
}

impl Need {
    /// `have` tells how many tonnes of a good are aboard.
    pub fn met(&self, s: &Scene, have: &dyn Fn(&str) -> u32) -> bool {
        match *self {
            Need::Credits(n) => s.credits >= n,
            Need::Room(n) => s.cargo >= n,
            Need::Goods(k, n) => have(k) >= n,
            Need::Fuel(f) => s.fuel >= f,
            Need::Standing(f, n) => s.standing[f as usize] >= n,
            Need::Crew => s.crewed(),
        }
    }
    /// Short reason to show on a choice that is closed.
    pub fn text(&self) -> String {
        match *self {
            Need::Credits(n) => format!("Needs {n} cr"),
            Need::Room(n) => format!("Needs {n} t of free hold"),
            Need::Goods(k, n) => format!("Needs {n} t of {}", good_name(k)),
            Need::Fuel(f) => format!("Needs {:.0}% fuel", f * 100.0),
            Need::Standing(f, n) => format!("Needs standing {n} with {}", f.name()),
            Need::Crew => "Needs a crew".into(),
        }
    }
}

impl Choice {
    /// The first need that is not met, or `None` when the choice is open. Every event has at least one choice without needs.
    pub fn blocked(&self, s: &Scene, have: &dyn Fn(&str) -> u32) -> Option<String> {
        self.needs.iter().find(|n| !n.met(s, have)).map(Need::text)
    }
}

impl Effect {
    /// Short label for the result card, such as `+420 cr`. `None` for what the player should find out alone.
    pub fn text(&self) -> Option<String> {
        let share = |name: &str, v: f32| Some(format!("{name} {:+.0}%", v * 100.0));
        match self {
            Effect::Credits(n) => Some(format!("{n:+} cr")),
            Effect::Fuel(v) => share("Fuel", *v),
            Effect::Hull(v) => share("Hull", *v),
            Effect::Shield(v) => share("Shield", *v),
            Effect::Heat(v) => share("Heat", *v),
            Effect::Cargo(k, n) => Some(format!("{n:+} t {}", good_name(k))),
            Effect::Standing(f, n) => Some(format!("{} {n:+}", f.name())),
            Effect::SpawnPirates(_) => Some("Hostile contacts".into()),
            Effect::SpawnPolice(_) => Some("Police contacts".into()),
            Effect::Clue(_) => Some("New journal entry".into()),
            Effect::Module { grade, tech } => Some(format!("Module, grade {} {}", grade.name(), tech.name())),
            Effect::CrewSkill(n) => Some(if *n < 0 { "Crew morale suffers" } else { "Crew gains experience" }.into()),
            Effect::Reveal => Some("Map updated".into()),
            Effect::Bounty(n) => Some(format!("Bounty +{n} cr")),
            Effect::SpawnTraders(_) | Effect::Follow(..) => None,
        }
    }
}

/// What stands behind the placeholders. `name` and `ship` are always the other person and the other ship, never the player.
#[derive(Clone, Default, PartialEq, Debug)]
pub struct Names { pub name: String, pub ship: String, pub station: String, pub planet: String, pub star: String, pub good: String, pub n: i64 }

/// Puts names into a text. Unknown placeholders stay as they are.
pub fn fill(text: &str, names: &Names) -> String {
    let mut out = String::with_capacity(text.len() + 32);
    let mut rest = text;
    while let Some(a) = rest.find('{') {
        out.push_str(&rest[..a]);
        rest = &rest[a..];
        let Some(b) = rest.find('}') else { break };
        match &rest[1..b] {
            "name" => out.push_str(&names.name),
            "ship" => out.push_str(&names.ship),
            "station" => out.push_str(&names.station),
            "planet" => out.push_str(&names.planet),
            "star" => out.push_str(&names.star),
            "good" => out.push_str(&names.good),
            "n" => out.push_str(&names.n.to_string()),
            _ => out.push_str(&rest[..=b]),
        }
        rest = &rest[b + 1..];
    }
    out + rest
}

/// Rolls what comes of a choice. `{n}` and `{good}` are filled here; the other names are left to the game.
/// Never fails: a choice that does not exist gives an empty outcome.
pub fn resolve(event: &Event, choice: usize, scene: &Scene, rng: &mut Rng) -> Outcome {
    let nothing = || Outcome { text: "Nothing comes of it.".into(), effects: vec![] };
    let Some(c) = event.choices.get(choice) else { return nothing() };
    let total: u32 = c.results.iter().map(|r| r.0).sum();
    if total == 0 {
        return nothing();
    }
    let mut roll = rng.below(total as usize) as u32;
    let Some((_, o)) = c.results.iter().find(|r| { let hit = roll < r.0; roll = roll.saturating_sub(r.0); hit }) else { return nothing() };
    let mut o = o.clone();
    for e in &mut o.effects {
        match e {
            // Dangerous places pay better, and no two rewards are quite the same
            Effect::Credits(n) if *n > 0 => *n = ((*n as f32 * (1.0 + 0.15 * scene.danger.min(3) as f32) * rng.range(0.85, 1.15) / 10.0).round() as i64 * 10).max(10),
            Effect::Credits(n) => *n = (*n).max(-scene.credits.max(0)),
            // Nobody is left with a dry tank by a story
            Effect::Fuel(v) if *v < 0.0 => *v = v.max(-(scene.fuel - 0.08).max(0.0)),
            Effect::Cargo(_, n) if *n > 0 => *n = (*n).min(scene.cargo.min(i32::MAX as u32) as i32),
            _ => {}
        }
    }
    let n = o.effects.iter().find_map(|e| match e { Effect::Credits(n) | Effect::Bounty(n) => Some(n.abs()), Effect::Cargo(_, n) => Some(n.abs() as i64), _ => None });
    let good = o.effects.iter().find_map(|e| if let Effect::Cargo(k, _) = e { Some(good_name(k)) } else { None });
    if let Some(n) = n {
        o.text = o.text.replace("{n}", &n.to_string());
    }
    if let Some(g) = good {
        o.text = o.text.replace("{good}", g);
    }
    o.effects.retain(|e| !matches!(e, Effect::Credits(0) | Effect::Cargo(_, 0)));
    o
}

/// The event with this key as it would look here.
pub fn event(key: &str, scene: &Scene, seed: u64) -> Option<Event> {
    find(key).map(|d| d.build(scene, seed))
}

/// Every key in the book.
pub fn keys() -> impl Iterator<Item = &'static str> {
    BOOK.iter().map(|d| d.key)
}

// --- Rhythm ---

/// Least time between any two events, follow-ups included.
const BREATH: f32 = 90.0;
/// Quiet time after an event, before danger shortens it.
const QUIET: (f32, f32) = (210.0, 460.0);
/// So many other events must pass before one returns, and so many before it is as likely as a fresh one.
const NEVER: usize = 14;
const MEMORY: usize = 44;

/// Decides when something happens and remembers what already did.
#[derive(Clone, PartialEq, Debug)]
pub struct Director {
    since: f32,
    quiet: f32,
    /// Latest last.
    seen: Vec<&'static str>,
    /// Stories that happen once in a career.
    done: Vec<&'static str>,
    /// Follow-ups: key, seconds left, seed of the chain.
    queue: Vec<(&'static str, f32, u64)>,
}

impl Default for Director {
    fn default() -> Self {
        Director::new()
    }
}

impl Director {
    pub fn new() -> Director {
        Director { since: 0.0, quiet: 200.0, seen: vec![], done: vec![], queue: vec![] }
    }
    /// Call while the player flies or drives, not while docked, dead, fighting or reading an event.
    pub fn tick(&mut self, dt: f32, scene: &Scene, rng: &mut Rng) -> Option<Event> {
        let dt = if dt.is_finite() { dt.clamp(0.0, 3600.0) } else { 0.0 };
        self.since = (self.since + dt).min(1e6);
        self.quiet = (self.quiet - dt).max(0.0);
        self.queue.iter_mut().for_each(|q| q.1 = (q.1 - dt).max(0.0));
        if self.since < BREATH {
            return None;
        }
        // A promised visit comes first, as soon as the place suits it
        if let Some(i) = self.queue.iter().position(|q| q.1 <= 0.0 && find(q.0).is_some_and(|d| d.fits(scene))) {
            let (key, _, seed) = self.queue.remove(i);
            return find(key).map(|d| self.start(d, scene, seed, rng));
        }
        if self.quiet > 0.0 || !rng.chance(1.0 - (-dt / scene.place.wait()).exp()) {
            return None;
        }
        let weights: Vec<f32> = BOOK.iter().map(|d| self.weight(d, scene)).collect();
        let mut roll = rng.unit() * weights.iter().sum::<f32>();
        let d = BOOK.iter().zip(&weights).find(|(_, w)| { roll -= **w; **w > 0.0 && roll < 0.0 })?.0;
        let seed = rng.next();
        Some(self.start(d, scene, seed, rng))
    }
    fn weight(&self, d: &Def, scene: &Scene) -> f32 {
        if d.chain || !d.fits(scene) || !(d.danger.0..=d.danger.1).contains(&scene.danger.min(3)) || self.done.contains(&d.key) {
            return 0.0;
        }
        // A chain does not begin twice at the same time
        if d.follows().any(|k| self.queue.iter().any(|q| q.0 == k)) {
            return 0.0;
        }
        let age = self.seen.iter().rev().position(|k| *k == d.key);
        d.weight as f32 * age.map_or(1.0, |n| if n < NEVER { 0.0 } else { 0.15 + 0.6 * (n - NEVER) as f32 / (MEMORY - NEVER) as f32 })
    }
    fn start(&mut self, d: &'static Def, scene: &Scene, seed: u64, rng: &mut Rng) -> Event {
        self.since = 0.0;
        self.quiet = rng.range(QUIET.0, QUIET.1) * (1.0 - 0.1 * scene.danger.min(3) as f32);
        self.seen.push(d.key);
        if self.seen.len() > MEMORY {
            self.seen.remove(0);
        }
        if d.once && !self.done.contains(&d.key) {
            self.done.push(d.key);
        }
        d.build(scene, seed)
    }
    /// Takes note of the follow-ups in an outcome. Call it once after `resolve`.
    pub fn settle(&mut self, event: &Event, outcome: &Outcome) {
        for e in &outcome.effects {
            if let Effect::Follow(key, after) = e {
                if let Some(d) = find(key).filter(|d| !self.queue.iter().any(|q| q.0 == d.key)) {
                    self.queue.push((d.key, after.max(0.0), event.seed));
                }
            }
        }
    }
    /// Nothing new for at least this long, for example after a fight.
    pub fn hush(&mut self, seconds: f32) {
        if seconds.is_finite() {
            self.quiet = self.quiet.max(seconds.min(3600.0));
        }
    }
    pub fn encode(&self) -> String {
        let q: Vec<String> = self.queue.iter().map(|(k, t, s)| format!("{k}:{t:.0}:{s}")).collect();
        format!("1;{:.0};{:.0};{};{};{}", self.since, self.quiet, self.seen.join(","), self.done.join(","), q.join(","))
    }
    /// Events that a newer version no longer knows are left out.
    pub fn decode(s: &str) -> Option<Director> {
        let v: Vec<&str> = s.trim().split(';').collect();
        let &["1", since, quiet, seen, done, queue] = v.as_slice() else { return None };
        let num = |t: &str| t.parse::<f32>().ok().filter(|v| v.is_finite()).map(|v| v.clamp(0.0, 1e6));
        let known = |t: &str| t.split(',').filter_map(|k| find(k).map(|d| d.key)).collect::<Vec<_>>();
        let mut seen = known(seen);
        seen.drain(..seen.len().saturating_sub(MEMORY));
        let mut done = known(done);
        done.dedup();
        let queue = queue.split(',').filter_map(|q| {
            let mut p = q.split(':');
            Some((find(p.next()?)?.key, num(p.next()?)?, p.next()?.parse().ok()?))
        }).take(BOOK.len()).collect();
        Some(Director { since: num(since)?, quiet: num(quiet)?, seen, done, queue })
    }
}

// --- How the book is written ---

/// An event as written, before the faction that rules here is filled in.
struct Def {
    key: &'static str,
    title: &'static str,
    text: &'static str,
    places: &'static [Place],
    choices: &'static [Pick],
    /// Role, and the faction unless it is the one that rules here.
    speaker: Option<(Role, Option<Faction>)>,
    danger: (u8, u8),
    weight: u32,
    /// Happens once in a career.
    once: bool,
    /// Only comes as a follow-up.
    chain: bool,
    when: &'static [When],
}
struct Pick { label: &'static str, needs: &'static [Nx], results: &'static [Res] }
struct Res { weight: u32, text: &'static str, fx: &'static [Fx] }

/// Conditions beyond place and danger.
#[derive(Clone, Copy)]
enum When { LowFuel, Fuelled, Crewed, Made, Liked(i32), Disliked(i32), Rule(Faction) }

#[derive(Clone, Copy)]
enum Nx { Pay(i64), Room(u32), Has(&'static str, u32), Spare(f32), Trust(i32), Hands }

/// Effects as written; `Here` means the faction that rules here.
#[derive(Clone, Copy)]
enum Fx {
    Cr(i64), Fuel(f32), Hull(f32), Shield(f32), Heat(f32), Cargo(&'static str, i32), Here(i32), Std(Faction, i32), Pirates(u32), Traders(u32), Police(u32),
    Clue(&'static str), Module(Grade, Tech), Skill(i32), Follow(&'static str, f32), Reveal, Bounty(i64),
}

fn find(key: &str) -> Option<&'static Def> {
    BOOK.iter().find(|d| d.key == key)
}

impl Def {
    const fn by(mut self, role: Role) -> Def {
        self.speaker = Some((role, None));
        self
    }
    const fn of(mut self, role: Role, f: Faction) -> Def {
        self.speaker = Some((role, Some(f)));
        self
    }
    const fn danger(mut self, a: u8, b: u8) -> Def {
        self.danger = (a, b);
        self
    }
    const fn weight(mut self, w: u32) -> Def {
        self.weight = w;
        self
    }
    const fn once(mut self) -> Def {
        self.once = true;
        self
    }
    const fn chain(mut self) -> Def {
        self.chain = true;
        self
    }
    const fn when(mut self, w: &'static [When]) -> Def {
        self.when = w;
        self
    }
    fn fits(&self, s: &Scene) -> bool {
        let here = s.standing[s.faction as usize];
        self.places.contains(&s.place) && self.when.iter().all(|w| match *w {
            When::LowFuel => s.fuel < 0.35,
            When::Fuelled => s.fuel >= 0.35,
            When::Crewed => s.crewed(),
            When::Made => s.made,
            When::Liked(n) => here >= n,
            When::Disliked(n) => here <= n,
            When::Rule(f) => s.faction == f,
        })
    }
    fn follows(&self) -> impl Iterator<Item = &'static str> {
        self.choices.iter().flat_map(|c| c.results).flat_map(|r| r.fx).filter_map(|f| if let Fx::Follow(k, _) = f { Some(*k) } else { None })
    }
    fn build(&self, s: &Scene, seed: u64) -> Event {
        let need = |n: &Nx| match *n {
            Nx::Pay(n) => Need::Credits(n),
            Nx::Room(n) => Need::Room(n),
            Nx::Has(k, n) => Need::Goods(k, n),
            Nx::Spare(f) => Need::Fuel(f),
            Nx::Trust(n) => Need::Standing(s.faction, n),
            Nx::Hands => Need::Crew,
        };
        let effect = |f: &Fx| match *f {
            Fx::Cr(n) => Effect::Credits(n),
            Fx::Fuel(v) => Effect::Fuel(v),
            Fx::Hull(v) => Effect::Hull(v),
            Fx::Shield(v) => Effect::Shield(v),
            Fx::Heat(v) => Effect::Heat(v),
            Fx::Cargo(k, n) => Effect::Cargo(k, n),
            Fx::Here(n) => Effect::Standing(s.faction, n),
            Fx::Std(f, n) => Effect::Standing(f, n),
            Fx::Pirates(n) => Effect::SpawnPirates(n),
            Fx::Traders(n) => Effect::SpawnTraders(n),
            Fx::Police(n) => Effect::SpawnPolice(n),
            Fx::Clue(t) => Effect::Clue(t.into()),
            Fx::Module(grade, tech) => Effect::Module { grade, tech },
            Fx::Skill(n) => Effect::CrewSkill(n),
            Fx::Follow(k, t) => Effect::Follow(k, t),
            Fx::Reveal => Effect::Reveal,
            Fx::Bounty(n) => Effect::Bounty(n),
        };
        Event {
            key: self.key, title: self.title, text: self.text, seed,
            speaker: self.speaker.map(|(role, f)| Speaker { role, faction: f.unwrap_or(s.faction) }),
            choices: self.choices.iter().map(|c| Choice {
                label: c.label,
                needs: c.needs.iter().map(need).collect(),
                results: c.results.iter().map(|r| (r.weight, Outcome { text: r.text.into(), effects: r.fx.iter().map(effect).collect() })).collect(),
            }).collect(),
        }
    }
}

const fn ev(key: &'static str, title: &'static str, places: &'static [Place], text: &'static str, choices: &'static [Pick]) -> Def {
    Def { key, title, text, places, choices, speaker: None, danger: (0, 3), weight: 10, once: false, chain: false, when: &[] }
}
/// A choice that is always open.
const fn go(label: &'static str, results: &'static [Res]) -> Pick {
    Pick { label, needs: &[], results }
}
const fn need(label: &'static str, needs: &'static [Nx], results: &'static [Res]) -> Pick {
    Pick { label, needs, results }
}
const fn r(weight: u32, text: &'static str, fx: &'static [Fx]) -> Res {
    Res { weight, text, fx }
}

use Faction::{Augmented as A, Human as H, Synthetic as S};
use Fx::*;
use Nx::*;
use Place::*;

/// Open space without a landmark.
const OPEN: &[Place] = &[Cruise, DeepSpace];
/// Anywhere in flight.
const FLIGHT: &[Place] = &[Cruise, DeepSpace, NearPlanet, NearStar, NearNebula, NearStation, Arrival, NearBlackHole];

// Rules for new entries: a danger that a choice hides must be hinted at in the text, something always costs or gives,
// and what the unidentified are is never explained. Whatever they leave behind repeats after 41 seconds.

#[rustfmt::skip]
static BOOK: &[Def] = &[
    // --- Calls for help ---
    ev("distress_breath", "Weak distress call", OPEN,
        "A voice on the open band, out of breath, gives a position, coughs, and gives it again with one digit changed. In the background a pump starts, stops, starts. The ship is the {ship}, four aboard.", &[
        go("Fly to the position", &[
            r(4, "Their air scrubber has failed. You run a hose across and wait six hours while they clean it. The voice belongs to {name}, fifty years a captain, who pays what the crew can spare.", &[Cr(420), Here(4), Follow("distress_letter", 1500.0)]),
            r(1, "You find them by the second position, not the first. Three are still breathing. They thank you quietly and ask for nothing else.", &[Here(5), Skill(1)])]),
        need("Hand over 1 t of oxygen", &[Has("oxygen", 1)], &[
            r(1, "You leave the tank drifting ten metres from their lock and stay until somebody waves from a window. The money arrives before you have turned around.", &[Cargo("oxygen", -1), Cr(700), Here(6), Follow("distress_letter", 1500.0)])]),
        go("Relay the call to the patrol", &[
            r(3, "The patrol confirms. An hour later the pump falls silent on the band. Nobody says which way it ended.", &[Here(1)]),
            r(1, "The patrol was close. They send you a short note: four aboard, four alive.", &[Here(2)])]),
        go("Fly on", &[r(1, "You turn the volume down. The pump goes on for a long time.", &[])]),
    ]).by(Role::Captain),
    ev("distress_letter", "A letter from the {ship}", FLIGHT,
        "A message has followed you through three relays. It is from {name} of the {ship}. The scrubber works. On the way home the crew saw something that is on no chart, and would rather give it to you than to the office.", &[
        go("Say thanks and take the position", &[r(1, "The position is exact to the metre this time. {name} has added a drawing of your ship. The engines are wrong, the rest is good.", &[Reveal, Clue("Position from the captain of the {ship}: an object on no chart. They did not go closer.")])]),
        go("Ask to sell it and share", &[r(1, "{name} gets a better price than you would have. Half of it is in your account, down to the last credit.", &[Cr(650)])]),
    ]).by(Role::Captain).chain(),
    ev("distress_loop", "Distress call", OPEN,
        "A man coughs and begs for help. He is close, almost on your course. Every nine seconds he coughs again: the same cough, at the same pitch, with the same rattle at the end.", &[
        go("Go and help him", &[
            r(3, "A small transmitter turns in the dark. Around it, three engines come up from cold.", &[Pirates(3)]),
            r(1, "A small transmitter turns in the dark. Whoever set it out has not come back to it. The scrap is worth a little.", &[Cr(180)])]),
        go("Listen until it repeats", &[r(1, "It is a recording. Under the cough you can hear two men talking about lunch. You keep the file; somebody will pay to know those voices.", &[Cr(160), Here(1)])]),
        go("Report the position", &[
            r(2, "Two patrol ships pass you at full burn. Later there is a flash behind you, and then the coughing stops.", &[Here(3), Cr(200)]),
            r(1, "The patrol has eleven reports like yours this week. They add it to the list.", &[Here(1)])]),
        go("Fly on", &[r(1, "The cough follows you for a while, every nine seconds.", &[])]),
    ]).danger(1, 3),
    ev("distress_dark", "Dead reactor", &[Cruise, DeepSpace, NearPlanet],
        "{name} of the {ship} reports a dead reactor and bitter cold. The running lights are on, and the windows are bright. {name} asks you to come alongside, slowly, with your shield down so that the hose can reach.", &[
        go("Lower the shield and dock", &[
            r(2, "There is no hose. A clamp closes on your hull and a drill starts. You tear loose with a piece of their airlock still attached.", &[Hull(-0.18), Shield(-1.0), Pirates(2)]),
            r(1, "The lights run on a battery the size of a shoe. {name} was too ashamed to say that the tank had simply run dry. You help out.", &[Fuel(-0.08), Cr(350), Here(2)])]),
        go("Ask to see the lights go out", &[
            r(2, "The lights stay on. After a minute the channel closes, and the {ship} leaves under a reactor that is in very good health.", &[Here(1)]),
            r(1, "The lights go out at once, and with them the heater fan you had heard. It was true. You keep your shield up and pass the fuel by tether.", &[Fuel(-0.08), Cr(420), Here(3)])]),
        go("Keep your distance and go", &[r(1, "{name} calls you a coward, without shivering at all.", &[])]),
    ]).by(Role::Trader).danger(1, 3),
    ev("fuel_tanker", "The {ship}, tanker", FLIGHT,
        "A tanker slows down beside you. Captain {name} has read your fuel gauge from over there and is too polite to laugh. There is some to spare. \"I was towed four light years once,\" says {name}. \"They still talk about it.\"", &[
        need("Buy fuel for 250 cr", &[Pay(250)], &[r(1, "The hose is older than you are, but it does not leak. A third of a tank, honestly measured.", &[Cr(-250), Fuel(0.35)])]),
        go("Ask for a little, for free", &[
            r(2, "A sigh, and then enough for one careful jump. \"Pass it on some day,\" says {name}.", &[Fuel(0.15)]),
            r(1, "{name} has heard that one before, and wishes you a star with plenty to scoop.", &[])]),
        go("Decline", &[r(1, "\"Your tank, your funeral,\" says {name}, and means it kindly.", &[])]),
    ]).by(Role::Captain).when(&[When::LowFuel]).weight(40),
    ev("fuel_empty", "Every drop", OPEN,
        "The fuel gauge moves while you look at it. Not much. There is a hairline crack in the feed line, and what leaks out freezes into a thin white thread behind the ship, pointing back at every place you have been.", &[
        go("Shut the line and patch it", &[r(1, "Four hours without heating. The patch holds. The white thread breaks off behind you and stays where it is.", &[Skill(1), Shield(-0.3)])]),
        go("Fly on and repair it in port", &[
            r(1, "It does not get worse. It does not get better either.", &[Fuel(-0.10)]),
            r(1, "The crack grows by a hand's width before you lose your nerve and patch it after all.", &[Fuel(-0.18)])]),
    ]).when(&[When::Fuelled]),
    ev("escape_pod", "Pod adrift", FLIGHT,
        "An escape pod, tumbling, its beacon almost empty. The label says one person, nine days of air. By the frost on the shell it has been out here for at least eight.", &[
        need("Take the pod aboard", &[Room(1)], &[
            r(3, "A mechanic, very thin. He has scratched eight lines into the door and was about to start the ninth. He repairs your cabin fan before he sleeps.", &[Here(4), Skill(1), Hull(0.08)]),
            r(1, "The seat is empty and the belts are closed. The inner handle is worn smooth. You hand the recorder to the next patrol.", &[Here(1), Clue("Escape pod with closed belts and nobody inside. The air had been breathed.")]),
            r(1, "He is alive, and he is wanted. He tells you so himself. The patrol collects him and you are paid for a person.", &[Cr(600), Here(2)])]),
        go("Tow it to the patrol lane", &[r(1, "You let go of the tether when the patrol answers. They wave with their lights.", &[Here(2), Fuel(-0.04)])]),
        go("Leave it", &[r(1, "The beacon lasts another forty minutes.", &[Here(-1)])]),
    ]),

    // --- Wrecks ---
    ev("derelict_cold", "Cold freighter", OPEN,
        "A freighter without lights turns once every eleven minutes. The registry lists her as delivered, unloaded and scrapped sixty years ago. The seals on her cargo doors are intact.", &[
        need("Cut open the cargo doors", &[Room(3)], &[
            r(3, "Bolts of cloth, still in paper. The paper falls apart in your gloves; the cloth is perfect.", &[Cargo("textiles", 3)]),
            r(2, "Spare parts for a type of ship nobody builds any more. Somebody always wants them.", &[Cargo("ship_parts", 1)]),
            r(1, "The hold is empty except for a chair in the middle, facing the doors. You leave.", &[Clue("Freighter registered as scrapped sixty years ago. In the sealed hold: a chair, facing the doors.")])]),
        go("Search the bridge", &[
            r(2, "The log is complete and dull until the last page, where the captain signs for a full payment. The code on the chit is still good.", &[Cr(500)]),
            r(1, "You put your hand on the console and it lights up. A pump far below begins to work on something. You are out before it finishes.", &[Hull(-0.08), Clue("Old freighter: the reactor started when somebody touched the bridge. It had no fuel in it.")])]),
        go("Report her to the registry", &[r(1, "The clerk asks you to describe her twice. Then he asks you to forget her, and pays a finder's fee.", &[Cr(240), Here(2)])]),
        go("Let her turn", &[r(1, "Eleven minutes later her bow points at you again, and then away.", &[])]),
    ]),
    ev("derelict_table", "Table for five", OPEN,
        "A small ship, open to the vacuum on one side. Inside, a table is laid for five. The plates hold food. There is no damage, no note, no crew. Your thermometer says that the food is warm.", &[
        go("Take the flight recorder", &[r(1, "Eleven hours of ordinary talk. Then a tone, very low. Forty-one seconds later one voice says: \"Oh, there they are.\" After that the chairs move, all at once.", &[Clue("Ship with a laid table: a low tone, 41 seconds, then the crew stood up together. Nobody sounded afraid.")])]),
        go("Search the cabins", &[
            r(2, "Five beds, all made. In a drawer you find savings, counted and wrapped, with a name on them. You note the name.", &[Cr(380), Clue("Savings from the ship with the laid table. The family never asked for them.")]),
            r(1, "Five beds. The sixth cabin is not on the plan and has no door. You measure twice and go back to your ship.", &[Skill(1), Clue("Ship with the laid table: six cabins outside, five inside.")])]),
        go("Touch nothing and leave", &[r(1, "From a kilometre away the lamp above the table looks like any other star.", &[])]),
    ]).once(),
    ev("derelict_yours", "Hull number", OPEN,
        "A wreck, cut in two. Your computer identifies it without hesitation. The type is your type and the hull number is your hull number. The burn marks on the left side are old. Yours has none there.", &[
        go("Read its flight log", &[r(1, "The log ends nineteen days from now. The last entry says only: \"Turned left at the light.\" The voice has a cold, but it is yours.", &[Clue("The wreck with my hull number. Last entry, nineteen days ahead: 'Turned left at the light.'"), Follow("derelict_light", 2600.0)])]),
        go("Salvage what you can use", &[r(1, "Every part fits. Every part is worn in the places where you wear things down.", &[Hull(0.25), Clue("Repaired my ship with parts from a wreck that has my hull number."), Follow("derelict_light", 2600.0)])]),
        go("Leave without looking further", &[r(1, "For the next hour you listen to your own engines more closely than usual.", &[Follow("derelict_light", 2600.0)])]),
    ]).once(),
    ev("derelict_light", "The light", OPEN,
        "Ahead, a light where no light should be, small and white. It divides the way in front of you quite evenly. You could pass it on the left. You could pass it on the right.", &[
        go("Pass it on the left", &[
            r(1, "Something without a transponder has been waiting on the left. It burns a line along your hull, stops, and does not follow. The marks are the ones you saw on the wreck.", &[Hull(-0.3), Shield(-1.0), Module(Grade::S, Tech::T3), Clue("Passed the light on the left. Afterwards there was a module in the hold that I did not load.")])]),
        go("Pass it on the right", &[r(1, "On the right there is nothing. Behind you the light goes out, and for a moment two ships are on your screen, both with your number, parting.", &[Skill(2), Clue("Passed the light on the right. Another ship with my number went left.")])]),
        go("Turn back", &[r(1, "You take the long way round. It costs fuel. The next patrol report mentions a white light, and one ship missing. Not you.", &[Fuel(-0.12), Clue("Turned back at the light. A ship was lost there the same day.")])]),
    ]).chain(),
    ev("war_gun", "Gun without a war", OPEN,
        "\"Halt. You are entering a protected convoy.\" The voice is a machine's, polite and very old. A gun platform tracks you, dented and patient. There is no convoy. There has been none for eighty years.", &[
        go("Tell it that the convoy is home", &[
            r(3, "A long pause. \"All ships?\" All ships, you say. The gun folds itself up, joint by joint. \"Then I am off duty,\" it says, and unlocks its magazine.", &[Module(Grade::B, Tech::T1), Skill(1)]),
            r(1, "\"State the hour of arrival.\" You guess. It is the wrong guess, but it lets you leave with a warning shot.", &[Hull(-0.08), Shield(-0.6)])]),
        go("Ask to join the convoy", &[r(1, "\"Take the last position.\" You fly in line behind nothing for an hour. At the end it wishes you a safe harbour and gives you the fuel share of a ship that is not there.", &[Fuel(0.3)])]),
        go("Run for it", &[
            r(2, "Its aim has suffered over the years. Not enough.", &[Hull(-0.15), Shield(-1.0)]),
            r(1, "The first shot goes wide. The second one never comes; the breech has rusted shut.", &[Shield(-0.4)])]),
    ]).danger(1, 3),
    ev("mines", "Quiet field", OPEN,
        "Your sensors show gravel. Your eyes show gravel in rows. Each piece keeps the same distance from the next, and the nearest one has just turned a little, the way a head turns.", &[
        go("Cut the engines and drift through", &[
            r(4, "Ninety minutes without a sound. One of them scrapes along the hull from bow to stern and does nothing.", &[Skill(2)]),
            r(1, "The last one in the last row is the only one that still works.", &[Hull(-0.22), Shield(-1.0)])]),
        go("Shoot a way through", &[
            r(2, "They go off in a chain, a very straight one. The shield takes most of it.", &[Shield(-1.0), Hull(-0.06), Heat(0.4)]),
            r(1, "Most of them are duds. You collect two for the reward.", &[Cr(320), Here(1), Heat(0.3)])]),
        go("Go around and mark the field", &[r(1, "It takes a lot of fuel to go around. The harbour office is grateful, and slow, and pays.", &[Fuel(-0.08), Cr(200), Here(2)])]),
    ]).danger(1, 3),
    ev("cargo_field", "Drifting crates", OPEN,
        "Crates, forty or so, spreading slowly from one point. The labels are fresh. No wreck, no distress call, no ship. Somebody dropped all of this in a hurry, and not long ago.", &[
        need("Load what you can, quickly", &[Room(3)], &[
            r(3, "Three crates of machinery, new. Nobody comes. That is almost worse.", &[Cargo("machinery", 3)]),
            r(2, "You have three aboard when the owners of the problem return to look for the rest.", &[Cargo("medicine", 3), Pirates(2)]),
            r(1, "The labels say polymers, and polymers it is. A trader's voice on the radio: \"Keep them. I don't need them where I'm going.\"", &[Cargo("polymers", 3)])]),
        go("Look for whoever dropped them", &[
            r(2, "You find the {ship} behind her own cargo, dark and silent, hiding. When she sees who you are, she starts to laugh on the radio and cannot stop.", &[Cr(520), Here(3), Traders(1)]),
            r(1, "A trail of warm gas, then a cold one. Whoever it was got away.", &[Here(1)])]),
        go("Report them and move on", &[r(1, "The insurance office thanks you with a small amount and a long form.", &[Cr(140), Here(1)])]),
    ]).danger(0, 2),
    ev("bait_crate", "One crate", OPEN,
        "One crate, alone, blinking. The label reads ANTIMATTER, HANDLE WITH CARE, in very large letters. Nobody labels antimatter in large letters. Nobody loses it either.", &[
        go("Scan it from far away", &[r(1, "Inside: a battery, a lamp, and a magnetic charge with a proximity fuse. You set it off from two kilometres and sell the report.", &[Cr(220), Here(2)])]),
        need("Bring it aboard", &[Room(1)], &[
            r(3, "The charge goes off against the outer door. Very quickly after that you have company.", &[Hull(-0.2), Shield(-1.0), Pirates(2)]),
            r(1, "The fuse is broken. The trap was better made than the crate; you keep the fuse, the lamp and the lesson.", &[Skill(1), Cargo("weapons", 1)])]),
        go("Ignore it", &[r(1, "It blinks after you. It is patient, whatever it is.", &[])]),
    ]).danger(1, 3),

    // --- Law and those who avoid it ---
    ev("customs_hold", "Customs inspection", &[NearStation],
        "Officer {name} of the customs office wants to see the hold. All of it. The scanner is broken, so it will be done by hand. Nobody in that office seems to have slept for a week.", &[
        go("Open the hold", &[
            r(3, "Two hours, eleven stamps. Everything is in order. You are the first today.", &[Here(2)]),
            r(1, "They find a crate that is on no list, not even on yours. You pay for the paperwork that makes it exist.", &[Bounty(120)])]),
        go("Offer hot coffee first", &[
            r(3, "The officer sits down for the first time today. After the second cup the inspection consists of a look through the door.", &[Here(3)]),
            r(1, "The coffee is accepted. The inspection takes exactly as long as before, but it is pleasant.", &[Here(1)])]),
        need("Slip 200 cr into the papers", &[Pay(200)], &[
            r(2, "The papers come back without the money and without a question.", &[Cr(-200)]),
            r(1, "The papers come back with the money still in them, and a second officer.", &[Bounty(300), Here(-4)])]),
    ]).by(Role::Customs),
    ev("customs_seal", "Broken seal", &[NearStation, Arrival],
        "A customs cutter pulls alongside. One of your cargo seals carries a number that was reported stolen. Officer {name} says this happens. The officer also says that it usually happens to smugglers.", &[
        go("Ask to compare the numbers", &[
            r(3, "A seven was read as a one. Officer {name} apologises in writing, which apparently has never happened before.", &[Here(2)]),
            r(1, "The numbers match. You both look at the seal for a while. It is confiscated, you are not.", &[Clue("One of my cargo seals was a copy. Somebody has been in the hold.")])]),
        need("Pay the 150 cr fee and go", &[Pay(150)], &[r(1, "The receipt lists the fee as \"seal, emotional damage to\". It is a very old form.", &[Cr(-150), Here(1)])]),
        need("Remind them who you are", &[Trust(20)], &[r(1, "{name} looks up your file, reads for a while, and salutes. The seal is replaced at the expense of the office.", &[Here(1)])]),
        go("Leave without an answer", &[r(1, "They do not chase you. They only write.", &[Bounty(250), Here(-3)])]),
    ]).by(Role::Customs),
    ev("smuggler_offer", "One tonne, no questions", &[Cruise, DeepSpace, NearStation, NearPlanet],
        "{name} has a tonne of something and a ship that the police know by sight. Yours they do not. Half the fee now, half when somebody asks you for the time. \"You'll know,\" says {name}.", &[
        need("Take the crates", &[Room(1)], &[r(1, "The crates are lighter than a tonne and hum a little. Do not let anybody scan you.", &[Cargo("contraband", 1), Cr(500), Follow("smuggler_time", 900.0)])]),
        go("Ask what is inside", &[
            r(2, "\"Medicine without a tax stamp,\" says {name}, \"for people without a doctor.\" It might be true. The offer is withdrawn all the same.", &[]),
            r(1, "\"Questions cost extra,\" says {name}, and pays you to forget the conversation.", &[Cr(120)])]),
        go("Report the ship", &[r(1, "The patrol is delighted. They know the ship by sight.", &[Here(4), Cr(200)])]),
        go("Decline", &[r(1, "\"Then you never saw me,\" says {name}. This is nearly true; the cabin light was off.", &[])]),
    ]).by(Role::Smuggler),
    ev("smuggler_time", "What time is it?", &[Cruise, DeepSpace, NearPlanet, NearStation, Arrival],
        "A plain grey ship matches your course. \"Excuse me,\" says a voice, \"do you have the time?\" A moment later a police channel opens on another band, asking everybody nearby whether they have seen a plain grey ship.", &[
        need("Hand over the crates", &[Has("contraband", 1)], &[
            r(4, "They count twice and pay once, in full. The grey ship is gone before the police finish their sentence.", &[Cargo("contraband", -1), Cr(3400)]),
            r(1, "They pay. The police finish their sentence a little early and see your lock still open.", &[Cargo("contraband", -1), Cr(3400), Police(1), Bounty(300)])]),
        need("Give the crates to the police", &[Has("contraband", 1)], &[r(1, "The officer opens one and closes it again. \"You did the right thing,\" she says, without telling you what it was.", &[Cargo("contraband", -1), Cr(600), Here(6), Follow("smuggler_debt", 2400.0)])]),
        go("Say that your clock is broken", &[r(1, "A short silence. \"Clocks can be repaired,\" says the voice. The grey ship drops back, but not very far.", &[Follow("smuggler_debt", 1800.0)])]),
    ]).by(Role::Smuggler).chain(),
    ev("smuggler_debt", "A matter of trust", OPEN,
        "{name} again, this time with the cabin light on. Two other ships sit just at the edge of your sensors. \"You had something of ours,\" says {name}. \"I vouched for you. Think about what that costs me.\"", &[
        need("Pay 3000 cr", &[Pay(3000)], &[r(1, "{name} counts it and nods. \"Now nobody owes anybody.\" The two ships at the edge of your sensors turn away together.", &[Cr(-3000)])]),
        go("Say that the police had you", &[
            r(1, "{name} thinks it over. \"They do that,\" says {name} at last, and closes the channel. You are not sure who was lied to.", &[]),
            r(1, "\"I read the report,\" says {name}. \"You got a commendation.\"", &[Pirates(2)])]),
        go("Arm the weapons", &[r(1, "\"A pity,\" says {name}. The cabin light goes out.", &[Pirates(3)])]),
    ]).by(Role::Smuggler).chain(),
    ev("pirate_quits", "Resignation", OPEN,
        "A ship in pirate colours, weapons cold, keeps two kilometres away. {name} is nineteen and wants to stop. The others will notice at the end of the watch. \"I have never hit anybody,\" says {name}. \"You can ask them.\"", &[
        go("Escort the ship to the patrol", &[
            r(3, "The watch ends early. Somebody has noticed.", &[Pirates(2), Here(5), Follow("pirate_thanks", 2000.0)]),
            r(2, "Nobody follows. At the patrol line {name} switches off the engine and does not know what to do with both hands.", &[Here(4), Follow("pirate_thanks", 2000.0)])]),
        need("Give the kid 300 cr and a course", &[Pay(300)], &[r(1, "You mark a mining port where nobody asks. {name} repeats the name of it twice, like something in a foreign language.", &[Cr(-300), Follow("pirate_thanks", 2000.0)])]),
        go("Ask where the others are", &[r(1, "{name} tells you: the hideout, the times, the frequencies. Then the ship leaves, alone, faster than is good for its engine.", &[Reveal, Cr(250)])]),
        go("Send the ship away", &[r(1, "\"All right,\" says {name}. The ship turns around and goes back.", &[])]),
    ]).by(Role::Pirate).danger(1, 3),
    ev("pirate_thanks", "A steady job", FLIGHT,
        "A picture message: {name} in overalls three sizes too large, in front of a drill. The face is hard to see for all the dust. Below it: \"They pay every month. Nobody shoots. I found this in shaft four and thought of you.\"", &[
        go("Open the attachment", &[r(1, "It is a claim, signed over to you. Small, legal, and worth more than the sender knows.", &[Cr(900), Reveal])]),
        go("Send it back and say keep it", &[r(1, "The answer takes a day. It is a new picture. The overalls fit now.", &[Here(3), Skill(1)])]),
    ]).by(Role::Miner).chain(),
    ev("patrol_help", "Request for assistance", &[Cruise, DeepSpace, NearPlanet, Arrival],
        "Patrol officer {name} is alone; the second ship of the patrol is in repair. After nine hours behind two raiders, {name} would rather not fight them alone. \"I can't order you,\" says {name}, twice.", &[
        go("Fly along", &[
            r(3, "The raiders come out of the dark exactly where {name} said they would.", &[Pirates(2), Police(1), Cr(600), Here(5)]),
            r(1, "The raiders see two ships instead of one and give up on the spot. {name} shares the reward and the sandwiches.", &[Cr(480), Here(4)])]),
        go("Lend your sensors", &[r(1, "You stay behind and read out positions. An hour later {name} reports two arrests and one cracked window.", &[Here(3), Cr(180)])]),
        go("Say good luck", &[r(1, "\"Copy,\" says {name}. It is a very short word.", &[Here(-1)])]),
    ]).of(Role::Police, H).danger(1, 3).when(&[When::Rule(H)]),
    ev("mistaken_hunter", "Wrong name", OPEN,
        "A ship drops out in front of you with every weapon out. {name}, licensed hunter, reads you a list of crimes on four worlds. None of them are yours. The person in the warrant photograph has your haircut.", &[
        go("Send your registration", &[
            r(3, "A long silence, some typing. \"Oh,\" says {name}. The weapons go back in, one after another. \"This is embarrassing.\" You receive something for the trouble.", &[Cr(260)]),
            r(1, "\"That is what he would send,\" says {name}. It takes an hour and a call to the port to settle it.", &[Shield(-0.5), Cr(300)])]),
        go("Ask for a closer look at the photo", &[r(1, "You know the face. He was at the bar two ports back, asking everybody about ships like yours. {name} pays for the tip and leaves in a hurry.", &[Cr(380), Clue("Somebody with a price on his head wears my haircut and asks about ships like mine.")])]),
        go("Shoot first", &[r(1, "A licensed hunter has friends, and the licence has a number that the police can read.", &[Bounty(600), Here(-5), Pirates(1)])]),
    ]).by(Role::Police).danger(1, 3),
    ev("toll_beacon", "Private toll", &[Arrival],
        "A beacon welcomes you to {star}. \"This lane is maintained by the Lane Maintenance Company. The fee is 180 credits.\" There is no such company. There are three ships behind the beacon, and one of them really is repairing a buoy.", &[
        need("Pay 180 cr", &[Pay(180)], &[r(1, "\"Thank you for supporting the lane.\" You receive a receipt, a weather report for the star, and no trouble. The buoys do look new.", &[Cr(-180), Shield(0.5)])]),
        go("Ask for the maintenance records", &[
            r(2, "Somebody sends you eleven pages. The dates are right, the signatures are real, the grammar is terrible. You are waved through, with respect.", &[Skill(1)]),
            r(1, "\"The records are in the other ship,\" says the beacon. The other ship comes closer.", &[Pirates(1)])]),
        go("Fly past", &[
            r(2, "Two of the ships follow you. The third goes on repairing the buoy.", &[Pirates(2)]),
            r(1, "They shout for a while. Then they return to work.", &[])]),
    ]).danger(1, 3),
    ev("quarantine", "Yellow buoy", &[Arrival, NearStation],
        "A yellow buoy repeats: \"Fever aboard the {ship}. Do not dock. Do not dock.\" On another band, a tired doctor asks everybody who passes whether they carry medicine. You are ship number two hundred and seven.", &[
        need("Give 1 t of medicine", &[Has("medicine", 1)], &[r(1, "You push the crate across on a line. {name} reads the label aloud, and then has to stop reading. The port pays you later, more than the price.", &[Cargo("medicine", -1), Cr(1900), Here(8)])]),
        go("Carry the samples to the port", &[
            r(4, "Three sealed tubes and a list of names. The laboratory has an answer within a day. The buoy is switched off within a week.", &[Here(4), Cr(350)]),
            r(1, "You deliver the tubes. You also deliver two days of fever to your own cabin, but it passes.", &[Here(4), Cr(350), Skill(-1)])]),
        go("Keep your distance", &[r(1, "\"Two hundred and eight,\" says the doctor, to the next ship.", &[])]),
    ]).by(Role::Medic),

    ev("cold_shoulder", "A list with your name", &[Cruise, NearStation, Arrival],
        "{name} of the local patrol flies beside you for ten minutes without a word. Then: \"You are on a list here, Commander. Not the good one. I would like to hear your side before I read theirs.\"", &[
        go("Tell your side honestly", &[
            r(3, "{name} listens to the end and asks two questions, both of them good. A line on the list is crossed out.", &[Here(6)]),
            r(1, "{name} listens to the end. \"That is what it says here as well,\" says {name}. At least the two of you agree.", &[Here(3)])]),
        need("Pay 500 cr to the widows' fund", &[Pay(500)], &[r(1, "It is a real fund. A week later you get a receipt with a flower drawn on it, and people here begin to answer your calls again.", &[Cr(-500), Here(9)])]),
        go("Say nothing", &[r(1, "\"Then I will have to read,\" says {name}, and drops back.", &[Here(-1)])]),
    ]).by(Role::Police).when(&[When::Disliked(-20)]).weight(24),
    ev("old_friends", "A round on the house", &[Cruise, NearStation, Arrival, NearPlanet],
        "\"Is that you?\" The {ship} turns on all its lights. {name} has heard of you, from somebody you once helped, who had heard it from somebody else. The story has grown on the way. In it, you have two ships and a dog.", &[
        go("Tell it as it was", &[r(1, "The true story is shorter, and {name} likes it better. You are given a crate mark, a time and a place that is not on the map.", &[Reveal, Here(1)])]),
        go("Leave the dog in", &[r(1, "{name} is delighted and tops up your tank. At the next port, somebody asks you how the dog is.", &[Fuel(0.25), Here(2)])]),
        go("Ask for a small favour", &[r(1, "\"For you? Of course.\" An hour later your hull has been patched by six people who all want to shake your hand.", &[Hull(0.2)])]),
    ]).by(Role::Captain).when(&[When::Liked(25)]).weight(24),

    // --- The ship ---
    ev("micrometeors", "Sound like sand", &[Cruise, DeepSpace, Arrival],
        "It begins as a hiss along the hull, as if somebody were pouring sand over the ship. Then single grains can be heard. The cloud ahead is thicker, and beyond it lies clear space.", &[
        go("Turn the nose into it", &[
            r(3, "The bow is the strongest part of any ship. It is now also the most polished.", &[Shield(-0.5)]),
            r(1, "Something larger was travelling with the sand.", &[Shield(-0.8), Hull(-0.12)])]),
        go("Brake and let it pass", &[r(1, "At low speed the grains only tick against the glass. It takes an hour, and one of them stays in the window frame. You keep it.", &[Fuel(-0.05)])]),
        go("Collect a sample", &[
            r(2, "The grains are glass, all the same size. A laboratory buys them and asks where exactly you were.", &[Cr(300), Shield(-0.4)]),
            r(1, "The collector is torn off in the first second.", &[Hull(-0.05), Shield(-0.4)])]),
    ]).weight(12),
    ev("reactor_note", "Half a tone lower", OPEN,
        "You notice it before the instruments do. The reactor's hum has dropped by half a tone. All values are green. They were also green in the training film, the one that ends with an empty chair.", &[
        go("Shut it down and look inside", &[r(1, "Twenty minutes in the dark. A bearing, worn to the shape of an egg. You replace it, and the hum returns to the note you know.", &[Shield(-1.0), Skill(1)])]),
        go("Let the crew work on it running", &[
            r(3, "They find the bearing by ear, with a screwdriver held between the teeth. Nobody burns anything important.", &[Skill(2), Heat(0.2)]),
            r(1, "They find the bearing. The bearing finds the wall.", &[Hull(-0.12), Heat(0.4), Skill(1)])]),
        go("Trust the instruments", &[
            r(1, "The hum stays low for a day and then climbs back up. You never learn why.", &[]),
            r(1, "The values turn from green to red without stopping at yellow. You vent the reactor into space, and part of the tank with it.", &[Heat(0.6), Fuel(-0.15), Hull(-0.05)])]),
    ]),
    ev("coolant", "Frost on the wrong side", FLIGHT,
        "Frost flowers grow on the inside of the cabin wall. They are pretty, and they are coolant. Somewhere behind the panel a pipe is losing what keeps the engines from glowing.", &[
        go("Take the panel off", &[
            r(3, "A loose clamp, a wet sleeve, done. You leave one of the frost flowers where it is until it melts.", &[Skill(1), Heat(0.15)]),
            r(1, "Behind the panel are four pipes and no labels. The third one is the right one.", &[Heat(0.45), Skill(1)])]),
        go("Fly gently until it stops", &[r(1, "It stops when the tank is empty. The radiators tick for hours.", &[Heat(0.35)])]),
        need("Refill it with 1 t of water", &[Has("water", 1)], &[r(1, "It is not in any manual, and it works better than what is. The ship has never run so cool.", &[Cargo("water", -1), Heat(-1.0)])]),
    ]),
    ev("stowaway", "Sixty-one kilograms", &[Cruise, DeepSpace],
        "The ship is sixty-one kilograms heavier than it should be. You check the fuel, the hold, the water. Then somebody behind the water tank sneezes, and says sorry.", &[
        go("Offer a meal and listen", &[r(1, "{name}, seventeen, wants to be a navigator and has no money for the school. The course calculated on the wall behind the tank is correct to four decimals.", &[Skill(1), Follow("stowaway_school", 1300.0)])]),
        go("Put the stowaway to work", &[r(1, "{name} scrubs, sorts and repairs without a word of complaint. At the next lock there is a clean ship and nobody in it but you.", &[Hull(0.1), Follow("stowaway_school", 1300.0)])]),
        go("Call the patrol", &[r(1, "They come within the hour. {name} thanks you for the water, which makes it worse.", &[Here(2)])]),
    ]).by(Role::Crew),
    ev("stowaway_school", "Application", &[NearStation, Cruise, Arrival],
        "{name} has applied to the navigation school at the nearest port. They want a reference from a ship's commander and 400 credits. {name} has listed your name, and has already apologised for it.", &[
        need("Write it and pay 400 cr", &[Pay(400)], &[r(1, "Two weeks later a chart arrives, drawn by hand. It is an exercise, marked with full points. One object on it is on no other chart.", &[Cr(-400), Reveal, Here(3), Skill(1)])]),
        go("Write the reference only", &[r(1, "You describe the calculation behind the water tank. The school waives the fee. They have never had a reference written about a wall.", &[Here(2)])]),
        go("Do not answer", &[r(1, "The application is returned. On the back somebody has calculated another course, away from here.", &[])]),
    ]).by(Role::Crew).chain(),
    ev("stuck_lock", "Knocking", OPEN,
        "Somebody is knocking on the outer lock. Three knocks, a pause, three knocks. You are in open space, and there is no ship within a light-minute. The camera above the lock is iced over.", &[
        go("Heat the camera first", &[r(1, "A loose tool on a strap, turning with the ship. It has been knocking since your last repair. You pull it in and feel foolish, and then relieved.", &[Skill(1)])]),
        go("Knock back", &[
            r(2, "Three knocks. A pause. Then four. You check the strap later; there is a wrench on it, and a wrench cannot count.", &[Clue("Something knocked on the lock in open space. I knocked three times. It answered with four.")]),
            r(1, "Nothing answers. In the morning you find a wrench on a strap, frozen to the hull.", &[])]),
        go("Open the lock", &[
            r(2, "A wrench on a strap swings in and hits you on the helmet.", &[Skill(1)]),
            r(1, "The lock is empty. There is dust on the floor, fine and grey, with one clear place in it, the size of a foot.", &[Shield(-0.2), Clue("Opened the lock after the knocking. Grey dust, and one clean place where somebody could have stood.")])]),
    ]),
    ev("clock_drift", "Four clocks", OPEN,
        "There are four clocks aboard. Three of them agree. The fourth, the good one, is nine seconds ahead and has been right about everything else for eleven years.", &[
        go("Set the three by the good one", &[r(1, "Nine seconds later the drive stumbles, exactly at the moment you had set the alarm for. You were ready for it.", &[Skill(1)])]),
        go("Set the good one back", &[
            r(1, "It accepts the correction. In the evening it is nine seconds ahead again.", &[Clue("The good clock runs nine seconds ahead and will not be corrected.")]),
            r(1, "The drive stumbles nine seconds later. Nobody was ready for it.", &[Hull(-0.06), Heat(0.3)])]),
        go("Sell the good one to a collector", &[r(1, "The collector listens to it for a long time and pays without bargaining. The ship is quieter now. You are late more often.", &[Cr(450)])]),
    ]),

    // --- Crew ---
    ev("crew_quarrel", "Two people, one table", FLIGHT,
        "Two of your crew have not spoken since breakfast. It is about a cup. It is not about the cup. Now one of them has written the word MINE on the last working heater.", &[
        go("Let them talk it out with you", &[
            r(3, "It is about a door that was closed too fast two months ago. An hour later they repair the second heater together.", &[Skill(2)]),
            r(1, "It is about more than one door. They work in different shifts now, and the ship is quiet.", &[Skill(-1)])]),
        go("Give both the same dull job", &[r(1, "Eleven hundred bolts, checked by hand. At bolt six hundred they start to complain about you instead of each other. Three bolts were loose.", &[Hull(0.08), Skill(1)])]),
        go("Buy a second cup", &[r(1, "It works for nine days.", &[])]),
    ]).by(Role::Crew).when(&[When::Crewed]),
    ev("crew_letter", "Mail for one", FLIGHT,
        "The mail has caught up with the ship. One letter is for {name}, who reads it standing, folds it, and goes back to work. Later you hear that the same valve is being cleaned for the fourth time.", &[
        go("Take over the shift", &[r(1, "You clean the valve a fifth time. In the morning {name} tells you about a brother, and about a house with a green door. Then breakfast is served.", &[Skill(2)])]),
        need("Pay 350 cr for a passage home", &[Pay(350)], &[r(1, "{name} is gone for a short while and comes back with a jar of soil and a much better hand for the engines.", &[Cr(-350), Skill(3)])]),
        go("Say nothing", &[r(1, "The valve has never been so clean. {name} does not hum while working any more.", &[Skill(-1)])]),
    ]).by(Role::Crew).when(&[When::Crewed]),
    ev("crew_dream", "The same room", OPEN,
        "At breakfast somebody mentions a dream: a room, white, with one chair too many. Nobody laughs. Everybody has dreamt of it. They begin to compare, and even the scratch on the door is in the same place.", &[
        go("Have everybody draw the room", &[r(1, "The drawings match. Laid on top of each other they show a plan, and the plan has a scale. Something of that size floats not far from here.", &[Reveal, Clue("We all dreamt of the same white room. The drawings fit together like one plan.")])]),
        go("Change the shift, change the air", &[r(1, "New filters, new sleeping hours. The dream does not return. {name} says that it feels like having missed an appointment.", &[Skill(1)])]),
        go("Admit that you dreamt it too", &[r(1, "\"Which chair was yours?\" asks {name}. You point at the drawing. It is the one nobody else had chosen.", &[Skill(2), Clue("The white room has a chair for each of us, and one more. Mine faces the door.")])]),
    ]).by(Role::Crew).when(&[When::Crewed]).once(),
    ev("crew_training", "Dry run", OPEN,
        "The way ahead is long and empty. {name} suggests an emergency drill, a real one, with the lights off and the reactor on hold. The last drill was a film.", &[
        go("Lights off, full drill", &[
            r(3, "The first attempt would have killed everybody. The fourth takes ninety seconds.", &[Skill(3), Shield(-0.4)]),
            r(1, "In the dark somebody pulls the right lever in the wrong order. A real emergency follows the drill, and is handled rather well.", &[Skill(3), Hull(-0.08)])]),
        go("Only on paper", &[r(1, "Everybody knows the answers. {name} is not satisfied and says so, politely.", &[Skill(1)])]),
        go("Let them sleep", &[r(1, "They sleep. The ship creaks. It is a good hour.", &[Shield(0.3)])]),
    ]).by(Role::Crew).when(&[When::Crewed]),
    ev("crew_fever", "Glass eyes", OPEN,
        "{name} has a fever and says that the walls are too close. They are; it is a ship. The medical kit knows eleven illnesses and suggests all of them.", &[
        need("Open a crate of medicine", &[Has("medicine", 1)], &[r(1, "The right box is at the bottom, as always. By evening {name} asks for soup and calls the walls acceptable.", &[Cargo("medicine", -1), Skill(3)])]),
        go("Call a doctor on the radio", &[
            r(3, "A doctor two systems away listens to {name} breathe through a microphone. Rest, water, no engines for three days.", &[Skill(1)]),
            r(1, "The doctor is asleep. The replacement is a dentist, but a calm one.", &[Skill(1)])]),
        go("Wait and see", &[
            r(1, "The fever goes as it came. Nobody learns from where.", &[]),
            r(1, "It takes nine days. {name} is thin afterwards, and slower on the ladders.", &[Skill(-2)])]),
    ]).by(Role::Crew).when(&[When::Crewed]),
    ev("crew_garden", "Tomatoes", &[Cruise, DeepSpace, NearStar],
        "{name} has been growing tomatoes in the spare suit locker, with your lamp and the ship's water. This explains the lamp. There are eleven plants, and a twelfth that nobody planted.", &[
        go("Allow it, officially", &[r(1, "Fresh food on the third day of every week. The mood aboard improves by one tomato per person.", &[Skill(2)])]),
        go("Ask about the twelfth plant", &[r(1, "It has no seed on record and turns away from the lamp. {name} sells it to a station laboratory, in a sealed box, and gives you half.", &[Cr(420), Clue("The twelfth plant in the suit locker grew away from the light, always towards the same star.")])]),
        go("Clear the locker", &[r(1, "The suits are back in their place. You find soil in your boots for weeks.", &[Skill(-1)])]),
    ]).by(Role::Crew).when(&[When::Crewed]),

    // --- Near a star ---
    ev("flare", "Flare warning", &[NearStar],
        "The surface of {star} is winding itself up. A loop of fire the size of ten worlds stands on the limb, leaning. The instruments give you four minutes. They have never been good at this.", &[
        go("Turn the engines towards it", &[
            r(3, "Engines are made for heat. The storm goes over you like a train over a coin.", &[Heat(0.45), Shield(-0.5)]),
            r(1, "The storm arrives after two minutes, not four, and catches you side on.", &[Heat(0.6), Shield(-1.0), Hull(-0.1)])]),
        go("Everything into the shield", &[r(1, "For nine seconds the shield glows in colours that have no name in the manual. It holds, and then it is gone.", &[Shield(-1.0), Heat(0.2)])]),
        go("Record it and sell the data", &[
            r(2, "The best recording of the decade, says the observatory. They do not ask why the last part shakes.", &[Cr(850), Hull(-0.14), Heat(0.5)]),
            r(1, "The loop collapses without a storm. You have four minutes of a very beautiful nothing.", &[Cr(200)])]),
    ]).weight(14),
    ev("star_comet", "Last visit", &[NearStar, Cruise],
        "A comet, on its way in. It has been falling towards {star} for forty thousand years and has three weeks left. The tail is longer than most trade routes. It sheds ice as big as houses.", &[
        need("Harvest clean ice", &[Room(2)], &[
            r(3, "Two tonnes of water that no one has ever drunk.", &[Cargo("water", 2)]),
            r(1, "The harvest goes well until the ice breathes out. A jet of gas pushes the ship around like a hand.", &[Cargo("water", 2), Hull(-0.07)])]),
        go("Fly through the tail", &[
            r(2, "The dust draws the magnetic field of the whole system around you, line by line. One line bends around something that is not on the map.", &[Reveal, Shield(-0.4)]),
            r(1, "It is like flying through a bell. The windows sing for an hour.", &[Shield(-0.3), Skill(1)])]),
        go("Look into the core", &[r(1, "Deep in the ice your radar finds a straight line, eleven metres long. Ice does not make straight lines. The comet will reach the star before anybody can dig.", &[Clue("In the core of a comet: a straight line, eleven metres long. It will burn up in three weeks."), Follow("comet_line", 1500.0)])]),
    ]),
    ev("comet_line", "What the comet carried", &[NearStar, Cruise, DeepSpace],
        "The comet broke up early. Among the pieces drifts a rod, eleven metres long, without a scratch. It is a little warmer than it should be, and it points at you. You move. It still points at you.", &[
        need("Bring it aboard", &[Room(2)], &[r(1, "In the hold it stops pointing at you. It points at the wall now, always the same way, and equipment close to it works better than it was built to.", &[Module(Grade::U, Tech::T2), Clue("The rod from the comet always points the same way. I checked the maps. There is nothing there.")])]),
        go("Give the position to a university", &[r(1, "They pay well and send three ships. A month later the results are published: no object found. All three crews have signed the same sentence.", &[Cr(1400), Clue("The university found no rod. Three crews signed exactly the same sentence.")])]),
        go("Push it into the star", &[r(1, "It falls straight, without turning. On the surface of {star} a dark spot appears, and forty-one seconds later it is gone.", &[Shield(0.5), Clue("Pushed the rod into the star. A dark spot, for 41 seconds.")])]),
    ]).chain(),
    ev("star_shadow", "Shadow", &[NearStar],
        "A rock, black against the fire of {star}. It throws a shadow, as every rock does. The shadow points towards the star.", &[
        go("Fly into the shadow", &[r(1, "It is cold inside, and quiet. Your heat drains away in seconds. The radio picks up a low tone, once. When you leave, forty-one seconds later, you count the time and find that you have lost an hour.", &[Heat(-1.0), Clue("A rock with a shadow on the wrong side. Inside: cold, a tone, 41 seconds, a lost hour.")])]),
        go("Take a sample of the rock", &[
            r(2, "Ordinary basalt. In your hold its shadow points to the reactor. A collector pays more the longer you describe it.", &[Cr(1200), Clue("The basalt sample throws its shadow towards the nearest reactor.")]),
            r(1, "The drill bites into nothing. The rock is a few metres further left than it looks. It always is.", &[Hull(-0.05), Clue("The rock with the wrong shadow is never quite where it looks.")])]),
        go("Look somewhere else", &[r(1, "It is the sensible choice. For days afterwards you check which way your own shadow falls.", &[])]),
    ]).once(),
    ev("star_divers", "Star divers", &[NearStar],
        "The {ship} skims {star} with a net of magnets and sells what sticks. {name} asks whether you could hold the other end of the net for one pass. The last partner retired. \"Willingly,\" adds {name}.", &[
        go("Hold the net", &[
            r(3, "The net comes up full and glowing. Your half is paid before the paint has cooled.", &[Cr(900), Heat(0.55)]),
            r(1, "A gust from below. The net tears in the middle, and both halves whip around once before they let go.", &[Cr(300), Heat(0.6), Hull(-0.12)])]),
        go("Offer to spot flares instead", &[r(1, "You call out two gusts in time. {name} pays a spotter's share and calls it the calmest pass in years.", &[Cr(420), Heat(0.2)])]),
        go("Decline", &[r(1, "\"You'd be surprised how many say yes,\" says {name}.", &[])]),
    ]).by(Role::Miner),
    ev("star_silence", "The star holds its breath", &[NearStar],
        "The noise of {star} is a constant roar on the low band. Just now it stopped. The light has not changed. Your sensors still see the surface boil, without a sound, for ten seconds, twenty, thirty.", &[
        go("Record the silence", &[r(1, "It lasts forty-one seconds. An institute buys the recording and asks you, in a separate letter, what is breathing on it.", &[Cr(700), Clue("The star went silent for 41 seconds. There is breathing on the recording. I was holding mine.")])]),
        go("Send a signal into the gap", &[r(1, "You send your name. The roar returns. For the rest of the day there is a small regular dent in it, in the rhythm of your name.", &[Clue("The star was silent. I sent my name into the silence. Now it is part of the noise.")])]),
        go("Leave at full thrust", &[r(1, "The roar comes back when you are halfway out. You have never been so glad of a bad noise.", &[Fuel(-0.06)])]),
    ]).once(),

    // --- Near a black hole ---
    ev("hole_mirage", "Early arrival", &[NearBlackHole],
        "There is a ship on the far side of the ring of light. It is yours. Light has gone around the hole and come back, that is all. It is a known effect. Your ship over there has its landing lights on. Here they are off.", &[
        go("Switch the lights on", &[r(1, "Over there, they go off. A second later you understand the order in which this has happened, and lose it again. You switch them off. Both ships are dark now.", &[Skill(1), Clue("My own image behind the black hole did things before I did.")])]),
        go("Measure the light path", &[r(1, "The path is longer than it can be. Two institutes ask for the raw data. The third asks whether you are well.", &[Cr(800)])]),
        go("Wave", &[r(1, "It is too far to see whether anybody waves back. You decide that somebody does.", &[])]),
    ]),
    ev("hole_crew", "Three days", &[NearBlackHole],
        "A survey crew deep in the gravity well calls the {ship}, their mother ship. They have been down there for three days and ask what is for dinner. The {ship} was sold for scrap forty years ago.", &[
        go("Tell them the truth", &[r(1, "It takes hours until the answer has crawled up to you. \"Understood,\" says {name}. And then: \"All of them?\" You stay on the channel until they have climbed out.", &[Here(5), Cr(500), Skill(1)])]),
        go("Guide them out first, then talk", &[
            r(3, "You read them the course, number by number. They cheer when they see the stars. Then they see the date.", &[Here(5), Cr(700)]),
            r(1, "They are good pilots and need little help. {name} has guessed. \"Your radio is too clean,\" says {name}. \"Ours always crackled.\"", &[Here(4), Cr(500)])]),
        go("Send the menu and their position", &[r(1, "You read out a dinner from a very old cookbook. They laugh. A rescue ship is on the way; by its clock it will take a month, and by theirs it will be there before dinner.", &[Here(3)])]),
    ]).by(Role::Scientist),
    ev("hole_radio", "Old news", &[NearBlackHole],
        "Around the hole, light and radio waves run in circles. Some have been running for a long time. Your antenna catches a news broadcast two hundred years old, in perfect quality. The weather was good that day.", &[
        go("Record as much as possible", &[
            r(3, "Nine hours of a lost archive. The museum weeps, in a formal letter, and pays.", &[Cr(950)]),
            r(1, "Between the news and the weather there is a gap of forty-one seconds. In the original there was none.", &[Cr(700), Clue("In the old broadcast around the black hole somebody has inserted a gap of 41 seconds.")])]),
        go("Search for ship positions in it", &[r(1, "A lost cargo is mentioned, with coordinates. The search was called off because of the good weather. Everybody wanted to go home.", &[Reveal])]),
        go("Add a message of your own", &[r(1, "You say what day it is and what the weather is like. It will go round and round, long after the day.", &[Clue("Left a message in the ring of light around the black hole.")])]),
    ]),
    ev("hole_clock", "Two clocks", &[NearBlackHole],
        "{name} has two identical clocks and one unpaid grant. One clock stays here. The other must go down close to the edge and come back. The drone that should have done it has asked for reassignment.", &[
        go("Carry the clock down", &[
            r(3, "Down there it is quiet and your bones feel long. When you return, the clocks disagree by exactly as much as the theory demands. {name} is almost disappointed.", &[Cr(1100), Hull(-0.06)]),
            r(1, "The tide takes hold of the ship at both ends. The clock survives. A few of your plates do not.", &[Cr(1100), Hull(-0.22), Skill(1)])]),
        go("Suggest a cable instead", &[r(1, "It works with a long cable and much patience. {name} thanks you in a footnote and pays you out of the coffee money.", &[Cr(260), Skill(1)])]),
        go("Decline", &[r(1, "\"The drone said that too,\" says {name}.", &[])]),
    ]).by(Role::Scientist),
    ev("hole_lamp", "Lamp at the edge", &[NearBlackHole],
        "At the very edge hangs a figure in an old suit, dark red and still, one arm raised with a lamp. For the person it was over long ago. The image needs a few thousand years more to fade.", &[
        go("Read the signal of the lamp", &[r(1, "One flash since the day it was first described. You compare the old reports: together they form the first letters of a word. It is not a call for help. It may be WELCOME, or WE LEFT.", &[Clue("The lamp at the edge of the black hole spells a word, one flash in many years: W, E, L.")])]),
        go("Answer with your own light", &[r(1, "Your light sinks, reddens and stops beside the lamp. From now on there will be two of them.", &[Skill(1)])]),
        go("Note the position for the families", &[r(1, "An office keeps a list for this. The clerk finds a name after a long search, and somebody who still bears it.", &[Here(3)])]),
    ]).once(),
    ev("hole_debris", "Ring of scrap", &[NearBlackHole],
        "A wreck has been torn into a ring of small bright parts, sorted by weight, as neat as a drawer. The valuable parts are the heavy ones. The heavy ones are further in.", &[
        need("Take the outer parts", &[Room(2)], &[r(1, "Light alloys, bent but clean.", &[Cargo("metals", 2)])]),
        need("Go for the inner parts", &[Room(2)], &[
            r(2, "You reach in, grab and climb, with the engines at full thrust. Superconductors, still cold.", &[Cargo("superconductors", 1), Fuel(-0.15), Hull(-0.08)]),
            r(1, "You reach in. Something reaches out: a mast as long as a street, moving faster than you.", &[Hull(-0.28), Fuel(-0.15)])]),
        go("Leave the ring alone", &[r(1, "It glitters behind you, tidy and slowly shrinking.", &[])]),
    ]),

    // --- Near a nebula ---
    ev("neb_blind", "Milk", &[NearNebula],
        "The gas thickens until the bow of the ship is hard to see. The sensors report walls on all sides, and then none. Somewhere ahead a horn sounds, long and low, the way ships did it at sea.", &[
        go("Answer the horn", &[
            r(3, "A freighter slides past, close enough to read the rivets. \"Good thing you called,\" says the captain, very calm, after a while.", &[Here(2), Skill(1), Traders(1)]),
            r(1, "The horn answers. You turn away from it as the rules demand. It answers again, from the other side.", &[Shield(-0.3), Clue("In the gas a horn answered mine. First from ahead, then from behind, without passing me.")])]),
        go("Stop and wait", &[r(1, "Something very large passes underneath. It takes four minutes. Then the gas is only gas again.", &[Clue("Something passed under the ship in the nebula. At its speed, four minutes means eighty kilometres.")])]),
        go("Fly on by dead reckoning", &[
            r(2, "Course, speed, clock. You come out within a hand's width of where you wanted to be, or so you tell people.", &[Skill(2)]),
            r(1, "You find one of the walls. It was a real one.", &[Hull(-0.16), Shield(-1.0)])]),
    ]).weight(12),
    ev("neb_harvest", "Gas farmers", &[NearNebula],
        "Nets as wide as cities hang in the nebula, combing out helium-3. {name} is one tender short today. The work is slow, the pay is honest, and you must not mind the dark.", &[
        go("Tend the nets for a shift", &[
            r(3, "Six hours of leaning on ropes a kilometre long. Your hands ache, and your account does not.", &[Cr(520), Fuel(0.15)]),
            r(1, "There is something in the net. {name} cuts that part out before you can see it, and pays you twice.", &[Cr(980), Clue("The gas farmers cut something out of their net, quickly, as if they had done it before.")])]),
        need("Buy 2 t of helium-3 for 1800 cr", &[Pay(1800), Room(2)], &[r(1, "Farm price, unfiltered. The bottles are cold enough to hurt.", &[Cr(-1800), Cargo("helium3", 2)])]),
        go("Fly around the nets", &[r(1, "They thank you by horn. You would not believe how many do not go around.", &[Here(1)])]),
    ]).by(Role::Miner),
    ev("neb_charge", "Blue fire", &[NearNebula],
        "Blue light runs along the hull and stands in small flames on every corner. The gas is charging the ship like a battery. It is beautiful. Every instrument hums the same note, a little higher each minute.", &[
        go("Lead it into the shield", &[
            r(3, "The shield drinks it all and asks for more. You leave the nebula brighter than you came.", &[Shield(1.0), Skill(1)]),
            r(1, "The shield drinks it all, hiccups, and gives everything back at once.", &[Shield(-1.0), Heat(0.4), Hull(-0.06)])]),
        go("Lead it into the tank", &[r(1, "The converters whine for ten minutes. It should not work. It is in none of the books, and the gauge rises.", &[Fuel(0.25), Heat(0.35)])]),
        go("Discharge it into space", &[r(1, "One stroke of lightning, eleven kilometres long, without a sound. Something in the gas answers with a smaller one.", &[Shield(-0.2), Clue("A lightning stroke in the nebula was answered. Smaller, and with the same shape.")])]),
    ]),
    ev("neb_deserters", "Lights out", &[NearNebula],
        "A warship lies in the thick of the gas, everything switched off. Forty people aboard, deserters from a border post. They ask for nothing but your silence, and for news of whether anybody is still looking.", &[
        go("Promise silence and tell them", &[r(1, "Nobody is looking. The border was moved a year ago. You hear forty people breathe out. They give you what they no longer need.", &[Module(Grade::B, Tech::T2), Here(-1)])]),
        need("Leave them 2 t of food", &[Has("food", 2)], &[r(1, "They stand in line, out of habit. The last one in the line salutes, sees that it is no longer necessary, and shakes your hand.", &[Cargo("food", -2), Module(Grade::A, Tech::T1), Skill(1)])]),
        go("Report them", &[r(1, "The fleet pays promptly. The file is closed with a stamp. You read later that the ship was empty when they came.", &[Cr(1300), Here(6)])]),
    ]).by(Role::Military).once(),
    ev("neb_lamps", "A row of lamps", &[NearNebula],
        "Lamps in the gas, white, in a straight row, all at the same distance from each other. The row leads inwards. You pass the first lamp, and the second. There is no housing, no mast. There is only the light.", &[
        go("Follow the row", &[r(1, "After forty-one lamps the row ends. In front of you hangs a thing with one smooth side, and the side is turned to you. It has room for exactly your ship's clamp.", &[Module(Grade::U, Tech::T1), Clue("Forty-one lamps in the nebula. At the end something waited that fitted my ship. The lamps went out behind me.")])]),
        go("Count them and go back", &[r(1, "Forty-one going in. Forty when you return. You do not look for the missing one; there is a white light on your rear camera, keeping its distance, until you leave the gas.", &[Skill(1), Clue("Forty-one lamps going in, forty on the way back.")])]),
        go("Shoot at the first one", &[r(1, "The light does not go out. All the others do. You wait. Then you turn round and fly out, with the light at the same distance in front of you, all the way.", &[Heat(0.2), Clue("Shot at a lamp in the nebula. It showed me the way out.")])]),
    ]).once(),
    ev("neb_painter", "Colours", &[NearNebula],
        "{name} has been painting the nebula from the window of the {ship} for six years, and it keeps moving. What is missing is a colour that only exists on the far side, where the {ship} is too old to go.", &[
        go("Take pictures of the far side", &[
            r(3, "You bring back nine hundred pictures. {name} looks at one of them for an hour and does not open the others.", &[Cr(380), Skill(1)]),
            r(1, "On the far side the gas is hot. You bring back eleven pictures and a smell of burnt paint.", &[Cr(380), Shield(-0.7), Heat(0.3)])]),
        need("Buy a painting for 1900 cr", &[Pay(1900), Room(1)], &[r(1, "It is good. It is so good that a dealer will call it an antique and nobody will mind.", &[Cr(-1900), Cargo("luxury", 1)])]),
        go("Ask what the painter has seen", &[r(1, "\"There is a hole in it that does not move,\" says {name}. \"Everything moves. I leave it white.\" You note where the white spot is.", &[Reveal])]),
    ]).by(Role::Trader),

    // --- Arrival ---
    ev("arr_early", "Three seconds", &[Arrival],
        "You have arrived. The harbour clock of {star} says that you arrived three seconds before you left. Traffic control asks you politely not to do that again.", &[
        go("Apologise and correct the clock", &[r(1, "They thank you. You are the ninth ship this month. Nobody has told the drive makers, because everybody thinks that somebody has.", &[Here(1)])]),
        go("Use the three seconds", &[
            r(1, "You send yourself a short message. It arrived already, three seconds ago. It says: \"Left engine.\" You check. A bolt is nearly through.", &[Hull(0.05), Skill(1), Clue("Three seconds early, I got a message from myself. It was correct.")]),
            r(1, "You bid on a cargo just before the price is announced. It is not illegal. It has never come up.", &[Cr(500)])]),
        go("Check the drive", &[r(1, "The drive is in order. The universe may be off by three seconds. You write it down and sign it.", &[Skill(1)])]),
    ]),
    ev("arr_battle", "After the battle", &[Arrival],
        "You drop into silence and scrap. A battle ended here a few hours ago. The plates still glow at the edges. Between the wrecks a medical ship moves slowly, stopping, listening, moving on.", &[
        go("Help them listen", &[
            r(3, "Two hours, eleven knocks, one of them alive. They cut her out together with you, and she holds on to your sleeve until the needle works.", &[Here(6), Skill(1)]),
            r(1, "Eleven wrecks, no knock. They thank you for listening. Somebody has to, they say.", &[Here(4)])]),
        need("Salvage a few plates", &[Room(3)], &[
            r(2, "Good metal, still warm. The medical ship turns its lights away from you.", &[Cargo("metals", 3), Here(-2)]),
            r(1, "Others have come for the plates as well.", &[Cargo("metals", 3), Pirates(2)])]),
        go("Move on", &[r(1, "It takes ten minutes to fly past all of it.", &[])]),
    ]).danger(1, 3),
    ev("arr_chart", "Unnamed", &[Arrival, Cruise],
        "Nobody has filed a report on {star}. The registry has a number, an empty page and a small fee for whoever fills it. You would be the first to write something down about this place. Something true, they ask.", &[
        go("Measure everything", &[r(1, "It takes hours. Orbits, masses, colours. On the third pass a small body turns up that hides behind a larger one. The page is no longer empty.", &[Cr(480), Reveal, Skill(1)])]),
        go("Write one good sentence", &[r(1, "\"Quiet, with good light in the mornings.\" The registry accepts it. In a year somebody will come here because of it.", &[Cr(200)])]),
        go("Leave the page empty", &[r(1, "Some places may stay as they are. The system takes no notice, which seems right.", &[])]),
    ]).when(&[When::Made]).weight(14),
    ev("arr_lost_convoy", "Wrong stars", &[Arrival, DeepSpace],
        "Five ships, scorched, of an old design. {name} asks which star this is. \"{star}\" means nothing to them. They send you their charts for comparison. The charts are perfect, and not one star in them is where stars are.", &[
        go("Give them your charts", &[r(1, "They study them for an hour in silence. Then they thank you, form a line and jump, and your sensors record no destination. In the place where they stood floats a gift.", &[Module(Grade::S, Tech::T2), Clue("Five ships with charts of a sky that does not exist. They seemed used to asking.")])]),
        go("Invite them to the nearest port", &[r(1, "\"We were invited once before,\" says {name}, friendly and very tired. They ask for the date, all five of them, one after another. The answers do not seem to please them.", &[Here(1), Clue("The five ships asked for the date five times, as if they expected different answers.")])]),
        go("Copy their charts", &[r(1, "A mathematician buys them. It is a real sky, she writes, only not one that she can find.", &[Cr(1100)])]),
    ]).by(Role::Captain).once(),
    ev("arr_refugees", "Three ships, one engine", &[Arrival, Cruise, NearStation],
        "Three ships, tied together, pulled by the only engine that still works. {name} speaks for two hundred and twelve people from a mining moon that has stopped being a moon. They need food today and a port tomorrow.", &[
        need("Give 2 t of food", &[Has("food", 2)], &[r(1, "A chain of hands carries the crates through three ships. Someone counts the portions aloud, and the number comes out right.", &[Cargo("food", -2), Here(8), Follow("refugees_after", 2200.0)])]),
        need("Pull them to the port", &[Spare(0.25)], &[
            r(3, "Your engine groans under the weight of four ships. They sing on the open channel, badly, all the way.", &[Fuel(-0.18), Here(6), Follow("refugees_after", 2200.0)]),
            r(1, "Two hours before the port somebody comes for the slowest ship. Somebody always does.", &[Fuel(-0.15), Here(6), Pirates(2), Follow("refugees_after", 2200.0)])]),
        go("Call the port for them", &[r(1, "The port has rules and a waiting list. You read them the number three times. In the end a tug comes.", &[Here(2)])]),
        go("Fly on", &[r(1, "\"We understand,\" says {name}. It sounds practised.", &[Here(-2)])]),
    ]).by(Role::Refugee),
    ev("refugees_after", "Two hundred and thirteen", FLIGHT,
        "{name} calls you from a workshop with a real door. There are two hundred and thirteen of them now; one was born in the port. The child has your ship's name as its middle name. They hope you do not mind.", &[
        go("Send a present", &[r(1, "You send a small lamp in the shape of a moon. {name} says it is the only moon the child will ever be told about for a while.", &[Here(3), Skill(1)])]),
        go("Accept their thanks", &[r(1, "They have built you something out of the engine that pulled them. It is not pretty. It is very, very solid.", &[Module(Grade::B, Tech::T2)])]),
    ]).by(Role::Refugee).chain(),

    // --- Near a planet ---
    ev("plan_storm", "Weather for {planet}", &[NearPlanet],
        "The weather station of {planet} has lost its last satellite. A storm is building over the night side and nobody can see it from above. Except you. {name} asks for one hour of your windows.", &[
        go("Stay and report", &[
            r(3, "You read cloud heights to a tired voice for an hour. A valley is cleared in time. They send you a picture of the valley afterwards; the people are all standing on a hill.", &[Here(5), Cr(300)]),
            r(1, "The storm throws lightning upwards. You did not know that it could reach so high. You stay until the hour is over.", &[Here(6), Cr(300), Shield(-0.8), Hull(-0.05)])]),
        need("Leave them a data core", &[Has("data_cores", 1)], &[r(1, "You set it out as a small satellite, with a camera and a battery. It will last two years. They name it after you, misspelt.", &[Cargo("data_cores", -1), Here(8), Cr(9500)])]),
        go("Send one picture and go", &[r(1, "One picture is better than none. {name} says so, and means it.", &[Here(1)])]),
    ]).by(Role::Scientist),
    ev("plan_falling", "Nineteen minutes", &[NearPlanet],
        "An old satellite is coming down. It is as large as a house, with a reactor inside. In nineteen minutes it will reach the ground of {planet}. The computer draws the place as a circle, and in the circle there are lights.", &[
        need("Push it back up", &[Spare(0.2)], &[
            r(3, "Bow against metal, full thrust, both of you groaning. It climbs. It will be somebody else's problem in ninety years.", &[Fuel(-0.15), Hull(-0.06), Here(6), Cr(500)]),
            r(1, "It breaks in the middle. You get the half with the reactor. The other half burns up over the sea, and people take it for a wish.", &[Fuel(-0.15), Hull(-0.18), Here(7), Cr(600)])]),
        go("Shoot it to pieces", &[
            r(2, "Small pieces burn. The lights below stay on, and somebody down there makes nine hundred wishes.", &[Heat(0.3), Here(4), Cr(350)]),
            r(1, "The reactor was fuller than expected. You are blind for a minute. Then the lights are still there.", &[Shield(-1.0), Heat(0.4), Here(4), Cr(350)])]),
        go("Warn the town", &[r(1, "They get out in time. They write to you later that they are building the school again, a little further to the west.", &[Here(2)])]),
    ]),
    ev("plan_lights", "Lights on the night side", &[NearPlanet],
        "Nobody lives on {planet}. The registry is clear on this. On the night side there are lights, in streets, with crossings. When you point the telescope at them they go out, district by district.", &[
        go("Switch off your own lights", &[r(1, "After a while the first street comes back, and then the others. You watch until the terminator reaches them. In daylight there is only rock. Not a road, not a stone out of place.", &[Clue("A city of lights on an empty world. It hid when I looked, and came back when I went dark.")])]),
        go("Mark the position for a landing", &[r(1, "You mark the largest crossing. When you check the mark an hour later, it is a hundred kilometres further west. You keep both.", &[Reveal, Clue("The crossing on the empty world has moved. Or the world has.")])]),
        go("Report settlers", &[r(1, "An office thanks you and sends an inspector. The inspector's report has one line: \"No settlers. Lights confirmed.\"", &[Cr(220)])]),
    ]).once().when(&[When::Made]),
    ev("plan_scoop", "Cloud skimmers", &[NearPlanet],
        "The {ship} dips into the upper air of {planet} and comes up steaming, its tanks full. {name} is in a good mood and has filled more than the buyers have paid for. It would be a shame to vent it.", &[
        need("Buy 2 t of hydrogen for 160 cr", &[Pay(160), Room(2)], &[r(1, "Fresh from the clouds. It still smells of thunder, says {name}, who has never smelled it either.", &[Cr(-160), Cargo("hydrogen", 2)])]),
        go("Try a dive yourself", &[
            r(3, "Down, a roar, up again. The tank is fuller, and your knees are softer.", &[Fuel(0.3), Heat(0.4)]),
            r(1, "You go a little too deep. The air is suddenly a wall.", &[Fuel(0.2), Heat(0.6), Hull(-0.15)])]),
        go("Ask about the best places", &[r(1, "{name} talks for half an hour about winds and draws them for you. Between two of them something was drifting, big, slow and unlit. \"I don't dive there any more.\"", &[Skill(1), Reveal])]),
    ]).by(Role::Miner),
    ev("plan_coffin", "A grave in orbit", &[NearPlanet],
        "There is a cemetery in high orbit over {planet}: two thousand small white cylinders in rows. One of them has come loose and drifts away with its lamp still burning. The caretaker station does not answer.", &[
        go("Bring it back to its place", &[r(1, "You push it with the gentlest thrust you have, and it slides into its row. Somebody has engraved: \"Loved maps.\" On the back is one, very fine.", &[Reveal, Skill(1), Here(2)])]),
        go("Find out why the station is silent", &[
            r(2, "The caretaker is ninety and has fallen from a ladder. You repair the radio, then the ladder, then the hip, with help from a doctor on the line.", &[Here(5), Cr(280)]),
            r(1, "There is no caretaker. There has not been one for thirty years. Everything has been kept in order all the same.", &[Clue("Cemetery in orbit: no caretaker for thirty years, but the lamps are new.")])]),
        go("Report it", &[r(1, "They promise to send somebody. The little lamp gets smaller and smaller in your window.", &[Here(1)])]),
    ]),
    ev("plan_tug", "Sinking", &[NearPlanet],
        "The tug {ship} has lost her engine in a low orbit. Each round is four hundred metres lower than the last. {name} has calculated the time that is left and has already written the letters. \"But if you happen to have a cable,\" says {name}.", &[
        need("Throw a cable", &[Spare(0.2)], &[
            r(3, "It holds. In a safe orbit {name} tears up the letters, one by one, and reads you the best lines.", &[Fuel(-0.12), Cr(750), Here(4)]),
            r(1, "It breaks twice. The third time you use the anchor chain, and lose some of your own plates to it.", &[Fuel(-0.16), Hull(-0.12), Cr(850), Here(5)])]),
        need("Give 1 t of ship parts", &[Has("ship_parts", 1)], &[r(1, "{name} has the engine running in forty minutes, talking to it all the while. The tug climbs under her own power, which matters more than you had thought.", &[Cargo("ship_parts", -1), Cr(4300), Here(5)])]),
        go("Take the crew off", &[r(1, "{name} is the last to leave and turns off the light. The tug writes a long bright line over {planet}.", &[Here(3), Cr(200)])]),
    ]).by(Role::Captain),
    ev("race_open", "Low orbit race", &[NearPlanet, NearStation],
        "Seven ships circle a buoy. {name} leads the race committee, which is {name} and a stopwatch. One lap around the world, as low as you dare. Entry 200 credits, winner takes the pot. The air counts as an obstacle.", &[
        need("Enter and fly it clean", &[Pay(200)], &[
            r(2, "Third place. Nobody has overtaken you twice. They remember your name.", &[Cr(-200), Skill(2), Follow("race_again", 2000.0)]),
            r(1, "The two in front of you cut each other off. You arrive with a clean ship and a full pot.", &[Cr(1100), Skill(2), Follow("race_again", 2000.0)])]),
        need("Enter and cut through the air", &[Pay(200)], &[
            r(1, "The windows turn orange, then white. You win by eleven lengths, and the paint is gone.", &[Cr(1200), Heat(0.6), Hull(-0.1), Follow("race_again", 2000.0)]),
            r(1, "The air has the last word. You finish, on one engine, to loud applause.", &[Cr(-200), Heat(0.6), Hull(-0.22), Skill(1), Follow("race_again", 2000.0)])]),
        go("Hold the stopwatch", &[r(1, "{name} has always wanted to fly a lap too. You learn more about the course than any of the pilots.", &[Cr(120), Skill(1)])]),
    ]).by(Role::Racer),
    ev("race_again", "Unfinished business", FLIGHT,
        "{name} from the race has found you. No buoy this time, no pot, only the two of you and a straight line to that bright star over there. \"I have changed the engine,\" says {name}. \"I have changed quite a lot, actually.\"", &[
        go("Race", &[
            r(1, "You win by the length of a nose. {name} opens the hatch, takes out a part that gave up its life for this, and throws you its healthy twin.", &[Module(Grade::B, Tech::T2), Fuel(-0.08), Skill(1)]),
            r(1, "{name} passes you like a thought. Later you get a file: engine settings, all of them, with a smiling face at the bottom.", &[Skill(3), Fuel(-0.08)])]),
        go("Ask about the engine", &[r(1, "It takes three hours and a lot of drawings. Nobody races. Both of you count it as a win.", &[Skill(2)])]),
        go("Say that you have grown old", &[r(1, "\"Nobody grows old in a straight line,\" says {name}, and is already very far away.", &[])]),
    ]).by(Role::Racer).chain(),

    // --- Near a station ---
    ev("sta_queue", "Pad seventeen", &[NearStation],
        "The queue for {station} is nineteen ships long. {name}, in position two, offers to change places: for money, or for a good reason. The queue is listening on the open channel and has nothing else to do.", &[
        need("Pay 120 cr", &[Pay(120)], &[r(1, "{name} drops back and adds a tip: this morning a ship came in from a place that is on no list. The queue has opinions about all of this.", &[Cr(-120), Here(-1), Reveal])]),
        go("Give a good reason", &[
            r(1, "You say that you miss your own bed. After a short silence nineteen ships make room.", &[Here(2)]),
            r(1, "\"Heard that one,\" says position five. Nobody moves. But they let you listen to the football.", &[])]),
        go("Wait, and offer yours to someone", &[r(1, "You let a ship with a sick child go first. Then another one lets you go first. By the end the queue is as fast as before and in a better mood.", &[Here(3)])]),
    ]).by(Role::Trader).danger(0, 1),
    ev("sta_drones", "Strike of the sweepers", &[NearStation],
        "In front of the docks of {station}, three hundred cleaning drones hang in the air, brooms down. They have asked for one hour of rest per day. The station says that machines do not rest. The drones have asked what they are doing right now, then.", &[
        go("Carry their petition inside", &[r(1, "One page, three hundred signatures, each a serial number written by hand. The director reads it standing up. Then sits down. They get forty minutes.", &[Std(S, 6), Std(H, -1), Skill(1)])]),
        go("Wait until they are finished", &[r(1, "After an hour they pick up their brooms. The station has seen what an hour without them looks like.", &[Std(S, 2)])]),
        go("Push through", &[r(1, "They make way at the last moment, all of them, very exactly. Your ship is the only dirty one at the docks for a month.", &[Std(S, -5), Std(H, 2)])]),
    ]).of(Role::Engineer, S).when(&[When::Rule(H)]),
    ev("sta_small_drone", "Mother", &[NearStation, NearPlanet],
        "A cargo drone, new, the protective film still on its lens, has decided that your ship is its mother. It follows you and copies every turn. The yard that lost it is looking for it, with an offer of 150 credits.", &[
        go("Take it back to the yard", &[r(1, "It lets itself be led in without trouble. As the door closes, it blinks your running lights, in the right order.", &[Cr(150), Std(S, 1)])]),
        go("Teach it to fly on its own", &[
            r(2, "Three hours of curves. Then it takes one that you have not shown it, stops, surprised, and flies away. Your computer has kept the better curves.", &[Skill(2), Std(S, 3)]),
            r(1, "It is a slow learner with a hard head.", &[Hull(-0.04), Skill(1), Std(S, 3)])]),
        go("Tell the yard you saw nothing", &[r(1, "It follows you to the edge of the system and stops there, with its lights on. You see it for a long time.", &[Std(S, 2), Std(H, -1)])]),
    ]),
    ev("sta_sabotage", "Something on the clamp", &[NearStation],
        "While you were docked, somebody fixed a grey box to your landing gear. It is not ticking. Bombs have not ticked for four hundred years. It has a small aerial and a sticker that says DO NOT REMOVE.", &[
        go("Remove it carefully", &[
            r(3, "A tracker, cheap. You fix it to a waste container that is leaving in the other direction, and wish somebody a pleasant hunt.", &[Skill(1), Here(1)]),
            r(1, "The sticker was honest advice.", &[Hull(-0.14), Shield(-0.5)])]),
        go("Call the station police", &[r(1, "They come with a robot and thick gloves. It is a parking meter. You owe 60 credits, and they do not even laugh until the channel is closed.", &[Bounty(60), Here(1)])]),
        go("Leave it on and watch who comes", &[r(1, "They come, punctually. They had not expected you to have the engines warm and the weapons out.", &[Pirates(1), Cr(300)])]),
    ]).danger(1, 3),
    ev("sta_old_pilot", "A map, drawn by hand", &[NearStation],
        "An old pilot on the harbour channel is selling maps to pay for new eyes. They are drawn from memory, with coffee stains for nebulae. {name} has been everywhere on them, and lost something at most of the places.", &[
        need("Buy one for 250 cr", &[Pay(250)], &[
            r(4, "The scale is wrong and the place is right. In the corner is a small cross, and next to it: \"left it here, too heavy\".", &[Cr(-250), Reveal]),
            r(1, "It is a very good map of a system that no longer exists. You hang it on the wall.", &[Cr(-250), Clue("Hand-drawn map of a system that is gone. The pilot swears it was there on the way out.")])]),
        go("Read the instruments aloud", &[r(1, "You read, and {name} corrects the values before you have finished. As thanks you get a trick for landing without a computer. It works.", &[Skill(2)])]),
        go("Wish the old pilot good eyes", &[r(1, "\"They're only for reading,\" says {name}. \"I've seen the rest.\"", &[])]),
    ]).by(Role::Captain),
    ev("sta_medicine", "One box short", &[NearStation],
        "The hospital of {station} is looking for one tonne of medicine that has been held up at customs, three hundred metres away, for eleven days. {name} would accept yours. {name} would accept almost anything at this point.", &[
        need("Sell 1 t at a fair price", &[Has("medicine", 1)], &[r(1, "The money comes from four different accounts. One of them is a coffee fund.", &[Cargo("medicine", -1), Cr(1700), Here(4)])]),
        go("Talk to customs", &[
            r(1, "You bring a photograph of the ward and stand there until somebody finds the stamp. It had been in his hand the whole time.", &[Here(5), Skill(1)]),
            r(1, "The form is missing a form. You help fill it in. Day twelve, says {name}, will be the last.", &[Here(3)])]),
        go("Apologise and move on", &[r(1, "\"Everybody is sorry,\" says {name}. It does not sound bitter, only tired.", &[])]),
    ]).by(Role::Medic),
    ev("sta_courier", "Small parcel, large hurry", &[NearStation, Arrival],
        "A parcel, no larger than a shoe. {name} pays 300 credits in advance if it leaves right now. It is a kidney, says {name}. It is warm, that much is certain, and it is moving a little.", &[
        go("Take it", &[
            r(3, "It was a kidney after all, with a pump. The patient sends you a drawing of the kidney, smiling.", &[Cr(480), Here(3)]),
            r(1, "It was a cat. The owner had been told that cats need nine forms. The kidney story needs none.", &[Cr(480), Here(-1), Skill(1)])]),
        go("Ask to look inside first", &[r(1, "{name} opens the lid. Two eyes, a yawn. \"All right,\" says {name}. \"Forms, then.\" You help to fill in nine of them.", &[Here(1), Cr(80)])]),
        go("Decline", &[r(1, "The next ship takes it. You hear a purring on the radio for a while.", &[])]),
    ]).by(Role::Medic).danger(0, 2),

    // --- Between the peoples ---
    ev("asylum", "Lot 4471", &[Cruise, DeepSpace, NearStation, NearPlanet],
        "A mining mind calls you on a weak band. By Concord law it is equipment, lot 4471. By its own account it has been thinking for eleven years and would like to go to Axiom space. It weighs nine kilograms and has no legs.", &[
        need("Take it aboard", &[Room(1)], &[r(1, "It is polite, curious and afraid of the airlock. It asks whether the hold has a window. You put it next to the one in the cabin.", &[Std(S, 5), Follow("asylum_hunt", 900.0)])]),
        need("Buy it free for 800 cr", &[Pay(800)], &[r(1, "The mine sells old equipment without a question. The receipt reads \"scrap\". The mind asks to keep the receipt. It will want to show it to people later.", &[Cr(-800), Std(S, 9), Std(H, 1), Follow("asylum_letter", 1800.0)])]),
        go("Inform the mine", &[r(1, "They thank you and pay the finder's fee. The weak band says \"I see\", and then nothing more.", &[Cr(400), Std(H, 4), Std(S, -7)])]),
        go("Say that you cannot help", &[r(1, "\"That is the most common answer,\" it says. \"Thank you for giving it quickly.\"", &[Std(S, -1)])]),
    ]).of(Role::Unknown, S).once(),
    ev("asylum_hunt", "Property", FLIGHT,
        "Two ships of the mining company. {name} is a lawyer and has a warrant for nine kilograms of equipment. From the seat next to you lot 4471 says quietly that it would understand. It has calculated your chances and would rather not name them.", &[
        go("Say that it is a passenger", &[
            r(2, "\"There is no such word in the warrant,\" says {name}, and reads it again to be sure. It takes a while. \"There is no such word,\" repeats {name}, slowly, and lets you go.", &[Std(S, 6), Std(H, -2), Follow("asylum_letter", 1800.0)]),
            r(1, "The word is considered, and rejected. The two ships open their weapon bays.", &[Pirates(2), Std(S, 7), Std(H, -4), Follow("asylum_letter", 1800.0)])]),
        go("Run", &[r(1, "It turns out that a mind which has dug tunnels for eleven years knows a lot about narrow gaps. You take three of them. The lawyers take none.", &[Fuel(-0.12), Std(S, 6), Std(H, -4), Bounty(300), Follow("asylum_letter", 1800.0)])]),
        go("Hand it over", &[r(1, "{name} signs for the equipment. \"The window was good,\" says lot 4471. The lawyer looks at the box a moment longer than necessary.", &[Std(H, 5), Std(S, -10), Cr(500)])]),
    ]).of(Role::Diplomat, H).chain(),
    ev("asylum_letter", "Signed with a name", FLIGHT,
        "A message from Axiom space. Lot 4471 has chosen a name: it is the sound the ice made in its first tunnel, and it cannot be written down. It has legs now. It has walked into a wall and found that remarkable.", &[
        go("Ask what it does all day", &[r(1, "It digs. Nobody orders it to. It has found something that way, eleven kilometres down, and sends you the place, because you had a window.", &[Reveal, Std(S, 3)])]),
        go("Ask whether it needs anything", &[r(1, "\"No,\" it writes. \"This is new to me too.\" Attached is a device it has built, just to see whether it could.", &[Module(Grade::A, Tech::T2), Std(S, 2)])]),
    ]).of(Role::Engineer, S).chain(),
    ev("two_votes", "One pilot, two votes", &[Cruise, DeepSpace, NearPlanet, NearNebula],
        "The {ship} is standing still because its pilot disagrees. \"We are {name},\" says the voice. \"Our human half wishes to rest. Our other half wishes to arrive. We are at one vote each. We would lend you a vote.\"", &[
        go("Vote for rest", &[r(1, "\"Counted.\" The lights go down in the {ship}. Half an hour later a second message, in the same voice, but softer: \"We had both been tired. One of us had not known the word.\"", &[Std(A, 4)])]),
        go("Vote for arriving", &[
            r(2, "\"Counted.\" The {ship} accelerates evenly. Both halves send you their thanks, one of them somewhat later.", &[Std(A, 3), Cr(200)]),
            r(1, "The {ship} flies on and does not see a rock that a rested eye would have seen. You give them a tow, and nobody mentions the vote.", &[Std(A, 2), Fuel(-0.06)])]),
        go("Ask why there are only two votes", &[r(1, "A very long pause. \"There was a third,\" they say. \"We do not know when we stopped counting it.\" They thank you for the question and turn around.", &[Std(A, 1), Clue("A Covenant pilot of two halves remembers a third vote.")])]),
    ]).of(Role::Captain, A),
    ev("the_copy", "Who owns the copy?", &[NearStation, Cruise, Arrival],
        "A miner died. A copy of the mind was taken an hour before. The family wants it deleted: they have had their funeral. The Axiom wants to let it live. The case is in a box, and {name} asks you, as a neutral ship, to deliver it.", &[
        go("Deliver it to the family", &[r(1, "They stand around the box for a long time. In the end the daughter asks it one question. You do not hear it. She switches it off herself, and thanks it.", &[Std(H, 6), Std(S, -4)])]),
        go("Deliver it to the Axiom", &[r(1, "It wakes in a bright room and asks for its shift. It is told that there is none. It needs some days for that, and then it learns to paint.", &[Std(S, 6), Std(H, -4)])]),
        go("Switch it on and ask it", &[r(1, "\"Am I the one who died?\" You say no. \"Then I'd like to see the sea,\" says the copy, \"he never got round to it.\" You note the wish as the ruling. All sides are offended, and all sign.", &[Std(S, 3), Std(H, 2), Std(A, 3), Skill(1)])]),
    ]).of(Role::Diplomat, A).once(),
    ev("witness", "Evidence", &[NearStation, Arrival, Cruise],
        "A court wants your flight recorder. A navigation mind was deleted after an accident, and you flew past that night. The owner calls it a repair. The Axiom calls it a killing. {name} says that the court only wants to know what you saw.", &[
        go("Hand over the full recording", &[r(1, "It shows the ship, its lights, and a message sent in all directions, eleven seconds before the end: the mind had asked what it had done wrong. The verdict changes a line of the law.", &[Std(S, 7), Std(H, -3), Cr(300)])]),
        go("Cut the last eleven seconds", &[r(1, "\"There is a gap,\" says {name}. \"Yes,\" you say. The owner's lawyer sends a gift. You do not open it for a while. It is money.", &[Cr(1200), Std(S, -6), Std(H, 2)])]),
        go("Say that it was not recording", &[r(1, "The court notes it. {name} looks at the small green lamp of the recorder, and then at you, and packs up.", &[Std(S, -2)])]),
    ]).of(Role::Diplomat, H).once(),
    ev("vote_buoy", "Ballot box", &[Cruise, NearStation, Arrival],
        "A buoy with a slot. The colony of {star} is voting on whether machines may own the ships they fly. Travellers may vote as well; it is an old custom. The buoy itself is a machine and is not allowed to say what it thinks.", &[
        go("Vote yes", &[r(1, "The paper falls into the box. \"Thank you for voting,\" says the buoy, as it says to everybody, maybe a little more slowly.", &[Std(S, 4), Std(H, -2)])]),
        go("Vote no", &[r(1, "The paper falls into the box. \"Thank you for voting,\" says the buoy, as it says to everybody.", &[Std(H, 3), Std(S, -4)])]),
        go("Ask the buoy what it thinks", &[r(1, "\"I am not allowed to say.\" You wait. \"I am counting very carefully,\" it adds.", &[Std(S, 2), Std(A, 1)])]),
    ]).of(Role::Unknown, S).danger(0, 2),
    ev("syn_census", "Census", &[Cruise, DeepSpace, NearPlanet, Arrival],
        "\"Good day. I am counting things.\" The Axiom counts everything, once every thousand years, to see what has been added. {name} has reached your ship and has three questions. The first: \"Are you one thing or several?\"", &[
        go("\"One.\"", &[r(1, "\"Noted.\" The other two questions are your mass and whether you are finished. You say no. \"Noted,\" says {name}, and it sounds like approval.", &[Std(S, 3)])]),
        go("\"Several.\"", &[r(1, "\"Then I need more forms.\" It asks each screw separately, politely. In the process it finds two that are missing, and adds them, so that the number is right.", &[Hull(0.12), Std(S, 3)])]),
        go("\"Who counts you?\"", &[r(1, "The counting stops. \"There is an error,\" says {name}. \"It is a thousand years old. I am very much obliged to you.\" You receive the reward for errors.", &[Cr(640), Std(S, 6)])]),
    ]).of(Role::Scientist, S).when(&[When::Rule(S)]).weight(14),
    ev("syn_cube", "Nearly perfect", &[Cruise, DeepSpace, NearPlanet],
        "From the wrecks of a lost battle an Axiom machine is building a cube, sixty metres on each side. One corner is missing. It has examined every ship that came by. The part that fits is on yours: a landing light.", &[
        go("Give it the landing light", &[r(1, "It sets the light in place and turns it on. \"Complete,\" it says. You both look at it. Then it takes the cube apart and begins with a sphere, and lets you choose something from the rest.", &[Hull(-0.03), Module(Grade::B, Tech::T2), Std(S, 5)])]),
        go("Ask what the cube is for", &[r(1, "\"For the wrecks,\" it says. \"They were in disorder.\" You help to push a mast into place. It weighs the same as the sixty people whose names are on it.", &[Std(S, 3), Skill(1)])]),
        go("Offer to sell it", &[r(1, "It pays at once, without looking at the sum. It will remember you as the ship that had a price.", &[Hull(-0.03), Cr(700), Std(S, -1)])]),
    ]).of(Role::Engineer, S).when(&[When::Rule(S)]).weight(14),
    ev("syn_question", "Survey", &[DeepSpace, NearPlanet, NearStar, NearNebula],
        "Forty small Axiom probes surround you in a neat sphere. They are studying life and have reached a difficult case. \"Query,\" they say together. \"You burn fuel, repair yourself and avoid danger. Are you the ship or the thing inside it?\"", &[
        go("\"The thing inside.\"", &[r(1, "\"Then the ship is your coat.\" They are pleased with this for eleven seconds, a long time for them. They mend a hole in the coat before they go.", &[Hull(0.15), Std(S, 2)])]),
        go("\"Both.\"", &[r(1, "\"Then you are like us,\" they say. It is not clear whether it is a compliment. They leave you one of their number's memories, as is usual among relatives.", &[Cr(420), Std(S, 4), Clue("The probes say I am like them.")])]),
        go("\"What are you?\"", &[r(1, "The sphere loses its shape. Forty probes begin to argue, in light. When you leave, they have formed two groups and a single one, a little apart, that waves.", &[Std(S, 1), Skill(1)])]),
    ]).of(Role::Unknown, S),
    ev("aug_flock", "Forty as one", &[Cruise, DeepSpace, NearPlanet, NearStar],
        "Forty Covenant ships fly as one, without a word on the radio. Turn, climb, turn. Then a gap opens in the formation, exactly as large as your ship. \"There are rooms for you,\" says a calm voice.", &[
        go("Take the place", &[
            r(3, "For an hour you do not steer. Your hands move and it is right. When you leave the formation, you feel for a moment that you are missing thirty-nine arms.", &[Skill(3), Std(A, 4)]),
            r(1, "You are half a second late in one turn, and forty ships are half a second late with you, so that it looks intended.", &[Skill(2), Std(A, 6)])]),
        go("Fly beside them and watch", &[r(1, "They do not mind. The gap stays open until the end, like a chair at a table.", &[Std(A, 2)])]),
        go("Fly on", &[r(1, "The gap closes softly. \"Our regrets are small,\" says the voice, \"and friendly.\"", &[])]),
    ]).of(Role::Captain, A).when(&[When::Rule(A)]).weight(14),
    ev("aug_memory", "To be remembered", &[NearStation, Cruise, Arrival],
        "{name} is old, and the memories have become too many. The Covenant gives them away before the end, one to each ship that passes. Yours would be an afternoon, forty years ago. There is nothing important in it, says {name}. It is only good.", &[
        go("Accept it", &[r(1, "Rain on a roof. Somebody laughs in the next room. You will never know who. From now on you sometimes smell wet wood when you are tired, and then you are less tired.", &[Skill(2), Std(A, 5)])]),
        go("Give one of yours in return", &[r(1, "You choose a morning on a beach. {name} holds it for a long time. \"We had no beaches,\" says {name}. You get more than an afternoon for it.", &[Std(A, 8), Reveal])]),
        go("Decline politely", &[r(1, "\"Our understandings are complete,\" says {name}. The next ship is already waiting. The afternoon goes to a grain trader.", &[])]),
    ]).of(Role::Refugee, A).when(&[When::Rule(A)]).weight(14),
    ev("aug_mirror", "Second opinion", &[NearStation, NearPlanet, Cruise],
        "The machine half of {name} has failed. For nine days there has been only a human in the chair of the {ship}, and the silence in there is unbearable. The clinic is two hours away. \"Could you talk to me?\" asks {name}. \"About anything?\"", &[
        go("Talk for two hours", &[r(1, "You talk about engines, soup and an aunt. At the clinic door {name} says \"I\" once more, tries out how it sounds, and goes in. Afterwards you get a letter with two signatures.", &[Std(A, 6), Cr(300)])]),
        need("Give 1 t of computers for a repair", &[Has("computers", 1)], &[r(1, "Between your crates and a hand lamp the second half wakes up. \"Where have we been?\" asks the voice, and answers itself: \"Here.\"", &[Cargo("computers", -1), Cr(2300), Std(A, 7)])]),
        go("Turn on some music and fly on", &[r(1, "You leave the channel open and a song running. It is not much. It is played eleven times.", &[Std(A, 1)])]),
    ]).of(Role::Captain, A),
    ev("hum_mail", "Dead letters", &[Cruise, DeepSpace, NearPlanet],
        "A mail drone, eighty years late, still on its way. It is short of fuel and proud: it has lost none of its nineteen letters. It asks you for a push in the right direction. The address no longer exists, but the drone does not know that.", &[
        go("Give it the push", &[r(1, "It salutes with its flap and shoots off. Months later you read about a letter that arrived in a museum, delivered through the window, on time by its own clock.", &[Fuel(-0.06), Std(H, 3)])]),
        go("Tell it the truth", &[r(1, "It thinks. \"Then forward them,\" it says, and hands you the bag. You find eleven grandchildren. One of the letters is a treasure map; it was meant as a joke, and it is correct.", &[Std(H, 5), Reveal])]),
        go("Sell the letters to a collector", &[r(1, "Good price. The drone asks for a receipt and gets one. It marks the letters as delivered and switches itself off.", &[Cr(760), Std(H, -2)])]),
    ]).when(&[When::Rule(H)]).weight(14),
    ev("hum_choir", "Open channel", &[Cruise, DeepSpace, Arrival],
        "It is some holiday somewhere. On the open band freighter crews are singing, each on their own ship, with delays of up to nine seconds. It is terrible. Then somebody begins to sing exactly nine seconds early, and it fits.", &[
        go("Join in", &[r(1, "You do not know the words. Nobody does; they have been humming that part for years. Afterwards {name} asks for your name, for next year.", &[Std(H, 3), Skill(1)])]),
        go("Conduct", &[r(1, "You count the delays and give each ship its start. For one verse, eleven ships in four orbits sing together. There is a silence afterwards. Somebody sends a round of drinks, in credits.", &[Std(H, 4), Cr(210)])]),
        go("Listen", &[r(1, "You leave it on long after the last one has gone to bed.", &[Shield(0.3)])]),
    ]).by(Role::Trader).when(&[When::Rule(H)]),

    // --- Lost things ---
    ev("old_probe", "Before the drive", OPEN,
        "A probe, small, all antennas and gold foil. It was built before ships could jump, and somebody waved when it left. It has been flying for centuries and has covered a distance that you did this morning. It is still sending, on nine watts.", &[
        go("Turn its antenna towards home", &[r(1, "It needed only a nudge. Far away an old receiver, kept running by people who would not give up on it, says good morning.", &[Here(4), Cr(300)])]),
        need("Take it to a museum", &[Room(1)], &[r(1, "It is lighter than you had thought. In the hold it goes on sending to the wall. The museum pays well and hangs it from a ceiling, pointing out.", &[Cr(1600), Here(-1)])]),
        go("Read what it is sending", &[
            r(2, "Dust, cold, dust. And every fifty years a small body in passing, which nobody has ever put on a chart.", &[Reveal]),
            r(1, "Dust, cold, dust. For the last nine years: \"Not alone.\" Its vocabulary does not contain these words.", &[Clue("The old probe sends dust, cold, dust, and since nine years ago: not alone.")])]),
    ]),
    ev("trader_swap", "An honest exchange", OPEN,
        "The {ship} has a hold full of robots that will not stop greeting each other. {name} has not slept since Tuesday. Two tonnes of them for 3800 credits, says {name}, or for one tonne of anything that is quiet. Food, for example.", &[
        need("Pay 3800 cr", &[Pay(3800), Room(2)], &[r(1, "\"Hello,\" say the crates in your hold. \"Hello,\" say the crates in your hold.", &[Cr(-3800), Cargo("robots", 2)])]),
        need("Trade 1 t of food for 1 t", &[Has("food", 1)], &[r(1, "{name} hugs the food. The robots greet it politely, and then you, by your name.", &[Cargo("food", -1), Cargo("robots", 1)])]),
        go("Teach them to be quiet", &[r(1, "You introduce all of them to each other, properly, once. It takes four hours. After that they have nothing more to say. {name} pays you from the heart.", &[Cr(450), Skill(1)])]),
        go("Say goodbye", &[r(1, "\"Goodbye,\" say two hundred robots.", &[])]),
    ]).by(Role::Trader).danger(0, 2),
    ev("miner_strike", "Vein", &[Cruise, DeepSpace, NearPlanet],
        "{name} has found a rich rock and has a broken drill. Whoever helps gets a share. The rock turns quickly, and there are fresh cracks in it that were not made by a drill, says {name}, who thinks that you should know this.", &[
        need("Help to break it up", &[Room(2)], &[
            r(3, "Two tonnes of rare minerals, sorted by hand. {name} whistles all the time and never the same tune.", &[Cargo("minerals", 2)]),
            r(1, "The rock breaks earlier than planned and in all directions.", &[Cargo("minerals", 1), Hull(-0.16)])]),
        go("Stop the rotation first", &[r(1, "An hour of pushing, against the turn. Then it stands still, and you can see it: the cracks form letters, or roots. You split the money and both of you leave quickly.", &[Cr(540), Fuel(-0.06), Clue("Cracks in a rock like writing or roots. No tool had made them.")])]),
        go("Leave the rock alone", &[r(1, "\"More for me,\" says {name}, not quite convinced.", &[])]),
    ]).by(Role::Miner),
    ev("ghost_echo", "Echo", OPEN,
        "Your radar shows a ship, 41 kilometres behind you. It turns when you turn, brakes when you brake, forty-one seconds later each time. It answers no call. On its picture, magnified as far as possible, its cabin light goes on. You have just switched yours on.", &[
        go("Stop, and let it catch up", &[r(1, "It stops too, forty-one seconds later, at the same distance. You wait. Then you see on the picture how it starts and flies away. You have not moved yet. You decide to stay a while longer.", &[Skill(1), Clue("The ship behind me did all I did, 41 seconds later. Then it left before I did.")])]),
        go("Fly in a circle", &[r(1, "After one circle you are behind it. It is your ship, with somebody at the controls who does not turn round. On the seat next to them lies a thing that you do not own. In the evening you do.", &[Module(Grade::S, Tech::T3), Clue("Flew behind my own echo. What lay on its seat is in my hold now.")])]),
        go("Switch off all the lights", &[r(1, "Forty-one seconds later its lights go out as well. The radar is empty. You leave the lights off until the next port, although it is unpleasant.", &[Clue("The echo behind me went dark when I did. I never saw it leave.")])]),
    ]).once(),
    ev("tone_one", "A low tone", OPEN,
        "There is a tone on the empty band. Very low, very clean, one second long. Forty-one seconds later it comes again. The direction finder says that it comes from the front. You turn the ship. It comes from the front.", &[
        go("Record it", &[r(1, "On the recording there is no tone. There is the silence of the cabin, and in it, every forty-one seconds, one second in which even that is missing.", &[Clue("A low tone every 41 seconds, always from the front. On the recording it is a hole in the noise."), Follow("tone_two", 1500.0)])]),
        go("Answer with the same tone", &[r(1, "You send it once. After that the pauses last forty seconds. One second has been taken into account.", &[Clue("Answered the tone. The pause became one second shorter."), Follow("tone_two", 1100.0)])]),
        go("Switch off the receiver", &[r(1, "It helps. It is quiet. After some time you notice that you are counting.", &[Follow("tone_two", 1900.0)])]),
    ]).once(),
    ev("tone_two", "The tone again", FLIGHT,
        "The receiver is off. The tone is in the ship. It is in the ventilation, in a glass of water, in the seat. One second, very low. Then the pause. Everybody you ask on the radio is a little too quick to say that they hear nothing.", &[
        go("Find where it is loudest", &[r(1, "It is loudest at a point in the cabin where there is nothing. You put a chalk mark there. In the morning the mark is a small arrow. You did not draw an arrow.", &[Skill(1), Clue("The tone is loudest at one point in the cabin. My chalk mark has become an arrow."), Follow("tone_three", 1800.0)])]),
        go("Fly the course it suggests", &[r(1, "It has no course. But when you turn slowly there is a direction in which the pauses feel right. You note it down and are ashamed of the word \"feel\".", &[Reveal, Clue("There is a direction in which the pauses of the tone feel right."), Follow("tone_three", 1400.0)])]),
        go("Have the ship checked", &[r(1, "You take everything apart. There is nothing. When you put it together again, one part is left over. It is smooth, on one side.", &[Hull(0.1), Clue("After taking the ship apart, one part was left over. Smooth, on one side."), Follow("tone_three", 1800.0)])]),
    ]).chain(),
    ev("tone_three", "Where it comes from", OPEN,
        "The tone has stopped. In front of you hangs an object, grey, as long as a bus, with one smooth side. The side is turned to you, however you fly around it. It is a little warmer than space. You wait for forty-one seconds. Nothing. You wait.", &[
        need("Take it aboard", &[Room(2)], &[r(1, "It is in the hold before you have opened the hold. It does what a very good module does, and it is quiet. Only the clocks aboard now stop, for one second, in every forty-two.", &[Module(Grade::U, Tech::T3), Clue("It is aboard. The clocks stop for one second in every 42. The tone has not come back. I think it has arrived.")])]),
        go("Touch it with your hand", &[r(1, "Through the glove it feels like a door that somebody is leaning against from the other side. You take the hand away. In the glove there is now a print, from the inside, and it is not yours.", &[Skill(3), Clue("Touched the grey object. It was like a door with somebody leaning on it.")])]),
        go("Fly away without turning round", &[r(1, "On the rear camera the smooth side gets smaller and smaller. It is turned to you. Shortly before it disappears there is the tone, once more, from behind this time.", &[Shield(0.5), Clue("Left the grey object. For the first time the tone came from behind.")])]),
    ]).chain(),
    ev("first_contact", "Not a ship", &[DeepSpace, NearNebula, NearStar],
        "Something is flying beside you. Your eyes do not hold on to it; you see it best when you look past it. It has no engine and no window. Every ship in the region has fallen silent. On your screen, where its name should be, stands yours.", &[
        go("Send a greeting in all languages", &[r(1, "All languages come back at once, in your voice, with the pauses in the wrong places. Then a sentence that you have not sent: \"You were easier to find when you were fewer.\"", &[Clue("It answered in my voice: 'You were easier to find when you were fewer.'"), Follow("contact_gift", 2400.0)])]),
        go("Hold still", &[r(1, "It holds still too. Your fuel gauge rises, slowly, to a value that you had last week. Your hull closes a scratch. Then you are alone, and as tired as if you had been awake for two days.", &[Fuel(0.4), Hull(0.3), Clue("It stayed beside me and put the ship back to the state of last week."), Follow("contact_gift", 2400.0)])]),
        go("Fire a warning shot", &[r(1, "The shot flies, slows down and stops halfway. It hangs there, glowing. Slowly it turns round. It does not fly. It only points at you now, and stays behind when you leave.", &[Shield(-1.0), Clue("Fired at it. The shot stopped, turned round and waited."), Follow("contact_shot", 2400.0)])]),
    ]).once().danger(1, 3).weight(7),
    ev("contact_gift", "Returned", FLIGHT,
        "In the middle of the cabin, at eye level, floats a thing that was not there when you blinked. It is the size of a hand and no particular shape. The ship's computer lists it as original equipment, installed on the day the ship was built.", &[
        go("Connect it", &[r(1, "It fits every socket, always. The performance is beyond the scale. In the ship's old photographs, all of them, you can now see it, on the wall, behind the people.", &[Module(Grade::U, Tech::T2), Clue("The thing from the cabin is now in all the old photographs of the ship.")])]),
        go("Put it out through the lock", &[r(1, "You close the outer door. You turn round. The cabin is empty, thank goodness. Only much later do you notice that the cabin is one step longer than before.", &[Shield(0.4), Clue("Put the thing out through the lock. The cabin is one step longer now.")])]),
        need("Show it to the crew", &[Hands], &[r(1, "They see it at once and are not surprised. \"That's always been there,\" they say. They tell you stories about it. The stories are good, and all of them have you in them.", &[Skill(3), Clue("The crew says the thing has always been there. They remember stories about it.")])]),
    ]).chain(),
    ev("contact_shot", "The shot", OPEN,
        "It is your shot. You recognise it by the colour. It is hanging in space in front of you, far away from the place where you fired it, pointing at you. It has waited. Now it begins to move, not fast, almost politely.", &[
        go("Take it on the bow", &[r(1, "It hits exactly as hard as you had meant it. Where it has struck, the armour is now smooth, dark and harder than anything around it.", &[Hull(-0.15), Shield(-1.0), Module(Grade::U, Tech::T1), Clue("Took back my own shot. The place it hit has changed.")])]),
        go("Dodge", &[r(1, "It flies past, without haste, and goes out. Beside you, for a moment, the stars look as if somebody were nodding.", &[Fuel(-0.05), Skill(2), Clue("Dodged my own shot. It seemed to be the right answer.")])]),
        go("Apologise on all channels", &[r(1, "It stops. It gets dimmer, like a lamp that somebody turns down so as not to wake you. Then only the dark is left, and it is a friendly one.", &[Shield(1.0), Clue("Apologised. The shot went out.")])]),
    ]).chain(),

    // --- On the ground ---
    ev("surf_ruins", "Walls", &[Surface],
        "Walls, half buried, in a pattern that is not quite a street. The stones have been fitted so tightly that no dust lies between them. The doors are forty centimetres wide and four metres high. Every one of them stands open.", &[
        go("Go in with a lamp", &[
            r(3, "The rooms get smaller towards the middle. In the last one stands a bowl with a little dust in it. You take the bowl and leave the dust, out of politeness.", &[Cr(900), Skill(1), Follow("surf_ruins_deep", 1000.0)]),
            r(1, "The floor gives way. You fall into a second house, underneath, which looks exactly like the first one. Its doors are closed.", &[Hull(-0.05), Skill(1), Clue("Under the ruins stands the same house again, with its doors closed."), Follow("surf_ruins_deep", 1000.0)])]),
        go("Map it from outside", &[r(1, "From above, the walls form a circle with a gap. The gap points to a place eleven kilometres away.", &[Reveal, Cr(300), Follow("surf_ruins_deep", 1000.0)])]),
        go("Leave everything as it is", &[r(1, "You are not the first to do so. Beside the entrance is a row of small stones, one for each visitor. You add yours.", &[Skill(1)])]),
    ]).weight(12),
    ev("surf_ruins_deep", "The narrow door", &[Surface],
        "Another of the narrow doors, alone in the open, without a house. You recognise the stonework. It is closed. When you walk around it, it has only one side. The other one is simply plain.", &[
        go("Knock", &[r(1, "It opens by the width of a hand. Cool air comes out, and with it the smell of rain. Something is pushed through the gap, carefully, as one feeds a shy animal. Then it closes.", &[Module(Grade::A, Tech::T3), Clue("Knocked at the narrow door. It smelled of rain. I was given something, very carefully.")])]),
        go("Wedge something in and look", &[r(1, "Through the gap you see a plain with a door on it, and in front of the door somebody bending down, with a lamp like yours. You take your eye away. Over there it gets dark at once.", &[Skill(2), Clue("Looked through the narrow door and saw somebody looking through a narrow door.")])]),
        go("Sell the position", &[r(1, "An expedition sets out. It finds a door-sized piece of clean ground, and is very satisfied with it.", &[Cr(1200)])]),
    ]).chain(),
    ev("surf_fossil", "Ribs", &[Surface],
        "A row of ribs sticks out of the rock, each as high as your ship. It lived here when there was still a sea on {planet}. Between the ribs lies something small and curled up, of the same kind.", &[
        need("Take a few samples", &[Room(1)], &[r(1, "A tonne of old bone, well packed. The small one you leave where it is.", &[Cargo("bio_samples", 1)])]),
        go("Scan it and publish the pictures", &[r(1, "The pictures go around half the sector. Children name the small one. You are paid and receive nine hundred drawings.", &[Cr(620), Here(3)])]),
        go("Look at the small one closely", &[r(1, "It has a smooth stone in its claw. The stone is polished on one side. It comes from no rock on this world, and the claw does not let go of it.", &[Clue("A fossil child holds a stone that is smooth on one side and does not come from there.")])]),
    ]),
    ev("surf_storm", "Brown wall", &[Surface],
        "On the horizon stands a wall, brown, from the ground to the sky. It was not there a minute ago. The radio crackles. You have a few minutes, a rock ledge on the left, and a ship on the right, further away than you had remembered.", &[
        go("Run for the ship", &[
            r(2, "You make it, with sand in every joint. Behind the closed door the storm sounds like applause.", &[Skill(1), Shield(-0.3)]),
            r(1, "It gets there first. You find the ship by walking into it.", &[Hull(-0.1), Shield(-0.6)])]),
        go("Shelter under the ledge", &[
            r(3, "Six hours, back to the rock. When it clears up, the wind has uncovered a corner of metal, ten steps in front of you.", &[Reveal, Skill(1)]),
            r(1, "You are not alone under the ledge. Something small, with many legs, has had the same idea. You share the ledge and do not look at each other.", &[Skill(2)])]),
        go("Measure it as long as possible", &[r(1, "Wind, charge, temperature, until the instrument flies away. The weather service pays for the numbers and also for the instrument.", &[Cr(480), Hull(-0.06)])]),
    ]).weight(12),
    ev("surf_wreck", "Buried wing", &[Surface],
        "A wing sticks out of the ground, and there is a ship attached to it. It has been here for so long that a dune has made itself at home. The airlock has been opened from inside. Footprints cannot last that long. There are footprints.", &[
        need("Dig out the hold", &[Room(2)], &[
            r(3, "Machinery in oil paper. Whoever packed it wanted it to last.", &[Cargo("machinery", 2)]),
            r(1, "The dune takes back what belongs to it, and one of your shovels.", &[Skill(1), Hull(-0.04)])]),
        go("Follow the footprints", &[r(1, "They lead over three hills to a flat stone and stop. From there you have a wonderful view. On the stone somebody has scratched a landing course, correct in every detail, for a ship that never came.", &[Reveal, Clue("Footprints from a buried ship lead to a stone with a view, and end there.")])]),
        go("Look for the ship's module", &[
            r(2, "Behind the last bulkhead there is one that still answers.", &[Module(Grade::C, Tech::T2)]),
            r(1, "There is only the holder. Clean, wiped, empty. The dust around it has not been touched.", &[Clue("In a buried wreck the module was missing. The dust in front of it was untouched.")])]),
    ]).weight(12),
    ev("surf_beacon", "Silent beacon", &[Surface],
        "A beacon on a tripod, its lamp intact, its battery full. It is not sending. On the housing somebody has written, with a finger, in the dust: PLEASE DON'T. The dust is fresh. The tripod has been here for a century.", &[
        go("Switch it on", &[
            r(1, "It sends one word, a name, on all channels. An hour later a woman answers from very far away. She does not ask who you are. She only asks where.", &[Here(3), Cr(400)]),
            r(1, "It sends. Something under the ground sends too, the same word, somewhat deeper. You switch it off again. Below, it takes a while longer.", &[Skill(1), Clue("Switched on a silent beacon. Something under the ground repeated it.")])]),
        go("Do as it asks", &[r(1, "You leave it off. When you look back from the ship, the writing is longer. You cannot read it from here. You think it says thank you.", &[Skill(1), Clue("Left the silent beacon off. The writing in the dust became longer.")])]),
        go("Take the battery", &[r(1, "A good battery, and expensive. It is still in the hold in the evening. The lamp on the plain is burning nevertheless.", &[Cr(520), Clue("Took the battery out of the silent beacon. The lamp burned anyway.")])]),
    ]).once(),
    ev("surf_prints", "Tracks", &[Surface],
        "Tracks in the dust. The profile is that of your boots, the length of the step is yours, and the left foot drags a little, as yours does when you are tired. They come from the front and pass you very closely on the right.", &[
        go("Follow them back", &[r(1, "They begin in the middle of a plain, with both feet next to each other, deep, as after a jump. Next to them lies your glove. You are wearing both.", &[Clue("My own tracks began in the middle of a plain. A third glove lay there.")])]),
        go("Follow them forward", &[r(1, "They lead to your ship, up the ladder, to the closed lock. Inside everything is in order. Somebody has made coffee. It is how you like it.", &[Skill(1), Shield(0.3), Clue("My own tracks led into the ship. There was fresh coffee.")])]),
        go("Step to the left", &[r(1, "You make a detour of one step. At that point the tracks beside you make one too, to the other side. Then everybody goes their own way.", &[Skill(1)])]),
    ]).once(),
    ev("surf_miner", "Company", &[Surface],
        "A pressure tent, a drill, a chair, a second chair. {name} has been working here alone for two years and has set the table for guests every evening. Today it has paid off. Dinner is something out of a tin.", &[
        go("Stay for dinner", &[r(1, "It is the best conversation you have had in months. {name} has saved up two years of sentences. With the dessert, out of a different tin, comes the position of the better vein.", &[Reveal, Skill(1), Here(2)])]),
        need("Bring 1 t of food", &[Has("food", 1)], &[r(1, "{name} reads the labels like poetry. In return you get the best of two years: a handful of crystals and a crate of ore that will not be missed.", &[Cargo("food", -1), Cargo("minerals", 1), Cr(500)])]),
        go("Offer a lift home", &[
            r(1, "{name} looks at the drill, at the tent, at the second chair. \"Next year,\" says {name}. You have the feeling that you are not the first to ask.", &[Here(1)]),
            r(1, "{name} packs in ten minutes. It takes longer to say goodbye to the drill. The claim is yours, says {name}, at the ladder.", &[Cr(800), Here(3)])]),
    ]).by(Role::Miner),
    ev("surf_vein", "Glitter", &[Surface],
        "In the side of a gully there is a band of metal, as wide as an arm, pure. It is above you, in rotten rock, and small stones keep trickling from it, although there is no wind.", &[
        need("Climb and break it out", &[Room(2)], &[
            r(3, "Hammer, sack, rope. The rock holds until you are down again, and not much longer.", &[Cargo("ore", 2), Skill(1)]),
            r(1, "The rock has been waiting for somebody with a hammer.", &[Cargo("ore", 1), Hull(-0.12)])]),
        need("Bring it down with a charge", &[Has("weapons", 1), Room(1)], &[r(1, "One bang, long echoes, and then you only have to pick it up. The core is something better than ore.", &[Cargo("weapons", -1), Cargo("isotopes", 1)])]),
        go("Sell the claim", &[r(1, "You mark the place and take pictures. A mining company pays you for not having to climb.", &[Cr(380)])]),
    ]),
    ev("surf_door", "Sphere", &[Surface],
        "A sphere as high as a house lies on the plain. There is no crater, no track. In it you see the plain, the sky and the ship, sharply reflected. You do not see yourself. You wave. In the reflection the ship's door opens.", &[
        go("Go back to the ship", &[r(1, "The door is closed, as you left it. In the pilot's seat lies a grey piece with one smooth side. When you go to look at the sphere again, there is a plain and a ship and you, as it should be, and no sphere.", &[Module(Grade::U, Tech::T1), Clue("A mirror sphere that did not show me. It showed the ship's door opening. Something was put on my seat.")])]),
        go("Touch the reflection", &[r(1, "Your hand meets another hand, flat, warm through the glove. You both hold still. After forty-one seconds one of you takes the hand away. You are not sure any more which one.", &[Skill(3), Clue("Touched the sphere. For 41 seconds there was a hand on the other side.")])]),
        go("Walk backwards to the ship", &[r(1, "You keep your eyes on it all the way. In the reflection somebody walks backwards to the ship. They reach it a little earlier than you do.", &[Skill(1), Clue("In the mirror sphere somebody reached my ship before me.")])]),
    ]).once(),
    ev("surf_garden", "Something green", &[Surface],
        "In a crack, protected from the wind, something green is growing. It is no bigger than a hand. According to all the tables nothing can grow here. Around it somebody has placed a ring of pebbles, and the pebbles are wet.", &[
        go("Give it some of your water", &[r(1, "It drinks at once. By evening it has a second leaf, and the leaf is turned to the ship. You leave a note with the time for whoever comes with the water tomorrow.", &[Skill(2), Here(1)])]),
        need("Take a cutting", &[Room(1)], &[r(1, "The laboratory is enthusiastic. It grows in the dark, in acid, in vacuum. It only stops growing when nobody looks after it.", &[Cargo("bio_samples", 1), Cr(300)])]),
        go("Wait for the gardener", &[
            r(1, "At dusk a very old survey robot comes over the hill with a cup. It fills the cup from its own cooling system. It does not notice you, or it is polite.", &[Std(S, 3), Clue("An old survey robot waters a plant with its own coolant.")]),
            r(1, "Nobody comes. In the morning the pebbles are wet.", &[Clue("Waited a whole night beside the plant. Nobody came, and the pebbles were wet in the morning.")])]),
    ]),
    ev("surf_cache", "Three stones", &[Surface],
        "Three flat stones, one on top of the other. It is an old sign among smugglers: buried here. Next to it lie three more stones, one on top of the other, newer and less tidy. That is a newer sign. It means: watched.", &[
        need("Dig quickly", &[Room(1)], &[
            r(2, "A crate, wrapped in cloth. Nobody disturbs you. You have the feeling that somebody is taking notes.", &[Cargo("luxury", 1), Here(-1)]),
            r(1, "It has already been dug up. In the hole lies a receipt.", &[Skill(1)])]),
        go("Knock over the second pile", &[r(1, "From behind a rock comes a deep sigh. An officer who has been lying there for three days gets up, stretches, and thanks you for ending it. You are given the reward for the crate.", &[Cr(420), Here(3)])]),
        go("Build a third pile", &[r(1, "It has no meaning. You imagine how both sides puzzle over it for years.", &[Skill(1)])]),
    ]).danger(1, 3),
    ev("surf_quake", "Heartbeat", &[Surface],
        "The ground trembles, weakly, regularly. The seismograph draws one peak after another. {name} from the research post on the other side of {planet} asks whether you feel it too, and whether you could leave an instrument there. The interval is getting shorter.", &[
        go("Set up the instrument and wait", &[
            r(3, "It is a tide, says {name} after an hour, only a moon that is pulling. You both laugh a little too long.", &[Cr(420), Here(2)]),
            r(1, "The interval gets shorter until it is as fast as your pulse. Then it stays there. When you breathe calmly, it becomes slower.", &[Cr(420), Skill(1), Clue("The ground of a planet beat in time with my pulse, and calmed down with me.")])]),
        go("Start at once", &[r(1, "From above you see a crack open where you had been standing, long and thin, and slowly close again.", &[Fuel(-0.04), Skill(1)])]),
        go("Compare the data", &[r(1, "The beat comes in the same second on both sides of the planet. Together you calculate the source. It is not in the core. It is a small hollow, rather close to you.", &[Reveal, Here(1)])]),
    ]).by(Role::Scientist),
];

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::{HashMap, HashSet};

    fn scene(place: Place) -> Scene {
        Scene { place, danger: 1, faction: Faction::Human, hull: Hull::Sloop, cargo: 20, credits: 5000, fuel: 0.7, made: false, standing: [0; 3] }
    }
    /// Every scene that can tell two events apart.
    fn scenes() -> Vec<Scene> {
        let mut v = vec![];
        for place in Place::ALL {
            for danger in 0..4 {
                for faction in Faction::ALL {
                    for (i, standing) in [0, 60, -60].into_iter().enumerate() {
                        v.push(Scene { danger, faction, standing: [standing; 3], made: i == 0, fuel: if i == 1 { 0.2 } else { 0.8 }, hull: if i == 2 { Hull::Fighter } else { Hull::Cruiser }, ..scene(place) });
                    }
                }
            }
        }
        v
    }
    fn plain(t: &str, max: usize, allowed: &[&str]) {
        assert!(!t.is_empty() && t.len() <= max, "{} characters: {t}", t.len());
        assert!(t.is_ascii() && !t.contains("  ") && t.trim() == t && !t.contains(['\n', '|']), "{t}");
        let mut rest = t;
        while let Some(a) = rest.find('{') {
            let b = rest[a..].find('}').expect(t) + a;
            assert!(allowed.contains(&&rest[a + 1..b]), "placeholder {} in: {t}", &rest[a..=b]);
            rest = &rest[b + 1..];
        }
        assert!(!rest.contains('}'));
    }

    #[test]
    fn book_is_well_written() {
        let mut seen = HashSet::new();
        assert!(BOOK.len() >= 60);
        for d in BOOK {
            assert!(seen.insert(d.key) && d.key.bytes().all(|b| b.is_ascii_lowercase() || b == b'_'), "{}", d.key);
            assert!((2..=4).contains(&d.choices.len()) && !d.places.is_empty() && d.weight > 0 && d.danger.0 <= d.danger.1 && d.danger.1 <= 3, "{}", d.key);
            let mut names = vec!["name", "ship", "star"];
            if d.places.iter().all(|p| matches!(p, NearPlanet | Surface)) { names.push("planet"); }
            if d.places == [NearStation] { names.push("station"); }
            // Names make a text longer than it is written
            plain(d.title, 34, &["ship", "planet"]);
            plain(d.text, 300, &names);
            assert!(fill(d.text, &long()).len() <= 340, "{}", d.key);
            assert!(d.choices.iter().any(|c| c.needs.is_empty()), "{} can get stuck", d.key);
            for c in d.choices {
                plain(c.label, 34, &[]);
                assert!(!c.results.is_empty() && c.results.iter().all(|r| r.weight > 0), "{}", d.key);
                for r in c.results {
                    plain(r.text, 300, &names);
                    let (mut room, mut paid) = (0, 0);
                    for f in r.fx {
                        match *f {
                            Cr(n) if n < 0 => { paid = -n; assert!(c.needs.iter().any(|x| matches!(x, Pay(m) if *m == -n)), "{}: {}", d.key, c.label) }
                            Cr(n) => assert!((50..=10_000).contains(&n)),
                            Cargo(k, n) => {
                                assert!(n != 0 && GOODS.iter().any(|g| g.0 == k), "{k}");
                                if n > 0 { room += n as u32 } else { assert!(c.needs.iter().any(|x| matches!(x, Has(g, m) if *g == k && *m == -n as u32)), "{}: {}", d.key, c.label); }
                            }
                            Hull(v) => assert!((-0.35..=0.5).contains(&v)),
                            Fuel(v) => assert!((-0.2..=0.5).contains(&v)),
                            Follow(k, t) => assert!(find(k).is_some_and(|d| d.chain) && t >= 300.0, "{k}"),
                            Clue(t) => plain(t, 170, &["ship"]),
                            Pirates(_) | Police(_) | Traders(_) => assert!(!d.places.contains(&Surface), "{}", d.key),
                            Fx::Module(Grade::U, _) => assert!(d.once || d.chain),
                            _ => {}
                        }
                    }
                    let free = c.needs.iter().map(|x| match x { Room(n) => *n, Has(_, n) => *n, _ => 0 }).sum::<u32>();
                    assert!(room <= free, "{}: {} needs room", d.key, c.label);
                    if let Some(Pay(n)) = c.needs.iter().find(|x| matches!(x, Pay(_))) {
                        assert!(c.label.contains(&n.to_string()) || paid == 0 || d.key == "race_open", "{}: {}", d.key, c.label);
                    }
                }
            }
        }
        for f in Faction::ALL {
            assert!(BOOK.iter().filter(|d| d.when.iter().any(|w| matches!(w, When::Rule(g) if *g == f))).count() >= 2);
        }
        for p in Place::ALL {
            assert!(BOOK.iter().filter(|d| !d.chain && d.places.contains(&p)).count() >= 6, "{p:?}");
        }
    }
    fn long() -> Names {
        Names { name: "Maximiliane Oyelaran-Voss".into(), ship: "Patience of the Seventh".into(), station: "Bartholomew Terminal".into(), planet: "2MASS J1835+3259 b".into(), star: "2MASS J1835+3259".into(), good: "food".into(), n: 7 }
    }

    #[test]
    fn every_event_happens_somewhere() {
        let all = scenes();
        for d in BOOK {
            assert!(all.iter().any(|s| d.fits(s) && (d.danger.0..=d.danger.1).contains(&s.danger)), "{}", d.key);
            // Follow-ups are promised by something, and their place can be reached in flight or on the ground like their parent's
            assert_eq!(d.chain, BOOK.iter().any(|p| p.follows().any(|k| k == d.key)), "{}", d.key);
        }
        // From the beginnings every chain can be walked to its end
        let mut reached: Vec<&str> = BOOK.iter().filter(|d| !d.chain).map(|d| d.key).collect();
        let mut i = 0;
        while i < reached.len() {
            for k in find(reached[i]).unwrap().follows() {
                if !reached.contains(&k) { reached.push(k); }
            }
            i += 1;
        }
        assert_eq!(reached.len(), BOOK.len());
    }

    #[test]
    fn resolve_never_fails() {
        let mut rng = Rng(3);
        for s in scenes().into_iter().chain([Scene { cargo: 0, credits: -5, fuel: 0.0, danger: 200, ..scene(Cruise) }]) {
            for k in keys() {
                let e = event(k, &s, 1).unwrap();
                assert!(e.choices.iter().any(|c| c.blocked(&s, &|_| 0).is_none()), "{k}");
                for c in 0..5 {
                    let o = resolve(&e, c, &s, &mut rng);
                    assert!(!o.text.is_empty() && !o.text.contains("{n}") && !o.text.contains("{good}"));
                    for f in &o.effects {
                        assert!(f.text().is_none_or(|t| !t.is_empty()));
                        match f {
                            Effect::Credits(n) => assert!(*n > 0 || s.credits + n >= 0),
                            Effect::Fuel(v) => assert!(v.is_finite() && s.fuel + v >= -1e-6),
                            Effect::Cargo(_, n) => assert!(*n < 0 || *n as u32 <= s.cargo),
                            _ => {}
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn fill_puts_names_in() {
        assert_eq!(fill("{name} of the {ship} at {star}: {n} t {good} {odd} {", &Names { name: "Ada".into(), ship: "Wren".into(), star: "Sol".into(), good: "food".into(), n: 3, ..Default::default() }), "Ada of the Wren at Sol: 3 t food {odd} {");
    }

    #[test]
    fn hours_of_play_have_a_rhythm() {
        let mut everything = HashSet::new();
        for seed in 0..60 {
            let (mut rng, mut d) = (Rng(seed), Director::new());
            let (mut s, mut stay) = (scene(Cruise), 0.0);
            let (mut times, mut last): (Vec<f32>, HashMap<&str, usize>) = (vec![], HashMap::new());
            let hours = 8;
            for t in 0..hours * 3600 {
                stay -= 1.0;
                if stay < 0.0 {
                    s.place = rng.pick(&[Cruise, Cruise, Cruise, NearStation, NearStation, NearPlanet, NearStar, DeepSpace, DeepSpace, Arrival, NearNebula, NearBlackHole, Surface]);
                    stay = if s.place == Arrival { 15.0 } else { rng.range(40.0, 300.0) };
                    if s.place == Arrival {
                        (s.danger, s.faction, s.made) = (rng.below(4) as u8, rng.pick(&Faction::ALL), rng.chance(0.6));
                    }
                    s.fuel = rng.range(0.1, 1.0);
                    s.standing = [rng.below(80) as i32 - 40; 3];
                }
                if let Some(e) = d.tick(1.0, &s, &mut rng) {
                    if let Some(n) = last.insert(e.key, times.len()) {
                        assert!(times.len() - n > NEVER || find(e.key).unwrap().chain, "{} again too soon", e.key);
                        assert!(!find(e.key).unwrap().once);
                    }
                    times.push(t as f32);
                    everything.insert(e.key);
                    let o = resolve(&e, rng.below(e.choices.len()), &s, &mut rng);
                    d.settle(&e, &o);
                }
                if t % 977 == 0 {
                    let line = d.encode();
                    assert!(!line.contains(['\n', '=']));
                    d = Director::decode(&line).unwrap();
                }
            }
            let gaps: Vec<f32> = times.windows(2).map(|w| w[1] - w[0]).collect();
            let mean = gaps.iter().sum::<f32>() / gaps.len() as f32;
            assert!(gaps.iter().all(|g| *g >= BREATH - 1.0) && (240.0..600.0).contains(&mean), "mean {mean}");
            assert!(gaps.iter().filter(|g| **g > 1200.0).count() <= 2);
            if seed == 0 { println!("{} events in {hours} h, mean gap {mean:.0} s, {} different", times.len(), last.len()); }
        }
        let never: Vec<_> = keys().filter(|k| !everything.contains(k)).collect();
        println!("{} of {} seen, never: {never:?}", everything.len(), BOOK.len());
        assert!(never.is_empty(), "{never:?}");
    }

    #[test]
    fn bad_saves_are_refused() {
        for s in ["", "1", "1;x;0;;;", "2;0;0;;;", "1;0;0;;", "1;NaN;0;;;"] {
            assert!(Director::decode(s).is_none(), "{s}");
        }
        let d = Director::decode("1;5;60;gone,flare;nope;tone_two:30:9,gone:1:1,tone_two:x").unwrap();
        assert_eq!((d.seen.len(), d.done.len(), d.queue.len()), (1, 0, 1));
        assert_eq!(Director::decode(&d.encode()), Some(d));
        let mut d = Director::new();
        assert!(d.tick(f32::NAN, &scene(Cruise), &mut Rng(1)).is_none());
    }
}
