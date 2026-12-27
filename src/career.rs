//! The life of the pilot around the flying: commander and crew, missions, standing, stories, journal and pay.

use crate::economy::{self, good_index, Market, GOODS};
use crate::events::{self, Director, Effect, Names, Outcome, Place, Scene};
use crate::fit::{Fit, Module};
use crate::galaxy::{self, low_orbit, Body, Class, Kind};
use crate::game::{hostile, Drift, Event, Game, Loot, Mode, Target};
use crate::kinds::{Faction, Hull};
use crate::missions::{self, Craft, Desk, Done, Find, Goal, Happening, Mission, Near, Progress, Standing};
use crate::people::{self, Bonus, Crew, Person, Role};
use crate::rng::{derive, Rng};
use crate::ship::{Ship, Team};
use macroquad::math::DVec2;
use std::collections::BTreeMap;

/// Something learned that a station pays for.
#[derive(Clone, PartialEq, Debug)]
pub struct Data { pub name: String, pub value: i64 }

/// A story that waits for an answer, or shows how it ended.
#[derive(Clone, Debug)]
pub struct Story { pub event: events::Event, pub text: String, pub person: Option<Person>, names: Names, pub end: Option<(String, Vec<String>)> }

pub struct Career {
    pub crew: Crew,
    pub standing: Standing,
    pub missions: Vec<Progress>,
    /// Numbers of offers that are taken or over.
    pub used: Vec<u64>,
    pub director: Director,
    /// Markets that the pilot has traded with.
    pub markets: BTreeMap<(usize, usize), Market>,
    /// Modules that lie in the hold and wait for a slot.
    pub spares: Vec<Module>,
    pub data: Vec<Data>,
    /// Bodies that were surveyed, as system and number.
    pub surveyed: Vec<(usize, usize)>,
    /// Finds of life, minerals and metals, by system, body and region.
    pub fields: BTreeMap<(usize, usize, usize), [u8; 3]>,
    /// Latest last.
    pub journal: Vec<String>,
    pub story: Option<Story>,
    /// Title and text of a find on the ground.
    pub tale: Option<(String, String)>,
    pub landings: u32,
    /// Unpaid wages of the crew, and of course they remember.
    pub owed: f64,
    /// Seconds left of the survey of the body below.
    pub survey: Option<(usize, f32)>,
    /// Lines on the radio: name and text, latest last.
    pub log: crate::comms::Log,
    pub talk: Option<crate::comms::Talk>,
    /// Ship or station that the pilot talks to, and the person there.
    pub other: Option<(Target, Person)>,
    /// A ship that calls, and how many seconds it will wait.
    pub incoming: Option<(u32, f32)>,
    bonus: Bonus,
    /// Time of the last arrival, for stories about new places.
    arrived: f64,
    whisper: f32,
}

/// Name of a ship, always the same for the same seed.
pub fn vessel(seed: u64, f: Faction) -> String {
    let mut r = Rng(derive(seed, 0x5417));
    match f {
        Faction::Human => format!("{} {}", r.pick(&["Patient", "Northern", "Silver", "Second", "Quiet", "Long", "Bright", "Honest", "Distant", "Broken", "Iron", "Early", "Last", "Red", "Open", "Steady", "Lucky", "Salt", "Hollow", "Golden"]), r.pick(&["Morning", "Harvest", "Anchor", "Lantern", "Promise", "Tide", "Heron", "Compass", "Winter", "Answer", "Orchard", "Meridian", "Sparrow", "Bargain", "Horizon", "Kettle", "Bridge", "Letter", "Monsoon", "Signal"])),
        Faction::Augmented => format!("{} of {}", r.pick(&["Voice", "Hand", "Memory", "Garden", "Measure", "Breath", "Mirror", "Choir", "Thread", "Pulse", "Vessel", "Lens"]), r.pick(&["Glass", "Amber", "Two Minds", "Slow Light", "the Ninth Hour", "Copper", "Still Water", "Many", "Ash", "the Graft", "Low Tide", "Concord"])),
        Faction::Synthetic => format!("{} {}", r.pick(&["Axis", "Null", "Vector", "Theorem", "Lattice", "Residue", "Proof", "Limit", "Kernel", "Integral", "Cipher", "Parity"]), 11 + r.below(988)),
    }
}

impl Career {
    pub fn new(pilot: u64) -> Career {
        let mut me = Person::new(derive(pilot, 0xC0DE), Faction::Human, Role::Commander);
        me.rank = 1;
        me.skill = 2;
        Career {
            crew: Crew::alone(me), standing: Standing::default(), missions: vec![], used: vec![], director: Director::new(), markets: BTreeMap::new(), spares: vec![], data: vec![], surveyed: vec![], fields: BTreeMap::new(), journal: vec![], story: None, tale: None,
            landings: 0, owed: 0.0, survey: None, log: Default::default(), talk: None, other: None, incoming: None, bonus: Bonus::default(), arrived: -999.0, whisper: 20.0,
        }
    }
    pub fn commander(&self) -> String {
        self.crew.commander.title()
    }
    pub fn bonus(&self) -> Bonus {
        self.bonus
    }
    /// After a change of ship or crew. Officers without a post leave.
    pub fn settle_in(&mut self, fit: &Fit) -> Vec<Person> {
        let gone = self.crew.fit_to(fit.hull);
        self.bonus = self.crew.bonus();
        gone
    }
    pub fn note(&mut self, line: impl Into<String>) {
        self.journal.push(line.into().replace(['\n', '='], " "));
        let n = self.journal.len().saturating_sub(60);
        self.journal.drain(..n);
    }
    /// Tonnes and cabins that missions keep busy.
    pub fn reserved(&self) -> (u32, u32) {
        self.missions.iter().filter(|p| !p.closed).fold((0, 0), |a, p| {
            let s = p.mission.space();
            let got = if let Goal::Fetch { .. } = p.mission.goal { p.count } else { 0 };
            (a.0 + s.0 + got, a.1 + s.1)
        })
    }
    pub fn data_value(&self) -> i64 {
        self.data.iter().map(|d| d.value).sum()
    }
}

fn role_of(r: events::Role) -> Role {
    use events::Role::*;
    match r {
        Captain | Racer => Role::Commander, Trader | Smuggler => Role::Trader, Police | Customs => Role::Police, Pirate => Role::Pirate, Military => Role::Security, Engineer | Miner => Role::Engineer, Medic => Role::Medic, Scientist => Role::Scientist,
        Controller => Role::Harbourmaster, Diplomat => Role::Governor, Crew => Role::Pilot, Refugee | Unknown => Role::Settler,
    }
}

impl Game {
    /// Ship and crew together: call it after every change of either.
    pub fn tune(&mut self) {
        let fit = self.me().fit.clone();
        let gone = self.life.settle_in(&fit);
        let b = self.life.bonus();
        self.ships[0].improve(&b);
        self.fuel = self.fuel.min(self.me().spec().fuel);
        for p in gone {
            self.life.note(format!("{} left the ship: no post on this class", p.title()));
        }
    }
    /// Who commands another ship. The same ship always has the same person.
    pub fn captain(&self, s: &Ship) -> Person {
        let role = match s.team { Team::Pirate => Role::Pirate, Team::Police => Role::Police, Team::Trader => Role::Trader, _ => Role::Commander };
        Person::new(derive(derive(self.pilot, 0xCA9), s.id as u64), s.faction(), role)
    }
    pub(crate) fn stranger(&self, s: &Ship) -> String {
        vessel(derive(self.pilot, s.id as u64), s.faction())
    }
    /// The person who answers for a station.
    pub fn harbourmaster(&self, b: &Body) -> Person {
        Person::new(derive(b.seed, 0x4AB), b.faction, Role::Harbourmaster)
    }

    // --- Stories ---

    pub fn scene(&self) -> Scene {
        let star = &self.galaxy.stars[self.here];
        let (near, h) = self.nearest_world();
        let b = &self.sys.bodies[near];
        let place = match self.mode {
            Mode::Surface(_) => Place::Surface,
            _ if matches!(b.kind, Kind::Star(c) if c.is_hole()) && h < (b.radius * 60.0).max(5.0e10) => Place::NearBlackHole,
            _ if self.time - self.life.arrived < 45.0 => Place::Arrival,
            Mode::Normal if b.is_star() && h < b.radius * 6.0 => Place::NearStar,
            _ if star.nebula().is_some() => Place::NearNebula,
            Mode::Cruise | Mode::Roam => Place::Cruise,
            _ if self.anchor.port.is_some() => Place::NearStation,
            _ if !b.is_star() && h < low_orbit(b) * 3.0 => Place::NearPlanet,
            _ => Place::DeepSpace,
        };
        Scene { place, danger: star.danger, faction: star.owner, hull: self.me().class(), cargo: self.room(), credits: self.credits, fuel: self.fuel / self.me().spec().fuel, made: star.made, standing: self.life.standing.0 }
    }
    fn names(&mut self, e: &events::Event) -> Names {
        let f = e.speaker.map_or(self.galaxy.stars[self.here].owner, |s| s.faction);
        let role = e.speaker.map_or(Role::Trader, |s| role_of(s.role));
        let p = self.me().pos;
        let near = |station: bool| self.sys.bodies.iter().filter(|b| b.is_station() == station && !b.is_star() && !b.is_ground()).min_by(|a, b| a.pos.distance(p).total_cmp(&b.pos.distance(p))).map(|b| b.name.clone());
        let star = self.galaxy.stars[self.here].name.clone();
        let mut r = Rng(derive(e.seed, 9));
        Names {
            name: Person::new(e.seed, f, role).title(), ship: vessel(e.seed, f), station: near(true).unwrap_or_else(|| "the nearest port".into()), planet: near(false).unwrap_or_else(|| star.clone()), star,
            good: GOODS[r.below(12)].name.to_lowercase(), n: 2 + r.below(8) as i64,
        }
    }
    pub fn tell(&mut self, e: events::Event) {
        let names = self.names(&e);
        let person = e.speaker.filter(|s| s.role != events::Role::Unknown).map(|s| Person::new(e.seed, s.faction, role_of(s.role)));
        self.life.story = Some(Story { text: events::fill(e.text, &names), person, names, event: e, end: None });
    }
    /// Tonnes of a good on board, by its key.
    pub fn have(&self, key: &str) -> u32 {
        good_index(key).map_or(0, |i| self.cargo[i])
    }
    pub fn answer(&mut self, choice: usize) {
        let scene = self.scene();
        let Some(mut s) = self.life.story.take() else { return };
        if s.event.choices.get(choice).is_none_or(|c| c.blocked(&scene, &|k| self.have(k)).is_some()) {
            self.life.story = Some(s);
            return;
        }
        let out = events::resolve(&s.event, choice, &scene, &mut self.rng);
        self.life.director.settle(&s.event, &out);
        let lines = self.apply(&out, &s.names);
        let text = events::fill(&out.text, &s.names);
        self.life.note(format!("{}: {text}", s.event.title));
        s.end = Some((text, lines));
        self.life.story = Some(s);
        self.events.push(Event::Save);
    }
    pub fn close_story(&mut self) {
        self.life.story = None;
    }
    fn apply(&mut self, out: &Outcome, names: &Names) -> Vec<String> {
        let mut lines = vec![];
        for e in &out.effects {
            lines.extend(e.text());
            let spec = self.me().spec().clone();
            match e {
                Effect::Credits(n) => self.credits = (self.credits + n).max(0),
                Effect::Fuel(k) => self.fuel = (self.fuel + k * spec.fuel).clamp(0.0, spec.fuel),
                Effect::Hull(k) => self.ships[0].hull = (self.me().hull + k * spec.hull).clamp(spec.hull * 0.05, spec.hull),
                Effect::Shield(k) => self.ships[0].shield = (self.me().shield + k * spec.shield).clamp(0.0, spec.shield),
                Effect::Heat(k) => self.ships[0].heat = (self.me().heat + k * 100.0).clamp(0.0, 99.0),
                Effect::Cargo(key, n) => { self.stow(key, *n); }
                Effect::Standing(f, n) => self.life.standing.change(*f, *n),
                Effect::SpawnPirates(n) => self.visit(Team::Pirate, *n),
                Effect::SpawnTraders(n) => self.visit(Team::Trader, *n),
                Effect::SpawnPolice(n) => self.visit(Team::Police, *n),
                Effect::Clue(t) => self.life.note(events::fill(t, names)),
                Effect::Module { grade, tech } => {
                    let mut r = Rng(self.rng.next());
                    let m = self.random_module(&mut r, *grade, *tech);
                    lines.push(format!("{} {} is in the hold", m.name(), m.label()));
                    self.life.spares.push(m);
                }
                Effect::CrewSkill(n) => {
                    let k = self.rng.below(1 + self.life.crew.officers.len());
                    let p = if k == 0 { &mut self.life.crew.commander } else { &mut self.life.crew.officers[k - 1] };
                    if p.learn(*n) {
                        lines.push(format!("{} is now more skilled", p.title()));
                    }
                    self.tune();
                }
                Effect::Reveal => {
                    // A body that nobody has surveyed yet is known from now on
                    if let Some(i) = (0..self.sys.bodies.len()).find(|i| !self.sys.bodies[*i].is_port() && !self.sys.bodies[*i].is_star() && !self.life.surveyed.contains(&(self.here, *i))) {
                        self.finish_survey(i);
                    }
                }
                Effect::Bounty(n) => self.bounty = (self.bounty + n).max(0),
                Effect::Follow(..) => {}
            }
        }
        lines
    }
    fn visit(&mut self, team: Team, n: u32) {
        if matches!(self.mode, Mode::Surface(_) | Mode::Descent { .. } | Mode::Docked(_) | Mode::Trek(_)) {
            return;
        }
        if matches!(self.mode, Mode::Cruise | Mode::Roam) {
            self.drop_out(None);
        }
        for _ in 0..n.min(5) {
            let at = self.me().pos;
            self.spawn_kind(team, at, 3200.0);
        }
    }

    // --- Every step ---

    pub(crate) fn live(&mut self, dt: f32) {
        let before = self.time - dt as f64;
        self.life.owed += (self.life.crew.salary() + if self.me().class() > Hull::Sloop { economy::wages(self.me().class()) } else { 0 }) as f64 * dt as f64 / 3600.0;
        // Once a second is enough for slow things
        if before.floor() != self.time.floor() {
            self.life.standing.drift(before.floor(), self.time.floor());
            self.report(&Happening::Tick(self.time));
        }
        let wanted = self.bounty > 0;
        let fight = self.ships[1..].iter().any(|s| hostile(Team::Player, s.team, wanted) && s.pos.distance(self.me().pos) < 20_000.0);
        if fight {
            self.life.director.hush(40.0);
        }
        let free = !fight && self.life.story.is_none() && self.life.tale.is_none() && self.life.talk.is_none() && self.charge.is_none() && !self.autodock && self.warp == 0 && self.incident.is_none() && self.deck.as_ref().is_none_or(|d| d.fray.foes() == 0) && self.land.as_ref().is_none_or(|l| l.fray.foes() == 0);
        if free && matches!(self.mode, Mode::Normal | Mode::Cruise | Mode::Roam | Mode::Surface(_)) {
            let scene = self.scene();
            if let Some(e) = self.life.director.tick(dt, &scene, &mut self.rng) {
                self.tell(e);
            }
            self.life.whisper -= dt;
            if self.life.whisper < 0.0 {
                self.life.whisper = self.rng.range(25.0, 70.0);
                let (who, line) = crate::comms::chatter(scene.place, scene.faction, &mut self.rng);
                self.life.log.push(crate::comms::Channel::Local, self.time, who, line);
            }
        }
        self.ring(dt);
        if self.mode == Mode::Normal {
            self.look_around(dt);
        }
    }
    /// The survey scanner maps the world below by itself.
    fn look_around(&mut self, dt: f32) {
        let (i, h) = self.nearest_world();
        let b = &self.sys.bodies[i];
        let known = self.life.surveyed.contains(&(self.here, i));
        if known || self.me().spec().scan <= 0.0 || b.is_star() && !matches!(b.kind, Kind::Star(c) if c.is_compact()) || h > low_orbit(b) * 2.0 {
            self.life.survey = None;
            return;
        }
        let left = match self.life.survey { Some((j, left)) if j == i => left - dt * self.me().spec().scan * (1.0 + self.life.bonus().scan), _ => 9.0 };
        if left > 0.0 {
            self.life.survey = Some((i, left));
        } else {
            self.finish_survey(i);
        }
    }
    fn finish_survey(&mut self, i: usize) {
        self.life.survey = None;
        self.life.surveyed.push((self.here, i));
        let star = &self.galaxy.stars[self.here];
        let b = &self.sys.bodies[i];
        // The Solar System has no secrets left; worlds beyond the catalogues are worth the most
        let far = 1.0 + (star.ly as f64 / 60.0).min(12.0).sqrt();
        let value = if self.here == 0 { 60.0 } else { 260.0 * far * if star.made { 1.5 } else { 1.0 } * match b.kind { Kind::Star(_) => 6.0, Kind::Planet(galaxy::World::Terra | galaxy::World::Ocean) => 4.0, Kind::Planet(_) => 1.6, _ => 1.0 } };
        let (name, value) = (b.name.clone(), value.round() as i64);
        self.life.data.push(Data { name: format!("Survey of {name}"), value });
        let regions = self.regions_of(i).len();
        if regions > 0 && self.here != 0 {
            self.notify(format!("Survey of {name} complete"), format!("{regions} regions on the map, data worth {value} cr"));
        } else {
            self.say(format!("Survey of {name} complete, data worth {value} cr"));
        }
        let here = self.here;
        self.report(&Happening::Scanned { system: here, body: &name });
    }
    pub fn sell_data(&mut self) {
        let sum = self.life.data_value();
        self.life.data.clear();
        self.credits += sum;
        if sum > 0 {
            self.life.crew.commander.learn((sum / 400) as i32);
            self.events.push(Event::Save);
        }
    }

    // --- Missions ---

    pub(crate) fn report(&mut self, h: &Happening) {
        let done: Vec<Done> = self.life.missions.iter_mut().filter_map(|p| p.report(h)).collect();
        for d in done {
            self.conclude(d);
        }
        self.life.missions.retain(|p| !p.closed);
    }
    fn conclude(&mut self, d: Done) {
        if let Some((good, n)) = d.take {
            self.cargo[good] = self.cargo[good].saturating_sub(n);
        }
        self.credits += d.reward;
        self.life.standing.change(d.faction, d.standing);
        let title = self.life.missions.iter().find(|p| p.mission.id == d.id).map_or(String::new(), |p| p.mission.title.clone());
        let line = if d.won { format!("Mission complete: +{} cr. {}", crate::ui::thousands(d.reward), d.text) } else { format!("Mission failed. {}", d.text) };
        self.say(line.clone());
        self.life.note(format!("{title}. {line}"));
        if d.won {
            self.life.crew.commander.learn(6);
            self.life.crew.officers.iter_mut().for_each(|p| { p.learn(4); });
            self.tune();
        }
        self.events.push(Event::Save);
    }
    pub(crate) fn collected(&mut self, what: Find, units: u32) {
        let here = self.here;
        self.report(&Happening::Collected { system: here, what, units });
    }
    /// The board of the station where the ship is docked. Costs a few milliseconds: call it when the screen opens.
    pub fn board_here(&self) -> Vec<Mission> {
        let Some(b) = self.dock_station() else { return vec![] };
        let Kind::Station(trade, _) = b.kind else { return vec![] };
        let star = &self.galaxy.stars[self.here];
        let desk = Desk { seed: b.seed, system: self.here, name: &star.name, station: &b.name, faction: b.faction, trade, population: b.people, danger: star.danger };
        let mut close: Vec<usize> = std::iter::once(self.here).chain(self.galaxy.around(self.here, 29.0).filter(|i| self.galaxy.stars[*i].stations > 0 || i % 3 == 0)).collect();
        close.sort_by(|a, c| self.galaxy.distance(self.here, *a).total_cmp(&self.galaxy.distance(self.here, *c)));
        close.truncate(26);
        let detail: Vec<(Vec<String>, u32, u32)> = close.iter().map(|i| {
            let s = galaxy::system(&self.galaxy.stars[*i]);
            let worlds = s.bodies.iter().filter(|b| b.world().is_some()).count() as u32;
            (s.bodies.iter().filter(|b| b.is_station()).map(|b| b.name.clone()).collect(), worlds, s.bodies.iter().filter(|b| b.has_ground()).count() as u32)
        }).collect();
        let near: Vec<Near> = close.iter().zip(&detail).map(|(i, d)| { let s = &self.galaxy.stars[*i]; Near { system: *i, name: &s.name, ly: self.galaxy.distance(self.here, *i), danger: s.danger, stations: &d.0, worlds: d.1, ground: d.2 } }).collect();
        let craft = Craft { hull: self.me().class(), hold: self.me().spec().cargo, cabins: self.me().spec().bunks as u32 };
        missions::board(&desk, self.time, &near, &self.life.standing, &craft).into_iter().filter(|m| !self.life.used.contains(&m.id)).collect()
    }
    pub fn accept(&mut self, m: Mission) -> Result<(), &'static str> {
        let (tonnes, cabins) = m.space();
        if self.life.missions.len() >= 8 {
            return Err("You can only keep eight missions");
        }
        if tonnes > self.room() {
            return Err("Not enough free space in the hold");
        }
        if cabins + self.life.reserved().1 > self.me().spec().bunks as u32 {
            return Err("Not enough free cabins");
        }
        self.life.used.push(m.id);
        let n = self.life.used.len().saturating_sub(200);
        self.life.used.drain(..n);
        self.life.missions.push(Progress::new(m));
        self.events.push(Event::Save);
        Ok(())
    }
    pub fn give_up(&mut self, i: usize) {
        if let Some(d) = self.life.missions.get_mut(i).and_then(Progress::abandon) {
            self.conclude(d);
            self.life.missions.retain(|p| !p.closed);
        }
    }
    /// Sets the course to where a mission leads.
    pub fn head_for(&mut self, i: usize) {
        let Some(p) = self.life.missions.get(i) else { return };
        let to = p.target().clone();
        if to.system != self.here {
            match self.plot(to.system) {
                Some(n) => self.say(format!("Route to {}: {n} jumps", to.name)),
                None => self.say("Beyond the reach of this ship"),
            }
        } else if let Some(b) = self.sys.bodies.iter().position(|b| b.name == to.station) {
            self.target = Some(Target::Body(b));
        }
    }
    /// Places what accepted missions need around the player.
    pub(crate) fn errands(&mut self) {
        let here = self.here;
        let at = self.me().pos;
        let goals: Vec<(Goal, u32)> = self.life.missions.iter().filter(|p| p.target().system == here || matches!(p.mission.goal, Goal::Guard { .. })).map(|p| (p.mission.goal.clone(), p.count)).collect();
        for (goal, count) in goals {
            match goal {
                Goal::Hunt { target, hull, .. } => {
                    let id = self.spawn(hull, Team::Pirate, at, 4500.0);
                    if let Some(s) = self.ships.iter_mut().find(|s| s.id == id) {
                        s.name = target.clone();
                    }
                    self.target = Some(Target::Ship(id));
                    self.say(format!("Mission target in range: {target}"));
                }
                Goal::Guard { ship, hull, .. } => {
                    let id = self.spawn(hull, Team::Trader, at, 900.0);
                    if let Some(s) = self.ships.iter_mut().find(|s| s.id == id) {
                        s.name = ship;
                    }
                    if self.rng.chance(0.4) {
                        self.spawn_kind(Team::Pirate, at, 5000.0);
                    }
                }
                Goal::Clear { .. } => {
                    for _ in 0..1 + self.rng.below(2) {
                        self.spawn_kind(Team::Pirate, at, 4500.0);
                    }
                }
                // Lost things float in open space as well as they lie on the ground
                Goal::Fetch { what, units, .. } if count < units && what != Find::Sample && self.anchor.port.is_none() => {
                    let off = DVec2::from_angle(self.rng.angle() as f64) * self.rng.range(500.0, 1800.0) as f64;
                    self.drift.push(Drift { pos: at + off, what: Loot::Find(what) });
                    self.say("Weak beacon nearby");
                }
                _ => {}
            }
        }
    }
    pub(crate) fn pick_up(&mut self) {
        let p = self.me().pos;
        let reach = (self.me().spec().radius + if self.me().spec().clamp { 160.0 } else { 45.0 }) as f64;
        let Some(i) = self.drift.iter().position(|d| d.pos.distance(p) < reach) else { return };
        match self.drift[i].what {
            Loot::Goods(good, n) => {
                let n = n.min(self.fits(good));
                if n == 0 {
                    return;
                }
                self.cargo[good] += n;
                self.say(format!("Picked up {n} t of {}", GOODS[good].name.to_lowercase()));
            }
            Loot::Find(f) => {
                self.say(["Sample secured", "Salvage crate secured", "Survivor on board", "Unknown object secured"][f as usize]);
                self.collected(f, 1);
            }
        }
        self.drift.remove(i);
    }

    // --- Fights and ports ---

    /// The player destroyed a ship.
    pub(crate) fn victory(&mut self, s: &Ship) {
        let here = self.here;
        let owner = self.galaxy.stars[here].owner;
        self.report(&Happening::Killed { system: here, name: &s.name, pirate: matches!(s.team, Team::Pirate | Team::Alien) });
        match s.team {
            Team::Pirate | Team::Alien => {
                let pay = 350 + (s.fit.price() as f64 * 0.012) as i64;
                self.credits += pay;
                self.kills += 1;
                self.life.standing.change(owner, 1);
                if self.message.1 < 4.4 {
                    self.say(format!("Bounty collected: +{} cr", crate::ui::thousands(pay)));
                }
                if self.kills % 3 == 0 {
                    self.life.crew.officers.iter_mut().for_each(|p| { p.learn(5); });
                    self.life.crew.commander.learn(6);
                    self.tune();
                }
            }
            _ => {
                self.bounty += 1500 + (s.fit.price() as f64 * 0.01) as i64;
                self.life.standing.change(s.faction(), -12);
            }
        }
        // The hold bursts open
        for _ in 0..1 + self.rng.below(2) {
            if self.rng.chance(0.7) {
                let good = self.rng.below(GOODS.len());
                let n = 1 + self.rng.below(1 + (s.spec().cargo as usize / 6).min(60)) as u32;
                let off = DVec2::from_angle(self.rng.angle() as f64) * (20.0 + s.spec().radius as f64);
                self.drift.push(Drift { pos: s.pos + off, what: Loot::Goods(good, n) });
            }
        }
        if s.team == Team::Alien && self.rng.chance(0.35) || self.rng.chance(0.06) {
            let m = s.fit.slots.iter().flatten().filter(|m| m.kind.is_weapon()).last().copied();
            if let Some(m) = m {
                self.life.spares.push(m);
                self.life.note(format!("Recovered from a wreck: {} {}", m.name(), m.label()));
            }
        }
    }
    /// Any ship that was lost, whoever did it.
    pub(crate) fn mourn(&mut self, s: &Ship) {
        let here = self.here;
        self.report(&Happening::Killed { system: here, name: &s.name, pirate: false });
    }
    pub(crate) fn wrecked(&mut self) {
        self.report(&Happening::Wrecked);
        self.life.spares.clear();
        self.life.data.clear();
        (self.life.story, self.life.tale, self.life.talk, self.life.other, self.life.survey) = (None, None, None, None, None);
    }
    pub(crate) fn docked(&mut self, i: usize) {
        let b = self.sys.bodies[i].clone();
        let here = self.here;
        let cargo = self.cargo;
        (self.life.talk, self.life.other, self.life.survey, self.life.incoming) = (None, None, None, None);
        let fee = economy::docking_fee(self.me().class(), self.life.standing.price(b.faction));
        let pay = (self.life.owed.round() as i64).min((self.credits - fee).max(0));
        self.life.owed = 0.0;
        self.credits = (self.credits - fee - pay).max(0);
        let mut line = format!("Docked at {}. Fee {} cr", b.name, crate::ui::thousands(fee));
        if pay > 0 {
            line += &format!(", crew paid {} cr", crate::ui::thousands(pay));
        }
        self.say(line);
        self.report(&Happening::Docked { system: here, station: &b.name, cargo: &cargo });
    }
    pub(crate) fn note_arrival(&mut self) {
        self.life.arrived = self.time;
        self.life.survey = None;
        let here = self.here;
        self.report(&Happening::Arrived { system: here });
        // Markets that no longer remember the pilot need no memory
        let now = self.time;
        self.life.markets.retain(|_, m| { m.advance(now); !m.untouched() });
    }

    // --- Crew ---

    pub fn applicants(&self) -> Vec<Person> {
        let Some(b) = self.dock_station() else { return vec![] };
        let day = (self.time / 3000.0) as u64;
        people::candidates(derive(b.seed, day), b.faction, 6).into_iter().filter(|p| !self.life.crew.everybody().any(|c| c.name == p.name)).collect()
    }
    pub fn hire(&mut self, p: Person) -> Result<(), &'static str> {
        let fee = p.fee();
        if fee > self.credits {
            return Err("Not enough credits");
        }
        let hull = self.me().class();
        self.life.crew.hire(p, hull).map_err(|_| "No free post for them on this ship")?;
        self.credits -= fee;
        self.tune();
        self.events.push(Event::Save);
        Ok(())
    }
    pub fn dismiss(&mut self, i: usize) {
        self.life.crew.dismiss(i);
        self.tune();
        self.events.push(Event::Save);
    }
    /// Another person in the chair, for pilots who do not like their name or face.
    pub fn another_me(&mut self, f: Faction) {
        let old = &self.life.crew.commander;
        let mut new = Person::new(self.rng.next(), f, Role::Commander);
        (new.rank, new.skill, new.xp) = (old.rank, old.skill, old.xp);
        self.life.crew.commander = new;
        self.tune();
    }
    /// Whether this is a place where light itself bends.
    pub fn near_hole(&self) -> bool {
        self.galaxy.stars[self.here].class == Class::BlackHole
    }
}
