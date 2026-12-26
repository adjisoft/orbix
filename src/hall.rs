//! Draws the rooms of `deck.rs` from above: floors and walls with baked lamp light, furniture with its shadows, people,
//! and space beyond the windows. Drawn on the world canvas, so it follows the picture quality.

use crate::arms::{Arm, Armor, Fray, Kind as Who, Side};
use crate::art;
use crate::deck::{Deck, Room, Site, Tile};
use crate::game::Game;
use crate::galaxy::Kind;
use crate::ground::Ground;
use crate::kinds::{Faction, Hull};
use crate::perf::Quality;
use crate::render::{ink, light, repeat, upload, Render};
use macroquad::prelude::*;
use std::f32::consts::FRAC_PI_2;
use std::sync::mpsc::{channel, Receiver, TryRecvError};

/// Height of the view in metres.
const VIEW: f32 = 14.5;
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
    /// The ship of the player: which one, and its picture.
    hull: (Hull, Faction),
    berth: Option<Texture2D>,
    /// Lamp light at every corner of the cells.
    glow: Vec<[f32; 3]>,
    pub cam: Vec2,
    shook: Vec2,
    pub zoom: f32,
    time: f32,
}

fn floor_name(f: Faction) -> &'static str {
    ["floor_human", "floor_augmented", "floor_synthetic"][f as usize]
}
fn person(f: Faction, look: u8, step: usize) -> String {
    format!("{}{look}_{step}", f.key())
}

impl Hall {
    pub fn new(faction: Faction, hull: (Hull, Faction), q: &Quality) -> Hall {
        let (tx, rx) = channel();
        let (fine, sheet) = if q.atlas > 1024 { (512, 2048) } else { (256, 1024) };
        let ship = format!("{}_{}", hull.0.name().to_lowercase(), hull.1.key());
        std::thread::spawn(move || {
            let send = |name: &'static str, p: Option<(usize, Vec<u8>)>| p.is_none_or(|(n, px)| tx.send((name, n, px)).is_ok());
            let _ = [floor_name(faction), "wall", "floor_hangar", "floor_lounge"].iter().all(|n| send(n, art::floor(n, fine))) && send("props", Some(art::props(sheet))) && send("hull", art::hull(&ship, fine * 2));
        });
        Hall { site: None, faction, hull, berth: None, rx: Some(rx), floors: vec![], sheet: None, glow: vec![], cam: Vec2::ZERO, shook: Vec2::ZERO, zoom: 1.0, time: 0.0 }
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

    /// Light of all lamps at every corner, once per place.
    fn bake(&mut self, d: &Deck) {
        self.site = Some(d.site);
        self.cam = d.pos;
        let mut v = Vec::with_capacity((d.w + 1) * (d.h + 1));
        for y in 0..=d.h {
            for x in 0..=d.w {
                let p = vec2(x as f32, y as f32);
                let mut c = [0.13, 0.145, 0.17];
                for l in &d.lamps {
                    let far = l.pos.distance(p) / l.reach;
                    if far >= 1.0 {
                        continue;
                    }
                    let a = d.zones[l.zone].area;
                    let open = d.zones[l.zone].door.is_none();
                    let inside = p.x >= a.x - 1.0 && p.y >= a.y - 1.0 && p.x <= a.x + a.w + 1.0 && p.y <= a.y + a.h + 1.0;
                    // Through the door only a little gets out
                    let k = (1.0 - far * far).powi(2) * if inside || open { 1.0 } else { d.zones[l.zone].door.map_or(0.0, |q| (1.0 - q.distance(p) / 3.4).max(0.0) * 1.5) };
                    for (v, l) in c.iter_mut().zip(l.color) {
                        *v += l * k;
                    }
                }
                v.push(c.map(|v| v.min(1.12)));
            }
        }
        self.glow = v;
    }
    fn lit(&self, d: &Deck, p: Vec2) -> [f32; 3] {
        let (x, y) = ((p.x.max(0.0) as usize).min(d.w - 1), (p.y.max(0.0) as usize).min(d.h - 1));
        let (fx, fy) = ((p.x - x as f32).clamp(0.0, 1.0), (p.y - y as f32).clamp(0.0, 1.0));
        let at = |x: usize, y: usize| self.glow[y * (d.w + 1) + x];
        let (a, b, c, e) = (at(x, y), at(x + 1, y), at(x, y + 1), at(x + 1, y + 1));
        [0, 1, 2].map(|i| (a[i] * (1.0 - fx) + b[i] * fx) * (1.0 - fy) + (c[i] * (1.0 - fx) + e[i] * fx) * fy)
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
        let mut fresh = false;
        if self.site != Some(d.site) || self.glow.len() != (d.w + 1) * (d.h + 1) {
            self.bake(d);
            fresh = true;
        }
        let own = matches!(d.site, Site::Own(..));
        // The own ship is cut open and shown whole, unless the pilot wants to look closer
        let whole = own && !r.near;
        let all = (r.size.x * 0.95 / (d.w as f32 + 2.0)).min(r.size.y * 0.70 / (d.h as f32 + 1.0));
        let want = if whole { all } else { r.size.y / VIEW };
        let mid = if whole { vec2(d.w as f32 * 0.5, d.h as f32 * 0.5 + r.size.y * 0.012 / all) } else { d.pos + d.vel * 0.22 };
        if fresh {
            (self.zoom, self.cam, self.shook) = (want, mid, Vec2::ZERO);
        }
        self.zoom *= (want / self.zoom).powf(1.0 - (-dt * 6.0).exp());
        // A jolt moves the picture for one frame only
        self.cam -= std::mem::take(&mut self.shook);
        self.cam += (mid - self.cam) * (1.0 - (-dt * 7.0).exp());
        self.shook = r.jolt / self.zoom;
        self.cam += self.shook;
        let zoom = self.zoom;
        // People stay readable however small the ship is drawn
        let grown = (GROWN * (r.size.y * 0.030 / (1.35 * zoom)).max(1.0)).min(3.2);
        let half = r.size / zoom * 0.5;
        let (low, high) = (self.cam - half, self.cam + half);
        let ground = yard.is_some();
        if let Some(yard) = yard {
            yard.around(r, g, self.cam, self.zoom, vec2(-(g.me().class().length() * 0.10).clamp(18.0, 60.0) * 0.30 - 2.0, d.h as f32 * 0.5));
        }
        self.outside(r, g, d, ground);
        let shade = |c: [f32; 3], k: f32| ink(c.map(|v| (v * k).min(1.0)), 1.0);

        // Floors and walls: one mesh for each picture
        let (x0, y0) = ((low.x.floor() as i32).max(0), (low.y.floor() as i32).max(0));
        let (x1, y1) = ((high.x.ceil() as i32).min(d.w as i32), (high.y.ceil() as i32).min(d.h as i32));
        let names = [(floor_name(self.faction), Tile::Floor), ("floor_hangar", Tile::Hangar), ("floor_lounge", Tile::Lounge), ("wall", Tile::Wall)];
        for (name, kind) in names {
            let Some(t) = self.floors.iter().find(|f| f.0 == name).map(|f| &f.1) else { continue };
            let bright = match kind { Tile::Wall => 0.62, Tile::Lounge => 1.15, _ => 1.22 };
            let (mut vertices, mut indices) = (vec![], vec![]);
            for y in y0..y1 {
                for x in x0..x1 {
                    if d.tile(x, y) != kind {
                        continue;
                    }
                    let i = vertices.len() as u16;
                    for (dx, dy) in [(0, 0), (1, 0), (1, 1), (0, 1)] {
                        let p = vec2((x + dx) as f32, (y + dy) as f32);
                        let mut c = self.glow[(y + dy) as usize * (d.w + 1) + (x + dx) as usize];
                        if kind != Tile::Wall && !g.wounds.is_empty() && own {
                            let k = lamps(g, d, x, y, self.time);
                            c = c.map(|v| v * k);
                        }
                        // The outermost wall fades into the hull
                        vertices.push(Vertex::new2(self.at(r, p).extend(0.0), p / TILE, shade(c, bright)));
                    }
                    indices.extend([i, i + 1, i + 2, i, i + 2, i + 3]);
                }
            }
            for (v, n) in vertices.chunks(3200).zip(indices.chunks(4800)) {
                let base = n.iter().min().copied().unwrap_or(0);
                draw_mesh(&Mesh { vertices: v.to_vec(), indices: n.iter().map(|i| i - base).collect(), texture: Some(t.clone()) });
            }
        }
        self.edges(r, d, (x0, y0, x1, y1));

        let Some((sheet, fine)) = self.sheet.clone() else { return };
        let stamp = |name: &str, p: Vec2, grow: f32, turn: f32, color: Color| {
            let Some((c, m)) = art::prop(name) else { return };
            let (q, s) = (self.at(r, p), m * grow * zoom);
            let far = s.x.max(s.y);
            if q.x < -far || q.y < -far || q.x > r.size.x + far || q.y > r.size.y + far {
                return;
            }
            draw_texture_ex(&sheet, q.x - s.x * 0.5, q.y - s.y * 0.5, color, DrawTextureParams { dest_size: Some(s), source: Some(Rect::new(c.x * fine, c.y * fine, c.w * fine, c.h * fine)), rotation: turn, ..Default::default() });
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
        if let Some((p, long)) = d.ship {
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

        // Furniture: first every shadow, then every thing, so that no shadow falls on a table beside it
        for p in d.props.iter().filter(|p| !p.kind.is_empty()) {
            if p.pos.x > low.x - 5.0 && p.pos.x < high.x + 5.0 {
                stamp(&format!("{}_shadow", p.kind), p.pos + vec2(0.10, 0.14), 1.0, p.turn, dark);
            }
        }
        for (i, p) in d.props.iter().enumerate().filter(|p| !p.1.kind.is_empty()) {
            if p.pos.x < low.x - 5.0 || p.pos.x > high.x + 5.0 {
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
                "bar" | "table" => r.dab(art::GLOW, q, Vec2::splat(4.0 * zoom), 0.0, light([1.0, 0.55, 0.25], 0.22)),
                _ => {}
            }
        }

        if own {
            self.damage(r, g, d);
        }

        // People
        let walk = |steps: f32, moving: bool| if moving { [0, 1, 0, 3][(steps / 0.36) as usize % 4] } else { 0 };
        let at = |p: Vec2| self.at(r, p);
        for f in &d.folk {
            if f.pos.x < low.x - 2.0 || f.pos.x > high.x + 2.0 || f.pos.y < low.y - 2.0 || f.pos.y > high.y + 2.0 {
                continue;
            }
            let c = shade(self.lit(d, f.pos), 1.45);
            r.dab(art::GLOW, self.at(r, f.pos + vec2(0.10, 0.16)), Vec2::splat(1.65 * grown * zoom), 0.0, ink([0.0; 3], 0.55));
            if whole && f.crew.is_some() {
                r.dab(art::RING, self.at(r, f.pos), Vec2::splat(1.5 * grown * zoom), 0.0, light(if f.health < 0.3 { [1.0, 0.3, 0.25] } else { [0.35, 0.85, 1.0] }, 0.55));
            }
            if let Some(arm) = f.armed {
                held(r, &stamp, &at, zoom, f.pos, f.face, arm, 9.0, grown, c);
            }
            stamp(&person(f.faction, f.look, walk(f.steps, f.moving)), f.pos, grown, f.face + FRAC_PI_2, c);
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
            stamp(&person(f.faction, f.look, walk(f.steps, f.vel.length() > 0.4)), f.pos, grown, f.face + FRAC_PI_2, if f.hurt < 0.12 { WHITE } else { c });
            stamp(wear(f.armor), f.pos, grown, f.face + FRAC_PI_2, c);
            bar(self.at(r, f.pos - vec2(0.0, 0.72 * grown)), 0.9 * grown * zoom, f.health / f.full);
        }
        let boss = &g.life.crew.commander;
        let c = shade(self.lit(d, d.pos), 1.6);
        r.dab(art::GLOW, self.at(r, d.pos + vec2(0.10, 0.16)), Vec2::splat(1.7 * grown * zoom), 0.0, ink([0.0; 3], 0.6));
        r.dab(art::RING, self.at(r, d.pos), Vec2::splat(1.4 * grown * zoom), 0.0, light([0.4, 0.95, 0.9], if whole { 0.9 } else { 0.35 }));
        if d.fray.foes() > 0 {
            held(r, &stamp, &at, zoom, d.pos, d.face, g.kit.arm(), d.fray.hero.swing, grown, c);
        }
        stamp(&person(boss.faction, 4, walk(d.steps, d.vel.length() > 0.5)), d.pos, grown * 1.04, d.face + FRAC_PI_2, if d.fray.hero.hurt < 0.12 { Color::new(1.0, 0.6, 0.5, 1.0) } else { c });
        stamp(wear(g.kit.armor), d.pos, grown * 1.04, d.face + FRAC_PI_2, c);
        flashes(r, &at, zoom, &d.fray);
        self.haze(r, d, low, high, whole);
    }

    /// Fire, holes and broken machines in the rooms of the own ship.
    fn damage(&self, r: &Render, g: &Game, d: &Deck) {
        let z = self.zoom;
        for (i, (w, zone)) in g.wounds.iter().zip(&d.zones).enumerate().filter(|w| w.1 .0.any()) {
            let a = zone.area;
            let u = |n: usize| (crate::rng::derive(77 + i as u64, n as u64) & 1023) as f32 / 1023.0;
            let place = |n: usize| vec2(a.x + 0.8 + (a.w - 1.6) * u(n * 2), a.y + 0.8 + (a.h - 1.6) * u(n * 2 + 1));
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
                let up = a.y < d.h as f32 * 0.5;
                let q = vec2(a.x + a.w * (0.3 + 0.4 * u(3)), if up { a.y } else { a.y + a.h });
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
            // The hull around the rooms, its engines at work
            let size = vec2(d.h as f32 * 2.1, d.w as f32 * 1.13) * self.zoom;
            let q = self.at(r, vec2(d.w as f32 * 0.5 - d.w as f32 * 0.005, d.h as f32 * 0.5));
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
        if let (Site::Station { .. }, None) = (d.site, d.ship) {
            // It floats some distance away, so it looks smaller than it is
            let long = (me.class().length() * 0.10).clamp(18.0, 60.0);
            let sway = if ground { Vec2::ZERO } else { vec2((self.time * 0.21).sin(), (self.time * 0.17).cos()) * 0.25 };
            if ground {
                self.moor(r, vec2(-long * 0.30 - 1.0, d.h as f32 * 0.5 + 1.4), long, FRAC_PI_2, ink([0.0; 3], 0.55));
            }
            self.moor(r, vec2(-long * 0.30 - 2.0, d.h as f32 * 0.5) + sway, long, FRAC_PI_2, ink([0.78, 0.82, 0.88], 1.0));
            // The boarding tube
            let (a, b) = (self.at(r, vec2(-long * 0.24, d.h as f32 * 0.5 - 1.2)), self.at(r, vec2(0.5, d.h as f32 * 0.5 + 1.2)));
            draw_rectangle(a.x, a.y, b.x - a.x, b.y - a.y, ink([0.20, 0.22, 0.25], 1.0));
            for i in 0..8 {
                let x = a.x + (b.x - a.x) * i as f32 / 8.0;
                draw_rectangle(x, a.y, 0.12 * self.zoom, b.y - a.y, ink([0.10, 0.11, 0.13], 1.0));
            }
        }
        // The nearest world hangs in the window of a station
        if let Some(Kind::Station(..)) = g.dock_station().filter(|_| !ground).map(|b| b.kind) {
            let glow = g.sys.bodies[g.anchor.host].is_star();
            let at = self.at(r, vec2(d.w as f32 + 9.0, d.h as f32 * 0.5 - 3.0) + (self.cam - vec2(d.w as f32, d.h as f32 * 0.5)) * 0.25);
            if !glow && at.x - r.size.y * 0.5 < r.size.x {
                r.world_disc(g, g.anchor.host, at, r.size.y * 0.42);
            }
        }
    }

    /// The sides of the walls, their shadows on the floor, and glass.
    fn edges(&self, r: &Render, d: &Deck, (x0, y0, x1, y1): (i32, i32, i32, i32)) {
        let z = self.zoom;
        let tone = d.faction.color();
        let fall = |a: Vec2, b: Vec2, along: Vec2, c0: Color, c1: Color| {
            let v = [(a, c0), (b, c0), (b + along, c1), (a + along, c1)].map(|(p, c)| Vertex::new2(self.at(r, p).extend(0.0), Vec2::ZERO, c)).to_vec();
            draw_mesh(&Mesh { vertices: v, indices: vec![0, 1, 2, 0, 2, 3], texture: None });
        };
        let (black, none) = (ink([0.0; 3], 0.62), ink([0.0; 3], 0.0));
        for y in y0..y1 {
            for x in x0..x1 {
                let t = d.tile(x, y);
                let p = vec2(x as f32, y as f32);
                if t.open() {
                    let solid = |dx: i32, dy: i32| matches!(d.tile(x + dx, y + dy), Tile::Wall | Tile::Window);
                    if solid(0, -1) {
                        // The wall stands up: one sees its face, then the shadow at its foot
                        let c = self.lit(d, p + vec2(0.5, 0.9));
                        fall(p, p + vec2(1.0, 0.0), vec2(0.0, 0.42), ink(c.map(|v| (v * 0.34).min(1.0)), 1.0), ink(c.map(|v| (v * 0.20).min(1.0)), 1.0));
                        fall(p + vec2(0.0, 0.42), p + vec2(1.0, 0.42), vec2(0.0, 0.95), black, none);
                        let a = self.at(r, p + vec2(0.0, 0.30));
                        draw_rectangle(a.x, a.y, z + 1.0, (0.07 * z).max(1.0), light(tone, 0.55));
                    }
                    if solid(-1, 0) {
                        fall(p, p + vec2(0.0, 1.0), vec2(0.62, 0.0), black, none);
                    }
                    if solid(1, 0) {
                        fall(p + vec2(1.0, 0.0), p + vec2(1.0, 1.0), vec2(-0.30, 0.0), ink([0.0; 3], 0.4), none);
                    }
                    if solid(0, 1) {
                        fall(p + vec2(0.0, 1.0), p + vec2(1.0, 1.0), vec2(0.0, -0.26), ink([0.0; 3], 0.4), none);
                    }
                } else if t == Tile::Wall {
                    // Bright rim where the top of a wall ends
                    for (dx, dy, a, b) in [(0, 1, vec2(0.0, 1.0), vec2(1.0, 1.0)), (1, 0, vec2(1.0, 0.0), vec2(1.0, 1.0)), (-1, 0, vec2(0.0, 0.0), vec2(0.0, 1.0)), (0, -1, vec2(0.0, 0.0), vec2(1.0, 0.0))] {
                        if d.tile(x + dx, y + dy) != Tile::Wall {
                            let (a, b) = (self.at(r, p + a), self.at(r, p + b));
                            draw_line(a.x, a.y, b.x, b.y, (0.06 * z).max(1.0), ink([0.46, 0.51, 0.56].map(|v: f32| v * if dy < 0 || dx < 0 { 1.0 } else { 0.65 }), 0.9));
                        }
                    }
                } else if t == Tile::Window {
                    let a = self.at(r, p);
                    draw_rectangle(a.x, a.y, z + 1.0, z + 1.0, ink([0.10, 0.17, 0.20], 0.38));
                    let upright = d.tile(x, y - 1) == Tile::Window || d.tile(x, y + 1) == Tile::Window;
                    let (b, s) = if upright { (vec2(0.42, 0.0), vec2(0.16, 1.0)) } else { (vec2(0.0, 0.42), vec2(1.0, 0.16)) };
                    let b = self.at(r, p + b);
                    draw_rectangle(b.x, b.y, s.x * z + 1.0, s.y * z + 1.0, light([0.55, 0.85, 1.0], 0.35));
                    if (x + y) % 2 == 0 {
                        let (b, s) = if upright { (vec2(0.0, 0.0), vec2(1.0, 0.16)) } else { (vec2(0.0, 0.0), vec2(0.16, 1.0)) };
                        let b = self.at(r, p + b);
                        draw_rectangle(b.x, b.y, s.x * z, s.y * z, ink([0.30, 0.34, 0.38], 1.0));
                    }
                }
            }
        }
    }

    /// Lamps under the ceiling: soft pools of light, and rooms far away sink into the dark.
    fn haze(&self, r: &Render, d: &Deck, low: Vec2, high: Vec2, whole: bool) {
        let here = d.zone(d.pos);
        for l in &d.lamps {
            if l.pos.x > low.x - 4.0 && l.pos.x < high.x + 4.0 && l.pos.y > low.y - 4.0 && l.pos.y < high.y + 4.0 {
                r.dab(art::GLOW, self.at(r, l.pos), Vec2::splat(7.0 * self.zoom), 0.0, light(l.color, 0.10));
            }
        }
        for (i, z) in d.zones.iter().enumerate() {
            // Nobody sees through walls: closed rooms are dim until one enters
            if whole || Some(i) == here || z.door.is_none() {
                continue;
            }
            let near = z.door.map_or(9.0, |q| q.distance(d.pos));
            let k = ((near - 2.0) / 5.0).clamp(0.0, 1.0) * 0.52;
            if k > 0.01 {
                let (a, b) = (self.at(r, vec2(z.area.x, z.area.y)), self.at(r, vec2(z.area.x + z.area.w, z.area.y + z.area.h)));
                draw_rectangle(a.x, a.y, b.x - a.x, b.y - a.y, ink([0.01, 0.015, 0.03], k));
            }
        }
    }
}

/// How bright the lamps of a cell are: rooms that are broken flicker.
fn lamps(g: &Game, d: &Deck, x: i32, y: i32, time: f32) -> f32 {
    let Some(z) = d.zone(vec2(x as f32 + 0.5, y as f32 + 0.5)) else { return 1.0 };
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
