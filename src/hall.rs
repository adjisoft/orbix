//! Draws the rooms of `deck.rs` from above: floors and walls with baked lamp light, furniture with its shadows, people,
//! and space beyond the windows. Drawn on the world canvas, so it follows the picture quality.

use crate::arms::{Arm, Armor, Fray, Kind as Who, Side};
use crate::art;
use crate::deck::{Deck, Folk, Pose, Room, Site, Slab, Tile};
use crate::game::Game;
use crate::galaxy::Kind;
use crate::ground::Ground;
use crate::kinds::{Faction, Hull};
use crate::perf::Quality;
use crate::render::{ink, light, repeat, upload, Render};
use crate::shape::Shape;
use macroquad::prelude::*;
use std::f32::consts::FRAC_PI_2;
use std::sync::mpsc::{channel, Receiver, TryRecvError};

/// Height of the view in metres.
const VIEW: f32 = 14.5;
/// The most that is shown of a long ship at once, metres from top to bottom.
const LARGEST: f32 = 120.0;
/// People are drawn larger than life, so that they stay readable on a phone.
const GROWN: f32 = 1.35;
/// Metres that one picture of a floor covers.
const TILE: f32 = 8.0;
const SHEET: f32 = 2048.0;

pub struct Hall {
    site: Option<Site>,
    faction: Faction,
    rx: Option<Receiver<(&'static str, usize, Vec<u8>)>>,
    floors: Vec<(&'static str, Texture2D)>,
    sheet: Option<(Texture2D, f32)>,
    /// Machines.
    city: Option<(Texture2D, f32)>,
    /// The ship of the player: which one, and its picture.
    hull: (Hull, Faction),
    berth: Option<Texture2D>,
    /// How bright each room is right now.
    dim: Vec<f32>,
    pub cam: Vec2,
    shook: Vec2,
    pub zoom: f32,
    pub(crate) time: f32,
}

fn floor_name(f: Faction) -> &'static str {
    ["floor_human", "floor_augmented", "floor_synthetic"][f as usize]
}
fn person(f: Faction, look: u8, step: usize) -> String {
    format!("{}{look}_{step}", f.key())
}
/// The picture of somebody: walking, sitting, lying, working or talking.
fn posed(f: &Folk) -> String {
    let what = match f.pose {
        Pose::Sit => "sit",
        Pose::Lie => "lie",
        Pose::Work => "work",
        Pose::Talk => "talk",
        Pose::Stand => return person(f.faction, f.look, stride(f.steps, f.moving)),
    };
    format!("{}{}_{what}", f.faction.key(), f.look)
}
fn stride(steps: f32, moving: bool) -> usize {
    if moving { [0, 1, 0, 3][(steps / 0.36) as usize % 4] } else { 0 }
}

/// Triangles that go to the graphics chip together.
#[derive(Default)]
struct Batch { v: Vec<Vertex>, i: Vec<u16> }

impl Batch {
    fn quad(&mut self, q: [(Vec2, Vec2, Color); 4], t: Option<&Texture2D>) {
        if self.i.len() > 4700 {
            self.flush(t);
        }
        let n = self.v.len() as u16;
        self.v.extend(q.map(|(p, uv, c)| Vertex::new2(p.extend(0.0), uv, c)));
        self.i.extend([n, n + 1, n + 2, n, n + 2, n + 3]);
    }
    fn flush(&mut self, t: Option<&Texture2D>) {
        if !self.i.is_empty() {
            draw_mesh(&Mesh { vertices: std::mem::take(&mut self.v), indices: std::mem::take(&mut self.i), texture: t.cloned() });
        }
    }
}

impl Hall {
    pub fn new(faction: Faction, hull: (Hull, Faction), q: &Quality) -> Hall {
        let (tx, rx) = channel();
        let (fine, sheet) = if q.atlas > 1024 { (512, 2048) } else { (256, 1024) };
        let ship = format!("{}_{}", hull.0.name().to_lowercase(), hull.1.key());
        std::thread::spawn(move || {
            let send = |name: &'static str, p: Option<(usize, Vec<u8>)>| p.is_none_or(|(n, px)| tx.send((name, n, px)).is_ok());
            let _ = [floor_name(faction), "wall", "floor_hangar", "floor_lounge"].iter().all(|n| send(n, art::floor(n, fine))) && send("props", Some(art::props(sheet))) && send("city", Some(art::city(sheet))) && send("hull", art::hull(&ship, fine * 2));
        });
        Hall { site: None, faction, hull, berth: None, rx: Some(rx), floors: vec![], sheet: None, city: None, dim: vec![], cam: Vec2::ZERO, shook: Vec2::ZERO, zoom: 1.0, time: 0.0 }
    }
    pub fn fits(&self, d: &Deck, hull: (Hull, Faction)) -> bool {
        self.faction == d.faction && self.hull == hull
    }
    pub fn loading(&self) -> bool {
        self.rx.is_some()
    }
    pub fn load(&mut self) {
        match self.rx.as_ref().map(|r| r.try_recv()) {
            Some(Ok((name, n, px))) => {
                let t = upload(n, &px);
                if name == "props" {
                    self.sheet = Some((t, n as f32 / SHEET));
                } else if name == "city" {
                    self.city = Some((t, n as f32 / SHEET));
                } else if name == "hull" {
                    self.berth = Some(t);
                } else {
                    repeat(&t);
                    self.floors.push((name, t));
                }
            }
            Some(Err(TryRecvError::Disconnected)) => self.rx = None,
            _ => {}
        }
    }

    /// The light on a floor. Lamps hang in rows; rooms that one cannot see into are dim, and damaged ones flicker.
    fn lit_on(&self, d: &Deck, s: &Slab, p: Vec2) -> [f32; 3] {
        let size = s.shape.size();
        let gap = if s.swift { 30.0 } else { 7.5 };
        let q = s.shape.place(p);
        let off = |k: f32, long: f32| { let n = (long / gap).round().max(1.0); ((k * n).rem_euclid(1.0) - 0.5) * long / n };
        let far = vec2(off(q.x, size.x), off(q.y, size.y)).length() / if s.swift { 14.0 } else { 7.6 };
        let k = 0.26 + 0.74 * (1.0 - (far * far).min(1.0)).powi(2);
        let (c, tint, dim) = (d.zones[s.zone].room.lamp(), d.faction.color(), self.dim.get(s.zone).copied().unwrap_or(1.0));
        [0, 1, 2].map(|n| ([0.13, 0.145, 0.17][n] + (c[n] * 0.84 + tint[n] * 0.16) * k * 0.96) * dim)
    }
    /// The light where a place belongs to this floor, and perhaps to others: streets that cross share their lamps.
    fn lit_in(&self, d: &Deck, s: &Slab, p: Vec2) -> [f32; 3] {
        let c = self.lit_on(d, s, p);
        if !d.zones[s.zone].room.open() {
            return c;
        }
        d.slab(p).filter(|o| d.zones[o.zone].room.open()).map(|o| self.lit_on(d, o, p)).fold(c, |a, b| if b[1] > a[1] { b } else { a })
    }
    fn lit(&self, d: &Deck, p: Vec2) -> [f32; 3] {
        match d.slab_at(p).map(|i| &d.slabs[i]) {
            Some(s) => self.lit_in(d, s, p),
            None => [0.5, 0.53, 0.58],
        }
    }

    pub fn floor_at(&self, r: &Render, p: Vec2) -> Vec2 {
        (p - r.size * 0.5) / self.zoom + self.cam
    }
    /// Place of a point of the plan on the canvas.
    pub fn at(&self, r: &Render, p: Vec2) -> Vec2 {
        (p - self.cam) * self.zoom + r.size * 0.5
    }

    pub fn draw(&mut self, r: &Render, g: &Game, dt: f32, yard: Option<&mut Ground>) {
        let Some(d) = g.deck.as_deref() else { return };
        self.time += dt;
        let fresh = self.site != Some(d.site);
        self.site = Some(d.site);
        let own = matches!(d.site, Site::Own(..));
        // The own ship is cut open and shown whole, unless the pilot wants to look closer or it is far too long
        let whole = own && !r.near;
        let beam = d.bounds.h.max(d.long * 0.16);
        let all = (r.size.x * 0.95 / (d.long * 1.06)).min(r.size.y * 0.70 / beam);
        let near = r.size.y / LARGEST;
        // Whoever rides fast looks further ahead
        let ride = if d.vel.length() > 7.0 { 1.0 + (d.vel.length() - 7.0) / 34.0 } else { 1.0 };
        let want = if whole { all.max(near) } else { r.size.y / (VIEW * ride).min(88.0) };
        let mid = if whole && all >= near { vec2(0.0, r.size.y * 0.012 / all) } else if whole { d.pos + vec2(0.0, 2.0) } else { d.pos + d.vel * 0.22 };
        if fresh {
            (self.zoom, self.cam, self.shook) = (want, mid, Vec2::ZERO);
        }
        self.zoom *= (want / self.zoom).powf(1.0 - (-dt * if ride > 1.0 { 2.2 } else { 4.0 }).exp());
        // A jolt moves the picture for one frame only
        self.cam -= std::mem::take(&mut self.shook);
        // A tram may not leave the picture behind
        self.cam += (mid - self.cam) * (1.0 - (-dt * (7.0 + d.vel.length() * 0.25)).exp());
        self.shook = r.jolt / self.zoom;
        self.cam += self.shook;
        let here = d.zone(d.pos);
        self.dim = d.zones.iter().enumerate().map(|(i, z)| {
            // Nobody sees through walls: closed rooms are dim until one enters
            let far = z.door.filter(|_| !whole && Some(i) != here).map_or(0.0, |q| ((q.distance(d.pos) - 2.0) / 5.0).clamp(0.0, 1.0));
            (1.0 - 0.5 * far) * if own { lamps(g, i, self.time) } else { 1.0 }
        }).collect();
        let zoom = self.zoom;
        // People stay readable however small the ship is drawn
        let grown = (GROWN * (r.size.y * 0.030 / (1.35 * zoom)).max(1.0)).min(if whole { 5.0 } else { 1.8 });
        let half = r.size / zoom * 0.5;
        let (low, high) = (self.cam - half, self.cam + half);
        let ground = yard.is_some();
        if let Some(yard) = yard {
            let pad = d.berth.map_or(d.zones[0].hub, |(p, out)| p + out * (g.me().class().length() * 0.5 + 6.0));
            yard.around(r, g, self.cam, self.zoom, pad, dt);
        }
        self.outside(r, g, d, ground);
        let shade = |c: [f32; 3], k: f32| ink(c.map(|v| (v * k).min(1.0)), 1.0);

        // Plating, walls and floors, each a little smaller than the one before. Where floors meet there is no wall
        let view = Rect::new(low.x, low.y, high.x - low.x, high.y - low.y);
        let mut seen: Vec<usize> = d.in_view(low, high);
        // Streets over the thresholds of rooms, and the hangar over the ends of the streets
        seen.sort_by_key(|i| { let room = d.zones[d.slabs[*i].zone].room; (if room == Room::Hangar { 2 } else { room.open() as u8 }, *i) });
        let find = |n: &str| self.floors.iter().find(|f| f.0 == n).map(|f| f.1.clone());
        let step = (view.h / 13.0).max(1.2);
        if let Some(t) = find("wall") {
            if let Site::Own(hull, faction) = d.site {
                self.plating(r, (hull, faction), d.long, Vec2::ZERO, Vec2::X, if d.long < 100.0 { 0.18 } else { 0.42 }, &t, view);
            }
            if let Some((p, out)) = d.berth {
                // The hull of a long ship outside the lock, close to the eye
                let me = g.me();
                self.plating(r, (me.class(), me.faction()), me.class().length(), self.afloat(p, out, me.class().length(), ground), -out, 0.42, &t, view);
                self.tube(r, p, out);
            }
            let thick = if own && d.long < 100.0 { 0.17 } else { 0.5 };
            let mut b = Batch::default();
            if !own {
                for i in &seen {
                    self.pave(r, &mut b, &t, &d.slabs[*i].shape.grown(if d.slabs[*i].swift { 1.1 } else { 1.7 }), view, step * 2.0, &|_| ink([0.12, 0.13, 0.15], 1.0));
                }
            }
            for i in &seen {
                self.pave(r, &mut b, &t, &d.slabs[*i].shape.grown(thick), view, step, &|p| shade(self.lit_in(d, &d.slabs[*i], p), 0.55));
            }
            b.flush(Some(&t));
        }
        for i in &seen {
            let s = &d.slabs[*i];
            let (name, bright) = match s.floor { Tile::Floor => (floor_name(self.faction), 1.22), Tile::Hangar => ("floor_hangar", 1.22), Tile::Lounge => ("floor_lounge", 1.15) };
            if let Some(t) = find(name) {
                let green = matches!(d.zones[s.zone].room, Room::Garden | Room::Farm);
                let mut b = Batch::default();
                self.pave(r, &mut b, &t, &s.shape, view, step, &|p| { let c = self.lit_in(d, s, p); shade(if green { [c[0] * 0.62, c[1] * 0.92, c[2] * 0.58] } else { c }, bright) });
                b.flush(Some(&t));
            }
            if s.swift {
                self.rails(r, d, &s.shape, view);
            }
        }
        self.edges(r, d, low, high);

        let Some((sheet, fine)) = self.sheet.clone() else { return };
        let stamp = |name: &str, p: Vec2, grow: f32, turn: f32, color: Color| {
            let (sheet, fine, (c, m)) = match (art::prop(name), &self.city) {
                (Some(c), _) => (&sheet, fine, c),
                (None, Some((t, f))) => match art::piece(name) { Some(c) => (t, *f, c), None => return },
                _ => return,
            };
            let (q, s) = (self.at(r, p), m * grow * zoom);
            let far = s.x.max(s.y);
            if q.x < -far || q.y < -far || q.x > r.size.x + far || q.y > r.size.y + far {
                return;
            }
            draw_texture_ex(sheet, q.x - s.x * 0.5, q.y - s.y * 0.5, color, DrawTextureParams { dest_size: Some(s), source: Some(Rect::new(c.x * fine, c.y * fine, c.w * fine, c.h * fine)), rotation: turn, ..Default::default() });
        };
        let dark = ink([0.0; 3], 0.62);

        // Marks on the floor where something can be done
        for (i, k) in d.desks.iter().enumerate() {
            if k.person.is_none() || !matches!(k.what, crate::deck::Use::Ship(_)) {
                let near = d.at_hand() == Some(i);
                let c = if near { [1.0, 0.72, 0.32] } else { d.faction.color() };
                let beat = 0.75 + 0.25 * (self.time * 2.4).sin();
                r.dab(art::RING, self.at(r, k.spot), Vec2::splat(1.7 * zoom), 0.0, light(c, if near { 0.75 } else { 0.30 } * beat));
                r.dab(art::GLOW, self.at(r, k.spot), Vec2::splat(2.6 * zoom), 0.0, light(c, if near { 0.30 } else { 0.10 }));
            }
        }

        // The ship of the player
        let me = g.me();
        if let Some((p, long)) = d.ship.map(|s| (s.pos, s.long)) {
            let c = self.lit(d, p);
            self.moor(r, p + vec2(0.5, 0.8), long, -FRAC_PI_2, ink([0.0; 3], 0.55));
            self.moor(r, p, long, -FRAC_PI_2, shade(c, 1.25));
            let blink = (self.time * 0.8).fract() < 0.12;
            for (x, y, w) in crate::render::nozzles(me.class(), me.faction()) {
                let q = p + vec2(y, -x) * long * 0.52;
                r.dab(art::GLOW, self.at(r, q), Vec2::splat(w * long * 0.9 * zoom), 0.0, light(me.faction().color(), 0.16 + 0.05 * (self.time * 1.7).sin()));
            }
            if blink {
                r.dab(art::GLOW, self.at(r, p + vec2(-long * 0.3, 0.0)), Vec2::splat(3.2 * zoom), 0.0, light([1.0, 0.3, 0.22], 0.9));
            }
        }

        self.pipes(r, d, low, high);
        // Furniture: first every shadow, then every thing, so that no shadow falls on a table beside it
        let on = |p: Vec2, far: f32| p.x > low.x - far && p.x < high.x + far && p.y > low.y - far && p.y < high.y + far;
        for p in &d.props {
            if on(p.pos, 5.0) {
                stamp(&format!("{}_shadow", p.kind), p.pos + vec2(0.10, 0.14), 1.0, p.turn, dark);
            }
        }
        for (i, p) in d.props.iter().enumerate() {
            if !on(p.pos, 5.0) {
                continue;
            }
            let mut c = self.lit(d, p.pos);
            if p.kind == "container" {
                // Every shipping line has its own paint
                let paint = [[0.86, 0.42, 0.26], [0.32, 0.58, 0.78], [0.80, 0.72, 0.40], [0.42, 0.66, 0.50], [0.74, 0.76, 0.78]][i % 5];
                c = [0, 1, 2].map(|n| c[n] * paint[n] * 1.15);
            }
            stamp(p.kind, p.pos, 1.0, p.turn, shade(c, 1.12));
            let q = self.at(r, p.pos);
            match p.kind {
                "holotable" => {
                    let c = [0.35, 0.75, 1.0];
                    r.dab(art::GLOW, q, Vec2::splat(4.6 * zoom), 0.0, light(c, 0.30 + 0.05 * (self.time * 3.0).sin()));
                    // What the dealer has to offer floats above the table
                    if d.zone(p.pos).is_some_and(|z| d.zones[z].room == Room::Shipyard) {
                        let hull = Hull::ALL[(i * 3 + 2) % 7];
                        r.ship_at(hull, d.faction, q, 1.7 * zoom, self.time * 0.5 + i as f32, light([0.45, 0.85, 1.0], 0.75));
                    }
                }
                "reactor" => {
                    let k = 0.55 + 0.20 * (self.time * 2.1).sin();
                    r.dab(art::GLOW, q, Vec2::splat(13.0 * zoom), 0.0, light([0.25, 0.62, 1.0], 0.55 * k));
                    r.dab(art::GLOW, q, Vec2::splat(3.4 * zoom), 0.0, light([0.7, 0.9, 1.0], k));
                }
                "core" | "emitter" => {
                    // They run only as well as the room around them
                    let k = (0.55 + 0.20 * (self.time * 2.1 + i as f32).sin()) * if own { d.zone(p.pos).and_then(|z| g.wounds.get(z)).map_or(1.0, |w| 1.0 - w.wear) } else { 1.0 };
                    r.dab(art::GLOW, q, Vec2::splat(6.5 * zoom), 0.0, light([0.25, 0.62, 1.0], 0.55 * k));
                    r.dab(art::GLOW, q, Vec2::splat(1.8 * zoom), 0.0, light([0.7, 0.9, 1.0], k));
                }
                "terminal" | "server" | "board" | "helm" => {
                    let k = 0.16 + 0.04 * (self.time * 5.0 + i as f32).sin();
                    r.dab(art::GLOW, q, Vec2::splat(3.2 * zoom), 0.0, light([0.35, 0.95, 0.85], k));
                }
                "fountain" => {
                    // Rings of light run outwards over the water
                    for n in 0..3 {
                        let k = (self.time * 0.45 + n as f32 / 3.0).fract();
                        r.dab(art::RING, q, Vec2::splat((0.6 + 3.4 * k) * zoom), 0.0, light([0.55, 0.85, 1.0], 0.40 * (1.0 - k)));
                    }
                }
                "belt" | "press" | "vat" | "furnace" | "column" | "hydro" | "jig" => self.machine(r, p, i, c, &stamp),
                "bar" | "table" => r.dab(art::GLOW, q, Vec2::splat(4.0 * zoom), 0.0, light([1.0, 0.55, 0.25], 0.22)),
                _ => {}
            }
        }

        for (i, p) in d.props.iter().enumerate() {
            if p.kind == "armbase" && on(p.pos, 5.0) { self.robot(r, d, p, i, shade(self.lit(d, p.pos), 1.2), &stamp) }
        }

        if own {
            self.damage(r, g, d);
        }

        // People
        let at = |p: Vec2| self.at(r, p);
        let me_fast = d.vel.length();
        // Whoever is in a hurry on a tram line stands on a board, or sits in a tram
        let ride = |p: Vec2, face: f32, speed: f32, c: Color| {
            let name = if speed > 15.0 { "tram" } else if speed > 6.5 { "hover" } else { return false };
            stamp(&format!("{name}_shadow"), p + vec2(0.2, 0.3), 1.2, face + FRAC_PI_2, dark);
            stamp(name, p, if name == "tram" { 1.0 } else { 1.3 }, face + FRAC_PI_2, c);
            let q = self.at(r, p + Vec2::from_angle(face) * 5.0);
            r.dab(art::GLOW, q, vec2(9.0, 5.0) * zoom, face, light([1.0, 0.95, 0.8], 0.25));
            name == "tram"
        };
        for f in &d.folk {
            if !on(f.pos, 5.0) {
                continue;
            }
            let c = shade(self.lit(d, f.pos), 1.45);
            if f.moving && ride(f.pos, f.face, f.pace, c) {
                continue;
            }
            if f.pose != Pose::Lie {
                r.dab(art::GLOW, self.at(r, f.pos + vec2(0.10, 0.16)), Vec2::splat(1.65 * grown * zoom), 0.0, ink([0.0; 3], 0.55));
            }
            if whole && f.crew.is_some() {
                r.dab(art::RING, self.at(r, f.pos), Vec2::splat(1.5 * grown * zoom), 0.0, light(if f.health < 0.3 { [1.0, 0.3, 0.25] } else { [0.35, 0.85, 1.0] }, 0.55));
            }
            if let Some(arm) = f.armed {
                held(r, &stamp, &at, zoom, f.pos, f.face, arm, 9.0, grown, c);
            }
            // Sitting and lying people have the size of their furniture
            let size = match f.pose { Pose::Sit | Pose::Lie if !whole => 1.12, _ => grown };
            stamp(&posed(f), f.pos, size, f.face + FRAC_PI_2, c);
            // Tools throw sparks where somebody repairs
            if own && !f.moving && f.job.is_some_and(|z| d.zone(f.pos) == Some(z) && g.wounds.get(z).is_some_and(|w| w.any())) {
                let k = (self.time * 17.0 + f.pos.x * 3.0).sin().max(0.0);
                r.dab(art::GLOW, self.at(r, f.pos + Vec2::from_angle(f.face) * 0.8), Vec2::splat(1.6 * zoom * (0.6 + k)), 0.0, light([0.6, 0.85, 1.0], 0.4 + 0.6 * k));
            }
        }
        for f in &d.fray.fighters {
            let c = shade(self.lit(d, f.pos), 1.45);
            r.dab(art::GLOW, self.at(r, f.pos + vec2(0.10, 0.16)), Vec2::splat(1.65 * grown * zoom), 0.0, ink([0.0; 3], 0.55));
            r.dab(art::RING, self.at(r, f.pos), Vec2::splat(1.6 * grown * zoom), 0.0, light([1.0, 0.25, 0.20], 0.8));
            held(r, &stamp, &at, zoom, f.pos, f.face, f.arm, f.swing, grown, c);
            stamp(&person(f.faction, f.look, stride(f.steps, f.vel.length() > 0.4)), f.pos, grown, f.face + FRAC_PI_2, if f.hurt < 0.12 { WHITE } else { c });
            stamp(wear(f.armor), f.pos, grown, f.face + FRAC_PI_2, c);
            bar(self.at(r, f.pos - vec2(0.0, 0.72 * grown)), 0.9 * grown * zoom, f.health / f.full);
        }
        let boss = &g.life.crew.commander;
        let c = shade(self.lit(d, d.pos), 1.6);
        if ride(d.pos, d.face, me_fast, c) {
            flashes(r, &at, zoom, &d.fray);
            return;
        }
        r.dab(art::GLOW, self.at(r, d.pos + vec2(0.10, 0.16)), Vec2::splat(1.7 * grown * zoom), 0.0, ink([0.0; 3], 0.6));
        r.dab(art::RING, self.at(r, d.pos), Vec2::splat(1.4 * grown * zoom), 0.0, light([0.4, 0.95, 0.9], if whole { 0.9 } else { 0.35 }));
        if d.fray.foes() > 0 {
            held(r, &stamp, &at, zoom, d.pos, d.face, g.kit.arm(), d.fray.hero.swing, grown, c);
        }
        stamp(&person(boss.faction, 4, stride(d.steps, d.vel.length() > 0.5 && d.vel.length() < 6.5)), d.pos, grown * 1.04, d.face + FRAC_PI_2, if d.fray.hero.hurt < 0.12 { Color::new(1.0, 0.6, 0.5, 1.0) } else { c });
        stamp(wear(g.kit.armor), d.pos, grown * 1.04, d.face + FRAC_PI_2, c);
        flashes(r, &at, zoom, &d.fray);
        for l in &d.lamps {
            if on(l.pos, 4.0) {
                r.dab(art::GLOW, self.at(r, l.pos), Vec2::splat(7.0 * zoom), 0.0, light(l.color, 0.10 * self.dim[l.zone]));
            }
        }
    }

    /// Covers the visible part of a shape with a picture, with light at every corner of its cells.
    #[allow(clippy::too_many_arguments)]
    fn pave(&self, r: &Render, b: &mut Batch, t: &Texture2D, s: &Shape, view: Rect, step: f32, tone: &dyn Fn(Vec2) -> Color) {
        if !s.bounds().overlaps(&view) {
            return;
        }
        let (lo, hi) = s.window(view.center(), view.size().length() * 0.5);
        let size = s.size() * (hi - lo);
        if hi.x <= lo.x || hi.y <= lo.y {
            return;
        }
        let mut n = (size.x / step).ceil().max(1.0) as i32;
        let m = (size.y / step).ceil().max(1.0) as i32;
        let mut cols: Vec<f32> = vec![];
        if let Shape::Arc { far, a0, a1, sides, lean, .. } = *s {
            // Fine enough for a smooth curve, and with every corner of a polygon in its place
            let turn = (a1 - a0) * (hi.x - lo.x);
            n = n.max((turn * far.sqrt() / 0.6).ceil() as i32).min(400);
            if sides > 2 {
                let one = std::f32::consts::TAU / sides as f32;
                let first = ((a0 - lean) / one).ceil() as i32;
                cols.extend((first..=first + sides as i32).map(|k| (lean + k as f32 * one - a0) / (a1 - a0)).filter(|k| *k > lo.x && *k < hi.x));
            }
        }
        cols.extend((0..=n).map(|i| lo.x + (hi.x - lo.x) * i as f32 / n as f32));
        cols.sort_by(f32::total_cmp);
        let line = |x: f32| -> Vec<(Vec2, Vec2, Color)> {
            (0..=m).map(|j| { let p = s.point(x, lo.y + (hi.y - lo.y) * j as f32 / m as f32); (self.at(r, p), p / TILE, tone(p)) }).collect()
        };
        let mut last = line(cols[0]);
        for x in &cols[1..] {
            let next = line(*x);
            for j in 0..m as usize {
                b.quad([last[j], next[j], next[j + 1], last[j + 1]], Some(t));
            }
            last = next;
        }
    }
    /// The armour of a ship in its true outline, with its middle at `mid`. It covers the painted hull when one looks closely.
    #[allow(clippy::too_many_arguments)]
    fn plating(&self, r: &Render, (hull, faction): (Hull, Faction), long: f32, mid: Vec2, nose: Vec2, bright: f32, t: &Texture2D, view: Rect) {
        let long = long * 1.04;
        let k = ((self.zoom * long / (r.size.y * 1.5)) - 0.9).clamp(0.0, 1.0);
        if k <= 0.0 {
            return;
        }
        let mut b = Batch::default();
        let n = 126;
        let reach = |i: i32| crate::deck::outline(hull, faction, i as f32 / n as f32).map_or((0.0, 0.0), |(a, b)| (a * long * 0.5, b * long * 0.5));
        for i in 0..n {
            let (x0, x1) = ((0.5 - i as f32 / n as f32) * long, (0.5 - (i + 1) as f32 / n as f32) * long);
            // Nose and view lie along the same axis
            let (p, q) = ((mid + nose * x0).x, (mid + nose * x1).x);
            if p.min(q) > view.x + view.w || p.max(q) < view.x {
                continue;
            }
            let ((a, c), (e, f)) = (reach(i), reach(i + 1));
            let tone = ink([bright * 0.94, bright, bright * 1.16], k);
            let at = |p: Vec2| { let p = mid + nose * p.x + nose.perp() * p.y; (self.at(r, p), p / TILE, tone) };
            b.quad([at(vec2(x1, -e)), at(vec2(x0, -a)), at(vec2(x0, c)), at(vec2(x1, f))], Some(t));
        }
        b.flush(Some(t));
        if long < 100.0 {
            return;
        }
        // Frames and decks show how large it is, and a bright line where the hull ends
        let put = |p: Vec2| self.at(r, mid + nose * p.x + nose.perp() * p.y);
        let line = |p: Vec2, q: Vec2, w: f32, c: Color| { let (p, q) = (put(p), put(q)); draw_line(p.x, p.y, q.x, q.y, (w * self.zoom).max(1.0), c) };
        let side = |x: f32| crate::deck::outline(hull, faction, 0.5 - x / long).map_or((0.0, 0.0), |(a, b)| (a * long * 0.5, b * long * 0.5));
        let (rib, rim) = (ink([0.0, 0.0, 0.01], 0.42 * k), ink([0.42, 0.46, 0.52], k));
        let (a, z) = ((view.x - mid.x) * nose.x, (view.x + view.w - mid.x) * nose.x);
        let gap = if view.w > 60.0 { 16.0 } else { 8.0 };
        let (first, last) = ((a.min(z).max(-long * 0.5) / gap).floor() as i32, (a.max(z).min(long * 0.5) / gap).ceil() as i32);
        // Bow and stern exactly where the hull begins and ends
        let end = |dir: f32| (0..500).map(|i| dir * (0.5 - i as f32 / 2000.0) * long).find(|x| { let (a, c) = side(*x); a + c > 0.1 }).unwrap_or(0.0);
        let (stern, bow) = (end(-1.0), end(1.0));
        for x in [stern, bow] {
            let (a, c) = side(x);
            line(vec2(x, -a), vec2(x, c), 0.7, rim);
        }
        // The outline has a corner every other slice
        for i in 0..n {
            let (x0, x1) = ((0.5 - i as f32 / n as f32) * long, (0.5 - (i + 1) as f32 / n as f32) * long);
            let ((a, c), (e, f)) = (reach(i), reach(i + 1));
            let ends = [(mid + nose * x0).x, (mid + nose * x1).x];
            if a + c > 0.1 && e + f > 0.1 && ends.iter().any(|x| *x > view.x - 100.0 && *x < view.x + view.w + 100.0) {
                line(vec2(x0, -a), vec2(x1, -e), 0.7, rim);
                line(vec2(x0, c), vec2(x1, f), 0.7, rim);
            }
        }
        for i in first..last.min(first + 60) {
            let (x0, x1) = ((i as f32 * gap).clamp(stern, bow), ((i + 1) as f32 * gap).clamp(stern, bow));
            if x1 - x0 < 0.1 {
                continue;
            }
            let ((a, c), (e, f)) = (side(x0), side(x1));
            line(vec2(x0, -a), vec2(x0, c), 0.5, rib);
            let (low, high) = ((view.y - mid.y - 2.0) / gap, (view.y + view.h - mid.y + 2.0) / gap);
            for j in low.floor() as i32..=high.ceil() as i32 {
                let y = (j as f32 + 0.5) * gap;
                if y > -a.min(e) && y < c.min(f) {
                    line(vec2(x0, y), vec2(x1, y), 0.35, rib);
                }
            }
        }
    }
    /// Two rails and lights on the floor of a tram line.
    fn rails(&self, r: &Render, d: &Deck, s: &Shape, view: Rect) {
        let far = view.size().length() * 0.5;
        let (lo, hi) = s.window(view.center(), far);
        let n = ((hi.x - lo.x) * s.size().x / 4.0).ceil().clamp(1.0, 160.0);
        let long = s.size().x;
        for i in 0..n as i32 {
            let (a, b) = (lo.x + (hi.x - lo.x) * i as f32 / n, lo.x + (hi.x - lo.x) * (i + 1) as f32 / n);
            for t in [0.36, 0.64] {
                let (p, q) = (self.at(r, s.point(a, t)), self.at(r, s.point(b, t)));
                draw_line(p.x, p.y, q.x, q.y, (0.16 * self.zoom).max(1.0), ink([0.62, 0.68, 0.74], 0.55));
            }
        }
        // Lamps in the floor, at the same places however one looks
        let first = (lo.x * long / 10.0).ceil() as i32;
        for k in first..=((hi.x * long / 10.0) as i32).min(first + 60) {
            let p = self.at(r, s.point(k as f32 * 10.0 / long, 0.5));
            r.dab(art::GLOW, p, Vec2::splat(1.5 * self.zoom), 0.0, light(d.faction.color(), 0.6));
        }
    }

    /// Fire, holes and broken machines in the rooms of the own ship.
    fn damage(&self, r: &Render, g: &Game, d: &Deck) {
        let z = self.zoom;
        for (i, (w, zone)) in g.wounds.iter().zip(&d.zones).enumerate().filter(|w| w.1 .0.any()) {
            let a = zone.area;
            let u = |n: usize| (crate::rng::derive(77 + i as u64, n as u64) & 1023) as f32 / 1023.0;
            let Some(floor) = d.slabs.iter().filter(|s| s.zone == i && !s.swift).max_by(|a, b| a.bounds.w.min(a.bounds.h).total_cmp(&b.bounds.w.min(b.bounds.h))).map(|s| s.shape) else { continue };
            let place = |n: usize| floor.point(0.12 + 0.76 * u(n * 2), 0.12 + 0.76 * u(n * 2 + 1));
            if w.wear > 0.05 {
                // Soot, and short circuits
                for n in 0..(1.0 + w.wear * 4.0) as usize {
                    r.dab(art::SMOKE, self.at(r, place(n + 20)), Vec2::splat((2.0 + 1.6 * u(n + 50)) * z), u(n) * 6.0, ink([0.0; 3], 0.30 + 0.35 * w.wear));
                }
                let t = self.time * (2.2 + u(9)) + i as f32 * 1.7;
                if t.fract() < 0.10 {
                    r.dab(art::GLOW, self.at(r, place(30 + t as usize % 7)), Vec2::splat(3.0 * z), 0.0, light([0.65, 0.85, 1.0], 0.9));
                }
            }
            if w.breach > 0.0 {
                // The hole lies in the outer wall, and the air streams towards it
                let out = if zone.into == Vec2::ZERO { vec2(0.0, 1.0) } else { zone.into.rotate(Vec2::from_angle((u(3) - 0.5) * 0.7)) };
                let from = zone.hub;
                let q = (1..200).map(|k| from + out * k as f32 * 0.4).find(|p| !d.open(*p)).unwrap_or(from);
                let grow = 0.7 + 0.9 * w.breach;
                r.dab(art::DOT, self.at(r, q), vec2(2.4, 1.7) * grow * z, 0.0, ink([0.005, 0.01, 0.03], 1.0));
                r.dab(art::RING, self.at(r, q), vec2(2.5, 1.8) * grow * z, 0.0, light([0.5, 0.75, 1.0], 0.8));
                for n in 0..7 {
                    let k = (self.time * 1.1 + n as f32 / 7.0).fract();
                    let from = place(n + 40);
                    let p = from.lerp(q, k * k);
                    r.dab(art::GLOW, self.at(r, p), vec2(1.6 - k, 0.35) * z, (q - from).to_angle(), light([0.7, 0.85, 1.0], 0.55 * k));
                }
            }
            if w.fire > 0.0 {
                let n = (2.0 + w.fire * 7.0) as usize;
                r.dab(art::GLOW, self.at(r, a.center()), vec2(a.w, a.h) * 1.7 * z, 0.0, light([1.0, 0.40, 0.12], 0.35 * w.fire + 0.06 * (self.time * 13.0).sin()));
                for k in 0..n {
                    let beat = self.time * (6.0 + 3.0 * u(k)) + k as f32 * 1.9;
                    let p = place(k) + vec2(0.0, 0.10 * beat.sin());
                    let s = (0.9 + 0.8 * w.fire) * (1.0 + 0.22 * beat.sin());
                    r.dab(art::SMOKE, self.at(r, p - vec2(0.0, 0.9)), Vec2::splat(2.2 * s * z), beat * 0.1, ink([0.10, 0.09, 0.09], 0.35));
                    r.dab(art::GLOW, self.at(r, p), Vec2::splat(2.4 * s * z), 0.0, light([1.0, 0.36, 0.08], 0.8));
                    r.dab(art::SMOKE, self.at(r, p), Vec2::splat(1.3 * s * z), beat * 0.3, light([1.0, 0.55, 0.15], 0.9));
                    r.dab(art::GLOW, self.at(r, p + vec2(0.0, 0.12)), Vec2::splat(0.9 * s * z), 0.0, light([1.0, 0.9, 0.55], 0.9));
                }
            }
        }
    }

    /// The ship of the player from above, `long` metres from nose to tail.
    fn moor(&self, r: &Render, p: Vec2, long: f32, turn: f32, color: Color) {
        let Some(t) = &self.berth else { return };
        let (q, s) = (self.at(r, p), long * 1.04 * self.zoom);
        draw_texture_ex(t, q.x - s * 0.5, q.y - s * 0.5, color, DrawTextureParams { dest_size: Some(Vec2::splat(s)), rotation: turn, ..Default::default() });
    }

    /// Space beyond the glass, and the ship of the player when it is too long for the hangar.
    fn outside(&self, r: &Render, g: &Game, d: &Deck, ground: bool) {
        let me = g.me();
        if let (Site::Own(..), Some(t)) = (d.site, &self.berth) {
            // The hull around the rooms in its true size, its engines at work
            let size = Vec2::splat(d.long * 1.04 * self.zoom);
            let q = self.at(r, Vec2::ZERO);
            let burn = if g.mode == crate::game::Mode::Cruise { 1.0 } else { 0.35 } * (0.9 + 0.1 * (self.time * 23.0).sin());
            for (x, y, w) in crate::render::nozzles(me.class(), me.faction()) {
                // Nose up in the picture, to the right on the screen
                let p = q + vec2(-y * size.y * 0.5, x * size.x * 0.5);
                let wide = w * size.x * 0.5;
                r.dab(art::GLOW, p - vec2(wide * 2.0 * burn, 0.0), vec2(wide * 9.0 * burn, wide * 2.4), 0.0, light(me.faction().color(), 0.75));
                r.dab(art::GLOW, p - vec2(wide * 0.8, 0.0), vec2(wide * 4.5 * burn, wide * 1.3), 0.0, light([0.85, 0.95, 1.0], 0.9));
            }
            draw_texture_ex(t, q.x - size.x * 0.5, q.y - size.y * 0.5, ink([0.50, 0.53, 0.58], 1.0), DrawTextureParams { dest_size: Some(size), rotation: FRAC_PI_2, ..Default::default() });
        }
        // The nearest world
        if let Some(Kind::Station(..)) = g.dock_station().filter(|_| !ground).map(|b| b.kind) {
            let glow = g.sys.bodies[g.anchor.host].is_star();
            let at = r.size * vec2(0.74, 0.30) - self.cam * self.zoom * 0.03;
            if !glow {
                r.world_disc(g, g.anchor.host, at.clamp(-r.size, r.size * 2.0), r.size.y * 0.42);
            }
        }
        if let Some((p, out)) = d.berth {
            // Too long for any hall: it floats outside in its true size
            let long = me.class().length();
            let mid = self.afloat(p, out, long, ground);
            let turn = (-out).to_angle() + FRAC_PI_2;
            if ground {
                self.moor(r, mid + vec2(0.0, 1.4), long, turn, ink([0.0; 3], 0.55));
            }
            self.moor(r, mid, long, turn, ink([0.78, 0.82, 0.88], 1.0));
        }
    }
    /// The middle of a ship outside the lock. It never lies quite still.
    fn afloat(&self, p: Vec2, out: Vec2, long: f32, ground: bool) -> Vec2 {
        let sway = if ground { Vec2::ZERO } else { vec2((self.time * 0.21).sin(), (self.time * 0.17).cos()) * 0.25 };
        p + out * (long * 0.52 + 7.0) + sway
    }
    /// The boarding tube, from the lock into the bow.
    fn tube(&self, r: &Render, p: Vec2, out: Vec2) {
        let part = |x0: f32, x1: f32, wide: f32, c: [f32; 3]| {
            let side = out.perp() * wide;
            let v = [p + out * x0 - side, p + out * x1 - side, p + out * x1 + side, p + out * x0 + side].map(|q| self.at(r, q));
            draw_triangle(v[0], v[1], v[2], ink(c, 1.0));
            draw_triangle(v[0], v[2], v[3], ink(c, 1.0));
        };
        for i in 0..11 {
            // Soft folds between hoops
            let x = i as f32 * 0.95;
            part(x, x + 0.95, 1.25, [0.17, 0.185, 0.21]);
            part(x + 0.2, x + 0.75, 1.15, [0.24, 0.26, 0.29]);
            part(x + 0.2, x + 0.75, 0.5, [0.30, 0.325, 0.36]);
            part(x, x + 0.16, 1.4, [0.40, 0.43, 0.47]);
        }
        part(10.4, 11.6, 1.9, [0.34, 0.36, 0.40]);
        part(10.6, 11.4, 1.5, [0.22, 0.24, 0.27]);
    }
    /// Walls, windows and door posts, with their shadows on the floor.
    fn edges(&self, r: &Render, d: &Deck, low: Vec2, high: Vec2) {
        let z = self.zoom;
        let tone = d.faction.color();
        let small = matches!(d.site, Site::Own(..)) && d.long < 100.0;
        let tall = if small { 0.5 } else { 1.0 };
        let mut b = Batch::default();
        let mut lines = vec![];
        let (black, none) = (ink([0.0; 3], 0.60), ink([0.0; 3], 0.0));
        let mut list = d.edges_in(low, high);
        list.sort_unstable();
        list.dedup();
        for e in list.into_iter().map(|i| &d.edges[i as usize]) {
            if e.a.max(e.b).cmplt(low - 2.0).any() || e.a.min(e.b).cmpgt(high + 2.0).any() {
                continue;
            }
            // Only what is in view, or a long wall would be lit by a single lamp
            let long = e.a.distance(e.b);
            let n = (long / 5.0).ceil().clamp(1.0, 12.0);
            for k in 0..n as i32 {
                let (p, q) = (e.a.lerp(e.b, k as f32 / n), e.a.lerp(e.b, (k + 1) as f32 / n));
                let c = self.lit(d, p.lerp(q, 0.5) + e.inward * 0.5);
                let at = |p: Vec2| self.at(r, p);
                let mut fall = |a: Vec2, c: Vec2, along: Vec2, c0: Color, c1: Color| b.quad([(at(a), Vec2::ZERO, c0), (at(c), Vec2::ZERO, c0), (at(c + along), Vec2::ZERO, c1), (at(a + along), Vec2::ZERO, c1)], None);
                // The light comes from the upper left, and walls above the floor show their face
                let face = e.inward.y.max(0.0) * 0.42 * tall;
                let deep = (0.28 + 0.75 * e.inward.dot(vec2(0.45, 0.89)).max(0.0)) * tall;
                let down = vec2(0.0, face);
                if face > 0.05 {
                    let dark = |k: f32| ink(c.map(|v| (v * k).min(1.0)), 1.0);
                    fall(p, q, down, dark(0.36), dark(0.20));
                }
                fall(p + down, q + down, e.inward * deep, black, none);
                if e.glass {
                    // A window: dark glass across the wall, with posts between the panes
                    let out = -e.inward * 0.5 * tall;
                    fall(p, q, out, ink([0.05, 0.10, 0.14], 0.92), ink([0.02, 0.04, 0.07], 0.92));
                    lines.push((p + out * 0.5, q + out * 0.5, 0.12, light([0.55, 0.85, 1.0], 0.40)));
                    lines.push((p, p + out, 0.16, ink([0.30, 0.34, 0.38], 1.0)));
                } else {
                    lines.push((p, q, 0.07, ink([0.46, 0.51, 0.56].map(|v: f32| v * if e.inward.y > 0.1 || e.inward.x > 0.1 { 1.0 } else { 0.65 } * (0.4 + 0.6 * c[1].min(1.0))), 0.9)));
                }
                if face > 0.2 {
                    lines.push((p + down * 0.75, q + down * 0.75, 0.07, light(tone, 0.55 * c[1].min(1.0))));
                }
            }
        }
        b.flush(None);
        for (p, q, w, c) in lines {
            let (p, q) = (self.at(r, p), self.at(r, q));
            draw_line(p.x, p.y, q.x, q.y, (w * z).max(1.0), c);
        }
    }
}

/// How bright the lamps of a room are: rooms that are broken flicker.
fn lamps(g: &Game, z: usize, time: f32) -> f32 {
    let wear = g.wounds.get(z).map_or(0.0, |w| w.wear);
    if wear < 0.15 {
        return 1.0;
    }
    let blink = (time * (3.0 + z as f32 * 0.7)).sin() * (time * 7.3 + z as f32).sin();
    1.0 - wear * if blink > 0.35 { 0.75 } else { 0.45 }
}

pub fn wear(a: Armor) -> &'static str {
    ["", "wear_vest", "wear_combat", "wear_powered"][a as usize]
}
/// A thin bar for the health of somebody.
pub fn bar(at: Vec2, wide: f32, k: f32) {
    let h = (wide * 0.09).max(2.0);
    draw_rectangle(at.x - wide * 0.5 - 1.0, at.y - 1.0, wide + 2.0, h + 2.0, ink([0.0; 3], 0.7));
    draw_rectangle(at.x - wide * 0.5, at.y, wide * k.clamp(0.0, 1.0), h, ink([1.0, 0.32, 0.26], 1.0));
}
/// A weapon in the right hand: blades swing, guns flash. `stamp` draws a picture of the sheet in use.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn held(r: &Render, stamp: &dyn Fn(&str, Vec2, f32, f32, Color), at: &dyn Fn(Vec2) -> Vec2, zoom: f32, pos: Vec2, face: f32, arm: Arm, swing: f32, grown: f32, color: Color) {
    let ahead = Vec2::from_angle(face);
    let hand = pos + (ahead.perp() * 0.33 + ahead * 0.16) * grown;
    let blow = (swing / 0.30).min(1.0);
    let sweep = if !arm.is_blade() { 0.0 } else if blow < 1.0 { 1.25 - 2.5 * blow } else { 0.45 };
    let d = Vec2::from_angle(face + sweep);
    let name = ["arm_sword", "arm_saber", "arm_pistol", "arm_rifle", "arm_caster"][arm as usize];
    stamp(name, hand + d * if arm.is_blade() { 0.44 } else { 0.24 } * grown, grown, face + sweep + FRAC_PI_2, color);
    if arm == Arm::Saber {
        let (a, b) = (hand + d * 0.20 * grown, hand + d * 1.30 * grown);
        let (mid, long) = (at(a.lerp(b, 0.5)), a.distance(b) * zoom);
        r.dab(art::GLOW, mid, vec2(long * 1.7, 0.95 * grown * zoom), face + sweep, light(arm.color(), 0.85));
        let (p, q) = (at(a), at(b));
        draw_line(p.x, p.y, q.x, q.y, (0.13 * grown * zoom).max(2.0), light(arm.color(), 1.0));
        draw_line(p.x, p.y, q.x, q.y, (0.06 * grown * zoom).max(1.0), light([1.0; 3], 1.0));
    }
    if arm.is_blade() && blow < 1.0 {
        // The path of the blade stays in the eye for a moment
        for n in 1..7 {
            let e = Vec2::from_angle(face + sweep + n as f32 * 0.16);
            r.dab(art::GLOW, at(hand + e * 1.0 * grown), vec2(1.1, 0.35) * grown * zoom, face + sweep + n as f32 * 0.16, light(arm.color(), 0.40 * (1.0 - n as f32 / 7.0)));
        }
    } else if !arm.is_blade() && swing < 0.08 {
        r.dab(art::GLOW, at(hand + ahead * 0.95 * grown), Vec2::splat(1.5 * grown * zoom), 0.0, light(arm.color(), 1.0));
    }
}
/// Shots in the air, and light where they hit.
pub fn flashes(r: &Render, at: &dyn Fn(Vec2) -> Vec2, zoom: f32, f: &Fray) {
    for s in &f.shots {
        let a = s.vel.to_angle();
        let k = if s.side == Side::Foe { 1.0 } else { 1.1 };
        r.dab(art::GLOW, at(s.pos), vec2(2.3, 0.85) * k * zoom, a, light(s.color, 0.9));
        r.dab(art::GLOW, at(s.pos), vec2(1.1, 0.32) * k * zoom, a, light([1.0; 3], 1.0));
    }
    for s in &f.sparks {
        let k = 1.0 - s.age / 0.5;
        r.dab(art::GLOW, at(s.pos), Vec2::splat(s.size * (1.2 + 2.4 * s.age) * zoom), 0.0, light(s.color, k));
        if s.size > 1.1 {
            r.dab(art::RING, at(s.pos), Vec2::splat(s.size * (0.6 + 4.0 * s.age) * zoom), 0.0, light(s.color, k * 0.7));
        }
    }
}
/// Whether somebody is a machine without a crew.
pub fn machine(k: Who) -> bool {
    k == Who::Machine
}
