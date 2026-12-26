//! Everything with weapons: shots, damage, computer pilots, and the ships that fly around the player.

use crate::fit;
use crate::galaxy::Body;
use crate::game::{hostile, Event, Game, Mode, Target};
use crate::kinds::{Faction, Hull};
use crate::physics;
use crate::ship::{wrap, Ctrl, Ship, Team};
use macroquad::math::{dvec2, DVec2, Vec2};

/// No more shots than this at a time, whatever fleets meet.
const BOLTS: usize = 500;
/// Ships farther away than this are forgotten.
const FAR: f64 = 130_000.0;

#[derive(Clone, Debug)]
pub struct Bolt {
    pub pos: DVec2, pub vel: Vec2, pub life: f32, pub owner: u32, pub team: Team, pub damage: f32, pub kind: fit::Kind,
    /// Length of the ship that fired it, for its size on the screen.
    pub from: f32,
    /// Ship that a missile follows.
    pub home: Option<u32>,
}

/// How well each weapon works on shields and on hulls.
fn bite(k: fit::Kind) -> (f32, f32) {
    match k { fit::Kind::Beam => (1.25, 0.8), fit::Kind::Cannon => (0.8, 1.2), fit::Kind::Railgun => (0.7, 1.5), fit::Kind::Missile => (0.8, 1.25), _ => (1.1, 1.1) }
}

/// Where to shoot from `a` so that something with this speed meets the moving `b`.
pub fn aim_at(a: &Ship, b: &Ship, speed: f32) -> f32 {
    let d = (b.pos - a.pos).as_vec2();
    let d = d + (b.vel - a.vel) * (d.length() / speed).min(8.0);
    d.y.atan2(d.x)
}

/// Large ships carry turrets that turn on their own.
pub fn has_turrets(h: Hull) -> bool {
    h >= Hull::Freighter
}

impl Game {
    // --- Who is around ---

    fn faction_here(&mut self) -> Faction {
        // Mostly the owners of the system, sometimes guests
        if self.rng.chance(0.7) { self.galaxy.stars[self.here].owner } else { Faction::ALL[self.rng.below(3)] }
    }
    fn fleet(&mut self, team: Team) -> Hull {
        use Hull::*;
        let danger = self.galaxy.stars[self.here].danger as usize;
        // Opponents grow with the ship of the player, but never far beyond it
        let mine = self.me().class();
        match team {
            Team::Trader => self.rng.pick(&[Sloop, Sloop, Freighter, Freighter, Freighter, Drone, Frigate]),
            Team::Police => if mine >= Destroyer { self.rng.pick(&[Frigate, Destroyer, Cruiser]) } else { self.rng.pick(&[Fighter, Fighter, Fighter, Frigate]) },
            Team::Alien => if mine >= Frigate { self.rng.pick(&[Frigate, Destroyer, Cruiser]) } else { self.rng.pick(&[Drone, Fighter]) },
            _ => {
                let top = (mine as usize).max(1) + usize::from(danger > 1 && self.rng.chance(0.3));
                let at = top.saturating_sub(self.rng.below(3)).clamp(1, 7);
                // Nobody robs people with a slow hauler
                if at == 3 { Sloop } else { Hull::ALL[at] }
            }
        }
    }
    /// Places another ship around a point, between 0.7 and 1.2 times `r` away.
    pub fn spawn(&mut self, hull: Hull, team: Team, around: DVec2, r: f64) -> u32 {
        let a = self.rng.angle();
        let pos = around + dvec2(a.cos() as f64, a.sin() as f64) * r * self.rng.range(0.7, 1.2) as f64;
        let faction = if team == Team::Alien { Faction::Synthetic } else { self.faction_here() };
        let danger = self.galaxy.stars[self.here].danger;
        let mut fit = fit::wild(hull, faction, if team == Team::Police { 2 } else { danger }, &mut self.rng);
        if team == Team::Alien {
            fit.slots.iter_mut().flatten().filter(|m| m.kind.is_weapon() || m.kind == fit::Kind::Shield).for_each(|m| m.grade = crate::kinds::Grade::U);
        }
        let (id, face) = (self.id(), self.rng.angle());
        let mut s = Ship::new(id, fit, team, pos, face);
        s.name = self.stranger(&s);
        s.ai.goal = around;
        s.ai.room = (r * 0.8) as f32;
        self.ships.push(s);
        id
    }
    pub fn spawn_kind(&mut self, team: Team, around: DVec2, r: f64) -> u32 {
        let hull = self.fleet(team);
        self.spawn(hull, team, around, r)
    }
    /// Fills the space around the player as the place deserves.
    pub fn populate(&mut self) {
        self.ships.truncate(1);
        self.bolts.clear();
        self.drift.clear();
        if self.deep() {
            return;
        }
        let danger = self.galaxy.stars[self.here].danger as f32;
        if let Some(i) = self.anchor.port {
            let b = &self.sys.bodies[i];
            let (at, r) = (b.pos, b.radius);
            for _ in 0..2 + self.rng.below(3) {
                self.spawn_kind(Team::Trader, at, r * 2.4);
            }
            for _ in 0..1 + self.rng.below(2) {
                self.spawn_kind(Team::Police, at, r * 1.7);
            }
            if self.rng.chance(danger * 0.12) {
                self.spawn_kind(Team::Pirate, at, r * 3.0);
            }
        } else if self.rng.chance(0.05 + danger * 0.12) {
            let at = self.me().pos;
            for _ in 0..1 + self.rng.below(1 + danger as usize) {
                self.spawn_kind(Team::Pirate, at, 3500.0);
            }
        } else if self.rng.chance(if self.galaxy.stars[self.here].class.is_compact() { 0.16 } else { 0.012 }) {
            let at = self.me().pos;
            self.spawn_kind(Team::Alien, at, 5000.0);
        } else if self.rng.chance(0.09) {
            self.derelict();
        }
        self.errands();
    }
    /// Traffic comes and goes while the player is near a station.
    pub(crate) fn traffic(&mut self, dt: f32) {
        self.visitors -= dt;
        let here = self.me().pos;
        self.ships.retain({ let me = self.ships[0].id; move |s| s.id == me || s.pos.distance(here) < FAR });
        if self.visitors > 0.0 {
            return;
        }
        self.visitors = self.rng.range(35.0, 90.0);
        let Some(i) = self.anchor.port else { return };
        let b: &Body = &self.sys.bodies[i];
        let (at, r) = (b.pos, b.radius);
        if self.ships.len() > 7 {
            // The oldest peaceful ship leaves on its own drive
            if let Some(k) = self.ships.iter().skip(1).position(|s| matches!(s.team, Team::Trader | Team::Police) && self.target != Some(Target::Ship(s.id))) {
                let s = self.ships.remove(k + 1);
                self.events.push(Event::Boost(s.pos));
            }
        }
        let team = if self.rng.chance(0.2) { Team::Police } else { Team::Trader };
        let id = self.spawn_kind(team, at, r * 3.2);
        if let Some(p) = self.ships.iter().find(|s| s.id == id).map(|s| s.pos) {
            self.events.push(Event::Boost(p));
        }
    }

    // --- Fighting ---

    pub(crate) fn shoot(&mut self, i: usize) {
        if self.bolts.len() > BOLTS {
            return;
        }
        let lock = if i == 0 && !self.bench { if let Some(Target::Ship(id)) = self.target { Some(id) } else { None } } else { self.ships[i].ai.target };
        let foe = lock.and_then(|id| self.ships.iter().find(|s| s.id == id)).cloned();
        // Computer pilots never aim perfectly, least of all the pirates of calm regions
        let sway = if i == 0 && !self.bench { 0.0 } else {
            let id = self.ships[i].id as f64;
            (0.030 - 0.004 * self.galaxy.stars[self.here].danger as f32) * ((self.time * 1.9 + id * 2.4).sin() + 0.5 * (self.time * 5.3 + id).sin()) as f32
        };
        let s = &mut self.ships[i];
        let spec = s.spec().clone();
        let (dir, side) = (s.dir(), s.dir().perp());
        let turrets = has_turrets(s.class());
        let mut fired = false;
        let n = spec.guns.len();
        for (k, g) in spec.guns.iter().enumerate() {
            if s.reload[k] > 0.0 || s.weapon < g.energy {
                continue;
            }
            // Turrets sit along the hull; small ships carry their guns side by side
            let t = if n > 1 { k as f32 / (n - 1) as f32 * 2.0 - 1.0 } else { 0.0 };
            let at = s.pos + if turrets { dir * t * spec.length * 0.34 + side * if k % 2 == 0 { 0.05 } else { -0.05 } * spec.length } else { dir * spec.length * 0.3 + side * t * spec.length * 0.28 }.as_dvec2();
            let lead = foe.as_ref().map(|f| (aim_at(s, f, g.speed), f.pos.distance(s.pos) as f32));
            let angle = sway * if turrets { 0.4 } else { 1.0 } + match lead {
                Some((a, far)) if turrets => if far < g.speed * g.life * 1.1 { a } else { continue },
                // Guns of small ships swing a little towards the locked target
                Some((a, _)) if wrap(a - s.angle).abs() < 0.22 || g.kind == fit::Kind::Missile => a,
                _ => s.angle,
            };
            s.reload[k] = g.reload;
            s.weapon -= g.energy;
            s.heat += g.heat;
            fired = true;
            let push = Vec2::from_angle(angle) * g.speed;
            self.bolts.push(Bolt { pos: at, vel: s.vel + push, life: g.life, owner: s.id, team: s.team, damage: g.damage, kind: g.kind, from: spec.length, home: foe.as_ref().filter(|_| g.kind == fit::Kind::Missile).map(|f| f.id) });
        }
        if fired {
            self.events.push(Event::Shot(s.pos));
        }
    }

    pub(crate) fn fly_bolts(&mut self, dt: f32) {
        let wanted = self.bounty > 0;
        let dead = matches!(self.mode, Mode::Dead(_));
        for b in &mut self.bolts {
            b.life -= dt;
            if let Some(t) = b.home.and_then(|id| self.ships.iter().find(|s| s.id == id)) {
                // Missiles keep pushing towards where the target will be
                let d = (t.pos - b.pos).as_vec2();
                let speed = b.vel.length().max(200.0) + 260.0 * dt;
                let want = (d + (t.vel - b.vel) * 0.25 * (d.length() / speed).min(2.0)).normalize_or_zero();
                let now = b.vel.normalize_or_zero();
                b.vel = Vec2::from_angle(now.to_angle() + wrap(want.to_angle() - now.to_angle()).clamp(-2.6 * dt, 2.6 * dt)) * speed.min(1500.0);
            }
            let step = b.vel * dt;
            b.pos += step.as_dvec2();
            for (i, s) in self.ships.iter_mut().enumerate() {
                if s.id == b.owner || (dead && i == 0) {
                    continue;
                }
                // Closest point of its path during this step
                let d = (s.pos - b.pos).as_vec2();
                let along = (-d.dot(step) / step.length_squared().max(1e-6)).clamp(0.0, 1.0);
                // Shells of the player burst close to a target as well; a small fighter would be too hard to hit on a phone
                let near = if b.team == Team::Player { 6.0 } else { b.from * 0.02 };
                if (d + step * along).length_squared() > (s.spec().radius + near).powi(2) {
                    continue;
                }
                // Friends do not hurt each other; shots of the player hit anybody
                if b.team != Team::Player && !hostile(b.team, s.team, wanted) {
                    continue;
                }
                let shield = s.hit(b.damage, bite(b.kind));
                s.marked |= b.team == Team::Player;
                if b.team == Team::Player {
                    s.ai.truce = 0.0;
                }
                if b.kind == fit::Kind::Plasma && !shield {
                    s.heat += 4.0;
                }
                if b.team == Team::Player && matches!(s.team, Team::Trader | Team::Police) {
                    self.bounty += 40;
                }
                let size = (b.from / 36.0).clamp(0.6, 12.0);
                self.events.push(Event::Hit { pos: b.pos, shield, size });
                b.life = 0.0;
                // Whoever is attacked fights back
                s.ai.target = Some(b.owner);
                break;
            }
        }
        self.bolts.retain(|b| b.life > 0.0);
    }

    /// Takes destroyed ships away and pays for them.
    pub(crate) fn bury(&mut self) {
        if self.bench {
            for i in 0..self.ships.len() {
                if self.ships[i].hull <= 0.0 {
                    let (pos, vel, red) = (self.ships[i].pos, self.ships[i].vel, self.ships[i].team == Team::Red);
                    self.events.push(Event::Boom { pos, vel, size: self.ships[i].spec().length / 36.0 });
                    let at = self.anchor.pos;
                    self.ships[i] = self.bench_ship(red, at);
                }
            }
            return;
        }
        let gone: Vec<Ship> = self.ships[1..].iter().filter(|s| s.hull <= 0.0).cloned().collect();
        for s in &gone {
            self.events.push(Event::Boom { pos: s.pos, vel: s.vel, size: s.spec().length / 36.0 });
            if self.target == Some(Target::Ship(s.id)) {
                self.target = None;
            }
            if s.marked {
                self.victory(s);
            } else {
                self.mourn(s);
            }
        }
        if !gone.is_empty() {
            let me = self.ships[0].id;
            self.ships.retain(|s| s.id == me || s.hull > 0.0);
        }
        if self.ships[0].hull <= 0.0 && !matches!(self.mode, Mode::Dead(_)) {
            self.die();
        }
    }

    /// Locks the next enemy, or any ship when there are no enemies.
    pub fn next_target(&mut self) {
        let (p, wanted) = (self.me().pos, self.bounty > 0);
        let reach = self.me().spec().radar as f64;
        let mut v: Vec<(bool, f64, u32)> = self.ships[1..].iter().filter(|s| s.pos.distance(p) < reach)
            .map(|s| (!hostile(Team::Player, s.team, wanted), s.pos.distance(p), s.id)).collect();
        if v.iter().any(|t| !t.0) {
            v.retain(|t| !t.0);
        }
        v.sort_by(|a, b| a.1.total_cmp(&b.1));
        let now = v.iter().position(|t| self.target == Some(Target::Ship(t.2)));
        match v.get(now.map_or(0, |i| (i + 1) % v.len())) {
            Some(t) => self.target = Some(Target::Ship(t.2)),
            None => self.say("No ships nearby"),
        }
    }

    // --- Computer pilots ---

    pub(crate) fn think(&mut self, i: usize, dt: f32) -> Ctrl {
        let wanted = self.bounty > 0;
        let me = &self.ships[i];
        let mut ai = me.ai;
        if ai.adrift {
            return Ctrl::default();
        }
        if ai.escort {
            ai.goal = self.ships[0].pos;
        }
        let s = me.spec();
        let reach = s.guns.iter().map(|g| g.speed * g.life).fold(300.0, f32::max);
        ai.think -= dt;
        ai.evade -= dt;
        if ai.think <= 0.0 {
            // Not every ship thinks during the same picture
            ai.think = 0.4 + (me.id % 7) as f32 * 0.05;
            let dead = matches!(self.mode, Mode::Dead(_));
            let see = (reach * 3.0).max(5000.0) as f64;
            let best = self.ships.iter().enumerate()
                .filter(|(k, o)| *k != i && !(dead && *k == 0) && !(*k == 0 && ai.truce > 0.0) && hostile(me.team, o.team, wanted))
                .map(|(_, o)| (o.pos.distance_squared(me.pos), o.id))
                .filter(|(d, _)| *d < see * see)
                .min_by(|a, b| a.0.total_cmp(&b.0));
            ai.target = best.map(|b| b.1);
        }
        let foe = ai.target.and_then(|id| self.ships.iter().find(|o| o.id == id));
        let mut c = Ctrl { throttle: 0.5, ..Ctrl::default() };
        let face = |d: DVec2| Some((d.y as f32).atan2(d.x as f32));
        match foe {
            Some(t) if me.team == Team::Trader && !ai.escort => {
                c.aim = face(me.pos - t.pos);
                c.throttle = 1.0;
                c.boost = me.engine > 90.0;
                // Haulers defend themselves with their turrets
                c.fire = has_turrets(me.class()) && t.pos.distance(me.pos) < reach as f64;
            }
            Some(t) => {
                let d = (t.pos - me.pos).as_vec2();
                let dist = d.length();
                let close = s.radius + t.spec().radius;
                if dist < close * 1.5 + 160.0 && ai.evade <= 0.0 {
                    ai.evade = 1.3 + 2.0 / s.turn;
                    ai.side = -ai.side;
                }
                let speed = s.guns.first().map_or(1000.0, |g| g.speed);
                let a = aim_at(me, t, speed);
                if has_turrets(me.class()) {
                    // Broadside: circle at a good distance and let the turrets work
                    let good = reach * 0.6 + close;
                    c.aim = Some(wrap(d.y.atan2(d.x) + ai.side * if dist > good { 0.35 } else { 1.7 }));
                    c.throttle = if dist > good { 1.0 } else { 0.6 };
                    c.fire = dist < reach && me.heat < 85.0;
                } else if ai.evade > 0.0 {
                    c.aim = Some(wrap(d.y.atan2(d.x) + ai.side * 2.0));
                    c.throttle = 1.0;
                } else {
                    c.aim = Some(a);
                    c.throttle = if dist > reach * 0.45 + close { 1.0 } else { 0.55 };
                    c.boost = dist > reach && me.engine > 95.0;
                    c.fire = dist < reach * 0.8 + close && wrap(a - me.angle).abs() < 0.14 + close / dist.max(1.0) && me.heat < 80.0;
                }
            }
            None => {
                // On patrol around the place it came from
                let d = ai.goal - me.pos;
                let round = if d.length() as f32 > ai.room.max(700.0) { 0.35 } else { 1.65 };
                c.aim = face(d).map(|a| wrap(a + ai.side * round));
                c.throttle = 0.4;
            }
        }
        self.ships[i].ai = ai;
        c
    }

    /// Whether a mass so great is near that no computer can hold the ship still.
    pub fn deep(&self) -> bool {
        let b = &self.sys.bodies[self.anchor.host];
        self.anchor.port.is_none() && (b.gm / self.anchor.pos.distance(b.pos).max(b.radius).powi(3)).sqrt() > 0.03
    }
    /// Tidal pull on the ship of the player from one body.
    pub(crate) fn tide_of(&self, b: &Body) -> f64 {
        physics::tide(b, self.me().pos.distance(b.pos), self.me().spec().length as f64)
    }
}
