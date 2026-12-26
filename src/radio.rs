//! Joins the conversations of `comms.rs` to the game: who can be called, who calls the pilot, and what follows from the words.

use crate::career::vessel;
use crate::comms::{Channel, Contact, Deal, Kind, Option_, Talk};
use crate::economy::{self, Legal, GOODS};
use crate::events::good_name;
use crate::game::{Drift, Event, Game, Loot, Mode, Target};
use crate::kinds::Hull;
use crate::missions::Find;
use crate::people::Person;
use crate::rng::{derive, Rng};
use crate::ship::Team;

/// Radios reach this far, metres.
pub const RADIO: f64 = 60_000.0;

impl Game {
    /// Who would answer now: the target if it is a ship or station in reach, otherwise the nearest station.
    pub fn listener(&self) -> Option<Target> {
        if self.mode != Mode::Normal || self.life.talk.is_some() {
            return None;
        }
        let near = |t: Target| self.place_of(t).is_some_and(|p| p.distance(self.me().pos) < RADIO);
        let body = |i: usize| self.sys.bodies.get(i).is_some_and(|b| b.is_station());
        self.target.filter(|t| near(*t) && match t { Target::Body(i) => body(*i), Target::Ship(_) => true }).or_else(|| self.station_near().map(Target::Body))
    }
    pub(crate) fn place_of(&self, t: Target) -> Option<macroquad::math::DVec2> {
        match t {
            Target::Body(i) => self.sys.bodies.get(i).map(|b| b.pos),
            Target::Ship(id) => self.ships.iter().find(|s| s.id == id).map(|s| s.pos),
        }
    }
    pub fn hail(&mut self) {
        match self.listener() {
            Some(t) => self.call(t),
            None => self.say("Nobody answers"),
        }
    }
    /// Takes the call that is waiting.
    pub fn pick_up_call(&mut self) {
        if let Some((id, _)) = self.life.incoming.take() {
            self.call(Target::Ship(id));
        }
    }
    fn call(&mut self, t: Target) {
        let wanted = self.bounty > 0;
        let (contact, person, seed) = match t {
            Target::Body(i) => {
                let b = &self.sys.bodies[i];
                let p = self.harbourmaster(b);
                (Contact { kind: Kind::Station, faction: b.faction, hull: Hull::Titan, name: b.name.clone(), person_name: p.title(), hostile: false, standing: self.life.standing.of(b.faction), wanted, player_stronger: false }, p, derive(b.seed, self.time as u64 / 60))
            }
            Target::Ship(id) => {
                let Some(s) = self.ships.iter().find(|s| s.id == id) else { return };
                let p = self.captain(s);
                let kind = if s.ai.adrift { Kind::Wreck } else { match s.team { Team::Pirate => Kind::Pirate, Team::Police if s.class() >= Hull::Destroyer => Kind::Military, Team::Police => Kind::Police, Team::Alien => Kind::Unknown, _ => Kind::Trader } };
                let hostile = matches!(s.team, Team::Pirate) || s.marked || kind == Kind::Police && wanted;
                let c = Contact { kind, faction: s.faction(), hull: s.class(), name: s.name.clone(), person_name: if kind == Kind::Unknown { "Unknown".into() } else { p.title() }, hostile, standing: self.life.standing.of(s.faction()), wanted, player_stronger: self.me().fit.price() > s.fit.price() };
                (c, p, derive(derive(self.pilot, id as u64), self.time as u64 / 30))
            }
        };
        let mut talk = Talk::open(contact, seed);
        // Pirates ask for what a victim can pay
        talk.toll = talk.toll.max((self.credits / 25).min(self.me().fit.price() / 12) / 10 * 10);
        let star = &self.galaxy.stars[self.here];
        talk.news = economy::news(&star.name, star.seed, self.time);
        talk.rumours = self.whispers(seed);
        self.life.log.push(Channel::Direct, self.time, talk.contact.name.clone(), talk.line());
        if let Target::Ship(id) = t {
            self.target = Some(t);
            if let Some(s) = self.ships.iter_mut().find(|s| s.id == id) {
                // Nobody shoots while they still talk
                s.ai.truce = s.ai.truce.max(20.0);
            }
        }
        self.life.other = Some((t, person));
        self.life.talk = Some(talk);
        self.life.incoming = None;
    }
    /// Things that are worth knowing: good trades in this system and strange places close to it.
    fn whispers(&self, seed: u64) -> Vec<String> {
        let mut r = Rng(derive(seed, 71));
        let mut v = vec![];
        let ports: Vec<usize> = (0..self.sys.bodies.len()).filter(|i| self.sys.bodies[*i].is_station()).collect();
        let markets: Vec<_> = ports.iter().filter_map(|i| self.market(*i)).collect();
        if let Some(b) = economy::best_routes(&markets.iter().collect::<Vec<_>>(), self.me().spec().cargo.max(4), 200_000).first() {
            v.push(format!("{} is cheap at {}. {} pays well for it", GOODS[b.good].name, self.sys.bodies[ports[b.from]].name, self.sys.bodies[ports[b.to]].name));
        }
        let odd: Vec<usize> = self.galaxy.around(self.here, 60.0).filter(|i| self.galaxy.stars[*i].class.is_compact() || self.galaxy.stars[*i].nebula().is_some()).collect();
        if !odd.is_empty() {
            let s = &self.galaxy.stars[r.pick(&odd)];
            v.push(format!("Pilots talk about {}. {}, they say", s.name, s.describe()));
        }
        let ground: Vec<&str> = self.sys.bodies.iter().filter(|b| b.has_ground()).map(|b| b.name.as_str()).collect();
        if !ground.is_empty() {
            v.push(format!("Something on {} answers radar in a pattern", r.pick(&ground)));
        }
        v.truncate(3);
        v
    }

    /// What the pilot can say, and whether the ship has what it costs.
    pub fn replies(&self) -> Vec<(Option_, bool)> {
        self.life.talk.as_ref().map_or(vec![], |t| t.options().into_iter().map(|o| { let ok = o.cost <= self.credits && o.cargo <= self.cargo_used(); (o, ok) }).collect())
    }
    pub fn reply(&mut self, i: usize) {
        if !self.replies().get(i).is_some_and(|r| r.1) {
            return;
        }
        let Some(mut t) = self.life.talk.take() else { return };
        let me = self.life.crew.commander.short();
        let said = t.options()[i].label.clone();
        self.life.log.push(Channel::Direct, self.time, me, said);
        let deals = t.choose(i, &mut self.rng);
        self.life.log.push(Channel::Direct, self.time, t.contact.name.clone(), t.line());
        self.life.talk = Some(t);
        for d in deals {
            self.carry_out(d);
        }
    }
    pub fn hang_up(&mut self) {
        self.life.talk = None;
        self.life.other = None;
    }
    fn other_ship(&mut self) -> Option<&mut crate::ship::Ship> {
        let Some((Target::Ship(id), _)) = self.life.other else { return None };
        self.ships.iter_mut().find(|s| s.id == id)
    }
    fn carry_out(&mut self, d: Deal) {
        let faction = self.life.talk.as_ref().map(|t| t.contact.faction);
        match d {
            Deal::RequestDocking => {
                if let Some((Target::Body(i), _)) = self.life.other {
                    self.target = Some(Target::Body(i));
                }
                if !self.autodock {
                    self.request_dock();
                }
            }
            Deal::Trade { good, amount, price } => {
                let n = self.stow(good, amount as i32);
                // Only what fits is paid for
                self.credits = (self.credits - price * n as i64 / amount.max(1) as i64).max(0);
                self.say(format!("Received {n} t of {}", good_name(good)));
            }
            Deal::PayToll(n) => self.credits = (self.credits - n).max(0),
            Deal::PayFine => {
                if !self.pay_bounty() {
                    self.say("Not enough credits for the fine");
                }
            }
            Deal::GiveCargo(n) => {
                let mut left = n;
                for (i, g) in GOODS.iter().enumerate() {
                    let k = self.cargo[i].min(left.div_ceil(g.bulk.max(1)));
                    self.cargo[i] -= k;
                    left = left.saturating_sub(k * g.bulk);
                }
            }
            Deal::TakeCargo { good, amount } => {
                let at = self.other_ship().map(|s| s.pos);
                if let (Some(p), Some(i)) = (at, economy::good_index(good)) {
                    self.drift.push(Drift { pos: p, what: Loot::Goods(i, amount) });
                }
            }
            Deal::CallForHelp => {
                let at = self.me().pos;
                for _ in 0..2 {
                    self.spawn_kind(Team::Police, at, 5000.0);
                }
                self.say("A patrol is on its way");
            }
            Deal::HoldFire => {
                let wild = self.ships[0].id;
                // The whole gang listens to its leader
                self.ships.iter_mut().filter(|s| s.id != wild && s.team != Team::Alien).for_each(|s| s.ai.truce = 240.0);
                if let Some(s) = self.other_ship() {
                    (s.ai.truce, s.marked) = (240.0, false);
                }
            }
            Deal::Attack => {
                let wild = self.ships[0].id;
                self.ships.iter_mut().filter(|s| s.id != wild).for_each(|s| s.ai.truce = 0.0);
            }
            Deal::News(t) => self.life.log.push(Channel::Local, self.time, "News", t),
            Deal::Rumour(t) => self.life.note(format!("Rumour: {t}")),
            Deal::MissionBoard => self.say("Dock here to read the mission board"),
            Deal::Refuel { share, free } => {
                let full = self.me().spec().fuel;
                let t = (full * share).min(full - self.fuel).max(0.0);
                let cost = if free { 0 } else { (t as f64 * 130.0 / (1.0 + full as f64 / 60.0).powf(0.6)).ceil() as i64 };
                if cost > self.credits {
                    return self.say("Not enough credits");
                }
                self.credits -= cost;
                self.fuel += t;
                self.say(if free { format!("Received {t:.1} t of fuel") } else { format!("Fuel drone: {t:.1} t for {cost} cr") });
            }
            Deal::JoinEscort => {
                if let Some(s) = self.other_ship() {
                    s.ai.escort = true;
                }
                self.say("They fly with you now");
            }
            Deal::ScanRequest => {
                let law = self.galaxy.stars[self.here].owner as usize;
                let bad: Vec<usize> = (0..GOODS.len()).filter(|i| self.cargo[*i] > 0 && GOODS[*i].legal[law] == Legal::Illegal).collect();
                let mut r = Rng(self.rng.next());
                if let Some(t) = &mut self.life.talk {
                    t.scanned(!bad.is_empty(), &mut r);
                }
                if !bad.is_empty() {
                    bad.iter().for_each(|i| self.cargo[*i] = 0);
                    self.say("The patrol takes your illegal cargo");
                }
            }
            Deal::Rescue => {
                if let Some(s) = self.other_ship() {
                    let (id, p) = (s.id, s.pos);
                    let f = s.faction();
                    self.ships.retain(|s| s.id != id);
                    self.target = None;
                    let good = self.rng.below(12);
                    self.drift.push(Drift { pos: p, what: Loot::Goods(good, 2 + good as u32 % 3) });
                    self.life.standing.change(f, 4);
                    self.credits += 600;
                    self.say("Survivors on board. Their guild sends 600 cr");
                    self.collected(Find::Survivor, 1);
                }
            }
            Deal::Bounty(n) => {
                self.bounty += n;
                if let Some(f) = faction {
                    self.life.standing.change(f, -4);
                }
            }
            Deal::End => {}
        }
        self.events.push(Event::Save);
    }

    /// Ships that want something call by themselves.
    pub(crate) fn ring(&mut self, dt: f32) {
        self.ships.iter_mut().for_each(|s| s.ai.truce -= dt);
        if let Some((id, left)) = self.life.incoming {
            let there = self.ships.iter().any(|s| s.id == id);
            self.life.incoming = (there && left > dt).then_some((id, left - dt));
        }
        // A line goes dead when the other ship is gone
        if let Some((t, _)) = &self.life.other {
            if self.place_of(*t).is_none_or(|p| p.distance(self.me().pos) > RADIO * 1.5) && self.life.talk.as_ref().is_some_and(|t| !t.over()) {
                self.hang_up();
                self.say("Signal lost");
            }
        }
        if self.life.talk.is_some() || self.life.incoming.is_some() || self.life.story.is_some() || self.mode != Mode::Normal {
            return;
        }
        let (me, wanted) = (self.me().pos, self.bounty > 0);
        let Some(k) = (1..self.ships.len()).find(|k| { let s = &self.ships[*k]; !s.ai.called && s.pos.distance(me) < 7000.0 }) else { return };
        self.ships[k].ai.called = true;
        let chance = match self.ships[k].team { Team::Pirate => 0.75, Team::Alien => 0.6, Team::Police => if wanted { 0.8 } else { 0.22 }, _ if self.ships[k].ai.adrift => 1.0, _ => 0.10 };
        if self.rng.chance(chance) {
            let s = &mut self.ships[k];
            s.ai.truce = 14.0;
            self.life.incoming = Some((s.id, 14.0));
        }
    }
    /// The person who is calling: name of the ship and whether it means trouble.
    pub fn caller(&self) -> Option<(String, Person, bool)> {
        let (id, _) = self.life.incoming?;
        let s = self.ships.iter().find(|s| s.id == id)?;
        Some((if s.team == Team::Alien { "Unknown signal".into() } else { s.name.clone() }, self.captain(s), matches!(s.team, Team::Pirate | Team::Alien)))
    }
    /// A silent ship that only sends a distress call.
    pub(crate) fn derelict(&mut self) {
        let at = self.me().pos;
        let id = self.spawn_kind(Team::Trader, at, 2600.0);
        if let Some(s) = self.ships.iter_mut().find(|s| s.id == id) {
            s.ai.adrift = true;
            s.hull = s.spec().hull * 0.12;
            s.shield = 0.0;
            s.name = vessel(id as u64, s.faction());
        }
        self.life.log.push(Channel::Emergency, self.time, "Distress beacon", "Automatic call: engines lost, air for nine hours");
        self.say("Distress signal nearby");
    }
}
