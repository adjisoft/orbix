//! Draws what moves in factories, refineries and farms: conveyors with their goods, presses, robot arms, vats and furnaces.
//! Everything follows from the time and the place alone, so nothing has to be remembered.

use crate::art;
use crate::deck::{Deck, Prop, Room};
use crate::hall::Hall;
use crate::render::{ink, light, Render};
use macroquad::prelude::*;
use std::f32::consts::{PI, TAU};

/// Metres per second of a conveyor, and metres between two things on it.
const SPEED: f32 = 0.75;
const GAP: f32 = 1.5;
/// Lengths of the two links of an arm, from joint to joint.
const LINKS: (f32, f32) = (1.78, 1.63);

type Stamp<'a> = dyn Fn(&str, Vec2, f32, f32, Color) + 'a;

fn ease(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
/// What rides on a belt: number `n` on the line with this name.
fn part(n: i32, line: i32) -> &'static str {
    let kinds = [["part1", "part1", "part2"], ["part3", "part3", "part5"], ["part2", "part5", "part5"], ["part4", "part4", "part3"]][line.rem_euclid(4) as usize];
    kinds[(n.wrapping_mul(7) ^ n >> 2).rem_euclid(3) as usize]
}

impl Hall {
    fn dab(&self, r: &Render, p: Vec2, size: Vec2, turn: f32, c: [f32; 3], k: f32) {
        r.dab(art::GLOW, self.at(r, p), size * self.zoom, turn, light(c, k));
    }
    /// A machine that stands still, and what moves in it.
    pub(crate) fn machine(&self, r: &Render, p: &Prop, i: usize, lit: [f32; 3], stamp: &Stamp) {
        let (u, t) = (Vec2::from_angle(p.turn), self.time);
        let at = |x: f32, y: f32| p.pos + u * x + u.perp() * y;
        let shade = |k: f32| ink(lit.map(|v| (v * k).min(1.0)), 1.0);
        let seed = i as f32 * 1.7;
        match p.kind {
            "belt" => {
                // Counted along the whole line, so that things pass from one piece to the next
                let along = p.pos.dot(u);
                let line = (p.pos.dot(u.perp()) * 0.7).round() as i32;
                let shift = t * SPEED;
                let first = ((along - 1.5 - shift) / GAP).ceil() as i32;
                let rib = ((along - 1.5 - shift) / 0.5).ceil() as i32;
                for n in rib..rib + 6 {
                    let x = n as f32 * 0.5 + shift - along;
                    if x < 1.48 {
                        let (a, b) = (self.at(r, at(x, -0.52)), self.at(r, at(x, 0.52)));
                        draw_line(a.x, a.y, b.x, b.y, (0.05 * self.zoom).max(1.0), ink([0.0; 3], 0.45));
                    }
                }
                for n in first..first + 2 {
                    let x = n as f32 * GAP + shift - along;
                    if x < 1.5 {
                        let turn = p.turn + (n as f32 * 2.4).sin() * 0.25;
                        stamp(&format!("{}_shadow", part(n, line)), at(x, 0.0) + vec2(0.05, 0.07), 1.15, turn, ink([0.0; 3], 0.5));
                        stamp(part(n, line), at(x, 0.0), 1.15, turn, shade(1.35));
                    }
                }
            }
            "press" => {
                // It comes down whenever something lies below
                let along = p.pos.dot(u);
                let k = ((t * SPEED - along) / GAP).rem_euclid(1.0);
                let hit = (1.0 - ((k - 0.5).abs() * 6.0)).max(0.0);
                stamp("press", p.pos + vec2(0.06, 0.10) * hit, 1.0 - 0.035 * hit, p.turn, shade(1.12 + 0.5 * hit));
                self.dab(r, p.pos, vec2(5.0, 3.6), p.turn, [1.0, 0.62, 0.25], 0.10 + 0.75 * hit * hit);
                if hit > 0.7 {
                    for n in 0..5 {
                        let a = n as f32 * TAU / 5.0 + (t * 3.0).floor();
                        self.dab(r, p.pos + Vec2::from_angle(a) * (1.0 + 2.0 * (hit - 0.7)), Vec2::splat(0.7), 0.0, [1.0, 0.85, 0.5], 0.9);
                    }
                }
            }
            "vat" => {
                for n in 0..7 {
                    let k = (t * (0.35 + 0.06 * n as f32) + seed + n as f32 * 0.37).fract();
                    let q = Vec2::from_angle(n as f32 * 2.39 + seed) * (0.25 + 0.17 * n as f32);
                    r.dab(art::RING, self.at(r, p.pos + q), Vec2::splat((0.12 + 0.55 * k) * self.zoom), 0.0, light([0.45, 1.0, 0.75], 0.75 * (1.0 - k)));
                }
                self.dab(r, p.pos, Vec2::splat(4.6), 0.0, [0.25, 0.95, 0.65], 0.30 + 0.06 * (t * 1.3 + seed).sin());
            }
            "furnace" => {
                let k = 0.75 + 0.15 * (t * 11.0 + seed).sin() + 0.10 * (t * 23.0).sin();
                self.dab(r, at(0.0, 0.9), vec2(5.2, 3.8), p.turn, [1.0, 0.42, 0.12], 0.75 * k);
                self.dab(r, at(0.0, 1.2), vec2(2.0, 1.0), p.turn, [1.0, 0.85, 0.5], 0.8 * k);
                self.puff(r, at(0.9, -0.9), seed, [0.35, 0.32, 0.30]);
            }
            "column" => {
                if (t * 0.9 + seed).fract() < 0.16 { self.dab(r, p.pos, Vec2::splat(2.0), 0.0, [1.0, 0.3, 0.2], 1.0) }
                self.puff(r, p.pos, seed, [0.62, 0.66, 0.70]);
            }
            "hydro" => {
                self.dab(r, p.pos, vec2(4.8, 2.7), p.turn, [0.85, 0.35, 1.0], 0.34 + 0.03 * (t * 0.8 + seed).sin());
                // A lamp on rails looks after the plants
                let x = 1.6 * (t * 0.35 + seed).sin();
                let (a, b) = (self.at(r, at(x, -0.8)), self.at(r, at(x, 0.8)));
                draw_line(a.x, a.y, b.x, b.y, (0.10 * self.zoom).max(1.0), ink([0.75, 0.80, 0.86].map(|v| v * 0.8), 1.0));
                self.dab(r, at(x, 0.0), vec2(1.3, 2.2), p.turn, [1.0, 0.75, 1.0], 0.55);
                if (t * 0.21 + seed).fract() < 0.35 {
                    for n in 0..4 {
                        let k = (t * 1.4 + n as f32 * 0.27).fract();
                        self.dab(r, at(x + (n as f32 - 1.5) * 0.18, -0.6 + 1.2 * k), Vec2::splat(0.22), 0.0, [0.6, 0.85, 1.0], 0.9 * (1.0 - k));
                    }
                }
            }
            "jig" => {
                // Something takes shape between the robots, again and again
                let k = (t / 14.0 + seed).fract();
                let (n, whole) = ((k * 6.0) as usize, k < 0.92);
                if whole {
                    for j in 0..=n.min(5) {
                        let (x, y) = [(0.0, 0.0), (-0.9, 0.0), (0.9, 0.0), (0.0, -0.55), (-0.9, 0.55), (0.9, 0.5)][j];
                        let kind = ["part3", "part1", "part1", "part2", "part5", "part5"][j];
                        stamp(kind, at(x, y), 1.5, p.turn, shade(1.3));
                    }
                }
                self.dab(r, p.pos, vec2(5.0, 3.2), p.turn, [0.35, 0.75, 1.0], if whole { 0.14 } else { 0.55 });
            }
            _ => {}
        }
    }
    fn puff(&self, r: &Render, p: Vec2, seed: f32, c: [f32; 3]) {
        for n in 0..4 {
            let k = (self.time * 0.28 + seed + n as f32 * 0.25).fract();
            r.dab(art::SMOKE, self.at(r, p + vec2(1.1, -1.5) * k), Vec2::splat((0.7 + 2.2 * k) * self.zoom), k * 2.0 + n as f32, ink(c.map(|v| v * 0.8), 0.42 * (1.0 - k) * (k * 6.0).min(1.0)));
        }
    }
    /// A robot with two links and a claw. It carries things from the nearest conveyor to the nearest bench, or welds.
    pub(crate) fn robot(&self, r: &Render, d: &Deck, p: &Prop, i: usize, c: Color, stamp: &Stamp) {
        let far = LINKS.0 + LINKS.1 - 0.12;
        let near = |kinds: &[&str]| d.props.iter().filter(|o| kinds.contains(&o.kind) && o.pos.distance(p.pos) < 4.4).min_by(|a, b| a.pos.distance(p.pos).total_cmp(&b.pos.distance(p.pos)));
        let clip = |q: Vec2| p.pos + (q - p.pos).clamp_length(0.9, far);
        let (take, bench) = (near(&["belt"]), near(&["jig", "crate1", "crate2", "container"]));
        let t = self.time * 0.42 + i as f32 * 0.37;
        let k = t.fract();
        // Out, down, back, down: with short stops at both ends
        let go = if k < 0.40 { ease(k / 0.40) } else if k < 0.5 { 1.0 } else if k < 0.90 { 1.0 - ease((k - 0.5) / 0.40) } else { 0.0 };
        let (mut weld, mut load) = (false, None);
        let hand = match (take, bench) {
            (Some(a), Some(b)) => {
                load = (k < 0.45).then(|| ["part1", "part2", "part3", "part5"][t as usize % 4]);
                // From above both, on a curve
                let (from, to) = (clip(a.pos), clip(b.pos));
                let (a0, a1) = ((from - p.pos).to_angle(), (to - p.pos).to_angle());
                let a = a0 + crate::shape::wrap(a1 - a0) * go;
                p.pos + Vec2::from_angle(a) * (from.distance(p.pos) + (to.distance(p.pos) - from.distance(p.pos)) * go - 0.35 * (go * PI).sin())
            }
            (_, Some(b)) => {
                weld = (self.time * 1.9 + i as f32).sin() > -0.2;
                clip(b.pos + vec2((self.time * 0.9 + i as f32 * 2.0).sin() * 1.1, (self.time * 0.63 + i as f32).cos() * 0.6))
            }
            _ => p.pos + Vec2::from_angle(p.turn + (self.time * 0.7 + i as f32).sin() * 1.4) * 2.4,
        };
        // The elbow follows from the three sides of the triangle
        let to = hand - p.pos;
        let l = to.length().clamp(0.3, far);
        let bend = ((LINKS.0 * LINKS.0 + l * l - LINKS.1 * LINKS.1) / (2.0 * LINKS.0 * l)).clamp(-1.0, 1.0).acos();
        let a = to.to_angle() + bend * if i % 2 == 0 { 1.0 } else { -1.0 };
        let elbow = p.pos + Vec2::from_angle(a) * LINKS.0;
        let (u, b) = (Vec2::from_angle(a), (hand - elbow).to_angle());
        let v = Vec2::from_angle(b);
        let dark = ink([0.0; 3], 0.42);
        let low = vec2(0.28, 0.40);
        stamp("arm1", p.pos + u * LINKS.0 * 0.5 + low * 0.6, 1.0, a, dark);
        stamp("arm2", elbow + v * LINKS.1 * 0.5 + low, 1.0, b, dark);
        if let Some(kind) = load { stamp(kind, hand + v * 0.35, 1.15, b, c) }
        stamp("claw", hand + v * 0.21, 1.0, b, c);
        stamp("arm2", elbow + v * LINKS.1 * 0.5, 1.0, b, c);
        stamp("arm1", p.pos + u * LINKS.0 * 0.5, 1.0, a, c);
        if weld {
            let k = (self.time * 31.0 + i as f32 * 5.0).sin().abs();
            self.dab(r, hand + v * 0.5, Vec2::splat(1.4 + 1.6 * k), 0.0, [0.6, 0.85, 1.0], 0.55 + 0.45 * k);
            for n in 0..3 {
                let f = (self.time * 2.7 + n as f32 * 0.33).fract();
                self.dab(r, hand + v * 0.5 + Vec2::from_angle(n as f32 * 2.1 + (self.time * 2.7).floor()) * f * 0.9, Vec2::splat(0.25), 0.0, [1.0, 0.8, 0.45], 1.0 - f);
            }
        }
    }
    /// Pipes between the vessels of a refinery, with something that flows in them.
    pub(crate) fn pipes(&self, r: &Render, d: &Deck, low: Vec2, high: Vec2) {
        for (z, zone) in d.zones.iter().enumerate().filter(|(_, z)| z.room == Room::Refinery) {
            let a = zone.area;
            if a.x > high.x || a.y > high.y || a.x + a.w < low.x || a.y + a.h < low.y { continue }
            let v: Vec<Vec2> = d.props.iter().filter(|p| matches!(p.kind, "vat" | "column" | "furnace") && d.zone(p.pos) == Some(z)).map(|p| p.pos).collect();
            for (n, w) in v.windows(2).enumerate() {
                let (p, q) = (w[0], w[1]);
                // Nobody should have to climb over them
                if p.distance(q) > 5.6 { continue }
                for (wide, c) in [(0.62, ink([0.03, 0.035, 0.04], 0.9)), (0.44, ink([0.34, 0.37, 0.41], 1.0)), (0.14, ink([0.56, 0.60, 0.64], 1.0))] {
                    let (a, b) = (self.at(r, p), self.at(r, q));
                    draw_line(a.x, a.y, b.x, b.y, wide * self.zoom, c);
                }
                let long = p.distance(q);
                let mut s = (self.time * 1.6 + n as f32).rem_euclid(1.8);
                while s < long {
                    self.dab(r, p.lerp(q, s / long), Vec2::splat(0.9), 0.0, if n % 2 == 0 { [1.0, 0.6, 0.2] } else { [0.3, 0.9, 1.0] }, 0.85);
                    s += 1.8;
                }
            }
        }
    }
}
