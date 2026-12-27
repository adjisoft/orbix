//! The life of a town under the open sky: cars and buses that keep to their lanes and stop at the lights, flyers above the
//! roofs, delivery robots, and people of all three kinds on the pavements who can be talked to. Rules only, no drawing.
//!
//! Only what is near the pilot exists. Whoever is left behind comes back somewhere else, out of sight.

use crate::deck::{Folk, Pose};
use crate::contacts::Deed;
use crate::kinds::Faction;
use crate::land::{Town, BLOCK, INNER, ROADS};
use crate::mind::{Fret, Temper};
use crate::people::Role;
use crate::rng::{derive, Rng};
use crate::ship::wrap;
use crate::social::{Ask, Meeting, Social, NEAR};
use crate::talk;
use macroquad::math::{vec2, Vec2};
use std::collections::VecDeque;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

/// Metres from the middle of a street to its lanes, to the middle of the pavement and to the kerb.
pub const LANE: f32 = 2.2;
pub const WALK: f32 = 5.55;
pub const KERB: f32 = 4.5;
/// The path around a landing field.
pub const APRON: f32 = 37.0;
/// Seconds until the lights begin again.
const CYCLE: f32 = 20.0;
/// Bubbles of drivers have numbers from here on.
pub const DRIVER: usize = 1000;

/// Pictures of what drives: half its length and half its width in metres.
pub const CARS: [(&str, f32, f32); 7] = [("car1", 2.25, 1.10), ("car2", 2.25, 1.05), ("car3", 2.15, 1.10), ("car4", 2.25, 1.08), ("car5", 2.25, 1.10), ("truck", 4.55, 1.32), ("bus", 5.45, 1.34)];
pub const FLYERS: [&str; 4] = ["flyer1", "flyer2", "flyer3", "flyer4"];

/// One street. The place along it is counted in metres, on a road around the middle in radians.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Way { X(i32), Y(i32), Ring(i32), Spoke(i32), Apron }

/// Where two streets meet, seen from somebody on one of them: the place on both, and how far away it is.
#[derive(Clone, Copy, Debug)]
pub struct Corner { pub at: f32, pub other: Way, pub there: f32, pub metres: f32 }

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Light { Go, Slow, Stop }

/// The streets that one can use here.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Net {
    pub plan: Town,
    /// The pilot passes through along y = 0, which is a street then, and nothing crosses their way.
    pub road: bool,
    /// Without a town there is only that one road.
    pub town: bool,
}

impl Net {
    fn one(&self) -> f32 {
        TAU / self.plan.avenues.max(1) as f32
    }
    /// A place `off` metres to the right of the middle of a street, for somebody who looks along it.
    pub fn place(&self, w: Way, s: f32, off: f32) -> Vec2 {
        match w {
            Way::X(n) => vec2(n as f32 * BLOCK - off, s),
            Way::Y(n) => vec2(s, n as f32 * BLOCK + off),
            Way::Ring(n) => Vec2::from_angle(s) * self.plan.reach(Town::road(n) - off, s),
            Way::Spoke(i) => { let u = Vec2::from_angle(self.plan.lean + i as f32 * self.one()); u * s + u.perp() * off }
            Way::Apron => Vec2::from_angle(s) * (APRON - off * 0.6),
        }
    }
    fn step(w: Way) -> f32 {
        if matches!(w, Way::Ring(_) | Way::Apron) { 0.002 } else { 0.5 }
    }
    /// The way along a street, and the metres for each unit of the place on it.
    pub fn heading(&self, w: Way, s: f32) -> (Vec2, f32) {
        let e = Net::step(w);
        let d = self.place(w, s + e, 0.0) - self.place(w, s - e, 0.0);
        let far = d.length().max(1e-6);
        (d / far, far / (2.0 * e))
    }
    /// The next street ahead that crosses this one.
    pub fn next(&self, w: Way, s: f32, dir: f32) -> Option<Corner> {
        if !self.town {
            return None;
        }
        // The one after the place where somebody is now
        let count = |x: f32| if dir > 0.0 { (x + 1e-4).floor() as i32 + 1 } else { (x - 1e-4).ceil() as i32 - 1 };
        Some(match w {
            Way::X(n) | Way::Y(n) => {
                let mut m = count(s / BLOCK);
                if m == 0 && !self.road { m += dir as i32 }
                let at = m as f32 * BLOCK;
                Corner { at, other: if matches!(w, Way::X(_)) { Way::Y(m) } else { Way::X(m) }, there: n as f32 * BLOCK, metres: (at - s).abs() }
            }
            Way::Ring(n) => {
                let k = count((s - self.plan.lean) / self.one());
                let at = self.plan.lean + k as f32 * self.one();
                let there = self.plan.reach(Town::road(n), at);
                Corner { at, other: Way::Spoke(k.rem_euclid(self.plan.avenues as i32)), there, metres: self.place(w, at, 0.0).distance(self.place(w, s, 0.0)) }
            }
            Way::Spoke(i) => {
                let far = |m: i32| self.plan.reach(Town::road(m), self.plan.lean);
                let m = if dir > 0.0 { (0..=ROADS).find(|m| far(*m) > s + 0.02)? } else { (0..=ROADS).rev().find(|m| far(*m) < s - 0.02)? };
                Corner { at: far(m), other: Way::Ring(m), there: self.plan.lean + i as f32 * self.one(), metres: (far(m) - s).abs() }
            }
            Way::Apron => return None,
        })
    }
    /// Whether a street goes on beyond a crossing.
    fn goes(&self, w: Way, at: f32, dir: f32) -> bool {
        !matches!(w, Way::Spoke(_)) || self.next(w, at, dir).is_some()
    }
    /// A place on some street close to a point.
    fn snap(&self, p: Vec2, first: bool) -> (Way, f32) {
        if !self.town {
            return (Way::Y(0), p.x);
        }
        if self.plan.avenues == 0 {
            let line = |c: f32| { let n = (c / BLOCK).round() as i32; if n == 0 && !self.road { if c < 0.0 { -1 } else { 1 } } else { n } };
            return if first { (Way::X(line(p.x)), p.y) } else { (Way::Y(line(p.y)), p.x) };
        }
        let (d, a) = (p.length(), p.to_angle());
        if first && d > INNER + 4.0 {
            let i = ((a - self.plan.lean) / self.one()).round() as i32;
            let last = self.plan.reach(Town::road(ROADS), self.plan.lean);
            let s = p.dot(Vec2::from_angle(self.plan.lean + i as f32 * self.one()));
            return (Way::Spoke(i.rem_euclid(self.plan.avenues as i32)), s.clamp(self.plan.reach(INNER, self.plan.lean) + 1.0, last - 1.0));
        }
        (Way::Ring((((d / self.plan.reach(1.0, a)) - INNER) / BLOCK).round().clamp(0.0, ROADS as f32) as i32), a)
    }
    /// The number of a crossing.
    fn number(&self, w: Way, c: &Corner) -> u64 {
        let (Way::X(a) | Way::Y(a) | Way::Ring(a) | Way::Spoke(a), Way::X(b) | Way::Y(b) | Way::Ring(b) | Way::Spoke(b)) = (w, c.other) else { return 0 };
        let (a, b) = if matches!(w, Way::X(_) | Way::Spoke(_)) { (a, b) } else { (b, a) };
        (a as u32 as u64) << 32 | b as u32 as u64
    }
    /// The light at a crossing for those who come along `w`, and the seconds since it changed.
    pub fn light(&self, w: Way, c: &Corner, time: f32) -> (Light, f32) {
        let main = matches!(w, Way::X(_) | Way::Spoke(_));
        if self.road && (w == Way::Y(0) || c.other == Way::Y(0)) {
            // The pilot has a green wave
            return (if main { Light::Stop } else { Light::Go }, 0.0);
        }
        let off = (derive(self.number(w, c), 5) & 255) as f32 / 255.0 * CYCLE;
        let t = (time + off + if main { 0.0 } else { CYCLE * 0.5 }).rem_euclid(CYCLE);
        if t < 7.5 { (Light::Go, t) } else if t < 8.7 { (Light::Slow, t - 7.5) } else { (Light::Stop, t - 8.7) }
    }
}

#[derive(Clone, Debug)]
pub struct Car {
    /// Its picture in `CARS`.
    pub look: usize,
    pub pos: Vec2, pub face: f32, pub speed: f32,
    pub way: Way, pub s: f32, pub dir: f32,
    top: f32,
    /// Where it will turn at the next crossing.
    turn: Option<(Way, f32, f32)>, chosen: bool,
    /// Seconds that the pilot, and that anything, has stopped it.
    held: f32, stuck: f32,
    /// The driver, and seconds since the horn was heard.
    pub seed: u64, pub faction: Faction, pub horn: f32,
    pub brakes: bool,
}
#[derive(Clone, Debug)]
pub struct Flyer { pub look: usize, pub pos: Vec2, pub face: f32, pub speed: f32, pub high: f32, pub seed: u64 }

#[derive(Clone, Debug)]
pub struct Walker {
    pub f: Folk,
    /// A delivery robot on wheels, which has no time to talk.
    pub cart: bool,
    way: Way, s: f32, dir: f32, side: f32,
    /// Metres that they have stepped aside, seconds that they stand still, and what they do at the next corner.
    drift: f32, stay: f32, cross: Option<bool>, stuck: f32,
}

#[derive(Clone, Debug)]
struct Chat { cast: [usize; 2], lines: VecDeque<(usize, String)>, wait: f32 }

#[derive(Clone, Debug)]
pub struct City {
    pub net: Net,
    pub cars: Vec<Car>, pub flyers: Vec<Flyer>, pub walkers: Vec<Walker>,
    pub social: Social,
    chats: Vec<Chat>,
    faction: Faction,
    rng: Rng,
    think: f32, quiet: f32,
    pub time: f32,
}

/// The pilot, as the town sees them: place, speed, half width, and whether they walk.
#[derive(Clone, Copy, Debug)]
pub struct Guest { pub pos: Vec2, pub vel: Vec2, pub half: f32, pub foot: bool }

impl City {
    pub fn new(net: Net, faction: Faction, seed: u64, g: Guest) -> City {
        let mut c = City { net, cars: vec![], flyers: vec![], walkers: vec![], social: Social::default(), chats: vec![], faction, rng: Rng(derive(seed, 0xC17F)), think: 0.0, quiet: 4.0, time: 0.0 };
        c.time = c.rng.range(0.0, 200.0);
        let (cars, flyers, walkers) = if net.town { (42, 14, 62) } else { (9, 4, 0) };
        for _ in 0..cars {
            if let Some(car) = c.car(g, 14.0, 130.0) { c.cars.push(car) }
        }
        for n in 0..flyers {
            let f = c.flyer(g, n as f32 * 9.0);
            c.flyers.push(f);
        }
        for n in 0..walkers {
            if let Some(w) = c.walker(g, 5.0, if n < 20 { 45.0 } else { 90.0 }) { c.walkers.push(w) }
        }
        c
    }
    /// From where on nobody sees somebody appear.
    fn edge(g: Guest) -> f32 {
        if g.foot { 48.0 } else { 74.0 + g.vel.length() * 2.0 }
    }
    fn car(&mut self, g: Guest, near: f32, far: f32) -> Option<Car> {
        for _ in 0..14 {
            let p = g.pos + g.vel * 1.2 + Vec2::from_angle(self.rng.angle()) * self.rng.range(near, far);
            let (way, s) = self.net.snap(p, self.rng.chance(0.5));
            let mut dir = if self.rng.chance(0.5) { 1.0 } else { -1.0 };
            // Nobody drives in front of the pilot on a journey: they come the other way
            if self.net.road && way == Way::Y(0) { dir = -1.0 }
            let pos = self.net.place(way, s, LANE * dir);
            let d = pos.distance(g.pos);
            let clear = self.net.next(way, s, dir).is_none_or(|c| c.metres > 14.0) && self.net.next(way, s, -dir).is_none_or(|c| c.metres > 8.0);
            if d < near * 0.95 || d > far + 12.0 || !clear || self.cars.iter().any(|c| c.pos.distance(pos) < 15.0) {
                continue;
            }
            let look = { let k = self.rng.unit(); if k < 0.80 { self.rng.below(5) } else if k < 0.91 { 5 } else { 6 } };
            let (h, _) = self.net.heading(way, s);
            let top = self.rng.range(8.0, 12.5) * if look > 4 { 0.85 } else { 1.0 } * if self.net.town { 1.0 } else { 1.7 };
            let faction = self.somebody();
            return Some(Car { look, pos, face: (h * dir).to_angle(), speed: top * 0.7, way, s, dir, top, turn: None, chosen: false, held: 0.0, stuck: 0.0, seed: self.rng.next(), faction, horn: 99.0, brakes: false });
        }
        None
    }
    fn flyer(&mut self, g: Guest, ahead: f32) -> Flyer {
        // Air lanes run along the streets and across them
        let way = self.net.plan.lean + self.rng.below(8) as f32 * PI / 4.0;
        let u = Vec2::from_angle(way);
        let far = City::edge(g) + 14.0;
        let pos = g.pos + g.vel + u.perp() * self.rng.range(-46.0, 46.0) - u * (far - ahead);
        let k = self.rng.unit();
        let look = if k < 0.36 { 0 } else if k < 0.70 { 1 } else if k < 0.84 { 2 } else { 3 };
        Flyer { look, pos, face: way, speed: self.rng.range(13.0, 24.0), high: self.rng.range(13.0, 30.0), seed: self.rng.next() }
    }
    fn somebody(&mut self) -> Faction {
        if self.rng.chance(0.55) { self.faction } else { Faction::ALL[self.rng.below(3)] }
    }
    fn walker(&mut self, g: Guest, near: f32, far: f32) -> Option<Walker> {
        for _ in 0..14 {
            let p = g.pos + g.vel * 1.2 + Vec2::from_angle(self.rng.angle()) * self.rng.range(near, far);
            let (way, s) = if !self.net.road && p.length() < 48.0 { (Way::Apron, p.to_angle()) } else { self.net.snap(p, self.rng.chance(0.5)) };
            let (dir, side) = (if self.rng.chance(0.5) { 1.0 } else { -1.0 }, if self.rng.chance(0.5) { 1.0 } else { -1.0 });
            // In front of the gate of the station there is no path
            if way == Way::Apron && !apron(s) { continue }
            let pos = self.net.place(way, s, lane(side, dir));
            let d = pos.distance(g.pos);
            // Nobody starts in the middle of a crossing
            let clear = [1.0, -1.0].iter().all(|k| self.net.next(way, s, *k).is_none_or(|c| c.metres > 7.0));
            if d < near * 0.95 || d > far + 8.0 || !clear || self.walkers.iter().any(|w| w.f.pos.distance(pos) < 1.5) {
                continue;
            }
            let cart = self.rng.chance(0.12);
            let faction = self.somebody();
            let look = 1 + self.rng.below(3) as u8;
            let role = self.rng.pick(&[Role::Settler, Role::Settler, Role::Settler, Role::Trader, Role::Engineer, Role::Scientist, Role::Medic, Role::Broker, Role::Pilot]);
            let mut f = Folk { seed: self.rng.next(), role, ..Folk::new(faction, look, pos, 0) };
            f.pace = if cart { 2.1 } else { 1.35 * f.mind().pace };
            let (h, _) = self.net.heading(way, s);
            f.face = (h * dir).to_angle();
            return Some(Walker { f, cart, way, s, dir, side, drift: 0.0, stay: 0.0, cross: None, stuck: 0.0 });
        }
        None
    }
    /// Where somebody with a bubble is.
    pub fn spot(&self, who: usize) -> Option<Vec2> {
        if who >= DRIVER { self.cars.get(who - DRIVER).map(|c| c.pos) } else { self.walkers.get(who).map(|w| w.f.pos) }
    }
    /// Pushes somebody of some width out of the cars and people that they stand in.
    pub fn push(&self, p: Vec2, half: f32) -> Vec2 {
        let mut q = p;
        for c in &self.cars {
            let u = Vec2::from_angle(c.face);
            let d = q - c.pos;
            let d = vec2(d.dot(u), d.dot(u.perp()));
            let deep = vec2(CARS[c.look].1, CARS[c.look].2) + half - d.abs();
            if deep.min_element() > 0.0 {
                let side = |v: f32| if v < 0.0 { -1.0 } else { 1.0 };
                q += if deep.x < deep.y { u * deep.x * side(d.x) } else { u.perp() * deep.y * side(d.y) };
            }
        }
        for w in &self.walkers {
            let d = q - w.f.pos;
            let deep = half + if w.cart { 0.55 } else { 0.22 } - d.length();
            if deep > 0.0 { q += d.normalize_or(Vec2::X) * deep }
        }
        q - p
    }

    /// Lets the town live on for a moment. `alarm` means that somebody is shooting.
    pub fn step(&mut self, g: Guest, alarm: bool, dt: f32) {
        self.time += dt;
        self.drive(g, dt);
        let edge = City::edge(g);
        for i in 0..self.flyers.len() {
            let f = &mut self.flyers[i];
            f.pos += Vec2::from_angle(f.face) * f.speed * dt;
            if f.pos.distance(g.pos + g.vel) > edge + 70.0 {
                self.flyers[i] = self.flyer(g, 0.0);
            }
        }
        self.stroll(g, alarm, dt);
        for b in &mut self.social.bubbles { b.age += dt }
        self.social.bubbles.retain(|b| b.age < b.life);
        self.talk_on(g, dt);
        self.quiet -= dt;
        self.think -= dt;
        if self.think <= 0.0 && !alarm {
            self.think = 0.35;
            self.greet(g);
            self.begin(g);
        }
    }

    // --- Cars ---

    fn drive(&mut self, g: Guest, dt: f32) {
        let far = City::edge(g) + 60.0;
        for i in 0..self.cars.len() {
            if self.cars[i].pos.distance(g.pos + g.vel) > far {
                if let Some(c) = self.car(g, far - 58.0, far - 4.0) {
                    self.cars[i] = c;
                    self.social.bubbles.retain(|b| b.who != DRIVER + i);
                }
            }
            let mut c = self.cars[i].clone();
            let (long, wide) = (CARS[c.look].1, CARS[c.look].2);
            let (h, scale) = self.net.heading(c.way, c.s);
            let ahead = Vec2::from_angle(c.face);
            let mut want = c.top;
            let corner = self.net.next(c.way, c.s, c.dir);
            if let Some(n) = &corner {
                if !c.chosen && n.metres < 24.0 {
                    c.chosen = true;
                    c.turn = self.choose(&c, h * c.dir, n);
                }
                let line = n.metres - 8.2 - long;
                let (light, _) = self.net.light(c.way, n, self.time);
                let stops = c.speed * c.speed / 14.0;
                if line > -0.8 && (light == Light::Stop || light == Light::Slow && line > stops - 1.0) {
                    want = want.min((14.0 * (line - 0.3).max(0.0)).sqrt());
                }
                if c.turn.is_some() && n.metres < 15.0 {
                    want = want.min(4.6 + (n.metres - 4.0).max(0.0) * 0.5);
                }
                if c.turn.is_none() && !self.net.goes(c.way, n.at, c.dir) { want = want.min((n.metres - 3.0).max(0.0)) }
            }
            // Whoever drives in front, in the same direction
            for (j, o) in self.cars.iter().enumerate() {
                if i == j { continue }
                let d = o.pos - c.pos;
                let (f, l) = (d.dot(ahead), d.dot(ahead.perp()).abs());
                let along = Vec2::from_angle(o.face).dot(ahead);
                if f <= 0.0 || f > 40.0 || along < 0.25 || l > wide + CARS[o.look].2 + 0.1 { continue }
                let gap = f - long - CARS[o.look].1 - 1.5;
                want = want.min(((o.speed * along).powi(2) + 12.0 * gap.max(0.0)).sqrt() * if gap < 0.0 { 0.0 } else { 1.0 });
            }
            // People first
            let mut pilot = false;
            let mut yields = |p: Vec2, v: f32, r: f32| {
                let d = p - c.pos;
                let (f, l) = (d.dot(ahead), d.dot(ahead.perp()).abs());
                if f <= -long || f > 34.0 || l > wide + r + 0.35 { return false }
                // Whoever stands beside the car is not in its way
                if f < long && l > wide - 0.1 { return false }
                let gap = f - long - r - 1.3;
                let safe = if gap < 0.0 { 0.0 } else { (v * v + 15.0 * gap).sqrt() };
                if safe < want { want = safe; return safe < 1.0 }
                false
            };
            if yields(g.pos, g.vel.dot(ahead).max(0.0), g.half) { pilot = true }
            for w in &self.walkers {
                if c.stuck < 14.0 { yields(w.f.pos, 0.0, 0.35); }
            }
            c.brakes = want < c.speed - 0.3 || c.speed < 0.2;
            c.speed = (c.speed + (want - c.speed).clamp(-13.0 * dt, 3.6 * dt)).max(0.0);
            c.stuck = if c.speed < 0.2 { c.stuck + dt } else { 0.0 };
            c.held = if pilot && c.speed < 0.6 { c.held + dt } else { 0.0 };
            c.horn += dt;
            let go = c.speed * dt;
            match corner {
                // `next` no longer sees a corner within its last 2 cm, so nobody may creep that close
                Some(n) if n.metres <= go + 0.05 => {
                    let rest = (go - n.metres).max(0.0) + 0.03;
                    match c.turn.filter(|t| self.clear(i, &c, t, &n)) {
                        Some((w, s, dir)) => {
                            let (_, k) = self.net.heading(w, s);
                            (c.way, c.dir, c.s) = (w, dir, s + dir * rest / k);
                            (c.turn, c.chosen) = (None, false);
                        }
                        None if self.net.goes(c.way, n.at, c.dir) => {
                            c.s = n.at + c.dir * rest / scale;
                            (c.turn, c.chosen) = (None, false);
                        }
                        // The street ends here: it waits until the way is free
                        None => c.speed = 0.0,
                    }
                }
                _ => c.s += c.dir * go / scale,
            }
            let ideal = self.net.place(c.way, c.s, LANE * c.dir);
            let new = c.pos + (ideal - c.pos) * (1.0 - (-dt * 5.0).exp());
            let moved = new - c.pos;
            if moved.length() > 0.4 * dt {
                c.face = wrap(c.face + wrap(moved.to_angle() - c.face) * (1.0 - (-dt * 7.0).exp()));
            }
            c.pos = new;
            self.complain(i, &mut c);
            self.cars[i] = c;
        }
    }
    /// Straight on, or into the other street.
    fn choose(&mut self, c: &Car, h: Vec2, n: &Corner) -> Option<(Way, f32, f32)> {
        let on = self.net.goes(c.way, n.at, c.dir);
        if on && self.rng.chance(0.55) {
            return None;
        }
        let (u, _) = self.net.heading(n.other, n.there);
        let side = |right: bool| { let to = if right { h.perp() } else { -h.perp() }; let dir = if u.dot(to) > 0.0 { 1.0 } else { -1.0 }; (n.other, n.there, dir) };
        let fits = |t: &(Way, f32, f32)| self.net.goes(t.0, t.1, t.2) && !(self.net.road && t.0 == Way::Y(0));
        let first = self.rng.chance(0.6);
        [side(first), side(!first)].into_iter().find(fits)
    }
    /// Whether a car can turn now: nobody comes towards it, and there is room in the other street.
    fn clear(&self, i: usize, c: &Car, t: &(Way, f32, f32), n: &Corner) -> bool {
        if c.stuck > 9.0 {
            return true;
        }
        let ahead = Vec2::from_angle(c.face);
        let (u, k) = self.net.heading(t.0, t.1);
        let left = (u * t.2).dot(ahead.perp()) < 0.0;
        let mid = self.net.place(c.way, n.at, 0.0);
        let spot = self.net.place(t.0, t.1 + t.2 * 6.0 / k, LANE * t.2);
        self.cars.iter().enumerate().all(|(j, o)| {
            if j == i { return true }
            let way = Vec2::from_angle(o.face);
            let meets = left && way.dot(ahead) < -0.7 && (mid - o.pos).dot(way) > -4.0 && (mid - o.pos).dot(way) < 24.0 && o.speed > 1.0;
            !meets && !(o.pos.distance(spot) < 4.5 + CARS[c.look].1 + CARS[o.look].1 * 0.5 && way.dot(u * t.2) > 0.3)
        })
    }
    /// Drivers who wait for the pilot use the horn, and then their voice.
    fn complain(&mut self, i: usize, c: &mut Car) {
        let mind = crate::mind::Mind::of(c.faction, c.seed);
        if c.held < 1.0 + mind.patience * 0.5 || c.horn < 4.5 {
            return;
        }
        c.horn = 0.0;
        let mut r = Rng(self.rng.next());
        let text = if c.held < 4.0 || r.chance(0.35) { r.pick(&["Honk!", "HOOONK!", "Beep beep!"]) } else { mind.blocked(if c.held > 12.0 { Fret::Angry } else { Fret::Annoyed }, &mut r) };
        self.social.say(DRIVER + i, text.into());
    }

    // --- People ---

    fn stroll(&mut self, g: Guest, alarm: bool, dt: f32) {
        let far = City::edge(g) + 30.0;
        if self.social.meeting.as_ref().is_some_and(|m| alarm || !g.foot || self.walkers[m.who].f.pos.distance(g.pos) > NEAR + 1.2) {
            self.social.meeting = None;
        }
        for i in 0..self.walkers.len() {
            let busy = self.busy(i);
            if !busy && self.walkers[i].f.pos.distance(g.pos + g.vel) > far {
                if let Some(w) = self.walker(g, far - 28.0, far - 2.0) {
                    self.walkers[i] = w;
                    self.social.bubbles.retain(|b| b.who != i);
                }
            }
            let mut w = self.walkers[i].clone();
            w.f.greeted += dt;
            w.f.vexed = (w.f.vexed - dt * 0.35).max(0.0);
            if w.f.vexed == 0.0 { w.f.fret = 0 }
            let talks = self.social.meeting.as_ref().is_some_and(|m| m.who == i);
            if talks || w.stay > 0.0 && !alarm {
                w.stay -= dt;
                let to = if talks { Some(g.pos) } else { self.chats.iter().find_map(|c| c.cast.iter().position(|k| *k == i).map(|n| self.walkers[c.cast[1 - n]].f.pos)) };
                if let Some(d) = to.map(|p| p - w.f.pos).filter(|d| d.length() > 0.1) {
                    w.f.face = wrap(w.f.face + wrap(d.to_angle() - w.f.face) * (1.0 - (-dt * 7.0).exp()));
                }
                w.f.moving = false;
                w.f.pose = if !w.cart && self.social.bubbles.iter().any(|b| b.who == i) { Pose::Talk } else { Pose::Stand };
                self.walkers[i] = w;
                continue;
            }
            w.f.pose = Pose::Stand;
            let (h, scale) = self.net.heading(w.way, w.s);
            let ahead = h * w.dir;
            let mut speed = w.f.pace * if alarm { 2.4 } else { 1.0 };
            let corner = self.net.next(w.way, w.s, w.dir);
            if let Some(n) = &corner {
                let near = n.metres - WALK;
                if n.metres > 9.0 {
                    w.cross = None;
                } else if near > -0.2 && near < 0.5 {
                    let cross = *w.cross.get_or_insert_with(|| self.net.goes(w.way, n.at, w.dir) && self.rng.chance(0.45));
                    if cross {
                        // With the green light, and early enough
                        let (light, since) = self.net.light(w.way, n, self.time);
                        if !(light == Light::Go && since < 3.8 || alarm) { speed = 0.0 }
                    } else if near < 0.25 {
                        self.around(&mut w, n);
                    }
                } else if near < -0.2 {
                    speed = speed.max(1.9);
                }
            }
            if w.way == Way::Apron && !apron(w.s + w.dir * 0.03) { w.dir = -w.dir }

            // Around whoever stands in the way
            let mut slide: f32 = 0.0;
            let mut step: f32 = 0.0;
            let mut blocked = false;
            // Even stepping aside for the pilot tries the patience of some
            let dodge = { let d = g.pos - w.f.pos; d.length() < 1.7 + g.half && d.dot(ahead) > 0.0 && d.dot(ahead.perp()).abs() < g.half + 0.4 };
            let mut meet = |p: Vec2, r: f32, still: bool, pace: f32| -> bool {
                let d = p - w.f.pos;
                let (f, l) = (d.dot(ahead), d.dot(ahead.perp()));
                if f < 0.0 || f > r + 2.2 || l.abs() > r + 0.5 { return false }
                if !still {
                    if f < r + 0.9 { speed = speed.min(pace * 0.9) }
                    return false;
                }
                slide = if l > 0.0 { -1.0 } else { 1.0 };
                if f < r + 0.55 && l.abs() < r + 0.28 { blocked = true; return true }
                false
            };
            let pilot = meet(g.pos, if g.foot { 0.35 } else { g.half }, true, 0.0);
            for (j, o) in self.walkers.iter().enumerate() {
                if i == j { continue }
                let same = Vec2::from_angle(o.f.face).dot(ahead) > 0.3;
                if same || !o.f.moving { meet(o.f.pos, 0.3, !o.f.moving, o.f.pace); } else {
                    // Whoever comes the other way: both step aside, each to their own side
                    let d = o.f.pos - w.f.pos;
                    let (f, l) = (d.dot(ahead), d.dot(ahead.perp()));
                    if f > 0.0 && f < 2.8 && l.abs() < 0.75 { step = if l > 0.0 { -1.0 } else { 1.0 } }
                }
            }
            for c in &self.cars {
                // Nobody walks into the side of a car
                let d = w.f.pos + ahead * 0.9 - c.pos;
                let u = Vec2::from_angle(c.face);
                if d.dot(u).abs() < CARS[c.look].1 + 0.2 && d.dot(u.perp()).abs() < CARS[c.look].2 + 0.2 { blocked = true }
            }
            // `side` counts from the middle of the street, `drift` to the right of the walker
            let want = if slide != 0.0 { slide * 0.95 } else { step * 0.6 };
            w.drift += (want - w.drift).clamp(-1.6 * dt, 1.6 * dt);
            if blocked { speed = 0.0 }
            if w.cart {} else if pilot && blocked { w.f.vexed += dt * 1.35 } else if dodge { w.f.vexed += dt * 0.9 }
            w.stuck = if blocked { w.stuck + dt } else { 0.0 };
            if w.stuck > if pilot { 12.0 } else { 3.0 } || w.f.fret == 3 && w.stuck > 1.0 {
                // Another way, then
                (w.dir, w.stuck, w.cross, w.drift) = (-w.dir, 0.0, None, 0.0);
            }
            w.s += w.dir * speed * dt / scale;
            let off = lane(w.side, w.dir) + w.drift * w.dir;
            let ideal = self.net.place(w.way, w.s, if w.way == Way::Apron { off } else { off.abs().clamp(4.75, 6.55) * w.side });
            let new = w.f.pos + (ideal - w.f.pos) * (1.0 - (-dt * 5.0).exp());
            let moved = new - w.f.pos;
            w.f.moving = moved.length() > 0.35 * dt;
            if w.f.moving {
                w.f.steps += moved.length();
                w.f.face = wrap(w.f.face + wrap(moved.to_angle() - w.f.face) * (1.0 - (-dt * 7.0).exp()));
            }
            w.f.pos = new;
            if !busy && !w.cart && corner.is_none_or(|n| n.metres > 10.0) && self.rng.chance(dt / 45.0) {
                w.stay = self.rng.range(2.0, 7.0);
            }
            if w.f.vexed > 0.0 && !w.cart { self.fret(i, &mut w, g) }
            self.walkers[i] = w;
        }
        // Where ways meet, people still brush past each other rather than through each other
        const APART: f32 = 0.66;
        let most = 2.8 * dt;
        for i in 0..self.walkers.len() {
            for j in i + 1..self.walkers.len() {
                let gap = self.walkers[i].f.pos - self.walkers[j].f.pos;
                let far = gap.length();
                if far >= APART || self.walkers[i].cart || self.walkers[j].cart { continue }
                let out = gap.normalize_or(Vec2::from_angle(i as f32));
                // More to the side than back, or both would only stand there
                let way = Vec2::from_angle(self.walkers[i].f.face);
                let out = (out - way * out.dot(way) * 0.6).normalize_or(way.perp()) * (APART - far).min(most);
                for (k, sign) in [(i, 1.0), (j, -1.0)] { self.walkers[k].f.pos += out * sign }
            }
        }
    }
    /// Around the corner, on the same pavement.
    fn around(&mut self, w: &mut Walker, n: &Corner) {
        let mid = self.net.place(w.way, n.at, 0.0);
        let d = self.net.place(w.way, n.at - w.dir * WALK / self.net.heading(w.way, n.at).1, w.side * WALK) - mid;
        let (u, k) = self.net.heading(n.other, n.there);
        let (along, across) = (d.dot(u), d.dot(u.perp()));
        let dir = if along > 0.0 { 1.0 } else { -1.0 };
        if !self.net.goes(n.other, n.there, dir) {
            w.dir = -w.dir;
            return;
        }
        (w.way, w.s, w.dir, w.side, w.cross) = (n.other, n.there + along / k, dir, if across > 0.0 { 1.0 } else { -1.0 }, None);
    }
    fn busy(&self, i: usize) -> bool {
        self.chats.iter().any(|c| c.cast.contains(&i)) || self.social.meeting.as_ref().is_some_and(|m| m.who == i)
    }
    /// Whoever is held up by the pilot says so, each in their own way.
    fn fret(&mut self, i: usize, w: &mut Walker, g: Guest) {
        if w.f.pos.distance(g.pos) > 2.4 + g.half { return }
        let mind = w.f.mind();
        let Some(how) = mind.fret(w.f.vexed) else { return };
        let step = how as u8 + 1;
        if step <= w.f.fret { return }
        (w.f.fret, w.f.greeted) = (step, 0.0);
        let mut r = Rng(self.rng.next());
        self.social.say(i, mind.blocked(how, &mut r).into());
        self.quiet = self.quiet.max(3.0);
        match how {
            Fret::Annoyed if mind.temper != Temper::Machine => self.social.deeds.push(Deed::Upset(w.f.who(), 2)),
            Fret::Angry => self.social.deeds.push(Deed::Upset(w.f.who(), 9)),
            _ => {}
        }
    }
    fn greet(&mut self, g: Guest) {
        if self.quiet > 0.0 || self.social.meeting.is_some() || !g.foot {
            return;
        }
        let near = (0..self.walkers.len()).filter(|i| { let w = &self.walkers[*i]; !w.cart && w.f.greeted > 70.0 && w.f.pos.distance(g.pos) < 3.0 && !self.busy(*i) }).min_by(|a, b| self.walkers[*a].f.pos.distance(g.pos).total_cmp(&self.walkers[*b].f.pos.distance(g.pos)));
        let Some(i) = near else { return };
        self.walkers[i].f.greeted = 0.0;
        self.quiet = self.rng.range(5.0, 11.0);
        let mut r = Rng(self.rng.next());
        let (mind, bond) = (self.walkers[i].f.mind(), self.social.bond(self.walkers[i].f.seed));
        if bond.is_none() && !r.chance(0.2 + mind.chatter * 0.6) {
            return;
        }
        let text = self.hello(i, bond, &mut r);
        self.social.say(i, text);
    }
    fn hello(&mut self, i: usize, bond: Option<i32>, r: &mut Rng) -> String {
        let f = &self.walkers[i].f;
        match f.mind().greets(bond, r).filter(|_| bond.is_some() || r.chance(0.7)) {
            Some(t) => t.to_string(),
            None => { let line = self.social.fresh(r, talk::GREETS[f.faction as usize]); self.social.fill(line) }
        }
    }
    /// Two people who meet on the pavement stop for a chat.
    fn begin(&mut self, g: Guest) {
        if self.chats.len() >= 2 || !self.rng.chance(0.4) {
            return;
        }
        let free = |c: &City, i: usize| { let w = &c.walkers[i]; !w.cart && !c.busy(i) && w.f.pos.distance(g.pos) < 26.0 && w.f.vexed == 0.0 && c.net.next(w.way, w.s, 1.0).is_none_or(|n| n.metres > 9.0) && c.net.next(w.way, w.s, -1.0).is_none_or(|n| n.metres > 9.0) };
        let list: Vec<usize> = (0..self.walkers.len()).filter(|i| free(self, *i)).collect();
        for (n, &a) in list.iter().enumerate() {
            for &b in &list[n + 1..] {
                if self.walkers[a].f.pos.distance(self.walkers[b].f.pos) > 1.9 { continue }
                let mut r = Rng(self.rng.next());
                let both = |f: Faction| self.walkers[a].f.faction == f && self.walkers[b].f.faction == f;
                let lines: VecDeque<(usize, String)> = if !self.social.rumours.is_empty() && r.chance(0.3) {
                    let text = self.social.rumours[r.below(self.social.rumours.len())].clone();
                    VecDeque::from([(0, r.pick(&["Have you heard?", "Listen to this.", "Between you and me..."]).to_string()), (0, text), (1, r.pick(&["No! Really?", "I knew it.", "That explains a lot."]).to_string())])
                } else {
                    let list = if both(Faction::Synthetic) { talk::SYNTHETIC } else if both(Faction::Augmented) { talk::AUGMENTED } else { talk::SMALL };
                    let line = self.social.fresh(&mut r, list);
                    line.split('|').enumerate().map(|(i, t)| (i % 2, self.social.fill(t))).collect()
                };
                for i in [a, b] { self.walkers[i].stay = 40.0 }
                self.chats.push(Chat { cast: [a, b], lines, wait: 0.6 });
                return;
            }
        }
    }
    fn talk_on(&mut self, g: Guest, dt: f32) {
        let mut chats = std::mem::take(&mut self.chats);
        chats.retain_mut(|c| {
            c.wait -= dt;
            let gone = c.cast.iter().any(|i| self.walkers[*i].f.pos.distance(g.pos) > 60.0);
            if c.wait <= 0.0 && !gone {
                if let Some((n, t)) = c.lines.pop_front() {
                    c.wait = self.social.say(c.cast[n], t) * 0.82;
                    return true;
                }
            } else if !gone {
                return true;
            }
            for i in c.cast { self.walkers[i].stay = 0.0 }
            false
        });
        self.chats = chats;
    }
    /// Whom the pilot could talk to.
    pub fn neighbour(&self, p: Vec2) -> Option<usize> {
        let far = |i: usize| self.walkers[i].f.pos.distance(p);
        (0..self.walkers.len()).filter(|i| !self.walkers[*i].cart && far(*i) < NEAR + 0.5).min_by(|a, b| far(*a).total_cmp(&far(*b)))
    }
    /// The pilot speaks to somebody.
    pub fn address(&mut self, who: usize) {
        let mut r = Rng(self.rng.next());
        let person = self.walkers[who].f.who();
        let bond = self.social.bond(self.walkers[who].f.seed);
        let words = self.hello(who, bond, &mut r);
        for c in std::mem::take(&mut self.chats) {
            if c.cast.contains(&who) { for i in c.cast { self.walkers[i].stay = 0.0 } } else { self.chats.push(c) }
        }
        (self.walkers[who].f.greeted, self.walkers[who].f.vexed) = (0.0, 0.0);
        self.social.deeds.push(Deed::Met(person.clone()));
        self.social.bubbles.retain(|b| b.who != who);
        self.social.meeting = Some(Meeting { who, name: person.title(), words, person, help: None, more: 0, given: None });
    }
    pub fn ask(&mut self, what: Ask) {
        let Some(who) = self.social.meeting.as_ref().map(|m| m.who) else { return };
        let mut r = Rng(self.rng.next());
        let (person, mind) = (self.walkers[who].f.who(), Some(self.walkers[who].f.mind()));
        if what == Ask::Bye {
            if self.social.part(&mind, &mut r) { self.walkers[who].stay = 1.6 }
        } else {
            self.social.reply(what, &person, &mind, false, &mut r);
        }
    }
}

/// The path around the landing field leaves out the gate of the station.
fn apron(a: f32) -> bool {
    wrap(a + FRAC_PI_2).abs() > 0.45
}
/// People who come towards each other keep to different sides of the pavement.
fn lane(side: f32, dir: f32) -> f32 {
    side * WALK + dir * 0.5
}
