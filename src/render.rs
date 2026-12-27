//! Draws the world. Nearly everything comes from one atlas and one material, so a frame needs only a few draw calls.
//!
//! Sizes are real, so a ship and a planet never fit on one screen. In ordinary flight ships and stations are drawn to one
//! scale, and planets and stars stand behind them as large as they look from the ship. Supercruise shows a map to scale.

use crate::art::{self, ATLAS};
use crate::atlas::{ENGINES, MOUNTS};
use crate::galaxy::{self, Body, Class, Kind, Port};
use crate::fight::has_turrets;
use crate::fit::Kind as Part;
use crate::deck::Site;
use crate::game::{Event, Game, Loot, Mode, Target};
use crate::kinds::{Faction, Hull};
use crate::ground::Ground;
use crate::hall::Hall;
use crate::perf::Quality;
use crate::physics;
use crate::rng::{derive, Rng};
use crate::ship::{Ship, Team};
use macroquad::miniquad::{BlendFactor, BlendState, BlendValue, Equation, MipmapFilterMode, PipelineParams, TextureWrap};
use macroquad::prelude::*;
use std::sync::mpsc::{channel, Receiver, TryRecvError};

const VERTEX: &str = "#version 100
attribute vec3 position;
attribute vec2 texcoord;
attribute vec4 color0;
varying vec2 uv;
varying lowp vec4 tint;
uniform mat4 Model;
uniform mat4 Projection;
void main() {
    gl_Position = Projection * Model * vec4(position, 1.0);
    tint = color0 / 255.0;
    uv = texcoord;
}";
/// High precision where available: 16 bits cannot point at single pixels of the atlas.
const FRAGMENT: &str = "#version 100
#ifdef GL_FRAGMENT_PRECISION_HIGH
precision highp float;
#else
precision mediump float;
#endif
varying vec2 uv;
varying lowp vec4 tint;
uniform sampler2D Texture;
void main() {
    gl_FragColor = tint * texture2D(Texture, uv);
}";

/// Ordinary colour with opacity `k`.
pub fn ink(c: [f32; 3], k: f32) -> Color {
    Color::new(c[0] * k, c[1] * k, c[2] * k, k)
}
/// Colour that adds light to whatever is below it.
pub fn light(c: [f32; 3], k: f32) -> Color {
    Color::new(c[0] * k, c[1] * k, c[2] * k, 0.0)
}

struct Particle { pos: DVec2, vel: Vec2, age: f32, life: f32, size: f32, grow: f32, color: [f32; 3], sprite: Rect, glow: bool }

/// Pictures of the bodies in the current system. They are unpacked on another thread while the ship is in the tunnel.
struct Scenery { system: usize, size: usize, rx: Option<Receiver<(&'static str, usize, Vec<u8>)>>, pictures: Vec<(&'static str, Texture2D)>, back: &'static str }

/// Uploads a picture with mipmaps, so that it stays calm when drawn small.
pub fn upload(w: usize, px: &[u8]) -> Texture2D {
    let t = Texture2D::from_rgba8(w as u16, (px.len() / 4 / w.max(1)) as u16, px);
    t.set_filter(FilterMode::Linear);
    let id = t.raw_miniquad_id();
    // SAFETY: called on the main thread while no other reference to the context is in use
    let gl = unsafe { get_internal_gl() };
    gl.quad_context.texture_generate_mipmaps(id);
    gl.quad_context.texture_set_min_filter(id, FilterMode::Linear, MipmapFilterMode::Linear);
    t
}

/// Lets a picture repeat beyond its edges.
pub fn repeat(t: &Texture2D) {
    // SAFETY: called on the main thread while no other reference to the context is in use
    let gl = unsafe { get_internal_gl() };
    gl.quad_context.texture_set_wrap(t.raw_miniquad_id(), TextureWrap::Repeat, TextureWrap::Repeat);
}

pub struct Render {
    fresh: bool,
    pub atlas: Texture2D,
    /// Real width of the atlas compared with the one the cells were measured in.
    fine: f32,
    cells: Cells,
    material: Material,
    target: Option<RenderTarget>,
    pub quality: Quality,
    scenery: Scenery,
    /// The ground below, while the ship goes down or stands on it.
    ground: Option<Box<Ground>>,
    /// The rooms around the player while they are on foot inside.
    pub hall: Option<Box<Hall>>,
    particles: Vec<Particle>,
    /// Size of the world picture in pixels.
    pub size: Vec2,
    pub cam: DVec2,
    /// Height of the view in world units.
    pub view: f32,
    /// Moves the scene to the right by a share of the width. Used by the title screen.
    pub aside: f32,
    /// On the own ship: close to the pilot instead of the whole ship.
    pub near: bool,
    /// How far the picture is thrown about in this frame, in points of the canvas.
    pub jolt: Vec2,
    zoom: f32,
    scroll: Vec2,
    streak: Vec2,
    shake: f32,
    /// Place of the player during the last picture, and how far the space around the ship has fallen since the start,
    /// so that smoke and dust fall along with it.
    last: DVec2,
    base: DVec2,
    /// Place and radius on the canvas of every body, as drawn last.
    pub spots: Vec<(Vec2, f32)>,
    /// A collapsed star in view that bends light: place, Einstein radius and edge of its shadow, in pixels.
    lens: Option<(Vec2, f32, f32)>,
    clock: f64,
    time: f32,
    rng: Rng,
}

struct Cells { ships: Vec<Rect>, turrets: Vec<Rect>, rocks: [Rect; 6], shade: Rect, air: Rect, corona: Rect, neutron: Rect, comet: Rect, small: [Rect; 4] }

pub fn team_color(t: Team) -> [f32; 3] {
    match t {
        Team::Player => [0.5, 0.95, 0.9],
        Team::Trader => [0.65, 0.8, 0.95],
        Team::Police | Team::Blue => [0.4, 0.65, 1.0],
        Team::Pirate | Team::Red => [1.0, 0.42, 0.32],
        Team::Alien => [0.95, 0.30, 0.85],
    }
}

/// Picture of a station, from `assets/sky`.
pub fn port_look(port: Port, f: Faction) -> &'static str {
    const LOOKS: [[&str; 3]; 4] = [
        ["port_ring_human", "port_ring_augmented", "port_ring_synthetic"], ["port_cylinder_human", "port_cylinder_augmented", "port_cylinder_synthetic"],
        ["port_outpost_human", "port_outpost_augmented", "port_outpost_synthetic"], ["port_refinery_human", "port_refinery_augmented", "port_refinery_synthetic"],
    ];
    // Carriers are ships and have no picture of their own
    LOOKS[(port as usize).min(3)][f as usize]
}
/// The ship class that a carrier is drawn as.
fn carrier(port: Port) -> Option<Hull> {
    match port { Port::Capital => Some(Hull::Capital), Port::Titan => Some(Hull::Titan), _ => None }
}
/// Which of the 30 drawings a ship has.
fn drawing(h: Hull, f: Faction) -> usize {
    h as usize * 3 + f as usize
}
/// Engine nozzles of a class: x, y and width, where the sprite spans -1 to 1.
pub fn nozzles(h: Hull, f: Faction) -> impl Iterator<Item = (f32, f32, f32)> {
    ENGINES[drawing(h, f)].iter().copied()
}

impl Render {
    pub fn new(quality: Quality) -> Render {
        let (n, px) = art::atlas(quality.atlas);
        let atlas = upload(n, &px);
        let c = art::cell;
        let cells = Cells {
            ships: Hull::ALL.iter().flat_map(|h| Faction::ALL.map(|f| c(&format!("{}_{}", h.key(), f.key())))).collect(),
            turrets: ["turret_beam", "turret_cannon", "turret_railgun", "turret_missile", "turret_plasma"].map(c).to_vec(),
            rocks: ["asteroid1", "asteroid2", "asteroid3", "asteroid4", "asteroid5", "asteroid6"].map(c),
            shade: c("shade"), air: c("air"), corona: c("corona"), neutron: c("neutron"), comet: c("comet"),
            small: ["cargo", "beacon", "satellite", "wreck"].map(c),
        };
        let material = load_material(
            ShaderSource::Glsl { vertex: VERTEX, fragment: FRAGMENT },
            MaterialParams {
                pipeline_params: PipelineParams {
                    color_blend: Some(BlendState::new(Equation::Add, BlendFactor::One, BlendFactor::OneMinusValue(BlendValue::SourceAlpha))),
                    ..Default::default()
                },
                ..Default::default()
            },
        ).expect("world shader");
        Render {
            atlas, fine: n as f32 / ATLAS as f32, cells, material, target: None, quality, particles: vec![], size: Vec2::ONE, cam: DVec2::ZERO, view: 900.0, fresh: true, aside: 0.0, zoom: 1.0,
            scenery: Scenery { system: usize::MAX, size: 0, rx: None, pictures: vec![], back: "bg_milkyway" }, ground: None, hall: None,
            scroll: Vec2::ZERO, streak: Vec2::ZERO, shake: 0.0, near: false, jolt: Vec2::ZERO, last: DVec2::ZERO, base: DVec2::ZERO, spots: vec![], lens: None, clock: 0.0, time: 0.0, rng: Rng(9),
        }
    }

    pub fn screen(&self, p: DVec2) -> Vec2 {
        (p - self.cam).as_vec2() * self.zoom + self.size * 0.5
    }
    /// Enlargement from the world picture to the screen.
    pub fn upscale(&self) -> f32 {
        screen_height() / self.size.y
    }
    /// Place on the canvas of a point on the ground, and pixels for each metre.
    pub fn outdoors(&self, p: Vec2) -> Option<(Vec2, f32)> {
        self.ground.as_ref().map(|g| ((p - g.lens.0) * g.lens.1 + self.size * 0.5, g.lens.1))
    }
    /// Place on the canvas of a point in the rooms around the player.
    pub fn indoors(&self, p: Vec2) -> Option<Vec2> {
        self.hall.as_ref().map(|h| h.at(self, p))
    }
    /// Point of the plan below a point of the canvas.
    pub fn floor_at(&self, p: Vec2) -> Option<Vec2> {
        self.hall.as_ref().map(|h| h.floor_at(self, p))
    }
    /// Pixels of the canvas per metre.
    pub fn zoom(&self) -> f32 {
        self.zoom
    }
    pub fn loading(&self) -> bool {
        self.scenery.rx.is_some() || self.ground.as_ref().is_some_and(|g| g.loading()) || self.hall.as_ref().is_some_and(|h| h.loading())
    }
    /// After a change of place the camera does not need to glide along.
    pub fn snap(&mut self) {
        self.fresh = true;
        self.particles.clear();
    }

    // --- Scenery ---

    fn prepare(&mut self, g: &Game) {
        let system = if let Mode::Hyper { to, .. } = g.mode { to } else { g.here };
        let s = &mut self.scenery;
        if s.system != system || s.size != self.quality.planet {
            let star = &g.galaxy.stars[system];
            let mut want: Vec<&'static str> = vec![star.back];
            for b in galaxy::system(star).bodies {
                let look = if let Kind::Station(_, port) = b.kind { port_look(port, b.faction) } else { b.look };
                if !want.contains(&look) {
                    want.push(look);
                    if look == "star_wr" {
                        want.push("wr_wind");
                    }
                }
            }
            // Pictures that both systems share stay where they are
            let same = s.size == self.quality.planet;
            let old = std::mem::take(&mut s.pictures);
            let pictures: Vec<_> = old.into_iter().filter(|p| same && want.contains(&p.0)).collect();
            want.retain(|w| pictures.iter().all(|p| p.0 != *w));
            let (tx, rx) = channel();
            let n = self.quality.planet;
            *s = Scenery { system, size: n, rx: Some(rx), pictures, back: star.back };
            std::thread::spawn(move || {
                for name in want {
                    // Stations and rocks live in the atlas and have no picture of their own
                    if let Some((n, px)) = art::picture(name, if name.starts_with("port_") { 512 } else if name.starts_with("bg_") || art::glows(name) { n * 2 } else { n }) {
                        // A closed channel means that the player has already moved on
                        if tx.send((name, n, px)).is_err() {
                            break;
                        }
                    }
                }
            });
        }
        // One picture per frame, so that uploads do not pile up
        match s.rx.as_ref().map(|rx| rx.try_recv()) {
            Some(Ok((name, n, px))) => s.pictures.push((name, upload(n, &px))),
            Some(Err(TryRecvError::Disconnected)) => s.rx = None,
            _ => {}
        }
    }

    /// Picture of a body, once it has been unpacked.
    pub fn picture(&self, name: &str) -> Option<&Texture2D> {
        self.scenery.pictures.iter().find(|p| p.0 == name).map(|p| &p.1)
    }

    fn canvas(&mut self) {
        let (w, h) = (screen_width().max(1.0), screen_height().max(1.0));
        let k = (self.quality.height / h).min(1.0);
        // A small difference is not worth one more full-screen copy
        let size = if k > 0.9 { vec2(w, h) } else { (vec2(w, h) * k).round() };
        if size != self.size {
            self.size = size;
            self.target = (k <= 0.9).then(|| {
                let t = render_target(size.x as u32, size.y as u32);
                t.texture.set_filter(FilterMode::Linear);
                t
            });
        }
    }

    // --- Particles ---

    fn emit(&mut self, p: Particle) {
        if self.particles.len() < self.quality.particles {
            self.particles.push(p);
        }
    }
    fn burst(&mut self, pos: DVec2, vel: Vec2, n: usize, speed: f32, size: f32, life: f32, color: [f32; 3]) {
        for _ in 0..n {
            let v = Vec2::from_angle(self.rng.angle()) * speed * self.rng.range(0.2, 1.0);
            let life = life * self.rng.range(0.5, 1.0);
            self.emit(Particle { pos, vel: vel + v, age: 0.0, life, size, grow: 0.0, color, sprite: art::GLOW, glow: true });
        }
    }

    fn effects(&mut self, events: &[Event], me: DVec2, length: f32) {
        let rich = self.quality.particles / 40;
        for e in events {
            match e {
                Event::Hit { pos, shield, size } => {
                    let c = if *shield { [0.35, 0.75, 1.0] } else { [1.0, 0.7, 0.3] };
                    self.burst(*pos, Vec2::ZERO, 2 + rich / 4, 90.0 * size, 9.0 * size, 0.35, c);
                    if pos.distance(me) < length as f64 {
                        self.shake = self.shake.max(0.35);
                    }
                }
                Event::Boom { pos, vel, size } => {
                    let slow = size.sqrt().max(1.0);
                    self.emit(Particle { pos: *pos, vel: *vel * 0.3, age: 0.0, life: 0.7 * slow, size: 60.0 * size, grow: 110.0 * size, color: [1.0, 0.75, 0.45], sprite: art::GLOW, glow: true });
                    self.emit(Particle { pos: *pos, vel: *vel * 0.3, age: 0.0, life: 0.9 * slow, size: 20.0 * size, grow: 190.0 * size, color: [0.6, 0.8, 1.0], sprite: art::RING, glow: true });
                    for _ in 0..4 + rich / 3 {
                        let v = Vec2::from_angle(self.rng.angle()) * self.rng.range(4.0, 36.0) * *size / slow;
                        let life = self.rng.range(0.7, 1.6) * slow;
                        self.emit(Particle { pos: *pos, vel: *vel * 0.4 + v, age: 0.0, life, size: 26.0 * size, grow: 26.0 * size, color: [1.0, 0.48, 0.18], sprite: art::SMOKE, glow: true });
                    }
                    self.burst(*pos, *vel * 0.5, 6 + rich, 140.0 * size / slow, 5.0 * size, 1.1 * slow, [1.0, 0.8, 0.5]);
                    let near = 1.0 - (pos.distance(me) as f32 / (500.0 * size + length)).min(1.0);
                    self.shake = self.shake.max(near * 1.2);
                }
                Event::Boost(pos) => self.emit(Particle { pos: *pos, vel: Vec2::ZERO, age: 0.0, life: 0.5, size: length * 0.5, grow: length * 6.0, color: [0.5, 0.8, 1.0], sprite: art::RING, glow: true }),
                Event::Dropped | Event::Arrived | Event::Landed => self.particles.clear(),
                Event::Jolt(k) => self.shake = self.shake.max(0.5 + k),
                Event::Shot(_) | Event::Save | Event::Chime | Event::Alarm | Event::Choose => {}
            }
        }
    }

    // --- One frame ---

    pub fn world(&mut self, g: &Game, events: &[Event], dt: f32) {
        self.time += dt;
        self.canvas();
        self.prepare(g);
        let me = g.me();
        // What the ship moved without flying is the fall of the space around it
        let fell = if g.bench { DVec2::ZERO } else { me.pos - self.last - (me.vel * dt).as_dvec2() };
        if fell.length() < 1.0e7 {
            self.particles.iter_mut().for_each(|p| p.pos += fell);
            self.base += fell;
        } else {
            self.particles.clear();
            self.base = me.pos;
        }
        self.last = me.pos;
        self.clock = g.clock;
        let length = me.spec().length;
        self.effects(events, me.pos, length);

        let speed = me.vel.length();
        let want = match g.mode {
            Mode::Docked(i) => g.sys.bodies[i].radius as f32 * 2.5,
            _ if g.bench => 1500.0,
            _ => {
                let close = length * 5.0 + 210.0 + speed * 0.6;
                let reach = me.spec().guns.iter().map(|g| g.speed * g.life).fold(400.0, f32::max);
                let foe = match g.target { Some(Target::Ship(_)) => g.target_pos().map_or(0.0, |p| (p.distance(me.pos) as f32 * 2.5).min(reach * 2.6)), _ => 0.0 };
                // The station is shown whole, with the ship beside it
                let port = g.anchor.port.map_or(0.0, |i| { let b = &g.sys.bodies[i]; let far = b.pos.distance(me.pos) as f32; if far < b.radius as f32 * 14.0 || g.autodock { 2.3 * (far + b.radius as f32 * 0.7) } else { 0.0 } });
                close.max(foe).max(port)
            }
        };
        if std::mem::take(&mut self.fresh) {
            self.view = want * 1.4;
        }
        self.view *= (want / self.view).powf(1.0 - (-dt * 2.2).exp());
        self.zoom = self.size.y / self.view;
        // Look ahead, to show more of what is coming
        let ahead = if g.bench || matches!(g.mode, Mode::Docked(_)) { Vec2::ZERO } else { me.dir() * self.view * 0.10 * (speed / 300.0).min(1.0) };
        // Also while a question stops the game, or the picture would tremble until it is answered
        self.shake = (self.shake - dt.max(get_frame_time().min(0.05)) * 1.8).max(0.0);
        let jolt = vec2(self.rng.range(-1.0, 1.0), self.rng.range(-1.0, 1.0)) * self.shake * self.shake * 14.0;
        self.jolt = jolt * self.size.y / 720.0;
        let focus = if g.bench { g.anchor.pos } else { me.pos };
        let aside = vec2(self.aside * self.size.x / self.zoom, 0.0);
        self.cam = focus + (ahead + jolt - aside).as_dvec2();

        // Background stars follow the speed, but compressed, or supercruise would be a blur
        // Inside the ship the bow is always on the right
        let inside = g.deck.as_ref().is_some_and(|d| matches!(d.site, Site::Own(..)));
        let heading = if inside { Vec2::X } else { me.vel.normalize_or_zero() };
        let flow = heading * if g.mode == Mode::Cruise { 40.0 + (g.cruise as f32).max(1.0).ln() * 26.0 } else if g.mode == Mode::Roam { ((g.cruise as f32 / 400.0).max(1.0).ln() * 34.0).max(speed * 0.12) } else { speed * 0.12 };
        self.scroll += flow * dt;
        self.streak = if matches!(g.mode, Mode::Cruise | Mode::Roam) { flow } else { Vec2::ZERO };

        // The origin is at the top left, both on the canvas and on the screen
        set_camera(&Camera2D { target: self.size * 0.5, zoom: 2.0 / self.size, render_target: self.target.clone(), ..Default::default() });
        clear_background(BLACK);
        gl_use_material(&self.material);
        self.dig(g);
        self.enter(g);
        if let (Some(mut hall), Some(d)) = (self.hall.take(), &g.deck) {
            // Stars drift past the windows, because the wheel turns or the ship flies on
            if !matches!(d.site, Site::Own(..)) {
                self.scroll += vec2(9.0, 3.0) * dt;
                self.streak = Vec2::ZERO;
            }
            self.lens = None;
            // Land stations stand on a real ground
            let mut yard = self.ground.take();
            if yard.is_none() {
                self.backdrop();
            }
            hall.draw(self, g, dt, yard.as_deref_mut());
            self.ground = yard;
            self.hall = Some(hall);
        } else if let Mode::Hyper { left, to } = g.mode {
            self.tunnel(left, g.galaxy.stars[to].class);
        } else if let (Mode::Surface(_) | Mode::Trek(_), Some(mut ground)) = (g.mode, self.ground.take()) {
            ground.draw(self, g, dt);
            self.ground = Some(ground);
        } else {
            self.spots = g.sys.bodies.iter().map(|b| self.spot(g, b)).collect();
            self.lens = g.sys.bodies.iter().zip(&self.spots).find_map(|(b, (at, r))| match b.kind {
                Kind::Star(c) if c.is_compact() => {
                    let far = b.pos.distance(me.pos);
                    // The ring where light from behind arrives; near the edge of a hole it cannot be smaller than the photon ring
                    let ring = self.apparent(physics::einstein(b, far).sin());
                    let bend = ring.max(r * if c.is_hole() { 2.3 } else { 1.7 });
                    (bend > 3.0 && at.cmpgt(-Vec2::splat(bend * 5.0)).all() && at.cmplt(self.size + bend * 5.0).all()).then_some((*at, bend, *r))
                }
                _ => None,
            });
            self.backdrop();
            self.belts(g);
            self.comet(g);
            self.bodies(g);
            match g.mode {
                Mode::Descent { left, to } => self.fall(g, left, to),
                Mode::Surface(_) | Mode::Trek(_) => {}
                _ => {
                    self.dust();
                    self.drifting(g);
                    self.ships(g, dt);
                    self.sparks(dt);
                }
            }
        }
        gl_use_default_material();
        set_default_camera();
        if let Some(t) = &self.target {
            let p = DrawTextureParams { dest_size: Some(vec2(screen_width(), screen_height())), flip_y: false, ..Default::default() };
            draw_texture_ex(&t.texture, 0.0, 0.0, WHITE, p);
        }
    }

    /// Loads the pictures of the ground when the ship goes down, and forgets them when it leaves.
    fn dig(&mut self, g: &Game) {
        let i = match g.mode {
            Mode::Descent { to: i, .. } | Mode::Surface(i) | Mode::Trek(i) => i,
            Mode::Docked(p) if g.deck.is_some() && self.aside == 0.0 && g.sys.bodies[p].is_ground() => g.sys.bodies[p].parent,
            _ => {
                self.ground = None;
                return;
            }
        };
        let Some(biome) = g.below(i) else { return };
        let lives = crate::galaxy::inhabited(&g.galaxy.stars[g.here], &g.sys.bodies, i);
        if !self.ground.as_ref().is_some_and(|g| g.fits(&biome, lives)) {
            self.ground = Some(Box::new(Ground::new(&biome, lives, &self.quality)));
        }
        if let Some(g) = &mut self.ground {
            g.load();
        }
    }
    /// Loads the pictures of the rooms when the pilot leaves the seat, and forgets them in flight.
    fn enter(&mut self, g: &Game) {
        let Some(d) = g.deck.as_ref().filter(|_| self.aside == 0.0) else {
            self.hall = None;
            return;
        };
        let hull = (g.me().class(), g.me().faction());
        if !self.hall.as_ref().is_some_and(|h| h.fits(d, hull)) {
            self.hall = Some(Box::new(Hall::new(d.faction, hull, &self.quality)));
        }
        if let Some(h) = &mut self.hall {
            h.load();
        }
    }
    /// A globe at a place of the canvas, for the windows of a station.
    pub fn world_disc(&self, g: &Game, i: usize, at: Vec2, r: f32) {
        self.planet(&g.sys.bodies[i], at, r, light_from(g, &g.sys.bodies[i]));
    }
    /// The material of the world, for other parts that draw into the same picture.
    pub fn begin(&self) {
        gl_use_material(&self.material);
    }
    /// One sprite of the atlas at a place of the canvas.
    pub fn dab(&self, src: Rect, at: Vec2, size: Vec2, turn: f32, color: Color) {
        self.sprite(src, at, size, turn, color);
    }
    pub fn ship_at(&self, h: Hull, f: Faction, at: Vec2, size: f32, face: f32, color: Color) {
        self.hull(h, f, at, size, face, color);
    }

    fn sprite(&self, src: Rect, at: Vec2, size: Vec2, rotation: f32, color: Color) {
        let reach = size.x.max(size.y) * 0.75;
        if at.x < -reach || at.y < -reach || at.x > self.size.x + reach || at.y > self.size.y + reach {
            return;
        }
        self.stamp(src, at, size, rotation, color);
    }
    fn stamp(&self, src: Rect, at: Vec2, size: Vec2, rotation: f32, color: Color) {
        draw_texture_ex(&self.atlas, at.x - size.x * 0.5, at.y - size.y * 0.5, color, DrawTextureParams { dest_size: Some(size), source: Some(self.crop(src)), rotation, ..Default::default() });
    }
    fn crop(&self, r: Rect) -> Rect {
        Rect::new(r.x * self.fine, r.y * self.fine, r.w * self.fine, r.h * self.fine)
    }

    /// Radius on the canvas of a ball whose edge is seen under an angle with sine `s`. Low above a planet it is wider than
    /// the screen, and far away it shrinks to a point.
    fn apparent(&self, s: f64) -> f32 {
        let s = s.clamp(0.0, 0.9999);
        self.size.y * (1.15 * s / ((1.0 - s * s).sqrt() + 0.25)) as f32
    }
    /// Where a body stands on the canvas, and how large.
    fn spot(&self, g: &Game, b: &Body) -> (Vec2, f32) {
        let unit = self.size.y / 720.0;
        let me = g.me().pos;
        let d = b.pos - me;
        let far = d.length().max(1.0);
        let real = (self.screen(b.pos), b.radius as f32 * self.zoom);
        match g.mode {
            // Far below, and too small to be seen from orbit
            _ if b.is_ground() => (Vec2::splat(-9.0e5), 0.0),
            // Stations close by are as real as ships
            _ if b.is_station() && far < 60_000.0 => real,
            _ => {
                let unit_ = match b.kind { Kind::Star(c) if c.is_hole() => 10.0, Kind::Star(_) => 5.0, Kind::Station(..) => 0.0, _ => 1.6 } * unit;
                // As in the real world, everything grows with every kilometre that the ship comes closer: a point from
                // afar, and in a low orbit a wall of land and cloud that is wider than the view.
                let r = self.apparent(b.radius / far).max(unit_);
                let u = (d / far).as_vec2();
                // What is far away stands further out, clear of the lines about the target
                let depth = ((far / 1.0e9).log10() / 4.0).clamp(0.0, 1.0) as f32;
                let rim = (u * vec2(self.size.x * (0.31 + 0.09 * depth), self.size.y * if u.y < 0.0 { 0.27 + 0.03 * depth } else { 0.34 + 0.05 * depth })).length();
                // The edge of a large globe keeps out of the ring of gauges around the ship
                let big = ((r / self.size.y - 0.12) / 0.8).clamp(0.0, 1.0);
                let gap = self.size.y * (0.13 + 0.15 * big * big * (3.0 - 2.0 * big));
                let mid = self.size * vec2(0.5 + self.aside, 0.5);
                (mid + u * rim.max(r + gap), r)
            }
        }
    }

    fn backdrop(&mut self) {
        if let Some(t) = self.picture(self.scenery.back) {
            // Wide enough to cover the screen, then moved slowly
            let drift = vec2((self.scroll.x * 0.0004).sin(), (self.scroll.y * 0.0004).sin()) * 0.05;
            let side = self.size.x.max(self.size.y) * 1.12;
            let at = self.size * 0.5 - side * (Vec2::splat(0.5) + drift);
            draw_texture_ex(t, at.x, at.y, ink([0.72; 3], 1.0), DrawTextureParams { dest_size: Some(vec2(side, side)), ..Default::default() });
            if let Some(lens) = self.lens {
                self.bend(t, at, side, lens);
            }
        }
        let k = self.size.y / 720.0;
        for (layer, (depth, cell, size)) in [(0.25, 70.0, 2.2), (0.55, 120.0, 3.4), (1.0, 230.0, 5.5)].into_iter().enumerate() {
            let cell = cell * k / self.quality.stars.sqrt();
            let off = self.scroll * depth * k;
            let first = (off / cell).floor();
            let tail = self.streak * depth * 0.10 * k;
            let long = tail.length();
            for y in 0..=(self.size.y / cell) as i32 + 1 {
                for x in 0..=(self.size.x / cell) as i32 + 1 {
                    let (cx, cy) = (first.x as i64 + x as i64, first.y as i64 + y as i64);
                    let h = derive(layer as u64, (cx as u64).wrapping_mul(0x1_0001) ^ (cy as u64).wrapping_mul(0x9E37_79B1));
                    let u = |s: u32| (h >> s & 255) as f32 / 255.0;
                    let mut at = (vec2(cx as f32 + u(0), cy as f32 + u(8)) * cell) - off;
                    if let Some((mid, bend, _)) = self.lens {
                        // The bright image of a star behind a lens lies outside the Einstein ring
                        let d = at - mid;
                        let far = d.length();
                        at = mid + d.normalize_or_zero() * (far + (far * far + 4.0 * bend * bend).sqrt()) * 0.5;
                    }
                    let bright = 0.25 + 0.75 * u(16) * u(16);
                    let twinkle = 0.85 + 0.15 * (self.time * (1.0 + u(24) * 2.0) + u(32) * 6.0).sin();
                    let tint = [[1.0, 0.86, 0.72], [0.8, 0.88, 1.0], [1.0, 1.0, 1.0]][(h >> 40) as usize % 3];
                    let s = size * k * (0.7 + 0.8 * u(16));
                    if long > s {
                        self.sprite(art::STREAK, at, vec2(long + s, s * 0.8), tail.y.atan2(tail.x), light(tint, bright));
                    } else {
                        self.sprite(art::GLOW, at, vec2(s, s) * 1.5, 0.0, light(tint, bright * twinkle));
                    }
                }
            }
        }
    }

    /// Gravitational lens: the background around a collapsed star, seen along bent light. A ray that passes at `d`
    /// comes from `d - e²/d`, where `e` is the Einstein radius.
    fn bend(&self, t: &Texture2D, from: Vec2, side: f32, (mid, e, shadow): (Vec2, f32, f32)) {
        const TURNS: u16 = 72;
        const RINGS: u16 = 24;
        let mut vertices = vec![];
        let last = e * 5.0;
        for i in 0..=RINGS {
            let k = i as f32 / RINGS as f32;
            let d = shadow * 0.9 + (last - shadow * 0.9) * k * k;
            // Fades out, so that the edge of the mesh meets the straight picture
            let source = d - e * e / d * (1.0 - k.powi(4));
            for n in 0..TURNS {
                let a = Vec2::from_angle(n as f32 / TURNS as f32 * std::f32::consts::TAU);
                let uv = (mid + a * source - from) / side;
                vertices.push(Vertex::new2((mid + a * d).extend(0.0), uv.clamp(Vec2::splat(0.002), Vec2::splat(0.998)), ink([0.72; 3], 1.0)));
            }
        }
        // In parts: one mesh may not have more than 5000 corners
        for part in vertices[..].windows((TURNS as usize) * 9).step_by(TURNS as usize * 8) {
            let mut indices = Vec::with_capacity(TURNS as usize * 48);
            for i in 0..8 {
                for n in 0..TURNS {
                    let (a, b) = (i * TURNS + n, i * TURNS + (n + 1) % TURNS);
                    indices.extend([a, b, a + TURNS, b, b + TURNS, a + TURNS]);
                }
            }
            draw_mesh(&Mesh { vertices: part.to_vec(), indices, texture: Some(t.clone()) });
        }
    }

    fn tunnel(&mut self, left: f32, class: Class) {
        let c = self.size * 0.5;
        let far = c.length();
        let n = (220.0 * self.quality.stars) as u64;
        let sun = class.color();
        for i in 0..n {
            let h = derive(77, i);
            let u = |s: u32| (h >> s & 1023) as f32 / 1023.0;
            let t = (u(0) + self.time * (0.35 + 0.5 * u(10))).fract();
            let a = u(20) * std::f32::consts::TAU + (1.0 - t) * 0.8;
            let r = far * t * t * 1.1;
            let hue = if u(30) > 0.5 { [0.35, 0.65, 1.0] } else { [0.75, 0.45, 1.0] };
            let len = far * 0.5 * t * t + 4.0;
            self.sprite(art::STREAK, c + Vec2::from_angle(a) * r, vec2(len, 2.0 + 7.0 * t * self.size.y / 720.0), a, light(hue, 0.2 + 0.8 * t));
        }
        // The destination grows at the end of the tunnel
        let near = (1.0 - left / 4.0).clamp(0.0, 1.0);
        let s = self.size.y * (0.10 + 0.9 * near.powi(5));
        self.sprite(art::GLOW, c, vec2(s, s) * 2.2, 0.0, light(sun, 0.9));
        self.sprite(art::GLOW, c, vec2(s, s), 0.0, light([1.0; 3], 0.9));
    }

    /// Asteroids drifting in the belts: rocks when flying among them, a haze of dots from afar.
    fn belts(&self, g: &Game) {
        let home = self.cam.length();
        for (inner, outer) in &g.sys.belts {
            let reach = self.view as f64 * 1.3;
            if home + reach < *inner || home - reach > *outer {
                continue;
            }
            // Real belts are nearly empty: rocks this close together are the one thing here that nature does not offer
            let cell = (self.view as f64 / 2.2).max(700.0).log2().round().exp2();
            let half = self.size.as_dvec2() / self.zoom as f64 * 0.5 + cell;
            let (a, b) = (((self.cam - half) / cell).floor(), ((self.cam + half) / cell).floor());
            for y in a.y as i64..=b.y as i64 {
                for x in a.x as i64..=b.x as i64 {
                    let h = derive(57, (x as u64).wrapping_mul(0x1_0001) ^ (y as u64).wrapping_mul(0x9E37_79B1));
                    let u = |s: u32| (h >> s & 255) as f64 / 255.0;
                    let p = dvec2(x as f64 + u(0), y as f64 + u(8)) * cell;
                    // Denser in the middle of the belt
                    let across = (p.length() - inner) / (outer - inner);
                    if !(0.0..1.0).contains(&across) || u(16) > 0.25 + 1.6 * across * (1.0 - across) {
                        continue;
                    }
                    let at = self.screen(p);
                    let rock = self.cells.rocks[(h >> 24) as usize % 6];
                    let size = (14.0 + 150.0 * (u(32) * u(32) * u(32)) as f32) * self.zoom * (cell / 512.0) as f32;
                    self.sprite(rock, at, Vec2::splat(size), self.time * (u(40) as f32 - 0.5) * 0.4 + u(48) as f32 * 6.0, ink([0.8, 0.8, 0.8], 1.0));
                }
            }
        }
    }

    fn bodies(&self, g: &Game) {
        let unit = self.size.y / 720.0;
        let me = g.me().pos;
        // What is far away lies behind what is near
        let mut order: Vec<usize> = (0..g.sys.bodies.len()).collect();
        order.sort_by(|a, b| g.sys.bodies[*b].pos.distance_squared(me).total_cmp(&g.sys.bodies[*a].pos.distance_squared(me)));
        for i in order {
            let (b, (at, r)) = (&g.sys.bodies[i], self.spots[i]);
            let far = r * 6.0 + 60.0;
            if at.x < -far || at.y < -far || at.x > self.size.x + far || at.y > self.size.y + far {
                continue;
            }
            match b.kind {
                Kind::Star(class) => self.sun(b, at, r, class),
                Kind::Planet(_) | Kind::Moon(_) => self.planet(b, at, r, light_from(g, b)),
                Kind::Station(_, port) => {
                    self.station(b, port, at, r, unit);
                    if r > 20.0 * unit {
                        self.traffic(b, at, r, g.galaxy.stars[g.here].danger);
                    }
                }
            }
        }
    }

    /// Going down to the ground: the world comes closer, air glows, and clouds close in.
    fn fall(&self, g: &Game, left: f32, to: usize) {
        let b = &g.sys.bodies[to];
        let t = 1.0 - (left / crate::land::DESCENT).clamp(0.0, 1.0);
        let (h, mid) = (self.size.y, self.size * 0.5);
        // It begins as large as it was seen from orbit
        let r = h * (1.7 + 9.0 * t.powi(3));
        self.planet(b, vec2(mid.x, h * (0.80 - 0.30 * t) + r * (1.0 - t * t)), r, light_from(g, b));
        let air = physics::air(b, 0.0) > 0.0;
        let me = g.me();
        let tall = h * (0.16 - 0.06 * t);
        let shake = vec2((self.time * 61.0).sin(), (self.time * 47.0).cos()) * h * 0.004 * if air { (1.0 - (t - 0.45).abs() * 3.0).max(0.0) } else { 0.0 };
        let at = mid + shake - vec2(0.0, h * 0.06);
        let heat = if air { (1.0 - ((t - 0.45) / 0.28).powi(2)).max(0.0) } else { 0.0 };
        self.sprite(art::GLOW, at + vec2(0.0, tall * 0.3), Vec2::splat(tall * 2.6), 0.0, light([1.0, 0.5, 0.22], heat));
        for k in 0..3 {
            let w = tall * (0.5 + 0.35 * k as f32);
            self.sprite(art::FLAME, at - vec2(0.0, tall * (0.6 + 0.5 * k as f32)), vec2(w, tall * (1.6 + k as f32)), std::f32::consts::PI, light([1.0, 0.45, 0.18], heat * (0.5 - 0.12 * k as f32)));
        }
        // The nose points down until the engines have to stop the fall
        let turn = std::f32::consts::PI * (1.0 - ((t - 0.62) / 0.2).clamp(0.0, 1.0));
        self.hull(me.class(), me.faction(), at, tall, turn, WHITE);
        if t > 0.68 {
            let dir = Mat2::from_angle(turn);
            for (x, y, w) in ENGINES[drawing(me.class(), me.faction())] {
                self.sprite(art::FLAME, at + dir * vec2(x * tall * 0.5, (y * 0.5 + 0.3) * tall), vec2(w * tall, tall * 0.6), turn, light([0.5, 0.75, 1.0], 1.0));
            }
        }
        // Clouds and dust rush past
        let color = b.world().map_or([0.5; 3], |w| crate::land::biome(w, b.look, b.seed).haze);
        for k in 0..14u64 {
            let q = derive(19, k);
            let u = |s: u32| (q >> s & 255) as f32 / 255.0;
            let y = (u(0) - self.time * (0.35 + 0.5 * u(8))).rem_euclid(1.3) - 0.15;
            let k = ((t - 0.35) * 1.6).clamp(0.0, 1.0) * if air { 0.75 } else { 0.25 };
            self.sprite(art::SMOKE, vec2(u(16) * self.size.x, y * h), Vec2::splat(h * (0.5 + 0.7 * u(24))), u(32) * 6.0, ink(color.map(|c| (c * 1.3).min(1.0)), k * 0.5));
        }
        self.sprite(art::DOT, mid, Vec2::splat(self.size.x * 2.4), 0.0, ink(color, ((t - 0.86) / 0.14).clamp(0.0, 1.0)));
    }

    /// A globe with its night side turned away from the star. Also used in menus.
    fn planet(&self, b: &Body, at: Vec2, r: f32, sun: f32) {
        let (Kind::Planet(world) | Kind::Moon(world)) = b.kind else { return };
        if b.look.starts_with("asteroid") {
            return self.sprite(art::cell(b.look), at, Vec2::splat(r * 2.0), 0.0, WHITE);
        }
        let tilt = ((b.seed >> 8 & 255) as f32 / 255.0 - 0.5) * 0.7;
        let ring = b.ring.map(|name| {
            // Rings are drawn face-on and squashed; the far half goes behind the globe
            let (cell, spin) = (art::cell(name), if name == "ring_uranus" { 1.35 } else { tilt });
            let side = r * if name == "ring_saturn" { 4.7 } else { 4.2 };
            move |near: bool| {
                let size = vec2(side, side * 0.30);
                let part = Rect { y: cell.y + if near { cell.h * 0.5 } else { 0.0 }, h: cell.h * 0.5, ..cell };
                let y = at.y - if near { 0.0 } else { size.y * 0.5 };
                let p = DrawTextureParams { dest_size: Some(vec2(size.x, size.y * 0.5)), source: Some(self.crop(part)), rotation: spin, pivot: Some(at), ..Default::default() };
                draw_texture_ex(&self.atlas, at.x - size.x * 0.5, y, ink([0.92, 0.92, 0.92], 1.0), p);
            }
        });
        if let Some(draw) = &ring {
            draw(false);
        }
        self.surface(b, at, r, tilt, [0.25, 0.28, 0.33]);
        let c = self.cells.shade;
        self.globe(&self.atlas, vec2(c.x + c.w * 0.5, c.y + c.h * 0.5) / ATLAS as f32, c.w * 0.5 / ATLAS as f32 * art::DISC * 0.985, at, r * 1.002, sun, WHITE);
        if let Some(draw) = &ring {
            draw(true);
        }
        let (c, k) = world.air();
        let k = if b.look == "earth" || b.look == "titan" || b.look == "venus" { 0.8 } else if matches!(b.kind, Kind::Moon(_)) || b.look == "mars" { k * 0.3 } else if matches!(world, galaxy::World::Gas | galaxy::World::HotJupiter | galaxy::World::MiniNeptune) { k * 0.45 } else { k };
        if k > 0.01 {
            self.sprite(self.cells.air, at, Vec2::splat(r * 2.0 / art::AIR), sun, light(c, k));
        }
    }

    /// A disc cut from a picture along a mathematical circle, so that its edge stays clean at any size.
    /// `mid` and `half` give the disc within the picture, from 0 to 1.
    fn globe(&self, t: &Texture2D, mid: Vec2, half: f32, at: Vec2, r: f32, turn: f32, color: Color) {
        // More corners when it is close, so that none can be seen
        let n: u16 = if r > 300.0 { 288 } else { 96 };
        let vertex = |p: Vec2, uv: Vec2, c: Color| Vertex::new2(p.extend(0.0), uv, c);
        let mut vertices = vec![vertex(at, mid, color)];
        let mut indices = vec![];
        let feather = 1.0 / r.max(1.0);
        for i in 0..n {
            let d = Vec2::from_angle(i as f32 / n as f32 * std::f32::consts::TAU);
            let (p, uv) = (Vec2::from_angle(turn).rotate(d), mid + d * half);
            // One pixel that fades to nothing instead of a hard step
            vertices.push(vertex(at + p * r * (1.0 - feather * 0.5), uv, color));
            vertices.push(vertex(at + p * r * (1.0 + feather * 0.7), uv, Color::new(0.0, 0.0, 0.0, 0.0)));
            let (a, b) = (1 + i * 2, 1 + (i + 1) % n * 2);
            indices.extend([0, a, b, a, a + 1, b, b, a + 1, b + 1]);
        }
        draw_mesh(&Mesh { vertices, indices, texture: Some(t.clone()) });
    }
    /// The photosphere or surface of a body.
    fn surface(&self, b: &Body, at: Vec2, r: f32, turn: f32, plain: [f32; 3]) {
        match self.picture(b.look) {
            // Slightly inside the drawn disc, whose own edge is already soft
            Some(t) => self.globe(t, Vec2::splat(0.5), 0.5 * art::DISC * 0.988, at, r, turn, WHITE),
            None => self.sprite(art::DOT, at, Vec2::splat(r * 2.2), 0.0, ink(plain, 1.0)),
        }
    }

    fn sun(&self, b: &Body, at: Vec2, r: f32, class: Class) {
        let c = class.color();
        match class {
            Class::BlackHole | Class::Supermassive => {
                // Nothing comes out of the shadow; the hot gas around it is light added on top
                self.sprite(art::DOT, at, Vec2::splat(r * 2.34), 0.0, ink([0.0; 3], 1.0));
                if let Some(t) = self.picture(b.look) {
                    let side = r * 6.0;
                    draw_texture_ex(t, at.x - side * 0.5, at.y - side * 0.5, light([1.0; 3], 0.95 + 0.05 * (self.time * 2.3).sin()), DrawTextureParams { dest_size: Some(Vec2::splat(side)), ..Default::default() });
                } else {
                    self.sprite(art::RING, at, Vec2::splat(r * 5.0), 0.12, light([1.0, 0.7, 0.4], 0.9));
                }
                return;
            }
            Class::Neutron => {
                self.sprite(art::GLOW, at, Vec2::splat(r * 8.0), 0.0, light(c, 0.5));
                return self.sprite(self.cells.neutron, at, Vec2::splat(r * 6.0), self.time * 0.9, WHITE);
            }
            Class::Pulsar | Class::Magnetar | Class::Quark => {
                // Size of the star within its picture
                let (part, turn) = match class { Class::Pulsar => (0.115, physics::beam(b, self.clock) as f32), Class::Magnetar => (0.15, self.time * 0.25), _ => (0.125, self.time * 0.1) };
                self.sprite(art::GLOW, at, Vec2::splat(r * 9.0), 0.0, light(c, 0.35));
                if let Some(t) = self.picture(b.look) {
                    let side = r * 2.0 / part;
                    draw_texture_ex(t, at.x - side * 0.5, at.y - side * 0.5, light([1.0; 3], 1.0), DrawTextureParams { dest_size: Some(Vec2::splat(side)), rotation: turn, ..Default::default() });
                } else {
                    self.sprite(self.cells.neutron, at, Vec2::splat(r * 6.0), self.time * 0.9, WHITE);
                }
                return;
            }
            Class::WolfRayet => {
                // The star blows its own outer layers away
                if let Some(t) = self.picture("wr_wind") {
                    for (k, turn, size) in [(0.9, self.time * 0.006, 7.0), (0.5, 1.9 - self.time * 0.004, 9.5)] {
                        let side = r * size;
                        draw_texture_ex(t, at.x - side * 0.5, at.y - side * 0.5, light([1.0; 3], k), DrawTextureParams { dest_size: Some(Vec2::splat(side)), rotation: turn, ..Default::default() });
                    }
                }
            }
            _ => {}
        }
        let pulse = 1.0 + 0.012 * (self.time * 1.7).sin();
        // The glare of a star that fills the view must not wash everything out
        self.sprite(art::GLOW, at, Vec2::splat(r * 2.0 + (r * 6.0).min(self.size.y * 0.9) * pulse), 0.0, light(c, 0.40));
        self.sprite(self.cells.corona, at, Vec2::splat(r * 2.0 / art::CORONA), self.time * 0.008, light(c, 0.75));
        self.sprite(self.cells.corona, at, Vec2::splat(r * 1.9 / art::CORONA), 2.0 - self.time * 0.006, light(c, 0.35));
        self.surface(b, at, r, self.time * 0.01, c);
        self.sprite(art::GLOW, at, Vec2::splat(r * 2.6), 0.0, light(c, 0.25 * (1.0 - r / self.size.y).clamp(0.25, 1.0)));
    }

    /// Things that float around a station: beacons, a satellite, lost cargo, and wrecks where it is dangerous.
    fn traffic(&self, b: &Body, at: Vec2, r: f32, danger: u8) {
        let put = |cell: Rect, n: u64, far: f32, size: f32, drift: f32| {
            let h = derive(b.seed, 900 + n);
            let a = (h & 1023) as f32 / 1023.0 * 6.283 + self.time * drift;
            let p = at + Vec2::from_angle(a) * r * (far + (h >> 10 & 255) as f32 / 255.0 * 0.5);
            self.sprite(cell, p, Vec2::splat(r * size), a * 3.0, ink([0.9, 0.9, 0.9], 1.0));
            p
        };
        for n in 0..3 {
            let p = put(self.cells.small[1], n, 1.8, 0.17, 0.0);
            if (self.time * 0.5 + n as f32 / 3.0).fract() < 0.15 {
                self.sprite(art::GLOW, p, Vec2::splat(r * 0.5), 0.0, light([1.0, 0.72, 0.35], 0.9));
            }
        }
        put(self.cells.small[2], 5, 2.6, 0.24, 0.006);
        for n in 0..2 {
            put(self.cells.small[0], 7 + n, 1.4, 0.10, 0.004);
        }
        for n in 0..danger as u64 {
            put(self.cells.small[3], 10 + n, 2.9, 0.34, 0.002);
        }
    }

    /// About every third system has a comet on a long ellipse. Its tails always point away from the star.
    fn comet(&self, g: &Game) {
        let seed = g.galaxy.stars[g.here].seed;
        if !matches!(g.mode, Mode::Cruise | Mode::Roam) || seed % 3 != 1 {
            return;
        }
        // Kepler's equation, solved by a few steps, so that it hurries past the star
        let (a, e) = (17.0 * galaxy::AU, 0.96f64);
        let year = std::f64::consts::TAU * (a.powi(3) / g.sys.bodies[0].gm).sqrt();
        let mean = (g.clock / year + 0.97 + (seed >> 8 & 255) as f64 / 255.0 * 0.06) * std::f64::consts::TAU;
        let mut x = mean + e * mean.sin();
        for _ in 0..12 {
            x -= (x - e * x.sin() - mean) / (1.0 - e * x.cos());
        }
        let turn = DVec2::from_angle((seed >> 16 & 255) as f64 * 0.0246);
        let pos = turn.rotate(dvec2(a * (x.cos() - e), a * (1.0 - e * e).sqrt() * x.sin()));
        // The tail grows to a tenth of the way from the Sun to the Earth, but only in the warmth of the star
        let size = ((0.1 * galaxy::AU) as f32 * self.zoom).clamp(26.0 * self.size.y / 720.0, self.size.y * 2.0) * (2.0 * galaxy::AU / pos.length()).clamp(0.3, 1.4) as f32;
        let d = g.sys.bodies[0].pos - pos;
        self.sprite(self.cells.comet, self.screen(pos), Vec2::splat(size * 2.0), d.y.atan2(d.x) as f32, ink([1.0; 3], 0.9));
    }

    fn station(&self, b: &Body, port: Port, at: Vec2, r: f32, unit: f32) {
        if r < 7.0 * unit {
            let s = 13.0 * unit;
            self.sprite(art::RING, at, vec2(s, s), 0.0, light([1.0, 0.72, 0.35], 0.9));
            self.sprite(art::GLOW, at, vec2(s, s) * 0.8, 0.0, light([1.0, 0.72, 0.35], 0.9));
            return;
        }
        if let Some(h) = carrier(port) {
            // It flies along its orbit, engines glowing
            let face = b.vel.as_vec2().to_angle() + std::f32::consts::FRAC_PI_2;
            let turn = Mat2::from_angle(face);
            for (x, y, w) in nozzles(h, b.faction) {
                let p = at + turn * vec2(x, y) * r;
                self.sprite(art::GLOW, p, Vec2::splat(w * r * 3.0), 0.0, light(b.faction.color(), 0.55 + 0.1 * (self.time * 3.0).sin()));
            }
            self.hull(h, b.faction, at, r * 2.08, face, WHITE);
            return;
        }
        // Wheels turn to make gravity; platforms hold still
        let spin = (b.seed & 63) as f32 * 0.1 + self.time * match port { Port::Ring => 0.05, Port::Cylinder => 0.03, _ => 0.003 };
        self.port(b, port, at, r, spin);
        for i in 0..2 {
            if (self.time * 0.7 + i as f32 * 0.5).fract() < 0.12 {
                let p = at + Vec2::from_angle(spin + i as f32 * std::f32::consts::PI) * r * 0.97;
                self.sprite(art::GLOW, p, Vec2::splat(r * 0.32), 0.0, light(if i == 0 { [1.0, 0.25, 0.2] } else { [0.3, 1.0, 0.4] }, 1.0));
            }
        }
    }
    fn port(&self, b: &Body, port: Port, at: Vec2, r: f32, spin: f32) {
        if let Some(h) = carrier(port) {
            return self.hull(h, b.faction, at, r * 2.0, 0.6, WHITE);
        }
        if let Some(t) = self.picture(port_look(port, b.faction)) {
            let side = r * 2.1;
            draw_texture_ex(t, at.x - side * 0.5, at.y - side * 0.5, WHITE, DrawTextureParams { dest_size: Some(Vec2::splat(side)), rotation: spin, ..Default::default() });
            self.sprite(art::GLOW, at, Vec2::splat(r * 0.4), 0.0, light(b.faction.color(), 0.18 + 0.10 * (self.time * 2.0).sin()));
        } else {
            self.sprite(art::RING, at, Vec2::splat(r * 2.0), 0.0, light(b.faction.color(), 0.8));
        }
    }

    /// Dust around the ship: without it, speed cannot be felt in empty space.
    fn dust(&self) {
        // It falls together with the ship
        let base = self.base;
        // When the camera backs off, the grains grow farther apart, so that their number on the screen stays the same
        let wide = (self.view as f64 / 1100.0).log2().round().exp2();
        let cell = 170.0 * wide / self.quality.stars as f64;
        let half = self.size.as_dvec2() / self.zoom as f64 * 0.5;
        let (a, b) = (((self.cam - base - half) / cell).floor(), ((self.cam - base + half) / cell).floor());
        for y in a.y as i64..=b.y as i64 {
            for x in a.x as i64..=b.x as i64 {
                let h = derive(31, (x as u64).wrapping_mul(0x1_0001) ^ (y as u64).wrapping_mul(0x9E37_79B1));
                let u = |s: u32| (h >> s & 255) as f64 / 255.0;
                let at = self.screen(base + dvec2(x as f64 + u(0), y as f64 + u(8)) * cell);
                self.sprite(art::GLOW, at, Vec2::splat((2.5 + 3.0 * u(16) as f32) * (self.zoom * wide as f32).max(0.5)), 0.0, light([0.6, 0.75, 0.85], 0.35));
            }
        }
    }

    /// Lost cargo and other things to pick up.
    fn drifting(&self, g: &Game) {
        let unit = self.size.y / 720.0;
        for d in &g.drift {
            let at = self.screen(d.pos);
            let c = match d.what { Loot::Goods(..) => [0.45, 1.0, 0.75], Loot::Find(_) => [1.0, 0.75, 0.35] };
            let s = (7.0 * self.zoom).max(13.0 * unit);
            self.sprite(self.cells.small[0], at, Vec2::splat(s), self.time * 0.4 + d.pos.x as f32 % 7.0, WHITE);
            self.sprite(art::GLOW, at, Vec2::splat(s * 2.6), 0.0, light(c, 0.35 + 0.35 * (self.time * 4.0).sin().max(0.0)));
        }
    }

    /// A ship as tall as `size`, nose up when `face` is zero.
    fn hull(&self, h: Hull, f: Faction, at: Vec2, size: f32, face: f32, color: Color) {
        let c = self.cells.ships[drawing(h, f)];
        self.sprite(c, at, vec2(size * c.w / c.h, size), face, color);
    }

    fn shots(&self, g: &Game) {
        let unit = self.size.y / 720.0;
        for b in &g.bolts {
            let c = if b.team == Team::Player { [0.45, 1.0, 0.75] } else { team_color(b.team) };
            let (at, a) = (self.screen(b.pos), b.vel.to_angle());
            // Shots grow with the ship that fires them, and never get too small to see
            let k = ((b.from / 36.0).powf(0.8) * self.zoom).max(0.55 * unit);
            let bar = |long: f32, wide: f32, c: [f32; 3], bright: f32| self.sprite(art::STREAK, at, vec2(long, wide) * k, a, light(c, bright));
            match b.kind {
                Part::Beam => { bar(34.0, 5.0, c, 1.0); bar(26.0, 2.4, [1.0; 3], 0.9); }
                Part::Railgun => { bar(80.0, 4.0, [0.6, 0.75, 1.0], 1.0); bar(60.0, 2.0, [1.0; 3], 1.0); }
                Part::Missile => {
                    bar(9.0, 4.5, [0.9, 0.9, 0.9], 1.0);
                    self.sprite(art::FLAME, at - Vec2::from_angle(a) * 9.0 * k, vec2(5.0, 16.0) * k, a + std::f32::consts::FRAC_PI_2, light([1.0, 0.6, 0.3], 1.0));
                }
                Part::Plasma => {
                    self.sprite(art::GLOW, at, Vec2::splat(22.0 * k), 0.0, light(c, 1.0));
                    self.sprite(art::GLOW, at, Vec2::splat(9.0 * k), 0.0, light([1.0; 3], 1.0));
                }
                _ => { bar(16.0, 4.5, [1.0, 0.78, 0.4], 1.0); bar(9.0, 2.4, [1.0; 3], 0.9); }
            }
        }
    }

    fn ships(&mut self, g: &Game, dt: f32) {
        let unit = self.size.y / 720.0;
        let cruise = matches!(g.mode, Mode::Cruise | Mode::Roam);
        let hidden = matches!(g.mode, Mode::Dead(_) | Mode::Docked(_));
        let mine = g.me().spec().length;
        self.shots(g);
        for (i, s) in g.ships.iter().enumerate().skip(usize::from(hidden)) {
            let at = self.screen(s.pos);
            let long = s.spec().length;
            // True size, unless the ship would be lost on the screen. Larger classes stay larger even then
            let least = if cruise { 40.0 } else { (if i == 0 { 26.0 } else { 20.0 }) * if i == 0 { 1.0 } else { (long / mine).powf(0.3).clamp(0.6, 2.4) } };
            let size = (long * 1.04 * self.zoom).max(least * unit);
            let half = size * 0.5;
            let turn = Mat2::from_angle(s.angle + std::f32::consts::FRAC_PI_2);
            let face = s.angle + std::f32::consts::FRAC_PI_2;
            let kind = drawing(s.class(), s.faction());
            let cell = self.cells.ships[kind];
            if s.thrust > 0.02 && !s.ai.adrift {
                let glow = s.faction().color();
                let hot = if s.boosting > 0.0 { 0.5 } else { 0.0 };
                let color = [0.35, 0.65, 1.0].map(|v: f32| v).iter().zip(glow).map(|(a, b)| (a * 0.6 + b * 0.4 + hot * 0.4).min(1.0)).collect::<Vec<_>>();
                let color = [color[0], color[1], color[2]];
                let flick = 0.9 + 0.1 * (self.time * 47.0 + s.id as f32).sin();
                for (ex, ey, w) in ENGINES[kind] {
                    let nozzle = at + turn * vec2(ex * half, ey * half);
                    let len = (w * size * (1.1 + 3.2 * s.thrust)).min(size * 0.7) * flick;
                    self.sprite(art::FLAME, nozzle + turn * vec2(0.0, len * 0.46), vec2(w * half * 1.5, len), face, light(color, 1.0));
                    self.sprite(art::GLOW, nozzle, Vec2::splat(w * half * 2.6), 0.0, light(color, 0.6 * s.thrust.min(1.0)));
                }
            }
            let pulled = if i == 0 && !cruise { physics::stretch(g.tide) } else { 1.0 };
            if let Some((mid, ..)) = self.lens.filter(|_| pulled > 1.01) {
                // Spaghettification: longer towards the star, thinner across, and redder as light climbs out
                let red = g.rate as f32;
                self.noodle(cell, at, size, face, (at - mid).to_angle(), pulled, Color::new(1.0, 0.35 + 0.65 * red, 0.25 + 0.75 * red, 1.0));
            } else {
                self.hull(s.class(), s.faction(), at, size, face, if s.ai.adrift { ink([0.55, 0.52, 0.5], 1.0) } else { WHITE });
            }
            if has_turrets(s.class()) && size > 46.0 * unit {
                // Turrets follow the enemy
                let foe = if i == 0 { g.target_pos().filter(|_| matches!(g.target, Some(Target::Ship(_)))) } else { s.ai.target.and_then(|t| g.ships.iter().find(|o| o.id == t)).map(|o| o.pos) };
                let gun = foe.map_or(face, |p| (p - s.pos).as_vec2().to_angle() + std::f32::consts::FRAC_PI_2);
                let guns = &s.spec().guns;
                for (k, (x, y)) in MOUNTS[kind].iter().enumerate().filter(|_| !guns.is_empty()) {
                    let look = self.cells.turrets[Part::WEAPONS.iter().position(|w| *w == guns[k % guns.len()].kind).unwrap_or(0)];
                    self.sprite(look, at + turn * vec2(x * half, y * half), Vec2::splat(size * 0.065), gun, WHITE);
                }
            }
            if s.plasma > 0.02 {
                // Air glows in front of the ship and trails behind it
                let v = (s.vel.as_dvec2() + g.anchor.vel - g.sys.bodies[g.anchor.host].vel).as_vec2().normalize_or_zero();
                let k = s.plasma;
                self.sprite(art::GLOW, at + v * size * 0.25, Vec2::splat(size * (1.3 + k)), 0.0, light([1.0, 0.55, 0.25], 0.9 * k));
                self.sprite(art::STREAK, at - v * size * (0.6 + 1.6 * k), vec2(size * (1.5 + 4.0 * k), size * 1.1), v.to_angle(), light([1.0, 0.38, 0.14], k));
            }
            if s.quiet < 0.35 && s.shield > 0.0 {
                let wide = (size * cell.w / cell.h * 1.5).max(size * 0.55);
                self.sprite(art::RING, at, vec2(wide, size * 1.2), face, light([0.35, 0.75, 1.0], (0.35 - s.quiet) * 2.6));
            }
            // A damaged hull trails smoke
            if s.hull < s.spec().hull * 0.4 && self.rng.chance(dt * 9.0) {
                let p = Particle { pos: s.pos, vel: s.vel * 0.4, age: 0.0, life: 0.9, size: long * 0.4, grow: long, color: [0.20, 0.17, 0.16], sprite: art::SMOKE, glow: false };
                self.emit(p);
            }
            if s.ai.adrift && (self.time * 0.8).fract() < 0.12 {
                self.sprite(art::GLOW, at, Vec2::splat(size * 1.2), 0.0, light([1.0, 0.3, 0.2], 1.0));
            }
            if i == 0 && s.heat > 70.0 {
                self.sprite(art::GLOW, at, Vec2::splat(size * 1.5), 0.0, light([1.0, 0.35, 0.1], (s.heat - 70.0) / 60.0));
            }
        }
    }

    /// A sprite pulled along the direction `along` and squeezed across it, keeping its area.
    fn noodle(&self, cell: Rect, at: Vec2, size: f32, face: f32, along: f32, pull: f32, color: Color) {
        let m = Mat2::from_angle(along) * Mat2::from_diagonal(vec2(pull, 1.0 / pull.sqrt())) * Mat2::from_angle(face - along);
        let vertices = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].map(|(x, y)| {
            let uv = vec2(cell.x + cell.w * (x + 1.0) * 0.5, cell.y + cell.h * (y + 1.0) * 0.5) / ATLAS as f32;
            Vertex::new2((at + m * vec2(x * cell.w / cell.h, y) * size * 0.5).extend(0.0), uv, color)
        }).to_vec();
        draw_mesh(&Mesh { vertices, indices: vec![0, 1, 2, 0, 2, 3], texture: Some(self.atlas.clone()) });
    }

    fn sparks(&mut self, dt: f32) {
        self.particles.retain_mut(|p| {
            p.age += dt;
            p.pos += (p.vel * dt).as_dvec2();
            p.vel *= 1.0 - (dt * 1.2).min(1.0);
            p.age < p.life
        });
        for p in &self.particles {
            let t = p.age / p.life;
            let k = (1.0 - t).powf(1.3);
            let s = (p.size + p.grow * t) * self.zoom;
            self.sprite(p.sprite, self.screen(p.pos), vec2(s, s), t * 0.8, if p.glow { light(p.color, k) } else { ink(p.color, k * 0.5) });
        }
    }

    /// A ship in a menu, drawn straight to the screen, `size` pixels long. `face` turns it.
    pub fn show(&self, h: Hull, f: Faction, at: Vec2, size: f32, face: f32) {
        gl_use_material(&self.material);
        let c = self.cells.ships[drawing(h, f)];
        self.stamp(c, at, vec2(size * c.w / c.h, size), face, WHITE);
        gl_use_default_material();
    }

    /// Many small sprites on the screen in one go: cell, place, size and colour.
    pub fn marks(&self, list: &[(Rect, Vec2, f32, Color)]) {
        gl_use_material(&self.material);
        for (cell, at, size, color) in list {
            // On the screen, which may be larger than the world picture
            self.stamp(*cell, *at, Vec2::splat(*size), 0.0, *color);
        }
        gl_use_default_material();
    }

    /// Any body of the current system in a menu.
    pub fn body(&mut self, b: &Body, at: Vec2, r: f32) {
        gl_use_material(&self.material);
        // Menus are drawn on the screen itself, not on the smaller canvas
        let size = std::mem::replace(&mut self.size, vec2(screen_width(), screen_height()));
        match b.kind {
            Kind::Star(c) => self.sun(b, at, r * match c { Class::BlackHole | Class::Supermassive => 0.36, Class::Neutron => 0.5, Class::Pulsar | Class::Magnetar | Class::Quark => 0.22, _ => 0.62 }, c),
            Kind::Station(_, port) => self.port(b, port, at, r, self.time * 0.03),
            _ => self.planet(b, at, r * if b.ring.is_some() { 0.55 } else { 0.92 }, -2.6),
        }
        self.size = size;
        gl_use_default_material();
    }
}

/// Direction from which a world is lit: the star that it belongs to.
fn light_from(g: &Game, b: &Body) -> f32 {
    let mut host = b.parent;
    while !g.sys.bodies[host].is_star() {
        host = g.sys.bodies[host].parent;
    }
    let d = g.sys.bodies[host].pos - b.pos;
    d.y.atan2(d.x) as f32
}

/// Colour of a ship on the radar and in the HUD.
pub fn blip(s: &Ship, wanted: bool) -> [f32; 3] {
    if s.team == Team::Police && wanted { [1.0, 0.42, 0.32] } else { team_color(s.team) }
}
