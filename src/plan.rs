//! Lays out the rooms of `deck.rs`. A station gets its shape from its kind, its people and a seed: rings, twin rings,
//! spirals, stars, triangles, crescents. Its far districts lie at their true distance, with tram lines in between.
//! Ships follow their true outline.

use crate::arms::{Arm, Fray};
use crate::deck::*;
use crate::galaxy::Port;
use crate::kinds::{Faction, Hull};
use crate::people::{Crew, Person, Role};
use crate::rng::{derive, Rng};
use crate::shape::{Block, Shape};
use macroquad::math::{vec2, Rect, Vec2};
use std::collections::HashMap;
use std::f32::consts::{FRAC_PI_2, FRAC_PI_3, PI, TAU};

/// Thickness of a wall between two rooms of a station.
const WALL: f32 = 0.6;

/// A room as seen from its back wall: x from the middle, y towards the door.
#[derive(Clone, Copy)]
pub(crate) struct Nook { pub back: Vec2, pub out: Vec2, pub w: f32, pub h: f32 }

impl Nook {
    pub(crate) fn at(&self, x: f32, y: f32) -> Vec2 {
        self.back - self.out.perp() * x + self.out * y
    }
    /// The turn of a thing whose front looks towards the door when `t` is 0.
    pub(crate) fn turn(&self, t: f32) -> f32 {
        self.out.to_angle() - FRAC_PI_2 + t
    }
}

/// A corridor. `stops` are the points of the net of paths on it, by their place from 0 to 1.
pub(crate) struct Lane { slab: usize, wide: f32, stops: Vec<(f32, usize)> }

/// How a room is attached to a corridor.
#[derive(Clone, Copy)]
pub(crate) struct Want { pub room: Room, pub wide: f32, pub deep: f32, pub floor: Tile, pub pod: bool }

pub(crate) struct Build { pub d: Deck, pub keep: Vec<Block>, seed: u64, lanes: Vec<Lane>, pub r: Rng,
    /// Rooms may not leave the hull of a ship: which one, and the size of the picture in metres.
    hull: Option<(Hull, Faction, f32)>,
    wall: f32, pub door: f32,
    /// Places that must stay empty, such as the berth outside.
    shut: Vec<Shape>,
    pub nooks: HashMap<usize, Nook>,
    /// Streets of the far districts, which get their benches at the end.
    promenades: Vec<usize>,
    /// Rooms are cut open to space only where nothing lies behind them.
    part: u8 }

impl Build {
    pub(crate) fn new(site: Site, faction: Faction, seed: u64) -> Build {
        let d = Deck { site, faction, bounds: Rect::default(), slabs: vec![], edges: vec![], zones: vec![], props: vec![], lamps: vec![], desks: vec![], seats: vec![], folk: vec![], nodes: vec![], grid: Default::default(), ship: None, berth: None, long: 0.0, pos: Vec2::ZERO, vel: Vec2::ZERO, face: 0.0, steps: 0.0, time: 0.0, path: vec![], pace: 0.0, health: 1.0, fray: Fray::default(), social: Default::default(), mix: 0.8, crowd: 0, rng: Rng(derive(seed, 0xDEC)) };
        Build { d, keep: vec![], seed, lanes: vec![], r: Rng(derive(seed, 0x9A11)), hull: None, wall: WALL, door: 3.0, shut: vec![], nooks: HashMap::new(), promenades: vec![], part: 0 }
    }

    // --- Floors ---

    pub(crate) fn zone(&mut self, room: Room, hub: Vec2) -> usize {
        self.d.zones.push(Zone { room, area: Rect::default(), door: None, into: Vec2::ZERO, hub, part: self.part });
        self.d.zones.len() - 1
    }
    pub(crate) fn slab(&mut self, shape: Shape, floor: Tile, zone: usize, swift: bool) -> usize {
        let i = self.d.slabs.len();
        let bounds = shape.bounds();
        self.d.slabs.push(Slab { shape, floor, zone, glass: [false; 4], swift, bounds });
        let step = |m: f32| ((m / 4.0).ceil() as i32).max(1);
        let far = match shape { Shape::Arc { far, a0, a1, .. } => far * (a1 - a0), _ => 0.0 };
        let (n, m) = (step(shape.size().x.max(far)), step(shape.size().y));
        for a in 0..=n {
            for b in 0..=m {
                let p = shape.point(a as f32 / n as f32, b as f32 / m as f32);
                for q in [vec2(-4.0, -4.0), vec2(4.0, -4.0), vec2(4.0, 4.0), vec2(-4.0, 4.0)] {
                    let list = &mut self.d.grid.entry(cell(p + q)).or_default().slabs;
                    if list.last() != Some(&(i as u32)) {
                        list.push(i as u32);
                    }
                }
            }
        }
        i
    }
    pub(crate) fn lane(&mut self, shape: Shape, zone: usize, swift: bool) -> usize {
        let slab = self.slab(shape, if swift { Tile::Hangar } else { Tile::Floor }, zone, swift);
        if swift {
            self.d.slabs[slab].glass = [true; 4];
        }
        self.lanes.push(Lane { slab, wide: shape.size().y, stops: vec![] });
        self.lanes.len() - 1
    }
    pub(crate) fn line(&mut self, a: Vec2, b: Vec2, wide: f32, zone: usize, swift: bool) -> usize {
        self.lane(Shape::strip(a, b, wide), zone, swift)
    }
    pub(crate) fn shape(&self, lane: usize) -> Shape {
        self.d.slabs[self.lanes[lane].slab].shape
    }
    pub(crate) fn mid(&self, lane: usize, s: f32) -> Vec2 {
        self.shape(lane).point(s, 0.5)
    }
    pub(crate) fn node(&mut self, pos: Vec2) -> usize {
        self.d.nodes.push(Node { pos, links: vec![] });
        self.d.nodes.len() - 1
    }
    pub(crate) fn link(&mut self, a: usize, b: usize) {
        let far = self.d.nodes[a].pos.distance(self.d.nodes[b].pos);
        if a != b && !self.d.nodes[a].links.iter().any(|l| l.0 == b as u32) {
            self.d.nodes[a].links.push((b as u32, far));
            self.d.nodes[b].links.push((a as u32, far));
        }
    }
    /// How far the hull reaches above and below its middle line.
    pub(crate) fn reach(&self, x: f32) -> Option<(f32, f32)> {
        let (h, f, long) = self.hull?;
        outline(h, f, 0.5 - x / long).map(|(a, b)| (a * long * 0.5, b * long * 0.5))
    }
    /// The narrowest reach over a stretch of the hull.
    pub(crate) fn slim(&self, x0: f32, x1: f32) -> f32 {
        let n = ((x1 - x0).abs() / (self.hull.map_or(1.0, |h| h.2) / 126.0)).ceil().max(4.0) as i32;
        (0..=n).map(|i| self.reach(x0 + (x1 - x0) * i as f32 / n as f32).map_or(0.0, |(a, b)| a.min(b))).fold(f32::MAX, f32::min)
    }
    pub(crate) fn vacant(&self, shape: &Shape) -> bool {
        let g = shape.grown(self.wall * 0.92);
        let size = g.size();
        let step = if self.wall < 0.4 { 0.7 } else { 1.6 };
        let (n, m) = ((size.x / step).ceil().max(2.0) as i32, (size.y / step).ceil().max(2.0) as i32);
        let good = |p: Vec2| {
            !self.d.open(p) && !self.shut.iter().any(|s| s.contains(p)) && (self.hull.is_none() || self.reach(p.x).is_some_and(|(up, down)| p.y > -up + self.wall && p.y < down - self.wall))
        };
        // The border first, as it is there that most rooms fail
        (0..=n).all(|i| good(g.point(i as f32 / n as f32, 1.0)) && good(g.point(i as f32 / n as f32, 0.0))) && (0..=n).all(|i| (1..m).all(|j| good(g.point(i as f32 / n as f32, j as f32 / m as f32))))
    }

    /// A room beside a corridor at the place `s` of it, on its near (-1) or far (1) side, with a door between them.
    pub(crate) fn attach(&mut self, lane: usize, s: f32, side: f32, w: Want) -> Option<usize> {
        let shape = self.shape(lane);
        let p = shape.point(s, 0.5);
        let edge = shape.point(s, if side > 0.0 { 1.0 } else { 0.0 });
        let n = (edge - p).normalize_or(Vec2::Y);
        let gap = p.distance(edge) + self.wall;
        // Where a wall stands at a slant to the door, the threshold must reach further in on both sides
        let mut slant = 0.0;
        if let Shape::Arc { far, a0, a1, sides, lean, .. } = shape {
            // No door in a corner
            let one = TAU / sides.max(1) as f32;
            let off = (a0 + (a1 - a0) * s - lean).rem_euclid(one);
            if sides > 2 {
                slant = (off - one * 0.5).abs().tan() * self.door * 0.5;
            }
            if sides > 2 && off.min(one - off) * far < self.door * 0.5 + 1.6 {
                return None;
            }
        }
        for k in [1.0f32, 0.85, 0.7, 0.55] {
            if w.pod && k < 0.8 && self.hull.is_none() {
                break;
            }
            let deep = w.deep * k;
            let (room, nook) = if w.pod {
                let r = (w.wide.min(deep) * 0.56).max(1.0);
                let c = p + n * (gap + 0.5 + r);
                let sides = if self.d.faction == Faction::Synthetic { 6 } else { 0 };
                (Shape::ring(c, 0.0, r, sides, n.to_angle()), Nook { back: c + n * r * 0.96, out: -n, w: r * 1.8, h: r * 1.96 })
            } else {
                match shape {
                    Shape::Quad(_) => {
                        let u = n.perp() * w.wide * 0.5;
                        let (a, b) = (p + n * gap, p + n * (gap + deep));
                        (Shape::Quad([a - u, a + u, b + u, b - u]), Nook { back: b, out: -n, w: w.wide, h: deep })
                    }
                    Shape::Arc { c, near, far, a0, a1, sides, lean } => {
                        let cos = if sides > 2 { (PI / sides as f32).cos() } else { 1.0 };
                        let (r0, r1) = if side > 0.0 { (far + self.wall / cos, far + (self.wall + deep) / cos) } else { (near - (self.wall + deep) / cos, near - self.wall / cos) };
                        if r0 < 3.0 {
                            continue;
                        }
                        let a = a0 + (a1 - a0) * s;
                        let turn = w.wide * 0.5 / if side > 0.0 { r0 + deep * 0.35 } else { r1 * 0.9 };
                        let room = Shape::Arc { c, near: r0, far: r1, a0: a - turn, a1: a + turn, sides, lean };
                        (room, Nook { back: room.point(0.5, if side > 0.0 { 1.0 } else { 0.0 }), out: -n, w: w.wide, h: deep })
                    }
                }
            };
            // The door may lie in a corner of the neighbour, too
            let inner = p + n * (gap + if w.pod { 1.6 } else { 0.4 });
            let door = Shape::strip(p + n * (p.distance(edge) * 0.7 - slant).max(0.0), inner + n * slant, self.door);
            let hall = Shape::strip(p + n * (gap - 0.1), inner, self.door);
            if !self.vacant(&room) || !(0..=4).all(|i| [0.0, 1.0].iter().all(|t| !self.d.open(hall.point(i as f32 / 4.0, *t)) || i == 0)) {
                continue;
            }
            let zone = self.zone(w.room, nook.at(0.0, nook.h * 0.6));
            let slab = self.slab(room, w.floor, zone, false);
            let back = if side > 0.0 || w.pod { 2 } else { 0 };
            self.d.slabs[slab].glass[back] = matches!(w.room, Room::Lounge | Room::View | Room::Cafe | Room::Garden) || self.hull.is_none() && self.r.chance(0.25);
            self.slab(door, w.floor, zone, false);
            let at = p + n * (gap - self.wall * 0.5);
            (self.d.zones[zone].door, self.d.zones[zone].into) = (Some(at), n);
            let inside = at + n * (self.wall * 0.5 + if self.wall < 0.4 { 0.6 } else { 1.5 });
            let tight = if self.wall < 0.4 { 0.9 } else { 2.4 };
            self.keep.push(Block::way(p, inside, tight));
            if self.wall > 0.4 {
                self.keep.push(Block::way(inside, nook.at(0.0, nook.h * 0.45), tight));
            }
            let (a, b, c) = (self.node(p), self.node(at), self.node(inside));
            self.link(a, b);
            self.link(b, c);
            self.lanes[lane].stops.push((s, a));
            self.nooks.insert(zone, nook);
            return Some(zone);
        }
        None
    }

    // --- Things ---

    /// Places furniture, if there is room and nothing important would be blocked.
    pub(crate) fn put(&mut self, kind: &'static str, pos: Vec2, turn: f32) -> bool {
        let b = Block::new(pos, half(kind), turn);
        let c = b.corners();
        let spots = [c[0], c[1], c[2], c[3], c[0].lerp(c[1], 0.5), c[1].lerp(c[2], 0.5), c[2].lerp(c[3], 0.5), c[3].lerp(c[0], 0.5), pos];
        // The middle of a street stays free
        let street = |p: Vec2| self.lanes.iter().map(|l| &self.d.slabs[l.slab]).any(|s| s.bounds.contains(p) && s.shape.contains(p) && (s.swift || (s.shape.place(p).y - 0.5).abs() * s.shape.size().y < 1.25));
        let bad = spots.iter().any(|p| !self.d.open(*p) || street(*p))
            || self.keep.iter().any(|k| k.meets(&b, 0.0))
            || self.d.near(pos, 6.0, |n| &n.props).any(|i| self.d.props[i as usize].block().meets(&b, 0.14))
            || self.d.ship.is_some_and(|s| spots.iter().any(|p| s.holds(*p, 1.8) || (p.x - s.pos.x).abs() < s.long * 0.52 + 2.0 && s.reach(p.x.clamp(s.pos.x - s.long * 0.46, s.pos.x + s.long * 0.46)).is_some_and(|(up, down)| p.y > s.pos.y - up - 1.6 && p.y < s.pos.y + down + 1.6)));
        if bad {
            return false;
        }
        self.place(kind, pos, turn);
        true
    }
    pub(crate) fn place(&mut self, kind: &'static str, pos: Vec2, turn: f32) {
        let i = self.d.props.len() as u32;
        self.d.grid.entry(cell(pos)).or_default().props.push(i);
        self.d.props.push(Prop { kind, pos, turn, half: half(kind) });
    }
    pub(crate) fn slab_of(&self, lane: usize) -> usize {
        self.lanes[lane].slab
    }
    /// Against the wall on the left (-1) or right (1) of a nook, `y` metres from the back. Moves inwards until it fits.
    pub(crate) fn side(&mut self, n: Nook, kind: &'static str, side: f32, y: f32, turn: f32) -> bool {
        let h = half(kind);
        let h = if turn.sin().abs() > 0.7 { vec2(h.y, h.x) } else { h };
        let y = y.max(h.y + 0.2);
        (0..8).any(|i| { let x = n.w * 0.5 - h.x - 0.25 - i as f32 * 0.4; x > h.x + 0.5 && self.put(kind, n.at(side * x, y), n.turn(turn)) })
    }
    /// The desk with its keeper at the back of the room, and a free way from there to the door.
    pub(crate) fn keeper(&mut self, n: Nook, kind: &'static str, what: Use, title: &'static str, verb: &'static str, person: Person) {
        let h = half(kind);
        let turn = if kind == "desk" { PI } else { 0.0 };
        let first = h.y / 0.46 * 0.5 + if kind == "bar" { 0.1 } else { 0.85 };
        // In a round room there is more space further from the wall
        let y = (0..14).map(|i| first + i as f32 * 0.25).find(|y| self.put(kind, n.at(0.0, *y), n.turn(turn))).unwrap_or(first);
        let front = y + h.y + 0.9;
        let stand = n.at(0.0, if kind == "bar" { y - 0.25 } else { (y - 0.62).max(0.6) });
        let spot = n.at(0.0, front);
        self.keep.push(Block::way(spot - n.out * 0.5, n.at(0.0, n.h + 0.5), 2.3));
        self.staff(&person, stand, n.turn(FRAC_PI_2));
        self.d.desks.push(Desk { what, pos: stand, spot, title, verb, person: Some(person) });
    }
    pub(crate) fn staff(&mut self, p: &Person, pos: Vec2, face: f32) {
        let look = if matches!(p.role, Role::Commander | Role::Harbourmaster | Role::Governor) { 4 } else { 1 + (p.seed % 3) as u8 };
        let room = self.d.zone(pos).unwrap_or(0);
        self.d.folk.push(Folk { face, post: true, seed: p.seed, role: p.role, ..Folk::new(p.faction, look, pos, room) });
    }
    pub(crate) fn person(&self, n: u64, role: Role) -> Person {
        let f = if Rng(derive(self.seed, 0xFA + n)).chance(0.88) { self.d.faction } else { Faction::ALL[(derive(self.seed, n) % 3) as usize] };
        Person::new(derive(self.seed, 0xDE5C + n), f, role)
    }

    pub(crate) fn furnish(&mut self, zone: usize) {
        let (room, Some(n)) = (self.d.zones[zone].room, self.nooks.get(&zone).copied()) else { return };
        if self.works(room, n) { return }
        let q = FRAC_PI_2;
        let small = self.wall < 0.4;
        let list: &[(&'static str, f32, f32, f32)] = match room {
            Room::Quarters if small => &[("bed", -1.0, 0.0, 0.0), ("bed", 1.0, 0.0, 0.0), ("plant1", 1.0, 3.6, 0.0)],
            Room::Hold if small => &[("crate2", -1.0, 0.0, 0.0), ("barrels", 1.0, 0.0, 0.0), ("crate1", -1.0, 3.2, 0.0), ("crate1", 1.0, 3.2, 0.0)],
            Room::Shields if small => &[("emitter", -1.0, 0.0, 0.0), ("terminal", 1.0, 0.0, 0.0), ("terminal", 1.0, 2.4, q)],
            Room::Weapons if small => &[("breech", -1.0, 0.0, 0.0), ("rack", 1.0, 1.0, -q), ("breech", 1.0, 0.0, 0.0)],
            Room::Air if small => &[("scrubber", -1.0, 0.0, 0.0), ("pump", 1.0, 0.0, 0.0), ("plant1", 1.0, 3.0, 0.0)],
            Room::Airlock if small => &[("locker", -1.0, 0.0, 0.0), ("locker", 1.0, 0.0, 0.0), ("crate1", -1.0, 3.2, 0.0)],
            Room::Market => &[("stall", -1.0, 5.4, q), ("stall", 1.0, 5.4, -q), ("crate2", -1.0, 1.7, 0.0), ("container", 1.0, 1.4, 0.0), ("barrels", 1.0, 9.0, 0.0), ("crate1", -1.0, 9.0, 0.0)],
            Room::Services => &[("pump", -1.0, 1.4, 0.0), ("pump", -1.0, 3.8, 0.0), ("bench", 1.0, 5.2, -q), ("barrels", 1.0, 1.5, 0.0), ("medbed", -1.0, 7.4, 0.0)],
            Room::Shipyard => &[("holotable", -1.0, 4.4, 0.0), ("holotable", 1.0, 4.4, 0.0), ("terminal", -1.0, 1.0, 0.0), ("terminal", 1.0, 1.0, 0.0), ("plant2", -1.0, 8.4, 0.0), ("plant2", 1.0, 8.4, 0.0)],
            Room::Outfitting => &[("engine", -1.0, 3.6, q), ("rack", 1.0, 2.4, -q), ("rack", 1.0, 5.9, -q), ("crate1", -1.0, 7.4, 0.0), ("bench", -1.0, 9.6, 0.0)],
            Room::Lounge | Room::Cafe => &[("table", -1.0, 5.6, 0.0), ("table", 1.0, 5.6, 0.0), ("sofa", -1.0, 8.8, PI), ("sofa", 1.0, 8.8, PI), ("plant1", -1.0, 1.2, 0.0), ("plant1", 1.0, 1.2, 0.0)],
            Room::Missions => &[("board", -1.0, 0.8, 0.0), ("board", 1.0, 0.8, 0.0), ("sofa", -1.0, 5.4, -q), ("holotable", 1.0, 5.2, 0.0), ("terminal", -1.0, 8.4, q)],
            Room::Office => &[("server", -1.0, 1.4, 0.0), ("plant2", 1.0, 1.4, 0.0), ("sofa", 1.0, 5.4, q), ("table", -1.0, 5.6, 0.0), ("plant1", -1.0, 9.0, 0.0)],
            Room::Quarters | Room::Homes => &[("bed", -1.0, 1.6, 0.0), ("bed", 1.0, 1.6, 0.0), ("plant1", 1.0, 4.2, 0.0), ("desk", -1.0, 4.9, q), ("sofa", 1.0, 6.6, q)],
            Room::Mess => &[("table", -1.0, 5.2, 0.0), ("table", 1.0, 5.2, 0.0), ("plant1", 1.0, 8.6, 0.0)],
            Room::Sickbay => &[("medbed", -1.0, 1.7, 0.0), ("medbed", 1.0, 1.7, 0.0), ("server", -1.0, 5.6, q), ("terminal", 1.0, 5.4, -q), ("plant1", 1.0, 7.8, 0.0)],
            Room::Hold => &[("container", -1.0, 1.4, 0.0), ("container", 1.0, 1.4, 0.0), ("container", -1.0, 4.0, 0.0), ("crate2", 1.0, 4.6, 0.0), ("loader", 1.0, 7.4, 0.0), ("barrels", -1.0, 6.8, 0.0)],
            Room::Lab => &[("server", -1.0, 1.4, 0.0), ("rack", 1.0, 2.4, -q), ("holotable", -1.0, 5.0, 0.0), ("bench", 1.0, 6.2, -q)],
            Room::Shields => &[("emitter", -1.0, 1.8, 0.0), ("emitter", 1.0, 1.8, 0.0), ("terminal", -1.0, 5.2, q), ("server", 1.0, 5.2, -q)],
            Room::Weapons => &[("breech", -1.0, 1.6, 0.0), ("breech", 1.0, 1.6, 0.0), ("rack", -1.0, 5.0, q), ("terminal", 1.0, 5.0, -q)],
            Room::Air => &[("scrubber", -1.0, 1.5, 0.0), ("scrubber", 1.0, 1.5, 0.0), ("pump", -1.0, 5.0, 0.0), ("plant2", 1.0, 5.0, 0.0)],
            Room::Airlock => &[("locker", -1.0, 1.0, 0.0), ("locker", 1.0, 1.0, 0.0), ("crate1", -1.0, 4.6, 0.0), ("rack", 1.0, 4.6, -q)],
            Room::Armoury => &[("rack", -1.0, 3.0, q), ("rack", 1.0, 3.0, -q), ("locker", -1.0, 6.4, q), ("locker", 1.0, 6.4, -q), ("crate1", -1.0, 9.2, 0.0)],
            Room::Arcade => &[("board", -1.0, 0.8, 0.0), ("board", 1.0, 0.8, 0.0), ("terminal", -1.0, 3.6, q), ("terminal", 1.0, 3.6, -q), ("holotable", -1.0, 6.4, 0.0), ("holotable", 1.0, 6.4, 0.0)],
            Room::View => &[("holotable", -1.0, 5.0, 0.0), ("terminal", 1.0, 5.0, -q), ("plant2", 1.0, 1.2, 0.0), ("plant2", -1.0, 1.2, 0.0)],
            _ => &[],
        };
        for (kind, side, y, turn) in list {
            let h = half(kind);
            // What stands far from the back wall moves up in a small room
            let y = y.min(n.h - if turn.sin().abs() > 0.7 { h.x } else { h.y } - 0.3);
            self.side(n, kind, *side, y, *turn);
        }
        // Large rooms get more of the same
        let (kinds, gap): (&[&'static str], f32) = match room {
            Room::Garden => (&["tree", "plant2", "plant1", "tree", "sofa", "plant2"], 5.2),
            Room::Homes | Room::Quarters => (&["bed", "sofa", "table", "bed", "plant1", "desk"], 4.6),
            Room::Hold => (&["container", "crate2", "container", "barrels", "loader"], 6.4),
            Room::Arcade => (&["terminal", "holotable", "sofa", "terminal"], 3.6),
            Room::Mess | Room::Cafe => (&["table", "table", "plant1"], 4.4),
            Room::Lab => (&["holotable", "server", "bench"], 5.0),
            Room::Shields => (&["emitter", "server"], 5.6),
            Room::Weapons => (&["breech", "rack", "breech", "crate1"], 5.0),
            Room::Air => (&["scrubber", "pump", "plant2"], 4.8),
            Room::Sickbay => (&["medbed", "medbed", "terminal"], 4.4),
            Room::Engines => (&["engine", "server", "pump"], 6.0),
            Room::View => (&["sofa", "plant1"], 4.0),
            _ => (&[], 1.0),
        };
        if !kinds.is_empty() && !small && (n.w * n.h > 150.0 || matches!(room, Room::Garden | Room::View)) {
            self.scatter(zone, kinds, if n.w < 12.0 { gap.min(2.8) } else { gap });
        }
    }
    /// Things in rows all over a room, looking to its middle or in one direction.
    pub(crate) fn scatter(&mut self, zone: usize, kinds: &[&'static str], gap: f32) {
        for i in 0..self.d.slabs.len() {
            let s = &self.d.slabs[i];
            let shape = s.shape;
            if s.zone != zone || shape.size().min_element() < 4.0 {
                continue;
            }
            let size = shape.size();
            let (n, m) = ((size.x / gap).floor().max(1.0) as i32, (size.y / gap).floor().max(1.0) as i32);
            let mut k = self.r.below(6);
            for a in 0..n {
                for b in 0..m {
                    if self.d.props.len() > 900 {
                        return;
                    }
                    let (u, v) = ((a as f32 + 0.5) / n as f32, (b as f32 + 0.5) / m as f32);
                    let p = shape.point(u, v);
                    let way = (shape.point(u, (v + 0.05).min(1.0)) - p).to_angle() - FRAC_PI_2;
                    self.put(kinds[k % kinds.len()], p, way + if b * 2 >= m { PI } else { 0.0 });
                    k += 1;
                }
            }
        }
    }
    /// Things along the walls of a slab, every `gap` metres, with their backs to the wall.
    pub(crate) fn rim(&mut self, slab: usize, kinds: &[&'static str], gap: f32) {
        let s = self.d.slabs[slab].shape;
        let mid = s.center();
        let mut k = self.r.below(kinds.len());
        for n in 0..4 {
            let v = s.side(n, gap);
            for w in v.windows(2) {
                let p = w[0].lerp(w[1], 0.5);
                let along = (w[1] - w[0]).normalize_or_zero();
                let kind = kinds[k % kinds.len()];
                k += 1;
                if along == Vec2::ZERO {
                    continue;
                }
                let inward = if s.contains(p + along.perp() * 0.4) { along.perp() } else if s.contains(p - along.perp() * 0.4) { -along.perp() } else { (mid - p).normalize_or(Vec2::Y) };
                self.put(kind, p + inward * (half(kind).y + 0.28), inward.to_angle() - FRAC_PI_2);
            }
        }
    }

    // --- Finishing ---

    /// Walls, lamps, seats and the net of paths, once every floor and every thing has its place.
    pub(crate) fn finish(&mut self) {
        let long = self.d.slabs.len();
        // The box around each room, and around everything
        let mut all: Option<Rect> = None;
        for i in 0..long {
            let (b, z) = (self.d.slabs[i].bounds, self.d.slabs[i].zone);
            let join = |a: Rect, b: Rect| if a.w == 0.0 { b } else { a.combine_with(b) };
            if self.d.slabs[i].shape.size().min_element() > 0.0 && !(self.d.zones[z].door.is_some() && self.d.zones[z].area.w > 0.0) {
                self.d.zones[z].area = join(self.d.zones[z].area, b);
            }
            all = Some(all.map_or(b, |a| a.combine_with(b)));
        }
        self.d.bounds = all.unwrap_or_default();
        for i in 0..long {
            self.walls(i);
            self.lights(i);
        }
        self.seats();
        self.paths();
    }
    fn walls(&mut self, i: usize) {
        let s = self.d.slabs[i].clone();
        let step = if s.swift { 1.0 } else { 0.5 };
        for n in 0..4 {
            let v = s.shape.side(n, step);
            let mut run: Option<Edge> = None;
            for w in v.windows(2) {
                let (p, along) = (w[0].lerp(w[1], 0.5), (w[1] - w[0]).normalize_or_zero());
                let inward = if s.shape.contains(p + along.perp() * 0.05) { along.perp() } else { -along.perp() };
                let out = p - inward * 0.12;
                if self.d.slab(out).next().is_some() || self.d.slab(p + inward * 0.02).any(|o| !std::ptr::eq(o, &self.d.slabs[i]) && o.zone == s.zone && !o.swift && o.shape.contains(out)) {
                    self.edge(run.take());
                    continue;
                }
                match &mut run {
                    Some(e) if e.inward.dot(inward) > 0.9985 && e.a.distance(w[1]) < 40.0 => e.b = w[1],
                    _ => {
                        self.edge(run.take());
                        run = Some(Edge { a: w[0], b: w[1], inward, glass: s.glass[n] });
                    }
                }
            }
            self.edge(run.take());
        }
    }
    fn edge(&mut self, e: Option<Edge>) {
        let Some(e) = e else { return };
        let i = self.d.edges.len() as u32;
        self.d.edges.push(e);
        let n = (e.a.distance(e.b) / 8.0).ceil().max(1.0) as i32;
        for k in 0..=n {
            let list = &mut self.d.grid.entry(cell(e.a.lerp(e.b, k as f32 / n as f32))).or_default().edges;
            if list.last() != Some(&i) {
                list.push(i);
            }
        }
    }
    fn lights(&mut self, i: usize) {
        let s = &self.d.slabs[i];
        let (size, zone, shape) = (s.shape.size(), s.zone, s.shape);
        if size.min_element() < if self.wall < 0.4 { 0.8 } else { 2.0 } || size.x * size.y < 3.0 || self.d.zones[zone].door.is_some_and(|d| s.bounds.contains(d)) && size.max_element() < 4.5 {
            return;
        }
        let gap = if s.swift { 30.0 } else { 7.5 };
        let (n, m) = ((size.x / gap).round().max(1.0) as i32, (size.y / gap).round().max(1.0) as i32);
        let (c, tint) = (self.d.zones[zone].room.lamp(), self.d.faction.color());
        let color = [0, 1, 2].map(|k| c[k] * 0.84 + tint[k] * 0.16);
        for a in 0..n {
            for b in 0..m {
                self.d.lamps.push(Lamp { pos: shape.point((a as f32 + 0.5) / n as f32, (b as f32 + 0.5) / m as f32), color, reach: 7.6, zone });
            }
        }
    }
    fn seats(&mut self) {
        let mut list = vec![];
        for p in &self.d.props {
            let u = Vec2::from_angle(p.turn);
            let at = |x: f32, y: f32| p.pos + u * x + u.perp() * y;
            // Where, and which way they look: 0 is the front of the thing
            let mut add = |x: f32, y: f32, look: Vec2, pose: Pose, out: Vec2| list.push((at(x, y), p.turn + look.to_angle(), pose, at(x + out.x, y + out.y), p.kind));
            let h = p.half;
            match p.kind {
                "sofa" => for x in [-0.6, 0.6] { add(x, 0.05, Vec2::Y, Pose::Sit, vec2(0.0, 1.15)) },
                "table" => for (x, y) in [(-0.6, -1.01), (0.79, -0.9), (-1.14, 0.27), (1.1, 0.47), (-0.1, 1.17)] { let v = vec2(x, y).normalize(); add(x, y, -v, Pose::Sit, v * 0.75) },
                "bar" => for x in [-2.3, -1.55, -0.78, 0.0, 0.78, 1.55, 2.3] { add(x, 1.18, -Vec2::Y, Pose::Sit, vec2(0.0, 0.85)) },
                "tree" => for k in 0..6 { let v = Vec2::from_angle(k as f32 * FRAC_PI_3 + 0.5); add(v.x * 1.62, v.y * 1.62, v, Pose::Sit, v * 0.95) },
                "fountain" => for k in 0..8 { let v = Vec2::from_angle(k as f32 * TAU / 8.0); add(v.x * 2.75, v.y * 2.75, -v, Pose::Stand, v * 0.3) },
                "bed" | "medbed" => for side in [-1.0, 1.0] { add(0.0, -0.72, -Vec2::Y, Pose::Lie, vec2(side * (h.x + 0.6), 0.5)) },
                "desk" => add(0.0, 0.62, -Vec2::Y, Pose::Sit, vec2(0.0, 1.0)),
                "press" | "furnace" | "hydro" | "vat" | "column" => add(0.0, h.y + 0.45, -Vec2::Y, Pose::Work, vec2(0.0, 0.05)),
                "terminal" | "server" | "board" | "bench" | "rack" | "locker" | "pump" | "scrubber" | "stall" | "emitter" | "breech" | "holotable" => add(0.0, h.y + 0.42, -Vec2::Y, Pose::Work, vec2(0.0, 0.05)),
                _ => {}
            }
        }
        for (pos, face, pose, way, at) in list {
            // Two machines close together have one place to work at, not two people in one spot
            let taken = self.d.seats.iter().any(|s| s.pos.distance(pos) < 0.72) || self.d.folk.iter().any(|f| f.post && f.pos.distance(pos) < 0.72);
            if !taken && (0..=4).all(|i| self.d.open(pos.lerp(way, i as f32 / 4.0))) && self.d.free(way) && self.d.desks.iter().all(|k| k.spot.distance(way) > 0.8) {
                if let Some(zone) = self.d.zone(pos) {
                    self.d.seats.push(Seat { pos, face, pose, way, zone, at });
                }
            }
        }
    }
    /// Joins the parts of a net that things in the room have split.
    fn mend(&mut self, all: &[usize], far: f32) {
        let mut part: Vec<usize> = (0..all.len()).collect();
        for i in 0..all.len() {
            for (o, _) in &self.d.nodes[all[i]].links {
                if let Some(j) = all.iter().position(|a| *a == *o as usize) {
                    let (from, to) = (part[j], part[i]);
                    part.iter_mut().filter(|p| **p == from).for_each(|p| *p = to);
                }
            }
        }
        if part.iter().all(|p| *p == part[0]) {
            return;
        }
        let at = |i: usize| self.d.nodes[all[i]].pos;
        let mut pairs: Vec<(usize, usize, f32)> = (0..all.len()).flat_map(|i| (0..i).map(move |j| (i, j))).filter(|(i, j)| part[*i] != part[*j]).map(|(i, j)| (i, j, at(i).distance(at(j)))).filter(|p| p.2 < far).collect();
        pairs.sort_by(|a, b| a.2.total_cmp(&b.2));
        for (i, j, _) in pairs {
            if part[i] != part[j] && self.d.walkable(self.d.nodes[all[i]].pos, self.d.nodes[all[j]].pos) {
                self.link(all[i], all[j]);
                let (from, to) = (part[j], part[i]);
                part.iter_mut().filter(|p| **p == from).for_each(|p| *p = to);
            }
        }
    }
    /// Links streets, doors and the free floor of every room.
    fn paths(&mut self) {
        // Streets, with the places where one ends in another
        for l in 0..self.lanes.len() {
            let s = self.shape(l);
            if let Shape::Arc { a0, a1, sides, lean, .. } = s {
                if sides > 2 {
                    let turn = TAU / sides as f32;
                    let first = ((a0 - lean) / turn).ceil() as i32;
                    for k in first..first + sides as i32 {
                        let at = (lean + k as f32 * turn - a0) / (a1 - a0);
                        if (0.0..=1.0).contains(&at) {
                            let n = self.node(s.point(at, 0.5));
                            self.lanes[l].stops.push((at, n));
                        }
                    }
                }
            }
            if s.round() {
                continue;
            }
            for end in [0.0, 1.0] {
                // One cannot stand on the very edge of a floor
                let k = if self.wall < 0.4 { 0.0 } else { (0.7 / s.size().x).min(0.3) };
                let end = if end == 0.0 { k } else { 1.0 - k };
                let p = s.point(end, 0.5);
                let n = self.node(p);
                self.lanes[l].stops.push((end, n));
                for o in 0..self.lanes.len() {
                    let t = self.shape(o);
                    if o != l && t.grown(0.8).contains(s.point(end.round(), 0.5)) {
                        self.lanes[o].stops.push((t.place(p).x.clamp(0.0, 1.0), n));
                    }
                }
            }
        }
        for l in 0..self.lanes.len() {
            let s = self.shape(l);
            let mut stops = std::mem::take(&mut self.lanes[l].stops);
            stops.sort_by(|a, b| a.0.total_cmp(&b.0));
            if stops.is_empty() {
                let n = self.node(s.point(0.0, 0.5));
                stops.push((0.0, n));
            }
            let (long, most) = match s {
                Shape::Arc { near, far, a0, a1, sides: 0, .. } => ((near + far) * 0.5 * (a1 - a0), ((near + far) * (far - near) * 0.35).sqrt()),
                _ => (s.size().x, 60.0),
            };
            if s.round() {
                let first = stops[0];
                stops.push((first.0 + 1.0, first.1));
            }
            for w in stops.windows(2) {
                let n = ((w[1].0 - w[0].0) * long / most.min(140.0)).ceil().max(1.0) as i32;
                let mut last = w[0].1;
                // Another street may end beside the middle of this one, and something may stand in the straight line from there
                let mut goal = w[1].1;
                for (end, node) in [(w[0].0, &mut last), (w[1].0, &mut goal)] {
                    let mid = s.point(end.rem_euclid(1.0), 0.5);
                    let at = self.d.nodes[*node].pos;
                    if end < 1.0 && mid.distance(at) > 0.5 && self.d.walkable(at, mid) {
                        let extra = self.node(mid);
                        self.link(*node, extra);
                        *node = extra;
                    }
                }
                for k in 1..n {
                    let next = self.node(s.point((w[0].0 + (w[1].0 - w[0].0) * k as f32 / n as f32).rem_euclid(1.0), 0.5));
                    self.link(last, next);
                    last = next;
                }
                self.link(last, goal);
            }
        }
        // Rooms: a net of points on the free floor, tied to whatever leads into them
        let given = self.d.nodes.len();
        let streets: Vec<usize> = self.lanes.iter().map(|l| l.slab).collect();
        for i in 0..self.d.slabs.len() {
            let s = self.d.slabs[i].clone();
            let size = s.shape.size();
            if streets.contains(&i) || size.x * size.y < 1.0 || self.d.zones[s.zone].door.is_some_and(|d| s.shape.contains(d)) {
                continue;
            }
            let step = ((size.x * size.y).sqrt() / 6.5).clamp(if self.wall < 0.4 { 0.75 } else { 1.7 }, 2.9);
            let (n, m) = ((size.x / step).ceil().max(2.0) as i32, (size.y / step).ceil().max(2.0) as i32);
            let first = self.d.nodes.len();
            for a in 0..n {
                for b in 0..m {
                    let p = s.shape.point((a as f32 + 0.5) / n as f32, (b as f32 + 0.5) / m as f32);
                    if self.d.free(p) {
                        self.node(p);
                    }
                }
            }
            for k in 0..self.d.desks.len() {
                let p = self.d.desks[k].spot;
                if s.shape.contains(p) && self.d.free(p) {
                    self.node(p);
                }
            }
            // Around bow and stern of the ship, where the way is narrow
            for x in [-1.0, 1.0] {
                if let Some(p) = self.d.ship.map(|m| m.pos + vec2(x * (m.long * 0.52 + 1.2), 0.0)).filter(|p| s.shape.contains(*p) && self.d.free(*p)) {
                    self.node(p);
                }
            }
            let last = self.d.nodes.len();
            let near: Vec<usize> = (0..given).filter(|k| s.shape.grown(0.8).contains(self.d.nodes[*k].pos)).collect();
            let all: Vec<usize> = (first..last).chain(near).collect();
            for a in all.iter().copied() {
                let p = self.d.nodes[a].pos;
                let mut close: Vec<(usize, f32)> = (first..last).filter(|b| *b != a).map(|b| (b, self.d.nodes[b].pos.distance(p))).filter(|b| b.1 < step * if a < first { 4.0 } else { 2.3 }).collect();
                close.sort_by(|a, b| a.1.total_cmp(&b.1));
                let mut found = 0;
                for (b, _) in close {
                    if found < if a < first { 3 } else { 8 } && self.d.walkable(p, self.d.nodes[b].pos) {
                        self.link(a, b);
                        found += 1;
                    }
                }
            }
            self.mend(&all, step * 6.0);
        }
        // Seats behind other things are of no use to anybody
        let seats = std::mem::take(&mut self.d.seats);
        self.d.seats = seats.into_iter().filter(|s| self.d.reachable(s.way)).collect();
        // The hub of a room must be a place where one can stand
        for z in 0..self.d.zones.len() {
            let hub = self.d.zones[z].hub;
            if !self.d.free(hub) || self.d.zone(hub) != Some(z) {
                let best = self.d.nodes.iter().filter(|n| !n.links.is_empty() && self.d.zone(n.pos) == Some(z) && self.d.free(n.pos)).min_by(|a, b| a.pos.distance(hub).total_cmp(&b.pos.distance(hub))).map(|n| n.pos);
                self.d.zones[z].hub = best.unwrap_or(hub);
            }
        }
    }
}

// --- Stations ---

/// The plan of the core of a station.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Form { Ring, Rings, Twin, Spiral, Flake, Star, Crescent }

/// Form, corners of its rings (0 is round), and number of arms.
pub fn form(port: Port, faction: Faction, seed: u64) -> (Form, u8, usize) {
    use Form::*;
    let mut r = Rng(derive(seed, 0xF0A3));
    // One station in five looks like no other of its kind
    let odd = r.chance(0.2);
    let form = match port {
        _ if odd && port != Port::Ground => r.pick(&[Twin, Spiral, Flake, Ring, Star]),
        Port::Ring => r.pick(&[Ring, Ring, Rings, Twin]),
        Port::Cylinder => r.pick(&[Rings, Rings, Spiral]),
        Port::Outpost => r.pick(&[Star, Star, Flake]),
        Port::Refinery => r.pick(&[Ring, Flake, Twin, Star]),
        Port::Capital => r.pick(&[Ring, Spiral]),
        Port::Titan => r.pick(&[Rings, Twin, Ring]),
        Port::Ground => r.pick(&[Crescent, Star, Crescent, Flake]),
    };
    let sides = match faction {
        Faction::Synthetic => r.pick(&[6, 8, 6, 4, 3]),
        _ if odd => r.pick(&[3, 4, 5, 0]),
        _ if port == Port::Refinery && faction == Faction::Human => 4,
        _ => 0,
    };
    // Spirals and crescents are always round, and a small polygon has no room for its shops
    let arms = match port { Port::Ring => 3 + r.below(4), Port::Cylinder => 4, Port::Outpost => 3, Port::Refinery => 2 + r.below(3), Port::Ground => 2, _ => 2 };
    (form, sides, arms)
}

struct Core { lanes: Vec<usize>, starts: Vec<(Vec2, f32)> }

impl Build {
    /// A round room or one with corners, open to the streets that end in it.
    fn court(&mut self, room: Room, c: Vec2, r: f32, sides: u8, floor: Tile) -> usize {
        let zone = self.zone(room, c);
        self.slab(Shape::ring(c, 0.0, r, sides, if sides == 4 { PI / 4.0 } else { 0.0 }), floor, zone, false);
        zone
    }
    /// The core: streets in the shape of `form` around the point 0, leaving the angle `gate` free.
    fn core(&mut self, form: Form, sides: u8, hub: f32, wide: f32, grow: f32, hall: usize) -> Core {
        let cos = |s: u8| if s > 2 { (PI / s as f32).cos() } else { 1.0 };
        let mut c = Core { lanes: vec![], starts: vec![] };
        // The ring around the hub must be long enough for eight shops
        let first = |sides: u8, hub: f32| ((hub + 1.4) / cos(sides) + wide * 0.5).max(19.0 * grow / cos(sides).sqrt());
        let ring = |b: &mut Build, at: Vec2, r: f32, sides: u8| b.lane(Shape::ring(at, r - wide * 0.5, r + wide * 0.5, sides, if sides == 4 { PI / 4.0 } else { 0.0 }), hall, false);
        let spoke = |b: &mut Build, c: Vec2, a: f32, r0: f32, r1: f32| { let u = Vec2::from_angle(a); b.line(c + u * r0, c + u * r1, wide * 0.8, hall, false) };
        // Where the middle line of a ring lies in some direction
        let on = |r: f32, sides: u8, a: f32| { let s = Shape::ring(Vec2::ZERO, r - 0.5, r + 0.5, sides, if sides == 4 { PI / 4.0 } else { 0.0 }); s.point(a.rem_euclid(TAU) / TAU, 0.5).length() };
        match form {
            Form::Ring | Form::Crescent => {
                let r = first(sides, hub);
                if form == Form::Crescent {
                    let shape = Shape::Arc { c: Vec2::ZERO, near: r - wide * 0.5, far: r + wide * 0.5, a0: -2.1, a1: 2.1, sides: 0, lean: 0.0 };
                    c.lanes.push(self.lane(shape, hall, false));
                } else {
                    c.lanes.push(ring(self, Vec2::ZERO, r, sides));
                }
                let n = if form == Form::Crescent { 3 } else if sides > 2 { sides.min(4) as usize } else { 4 };
                for i in 0..n {
                    let a = if form == Form::Crescent { (i as f32 - 1.0) * 1.5 } else { (i as f32 + 0.5) * TAU / n as f32 };
                    let far = if form == Form::Crescent { r } else { on(r, sides, a) };
                    spoke(self, Vec2::ZERO, a, hub * 0.86 * cos(sides), far);
                }
                let m = if form == Form::Crescent { 5 } else { 12 };
                for i in 0..m {
                    let a = if form == Form::Crescent { (i as f32 - 2.0) * 0.52 + 0.1 } else { i as f32 * TAU / m as f32 };
                    c.starts.push((Vec2::from_angle(a) * if form == Form::Crescent { r } else { on(r, sides, a) }, a));
                }
            }
            Form::Rings => {
                let r = first(sides, hub);
                let r2 = r + (wide + 13.0) / cos(sides);
                c.lanes.push(ring(self, Vec2::ZERO, r, sides));
                c.lanes.push(ring(self, Vec2::ZERO, r2, sides));
                for i in 0..4 {
                    let a = (i as f32 + 0.5) * TAU / 4.0;
                    spoke(self, Vec2::ZERO, a, hub * 0.86 * cos(sides), on(r, sides, a));
                    spoke(self, Vec2::ZERO, a, on(r, sides, a), on(r2, sides, a));
                }
                for i in 0..12 {
                    let a = i as f32 * TAU / 12.0;
                    c.starts.push((Vec2::from_angle(a) * on(r2, sides, a), a));
                }
            }
            Form::Twin => {
                let sides = if sides == 3 { 6 } else { sides };
                let (r, small) = (first(sides, hub), first(sides, 9.0).max(16.0));
                let at = vec2(on(r, sides, 0.0) + on(small, sides, PI) + 5.0, 0.0);
                c.lanes.push(ring(self, Vec2::ZERO, r, sides));
                c.lanes.push(ring(self, at, small, sides));
                self.line(vec2(on(r, sides, 0.0), 0.0), at - vec2(on(small, sides, PI), 0.0), wide, hall, false);
                let part = self.court(Room::Garden, at, 9.0, sides, Tile::Lounge);
                self.scatter(part, &["tree", "plant2", "sofa"], 5.0);
                for a in [FRAC_PI_2, -FRAC_PI_2, PI] {
                    spoke(self, Vec2::ZERO, a, hub * 0.86 * cos(sides), on(r, sides, a));
                }
                for a in [FRAC_PI_2, -FRAC_PI_2] {
                    spoke(self, at, a, 7.6 * cos(sides), on(small, sides, a));
                }
                for i in 0..12 {
                    let a = i as f32 * TAU / 12.0;
                    if a.cos() > 0.4 {
                        c.starts.push((at + Vec2::from_angle(a) * on(small, sides, a), a));
                    } else {
                        c.starts.push((Vec2::from_angle(a) * on(r, sides, a), a));
                    }
                }
            }
            Form::Spiral => {
                let (r, d) = (first(0, hub), (wide + 13.0) * 0.5);
                for i in 0..4 {
                    let (at, r, a) = (if i % 2 == 1 { d } else { 0.0 }, r + i as f32 * d, if i % 2 == 1 { PI } else { 0.0 });
                    c.lanes.push(self.lane(Shape::Arc { c: vec2(at, 0.0), near: r - wide * 0.5, far: r + wide * 0.5, a0: a, a1: a + PI, sides: 0, lean: 0.0 }, hall, false));
                }
                spoke(self, Vec2::ZERO, FRAC_PI_2, hub * 0.86, r);
                spoke(self, Vec2::ZERO, 0.6, hub * 0.86, r);
                // The end of the first turn, and the outermost half turns
                for i in 1..6 {
                    let a = i as f32 * PI / 6.0;
                    c.starts.push((Vec2::from_angle(a) * (r + 2.0 * d), a));
                    c.starts.push((vec2(d, 0.0) + Vec2::from_angle(a + PI) * (r + 3.0 * d), a + PI));
                }
            }
            Form::Flake | Form::Star => {
                let n = if form == Form::Flake { 6 } else if sides > 2 { sides.clamp(3, 5) as usize } else { [3, 4, 5][self.r.below(3)] };
                let long = hub + if form == Form::Flake { 27.0 } else if n == 3 { 46.0 } else { 33.0 } * grow;
                for i in 0..n {
                    let a = i as f32 * TAU / n as f32 + PI / n as f32 * if n % 2 == 1 { 0.0 } else { 1.0 };
                    let u = Vec2::from_angle(a);
                    let l = spoke(self, Vec2::ZERO, a, hub * 0.86 * cos(sides), long);
                    c.lanes.push(l);
                    if form == Form::Flake {
                        // Branches near the end, like on a crystal of ice
                        for s in [-1.0, 1.0] {
                            let from = u * (hub + 15.0 * grow);
                            let to = from + Vec2::from_angle(a + s * FRAC_PI_3) * 15.0 * grow;
                            self.line(from, to, wide * 0.7, hall, false);
                            let i = self.lanes.len() - 1;
                            c.lanes.push(i);
                        }
                    }
                    c.starts.push((u * long, a));
                }
            }
        }
        c
    }

    /// A tram line to a far district and the district itself.
    fn arm(&mut self, from: Vec2, a: f32, far: f32, bend: f32, rooms: &[Room]) -> bool {
        let to = Vec2::from_angle(a) * far;
        let wide = 5.0;
        let shape = if bend.abs() < 0.05 { Shape::strip(from, to, wide) } else {
            // Part of a circle through both ends
            let (mid, d) = ((from + to) * 0.5, to - from);
            let r = d.length() * 0.5 / (bend.abs() * 0.5).sin();
            let c = mid + d.normalize().perp() * bend.signum() * r * (bend * 0.5).cos();
            let (p, q) = if bend > 0.0 { (from, to) } else { (to, from) };
            let a0 = (p - c).to_angle();
            let turn = crate::shape::wrap((q - c).to_angle() - a0).abs();
            Shape::Arc { c, near: r - wide * 0.5, far: r + wide * 0.5, a0, a1: a0 + turn, sides: 0, lean: 0.0 }
        };
        // Nothing may lie in its way except the street where it begins
        let n = 60;
        let away = |s: f32| shape.point(s, 0.5).distance(from) > self.lanes[0].wide * 0.5 + 2.5;
        if (0..=n).flat_map(|i| [0.0, 0.5, 1.0].map(|t| (i as f32 / n as f32 * 90.0 / shape.size().x.max(90.0), t))).any(|(s, t)| { let s = if bend < 0.0 { 1.0 - s } else { s }; away(s) && self.d.open(shape.grown(1.0).point(s, t)) }) {
            return false;
        }
        self.part += 1;
        let line = self.zone(Room::Line, shape.point(0.5, 0.5));
        self.lane(shape, line, true);
        for p in [from, to] { self.joint(p, line) }
        self.district(to, a, rooms);
        true
    }
    /// A round piece of floor where two streets meet at a slant.
    fn joint(&mut self, p: Vec2, zone: usize) {
        self.slab(Shape::disc(p, 3.1), Tile::Hangar, zone, false);
        self.keep.push(Block::new(p, Vec2::splat(2.4), 0.0));
    }
    /// A street with rooms on both sides, across the end of a tram line.
    fn district(&mut self, at: Vec2, a: f32, rooms: &[Room]) {
        let hall = self.zone(Room::Plaza, at);
        let half_ = rooms.len() as f32 * 7.0 + 7.0;
        let u = Vec2::from_angle(a);
        let shape = match self.d.faction {
            // Curved like the rim of the station, or straight
            Faction::Synthetic => Shape::strip(at - u.perp() * half_, at + u.perp() * half_, 7.0),
            _ => { let r = half_ * 1.7; let c = at - u * r; Shape::Arc { c, near: r - 3.5, far: r + 3.5, a0: a - half_ / r, a1: a + half_ / r, sides: 0, lean: 0.0 } }
        };
        let lane = self.lane(shape, hall, false);
        let mut left: Vec<Room> = rooms.to_vec();
        for i in 0..80 {
            let Some(room) = left.first().copied() else { break };
            let s = 0.5 + (i / 2) as f32 * 0.012 * if i % 2 == 0 { 1.0 } else { -1.0 } * if i % 4 < 2 { 1.0 } else { -1.0 };
            let (w, d) = match room { Room::Garden => (24.0, 20.0), Room::Farm => (20.0, 18.0), Room::Factory => (24.0, 15.5), Room::Assembly | Room::Refinery => (21.0, 14.5), Room::View => (15.0, 11.0), _ => (14.0 + self.r.range(0.0, 3.0), 11.0) };
            let floor = if matches!(room, Room::Garden | Room::Homes | Room::Cafe | Room::View) { Tile::Lounge } else { Tile::Floor };
            let side = if (i + left.len()) % 2 == 0 { 1.0 } else { -1.0 };
            let pod = matches!(room, Room::View | Room::Garden) && self.r.chance(0.6);
            if self.attach(lane, s, side, Want { room, wide: w, deep: d, floor, pod }).is_some() {
                left.remove(0);
            }
        }
        self.promenades.push(self.lanes[lane].slab);
    }
}

const SHOPS: [(usize, Room); 8] = [(0, Room::Market), (1, Room::Services), (2, Room::Shipyard), (3, Room::Outfitting), (4, Room::Lounge), (5, Room::Missions), (6, Room::Office), (7, Room::Armoury)];

impl Deck {
    /// Inside a station or a travelling ship with a harbour. `ship` is the one that the player came with.
    pub fn station(site: Site, seed: u64, faction: Faction, port: Port, boss: Person, ship: (Hull, Faction), people: usize) -> Deck {
        // Sooner or later everything finds its place
        (0..8).find_map(|k| station(site, seed, faction, port, &boss, ship, people, 1.0 + k as f32 * 0.14)).unwrap_or_else(|| station(site, seed, faction, port, &boss, ship, people, 3.0).expect("a station has room for its shops"))
    }
    /// Inside the ship of the player, cut open from above, bow to the right, in its true outline.
    pub fn own(hull: Hull, faction: Faction, crew: &Crew) -> Deck {
        [1.0, 0.88, 0.76, 0.64, 0.54, 0.46, 0.38].into_iter().find_map(|k| vessel(hull, faction, crew, k)).expect("a ship has room for its rooms")
    }
}

#[allow(clippy::too_many_arguments)]
fn station(site: Site, seed: u64, faction: Faction, port: Port, boss: &Person, (hull, livery): (Hull, Faction), people: usize, grow: f32) -> Option<Deck> {
    let mut b = Build::new(site, faction, seed);
    let long = hull.length();
    let inside = long <= INDOORS;
    let (mut kind, mut sides, arms) = form(port, faction, seed);
    if port == Port::Ground {
        // Everybody meets in the towns of a world: people, half people and AI
        b.d.mix = 0.5;
    }
    if matches!(kind, Form::Spiral | Form::Crescent) || kind == Form::Rings && sides == 3 {
        sides = 0;
    }
    if kind == Form::Crescent && !inside {
        kind = Form::Star;
    }
    let (deep, wide) = match port { Port::Outpost => (9.5, 5.0), Port::Refinery | Port::Capital => (10.5, 6.0), Port::Ground => (11.0, 7.5), Port::Cylinder | Port::Titan => (11.0, 8.0), Port::Ring => (11.0, 7.0) };
    // The hangar holds the hull and a way around it
    let ship = Moored { pos: Vec2::ZERO, long, hull, faction: livery };
    let far = |x: f32| ship.reach(x).map(|(a, b)| vec2(x, a.max(b)).length());
    let beam = (-60..=60).filter_map(|i| far(i as f32 / 60.0 * long * 0.52)).fold(0.0, f32::max);
    let hub = if inside { (long * 0.52 + 4.0).max(beam + 4.6).max(12.0) } else { 11.0 };
    let round = if sides == 3 { 6 } else { sides };
    let hub = if round > 2 { hub / (PI / round as f32).cos() } else { hub };

    // Zone 0 is where the ship is, zone 1 the concourse
    let plaza = if inside { b.court(Room::Hangar, Vec2::ZERO, hub, round, Tile::Hangar) } else { b.zone(Room::Hangar, Vec2::ZERO) };
    let hall = b.zone(Room::Hall, vec2(hub + 3.0, 0.0));
    if inside {
        b.d.ship = Some(ship);
    }
    let core = b.core(kind, round.max(sides), hub, wide, grow, hall);
    b.d.zones[hall].hub = b.mid(core.lanes[0], 0.37);
    let court = (!inside).then(|| b.court(Room::Plaza, Vec2::ZERO, hub, round, Tile::Lounge));

    // A dock for a ship that is too long: a hall at the end of a street, towards the left, where nothing else is
    let gate = PI;
    let mut lock = None;
    if !inside {
        let from = core.starts.iter().min_by(|x, y| x.0.x.total_cmp(&y.0.x)).map(|s| s.0)?;
        let left = b.d.slabs.iter().map(|s| s.bounds.x).fold(f32::MAX, f32::min);
        let x = left - deep - 26.0;
        b.line(from, vec2(x, from.y), wide * 0.8, hall, false);
        b.joint(from, hall);
        let hangar = b.slab(Shape::strip(vec2(x + 0.6, from.y), vec2(x - 15.0, from.y), 17.0), Tile::Hangar, plaza, false);
        b.d.slabs[hangar].glass[1] = true;
        b.d.zones[plaza].hub = vec2(x - 9.0, from.y);
        lock = Some(vec2(x - 14.0, from.y));
        // The ship floats beyond, and no arm may cross it
        b.shut.push(Shape::rect(Rect::new(x - 16.0 - 6000.0, from.y - 40.0, 6000.0, 80.0)));
    }

    // Tram lines to the far districts, at their true distance
    let far = port.radius() as f32 * 0.94;
    let bend = if faction == Faction::Augmented { b.r.range(0.4, 0.8) * if b.r.chance(0.5) { 1.0 } else { -1.0 } } else { 0.0 };
    let pool = [Room::Garden, Room::Homes, Room::Cafe, Room::Farm, Room::View, Room::Factory, Room::Arcade, Room::Garden, Room::Homes, Room::Farm, Room::Assembly, Room::Cafe];
    let mut starts = core.starts.clone();
    if port.travels() {
        // A ship is long and narrow: fore and aft
        starts.sort_by(|a, b| b.1.cos().abs().total_cmp(&a.1.cos().abs()));
    } else {
        let turn = b.r.below(starts.len().max(1));
        starts.rotate_left(turn);
    }
    let mut taken: Vec<f32> = if inside { vec![] } else { vec![gate] };
    if port == Port::Ground { taken.push(-FRAC_PI_2) }
    let apart = (TAU / arms as f32 * 0.62).min(2.0);
    for (i, (from, a)) in starts.iter().enumerate() {
        if taken.len() >= arms + !inside as usize + (port == Port::Ground) as usize || taken.iter().any(|t| crate::shape::wrap(t - a).abs() < apart) {
            continue;
        }
        let k = match port { Port::Refinery => b.r.range(0.45, 1.0), Port::Ground => b.r.range(0.18, 0.3), Port::Capital | Port::Titan => 0.9, _ => 1.0 };
        let n = if port == Port::Outpost { 3 } else { 4 };
        let rooms: Vec<Room> = (0..n).map(|j| if port == Port::Refinery && j != 2 { [Room::Refinery, Room::Factory, Room::Homes, Room::Assembly, Room::Hold][(i * 2 + j) % 5] } else { pool[(i * 3 + j + seed as usize % 5) % pool.len()] }).collect();
        if b.arm(*from, *a, far * k, if port.travels() { 0.0 } else { bend }, &rooms) {
            taken.push(*a);
        }
    }
    if port == Port::Ring && arms > 2 {
        // The great ring itself, all the way around, but open where a long ship is moored
        let line = b.zone(Room::Line, Vec2::from_angle(0.3) * far);
        let shape = if inside { Shape::ring(Vec2::ZERO, far - 2.5, far + 2.5, 0, 0.0) } else { Shape::Arc { c: Vec2::ZERO, near: far - 2.5, far: far + 2.5, a0: gate + 0.35, a1: gate + TAU - 0.35, sides: 0, lean: 0.0 } };
        let _ = (line, shape);
        b.great_ring(line, shape, far);
    }
    b.part = 0;

    // Shops along the streets of the core
    let mut shops = SHOPS;
    for i in (1..shops.len()).rev() {
        shops.swap(i, b.r.below(i + 1));
    }
    let mut spots: Vec<(usize, f32, f32)> = vec![];
    for l in &core.lanes {
        let n = (b.shape(*l).size().x / 1.6).ceil() as i32;
        for i in 0..n {
            for side in [1.0, -1.0] {
                spots.push((*l, (i as f32 + 0.5) / n as f32, side));
            }
        }
    }
    let skip = b.r.below(spots.len());
    spots.rotate_left(skip);
    // Every third place first, so that the shops spread over the whole core
    let stride = (spots.len() / 8) | 1;
    for (n, (page, room)) in shops.into_iter().enumerate() {
        let size = vec2(12.0 + b.r.range(0.0, 3.5), deep);
        let pod = faction != Faction::Human && b.r.chance(0.3) || b.r.chance(0.12);
        let floor = if room == Room::Lounge { Tile::Lounge } else { Tile::Floor };
        let want = Want { room, wide: if pod { 14.5 } else { size.x }, deep: if pod { 14.5 } else { size.y }, floor, pod };
        let start = n * stride;
        let zone = (0..spots.len()).find_map(|i| { let (l, s, side) = spots[(start + i) % spots.len()]; b.attach(l, s, side, want) })
            .or_else(|| (0..spots.len()).find_map(|i| { let (l, s, side) = spots[(start + i) % spots.len()]; b.attach(l, s, side, Want { pod: false, wide: 11.0, ..want }) }))?;
        let nook = b.nooks[&zone];
        let (kind, role, title, verb) = match room {
            Room::Market => ("counter", Role::Trader, "Market", "Trade"),
            Room::Services => ("counter", Role::Quartermaster, "Services", "Refuel and repair"),
            Room::Shipyard => ("counter", Role::Broker, "Shipyard", "See ships"),
            Room::Outfitting => ("counter", Role::Engineer, "Outfitting", "Refit"),
            Room::Lounge => ("bar", Role::Settler, "Crew lounge", "Hire"),
            Room::Missions => ("desk", Role::Broker, "Mission office", "See work"),
            Room::Armoury => ("counter", Role::Security, "Armoury", "Weapons and vehicles"),
            _ => ("desk", Role::Harbourmaster, "Harbourmaster", "News"),
        };
        let who = if room == Room::Office { boss.clone() } else { b.person(page as u64, role) };
        b.keeper(nook, kind, Use::Page(page), title, verb, who);
    }

    // The hangar
    let hatch = match lock {
        None => {
            let x = long * 0.10;
            // Beside the widest part of the hull around the hatch
            let side = (-6..=6).filter_map(|i| b.d.ship?.reach(x + i as f32 * 0.35)).map(|r| r.1).fold(1.0, f32::max);
            vec2(x, side + 1.0)
        }
        Some(p) => p,
    };
    b.keep.push(Block::new(hatch, vec2(2.0, 1.5), 0.0));
    b.d.desks.push(Desk { what: Use::Launch, pos: hatch, spot: hatch, title: "Your ship", verb: "Launch", person: None });
    if let Some(p) = lock {
        b.d.berth = Some((p - vec2(1.0, 0.0), vec2(-1.0, 0.0)));
        b.keep.push(Block::way(p, p + vec2(16.0, 0.0), 2.4));
        for dy in [-3.8, 3.8] {
            b.put("clamp", p + vec2(1.4, dy), FRAC_PI_2);
        }
    }
    if port == Port::Ground {
        // A gate in the outer wall, beside the landing field
        let (at, out) = match lock { Some(p) => (p + vec2(6.0, -8.5), -Vec2::Y), None => (Vec2::from_angle(PI) * hub * if round > 2 { (PI / round as f32).cos() } else { 1.0 }, -Vec2::X) };
        b.slab(Shape::strip(at - out * 0.6, at + out * 1.8, 5.0), Tile::Hangar, plaza, false);
        let p = at - out * 0.9;
        b.keep.push(Block::way(at + out * 1.8, at - out * 3.0, 5.0));
        b.d.desks.push(Desk { what: Use::Outside, pos: at + out * 0.9, spot: p, title: "Vehicle gate", verb: "Go outside", person: None });
    }
    if port.travels() {
        let p = b.mid(core.lanes[0], 0.13);
        b.keep.push(Block::new(p, Vec2::splat(1.4), 0.0));
        b.d.desks.push(Desk { what: Use::Ride, pos: p, spot: p, title: "Passage", verb: "Ride along", person: None });
    }
    // Free ways from every street into the hangar and the squares
    for i in 0..b.lanes.len() {
        let s = b.shape(i);
        if !s.round() {
            // Tram lines may leave a street at a slant
            let k = (5.0 / s.size().x).min(0.4);
            for (end, near) in [(0.0, k), (1.0, 1.0 - k)] {
                let (p, q) = (s.point(end, 0.5), s.point(near, 0.5));
                b.keep.push(Block::way(q, p + (p - q).normalize_or_zero() * 2.6, 3.0));
            }
        }
    }
    for z in 2..b.d.zones.len() {
        b.furnish(z);
    }
    if let Some(z) = court {
        b.put("fountain", Vec2::ZERO, 0.0);
        let s = b.d.slabs.iter().position(|s| s.zone == z).unwrap_or(0);
        b.rim(s, &["sofa", "plant2", "tree", "plant1"], 3.4);
        b.scatter(z, &["tree", "plant2"], 5.5);
    }
    let floors: Vec<usize> = (0..b.d.slabs.len()).filter(|i| b.d.slabs[*i].zone == plaza).collect();
    for i in floors {
        b.rim(i, &["container", "crate2", "terminal", "container", "loader", "barrels", "pump", "container", "engine", "bench", "crate1", "rack"], 6.3);
    }
    for s in std::mem::take(&mut b.promenades) {
        b.rim(s, &["plant2", "sofa", "plant1", "terminal", "sofa", "plant2", "board"], 3.6);
    }
    // Benches, plants and pillars along the walls between the doors
    for l in &core.lanes {
        let s = b.lanes[*l].slab;
        b.rim(s, &["plant2", "sofa", "terminal", "pillar", "plant1", "sofa", "board", "crate1"], 3.5);
    }
    b.finish();
    b.d.pos = if inside { hatch } else { hatch + vec2(1.6, 0.0) };
    b.d.face = FRAC_PI_2;
    if b.d.zones.iter().any(|z| z.room.open() && z.part > 0) {
        b.d.zones[plaza].hub = b.d.pos;
    }

    // Somebody works on the ship, and guards stand where the hangar ends
    let mechanic = b.person(31, Role::Engineer);
    if let Some(by) = [vec2(3.2, 0.7), vec2(-3.2, 0.7), vec2(3.0, 2.4), vec2(2.2, -2.4)].iter().map(|v| hatch + *v).find(|p| b.d.free(*p)) {
        b.staff(&mechanic, by, PI);
    }
    let first = b.d.zones[hall].hub;
    let doors: Vec<Vec2> = b.lanes.iter().map(|l| b.d.slabs[l.slab].shape).filter(|s| !s.round() && s.point(0.0, 0.5).length() < hub + 0.5).map(|s| s.point(0.0, 0.5)).collect();
    let (post, way) = match (doors.first(), lock) { (Some(p), None) => (*p * 1.12, p.normalize_or(Vec2::X)), (_, Some(p)) => (p + vec2(16.5, 0.0), Vec2::X), _ => (first, Vec2::X) };
    for (n, arm) in [Arm::Rifle, if port == Port::Ground { Arm::Saber } else { Arm::Rifle }].into_iter().enumerate() {
        let side = if n == 0 { -1.0 } else { 1.0 };
        if let Some(p) = [2.0, 1.7, 1.4, 1.1].iter().map(|k| post + way.perp() * side * *k).find(|p| b.d.free(*p)) {
            let guard = b.person(40 + n as u64, Role::Security);
            b.staff(&guard, p, way.to_angle() + PI);
            if let Some(f) = b.d.folk.last_mut() {
                f.armed = Some(arm);
            }
        }
    }
    b.d.crowd = people;
    crate::social::fill(&mut b.d);
    Some(b.d)
}

impl Build {
    fn great_ring(&mut self, line: usize, shape: Shape, far: f32) {
        // Not through the districts that lie on it: their street already is a part of the ring
        let own: Vec<(f32, f32)> = self.d.zones.iter().filter(|z| z.room == Room::Plaza && z.part > 0).map(|z| z.hub.to_angle()).map(|a| (a, 0.0)).collect();
        let (a0, a1) = match shape { Shape::Arc { a0, a1, .. } => (a0, a1), _ => return };
        // The streets of the districts reach so far to both sides
        let gap = 34.0 / far;
        let mut cuts: Vec<f32> = own.iter().map(|o| a0 + (o.0 - a0).rem_euclid(TAU)).filter(|a| *a < a1).collect();
        cuts.sort_by(f32::total_cmp);
        if cuts.is_empty() {
            return;
        }
        let whole = shape.round();
        let mut from: Vec<(f32, f32)> = cuts.windows(2).map(|w| (w[0] + gap, w[1] - gap)).collect();
        if whole {
            from.push((cuts[cuts.len() - 1] + gap, cuts[0] + TAU - gap));
        }
        for (p, q) in from.into_iter().filter(|(p, q)| q > p) {
            self.lane(Shape::Arc { c: Vec2::ZERO, near: far - 2.5, far: far + 2.5, a0: p, a1: q, sides: 0, lean: 0.0 }, line, true);
            // Short bends tie the ends of a district to the ring
            for a in [p, q] {
                let end = Vec2::from_angle(a) * far;
                let near = (0..self.lanes.len()).filter(|l| self.d.zones[self.d.slabs[self.lanes[*l].slab].zone].room == Room::Plaza).flat_map(|l| [0.02, 0.98].map(|s| self.mid(l, s))).min_by(|x, y| x.distance(end).total_cmp(&y.distance(end)));
                if let Some(n) = near.filter(|n| n.distance(end) < 60.0) {
                    self.line(n, end, 5.0, line, false);
                    for p in [n, end] { self.joint(p, line) }
                }
            }
        }
    }
}

// --- Ships ---

/// Width and depth of a room, width of the corridor, thickness of a wall, width of a door, length of bridge and reactor room,
/// and the number of groups of rooms.
fn sizes(h: Hull) -> (f32, f32, f32, f32, f32, f32, f32, usize) {
    match h {
        Hull::Drone => (2.4, 2.4, 1.1, 0.16, 0.95, 3.0, 3.2, 1),
        Hull::Fighter => (3.1, 3.4, 1.2, 0.18, 1.0, 3.6, 4.2, 1),
        Hull::Sloop => (4.6, 5.0, 1.6, 0.22, 1.1, 5.5, 6.0, 1),
        Hull::Freighter => (12.0, 14.0, 3.4, 0.6, 2.8, 13.0, 15.0, 1),
        Hull::Frigate => (12.0, 11.0, 3.4, 0.6, 2.8, 13.0, 15.0, 1),
        Hull::Destroyer => (13.0, 13.0, 4.0, 0.6, 3.0, 15.0, 18.0, 2),
        Hull::Cruiser => (14.0, 14.0, 4.6, 0.6, 3.0, 17.0, 20.0, 2),
        Hull::Battleship => (17.0, 16.0, 6.0, 0.7, 3.0, 20.0, 24.0, 3),
        Hull::Capital => (19.0, 18.0, 7.0, 0.7, 3.0, 24.0, 28.0, 3),
        Hull::Titan => (22.0, 20.0, 8.0, 0.8, 3.2, 28.0, 34.0, 4),
    }
}

/// Nobody could stand upright in the two smallest hulls, so their inside is drawn larger than life.
pub fn larger(h: Hull) -> f32 {
    match h { Hull::Drone => 3.0, Hull::Fighter => 1.6, _ => 1.0 }
}

/// How the corridors run besides the one along the middle.
#[derive(Clone, Copy, PartialEq)]
enum Style { Spine, Ring, Wings, Ladder }

fn vessel(hull: Hull, faction: Faction, crew: &Crew, shrink: f32) -> Option<Deck> {
    let mut b = Build::new(Site::Own(hull, faction), faction, derive(0x0517, hull as u64 * 3 + faction as u64));
    let long = hull.length() * larger(hull);
    let canvas = long * 1.04;
    let (rw, rd, hall, wall, door, bow, stern, groups) = sizes(hull);
    let small = hull < Hull::Freighter;
    let (rw, rd) = (rw * shrink, rd * shrink);
    (b.hull, b.wall, b.door, b.d.long) = (Some((hull, faction, canvas)), wall, door, long);

    // Reactor aft and controls ahead, as far out as the hull is wide enough
    let need = if small { hall * 0.5 + 0.45 } else { hall + 2.6 };
    let skin = wall * 2.0;
    let step = canvas / 200.0;
    let search = |from: f32, dir: f32, len: f32, need: f32| (0..150).map(|i| from + dir * i as f32 * step).find(|x| b.slim(*x, *x + dir * len) - skin >= need);
    let scale = [1.0f32, 0.8, 0.65, 0.5];
    let (ex, elen) = scale.iter().find_map(|k| search(-canvas * 0.5, 1.0, stern * k.max(shrink.min(1.0) * 0.8), need * k).map(|x| (x, stern * k.max(shrink.min(1.0) * 0.8))))?;
    let (bx, blen) = scale.iter().find_map(|k| search(canvas * 0.5, -1.0, bow * k, need * k).map(|x| (x, bow * k)))?;
    let cap = if small { 9.0 } else { stern * 0.75 };
    // A room that follows the hull on both sides
    let follow = |b: &Build, x0: f32, x1: f32, cap: f32| {
        let r = |x: f32| (b.reach(x).map_or(0.0, |(a, b)| a.min(b)) - skin).min(cap);
        let mid = b.slim(x0, x1) - skin;
        let (r0, r1) = (r(x0).min(mid * 1.6), r(x1).min(mid * 1.6));
        // The hull may be narrower between the two ends
        let fits = |k: f32| (0..=24).all(|i| { let t = i as f32 / 24.0; b.reach(x0 + (x1 - x0) * t).is_some_and(|(a, c)| (r0 + (r1 - r0) * t) * k < a.min(c) - wall) });
        let k = (0..14).map(|i| 1.0 - i as f32 * 0.05).find(|k| fits(*k)).unwrap_or(0.35);
        let (r0, r1) = (r0 * k, r1 * k);
        Shape::Quad([vec2(x0, -r0), vec2(x1, -r1), vec2(x1, r1), vec2(x0, r0)])
    };
    let engines = b.zone(Room::Engines, vec2(ex + elen * 0.5, 0.0));
    let shape = follow(&b, ex, ex + elen, cap);
    let engine_slab = b.slab(shape, Tile::Hangar, engines, false);
    let lane = b.zone(Room::Hall, Vec2::ZERO);
    let bridge = b.zone(if small { Room::Cockpit } else { Room::Bridge }, vec2(bx - blen * 0.5, 0.0));
    let shape = follow(&b, bx - blen, bx, if small { 6.0 } else { blen * 0.62 });
    let bridge_slab = b.slab(shape, Tile::Floor, bridge, false);
    b.d.slabs[bridge_slab].glass = [!small, true, !small, false];

    // The corridor along the middle, split where the rooms are
    let (x0, x1) = (ex + elen, bx - blen);
    let hall = hall.min((b.slim(x0, x1) - skin) * 2.0);
    if x1 - x0 < rw || hall < 0.85 {
        return None;
    }
    let rooms: Vec<Room> = rooms_of(hull, faction)[3..].to_vec();
    let per = rooms.len().div_ceil(groups);
    let style = if small { Style::Spine } else { [Style::Ring, Style::Wings, Style::Ladder, Style::Spine][(hull as usize * 2 + faction as usize + hull as usize / 5) % 4] };
    let radius = hall * 0.5 + rd * 0.5 + 3.5;
    let span = match style { Style::Ring => radius + rw, Style::Wings => rw * 1.7, Style::Ladder => hall + rw * 1.4, Style::Spine => rw * per.div_ceil(2) as f32 * 0.64 + wall * 4.0 };
    // Groups lie where the hull is wide, spread over its whole length
    let mut mids: Vec<f32> = vec![];
    for g in 0..groups {
        let (a, z) = (x0 + (x1 - x0) * g as f32 / groups as f32, x0 + (x1 - x0) * (g + 1) as f32 / groups as f32);
        let best = (0..=30).map(|i| a + (z - a) * i as f32 / 30.0).map(|x| x.clamp(x0 + span.min((x1 - x0) * 0.5), x1 - span.min((x1 - x0) * 0.5))).max_by(|p, q| {
            let v = |x: f32| (0..=8).map(|i| b.reach(x + span * (i as f32 / 4.0 - 1.0)).map_or(0.0, |(a, b)| a.min(b)).min(rd * 2.6)).sum::<f32>() - (x - (a + z) * 0.5).abs() / canvas * rd;
            v(*p).total_cmp(&v(*q))
        })?;
        mids.push(best);
    }
    let mut lanes: Vec<Vec<usize>> = vec![];
    let mut at = x0 - wall;
    let swift = |a: f32, b: f32| !small && b - a > 60.0;
    let sides = if faction == Faction::Synthetic { 6 } else { 0 };
    for (g, m) in mids.iter().enumerate() {
        let wide = |x: f32| b.slim(m - x, m + x) - skin;
        let mut mine = vec![];
        let ring = style == Style::Ring && wide(radius + hall * 0.5) > radius + hall * 0.5 + 0.5;
        let (from, to) = if ring { (m - radius, m + radius) } else { (m - span, m + span) };
        let (from, to) = (from.max(at + 0.5), to.min(x1));
        if swift(at, from) {
            b.line(vec2(at, 0.0), vec2(from, 0.0), hall, lane, true);
            at = from;
        }
        if ring {
            if from - at > 0.1 { mine.push(b.line(vec2(at, 0.0), vec2(from, 0.0), hall, lane, false)); }
            mine.insert(0, b.lane(Shape::ring(vec2(*m, 0.0), radius - hall * 0.5, radius + hall * 0.5, sides, 0.0), lane, false));
            at = to;
        } else {
            let end = if g + 1 == mids.len() && !swift(to, x1) { x1 + wall } else { to };
            mine.push(b.line(vec2(at, 0.0), vec2(end, 0.0), hall, lane, false));
            at = end;
            let aisle = |b: &mut Build, a: f32, most: f32| {
                let u = Vec2::from_angle(a);
                // As long as the hull allows
                let long = (4..=40).map(|i| most * i as f32 / 40.0).take_while(|l| { let p = vec2(*m, 0.0) + u * (*l + hall * 0.4); b.reach(p.x).is_some_and(|(up, down)| p.y.abs() < up.min(down) - skin - hall * 0.4) }).last();
                long.filter(|l| *l > hall * 0.5 + rw * 0.8).map(|l| b.line(vec2(*m, 0.0), vec2(*m, 0.0) + u * l, hall * 0.8, lane, false))
            };
            let way: &[f32] = match style { Style::Wings => &[2.3, -2.3], Style::Ladder => &[FRAC_PI_2, -FRAC_PI_2], _ => &[] };
            for a in way {
                if let Some(l) = aisle(&mut b, *a, hall * 0.5 + rw * if groups == 1 { 2.4 } else { 1.7 }) {
                    mine.insert(0, l);
                }
            }
        }
        lanes.push(mine);
    }
    if x1 - at > 0.1 {
        let l = b.line(vec2(at, 0.0), vec2(x1 + wall, 0.0), hall, lane, swift(at, x1));
        if !swift(at, x1) { lanes.last_mut()?.push(l); }
    }

    // Rooms, group by group. A ring holds one of them in its middle
    let mut order = vec![engines, lane, bridge];
    for (i, room) in rooms.iter().enumerate() {
        let g = (i / per).min(groups - 1);
        let floor = match room { Room::Quarters | Room::Mess => Tile::Lounge, Room::Hold | Room::Airlock | Room::Weapons => Tile::Hangar, _ => Tile::Floor };
        let mut found = None;
        if let (true, Shape::Arc { near, .. }) = (i % per == 0, b.shape(lanes[g][0])) {
            let core = near - wall * 1.5 - 1.2;
            if core > 3.0 {
                found = b.attach(lanes[g][0], 0.25, -1.0, Want { room: *room, wide: core * 1.78, deep: core * 1.78, floor, pod: true });
            }
        }
        let mut spots = vec![];
        for (k, l) in lanes[g].iter().enumerate() {
            let n = (b.shape(*l).size().x / if small { 0.35 } else { 1.2 }).ceil() as i32;
            for j in 0..n {
                let s = (j as f32 + 0.5) / n as f32;
                for side in [1.0, -1.0] {
                    // Near the middle of the group, and on both sides in turn
                    let p = b.mid(*l, s);
                    let flat = (p.x - mids[g]).abs() * if k == 0 && style != Style::Spine { 0.4 } else { 1.0 };
                    spots.push((flat + if (side > 0.0) == (i % 2 == 0) { 0.0 } else { rw * 0.7 }, *l, s, side));
                }
            }
        }
        spots.sort_by(|a, b| a.0.total_cmp(&b.0));
        let wide = rw * b.r.range(0.88, 1.1);
        for (_, l, s, side) in spots {
            if found.is_some() {
                break;
            }
            let pod = !small && faction == Faction::Augmented && matches!(room, Room::Mess | Room::Lab | Room::Shields);
            found = b.attach(l, s, side, Want { room: *room, wide: if pod { wide.max(rd) } else { wide }, deep: if pod { wide.max(rd) } else { rd }, floor, pod });
        }
        order.push(found?);
    }

    // The bow: controls under the windows, and on a bridge a chart table and the radio
    let mid = if small { hall * 0.5 } else { 1.1 };
    let nose = b.d.slabs[bridge_slab].shape;
    b.keep.push(Block::way(vec2(x1 - 2.0, 0.0), vec2(bx - if small { 1.8 } else { 6.6 }, 0.0), mid * 2.0));
    b.keep.push(Block::way(vec2(x0 + 2.0, 0.0), vec2(x0 - if small { 0.9 } else { 2.4 }, 0.0), mid * 2.0));
    let (helm, back) = if small { (vec2(bx - 0.75, 0.0), 1.0) } else { (vec2(bx - 3.6, 0.0), half("helm").y + 0.9) };
    if !b.put(if small { "terminal" } else { "helm" }, helm, FRAC_PI_2) && !small {
        b.put("terminal", helm, FRAC_PI_2);
    }
    let spot = helm - vec2(back, 0.0);
    b.d.desks.push(Desk { what: Use::Helm, pos: helm, spot, title: "Helm", verb: "Take the helm", person: None });
    if !small {
        for (kind, side, what, title, verb) in [("holotable", 1.0, Use::Chart, "Chart table", "Maps"), ("board", -1.0, Use::Ship(4), "Radio desk", "Radio log")] {
            let h = half(kind).y;
            let put = [0.5, 0.42, 0.6, 0.34, 0.7, 0.26].iter().find_map(|k| { let p = nose.point(0.24, 0.5 + side * k * 0.62); b.put(kind, p, if side > 0.0 { PI } else { 0.0 }).then_some(p) });
            if let Some(p) = put {
                let spot = p - vec2(0.0, side * (h + 0.8));
                b.keep.push(Block::new(spot, Vec2::splat(0.6), 0.0));
                b.d.desks.push(Desk { what, pos: p, spot, title, verb, person: None });
            }
        }
    }
    b.rim(bridge_slab, if small { &["terminal"] } else { &["terminal", "server", "terminal", "plant1"] }, if small { 1.6 } else { 3.4 });
    // Reactor and engines
    let core = vec2(ex + elen * if small { 0.36 } else { 0.42 }, 0.0);
    let kind = if stern >= 12.0 && elen > 11.0 { "reactor" } else if hull == Hull::Drone { "emitter" } else { "core" };
    let kind = if b.put(kind, core, 0.0) { Some(kind) } else if b.put("emitter", core, 0.0) { Some("emitter") } else { None };
    let spot = kind.map_or(vec2(x0 - 0.7, 0.0), |k| core + vec2(half(k).x + if small { 0.55 } else { 1.0 }, 0.0));
    b.d.desks.push(Desk { what: Use::Ship(0), pos: core, spot, title: "Engineering", verb: "Ship systems", person: None });
    if !small {
        b.rim(engine_slab, &["engine", "server", "pump", "engine", "barrels", "terminal"], 5.0);
    }
    for zone in order[3..].iter().copied() {
        let n = b.nooks[&zone];
        if b.d.zones[zone].room == Room::Mess && !small {
            if let Some(y) = (0..12).map(|i| 1.75 + i as f32 * 0.25).find(|y| b.put("bar", n.at(0.0, *y), n.turn(0.0))) {
                let spot = n.at(0.0, y + 2.5);
                b.keep.push(Block::new(spot, Vec2::splat(0.7), 0.0));
                b.d.desks.push(Desk { what: Use::Ship(2), pos: spot, spot, title: "Mess", verb: "Crew list", person: None });
            }
        }
        b.furnish(zone);
    }
    if !small && hall > 3.6 {
        for l in lanes.iter().flatten() {
            let s = b.lanes[*l].slab;
            b.rim(s, &["terminal", "locker", "terminal", "plant1"], 6.0);
        }
    }
    b.sort(&order);
    b.finish();
    b.d.zones[1].hub = b.mid(lanes[0][0], 0.6);

    // Officers at their posts, and hands for everything else
    for (n, p) in crew.officers.iter().enumerate() {
        let want = match p.role { Role::Engineer => Room::Engines, Role::Medic => Room::Sickbay, Role::Science => Room::Lab, Role::Quartermaster => Room::Hold, Role::Security | Role::Gunner => Room::Weapons, _ => Room::Bridge };
        let zone = b.d.zones.iter().position(|z| z.room == want).unwrap_or(2);
        let Some(pos) = b.d.spot(zone) else { continue };
        let face = b.d.rng.angle();
        b.staff(p, pos, face);
        let last = b.d.folk.len() - 1;
        (b.d.folk[last].crew, b.d.folk[last].home, b.d.folk[last].name, b.d.folk[last].post) = (Some(n), zone, p.name.clone(), false);
    }
    for n in 0..hands(hull) {
        let zone = b.d.rng.below(b.d.zones.len());
        let Some(pos) = b.d.spot(zone) else { continue };
        // Small ships carry a machine that keeps them running
        let robot = hull <= Hull::Sloop;
        let f = if robot { Faction::Synthetic } else { faction };
        let look = 1 + b.d.rng.below(3) as u8;
        let face = b.d.rng.angle();
        b.d.folk.push(Folk { face, crew: Some(HAND + n), home: zone, seed: derive(b.seed, 700 + n as u64), name: if robot { "Service robot".into() } else { format!("Deckhand {}", n + 1) }, ..Folk::new(f, look, pos, zone) });
    }
    let helm = b.d.desks.iter().find(|d| d.what == Use::Helm)?.spot;
    b.d.pos = if b.d.free(helm) { helm } else { b.d.zones[2].hub };
    b.d.face = 0.0;
    Some(b.d)
}

impl Build {
    /// Puts the zones into a given order; saved games count on it.
    fn sort(&mut self, order: &[usize]) {
        let to = |z: usize| order.iter().position(|o| *o == z).unwrap_or(z);
        for s in &mut self.d.slabs { s.zone = to(s.zone) }
        self.d.zones = order.iter().map(|z| self.d.zones[*z].clone()).collect();
    }
}
