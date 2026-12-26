//! A ship and the way it flies. Players and computer pilots use exactly the same rules.

pub use crate::fit::{Fit, Gun, Spec};
use crate::kinds::{Faction, Hull};
use macroquad::math::{DVec2, Vec2};
use std::f32::consts::{PI, TAU};
use std::rc::Rc;

/// The shortest difference between two angles, from -PI to PI.
pub fn wrap(a: f32) -> f32 {
    (a + PI).rem_euclid(TAU) - PI
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Team { Player, Trader, Police, Pirate, Alien, Red, Blue }

#[derive(Clone, Copy, Default, Debug)]
pub struct Ctrl {
    /// The heading to turn to. When empty, `turn` is used.
    pub aim: Option<f32>,
    pub turn: f32,
    /// -0.3 to 1.0.
    pub throttle: f32,
    pub fire: bool,
    pub boost: bool,
}

#[derive(Clone, Debug)]
pub struct Ship {
    pub id: u32,
    pub fit: Fit,
    /// Worked out from `fit` once.
    spec: Rc<Spec>,
    pub team: Team,
    /// Who sits in the chair, for the radio and for the target display.
    pub name: String,
    pub pos: DVec2,
    pub vel: Vec2,
    pub angle: f32,
    pub spin: f32,
    pub hull: f32,
    pub shield: f32,
    /// Seconds since the last hit.
    pub quiet: f32,
    pub heat: f32,
    /// Energy for weapons and engines, 0 to 100.
    pub weapon: f32,
    pub engine: f32,
    pub boosting: f32,
    /// Seconds until each weapon can fire again.
    pub reload: Vec<f32>,
    /// Visible flame of the main engine, 1.0 at full thrust.
    pub thrust: f32,
    /// Tonnes of fuel and cargo on board.
    pub load: f32,
    /// Share of the thrust that all engines used in the last step; decides how much fuel is burnt.
    pub burn: f32,
    /// Empty tank: only the cold gas thrusters still work.
    pub dry: bool,
    /// The velocity that the autopilot aims for, in place of the throttle.
    pub hold: Option<Vec2>,
    /// How brightly the air around the ship glows, 0 to 1.
    pub plasma: f32,
    pub assist: bool,
    /// Power split between shield, engines and weapons. The sum is always 6.
    pub pips: [u8; 3],
    /// The player has shot at it: decides between a reward and a fine.
    pub marked: bool,
    pub ai: Ai,
}

#[derive(Clone, Copy, Default, Debug)]
pub struct Ai { pub target: Option<u32>, pub think: f32, pub evade: f32, pub side: f32, pub goal: DVec2, pub room: f32,
    /// Seconds during which the ship leaves the player alone.
    pub truce: f32,
    /// Whether it has already called the player, flies along with them, or drifts without power.
    pub called: bool, pub escort: bool, pub adrift: bool }

impl Ship {
    pub fn new(id: u32, fit: Fit, team: Team, pos: DVec2, angle: f32) -> Ship {
        let s = Rc::new(fit.spec());
        Ship {
            id, team, pos, angle, name: String::new(), vel: Vec2::ZERO, spin: 0.0, hull: s.hull, shield: s.shield, quiet: 9.0, heat: 0.0,
            weapon: 100.0, engine: 100.0, boosting: 0.0, reload: vec![0.0; s.guns.len()], thrust: 0.0, load: s.fuel, burn: 0.0, dry: false, hold: None, plasma: 0.0, assist: true, pips: [2, 2, 2], marked: false,
            ai: Ai { side: if id % 2 == 0 { 1.0 } else { -1.0 }, goal: pos, ..Ai::default() }, fit, spec: s,
        }
    }
    pub fn spec(&self) -> &Spec {
        &self.spec
    }
    pub fn class(&self) -> Hull {
        self.fit.hull
    }
    pub fn faction(&self) -> Faction {
        self.fit.faction
    }
    /// What a good crew gets out of the ship.
    pub fn improve(&mut self, b: &crate::people::Bonus) {
        let worn = (self.hull / self.spec.hull, self.shield / self.spec.shield.max(1.0));
        let mut s = self.fit.spec();
        s.accel *= 1.0 + b.thrust;
        s.speed *= 1.0 + b.thrust * 0.5;
        s.turn *= 1.0 + b.turn;
        s.shield *= 1.0 + b.shield;
        s.range *= 1.0 + b.jump;
        s.mend *= 1.0 + b.repair;
        s.scan *= 1.0 + b.scan;
        for g in &mut s.guns {
            g.damage *= 1.0 + b.damage;
            g.reload /= 1.0 + b.reload;
        }
        self.hull = s.hull * worn.0.clamp(0.0, 1.0);
        self.shield = s.shield * worn.1.clamp(0.0, 1.0);
        self.spec = Rc::new(s);
    }
    /// Puts other modules in. Damage stays, as a share of the new strength.
    pub fn refit(&mut self, fit: Fit) {
        let worn = self.hull / self.spec.hull;
        self.spec = Rc::new(fit.spec());
        self.fit = fit;
        self.hull = self.spec.hull * worn.clamp(0.01, 1.0);
        self.shield = self.shield.min(self.spec.shield);
        self.reload = vec![0.0; self.spec.guns.len()];
    }
    pub fn dir(&self) -> Vec2 {
        Vec2::from_angle(self.angle)
    }
    /// Tonnes.
    pub fn mass(&self) -> f32 {
        self.spec().mass + self.load
    }
    /// Acceleration of the main engine right now: force over mass, F = ma.
    pub fn accel(&self) -> f32 {
        let s = &self.spec;
        s.accel * (s.mass + s.fuel) / self.mass() * if self.dry { 0.2 } else { 1.0 }
    }
    pub fn top_speed(&self) -> f32 {
        self.spec().speed * (0.88 + 0.06 * self.pips[1] as f32)
    }
    /// 1.0 in the middle of the speed range, down to 0.55 when standing still or too fast.
    pub fn agility(&self) -> f32 {
        let s = self.vel.length() / self.top_speed();
        1.0 - 0.45 * ((s - 0.5).abs() * 2.0).min(1.0)
    }

    /// Moves one point of power to `to`, taken from the others in turn.
    pub fn shift_power(&mut self, to: usize) {
        if self.pips[to] >= 4 {
            return;
        }
        let from = (0..3).filter(|i| *i != to).max_by_key(|i| self.pips[*i]).unwrap_or(0);
        if self.pips[from] > 0 {
            self.pips[from] -= 1;
            self.pips[to] += 1;
        }
    }

    pub fn steer(&mut self, c: &Ctrl, limit: f32, dt: f32) {
        let want = match c.aim {
            Some(a) => (wrap(a - self.angle) * 6.0).clamp(-limit, limit),
            None => c.turn.clamp(-1.0, 1.0) * limit,
        };
        self.spin += (want - self.spin) * (1.0 - (-dt * 10.0).exp());
        self.angle = wrap(self.angle + self.spin * dt);
    }

    /// Normal flight after Newton: engines accelerate, `gravity` pulls as well, and without thrust the
    /// velocity does not change. Returns `true` when the boost has just been lit.
    pub fn fly(&mut self, c: &Ctrl, gravity: Vec2, dt: f32) -> bool {
        let s = self.spec.clone();
        // A heavily loaded ship turns more slowly
        let nimble = ((s.mass + s.fuel) / self.mass()).sqrt().min(1.1);
        self.steer(c, s.turn * self.agility() * nimble, dt);
        let boosted = c.boost && self.boosting <= 0.0 && self.engine >= 45.0;
        if boosted {
            self.engine -= 45.0;
            self.boosting = 1.4 * (1.0 + 0.25 * self.fit.hull as usize as f32);
            self.heat += 6.0;
        }
        self.boosting = (self.boosting - dt).max(0.0);
        let on = self.boosting > 0.0;
        let top = if on { s.boost } else { self.top_speed() };
        let throttle = if on { 1.0 } else { c.throttle.clamp(-0.3, 1.0) };
        let (full, boost) = (self.accel(), if on { 2.4 } else { 1.0 });
        // The main engine only pushes forward; the small thrusters work in every direction with 60% of its force
        let (main, side) = (full * boost, full * 0.6);
        let dir = self.dir();
        let push = if self.assist || self.hold.is_some() {
            // Flight assist aims for the requested velocity and fights gravity, as far as the engines can
            let want = self.hold.unwrap_or(dir * throttle * top);
            let need = (want - self.vel) / dt - gravity;
            let (ahead, across) = (need.dot(dir), need.perp_dot(dir));
            dir * ahead.clamp(-side, main) - dir.perp() * across.clamp(-side, side)
        } else {
            // Without assist: pure Newton, no speed limit
            dir * throttle * main
        };
        self.burn = push.length() / full.max(1.0);
        let glow = (push.dot(dir) / full.max(1.0)).max(0.0).min(1.6);
        self.thrust += (glow - self.thrust) * (1.0 - (-dt * 14.0).exp());
        // Velocity first, then position: this keeps the energy of an orbit
        self.vel += (push + gravity) * dt;
        self.pos += self.vel.as_dvec2() * dt as f64;
        self.recharge(dt);
        boosted
    }

    pub fn recharge(&mut self, dt: f32) {
        let s = &self.spec;
        let [sys, eng, wep] = self.pips.map(f32::from);
        self.quiet += dt;
        if self.quiet > 4.0 {
            self.shield = (self.shield + s.shield * s.shield_rate * (0.5 + 0.7 * sys) * dt).min(s.shield);
        }
        if self.quiet > 8.0 {
            self.hull = (self.hull + s.hull * s.mend * dt).min(s.hull.max(self.hull));
        }
        self.engine = (self.engine + (4.0 + 6.0 * eng) * s.charge * dt).min(100.0);
        self.weapon = (self.weapon + (6.0 + 9.0 * wep) * s.charge * dt).min(100.0);
        self.heat = (self.heat - 9.0 * s.cooling * dt).max(0.0);
        self.reload.iter_mut().for_each(|r| *r = (*r - dt).max(0.0));
    }

    /// Takes damage. `true` when the shield held it. `bite` says how well the weapon works on shields and on hulls.
    pub fn hit(&mut self, damage: f32, bite: (f32, f32)) -> bool {
        self.quiet = 0.0;
        // Power to the shield also makes it hold better
        let d = damage * bite.0 * (1.1 - 0.1 * self.pips[0] as f32);
        if self.shield > 0.0 {
            self.shield = (self.shield - d).max(0.0);
            return true;
        }
        self.hull -= damage * bite.1 * self.spec.armor;
        false
    }
}
