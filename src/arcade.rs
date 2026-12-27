//! Six small games for the screens of the pilot. Rules only, with a size of their own; `device.rs` draws them and passes on
//! what the fingers do.

use crate::rng::Rng;
use macroquad::math::{vec2, Vec2};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind { Merge, Tether, Breaker, Circuit, Touchdown, Swarm }

impl Kind {
    pub const ALL: [Kind; 6] = [Kind::Merge, Kind::Tether, Kind::Breaker, Kind::Circuit, Kind::Touchdown, Kind::Swarm];
    pub fn name(self) -> &'static str {
        ["Merge", "Tether", "Breaker", "Circuit", "Touchdown", "Swarm"][self as usize]
    }
    pub fn key(self) -> &'static str {
        ["merge", "tether", "breaker", "circuit", "touchdown", "swarm"][self as usize]
    }
    pub fn about(self) -> &'static str {
        [
            "Swipe. Equal elements fuse into the next one, all the way to iron and beyond.",
            "Swipe to steer the tug. Collect containers, but do not bite the tow line.",
            "Slide the paddle and break the asteroids. Nothing may fall past you.",
            "Every tap flips a relay and its neighbours. Switch them all off.",
            "Hold left, middle or right to fire the engines. Touch down slowly and upright.",
            "Slide to move, the gun fires by itself. Do not let the drones land.",
        ][self as usize]
    }
    /// The big games need the ship's computer.
    pub fn needs_computer(self) -> bool {
        matches!(self, Kind::Touchdown | Kind::Swarm)
    }
}

/// What the player does in a moment: a swipe or arrow key, a finger on the field (0 to 1 each way), and a tap.
#[derive(Clone, Copy, Default, Debug)]
pub struct Hand { pub swipe: Option<Vec2>, pub at: Option<Vec2>, pub tap: Option<Vec2> }

/// Field of the games with free movement; x and y from 0 to these.
pub const FIELD: Vec2 = vec2(100.0, 100.0);
pub const GRID: i32 = 16;

#[derive(Clone, Debug, PartialEq)]
pub struct Rock { pub pos: Vec2, pub hits: u8 }

#[derive(Clone, Debug)]
pub enum Play {
    /// Powers of two as elements, row by row; 0 is empty.
    Merge { cells: [u8; 16], fresh: Option<usize> },
    Tether { body: Vec<(i32, i32)>, way: (i32, i32), next: (i32, i32), food: (i32, i32), wait: f32 },
    Breaker { x: f32, ball: Vec2, vel: Vec2, rocks: Vec<Rock>, lives: u8 },
    Circuit { on: [bool; 25], taps: u32 },
    Touchdown { pos: Vec2, vel: Vec2, turn: f32, fuel: f32, pad: f32, ground: Vec<f32>, thrust: Vec3b, wait: f32 },
    Swarm { x: f32, drones: Vec<Vec2>, way: f32, shots: Vec<Vec2>, bombs: Vec<Vec2>, wait: f32, lives: u8 },
}
/// Which engines burn: left, main, right.
pub type Vec3b = [bool; 3];

#[derive(Clone, Debug)]
pub struct Arcade { pub kind: Kind, pub play: Play, pub score: u32, pub level: u32, pub over: bool, pub age: f32, rng: Rng2 }
#[derive(Clone)]
struct Rng2(Rng);
impl std::fmt::Debug for Rng2 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:x}", self.0 .0)
    }
}

/// The elements that fuse in Merge, by power of two.
pub const ELEMENTS: [&str; 14] = ["", "H", "He", "C", "O", "Ne", "Mg", "Si", "S", "Ar", "Ca", "Fe", "Au", "U"];

impl Arcade {
    pub fn new(kind: Kind, seed: u64) -> Arcade {
        let mut a = Arcade { kind, play: Play::Circuit { on: [false; 25], taps: 0 }, score: 0, level: 1, over: false, age: 0.0, rng: Rng2(Rng(seed)) };
        a.level(1);
        a
    }
    fn level(&mut self, n: u32) {
        self.level = n;
        self.age = 0.0;
        let r = &mut self.rng.0;
        self.play = match self.kind {
            Kind::Merge => {
                let mut cells = [0; 16];
                let a = r.below(16);
                cells[a] = 1;
                cells[(a + 1 + r.below(15)) % 16] = 1;
                Play::Merge { cells, fresh: None }
            }
            Kind::Tether => Play::Tether { body: vec![(8, 8), (7, 8), (6, 8)], way: (1, 0), next: (1, 0), food: (12, 5), wait: 0.4 },
            Kind::Breaker => {
                let rows = (3 + n as usize).min(7);
                let rocks = (0..rows).flat_map(|j| (0..8).map(move |i| (i, j))).filter(|_| r.chance(0.86)).map(|(i, j)| Rock { pos: vec2(6.25 + i as f32 * 12.5, 10.0 + j as f32 * 7.0), hits: 1 + (j == 0) as u8 + (n > 2 && j == 1) as u8 }).collect();
                Play::Breaker { x: 50.0, ball: vec2(50.0, 84.0), vel: vec2(r.range(-18.0, 18.0), -52.0 - n as f32 * 5.0), rocks, lives: 3 }
            }
            Kind::Circuit => {
                // Made by taps, so that it can always be solved
                let mut on = [false; 25];
                while on.iter().all(|x| !x) {
                    for _ in 0..2 + n { flip(&mut on, r.below(25)) }
                }
                Play::Circuit { on, taps: 0 }
            }
            Kind::Touchdown => {
                let pad = r.range(18.0, 82.0);
                let mut h = r.range(76.0, 88.0);
                let mut ground: Vec<f32> = (0..=40).map(|_| { h = (h + r.range(-5.5, 5.5)).clamp(66.0, 95.0); h }).collect();
                let k = (pad / 2.5) as usize;
                let y = ground[k];
                for g in &mut ground[k.saturating_sub(1)..=(k + 2).min(40)] { *g = y }
                Play::Touchdown { pos: vec2(r.range(20.0, 80.0), 8.0), vel: vec2(r.range(-7.0, 7.0), 2.0), turn: 0.0, fuel: 100.0, pad: k as f32 * 2.5 + 1.25, ground, thrust: [false; 3], wait: 0.0 }
            }
            Kind::Swarm => Play::Swarm { x: 50.0, drones: (0..(2 + n as i32).min(5)).flat_map(|j| (0..8).map(move |i| vec2(14.0 + i as f32 * 9.0, 10.0 + j as f32 * 8.0))).collect(), way: 1.0, shots: vec![], bombs: vec![], wait: 0.0, lives: 3 },
        };
    }

    pub fn step(&mut self, hand: &Hand, dt: f32) {
        self.age += dt;
        if self.over {
            return;
        }
        let r = &mut self.rng.0;
        let mut up = None;
        match &mut self.play {
            Play::Merge { cells, fresh } => {
                let Some(way) = hand.swipe else { return };
                if let Some(gain) = slide(cells, way) {
                    self.score += gain;
                    let free: Vec<usize> = (0..16).filter(|i| cells[*i] == 0).collect();
                    if !free.is_empty() {
                        let i = r.pick(&free);
                        cells[i] = 1 + r.chance(0.1) as u8;
                        *fresh = Some(i);
                    }
                    self.age = 0.0;
                    self.over = stuck(cells);
                }
            }
            Play::Tether { body, way, next, food, wait } => {
                if let Some(s) = hand.swipe {
                    let to = if s.x.abs() > s.y.abs() { (s.x.signum() as i32, 0) } else { (0, s.y.signum() as i32) };
                    if to.0 != -way.0 || to.1 != -way.1 { *next = to }
                }
                *wait -= dt;
                if *wait > 0.0 {
                    return;
                }
                *wait += (0.24 - self.score as f32 * 0.0006).max(0.10);
                *way = *next;
                let head = (body[0].0 + way.0, body[0].1 + way.1);
                let eats = head == *food;
                let tail = body.len() - !eats as usize;
                if head.0 < 0 || head.1 < 0 || head.0 >= GRID || head.1 >= GRID || body[..tail].contains(&head) {
                    self.over = true;
                    return;
                }
                body.insert(0, head);
                if eats {
                    self.score += 10;
                    let free: Vec<(i32, i32)> = (0..GRID * GRID).map(|i| (i % GRID, i / GRID)).filter(|c| !body.contains(c)).collect();
                    if free.is_empty() { self.over = true } else { *food = r.pick(&free) }
                } else {
                    body.pop();
                }
            }
            Play::Breaker { x, ball, vel, rocks, lives } => {
                if let Some(at) = hand.at { *x += (at.x * 100.0 - *x).clamp(-220.0 * dt, 220.0 * dt) }
                *x = x.clamp(9.0, 91.0);
                // Small steps, so that the ball does not fly through a rock
                for _ in 0..4 {
                    *ball += *vel * dt * 0.25;
                    if ball.x < 1.5 { (ball.x, vel.x) = (1.5, vel.x.abs()) }
                    if ball.x > 98.5 { (ball.x, vel.x) = (98.5, -vel.x.abs()) }
                    if ball.y < 1.5 { (ball.y, vel.y) = (1.5, vel.y.abs()) }
                    if vel.y > 0.0 && (89.0..93.0).contains(&ball.y) && (ball.x - *x).abs() < 10.0 {
                        let speed = vel.length().min(105.0) * 1.015;
                        *vel = Vec2::from_angle((ball.x - *x) / 10.0 * 1.05 - std::f32::consts::FRAC_PI_2) * speed;
                        ball.y = 89.0;
                    }
                    if let Some(i) = rocks.iter().position(|k| (k.pos.x - ball.x).abs() < 7.0 && (k.pos.y - ball.y).abs() < 4.2) {
                        let gap = (*ball - rocks[i].pos) / vec2(7.0, 4.2);
                        if gap.x.abs() > gap.y.abs() { vel.x = vel.x.abs() * gap.x.signum() } else { vel.y = vel.y.abs() * gap.y.signum() }
                        rocks[i].hits -= 1;
                        self.score += 5;
                        if rocks[i].hits == 0 { rocks.swap_remove(i); }
                    }
                }
                if ball.y > 101.0 {
                    *lives -= 1;
                    self.over = *lives == 0;
                    (*ball, *vel) = (vec2(*x, 84.0), vec2(r.range(-18.0, 18.0), -55.0));
                }
                if rocks.is_empty() { up = Some(50) }
            }
            Play::Circuit { on, taps } => {
                if let Some(at) = hand.tap.filter(|p| p.min_element() >= 0.0 && p.max_element() < 1.0) {
                    flip(on, (at.y * 5.0) as usize * 5 + (at.x * 5.0) as usize);
                    *taps += 1;
                    if on.iter().all(|x| !x) { up = Some(100u32.saturating_sub(*taps * 3).max(10) + self.level * 10) }
                }
            }
            Play::Touchdown { pos, vel, turn, fuel, pad, ground, thrust, wait } => {
                if *wait > 0.0 {
                    *wait -= dt;
                    if *wait <= 0.0 { up = Some(0) }
                } else {
                    *thrust = [false; 3];
                    if let (Some(at), true) = (hand.at, *fuel > 0.0) { thrust[((at.x * 3.0) as usize).min(2)] = true }
                    // Fingers on both sides tilt, the middle one burns
                    *turn += (thrust[2] as i32 - thrust[0] as i32) as f32 * 1.5 * dt;
                    if !thrust[0] && !thrust[2] { *turn *= 1.0 - (0.5 * dt).min(1.0) }
                    *turn = turn.clamp(-1.2, 1.2);
                    let burn = if thrust[1] { 13.0 } else if thrust[0] || thrust[2] { 4.0 } else { 0.0 };
                    *vel += vec2(turn.sin() * burn, 4.6 + self.level as f32 * 0.25 - turn.cos() * burn) * dt;
                    *fuel = (*fuel - burn * 0.75 * dt).max(0.0);
                    *pos += *vel * dt;
                    pos.y = pos.y.max(1.0);
                    if pos.x < 0.0 || pos.x > 100.0 { (pos.x, vel.x) = (pos.x.clamp(0.0, 100.0), -vel.x * 0.4) }
                    let k = (pos.x / 2.5).clamp(0.0, 39.9);
                    let y = ground[k as usize] + (ground[k as usize + 1] - ground[k as usize]) * k.fract();
                    if pos.y + 2.2 >= y {
                        let good = (pos.x - *pad).abs() < 4.6 && vel.y < 7.5 && vel.x.abs() < 4.0 && turn.abs() < 0.3;
                        pos.y = y - 2.2;
                        if good {
                            self.score += 50 + *fuel as u32 + ((7.5 - vel.y) * 6.0) as u32;
                            (*vel, *turn, *wait) = (Vec2::ZERO, 0.0, 1.6);
                        } else {
                            self.over = true;
                        }
                    }
                }
            }
            Play::Swarm { x, drones, way, shots, bombs, wait, lives } => {
                if let Some(at) = hand.at { *x += (at.x * 100.0 - *x).clamp(-130.0 * dt, 130.0 * dt) }
                *x = x.clamp(5.0, 95.0);
                *wait -= dt;
                if *wait <= 0.0 {
                    *wait = 0.42;
                    shots.push(vec2(*x, 89.0));
                }
                shots.iter_mut().for_each(|s| s.y -= 95.0 * dt);
                bombs.iter_mut().for_each(|b| b.y += (34.0 + self.level as f32 * 4.0) * dt);
                // Fewer drones fly faster
                let speed = (5.0 + self.level as f32 * 1.5) * (1.0 + 14.0 / (drones.len() as f32 + 4.0));
                drones.iter_mut().for_each(|d| d.x += *way * speed * dt);
                if drones.iter().any(|d| d.x < 5.0 && *way < 0.0 || d.x > 95.0 && *way > 0.0) {
                    *way = -*way;
                    drones.iter_mut().for_each(|d| d.y += 4.0);
                }
                if !drones.is_empty() && r.chance((0.55 + self.level as f32 * 0.15) * dt) { bombs.push(r.pick(drones)) }
                shots.retain(|s| {
                    let hit = drones.iter().position(|d| d.distance(*s) < 3.8);
                    if let Some(i) = hit { drones.swap_remove(i); self.score += 10; }
                    hit.is_none() && s.y > 0.0
                });
                let before = bombs.len();
                bombs.retain(|b| b.distance(vec2(*x, 91.0)) > 4.4);
                if bombs.len() < before {
                    *lives -= 1;
                    bombs.clear();
                    self.over = *lives == 0;
                }
                bombs.retain(|b| b.y < 100.0);
                if drones.iter().any(|d| d.y > 85.0) { self.over = true }
                if drones.is_empty() { up = Some(50) }
            }
        }
        if let Some(bonus) = up {
            self.score += bonus;
            self.lift();
        }
    }
    /// The next level keeps the lives.
    fn lift(&mut self) {
        let kept = match self.play { Play::Breaker { lives, .. } | Play::Swarm { lives, .. } => Some(lives), _ => None };
        self.level(self.level + 1);
        if let (Some(n), Play::Breaker { lives, .. } | Play::Swarm { lives, .. }) = (kept, &mut self.play) { *lives = n }
    }
}

/// A relay and its neighbours.
pub fn flip(on: &mut [bool; 25], i: usize) {
    let (x, y) = (i % 5, i / 5);
    on[i] ^= true;
    if x > 0 { on[i - 1] ^= true }
    if x < 4 { on[i + 1] ^= true }
    if y > 0 { on[i - 5] ^= true }
    if y < 4 { on[i + 5] ^= true }
}
/// Pushes all elements one way; the points gained, or None when nothing moves.
pub fn slide(cells: &mut [u8; 16], way: Vec2) -> Option<u32> {
    let before = *cells;
    let across = way.x.abs() > way.y.abs();
    let back = if across { way.x > 0.0 } else { way.y > 0.0 };
    let mut gain = 0;
    for k in 0..4 {
        let at = |n: usize| { let n = if back { 3 - n } else { n }; if across { k * 4 + n } else { n * 4 + k } };
        let row: Vec<u8> = (0..4).map(|n| before[at(n)]).filter(|c| *c > 0).collect();
        let (mut out, mut i) = (vec![], 0);
        while i < row.len() {
            if i + 1 < row.len() && row[i] == row[i + 1] {
                out.push(row[i] + 1);
                gain += 1u32 << (row[i] + 1).min(20);
                i += 2;
            } else {
                out.push(row[i]);
                i += 1;
            }
        }
        for n in 0..4 { cells[at(n)] = out.get(n).copied().unwrap_or(0) }
    }
    (*cells != before).then_some(gain)
}
fn stuck(cells: &[u8; 16]) -> bool {
    [vec2(1.0, 0.0), vec2(-1.0, 0.0), vec2(0.0, 1.0), vec2(0.0, -1.0)].iter().all(|w| slide(&mut cells.clone(), *w).is_none())
}
