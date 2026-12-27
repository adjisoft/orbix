//! Shapes of floors as seen from above, in metres: slanted boxes, rings, wedges, discs, and the same with straight sides.
//! Everything that asks whether a point is inside, how far something reaches, or where a wall runs. No drawing here.

use macroquad::math::{vec2, Rect, Vec2};
use std::f32::consts::{PI, TAU};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Shape {
    /// Four corners in a row, never dented.
    Quad([Vec2; 4]),
    /// Part of a ring around `c`, from radius `near` to `far` and from angle `a0` to `a1`. With `sides` it is a polygon that
    /// has a corner at the angle `lean`; its radii are those of the corners.
    Arc { c: Vec2, near: f32, far: f32, a0: f32, a1: f32, sides: u8, lean: f32 },
}

pub fn wrap(a: f32) -> f32 {
    let a = a.rem_euclid(TAU);
    if a > PI { a - TAU } else { a }
}
/// How far a polygon reaches in some direction, compared with its corners.
pub fn dent(sides: u8, lean: f32, a: f32) -> f32 {
    if sides < 3 {
        return 1.0;
    }
    let half = PI / sides as f32;
    half.cos() / ((a - lean).rem_euclid(2.0 * half) - half).cos()
}
fn cross(a: Vec2, b: Vec2) -> f32 {
    a.x * b.y - a.y * b.x
}

impl Shape {
    pub fn disc(c: Vec2, r: f32) -> Shape {
        Shape::ring(c, 0.0, r, 0, 0.0)
    }
    pub fn ring(c: Vec2, near: f32, far: f32, sides: u8, lean: f32) -> Shape {
        Shape::Arc { c, near, far, a0: 0.0, a1: TAU, sides, lean }
    }
    /// A box from `a` to `b`, `wide` metres across.
    pub fn strip(a: Vec2, b: Vec2, wide: f32) -> Shape {
        let n = (b - a).normalize_or(Vec2::X).perp() * wide * 0.5;
        Shape::Quad([a - n, b - n, b + n, a + n])
    }
    pub fn rect(r: Rect) -> Shape {
        Shape::Quad([vec2(r.x, r.y), vec2(r.x + r.w, r.y), vec2(r.x + r.w, r.y + r.h), vec2(r.x, r.y + r.h)])
    }
    /// A place in the shape: both numbers go from 0 to 1. On a ring the first one runs around it and the second outwards.
    pub fn point(&self, s: f32, t: f32) -> Vec2 {
        match self {
            Shape::Quad([a, b, c, d]) => a.lerp(*b, s).lerp(d.lerp(*c, s), t),
            Shape::Arc { c, near, far, a0, a1, sides, lean } => {
                let a = a0 + (a1 - a0) * s;
                *c + Vec2::from_angle(a) * (near + (far - near) * t) * dent(*sides, *lean, a)
            }
        }
    }
    /// The numbers of a place for `point`; outside of the shape they leave 0 to 1.
    pub fn place(&self, p: Vec2) -> Vec2 {
        match self {
            Shape::Quad([a, b, c, d]) => {
                let far = |u: Vec2, v: Vec2| cross((v - u).normalize_or(Vec2::X), p - u);
                let (top, low, left, right) = (far(*a, *b), far(*c, *d), far(*d, *a), far(*b, *c));
                let k = |x: f32, y: f32| if (x + y).abs() < 1e-5 { 0.5 } else { x / (x + y) };
                vec2(k(left, right), k(top, low))
            }
            Shape::Arc { c, near, far, a0, a1, sides, lean } => {
                let d = p - *c;
                let a = d.to_angle();
                let mid = (a0 + a1) * 0.5;
                let r = d.length() / dent(*sides, *lean, a);
                vec2(0.5 + wrap(a - mid) / (a1 - a0).max(1e-5), (r - near) / (far - near).max(1e-5))
            }
        }
    }
    pub fn contains(&self, p: Vec2) -> bool {
        match self {
            Shape::Quad(v) => {
                let side = |i: usize| cross(v[(i + 1) % 4] - v[i], p - v[i]) >= 0.0;
                let first = side(0);
                (1..4).all(|i| side(i) == first)
            }
            Shape::Arc { c, near, far, sides, .. } => {
                // Most answers follow from the distance alone; angles are slow
                let d = p.distance_squared(*c);
                let in_ring = *sides < 3 && self.round();
                if d > far * far || *sides < 3 && d < near * near {
                    return false;
                }
                if in_ring {
                    return true;
                }
                let q = self.place(p);
                q.x >= 0.0 && q.x <= 1.0 && q.y >= 0.0 && q.y <= 1.0
            }
        }
    }
    pub fn round(&self) -> bool {
        matches!(self, Shape::Arc { a0, a1, .. } if a1 - a0 > TAU - 0.001)
    }
    /// Length and width in metres, along the two numbers of `point`.
    pub fn size(&self) -> Vec2 {
        match self {
            Shape::Quad([a, b, c, d]) => vec2((a.distance(*b) + c.distance(*d)) * 0.5, (a.distance(*d) + b.distance(*c)) * 0.5),
            Shape::Arc { near, far, a0, a1, .. } => vec2((a1 - a0) * (near + far) * 0.5, far - near),
        }
    }
    pub fn center(&self) -> Vec2 {
        match self { Shape::Arc { c, near, .. } if self.round() && *near < 0.1 => *c, _ => self.point(0.5, 0.5) }
    }
    /// The four sides as lines of points: near, right, far, left. A full ring has no ends, and a disc no near side.
    pub fn side(&self, n: usize, step: f32) -> Vec<Vec2> {
        let size = self.size();
        let round = matches!(self, Shape::Arc { .. });
        if round && (n % 2 == 1 && self.round() || n == 0 && matches!(self, Shape::Arc { near, .. } if *near < 0.1)) {
            return vec![];
        }
        let long = if n % 2 == 0 { if let Shape::Arc { far, a0, a1, .. } = self { (a1 - a0) * far } else { size.x } } else { size.y };
        let k = ((long / step).ceil() as usize).max(1);
        // Corners of a polygon must be hit exactly
        let k = match self { Shape::Arc { sides, .. } if *sides > 2 && self.round() => k.div_ceil(*sides as usize) * *sides as usize, _ => k };
        (0..=k).map(|i| {
            let f = i as f32 / k as f32;
            match n { 0 => self.point(f, 0.0), 1 => self.point(1.0, f), 2 => self.point(1.0 - f, 1.0), _ => self.point(0.0, 1.0 - f) }
        }).collect()
    }
    /// The same shape with sides that lie `m` metres further out, or further in.
    pub fn grown(&self, m: f32) -> Shape {
        match self {
            Shape::Quad(v) => {
                let turn = cross(v[1] - v[0], v[2] - v[1]).signum();
                let out = |i: usize| { let d = (v[(i + 1) % 4] - v[i % 4]).normalize_or(Vec2::X); (v[i % 4] - d.perp() * m * turn, d) };
                let mut w = *v;
                for (i, w) in w.iter_mut().enumerate() {
                    let ((p, d), (q, e)) = (out(i + 3), out(i));
                    let k = cross(d, e);
                    *w = if k.abs() < 1e-3 { q } else { p + d * (cross(q - p, e) / k) };
                }
                Shape::Quad(w)
            }
            Shape::Arc { c, near, far, a0, a1, sides, lean } => {
                // Between the corners a polygon is nearer, so that its walls are as thick as those of a circle
                let k = if *sides > 2 { m / (PI / *sides as f32).cos() } else { m };
                let turn = if self.round() { 0.0 } else { m / ((near + far) * 0.5).max(1.0) };
                Shape::Arc { c: *c, near: if *near < 0.1 { 0.0 } else { (near - k).max(0.0) }, far: far + k, a0: a0 - turn, a1: a1 + turn, sides: *sides, lean: *lean }
            }
        }
    }
    /// The smallest upright box around it.
    pub fn bounds(&self) -> Rect {
        let (mut low, mut high) = (Vec2::splat(f32::MAX), Vec2::splat(f32::MIN));
        let mut add = |p: Vec2| (low, high) = (low.min(p), high.max(p));
        match self {
            Shape::Quad(v) => v.iter().for_each(|p| add(*p)),
            Shape::Arc { c, far, .. } if self.round() => { add(*c - *far); add(*c + *far) }
            Shape::Arc { .. } => for i in 0..=24 { add(self.point(i as f32 / 24.0, 0.0)); add(self.point(i as f32 / 24.0, 1.0)) },
        }
        // The sag between two points of an arc
        let pad = if let Shape::Arc { far, a0, a1, .. } = self { far * ((a1 - a0) / 24.0).powi(2) * 0.13 } else { 0.0 };
        Rect::new(low.x - pad, low.y - pad, high.x - low.x + pad * 2.0, high.y - low.y + pad * 2.0)
    }
    /// The part of the shape near a place, as the smallest and largest numbers for `point`.
    pub fn window(&self, p: Vec2, far: f32) -> (Vec2, Vec2) {
        let size = self.size();
        let q = self.place(p);
        let reach = match self {
            Shape::Quad(_) => vec2(far / size.x.max(0.01), far / size.y.max(0.01)) * 1.2,
            Shape::Arc { c, near, far: r, a0, a1, .. } => {
                let d = p.distance(*c);
                // Near the middle of a ring everything can be in view
                let a = if d <= far || *near <= far { TAU } else { (far / d).min(1.0).asin() * 1.3 };
                vec2(a / (a1 - a0), far / (r - near).max(0.01) * 1.3)
            }
        };
        let q = if self.round() && reach.x >= 1.0 { vec2(0.5, q.y) } else { q };
        ((q - reach).clamp(Vec2::ZERO, Vec2::ONE), (q + reach).clamp(Vec2::ZERO, Vec2::ONE))
    }
}

/// A box that may be turned: furniture, and places that must stay free.
#[derive(Clone, Copy, Debug)]
pub struct Block { pub pos: Vec2, pub half: Vec2, pub turn: f32 }

impl Block {
    pub fn new(pos: Vec2, half: Vec2, turn: f32) -> Block {
        Block { pos, half, turn }
    }
    /// A free way from one place to another.
    pub fn way(a: Vec2, b: Vec2, wide: f32) -> Block {
        Block { pos: (a + b) * 0.5, half: vec2(a.distance(b) * 0.5, wide * 0.5), turn: (b - a).to_angle() }
    }
    fn axes(&self) -> [Vec2; 2] {
        let x = Vec2::from_angle(self.turn);
        [x, x.perp()]
    }
    pub fn corners(&self) -> [Vec2; 4] {
        let [x, y] = self.axes();
        let (x, y) = (x * self.half.x, y * self.half.y);
        [self.pos - x - y, self.pos + x - y, self.pos + x + y, self.pos - x + y]
    }
    pub fn holds(&self, p: Vec2, more: f32) -> bool {
        let d = p - self.pos;
        let [x, y] = self.axes();
        d.dot(x).abs() < self.half.x + more && d.dot(y).abs() < self.half.y + more
    }
    pub fn meets(&self, o: &Block, gap: f32) -> bool {
        let d = o.pos - self.pos;
        if d.length() > self.half.length() + o.half.length() + gap {
            return false;
        }
        let ([a, b], [e, f]) = (self.axes(), o.axes());
        [a, b, e, f].into_iter().all(|n| {
            let reach = (a.dot(n) * self.half.x).abs() + (b.dot(n) * self.half.y).abs() + (e.dot(n) * o.half.x).abs() + (f.dot(n) * o.half.y).abs();
            d.dot(n).abs() < reach + gap
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn places_and_points_agree() {
        let all = [
            Shape::Quad([vec2(0.0, 0.0), vec2(9.0, 0.0), vec2(9.0, 5.0), vec2(0.0, 5.0)]),
            Shape::strip(vec2(3.0, 2.0), vec2(-20.0, 30.0), 6.0),
            Shape::Arc { c: vec2(5.0, 5.0), near: 20.0, far: 30.0, a0: 2.6, a1: 4.1, sides: 0, lean: 0.0 },
            Shape::ring(vec2(1.0, 2.0), 10.0, 16.0, 6, 0.3),
        ];
        for s in all {
            for i in 1..10 {
                for j in 1..10 {
                    let (u, v) = (i as f32 / 10.0, j as f32 / 10.0);
                    let p = s.point(u, v);
                    assert!(s.contains(p), "{s:?} at {u} {v}");
                    let q = s.point(s.place(p).x, s.place(p).y);
                    assert!(q.distance(p) < 0.01, "{s:?} at {u} {v}: {p} and {q}");
                    assert!(s.bounds().contains(p));
                }
            }
            let g = s.grown(1.0);
            assert!((0..4).flat_map(|n| s.side(n, 1.0)).all(|p| g.contains(p)), "{s:?}");
            assert!(!s.contains(s.bounds().point() - 1.0));
        }
    }
    #[test]
    fn turned_blocks_meet() {
        let a = Block::new(vec2(0.0, 0.0), vec2(2.0, 1.0), 0.0);
        assert!(a.meets(&Block::new(vec2(2.5, 0.0), vec2(1.0, 1.0), 0.8), 0.0));
        assert!(!a.meets(&Block::new(vec2(3.2, 2.2), vec2(1.0, 1.0), 0.785), 0.0));
        assert!(a.holds(vec2(1.9, 0.9), 0.0) && !a.holds(vec2(1.9, 1.1), 0.0));
    }
}
