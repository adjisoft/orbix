//! Draws the surface of a planet from above, to scale: soils that blend by their height, water, mist, and the dark
//! beyond the lamp of the suit. The rules are in `land.rs`.

use crate::art;
use crate::game::Game;
use crate::kinds::Faction;
use crate::land::{Biome, Land, Thing, What};
use crate::perf::Quality;
use crate::render::{ink, light, repeat, upload, Render};
use crate::rng::derive;
use crate::streets::View;
use crate::arms::{Kind, Side, Vehicle};
use crate::hall::{bar, flashes, held, wear};
use crate::game::Mode;
use crate::land::{Town, BLOCK, GATE, INNER, ROADS};
use macroquad::prelude::*;
use std::sync::mpsc::{channel, Receiver, TryRecvError};

const VERTEX: &str = "#version 100
attribute vec3 position;
attribute vec2 texcoord;
attribute vec4 color0;
varying vec2 uv;
varying lowp vec4 share;
uniform mat4 Model;
uniform mat4 Projection;
void main() {
    gl_Position = Projection * Model * vec4(position, 1.0);
    share = color0 / 255.0;
    uv = texcoord;
}";
/// Stones of one soil stick out of the next one, because the higher place wins. A second, much larger copy of the first
/// picture hides that the ground repeats.
const FRAGMENT: &str = "#version 100
#ifdef GL_FRAGMENT_PRECISION_HIGH
precision highp float;
#else
precision mediump float;
#endif
varying vec2 uv;
varying lowp vec4 share;
uniform sampler2D S0;
uniform sampler2D S1;
uniform sampler2D S2;
uniform sampler2D S3;
uniform vec4 Sun;
void main() {
    vec4 a = texture2D(S0, uv);
    vec4 b = texture2D(S1, uv * 1.13);
    vec4 c = texture2D(S2, uv * 0.91);
    vec4 d = texture2D(S3, uv * 1.21);
    vec4 h = share * 1.6 + vec4(a.a, b.a, c.a, d.a) * 0.55 * step(0.01, share);
    float top = max(max(h.x, h.y), max(h.z, h.w)) - 0.22;
    vec4 w = max(h - top, 0.0);
    w /= w.x + w.y + w.z + w.w;
    vec3 col = a.rgb * w.x + b.rgb * w.y + c.rgb * w.z + d.rgb * w.w;
    float far = texture2D(S0, uv * 0.23 + 0.31).a + texture2D(S1, uv * 0.11).a;
    gl_FragColor = vec4(col * Sun.rgb * (0.62 + 0.42 * far), 1.0);
}";

/// Metres that one picture of a soil covers.
const TILE: f32 = 40.0;

pub struct Ground {
    look: [&'static str; 4],
    /// Whether there are houses, and whether anybody lives on this world.
    lives: (bool, bool),
    rx: Option<Receiver<(&'static str, usize, Vec<u8>)>>,
    soils: Vec<(&'static str, Texture2D)>,
    pub(crate) things: Option<(Texture2D, f32)>,
    /// Vehicles and street furniture, and people in their own clothes.
    pub(crate) city: Option<(Texture2D, f32)>,
    pub(crate) people: Option<(Texture2D, f32)>,
    /// The buildings of a town.
    pub(crate) town: Option<(Texture2D, f32)>,
    material: Material,
    /// The net over the ground: first corner, distance between the corners, and shares of soil and depth of water in each.
    net: (IVec2, IVec2, f32, Vec<([f32; 4], f32)>),
    site: u64,
    /// Stands for the country around a land station while the pilot is inside.
    yard: Option<Box<Land>>,
    prints: Vec<(Vec2, f32, bool)>,
    trail: (u64, bool),
    walked: f32,
    puffs: Vec<(Vec2, Vec2, f32)>,
    view: f32,
    /// The camera of the last picture: its middle, and pixels for each metre.
    pub(crate) lens: (Vec2, f32),
    pub(crate) time: f32,
}

impl Ground {
    pub fn new(b: &Biome, lives: bool, q: &Quality) -> Ground {
        let (tx, rx) = channel();
        let look = b.soils;
        let (fine, sheet) = if q.atlas > 1024 { (1024, 2048) } else { (512, 1024) };
        let (wet, town) = (b.water.is_some(), b.town);
        // The pictures are unpacked while the ship is still coming down
        std::thread::spawn(move || {
            let send = |name: &'static str, p: Option<(usize, Vec<u8>)>| p.is_none_or(|(n, px)| tx.send((name, n, px)).is_ok());
            let _ = look.iter().all(|n| send(n, art::soil(n, fine)))
                && send("things", Some(art::things(sheet)))
                && (!town || send("town", Some(art::town(sheet / 2))))
                && (!lives || send("city", Some(art::city(sheet))))
                && (!(lives && town) || send("people", Some(art::props(sheet))))
                && ["fog", "cloud", "flakes", "water", "shore"].iter().filter(|n| wet || !matches!(**n, "water" | "shore")).all(|n| send(n, art::weather(n, 512)));
        });
        let material = load_material(ShaderSource::Glsl { vertex: VERTEX, fragment: FRAGMENT }, MaterialParams {
            textures: (0..4).map(|i| format!("S{i}")).collect(), uniforms: vec![UniformDesc::new("Sun", UniformType::Float4)], ..Default::default()
        }).expect("ground shader");
        Ground { look, lives: (b.town, lives), city: None, people: None, rx: Some(rx), soils: vec![], things: None, town: None, material, net: (IVec2::MAX, IVec2::ZERO, 0.0, vec![]), site: 0, yard: None, prints: vec![], trail: (0, false), walked: 0.0, puffs: vec![], view: 26.0, lens: (Vec2::ZERO, 20.0), time: 0.0 }
    }
    pub fn fits(&self, b: &Biome, lives: bool) -> bool {
        self.look == b.soils && self.lives == (b.town, lives)
    }
    pub fn loading(&self) -> bool {
        self.rx.is_some()
    }
    pub fn load(&mut self) {
        match self.rx.as_ref().map(|r| r.try_recv()) {
            Some(Ok((name, n, px))) => {
                let t = upload(n, &px);
                if name == "things" {
                    self.things = Some((t, n as f32 / 2048.0));
                } else if name == "city" {
                    self.city = Some((t, n as f32 / 2048.0));
                } else if name == "people" {
                    self.people = Some((t, n as f32 / 2048.0));
                } else if name == "town" {
                    self.town = Some((t, n as f32 / 1024.0));
                } else {
                    repeat(&t);
                    if let Some(i) = self.look.iter().position(|l| *l == name) {
                        self.material.set_texture(&format!("S{i}"), t.clone());
                    }
                    self.soils.push((name, t));
                }
            }
            Some(Err(TryRecvError::Disconnected)) => self.rx = None,
            _ => {}
        }
    }
    fn tile(&self, name: &str) -> Option<&Texture2D> {
        self.soils.iter().find(|s| s.0 == name).map(|s| &s.1)
    }

    /// Works out the ground again only when the camera has moved on by a whole square.
    fn weave(&mut self, l: &Land, low: Vec2, high: Vec2) {
        let step = if self.view > 48.0 { 5.0 } else { 3.0 };
        let from = (low / step).floor().as_ivec2();
        let size = (high / step).ceil().as_ivec2() - from + 1;
        if self.net.0 == from && self.net.1 == size && self.net.2 == step && self.site == l.site {
            return;
        }
        self.site = l.site;
        let mut v = Vec::with_capacity((size.x * size.y) as usize);
        for y in 0..size.y {
            for x in 0..size.x {
                let p = (from + ivec2(x, y)).as_vec2() * step;
                v.push((l.soil(p), l.depth(p)));
            }
        }
        self.net = (from, size, step, v);
    }
    /// Draws the net with one colour per corner. `None` leaves a square out when all its corners have none.
    fn cover(&self, r: &Render, cam: Vec2, zoom: f32, tile: f32, slide: Vec2, t: Option<&Texture2D>, color: impl Fn(&([f32; 4], f32)) -> Option<Color>) {
        let (from, size, step, all) = &self.net;
        // Counted from a whole number of pictures, or far from the ship the picture would tremble
        let near = (cam / tile / 100.0).floor() * tile * 100.0;
        let rows = (4900 / 6 / (size.x - 1).max(1)).clamp(1, 60);
        let mut y0 = 0;
        while y0 < size.y - 1 {
            let y1 = (y0 + rows).min(size.y - 1);
            let mut vertices = Vec::with_capacity(((y1 - y0 + 1) * size.x) as usize);
            let mut indices = vec![];
            for y in y0..=y1 {
                for x in 0..size.x {
                    let c = color(&all[(y * size.x + x) as usize]);
                    let p = (*from + ivec2(x, y)).as_vec2() * *step;
                    vertices.push(Vertex::new2(((p - cam) * zoom + r.size * 0.5).extend(0.0), (p - near) / tile + slide, c.unwrap_or(Color::new(0.0, 0.0, 0.0, 0.0))));
                    if y < y1 && x < size.x - 1 {
                        let at = |dx: i32, dy: i32| &all[((y + dy) * size.x + x + dx) as usize];
                        if [at(0, 0), at(1, 0), at(0, 1), at(1, 1)].into_iter().any(|n| color(n).is_some()) {
                            let i = ((y - y0) * size.x + x) as u16;
                            let w = size.x as u16;
                            indices.extend([i, i + 1, i + w, i + 1, i + w + 1, i + w]);
                        }
                    }
                }
            }
            if !indices.is_empty() {
                draw_mesh(&Mesh { vertices, indices, texture: t.cloned() });
            }
            y0 = y1;
        }
    }

    /// Paved streets between the blocks of a town, and the one road of a journey over land.
    fn streets(&self, r: &Render, l: &Land, cam: Vec2, zoom: f32, day: f32) {
        let half = r.size / zoom * 0.5;
        let (low, high) = (cam - half, cam + half);
        let at = |p: Vec2| (p - cam) * zoom + r.size * 0.5;
        let strip = |mid: f32, wide: f32, across: bool, c: Color| {
            let (a, b) = if across { (vec2(low.x, mid - wide * 0.5), vec2(high.x, mid + wide * 0.5)) } else { (vec2(mid - wide * 0.5, low.y), vec2(mid + wide * 0.5, high.y)) };
            let (a, b) = (at(a), at(b));
            draw_rectangle(a.x, a.y, b.x - a.x, b.y - a.y, c);
        };
        let town = l.biome.town;
        let lines = |a: f32, b: f32| ((a / BLOCK).floor() as i32..=(b / BLOCK).ceil() as i32).map(|i| i as f32 * BLOCK);
        if !town && l.city.is_some() {
            // A highway
            strip(0.0, 13.5, true, ink([0.20 * day, 0.20 * day, 0.20 * day], 0.55));
            strip(0.0, 10.4, true, ink([0.17 * day, 0.18 * day, 0.20 * day], 0.97));
            let paint = ink([0.75 * day, 0.72 * day, 0.60 * day], 0.8);
            for y in [-4.7, 4.7] { strip(y, 0.16, true, paint) }
            for n in (low.x / 7.0).floor() as i32..=(high.x / 7.0).ceil() as i32 {
                let p = at(vec2(n as f32 * 7.0, -0.1));
                draw_rectangle(p.x, p.y, 3.2 * zoom, 0.2 * zoom, paint);
                if n % 5 == 0 {
                    let side = if n % 2 == 0 { 6.2 } else { -6.2 };
                    r.dab(art::GLOW, at(vec2(n as f32 * 7.0, side)), Vec2::splat(13.0 * zoom), 0.0, light([0.75, 0.9, 1.0], 0.50 * (1.35 - day)));
                }
            }
            return;
        }
        if !town {
            // Worn earth with a softer rim
            for (w, a) in [(13.0, 0.10), (11.5, 0.14), (10.0, 0.16)] {
                strip(0.0, w, true, ink([0.05, 0.04, 0.03], a));
            }
            return;
        }
        if l.plan.avenues > 0 {
            return self.avenues(r, &l.plan, cam, zoom, day);
        }
        let (xs, ys): (Vec<f32>, Vec<f32>) = if l.road { (lines(low.x, high.x).collect(), lines(low.y, high.y).collect()) } else { (lines(low.x, high.x).filter(|x| *x != 0.0).collect(), lines(low.y, high.y).filter(|y| *y != 0.0).collect()) };
        for (w, c) in [(13.0, ink([0.46 * day, 0.48 * day, 0.51 * day], 0.96)), (9.0, ink([0.17 * day, 0.18 * day, 0.205 * day], 0.97))] {
            for x in &xs { strip(*x, w, false, c) }
            for y in &ys { strip(*y, w, true, c) }
        }
        let dash = ink([0.75 * day, 0.72 * day, 0.60 * day], 0.8);
        let k = zoom * 0.10;
        for x in &xs {
            for n in (low.y / 5.0).floor() as i32..=(high.y / 5.0).ceil() as i32 {
                let y = n as f32 * 5.0;
                if ys.iter().all(|v| (y + 1.0 - v).abs() > 6.0) { let p = at(vec2(*x, y)); draw_rectangle(p.x - k, p.y, k * 2.0, 2.0 * zoom, dash) }
            }
        }
        for y in &ys {
            for n in (low.x / 5.0).floor() as i32..=(high.x / 5.0).ceil() as i32 {
                let x = n as f32 * 5.0;
                if xs.iter().all(|v| (x + 1.0 - v).abs() > 6.0) { let p = at(vec2(x, *y)); draw_rectangle(p.x, p.y - k, 2.0 * zoom, k * 2.0, dash) }
            }
        }
        // Lamps at the crossings
        for x in &xs {
            for y in &ys {
                for (dx, dy) in [(-7.0, -7.0), (7.0, 7.0)] {
                    r.dab(art::GLOW, at(vec2(x + dx, y + dy)), Vec2::splat(15.0 * zoom), 0.0, light([1.0, 0.82, 0.55], 0.50 * (1.3 - day)));
                }
            }
        }
    }
    /// Streets of a town that is built around its landing field.
    fn avenues(&self, r: &Render, plan: &Town, cam: Vec2, zoom: f32, day: f32) {
        let half = r.size / zoom * 0.5;
        let (far, more) = (cam.length(), half.length() + 10.0);
        let at = |p: Vec2| (p - cam) * zoom + r.size * 0.5;
        let seen = |p: Vec2, m: f32| (p - cam).abs().cmplt(half + m).all();
        let one = std::f32::consts::TAU / plan.avenues as f32;
        // The part of the compass that is in view
        let (mid, wide) = if far > more { (cam.to_angle(), (more / far).asin()) } else { (0.0, std::f32::consts::PI) };
        let band = |a: Vec2, b: Vec2, side: Vec2, end: Vec2, c: Color| {
            let v = [a - side, a + side, b + end, b - end].map(at);
            draw_triangle(v[0], v[1], v[2], c);
            draw_triangle(v[0], v[2], v[3], c);
        };
        let rings: Vec<f32> = (0..=ROADS).map(Town::road).filter(|d| plan.reach(*d, plan.lean) > far - more && *d < far + more).collect();
        let lines: Vec<Vec2> = (0..plan.avenues).map(|i| Vec2::from_angle(plan.lean + i as f32 * one)).collect();
        let (near, last) = (INNER.max(far - more), plan.reach(Town::road(ROADS), plan.lean).min(far + more));
        for (w, c) in [(6.5, ink([0.46 * day, 0.48 * day, 0.51 * day], 0.96)), (4.5, ink([0.17 * day, 0.18 * day, 0.205 * day], 0.97))] {
            for d in &rings {
                // Steps of a few metres, that hit the corners at the avenues
                let k = ((one * d / 5.0).ceil() as i32).max(4);
                let step = one / k as f32;
                let (i, j) = (((mid - wide - plan.lean) / step).floor() as i32, ((mid + wide - plan.lean) / step).ceil() as i32);
                let place = |i: i32, m: f32| { let a = plan.lean + i as f32 * step; Vec2::from_angle(a) * plan.reach(d + m, a) };
                for i in i..j.min(i + k * plan.avenues as i32) {
                    let (a, b) = (place(i, 0.0), place(i + 1, 0.0));
                    if seen(a, 14.0) {
                        band(a, b, place(i, w) - a, place(i + 1, w) - b, c);
                    }
                }
            }
            if near < last {
                for u in lines.iter().filter(|u| u.dot(cam) > -more && u.perp().dot(cam).abs() < more) {
                    band(*u * near, *u * last, u.perp() * w, u.perp() * w, c);
                }
            }
        }
        let dash = ink([0.75 * day, 0.72 * day, 0.60 * day], 0.8);
        let mark = |p: Vec2, u: Vec2| if seen(p, 2.0) { band(p, p + u * 2.0, u.perp() * 0.1, u.perp() * 0.1, dash) };
        for u in &lines {
            for n in (near / 5.0) as i32..(last / 5.0) as i32 {
                let p = *u * (n as f32 * 5.0);
                if u.dot(cam) > -more && rings.iter().all(|d| ((n as f32 * 5.0 + 1.0) - plan.reach(*d, plan.lean)).abs() > 7.0) { mark(p, *u) }
            }
        }
        for d in &rings {
            let k = ((one * d / 5.0) as i32).max(4);
            for i in 0..k * plan.avenues as i32 {
                let along = i % k;
                if along as f32 * 5.0 > 7.0 && (k - along) as f32 * 5.0 > 7.0 {
                    let a = |i: f32| { let a = plan.lean + i * one / k as f32; Vec2::from_angle(a) * plan.reach(*d, a) };
                    let p = a(i as f32);
                    if seen(p, 2.0) { mark(p, (a(i as f32 + 0.4) - p).normalize_or(Vec2::X)) }
                }
            }
            // Lamps at the crossings
            for u in &lines {
                for k in [-1.0, 1.0] {
                    let p = *u * (plan.reach(*d, plan.lean) + 7.5 * k) + u.perp() * 7.5 * k;
                    if seen(p, 9.0) { r.dab(art::GLOW, at(p), Vec2::splat(15.0 * zoom), 0.0, light([1.0, 0.82, 0.55], 0.50 * (1.3 - day))) }
                }
            }
        }
    }
    /// The ground around the rooms of a land station, with the pad below the ship at `berth`.
    pub fn around(&mut self, r: &Render, g: &Game, cam: Vec2, zoom: f32, berth: Vec2, dt: f32) {
        let Mode::Docked(p) = g.mode else { return };
        let b = &g.sys.bodies[p];
        let Some(biome) = g.below(b.parent) else { return };
        if self.yard.as_ref().is_none_or(|l| l.gate != Some(p)) {
            let mut l = Land::new(b.parent, b.seed, biome, 1.0, 1.0);
            l.gate = Some(p);
            if biome.town { l.populate(b.faction) }
            self.yard = Some(Box::new(l));
        }
        let Some(mut l) = self.yard.take() else { return };
        self.time += dt;
        self.view = r.size.y / zoom;
        let half = r.size / zoom * 0.5;
        self.weave(&l, cam - half, cam + half);
        let sun = biome.light.map(|c| c * 0.62);
        if self.soils.iter().filter(|s| self.look.contains(&s.0)).count() == 4 {
            gl_use_material(&self.material);
            self.material.set_uniform("Sun", vec4(sun[0], sun[1], sun[2], 1.0));
            self.cover(r, cam, zoom, TILE, Vec2::ZERO, None, |c| Some(Color::new(c.0[0], c.0[1], c.0[2], c.0[3])));
        }
        r.begin();
        let v = View { r, cam, zoom, low: cam - half, high: cam + half, sun, day: 0.7 };
        if let (true, Some(mut c), Some(d)) = (biome.town, l.city.take(), g.deck.as_deref()) {
            // The town goes on around the station. Nobody out there takes notice of the pilot behind the walls
            c.step(crate::city::Guest { pos: cam, vel: Vec2::ZERO, half: -9.0, foot: false }, false, dt);
            let free = |p: Vec2, far: f32| p.distance(berth) > 34.0 + far && !d.slabs.iter().any(|s| { let b = s.bounds; p.x > b.x - far && p.y > b.y - far && p.x < b.x + b.w + far && p.y < b.y + b.h + far && s.shape.grown(far).contains(p) });
            self.paving(&v, &l);
            self.streets(r, &l, cam, zoom, v.day);
            self.corners(&v, &l, &c);
            self.roofs(&v, &l, &free);
            self.traffic(&v, &l, &c);
            self.sky(&v, &c);
            l.city = Some(c);
        }
        if let (Some((sheet, fine)), Some(c)) = (&self.things, art::thing("pad")) {
            let s = 52.0 * zoom;
            let q = (berth - cam) * zoom + r.size * 0.5 - s * 0.5;
            draw_texture_ex(sheet, q.x, q.y, ink(sun, 1.0), DrawTextureParams { dest_size: Some(Vec2::splat(s)), source: Some(Rect::new(c.x * fine, c.y * fine, c.w * fine, c.h * fine)), ..Default::default() });
        }
        self.yard = Some(l);
    }

    pub fn draw(&mut self, r: &Render, g: &Game, dt: f32) {
        let Some(l) = g.land.as_deref().or(g.trek.as_ref().map(|t| &*t.scene)) else { return };
        self.time += dt;
        let want = if l.on_foot { if l.biome.town { 32.0 } else { 22.0 } } else { 46.0 + l.vel.length() * 1.2 };
        self.view += (want - self.view) * (1.0 - (-dt * 2.0).exp());
        let zoom = r.size.y / self.view;
        let look = if l.on_foot { l.vel * 0.6 } else { l.vel * 0.7 };
        let cam = l.pos + look;
        self.lens = (cam, zoom);
        let half = r.size / zoom * 0.5;
        let (low, high) = (cam - half, cam + half);
        self.weave(l, low, high);
        let at = |p: Vec2| (p - cam) * zoom + r.size * 0.5;

        // The hour of the day belongs to the landing site: many places lie in dusk
        let u = |n: u64| (derive(l.site, 60 + n) & 255) as f32 / 255.0;
        let day = if l.city.is_some() { 0.80 + 0.20 * u(0) } else { 0.52 + 0.48 * u(0).powf(0.8) };
        let sun = l.biome.light.map(|c| c * day);
        let tint = |c: [f32; 3], k: f32| ink([c[0] * sun[0] * k, c[1] * sun[1] * k, c[2] * sun[2] * k].map(|v| v.min(1.0)), 1.0);

        if self.soils.iter().filter(|s| self.look.contains(&s.0)).count() == 4 {
            gl_use_material(&self.material);
            self.material.set_uniform("Sun", vec4(sun[0], sun[1], sun[2], 1.0));
            self.cover(r, cam, zoom, TILE, Vec2::ZERO, None, |c| Some(Color::new(c.0[0], c.0[1], c.0[2], c.0[3])));
        }
        r.begin();
        let v = View { r, cam, zoom, low, high, sun, day };
        if l.biome.town { self.paving(&v, l) }
        if let (Some((color, _)), Some(t)) = (l.biome.water, self.tile("water")) {
            // Two layers that move against each other never look the same twice
            let w = color.map(|c| c * (0.6 + 0.6 * day));
            self.cover(r, cam, zoom, 20.0, vec2(self.time * 0.012, self.time * 0.007), None, |c| (c.1 > 0.0).then(|| ink(w, (0.35 + c.1 * 0.55).min(0.97))));
            self.cover(r, cam, zoom, 20.0, vec2(self.time * 0.012, self.time * 0.007), Some(t), |c| (c.1 > 0.0).then(|| light(l.biome.light.map(|v| v * day), (c.1 * 0.8).min(0.30))));
            self.cover(r, cam, zoom, 31.0, vec2(-self.time * 0.009, self.time * 0.011), Some(t), |c| (c.1 > 0.0).then(|| light(l.biome.haze.map(|v| v * day), (c.1 * 0.8).min(0.35))));
            if let Some(t) = self.tile("shore") {
                self.cover(r, cam, zoom, 16.0, Vec2::splat((self.time * 0.35).sin() * 0.02), Some(t), |c| { let k = 1.0 - ((c.1 - 0.05) / 0.28).abs(); (k > 0.0).then(|| light(l.biome.light.map(|v| v * day), k * 0.55)) });
            }
        }

        if l.biome.town || l.road {
            self.streets(r, l, cam, zoom, day);
        }
        if let Some(c) = &l.city { self.corners(&v, l, c) }

        let Some((sheet, fine)) = self.things.clone() else { return };
        let stamp = |name: &str, p: Vec2, size: f32, turn: f32, color: Color| {
            let Some(c) = art::thing(name) else { return };
            let (q, s) = (at(p), size * zoom);
            if q.x < -s || q.y < -s || q.x > r.size.x + s || q.y > r.size.y + s {
                return;
            }
            draw_texture_ex(&sheet, q.x - s * 0.5, q.y - s * 0.5, color, DrawTextureParams { dest_size: Some(Vec2::splat(s)), source: Some(Rect::new(c.x * fine, c.y * fine, c.w * fine, c.h * fine)), rotation: turn, ..Default::default() });
        };
        let home = |t: &Thing, off: Vec2, color: Color| {
            let Some((sheet, fine)) = &self.town else { return };
            let (c, q, s) = (art::home(t.look as usize), at(t.pos + off), t.size * 0.914 * zoom);
            if q.x > -s && q.y > -s && q.x < r.size.x + s && q.y < r.size.y + s {
                draw_texture_ex(sheet, q.x - s * 0.5, q.y - s * 0.5, color, DrawTextureParams { dest_size: Some(Vec2::splat(s)), source: Some(Rect::new(c.x * fine, c.y * fine, c.w * fine, c.h * fine)), rotation: t.turn, ..Default::default() });
            }
        };
        let shadow = ink([0.0; 3], 0.30 + 0.35 * day);

        // Steps and tracks; those of another place do not belong here
        if self.trail != (l.site, l.road) {
            self.trail = (l.site, l.road);
            self.prints.clear();
            self.puffs.clear();
        }
        if l.on_foot && l.steps - self.walked > 0.75 || !l.on_foot && l.steps - self.walked > 0.9 {
            self.walked = l.steps;
            let side = Vec2::from_angle(l.face).perp();
            let left = ((l.steps / 0.75) as i32 % 2) as f32 * 2.0 - 1.0;
            if l.on_foot {
                self.prints.push((l.pos + side * left * 0.22, l.face, true));
            } else {
                self.prints.extend([-1.25, 1.25].map(|k| (l.pos + side * k, l.face, false)));
                if l.vel.length() > 6.0 {
                    self.puffs.push((l.pos - Vec2::from_angle(l.face) * 1.8, -l.vel * 0.08 + side * (left * 0.6), 0.0));
                }
            }
            let n = self.prints.len().saturating_sub(260);
            self.prints.drain(..n);
        }
        if l.steps < self.walked {
            self.walked = l.steps;
        }
        for (i, (p, a, foot)) in self.prints.iter().enumerate() {
            let k = 0.32 * ((i + 260 - self.prints.len()) as f32 / 90.0).min(1.0);
            r.dab(art::DOT, at(*p), if *foot { vec2(0.42, 0.20) } else { vec2(1.0, 0.42) } * zoom, *a, ink([0.0; 3], k));
        }

        let things = l.things(low, high);
        let flat = |w: What| matches!(w, What::Crater | What::Vent);
        for t in &things {
            if t.what == What::House {
                // Tall: the shadow is the shape itself, pushed away from the light
                for k in 1..4 {
                    home(t, vec2(1.1, 1.5) * k as f32, ink([0.0, 0.01, 0.03], if l.city.is_some() { 0.17 } else { 0.28 }));
                }
            } else if t.street() {
                self.furniture(&v, t, Some(shadow));
            } else if !flat(t.what) {
                stamp(&format!("{}_shadow", t.picture()), t.pos, t.canvas(), t.lean(), shadow);
            }
        }
        for t in &things {
            let color = match t.what {
                What::Stone | What::Boulder => tint(l.biome.stone, 1.5),
                What::Crater => ink([1.0; 3].map(|c| c * day), 0.62),
                What::Plant => tint(l.biome.plant.unwrap_or([0.6; 3]), 1.75),
                What::Lode => tint([1.0, 0.78, 0.50], 1.7),
                What::House if l.city.is_some() => tint([1.0, 1.02, 1.06], 1.42),
                _ => tint([1.0; 3], 1.12),
            };
            if t.what == What::House {
                home(t, Vec2::ZERO, color);
            } else if t.street() {
                self.furniture(&v, t, None);
            } else {
                stamp(&t.picture(), t.pos, t.canvas(), t.lean(), color);
            }
            let beat = 0.5 + 0.5 * (self.time * 0.9 + (t.id & 15) as f32).sin();
            match t.what {
                What::Growth => r.dab(art::GLOW, at(t.pos), Vec2::splat(t.size * 1.7 * zoom), 0.0, light([0.35, 0.95, 0.75], 0.18 + 0.25 * beat)),
                What::Monolith | What::Circle => r.dab(art::GLOW, at(t.pos), Vec2::splat(t.size * 1.1 * zoom), 0.0, light([0.62, 0.35, 1.0], 0.10 + 0.22 * beat)),
                What::Camp | What::Lab | What::Mine => r.dab(art::GLOW, at(t.pos), Vec2::splat(t.size * 0.9 * zoom), 0.0, light([1.0, 0.72, 0.4], 0.28 * (1.2 - day))),
                What::Lode => r.dab(art::GLOW, at(t.pos + vec2((t.id & 7) as f32 - 3.5, (t.id >> 3 & 7) as f32 - 3.5) * 0.12 * t.size), Vec2::splat(t.size * 0.5 * zoom), 0.0, light([1.0, 0.85, 0.5], 0.75 * beat.powi(6))),
                What::House => {
                    for n in 0..3 {
                        let p = t.pos + vec2(((t.id >> (n * 4) & 15) as f32 / 15.0 - 0.5) * t.size * 0.8, t.size * (0.42 - 0.84 * (n % 2) as f32));
                        r.dab(art::GLOW, at(p), Vec2::splat(7.0 * zoom), 0.0, light([1.0, 0.76, 0.45], 0.42 * (1.25 - day)));
                    }
                }
                What::Vein => r.dab(art::GLOW, at(t.pos), Vec2::splat(t.size * 1.2 * zoom), 0.0, light([0.5, 0.8, 1.0], 0.10 + 0.10 * beat)),
                What::Vent => {
                    let phase = ((l.time + (t.id & 15) as f32) * 0.35).fract();
                    r.dab(art::GLOW, at(t.pos), Vec2::splat(t.size * 0.8 * zoom), 0.0, light([1.0, 0.42, 0.15], 0.35));
                    if phase > 0.60 {
                        for k in 0..4 {
                            let a = (phase - 0.60) * 2.5 - k as f32 * 0.12;
                            if a > 0.0 {
                                let p = t.pos + vec2(1.6 * a + (k as f32 * 2.1).sin() * 0.7, -2.6 * a);
                                r.dab(art::SMOKE, at(p), Vec2::splat((2.0 + 7.0 * a) * zoom), k as f32 + a, ink([0.75, 0.70, 0.64].map(|c| c * day), (0.55 * (1.0 - a)).max(0.0)));
                            }
                        }
                    }
                }
                _ => {}
            }
        }

        if let Some(c) = &l.city {
            if l.on_foot {
                let near = l.doorstep().map(|t| t.id);
                for t in things.iter().filter(|t| t.what == What::House) { self.doorway(&v, l, t, near == Some(t.id)) }
            }
            self.traffic(&v, l, c);
        }

        // The ship itself if it is small enough to stand here, otherwise its lander
        let me = g.me();
        let long = me.spec().length;
        if l.gate.is_some() {
            stamp("gate_shadow", GATE, 26.0, 0.0, shadow);
            stamp("gate", GATE, 26.0, 0.0, tint([1.0; 3], 1.2));
            let beat = 0.5 + 0.5 * (self.time * 1.8).sin();
            r.dab(art::GLOW, at(GATE + vec2(0.0, 8.6)), vec2(9.0, 5.0) * zoom, 0.0, light([1.0, 0.8, 0.45], 0.35 + 0.25 * beat));
        }
        if !l.road {
            stamp("pad_shadow", Vec2::ZERO, 44.0, 0.0, shadow);
            stamp("pad", Vec2::ZERO, 44.0, 0.0, tint([0.8; 3], 1.0));
        }
        if l.road {
            // The ship flies ahead
        } else if long <= 60.0 {
            r.ship_at(me.class(), me.faction(), at(vec2(1.6, 2.2)), long * zoom, std::f32::consts::FRAC_PI_2, ink([0.0; 3], 0.45));
            r.ship_at(me.class(), me.faction(), at(Vec2::ZERO), long * zoom, std::f32::consts::FRAC_PI_2, tint([1.0; 3], 1.15));
        } else {
            let name = match me.faction() { Faction::Human => "lander_human", Faction::Augmented => "lander_augmented", Faction::Synthetic => "lander_synthetic" };
            stamp(&format!("{name}_shadow"), Vec2::ZERO, 16.0, 0.0, shadow);
            stamp(name, Vec2::ZERO, 16.0, 0.0, tint([1.0; 3], 1.15));
        }
        if !l.road && (self.time * 0.6).fract() < 0.1 {
            r.dab(art::GLOW, at(vec2(0.0, 9.0)), Vec2::splat(5.0 * zoom), 0.0, light([1.0, 0.35, 0.25], 1.0));
        }

        // Vehicle, suits and whoever fights them
        let quarter = std::f32::consts::FRAC_PI_2;
        let (rover, face) = if l.on_foot { (l.rover, l.rover_face) } else { (l.pos, l.face) };
        let (name, wide) = (l.ride.key(), match l.ride { Vehicle::Rover => 7.0, Vehicle::Bike => 4.6, Vehicle::Crawler => 9.6, Vehicle::Skiff => 7.8 });
        // What floats throws its shadow further away
        let lift = if matches!(l.ride, Vehicle::Bike | Vehicle::Skiff) { 1.7 } else { 1.0 };
        stamp(name, rover + vec2(0.5, 0.7) * lift, wide, face + quarter, ink([0.0; 3], 0.5));
        if !l.on_foot {
            let ahead = Vec2::from_angle(face);
            for lamp in [-0.55, 0.55] {
                r.dab(art::GLOW, at(rover + ahead * (6.0 + wide * 0.5) + ahead.perp() * lamp * wide * 0.42), vec2(19.0, 7.5) * zoom, face, light([1.0, 0.94, 0.8], 0.42 * (1.25 - day)));
            }
            if lift > 1.0 {
                r.dab(art::GLOW, at(rover), Vec2::splat(wide * 1.5 * zoom), 0.0, light([0.35, 0.8, 1.0], 0.22 + 0.05 * (self.time * 9.0).sin()));
            }
        }
        stamp(name, rover, wide, face + quarter, tint([1.0; 3], 1.2));
        if !l.on_foot && l.ride.gun().is_some() && l.fray.hero.swing < 0.10 {
            r.dab(art::GLOW, at(rover + Vec2::from_angle(face) * 5.0), Vec2::splat(4.0 * zoom), 0.0, light([1.0, 0.55, 0.95], 1.0));
        }
        let gait = |steps: f32, moves: bool| if moves { ["suit_walk1", "suit_walk2", "suit_walk3", "suit_walk4"][(steps / 0.42) as usize % 4] } else { "suit" };
        // The layers of weapons and armour count in metres of the person, who is 2.4 m of canvas, or 1.6 m for a weapon
        let layer = |name: &str, p: Vec2, grow: f32, turn: f32, c: Color| if !name.is_empty() { stamp(name, p, grow * if name.starts_with("arm_") { 1.6 } else { 2.4 }, turn, c) };
        for f in &l.fray.fighters {
            let friend = f.side == Side::Friend;
            let machine = f.kind == Kind::Machine;
            let (name, wide) = if machine { ("drone", 2.4) } else { (gait(f.steps, f.vel.length() > 0.4), 3.1) };
            stamp(name, f.pos + vec2(0.28, 0.42) * if machine { 2.0 } else { 1.0 }, wide, f.face + quarter, ink([0.0; 3], 0.5));
            r.dab(art::RING, at(f.pos), Vec2::splat(2.7 * zoom), 0.0, light(if friend { [0.35, 0.95, 0.85] } else { [1.0, 0.25, 0.2] }, 0.75));
            let c = if f.hurt < 0.12 { WHITE } else { tint(if friend { [0.80, 1.0, 1.0] } else if machine { [0.85, 0.72, 1.0] } else { [1.0, 0.62, 0.52] }, 1.5) };
            held(r, &layer, &at, zoom, f.pos, f.face, f.arm, f.swing, 1.35, tint([1.0; 3], 1.5));
            stamp(name, f.pos, wide, f.face + quarter, c);
            layer(wear(f.armor), f.pos, 1.35, f.face + quarter, c);
            if !friend {
                bar(at(f.pos - vec2(0.0, 1.35)), 1.5 * zoom, f.health / f.full);
            }
        }
        if l.on_foot {
            let ahead = Vec2::from_angle(l.face);
            r.dab(art::GLOW, at(l.pos + ahead * 4.4), vec2(10.0, 5.0) * zoom, l.face, light([0.9, 0.96, 1.0], 0.40 * (1.25 - day)));
            let name = gait(l.steps, l.vel.length() > 0.5);
            // In a town with good air nobody needs a suit
            let hurt = l.fray.hero.hurt < 0.12;
            let c = if hurt { Color::new(1.0, 0.5, 0.4, 1.0) } else { tint([1.0; 3], 1.55) };
            let step = if l.vel.length() > 0.5 { [0, 1, 0, 3][(l.steps / 0.42) as usize % 4] } else { 0 };
            let light_clothes = l.city.is_some() && l.biome.town && l.biome.breathable && self.pilot(&v, g.life.crew.commander.faction, l.pos, l.face, step, c);
            if !light_clothes { stamp(name, l.pos + vec2(0.28, 0.42), 3.1, l.face + quarter, ink([0.0; 3], 0.5)) }
            if l.fray.foes() > 0 {
                held(r, &layer, &at, zoom, l.pos, l.face, g.kit.arm(), l.fray.hero.swing, 1.35, tint([1.0; 3], 1.5));
            }
            // A little larger than life, or nobody would find it on a small screen
            if !light_clothes {
                stamp(name, l.pos, 3.1, l.face + quarter, c);
                layer(wear(g.kit.armor), l.pos, 1.35, l.face + quarter, tint([1.0; 3], 1.5));
            }
        }
        flashes(r, &at, zoom, &l.fray);
        if let Some((t, _)) = &l.work {
            let a = self.time * 9.0;
            r.dab(art::GLOW, at(t.pos + Vec2::from_angle(a) * t.size * 0.12), Vec2::splat(2.4 * zoom * (0.8 + 0.3 * (a * 3.1).sin())), 0.0, light([1.0, 0.8, 0.45], 1.0));
        }
        self.puffs.retain_mut(|p| {
            p.2 += dt;
            p.0 += p.1 * dt;
            p.2 < 1.6
        });
        for (p, _, age) in &self.puffs {
            r.dab(art::SMOKE, at(*p), Vec2::splat((1.6 + 3.4 * age) * zoom), *age, ink(l.biome.stone.map(|c| c * day), 0.42 * (1.0 - age / 1.6)));
        }

        if let Some(c) = &l.city { self.sky(&v, c) }

        // Shadows of clouds, mist and what the wind carries
        let wind = vec2(0.8, 0.35);
        let screen = |t: &Texture2D, metres: f32, slide: Vec2, color: Color, squash: Vec2| {
            let p = (low + slide) / metres;
            let p = p - p.floor();
            let s = r.size / zoom / metres;
            let v = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)].map(|(x, y)| Vertex::new2((vec2(x, y) * r.size).extend(0.0), (p + vec2(x, y) * s) * squash, color)).to_vec();
            draw_mesh(&Mesh { vertices: v, indices: vec![0, 1, 2, 0, 2, 3], texture: Some(t.clone()) });
        };
        let storm = l.storm();
        if l.biome.fog > 0.05 {
            if let Some(t) = self.tile("cloud") {
                screen(t, 230.0, -wind * self.time * 3.0, ink([0.0; 3], 0.34), Vec2::ONE);
            }
            if let Some(t) = self.tile("fog") {
                let haze = l.biome.haze.map(|c| c * (0.5 + 0.7 * day));
                screen(t, 74.0, -wind * self.time * (1.0 + 3.0 * l.biome.wind), ink(haze, 0.55 * l.biome.fog), Vec2::ONE);
                screen(t, 121.0, -vec2(0.4, -0.7) * self.time * 1.3, ink(haze, 0.45 * l.biome.fog + 0.4 * storm), Vec2::ONE);
            }
        }
        if storm > 0.02 || l.biome.soils[0] == "snow" || l.biome.soils[0] == "ice" {
            if let Some(t) = self.tile("flakes") {
                let k = storm.max(0.25 * l.biome.wind);
                let c = l.biome.light.map(|v| v * (0.5 + 0.5 * day));
                screen(t, 21.0, -vec2(9.0, 4.0) * self.time * (0.6 + 1.6 * storm), light(c, k), vec2(1.0, 1.0 + storm));
                screen(t, 33.0, -vec2(13.0, 4.5) * self.time * (0.6 + 1.6 * storm), light(c, k * 0.8), vec2(1.0, 1.0 + storm));
            }
        }
        // Something moves out there, now and then, and never comes closer
        let when = (l.time + 40.0 * u(3)) / 47.0;
        if when.fract() < 0.16 && day < 0.8 && l.city.is_none() {
            let k = (when.fract() / 0.16 * std::f32::consts::PI).sin();
            let a = (derive(l.site, when as u64) & 255) as f32 * 0.0246 + when.fract() * 1.1;
            for n in 0..3 {
                let p = l.pos + Vec2::from_angle(a + n as f32 * 0.09) * self.view * 0.62;
                r.dab(art::GLOW, at(p), Vec2::splat(1.8 * zoom), 0.0, light([0.7, 0.85, 1.0], 0.7 * k));
            }
        }
        // Dark at the edges: the lamp reaches only so far
        let dark = (0.98 - day * 0.72).clamp(0.12, 0.86) * if l.city.is_some() { 0.4 } else { 1.0 };
        self.gloom(r, at(l.pos), dark, l.biome.haze);

        if l.pulse < 3.4 {
            let s = l.pulse * 150.0 * 2.0 * zoom;
            let k = 1.0 - l.pulse / 3.4;
            r.dab(art::RING, at(l.pos), Vec2::splat(s), 0.0, light([0.4, 0.95, 0.9], k * 0.8));
        }
    }

    /// A ring of darkness that starts beyond the reach of the lamp.
    fn gloom(&self, r: &Render, mid: Vec2, k: f32, haze: [f32; 3]) {
        const N: u16 = 40;
        let (near, far) = (r.size.y * 0.24, r.size.length() * 0.72);
        let c = |a: f32| ink(haze.map(|v| v * 0.10), a);
        let (mut vertices, mut indices) = (vec![], vec![]);
        for i in 0..N {
            let d = Vec2::from_angle(i as f32 / N as f32 * std::f32::consts::TAU);
            for (r, a) in [(near, 0.0), (near + (far - near) * 0.34, k * 0.62), (far, k), (far * 2.2, k)] {
                vertices.push(Vertex::new2((mid + d * r).extend(0.0), Vec2::ZERO, c(a)));
            }
            for j in 0..3 {
                let (a, b) = (i * 4 + j, (i + 1) % N * 4 + j);
                indices.extend([a, a + 1, b, b, a + 1, b + 1]);
            }
        }
        draw_mesh(&Mesh { vertices, indices, texture: None });
    }
}
