//! Draws the life of a town: paving, crossings with their lights, traffic, people, and the flyers above the roofs. The rules
//! are in `city.rs`; the ground below and the buildings are drawn in `ground.rs`.

use crate::art;
use crate::city::{City, Corner, Light, Way, CARS, FLYERS, KERB, LANE};
use crate::deck::{Folk, Pose};
use crate::ground::Ground;
use crate::land::{Land, Thing, Town, What, BLOCK, INNER, ROADS};
use crate::render::{ink, light, Render};
use macroquad::prelude::*;
use std::f32::consts::{FRAC_PI_2, TAU};

/// People in the open are drawn larger than life, as the suits are.
const GROWN: f32 = 1.75;
const NEON: [[f32; 3]; 5] = [[0.25, 0.90, 1.0], [1.0, 0.30, 0.75], [0.55, 1.0, 0.45], [1.0, 0.70, 0.25], [0.60, 0.45, 1.0]];
/// Paint of cars.
const PAINT: [[f32; 3]; 6] = [[1.0, 1.0, 1.0], [0.78, 0.92, 1.12], [1.12, 0.84, 0.74], [0.80, 1.05, 0.86], [1.10, 1.02, 0.72], [0.72, 0.74, 0.80]];

/// What the camera sees.
pub(crate) struct View<'a> { pub r: &'a Render, pub cam: Vec2, pub zoom: f32, pub low: Vec2, pub high: Vec2, pub sun: [f32; 3], pub day: f32 }

impl View<'_> {
    pub fn at(&self, p: Vec2) -> Vec2 {
        (p - self.cam) * self.zoom + self.r.size * 0.5
    }
    fn on(&self, p: Vec2, far: f32) -> bool {
        p.x > self.low.x - far && p.y > self.low.y - far && p.x < self.high.x + far && p.y < self.high.y + far
    }
    fn tint(&self, c: [f32; 3], k: f32) -> Color {
        ink([0, 1, 2].map(|i| (c[i] * self.sun[i] * k).min(1.0)), 1.0)
    }
    /// A turned rectangle: middle, half size, and the way of its long side.
    fn slab(&self, p: Vec2, half: Vec2, u: Vec2, c: Color) {
        let (a, b) = (u * half.x, u.perp() * half.y);
        let v = [p - a - b, p + a - b, p + a + b, p - a + b].map(|q| self.at(q));
        draw_triangle(v[0], v[1], v[2], c);
        draw_triangle(v[0], v[2], v[3], c);
    }
    fn glow(&self, p: Vec2, size: Vec2, turn: f32, c: [f32; 3], k: f32) {
        self.r.dab(art::GLOW, self.at(p), size * self.zoom, turn, light(c, k));
    }
}

fn picture(sheet: &Option<(Texture2D, f32)>, place: Option<(Rect, Vec2)>, v: &View, p: Vec2, grow: f32, turn: f32, color: Color) {
    let (Some((sheet, fine)), Some((c, metres))) = (sheet, place) else { return };
    let (q, s) = (v.at(p), metres * grow * v.zoom);
    draw_texture_ex(sheet, q.x - s.x * 0.5, q.y - s.y * 0.5, color, DrawTextureParams { dest_size: Some(s), source: Some(Rect::new(c.x * fine, c.y * fine, c.w * fine, c.h * fine)), rotation: turn, ..Default::default() });
}

impl Ground {
    fn object(&self, v: &View, name: &str, p: Vec2, grow: f32, turn: f32, color: Color) {
        picture(&self.city, art::piece(name), v, p, grow, turn, color);
    }
    /// Stone between the houses instead of bare earth, and lawns.
    pub(crate) fn paving(&self, v: &View, l: &Land) {
        let far = v.cam.length();
        let k = if l.road { 1.0 } else { 1.0 - ((far - 700.0) / 250.0).clamp(0.0, 1.0) };
        let s = v.r.size;
        let base = [0, 1, 2].map(|i| [0.36, 0.385, 0.415][i] * v.sun[i]);
        draw_rectangle(0.0, 0.0, s.x, s.y, ink(base, 0.88 * k));
        let green = l.biome.plant.map(|c| [c[0] * 0.55, c[1] * 0.66, c[2] * 0.50]);
        for (n, p, turn, park) in l.plazas(v.low - 24.0, v.high + 24.0) {
            let u = Vec2::from_angle(turn);
            if park {
                if let Some(g) = green { v.slab(p, Vec2::splat(16.5), u, ink([0, 1, 2].map(|i| g[i] * v.sun[i]), 0.72)) }
                v.slab(p, vec2(16.5, 1.1), u, v.tint([0.62, 0.60, 0.54], 0.9));
                v.slab(p, vec2(16.5, 1.1), u.perp(), v.tint([0.62, 0.60, 0.54], 0.9));
                continue;
            }
            let c = [[0.52, 0.55, 0.58], [0.36, 0.41, 0.48], [0.58, 0.52, 0.45], [0.34, 0.48, 0.51], [0.64, 0.65, 0.66], [0.46, 0.42, 0.53]][(n % 6) as usize];
            v.slab(p, Vec2::splat(16.5), u, ink([0, 1, 2].map(|i| c[i] * v.sun[i]), 0.94));
            let joint = ink([0.0, 0.01, 0.02], 0.26);
            for j in -2..=2 {
                let d = j as f32 * 5.5;
                v.slab(p + u.perp() * d, vec2(16.5, 0.05), u, joint);
                v.slab(p + u * d, vec2(16.5, 0.05), u.perp(), joint);
            }
            // A line of light runs around every second plot
            if (n >> 8) % 2 == 0 {
                let c = NEON[(n >> 12) as usize % 5];
                for (d, w) in [(u, u.perp()), (-u, u.perp()), (u.perp(), u), (-u.perp(), u)] {
                    v.slab(p + d * 16.1, vec2(16.1, 0.07), w, light(c, 0.55 * (1.35 - v.day)));
                }
            }
        }
        // The edge of the landing field
        if !l.road && far < 110.0 {
            let c = v.tint([0.46, 0.48, 0.51], 1.0);
            for i in 0..72 {
                let a = i as f32 * TAU / 72.0;
                let u = Vec2::from_angle(a + TAU / 144.0);
                v.slab(u * 37.0, vec2(5.2, 1.75), u, c);
                if i % 2 == 0 { v.glow(u * 42.6, Vec2::splat(2.0), 0.0, [0.4, 0.85, 1.0], 0.5) }
            }
        }
    }
    /// Zebra crossings and traffic lights at every corner in view.
    pub(crate) fn corners(&self, v: &View, l: &Land, city: &City) {
        if !l.biome.town { return }
        let mut list: Vec<(Way, f32, Corner)> = vec![];
        let plan = &l.plan;
        if plan.avenues == 0 {
            let lines = |a: f32, b: f32| ((a / BLOCK).ceil() as i32..=(b / BLOCK).floor() as i32).filter(|i| *i != 0 || l.road);
            for x in lines(v.low.x - 12.0, v.high.x + 12.0) {
                for y in lines(v.low.y - 12.0, v.high.y + 12.0) {
                    let (sx, sy) = (y as f32 * BLOCK, x as f32 * BLOCK);
                    list.push((Way::X(x), sx, Corner { at: sx, other: Way::Y(y), there: sy, metres: 0.0 }));
                }
            }
        } else {
            for i in 0..plan.avenues as i32 {
                let a = plan.lean + i as f32 * TAU / plan.avenues as f32;
                let u = Vec2::from_angle(a);
                let near = ((v.cam.dot(u) - INNER) / BLOCK) as i32;
                for n in (near - 5).max(0)..=(near + 5).min(ROADS) {
                    let s = plan.reach(Town::road(n), a);
                    if v.on(u * s, 12.0) { list.push((Way::Spoke(i), s, Corner { at: s, other: Way::Ring(n), there: a, metres: 0.0 })) }
                }
            }
        }
        let stripe = v.tint([0.80, 0.82, 0.84], 0.85);
        for (way, s, c) in list {
            let mid = city.net.place(way, s, 0.0);
            let back = Corner { at: c.there, other: way, there: s, metres: 0.0 };
            let (u, _) = city.net.heading(way, s);
            for (w, here, u) in [(way, &c, u), (c.other, &back, -u.perp())] {
                let (state, _) = city.net.light(w, here, city.time);
                for side in [-1.0, 1.0] {
                    let p = mid + u * side * 5.7;
                    for k in -3..=3 {
                        v.slab(p + u.perp() * k as f32 * 1.25, vec2(1.05, 0.30), u, stripe);
                    }
                    v.slab(mid + u * side * 7.9 - u.perp() * side * LANE, vec2(0.18, 2.0), u, stripe);
                    // The light stands on the right of those who arrive
                    let q = mid + u * side * 7.6 - u.perp() * side * (KERB + 0.7);
                    v.slab(q, vec2(0.42, 0.16), u, ink([0.03, 0.04, 0.05], 1.0));
                    let c = match state { Light::Go => [0.25, 1.0, 0.45], Light::Slow => [1.0, 0.72, 0.18], Light::Stop => [1.0, 0.20, 0.16] };
                    v.slab(q, vec2(0.24, 0.10), u, ink(c, 1.0));
                    v.glow(q, Vec2::splat(3.4), 0.0, c, 0.75);
                }
            }
        }
    }
    /// A thing that belongs to the street.
    pub(crate) fn furniture(&self, v: &View, t: &Thing, shadow: Option<Color>) {
        let name = t.picture();
        if let Some(c) = shadow {
            return self.object(v, &format!("{name}_shadow"), t.pos, 1.0, t.turn, c);
        }
        self.object(v, &name, t.pos, 1.0, t.turn, v.tint([1.0; 3], 1.25));
        let c = NEON[(t.id % 5) as usize];
        let beat = 0.5 + 0.5 * (self.time * 1.7 + (t.id & 31) as f32).sin();
        match t.what {
            What::Kiosk => v.glow(t.pos + Vec2::from_angle(t.turn).perp() * 2.6, vec2(7.0, 4.5), t.turn, [1.0, 0.78, 0.45], 0.45 * (1.4 - v.day)),
            What::Sign => {
                let flick = if (self.time * 0.31 + (t.id & 15) as f32).fract() < 0.03 { 0.3 } else { 1.0 };
                v.glow(t.pos, vec2(10.0, 4.0), t.turn, c, (0.40 + 0.18 * beat) * flick);
            }
            What::Charger => v.glow(t.pos, Vec2::splat(2.6), 0.0, [0.3, 1.0, 0.7], 0.30 + 0.25 * beat),
            _ => {}
        }
    }
    /// The buildings of a town around a station, where it leaves room for them.
    pub(crate) fn roofs(&self, v: &View, l: &Land, free: &dyn Fn(Vec2, f32) -> bool) {
        let Some((sheet, fine)) = &self.town else { return };
        let list: Vec<Thing> = l.things(v.low - 8.0, v.high + 8.0).into_iter().filter(|t| match t.what { What::House => free(t.pos, t.size * 0.55), _ => t.street() && free(t.pos, 5.0) }).collect();
        let home = |t: &Thing, off: Vec2, c: Color| {
            let (cell, q, s) = (art::home(t.look as usize), v.at(t.pos + off), t.size * 0.914 * v.zoom);
            draw_texture_ex(sheet, q.x - s * 0.5, q.y - s * 0.5, c, DrawTextureParams { dest_size: Some(Vec2::splat(s)), source: Some(Rect::new(cell.x * fine, cell.y * fine, cell.w * fine, cell.h * fine)), rotation: t.turn, ..Default::default() });
        };
        for t in &list {
            if t.street() { self.furniture(v, t, Some(ink([0.0; 3], 0.45))) } else { (1..4).for_each(|k| home(t, vec2(1.1, 1.5) * k as f32, ink([0.0, 0.01, 0.03], 0.17))) }
        }
        for t in &list {
            if t.street() { self.furniture(v, t, None) } else { home(t, Vec2::ZERO, v.tint([1.0, 1.02, 1.06], 1.42)) }
        }
    }
    /// The way into a building.
    pub(crate) fn doorway(&self, v: &View, l: &Land, t: &Thing, near: bool) {
        let (p, u) = l.door(t);
        if !v.on(p, 4.0) { return }
        let c = if near { [1.0, 0.76, 0.36] } else { [0.45, 0.90, 1.0] };
        let beat = 0.8 + 0.2 * (self.time * 2.4).sin();
        v.slab(p + u * 0.10, vec2(0.22, 1.25), u, ink([0.05, 0.07, 0.09], 1.0));
        v.slab(p + u * 0.18, vec2(0.14, 1.05), u, ink(c.map(|x| x * 0.8), 1.0));
        v.slab(p + u * 1.15, vec2(0.75, 1.15), u, ink([0.07, 0.09, 0.11], 0.8));
        v.glow(p + u * 1.0, vec2(4.6, 4.2), u.to_angle(), c, if near { 0.75 } else { 0.42 } * beat);
    }
    /// Cars, robots and people in the street.
    pub(crate) fn traffic(&self, v: &View, l: &Land, city: &City) {
        let shadow = ink([0.0; 3], 0.30 + 0.30 * v.day);
        let dusk = 1.35 - v.day;
        for c in city.cars.iter().filter(|c| v.on(c.pos, 16.0)) {
            self.object(v, &format!("{}_shadow", CARS[c.look].0), c.pos + vec2(0.15, 0.2), 1.0, c.face + FRAC_PI_2, shadow);
        }
        for c in city.cars.iter().filter(|c| v.on(c.pos, 16.0)) {
            let (name, long, wide) = CARS[c.look];
            let u = Vec2::from_angle(c.face);
            // A soft light below, because they float a little
            v.glow(c.pos, vec2(long * 3.0, wide * 3.6), c.face, [0.30, 0.75, 1.0], 0.20 * dusk);
            let paint = if c.look < 5 { PAINT[(c.seed >> 7) as usize % 6] } else { [1.0; 3] };
            self.object(v, name, c.pos, 1.0, c.face + FRAC_PI_2, v.tint(paint, 1.3));
            v.glow(c.pos + u * (long + 2.4), vec2(8.0, 4.0), c.face, [1.0, 0.95, 0.82], 0.30 * dusk);
            for k in [-0.7, 0.7] {
                v.glow(c.pos - u * long + u.perp() * wide * k, Vec2::splat(if c.brakes { 2.4 } else { 1.3 }), 0.0, [1.0, 0.15, 0.10], if c.brakes { 0.95 } else { 0.45 });
            }
            if c.horn < 0.7 {
                self.ripple(v, c.pos + u * long, c.horn / 0.7);
            }
        }
        for w in city.walkers.iter().filter(|w| v.on(w.f.pos, 3.0)) {
            if w.cart {
                self.object(v, "courier_shadow", w.f.pos + vec2(0.08, 0.1), 0.72, w.f.face + FRAC_PI_2, shadow);
                self.object(v, "courier", w.f.pos, 0.72, w.f.face + FRAC_PI_2, v.tint([1.0; 3], 1.3));
                let blink = (self.time * 1.3 + (w.f.seed & 15) as f32 * 0.07).fract() < 0.2;
                if blink { v.glow(w.f.pos, Vec2::splat(1.6), 0.0, [1.0, 0.6, 0.2], 0.8) }
            } else {
                self.passer(v, &w.f, l.biome.breathable);
            }
        }
    }
    fn ripple(&self, v: &View, p: Vec2, k: f32) {
        v.r.dab(art::RING, v.at(p), Vec2::splat((1.5 + 5.0 * k) * v.zoom), 0.0, light([1.0, 0.85, 0.4], 0.7 * (1.0 - k)));
    }
    /// Somebody on the pavement: in their own clothes where there is air, in a suit elsewhere. Machines need none.
    fn passer(&self, v: &View, f: &Folk, air: bool) {
        v.r.dab(art::GLOW, v.at(f.pos + vec2(0.18, 0.28)), Vec2::splat(2.6 * v.zoom), 0.0, ink([0.0; 3], 0.55));
        if (air || f.faction == crate::kinds::Faction::Synthetic) && self.people.is_some() {
            let step = if f.moving { [0, 1, 0, 3][(f.steps / 0.42) as usize % 4] } else { 0 };
            let name = if f.pose == Pose::Talk { format!("{}{}_talk", f.faction.key(), f.look) } else { format!("{}{}_{step}", f.faction.key(), f.look) };
            picture(&self.people, art::prop(&name), v, f.pos, GROWN, f.face + FRAC_PI_2, v.tint([1.0; 3], 1.55));
        } else if let (Some((sheet, fine)), Some(c)) = (&self.things, art::thing(if f.moving { ["suit_walk1", "suit_walk2", "suit_walk3", "suit_walk4"][(f.steps / 0.42) as usize % 4] } else { "suit" })) {
            let (q, s) = (v.at(f.pos), 3.0 * v.zoom);
            let paint = [[1.0, 0.86, 0.62], [0.72, 1.0, 0.80], [0.90, 0.80, 1.0], [1.0, 0.72, 0.66]][(f.seed >> 5) as usize % 4];
            draw_texture_ex(sheet, q.x - s * 0.5, q.y - s * 0.5, v.tint(paint, 1.5), DrawTextureParams { dest_size: Some(Vec2::splat(s)), source: Some(Rect::new(c.x * fine, c.y * fine, c.w * fine, c.h * fine)), rotation: f.face + FRAC_PI_2, ..Default::default() });
        }
    }
    /// The pilot in light clothes. `false` if the suit must be drawn.
    pub(crate) fn pilot(&self, v: &View, f: crate::kinds::Faction, pos: Vec2, face: f32, step: usize, c: Color) -> bool {
        if self.people.is_none() { return false }
        v.r.dab(art::GLOW, v.at(pos + vec2(0.18, 0.28)), Vec2::splat(2.7 * v.zoom), 0.0, ink([0.0; 3], 0.6));
        v.r.dab(art::RING, v.at(pos), Vec2::splat(2.3 * v.zoom), 0.0, light([0.4, 0.95, 0.9], 0.55));
        picture(&self.people, art::prop(&format!("{}4_{step}", f.key())), v, pos, GROWN * 1.04, face + FRAC_PI_2, c);
        true
    }
    /// Everything that flies over the roofs. It looks larger, because it is nearer to the camera.
    pub(crate) fn sky(&self, v: &View, city: &City) {
        for f in &city.flyers {
            let away = f.pos + vec2(0.42, 0.62) * f.high;
            if v.on(away, 10.0) {
                self.object(v, &format!("{}_shadow", FLYERS[f.look]), away, 1.0, f.face + FRAC_PI_2, ink([0.0; 3], 0.26));
            }
        }
        for f in city.flyers.iter().filter(|f| v.on(f.pos, 12.0)) {
            let u = Vec2::from_angle(f.face);
            let grow = 1.0 + f.high / 55.0;
            let sway = u.perp() * (self.time * 0.9 + (f.seed & 63) as f32).sin() * 0.35;
            let p = f.pos + sway;
            // Nobody wants to lose sight of the pilot below
            let k = (p.distance(v.cam) / 5.0 - 0.6).clamp(0.22, 1.0);
            let see = |c: Color| Color::new(c.r * k, c.g * k, c.b * k, c.a * k);
            for side in [-1.0, 1.0] {
                v.glow(p - u * 2.4 * grow + u.perp() * side * 1.2 * grow, vec2(5.5, 2.2) * grow, f.face, [0.35, 0.80, 1.0], 0.75 * k);
            }
            self.object(v, FLYERS[f.look], p, grow, f.face + FRAC_PI_2, see(v.tint([1.0; 3], 1.35)));
            let blink = (self.time * 1.4 + (f.seed & 15) as f32 * 0.07).fract();
            if f.look == 2 {
                // The city watch
                let red = blink < 0.5;
                v.glow(p, Vec2::splat(6.0 * grow), 0.0, if red { [1.0, 0.15, 0.15] } else { [0.2, 0.4, 1.0] }, 0.8 * k);
            } else if blink < 0.14 {
                v.glow(p, Vec2::splat(4.0), 0.0, [1.0, 1.0, 1.0], 0.9 * k);
            }
        }
    }
}
