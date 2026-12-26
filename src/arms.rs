//! Fighting on foot, seen from above: weapons, armour and vehicles, and everybody who uses them, whether on a deck or
//! on the surface of a planet. No drawing here.

use crate::kinds::Faction;
use crate::rng::Rng;
use crate::ship::wrap;
use macroquad::math::{vec2, Vec2};

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Arm { Sword, Saber, Pistol, Rifle, Caster }

impl Arm {
    pub const ALL: [Arm; 5] = [Arm::Sword, Arm::Saber, Arm::Pistol, Arm::Rifle, Arm::Caster];
    pub fn name(self) -> &'static str {
        ["Steel sword", "Beam saber", "Plasma pistol", "Plasma rifle", "Plasma caster"][self as usize]
    }
    pub fn key(self) -> &'static str {
        ["sword", "saber", "pistol", "rifle", "caster"][self as usize]
    }
    pub fn about(self) -> &'static str {
        [
            "Needs no charge and never fails. For boarders who come close.",
            "A blade of plasma held by a magnetic field. It cuts plate, and turns shots aside while it swings.",
            "Light and accurate. Every pilot carries one.",
            "Fires in quick bursts at long range.",
            "Slow and heavy. The shot bursts and burns everybody near it.",
        ][self as usize]
    }
    pub fn price(self) -> i64 {
        [450, 11_000, 900, 5_400, 16_500][self as usize]
    }
    /// Damage of one blow or shot; a person without armour has 100.
    pub fn harm(self) -> f32 {
        [34.0, 62.0, 17.0, 19.0, 58.0][self as usize]
    }
    /// Seconds between two blows or shots.
    pub fn pause(self) -> f32 {
        [0.48, 0.42, 0.36, 0.17, 1.15][self as usize]
    }
    /// Metres.
    pub fn reach(self) -> f32 {
        [2.0, 2.3, 15.0, 19.0, 17.0][self as usize]
    }
    pub fn is_blade(self) -> bool {
        self <= Arm::Saber
    }
    /// Share of the charge that one shot takes.
    fn cost(self) -> f32 {
        [0.0, 0.0, 0.10, 0.065, 0.36][self as usize]
    }
    fn pace(self) -> f32 {
        [0.0, 0.0, 24.0, 28.0, 15.0][self as usize]
    }
    /// Metres around the hit that burn as well.
    fn burst(self) -> f32 {
        if self == Arm::Caster { 2.4 } else { 0.0 }
    }
    pub fn color(self) -> [f32; 3] {
        [[0.85, 0.90, 0.95], [0.35, 0.90, 1.0], [0.40, 0.95, 0.85], [0.45, 0.75, 1.0], [1.0, 0.55, 0.95]][self as usize]
    }
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Armor { Suit, Vest, Combat, Powered }

impl Armor {
    pub const ALL: [Armor; 4] = [Armor::Suit, Armor::Vest, Armor::Combat, Armor::Powered];
    pub fn name(self) -> &'static str {
        ["Flight suit", "Woven vest", "Combat armour", "Powered armour"][self as usize]
    }
    pub fn about(self) -> &'static str {
        ["Keeps the air in, and nothing out.", "Light fibre over the chest. Slows nobody down.", "Ceramic plates that stop most of a plasma bolt.", "Plates carried by motors. Heavy, loud, and very hard to stop."][self as usize]
    }
    pub fn price(self) -> i64 {
        [0, 1_800, 9_500, 42_000][self as usize]
    }
    /// Share of the damage that it takes.
    pub fn stops(self) -> f32 {
        [0.0, 0.20, 0.40, 0.58][self as usize]
    }
    pub fn speed(self) -> f32 {
        [1.0, 1.0, 0.95, 0.88][self as usize]
    }
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Vehicle { Rover, Bike, Crawler, Skiff }

impl Vehicle {
    pub const ALL: [Vehicle; 4] = [Vehicle::Rover, Vehicle::Bike, Vehicle::Crawler, Vehicle::Skiff];
    pub fn name(self) -> &'static str {
        ["Rover", "Hover bike", "Crawler", "Skiff"][self as usize]
    }
    pub fn key(self) -> &'static str {
        ["rover", "bike", "crawler", "skiff"][self as usize]
    }
    pub fn about(self) -> &'static str {
        ["Six wheels and a cabin with air. Goes nearly everywhere.", "The fastest way over open ground. No cabin, no armour.", "Tracks, thick plates and a plasma gun on the roof. Boulders do not stop it.", "Rides on a cushion of air, over water as well as land."][self as usize]
    }
    pub fn price(self) -> i64 {
        [0, 7_500, 52_000, 28_000][self as usize]
    }
    /// Metres per second.
    pub fn speed(self) -> f32 {
        [17.0, 27.0, 10.5, 21.0][self as usize]
    }
    pub fn grip(self) -> f32 {
        [1.2, 1.5, 2.4, 0.7][self as usize]
    }
    /// Half its width, metres.
    pub fn half(self) -> f32 {
        [1.7, 0.9, 2.4, 1.9][self as usize]
    }
    /// How much of the air of the suit is still used in it.
    pub fn breath(self) -> f32 {
        [0.35, 1.0, 0.15, 0.35][self as usize]
    }
    /// Share of the damage that it takes.
    pub fn stops(self) -> f32 {
        [0.45, 0.10, 0.80, 0.40][self as usize]
    }
    pub fn floats(self) -> bool {
        self == Vehicle::Skiff
    }
    pub fn climbs(self) -> bool {
        self == Vehicle::Crawler
    }
    pub fn gun(self) -> Option<Arm> {
        (self == Vehicle::Crawler).then_some(Arm::Caster)
    }
}

/// What the pilot owns and carries.
#[derive(Clone, PartialEq, Debug)]
pub struct Kit { pub arms: Vec<Arm>, pub hand: usize, pub armors: Vec<Armor>, pub armor: Armor, pub vehicles: Vec<Vehicle>, pub ride: Vehicle }

impl Default for Kit {
    fn default() -> Self {
        Kit { arms: vec![Arm::Sword, Arm::Pistol], hand: 1, armors: vec![Armor::Suit], armor: Armor::Suit, vehicles: vec![Vehicle::Rover], ride: Vehicle::Rover }
    }
}

impl Kit {
    pub fn arm(&self) -> Arm {
        self.arms.get(self.hand).copied().unwrap_or(Arm::Sword)
    }
    pub fn next(&mut self) {
        self.hand = (self.hand + 1) % self.arms.len().max(1);
    }
    pub fn encode(&self) -> String {
        let list = |v: Vec<usize>| v.iter().map(usize::to_string).collect::<Vec<_>>().join(",");
        format!("{}|{}|{}|{}|{}|{}", list(self.arms.iter().map(|a| *a as usize).collect()), self.hand, list(self.armors.iter().map(|a| *a as usize).collect()), self.armor as usize, list(self.vehicles.iter().map(|a| *a as usize).collect()), self.ride as usize)
    }
    pub fn decode(s: &str) -> Option<Kit> {
        let f: Vec<&str> = s.split('|').collect();
        let list = |i: usize| f.get(i).map(|p| p.split(',').filter_map(|n| n.parse::<usize>().ok()).collect::<Vec<_>>());
        let one = |i: usize| f.get(i).and_then(|n| n.parse::<usize>().ok());
        let mut k = Kit { arms: list(0)?.into_iter().filter_map(|i| Arm::ALL.get(i).copied()).collect(), hand: one(1)?, armors: list(2)?.into_iter().filter_map(|i| Armor::ALL.get(i).copied()).collect(), armor: *Armor::ALL.get(one(3)?)?, vehicles: list(4)?.into_iter().filter_map(|i| Vehicle::ALL.get(i).copied()).collect(), ride: *Vehicle::ALL.get(one(5)?)? };
        if k.arms.is_empty() || !k.vehicles.contains(&k.ride) || !k.armors.contains(&k.armor) {
            return None;
        }
        k.hand = k.hand.min(k.arms.len() - 1);
        Some(k)
    }
}

/// The ground on which a fight takes place.
pub trait Field {
    fn free(&self, p: Vec2) -> bool;
    /// The next point on the way from one place to another.
    fn toward(&self, _from: Vec2, to: Vec2) -> Vec2 {
        to
    }
    /// Whether nothing solid stands between two places.
    fn clear(&self, a: Vec2, b: Vec2) -> bool {
        let n = (a.distance(b) / 0.45).ceil().max(1.0);
        (1..n as i32).all(|i| self.open(a.lerp(b, i as f32 / n)))
    }
    /// Whether a shot passes here. Low things do not stop it.
    fn open(&self, p: Vec2) -> bool {
        self.free(p)
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Side { Foe, Friend }

/// What somebody looks like: a person in clothes of a faction, or a machine that nobody commands any more.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind { Raider, Guard, Machine }

#[derive(Clone, Debug)]
pub struct Fighter {
    pub side: Side, pub kind: Kind, pub faction: Faction, pub look: u8,
    pub pos: Vec2, pub vel: Vec2, pub face: f32, pub steps: f32,
    pub arm: Arm, pub armor: Armor, pub health: f32, pub full: f32,
    /// Seconds until the next blow, since the last blow, and since the last wound.
    pub wait: f32, pub swing: f32, pub hurt: f32,
    /// Which way it goes around its enemy.
    drift: f32,
}

impl Fighter {
    pub fn new(side: Side, kind: Kind, faction: Faction, pos: Vec2, arm: Arm, armor: Armor, r: &mut Rng) -> Fighter {
        let full = if kind == Kind::Machine { 70.0 } else { 100.0 };
        Fighter { side, kind, faction, look: 1 + r.below(3) as u8, pos, vel: Vec2::ZERO, face: r.angle(), steps: 0.0, arm, armor, health: full, full, wait: r.range(0.4, 1.4), swing: 9.0, hurt: 9.0, drift: r.range(-1.0, 1.0) }
    }
    fn wound(&mut self, harm: f32) {
        self.health -= harm * (1.0 - self.armor.stops());
        self.hurt = 0.0;
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Shot { pub pos: Vec2, pub vel: Vec2, harm: f32, burst: f32, pub side: Side, left: f32, pub color: [f32; 3] }

/// A flash of light where something hit: place, age, colour, size.
#[derive(Clone, Copy, Debug)]
pub struct Spark { pub pos: Vec2, pub age: f32, pub color: [f32; 3], pub size: f32 }

/// The pilot in a fight.
#[derive(Clone, Copy, Debug)]
pub struct Hero { pub wait: f32, pub swing: f32, pub hurt: f32, pub power: f32 }

impl Default for Hero {
    fn default() -> Self {
        Hero { wait: 0.0, swing: 9.0, hurt: 9.0, power: 1.0 }
    }
}

#[derive(Clone, Default, Debug)]
pub struct Fray { pub fighters: Vec<Fighter>, pub shots: Vec<Shot>, pub sparks: Vec<Spark>, pub hero: Hero, pub downed: u32 }

impl Fray {
    pub fn foes(&self) -> usize {
        self.fighters.iter().filter(|f| f.side == Side::Foe).count()
    }
    pub fn nearest_foe(&self, p: Vec2, reach: f32) -> Option<usize> {
        (0..self.fighters.len()).filter(|i| self.fighters[*i].side == Side::Foe && self.fighters[*i].pos.distance(p) < reach).min_by(|a, b| self.fighters[*a].pos.distance(p).total_cmp(&self.fighters[*b].pos.distance(p)))
    }
    fn spark(&mut self, pos: Vec2, color: [f32; 3], size: f32) {
        self.sparks.push(Spark { pos, age: 0.0, color, size });
    }

    /// The pilot strikes or fires at the nearest enemy, or straight ahead. Returns the direction of the blow.
    pub fn attack(&mut self, field: &impl Field, pos: Vec2, face: f32, arm: Arm, r: &mut Rng) -> Option<f32> {
        if self.hero.wait > 0.0 {
            return None;
        }
        let seen = (0..self.fighters.len()).filter(|i| { let f = &self.fighters[*i]; f.side == Side::Foe && f.pos.distance(pos) < arm.reach() * 1.15 && field.clear(pos, f.pos) }).min_by(|a, b| self.fighters[*a].pos.distance(pos).total_cmp(&self.fighters[*b].pos.distance(pos)));
        let way = seen.map_or(face, |i| (self.fighters[i].pos - pos).to_angle());
        if arm.is_blade() {
            self.blow(pos, way, arm, Side::Friend, None);
        } else {
            if self.hero.power < arm.cost() {
                return None;
            }
            self.hero.power -= arm.cost();
            self.fire(pos, way + r.range(-0.03, 0.03), arm, Side::Friend, 1.0);
        }
        (self.hero.wait, self.hero.swing) = (arm.pause(), 0.0);
        Some(way)
    }
    fn fire(&mut self, pos: Vec2, way: f32, arm: Arm, side: Side, strength: f32) {
        let d = Vec2::from_angle(way);
        let color = if side == Side::Foe { [1.0, 0.36, 0.26] } else { arm.color() };
        self.shots.push(Shot { pos: pos + d * 0.75, vel: d * arm.pace(), harm: arm.harm() * strength, burst: arm.burst(), side, left: arm.reach() * 1.25 / arm.pace(), color });
    }
    /// A shot by somebody who is not a `Fighter`, such as the crew at their posts.
    pub fn shoot(&mut self, pos: Vec2, way: f32, arm: Arm, strength: f32) {
        self.fire(pos, way, arm, Side::Friend, strength);
    }
    /// A blade hits everybody in front of it. Returns the damage to the pilot.
    fn blow(&mut self, pos: Vec2, way: f32, arm: Arm, side: Side, hero: Option<Vec2>) -> f32 {
        let hit = |p: Vec2| p.distance(pos) < arm.reach() && (p.distance(pos) < 0.7 || wrap((p - pos).to_angle() - way).abs() < 1.15);
        let mut struck = vec![];
        for f in self.fighters.iter_mut().filter(|f| f.side != side && hit(f.pos)) {
            f.wound(arm.harm());
            f.vel += Vec2::from_angle(way) * 3.0;
            struck.push(f.pos);
        }
        for p in struck {
            self.spark(p, arm.color(), 1.0);
        }
        if let Some(p) = hero.filter(|p| hit(*p)) {
            self.spark(p, [1.0, 0.4, 0.3], 1.0);
            return arm.harm();
        }
        0.0
    }

    /// Moves everybody and every shot. `guard` is the blade of the pilot while it swings. Returns the damage to the pilot.
    pub fn step(&mut self, field: &impl Field, hero: Vec2, facing: f32, arm: Arm, r: &mut Rng, dt: f32) -> f32 {
        let mut harm = 0.0;
        self.hero.wait -= dt;
        self.hero.swing += dt;
        self.hero.hurt += dt;
        self.hero.power = (self.hero.power + 0.30 * dt).min(1.0);
        self.sparks.retain_mut(|s| { s.age += dt; s.age < 0.5 });

        for i in 0..self.fighters.len() {
            let me = self.fighters[i].clone();
            // Enemies of a raider: the pilot and everybody on that side
            let mut goal = (me.side == Side::Foe).then_some((hero, usize::MAX));
            for (j, o) in self.fighters.iter().enumerate().filter(|o| o.1.side != me.side) {
                if goal.is_none_or(|g| o.pos.distance(me.pos) < g.0.distance(me.pos)) {
                    goal = Some((o.pos, j));
                }
            }
            let (mut want, mut way, mut strike) = (Vec2::ZERO, me.face, false);
            let pace = if me.kind == Kind::Machine { 2.4 } else { 2.9 } * me.armor.speed();
            match goal.filter(|g| me.side == Side::Foe || g.0.distance(me.pos) < 16.0) {
                Some((p, _)) => {
                    let d = p - me.pos;
                    let far = d.length();
                    let sees = far < me.arm.reach() * 1.1 && field.clear(me.pos, p);
                    way = d.to_angle();
                    let near = if me.arm.is_blade() { me.arm.reach() * 0.62 } else { me.arm.reach() * 0.45 };
                    want = if !sees || far > near {
                        let next = field.toward(me.pos, p);
                        if !sees { way = (next - me.pos).to_angle(); }
                        (next - me.pos).normalize_or_zero()
                    } else if !me.arm.is_blade() {
                        // Gunners circle and keep their distance
                        d.normalize_or_zero().perp() * me.drift.signum() * 0.55 - d.normalize_or_zero() * if far < near * 0.5 { 0.8 } else { 0.0 }
                    } else {
                        Vec2::ZERO
                    } * pace;
                    strike = sees && me.wait <= 0.0 && (!me.arm.is_blade() || far < me.arm.reach() * 0.85);
                }
                // Friends stay close to the pilot
                None if hero.distance(me.pos) > 3.2 => {
                    let next = field.toward(me.pos, hero);
                    want = (next - me.pos).normalize_or_zero() * (pace * 1.5).min(hero.distance(me.pos));
                    way = want.to_angle();
                }
                None => {}
            }
            // Nobody stands on somebody else
            for o in self.fighters.iter().enumerate().filter(|o| o.0 != i).map(|o| o.1.pos).chain([hero]) {
                let d = me.pos - o;
                if d.length() < 0.9 {
                    want += d.normalize_or(vec2(1.0, 0.0)) * 1.6;
                }
            }
            let f = &mut self.fighters[i];
            f.wait -= dt;
            f.swing += dt;
            f.hurt += dt;
            f.vel += (want - f.vel) * (1.0 - (-dt * 7.0).exp());
            f.face = wrap(f.face + wrap(way - f.face) * (1.0 - (-dt * 8.0).exp()));
            let go = f.vel * dt;
            for d in [vec2(go.x, 0.0), vec2(0.0, go.y)] {
                if field.free(f.pos + d) {
                    f.pos += d;
                    f.steps += d.length();
                } else if r.chance(dt * 2.0) {
                    f.drift = -f.drift;
                }
            }
            if strike {
                // Raiders are no marksmen: they pause longer than the weapon needs
                f.wait = f.arm.pause() * r.range(1.6, 3.4) + 0.15;
                f.swing = 0.0;
                let (pos, arm, side) = (f.pos, f.arm, f.side);
                if arm.is_blade() {
                    harm += self.blow(pos, way, arm, side, (side == Side::Foe).then_some(hero));
                } else {
                    self.fire(pos, way + r.range(-0.13, 0.13), arm, side, if side == Side::Foe { 0.62 } else { 0.8 });
                }
            }
        }

        let mut k = 0;
        while k < self.shots.len() {
            let mut s = self.shots[k];
            s.left -= dt;
            let from = s.pos;
            s.pos += s.vel * dt;
            let mut gone = s.left <= 0.0 || !field.open(s.pos);
            let mut hit = gone && s.left > 0.0;
            // The nearest point of its path, because a shot covers half a metre in one frame
            let close = |p: Vec2| { let d = s.pos - from; let t = ((p - from).dot(d) / d.length_squared().max(1e-6)).clamp(0.0, 1.0); (from + d * t).distance(p) };
            if s.side == Side::Foe && close(hero) < 0.46 {
                let turned = arm == Arm::Saber && self.hero.swing < 0.42 && wrap((-s.vel).to_angle() - facing).abs() < 1.5;
                if turned {
                    // Back to where it came from
                    (s.side, s.vel, s.left, s.color) = (Side::Friend, -s.vel, 0.8, arm.color());
                    s.pos = from;
                    self.spark(hero + Vec2::from_angle(facing) * 0.6, arm.color(), 1.3);
                    self.shots[k] = s;
                    k += 1;
                    continue;
                }
                harm += s.harm;
                (gone, hit) = (true, true);
            }
            if !gone {
                if let Some(f) = self.fighters.iter_mut().find(|f| f.side != s.side && close(f.pos) < 0.5) {
                    f.wound(s.harm);
                    (gone, hit) = (true, true);
                }
            }
            if hit && s.burst > 0.0 {
                for f in self.fighters.iter_mut().filter(|f| f.side != s.side && f.pos.distance(s.pos) < s.burst) {
                    f.wound(s.harm * 0.5);
                }
                if s.side == Side::Foe && hero.distance(s.pos) < s.burst {
                    harm += s.harm * 0.4;
                }
            }
            if hit {
                self.spark(s.pos, s.color, if s.burst > 0.0 { 3.4 } else { 0.9 });
            }
            if gone {
                self.shots.swap_remove(k);
            } else {
                self.shots[k] = s;
                k += 1;
            }
        }
        let mut lost = vec![];
        self.fighters.retain(|f| { if f.health <= 0.0 { lost.push((f.pos, f.side)); } f.health > 0.0 });
        for (p, side) in lost {
            self.downed += u32::from(side == Side::Foe);
            self.spark(p, [1.0, 0.6, 0.3], 2.4);
        }
        if harm > 0.0 {
            self.hero.hurt = 0.0;
        }
        harm
    }
}

/// Weapons that raiders bring along, better ones where the law is far away.
pub fn raider(pos: Vec2, faction: Faction, danger: u8, r: &mut Rng) -> Fighter {
    let arm = match r.below(6 + danger as usize) { 0 | 1 => Arm::Sword, 2..=4 => Arm::Pistol, 5 | 6 => Arm::Rifle, 7 => Arm::Saber, _ => Arm::Caster };
    let armor = Armor::ALL[(r.below(2) + r.below(1 + danger as usize)).min(2)];
    Fighter::new(Side::Foe, Kind::Raider, faction, pos, arm, armor, r)
}
