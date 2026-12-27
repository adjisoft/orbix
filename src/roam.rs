//! Free flight through a system: the drive is on, the pilot steers, and nothing has to be reached. The speed follows the
//! distance to the nearest world, so that planets grow slowly instead of rushing past. On the way the sensors find things
//! that are worth a stop. Rules only.

use crate::career::Data;
use crate::comms::Channel;
use crate::economy::good_index;
use crate::galaxy::{low_orbit, Kind};
use crate::game::{Drift, Event, Game, Input, Loot, Mode, Target};
use crate::kinds::Hull;
use crate::rng::Rng;
use crate::ship::{wrap, Team};
use crate::ui::thousands;
use macroquad::math::{DVec2, Vec2};

/// Something on the sensors.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Sign { Wreck, Convoy, Distress, Lurkers, Rocks, Beacon, Strange }

impl Sign {
    pub const ALL: [Sign; 7] = [Sign::Wreck, Sign::Convoy, Sign::Distress, Sign::Lurkers, Sign::Rocks, Sign::Beacon, Sign::Strange];
    pub fn name(self) -> &'static str {
        ["Derelict", "Convoy", "Distress call", "Weak signal", "Rich rocks", "Old beacon", "Strange echo"][self as usize]
    }
    pub fn icon(self) -> &'static str {
        ["mod_repair", "cargo", "comms", "scan", "ore", "news", "sample"][self as usize]
    }
}

/// Place relative to the body `by`, with which it moves.
#[derive(Clone, Copy, Debug)]
pub struct Signal { pub kind: Sign, pub by: usize, pub at: DVec2, pub seed: u64 }

#[derive(Clone, Debug)]
pub struct Roam {
    /// Metres per second, now and at most this close to a world.
    pub speed: f64,
    pub top: f64,
    /// The body that the ship is carried along with.
    pub by: usize,
    /// Where that body was a moment ago.
    was: DVec2,
    pub signals: Vec<Signal>,
    wait: f32,
    /// Seconds in free flight, and metres flown.
    pub age: f32,
    pub flown: f64,
}

/// Every second the ship may come closer to a world by this share of the distance.
const NEARER: f64 = 0.33;
/// The slowest speed of the drive, metres per second.
pub const CREEP: f64 = 2_500.0;
/// The fastest, in metres per second: a thousand times the speed of light.
const LIMIT: f64 = 3.0e11;
/// Signals within this many seconds of flight can be investigated.
const GRASP: f64 = 2.5;

impl Game {
    /// Whether the drive can be started for a flight without a destination.
    pub fn can_roam(&self) -> Result<(), &'static str> {
        let enemy = self.ships[1..].iter().any(|s| crate::game::hostile(Team::Player, s.team, self.bounty > 0) && s.pos.distance(self.me().pos) < 12_000.0);
        if self.mode != Mode::Normal {
            Err("Only in open space")
        } else if self.deep() {
            Err("Gravity is too steep here for the drive")
        } else if enemy {
            Err("Not while enemies are near")
        } else {
            Ok(())
        }
    }
    /// Starts free flight.
    pub fn roam(&mut self) {
        if let Err(why) = self.can_roam() {
            return self.say(why);
        }
        self.ships.truncate(1);
        self.bolts.clear();
        self.drift.clear();
        (self.autodock, self.charge, self.warp, self.deck) = (false, None, 0, None);
        (self.ships[0].hold, self.ships[0].assist) = (None, true);
        // Away from a station first, or the drive would not dare to speed up
        if let Some(i) = self.anchor.port {
            let b = &self.sys.bodies[i];
            let out = (self.me().pos - b.pos).normalize_or(DVec2::X);
            self.ships[0].pos = b.pos + out * (b.radius * 3.0 + 9_000.0).max(self.me().pos.distance(b.pos));
            self.ships[0].angle = out.to_angle() as f32;
        }
        let by = self.carrier_of(self.me().pos);
        self.roaming = Some(Roam { speed: CREEP, top: CREEP, by, was: self.sys.bodies[by].pos, signals: vec![], wait: 6.0, age: 0.0, flown: 0.0 });
        self.mode = Mode::Roam;
        self.say("Free flight. Steer anywhere, drop out anywhere");
        self.events.push(Event::Boost(self.me().pos));
    }
    /// The body whose motion counts at a place: the nearest one, measured by its own size.
    fn carrier_of(&self, p: DVec2) -> usize {
        self.ruler(p)
    }
    /// Place of a signal in the system.
    pub fn signal_pos(&self, s: &Signal) -> DVec2 {
        self.sys.bodies.get(s.by).map_or(DVec2::ZERO, |b| b.pos) + s.at
    }
    /// The signal that the pilot could look into right now.
    pub fn signal_near(&self) -> Option<usize> {
        let r = self.roaming.as_ref()?;
        let p = self.me().pos;
        let grasp = (r.speed * GRASP).max(3.0e6);
        let far = |i: usize| self.signal_pos(&r.signals[i]).distance(p);
        (0..r.signals.len()).filter(|i| far(*i) < grasp).min_by(|a, b| far(*a).total_cmp(&far(*b)))
    }
    /// The station or world where the ship would arrive if it dropped out now.
    pub fn haven_near(&self) -> Option<usize> {
        let p = self.me().pos;
        let near = |i: &usize| { let b = &self.sys.bodies[*i]; let far = b.pos.distance(p); if b.is_ground() { false } else if b.is_station() { far < b.radius + 400_000.0 } else { !b.is_star() && far < low_orbit(b) + b.radius * 0.6 } };
        (0..self.sys.bodies.len()).filter(near).min_by_key(|i| (!self.sys.bodies[*i].is_station(), self.sys.bodies[*i].pos.distance(p) as u64))
    }

    pub(crate) fn roam_step(&mut self, input: &Input, dt: f32) {
        let Some(mut r) = self.roaming.take() else {
            return self.drop_out(None);
        };
        r.age += dt;
        // The worlds move, and the space around them moves along
        let now = self.sys.bodies[r.by].pos;
        self.ships[0].pos += now - r.was;
        let c = &input.ctrl;
        let me = &mut self.ships[0];
        let turn = if let Some(a) = c.aim { wrap(a - me.angle).clamp(-1.0, 1.0) } else { c.turn };
        me.spin = turn * 1.5;
        me.angle = wrap(me.angle + me.spin * dt);
        let p = me.pos;
        // As fast as the nearest surface allows
        let mut top = LIMIT;
        for b in self.sys.bodies.iter().filter(|b| !b.is_ground()) {
            let far = b.pos.distance(p);
            let floor = if b.is_station() { b.radius } else if b.is_star() { crate::voyage::star_berth(b) } else { low_orbit(b) };
            // Stations are small: one only slows down for them when one wants to go there
            let k = if b.is_station() { if (b.pos - p).normalize_or_zero().dot(DVec2::from_angle(me.angle as f64)) > 0.97 { 1.0 } else { 6.0 } } else { 1.0 };
            // Along a world or away from it, nothing is in the way
            let past = if b.is_station() { 0.0 } else { floor * 0.12 * (1.0 - (b.pos - p).normalize_or_zero().dot(DVec2::from_angle(me.angle as f64)).max(0.0)) };
            top = top.min((far - floor).max(0.0) * NEARER * k + past + CREEP);
        }
        r.top = top;
        let want = (top * (c.throttle.clamp(0.0, 1.0) as f64).powf(1.6)).max(if c.throttle > 0.02 { CREEP * 0.4 } else { 0.0 });
        // The drive builds up its wave over seconds, and lets go much quicker
        r.speed = if want > r.speed { (r.speed.max(CREEP * 0.3) * (1.0 + 0.55 * dt as f64)).min(want) } else { want + (r.speed - want) * (-3.0 * dt as f64).exp() };
        let step = DVec2::from_angle(me.angle as f64) * r.speed * dt as f64;
        me.pos += step;
        r.flown += step.length();
        me.thrust = c.throttle.max(0.0);
        // Only for the picture: the true speed is that of the drive
        me.vel = me.dir() * me.spec().speed * 0.5 * c.throttle.max(0.0);
        me.recharge(dt);
        // Never into a world: the ship glides along its low orbit
        self.ships[0].pos = self.clear(self.ships[0].pos);
        self.cruise = r.speed;
        let p = self.ships[0].pos;
        r.by = self.carrier_of(p);
        r.was = self.sys.bodies[r.by].pos;
        self.anchor.host = r.by;
        (self.anchor.pos, self.anchor.vel, self.anchor.port) = (p, self.sys.bodies[r.by].vel, None);

        // The sensors
        r.wait -= dt;
        if r.wait <= 0.0 && r.speed > 2.0e5 && r.signals.len() < 4 && self.life.story.is_none() {
            let danger = self.galaxy.stars[self.here].danger as f32;
            let settled = self.galaxy.stars[self.here].stations > 0;
            let mut q = Rng(self.rng.next());
            r.wait = q.range(9.0, 20.0);
            let table = [(Sign::Wreck, 1.6), (Sign::Convoy, if settled { 2.2 } else { 0.2 }), (Sign::Distress, 1.0), (Sign::Lurkers, 0.4 + 0.7 * danger), (Sign::Rocks, 1.8), (Sign::Beacon, 1.0), (Sign::Strange, if settled { 0.25 } else { 0.9 })];
            let mut roll = q.unit() * table.iter().map(|t| t.1).sum::<f32>();
            let kind = table.into_iter().find(|t| { roll -= t.1; roll < 0.0 }).map_or(Sign::Rocks, |t| t.0);
            let way = DVec2::from_angle((self.ships[0].angle + q.range(-0.7, 0.7)) as f64);
            let at = p + way * r.speed * q.range(5.0, 10.0) as f64;
            if self.clear(at) == at {
                r.signals.push(Signal { kind, by: r.by, at: at - r.was, seed: q.next() });
                self.events.push(Event::Chime);
                self.say(format!("Sensors: {}", kind.name().to_lowercase()));
            }
        }
        // What was left behind is lost again
        let bodies = &self.sys.bodies;
        r.signals.retain(|s| { let d = bodies[s.by].pos + s.at - p; d.length() < (r.speed * 25.0).max(3.0e8) });
        let near_star = self.sys.bodies.iter().any(|b| b.is_star() && b.pos.distance(p) < b.radius * 8.0);
        // A station that lies right ahead takes over
        let port = self.sys.bodies.iter().position(|b| b.is_station() && b.pos.distance(p) < b.radius + 30_000.0).filter(|_| r.age > 4.0);
        self.roaming = Some(r);
        if near_star {
            self.hazards(dt);
            self.overheat(dt);
            if self.mode != Mode::Roam {
                self.roaming = None;
                return;
            }
        }
        if let Some(i) = port {
            self.roaming = None;
            self.drop_out(Some(i));
            let name = self.sys.bodies[i].name.clone();
            self.target = Some(Target::Body(i));
            self.notify(format!("Arrived at {name}"), "Traffic control has you on its screens");
        }
    }

    /// Ends free flight: at a signal, at a station or in the orbit of a world if one is near, or in the middle of nowhere.
    pub fn roam_stop(&mut self) {
        if self.mode != Mode::Roam {
            return;
        }
        let signal = self.signal_near().and_then(|i| self.roaming.as_ref().map(|r| r.signals[i]));
        let haven = self.haven_near();
        self.roaming = None;
        if let Some(s) = signal {
            self.ships[0].pos = self.signal_pos(&s);
            self.drop_out(None);
            self.look_at(s);
        } else if let Some(i) = haven {
            self.drop_out(Some(i));
            self.target = Some(Target::Body(i));
            self.say(format!("Dropped out at {}", self.sys.bodies[i].name));
        } else {
            self.drop_out(None);
            self.say("Dropped out. Nothing but stars");
        }
    }

    /// What was behind a signal.
    fn look_at(&mut self, s: Signal) {
        let mut q = Rng(s.seed);
        self.ships.truncate(1);
        self.drift.clear();
        let at = self.me().pos;
        let some = |q: &mut Rng, r: f32| (Vec2::from_angle(q.angle()) * q.range(r * 0.4, r)).as_dvec2();
        let goods = |g: &mut Game, q: &mut Rng, list: &[&str], n: usize| for _ in 0..n {
            if let Some(i) = good_index(q.pick(list)) {
                let pos = at + some(q, 900.0);
                g.drift.push(Drift { pos, what: Loot::Goods(i, 1 + q.below(3) as u32) });
            }
        };
        match s.kind {
            Sign::Wreck => {
                self.derelict();
                goods(self, &mut q, &["metals", "ship_parts", "computers", "machinery"], 3);
            }
            Sign::Convoy => {
                for _ in 0..3 { self.spawn_kind(Team::Trader, at, 1400.0); }
                self.spawn_kind(Team::Police, at, 1800.0);
                self.say("A convoy. They might have news, or something to trade");
            }
            Sign::Distress => {
                self.derelict();
                for _ in 0..1 + q.below(2) { self.spawn_kind(Team::Pirate, at, 3200.0); }
                self.life.log.push(Channel::Emergency, self.time, "Distress call", "They are still here! Please hurry!");
                self.say("Pirates are at work on a trader!");
                self.events.push(Event::Alarm);
            }
            Sign::Lurkers => {
                for _ in 0..1 + q.below(2) { self.spawn_kind(Team::Pirate, at, 2600.0); }
                goods(self, &mut q, &["weapons", "luxury", "medicine"], 2);
                self.say("An ambush!");
                self.events.push(Event::Alarm);
            }
            Sign::Rocks => {
                goods(self, &mut q, &["minerals", "ore", "metals", "isotopes"], 6);
                self.say("Loose rocks full of metal. Collect what drifts");
            }
            Sign::Beacon => {
                let value = 250 + q.below(500) as i64;
                let name = self.sys.bodies[0].name.clone();
                self.life.data.push(Data { name: format!("Log of an old beacon, {name}"), value });
                self.life.note(format!("Copied the log of an old beacon near {name}"));
                self.notify("Old beacon", format!("Its log is worth {} cr at any station", thousands(value)));
            }
            Sign::Strange => {
                self.spawn_kind(Team::Alien, at, 4200.0);
                self.say("Something watches the ship and does not answer");
            }
        }
        if s.kind != Sign::Distress && s.kind != Sign::Wreck && self.me().class() < Hull::Freighter && q.chance(0.15) {
            self.spawn_kind(Team::Trader, at, 3000.0);
        }
    }
    /// Names and places of worlds that are worth showing in free flight, the nearest first.
    pub fn sights(&self) -> Vec<(usize, f64)> {
        let p = self.me().pos;
        let mut v: Vec<(usize, f64)> = self.sys.bodies.iter().enumerate().filter(|(_, b)| !b.is_ground() && !matches!(b.kind, Kind::Moon(_)) || !b.is_ground() && b.pos.distance(p) < 3.0e9).map(|(i, b)| (i, (b.pos.distance(p) - b.radius).max(0.0))).collect();
        v.sort_by(|a, b| a.1.total_cmp(&b.1));
        v
    }
}
